//! Archaeological finds that bear on the Bible: inscriptions naming its
//! people, sites it describes, early copies of its text and other ancient
//! writings that name them, each with the people and places it names and the passages it bears on, every link with its
//! strength and source. Haqor's own curation (`haqor-db-gen`'s `artifacts`
//! module, from `data/artifacts.json`).
//!
//! A find corroborates a person, a place or an event; it is not proof of the
//! Bible as a whole, and finds are not all equally certain, so each link
//! carries its own [`EvidenceStrength`].

use std::collections::{BTreeMap, HashMap};
use std::ops::RangeInclusive;

use rusqlite::{OptionalExtension, Row};

use crate::bible::{Bible, VerseRef, VerseSpan, chapters_range, ref_chapter_verse};
use crate::names::{NameKind, NameSummary};

/// How strongly a find's link holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum EvidenceStrength {
    /// The find names the person in a way that can only be the Bible's, or
    /// matches the passage directly.
    Strong,
    /// Likely, but the reading is restored or damaged, the identification
    /// debated, or the match is to the circumstances rather than the words.
    Reasonable,
    /// Argued for by some, doubted by many.
    Possible,
}

impl EvidenceStrength {
    fn parse(text: &str) -> Self {
        match text {
            "strong" => EvidenceStrength::Strong,
            "reasonable" => EvidenceStrength::Reasonable,
            _ => EvidenceStrength::Possible,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            EvidenceStrength::Strong => "strong",
            EvidenceStrength::Reasonable => "reasonable",
            EvidenceStrength::Possible => "possible",
        }
    }
}

/// A work a link cites.
#[derive(Clone, Debug, PartialEq)]
pub struct ArtifactSource {
    pub id: String,
    pub citation: String,
    pub url: String,
}

/// A person or place a find names.
#[derive(Clone, Debug, PartialEq)]
pub struct ArtifactAttestation {
    /// The person, or the place, it names.
    pub person: NameSummary,
    pub strength: EvidenceStrength,
    /// What the find says and how it matches, a sentence.
    pub how: String,
    /// An [`ArtifactSource::id`].
    pub source: String,
}

/// A passage a find bears on.
#[derive(Clone, Debug, PartialEq)]
pub struct ArtifactPassage {
    pub passage: VerseSpan,
    pub strength: EvidenceStrength,
    pub how: String,
    pub source: String,
}

/// An archaeological find.
#[derive(Clone, Debug, PartialEq)]
pub struct Artifact {
    pub id: u32,
    /// The curation's own id (`mesha-stele`).
    pub key: String,
    pub name: String,
    pub other_names: Vec<String>,
    /// stele, inscription, relief, prism, cylinder, tablet, seal, bulla, coin,
    /// ostracon, papyrus, amulet, ossuary, manuscript, temple, site, or text
    /// (an ancient writing known from its copies).
    pub kind: String,
    /// As a reader would write it: "c. 840 BC".
    pub date: String,
    /// To sort by: negative for BC.
    pub year: i32,
    /// The language or script, and what it is written on where notable.
    pub script: String,
    /// Where it was found, and when, where known; the TIPNR place of the
    /// site where there is one.
    pub found_site: String,
    pub found_year: Option<i32>,
    pub found_place: Option<NameSummary>,
    /// Where it is now, or "In place"; empty where not confirmed.
    pub museum: String,
    /// Its Wikipedia article's title and Wikidata id, where it has them.
    pub wikipedia: String,
    pub wikidata: String,
    pub summary: String,
    pub attestations: Vec<ArtifactAttestation>,
    pub passages: Vec<ArtifactPassage>,
}

/// Every find, in time order, with the works they cite.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Archaeology {
    pub artifacts: Vec<Artifact>,
    pub sources: Vec<ArtifactSource>,
}

/// A find that bears on a chapter, or a run of them: through a passage in it (`verses`), or
/// by naming someone the chapter names (`people`), or both.
#[derive(Clone, Debug, PartialEq)]
pub struct ChapterArtifact {
    pub artifact: Artifact,
    /// The `(chapter, verse)`s its passages cover, in order; empty if it is
    /// here only for the people it names.
    pub verses: Vec<(u8, u8)>,
    /// The people it names who are named in the chapters.
    pub people: Vec<NameSummary>,
}

