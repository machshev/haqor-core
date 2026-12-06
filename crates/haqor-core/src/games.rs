//! Haqor's games: a Bible quiz, the guessing game "who/what/where am I?"
//! and "where is it from?", graded by age, every answer backed by the verses that give it (see
//! `haqor-db-gen`'s `games` module and `data/GAMES.md`).
//!
//! The core serves the questions; playing them (turns, teams, scores) is the
//! app's.

use crate::bible::{Bible, VerseRef, VerseSpan};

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

/// Everything the games draw on.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Games {
    pub grades: Vec<GameGrade>,
    pub categories: Vec<GameCategory>,
    pub quiz: Vec<QuizQuestion>,
    pub riddles: Vec<Riddle>,
    /// Empty for a grade that plays verses from anywhere.
    pub verses: Vec<GameVerse>,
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
        Ok(Games {
            grades,
            categories,
            quiz,
            riddles,
            verses,
        })
    }
}
