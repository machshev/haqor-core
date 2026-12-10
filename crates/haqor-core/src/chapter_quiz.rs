//! Quiz questions on one chapter at a time (`data/games/chapters`, see
//! `data/GAMES.md`): their files, the checks a save must pass, sign-off, and
//! reading the built ones back for the games and the review page.
//!
//! Each question is signed off on its own, as a lexicon entry is: `status`
//! `draft` until the user has checked it, then `reviewed` with the day. Only
//! a signed-off question unchanged since is played.

use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};

use crate::bible::{Bible, VerseRef, VerseSpan};
use crate::games::QuizQuestion;
use crate::haqor_lexicon::{is_date, is_kebab, parse_reference};

/// The directory of chapter files in the games directory.
pub const CHAPTERS_DIR: &str = "chapters";

/// The games directory's index, which names the grades.
const GAMES_INDEX: &str = "games.json";

/// One chapter's questions: `chapters/<book>/<chapter>.json`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChapterFile {
    /// The book's abbreviation, as references write it (`Rom`).
    pub book: String,
    pub chapter: u8,
    pub questions: Vec<ChapterQuestion>,
}

/// A question on a chapter, with its review state. The fields serialize in
/// the order the files keep them.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ChapterQuestion {
    pub id: String,
    pub grade: String,
    /// `draft` or `reviewed`.
    pub status: String,
    /// The day it was signed off, while `status` is `reviewed`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reviewed: Option<String>,
    pub created: String,
    pub updated: String,
    pub question: String,
    pub answer: String,
    pub wrong: Vec<String>,
    /// `Rom.3.23` or `Rom.3.21-26`, in the reader's numbering.
    pub refs: Vec<String>,
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub note: String,
}

impl ChapterQuestion {
    /// Signed off and not changed since: the only kind played.
    pub fn signed_off(&self) -> bool {
        self.status == "reviewed"
            && self
                .reviewed
                .as_deref()
                .is_some_and(|day| self.updated.as_str() <= day)
    }

    /// The question as one line of JSON, its fields in their fixed order:
    /// what the database keeps and a phone review's hash is taken of, so the
    /// checkout can tell whether a file still holds the version approved.
    pub fn source(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }

    /// The SHA-256 of [`Self::source`].
    pub fn source_hash(&self) -> String {
        crate::lexicon_review::source_hash(&self.source())
    }
}

/// What a check found.
#[derive(Debug, Default, Clone, PartialEq, Eq)]
pub struct ChapterQuizSummary {
    pub chapters: usize,
    pub questions: usize,
    pub signed_off: usize,
}

/// A reference as a chapter question writes it, `Rom.3.23` or `Rom.3.21-26`:
/// Haqor's book, the chapter, and the first and last verse.
pub fn parse_span(text: &str) -> Option<(u8, u8, u8, u8)> {
    let (start, end) = match text.split_once('-') {
        Some((start, end)) => (start, Some(end)),
        None => (text, None),
    };
    let (book, chapter, first) = parse_reference(start)?;
    let last = match end {
        Some(end) => end.parse::<u8>().ok().filter(|last| *last > first)?,
        None => first,
    };
    Some((book, chapter, first, last))
}

fn pack(book: u8, chapter: u8, verse: u8) -> i64 {
    (i64::from(book) << 16) | (i64::from(chapter) << 8) | i64::from(verse)
}

/// A reference's verses packed as the database packs them.
pub fn packed_span(text: &str) -> Option<(i64, i64)> {
    let (book, chapter, first, last) = parse_span(text)?;
    Some((pack(book, chapter, first), pack(book, chapter, last)))
}

/// The grades `games.json` names, youngest first.
pub fn read_grades(games_dir: &Path) -> Result<Vec<String>> {
    let path = games_dir.join(GAMES_INDEX);
    let index: serde_json::Value = serde_json::from_str(
        &std::fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?,
    )
    .with_context(|| format!("parsing {}", path.display()))?;
    Ok(index["grades"]
        .as_array()
        .into_iter()
        .flatten()
        .filter_map(|g| g["id"].as_str().map(str::to_string))
        .collect())
}

