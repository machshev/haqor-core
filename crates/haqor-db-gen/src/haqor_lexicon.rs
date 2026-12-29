//! Haqor's own lexicon (ADR 7). The schema and its checks live in
//! [`haqor_core::haqor_lexicon`], shared with the app; the generator uses them
//! from there, and builds the entries into the runtime database here.
//!
//! Three tables for the root entries: `haqor_lexicon` (each entry's id, root
//! and JSON as written), `haqor_lexicon_root` (every root an entry answers to:
//! its own and its words', so Aramaic אֲתַר finds the entry of אשר) and
//! `haqor_lexicon_bdb` (the BDB keys of its words, so a rootless particle
//! finds it too). Three for the name entries: `haqor_lexicon_name` (each with
//! the root entry it links back to), `haqor_lexicon_name_root` (each of its
//! roots, a compound name's every element, with the entry each leads to) and
//! `haqor_lexicon_person` (the people each names, by `name_entity` id).

use std::collections::{HashMap, HashSet};
use std::path::Path;

use anyhow::{Context, Result, bail};
use log::info;
use rusqlite::{Connection, params};
use unicode_normalization::UnicodeNormalization;

pub use haqor_core::haqor_lexicon::*;

const SCHEMA: &str = "
DROP TABLE IF EXISTS haqor_lexicon;
DROP TABLE IF EXISTS haqor_lexicon_root;
DROP TABLE IF EXISTS haqor_lexicon_sedra_root;
DROP TABLE IF EXISTS haqor_lexicon_bdb;
DROP TABLE IF EXISTS haqor_lexicon_name;
DROP TABLE IF EXISTS haqor_lexicon_person;
DROP TABLE IF EXISTS haqor_lexicon_name_root;
CREATE TABLE haqor_lexicon (
    id TEXT PRIMARY KEY,
    root TEXT NOT NULL,
    json TEXT NOT NULL
);
CREATE TABLE haqor_lexicon_root (
    root TEXT NOT NULL,
    id TEXT NOT NULL,
    PRIMARY KEY (root, id)
) WITHOUT ROWID;
-- The SEDRA roots (`syriac_root.root_id`) of an entry's Peshitta words, so
-- a Peshitta word finds its entry by its own root where SEDRA spells two
-- roots alike (ܒܪ son and ܒܪ outside).
CREATE TABLE haqor_lexicon_sedra_root (
    root_id INTEGER NOT NULL,
    id TEXT NOT NULL,
    PRIMARY KEY (root_id, id)
) WITHOUT ROWID;
CREATE TABLE haqor_lexicon_bdb (
    key TEXT PRIMARY KEY,
    id TEXT NOT NULL
) WITHOUT ROWID;
-- A name entry (data/lexicon/names): its id, the id of the root entry it
-- links back to, and its JSON as written.
CREATE TABLE haqor_lexicon_name (
    id TEXT PRIMARY KEY,
    entry TEXT NOT NULL,
    json TEXT NOT NULL
);
CREATE INDEX idx_haqor_lexicon_name_entry ON haqor_lexicon_name(entry);
-- Every root a name entry is formed from (`root` at ord 0, then its
-- `additional_roots`), with the root entry each resolves to, if any: so a
-- compound name is listed under each of its roots.
CREATE TABLE haqor_lexicon_name_root (
    id TEXT NOT NULL,
    ord INTEGER NOT NULL,
    root TEXT NOT NULL,
    entry TEXT,
    PRIMARY KEY (id, ord)
) WITHOUT ROWID;
CREATE INDEX idx_haqor_lexicon_name_root_entry ON haqor_lexicon_name_root(entry);
-- The people (name_entity) each name entry names.
CREATE TABLE haqor_lexicon_person (
    entity_id INTEGER NOT NULL,
    id TEXT NOT NULL,
    PRIMARY KEY (entity_id, id)
) WITHOUT ROWID;
";

