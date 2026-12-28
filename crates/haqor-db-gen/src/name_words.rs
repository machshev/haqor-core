//! What the review's name articles say of the words of the text they name.
//!
//! - `word_name` gains the person each name of the New Testament names. STEP
//!   Bible does not tag the Peshitta word by word, but TIPNR lists who each
//!   verse names (`name_verse`) and the review gives each name its article,
//!   which lists its bearers: a word names the one bearer of its article whom
//!   its verse names. Where none or several are, `NT_WORDS` says whom the
//!   word names.
//! - `haqor_lexicon_name_pair` joins a Syriac name article to the Hebrew one
//!   of the same name (ܒܠܥܡ and בִּלְעָם), so a name's occurrences reach
//!   across both testaments however SEDRA files it.
//! - `word_info` files each word of a name of several (קִרְיַת חֻצוֹת) under
//!   the root of the part of the name it is, where the review filed them all
//!   under one root, or under the whole name's letters.
//!   A name of one word filed under its letters goes under its article's root.

use std::collections::{BTreeMap, HashSet};
use std::path::Path;

use anyhow::{Context, Result, bail, ensure};
use haqor_core::data_support::fold_consonants;
use rusqlite::{Connection, OptionalExtension, params};
use serde_json::Value;

const NT_START: i64 = 40 << 16;

/// The words of the New Testament whose bearers are told one by one: verse,
/// position, word and the bearer's key, tab-separated.
const NT_WORDS: &str = "Haqor-Names/nt_words.tsv";

const PAIR_SCHEMA: &str = "
DROP TABLE IF EXISTS haqor_lexicon_name_pair;
-- A Syriac name article and the Hebrew articles of the same name, the one
-- most used in the Old Testament at ord 0.
CREATE TABLE haqor_lexicon_name_pair (
    syriac TEXT NOT NULL,
    ord INTEGER NOT NULL,
    hebrew TEXT NOT NULL,
    PRIMARY KEY (syriac, ord)
) WITHOUT ROWID;
CREATE INDEX idx_haqor_lexicon_name_pair_hebrew ON haqor_lexicon_name_pair(hebrew);
";

/// Tag the Peshitta's names with the people they name, replacing the tags an
/// earlier build gave. The verses whose names were reviewed one by one
/// (`reviewed_name_verse`) keep the review's. Returns how many were tagged.
pub fn tag_people(db: &Connection, src_texts: &Path) -> Result<usize> {
    db.execute("DELETE FROM name_verse WHERE words = 0", [])?;
    // Every tag of an unreviewed New Testament verse is this function's.
    db.execute(
        "DELETE FROM word_name WHERE ref >= ?1 AND ref NOT IN (SELECT ref FROM reviewed_name_verse)",
        [NT_START],
    )?;
    db.execute(
        "INSERT INTO word_name(ref, position, entity_id) \
         SELECT n.ref, n.ord, min(p.entity_id) FROM nt_word n \
         JOIN haqor_lexicon_person p ON p.id = n.entry_id \
         JOIN name_verse v ON v.entity_id = p.entity_id AND v.ref = n.ref \
         WHERE n.ref NOT IN (SELECT ref FROM reviewed_name_verse) \
         GROUP BY n.ref, n.ord HAVING count(*) = 1",
        [],
    )?;
    let path = src_texts.join(NT_WORDS);
    if path.exists() {
        std::fs::read_to_string(&path)
            .map_err(Into::into)
            .and_then(|text| tag_words(db, &text))
            .with_context(|| format!("reading {}", path.display()))?;
    }
    crate::tagged_words::tag_new_testament(db, src_texts)?;
    Ok(db.query_row(
        "SELECT count(*) FROM word_name \
         WHERE ref >= ?1 AND ref NOT IN (SELECT ref FROM reviewed_name_verse)",
        [NT_START],
        |r| r.get::<_, u32>(0),
    )? as usize)
}