/// Every chapter file under `games_dir/chapters`, in the Bible's order.
pub fn read_chapters(games_dir: &Path) -> Result<Vec<(PathBuf, ChapterFile)>> {
    let root = games_dir.join(CHAPTERS_DIR);
    let mut out = Vec::new();
    if !root.is_dir() {
        return Ok(out);
    }
    for book in std::fs::read_dir(&root).with_context(|| format!("reading {}", root.display()))? {
        let book = book?.path();
        if !book.is_dir() {
            continue;
        }
        for file in std::fs::read_dir(&book)? {
            let path = file?.path();
            if path.extension().is_none_or(|e| e != "json") {
                continue;
            }
            let text = std::fs::read_to_string(&path)
                .with_context(|| format!("reading {}", path.display()))?;
            let parsed: ChapterFile = serde_json::from_str(&text)
                .with_context(|| format!("{} does not fit the schema", path.display()))?;
            out.push((path, parsed));
        }
    }
    out.sort_by_key(|(path, file)| {
        let book = parse_reference(&format!("{}.1.1", file.book)).map_or(0, |r| r.0);
        (book, file.chapter, path.clone())
    });
    Ok(out)
}

/// Check every chapter file against the `grades` and the text's `verses`,
/// naming every fault at once.
pub fn check(
    files: &[(PathBuf, ChapterFile)],
    grades: &[String],
    verses: &HashSet<i64>,
) -> Result<ChapterQuizSummary> {
    let mut faults = Vec::new();
    let mut ids = HashSet::new();
    let mut chapters = HashSet::new();
    let mut summary = ChapterQuizSummary::default();
    for (path, file) in files {
        let at = format!("{}.{}", file.book, file.chapter);
        let Some((book, _, _)) = parse_reference(&format!("{at}.1")) else {
            faults.push(format!("{}: unknown book {:?}", path.display(), file.book));
            continue;
        };
        let expected = Path::new(&file.book).join(format!("{}.json", file.chapter));
        if !path.ends_with(&expected) {
            faults.push(format!(
                "{}: holds {at}, so belongs at {}/{}",
                path.display(),
                CHAPTERS_DIR,
                expected.display()
            ));
        }
        if !chapters.insert((book, file.chapter)) {
            faults.push(format!("{at}: more than one file"));
        }
        if file.questions.is_empty() {
            faults.push(format!("{at}: no questions"));
        }
        summary.chapters += 1;
        let prefix = format!("{}{}-", file.book.to_lowercase(), file.chapter);
        for q in &file.questions {
            summary.questions += 1;
            let what = format!("{at} {}", q.id);
            let mut fault = |text: String| faults.push(format!("{what}: {text}"));
            if !is_kebab(&q.id) {
                fault("id is not kebab case".into());
            }
            if !ids.insert(q.id.clone()) {
                fault("repeated id".into());
            }
            if !grades.contains(&q.grade) {
                fault(format!("unknown grade {:?}", q.grade));
            } else if !q.id.starts_with(&format!("{prefix}{}-", q.grade)) {
                fault(format!("id should begin {prefix}{}-", q.grade));
            }
            match (q.status.as_str(), &q.reviewed) {
                ("draft", None) => {}
                ("reviewed", Some(day)) if is_date(day) => {
                    if q.signed_off() {
                        summary.signed_off += 1;
                    }
                }
                ("reviewed", _) => fault("reviewed without a `reviewed` day".into()),
                ("draft", Some(_)) => fault("a draft has no `reviewed` day".into()),
                (other, _) => fault(format!("unknown status {other:?}")),
            }
            for (field, day) in [("created", &q.created), ("updated", &q.updated)] {
                if !is_date(day) {
                    fault(format!("{field} is not YYYY-MM-DD"));
                }
            }
            if q.updated < q.created {
                fault("updated before it was created".into());
            }
            if !q.question.trim().ends_with('?') {
                fault("the question does not end with ?".into());
            }
            for (field, text) in [("question", &q.question), ("answer", &q.answer)] {
                if text.trim().is_empty() || text.trim() != text {
                    fault(format!("{field} is empty or has spaces round it"));
                }
            }
            if q.note.trim() != q.note {
                fault("note has spaces round it".into());
            }
            let mut wrong: Vec<String> = Vec::new();
            for w in &q.wrong {
                if w.trim().is_empty() || w.trim() != w {
                    fault("a wrong answer is empty or has spaces round it".into());
                } else if w.eq_ignore_ascii_case(&q.answer) {
                    fault(format!("the answer {w:?} is among the wrong ones"));
                } else if wrong.iter().any(|x| x.eq_ignore_ascii_case(w)) {
                    fault(format!("wrong answer {w:?} twice"));
                } else {
                    wrong.push(w.clone());
                }
            }
            if wrong.len() < 2 {
                fault("needs at least 2 wrong answers".into());
            }
            let mut in_chapter = false;
            for r in &q.refs {
                match parse_span(r) {
                    Some((b, c, first, last)) => {
                        if (first..=last).any(|v| !verses.contains(&pack(b, c, v))) {
                            fault(format!("{r} is outside the text"));
                        }
                        in_chapter |= b == book && c == file.chapter;
                    }
                    None => fault(format!("cannot read the reference {r:?}")),
                }
            }
            if !in_chapter {
                fault(format!("no reference in {at}"));
            }
        }
    }
    if !faults.is_empty() {
        bail!("{} faults:\n  {}", faults.len(), faults.join("\n  "));
    }
    Ok(summary)
}

