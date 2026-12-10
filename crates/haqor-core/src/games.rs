//! Haqor's games: a Bible quiz, the guessing game "who/what/where am I?"
//! and "where is it from?", graded by age, every answer backed by the verses that give it (see
//! `haqor-db-gen`'s `games` module and `data/GAMES.md`).
//!
//! The core serves the questions; playing them (turns, teams, scores) is the
//! app's.

use crate::bible::{Bible, VerseRef, VerseSpan};
use crate::names::PlaceShape;

/// An age grade, youngest first: `little` (4–7), `junior`, `teen`, `adult`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameGrade {
    pub key: String,
    pub title: String,
    /// The ages it is for, like "4–7".
    pub ages: String,
}

/// A part of the Bible, or its teaching, that questions are drawn from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameCategory {
    pub key: String,
    pub title: String,
}

/// A multiple-choice question.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct QuizQuestion {
    pub key: String,
    /// A [`GameGrade`]'s key.
    pub grade: String,
    /// A [`GameCategory`]'s key.
    pub category: String,
    pub question: String,
    pub answer: String,
    /// Two or more wrong answers, to shuffle in with the answer.
    pub wrong: Vec<String>,
    /// The verses that give the answer.
    pub refs: Vec<VerseSpan>,
    /// Shown with the answer, if not empty.
    pub note: String,
    /// For a chapter question (see [`crate::chapter_quiz`]), Haqor's number
    /// of the book and the chapter it is on; 0 for the topical quiz.
    pub book: u8,
    pub chapter: u8,
    /// False for a chapter question still in draft, which only admin mode
    /// plays; true for every other question.
    pub signed_off: bool,
}

/// One clue of a [`Riddle`], in the answer's own voice.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RiddleClue {
    pub text: String,
    pub refs: Vec<VerseSpan>,
}

/// "Who am I?" (`person`), "what am I?" (`thing`) or "where am I?" (`place`):
/// clues revealed one at a time, hardest first.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Riddle {
    pub key: String,
    pub grade: String,
    pub category: String,
    /// `person`, `thing` or `place`.
    pub kind: String,
    pub answer: String,
    /// Wrong answers to choose between when guessing; empty for a riddle that
    /// borrows them from the grade's other riddles of its kind.
    pub wrong: Vec<String>,
    pub clues: Vec<RiddleClue>,
    pub note: String,
}

/// A well-known verse, or two, to say where it is from.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameVerse {
    pub grade: String,
    pub passage: VerseSpan,
}

/// One of a grade's events for "put it in order"; [`Games::events`] gives a
/// grade's in the order they happened.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GameEvent {
    pub key: String,
    pub grade: String,
    pub text: String,
    pub refs: Vec<VerseSpan>,
}

/// A place to find on the map, at its place record's first location.
#[derive(Debug, Clone, PartialEq)]
pub struct GamePlace {
    pub key: String,
    pub grade: String,
    pub question: String,
    pub answer: String,
    /// The place record's key.
    pub place: String,
    pub latitude: f64,
    pub longitude: f64,
    /// The location's kind: `settlement`, `river`, `region`, `body of
    /// water`, …
    pub kind: String,
    /// Its outline (a region, a sea, an island) or course (a river); `None`
    /// for a point, scored by the distance from it.
    pub shape: Option<PlaceShape>,
    /// Names to choose between with the answer; empty to borrow the grade's
    /// other answers.
    pub wrong: Vec<String>,
    pub refs: Vec<VerseSpan>,
    pub note: String,
}

/// "Who was Isaac's father?"
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FamilyQuestion {
    pub key: String,
    pub grade: String,
    pub person: String,
    /// `father`, `wife`, `father-in-law`, …
    pub relation: String,
    pub answer: String,
    pub wrong: Vec<String>,
    pub refs: Vec<VerseSpan>,
    pub note: String,
}

/// "Who said it?"
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Saying {
    pub key: String,
    pub grade: String,
    pub category: String,
    pub quote: String,
    pub speaker: String,
    pub wrong: Vec<String>,
    pub refs: Vec<VerseSpan>,
    pub note: String,
}

/// A curated prophecy and one passage where it came true, for "promise and
/// fulfilment": one already fulfilled (before Christ, at his first coming or
/// in AD 70), reviewed, and outside the prophecy's own verses.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct GamePromise {
    /// The prophecy's id; a promise has a row for each of its fulfilments.
    pub prophecy: u32,
    pub title: String,
    pub theme: String,
    pub passage: VerseSpan,
    pub fulfilment: VerseSpan,
    /// `quotation`, `allusion`, `type` or `event`.
    pub kind: String,
}

