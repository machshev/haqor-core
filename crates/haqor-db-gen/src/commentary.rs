//! Build Haqor's own commentary from `data/commentary/` (see
//! `data/COMMENTARY.md`): notes on passages and on any other element the app
//! shows (a word, a person or place, a prophecy, a find, a doctrine…), which
//! every reader sees beside the commentary of their own.
//!
//! Each note is one file, `<id>.json`, written in the app's own commentary
//! shape so the app reads both alike:
//!
//! ```json
//! {
//!   "id": "gen-2-15-set-down",
//!   "title": "Yahweh Elohim set the man down",
//!   "anchors": [{"book": 0, "chapter": 2, "verse": 15}],
//!   "refs": [{"kind": "word", "id": "hebrew:root:נוח", "label": "נוח",
//!             "data": {"root": "נוח", "surface": "וַיַּנִּחֵהוּ"}}],
//!   "text": "Markdown",
//!   "created": "2026-11-29",
//!   "updated": "2026-11-29"
//! }
//! ```
//!
//! `title` is the note's heading, shown above its text and wherever the
//! note is listed (a study's outline); `anchors` are passages, by the app's 0-based book index in Tanakh order;
//! `refs` are the app's element references (`kind`, `id`, `label`, and the
//! `detail` and `data` the kind needs). The result is one table,
//! `commentary(id, note_json)`, the note as the app stores one of its own,
//! with its dates as epoch milliseconds.

use std::collections::{BTreeMap, HashSet};
use std::path::Path;

use anyhow::{Context, Result, bail, ensure};
use log::info;
use rusqlite::{Connection, OptionalExtension, params};
use serde_json::{Map, Value, json};

use crate::runtime_db::pack_ref;

pub const COMMENTARY_DIR: &str = "commentary";

pub const SCHEMA: &str = "
DROP TABLE IF EXISTS commentary;
CREATE TABLE commentary(
    id        TEXT PRIMARY KEY,
    note_json TEXT NOT NULL
);
";

/// The keys a note's file may have.
const KEYS: &[&str] = &[
    "id", "title", "anchors", "refs", "text", "created", "updated",
];

/// The keys a passage may have.
const PASSAGE_KEYS: &[&str] = &[
    "book",
    "chapter",
    "verse",
    "wholeChapter",
    "endChapter",
    "endVerse",
    "startWord",
    "endWord",
];

/// The element kinds the app knows; a ref of any other is refused, as a
/// typo the app would keep but never show.
const KINDS: &[&str] = &[
    "passage",
    "word",
    "name",
    "prophecy",
    "find",
    "doctrine",
    "cognate",
    "link",
    "reference",
    "event",
    "journey",
    "sequence",
    "outline",
    "apologetics",
    "parallel",
    "commentary",
];

#[derive(Debug, Default, PartialEq, Eq)]
pub struct CommentarySummary {
    pub notes: usize,
    pub anchors: usize,
    pub refs: usize,
}

/// One note, read and checked: its id and the JSON the app stores.
#[derive(Debug)]
struct Note {
    id: String,
    json: Value,
    anchors: usize,
    refs: usize,
}

/// What the notes are checked against: the verses there are, and the people
/// and places by their record id.
struct Checks {
    verses: HashSet<i64>,
    names: BTreeMap<i64, String>,
}

impl Checks {
    fn from_db(db: &Connection) -> Result<Self> {
        let mut verses: HashSet<i64> = db
            .prepare("SELECT ref FROM verse")?
            .query_map([], |row| row.get(0))?
            .collect::<rusqlite::Result<_>>()?;
        // The Greek NT has a few verses the Peshitta does not.
        if has_table(db, "greek_word")? {
            verses.extend(
                db.prepare("SELECT DISTINCT ref FROM greek_word")?
                    .query_map([], |row| row.get::<_, i64>(0))?
                    .collect::<rusqlite::Result<Vec<_>>>()?,
            );
        }
        let names = if has_table(db, "name_entity")? {
            db.prepare("SELECT entity_id, name FROM name_entity")?
                .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))?
                .collect::<rusqlite::Result<_>>()?
        } else {
            BTreeMap::new()
        };
        Ok(Self { verses, names })
    }

    fn verse(&self, book: i64, chapter: i64, verse: i64) -> bool {
        self.verses.contains(&pack_ref(book + 1, chapter, verse))
    }
}

