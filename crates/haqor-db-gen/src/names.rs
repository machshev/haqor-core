//! Import people and places from STEP Bible and locations from OpenBible.info.
//! TAHOT words link the corpus to TIPNR records.
//!
//! - `word_name` links a word to the person or place (`name_entity`) it
//!   names, so a reader can tell which Zechariah a verse means. The record's
//!   name forms, family and other links, and positions on a map
//!   (`name_location`, OpenBible.info's, or TIPNR's where it has none, or
//!   Haqor's own where `data/place_overrides.json` gives them) come with it.
//!
//! Word senses come from Haqor articles and reviewed verse annotations.
//!
//! Nothing is keyed by Strong's numbers: ids are the prepared files' own.

use std::collections::{HashMap, HashSet};
use std::path::Path;

use anyhow::{Context, Result, bail};
use haqor_core::names::PlaceShape;
use log::info;
use rusqlite::{Connection, OptionalExtension, params};
use serde_json::Value;

use crate::geocoding::{Location, Place};
use crate::stepbible::PREPARED_NAMES;

pub const SCHEMA: &str = "
DROP TABLE IF EXISTS name_entity;
DROP TABLE IF EXISTS name_form;
DROP TABLE IF EXISTS name_link;
DROP TABLE IF EXISTS name_other;
DROP TABLE IF EXISTS name_location;
DROP TABLE IF EXISTS name_image;
DROP TABLE IF EXISTS word_name;
DROP TABLE IF EXISTS name_verse;
DROP TABLE IF EXISTS sense;
DROP TABLE IF EXISTS surface_sense;
DROP TABLE IF EXISTS word_sense;

-- A person, place or other named thing (TIPNR). `key` is Haqor's key of it,
-- which anything kept outside the database names it by (see
-- haqor_core::name_keys); `entity_id` is this build's own, and may change
-- with the next. `kind` is person, place or other; `category` TIPNR's finer type (Male, Female, Group, Place,
-- Title, …), or Haqor's God (Yahweh alone), False god, Angel and Animal; `description` a few words saying who or what it is;
-- `summary` what the text says of it, a line a sentence; `origin` a
-- person's tribe or nation, a place's region. `occurrences` counts the Old
-- Testament words naming it (the New Testament's are in `name_verse`).
CREATE TABLE name_entity(
    entity_id   INTEGER PRIMARY KEY,
    key         TEXT    NOT NULL UNIQUE,
    name        TEXT    NOT NULL,
    kind        TEXT    NOT NULL,
    category    TEXT    NOT NULL,
    description TEXT    NOT NULL,
    summary     TEXT    NOT NULL,
    origin      TEXT    NOT NULL,
    occurrences INTEGER NOT NULL
);

-- The Hebrew forms of its name, with the English names translations give
-- each (`; ` between them) and TIPNR's word for the form (Named, Spelled,
-- Aramaic, Group, …).
CREATE TABLE name_form(
    entity_id    INTEGER NOT NULL,
    ord          INTEGER NOT NULL,
    hebrew       TEXT    NOT NULL,
    english      TEXT    NOT NULL,
    significance TEXT    NOT NULL,
    PRIMARY KEY(entity_id, ord)
) WITHOUT ROWID;

-- Links to other records: father, mother, sibling, partner, child, founder,
-- inhabitant. `flag` is TIPNR's: a (an ancestor rather than a parent), d (a
-- people descended from them), f (a founder), ? (uncertain), or empty; or
-- Haqor's m (a maker rather than a parent: Adam, \"of God\") and s (a father
-- \"as was supposed\": Joseph).
CREATE TABLE name_link(
    entity_id INTEGER NOT NULL,
    ord       INTEGER NOT NULL,
    relation  TEXT    NOT NULL,
    other_id  INTEGER NOT NULL,
    flag      TEXT    NOT NULL,
    PRIMARY KEY(entity_id, ord)
) WITHOUT ROWID;