/// Check the lexicon in `dir` against the text of `db` and write it into
/// `db`'s tables, replacing what was there. Returns the number of entries.
pub fn build_haqor_lexicon(db: &Connection, dir: &Path, src_texts: &Path) -> Result<usize> {
    let lexicon = read_lexicon(dir)?;
    // After the names build, whose records the name entries name.
    let people = people_records(db)?;
    check_runtime_lexicon(db, &lexicon, src_texts, &people)?;
    let unknown = unknown_bdb_keys(db, "", &lexicon)?;
    if !unknown.is_empty() {
        bail!(
            "the lexicon has {} faults:\n  {}",
            unknown.len(),
            unknown.join("\n  ")
        );
    }
    let sedra = SedraRoots::of(db)?;
    let claims = sedra.claims(&lexicon);
    if !claims.faults.is_empty() {
        bail!(
            "the lexicon has {} Peshitta words whose SEDRA root is unsettled:\n  {}",
            claims.faults.len(),
            claims.faults.join("\n  ")
        );
    }
    let texts = read_entry_texts(dir)?;
    let tx = db.unchecked_transaction()?;
    tx.execute_batch(SCHEMA)?;
    {
        let mut entry_row =
            tx.prepare("INSERT INTO haqor_lexicon (id, root, json) VALUES (?1, ?2, ?3)")?;
        let mut root_row =
            tx.prepare("INSERT OR IGNORE INTO haqor_lexicon_root (root, id) VALUES (?1, ?2)")?;
        let mut bdb_row = tx.prepare("INSERT INTO haqor_lexicon_bdb (key, id) VALUES (?1, ?2)")?;
        let mut sedra_row = tx.prepare(
            "INSERT OR IGNORE INTO haqor_lexicon_sedra_root (root_id, id) VALUES (?1, ?2)",
        )?;
        for (root_id, id) in &claims.roots {
            sedra_row.execute(params![root_id, id])?;
        }
        for entry in &lexicon.entries {
            let (_, json) = texts
                .iter()
                .find(|(id, _)| *id == entry.id)
                .with_context(|| format!("no text for entry `{}`", entry.id))?;
            entry_row.execute(params![entry.id, entry.root, json])?;
            root_row.execute(params![entry.root, entry.id])?;
            for word in &entry.words {
                // A Peshitta word whose letters SEDRA gives to several roots
                // claims its own by id (`haqor_lexicon_sedra_root`) instead.
                if let Some(root) = word.root.as_ref().filter(|_| word.sedra_root.is_empty()) {
                    root_row.execute(params![root, entry.id])?;
                }
                for key in &word.bdb {
                    bdb_row
                        .execute(params![key, entry.id])
                        .with_context(|| format!("BDB key {key} is in two entries"))?;
                }
            }
        }
        let names = read_name_texts(dir)?;
        let mut name_row =
            tx.prepare("INSERT INTO haqor_lexicon_name (id, entry, json) VALUES (?1, ?2, ?3)")?;
        let mut person_row =
            tx.prepare("INSERT INTO haqor_lexicon_person (entity_id, id) VALUES (?1, ?2)")?;
        let mut name_root_row = tx.prepare(
            "INSERT INTO haqor_lexicon_name_root (id, ord, root, entry) VALUES (?1, ?2, ?3, ?4)",
        )?;
        let root_entries = root_entries(&lexicon);
        for name in &lexicon.names {
            let (_, json) = names
                .iter()
                .find(|(id, _)| *id == name.id)
                .with_context(|| format!("no text for name entry `{}`", name.id))?;
            name_row.execute(params![name.id, name.entry, json])?;
            if !name.root.is_empty() {
                name_root_row.execute(params![name.id, 0, name.root, name.entry])?;
                for (ord, root) in name.additional_roots.iter().enumerate() {
                    let entry = root_entries.get(root.as_str()).copied();
                    name_root_row.execute(params![name.id, ord as i64 + 1, root, entry])?;
                }
            }
            for key in &name.people {
                let (entity_id, ..) = people
                    .get(key)
                    .with_context(|| format!("name entry `{}`: no person `{key}`", name.id))?;
                person_row.execute(params![entity_id, name.id])?;
            }
        }
    }
    let wrong = check_review_lexemes(&lexicon, src_texts)?;
    if wrong > 0 {
        bail!("{wrong} invalid reviewed word IDs");
    }
    // In pre-ID databases the original array positions are the initial IDs.
    for table in ["nt_word", "word_info"] {
        if !tx.query_row(
            "SELECT EXISTS(SELECT 1 FROM pragma_table_info(?1) WHERE name='review_word_id')",
            [table],
            |r| r.get::<_, bool>(0),
        )? {
            tx.execute_batch(&format!(
                "ALTER TABLE {table} ADD COLUMN review_word_id INTEGER;
                UPDATE {table} SET review_word_id = lexeme WHERE lexeme IS NOT NULL;"
            ))?;
        }
    }
    tx.execute_batch(include_str!("dictionary.sql"))?;
    let tagged = crate::name_words::tag_people(&tx, src_texts)?;
    let paired = crate::name_words::pair_names(&tx)?;
    let filed = crate::name_words::split_compound_roots(&tx)?;
    let single = crate::name_words::file_single_names(&tx)?;
    tx.commit()?;
    info!(
        "Haqor lexicon: {} entries, {} names; {tagged} Peshitta names tagged with their bearers, \
         {paired} pairs of Syriac and Hebrew name articles, \
         {filed} words of compound names filed under their own roots, \
         {single} one-word names under their articles'",
        lexicon.entries.len(),
        lexicon.names.len()
    );
    Ok(lexicon.entries.len())
}

