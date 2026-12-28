//! Words Haqor itself tags with what they name, where TIPNR's names do not:
//! the animals of scripture, with a record of each, and further words naming a
//! record there is already (Beelzebul for Baal-zebub, "the mountain" where it
//! is Sinai).
//!
//! TIPNR names no animal but Leviathan and Behemoth. The rest are Haqor's own
//! (`src_texts/Haqor-Names/animals.json`, see `ANIMALS.md` beside it): each
//! names its words, as `named_words.json` does for a record of any kind: a
//! Hebrew or Aramaic word in one of its senses (`heb:אֲרִי|lion`), a lemma of the Greek New Testament (`grc:λέων`) or a
//! SEDRA lexeme of the Peshitta (`syr:281`), with the verses where a word is
//! the animal's or is not.

use std::collections::{HashMap, HashSet};
use std::path::Path;

use anyhow::{Context, Result, bail, ensure};
use rusqlite::{Connection, params};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::stepbible::WordTag;

pub const ANIMALS: &str = "Haqor-Names/animals.json";

/// The further words naming records there are already.
pub const NAMED_WORDS: &str = "Haqor-Names/named_words.json";

/// The first `entity_id` of an animal, clear of TIPNR's and of the reviewed
/// names'. Every id from here to [`LAST_ID`] is an animal's.
const FIRST_ID: u32 = 200_000;
const LAST_ID: u32 = 299_999;

/// The packed reference the New Testament starts at.
const NT_START: i64 = 40 << 16;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    animals: Vec<Animal>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Animal {
    key: String,
    /// Its chief word, pointed, or its Greek lemma.
    form: String,
    name: String,
    description: String,
    summary: Vec<String>,
    words: Vec<Word>,
    /// For whoever edits the file.
    #[serde(default, rename = "note")]
    _note: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct NamedFile {
    names: Vec<Named>,
}

/// A record there is already, with further words naming it.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Named {
    key: String,
    /// Its name, checked against the record's.
    name: String,
    words: Vec<Word>,
    /// Why the words name it.
    note: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Word {
    word: String,
    #[serde(default)]
    only: Vec<String>,
    #[serde(default)]
    except: Vec<String>,
}

/// Which text a [`Word`] is of, and the word.
#[derive(Debug, PartialEq)]
enum Lookup<'a> {
    Hebrew { word: &'a str, gloss: &'a str },
    Greek(&'a str),
    Syriac(i64),
}

impl Word {
    fn lookup(&self) -> Result<Lookup<'_>> {
        let at = || format!("`{}` is no word of an animal", self.word);
        let (text, word) = self.word.split_once(':').with_context(at)?;
        Ok(match text {
            "heb" => {
                let (word, gloss) = word.split_once('|').with_context(at)?;
                Lookup::Hebrew { word, gloss }
            }
            "grc" => Lookup::Greek(word),
            "syr" => Lookup::Syriac(word.parse().with_context(at)?),
            _ => bail!(at()),
        })
    }

    /// The occurrences of the word (each its verse and position) which are
    /// the animal's. A verse the file names which has no such word is a
    /// mistake.
    fn chosen(&self, found: Vec<(i64, i64)>) -> Result<Vec<(i64, i64)>> {
        ensure!(!found.is_empty(), "`{}` is nowhere in the text", self.word);
        ensure!(
            self.only.is_empty() || self.except.is_empty(),
            "`{}` has both `only` and `except`",
            self.word
        );
        let verses = |refs: &[String]| -> Result<HashSet<i64>> {
            refs.iter()
                .map(|at| {
                    let (book, chapter, verse) =
                        crate::journeys::parse_ref(at).with_context(|| format!("no verse {at}"))?;
                    let verse =
                        crate::runtime_db::pack_ref(book.into(), chapter.into(), verse.into());
                    ensure!(
                        found.iter().any(|(reference, _)| *reference == verse),
                        "`{}` is not in {at}",
                        self.word
                    );
                    Ok(verse)
                })
                .collect()
        };
        let (only, except) = (verses(&self.only)?, verses(&self.except)?);
        Ok(found
            .into_iter()
            .filter(|(r, _)| !except.contains(r) && (only.is_empty() || only.contains(r)))
            .collect())
    }
}

