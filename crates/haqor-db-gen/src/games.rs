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
//! well-known verse or two to say where it is from), and for the later games
//! `game_event` (a grade's events in their order, to put in order),
//! `game_place` (a place to find on the map, with its position from the
//! place records), `game_family` (who was whose father, wife, …) and
//! `game_saying` (who said it).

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

/// What a family question asks of its person: "who was Isaac's father?".
pub const FAMILY_RELATIONS: &[&str] = &[
    "father",
    "mother",
    "son",
    "daughter",
    "wife",
    "husband",
    "brother",
    "sister",
    "grandfather",
    "grandmother",
    "grandson",
    "granddaughter",
    "uncle",
    "nephew",
    "cousin",
    "father-in-law",
    "mother-in-law",
    "son-in-law",
    "daughter-in-law",
];

/// The fewest events a grade with any can have, to draw a few to order.
const MIN_EVENTS: usize = 8;

/// The fewest places a grade with any can have, so one without wrong answers
/// can borrow three.
const MIN_PLACES: usize = 4;

pub const SCHEMA: &str = "
DROP TABLE IF EXISTS game_grade;
DROP TABLE IF EXISTS game_category;
DROP TABLE IF EXISTS game_quiz;
DROP TABLE IF EXISTS game_riddle;
DROP TABLE IF EXISTS game_verse;
DROP TABLE IF EXISTS game_event;
DROP TABLE IF EXISTS game_place;
DROP TABLE IF EXISTS game_family;
DROP TABLE IF EXISTS game_saying;
DROP TABLE IF EXISTS chapter_question;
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
CREATE TABLE game_event(
    id    INTEGER PRIMARY KEY,
    key   TEXT NOT NULL UNIQUE,
    grade TEXT NOT NULL,
    ord   INTEGER NOT NULL,
    text  TEXT NOT NULL,
    refs  TEXT NOT NULL
);
CREATE TABLE game_place(
    id        INTEGER PRIMARY KEY,
    key       TEXT NOT NULL UNIQUE,
    grade     TEXT NOT NULL,
    question  TEXT NOT NULL,
    answer    TEXT NOT NULL,
    place     TEXT NOT NULL,
    latitude  REAL NOT NULL,
    longitude REAL NOT NULL,
    kind      TEXT NOT NULL,
    shape     TEXT NOT NULL,
    wrong     TEXT NOT NULL,
    refs      TEXT NOT NULL,
    note      TEXT NOT NULL
);
CREATE TABLE game_family(
    id       INTEGER PRIMARY KEY,
    key      TEXT NOT NULL UNIQUE,
    grade    TEXT NOT NULL,
    person   TEXT NOT NULL,
    relation TEXT NOT NULL,
    answer   TEXT NOT NULL,
    wrong    TEXT NOT NULL,
    refs     TEXT NOT NULL,
    note     TEXT NOT NULL
);
CREATE TABLE game_saying(
    id       INTEGER PRIMARY KEY,
    key      TEXT NOT NULL UNIQUE,
    grade    TEXT NOT NULL,
    category TEXT NOT NULL,
    quote    TEXT NOT NULL,
    speaker  TEXT NOT NULL,
    wrong    TEXT NOT NULL,
    refs     TEXT NOT NULL,
    note     TEXT NOT NULL
);
CREATE TABLE chapter_question(
    id         INTEGER PRIMARY KEY,
    key        TEXT NOT NULL UNIQUE,
    book_name  TEXT NOT NULL,
    book       INTEGER NOT NULL,
    chapter    INTEGER NOT NULL,
    grade      TEXT NOT NULL,
    signed_off INTEGER NOT NULL,
    question   TEXT NOT NULL,
    answer     TEXT NOT NULL,
    wrong      TEXT NOT NULL,
    refs       TEXT NOT NULL,
    note       TEXT NOT NULL,
    json       TEXT NOT NULL
);
CREATE INDEX chapter_question_chapter ON chapter_question(book, chapter);
";