/// The entry each root key leads to, as a compound name's other roots link
/// to theirs: the entry whose own root it is, else the first (by id) holding
/// a word of that root. [`haqor_core::bible::Bible::haqor_lexicon_entry_for_root`]
/// resolves a key the same way at run time.
fn root_entries(lexicon: &Lexicon) -> HashMap<&str, &str> {
    let mut out: HashMap<&str, &str> = HashMap::new();
    let mut entries: Vec<&Entry> = lexicon.entries.iter().collect();
    entries.sort_by(|a, b| a.id.cmp(&b.id));
    for entry in &entries {
        for word in &entry.words {
            if let Some(root) = word.root.as_deref().filter(|_| word.sedra_root.is_empty()) {
                out.entry(root).or_insert(&entry.id);
            }
        }
    }
    for entry in &entries {
        out.insert(&entry.root, &entry.id);
    }
    out
}

/// Match the article-local word ID and the dictionary form independently.
pub fn check_review_lexemes(lexicon: &Lexicon, src_texts: &Path) -> Result<usize> {
    let root = src_texts.join("Haqor-Review");
    if !root.try_exists()? {
        return Ok(0);
    }
    let nfc = |s: &str| s.nfc().collect::<String>();
    let mut files = Vec::new();
    let mut dirs = vec![root];
    while let Some(dir) = dirs.pop() {
        for entry in std::fs::read_dir(&dir)? {
            let path = entry?.path();
            if path.is_dir() {
                dirs.push(path);
            } else if path.extension().is_some_and(|e| e == "json") {
                files.push(path);
            }
        }
    }
    files.sort();
    let entries: HashMap<_, _> = lexicon.entries.iter().map(|e| (e.id.as_str(), e)).collect();
    let names: HashMap<_, _> = lexicon.names.iter().map(|n| (n.id.as_str(), n)).collect();
    let mut wrong = Vec::new();
    for path in files {
        let packet: serde_json::Value = serde_json::from_str(&std::fs::read_to_string(&path)?)
            .with_context(|| format!("parsing {}", path.display()))?;
        if packet["source"] == "greek" {
            continue;
        }
        for word in packet["words"].as_array().into_iter().flatten() {
            let analysis = &word["analysis"];
            let entry = &analysis["entry"];
            let (Some(id), Some(index)) = (
                entry["existing"]
                    .as_str()
                    .or(entry["draft"]["article_id"].as_str()),
                entry["word"].as_u64(),
            ) else {
                continue;
            };
            let lemma = nfc(analysis["lemma"].as_str().unwrap_or(""));
            // An Aramaic or Syriac name matches its Hebrew name article by its
            // consonants, as haqor-review accepts it.
            let syriac = matches!(analysis["language"].as_str(), Some("arc" | "syc"));
            let fold = haqor_core::data_support::fold_consonants;
            // A name article may share its id with an ordinary one.
            let named = index == 0
                && names.get(id).is_some_and(|n| {
                    nfc(&n.name) == lemma || syriac && fold(&n.name) == fold(&lemma)
                });
            let found = entries
                .get(id)
                .and_then(|e| {
                    e.words
                        .iter()
                        .find(|w| w.word_id.map(u64::from) == Some(index))
                })
                .map(|w| nfc(&w.lemma));
            // An article not published yet is checked when it is.
            let unpublished = !entries.contains_key(id) && !names.contains_key(id);
            if !named && !unpublished && found.as_deref() != Some(lemma.as_str()) {
                wrong.push(format!(
                    "{} position {}: {id} word {index} is {found:?}, reviewed as {lemma}",
                    path.display(),
                    word["position"]
                ));
            }
        }
    }
    if !wrong.is_empty() {
        eprintln!(
            "{} reviewed occurrences name a word ID whose lemma differs; reopen them in haqor-review:\n  {}",
            wrong.len(),
            wrong
                .iter()
                .take(20)
                .cloned()
                .collect::<Vec<_>>()
                .join("\n  ")
        );
    }
    Ok(wrong.len())
}

