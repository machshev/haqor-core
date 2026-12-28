//! People, places and word senses, as `haqor.db` stores them.
//!
//! STEP Bible's TIPNR tells apart the people and places that share a name —
//! the many Zechariahs, the two Bethlehems — and the build links every word
//! of the Hebrew text naming one to its record, with OpenBible.info's
//! positions for places. STEP Bible's TBESH splits a word into its senses
//! (שָׁכַב "lie down" as "sleep" or "be dead"), and the build gives each
//! occurrence its sense. See [`crate::bible::Bible::word_name`] and
//! [`crate::bible::Bible::word_sense`].

/// A word of the text: its verse and its position in the verse, from 0.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct WordAt {
    pub book: u8,
    pub chapter: u8,
    pub verse: u8,
    pub position: u32,
}

/// What kind of thing a [`NameEntity`] is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum NameKind {
    Person,
    Place,
    /// A god, month, title, musical term and the like.
    Other,
}

impl NameKind {
    pub(crate) fn parse(kind: &str) -> Self {
        match kind {
            "person" => NameKind::Person,
            "place" => NameKind::Place,
            _ => NameKind::Other,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            NameKind::Person => "person",
            NameKind::Place => "place",
            NameKind::Other => "other",
        }
    }
}

/// Enough of a record to name it in a list: a relative, a place on a map.
#[derive(Clone, Debug, PartialEq)]
pub struct NameSummary {
    /// This build's id of the record, for asking the database about it. It
    /// may change with the next build: keep [`Self::key`] instead.
    pub id: u32,
    /// Haqor's key of the record (`no7a@Gen.5.29`), which does not change:
    /// see [`crate::name_keys`].
    pub key: String,
    pub name: String,
    pub kind: NameKind,
    /// A few words saying who or what it is ("King living at the time of
    /// Divided Monarchy"); empty for most places.
    pub description: String,
    /// A person's tribe or nation, a place's region; may be empty.
    pub origin: String,
    /// Words of the Hebrew text naming it.
    pub occurrences: u32,
    /// New Testament verses naming it, which [`Self::occurrences`] leaves
    /// out: not all its words are tagged, so it is counted by verse. 0 in a
    /// database built before they were.
    pub new_testament_verses: u32,
}

/// One Hebrew form of a name.
#[derive(Clone, Debug, PartialEq)]
pub struct NameForm {
    pub hebrew: String,
    /// The English names translations give the form, most usual first.
    pub english: Vec<String>,
    /// How the form relates to the name: `Named`, `Spelled`, `Aramaic`,
    /// `Group` (a gentilic: Bethlehemite), `Name combined`, …
    pub significance: String,
}

/// A link from one record to another.
#[derive(Clone, Debug, PartialEq)]
pub struct NameLink {
    /// `father`, `mother`, `sibling`, `partner`, `child`, `founder`,
    /// `inhabitant` or, from a people to the place they lived in, `land`.
    pub relation: String,
    /// `a` (an ancestor rather than a parent), `d` (a people descended from
    /// them), `f` (a founder), `?` (uncertain), `m` (a maker rather than a
    /// parent: Adam, "of God"), `s` (a father "as was supposed": Joseph), or
    /// empty.
    pub flag: String,
    pub other: NameSummary,
}

/// Where a place may have been.
#[derive(Clone, Debug, PartialEq)]
pub struct PlaceLocation {
    pub latitude: f64,
    pub longitude: f64,
    /// OpenBible.info's confidence in the identification, 0 to 1000 (500 and
    /// above is confident); `None` for a position with no score, from TIPNR.
    pub confidence: Option<u16>,
    /// The kind of place: `settlement`, `river`, `region`, `mountain`, …
    pub kind: String,
    /// The modern location it is identified with.
    pub label: String,
    /// The ground it covers or the course it runs, where OpenBible.info
    /// draws more than a point; `None` for a point.
    pub shape: Option<PlaceShape>,
    /// Haqor's own estimate of a site no one has found, placed between the
    /// places either side of it on its journey: low certainty.
    pub estimated: bool,
}