/// Check the chapter questions of `games_dir` against the text's `verses`.
pub fn check_dir(games_dir: &Path, verses: &HashSet<i64>) -> Result<ChapterQuizSummary> {
    check(&read_chapters(games_dir)?, &read_grades(games_dir)?, verses)
}

/// A chapter file as `jq .` lays it out.
fn file_text(file: &ChapterFile) -> Result<String> {
    let mut text = serde_json::to_string_pretty(file)?;
    text.push('\n');
    Ok(text)
}

fn write_atomically(path: &Path, text: &str) -> Result<()> {
    if let Some(dir) = path.parent() {
        std::fs::create_dir_all(dir).with_context(|| format!("creating {}", dir.display()))?;
    }
    let temporary = path.with_extension(format!("json.{}.tmp", std::process::id()));
    std::fs::write(&temporary, text).with_context(|| format!("writing {}", temporary.display()))?;
    if let Err(error) = std::fs::rename(&temporary, path) {
        let _ = std::fs::remove_file(&temporary);
        return Err(error).with_context(|| format!("replacing {}", path.display()));
    }
    Ok(())
}

/// Save one question, given as JSON, into the chapter `book` `chapter` of
/// `games_dir`, replacing the question of the same id (or adding it after
/// the last of its grade), once every chapter checks clean with it in place
/// against the text's `verses`. Nothing is written when a check fails.
pub fn save_question(
    games_dir: &Path,
    book: &str,
    chapter: u8,
    json: &str,
    verses: &HashSet<i64>,
) -> Result<ChapterQuizSummary> {
    let question: ChapterQuestion =
        serde_json::from_str(json).context("the question does not fit the schema")?;
    let grades = read_grades(games_dir)?;
    let mut files = read_chapters(games_dir)?;
    let at = files
        .iter()
        .position(|(_, f)| f.book == book && f.chapter == chapter);
    let index = match at {
        Some(index) => index,
        None => {
            let path = games_dir
                .join(CHAPTERS_DIR)
                .join(book)
                .join(format!("{chapter}.json"));
            files.push((
                path,
                ChapterFile {
                    book: book.to_string(),
                    chapter,
                    questions: Vec::new(),
                },
            ));
            files.len() - 1
        }
    };
    let questions = &mut files[index].1.questions;
    if let Some(existing) = questions.iter_mut().find(|q| q.id == question.id) {
        *existing = question;
    } else {
        let rank = |g: &str| grades.iter().position(|x| x == g).unwrap_or(usize::MAX);
        let after = questions
            .iter()
            .rposition(|q| rank(&q.grade) <= rank(&question.grade))
            .map_or(0, |i| i + 1);
        questions.insert(after, question);
    }
    let summary = check(&files, &grades, verses)?;
    let (path, file) = &files[index];
    write_atomically(path, &file_text(file)?)?;
    Ok(summary)
}