/// SEDRA's roots by their letters (`syriac_root`): more than one id where
/// SEDRA tells homograph roots apart (ܒܪ "son" 314, "outside" 313).
struct SedraRoots(HashMap<String, Vec<i64>>);

/// What the lexicon's Peshitta words claim of SEDRA's roots.
#[derive(Debug, Default, PartialEq)]
struct SedraClaims {
    /// (SEDRA root id, entry id), for `haqor_lexicon_sedra_root`.
    roots: Vec<(i64, String)>,
    /// A word whose letters SEDRA gives to several roots and that names none
    /// of them, or names one not spelled so.
    faults: Vec<String>,
}

impl SedraRoots {
    /// Empty where the database has no SEDRA (the claims then go unchecked).
    fn of(db: &Connection) -> Result<Self> {
        let mut roots: HashMap<String, Vec<i64>> = HashMap::new();
        let has: bool = db.query_row(
            "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'syriac_root')",
            [],
            |row| row.get(0),
        )?;
        if has {
            let mut stmt = db.prepare("SELECT root, root_id FROM syriac_root ORDER BY root_id")?;
            for row in stmt.query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?)))? {
                let (root, id) = row?;
                roots.entry(root).or_default().push(id);
            }
        }
        Ok(Self(roots))
    }

    /// Each Peshitta (`syc`) word's SEDRA root: the one spelled like its root
    /// (its own `root`, else the entry's), or the one its `sedra_root` names,
    /// which it must where SEDRA spells several roots so.
    fn claims(&self, lexicon: &Lexicon) -> SedraClaims {
        let mut claims = SedraClaims::default();
        if self.0.is_empty() {
            return claims;
        }
        let mut seen = HashSet::new();
        for entry in &lexicon.entries {
            for word in &entry.words {
                let at = || format!("entry `{}`, word {}", entry.id, word.lemma);
                if !word.lang.iter().any(|l| l == "syc") {
                    if !word.sedra_root.is_empty() {
                        claims
                            .faults
                            .push(format!("{}: sedra_root on a word not `syc`", at()));
                    }
                    continue;
                }
                let letters = word.root.as_deref().unwrap_or(&entry.root);
                let ids = self.0.get(letters).map(Vec::as_slice).unwrap_or_default();
                let list = || {
                    ids.iter()
                        .map(i64::to_string)
                        .collect::<Vec<_>>()
                        .join(", ")
                };
                let claimed = match (word.sedra_root.as_slice(), ids) {
                    ([], []) => continue,
                    ([], [id]) => vec![*id],
                    ([], _) => {
                        claims.faults.push(format!(
                            "{}: SEDRA has roots {} spelled {letters}; set sedra_root",
                            at(),
                            list()
                        ));
                        continue;
                    }
                    (named, _) => named.to_vec(),
                };
                for id in claimed {
                    // SEDRA may file the word under a root spelled otherwise
                    // (חַן under חנ in an entry of חננ): any of its roots will do.
                    if !self.0.values().any(|ids| ids.contains(&id)) {
                        claims
                            .faults
                            .push(format!("{}: sedra_root {id} is not a SEDRA root", at()));
                    } else if seen.insert((id, entry.id.clone())) {
                        claims.roots.push((id, entry.id.clone()));
                    }
                }
            }
        }
        claims
    }
}