/// Everything the games draw on.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct Games {
    pub grades: Vec<GameGrade>,
    pub categories: Vec<GameCategory>,
    pub quiz: Vec<QuizQuestion>,
    /// The chapter questions (see [`crate::chapter_quiz`]), drafts too:
    /// the app plays a draft only in admin mode.
    pub chapter_quiz: Vec<QuizQuestion>,
    pub riddles: Vec<Riddle>,
    /// Empty for a grade that plays verses from anywhere.
    pub verses: Vec<GameVerse>,
    /// Each grade's events in the order they happened.
    pub events: Vec<GameEvent>,
    pub places: Vec<GamePlace>,
    pub family: Vec<FamilyQuestion>,
    pub sayings: Vec<Saying>,
    pub promises: Vec<GamePromise>,
}

fn spans(value: &serde_json::Value) -> Vec<VerseSpan> {
    value
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|pair| {
            Some(VerseSpan {
                first: VerseRef::unpack(pair.get(0)?.as_i64()?),
                last: VerseRef::unpack(pair.get(1)?.as_i64()?),
            })
        })
        .collect()
}

fn texts(value: &serde_json::Value) -> Vec<String> {
    value
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|v| v.as_str().map(str::to_string))
        .collect()
}

fn json(text: String) -> serde_json::Value {
    serde_json::from_str(&text).unwrap_or_default()
}

fn span(first: i64, last: i64) -> VerseSpan {
    VerseSpan {
        first: VerseRef::unpack(first),
        last: VerseRef::unpack(last),
    }
}

