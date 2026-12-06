//! Build Haqor's games from `data/games/` (see `data/GAMES.md`): a Bible quiz
//! the guessing game "who/what/where am I?" and "where is it from?", graded
//! by age.
//!
//! `games.json` names the grades and categories; each grade has a file of its
//! own (`little.json`, …) with its quiz questions, riddles and well-known
//! verses. Every answer is
//! backed by the verses that give it, and the build fails on a reference it
//! cannot read or that is outside the corpus.
//!
//! The result is five tables: `game_grade`, `game_category`, `game_quiz` (a
//! question, its answer and wrong answers, and its verses packed onto the
//! Hebrew numbering, as JSON) and `game_riddle` (who, what or where, the
//! answer, and its clues, each with its verses, as JSON) and `game_verse` (a
//! well-known verse or two to say where it is from).

use std::collections::HashSet;
use std::path::Path;

use anyhow::{Context, Result, bail};
use log::info;
use rusqlite::{Connection, params};
use serde_json::{Value, json};

use crate::prophecy::{Span, parse_span};
use crate::tsk::Versification;

pub const GAMES_DIR: &str = "games";

/// The file of `GAMES_DIR` naming the grades and categories.
pub const GAMES_INDEX: &str = "games.json";

/// What a riddle's answer is: "who am I?", "what am I?" or "where am I?".
pub const RIDDLE_KINDS: &[&str] = &["person", "thing", "place"];

pub const SCHEMA: &str = "
DROP TABLE IF EXISTS game_grade;
DROP TABLE IF EXISTS game_category;
DROP TABLE IF EXISTS game_quiz;
DROP TABLE IF EXISTS game_riddle;
DROP TABLE IF EXISTS game_verse;
CREATE TABLE game_grade(
    ord   INTEGER PRIMARY KEY,
    key   TEXT NOT NULL UNIQUE,
    title TEXT NOT NULL,
    ages  TEXT NOT NULL
);
CREATE TABLE game_category(
    ord   INTEGER PRIMARY KEY,
    key   TEXT NOT NULL UNIQUE,
    title TEXT NOT NULL
);
CREATE TABLE game_quiz(
    id       INTEGER PRIMARY KEY,
    key      TEXT NOT NULL UNIQUE,
    grade    TEXT NOT NULL,
    category TEXT NOT NULL,
    question TEXT NOT NULL,
    answer   TEXT NOT NULL,
    wrong    TEXT NOT NULL,
    refs     TEXT NOT NULL,
    note     TEXT NOT NULL
);
CREATE TABLE game_riddle(
    id       INTEGER PRIMARY KEY,
    key      TEXT NOT NULL UNIQUE,
    grade    TEXT NOT NULL,
    category TEXT NOT NULL,
    kind     TEXT NOT NULL,
    answer   TEXT NOT NULL,
    wrong    TEXT NOT NULL,
    clues    TEXT NOT NULL,
    note     TEXT NOT NULL
);
CREATE TABLE game_verse(
    id      INTEGER PRIMARY KEY,
    grade   TEXT NOT NULL,
    ref     INTEGER NOT NULL,
    end_ref INTEGER NOT NULL
);
";

/// What a build wrote, for the log and the tests.
#[derive(Debug, Default)]
pub struct GamesSummary {
    pub grades: usize,
    pub categories: usize,
    pub quiz: usize,
    pub riddles: usize,
    pub verses: usize,
}

/// A grade's key, title and ages, or a category's key and title (with empty
/// ages).
type Heading = (String, String, String);

struct Quiz {
    key: String,
    grade: String,
    category: String,
    question: String,
    answer: String,
    wrong: Vec<String>,
    refs: Vec<Span>,
    /// The references as the file writes them, for `--show`.
    refs_text: Vec<String>,
    note: String,
}

struct Clue {
    text: String,
    refs: Vec<Span>,
    refs_text: Vec<String>,
}

struct Riddle {
    key: String,
    grade: String,
    category: String,
    kind: String,
    answer: String,
    wrong: Vec<String>,
    clues: Vec<Clue>,
    note: String,
}

/// What the directory holds, read and checked.
struct Read {
    grades: Vec<Heading>,
    categories: Vec<Heading>,
    quiz: Vec<Quiz>,
    riddles: Vec<Riddle>,
    /// Each grade's well-known verses, with the references as written.
    verses: Vec<(String, Span, String)>,
}

