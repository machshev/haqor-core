//! Words Haqor itself tags with what they name, where TIPNR's names do not:
//! the animals of scripture, with a record of each, and further words naming a
//! record there is already (Beelzebul for Baal-zebub, "the mountain" where it
//! is Sinai).
//!
//! TIPNR names no animal but Leviathan and Behemoth, and only the false gods
//! with a name of their own. The rest are Haqor's, as are the Elohim,
//! "mighty ones", and the angels so called (`animals.json`, `false_gods.json`,
//! `elohim.json` and `angels.json` of `src_texts/Haqor-Names`, see `RECORDS.md`
//! beside them): each names its words, as `named_words.json` does for a record of any kind: a
//! Hebrew or Aramaic word in one of its senses (`heb:אֲרִי|lion`), the Old
//! Testament's words written with certain consonants (`cons:אלהיהמ`), a lemma
//! of the Greek New Testament (`grc:λέων`) or a SEDRA lexeme of the Peshitta
//! (`syr:281`), with the verses where a word is the record's or is not.

use std::collections::{HashMap, HashSet};
use std::path::Path;

use anyhow::{Context, Result, bail, ensure};
use rusqlite::{Connection, OptionalExtension, params};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::stepbible::WordTag;

/// The files of Haqor's own records: the category each is of, and the first
/// `entity_id` of its records, clear of TIPNR's and of the reviewed names'.
const RECORDS: [(&str, &str, u32); 4] = [
    ("Haqor-Names/animals.json", "Animal", FIRST_ID),
    ("Haqor-Names/false_gods.json", "False god", FIRST_GOD),
    ("Haqor-Names/elohim.json", "Title", 400_000),
    ("Haqor-Names/angels.json", "Angel", 500_000),
];

/// The further words naming records there are already.
pub const NAMED_WORDS: &str = "Haqor-Names/named_words.json";

/// Every id from here to [`LAST_ID`] is one of [`RECORDS`]', the animals' first.
const FIRST_ID: u32 = 200_000;
const FIRST_GOD: u32 = 300_000;
const LAST_ID: u32 = 599_999;

/// Yahweh's record, which TIPNR gives nearly every אֱלֹהִים.
const YAHWEH: &str = "yhwh@Gen.1.1";

/// The packed reference the New Testament starts at.
const NT_START: i64 = 40 << 16;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct File {
    records: Vec<Thing>,
}

/// A record of Haqor's own, with the words naming it.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Thing {
    #[serde(skip)]
    id: u32,
    #[serde(skip)]
    category: &'static str,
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
    /// Words tagged as Yahweh which name no one: "a god to Pharaoh".
    #[serde(default)]
    unnamed: Vec<Unnamed>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Unnamed {
    words: Vec<Word>,
    note: String,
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
    /// Verses, or one word of a verse by its place in it from 1 (`Exo.7.1#7`).
    #[serde(default)]
    only: Vec<String>,
    #[serde(default)]
    except: Vec<String>,
}