fn span(first: i64, last: i64) -> VerseSpan {
    let unpack = |r: i64| VerseRef {
        book: (r >> 16) as u8,
        chapter: ((r >> 8) & 255) as u8,
        verse: (r & 255) as u8,
    };
    VerseSpan {
        first: unpack(first),
        last: unpack(last),
    }
}

fn summary_of(row: &Row, at: usize) -> rusqlite::Result<NameSummary> {
    Ok(NameSummary {
        id: row.get(at)?,
        key: row.get(at + 6)?,
        name: row.get(at + 1)?,
        kind: NameKind::parse(&row.get::<_, String>(at + 2)?),
        description: row.get(at + 3)?,
        origin: row.get(at + 4)?,
        occurrences: row.get(at + 5)?,
        new_testament_verses: row.get(at + 7)?,
    })
}

impl Bible {
    /// The columns [`summary_of`] reads, of `data.name_entity e`.
    fn summary_columns(&self) -> rusqlite::Result<String> {
        Ok(format!(
            "e.entity_id, e.name, e.kind, e.description, e.origin, e.occurrences, e.key, {}",
            self.new_testament_verses_sql("e.entity_id")?
        ))
    }

    fn has_artifacts(&self) -> rusqlite::Result<bool> {
        self.conn().query_row(
            "SELECT EXISTS(SELECT 1 FROM data.sqlite_master \
             WHERE type = 'table' AND name = 'artifact')",
            [],
            |row| row.get(0),
        )
    }

    /// Every find, oldest first, each with its links; empty in a database
    /// built before there were any.
    pub fn artifacts(&self) -> rusqlite::Result<Archaeology> {
        if !self.has_artifacts()? {
            return Ok(Archaeology::default());
        }
        let sources = self
            .conn()
            .prepare_cached("SELECT source_id, citation, url FROM data.artifact_source")?
            .query_map([], |row| {
                Ok(ArtifactSource {
                    id: row.get(0)?,
                    citation: row.get(1)?,
                    url: row.get(2)?,
                })
            })?
            .collect::<rusqlite::Result<_>>()?;
        Ok(Archaeology {
            artifacts: self.query_artifacts(None)?,
            sources,
        })
    }