/// Tag the words `text` (`NT_WORDS`) lists, each checked against the
/// Peshitta, over what their articles say; a verse whose names are reviewed
/// keeps the review's. A verse TIPNR does not have naming the bearer, where
/// only the Peshitta does, joins `name_verse` with no words of TIPNR's.
fn tag_words(db: &Connection, text: &str) -> Result<()> {
    let mut word_at = db.prepare(
        "SELECT s.word, EXISTS(SELECT 1 FROM reviewed_name_verse r WHERE r.ref = n.ref) \
         FROM nt_word n JOIN syriac_word s USING(word_id) WHERE n.ref = ?1 AND n.ord = ?2",
    )?;
    let mut entity = db.prepare("SELECT entity_id FROM name_entity WHERE key = ?1")?;
    let mut tag = db.prepare(
        "INSERT OR REPLACE INTO word_name(ref, position, entity_id) VALUES (?1, ?2, ?3)",
    )?;
    let mut verse = db.prepare(
        "INSERT INTO name_verse(entity_id, ref, words) VALUES (?1, ?2, 0) ON CONFLICT DO NOTHING",
    )?;
    for line in text
        .lines()
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
    {
        let fields: Vec<&str> = line.split('\t').collect();
        let [at, position, word, key] = fields[..] else {
            bail!("`{line}` is not a verse, position, word and key");
        };
        let (book, chapter, number) =
            crate::journeys::parse_ref(at).with_context(|| format!("no verse {at}"))?;
        let reference = crate::runtime_db::pack_ref(book.into(), chapter.into(), number.into());
        let position: i64 = position.parse().with_context(|| format!("`{line}`"))?;
        let (found, reviewed): (String, bool) = word_at
            .query_row(params![reference, position], |r| Ok((r.get(0)?, r.get(1)?)))
            .optional()?
            .with_context(|| format!("{at} has no word {position}"))?;
        ensure!(
            found == word,
            "word {position} of {at} is {found}, not {word}"
        );
        let id: i64 = entity
            .query_row([key], |r| r.get(0))
            .optional()?
            .with_context(|| format!("{at} names {key}, which is no record"))?;
        if !reviewed {
            tag.execute(params![reference, position, id])?;
            verse.execute(params![id, reference])?;
        }
    }
    Ok(())
}

struct Article {
    id: String,
    english: HashSet<String>,
    root: String,
    gentilic: bool,
    uses: i64,
}

/// The names an article's `english` gives: "Enoch / Hanoch" is two.
fn english_names(english: &str) -> HashSet<String> {
    english
        .split(['/', ','])
        .map(|name| name.trim().to_lowercase())
        .filter(|name| !name.is_empty())
        .collect()
}