/// The animals of the file; none where it is not in this checkout.
pub(crate) fn read(src_texts: &Path) -> Result<Vec<Animal>> {
    let path = src_texts.join(ANIMALS);
    if !path.exists() {
        return Ok(Vec::new());
    }
    let file: File = serde_json::from_str(
        &std::fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?,
    )
    .with_context(|| format!("parsing {}", path.display()))?;
    for animal in &file.animals {
        ensure!(
            animal.key.contains('@')
                && !animal.name.trim().is_empty()
                && !animal.description.trim().is_empty()
                && !animal.summary.is_empty()
                && !animal.words.is_empty(),
            "{} in {} lacks a key, name, description, summary or words",
            animal.name,
            path.display()
        );
    }
    Ok(file.animals)
}

/// The further words of the records there are already, each record's id with
/// them; none where the file is not in this checkout.
fn read_named(db: &Connection, src_texts: &Path) -> Result<Vec<(u32, Named)>> {
    let path = src_texts.join(NAMED_WORDS);
    if !path.exists() {
        return Ok(Vec::new());
    }
    let file: NamedFile = serde_json::from_str(
        &std::fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?,
    )
    .with_context(|| format!("parsing {}", path.display()))?;
    let mut entity = db.prepare("SELECT entity_id, name FROM name_entity WHERE key = ?1")?;
    file.names
        .into_iter()
        .map(|named| {
            let (id, name): (u32, String) = entity
                .query_row([&named.key], |r| Ok((r.get(0)?, r.get(1)?)))
                .with_context(|| format!("{} has no record {}", path.display(), named.key))?;
            ensure!(
                name == named.name && !named.note.trim().is_empty(),
                "{} has {} as {}, which is {name}, or gives no note of why",
                path.display(),
                named.key,
                named.name
            );
            Ok((id, named))
        })
        .collect()
}

/// The animals as records beside TIPNR's, whose keys theirs may not repeat.
pub(crate) fn extend(records: &mut Vec<Value>, animals: &[Animal]) -> Result<()> {
    let mut keys: HashSet<String> = records
        .iter()
        .filter_map(|r| r["key"].as_str().map(String::from))
        .collect();
    for (id, animal) in (FIRST_ID..=LAST_ID).zip(animals) {
        ensure!(
            keys.insert(animal.key.clone()),
            "the animal {} has the key of another record, {}",
            animal.name,
            animal.key
        );
        records.push(json!({
            "id": id, "key": animal.key, "name": animal.name, "kind": "other",
            "category": "Animal", "description": animal.description,
            "summary": animal.summary.join("\n"),
            "forms": [{"hebrew": animal.form, "english": [animal.name], "significance": "Named"}],
        }));
    }
    Ok(())
}

/// Tag the Old Testament's words with the animals they name, and with the
/// records `named_words.json` has them name, by the senses TAHOT gives them
/// (`tags`, whose senses `dir` lists). Run once the names are tagged and
/// reviewed: a word already naming a person or place does not name an animal.
/// Any other word claimed twice is a mistake. Returns how many it tagged.
pub(crate) fn tag_hebrew(
    db: &Connection,
    src_texts: &Path,
    dir: &Path,
    tags: &[(i64, i64, WordTag)],
) -> Result<usize> {
    let animals = read(src_texts)?;
    let named = read_named(db, src_texts)?;
    if animals.is_empty() && named.is_empty() {
        return Ok(0);
    }
    let senses = std::fs::read_to_string(dir.join(crate::stepbible::PREPARED_SENSES))
        .context("reading the senses of TAHOT's words")?;
    let mut ids: HashMap<(&str, &str), Vec<u32>> = HashMap::new();
    for line in senses.lines() {
        let fields: Vec<&str> = line.split('\t').collect();
        let [id, _, word, _, gloss] = fields[..] else {
            bail!("`{line}` is not a sense");
        };
        ids.entry((word, gloss)).or_default().push(id.parse()?);
    }
    let mut occurrences: HashMap<u32, Vec<(i64, i64)>> = HashMap::new();
    for (reference, position, tag) in tags {
        if let Some(sense) = tag.sense {
            occurrences
                .entry(sense)
                .or_default()
                .push((*reference, *position));
        }
    }
    let mut claim = Claims::new(db, "word_name")?;
    let mut tag =
        db.prepare("INSERT INTO word_name(ref, position, entity_id) VALUES (?1, ?2, ?3)")?;
    let mut tagged = 0;
    let named = named.iter().map(|(id, n)| (*id, &n.name, &n.words));
    let animals = (FIRST_ID..)
        .zip(&animals)
        .map(|(id, a)| (id, &a.name, &a.words));
    for (id, name, words) in named.chain(animals) {
        for word in words {
            let Lookup::Hebrew {
                word: hebrew,
                gloss,
            } = word.lookup()?
            else {
                continue;
            };
            let found = ids
                .get(&(hebrew, gloss))
                .into_iter()
                .flatten()
                .filter_map(|sense| occurrences.get(sense))
                .flatten()
                .copied()
                .collect();
            for at in word.chosen(found).with_context(|| name.clone())? {
                if claim.free(at, id).with_context(|| name.clone())? {
                    tag.execute(params![at.0, at.1, id])?;
                    tagged += 1;
                }
            }
        }
    }
    Ok(tagged)
}