fn has_table(db: &Connection, name: &str) -> Result<bool> {
    Ok(db
        .query_row(
            "SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = ?1",
            [name],
            |_| Ok(()),
        )
        .optional()?
        .is_some())
}

/// A date, `YYYY-MM-DD`, as the app's epoch milliseconds (its midnight, UTC).
fn epoch_ms(date: &str) -> Result<i64> {
    let parts: Vec<i64> = date
        .split('-')
        .map(|p| p.parse::<i64>())
        .collect::<Result<_, _>>()
        .ok()
        .filter(|p: &Vec<i64>| p.len() == 3)
        .with_context(|| format!("date {date:?} is not YYYY-MM-DD"))?;
    let (y, m, d) = (parts[0], parts[1], parts[2]);
    let days_in_month = match m {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 if (y % 4 == 0 && y % 100 != 0) || y % 400 == 0 => 29,
        2 => 28,
        _ => bail!("date {date:?} has no month {m}"),
    };
    ensure!(
        (1..=days_in_month).contains(&d),
        "date {date:?} has no day {d}"
    );
    // Days from the civil date (Howard Hinnant's algorithm).
    let y = if m <= 2 { y - 1 } else { y };
    let era = y.div_euclid(400);
    let yoe = y - era * 400;
    let mp = (m + 9) % 12;
    let doy = (153 * mp + 2) / 5 + d - 1;
    let doe = yoe * 365 + yoe / 4 - yoe / 100 + doy;
    let days = era * 146_097 + doe - 719_468;
    Ok(days * 86_400_000)
}

fn int(map: &Map<String, Value>, key: &str) -> Result<Option<i64>> {
    match map.get(key) {
        None => Ok(None),
        Some(v) => v
            .as_i64()
            .map(Some)
            .with_context(|| format!("{key} is not a whole number")),
    }
}

/// Check a passage: known keys, a verse that exists at each end, and words
/// given as a pair.
fn check_passage(value: &Value, checks: &Checks) -> Result<()> {
    let map = value.as_object().context("a passage is not an object")?;
    for key in map.keys() {
        ensure!(
            PASSAGE_KEYS.contains(&key.as_str()),
            "unknown passage key {key:?}"
        );
    }
    let book = int(map, "book")?.context("a passage has no book")?;
    let chapter = int(map, "chapter")?.context("a passage has no chapter")?;
    let verse = int(map, "verse")?.context("a passage has no verse")?;
    ensure!((0..66).contains(&book), "book {book} is not 0–65");
    ensure!(
        checks.verse(book, chapter, verse),
        "book {book} {chapter}:{verse} is not a verse"
    );
    let end_chapter = int(map, "endChapter")?.unwrap_or(chapter);
    let end_verse = int(map, "endVerse")?;
    if end_verse.is_some() || end_chapter != chapter {
        let end_verse = end_verse.context("an endChapter needs an endVerse")?;
        ensure!(
            (end_chapter, end_verse) >= (chapter, verse),
            "book {book} {chapter}:{verse} ends before it starts"
        );
        ensure!(
            checks.verse(book, end_chapter, end_verse),
            "book {book} {end_chapter}:{end_verse} is not a verse"
        );
    }
    let start_word = int(map, "startWord")?;
    let end_word = int(map, "endWord")?;
    ensure!(
        start_word.is_some() == end_word.is_some(),
        "startWord and endWord go together"
    );
    if map.get("wholeChapter").and_then(Value::as_bool) == Some(true) {
        ensure!(
            verse == 1 && end_verse.is_none() && start_word.is_none(),
            "a whole chapter starts at verse 1 and has no end or words"
        );
    }
    Ok(())
}