-- The other names a person or thing goes by. `kind` is earlier (a name
-- borne before the record's own: Abram), later (one taken after it), also
-- (another name borne beside it: Jedidiah), spelling (the same name
-- written otherwise: Cainan) or perhaps (the name of one who may be the same
-- person: Sheshbazzar); `note` says where the text gives it, and is never
-- empty.
CREATE TABLE name_other(
    entity_id INTEGER NOT NULL,
    ord       INTEGER NOT NULL,
    name      TEXT    NOT NULL,
    kind      TEXT    NOT NULL,
    note      TEXT    NOT NULL,
    PRIMARY KEY(entity_id, ord)
) WITHOUT ROWID;

-- Where a place may have been, the likeliest first. `confidence` is
-- OpenBible.info's current score for the identification, 0 to 1000; NULL for
-- TIPNR's own position, used where OpenBible has none. `kind` is the kind of
-- place (settlement, river, region, …), `label` the modern location it is
-- identified with and `shape` the ground it covers or the course it runs
-- (haqor_core::names::PlaceShape::encode), empty for a point. `estimated` is 1
-- for Haqor's own estimate of a site no one has found, placed between the
-- places either side of it on its journey.
CREATE TABLE name_location(
    entity_id  INTEGER NOT NULL,
    ord        INTEGER NOT NULL,
    latitude   REAL    NOT NULL,
    longitude  REAL    NOT NULL,
    confidence INTEGER,
    kind       TEXT    NOT NULL,
    label      TEXT    NOT NULL,
    shape      TEXT    NOT NULL DEFAULT '',
    estimated  INTEGER NOT NULL DEFAULT 0,
    PRIMARY KEY(entity_id, ord)
) WITHOUT ROWID;

-- Photographs of the modern locations a place is identified with, and links
-- to views of them on Google Maps (OpenBible.info's; the photographs on
-- Wikimedia Commons, each under its own licence). `location` is the
-- name_location `ord` it shows; `role` photo or view; `thumbnail_url` the
-- Commons thumbnail URL with `####` for its width, empty for a view;
-- `width` and `height` the original's; `license` OpenBible's code for its
-- licence (CC-BY-SA-4.0, PD, GFDL, …); `placeholder` up to three colours to
-- stand in for it while it loads.
CREATE TABLE name_image(
    entity_id     INTEGER NOT NULL,
    ord           INTEGER NOT NULL,
    location      INTEGER NOT NULL,
    role          TEXT    NOT NULL,
    description   TEXT    NOT NULL,
    page_url      TEXT    NOT NULL,
    thumbnail_url TEXT    NOT NULL,
    width         INTEGER NOT NULL,
    height        INTEGER NOT NULL,
    credit        TEXT    NOT NULL,
    license       TEXT    NOT NULL,
    placeholder   TEXT    NOT NULL,
    PRIMARY KEY(entity_id, ord)
) WITHOUT ROWID;

CREATE TABLE word_name(
    ref       INTEGER NOT NULL,
    position  INTEGER NOT NULL,
    entity_id INTEGER NOT NULL,
    PRIMARY KEY(ref, position)
) WITHOUT ROWID;

-- The New Testament verses naming a person, place or other named thing, as
-- TIPNR lists them. Haqor's New Testament is the Peshitta, which STEP Bible
-- does not tag word by word: `word_name` has the words the review's name
-- articles settle (see name_words.rs), and of the rest only the verse is
-- known. `words` counts those TIPNR lists in it, none where only the Peshitta
-- names it there.
CREATE TABLE name_verse(
    entity_id INTEGER NOT NULL,
    ref       INTEGER NOT NULL,
    words     INTEGER NOT NULL,
    PRIMARY KEY(entity_id, ref)
) WITHOUT ROWID;
CREATE INDEX idx_name_verse_ref ON name_verse(ref);

-- A reviewed Haqor sense: `lexeme_id` gathers the senses of one word,
-- `word` is its Hebrew headword, `language` hebrew or aramaic, and `gloss`
-- the word's gloss then the sense's, after a colon where the word has
-- several (\"to lie down: be dead\"). `occurrences` counts the corpus's
-- words with the sense.
CREATE TABLE sense(
    sense_id    INTEGER PRIMARY KEY,
    lexeme_id   INTEGER NOT NULL,
    word        TEXT    NOT NULL,
    language    TEXT    NOT NULL,
    gloss       TEXT    NOT NULL,
    occurrences INTEGER NOT NULL
);

CREATE TABLE surface_sense(
    surface_id INTEGER PRIMARY KEY,
    sense_id   INTEGER NOT NULL
);

CREATE TABLE word_sense(
    ref      INTEGER NOT NULL,
    position INTEGER NOT NULL,
    sense_id INTEGER NOT NULL,
    PRIMARY KEY(ref, position)
) WITHOUT ROWID;
";

const INDEXES: &str = "
CREATE INDEX idx_word_name_entity ON word_name(entity_id, ref);
CREATE INDEX idx_name_link_other ON name_link(other_id);
CREATE INDEX idx_name_other_name ON name_other(name COLLATE NOCASE);
CREATE INDEX idx_name_entity_name ON name_entity(name COLLATE NOCASE);
CREATE INDEX idx_sense_lexeme ON sense(lexeme_id);
CREATE INDEX idx_surface_sense_sense ON surface_sense(sense_id);
CREATE INDEX idx_word_sense_sense ON word_sense(sense_id);
";

/// What an import wrote, for the log and the tests.
#[derive(Debug, Default)]
pub struct NamesSummary {
    pub entities: usize,
    /// Words of the corpus naming a person, place or other named thing.
    pub name_words: usize,
    /// New Testament verses naming one, a row per verse and thing named, and
    /// the references TIPNR gives that the Peshitta has no verse for.
    pub name_verses: usize,
    pub unplaced_verses: usize,
    /// Places with a position, and of those, how many from OpenBible.info and
    /// how many from Haqor's own identifications.
    pub located: usize,
    pub geocoded: usize,
    pub overridden: usize,
    /// Places with a photograph or a view of where they may have been.
    pub pictured: usize,
    pub senses: usize,
    /// Reviewed occurrences with an explicit Haqor sense.
    pub sense_words: usize,
    pub surface_senses: usize,
    pub word_senses: usize,
    /// Haqor's journeys, and the stops on them.
    pub journeys: usize,
    pub journey_stops: usize,
    /// The events of the Bible, and the people and places taking part.
    pub events: crate::events::EventsSummary,
    /// The sequences ordering the events.
    pub sequences: crate::sequences::SequencesSummary,
}

fn text(value: &Value, key: &str) -> String {
    value[key].as_str().unwrap_or_default().to_string()
}

/// The file of Haqor's own place identifications, in the data directory
/// (see `data/PLACE_OVERRIDES.md`).
pub const PLACE_OVERRIDES: &str = "place_overrides.json";

/// A position Haqor gives a place.
struct OverrideLocation {
    latitude: f64,
    longitude: f64,
    kind: String,
    label: String,
    /// Only Haqor's estimate of a site no one has found.
    estimated: bool,
    /// The course or ground it covers, encoded as [`PlaceShape::encode`];
    /// empty for a point.
    shape: String,
    /// The OpenBible.info site (its modern id) whose photographs it keeps.
    photos: String,
}

/// Haqor's own identifications of places, which replace OpenBible.info's:
/// each TIPNR key's locations, likeliest first, with the record name the
/// entry was written for.
struct PlaceOverrides(HashMap<String, (String, Vec<OverrideLocation>)>);

impl PlaceOverrides {
    fn read(path: &Path) -> Result<Self> {
        let json: Value = serde_json::from_str(
            &std::fs::read_to_string(path)
                .with_context(|| format!("reading {}", path.display()))?,
        )
        .with_context(|| format!("parsing {}", path.display()))?;
        let mut out = HashMap::new();
        for entry in json["places"].as_array().into_iter().flatten() {
            let key = text(entry, "key");
            let mut locations = Vec::new();
            for l in entry["locations"].as_array().into_iter().flatten() {
                let (Some(latitude), Some(longitude)) =
                    (l["latitude"].as_f64(), l["longitude"].as_f64())
                else {
                    bail!(
                        "a location of {key} in {} without a position",
                        path.display()
                    );
                };
                let shape = text(l, "shape");
                if !shape.is_empty() && PlaceShape::decode(&shape).is_none() {
                    bail!(
                        "a location of {key} in {} with an unreadable shape",
                        path.display()
                    );
                }
                locations.push(OverrideLocation {
                    latitude,
                    longitude,
                    kind: text(l, "kind"),
                    label: text(l, "label"),
                    estimated: l["estimated"].as_bool().unwrap_or_default(),
                    shape,
                    photos: text(l, "photos"),
                });
            }
            if key.is_empty() || locations.is_empty() {
                bail!(
                    "an entry of {} without a key or locations: {entry}",
                    path.display()
                );
            }
            if out
                .insert(key.clone(), (text(entry, "name"), locations))
                .is_some()
            {
                bail!("{key} twice in {}", path.display());
            }
        }
        Ok(Self(out))
    }
}

/// A place Haqor splits off a TIPNR record: the words of the record `from` in
/// the verses `refs` (packed) name the new record `to` instead.
struct Split {
    from: u32,
    to: u32,
    key: String,
    refs: HashSet<i64>,
}

/// A word an added place names: in the verse `reference` (packed), every word
/// whose consonants are `cons`.
struct AddedWord {
    to: u32,
    key: String,
    reference: i64,
    cons: String,
}

/// Amend TIPNR's records as `place_overrides.json` says: a place entry's
/// `summary` replaces its record's, and each of `splits` adds a new record to
/// `records`, taking the forms it names from the record it is split from, both
/// with the summaries the entry gives; each of `added` adds a record of its own,
/// with the words it names.
fn amend_records(path: &Path, records: &mut Vec<Value>) -> Result<(Vec<Split>, Vec<AddedWord>)> {
    let json: Value = serde_json::from_str(
        &std::fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?,
    )
    .with_context(|| format!("parsing {}", path.display()))?;
    for entry in json["places"].as_array().into_iter().flatten() {
        if let Some(summary) = entry["summary"].as_str() {
            // The entry's key and name are checked when it is placed.
            if let Some(record) = records.iter_mut().find(|r| r["key"] == entry["key"]) {
                record["summary"] = summary.into();
            }
        }
    }
    let mut splits = Vec::new();
    for entry in json["splits"].as_array().into_iter().flatten() {
        let (from, key, name) = (text(entry, "from"), text(entry, "key"), text(entry, "name"));
        let id = entry["id"]
            .as_u64()
            .with_context(|| format!("the split {key} in {} without an id", path.display()))?
            as u32;
        if records
            .iter()
            .any(|r| r["id"].as_u64() == Some(id.into()) || text(r, "key") == key)
        {
            bail!(
                "the split {key} in {} takes an id or key in use",
                path.display()
            );
        }
        let Some(source) = records.iter_mut().find(|r| text(r, "key") == from) else {
            bail!(
                "{} splits {from}, which no TIPNR record has",
                path.display()
            );
        };
        if text(source, "name") != text(entry, "from_name") || text(source, "kind") != "place" {
            bail!(
                "{} splits {from} as the place {}, but TIPNR's record is {}",
                path.display(),
                text(entry, "from_name"),
                text(source, "name")
            );
        }
        let mut moved = Vec::new();
        for form in entry["forms"].as_array().into_iter().flatten() {
            let form = form.as_str().unwrap_or_default();
            let forms = source["forms"]
                .as_array_mut()
                .context("a record without forms")?;
            let Some(at) = forms.iter().position(|f| f["english"][0] == form) else {
                bail!(
                    "{} moves the form {form} of {from}, which it lacks",
                    path.display()
                );
            };
            moved.push(forms.remove(at));
        }
        source["summary"] = entry["from_summary"].clone();
        let mut refs = HashSet::new();
        for reference in entry["refs"].as_array().into_iter().flatten() {
            let reference = reference.as_str().unwrap_or_default();
            let Some((book, chapter, verse)) = crate::journeys::parse_ref(reference) else {
                bail!(
                    "{key} in {} has an unreadable verse {reference:?}",
                    path.display()
                );
            };
            refs.insert(crate::runtime_db::pack_ref(
                book.into(),
                chapter.into(),
                verse.into(),
            ));
        }
        splits.push(Split {
            from: source["id"].as_u64().context("a record without an id")? as u32,
            to: id,
            key: key.clone(),
            refs,
        });
        records.push(serde_json::json!({
            "category": "Place",
            "coordinates": null,
            "description": "",
            "forms": moved,
            "id": id,
            "key": key,
            "kind": "place",
            "links": [],
            "name": name,
            "openbible": text(entry, "openbible"),
            "origin": "",
            "summary": text(entry, "summary"),
        }));
    }
    // Unnamed narrative sites have no TIPNR record to split. Keep these
    // editorial map anchors separate from names actually tagged in the text,
    // but for the words an entry names itself. An entry `identified` is a site
    // Haqor identifies, at a known point; any other is an estimate.
    let mut added_words = Vec::new();
    for entry in json["added"].as_array().into_iter().flatten() {
        let (key, name, summary) = (
            text(entry, "key"),
            text(entry, "name"),
            text(entry, "summary"),
        );
        let id = entry["id"]
            .as_u64()
            .filter(|id| (10001..=u32::MAX as u64).contains(id))
            .with_context(|| format!("added place {key} needs an id from 10001"))?;
        let reference = key.split_once('@').map(|(_, reference)| reference);
        if name.trim().is_empty()
            || summary.trim().is_empty()
            || reference.and_then(crate::journeys::parse_ref).is_none()
        {
            bail!("added place {key} needs a name, summary and reference key");
        }
        if records
            .iter()
            .any(|r| r["id"].as_u64() == Some(id) || text(r, "key") == key)
        {
            bail!("added place {key} takes an id or key in use");
        }
        let location = json["places"]
            .as_array()
            .into_iter()
            .flatten()
            .find(|p| text(p, "key") == key && text(p, "name") == name)
            .context(format!(
                "added place {key} needs a matching estimated location"
            ))?;
        let locations = location["locations"]
            .as_array()
            .filter(|locations| !locations.is_empty())
            .context(format!("added place {key} needs an estimated location"))?;
        let identified = entry["identified"].as_bool().unwrap_or_default();
        if locations.iter().any(|l| {
            (!identified && l["estimated"].as_bool() != Some(true))
                || !l["latitude"]
                    .as_f64()
                    .is_some_and(|v| (-90.0..=90.0).contains(&v))
                || !l["longitude"]
                    .as_f64()
                    .is_some_and(|v| (-180.0..=180.0).contains(&v))
        }) {
            bail!("added place {key} needs valid coordinates marked estimated");
        }
        for word in entry["words"].as_array().into_iter().flatten() {
            let (verse, cons) = (text(word, "ref"), text(word, "cons"));
            let Some((book, chapter, verse)) = crate::journeys::parse_ref(&verse) else {
                bail!("added place {key} names a word in an unreadable verse {verse:?}");
            };
            if cons.is_empty() {
                bail!("added place {key} names a word without its consonants");
            }
            added_words.push(AddedWord {
                to: id as u32,
                key: key.clone(),
                reference: crate::runtime_db::pack_ref(book.into(), chapter.into(), verse.into()),
                cons,
            });
        }
        let (description, origin) = if identified {
            ("Identified narrative site", "Haqor identification")
        } else {
            ("Estimated narrative site", "Haqor estimate")
        };
        // A place that is no narrative site says what it is: a people's land,
        // a mine.
        let description = match entry["description"].as_str() {
            Some(own) if own.trim().is_empty() => {
                bail!("added place {key} has an empty description")
            }
            Some(own) => own,
            None => description,
        };
        records.push(serde_json::json!({
            "category": "Place", "coordinates": null,
            "description": description, "forms": [],
            "id": id, "key": key, "kind": "place", "links": [],
            "name": name, "openbible": "", "origin": origin,
            "summary": summary,
        }));
    }
    Ok((splits, added_words))
}

/// Tie lands to the peoples whose they are, as `place_overrides.json`'s
/// `lands` say. Each names a place record (`key`, with its `name`) and the
/// person records, by key, it is named for (`founders`) or whose people
/// lived there (`inhabitants`): the place gains a `founder` or `inhabitant`
/// link to each, and a founder a `child` link flagged `f` to the place, as
/// TIPNR links Cyprus and the Kittim. Run after the people are amended, so
/// that an entry replacing a person's links does not drop the land. Returns
/// how many links it adds.
fn link_lands(path: &Path, records: &mut [Value]) -> Result<usize> {
    let json: Value = serde_json::from_str(
        &std::fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?,
    )
    .with_context(|| format!("parsing {}", path.display()))?;
    let at = |key: &str, records: &[Value]| records.iter().position(|r| text(r, "key") == key);
    let mut added = 0;
    let mut seen = HashSet::new();
    for entry in json["lands"].as_array().into_iter().flatten() {
        let key = text(entry, "key");
        if !seen.insert(key.clone()) {
            bail!("the land {key} twice in {}", path.display());
        }
        let place = at(&key, records)
            .filter(|&i| records[i]["kind"] == "place" && records[i]["name"] == entry["name"])
            .with_context(|| {
                format!(
                    "{} has the land {key} ({}), which no place record is",
                    path.display(),
                    entry["name"]
                )
            })?;
        let mut linked = false;
        for (field, relation) in [("founders", "founder"), ("inhabitants", "inhabitant")] {
            for person in entry[field].as_array().into_iter().flatten() {
                let person = person.as_str().unwrap_or_default();
                let other = at(person, records)
                    .filter(|&i| records[i]["kind"] != "place")
                    .with_context(|| {
                        format!(
                            "the land {key} in {} names {person:?}, no person's record",
                            path.display()
                        )
                    })?;
                let (place_id, person_id) =
                    (records[place]["id"].clone(), records[other]["id"].clone());
                let mut links = vec![(place, serde_json::json!([relation, person_id, ""]))];
                // The person points back: a founder as TIPNR has it (the land a
                // child, flagged `f`), an inhabitant by a link of Haqor's own.
                links.push((
                    other,
                    if relation == "founder" {
                        serde_json::json!(["child", place_id, "f"])
                    } else {
                        serde_json::json!(["land", place_id, ""])
                    },
                ));
                for (from, link) in links {
                    let of = records[from]["links"]
                        .as_array_mut()
                        .context("a record without links")?;
                    if !of.iter().any(|l| l[0] == link[0] && l[1] == link[1]) {
                        of.push(link);
                        added += 1;
                    }
                }
                linked = true;
            }
        }
        if !linked {
            bail!("the land {key} in {} names no people", path.display());
        }
    }
    Ok(added)
}

/// The OpenBible place a TIPNR place record is: the one of the OpenBible name
/// the record gives, or else of those OpenBible links to the record, the one
/// of the record's own name, or the one identified most confidently. Several
/// of OpenBible's places can link to one record (Ephrath and Bethlehem 3 both
/// to Bethlehem of Judah), so their positions are not pooled: one may be
/// another place of the same name.
fn place_of<'a>(record: &Value, places: &'a [Place], keys: &HashSet<String>) -> Option<&'a Place> {
    let openbible = text(record, "openbible");
    if !openbible.is_empty()
        && let Some(place) = places.iter().find(|p| p.name == openbible)
    {
        return Some(place);
    }
    // OpenBible links its places to TIPNR's keys.
    let key = record["tipnr"]
        .as_str()
        .map_or_else(|| text(record, "key"), str::to_owned);
    let name = text(record, "name");
    let linked: Vec<&Place> = places.iter().filter(|p| p.keys.contains(&key)).collect();
    linked
        .iter()
        .find(|p| p.name == name)
        .or_else(|| linked.iter().max_by_key(|p| p.locations[0].confidence))
        .copied()
        .or_else(|| renumbered(&openbible, &key, places, keys))
}