impl Bible {
    /// Every grade, category, quiz question and riddle, in the order the
    /// files give them. Empty for a database built before the games were.
    pub fn games(&self) -> rusqlite::Result<Games> {
        if !self.has_table("game_quiz")? {
            return Ok(Games::default());
        }
        let conn = self.conn();
        let grades = conn
            .prepare("SELECT key, title, ages FROM data.game_grade ORDER BY ord")?
            .query_map([], |row| {
                Ok(GameGrade {
                    key: row.get(0)?,
                    title: row.get(1)?,
                    ages: row.get(2)?,
                })
            })?
            .collect::<rusqlite::Result<_>>()?;
        let categories = conn
            .prepare("SELECT key, title FROM data.game_category ORDER BY ord")?
            .query_map([], |row| {
                Ok(GameCategory {
                    key: row.get(0)?,
                    title: row.get(1)?,
                })
            })?
            .collect::<rusqlite::Result<_>>()?;
        let quiz = conn
            .prepare(
                "SELECT key, grade, category, question, answer, wrong, refs, note \
                 FROM data.game_quiz ORDER BY id",
            )?
            .query_map([], |row| {
                Ok(QuizQuestion {
                    key: row.get(0)?,
                    grade: row.get(1)?,
                    category: row.get(2)?,
                    question: row.get(3)?,
                    answer: row.get(4)?,
                    wrong: texts(&json(row.get(5)?)),
                    refs: spans(&json(row.get(6)?)),
                    note: row.get(7)?,
                    book: 0,
                    chapter: 0,
                    signed_off: true,
                })
            })?
            .collect::<rusqlite::Result<_>>()?;
        let riddles = conn
            .prepare(
                "SELECT key, grade, category, kind, answer, wrong, clues, note \
                 FROM data.game_riddle ORDER BY id",
            )?
            .query_map([], |row| {
                Ok(Riddle {
                    key: row.get(0)?,
                    grade: row.get(1)?,
                    category: row.get(2)?,
                    kind: row.get(3)?,
                    answer: row.get(4)?,
                    wrong: texts(&json(row.get(5)?)),
                    clues: json(row.get(6)?)
                        .as_array()
                        .into_iter()
                        .flatten()
                        .map(|c| RiddleClue {
                            text: c["text"].as_str().unwrap_or_default().to_string(),
                            refs: spans(&c["refs"]),
                        })
                        .collect(),
                    note: row.get(7)?,
                })
            })?
            .collect::<rusqlite::Result<_>>()?;
        // A database built before the verse game has no verses.
        let verses = if self.has_table("game_verse")? {
            conn.prepare("SELECT grade, ref, end_ref FROM data.game_verse ORDER BY id")?
                .query_map([], |row| {
                    Ok(GameVerse {
                        grade: row.get(0)?,
                        passage: VerseSpan {
                            first: VerseRef::unpack(row.get(1)?),
                            last: VerseRef::unpack(row.get(2)?),
                        },
                    })
                })?
                .collect::<rusqlite::Result<_>>()?
        } else {
            Vec::new()
        };
        let mut games = Games {
            grades,
            categories,
            quiz,
            chapter_quiz: self.chapter_quiz()?,
            riddles,
            verses,
            ..Games::default()
        };
        // The later games' tables, each absent from an older database.
        if self.has_table("game_event")? {
            games.events = conn
                .prepare("SELECT key, grade, text, refs FROM data.game_event ORDER BY ord")?
                .query_map([], |row| {
                    Ok(GameEvent {
                        key: row.get(0)?,
                        grade: row.get(1)?,
                        text: row.get(2)?,
                        refs: spans(&json(row.get(3)?)),
                    })
                })?
                .collect::<rusqlite::Result<_>>()?;
            games.places = conn
                .prepare(
                    "SELECT key, grade, question, answer, place, latitude, longitude, wrong, \
                     refs, note, kind, shape FROM data.game_place ORDER BY id",
                )?
                .query_map([], |row| {
                    Ok(GamePlace {
                        key: row.get(0)?,
                        grade: row.get(1)?,
                        question: row.get(2)?,
                        answer: row.get(3)?,
                        place: row.get(4)?,
                        latitude: row.get(5)?,
                        longitude: row.get(6)?,
                        wrong: texts(&json(row.get(7)?)),
                        refs: spans(&json(row.get(8)?)),
                        note: row.get(9)?,
                        kind: row.get(10)?,
                        shape: PlaceShape::decode(&row.get::<_, String>(11)?),
                    })
                })?
                .collect::<rusqlite::Result<_>>()?;
            games.family = conn
                .prepare(
                    "SELECT key, grade, person, relation, answer, wrong, refs, note \
                     FROM data.game_family ORDER BY id",
                )?
                .query_map([], |row| {
                    Ok(FamilyQuestion {
                        key: row.get(0)?,
                        grade: row.get(1)?,
                        person: row.get(2)?,
                        relation: row.get(3)?,
                        answer: row.get(4)?,
                        wrong: texts(&json(row.get(5)?)),
                        refs: spans(&json(row.get(6)?)),
                        note: row.get(7)?,
                    })
                })?
                .collect::<rusqlite::Result<_>>()?;
            games.sayings = conn
                .prepare(
                    "SELECT key, grade, category, quote, speaker, wrong, refs, note \
                     FROM data.game_saying ORDER BY id",
                )?
                .query_map([], |row| {
                    Ok(Saying {
                        key: row.get(0)?,
                        grade: row.get(1)?,
                        category: row.get(2)?,
                        quote: row.get(3)?,
                        speaker: row.get(4)?,
                        wrong: texts(&json(row.get(5)?)),
                        refs: spans(&json(row.get(6)?)),
                        note: row.get(7)?,
                    })
                })?
                .collect::<rusqlite::Result<_>>()?;
        }
        if self.has_table("prophecy_fulfilment")? {
            games.promises = conn
                .prepare(
                    "SELECT p.prophecy_id, p.title, COALESCE(p.theme, ''), p.ref, p.end_ref, \
                     f.ref, f.end_ref, f.kind \
                     FROM data.prophecy p JOIN data.prophecy_fulfilment f USING(prophecy_id) \
                     WHERE p.curated = 1 AND p.title != '' AND f.reviewed = 1 \
                     AND f.kind IN ('quotation', 'allusion', 'type', 'event') \
                     AND f.stage IN ('history', 'first-advent', 'ad70') \
                     AND (f.end_ref < p.ref OR f.ref > p.end_ref) \
                     ORDER BY p.prophecy_id, f.ord",
                )?
                .query_map([], |row| {
                    Ok(GamePromise {
                        prophecy: row.get(0)?,
                        title: row.get(1)?,
                        theme: row.get(2)?,
                        passage: span(row.get(3)?, row.get(4)?),
                        fulfilment: span(row.get(5)?, row.get(6)?),
                        kind: row.get(7)?,
                    })
                })?
                .collect::<rusqlite::Result<_>>()?;
        }
        Ok(games)
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use crate::bible::Bible;

    /// The built games read back: every grade has a quiz, and promises come
    /// from the curated prophecies, each fulfilled outside its own verses.
    #[test]
    fn games_read_back() {
        let data = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
        if !data.join("haqor.db").exists() {
            eprintln!("skipping: data/haqor.db not generated in this checkout");
            return;
        }
        let games = Bible::open(data).unwrap().games().unwrap();
        if games.quiz.is_empty() {
            eprintln!("skipping: haqor.db has no games");
            return;
        }
        for g in &games.grades {
            assert!(games.quiz.iter().any(|q| q.grade == g.key), "{}", g.key);
        }
        assert!(games.promises.len() > 50, "{}", games.promises.len());
        for p in &games.promises {
            let at = |r: &crate::bible::VerseRef| (r.book, r.chapter, r.verse);
            assert!(
                at(&p.fulfilment.last) < at(&p.passage.first)
                    || at(&p.fulfilment.first) > at(&p.passage.last),
                "{p:?}"
            );
        }
    }
}