/// What a build wrote, for the log and the tests.
#[derive(Debug, Default)]
pub struct GamesSummary {
    pub grades: usize,
    pub categories: usize,
    pub quiz: usize,
    pub riddles: usize,
    pub verses: usize,
    pub events: usize,
    pub places: usize,
    pub family: usize,
    pub sayings: usize,
    /// Chapter questions, and how many of them are signed off.
    pub chapter_questions: usize,
    pub chapter_signed_off: usize,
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

/// One of a grade's events, in the order the file gives them.
struct Event {
    key: String,
    grade: String,
    text: String,
    refs: Vec<Span>,
    refs_text: Vec<String>,
}

/// A place to find: its question, the answer as shown, and the place record
/// it is, whose position the build looks up.
struct Place {
    key: String,
    grade: String,
    question: String,
    answer: String,
    place: String,
    position: (f64, f64),
    /// The location's kind (`settlement`, `river`, `region`, …) and its
    /// outline or course as the place records keep it, empty for a point.
    kind: String,
    shape: String,
    wrong: Vec<String>,
    refs: Vec<Span>,
    refs_text: Vec<String>,
    note: String,
}

struct Family {
    key: String,
    grade: String,
    person: String,
    relation: String,
    answer: String,
    wrong: Vec<String>,
    refs: Vec<Span>,
    refs_text: Vec<String>,
    note: String,
}

struct Saying {
    key: String,
    grade: String,
    category: String,
    quote: String,
    speaker: String,
    wrong: Vec<String>,
    refs: Vec<Span>,
    refs_text: Vec<String>,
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
    events: Vec<Event>,
    places: Vec<Place>,
    family: Vec<Family>,
    sayings: Vec<Saying>,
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
    let mut events = Vec::new();
    let mut places = Vec::new();
    let mut family = Vec::new();
    let mut sayings = Vec::new();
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
        let mut id = |check: &mut Checker, value: &Value, what: &str| -> (String, String) {
            let key = check.text(value, &format!("{grade} {what} id"));
            let at = format!("{what} {key}");
            if !seen.insert(key.clone()) {
                check.faults.push(format!("{at}: repeated id"));
            }
            (key, at)
        };
        let listed_events = file["events"].as_array().map_or(0, Vec::len);
        if listed_events > 0 && listed_events < MIN_EVENTS {
            check.faults.push(format!(
                "grade {grade}: {listed_events} events, fewer than {MIN_EVENTS}"
            ));
        }
        for e in file["events"].as_array().into_iter().flatten() {
            let (key, what) = id(&mut check, &e["id"], "event");
            let (refs, refs_text) = check.refs(&e["refs"], &what);
            events.push(Event {
                grade: grade.clone(),
                text: check.text(&e["text"], &format!("{what} text")),
                key,
                refs,
                refs_text,
            });
        }
        let listed_places = file["places"].as_array().map_or(0, Vec::len);
        if listed_places > 0 && listed_places < MIN_PLACES {
            check.faults.push(format!(
                "grade {grade}: {listed_places} places, fewer than {MIN_PLACES}"
            ));
        }
        for p in file["places"].as_array().into_iter().flatten() {
            let (key, what) = id(&mut check, &p["id"], "place");
            let answer = check.text(&p["answer"], &format!("{what} answer"));
            let (refs, refs_text) = check.refs(&p["refs"], &what);
            places.push(Place {
                grade: grade.clone(),
                question: check.text(&p["question"], &format!("{what} question")),
                place: check.text(&p["place"], &format!("{what} place")),
                position: (0.0, 0.0),
                kind: String::new(),
                shape: String::new(),
                wrong: match &p["wrong"] {
                    Value::Null => Vec::new(),
                    w => check.wrong(w, &answer, 2, &what),
                },
                note: check.optional(&p["note"], &format!("{what} note")),
                key,
                answer,
                refs,
                refs_text,
            });
        }
        for f in file["family"].as_array().into_iter().flatten() {
            let (key, what) = id(&mut check, &f["id"], "family");
            let relation = check.text(&f["relation"], &format!("{what} relation"));
            if !relation.is_empty() && !FAMILY_RELATIONS.contains(&relation.as_str()) {
                check
                    .faults
                    .push(format!("{what}: unknown relation {relation:?}"));
            }
            let answer = check.text(&f["answer"], &format!("{what} answer"));
            let (refs, refs_text) = check.refs(&f["refs"], &what);
            family.push(Family {
                grade: grade.clone(),
                person: check.text(&f["person"], &format!("{what} person")),
                wrong: check.wrong(&f["wrong"], &answer, 2, &what),
                note: check.optional(&f["note"], &format!("{what} note")),
                key,
                relation,
                answer,
                refs,
                refs_text,
            });
        }
        for s in file["sayings"].as_array().into_iter().flatten() {
            let (key, what) = id(&mut check, &s["id"], "saying");
            let speaker = check.text(&s["speaker"], &format!("{what} speaker"));
            let (refs, refs_text) = check.refs(&s["refs"], &what);
            sayings.push(Saying {
                grade: grade.clone(),
                category: category(&mut check, &s["category"], &what),
                quote: check.text(&s["quote"], &format!("{what} quote")),
                wrong: check.wrong(&s["wrong"], &speaker, 2, &what),
                note: check.optional(&s["note"], &format!("{what} note")),
                key,
                speaker,
                refs,
                refs_text,
            });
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
        events,
        places,
        family,
        sayings,
    })
}