/// Reads the files' fields, collecting every fault instead of stopping at the
/// first.
struct Checker<'a> {
    versification: &'a Versification,
    verses: &'a HashSet<i64>,
    faults: Vec<String>,
}

impl Checker<'_> {
    fn text(&mut self, value: &Value, what: &str) -> String {
        match value.as_str() {
            Some(s) if !s.trim().is_empty() => s.trim().to_string(),
            _ => {
                self.faults.push(format!("{what}: missing"));
                String::new()
            }
        }
    }

    fn optional(&mut self, value: &Value, what: &str) -> String {
        match value {
            Value::Null => String::new(),
            _ => self.text(value, what),
        }
    }

    /// At least one reference, each readable and in the corpus.
    fn refs(&mut self, value: &Value, what: &str) -> (Vec<Span>, Vec<String>) {
        let mut spans = Vec::new();
        let mut texts = Vec::new();
        for passage in value.as_array().into_iter().flatten() {
            let text = passage.as_str().unwrap_or("");
            match parse_span(text, self.versification) {
                Some(s) if self.verses.contains(&s.0) && self.verses.contains(&s.1) => {
                    spans.push(s);
                    texts.push(text.to_string());
                }
                Some(_) => self
                    .faults
                    .push(format!("{what}: {text} is outside the corpus")),
                None => self.faults.push(format!("{what}: cannot read {text:?}")),
            }
        }
        if value.as_array().is_none_or(|a| a.is_empty()) {
            self.faults.push(format!("{what}: no verses"));
        }
        (spans, texts)
    }

    /// The wrong answers: `min` or more, none empty, none the answer, none
    /// repeated.
    fn wrong(&mut self, value: &Value, answer: &str, min: usize, what: &str) -> Vec<String> {
        let mut wrong: Vec<String> = Vec::new();
        for w in value.as_array().into_iter().flatten() {
            let w = self.text(w, &format!("{what} wrong answer"));
            if w.eq_ignore_ascii_case(answer) {
                self.faults
                    .push(format!("{what}: the answer {w:?} is among the wrong ones"));
            } else if wrong.iter().any(|x| x.eq_ignore_ascii_case(&w)) {
                self.faults
                    .push(format!("{what}: wrong answer {w:?} twice"));
            } else if !w.is_empty() {
                wrong.push(w);
            }
        }
        if wrong.len() < min {
            self.faults
                .push(format!("{what}: needs at least {min} wrong answers"));
        }
        wrong
    }

    fn headings(&mut self, value: &Value, what: &str, ages: bool) -> Vec<Heading> {
        let mut headings: Vec<Heading> = Vec::new();
        for h in value.as_array().into_iter().flatten() {
            let key = self.text(&h["id"], &format!("{what} id"));
            let at = format!("{what} {key}");
            if headings.iter().any(|x| x.0 == key) {
                self.faults.push(format!("{at}: repeated id"));
            }
            let title = self.text(&h["title"], &format!("{at} title"));
            let ages = if ages {
                self.text(&h["ages"], &format!("{at} ages"))
            } else {
                String::new()
            };
            headings.push((key, title, ages));
        }
        if headings.is_empty() {
            self.faults.push(format!("no {what}s"));
        }
        headings
    }
}

fn parse(path: &Path) -> Result<Value> {
    serde_json::from_str(
        &std::fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?,
    )
    .with_context(|| format!("parsing {}", path.display()))
}