/// The place OpenBible has numbered since TIPNR named it (`Moab` is now
/// `Moab 1`, the land, and `Moab 2`, its plains) and links to an older key of
/// the record (`Moab@Gen.36.35` for `Moab@Gen.19.37b`): the one numbered
/// place linked to a key of the record's own name that is no TIPNR record's
/// now (of `keys`). `Meribah 2` is linked to `Meribah@Exo.17.7`, a record of
/// its own, so it is not taken for `Meribah@Num.20.13`.
fn renumbered<'a>(
    openbible: &str,
    key: &str,
    places: &'a [Place],
    keys: &HashSet<String>,
) -> Option<&'a Place> {
    let (stem, _) = key.split_once('@')?;
    if openbible.is_empty() {
        return None;
    }
    let mut candidates = places.iter().filter(|p| {
        p.name
            .strip_prefix(openbible)
            .and_then(|rest| rest.strip_prefix(' '))
            .is_some_and(|n| n.parse::<u32>().is_ok())
            && p.keys
                .iter()
                .any(|k| !keys.contains(k) && k.split_once('@').is_some_and(|(s, _)| s == stem))
    });
    let place = candidates.next()?;
    candidates.next().is_none().then_some(place)
}

/// A place's locations without repeats: identifications differing only in
/// the modern name they give keep the first, most confident, of a position.
fn distinct(locations: &[Location]) -> Vec<&Location> {
    let mut out: Vec<&Location> = Vec::new();
    for location in locations {
        let same = |l: &&Location| {
            (l.latitude - location.latitude).abs() < 1e-6
                && (l.longitude - location.longitude).abs() < 1e-6
        };
        if !out.iter().any(same) {
            out.push(location);
        }
    }
    out
}