/// Sign off the question `id` in its file on `day`, if it still hashes to
/// `source_hash` (the version a phone approved); a changed question is left
/// for another review.
pub fn sign_off(games_dir: &Path, id: &str, source_hash: &str, day: &str) -> Result<()> {
    if !is_date(day) {
        bail!("{day:?} is not YYYY-MM-DD");
    }
    let mut files = read_chapters(games_dir)?;
    let (path, file) = files
        .iter_mut()
        .find(|(_, f)| f.questions.iter().any(|q| q.id == id))
        .with_context(|| format!("no chapter question {id}"))?;
    let question = file
        .questions
        .iter_mut()
        .find(|q| q.id == id)
        .expect("found above");
    if question.source_hash() != source_hash {
        bail!("{id} changed since the phone review; leave its approval pending");
    }
    question.status = "reviewed".into();
    question.reviewed = Some(day.to_string());
    if question.updated.as_str() > day {
        question.updated = day.to_string();
    }
    write_atomically(path, &file_text(file)?)
}

/// A built question as the review page reads it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChapterQuestionSource {
    pub key: String,
    /// The abbreviation (`Rom`) and Haqor's number of the book.
    pub book_name: String,
    pub book: u8,
    pub chapter: u8,
    /// [`ChapterQuestion::source`].
    pub json: String,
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

impl Bible {
    /// The chapter questions, drafts too (see [`QuizQuestion::signed_off`]),
    /// in the Bible's order and each chapter's. Empty for a database built before them.
    pub fn chapter_quiz(&self) -> rusqlite::Result<Vec<QuizQuestion>> {
        if !self.has_table("chapter_question")? {
            return Ok(Vec::new());
        }
        self.conn()
            .prepare(
                "SELECT key, grade, question, answer, wrong, refs, note, book, chapter, signed_off \
                 FROM data.chapter_question ORDER BY id",
            )?
            .query_map([], |row| {
                let json = |i: usize| -> rusqlite::Result<serde_json::Value> {
                    Ok(serde_json::from_str(&row.get::<_, String>(i)?).unwrap_or_default())
                };
                Ok(QuizQuestion {
                    key: row.get(0)?,
                    grade: row.get(1)?,
                    category: String::new(),
                    question: row.get(2)?,
                    answer: row.get(3)?,
                    wrong: json(4)?
                        .as_array()
                        .into_iter()
                        .flatten()
                        .filter_map(|v| v.as_str().map(str::to_string))
                        .collect(),
                    refs: spans(&json(5)?),
                    note: row.get(6)?,
                    book: row.get(7)?,
                    chapter: row.get(8)?,
                    signed_off: row.get(9)?,
                })
            })?
            .collect()
    }

    /// Every built chapter question, drafts too, for the review page; with
    /// `key`, only that one.
    pub fn chapter_question_sources(
        &self,
        key: Option<&str>,
    ) -> rusqlite::Result<Vec<ChapterQuestionSource>> {
        if !self.has_table("chapter_question")? {
            return Ok(Vec::new());
        }
        let mut stmt = self.conn().prepare(
            "SELECT key, book_name, book, chapter, json FROM data.chapter_question \
             WHERE ?1 IS NULL OR key = ?1 ORDER BY id",
        )?;
        stmt.query_map([key], |row| {
            Ok(ChapterQuestionSource {
                key: row.get(0)?,
                book_name: row.get(1)?,
                book: row.get(2)?,
                chapter: row.get(3)?,
                json: row.get(4)?,
            })
        })?
        .collect()
    }

    /// Every verse of the text, packed: the Peshitta's and the Greek's,
    /// which has a few the Peshitta lacks.
    pub fn text_verses(&self) -> rusqlite::Result<HashSet<i64>> {
        let mut verses = self.verse_refs()?;
        if self.has_table("greek_word")? {
            let mut stmt = self
                .conn()
                .prepare("SELECT DISTINCT ref FROM data.greek_word")?;
            for r in stmt.query_map([], |row| row.get::<_, i64>(0))? {
                verses.insert(r?);
            }
        }
        Ok(verses)
    }
}