/// A place drawn as more than a point: each part a list of longitude,
/// latitude pairs.
#[derive(Clone, Debug, PartialEq)]
pub enum PlaceShape {
    /// A region's rough bounds, or a lake's or a site's outline; each part a
    /// ring, its last point joined back to its first.
    Area(Vec<Vec<[f64; 2]>>),
    /// A river's, wadi's or road's course.
    Line(Vec<Vec<[f64; 2]>>),
}

impl PlaceShape {
    /// Its parts, whichever it is.
    pub fn parts(&self) -> &[Vec<[f64; 2]>] {
        match self {
            PlaceShape::Area(parts) | PlaceShape::Line(parts) => parts,
        }
    }

    /// As the database keeps it: `area:` or `line:`, then the parts split by
    /// `|`, each its points split by `;` and written `longitude,latitude`.
    pub fn encode(&self) -> String {
        let kind = match self {
            PlaceShape::Area(_) => "area",
            PlaceShape::Line(_) => "line",
        };
        let parts: Vec<String> = self
            .parts()
            .iter()
            .map(|part| {
                let points: Vec<String> = part
                    .iter()
                    .map(|[lon, lat]| format!("{},{}", round(*lon), round(*lat)))
                    .collect();
                points.join(";")
            })
            .collect();
        format!("{kind}:{}", parts.join("|"))
    }

    /// Whether a point lies within an area, by the even-odd rule over all
    /// its rings; never within a line.
    pub fn contains(&self, longitude: f64, latitude: f64) -> bool {
        let PlaceShape::Area(rings) = self else {
            return false;
        };
        let mut inside = false;
        for ring in rings {
            for (i, &[x0, y0]) in ring.iter().enumerate() {
                let [x1, y1] = ring[(i + 1) % ring.len()];
                if (y0 > latitude) != (y1 > latitude)
                    && longitude < x0 + (latitude - y0) / (y1 - y0) * (x1 - x0)
                {
                    inside = !inside;
                }
            }
        }
        inside
    }

    /// What [`PlaceShape::encode`] wrote; `None` for an empty or unreadable
    /// text.
    pub fn decode(text: &str) -> Option<PlaceShape> {
        let (kind, rest) = text.split_once(':')?;
        let parts = rest
            .split('|')
            .map(|part| {
                part.split(';')
                    .map(|point| {
                        let (lon, lat) = point.split_once(',')?;
                        Some([lon.parse().ok()?, lat.parse().ok()?])
                    })
                    .collect::<Option<Vec<_>>>()
            })
            .collect::<Option<Vec<_>>>()?;
        match kind {
            "area" => Some(PlaceShape::Area(parts)),
            "line" => Some(PlaceShape::Line(parts)),
            _ => None,
        }
    }
}

/// Degrees to five places, about a metre: finer than any shape is drawn.
fn round(degrees: f64) -> f64 {
    (degrees * 1e5).round() / 1e5
}

/// Another name a person or thing goes by.
#[derive(Clone, Debug, PartialEq)]
pub struct OtherName {
    pub name: String,
    /// `earlier` (a name borne before the record's own: Abram), `later` (one
    /// taken after it), `also` (another name borne beside it: Jedidiah),
    /// `spelling` (the same name written otherwise: Cainan) or `perhaps` (the
    /// name of one who may be the same person, where the text does not say:
    /// Sheshbazzar for Zerubbabel).
    pub kind: String,
    /// Where the text gives the name, and on what the identification rests.
    pub note: String,
}

/// A person, place or other named thing, with all the build knows of it.
#[derive(Clone, Debug, PartialEq)]
pub struct NameEntity {
    pub summary: NameSummary,
    /// TIPNR's type: Male, Female, Group, Place, Title, …; or
    /// Haqor's God, for Yahweh alone, False god, Angel and Animal.
    pub category: String,
    /// What the text says of it, a sentence a line.
    pub text: String,
    /// The other names it goes by: an earlier or later name, another name,
    /// another spelling.
    pub other_names: Vec<OtherName>,
    pub forms: Vec<NameForm>,
    pub links: Vec<NameLink>,
    /// The likeliest first; empty for all but places.
    pub locations: Vec<PlaceLocation>,
    /// Photographs of the sites in [`Self::locations`] and links to views of
    /// them, the likeliest site's first.
    pub images: Vec<PlaceImage>,
}