fn read(
    dir: &Path,
    versification: &Versification,
    verses: &HashSet<i64>,
    only: Option<&str>,
) -> Result<Read> {
    let index = parse(&dir.join(GAMES_INDEX))?;
    let mut check = Checker {
        versification,
        verses,
        faults: Vec::new(),
    };
    let grades = check.headings(&index["grades"], "grade", true);
    let categories = check.headings(&index["categories"], "category", false);
    let category_keys: HashSet<String> = categories.iter().map(|c| c.0.clone()).collect();

    let mut seen = HashSet::new();
    let mut quiz = Vec::new();
    let mut riddles = Vec::new();
    let mut verses_read = Vec::new();
    for (grade, _, _) in &grades {
        if only.is_some_and(|o| o != grade) {
            continue;
        }
        let path = dir.join(format!("{grade}.json"));
        if !path.exists() {
            check
                .faults
                .push(format!("grade {grade}: no {}", path.display()));
            continue;
        }
        let file = parse(&path)?;
        let category = |check: &mut Checker, value: &Value, what: &str| -> String {
            let c = check.text(value, &format!("{what} category"));
            if !c.is_empty() && !category_keys.contains(&c) {
                check.faults.push(format!("{what}: unknown category {c:?}"));
            }
            c
        };
        for q in file["quiz"].as_array().into_iter().flatten() {
            let key = check.text(&q["id"], &format!("{grade} quiz id"));
            let what = format!("quiz {key}");
            if !seen.insert(key.clone()) {
                check.faults.push(format!("{what}: repeated id"));
            }
            let answer = check.text(&q["answer"], &format!("{what} answer"));
            let (refs, refs_text) = check.refs(&q["refs"], &what);
            quiz.push(Quiz {
                grade: grade.clone(),
                category: category(&mut check, &q["category"], &what),
                question: check.text(&q["question"], &format!("{what} question")),
                wrong: check.wrong(&q["wrong"], &answer, 2, &what),
                note: check.optional(&q["note"], &format!("{what} note")),
                key,
                answer,
                refs,
                refs_text,
            });
        }
        for r in file["riddles"].as_array().into_iter().flatten() {
            let key = check.text(&r["id"], &format!("{grade} riddle id"));
            let what = format!("riddle {key}");
            if !seen.insert(key.clone()) {
                check.faults.push(format!("{what}: repeated id"));
            }
            let kind = check.text(&r["kind"], &format!("{what} kind"));
            if !kind.is_empty() && !RIDDLE_KINDS.contains(&kind.as_str()) {
                check.faults.push(format!("{what}: unknown kind {kind:?}"));
            }
            let answer = check.text(&r["answer"], &format!("{what} answer"));
            // A riddle without wrong answers borrows them from the others of
            // its kind.
            let wrong = match &r["wrong"] {
                Value::Null => Vec::new(),
                w => check.wrong(w, &answer, 2, &what),
            };
            let mut clues = Vec::new();
            for (i, c) in r["clues"].as_array().into_iter().flatten().enumerate() {
                let at = format!("{what} clue {}", i + 1);
                let (refs, refs_text) = check.refs(&c["refs"], &at);
                clues.push(Clue {
                    text: check.text(&c["text"], &at),
                    refs,
                    refs_text,
                });
            }
            if clues.len() < 3 {
                check.faults.push(format!("{what}: needs at least 3 clues"));
            }
            riddles.push(Riddle {
                grade: grade.clone(),
                category: category(&mut check, &r["category"], &what),
                note: check.optional(&r["note"], &format!("{what} note")),
                key,
                kind,
                answer,
                wrong,
                clues,
            });
        }
        let mut listed = HashSet::new();
        for v in file["verses"].as_array().into_iter().flatten() {
            let what = format!("{grade} verse");
            let (spans, texts) = check.refs(&json!([v]), &what);
            for (span, text) in spans.into_iter().zip(texts) {
                if span.0 >> 16 != span.1 >> 16 || span.1 - span.0 > 1 {
                    check
                        .faults
                        .push(format!("{what}: {text} is more than a verse or two"));
                } else if !listed.insert(span) {
                    check.faults.push(format!("{what}: {text} twice"));
                } else {
                    verses_read.push((grade.clone(), span, text));
                }
            }
        }
    }
    for kind in RIDDLE_KINDS {
        for (grade, _, _) in &grades {
            let of_kind: Vec<&Riddle> = riddles
                .iter()
                .filter(|r| r.kind == *kind && r.grade == *grade)
                .collect();
            // Two others of its kind give a riddle without its own wrong
            // answers something to choose between.
            if of_kind.iter().any(|r| r.wrong.is_empty()) && of_kind.len() < 3 {
                check.faults.push(format!(
                    "grade {grade}: a {kind} riddle has no wrong answers and too few others to \
                     borrow them from"
                ));
            }
        }
    }

    if !check.faults.is_empty() {
        bail!(
            "{} has {} faults:\n  {}",
            dir.display(),
            check.faults.len(),
            check.faults.join("\n  ")
        );
    }
    Ok(Read {
        grades,
        categories,
        quiz,
        riddles,
        verses: verses_read,
    })
}