/// How many signed-off questions each chapter has for each grade, by
/// `(book, chapter)`: what the reader's menu and the chapter picker offer.
pub fn counts(questions: &[QuizQuestion]) -> HashMap<(u8, u8), HashMap<String, usize>> {
    let mut out: HashMap<(u8, u8), HashMap<String, usize>> = HashMap::new();
    for q in questions {
        *out.entry((q.book, q.chapter))
            .or_default()
            .entry(q.grade.clone())
            .or_default() += 1;
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn question(id: &str) -> ChapterQuestion {
        ChapterQuestion {
            id: id.into(),
            grade: "junior".into(),
            status: "draft".into(),
            reviewed: None,
            created: "2026-12-10".into(),
            updated: "2026-12-10".into(),
            question: "Who wrote the letter?".into(),
            answer: "Paul".into(),
            wrong: vec!["Peter".into(), "John".into(), "James".into()],
            refs: vec!["Rom.1.1".into()],
            note: String::new(),
        }
    }

    fn verses() -> HashSet<i64> {
        (1..=32).map(|v| pack(45, 1, v)).collect()
    }

    fn folder() -> PathBuf {
        let nonce = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("haqor-chapter-quiz-{nonce}"));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join(GAMES_INDEX),
            r#"{"grades":[{"id":"little"},{"id":"junior"}],"categories":[]}"#,
        )
        .unwrap();
        dir
    }

    #[test]
    fn spans_read() {
        assert_eq!(parse_span("Rom.3.23"), Some((45, 3, 23, 23)));
        assert_eq!(parse_span("Rom.3.21-26"), Some((45, 3, 21, 26)));
        assert_eq!(parse_span("Rom.3.26-21"), None);
        assert_eq!(parse_span("Xyz.3.1"), None);
    }

    #[test]
    fn sign_off_only_when_signed_and_unchanged() {
        let mut q = question("rom1-junior-author");
        assert!(!q.signed_off());
        q.status = "reviewed".into();
        q.reviewed = Some("2026-12-10".into());
        assert!(q.signed_off());
        q.updated = "2026-12-11".into();
        assert!(!q.signed_off());
    }

    #[test]
    fn save_checks_then_writes_and_phone_sign_off_needs_same_version() -> Result<()> {
        let dir = folder();
        let q = question("rom1-junior-author");
        let summary = save_question(&dir, "Rom", 1, &serde_json::to_string(&q)?, &verses())?;
        assert_eq!(summary.questions, 1);
        let path = dir.join("chapters/Rom/1.json");
        let text = std::fs::read_to_string(&path)?;
        assert!(text.starts_with("{\n  \"book\": \"Rom\",\n  \"chapter\": 1,"));
        assert!(!text.contains("\"note\""), "an empty note is left out");

        // A fault writes nothing.
        let mut bad = question("rom1-junior-author");
        bad.refs = vec!["Rom.2.1".into()];
        let error = save_question(&dir, "Rom", 1, &serde_json::to_string(&bad)?, &verses())
            .unwrap_err()
            .to_string();
        assert!(error.contains("outside the text"), "{error}");
        assert!(error.contains("no reference in Rom.1"), "{error}");
        assert_eq!(std::fs::read_to_string(&path)?, text);

        // A younger grade's new question goes before the older's.
        let mut little = question("rom1-little-who");
        little.grade = "little".into();
        save_question(&dir, "Rom", 1, &serde_json::to_string(&little)?, &verses())?;
        let file = &read_chapters(&dir)?[0].1;
        assert_eq!(file.questions[0].id, "rom1-little-who");

        // A phone approval of an older version is refused; of this one, kept.
        assert!(sign_off(&dir, &q.id, &little.source_hash(), "2026-12-11").is_err());
        sign_off(&dir, &q.id, &q.source_hash(), "2026-12-11")?;
        let file = &read_chapters(&dir)?[0].1;
        let signed = file.questions.iter().find(|x| x.id == q.id).unwrap();
        assert!(signed.signed_off());
        assert_eq!(signed.reviewed.as_deref(), Some("2026-12-11"));
        assert_eq!(check_dir(&dir, &verses())?.signed_off, 1);
        std::fs::remove_dir_all(dir)?;
        Ok(())
    }

    #[test]
    fn faults_are_named() {
        let mut q = question("rom1-teen-author");
        q.question = "Who wrote it".into();
        q.wrong = vec!["Paul".into()];
        q.status = "reviewed".into();
        let files = vec![(
            PathBuf::from("chapters/Rom/2.json"),
            ChapterFile {
                book: "Rom".into(),
                chapter: 1,
                questions: vec![q],
            },
        )];
        let error = check(&files, &["junior".into()], &verses())
            .unwrap_err()
            .to_string();
        for fault in [
            "belongs at chapters/Rom/1.json",
            "id should begin rom1-junior-",
            "reviewed without a `reviewed` day",
            "does not end with ?",
            "among the wrong ones",
            "at least 2 wrong answers",
        ] {
            assert!(error.contains(fault), "{fault}: {error}");
        }
    }
}