/// Join the Syriac name articles to the Hebrew ones of the same name: those
/// sharing a bearer and an English name, or failing any such a bearer and a
/// root (Jeconiah and Jehoiachin). A bearer's other names (Jacob and Israel,
/// Paul and Saul) and the gentilics filed under them are not the same name.
pub fn pair_names(db: &Connection) -> Result<usize> {
    let mut sharing: BTreeMap<String, (Article, Vec<Article>)> = BTreeMap::new();
    {
        let mut gentilic = db.prepare(
            "SELECT EXISTS(SELECT 1 FROM lexicon_entry WHERE key = ?1 \
             AND pos LIKE 'adj%' AND pos LIKE '%gent%')",
        )?;
        let mut article = |id: String, json: &str, uses: i64| -> Result<Article> {
            let json: Value = serde_json::from_str(json)?;
            let mut is_gentilic = false;
            for key in json["bdb"].as_array().into_iter().flatten() {
                is_gentilic |= gentilic.query_row([key.as_str()], |r| r.get::<_, bool>(0))?;
            }
            Ok(Article {
                id,
                english: english_names(json["english"].as_str().unwrap_or_default()),
                root: json["root"].as_str().unwrap_or_default().to_string(),
                gentilic: is_gentilic,
                uses,
            })
        };
        let mut rows = db.prepare(
            "WITH uses AS (SELECT i.entry_id AS id, count(*) AS n FROM word w \
                           JOIN word_info i USING(info_id) GROUP BY i.entry_id) \
             SELECT DISTINCT s.id, s.json, h.id, h.json, coalesce(u.n, 0) \
             FROM haqor_lexicon_name s \
             JOIN haqor_lexicon_person p ON p.id = s.id \
             JOIN haqor_lexicon_person q ON q.entity_id = p.entity_id \
             JOIN haqor_lexicon_name h ON h.id = q.id \
             LEFT JOIN uses u ON u.id = h.id \
             WHERE json_extract(s.json, '$.lang') = 'syc' \
               AND coalesce(json_extract(h.json, '$.lang'), '') <> 'syc'",
        )?;
        let mut rows = rows.query([])?;
        while let Some(row) = rows.next()? {
            let syriac = article(row.get(0)?, &row.get::<_, String>(1)?, 0)?;
            let hebrew = article(row.get(2)?, &row.get::<_, String>(3)?, row.get(4)?)?;
            sharing
                .entry(syriac.id.clone())
                .or_insert_with(|| (syriac, Vec::new()))
                .1
                .push(hebrew);
        }
    }
    db.execute_batch(PAIR_SCHEMA)?;
    let mut add = db.prepare("INSERT INTO haqor_lexicon_name_pair VALUES (?1, ?2, ?3)")?;
    let mut pairs = 0;
    for (syriac, hebrew) in sharing.values() {
        let same_english = |h: &&Article| !h.english.is_disjoint(&syriac.english);
        let same_root = |h: &&Article| !h.root.is_empty() && h.root == syriac.root && !h.gentilic;
        let mut same: Vec<&Article> = hebrew.iter().filter(same_english).collect();
        if same.is_empty() {
            same = hebrew.iter().filter(same_root).collect();
        }
        same.sort_by(|a, b| b.uses.cmp(&a.uses).then_with(|| a.id.cmp(&b.id)));
        for (ord, h) in same.into_iter().enumerate() {
            add.execute(params![syriac.id, ord as i64, h.id])?;
            pairs += 1;
        }
    }
    Ok(pairs)
}

/// How many letters of `root` stand in `word` in order.
fn shared_letters(root: &str, word: &str) -> usize {
    let word: Vec<char> = word.chars().collect();
    let mut best = vec![0; word.len() + 1];
    for r in root.chars() {
        let mut diagonal = 0;
        for (i, w) in word.iter().enumerate() {
            let above = best[i + 1];
            best[i + 1] = if r == *w {
                diagonal + 1
            } else {
                above.max(best[i])
            };
            diagonal = above;
        }
    }
    best[word.len()]
}

/// The assignment of `roots` to `words`, each to one at most, whose letters
/// agree best: for each word, the index of its root. A root sharing fewer
/// letters with a word than its `least` is not given it.
fn assign_roots(roots: &[String], words: &[String], least: &[usize]) -> Vec<Option<usize>> {
    fn best(
        roots: &[String],
        words: &[String],
        least: &[usize],
        taken: &mut Vec<Option<usize>>,
    ) -> (usize, Vec<Option<usize>>) {
        let Some(word) = words.get(taken.len()) else {
            return (0, taken.clone());
        };
        let mut found: Option<(usize, Vec<Option<usize>>)> = None;
        for choice in (0..roots.len()).map(Some).chain([None]) {
            if choice.is_some() && taken.contains(&choice) {
                continue;
            }
            let shared = choice.map_or(0, |r| shared_letters(&roots[r], word));
            if choice.is_some() && shared < least[taken.len()] {
                continue;
            }
            taken.push(choice);
            let (rest, all) = best(roots, words, least, taken);
            taken.pop();
            if found
                .as_ref()
                .is_none_or(|(score, _)| shared + rest > *score)
            {
                found = Some((shared + rest, all));
            }
        }
        found.unwrap_or_default()
    }
    best(roots, words, least, &mut Vec::new()).1
}