fn packed(spans: &[Span]) -> Value {
    spans.iter().map(|s| json!([s.0, s.1])).collect()
}

fn write(db: &Connection, read: &Read) -> Result<()> {
    let tx = db.unchecked_transaction()?;
    tx.execute_batch(SCHEMA)?;
    let mut grade =
        tx.prepare("INSERT INTO game_grade(ord, key, title, ages) VALUES (?1, ?2, ?3, ?4)")?;
    for (i, (key, title, ages)) in read.grades.iter().enumerate() {
        grade.execute(params![i as i64, key, title, ages])?;
    }
    let mut category =
        tx.prepare("INSERT INTO game_category(ord, key, title) VALUES (?1, ?2, ?3)")?;
    for (i, (key, title, _)) in read.categories.iter().enumerate() {
        category.execute(params![i as i64, key, title])?;
    }
    let mut quiz = tx.prepare(
        "INSERT INTO game_quiz(id, key, grade, category, question, answer, wrong, refs, note) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
    )?;
    for (i, q) in read.quiz.iter().enumerate() {
        quiz.execute(params![
            i as i64 + 1,
            q.key,
            q.grade,
            q.category,
            q.question,
            q.answer,
            json!(q.wrong).to_string(),
            packed(&q.refs).to_string(),
            q.note
        ])?;
    }
    let mut riddle = tx.prepare(
        "INSERT INTO game_riddle(id, key, grade, category, kind, answer, wrong, clues, note) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
    )?;
    for (i, r) in read.riddles.iter().enumerate() {
        let clues: Value = r
            .clues
            .iter()
            .map(|c| json!({ "text": c.text, "refs": packed(&c.refs) }))
            .collect();
        riddle.execute(params![
            i as i64 + 1,
            r.key,
            r.grade,
            r.category,
            r.kind,
            r.answer,
            json!(r.wrong).to_string(),
            clues.to_string(),
            r.note
        ])?;
    }
    let mut verse =
        tx.prepare("INSERT INTO game_verse(id, grade, ref, end_ref) VALUES (?1, ?2, ?3, ?4)")?;
    for (i, (g, span, _)) in read.verses.iter().enumerate() {
        verse.execute(params![i as i64 + 1, g, span.0, span.1])?;
    }
    drop((grade, category, quiz, riddle, verse));
    tx.commit()?;
    Ok(())
}

fn versification(src_texts: &Path) -> Result<Versification> {
    let tahot = crate::stepbible::source_dir(src_texts);
    Versification::from_tahot(&tahot).with_context(|| {
        format!(
            "reading the KJV/Hebrew verse numbering from {}",
            tahot.display()
        )
    })
}

fn corpus_verses(db: &Connection) -> Result<HashSet<i64>> {
    let mut verses: HashSet<i64> = db
        .prepare("SELECT ref FROM verse")?
        .query_map([], |row| row.get(0))?
        .collect::<rusqlite::Result<_>>()?;
    // The Greek NT has a few verses the Peshitta does not.
    verses.extend(
        db.prepare("SELECT DISTINCT ref FROM greek_word")?
            .query_map([], |row| row.get::<_, i64>(0))?
            .collect::<rusqlite::Result<Vec<_>>>()?,
    );
    Ok(verses)
}

/// Build the game tables of the runtime database `db` from `dir`
/// (`data/games`). Fails, naming every fault, on a reference that cannot be
/// read or is outside the corpus, an item without verses, an unknown
/// category or kind, a repeated id, a riddle with fewer than three clues, or
/// too few wrong answers.
pub fn build_games(db: &Connection, dir: &Path, src_texts: &Path) -> Result<GamesSummary> {
    let versification = versification(src_texts)?;
    let verses = corpus_verses(db)?;
    let read = read(dir, &versification, &verses, None)?;
    write(db, &read)?;
    let summary = GamesSummary {
        grades: read.grades.len(),
        categories: read.categories.len(),
        quiz: read.quiz.len(),
        riddles: read.riddles.len(),
        verses: read.verses.len(),
    };
    info!(
        "Games: {} quiz questions, {} riddles and {} verses in {} grades and {} categories",
        summary.quiz, summary.riddles, summary.verses, summary.grades, summary.categories
    );
    Ok(summary)
}