/// `db gen-haqor-lexicon`: rebuild the lexicon tables of the runtime database
/// at `path` in place and re-stamp it, so syncing it to the app reinstalls it.
pub fn gen_haqor_lexicon(path: &Path, dir: &Path, src_texts: &Path) -> Result<usize> {
    let db = Connection::open(path).with_context(|| format!("opening {}", path.display()))?;
    let entries = build_haqor_lexicon(&db, dir, src_texts)?;
    crate::runtime_db::restamp_built(&db)?;
    Ok(entries)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn review_word_ids_survive_reordering_and_detect_deletion() -> Result<()> {
        let src = std::env::temp_dir().join(format!("haqor-review-lexemes-{}", std::process::id()));
        let dir = src.join("Haqor-Review/ot/1/1");
        std::fs::create_dir_all(&dir)?;
        let word = |position: u32, lemma: &str, index: u32| serde_json::json!({"position":position,"surface":"x","analysis":{"lemma":lemma,"entry":{"existing":"barak","word":index}}});
        let write = |words: Vec<serde_json::Value>| {
            std::fs::write(
                dir.join("1.json"),
                serde_json::json!({"source":"ot","book":1,"chapter":1,"verse":1,"words":words})
                    .to_string(),
            )
        };
        let mut lexicon = Lexicon {
            sources: Vec::new(),
            entries: Vec::new(),
            names: Vec::new(),
        };
        let entry: Entry = serde_json::from_value(serde_json::json!({
            "id":"barak","root":"ברכ","status":"draft","updated":"2026-11-20","gloss":"bless","summary":"",
            "words":[{"word_id":0,"lemma":"בָּרַךְ","pos":"verb","gloss":"bless"},{"word_id":1,"lemma":"בְּרָכָה","pos":"noun","gloss":"blessing"}]
        }))?;
        lexicon.entries.push(entry);
        write(vec![word(0, "בָּרַךְ", 0), word(1, "בְּרָכָה", 1)])?;
        assert_eq!(check_review_lexemes(&lexicon, &src)?, 0);
        lexicon.entries[0].words.reverse();
        assert_eq!(check_review_lexemes(&lexicon, &src)?, 0);
        lexicon.entries[0].words.pop();
        assert_eq!(check_review_lexemes(&lexicon, &src)?, 1);
        write(vec![word(0, "בְּרָכָה", 0), word(1, "בְּרָכָה", 7)])?;
        assert_eq!(check_review_lexemes(&lexicon, &src)?, 2);
        std::fs::remove_dir_all(src)?;
        Ok(())
    }

    #[test]
    fn a_peshitta_word_of_a_homograph_sedra_root_must_name_it() -> Result<()> {
        let sedra = SedraRoots(HashMap::from([
            ("בר".to_string(), vec![313, 314]),
            ("בנא".to_string(), vec![282]),
        ]));
        let lexicon = |words: serde_json::Value| -> Result<Lexicon> {
            let entry: Entry = serde_json::from_value(serde_json::json!({
                "id":"bnh","root":"בנה","status":"draft","updated":"2026-11-30","gloss":"build","summary":"",
                "words": words
            }))?;
            Ok(Lexicon {
                sources: Vec::new(),
                entries: vec![entry],
                names: Vec::new(),
            })
        };
        // An unambiguous root needs no id; a word of no SEDRA root claims none.
        let claims = sedra.claims(&lexicon(serde_json::json!([
            {"lemma":"בְּנָא","lang":"syc","root":"בנא","pos":"verb","gloss":"build"},
            {"lemma":"בָּנָה","pos":"verb","gloss":"build"},
            {"lemma":"בַּנָּיָא","lang":"syc","pos":"noun","gloss":"builder"}
        ]))?);
        assert_eq!(claims.roots, vec![(282, "bnh".to_string())]);
        assert!(claims.faults.is_empty());
        // ܒܪ "son" must say which ܒܪ it is.
        let son =
            serde_json::json!({"lemma":"בְּרָא","lang":"syc","root":"בר","pos":"noun","gloss":"son"});
        let claims = sedra.claims(&lexicon(serde_json::json!([son.clone()]))?);
        assert!(claims.roots.is_empty());
        assert_eq!(claims.faults.len(), 1);
        assert!(claims.faults[0].contains("313, 314"), "{:?}", claims.faults);
        let mut named = son.clone();
        named["sedra_root"] = 314.into();
        let claims = sedra.claims(&lexicon(serde_json::json!([named]))?);
        assert_eq!(claims.roots, vec![(314, "bnh".to_string())]);
        assert!(claims.faults.is_empty());
        // One word may cover several roots.
        let mut both = son.clone();
        both["sedra_root"] = serde_json::json!([313, 314]);
        let claims = sedra.claims(&lexicon(serde_json::json!([both]))?);
        assert_eq!(
            claims.roots,
            vec![(313, "bnh".to_string()), (314, "bnh".to_string())]
        );
        assert!(claims.faults.is_empty());
        // SEDRA may file a word under a root of another spelling; an id it
        // lacks, or one on a Hebrew word, is a fault.
        let mut other = son.clone();
        other["sedra_root"] = 282.into();
        let claims = sedra.claims(&lexicon(serde_json::json!([other]))?);
        assert_eq!(claims.roots, vec![(282, "bnh".to_string())]);
        let mut wrong = son;
        wrong["sedra_root"] = 999.into();
        let hebrew = serde_json::json!({"lemma":"בֵּן","pos":"noun","gloss":"son","sedra_root":314});
        assert_eq!(
            sedra
                .claims(&lexicon(serde_json::json!([wrong, hebrew]))?)
                .faults
                .len(),
            2
        );
        Ok(())
    }
}