/// Check an element reference: a known kind, an id, a label; a name that is
/// the record it names, a word with its root and language.
fn check_ref(value: &Value, checks: &Checks) -> Result<()> {
    let map = value.as_object().context("a ref is not an object")?;
    for key in map.keys() {
        ensure!(
            ["kind", "id", "label", "detail", "data"].contains(&key.as_str()),
            "unknown ref key {key:?}"
        );
    }
    let text = |key: &str| map.get(key).and_then(Value::as_str).unwrap_or("");
    let (kind, id, label) = (text("kind"), text("id"), text("label"));
    ensure!(KINDS.contains(&kind), "unknown ref kind {kind:?}");
    ensure!(kind != "passage", "a passage goes in anchors, not refs");
    ensure!(!id.is_empty(), "a {kind} ref has no id");
    ensure!(!label.is_empty(), "the {kind} ref {id:?} has no label");
    let data = map.get("data").and_then(Value::as_object);
    match kind {
        "name" => {
            let record: i64 = id
                .parse()
                .with_context(|| format!("name ref id {id:?} is not a record id"))?;
            if !checks.names.is_empty() {
                let name = checks
                    .names
                    .get(&record)
                    .with_context(|| format!("no person or place has record id {record}"))?;
                // Record ids follow the source's order, so a rebuild can move
                // them; the label catches a ref left pointing at another.
                ensure!(
                    name == label,
                    "record {record} is {name:?}, not {label:?}: has its id moved?"
                );
            }
            ensure!(
                data.and_then(|d| d.get("record")).and_then(Value::as_i64) == Some(record),
                "the name ref {id:?} needs data.record {record}"
            );
        }
        "word" => {
            let parts: Vec<&str> = id.splitn(3, ':').collect();
            ensure!(
                parts.len() == 3
                    && ["hebrew", "aramaic", "greek"].contains(&parts[0])
                    && ["root", "form"].contains(&parts[1]),
                "word ref id {id:?} is not <language>:root|form:<letters>"
            );
            let surface = data.and_then(|d| d.get("surface")).and_then(Value::as_str);
            ensure!(
                surface.is_some_and(|s| !s.is_empty()),
                "the word ref {id:?} needs data.surface"
            );
            if parts[1] == "root" {
                ensure!(
                    data.and_then(|d| d.get("root")).and_then(Value::as_str) == Some(parts[2]),
                    "the word ref {id:?} needs data.root {:?}",
                    parts[2]
                );
            }
        }
        _ => {}
    }
    Ok(())
}

/// The app's book abbreviations in its own order (Tanakh order, Psalms 26),
/// as its share links write a passage: `Gen.2.15`, `2Kgs.19.12`.
const LINK_BOOKS: [&str; 66] = [
    "Gen", "Exod", "Lev", "Num", "Deut", "Josh", "Judg", "1Sam", "2Sam", "1Kgs", "2Kgs", "Isa",
    "Jer", "Ezek", "Hos", "Joel", "Amos", "Obad", "Jonah", "Mic", "Nah", "Hab", "Zeph", "Hag",
    "Zech", "Mal", "Ps", "Prov", "Job", "Song", "Ruth", "Lam", "Eccl", "Esth", "Dan", "Ezra",
    "Neh", "1Chr", "2Chr", "Matt", "Mark", "Luke", "John", "Acts", "Rom", "1Cor", "2Cor", "Gal",
    "Eph", "Phil", "Col", "1Thess", "2Thess", "1Tim", "2Tim", "Titus", "Phlm", "Heb", "Jas",
    "1Pet", "2Pet", "1John", "2John", "3John", "Jude", "Rev",
];

/// A linked passage: its book and its first and last (chapter, verse).
type LinkedPassage = (i64, (i64, i64), (i64, i64));

/// What a note's text links to by its `haqor:` links (`[2:15](haqor:/Gen.2.15)`,
/// `[Noah](haqor:/name/2199?l=Noah)`): elements by kind and id, and
/// passages as a book and their first and last (chapter, verse).
#[derive(Debug, Default)]
struct TextLinks {
    elements: HashSet<(String, String)>,
    passages: Vec<LinkedPassage>,
}