/// Tag the New Testament's words, Greek and Syriac, with the animals they
/// name, in place of what an earlier run tagged, and with the records
/// `named_words.json` has them name, and note the verses. Run
/// after each step that rebuilds either text's names, on whichever of the two
/// the database has by then.
pub(crate) fn tag_new_testament(db: &Connection, src_texts: &Path) -> Result<()> {
    let has = |table| crate::translation::has_table(db, table);
    if !has("name_entity")? {
        return Ok(());
    }
    let (greek, syriac) = (has("greek_word")?, has("nt_word")? && has("syriac_word")?);
    let range = params![FIRST_ID, LAST_ID, NT_START];
    db.execute(
        "DELETE FROM word_name WHERE entity_id BETWEEN ?1 AND ?2 AND ref >= ?3",
        range,
    )?;
    db.execute(
        "DELETE FROM name_verse WHERE entity_id BETWEEN ?1 AND ?2 AND ref >= ?3",
        range,
    )?;
    if greek {
        db.execute(
            "UPDATE greek_word SET entity_id = NULL WHERE entity_id BETWEEN ?1 AND ?2",
            [FIRST_ID, LAST_ID],
        )?;
    }
    let mut entity = db.prepare("SELECT entity_id FROM name_entity WHERE key = ?1")?;
    let mut verse = db.prepare(
        "INSERT INTO name_verse(entity_id, ref, words) SELECT ?1, ?2, 1 \
         WHERE EXISTS (SELECT 1 FROM verse WHERE ref = ?2) ON CONFLICT(entity_id, ref) DO UPDATE SET words = max(words, 1)",
    )?;
    let mut greek_claim = greek.then(|| Claims::new(db, "greek_word")).transpose()?;
    let mut syriac_claim = Claims::new(db, "word_name")?;
    let mut names: Vec<(u32, String, Vec<Word>)> = read_named(db, src_texts)?
        .into_iter()
        .map(|(id, n)| (id, n.name, n.words))
        .collect();
    for animal in read(src_texts)? {
        let id = entity
            .query_row([&animal.key], |r| r.get(0))
            .with_context(|| format!("{} has no record: run `db gen-names`", animal.key))?;
        names.push((id, animal.name, animal.words));
    }
    for (id, name, words) in names {
        for word in &words {
            let (sql, tag, claim, of): (_, _, _, &dyn rusqlite::ToSql) = match &word.lookup()? {
                Lookup::Greek(lemma) if greek => (
                    "SELECT ref, position FROM greek_word JOIN greek_lemma USING(lemma_id) \
                     WHERE lemma = ?1",
                    "UPDATE greek_word SET entity_id = ?3 WHERE ref = ?1 AND position = ?2",
                    greek_claim.as_mut().expect("the Greek is there"),
                    &lemma.to_string(),
                ),
                Lookup::Syriac(lexeme) if syriac => (
                    "SELECT ref, ord FROM nt_word JOIN syriac_word USING(word_id) \
                     WHERE lexeme_id = ?1",
                    "INSERT INTO word_name(ref, position, entity_id) VALUES (?1, ?2, ?3)",
                    &mut syriac_claim,
                    &{ *lexeme },
                ),
                _ => continue,
            };
            let found = db
                .prepare_cached(sql)?
                .query_map([of], |r| Ok((r.get(0)?, r.get(1)?)))?
                .collect::<rusqlite::Result<_>>()?;
            for at in word.chosen(found).with_context(|| name.clone())? {
                if claim.free(at, id).with_context(|| name.clone())? {
                    db.prepare_cached(tag)?.execute(params![at.0, at.1, id])?;
                    verse.execute(params![id, at.0])?;
                }
            }
        }
    }
    Ok(())
}

