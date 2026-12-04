//! Build the Old Testament idioms from `doc/lexicon/ot-idioms.tsv`: the
//! literal expressions the translation review explains in parentheses in the
//! reader (see `doc/lexicon/ot-translation-review.md`).
//!
//! Each row of the file is one reviewed occurrence: the expression, its
//! Hebrew words, what it means in that verse, and the verse's source words it
//! spans (zero-based positions, as `word.position` numbers them). The result
//! is two tables: `idiom` (each distinct expression, numbered in alphabetical
//! order so a page of them is a range of ids) and `idiom_occurrence` (each
//! occurrence, packed onto the verse it is in).

use std::collections::{BTreeMap, HashMap};
use std::path::Path;

use anyhow::{Context, Result, bail};
use log::info;
use rusqlite::{Connection, params};

use crate::runtime_db::pack_ref;

/// The idiom list, relative to the data directory.
pub const IDIOMS: &str = "../doc/lexicon/ot-idioms.tsv";

pub const SCHEMA: &str = "
DROP TABLE IF EXISTS idiom;
DROP TABLE IF EXISTS idiom_occurrence;
CREATE TABLE idiom(
    id         INTEGER PRIMARY KEY,
    expression TEXT NOT NULL UNIQUE,
    -- Lowercased expression and meanings (straight apostrophes) and the Hebrew's bare letters, one
    -- per line, for search.
    search     TEXT NOT NULL
);
CREATE TABLE idiom_occurrence(
    idiom     INTEGER NOT NULL,
    ref       INTEGER NOT NULL,
    hebrew    TEXT NOT NULL,
    meaning   TEXT NOT NULL,
    -- Space-separated source word positions, in the order the Hebrew gives.
    positions TEXT NOT NULL
);
CREATE INDEX idx_idiom_occurrence_idiom ON idiom_occurrence(idiom, ref);
CREATE INDEX idx_idiom_occurrence_ref ON idiom_occurrence(ref);
";

/// What a build wrote, for the log and the tests.
#[derive(Debug, Default)]
pub struct IdiomsSummary {
    pub idioms: usize,
    pub occurrences: usize,
}

/// One row of the idiom list.
#[derive(Debug, Clone, PartialEq)]
struct Occurrence {
    expression: String,
    reference: i64,
    hebrew: String,
    meaning: String,
    positions: Vec<u16>,
}