/// What a [`PlaceImage`] is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PlaceImageRole {
    /// A photograph on Wikimedia Commons, to show.
    Photo,
    /// A view of the site on Google Maps (Street View, a photosphere, an
    /// aerial view), to open there: it is not Haqor's to show.
    View,
}

/// A photograph of a site a place is identified with, or a link to a view of
/// it (OpenBible.info's choice of them).
#[derive(Clone, Debug, PartialEq)]
pub struct PlaceImage {
    /// The index in [`NameEntity::locations`] of the site it shows.
    pub location: usize,
    pub role: PlaceImageRole,
    /// What it shows: "ruins at Tel Lachish", "Google Streetview of Bethel".
    pub description: String,
    /// Its page, to credit and to open: on Wikimedia Commons for a photo,
    /// on Google Maps for a view.
    pub page_url: String,
    /// The Commons thumbnail URL with `####` for the width in pixels (see
    /// [`Self::thumbnail_url`]); empty for a view.
    pub thumbnail_pattern: String,
    /// The original's size in pixels; 0 for a view.
    pub width: u32,
    pub height: u32,
    /// Who to credit, and the licence it is under, as OpenBible.info codes
    /// it: `CC-BY-SA-4.0`, `CC-BY-3.0`, `CC-Zero`, `PD`, `GFDL`, …
    pub credit: String,
    pub license: String,
    /// Up to three colours (`#94abd4`) to stand in for it while it loads,
    /// top to bottom; empty where OpenBible.info gives none.
    pub placeholder: Vec<String>,
}

/// The thumbnail widths Wikimedia Commons serves: it refuses others.
const COMMONS_WIDTHS: [u32; 6] = [250, 330, 500, 960, 1280, 1920];

impl PlaceImage {
    /// A URL of the photo at least `width` pixels wide where Commons has one
    /// (it serves only some widths), or the original where it is narrower;
    /// `None` for a view.
    pub fn thumbnail_url(&self, width: u32) -> Option<String> {
        let (thumb, _) = self.thumbnail_pattern.rsplit_once("/####px-")?;
        match COMMONS_WIDTHS.iter().find(|&&w| w >= width) {
            Some(&w) if w < self.width => {
                Some(self.thumbnail_pattern.replace("####", &w.to_string()))
            }
            // No thumbnail is wider than the original: the original itself,
            // its thumbnail directory without `/thumb`.
            _ => Some(thumb.replacen("/commons/thumb/", "/commons/", 1)),
        }
    }
}

/// A place named in a chapter, for a map of the chapter.
#[derive(Clone, Debug, PartialEq)]
pub struct ChapterPlace {
    pub place: NameSummary,
    /// The likeliest location; a place without one is not listed.
    pub location: PlaceLocation,
    /// The `(chapter, verse)`s naming it, in order.
    pub verses: Vec<(u8, u8)>,
}

/// A place in the list of every place, for finding one by name or region.
#[derive(Clone, Debug, PartialEq)]
pub struct PlaceEntry {
    pub place: NameSummary,
    /// The likeliest location; a place without one is not listed.
    pub location: PlaceLocation,
    /// The English names translations give it and its Hebrew spellings,
    /// besides [`NameSummary::name`], for a search to find it by.
    pub other_names: Vec<String>,
    /// The regions of [`PLACE_REGIONS`] it lies in, by id: those whose ground
    /// holds its likeliest position, and the one TIPNR names as its region.
    pub regions: Vec<u32>,
}

/// A region a list of places can be narrowed to.
#[derive(Clone, Debug, PartialEq)]
pub struct PlaceRegion {
    /// The region's own place id.
    pub id: u32,
    pub name: String,
    /// The part of the world it is in, as [`PLACE_REGIONS`] groups them.
    pub group: String,
}

/// A journey the Bible narrates, as Haqor's `data/journeys.json` gives it:
/// the places it passes, in order.
#[derive(Clone, Debug, PartialEq)]
pub struct Journey {
    pub id: u32,
    pub name: String,
    /// A sentence or two saying what happens on it.
    pub summary: String,
    pub stops: Vec<JourneyStop>,
}