/// File each word of a name of several words under its own root: the root of
/// the name's article (`haqor_lexicon_name_root`) it is spelled with, or its
/// own letters where the article gives it none. The words keep the article.
/// Returns how many words were filed anew.
pub fn split_compound_roots(db: &Connection) -> Result<usize> {
    struct Word {
        reference: i64,
        position: i64,
        info: i64,
        article: String,
        root: String,
        letters: String,
        name: String,
    }
    let mut roots: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for row in db
        .prepare("SELECT id, root FROM haqor_lexicon_name_root ORDER BY id, ord")?
        .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?
    {
        let (id, root) = row?;
        roots.entry(id).or_default().push(root);
    }
    let words = db
        .prepare(
            "SELECT w.ref, w.position, i.info_id, i.entry_id, i.root, s.text, \
                    replace(json_extract(n.json, '$.name'), '־', ' ') \
             FROM word w JOIN word_info i USING(info_id) \
             JOIN surface s ON s.surface_id = w.surface_id \
             JOIN haqor_lexicon_name n ON n.id = i.entry_id \
             WHERE replace(json_extract(n.json, '$.name'), '־', ' ') LIKE '% %' \
             ORDER BY w.ref, w.position",
        )?
        .query_map([], |r| {
            Ok(Word {
                reference: r.get(0)?,
                position: r.get(1)?,
                info: r.get(2)?,
                article: r.get(3)?,
                root: r.get(4)?,
                letters: fold_consonants(&r.get::<_, String>(5)?),
                name: r.get(6)?,
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let mut file = db.prepare("UPDATE word_info SET root = ?2 WHERE info_id = ?1")?;
    let mut filed = 0;
    // The words of one mention stand together under one article, and a name
    // may be said twice running (1Ch 9:40).
    let mentions = words
        .chunk_by(|a, b| {
            a.reference == b.reference && a.position + 1 == b.position && a.article == b.article
        })
        .flat_map(|run| {
            let size = run[0].name.split(' ').count();
            let whole = run.len() > size && run.len().is_multiple_of(size);
            run.chunks(if whole { size } else { run.len() })
        });
    for mention in mentions {
        let own = roots
            .get(&mention[0].article)
            .map_or(&[][..], Vec::as_slice);
        let folded: Vec<String> = own.iter().map(|r| fold_consonants(r)).collect();
        let letters: Vec<String> = mention.iter().map(|w| w.letters.clone()).collect();
        // The part of the name each word is, if it is one: the verse may have
        // another in its place (Kiriath-sannah for Kiriath-sepher).
        let names: Vec<String> = mention[0].name.split(' ').map(fold_consonants).collect();
        let parts: Vec<Option<&String>> = letters
            .iter()
            .enumerate()
            .map(|(i, word)| {
                let shares = |part: &&String| shared_letters(part, word);
                let most = |part: &&String| 2 * shares(part) > part.chars().count();
                names.iter().filter(most).max_by_key(shares).or_else(|| {
                    // A particle spelled otherwise: לוֹ for לֹא.
                    names.get(i).filter(|part| {
                        names.len() == letters.len()
                            && part.chars().count() <= 2
                            && shares(part) > 0
                    })
                })
            })
            .collect();
        // The article's roots are its own parts', so where it gives each one,
        // a weak root may keep a single letter there (בנה in בַּת), as it may in
        // any part of two letters. Otherwise a single letter shared says
        // nothing.
        let least: Vec<usize> = parts
            .iter()
            .map(|part| match part {
                Some(part) if own.len() >= names.len() || part.chars().count() <= 2 => 1,
                _ => 2,
            })
            .collect();
        let assigned = assign_roots(&folded, &letters, &least);
        for (((word, root), part), letters) in mention.iter().zip(assigned).zip(parts).zip(&letters)
        {
            // Without the text's prefixes, where the name's part is known.
            let root = root.map_or(part.unwrap_or(letters), |r| &own[r]);
            if *root != word.root {
                file.execute(params![word.info, root])?;
                filed += 1;
            }
        }
    }
    Ok(filed)
}

/// File each name of one word under a root of its article: where the review
/// filed it under another, mostly the name's own letters (גלעד, יריחו), it
/// takes the article's first (גלל, ריח). A name whose article gives no root
/// stays as it is. Returns how many words were filed anew.
pub fn file_single_names(db: &Connection) -> Result<usize> {
    Ok(db.execute(
        "UPDATE word_info SET root = r.root \
         FROM haqor_lexicon_name n JOIN haqor_lexicon_name_root r ON r.id = n.id AND r.ord = 0 \
         WHERE n.id = word_info.entry_id \
           AND replace(json_extract(n.json, '$.name'), '־', ' ') NOT LIKE '% %' \
           AND word_info.root NOT IN \
               (SELECT root FROM haqor_lexicon_name_root WHERE id = n.id)",
        [],
    )?)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn db() -> Result<Connection> {
        let db = Connection::open_in_memory()?;
        db.execute_batch(
            "CREATE TABLE nt_word(ref, ord, entry_id);
             CREATE TABLE word(ref, position, info_id);
             CREATE TABLE word_info(info_id, entry_id);
             CREATE TABLE word_name(ref, position, entity_id, PRIMARY KEY(ref, position));
             CREATE TABLE name_verse(entity_id, ref, words);
             CREATE TABLE reviewed_name_verse(ref INTEGER PRIMARY KEY);
             CREATE TABLE lexicon_entry(key, pos);
             CREATE TABLE haqor_lexicon_name(id, json);
             CREATE TABLE haqor_lexicon_person(entity_id, id);",
        )?;
        Ok(db)
    }

    #[test]
    fn a_name_is_tagged_where_its_verse_names_one_bearer() -> Result<()> {
        let db = db()?;
        // Two Judahs share an article. Verse 0 names the first, verse 1 both,
        // verse 2 neither, and verse 3 was reviewed and tags the second.
        let v = |n: i64| NT_START + 257 + n;
        for n in 0..4 {
            db.execute("INSERT INTO nt_word VALUES (?1, 5, 'judah')", [v(n)])?;
        }
        db.execute_batch("INSERT INTO haqor_lexicon_person VALUES (1, 'judah'), (2, 'judah')")?;
        for (entity, n) in [(1, 0), (1, 1), (2, 1), (1, 3)] {
            db.execute("INSERT INTO name_verse VALUES (?1, ?2, 1)", [entity, v(n)])?;
        }
        db.execute("INSERT INTO reviewed_name_verse VALUES (?1)", [v(3)])?;
        db.execute("INSERT INTO word_name VALUES (?1, 5, 2)", [v(3)])?;
        // An Old Testament tag, and one an earlier build left.
        db.execute("INSERT INTO word_name VALUES (65793, 0, 9)", [])?;
        db.execute("INSERT INTO word_name VALUES (?1, 5, 9)", [v(2)])?;
        for _ in 0..2 {
            assert_eq!(tag_people(&db, Path::new("no such directory"))?, 1);
            let tags = db
                .prepare("SELECT ref, entity_id FROM word_name ORDER BY ref")?
                .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?
                .collect::<rusqlite::Result<Vec<(i64, i64)>>>()?;
            assert_eq!(tags, [(65793, 9), (v(0), 1), (v(3), 2)]);
        }
        Ok(())
    }

    #[test]
    fn a_name_is_tagged_with_the_bearer_told() -> Result<()> {
        let db = db()?;
        db.execute_batch(
            "CREATE TABLE syriac_word(word_id, word);
             CREATE TABLE verse(ref);
             CREATE TABLE name_entity(entity_id, key);
             DROP TABLE nt_word; DROP TABLE name_verse;
             CREATE TABLE nt_word(ref, ord, entry_id, word_id);
             CREATE TABLE name_verse(entity_id, ref, words, PRIMARY KEY(entity_id, ref));
             INSERT INTO syriac_word VALUES (1, 'שמעונ');
             INSERT INTO name_entity VALUES (7, 'petros@Mat.4.18');",
        )?;
        let v = |n: i64| NT_START + 257 + n;
        for n in 0..3 {
            db.execute("INSERT INTO nt_word VALUES (?1, 4, 'simeon', 1)", [v(n)])?;
        }
        db.execute("INSERT INTO name_verse VALUES (7, ?1, 2)", [v(0)])?;
        db.execute("INSERT INTO reviewed_name_verse VALUES (?1)", [v(2)])?;
        let src = std::env::temp_dir().join(format!("haqor-nt-words-{}", std::process::id()));
        std::fs::create_dir_all(src.join("Haqor-Names"))?;
        let line = |at: &str, word: &str| format!("{at}\t4\t{word}\tpetros@Mat.4.18\n");
        // The third verse is reviewed, and names no one.
        let told = ["Mat.1.1", "Mat.1.2", "Mat.1.3"].map(|at| line(at, "שמעונ"));
        std::fs::write(src.join(NT_WORDS), format!("# told\n{}", told.concat()))?;
        for _ in 0..2 {
            assert_eq!(tag_people(&db, &src)?, 2);
            let count = |sql: &str| db.query_row(sql, [], |r| r.get::<_, i64>(0));
            assert_eq!(
                count("SELECT count(*) FROM word_name WHERE entity_id = 7")?,
                2
            );
            // TIPNR's own count stands, and the verse it lacks counts none.
            assert_eq!(count("SELECT sum(words) FROM name_verse")?, 2);
            assert_eq!(count("SELECT count(*) FROM name_verse")?, 2);
        }
        std::fs::remove_dir_all(&src)?;
        // Another word, no such record.
        for wrong in [
            line("Mat.1.2", "פטרוס"),
            line("Mat.1.2", "שמעונ").replace("petros", "paulos"),
        ] {
            assert!(tag_words(&db, &wrong).is_err(), "{wrong}");
        }
        Ok(())
    }

    #[test]
    fn each_word_of_a_name_takes_its_own_root() -> Result<()> {
        let db = db()?;
        db.execute_batch(
            "DROP TABLE word; DROP TABLE word_info;
             CREATE TABLE word(ref, position, surface_id, info_id);
             CREATE TABLE word_info(info_id INTEGER PRIMARY KEY, entry_id, root);
             CREATE TABLE surface(surface_id INTEGER PRIMARY KEY, text);
             CREATE TABLE haqor_lexicon_name_root(id, ord, root);
             INSERT INTO haqor_lexicon_name VALUES
               ('huzoth', '{\"name\":\"קִרְיַת חֻצוֹת\"}'),
               ('sheba', '{\"name\":\"בַּת־שֶׁבַע\"}'),
               ('barnea', '{\"name\":\"קָדֵשׁ בַּרְנֵעַ\"}'),
               ('balaam', '{\"name\":\"בִּלְעָם\"}');
             INSERT INTO haqor_lexicon_name_root VALUES
               ('huzoth', 0, 'קרה'), ('huzoth', 1, 'חוצ'), ('balaam', 0, 'בלע'),
               ('sheba', 0, 'שבע'), ('sheba', 1, 'בנה'), ('barnea', 0, 'קדש');",
        )?;
        let words = [
            ("huzoth", "קריתחצות", "קִרְיַת", "קרה"),
            ("huzoth", "קריתחצות", "חֻצוֹת", "חוצ"),
            ("balaam", "בלעמ", "בִּלְעָם", "בלעמ"),
            ("sheba", "שבע", "בַּת", "בנה"),
            ("sheba", "שבע", "שֶׁבַע", "שבע"),
            ("barnea", "קדשברנע", "קָדֵשׁ", "קדש"),
            ("barnea", "קדשברנע", "בַּרְנֵעַ", "ברנע"),
            // Standing alone, and said twice running.
            ("huzoth", "קריתחצות", "חֻצוֹת", "חוצ"),
            ("sheba", "שבע", "בַּת", "בנה"),
            ("sheba", "שבע", "שֶׁבַע", "שבע"),
            ("sheba", "שבע", "וּבַת", "בנה"),
            ("sheba", "שבע", "שֶׁבַע", "שבע"),
        ];
        for (n, (id, root, text, _)) in words.iter().enumerate() {
            let n = n as i64;
            db.execute("INSERT INTO surface VALUES (?1, ?2)", params![n, text])?;
            db.execute("INSERT INTO word VALUES (65793, ?1, ?1, ?1)", [n])?;
            db.execute(
                "INSERT INTO word_info VALUES (?1, ?2, ?3)",
                params![n, id, root],
            )?;
        }
        for filed in [8, 0] {
            assert_eq!(split_compound_roots(&db)?, filed);
            let roots = db
                .prepare("SELECT root FROM word_info ORDER BY info_id")?
                .query_map([], |r| r.get::<_, String>(0))?
                .collect::<rusqlite::Result<Vec<_>>>()?;
            let expected: Vec<&str> = words.iter().map(|w| w.3).collect();
            assert_eq!(roots, expected);
        }
        Ok(())
    }

    #[test]
    fn a_name_of_one_word_takes_its_articles_root() -> Result<()> {
        let db = db()?;
        db.execute_batch(
            "DROP TABLE word_info;
             CREATE TABLE word_info(info_id INTEGER PRIMARY KEY, entry_id, root);
             CREATE TABLE haqor_lexicon_name_root(id, ord, root);
             INSERT INTO haqor_lexicon_name VALUES
               ('gilead', '{\"name\":\"גִּלְעָד\"}'),
               ('unknown', '{\"name\":\"בַּרְנֵעַ\"}'),
               ('huzoth', '{\"name\":\"קִרְיַת חֻצוֹת\"}');
             INSERT INTO haqor_lexicon_name_root VALUES
               ('gilead', 0, 'גלל'), ('gilead', 1, 'עוד'),
               ('huzoth', 0, 'קרה'), ('huzoth', 1, 'חוצ');
             INSERT INTO word_info VALUES
               (0, 'gilead', 'גלעד'), (1, 'gilead', 'עוד'), (2, 'unknown', 'ברנע'),
               (3, 'huzoth', 'קריתחצות'), (4, NULL, 'גלעד');",
        )?;
        for filed in [1, 0] {
            assert_eq!(file_single_names(&db)?, filed);
            let roots = db
                .prepare("SELECT root FROM word_info ORDER BY info_id")?
                .query_map([], |r| r.get::<_, String>(0))?
                .collect::<rusqlite::Result<Vec<_>>>()?;
            assert_eq!(roots, ["גלל", "עוד", "ברנע", "קריתחצות", "גלעד"]);
        }
        Ok(())
    }

    #[test]
    fn a_name_is_paired_with_its_own_name_only() -> Result<()> {
        let db = db()?;
        db.execute_batch(
            "INSERT INTO lexicon_entry VALUES ('g', 'adj.gent'), ('p', 'n.pr.m');
             INSERT INTO haqor_lexicon_name VALUES
               ('jacob5', '{\"english\":\"Jacob\",\"root\":\"a\",\"lang\":\"syc\"}'),
               ('jacob', '{\"english\":\"Jacob\",\"root\":\"a\"}'),
               ('israel', '{\"english\":\"Israel\",\"root\":\"b\"}'),
               ('jeconiah5', '{\"english\":\"Jeconiah\",\"root\":\"k\",\"lang\":\"syc\"}'),
               ('jehoiachin', '{\"english\":\"Jehoiachin\",\"root\":\"k\",\"bdb\":[\"p\"]}'),
               ('kite', '{\"english\":\"Kite\",\"root\":\"k\",\"bdb\":[\"g\"]}');
             INSERT INTO haqor_lexicon_person VALUES
               (1, 'jacob5'), (1, 'jacob'), (1, 'israel'),
               (2, 'jeconiah5'), (2, 'jehoiachin'), (2, 'kite');",
        )?;
        assert_eq!(pair_names(&db)?, 2);
        let pairs = db
            .prepare("SELECT syriac, hebrew FROM haqor_lexicon_name_pair ORDER BY syriac")?
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?
            .collect::<rusqlite::Result<Vec<(String, String)>>>()?;
        let named = |a: &str, b: &str| (a.to_string(), b.to_string());
        assert_eq!(
            pairs,
            [named("jacob5", "jacob"), named("jeconiah5", "jehoiachin")]
        );
        Ok(())
    }
}