/// `db gen-games`: rebuild the game tables of the runtime database at `path`
/// in place and re-stamp it, so syncing it to the app reinstalls it.
pub fn gen_games(path: &Path, dir: &Path, src_texts: &Path) -> Result<GamesSummary> {
    let db = Connection::open(path).with_context(|| format!("opening {}", path.display()))?;
    let summary = build_games(&db, dir, src_texts)?;
    crate::runtime_db::restamp_built(&db)?;
    Ok(summary)
}

/// The English of the verses `span` in the runtime database, its word
/// alignment marks taken out: the OT's from `translation_verse`, the NT's from
/// `greek_translation_verse`.
fn english(db: &Connection, span: Span) -> Result<String> {
    let mut out = Vec::new();
    // The NT's English is the Greek's, as the games show it.
    let table = if span.0 >> 16 >= 40 {
        "greek_translation_verse"
    } else {
        "translation_verse"
    };
    {
        let mut stmt = db.prepare(&format!(
            "SELECT ref, text FROM {table} WHERE ref BETWEEN ?1 AND ?2 ORDER BY ref"
        ))?;
        let rows = stmt.query_map([span.0, span.1], |row| {
            Ok((row.get::<_, i64>(0)?, row.get::<_, Vec<u8>>(1)?))
        })?;
        for row in rows {
            let (r, blob) = row?;
            let text = String::from_utf8(blob).unwrap_or_else(|_| "(compressed)".into());
            out.push(format!("{}: {}", r & 0xff, strip_alignment(&text)));
        }
    }
    Ok(out.join(" "))
}

/// `[In the beginning|0] {[was|5]}` → `In the beginning was`.
fn strip_alignment(text: &str) -> String {
    let mut out = String::new();
    let mut in_index = false;
    for c in text.chars() {
        match c {
            '[' | ']' | '{' | '}' => in_index = false,
            '|' => in_index = true,
            _ if in_index => {}
            _ => out.push(c),
        }
    }
    out
}