/// A place a journey passes.
#[derive(Clone, Debug, PartialEq)]
pub struct JourneyStop {
    pub place: NameSummary,
    /// What the stop is called: the place's name, or another the journey
    /// knows it by (Ptolemais for Acco).
    pub label: String,
    /// The place's likeliest location.
    pub location: PlaceLocation,
    /// The verse taking the journey there.
    pub book: u8,
    pub chapter: u8,
    pub verse: u8,
    /// Reached by sea rather than by land.
    pub by_sea: bool,
    /// False for a station Haqor gives no site, listed but not drawn: the
    /// journey's line runs past it, from the stop before to the one after.
    pub drawn: bool,
    /// Longitude, latitude pairs a sea leg passes on its way here, so that it
    /// is not drawn across the land.
    pub via: Vec<[f64; 2]>,
    /// A line about what happens there; may be empty.
    pub note: String,
}

/// An event of the Bible, as Theographic Bible Metadata dates it (corrected
/// by Haqor's `data/event_overrides.json`): from the creation in 4004 BC.
#[derive(Clone, Debug, PartialEq)]
pub struct BibleEvent {
    pub id: u32,
    pub title: String,
    /// The year it began: BC negative, with no year 0.
    pub year: i32,
    /// How long it lasted, in [`BibleEvent::unit`]s: `years`, `months`,
    /// `weeks` or `days`; 0 and empty where it is not given.
    pub duration: u32,
    pub unit: String,
    /// The verses telling it.
    pub passages: Vec<crate::bible::VerseSpan>,
    /// The people and places taking part, as TIPNR knows them.
    pub people: Vec<NameSummary>,
    pub places: Vec<NameSummary>,
    /// A line about its date; may be empty.
    pub note: String,
    /// Whether its dates are reckoned rather than read: a lifetime of one
    /// whose birth and death Scripture does not give.
    pub estimated: bool,
}

/// A run of the Bible's events ordered by what the text says came before
/// what, not by date (Haqor's `data/event_sequences.json`). Two of its
/// events no run of [`EventSequence::edges`] joins are of unknown order.
#[derive(Clone, Debug, PartialEq)]
pub struct EventSequence {
    pub key: String,
    pub title: String,
    /// What it orders and how; may be empty.
    pub note: String,
    /// The event ([`BibleEvent::id`]) whose inside it tells, standing for it
    /// wherever that event is drawn; none for one standing for itself.
    pub expands: Option<u32>,
    /// Its events, by id, in the timeline's order.
    pub events: Vec<u32>,
    pub edges: Vec<SequenceEdge>,
    /// Ways of dividing its events into groups: Robertson's parts, the
    /// stretches between John's feasts.
    pub groupings: Vec<SequenceGrouping>,
    /// The feasts and other marks of time its events fall at, in order.
    pub milestones: Vec<SequenceMilestone>,
    /// Orders a witness gives that it does not take, which may go against
    /// [`EventSequence::edges`]: Luke's of the fishermen's calling.
    pub set_aside: Vec<SequenceSetAside>,
    /// What kind each event is, where it happens and at what places; only
    /// for the events given any.
    pub details: Vec<SequenceEventDetails>,
}