/// An expression as it files: typographic apostrophes, so "one's" and
/// "one’s" are one idiom, and runs of spaces closed up.
fn normalise(expression: &str) -> String {
    expression
        .replace('\'', "’")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// The key an idiom files under, and the app's element id for it: lower
/// case, apostrophes dropped, its words joined by hyphens — the app's
/// `elementSlug`, so a link to an idiom names this.
pub fn idiom_key(expression: &str) -> String {
    let mut key = String::new();
    for c in expression.to_lowercase().chars() {
        if c == '\'' || c == '’' {
            continue;
        }
        if c.is_alphanumeric() {
            key.push(c);
        } else if !key.is_empty() && !key.ends_with('-') {
            key.push('-');
        }
    }
    key.trim_end_matches('-').to_owned()
}

/// The spelling most of an idiom's places give it; on a tie, the first in
/// the list.
fn commonest_spelling(occurrences: &[Occurrence]) -> String {
    let mut counts: Vec<(&str, usize)> = Vec::new();
    for o in occurrences {
        match counts.iter_mut().find(|(s, _)| *s == o.expression) {
            Some((_, n)) => *n += 1,
            None => counts.push((&o.expression, 1)),
        }
    }
    let most = counts.iter().map(|(_, n)| *n).max().unwrap_or(0);
    counts
        .into_iter()
        .find(|(_, n)| *n == most)
        .map(|(s, _)| s.to_owned())
        .unwrap_or_default()
}

/// Read the idiom list, checking every row's shape.
fn read(text: &str) -> Result<Vec<Occurrence>> {
    let mut rows = Vec::new();
    let mut header = false;
    for (n, line) in text.lines().enumerate() {
        let line_no = n + 1;
        if line.trim().is_empty() || line.starts_with('#') {
            continue;
        }
        if !header {
            header = true;
            if !line.starts_with("expression\t") {
                bail!("line {line_no}: expected the header row, got {line:?}");
            }
            continue;
        }
        let fields: Vec<&str> = line.split('\t').collect();
        let [
            expression,
            _label,
            hebrew,
            meaning,
            book,
            chapter,
            verse,
            positions,
        ] = fields[..]
        else {
            bail!(
                "line {line_no}: expected 8 tab-separated fields, got {}",
                fields.len()
            );
        };
        let number = |field: &str, what: &str| -> Result<u8> {
            field
                .trim()
                .parse()
                .with_context(|| format!("line {line_no}: bad {what} {field:?}"))
        };
        let book = number(book, "book")?;
        if !(1..=39).contains(&book) {
            bail!("line {line_no}: book {book} is not an Old Testament book");
        }
        let positions = positions
            .split(',')
            .map(|p| {
                p.trim()
                    .parse()
                    .with_context(|| format!("line {line_no}: bad position {p:?}"))
            })
            .collect::<Result<Vec<u16>>>()?;
        let expression = normalise(expression);
        if expression.is_empty() || meaning.trim().is_empty() || hebrew.trim().is_empty() {
            bail!("line {line_no}: empty expression, Hebrew or meaning");
        }
        rows.push(Occurrence {
            expression,
            reference: pack_ref(
                book.into(),
                number(chapter, "chapter")?.into(),
                number(verse, "verse")?.into(),
            ),
            hebrew: hebrew.trim().to_owned(),
            meaning: meaning.trim().to_owned(),
            positions,
        });
    }
    if !header {
        bail!("no header row");
    }
    Ok(rows)
}

/// The key idioms sort by: case and leading articles ignored.
fn sort_key(expression: &str) -> String {
    let lower = expression.to_lowercase();
    lower
        .strip_prefix("the ")
        .or_else(|| lower.strip_prefix("a "))
        .or_else(|| lower.strip_prefix("an "))
        .unwrap_or(&lower)
        .to_owned()
}

/// English as the search column holds it, and a query is folded to match:
/// lowercase, with straight apostrophes.
fn search_text(english: &str) -> String {
    english.to_lowercase().replace('’', "'")
}

/// The bare letters of each word of a Hebrew phrase, space separated.
fn bare_words(hebrew: &str) -> String {
    hebrew
        .split(|c: char| c.is_whitespace() || c == '\u{05BE}')
        .filter(|w| !w.is_empty())
        .map(haqor_core::data_support::bare_letters)
        .collect::<Vec<_>>()
        .join(" ")
}

/// Check every occurrence names words the verse has.
fn check(db: &Connection, rows: &[Occurrence]) -> Result<()> {
    let mut words = db.prepare_cached("SELECT COUNT(*) FROM word WHERE ref = ?1")?;
    let mut faults = Vec::new();
    for row in rows {
        let count: u32 = words.query_row([row.reference], |r| r.get(0))?;
        let at = format!(
            "{} ({}:{}:{})",
            row.expression,
            row.reference >> 16,
            (row.reference >> 8) & 255,
            row.reference & 255,
        );
        if count == 0 {
            faults.push(format!("{at}: no such verse"));
        } else if let Some(p) = row.positions.iter().find(|&&p| u32::from(p) >= count) {
            faults.push(format!("{at}: position {p} past the verse's {count} words"));
        }
    }
    if !faults.is_empty() {
        bail!("idiom list faults:\n  {}", faults.join("\n  "));
    }
    Ok(())
}

fn write(db: &Connection, rows: Vec<Occurrence>) -> Result<IdiomsSummary> {
    // Spellings differing only in case, apostrophes or punctuation ("Who
    // will give?", "who will give") are one idiom, filed under its key.
    let mut by_key: HashMap<String, Vec<Occurrence>> = HashMap::new();
    for row in rows {
        by_key
            .entry(idiom_key(&row.expression))
            .or_default()
            .push(row);
    }
    let mut grouped: BTreeMap<(String, String), Vec<Occurrence>> = BTreeMap::new();
    for occurrences in by_key.into_values() {
        let expression = commonest_spelling(&occurrences);
        grouped.insert((sort_key(&expression), expression), occurrences);
    }
    let tx = db.unchecked_transaction()?;
    tx.execute_batch(SCHEMA)?;
    let mut summary = IdiomsSummary::default();
    {
        let mut idiom =
            tx.prepare("INSERT INTO idiom(id, expression, search) VALUES (?1, ?2, ?3)")?;
        let mut occurrence = tx.prepare(
            "INSERT INTO idiom_occurrence(idiom, ref, hebrew, meaning, positions) \
             VALUES (?1, ?2, ?3, ?4, ?5)",
        )?;
        for (id, ((_, expression), mut occurrences)) in grouped.into_iter().enumerate() {
            let id = id as i64 + 1;
            occurrences.sort_by_key(|o| (o.reference, o.positions.clone()));
            let mut search = vec![search_text(&expression)];
            for o in &occurrences {
                for text in [search_text(&o.meaning), bare_words(&o.hebrew)] {
                    if !search.contains(&text) {
                        search.push(text);
                    }
                }
            }
            idiom.execute(params![id, expression, search.join("\n")])?;
            for o in &occurrences {
                let positions = o
                    .positions
                    .iter()
                    .map(u16::to_string)
                    .collect::<Vec<_>>()
                    .join(" ");
                occurrence.execute(params![id, o.reference, o.hebrew, o.meaning, positions])?;
            }
            summary.idioms += 1;
            summary.occurrences += occurrences.len();
        }
    }
    tx.commit()?;
    Ok(summary)
}

/// Rebuild the idiom tables of a runtime database from the idiom list at
/// `path`, after its words are written.
pub fn build_idioms(db: &Connection, path: &Path) -> Result<IdiomsSummary> {
    let text =
        std::fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
    let rows = read(&text).with_context(|| format!("reading {}", path.display()))?;
    check(db, &rows).with_context(|| format!("checking {}", path.display()))?;
    let summary = write(db, rows)?;
    info!(
        "Idioms: {} expressions in {} places",
        summary.idioms, summary.occurrences
    );
    Ok(summary)
}

/// `db gen-idioms`: rebuild the idiom tables of the runtime database at `path`
/// in place and re-stamp it, so syncing it to the app reinstalls it.
pub fn gen_idioms(path: &Path, file: &Path) -> Result<IdiomsSummary> {
    let db = Connection::open(path).with_context(|| format!("opening {}", path.display()))?;
    let summary = build_idioms(&db, file)?;
    crate::runtime_db::restamp_built(&db)?;
    Ok(summary)
}

#[cfg(test)]
mod tests {
    use super::*;

    const LIST: &str = "# A comment.\n\
        expression\treference\tHebrew words\tmeaning in context\tbook\tchapter\tverse\tpositions\n\
        cut a covenant\tGenesis 15:18\tכָּרַת בְּרִית\tmade a covenant\t1\t15\t18\t3,5\n\
        lie down with one's fathers\t1 Kings 2:10\tוַיִּשְׁכַּב\tdied\t10\t2\t10\t0\n\
        lie down with one’s fathers\t1 Kings 11:43\tוַיִּשְׁכַּב\tdied\t10\t11\t43\t0\n\
        The hand of Yahweh\tExodus 9:3\tיַד־יְהוָה\tYahweh's power\t2\t9\t3\t1\n";

    fn db() -> Connection {
        let db = Connection::open_in_memory().unwrap();
        db.execute_batch("CREATE TABLE word(ref INTEGER, position INTEGER)")
            .unwrap();
        for (b, c, v) in [(1, 15, 18), (10, 2, 10), (10, 11, 43), (2, 9, 3)] {
            for p in 0..6 {
                db.execute(
                    "INSERT INTO word VALUES (?1, ?2)",
                    params![pack_ref(b, c, v), p],
                )
                .unwrap();
            }
        }
        db
    }

    #[test]
    fn groups_apostrophe_variants_and_sorts_past_articles() {
        let db = db();
        let rows = read(LIST).unwrap();
        check(&db, &rows).unwrap();
        let summary = write(&db, rows).unwrap();
        assert_eq!((summary.idioms, summary.occurrences), (3, 4));
        let expressions: Vec<String> = db
            .prepare("SELECT expression FROM idiom ORDER BY id")
            .unwrap()
            .query_map([], |r| r.get(0))
            .unwrap()
            .collect::<rusqlite::Result<_>>()
            .unwrap();
        assert_eq!(
            expressions,
            [
                "cut a covenant",
                "The hand of Yahweh",
                "lie down with one’s fathers"
            ]
        );
        let (refs, positions): (i64, String) = db
            .query_row(
                "SELECT COUNT(*), MIN(positions) FROM idiom_occurrence WHERE idiom = 3",
                [],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .unwrap();
        assert_eq!((refs, positions.as_str()), (2, "0"));
        let search: String = db
            .query_row("SELECT search FROM idiom WHERE id = 2", [], |r| r.get(0))
            .unwrap();
        assert_eq!(search, "the hand of yahweh\nyahweh's power\nיד יהוה");
    }

    #[test]
    fn spellings_of_one_idiom_merge_under_its_key() {
        assert_eq!(idiom_key("one’s nose burns"), "ones-nose-burns");
        assert_eq!(idiom_key("Who will give?"), "who-will-give");
        assert_eq!(idiom_key("  a (fine) day's  "), "a-fine-days");
        let db = db();
        let list = LIST.replace("cut a covenant\tGenesis", "Cut a covenant?\tGenesis")
            + "cut a covenant\t1 Kings 2:10\tכָּרַת\tmade a treaty\t10\t2\t10\t1\n\
               cut a covenant\t1 Kings 11:43\tכָּרַת\tmade a treaty\t10\t11\t43\t1\n";
        let summary = write(&db, read(&list).unwrap()).unwrap();
        assert_eq!((summary.idioms, summary.occurrences), (3, 6));
        // The commoner spelling names it.
        let (expression, places): (String, i64) = db
            .query_row(
                "SELECT expression, (SELECT COUNT(*) FROM idiom_occurrence WHERE idiom = id) \
                 FROM idiom WHERE id = 1",
                [],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .unwrap();
        assert_eq!((expression.as_str(), places), ("cut a covenant", 3));
    }

    #[test]
    fn rejects_positions_past_the_verse() {
        let db = db();
        let rows = read(&LIST.replace("\t3,5\n", "\t3,9\n")).unwrap();
        let err = check(&db, &rows).unwrap_err().to_string();
        assert!(err.contains("position 9"), "{err}");
    }

    #[test]
    fn rejects_short_rows() {
        let err = read(&LIST.replace("\t1\t15\t18\t3,5", "\t1\t15"))
            .unwrap_err()
            .to_string();
        assert!(err.contains("8 tab-separated fields"), "{err}");
    }
}