/// Which text a [`Word`] is of, and the word.
#[derive(Debug, PartialEq)]
enum Lookup<'a> {
    Hebrew {
        word: &'a str,
        gloss: &'a str,
    },
    /// Its consonants, prefixes and suffixes with them, final letters plain.
    Consonants(&'a str),
    Greek(&'a str),
    Syriac(i64),
}

impl Word {
    fn lookup(&self) -> Result<Lookup<'_>> {
        let at = || format!("`{}` is no word of a text", self.word);
        let (text, word) = self.word.split_once(':').with_context(at)?;
        Ok(match text {
            "heb" => {
                let (word, gloss) = word.split_once('|').with_context(at)?;
                Lookup::Hebrew { word, gloss }
            }
            "cons" => {
                ensure!(
                    !self.only.is_empty(),
                    "`{}` is of no one sense, and needs `only`",
                    self.word
                );
                Lookup::Consonants(word)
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
        let places = |refs: &[String]| -> Result<HashSet<(i64, i64)>> {
            let mut out = HashSet::new();
            for at in refs {
                let (verse, nth) = match at.split_once('#') {
                    None => (at.as_str(), None),
                    Some((verse, nth)) => (verse, Some(nth.parse::<i64>()?)),
                };
                let (book, chapter, verse) =
                    crate::journeys::parse_ref(verse).with_context(|| format!("no verse {at}"))?;
                let verse = crate::runtime_db::pack_ref(book.into(), chapter.into(), verse.into());
                // The Old Testament's positions count from 0, the New's from 1.
                let first = i64::from(verse < NT_START);
                let before = out.len();
                out.extend(found.iter().filter(|(reference, position)| {
                    *reference == verse && nth.is_none_or(|n| n == position + first)
                }));
                ensure!(out.len() > before, "`{}` is not in {at}", self.word);
            }
            Ok(out)
        };
        let (only, except) = (places(&self.only)?, places(&self.except)?);
        Ok(found
            .into_iter()
            .filter(|at| !except.contains(at) && (self.only.is_empty() || only.contains(at)))
            .collect())
    }
}

/// The records of the files; none of a file not in this checkout.
pub(crate) fn read(src_texts: &Path) -> Result<Vec<Thing>> {
    let mut out = Vec::new();
    for (path, category, first) in RECORDS {
        let path = src_texts.join(path);
        if !path.exists() {
            continue;
        }
        let file: File = serde_json::from_str(
            &std::fs::read_to_string(&path)
                .with_context(|| format!("reading {}", path.display()))?,
        )
        .with_context(|| format!("parsing {}", path.display()))?;
        for (id, mut thing) in (first..).zip(file.records) {
            ensure!(
                thing.key.contains('@')
                    && !thing.name.trim().is_empty()
                    && !thing.description.trim().is_empty()
                    && !thing.summary.is_empty()
                    && !thing.words.is_empty(),
                "{} in {} lacks a key, name, description, summary or words",
                thing.name,
                path.display()
            );
            (thing.id, thing.category) = (id, category);
            out.push(thing);
        }
    }
    Ok(out)
}

/// The words of [`NAMED_WORDS`]: each record's id with its own, and those that
/// name no one.
type NamedWords = (Vec<(u32, Named)>, Vec<Unnamed>);

/// The further words of the records there are already, each record's id with
/// them, and the words that name no one; none where the file is not in this
/// checkout.
fn read_named(db: &Connection, src_texts: &Path) -> Result<NamedWords> {
    let path = src_texts.join(NAMED_WORDS);
    if !path.exists() {
        return Ok(Default::default());
    }
    let file: NamedFile = serde_json::from_str(
        &std::fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?,
    )
    .with_context(|| format!("parsing {}", path.display()))?;
    ensure!(
        file.unnamed.iter().all(|u| !u.note.trim().is_empty()),
        "{} takes a name from words without a note of why",
        path.display()
    );
    let mut entity = db.prepare("SELECT entity_id, name FROM name_entity WHERE key = ?1")?;
    let names = file
        .names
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
        .collect::<Result<_>>()?;
    Ok((names, file.unnamed))
}

/// The things as records beside TIPNR's, whose keys theirs may not repeat.
pub(crate) fn extend(records: &mut Vec<Value>, things: &[Thing]) -> Result<()> {
    let mut keys: HashSet<String> = records
        .iter()
        .filter_map(|r| r["key"].as_str().map(String::from))
        .collect();
    for thing in things {
        ensure!(
            keys.insert(thing.key.clone()),
            "{} has the key of another record, {}",
            thing.name,
            thing.key
        );
        records.push(json!({
            "id": thing.id, "key": thing.key, "name": thing.name, "kind": "other",
            "category": thing.category, "description": thing.description,
            "summary": thing.summary.join("\n"),
            "forms": [{"hebrew": thing.form, "english": [thing.name], "significance": "Named"}],
        }));
    }
    Ok(())
}

/// Tag the Old Testament's words with Haqor's own records, and with the
/// records `named_words.json` has them name, by the senses TAHOT gives them
/// (`tags`, whose senses `dir` lists). Run once the names are tagged and
/// reviewed: a word already naming a person or place does not name an animal.
/// Any other word claimed twice is a mistake, but for one tagged as Yahweh where
/// a verse is given. Returns how many it tagged or freed.
pub(crate) fn tag_hebrew(
    db: &Connection,
    src_texts: &Path,
    dir: &Path,
    tags: &[(i64, i64, WordTag)],
) -> Result<usize> {
    let things = read(src_texts)?;
    let (named, unnamed) = read_named(db, src_texts)?;
    if things.is_empty() && named.is_empty() && unnamed.is_empty() {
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
    let mut spelt = db.prepare(
        "SELECT w.ref, w.position FROM word w JOIN surface s USING(surface_id) \
         WHERE s.cons = ?1 AND w.ref < ?2",
    )?;
    // The word's occurrences which are the record's; none of a New Testament's.
    let mut chosen = |word: &Word| -> Result<Vec<(i64, i64)>> {
        let found = match word.lookup()? {
            Lookup::Hebrew {
                word: hebrew,
                gloss,
            } => ids
                .get(&(hebrew, gloss))
                .into_iter()
                .flatten()
                .filter_map(|sense| occurrences.get(sense))
                .flatten()
                .copied()
                .collect(),
            Lookup::Consonants(cons) => spelt
                .query_map(params![cons, NT_START], |r| Ok((r.get(0)?, r.get(1)?)))?
                .collect::<rusqlite::Result<_>>()?,
            Lookup::Greek(_) | Lookup::Syriac(_) => return Ok(Vec::new()),
        };
        word.chosen(found)
    };
    let mut claim = Claims::new(db, "word_name")?;
    let mut tagged = 0;
    let mut free = db.prepare("DELETE FROM word_name WHERE ref = ?1 AND position = ?2")?;
    for Unnamed { words, note } in &unnamed {
        for word in words {
            let words = chosen(word).with_context(|| note.clone())?;
            ensure!(!words.is_empty(), "`{}` is not Hebrew: {note}", word.word);
            for at in words {
                ensure!(
                    claim.release(at),
                    "`{}` names Yahweh no longer at {at:?}: {note}",
                    word.word
                );
                free.execute([at.0, at.1])?;
                tagged += 1;
            }
        }
    }
    let mut tag = db.prepare(
        "INSERT INTO word_name(ref, position, entity_id) VALUES (?1, ?2, ?3) \
         ON CONFLICT(ref, position) DO UPDATE SET entity_id = excluded.entity_id",
    )?;
    let named = named.iter().map(|(id, n)| (*id, &n.name, &n.words));
    // The false gods first: the golden calf is no animal.
    let things = things.iter().rev().map(|t| (t.id, &t.name, &t.words));
    for (id, name, words) in named.chain(things) {
        for word in words {
            for at in chosen(word).with_context(|| name.clone())? {
                if claim
                    .free(at, id, !word.only.is_empty())
                    .with_context(|| name.clone())?
                {
                    tag.execute(params![at.0, at.1, id])?;
                    tagged += 1;
                }
            }
        }
    }
    Ok(tagged)
}

/// Tag the New Testament's words, Greek and Syriac, with Haqor's own
/// records, in place of what an earlier run tagged, and with the records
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
    let mut verse = db.prepare(
        "INSERT INTO name_verse(entity_id, ref, words) SELECT ?1, ?2, 1 \
         WHERE EXISTS (SELECT 1 FROM verse WHERE ref = ?2) ON CONFLICT(entity_id, ref) DO UPDATE SET words = max(words, 1)",
    )?;
    let mut greek_claim = greek.then(|| Claims::new(db, "greek_word")).transpose()?;
    let mut syriac_claim = Claims::new(db, "word_name")?;
    let mut names: Vec<(u32, String, Vec<Word>)> = read_named(db, src_texts)?
        .0
        .into_iter()
        .map(|(id, n)| (id, n.name, n.words))
        .collect();
    let known = db.prepare("SELECT 1 FROM name_entity WHERE entity_id = ?1 AND key = ?2");
    let mut known = known?;
    for thing in read(src_texts)?.into_iter().rev() {
        ensure!(
            known.exists(params![thing.id, thing.key])?,
            "{} has no record: run `db gen-names`",
            thing.key
        );
        names.push((thing.id, thing.name, thing.words));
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
                if claim.free(at, id, false).with_context(|| name.clone())? {
                    db.prepare_cached(tag)?.execute(params![at.0, at.1, id])?;
                    verse.execute(params![id, at.0])?;
                }
            }
        }
    }
    Ok(())
}

/// The words of a text that name something already, and Yahweh's id.
struct Claims(HashMap<(i64, i64), u32>, Option<u32>);

impl Claims {
    fn new(db: &Connection, table: &str) -> Result<Self> {
        Ok(Self(
            db.prepare(&format!(
                "SELECT ref, position, entity_id FROM {table} WHERE entity_id IS NOT NULL"
            ))?
            .query_map([], |r| Ok(((r.get(0)?, r.get(1)?), r.get(2)?)))?
            .collect::<rusqlite::Result<_>>()?,
            db.query_row(
                "SELECT entity_id FROM name_entity WHERE key = ?1",
                [YAHWEH],
                |r| r.get(0),
            )
            .optional()?,
        ))
    }

    /// Whether the word named Yahweh, whom it then does not.
    fn release(&mut self, at: (i64, i64)) -> bool {
        self.0.get(&at).copied() == self.1 && self.0.remove(&at).is_some()
    }

    /// Whether the word is free for `id`, whose it then is. One naming anything
    /// else is not an animal's, and one `id` has already needs no more. One
    /// TIPNR gives Yahweh may be taken from him where the verse is `told`. Any
    /// other claim to a word that names something is a mistake.
    fn free(&mut self, at: (i64, i64), id: u32, told: bool) -> Result<bool> {
        let animal = |id| (FIRST_ID..FIRST_GOD).contains(&id);
        if let Some(&other) = self.0.get(&at)
            && !(told && !animal(id) && Some(other) == self.1 && other != id)
        {
            ensure!(
                other == id || (animal(id) && !animal(other)),
                "word {} of {}:{} in book {} names record {other} already",
                at.1,
                (at.0 >> 8) & 255,
                at.0 & 255,
                at.0 >> 16
            );
            return Ok(false);
        }
        self.0.insert(at, id);
        Ok(true)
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
    fn a_word_is_told_by_its_place() {
        let (ot, nt) = ((1 << 16) + (1 << 8) + 1, NT_START + (1 << 8) + 1);
        // From 0 in the Old Testament, and from 1 in the New.
        let found = vec![(ot, 3), (ot, 5), (nt, 3)];
        let chosen =
            |at: &str| word(json!({"word": "cons:אלהימ", "only": [at]})).chosen(found.clone());
        assert_eq!(chosen("Gen.1.1#4").unwrap(), [(ot, 3)]);
        assert_eq!(chosen("Mat.1.1#3").unwrap(), [(nt, 3)]);
        assert!(chosen("Gen.1.1#5").is_err());
        // A spelling is of no one sense, so its verses are to be told.
        assert!(word(json!({"word": "cons:אלהימ"})).lookup().is_err());
    }

    #[test]
    fn a_word_is_claimed_once() {
        let mut claims = Claims(HashMap::from([((1, 1), 7), ((1, 3), 1)]), Some(1));
        assert!(!claims.free((1, 1), FIRST_ID, false).unwrap());
        assert!(!claims.free((1, 1), 7, false).unwrap());
        assert!(claims.free((1, 1), 8, true).is_err());
        assert!(claims.free((1, 2), FIRST_ID, false).unwrap());
        assert!(claims.free((1, 2), FIRST_ID + 1, false).is_err());
        // Yahweh's word is another's only where its verse is told.
        assert!(claims.free((1, 3), 8, false).is_err());
        assert!(claims.free((1, 3), 8, true).unwrap());
        assert!(!claims.release((1, 3)));
    }
}