impl TextLinks {
    fn of(text: &str) -> Self {
        let mut links = Self::default();
        let mut rest = text;
        while let Some(at) = rest.find("](haqor:/") {
            let after = &rest[at + "](haqor:/".len()..];
            let end = after
                .find(|c: char| c == ')' || c.is_whitespace())
                .unwrap_or(after.len());
            let path = after[..end].split('?').next().unwrap_or("");
            match path.split('/').collect::<Vec<_>>()[..] {
                [passage] => {
                    if let Some(p) = link_passage(&percent_decode(passage)) {
                        links.passages.push(p);
                    }
                }
                [kind, id] => {
                    links
                        .elements
                        .insert((percent_decode(kind), percent_decode(id)));
                }
                _ => {}
            }
            rest = &after[end..];
        }
        links
    }

    /// Whether a linked passage covers the verse where [anchor] starts.
    fn covers(&self, book: i64, chapter: i64, verse: i64) -> bool {
        self.passages.iter().any(|&(b, start, end)| {
            b == book && start <= (chapter, verse) && (chapter, verse) <= end
        })
    }
}

/// A passage as a share link writes it: `Gen.2.15`, `Gen.2.11-14`,
/// `Gen.1.31-2.3`, `Ps.23` (the whole chapter), with any `@` words dropped.
fn link_passage(path: &str) -> Option<LinkedPassage> {
    let path = path.split('@').next()?;
    let parts: Vec<&str> = path.split('.').collect();
    let name = parts.first()?;
    let book = LINK_BOOKS
        .iter()
        .position(|b| b.eq_ignore_ascii_case(name))? as i64;
    let chapter: i64 = parts.get(1)?.parse().ok()?;
    let Some(verses) = parts.get(2) else {
        return Some((book, (chapter, 1), (chapter, i64::MAX)));
    };
    let (verse, to) = match verses.split_once('-') {
        Some((v, to)) => (v.parse().ok()?, Some(to.parse::<i64>().ok()?)),
        None => (verses.parse().ok()?, None),
    };
    let end = match (to, parts.get(3)) {
        (Some(end_chapter), Some(end_verse)) => (end_chapter, end_verse.parse().ok()?),
        (Some(end_verse), None) => (chapter, end_verse),
        _ => (chapter, verse),
    };
    Some((book, (chapter, verse), end))
}

/// `%XX` escapes decoded as UTF-8.
fn percent_decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%'
            && let Some(byte) = text
                .get(i + 1..i + 3)
                .and_then(|h| u8::from_str_radix(h, 16).ok())
        {
            out.push(byte);
            i += 3;
            continue;
        }
        out.push(bytes[i]);
        i += 1;
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// Check that [text] links every anchor and ref of its note, so the app
/// can show them all inline and leave nothing in a line of its own.
fn check_links(text: &str, anchors: &[Value], refs: &[Value]) -> Result<()> {
    let links = TextLinks::of(text);
    let mut missing = Vec::new();
    for (i, a) in anchors.iter().enumerate() {
        let (book, chapter, verse) = (
            a["book"].as_i64().unwrap_or(-1),
            a["chapter"].as_i64().unwrap_or(-1),
            a["verse"].as_i64().unwrap_or(-1),
        );
        if !links.covers(book, chapter, verse) {
            let name = LINK_BOOKS.get(book as usize).unwrap_or(&"?");
            missing.push(format!("anchors[{i}] {name} {chapter}:{verse}"));
        }
    }
    for (i, r) in refs.iter().enumerate() {
        let key = (
            r["kind"].as_str().unwrap_or("").to_string(),
            r["id"].as_str().unwrap_or("").to_string(),
        );
        if !links.elements.contains(&key) {
            missing.push(format!(
                "refs[{i}] {} {:?}",
                key.0,
                r["label"].as_str().unwrap_or("")
            ));
        }
    }
    ensure!(
        missing.is_empty(),
        "the text does not link {}: write each in as a haqor: link",
        missing.join(", ")
    );
    Ok(())
}