/// The words of a text that name something already.
struct Claims(HashMap<(i64, i64), u32>);

impl Claims {
    fn new(db: &Connection, table: &str) -> Result<Self> {
        Ok(Self(
            db.prepare(&format!(
                "SELECT ref, position, entity_id FROM {table} WHERE entity_id IS NOT NULL"
            ))?
            .query_map([], |r| Ok(((r.get(0)?, r.get(1)?), r.get(2)?)))?
            .collect::<rusqlite::Result<_>>()?,
        ))
    }

    /// Whether the word is free for `id`, whose it then is. One naming a
    /// person or place is not an animal's, and one `id` has already needs no
    /// more; any other claim to a word that names something is a mistake.
    fn free(&mut self, at: (i64, i64), id: u32) -> Result<bool> {
        let animal = |id| (FIRST_ID..=LAST_ID).contains(&id);
        match self.0.get(&at) {
            None => {
                self.0.insert(at, id);
                Ok(true)
            }
            Some(&other) => {
                ensure!(
                    other == id || (animal(id) && !animal(other)),
                    "word {} of {}:{} in book {} names record {other} already",
                    at.1,
                    (at.0 >> 8) & 255,
                    at.0 & 255,
                    at.0 >> 16
                );
                Ok(false)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn word(json: Value) -> Word {
        serde_json::from_value(json).unwrap()
    }

    #[test]
    fn a_word_is_of_one_text() {
        assert_eq!(
            word(json!({"word": "heb:אֲרִי|lion"})).lookup().unwrap(),
            Lookup::Hebrew {
                word: "אֲרִי",
                gloss: "lion"
            }
        );
        assert_eq!(
            word(json!({"word": "syr:281"})).lookup().unwrap(),
            Lookup::Syriac(281)
        );
        for bad in ["heb:אֲרִי", "syr:lion", "lat:leo", "leo"] {
            assert!(word(json!({"word": bad})).lookup().is_err(), "{bad}");
        }
    }

    #[test]
    fn verses_narrow_a_words_occurrences() {
        let found = || vec![((1 << 16) + (1 << 8) + 1, 3), ((1 << 16) + (1 << 8) + 2, 5)];
        let chosen = |json| word(json).chosen(found());
        assert_eq!(chosen(json!({"word": "syr:1"})).unwrap(), found());
        assert_eq!(
            chosen(json!({"word": "syr:1", "only": ["Gen.1.2"]})).unwrap(),
            found()[1..]
        );
        assert_eq!(
            chosen(json!({"word": "syr:1", "except": ["Gen.1.2"]})).unwrap(),
            found()[..1]
        );
        // A verse without the word, both lists, or a word nowhere at all.
        assert!(chosen(json!({"word": "syr:1", "except": ["Gen.1.3"]})).is_err());
        assert!(
            chosen(json!({"word": "syr:1", "only": ["Gen.1.1"], "except": ["Gen.1.2"]})).is_err()
        );
        assert!(word(json!({"word": "syr:1"})).chosen(Vec::new()).is_err());
    }
    #[test]
    fn only_an_animal_gives_way_to_another_name() {
        let mut claims = Claims(HashMap::from([((1, 1), 7)]));
        assert!(!claims.free((1, 1), FIRST_ID).unwrap());
        assert!(!claims.free((1, 1), 7).unwrap());
        assert!(claims.free((1, 1), 8).is_err());
        assert!(claims.free((1, 2), FIRST_ID).unwrap());
        assert!(claims.free((1, 2), FIRST_ID + 1).is_err());
    }
}