/// A division of a sequence's events into groups, each holding events or
/// further groups, every event in one group with no group of events.
#[derive(Clone, Debug, PartialEq)]
pub struct SequenceGrouping {
    pub key: String,
    pub title: String,
    /// What it divides by; may be empty.
    pub note: String,
    /// In order, each before those inside it. Groups holding events are in
    /// the order of the sequence: none follows an event of a later one.
    pub groups: Vec<SequenceGroup>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct SequenceGroup {
    pub title: String,
    /// A line about it, its dates or sections; may be empty.
    pub note: String,
    /// The index in [`SequenceGrouping::groups`] of the group it is inside.
    pub parent: Option<u32>,
    /// Its events, by id in the timeline's order; empty for a group of
    /// groups.
    pub events: Vec<u32>,
}

/// An order a witness gives that a sequence does not take, and why.
#[derive(Clone, Debug, PartialEq)]
pub struct SequenceSetAside {
    /// "Luke's order", "Robertson's harmony (1922)".
    pub basis: String,
    pub why: String,
    /// Its events, by id, each before the next.
    pub events: Vec<u32>,
}

/// A feast or other mark of time an event of a sequence falls at.
#[derive(Clone, Debug, PartialEq)]
pub struct SequenceMilestone {
    pub event: u32,
    /// The feast as the app's moʿadim know it, `pesach` or `sukkot`, or
    /// empty for one they do not (Dedication, an unnamed feast).
    pub feast: String,
    /// "Passover", "A feast of the Jews".
    pub label: String,
    /// The verse saying so.
    pub book: u8,
    pub chapter: u8,
    pub verse: u8,
}

/// What kind of event an event of a sequence is, and where it happens.
#[derive(Clone, Debug, PartialEq)]
pub struct SequenceEventDetails {
    /// Named journey tracks physically present at the chief place.
    /// Empty means unassigned, not everyone mentioned in the passage.
    pub tracks: Vec<String>,
    pub event: u32,
    /// The chief first: `healing`, `exorcism`, `raising`, `sign`,
    /// `teaching`, `parable`, `journey`, `calling`, `encounter`, `conflict`,
    /// `revelation`, `feast` or `john-baptist`.
    pub kinds: Vec<String>,
    /// `north`, `galilee`, `east` (of the lake), `samaria`, `perea` or
    /// `judea`; empty where not given.
    pub region: String,
    /// The places it happens at, the chief first.
    pub places: Vec<SequencePlace>,
}

/// A place an event of a sequence happens at.
#[derive(Clone, Debug, PartialEq)]
pub struct SequencePlace {
    pub place: NameSummary,
    /// What it is called there: its name, or another (Cana for TIPNR's
    /// Kanah).
    pub label: String,
    /// Its likeliest location.
    pub location: PlaceLocation,
}

/// That one event of a sequence came before another, and what says so.
#[derive(Clone, Debug, PartialEq)]
pub struct SequenceEdge {
    pub before: u32,
    pub after: u32,
    /// A witness, "Mark's order", or a verse, "Matthew 14:13: …"; one or
    /// more.
    pub bases: Vec<String>,
}

/// Every place, and the regions they lie in.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Gazetteer {
    /// By name.
    pub places: Vec<PlaceEntry>,
    /// In the order of [`PLACE_REGIONS`].
    pub regions: Vec<PlaceRegion>,
}

/// The regions a gazetteer narrows to, by group, roughly from the land of
/// Israel outwards: those OpenBible.info draws with fair bounds. Left out are
/// the lands too vague to bound (Havilah, Gog, the East), and those whose
/// ground is an empire's (Persia's reaches Judea) or a desert's (Arabia).
pub const PLACE_REGIONS: &[(&str, &[&str])] = &[
    (
        "Land of Israel",
        &[
            "Galilee",
            "Samaria",
            "Judea",
            "Idumea",
            "Shephelah",
            "Philistia",
            "Negeb",
            "Gilead",
            "Bashan",
            "Decapolis",
        ],
    ),
    (
        "Neighbouring lands",
        &[
            "Phoenicia",
            "Lebanon",
            "Syria",
            "Ammon",
            "Moab",
            "Edom",
            "Arabah",
            "Zin",
            "Paran",
            "Midian",
        ],
    ),
    ("Egypt and Africa", &["Egypt", "Goshen", "Cush", "Libya"]),
    (
        "Mesopotamia and Persia",
        &[
            "Mesopotamia",
            "Assyria",
            "Shinar",
            "Chaldea",
            "Media",
            "Elam",
        ],
    ),
    (
        "Asia Minor",
        &[
            "Cilicia",
            "Cappadocia",
            "Pontus",
            "Galatia",
            "Lycaonia",
            "Pisidia",
            "Pamphylia",
            "Lycia",
            "Phrygia",
            "Asia",
            "Mysia",
            "Bithynia",
        ],
    ),
    (
        "Greece and Rome",
        &["Cyprus", "Macedonia", "Achaia", "Dalmatia", "Italy"],
    ),
];

/// One sense of a word.
#[derive(Clone, Debug, PartialEq)]
pub struct SenseSummary {
    pub id: u32,
    /// The sense's own gloss ("be dead"): the part after the word's gloss.
    /// Empty for a word with only one sense.
    pub meaning: String,
    /// Words of the text with this sense.
    pub occurrences: u32,
}

/// The sense a word has where it stands, among the senses of its word.
#[derive(Clone, Debug, PartialEq)]
pub struct WordSense {
    /// The word's Hebrew headword.
    pub word: String,
    /// `hebrew` or `aramaic`.
    pub language: String,
    /// The word's gloss ("to lie down"), whatever its sense.
    pub gloss: String,
    pub sense: SenseSummary,
    /// Every sense of the word, this one among them, most used first. Only
    /// this one for a word with one sense.
    pub senses: Vec<SenseSummary>,
}