/// A heading: one line of words, with no links (the text links what it is
/// on) and no closing stop, as it would show in a list.
fn check_title(title: &str) -> Result<()> {
    ensure!(!title.trim().is_empty(), "a note has no title");
    ensure!(
        title == title.trim() && !title.contains('\n'),
        "the title {title:?} is not one line"
    );
    ensure!(
        !title.contains("]("),
        "the title {title:?} has a link: link in the text"
    );
    ensure!(
        !title.ends_with(['.', ':', ';', ',']),
        "the title {title:?} ends in a stop"
    );
    Ok(())
}

fn read_note(path: &Path, checks: &Checks) -> Result<Note> {
    let text = std::fs::read_to_string(path)?;
    let value: Value = serde_json::from_str(&text)?;
    let map = value.as_object().context("a note is not an object")?;
    for key in map.keys() {
        ensure!(KEYS.contains(&key.as_str()), "unknown key {key:?}");
    }
    let id = map
        .get("id")
        .and_then(Value::as_str)
        .context("no id")?
        .to_string();
    let stem = path.file_stem().and_then(|s| s.to_str()).unwrap_or("");
    ensure!(id == stem, "id {id:?} is not the file's name {stem:?}");
    ensure!(
        !id.is_empty()
            && id
                .chars()
                .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-'),
        "id {id:?} is not lower-case letters, digits and hyphens"
    );
    let anchors = map
        .get("anchors")
        .map(|v| v.as_array().cloned().context("anchors is not a list"))
        .transpose()?
        .unwrap_or_default();
    let refs = map
        .get("refs")
        .map(|v| v.as_array().cloned().context("refs is not a list"))
        .transpose()?
        .unwrap_or_default();
    ensure!(
        !anchors.is_empty() || !refs.is_empty(),
        "a note is on at least one passage or element"
    );
    for (i, a) in anchors.iter().enumerate() {
        check_passage(a, checks).with_context(|| format!("anchors[{i}]"))?;
    }
    let mut keys = HashSet::new();
    for (i, r) in refs.iter().enumerate() {
        check_ref(r, checks).with_context(|| format!("refs[{i}]"))?;
        let key = format!("{}:{}", r["kind"], r["id"]);
        ensure!(keys.insert(key.clone()), "refs[{i}] repeats {key}");
    }
    let title = map.get("title").and_then(Value::as_str).unwrap_or("");
    check_title(title)?;
    let body = map.get("text").and_then(Value::as_str).unwrap_or("");
    ensure!(!body.trim().is_empty(), "a note has no text");
    check_links(body, &anchors, &refs)?;
    let date = |key: &str| -> Result<i64> {
        epoch_ms(
            map.get(key)
                .and_then(Value::as_str)
                .with_context(|| format!("no {key} date"))?,
        )
    };
    let (created, updated) = (date("created")?, date("updated")?);
    ensure!(updated >= created, "updated before created");
    let json = json!({
        "title": title,
        "anchors": anchors,
        "refs": refs,
        "text": body,
        "created": created,
        "updated": updated,
    });
    Ok(Note {
        id,
        json,
        anchors: anchors.len(),
        refs: refs.len(),
    })
}

/// Read every note in [dir], in id order, checked against [checks]; every
/// note's problem is reported, not only the first.
fn read_dir(dir: &Path, checks: &Checks) -> Result<Vec<Note>> {
    if !dir.exists() {
        return Ok(Vec::new());
    }
    let mut paths: Vec<_> = std::fs::read_dir(dir)
        .with_context(|| format!("reading {}", dir.display()))?
        .map(|entry| entry.map(|e| e.path()))
        .collect::<std::io::Result<_>>()?;
    paths.retain(|p| p.extension().is_some_and(|e| e == "json"));
    paths.sort();
    let mut notes = Vec::new();
    let mut problems = Vec::new();
    for path in &paths {
        match read_note(path, checks) {
            Ok(note) => notes.push(note),
            Err(error) => problems.push(format!("{}: {error:#}", path.display())),
        }
    }
    if !problems.is_empty() {
        bail!("commentary has problems:\n{}", problems.join("\n"));
    }
    Ok(notes)
}