    /// The finds `ids` names (all of them for `None`), oldest first.
    fn query_artifacts(&self, ids: Option<&[u32]>) -> rusqlite::Result<Vec<Artifact>> {
        let conn = self.conn();
        let columns = self.summary_columns()?;
        let mut attestations: HashMap<u32, Vec<ArtifactAttestation>> = HashMap::new();
        let mut stmt = conn.prepare_cached(&format!(
            "SELECT t.artifact_id, t.strength, t.how, t.source, {columns} \
             FROM data.artifact_attestation t JOIN data.name_entity e USING(entity_id) \
             ORDER BY t.artifact_id, t.ord"
        ))?;
        for row in stmt.query_map([], |row| {
            Ok((
                row.get::<_, u32>(0)?,
                ArtifactAttestation {
                    strength: EvidenceStrength::parse(&row.get::<_, String>(1)?),
                    how: row.get(2)?,
                    source: row.get(3)?,
                    person: summary_of(row, 4)?,
                },
            ))
        })? {
            let (id, attestation) = row?;
            attestations.entry(id).or_default().push(attestation);
        }
        let mut passages: HashMap<u32, Vec<ArtifactPassage>> = HashMap::new();
        let mut stmt = conn.prepare_cached(
            "SELECT artifact_id, ref, end_ref, strength, how, source \
             FROM data.artifact_passage ORDER BY artifact_id, ord",
        )?;
        for row in stmt.query_map([], |row| {
            Ok((
                row.get::<_, u32>(0)?,
                ArtifactPassage {
                    passage: span(row.get(1)?, row.get(2)?),
                    strength: EvidenceStrength::parse(&row.get::<_, String>(3)?),
                    how: row.get(4)?,
                    source: row.get(5)?,
                },
            ))
        })? {
            let (id, passage) = row?;
            passages.entry(id).or_default().push(passage);
        }
        let mut place = conn.prepare_cached(&format!(
            "SELECT {columns} FROM data.name_entity e WHERE e.entity_id = ?1"
        ))?;
        let mut stmt = conn.prepare_cached(
            "SELECT artifact_id, key, name, other_names, kind, date, year, script, found_site, \
                    found_year, found_entity, museum, wikipedia, wikidata, summary \
             FROM data.artifact ORDER BY year, artifact_id",
        )?;
        let rows = stmt
            .query_map([], |row| {
                Ok((
                    row.get::<_, Option<u32>>(10)?,
                    Artifact {
                        id: row.get(0)?,
                        key: row.get(1)?,
                        name: row.get(2)?,
                        other_names: row
                            .get::<_, String>(3)?
                            .split("; ")
                            .filter(|n| !n.is_empty())
                            .map(str::to_string)
                            .collect(),
                        kind: row.get(4)?,
                        date: row.get(5)?,
                        year: row.get(6)?,
                        script: row.get(7)?,
                        found_site: row.get(8)?,
                        found_year: row.get(9)?,
                        found_place: None,
                        museum: row.get(11)?,
                        wikipedia: row.get(12)?,
                        wikidata: row.get(13)?,
                        summary: row.get(14)?,
                        attestations: Vec::new(),
                        passages: Vec::new(),
                    },
                ))
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        let mut out = Vec::new();
        for (found_entity, mut artifact) in rows {
            if ids.is_some_and(|ids| !ids.contains(&artifact.id)) {
                continue;
            }
            if let Some(entity) = found_entity {
                artifact.found_place = place
                    .query_row([entity], |row| summary_of(row, 0))
                    .optional()?;
            }
            artifact.attestations = attestations.remove(&artifact.id).unwrap_or_default();
            artifact.passages = passages.remove(&artifact.id).unwrap_or_default();
            out.push(artifact);
        }
        Ok(out)
    }

    /// The finds that bear on a run of chapters of one book: first those with
    /// a passage in them, by the first verse they cover, then those naming
    /// someone the chapters name, oldest first. A famous name reaches far (David is named in
    /// some 250 chapters), so a caller should keep the two apart.
    pub fn chapter_artifacts(
        &self,
        book: u8,
        chapters: RangeInclusive<u8>,
    ) -> rusqlite::Result<Vec<ChapterArtifact>> {
        if !self.has_artifacts()? {
            return Ok(Vec::new());
        }
        let conn = self.conn();
        let (low, high) = chapters_range(book, &chapters);
        // The chapters' verses each find's passages cover, as the corpus
        // numbers them, so a passage running past a chapter's end covers its
        // last verse and goes on into the next.
        let mut verses: BTreeMap<u32, Vec<(u8, u8)>> = BTreeMap::new();
        let mut stmt = conn.prepare_cached(
            "SELECT p.artifact_id, v.ref FROM data.artifact_passage p \
             JOIN data.verse v ON v.ref BETWEEN MAX(p.ref, ?1) AND MIN(p.end_ref, ?2) \
             WHERE p.ref <= ?2 AND p.end_ref >= ?1",
        )?;
        for row in stmt.query_map([low, high], |row| {
            Ok((row.get::<_, u32>(0)?, row.get::<_, i64>(1)?))
        })? {
            let (id, reference) = row?;
            verses
                .entry(id)
                .or_default()
                .push(ref_chapter_verse(reference));
        }
        for covered in verses.values_mut() {
            covered.sort_unstable();
            covered.dedup();
        }
        // The people each find names whom the chapter names, Old Testament
        // word by word and New Testament by verse. Not the places: Jerusalem
        // is named in some 700 chapters, and a find naming it belongs on its
        // page rather than in each.
        let mut people: BTreeMap<u32, Vec<NameSummary>> = BTreeMap::new();
        let columns = self.summary_columns()?;
        let mut stmt = conn.prepare_cached(&format!(
            "SELECT t.artifact_id, {columns} FROM data.artifact_attestation t \
             JOIN data.name_entity e USING(entity_id) \
             WHERE e.kind = 'person' \
               AND (EXISTS(SELECT 1 FROM data.word_name w WHERE w.entity_id = t.entity_id \
                          AND w.ref BETWEEN ?1 AND ?2) \
                OR EXISTS(SELECT 1 FROM data.name_verse v WHERE v.entity_id = t.entity_id \
                          AND v.ref BETWEEN ?1 AND ?2)) \
             ORDER BY t.artifact_id, t.ord"
        ))?;
        for row in stmt.query_map([low, high], |row| {
            Ok((row.get::<_, u32>(0)?, summary_of(row, 1)?))
        })? {
            let (id, person) = row?;
            people.entry(id).or_default().push(person);
        }
        let ids: Vec<u32> = verses.keys().chain(people.keys()).copied().collect();
        let mut found: Vec<ChapterArtifact> = self
            .query_artifacts(Some(&ids))?
            .into_iter()
            .map(|artifact| ChapterArtifact {
                verses: verses.remove(&artifact.id).unwrap_or_default(),
                people: people.remove(&artifact.id).unwrap_or_default(),
                artifact,
            })
            .collect();
        // Passages first, by verse; then the rest in time order, as fetched.
        found.sort_by_key(|f| {
            (
                f.verses.is_empty(),
                f.verses.first().copied().unwrap_or_default(),
            )
        });
        Ok(found)
    }

    /// The finds naming a person, oldest first: for a person's page.
    pub fn person_artifacts(&self, entity_id: u32) -> rusqlite::Result<Vec<Artifact>> {
        if !self.has_artifacts()? {
            return Ok(Vec::new());
        }
        let ids: Vec<u32> = self
            .conn()
            .prepare_cached(
                "SELECT DISTINCT artifact_id FROM data.artifact_attestation WHERE entity_id = ?1",
            )?
            .query_map([entity_id], |row| row.get(0))?
            .collect::<rusqlite::Result<_>>()?;
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        self.query_artifacts(Some(&ids))
    }

    /// The finds found at a place or naming it, oldest first: for a
    /// place's page.
    pub fn place_artifacts(&self, entity_id: u32) -> rusqlite::Result<Vec<Artifact>> {
        if !self.has_artifacts()? {
            return Ok(Vec::new());
        }
        let ids: Vec<u32> = self
            .conn()
            .prepare_cached(
                "SELECT artifact_id FROM data.artifact WHERE found_entity = ?1 \
                 UNION SELECT artifact_id FROM data.artifact_attestation WHERE entity_id = ?1",
            )?
            .query_map([entity_id], |row| row.get(0))?
            .collect::<rusqlite::Result<_>>()?;
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        self.query_artifacts(Some(&ids))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    fn bible() -> Option<Bible> {
        let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
        if !data.join("haqor.db").exists() {
            eprintln!("skipping: data/haqor.db not generated in this checkout");
            return None;
        }
        let bible = Bible::open(&data).unwrap();
        if !bible.has_artifacts().unwrap() {
            eprintln!("skipping: haqor.db has no artifact table");
            return None;
        }
        Some(bible)
    }

    #[test]
    fn every_find_is_listed_oldest_first_with_its_links() {
        let Some(bible) = bible() else { return };
        let Archaeology { artifacts, sources } = bible.artifacts().unwrap();
        assert!(artifacts.len() >= 50, "{}", artifacts.len());
        assert!(artifacts.windows(2).all(|w| w[0].year <= w[1].year));
        let mesha = artifacts.iter().find(|a| a.key == "mesha-stele").unwrap();
        assert_eq!(mesha.attestations[0].person.name, "Mesha");
        assert_eq!(mesha.attestations[0].strength, EvidenceStrength::Strong);
        assert_eq!(mesha.found_place.as_ref().unwrap().name, "Dibon");
        assert_eq!(mesha.passages[0].passage.first.chapter, 3);
        // Every link cites a source the list gives.
        assert!(artifacts.iter().all(|a| {
            a.attestations
                .iter()
                .map(|t| &t.source)
                .chain(a.passages.iter().map(|p| &p.source))
                .all(|s| sources.iter().any(|source| &source.id == s))
        }));
    }

    #[test]
    fn a_chapter_has_its_passages_first_then_its_people() {
        let Some(bible) = bible() else { return };
        // 2 Kings 18: Sennacherib's annals and the Lachish reliefs by passage;
        // Hezekiah's bulla by Hezekiah.
        let found = bible.chapter_artifacts(11, 18..=18).unwrap();
        let keys: Vec<&str> = found.iter().map(|f| f.artifact.key.as_str()).collect();
        let at = |key: &str| keys.iter().position(|k| *k == key).unwrap();
        assert!(at("sennacherib-annals") < at("hezekiah-bulla"), "{keys:?}");
        let annals = &found[at("sennacherib-annals")];
        assert_eq!(annals.verses.first(), Some(&(18, 13)));
        assert_eq!(annals.verses.last(), Some(&(18, 37)), "{:?}", annals.verses);
        let bulla = &found[at("hezekiah-bulla")];
        assert!(bulla.verses.is_empty());
        assert!(bulla.people.iter().any(|p| p.name == "Hezekiah"));
        // A chapter no find bears on.
        assert!(bible.chapter_artifacts(3, 1..=1).unwrap().is_empty());
        // The Isaiah scroll covers every verse of each chapter.
        let isaiah_53 = bible.chapter_artifacts(12, 53..=53).unwrap();
        let scroll = isaiah_53
            .iter()
            .find(|f| f.artifact.key == "isaiah-scroll")
            .unwrap();
        assert_eq!(scroll.verses, (1..=12).map(|v| (53, v)).collect::<Vec<_>>());
        // 1 Samuel 11 has the Samuel scroll's lost paragraph, at verse 1.
        let samuel = bible.chapter_artifacts(9, 11..=11).unwrap();
        let scroll = samuel.iter().find(|f| f.artifact.key == "4qsam-a").unwrap();
        assert!(scroll.verses.contains(&(11, 1)), "{:?}", scroll.verses);
        // Over 2 Kings 18–19 the annals run on past the end of 18.
        let both = bible.chapter_artifacts(11, 18..=19).unwrap();
        let annals = both
            .iter()
            .find(|f| f.artifact.key == "sennacherib-annals")
            .unwrap();
        assert_eq!(annals.verses.first(), Some(&(18, 13)));
        assert!(annals.verses.contains(&(18, 37)), "{:?}", annals.verses);
        assert!(
            annals.verses.iter().any(|v| v.0 == 19),
            "{:?}",
            annals.verses
        );
        assert!(annals.verses.windows(2).all(|w| w[0] < w[1]));
    }

    #[test]
    fn a_person_has_the_finds_naming_them() {
        let Some(bible) = bible() else { return };
        let id: u32 = bible
            .conn()
            .query_row(
                "SELECT entity_id FROM data.name_entity WHERE key = '7izeqiyyaahww@2Ki.16.20'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        let keys: Vec<String> = bible
            .person_artifacts(id)
            .unwrap()
            .into_iter()
            .map(|a| a.key)
            .collect();
        assert!(keys.contains(&"hezekiah-bulla".to_string()), "{keys:?}");
        assert!(keys.contains(&"sennacherib-annals".to_string()), "{keys:?}");
        // Jerusalem, where many were found.
        let jerusalem: u32 = bible
            .conn()
            .query_row(
                "SELECT found_entity FROM data.artifact WHERE key = 'siloam-inscription'",
                [],
                |row| row.get(0),
            )
            .unwrap();
        let found: Vec<String> = bible
            .place_artifacts(jerusalem)
            .unwrap()
            .into_iter()
            .map(|a| a.key)
            .collect();
        assert!(
            found.contains(&"siloam-inscription".to_string()),
            "{found:?}"
        );
        assert!(!found.contains(&"pilate-stone".to_string()), "{found:?}");
        // And those naming it, found elsewhere: the Amarna letters, from Egypt.
        assert!(found.contains(&"amarna-letters".to_string()), "{found:?}");
    }

    #[test]
    fn a_chapter_reaches_finds_by_people_not_places() {
        let Some(bible) = bible() else { return };
        // Joshua 10 names Jerusalem and Lachish, which the Amarna letters
        // name, but no one they name, and no passage of theirs is in it.
        let found = bible.chapter_artifacts(6, 10..=10).unwrap();
        assert!(
            !found
                .iter()
                .any(|f| f.artifact.key == "amarna-letters" && f.verses.is_empty()),
            "{:?}",
            found.iter().map(|f| &f.artifact.key).collect::<Vec<_>>()
        );
        // Mark 6 names Herod Antipas, so Josephus on John the Baptist is there.
        let mark_6 = bible.chapter_artifacts(41, 6..=6).unwrap();
        let john = mark_6
            .iter()
            .find(|f| f.artifact.key == "josephus-john-the-baptist")
            .unwrap();
        assert!(john.people.iter().all(|p| p.kind == NameKind::Person));
    }
}