/// `db gen-games --show`: every item of `dir` (only `grade`'s, if given) with
/// the English of its verses from the runtime database at `path`, so that a
/// reviewer can check each answer against the text. Writes nothing.
pub fn show_games(
    path: &Path,
    dir: &Path,
    src_texts: &Path,
    grade: Option<&str>,
) -> Result<String> {
    let db = Connection::open(path).with_context(|| format!("opening {}", path.display()))?;
    let versification = versification(src_texts)?;
    let verses = corpus_verses(&db)?;
    let read = read(dir, &versification, &verses, grade)?;
    let wanted = |g: &str| grade.is_none_or(|w| w == g);
    let mut out = String::new();
    let refs = |out: &mut String, spans: &[Span], texts: &[String]| -> Result<()> {
        for (span, text) in spans.iter().zip(texts) {
            out.push_str(&format!("      {text}  {}\n", english(&db, *span)?));
        }
        Ok(())
    };
    for q in read.quiz.iter().filter(|q| wanted(&q.grade)) {
        out.push_str(&format!(
            "[{} {} {}] {}\n    = {}   (not: {})\n",
            q.grade,
            q.category,
            q.key,
            q.question,
            q.answer,
            q.wrong.join(" | ")
        ));
        if !q.note.is_empty() {
            out.push_str(&format!("    note: {}\n", q.note));
        }
        refs(&mut out, &q.refs, &q.refs_text)?;
    }
    for r in read.riddles.iter().filter(|r| wanted(&r.grade)) {
        out.push_str(&format!(
            "[{} {} {} {}] = {}{}\n",
            r.grade,
            r.category,
            r.kind,
            r.key,
            r.answer,
            if r.wrong.is_empty() {
                String::new()
            } else {
                format!("   (not: {})", r.wrong.join(" | "))
            }
        ));
        for (i, c) in r.clues.iter().enumerate() {
            out.push_str(&format!("    {}. {}\n", i + 1, c.text));
            refs(&mut out, &c.refs, &c.refs_text)?;
        }
        if !r.note.is_empty() {
            out.push_str(&format!("    note: {}\n", r.note));
        }
    }
    for (g, span, text) in read.verses.iter().filter(|v| wanted(&v.0)) {
        out.push_str(&format!("[{g} verse] {text}  {}\n", english(&db, *span)?));
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::runtime_db::pack_ref;

    /// The shipped files read cleanly against the built database, every grade
    /// has questions and riddles, and their verses land on the Hebrew
    /// numbering.
    #[test]
    fn complete_build() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let src_texts = root.join("src_texts");
        let database = root.join("data/haqor.db");
        if !crate::stepbible::source_dir(&src_texts).exists() || !database.exists() {
            eprintln!("skipping: TAHOT source or data/haqor.db unavailable");
            return;
        }
        let db = Connection::open_in_memory().unwrap();
        db.execute("ATTACH DATABASE ?1 AS src", [database.to_string_lossy()])
            .unwrap();
        for table in ["verse", "greek_word"] {
            db.execute_batch(&format!(
                "CREATE TABLE {table} AS SELECT * FROM src.{table}"
            ))
            .unwrap();
        }
        // Detached, so the build's DROP TABLEs cannot reach the real file.
        db.execute_batch("DETACH DATABASE src").unwrap();
        let summary = build_games(&db, &root.join("data").join(GAMES_DIR), &src_texts).unwrap();
        assert_eq!(summary.grades, 4);
        assert!(summary.verses >= 20, "too few well-known verses");
        let empty: Vec<String> = db
            .prepare(
                "SELECT key FROM game_grade g WHERE \
                 NOT EXISTS(SELECT 1 FROM game_quiz q WHERE q.grade = g.key) \
                 OR NOT EXISTS(SELECT 1 FROM game_riddle r WHERE r.grade = g.key)",
            )
            .unwrap()
            .query_map([], |r| r.get(0))
            .unwrap()
            .collect::<rusqlite::Result<_>>()
            .unwrap();
        assert!(empty.is_empty(), "grades without games: {empty:?}");
        // Genesis 1:1 is the same in both numberings and is always cited.
        let creation: bool = db
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM game_quiz WHERE refs LIKE ?1)",
                [format!("%[{},%", pack_ref(1, 1, 1))],
                |r| r.get(0),
            )
            .unwrap();
        assert!(creation);
    }

    #[test]
    fn faults_are_named() {
        let dir = std::env::temp_dir().join(format!("haqor-games-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join(GAMES_INDEX),
            r#"{
              "grades": [{ "id": "little", "title": "Little ones", "ages": "4–7" },
                         { "id": "teen", "title": "Teens" }],
              "categories": [{ "id": "beginnings", "title": "In the beginning" }]
            }"#,
        )
        .unwrap();
        std::fs::write(
            dir.join("little.json"),
            r#"{
              "quiz": [
                { "id": "a", "category": "nope", "question": "Q", "answer": "Yes",
                  "wrong": ["yes", "No", "No"], "refs": ["Xyz.1.1"] },
                { "id": "a", "category": "beginnings", "question": "Q", "answer": "A",
                  "wrong": ["B", "C"] }
              ],
              "riddles": [
                { "id": "r", "category": "beginnings", "kind": "animal", "answer": "Noah",
                  "clues": [{ "text": "I built a boat.", "refs": ["Gen.1.1"] }] }
              ]
            }"#,
        )
        .unwrap();
        let verses: HashSet<i64> = [pack_ref(1, 1, 1)].into();
        let err = read(&dir, &Versification::default(), &verses, None)
            .err()
            .unwrap()
            .to_string();
        std::fs::remove_dir_all(&dir).ok();
        for fault in [
            "grade teen ages: missing",
            "grade teen: no",
            "quiz a: unknown category \"nope\"",
            "quiz a: the answer \"yes\" is among the wrong ones",
            "quiz a: wrong answer \"No\" twice",
            "quiz a: needs at least 2 wrong answers",
            "quiz a: cannot read \"Xyz.1.1\"",
            "quiz a: repeated id",
            "quiz a: no verses",
            "riddle r: unknown kind \"animal\"",
            "riddle r: needs at least 3 clues",
        ] {
            assert!(err.contains(fault), "{fault} not in {err}");
        }
    }
}