/// Build the `commentary` table of [db] from the notes in [dir].
pub fn build_commentary(db: &Connection, dir: &Path) -> Result<CommentarySummary> {
    let checks = Checks::from_db(db)?;
    let notes = read_dir(dir, &checks)?;
    db.execute_batch(SCHEMA)?;
    let mut summary = CommentarySummary::default();
    {
        let mut insert = db.prepare("INSERT INTO commentary(id, note_json) VALUES (?1, ?2)")?;
        for note in &notes {
            insert.execute(params![note.id, note.json.to_string()])?;
            summary.notes += 1;
            summary.anchors += note.anchors;
            summary.refs += note.refs;
        }
    }
    info!(
        "Wrote {} commentary notes on {} passages and {} other elements",
        summary.notes, summary.anchors, summary.refs
    );
    Ok(summary)
}

/// Rebuild the commentary of the runtime database at [path] in place.
pub fn gen_commentary(path: &Path, dir: &Path) -> Result<CommentarySummary> {
    let db = Connection::open(path).with_context(|| format!("opening {}", path.display()))?;
    let summary = build_commentary(&db, dir)?;
    crate::runtime_db::restamp_built(&db)?;
    Ok(summary)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn db() -> Connection {
        let db = Connection::open_in_memory().unwrap();
        db.execute_batch(
            "CREATE TABLE verse(ref INTEGER PRIMARY KEY);
             CREATE TABLE name_entity(entity_id INTEGER PRIMARY KEY, name TEXT);
             INSERT INTO name_entity VALUES (2199, 'Noah');",
        )
        .unwrap();
        for (c, v) in [(2, 15), (5, 29), (8, 4)] {
            db.execute("INSERT INTO verse VALUES (?1)", [pack_ref(1, c, v)])
                .unwrap();
        }
        db
    }

    fn write(dir: &Path, id: &str, note: Value) {
        std::fs::write(dir.join(format!("{id}.json")), note.to_string()).unwrap();
    }

    fn temp_dir(name: &str) -> std::path::PathBuf {
        let dir =
            std::env::temp_dir().join(format!("haqor-commentary-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// A text linking the test note's passages and elements.
    const TEXT: &str = "[וַיַּנִּחֵהוּ](haqor:/word/hebrew%3Aroot%3A%D7%A0%D7%95%D7%97) in \
        [2:15](haqor:/Gen.2.15), [Noah](haqor:/name/2199?l=Noah) in [5:29](haqor:/Gen.5.29).";

    #[test]
    fn notes_build_in_the_apps_shape() {
        let dir = temp_dir("ok");
        write(
            &dir,
            "set-down",
            json!({
                "id": "set-down",
                "title": "Set down *her*",
                "anchors": [
                    {"book": 0, "chapter": 2, "verse": 15},
                    {"book": 0, "chapter": 5, "verse": 29, "startWord": 0, "endWord": 2}
                ],
                "refs": [
                    {"kind": "name", "id": "2199", "label": "Noah",
                     "data": {"record": 2199, "nameKind": "person"}},
                    {"kind": "word", "id": "hebrew:root:נוח", "label": "נוח",
                     "data": {"root": "נוח", "surface": "וַיַּנִּחֵהוּ"}}
                ],
                "text": TEXT,
                "created": "2026-11-29",
                "updated": "2026-11-29"
            }),
        );
        let db = db();
        let summary = build_commentary(&db, &dir).unwrap();
        assert_eq!(
            summary,
            CommentarySummary {
                notes: 1,
                anchors: 2,
                refs: 2
            }
        );
        let (id, json): (String, String) = db
            .query_row("SELECT id, note_json FROM commentary", [], |r| {
                Ok((r.get(0)?, r.get(1)?))
            })
            .unwrap();
        assert_eq!(id, "set-down");
        let note: Value = serde_json::from_str(&json).unwrap();
        assert_eq!(note["title"], "Set down *her*");
        assert_eq!(note["text"], TEXT);
        assert_eq!(note["created"], 1795910400000_i64);
        assert!(note.get("id").is_none());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn every_problem_is_reported() {
        let dir = temp_dir("bad");
        let base = |id: &str| {
            json!({"id": id, "title": "A heading", "anchors": [{"book": 0, "chapter": 2, "verse": 15}],
                   "text": "x", "created": "2026-11-29", "updated": "2026-11-29"})
        };
        let mut no_verse = base("no-verse");
        no_verse["anchors"] = json!([{"book": 0, "chapter": 2, "verse": 99}]);
        write(&dir, "no-verse", no_verse);
        let mut moved = base("moved");
        moved["refs"] = json!([{"kind": "name", "id": "2199", "label": "Adam",
                                "data": {"record": 2199}}]);
        write(&dir, "moved", moved);
        let mut kind = base("kind");
        kind["refs"] = json!([{"kind": "hymn", "id": "x", "label": "x"}]);
        write(&dir, "kind", kind);
        write(&dir, "wrong-name", base("other"));
        write(&dir, "unlinked", base("unlinked"));
        let mut untitled = base("untitled");
        untitled.as_object_mut().unwrap().remove("title");
        write(&dir, "untitled", untitled);
        let mut stop = base("stop");
        stop["title"] = json!("A heading.");
        write(&dir, "stop", stop);
        let mut linked = base("linked");
        linked["title"] = json!("On [2:15](haqor:/Gen.2.15)");
        write(&dir, "linked", linked);
        let mut empty = base("empty");
        empty["text"] = json!("  ");
        write(&dir, "empty", empty);
        let error = format!("{:#}", build_commentary(&db(), &dir).unwrap_err());
        for expected in [
            "2:99 is not a verse",
            "record 2199 is \"Noah\", not \"Adam\"",
            "unknown ref kind \"hymn\"",
            "is not the file's name",
            "a note has no text",
            "a note has no title",
            "ends in a stop",
            "has a link",
            "the text does not link anchors[0] Gen 2:15",
        ] {
            assert!(error.contains(expected), "{expected:?} not in {error}");
        }
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn links_are_read_as_the_app_writes_them() {
        assert_eq!(link_passage("Gen.2.15"), Some((0, (2, 15), (2, 15))));
        assert_eq!(link_passage("Num.3.7-8"), Some((3, (3, 7), (3, 8))));
        assert_eq!(link_passage("Gen.1.31-2.3"), Some((0, (1, 31), (2, 3))));
        assert_eq!(link_passage("2Kgs.19.12"), Some((10, (19, 12), (19, 12))));
        assert_eq!(link_passage("Ps.23"), Some((26, (23, 1), (23, i64::MAX))));
        assert_eq!(link_passage("Gen.1.3@2-4"), Some((0, (1, 3), (1, 3))));
        assert_eq!(link_passage("Nope.1.1"), None);
        let links = TextLinks::of(
            "[x](haqor:/name/77?l=Adam) [y](haqor:/word/hebrew%3Aroot%3A%D7%90) [z](https://a.b)",
        );
        assert!(links.elements.contains(&("name".into(), "77".into())));
        assert!(
            links
                .elements
                .contains(&("word".into(), "hebrew:root:א".into()))
        );
        assert_eq!(links.elements.len(), 2);
    }

    #[test]
    fn no_directory_is_no_commentary() {
        let db = db();
        let summary = build_commentary(&db, Path::new("/nonexistent/commentary")).unwrap();
        assert_eq!(summary.notes, 0);
        let count: i64 = db
            .query_row("SELECT count(*) FROM commentary", [], |r| r.get(0))
            .unwrap();
        assert_eq!(count, 0);
    }

    /// The shipped notes read cleanly against the built database.
    #[test]
    fn shipped_notes_check() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let database = root.join("data/haqor.db");
        if !database.exists() {
            eprintln!("skipping: data/haqor.db unavailable");
            return;
        }
        let db = Connection::open_in_memory().unwrap();
        db.execute("ATTACH DATABASE ?1 AS src", [database.to_string_lossy()])
            .unwrap();
        db.execute_batch(
            "CREATE TABLE verse AS SELECT ref FROM src.verse;
             CREATE TABLE greek_word AS SELECT DISTINCT ref FROM src.greek_word;
             CREATE TABLE name_entity AS SELECT entity_id, name FROM src.name_entity;",
        )
        .unwrap();
        build_commentary(&db, &root.join("data").join(COMMENTARY_DIR)).unwrap();
    }
}