/// Split a stored gloss into the word's gloss and the sense's: TBESH writes
/// the two as `to lie down: be dead`.
pub(crate) fn split_gloss(gloss: &str) -> (&str, &str) {
    match gloss.split_once(": ") {
        Some((word, sense)) => (word.trim(), sense.trim()),
        None => (gloss.trim(), ""),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_photo_is_fetched_at_a_width_commons_serves() {
        let image = |pattern: &str, width| PlaceImage {
            location: 0,
            role: PlaceImageRole::Photo,
            description: String::new(),
            page_url: String::new(),
            thumbnail_pattern: pattern.to_string(),
            width,
            height: 0,
            credit: String::new(),
            license: String::new(),
            placeholder: Vec::new(),
        };
        let wide = image(
            "https://upload.wikimedia.org/wikipedia/commons/thumb/4/4d/Tel_Malut.jpg/####px-Tel_Malut.jpg",
            4160,
        );
        assert_eq!(
            wide.thumbnail_url(400).as_deref(),
            Some(
                "https://upload.wikimedia.org/wikipedia/commons/thumb/4/4d/Tel_Malut.jpg/500px-Tel_Malut.jpg"
            )
        );
        // Wider than Commons' widest thumbnail, or than the original: the
        // original.
        let original = "https://upload.wikimedia.org/wikipedia/commons/4/4d/Tel_Malut.jpg";
        assert_eq!(wide.thumbnail_url(4000).as_deref(), Some(original));
        let narrow = image(&wide.thumbnail_pattern, 400);
        assert_eq!(
            narrow.thumbnail_url(330).as_deref(),
            Some(
                "https://upload.wikimedia.org/wikipedia/commons/thumb/4/4d/Tel_Malut.jpg/330px-Tel_Malut.jpg"
            )
        );
        assert_eq!(narrow.thumbnail_url(500).as_deref(), Some(original));
        assert_eq!(image("", 0).thumbnail_url(500), None);
    }

    #[test]
    fn splits_word_and_sense_glosses() {
        assert_eq!(
            split_gloss("to lie down: be dead"),
            ("to lie down", "be dead")
        );
        assert_eq!(split_gloss("to create"), ("to create", ""));
        assert_eq!(
            split_gloss("land: country/planet"),
            ("land", "country/planet")
        );
    }

    #[test]
    fn place_shapes_round_trip() {
        let area = PlaceShape::Area(vec![
            vec![[35.1, 31.2], [35.3, 31.2], [35.2, 31.4]],
            vec![[34.0, 30.0], [34.1, 30.0], [34.0, 30.1]],
        ]);
        assert_eq!(
            area.encode(),
            "area:35.1,31.2;35.3,31.2;35.2,31.4|34,30;34.1,30;34,30.1"
        );
        assert_eq!(PlaceShape::decode(&area.encode()), Some(area));
        let line = PlaceShape::Line(vec![vec![[35.612345678, 32.7], [35.5, 31.8]]]);
        assert_eq!(line.encode(), "line:35.61235,32.7;35.5,31.8");
        assert_eq!(PlaceShape::decode(""), None);
        assert_eq!(PlaceShape::decode("circle:1,2"), None);
        assert_eq!(PlaceShape::decode("line:1,x"), None);
    }

    #[test]
    fn an_area_holds_the_points_within_it() {
        // A square with a second, separate square.
        let area = PlaceShape::Area(vec![
            vec![[35.0, 31.0], [36.0, 31.0], [36.0, 32.0], [35.0, 32.0]],
            vec![[40.0, 30.0], [41.0, 30.0], [41.0, 31.0], [40.0, 31.0]],
        ]);
        assert!(area.contains(35.5, 31.5));
        assert!(area.contains(40.5, 30.5));
        assert!(!area.contains(37.0, 31.5));
        assert!(!area.contains(35.5, 32.5));
        let line = PlaceShape::Line(vec![vec![[35.0, 31.0], [36.0, 32.0]]]);
        assert!(!line.contains(35.5, 31.5));
    }
}