/// Look up each place's position, kind and shape in the place records of
/// `db`: its first location. Fails, naming each, on a place with no record
/// or position.
fn locate(db: &Connection, read: &mut Read) -> Result<()> {
    if read.places.is_empty() {
        return Ok(());
    }
    let mut stmt = db.prepare(
        "SELECT l.latitude, l.longitude, l.kind, l.shape FROM name_entity e \
         JOIN name_location l ON l.entity_id = e.entity_id \
         WHERE e.key = ?1 AND e.kind = 'place' ORDER BY l.ord LIMIT 1",
    )?;
    let mut faults = Vec::new();
    for p in &mut read.places {
        match stmt.query_row([&p.place], |row| {
            Ok((
                (row.get(0)?, row.get(1)?),
                row.get::<_, String>(2)?,
                row.get::<_, String>(3)?,
            ))
        }) {
            Ok((position, kind, shape)) => {
                p.position = position;
                p.kind = kind;
                p.shape = shape;
            }
            Err(rusqlite::Error::QueryReturnedNoRows) => faults.push(format!(
                "place {}: no place {:?} with a position",
                p.key, p.place
            )),
            Err(e) => return Err(e.into()),
        }
    }
    if !faults.is_empty() {
        bail!("{} faults:\n  {}", faults.len(), faults.join("\n  "));
    }
    Ok(())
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
    let mut event = tx.prepare(
        "INSERT INTO game_event(id, key, grade, ord, text, refs) VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
    )?;
    for (i, e) in read.events.iter().enumerate() {
        event.execute(params![
            i as i64 + 1,
            e.key,
            e.grade,
            i as i64,
            e.text,
            packed(&e.refs).to_string()
        ])?;
    }
    let mut place = tx.prepare(
        "INSERT INTO game_place(id, key, grade, question, answer, place, latitude, longitude, \
         kind, shape, wrong, refs, note) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)",
    )?;
    for (i, p) in read.places.iter().enumerate() {
        place.execute(params![
            i as i64 + 1,
            p.key,
            p.grade,
            p.question,
            p.answer,
            p.place,
            p.position.0,
            p.position.1,
            p.kind,
            p.shape,
            json!(p.wrong).to_string(),
            packed(&p.refs).to_string(),
            p.note
        ])?;
    }
    let mut fam = tx.prepare(
        "INSERT INTO game_family(id, key, grade, person, relation, answer, wrong, refs, note) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
    )?;
    for (i, f) in read.family.iter().enumerate() {
        fam.execute(params![
            i as i64 + 1,
            f.key,
            f.grade,
            f.person,
            f.relation,
            f.answer,
            json!(f.wrong).to_string(),
            packed(&f.refs).to_string(),
            f.note
        ])?;
    }
    let mut saying = tx.prepare(
        "INSERT INTO game_saying(id, key, grade, category, quote, speaker, wrong, refs, note) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
    )?;
    for (i, s) in read.sayings.iter().enumerate() {
        saying.execute(params![
            i as i64 + 1,
            s.key,
            s.grade,
            s.category,
            s.quote,
            s.speaker,
            json!(s.wrong).to_string(),
            packed(&s.refs).to_string(),
            s.note
        ])?;
    }
    drop((
        grade, category, quiz, riddle, verse, event, place, fam, saying,
    ));
    tx.commit()?;
    Ok(())
}