/// Rebuild the name and sense tables of a runtime database in place from the
/// prepared files in `src_texts`, placing the places `place_overrides` names
/// where it says, the people `person_overrides` describes as it says, the
/// journeys of `journeys` through them, and the events of
/// the Bible, corrected by `event_overrides`, with the people and places
/// taking part, and the sequences of `event_sequences` ordering them.
pub fn build_names(
    db: &Connection,
    src_texts: &Path,
    name_keys: &Path,
    place_overrides: &Path,
    person_overrides: &Path,
    journeys: &Path,
    event_overrides: &Path,
    event_sequences: &Path,
) -> Result<NamesSummary> {
    let dir = crate::stepbible::source_dir(src_texts);
    let read = |name: &str| {
        let path = dir.join(name);
        std::fs::read_to_string(&path).with_context(|| {
            format!(
                "reading {} (run scripts/fetch-stepbible-data.sh)",
                path.display()
            )
        })
    };
    let mut records: Vec<Value> = read(PREPARED_NAMES)?
        .lines()
        .map(serde_json::from_str)
        .collect::<serde_json::Result<_>>()
        .context("reading the prepared TIPNR records")?;
    // Haqor's keys for TIPNR's records, which everything Haqor writes names
    // them by; TIPNR's stay as `tipnr`, for the sources keyed by them.
    haqor_core::name_keys::NameKeys::read(name_keys)?
        .rekey(&mut records)
        .with_context(|| format!("keying TIPNR's records by {}", name_keys.display()))?;
    // The other names TIPNR's own records give, before Haqor amends them.
    for record in &mut records {
        if record["kind"] != "place" {
            record["other_names"] = crate::other_names::derive(record).into();
        }
    }
    let (splits, added_words) = amend_records(place_overrides, &mut records)?;
    let (amended, retags, dropped) =
        crate::person_overrides::amend(person_overrides, &mut records)?;
    let founders = link_lands(place_overrides, &mut records)?;
    // No other name is taken from TIPNR unread: each says where the text
    // gives it.
    for record in &records {
        for other in record["other_names"].as_array().into_iter().flatten() {
            if other["note"].as_str().unwrap_or_default().trim().is_empty() {
                bail!(
                    "{} ({}) has the other name {} with no note of where the text gives it: \
                     give its names in {}",
                    text(record, "key"),
                    text(record, "name"),
                    other["name"],
                    person_overrides.display()
                );
            }
        }
    }
    info!(
        "Amended {amended} people as {} says",
        person_overrides.display()
    );
    info!("Linked lands and their peoples by {founders} links");
    let reviewed = haqor_core::reviewed_names::ReviewedNames::read(src_texts)?;
    crate::reviewed_names::extend(&mut records, &reviewed)?;
    crate::tagged_words::extend(&mut records, &crate::tagged_words::read(src_texts)?)?;
    let places = crate::geocoding::read_prepared(src_texts)?;
    let images = crate::geocoding::read_images(src_texts)?;
    // TIPNR's keys, which OpenBible links its places to.
    let keys: HashSet<String> = records
        .iter()
        .map(|r| {
            r["tipnr"]
                .as_str()
                .map_or_else(|| text(r, "key"), str::to_owned)
        })
        .collect();
    let mut overrides = PlaceOverrides::read(place_overrides)?.0;
    let tags = crate::stepbible::align_tags(&dir, db)?;

    let tx = db.unchecked_transaction()?;
    tx.execute_batch(SCHEMA)?;
    let mut summary = NamesSummary::default();

    // Which words name what, and how many name each.
    let mut occurrences: HashMap<u32, i64> = HashMap::new();
    {
        let mut insert =
            tx.prepare("INSERT INTO word_name(ref, position, entity_id) VALUES (?1, ?2, ?3)")?;
        let mut split_verses: HashMap<u32, HashSet<i64>> = HashMap::new();
        let mut retagged: HashSet<(u32, i64)> = HashSet::new();
        for (reference, position, tag) in &tags {
            if let Some(mut entity) = tag.name {
                if let Some(retag) = retags
                    .iter()
                    .find(|r| r.from == entity && r.refs.contains(reference))
                {
                    retagged.insert((retag.from, *reference));
                    match retag.to {
                        Some(to) => entity = to,
                        None => continue,
                    }
                }
                // A dropped record is no one: a word naming it would name
                // nothing.
                if let Some(gone) = dropped.iter().find(|d| d.id == entity) {
                    bail!(
                        "{} drops {}, which a word of verse {reference} is tagged as: \
                         retag it first",
                        person_overrides.display(),
                        gone.key
                    );
                }
                if let Some(split) = splits
                    .iter()
                    .find(|s| s.from == entity && s.refs.contains(reference))
                {
                    entity = split.to;
                    split_verses.entry(entity).or_default().insert(*reference);
                }
                insert.execute(params![reference, position, entity])?;
                *occurrences.entry(entity).or_default() += 1;
                summary.name_words += 1;
            }
        }
        // The words the added places name: each must be found, and name no
        // other.
        let mut words_of = tx.prepare(
            "SELECT w.position FROM word w JOIN surface s USING(surface_id) \
             WHERE w.ref = ?1 AND s.cons = ?2",
        )?;
        let mut named =
            tx.prepare("SELECT entity_id FROM word_name WHERE ref = ?1 AND position = ?2")?;
        for word in &added_words {
            let positions: Vec<i64> = words_of
                .query_map(params![word.reference, word.cons], |row| row.get(0))?
                .collect::<rusqlite::Result<_>>()?;
            if positions.is_empty() {
                bail!(
                    "{} names {} in a verse with no such word",
                    word.key,
                    word.cons
                );
            }
            for position in positions {
                if let Some(other) = named
                    .query_row(params![word.reference, position], |row| {
                        row.get::<_, i64>(0)
                    })
                    .optional()?
                {
                    bail!(
                        "{} names {}, a word already naming {other}",
                        word.key,
                        word.cons
                    );
                }
                insert.execute(params![word.reference, position, word.to])?;
                *occurrences.entry(word.to).or_default() += 1;
                summary.name_words += 1;
            }
        }
        // The New Testament's verses, which a split divides as it does the
        // Old Testament's words. A verse the Peshitta numbers otherwise, or
        // lacks, is left out.
        let mut verse_exists = tx.prepare("SELECT 1 FROM verse WHERE ref = ?1")?;
        let mut new_testament: HashMap<(u32, i64), i64> = HashMap::new();
        for record in &records {
            let Some(from) = record["id"].as_u64() else {
                continue;
            };
            for reference in record["new_testament"]
                .as_array()
                .into_iter()
                .flatten()
                .filter_map(Value::as_str)
            {
                let Some((book, chapter, verse)) =
                    crate::journeys::parse_ref(reference).filter(|&(book, _, _)| book >= 40)
                else {
                    continue;
                };
                let reference =
                    crate::runtime_db::pack_ref(book.into(), chapter.into(), verse.into());
                if !verse_exists.exists([reference])? {
                    summary.unplaced_verses += 1;
                    continue;
                }
                let mut entity = from as u32;
                if let Some(retag) = retags
                    .iter()
                    .find(|r| r.from == entity && r.refs.contains(&reference))
                {
                    retagged.insert((retag.from, reference));
                    match retag.to {
                        Some(to) => entity = to,
                        None => continue,
                    }
                }
                if let Some(split) = splits
                    .iter()
                    .find(|s| s.from == entity && s.refs.contains(&reference))
                {
                    entity = split.to;
                    split_verses.entry(entity).or_default().insert(reference);
                }
                *new_testament.entry((entity, reference)).or_default() += 1;
            }
        }
        let mut insert =
            tx.prepare("INSERT INTO name_verse(entity_id, ref, words) VALUES (?1, ?2, ?3)")?;
        for ((entity, reference), words) in &new_testament {
            insert.execute(params![entity, reference, words])?;
        }
        summary.name_verses = new_testament.len();
        for retag in &retags {
            if let Some(reference) = retag
                .refs
                .iter()
                .find(|&&reference| !retagged.contains(&(retag.from, reference)))
            {
                bail!(
                    "the retag of {} names a verse ({reference}) with no word of that record",
                    retag.key
                );
            }
        }
        // Each verse a split names must have a word it takes: a misnumbered
        // verse would otherwise split nothing, silently.
        for split in &splits {
            let verses = split_verses.get(&split.to).map_or(0, HashSet::len);
            if verses < split.refs.len() {
                bail!(
                    "{} takes words in {verses} of its {} verses: the others name no word \
                     of the record it splits",
                    split.key,
                    split.refs.len()
                );
            }
        }
    }

    {
        let mut entity = tx.prepare(
            "INSERT INTO name_entity(entity_id, key, name, kind, category, description, \
             summary, origin, occurrences) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        )?;
        let mut form = tx.prepare(
            "INSERT INTO name_form(entity_id, ord, hebrew, english, significance) \
             VALUES (?1, ?2, ?3, ?4, ?5)",
        )?;
        let mut link = tx.prepare(
            "INSERT INTO name_link(entity_id, ord, relation, other_id, flag) \
             VALUES (?1, ?2, ?3, ?4, ?5)",
        )?;
        let mut other_name = tx.prepare(
            "INSERT INTO name_other(entity_id, ord, name, kind, note) VALUES (?1, ?2, ?3, ?4, ?5)",
        )?;
        let mut location = tx.prepare(
            "INSERT INTO name_location(entity_id, ord, latitude, longitude, confidence, kind, \
             label, shape, estimated) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
        )?;
        let mut image = tx.prepare(
            "INSERT INTO name_image(entity_id, ord, location, role, description, page_url, \
             thumbnail_url, width, height, credit, license, placeholder) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
        )?;
        for record in &records {
            let id = record["id"]
                .as_u64()
                .context("a TIPNR record without an id")? as u32;
            // TIPNR calls Yahweh "LORD", as the English Bibles it follows do.
            let english = |key: &str| crate::tsk::name_the_lord(&text(record, key));
            entity.execute(params![
                id,
                text(record, "key"),
                english("name"),
                text(record, "kind"),
                text(record, "category"),
                english("description"),
                english("summary"),
                text(record, "origin"),
                occurrences.get(&id).copied().unwrap_or_default(),
            ])?;
            for (ord, f) in record["forms"].as_array().into_iter().flatten().enumerate() {
                let mut english: Vec<String> = Vec::new();
                for name in f["english"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .filter_map(Value::as_str)
                {
                    // "LORD; Jehovah" names Yahweh twice: once is enough.
                    let name = crate::tsk::name_the_lord(name);
                    if !english.contains(&name) {
                        english.push(name);
                    }
                }
                form.execute(params![
                    id,
                    ord as i64,
                    text(f, "hebrew"),
                    english.join("; "),
                    text(f, "significance"),
                ])?;
            }
            for (ord, l) in record["links"].as_array().into_iter().flatten().enumerate() {
                let (Some(relation), Some(other), Some(flag)) =
                    (l[0].as_str(), l[1].as_u64(), l[2].as_str())
                else {
                    bail!("an unreadable link of TIPNR record {id}: {l}");
                };
                link.execute(params![id, ord as i64, relation, other as i64, flag])?;
            }
            for (ord, o) in record["other_names"]
                .as_array()
                .into_iter()
                .flatten()
                .enumerate()
            {
                other_name.execute(params![
                    id,
                    ord as i64,
                    text(o, "name"),
                    text(o, "kind"),
                    text(o, "note"),
                ])?;
            }
            if text(record, "kind") != "place" {
                continue;
            }
            if let Some((name, locations)) = overrides.remove(&text(record, "key")) {
                if name != text(record, "name") {
                    bail!(
                        "{} names {name}, but TIPNR's record {} is {}",
                        place_overrides.display(),
                        text(record, "key"),
                        text(record, "name")
                    );
                }
                let mut images_of = 0;
                for (ord, l) in locations.iter().enumerate() {
                    if !l.photos.is_empty() && !images.contains_key(&l.photos) {
                        bail!(
                            "{} keeps the photographs of {}, which OpenBible.info has none of",
                            text(record, "key"),
                            l.photos
                        );
                    }
                    for i in images.get(&l.photos).into_iter().flatten() {
                        image.execute(params![
                            id,
                            images_of,
                            ord as i64,
                            i.role,
                            i.description,
                            i.page_url,
                            i.thumbnail_url,
                            i.width,
                            i.height,
                            i.credit,
                            i.license,
                            i.placeholder
                        ])?;
                        images_of += 1;
                    }
                    location.execute(params![
                        id,
                        ord as i64,
                        l.latitude,
                        l.longitude,
                        None::<i64>,
                        l.kind,
                        l.label,
                        l.shape,
                        l.estimated
                    ])?;
                }
                summary.located += 1;
                summary.overridden += 1;
                summary.pictured += usize::from(images_of > 0);
                continue;
            }
            match place_of(record, &places, &keys) {
                Some(place) => {
                    let mut images_of = 0;
                    for (ord, l) in distinct(&place.locations).into_iter().enumerate() {
                        for i in images.get(&l.modern).into_iter().flatten() {
                            image.execute(params![
                                id,
                                images_of,
                                ord as i64,
                                i.role,
                                i.description,
                                i.page_url,
                                i.thumbnail_url,
                                i.width,
                                i.height,
                                i.credit,
                                i.license,
                                i.placeholder
                            ])?;
                            images_of += 1;
                        }
                        location.execute(params![
                            id,
                            ord as i64,
                            l.latitude,
                            l.longitude,
                            l.confidence,
                            l.kind,
                            l.label,
                            l.shape.as_ref().map(PlaceShape::encode).unwrap_or_default(),
                            false
                        ])?;
                    }
                    summary.located += 1;
                    summary.geocoded += 1;
                    summary.pictured += usize::from(images_of > 0);
                }
                None => {
                    if let Some([lat, lon]) = record["coordinates"]
                        .as_array()
                        .and_then(|c| Some([c.first()?.as_f64()?, c.get(1)?.as_f64()?]))
                    {
                        location.execute(params![
                            id,
                            0,
                            lat,
                            lon,
                            None::<i64>,
                            "",
                            "",
                            "",
                            false
                        ])?;
                        summary.located += 1;
                    }
                }
            }
        }
        summary.entities = records.len();
    }
    if let Some(key) = overrides.keys().next() {
        bail!(
            "{} places {key}, which no TIPNR place record has",
            place_overrides.display()
        );
    }
    let ids: HashMap<String, u32> = records
        .iter()
        .map(|r| {
            Ok((
                text(r, "key"),
                u32::try_from(r["id"].as_u64().context("missing entity id")?)?,
            ))
        })
        .collect::<Result<_>>()?;
    // The words an added place names are Haqor's own, not TIPNR's, so the
    // review of the names does not clear them from its verses.
    let added: HashSet<u32> = added_words.iter().map(|w| w.to).collect();
    let scoped: HashSet<u32> = records
        .iter()
        .filter(|r| matches!(r["kind"].as_str(), Some("person" | "place")))
        .map(|r| ids[&text(r, "key")])
        .filter(|id| !added.contains(id))
        .collect();
    tx.execute_batch("DROP TABLE IF EXISTS reviewed_name_verse; CREATE TABLE reviewed_name_verse(ref INTEGER PRIMARY KEY);")?;
    for edition in ["ot", "peshitta"] {
        if let Some(verses) = reviewed.verses.get(edition) {
            let mut add = tx.prepare("INSERT INTO reviewed_name_verse VALUES(?)")?;
            for r in verses.keys() {
                add.execute([r])?;
            }
        }
        crate::reviewed_names::apply(&tx, &reviewed, edition, &ids, &scoped)?;
    }
    if crate::translation::has_table(&tx, "greek_word")? {
        crate::reviewed_names::apply(&tx, &reviewed, "greek", &ids, &scoped)?;
    }
    let tagged = crate::tagged_words::tag_hebrew(&tx, src_texts, &dir, &tags)?;
    if !reviewed.verses.is_empty() || tagged > 0 {
        tx.execute_batch("CREATE TEMP TABLE reviewed_counts AS SELECT entity_id,count(*) AS n FROM word_name WHERE ref < (40<<16) GROUP BY entity_id;
            CREATE UNIQUE INDEX temp.reviewed_counts_id ON reviewed_counts(entity_id);
            UPDATE name_entity SET occurrences=coalesce((SELECT n FROM reviewed_counts WHERE reviewed_counts.entity_id=name_entity.entity_id),0);
            DROP TABLE reviewed_counts;")?;
        summary.name_words =
            tx.query_row("SELECT count(*) FROM word_name", [], |r| r.get::<_, u32>(0))? as usize;
        summary.name_verses = tx.query_row("SELECT count(*) FROM name_verse", [], |r| {
            r.get::<_, u32>(0)
        })? as usize;
    }
    drop_unknown_names(&tx)?;
    crate::tagged_words::tag_new_testament(&tx, src_texts)?;
    // Each record's key is in name_entity now.
    tx.execute_batch("DROP TABLE IF EXISTS name_record_key")?;
    let place_keys: HashMap<String, (u32, String)> = records
        .iter()
        .filter(|r| text(r, "kind") == "place")
        .filter_map(|r| {
            let id = r["id"].as_u64()? as u32;
            Some((text(r, "key"), (id, text(r, "name"))))
        })
        .collect();
    (summary.journeys, summary.journey_stops) = crate::journeys::build(&tx, journeys, &place_keys)?;
    let versification = crate::tsk::Versification::from_tahot(&dir)
        .context("reading the KJV/Hebrew verse numbering for the events")?;
    summary.events =
        crate::events::build(&tx, src_texts, event_overrides, &records, &versification)?;
    // After the events, which the sequences order.
    summary.sequences = crate::sequences::build(&tx, event_sequences, &place_keys)?;

    tx.execute_batch(INDEXES)?;
    // In a full build the Haqor articles and reviews are loaded later.
    if tx.table_exists(None, "haqor_lexicon")? {
        tx.execute_batch(include_str!("dictionary.sql"))?;
        summary.senses =
            tx.query_row("SELECT count(*) FROM sense", [], |r| r.get::<_, u32>(0))? as usize;
        summary.sense_words = tx.query_row("SELECT count(*) FROM word_sense", [], |r| {
            r.get::<_, u32>(0)
        })? as usize;
        summary.word_senses = summary.sense_words;
        summary.name_words += crate::name_words::tag_people(&tx, src_texts)?;
    }
    tx.commit()?;
    info!(
        "Names: {} records, {} words naming one, and {} New Testament verses ({} references \
         the Peshitta lacks); {} places located ({} by OpenBible.info, {} pictured). \
         Senses: {} on {} words ({} surfaces, {} occurrences differing from theirs)",
        summary.entities,
        summary.name_words,
        summary.name_verses,
        summary.unplaced_verses,
        summary.located,
        summary.geocoded,
        summary.pictured,
        summary.senses,
        summary.sense_words,
        summary.surface_senses,
        summary.word_senses
    );
    Ok(summary)
}

/// Leave the Greek words TAGNT tags with a record Haqor does not keep naming
/// no one.
pub(crate) fn drop_unknown_names(db: &Connection) -> Result<()> {
    let has = |table| crate::translation::has_table(db, table);
    if has("greek_word")? && has("name_entity")? {
        db.execute(
            "UPDATE greek_word SET entity_id = NULL WHERE entity_id IS NOT NULL \
             AND entity_id NOT IN (SELECT entity_id FROM name_entity)",
            [],
        )?;
    }
    Ok(())
}

/// `db name-keys`: give a Haqor key to every TIPNR record that has none in
/// `name_keys` (see [`haqor_core::name_keys`]), keeping those it has. Returns
/// how many records there are and how many were given a key.
pub fn update_name_keys(src_texts: &Path, name_keys: &Path) -> Result<(usize, usize)> {
    let records = prepared_records(src_texts)?;
    let mut keys = haqor_core::name_keys::NameKeys::read(name_keys)?;
    let added = keys.assign(&records)?;
    // Only TIPNR's current records keep keys: one it renamed or dropped is
    // left for the build to name, not silently forgotten.
    keys.write(name_keys)?;
    Ok((records.len(), added))
}

/// TIPNR's records as prepared (`names.jsonl`), keyed by TIPNR.
fn prepared_records(src_texts: &Path) -> Result<Vec<Value>> {
    let path = crate::stepbible::source_dir(src_texts).join(PREPARED_NAMES);
    std::fs::read_to_string(&path)
        .with_context(|| {
            format!(
                "reading {} (run scripts/fetch-stepbible-data.sh)",
                path.display()
            )
        })?
        .lines()
        .map(serde_json::from_str)
        .collect::<serde_json::Result<_>>()
        .context("reading the prepared TIPNR records")
}

/// `db gen-names`: rebuild the name and sense tables of the runtime database
/// at `path` in place and re-stamp it, so syncing it to the app reinstalls it.
pub fn gen_names(
    path: &Path,
    src_texts: &Path,
    name_keys: &Path,
    place_overrides: &Path,
    person_overrides: &Path,
    journeys: &Path,
    event_overrides: &Path,
    event_sequences: &Path,
) -> Result<NamesSummary> {
    let db = Connection::open(path).with_context(|| format!("opening {}", path.display()))?;
    let summary = build_names(
        &db,
        src_texts,
        name_keys,
        place_overrides,
        person_overrides,
        journeys,
        event_overrides,
        event_sequences,
    )?;
    crate::runtime_db::restamp_built(&db)?;
    Ok(summary)
}

#[cfg(test)]
mod tests {

    #[test]
    fn narrative_sites_require_estimates_and_unique_identity() {
        let dir = std::env::temp_dir().join(format!("haqor-sites-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("places.json");
        let mut data = serde_json::json!({
            "added": [{"id":11001,"key":"Upper_Room@Mrk.14.15",
                "name":"Upper room","summary":"Traditional vicinity, exact house unknown."}],
            "places": [{"key":"Upper_Room@Mrk.14.15","name":"Upper room",
                "locations":[{"latitude":31.77,"longitude":35.23,"estimated":true}]}]
        });
        let write = |data: &Value| std::fs::write(&path, data.to_string()).unwrap();
        write(&data);
        let mut records = Vec::new();
        assert!(amend_records(&path, &mut records).unwrap().0.is_empty());
        assert_eq!(records[0]["origin"], "Haqor estimate");
        assert_eq!(records[0]["forms"], serde_json::json!([]));
        assert!(
            amend_records(&path, &mut records)
                .err()
                .unwrap()
                .to_string()
                .contains("in use")
        );
        data["places"][0]["locations"][0]["estimated"] = false.into();
        write(&data);
        assert!(
            amend_records(&path, &mut Vec::new())
                .err()
                .unwrap()
                .to_string()
                .contains("marked estimated")
        );
        // A site Haqor identifies, at a known point, needs no estimate; and an
        // added place may name words of its verses.
        data["added"][0]["identified"] = true.into();
        data["added"][0]["words"] = serde_json::json!([{"ref": "Mrk.14.15", "cons": "x"}]);
        write(&data);
        let mut records = Vec::new();
        let (_, words) = amend_records(&path, &mut records).unwrap();
        assert_eq!(records[0]["origin"], "Haqor identification");
        assert_eq!((words[0].to, words[0].cons.as_str()), (11001, "x"));
        data["added"][0]["words"] = serde_json::json!([{"ref": "Mrk.14.15", "cons": ""}]);
        write(&data);
        assert!(amend_records(&path, &mut Vec::new()).is_err());
        data["added"][0]["words"] = serde_json::json!([]);
        data["added"][0]["identified"] = false.into();
        data["places"][0]["locations"][0]["estimated"] = true.into();
        data["places"][0]["locations"][0]["latitude"] = 91.into();
        write(&data);
        assert!(amend_records(&path, &mut Vec::new()).is_err());
        data["places"][0]["locations"][0]["latitude"] = 31.77.into();
        data["added"][0]["key"] = "Upper_Room@Bad.1.1".into();
        write(&data);
        assert!(
            amend_records(&path, &mut Vec::new())
                .err()
                .unwrap()
                .to_string()
                .contains("reference key")
        );
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_land_is_tied_to_the_people_it_is_named_for() {
        let dir = std::env::temp_dir().join(format!("haqor-lands-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("places.json");
        let mut data = serde_json::json!({
            "added": [{"id":11001,"key":"Gomer@Gen.10.2","name":"Gomer",
                "description":"Land of a people of Genesis 10",
                "summary":"The land of Gomer's sons.","identified":true}],
            "places": [{"key":"Gomer@Gen.10.2","name":"Gomer",
                "locations":[{"latitude":39.0,"longitude":35.0}]}],
            "lands": [{"key":"Gomer@Gen.10.2","name":"Gomer",
                "founders":["Gomer@Gen.10.2a"],"inhabitants":["Jebusites@Gen.10.16"]}]
        });
        let write = |data: &Value| std::fs::write(&path, data.to_string()).unwrap();
        write(&data);
        let people = vec![
            serde_json::json!({"id": 977, "key": "Gomer@Gen.10.2a", "name": "Gomer",
                "kind": "person", "links": [["father", 1395, ""]]}),
            serde_json::json!({"id": 1416, "key": "Jebusites@Gen.10.16", "name": "Jebusites",
                "kind": "person", "links": []}),
        ];
        let mut records = people.clone();
        amend_records(&path, &mut records).unwrap();
        assert_eq!(records[2]["description"], "Land of a people of Genesis 10");
        assert_eq!(link_lands(&path, &mut records).unwrap(), 4);
        // Both reach the land from their own pages: a founder as its
        // father, a people living there by their own link.
        assert_eq!(
            records[0]["links"],
            serde_json::json!([["father", 1395, ""], ["child", 11001, "f"]])
        );
        assert_eq!(
            records[1]["links"],
            serde_json::json!([["land", 11001, ""]])
        );
        assert_eq!(
            records[2]["links"],
            serde_json::json!([["founder", 977, ""], ["inhabitant", 1416, ""]])
        );
        // A link already there is not added twice.
        assert_eq!(link_lands(&path, &mut records).unwrap(), 0);
        // A land names a place by its key and name, people's records, and
        // at least one.
        let fails = |data: &Value| {
            write(data);
            let mut records = people.clone();
            amend_records(&path, &mut records).unwrap();
            link_lands(&path, &mut records).is_err()
        };
        let mut wrong = data.clone();
        wrong["lands"][0]["founders"] = serde_json::json!(["Gomer@Gen.10.2"]);
        assert!(fails(&wrong));
        wrong = data.clone();
        wrong["lands"][0]["name"] = "Magog".into();
        assert!(fails(&wrong));
        wrong = data.clone();
        wrong["lands"][0]["founders"] = serde_json::json!([]);
        wrong["lands"][0]["inhabitants"] = serde_json::json!([]);
        assert!(fails(&wrong));
        data["added"][0]["description"] = " ".into();
        write(&data);
        assert!(amend_records(&path, &mut people.clone()).is_err());
        std::fs::remove_dir_all(dir).unwrap();
    }

    use super::*;
    use rusqlite::OptionalExtension;

    #[test]
    fn a_renumbered_place_is_found_by_its_older_key() {
        let place = |name: &str, key: &str| Place {
            name: name.to_string(),
            keys: vec![key.to_string()],
            locations: vec![Location {
                latitude: 31.2,
                longitude: 35.7,
                confidence: 1000,
                kind: "region".to_string(),
                label: String::new(),
                shape: None,
                modern: String::new(),
            }],
        };
        let places = [
            place("Moab 1", "Moab@Gen.36.35"),
            place("Moab 2", "Moab_Plains@Num.22.1"),
            place("Gath 1", "Gath@Jos.11.22"),
            place("Gath 2", "Gath@Amo.6.2"),
            place("Meribah 2", "Meribah@Exo.17.7"),
        ];
        let keys: HashSet<String> = ["Moab@Gen.19.37b", "Meribah@Exo.17.7", "Meribah@Num.20.13"]
            .map(str::to_string)
            .into();
        let record = |key: &str, openbible: &str| serde_json::json!({"key": key, "name": "", "openbible": openbible});
        let moab = place_of(&record("Moab@Gen.19.37b", "Moab"), &places, &keys).unwrap();
        assert_eq!(moab.name, "Moab 1");
        // Two numbered places of the name: neither is chosen.
        assert!(place_of(&record("Gath@1Sa.5.8", "Gath"), &places, &keys).is_none());
        // Meribah 2 is the other Meribah's.
        assert!(place_of(&record("Meribah@Num.20.13", "Meribah"), &places, &keys).is_none());
    }

    /// The whole of the prepared files against the built corpus.
    #[test]
    fn complete_source_imports() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let src_texts = root.join("src_texts");
        let database = root.join("data/haqor.db");
        if !database.exists() {
            eprintln!("skipping: data/haqor.db unavailable");
            return;
        }
        // Into a copy: the test must not rewrite the shared database.
        let db = Connection::open_in_memory().unwrap();
        db.execute("ATTACH DATABASE ?1 AS src", [database.to_string_lossy()])
            .unwrap();
        db.execute_batch(
            "CREATE TABLE word(ref INTEGER, position INTEGER, surface_id INTEGER,
                               PRIMARY KEY(ref, position)) WITHOUT ROWID;
             INSERT INTO word SELECT ref, position, surface_id FROM src.word
               WHERE ref < (40 << 16);
             CREATE TABLE surface(surface_id INTEGER PRIMARY KEY, text TEXT, cons TEXT);
             INSERT INTO surface SELECT surface_id, text, cons FROM src.surface;
             CREATE TABLE verse(ref INTEGER PRIMARY KEY);
             INSERT INTO verse SELECT ref FROM src.verse;
             CREATE TABLE nt_word AS SELECT ref,ord,word_id FROM src.nt_word;
             CREATE INDEX nt_positions ON nt_word(ref,ord);
             CREATE TABLE syriac_word AS
               SELECT word_id,word,vocalised,lexeme_id FROM src.syriac_word;
             CREATE UNIQUE INDEX syriac_words ON syriac_word(word_id);
             DETACH DATABASE src;",
        )
        .unwrap();
        let summary = build_names(
            &db,
            &src_texts,
            &root.join("data").join(haqor_core::name_keys::NAME_KEYS),
            &root.join("data").join(PLACE_OVERRIDES),
            &root
                .join("data")
                .join(crate::person_overrides::PERSON_OVERRIDES),
            &root.join("data").join(crate::journeys::JOURNEYS),
            &root.join("data").join(crate::events::EVENT_OVERRIDES),
            &root.join("data").join(crate::sequences::EVENT_SEQUENCES),
        )
        .unwrap();
        eprintln!("{summary:?}");
        assert!(summary.name_words > 35_000, "{summary:?}");
        // TIPNR's Yahweh in most of these: the gods of Judges 16:23 and of 1
        // Kings 11:33, no one in Exodus 7:1, and an unnamed mountain.
        let named = |at: &str, word: i64| {
            let (book, chapter, verse) = crate::journeys::parse_ref(at).unwrap();
            db.query_row(
                "SELECT name FROM word_name JOIN name_entity USING(entity_id) \
                 WHERE ref = ?1 AND position = ?2 - 1",
                params![
                    crate::runtime_db::pack_ref(book.into(), chapter.into(), verse.into()),
                    word
                ],
                |r| r.get::<_, String>(0),
            )
            .optional()
            .unwrap()
        };
        for (at, word, name) in [
            ("Jdg.16.23", 8, Some("Dagon")),
            ("Jdg.16.23", 12, Some("Dagon")),
            ("1Ki.11.33", 6, Some("Ashtoreth")),
            ("1Ki.11.33", 9, Some("Chemosh")),
            ("1Ki.11.33", 12, Some("Molech")),
            ("Exo.7.1", 7, None),
            ("Exo.32.4", 7, Some("Aaron's golden calf")),
            ("Exo.19.3", 9, Some("Sinai")),
            ("Jos.15.10", 12, Some("Mount Jearim")),
            ("Amo.1.2", 13, Some("Carmel Mount")),
        ] {
            assert_eq!(named(at, word).as_deref(), name, "{at} word {word}");
        }
        // This fixture has no Haqor articles. The name import supplies no dictionary.
        assert_eq!(summary.sense_words, 0);
        assert_eq!(summary.senses, 0);
        assert!(summary.geocoded > 900, "{summary:?}");
        assert!(summary.pictured > 600, "{summary:?}");
        assert!(summary.name_verses > 4_500, "{summary:?}");
        assert!(summary.unplaced_verses < 50, "{summary:?}");

        // The new sequences cover every childhood and Acts event exactly once.
        let members = |first: i64, last: i64| -> i64 {
            db.query_row(
                "SELECT count(*) FROM event_sequence_member WHERE event_id BETWEEN ?1 AND ?2",
                [first, last],
                |row| row.get(0),
            )
            .unwrap()
        };
        assert_eq!(members(248, 265), 18);
        assert_eq!(members(304, 385), 82);
        let nested: i64 = db
            .query_row(
                "SELECT count(*) FROM event_sequence child
             JOIN event_sequence_member member ON member.event_id = child.expands
             JOIN event_sequence parent ON parent.seq_id = member.seq_id
             WHERE parent.key = 'acts'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(nested, 4);
        let precedes = |before: i64, after: i64| -> bool {
            db.query_row(
                "WITH RECURSIVE later(id) AS (
                   SELECT after_id FROM event_sequence_edge WHERE before_id = ?1
                   UNION SELECT e.after_id FROM event_sequence_edge e JOIN later l ON e.before_id = l.id
                 ) SELECT EXISTS(SELECT 1 FROM later WHERE id = ?2)",
                [before, after], |row| row.get(0),
            ).unwrap()
        };
        assert!(!precedes(256, 261) && !precedes(261, 256));
        assert!(precedes(260, 262) && precedes(262, 264));
        assert!(!precedes(327, 328) && !precedes(328, 327));
        assert!(!precedes(347, 344) && !precedes(344, 347));
        // Every member has filter metadata; each sequence offers map places.
        assert_eq!(summary.sequences.details, summary.sequences.members);
        let unmapped: i64 = db
            .query_row(
                "SELECT count(*) FROM event_sequence s WHERE NOT EXISTS (
               SELECT 1 FROM event_sequence_member m JOIN event_sequence_place p USING(event_id)
               WHERE m.seq_id = s.seq_id)",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(unmapped, 0);
        // The flight into Egypt and the return (257, 260) are placed at an estimated

        // refuge in the delta, marked as such (see GOSPEL_JOURNEYS.md).

        let invented: i64 = db.query_row(
            "SELECT count(*) FROM event_sequence_place WHERE event_id IN (249,251,252,253,324,325,347)",
            [], |row| row.get(0),
        ).unwrap();
        assert_eq!(invented, 0, "unnamed locations must not acquire map pins");

        // Lachish is pictured at Tel Lachish, its likeliest site.
        let lachish: (i64, i64) = db
            .query_row(
                "SELECT count(*), min(i.location) FROM name_image i JOIN name_entity e \
                 USING(entity_id) WHERE e.name = 'Lachish' AND i.role = 'photo'",
                [],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .unwrap();
        assert!(lachish.0 > 0 && lachish.1 == 0, "{lachish:?}");

        // The New Testament names Jerusalem, Matthew 23:37 twice.
        let verse = |book: i64, chapter: i64, verse: i64| -> Option<i64> {
            db.query_row(
                "SELECT v.words FROM name_verse v JOIN name_entity e USING(entity_id) \
                 WHERE e.name = 'Jerusalem' AND e.kind = 'place' AND v.ref = ?1",
                [crate::runtime_db::pack_ref(book, chapter, verse)],
                |row| row.get(0),
            )
            .optional()
            .unwrap()
        };
        assert_eq!(verse(40, 2, 1), Some(1));
        assert_eq!(verse(40, 23, 37), Some(2));
        assert_eq!(verse(66, 21, 2), Some(1));
        assert_eq!(verse(40, 1, 1), None);

        // The Zechariah of 2 Kings 14:29 is Jeroboam's son, the king.
        let (name, description, father): (String, String, String) = db
            .query_row(
                "SELECT e.name, e.description, f.name FROM word_name w \
                 JOIN name_entity e USING(entity_id) \
                 JOIN name_link l ON l.entity_id = e.entity_id AND l.relation = 'father' \
                 JOIN name_entity f ON f.entity_id = l.other_id \
                 WHERE w.ref = ?1 AND w.position = 8",
                [crate::runtime_db::pack_ref(11, 14, 29)],
                |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
            )
            .unwrap();
        assert_eq!(
            (name.as_str(), father.as_str()),
            ("Zechariah", "Jeroboam"),
            "{description}"
        );

        // As person_overrides.json has them: Adam the first man, of God his
        // maker and no brother of Eve; Noah's wife unnamed, and Naamah of
        // Cain's line no one's mother.
        let links = |name: &str, description: &str| -> Vec<(String, String, String)> {
            db.prepare(
                "SELECT l.relation, o.name, l.flag FROM name_entity e \
                 JOIN name_link l USING(entity_id) \
                 JOIN name_entity o ON o.entity_id = l.other_id \
                 WHERE e.name = ?1 AND e.description LIKE ?2 ORDER BY l.ord",
            )
            .unwrap()
            .query_map([name, description], |row| {
                Ok((row.get(0)?, row.get(1)?, row.get(2)?))
            })
            .unwrap()
            .collect::<rusqlite::Result<_>>()
            .unwrap()
        };
        let adam = links("Adam", "The first man%");
        assert_eq!(adam[0], ("father".into(), "Yahweh".into(), "m".into()));
        assert!(adam.iter().all(|l| l.0 != "sibling"), "{adam:?}");
        let noah = links("Noah", "%built the ark%");
        assert_eq!(noah.len(), 4, "{noah:?}");
        assert!(noah.iter().all(|l| l.0 != "partner"), "{noah:?}");
        // Other names, each with where the text gives it; a name TIPNR
        // joins on its own reading is marked, or its verse untagged.
        let others = |name: &str| -> Vec<(String, String)> {
            db.prepare(
                "SELECT o.name, o.kind FROM name_other o JOIN name_entity e USING(entity_id) \
                 WHERE e.name = ?1 ORDER BY e.entity_id, o.ord",
            )
            .unwrap()
            .query_map([name], |row| Ok((row.get(0)?, row.get(1)?)))
            .unwrap()
            .collect::<rusqlite::Result<_>>()
            .unwrap()
        };
        assert_eq!(others("Abraham"), [("Abram".into(), "earlier".into())]);
        assert_eq!(others("Ornan"), [("Araunah".into(), "also".into())]);
        assert!(others("Augustus").is_empty());
        assert_eq!(
            others("Zerubbabel"),
            [("Sheshbazzar".into(), "perhaps".into())]
        );
        let count = |sql: &str| db.query_row(sql, [], |r| r.get::<_, i64>(0)).unwrap();
        assert_eq!(
            count("SELECT count(*) FROM name_other WHERE trim(note) = ''"),
            0
        );
        // Sargon (Isaiah 20:1) is not Sennacherib; Josiah's son Shallum
        // is Jehoahaz (Jeremiah 22:11), not a man apart.
        assert!(others("Sennacherib").is_empty());
        assert_eq!(
            count("SELECT occurrences FROM name_entity WHERE name = 'Sennacherib'"),
            13
        );
        assert_eq!(
            count(
                "SELECT occurrences FROM name_entity WHERE name = 'Shallum' \
                 AND description LIKE 'Josiah%'"
            ),
            0
        );
        // David's mother is not named, nor Jesse's wife; Rahab bore Boaz.
        let david = links("David", "Youngest son of Jesse%");
        assert!(david.iter().all(|l| l.0 != "mother"), "{david:?}");
        let boaz = links("Boaz", "Son of Salmon and Rahab%");
        assert!(boaz.contains(&("mother".into(), "Rahab".into(), String::new())));
        let naamah = links("Naamah", "%Cain's line%");
        assert!(!naamah.is_empty(), "{naamah:?}");
        assert!(
            naamah.iter().all(|l| l.0 != "partner" && l.0 != "child"),
            "{naamah:?}"
        );
        // Matthan fathered Jacob (Matthew 1:15), with no one between; Jeconiah
        // fathered Shealtiel, and Shealtiel Zerubbabel (Matthew 1:12), whom
        // 1 Chronicles 3:19 gives to Pedaiah. Mary's father is not named.
        let jacob = links("Jacob", "Son of Matthan%");
        assert_eq!(
            jacob,
            [
                ("father".into(), "Matthan".into(), String::new()),
                ("child".into(), "Joseph".into(), String::new()),
            ]
        );
        let zerubbabel = links("Zerubbabel", "%governor of Judah%");
        let fathers: Vec<&str> = zerubbabel
            .iter()
            .filter(|l| l.0 == "father")
            .map(|l| l.1.as_str())
            .collect();
        assert_eq!(fathers, ["Shealtiel", "Pedaiah"]);
        let jeconiah = links("Jehoiachin", "%carried to Babylon%");
        assert_eq!(jeconiah.iter().filter(|l| l.0 == "child").count(), 8);
        assert!(jeconiah.contains(&("child".into(), "Shealtiel".into(), String::new())));
        let mary = links("Mary", "Mother of Jesus%");
        assert!(mary.contains(&("father".into(), "Heli".into(), "?".into())));
        assert!(mary.iter().all(|l| l.0 != "mother"), "{mary:?}");
        // Eli's father is not named; his house is of Ithamar (1 Kings 2:27;
        // 1 Chronicles 24:3). Ehud's Gera is his clan, not his father.
        let eli = links("Eli", "Priest at Shiloh%");
        assert_eq!(eli[0], ("father".into(), "Ithamar".into(), "a".into()));
        let ehud = links("Ehud", "%left-handed Benjamite%");
        assert_eq!(ehud[0], ("father".into(), "Gera".into(), "a".into()));
        assert!(ehud[1..].iter().all(|l| l.2 == "?"), "{ehud:?}");
        // The generations TIPNR inferred are no one's record, and Deborah's
        // husband is a man.
        assert_eq!(
            count("SELECT count(*) FROM name_entity WHERE name LIKE 'Unnamed#%'"),
            0
        );
        assert_eq!(
            count(
                "SELECT count(*) FROM name_entity WHERE name = 'Lappidoth' \
                 AND category = 'Male'"
            ),
            1
        );
        // Barnabas is Mark's cousin (Colossians 4:10), not Mary's brother;
        // the fathers TIPNR inferred for him and for Lazarus are gone.
        let barnabas = links("Barnabas", "Joses, a Levite of Cyprus%");
        assert!(barnabas.is_empty(), "{barnabas:?}");
        assert_eq!(
            count(
                "SELECT count(*) FROM name_entity WHERE name IN ('father of Barnabas', 'father of Lazarus', 'husband of Mary', 'father of Eunice', 'father of Elizabeth')"
            ),
            0
        );
        // Every person of the New Testament is described by hand.
        assert_eq!(
            count(
                "SELECT count(*) FROM name_entity WHERE kind <> 'place' \
                 AND description LIKE '%New Testament%'"
            ),
            0
        );
        // Every descendant of David that TIPNR records is described by hand.
        assert_eq!(
            count(
                "WITH RECURSIVE down(id) AS ( \
                   SELECT entity_id FROM name_entity \
                   WHERE description LIKE 'Youngest son of Jesse%' \
                   UNION SELECT l.other_id FROM down \
                   JOIN name_link l ON l.entity_id = down.id AND l.relation = 'child') \
                 SELECT count(*) FROM name_entity WHERE entity_id IN down \
                 AND description LIKE '% living at the time %'"
            ),
            0
        );
        // Every king of the ten tribes, and every prophet TIPNR names, is
        // described by hand.
        assert_eq!(
            count(
                "SELECT count(*) FROM name_entity WHERE kind <> 'place' \
                 AND (description LIKE 'King of the Kingdom of Israel%' \
                   OR description LIKE 'Prophet% living at the time %' \
                   OR (description LIKE 'King living at the time %' AND origin = 'Israel'))"
            ),
            0
        );
        // Gomer bore Hosea a son (Hosea 1:3); of the two after, only that she
        // bore. Joash "the king's son" is not said to be Ahab's, and
        // Hilkiah's father is not named.
        let hosea = links("Hosea", "Son of Beeri%");
        assert!(hosea.contains(&("child".into(), "Jezreel".into(), String::new())));
        assert!(hosea.contains(&("child".into(), "Lo-ammi".into(), "?".into())));
        let joash = links("Joash", "\"The king's son\"%");
        assert!(joash.iter().all(|l| l.2 == "?"), "{joash:?}");
        let hilkiah = links("Hilkiah", "Father of Jeremiah%");
        assert!(hilkiah.iter().all(|l| l.0 != "father"), "{hilkiah:?}");
        // The kings and officials of the nations are described by hand, and
        // the generations and spouses TIPNR inferred among them are gone.
        assert_eq!(
            count(
                "SELECT count(*) FROM name_entity WHERE kind <> 'place' \
                 AND (description LIKE 'King living at the time %' \
                   OR description LIKE 'Pharaoh living at the time %' \
                   OR description LIKE '%Emperor%living at the time %' \
                   OR description LIKE '%official living at the time %' \
                   OR description LIKE 'Giant living at the time %' \
                   OR (description LIKE '%living at the time %' AND origin IN \
                       ('Edom', 'Egypt', 'Ammon', 'Syria', 'Persia', 'Persian', \
                        'Mesopotamia', 'Moab', 'Assyria', 'Arabia', 'Philistia', \
                        'Midian', 'Cush', 'Canaan', 'Sinai')))"
            ),
            0
        );
        assert_eq!(
            count(
                "SELECT count(*) FROM name_entity WHERE name IN ('husband of Shimeath', \
                 'father of Tahpenes', 'a wife of Eliphaz', 'husband of Matred', \
                 'father of Mamre')"
            ),
            0
        );
        // Darius the Mede is not Xerxes's son (Daniel 9:1 calls his father
        // a Mede); Ahasuerus's wives are Vashti and Esther.
        let darius = links("Darius", "Darius the Mede%");
        assert!(darius.is_empty(), "{darius:?}");
        let ahasuerus = links("Ahasuerus", "King of Persia from India%");
        assert_eq!(
            ahasuerus,
            [
                ("partner".into(), "Vashti".into(), String::new()),
                ("partner".into(), "Esther".into(), String::new())
            ]
        );
        assert_eq!(
            count(
                "SELECT count(*) FROM name_entity WHERE name IN ('Baal', \
                 'Dagon', 'Zeus', 'Adrammelech', 'Anammelech') AND category = 'False god'"
            ),
            5
        );
        assert_eq!(
            count(
                "SELECT count(*) FROM name_entity WHERE name = 'Michael' \
                 AND category = 'Angel'"
            ),
            1
        );
        // TIPNR's class for gods, angels and Yahweh alike is not used, and
        // the adversary is no one's name.
        assert_eq!(
            count(
                "SELECT count(*) FROM name_entity WHERE category = 'Supernatural' \
                 OR name = 'Satan'"
            ),
            0
        );
        // Yahweh is not classed with them, and none is classed with him.
        assert_eq!(
            count("SELECT count(*) FROM name_entity WHERE category = 'God'"),
            1
        );
        assert_eq!(
            count("SELECT count(*) FROM name_entity WHERE name = 'Yahweh' AND category = 'God'"),
            1
        );
        // David's mighty men (2 Samuel 23; 1 Chronicles 11), the men who came
        // to him at Ziklag (1 Chronicles 12) and the officers of his kingdom
        // (1 Chronicles 27) are described by hand.
        assert_eq!(
            count(
                "SELECT count(*) FROM name_entity e WHERE kind <> 'place' \
                 AND (description LIKE '%living at the time of United Monarchy%' \
                   OR description LIKE '%living at the time of Divided Monarchy%') \
                 AND EXISTS (SELECT 1 FROM word_name w WHERE w.entity_id = e.entity_id \
                   AND (w.ref >> 8 IN ((38 << 8) + 12, (38 << 8) + 27) \
                     OR w.ref BETWEEN (9 << 16) + (23 << 8) + 8 AND (9 << 16) + (23 << 8) + 39 \
                     OR w.ref BETWEEN (38 << 16) + (11 << 8) + 10 AND (38 << 16) + (11 << 8) + 47))"
            ),
            0
        );
        // The father of Zeruiah's sons, and of Joel and Nathan, are not named.
        assert_eq!(
            count(
                "SELECT count(*) FROM name_entity WHERE name IN ('husband of Zeruiah', \
                 'father of Nathan', 'son of Jashen')"
            ),
            0
        );
        let joab = links("Joab", "Son of Zeruiah, David's nephew%");
        assert_eq!(joab.len(), 3, "{joab:?}");
        assert!(joab.contains(&("mother".into(), "Zeruiah".into(), String::new())));
        // Jonathan "David's uncle" (1 Chronicles 27:32) is not Jonadab, his
        // nephew.
        assert_eq!(
            count(
                "SELECT count(*) FROM word_name w JOIN name_entity e USING(entity_id) \
                 WHERE e.name = 'Jonadab' AND w.ref = (38 << 16) + (27 << 8) + 32"
            ),
            0
        );
        // The priests, Levites, singers and gatekeepers of David's day (1
        // Chronicles 15-16; 23-26) are described by hand.
        assert_eq!(
            count(
                "SELECT count(*) FROM name_entity e WHERE kind <> 'place' \
                 AND description LIKE '%living at the time %' \
                 AND description NOT LIKE '%Egypt and Wilderness%' \
                 AND description NOT LIKE '%Patriarchs%' \
                 AND EXISTS (SELECT 1 FROM word_name w WHERE w.entity_id = e.entity_id \
                   AND w.ref >> 8 IN ((38 << 8) + 15, (38 << 8) + 16, (38 << 8) + 23, \
                     (38 << 8) + 24, (38 << 8) + 25, (38 << 8) + 26))"
            ),
            0
        );
        // Every record TIPNR described "living at the time of" an age is
        // described by hand.
        assert_eq!(
            count(
                "SELECT count(*) FROM name_entity WHERE kind <> 'place' \
                 AND description LIKE '%living at the time%'"
            ),
            0
        );
        // Nor any of its other formulas: "living before Israel's Monarchy",
        // "Man or town at the time of", "People living in".
        assert_eq!(
            count(
                "SELECT count(*) FROM name_entity WHERE kind <> 'place' \
                 AND (description LIKE '%living %' OR description LIKE '%or town%')"
            ),
            0
        );
        // Nor keeps its summary ("A man living at the time of ..., first
        // mentioned at ..."), or its guessed origin ("People from Zuz(?)").
        assert_eq!(
            count(
                "SELECT count(*) FROM name_entity WHERE kind <> 'place' \
                 AND (summary LIKE '%mentioned at %' OR summary LIKE '%inferred at %' \
                   OR summary LIKE '%living at the time%' OR description LIKE '%(?)%')"
            ),
            0
        );
        // Every record TIPNR dates to the united monarchy is described by
        // hand, and the wife of Jerahmeel and father of Hodiah it inferred
        // are gone.
        assert_eq!(
            count(
                "SELECT count(*) FROM name_entity WHERE kind <> 'place' \
                 AND description LIKE '%living at the time of United Monarchy%'"
            ),
            0
        );
        assert_eq!(
            count(
                "SELECT count(*) FROM name_entity WHERE name IN ('a wife of Jerahmeel', \
                 'father of Hodiah')"
            ),
            0
        );
        // Solomon's officials and officers (1 Kings 4), the wise men he
        // surpassed (4:31) and Agur (Proverbs 30:1) are described by hand;
        // the mother TIPNR inferred for his daughters is gone.
        assert_eq!(
            count(
                "SELECT count(*) FROM name_entity e WHERE kind <> 'place' \
                 AND description LIKE '%living at the time of United Monarchy%' \
                 AND EXISTS (SELECT 1 FROM word_name w WHERE w.entity_id = e.entity_id \
                   AND (w.ref >> 8 = (10 << 8) + 4 \
                     OR w.ref BETWEEN (10 << 16) + (5 << 8) + 9 AND (10 << 16) + (5 << 8) + 14 \
                     OR w.ref = (28 << 16) + (30 << 8) + 1))"
            ),
            0
        );
        assert_eq!(
            count("SELECT count(*) FROM name_entity WHERE name = 'a wife of Solomon'"),
            0
        );
        // Jeshua the son of Jozadak (Ezra 10:18) is the high priest of the
        // return, not the head of the ninth course under David.
        let jeshua = links("Jeshua", "Head of the ninth of the twenty-four courses%");
        assert!(jeshua.is_empty(), "{jeshua:?}");
        assert_eq!(
            count(
                "SELECT count(*) FROM name_entity WHERE name = 'Shelomoth' \
                 AND category = 'Female'"
            ),
            0
        );
        // Kishi is the father of Ethan (1 Chronicles 6:44), whom TIPNR takes
        // for Jeduthun; the "sons" of Heman and Jeduthun in Hezekiah's day
        // (2 Chronicles 29:14) are of their line.
        let jeduthun = links("Jeduthun", "One of David's three chief singers%");
        assert!(jeduthun.contains(&("father".into(), "Kishi".into(), "?".into())));
        assert!(jeduthun.contains(&("child".into(), "Uzziel".into(), "a".into())));
        let heman = links("Heman", "Son of Joel, grandson of Samuel%");
        assert!(
            heman.contains(&("child".into(), "Jehuel".into(), "a".into())),
            "{heman:?}"
        );
        // The Hagrites are a people; Mibhar is "the son of the Hagrite".
        assert_eq!(
            count("SELECT count(*) FROM name_entity WHERE name = 'Hagri' AND category = 'Group'"),
            1
        );
        // Every record named in 1 Chronicles is described by hand,
        // chapter by chapter, whatever age TIPNR gives their people.
        for chapter in 1..=29 {
            assert_eq!(
                count(&format!(
                    "SELECT count(*) FROM name_entity e WHERE kind <> 'place' \
                     AND description LIKE '%living at the time%' \
                     AND EXISTS (SELECT 1 FROM word_name w WHERE w.entity_id = e.entity_id \
                       AND w.ref >> 8 = (38 << 8) + {chapter})"
                )),
                0,
                "1 Chronicles {chapter}"
            );
        }
        // So is every record named in the list of those who came up from the
        // exile and with Ezra, and of those who had married foreign wives (all of
        // Ezra).
        assert_eq!(
            count(
                "SELECT count(*) FROM name_entity e WHERE kind <> 'place' \
                 AND description LIKE '%living at the time%' \
                 AND EXISTS (SELECT 1 FROM word_name w WHERE w.entity_id = e.entity_id \
                   AND w.ref >> 16 = 36)"
            ),
            0
        );
        // And in Numbers, Jeremiah and 2 Chronicles; and the father TIPNR inferred for Conaniah and
        // Shimei is gone.
        assert_eq!(
            count(
                "SELECT count(*) FROM name_entity e WHERE kind <> 'place' \
                 AND description LIKE '%living at the time%' \
                 AND EXISTS (SELECT 1 FROM word_name w WHERE w.entity_id = e.entity_id \
                   AND w.ref >> 16 IN (4, 13, 39))"
            ),
            0
        );
        assert_eq!(
            count("SELECT count(*) FROM name_entity WHERE name = 'father of Conaniah'"),
            0
        );
        // And in Nehemiah, chapter by chapter.
        for chapter in 1..=13 {
            assert_eq!(
                count(&format!(
                    "SELECT count(*) FROM name_entity e WHERE kind <> 'place' \
                     AND description LIKE '%living at the time%' \
                     AND EXISTS (SELECT 1 FROM word_name w WHERE w.entity_id = e.entity_id \
                       AND w.ref >> 8 = (37 << 8) + {chapter})"
                )),
                0,
                "Nehemiah {chapter}"
            );
        }
        // The wife TIPNR inferred for Hezron is gone; the sons of Jahdai are
        // not said to be Caleb's.
        assert_eq!(
            count("SELECT count(*) FROM name_entity WHERE name = 'a wife of Hezron'"),
            0
        );
        let regem = links("Regem", "Son of Jahdai%");
        assert!(
            regem.contains(&("father".into(), "Caleb".into(), "?".into())),
            "{regem:?}"
        );
        // "Binea; Raphah his son, Eleasah his son, Azel his son" (1
        // Chronicles 8:37) is a line, not four brothers.
        let azel = links("Azel", "Of Saul's line, son of Eleasah%");
        assert!(azel.contains(&("father".into(), "Eleasah".into(), String::new())));
        // Ezra is of the line of Seraiah, killed at Riblah, not his son.
        let ezra = links("Ezra", "Priest and scribe skilled in the law of Moses%");
        assert_eq!(ezra, [("father".into(), "Seraiah".into(), "a".into())]);
        // Simeon's sons have no mother named but Shaul's; the Zerahites of
        // Judah are named from Judah's son, not Simeon's.
        assert_eq!(
            count(
                "SELECT count(*) FROM name_entity WHERE name IN ('a wife of Simeon', 'husband of Hammolecheth')"
            ),
            0
        );
        assert_eq!(
            count(
                "SELECT count(*) FROM word_name w JOIN name_entity e USING(entity_id) \
                 WHERE e.key = 'zaera7@Gen.46.10' AND w.ref = (6 << 16) + (7 << 8) + 17"
            ),
            0
        );

        // Bethlehem of Judah is on the map, south of Jerusalem.
        let (latitude, longitude): (f64, f64) = db
            .query_row(
                "SELECT latitude, longitude FROM name_location l \
                 JOIN name_entity e USING(entity_id) \
                 WHERE e.name = 'Bethlehem' AND e.origin = 'Tribe of Judah' AND l.ord = 0",
                [],
                |row| Ok((row.get(0)?, row.get(1)?)),
            )
            .unwrap();
        assert!((31.6..31.8).contains(&latitude) && (35.1..35.3).contains(&longitude));
        // And only there: Bethlehem of Zebulun, in Galilee, is another place.
        let north: i64 = db
            .query_row(
                "SELECT count(*) FROM name_location l JOIN name_entity e USING(entity_id) \
                 WHERE e.name = 'Bethlehem' AND e.origin = 'Tribe of Judah' AND latitude > 32",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(north, 0);

        // Haqor's own identifications replace OpenBible.info's: Mount Sinai
        // is Jabal al-Lawz, in Midian, and only there.
        assert!(summary.overridden >= 8, "{summary:?}");
        let sinai: Vec<(f64, f64, String)> = db
            .prepare(
                "SELECT latitude, longitude, label FROM name_location l \
                 JOIN name_entity e USING(entity_id) WHERE e.name = 'Sinai' ORDER BY ord",
            )
            .unwrap()
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
            .unwrap()
            .collect::<rusqlite::Result<_>>()
            .unwrap();
        assert_eq!(sinai.len(), 1, "{sinai:?}");
        let (latitude, longitude, label) = &sinai[0];
        assert!((latitude - 28.654).abs() < 0.01 && (longitude - 35.306).abs() < 0.01);
        assert!(label.contains("Jabal al-Lawz"), "{label}");

        // Its stations with no known site are estimated, and only they: none
        // is left on the traditional route west of the gulf.
        let estimated: Vec<(String, f64, bool)> = db
            .prepare(
                "SELECT e.name, l.longitude, l.estimated FROM name_location l \
                 JOIN name_entity e USING(entity_id) \
                 WHERE e.name IN ('Marah', 'Alush', 'Hazeroth', 'Rephidim')",
            )
            .unwrap()
            .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
            .unwrap()
            .collect::<rusqlite::Result<_>>()
            .unwrap();
        assert_eq!(estimated.len(), 4, "{estimated:?}");
        for (name, longitude, estimated) in &estimated {
            assert_eq!(*estimated, name != "Rephidim", "{name}");
            assert!(*longitude > 34.7, "{name} at {longitude}");
        }

        // Kadesh is Petra, and Kadesh-barnea is split from it, with its own
        // form, its own words and OpenBible.info's Ain el-Qudeirat.
        let kadesh: Vec<(String, f64, i64, String)> = db
            .prepare(
                "SELECT e.name, l.longitude, e.occurrences, \
                   (SELECT group_concat(english) FROM name_form f \
                    WHERE f.entity_id = e.entity_id) \
                 FROM name_entity e JOIN name_location l \
                   ON l.entity_id = e.entity_id AND l.ord = 0 \
                 WHERE e.name IN ('Kadesh', 'Kadesh-barnea') ORDER BY e.name",
            )
            .unwrap()
            .query_map([], |row| {
                Ok((row.get(0)?, row.get(1)?, row.get(2)?, row.get(3)?))
            })
            .unwrap()
            .collect::<rusqlite::Result<_>>()
            .unwrap();
        let [(_, petra, _, forms), (_, qudeirat, barnea, barnea_forms)] = &kadesh[..] else {
            panic!("{kadesh:?}");
        };
        assert!((petra - 35.44).abs() < 0.01, "{kadesh:?}");
        assert!((qudeirat - 34.42).abs() < 0.01, "{kadesh:?}");
        assert!(!forms.contains("barnea") && !forms.contains("Kedesh"));
        assert!(barnea_forms.starts_with("Kadesh-barnea") && barnea_forms.contains("Kedesh"));
        // Ten verses, each with Kadesh and Barnea, and three of the Negev.
        assert_eq!(*barnea, 23);

        // Regions are drawn as their ground and rivers as their course;
        // settlements stay points.
        let shape = |name: &str| -> Option<PlaceShape> {
            let text: String = db
                .query_row(
                    "SELECT shape FROM name_location l JOIN name_entity e USING(entity_id) \
                     WHERE e.name = ?1 AND l.ord = 0 ORDER BY e.occurrences DESC LIMIT 1",
                    [name],
                    |row| row.get(0),
                )
                .unwrap();
            PlaceShape::decode(&text)
        };
        let Some(PlaceShape::Area(egypt)) = shape("Egypt") else {
            panic!("Egypt has no area");
        };
        // The Nile delta, Memphis and Ain Shams are in it.
        let ring = &egypt[0];
        let (west, east) = ring.iter().fold((f64::MAX, f64::MIN), |(w, e), [lon, _]| {
            (w.min(*lon), e.max(*lon))
        });
        assert!(west < 31.2 && east > 31.3, "{ring:?}");
        let Some(PlaceShape::Line(jordan)) = shape("Jordan") else {
            panic!("the Jordan has no course");
        };
        // From the Sea of Galilee's south down to the Dead Sea, with its
        // meanders.
        let points: Vec<&[f64; 2]> = jordan.iter().flatten().collect();
        assert!(points.len() > 100, "{}", points.len());
        assert!(points.iter().any(|[_, lat]| *lat < 31.8));
        assert!(points.iter().any(|[_, lat]| *lat > 32.7));
        assert_eq!(shape("Bethel"), None);

        // No Strong's number anywhere in the tables, and Yahweh named, never
        // called "the LORD".
        let yahweh: String = db
            .query_row(
                "SELECT english FROM name_form f JOIN name_entity e USING(entity_id) \
                 WHERE f.hebrew = 'יהוה'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        assert_eq!(yahweh, "Yahweh");
        for (table, column) in [
            ("name_entity", "name || description || summary || origin"),
            ("name_form", "hebrew || english || significance"),
            ("name_location", "kind || label"),
            ("sense", "word || gloss"),
        ] {
            for pattern in ["*[HG][0-9][0-9][0-9][0-9]*", "*LORD*"] {
                let found: i64 = db
                    .query_row(
                        &format!("SELECT count(*) FROM {table} WHERE {column} GLOB ?1"),
                        [pattern],
                        |row| row.get(0),
                    )
                    .unwrap();
                assert_eq!(found, 0, "{table} {pattern}");
            }
        }
    }
}