/// Write the chapter questions, checked, into `chapter_question`: each with
/// its verses packed and its source JSON, which a phone review hashes.
fn write_chapters(
    db: &Connection,
    chapters: &[(std::path::PathBuf, haqor_core::chapter_quiz::ChapterFile)],
) -> Result<()> {
    use haqor_core::chapter_quiz::packed_span;
    let tx = db.unchecked_transaction()?;
    let mut insert = tx.prepare(
        "INSERT INTO chapter_question(id, key, book_name, book, chapter, grade, signed_off, \
         question, answer, wrong, refs, note, json) \
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)",
    )?;
    let mut id = 0i64;
    for (_, file) in chapters {
        let book = haqor_core::haqor_lexicon::parse_reference(&format!("{}.1.1", file.book))
            .context("unknown book")?
            .0;
        for q in &file.questions {
            id += 1;
            let refs: Value = q
                .refs
                .iter()
                .filter_map(|r| packed_span(r))
                .map(|(first, last)| json!([first, last]))
                .collect();
            insert.execute(params![
                id,
                q.id,
                file.book,
                book,
                file.chapter,
                q.grade,
                q.signed_off(),
                q.question,
                q.answer,
                json!(q.wrong).to_string(),
                refs.to_string(),
                q.note,
                q.source()
            ])?;
        }
    }
    drop(insert);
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
    let mut read = read(dir, &versification, &verses, None)?;
    locate(db, &mut read)?;
    // Checked before anything is written, so a fault leaves the tables be.
    let chapters = haqor_core::chapter_quiz::read_chapters(dir)?;
    let grades: Vec<String> = read.grades.iter().map(|g| g.0.clone()).collect();
    let chapter_summary = haqor_core::chapter_quiz::check(&chapters, &grades, &verses)?;
    write(db, &read)?;
    write_chapters(db, &chapters)?;
    let summary = GamesSummary {
        chapter_questions: chapter_summary.questions,
        chapter_signed_off: chapter_summary.signed_off,
        grades: read.grades.len(),
        categories: read.categories.len(),
        quiz: read.quiz.len(),
        riddles: read.riddles.len(),
        verses: read.verses.len(),
        events: read.events.len(),
        places: read.places.len(),
        family: read.family.len(),
        sayings: read.sayings.len(),
    };
    info!(
        "Games: {} quiz questions, {} riddles, {} verses, {} events, {} places, {} family \
         questions and {} sayings in {} grades and {} categories; {} chapter questions \
         ({} signed off)",
        summary.quiz,
        summary.riddles,
        summary.verses,
        summary.events,
        summary.places,
        summary.family,
        summary.sayings,
        summary.grades,
        summary.categories,
        summary.chapter_questions,
        summary.chapter_signed_off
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
    let mut read = read(dir, &versification, &verses, grade)?;
    locate(&db, &mut read)?;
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
    for e in read.events.iter().filter(|e| wanted(&e.grade)) {
        out.push_str(&format!("[{} event {}] {}\n", e.grade, e.key, e.text));
        refs(&mut out, &e.refs, &e.refs_text)?;
    }
    for p in read.places.iter().filter(|p| wanted(&p.grade)) {
        out.push_str(&format!(
            "[{} place {}] {}\n    = {} ({}, a {}{} at {:.3}, {:.3}){}\n",
            p.grade,
            p.key,
            p.question,
            p.answer,
            p.place,
            p.kind,
            if p.shape.is_empty() {
                ""
            } else if p.shape.starts_with("area") {
                " with an outline"
            } else {
                " with a course"
            },
            p.position.0,
            p.position.1,
            if p.wrong.is_empty() {
                String::new()
            } else {
                format!("   (not: {})", p.wrong.join(" | "))
            }
        ));
        if !p.note.is_empty() {
            out.push_str(&format!("    note: {}\n", p.note));
        }
        refs(&mut out, &p.refs, &p.refs_text)?;
    }
    for f in read.family.iter().filter(|f| wanted(&f.grade)) {
        out.push_str(&format!(
            "[{} family {}] {}'s {} = {}   (not: {})\n",
            f.grade,
            f.key,
            f.person,
            f.relation,
            f.answer,
            f.wrong.join(" | ")
        ));
        if !f.note.is_empty() {
            out.push_str(&format!("    note: {}\n", f.note));
        }
        refs(&mut out, &f.refs, &f.refs_text)?;
    }
    for s in read.sayings.iter().filter(|s| wanted(&s.grade)) {
        out.push_str(&format!(
            "[{} {} saying {}] \"{}\"\n    = {}   (not: {})\n",
            s.grade,
            s.category,
            s.key,
            s.quote,
            s.speaker,
            s.wrong.join(" | ")
        ));
        if !s.note.is_empty() {
            out.push_str(&format!("    note: {}\n", s.note));
        }
        refs(&mut out, &s.refs, &s.refs_text)?;
    }
    for (_, file) in haqor_core::chapter_quiz::read_chapters(dir)? {
        for q in file.questions.iter().filter(|q| wanted(&q.grade)) {
            out.push_str(&format!(
                "[{} {}.{} {} {}] {}\n    = {}   (not: {})\n",
                q.grade,
                file.book,
                file.chapter,
                q.id,
                if q.signed_off() {
                    "signed off"
                } else {
                    "draft"
                },
                q.question,
                q.answer,
                q.wrong.join(" | ")
            ));
            if !q.note.is_empty() {
                out.push_str(&format!("    note: {}\n", q.note));
            }
            for r in &q.refs {
                let english = match haqor_core::chapter_quiz::packed_span(r) {
                    Some(span) => english(&db, span)?,
                    None => "(cannot read)".into(),
                };
                out.push_str(&format!("      {r}  {english}\n"));
            }
        }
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
        for table in ["verse", "greek_word", "name_entity", "name_location"] {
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
        for table in ["game_event", "game_place", "game_family", "game_saying"] {
            let missing: Vec<String> = db
                .prepare(&format!(
                    "SELECT key FROM game_grade g WHERE \
                     NOT EXISTS(SELECT 1 FROM {table} t WHERE t.grade = g.key)"
                ))
                .unwrap()
                .query_map([], |r| r.get(0))
                .unwrap()
                .collect::<rusqlite::Result<_>>()
                .unwrap();
            assert!(missing.is_empty(), "grades without {table}: {missing:?}");
        }
        // Every place found on the map, in the lands of the Bible.
        let lost: i64 = db
            .query_row(
                "SELECT COUNT(*) FROM game_place WHERE latitude NOT BETWEEN 20 AND 45 \
                 OR longitude NOT BETWEEN 10 AND 55",
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(lost, 0);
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
              ],
              "events": [{ "id": "e", "text": "Creation", "refs": ["Gen.1.1"] }],
              "family": [
                { "id": "f", "person": "Isaac", "relation": "pet", "answer": "Abraham",
                  "wrong": ["Noah", "Moses"], "refs": ["Gen.1.1"] }
              ],
              "sayings": [
                { "id": "s", "category": "beginnings", "quote": "Here I am.",
                  "speaker": "Samuel", "wrong": ["Eli"], "refs": ["Gen.1.1"] }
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
            "grade little: 1 events, fewer than 8",
            "family f: unknown relation \"pet\"",
            "saying s: needs at least 2 wrong answers",
        ] {
            assert!(err.contains(fault), "{fault} not in {err}");
        }
    }
}
