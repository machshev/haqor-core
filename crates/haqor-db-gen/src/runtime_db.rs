//! Curate the four generation databases into the single runtime `haqor.db`.
//!
//! See `doc/adr/0006-single-runtime-database.md`. The generation databases stay
//! as the pipeline's cache — they are what the fast iteration loops rebuild —
//! and this stage distils them into what the reader actually needs:
//!
//! - **decisions, not candidate space.** `analyses` / `noun_analyses` do not
//!   ship. Every distinct (surface, OSHB tagging) pair that occurs in the
//!   corpus is resolved here, once, into a `word_info` row; the runtime looks
//!   it up instead of searching. 304,229 tokens collapse to ~93k renderings.
//! - **references packed.** `(book, chapter, verse)` becomes a single `ref`
//!   integer, so verse-keyed tables carry one column and one index.
//! - **strings interned.** Glosses and the closed morphology enumerations
//!   become dictionary rows; `oshb_primary.source_word` (16 MiB of pointed text
//!   read only to derive a proclitic prefix) is not carried at all.
//! - **generation-only tables dropped.** `occurrences` duplicates `verse_word`,
//!   `lexicon.english` and `entry_index` feed the build alone, and the review
//!   views describe work in progress rather than the reader's data.
//!
//! Naming follows the runtime's function, not the sources: `bdb` becomes
//! `lexicon_entry`, `sedra.words` becomes `syriac_word`. Attribution lives in
//! the READMEs and the app's About view.

use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result, bail, ensure};
use haqor_core::bible::HebrewWord;
use haqor_core::resolve::{TokenTagging, resolve};
use log::info;
use rusqlite::{Connection, OptionalExtension, params};
use serde_json::Value;

/// Schema version of the emitted database. Bump when a reader would have to
/// change to keep understanding `haqor.db`.
pub const SCHEMA_VERSION: u32 = 1;

/// How `verse.words` and `lexicon_entry.body` are stored. Both are only ever
/// fetched whole, never queried, so compressing them costs nothing at read
/// time — but it does cost the ability to read the database with `sqlite3`,
/// which is worth keeping in a debug build.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BlobCodec {
    None,
    Zstd,
}

impl BlobCodec {
    pub fn as_str(self) -> &'static str {
        match self {
            BlobCodec::None => "none",
            BlobCodec::Zstd => "zstd",
        }
    }
}

impl std::str::FromStr for BlobCodec {
    type Err = anyhow::Error;

    fn from_str(value: &str) -> Result<Self> {
        match value {
            "none" => Ok(BlobCodec::None),
            "zstd" => Ok(BlobCodec::Zstd),
            other => bail!("unknown blob codec {other:?} (expected \"none\" or \"zstd\")"),
        }
    }
}

/// Pack a verse reference into the single integer the runtime keys on.
pub fn pack_ref(book: i64, chapter: i64, verse: i64) -> i64 {
    (book << 16) | (chapter << 8) | verse
}

/// Interning pool: distinct strings in, small integer ids out.
#[derive(Default)]
struct Pool {
    ids: HashMap<String, i64>,
}

impl Pool {
    /// Id for `value`, inserting it on first sight. Returns `None` for the
    /// empty string so callers can store a NULL instead of pooling a blank.
    fn intern(&mut self, value: &str) -> Option<i64> {
        if value.is_empty() {
            return None;
        }
        let next = self.ids.len() as i64 + 1;
        Some(*self.ids.entry(value.to_string()).or_insert(next))
    }

    fn rows(&self) -> Vec<(i64, &str)> {
        let mut rows: Vec<(i64, &str)> = self.ids.iter().map(|(k, v)| (*v, k.as_str())).collect();
        rows.sort_unstable();
        rows
    }
}

/// The closed morphology enumerations of a [`HebrewWord`], interned as a unit:
/// a resolved reading repeats the same combination thousands of times.
#[derive(Clone, PartialEq, Eq, Hash, PartialOrd, Ord)]
struct MorphCell {
    part_of_speech: String,
    form: String,
    tense: String,
    person: String,
    gender: String,
    number: String,
    state: String,
    prefix: String,
    obj_suffix: String,
}

impl MorphCell {
    fn of(word: &HebrewWord) -> Self {
        let text = |value: &Option<String>| value.clone().unwrap_or_default();
        MorphCell {
            part_of_speech: text(&word.part_of_speech),
            form: text(&word.form),
            tense: text(&word.tense),
            person: text(&word.person),
            gender: text(&word.gender),
            number: text(&word.number),
            state: text(&word.state),
            prefix: text(&word.prefix),
            obj_suffix: text(&word.obj_suffix),
        }
    }
}

const FLAG_VAV_CON: i64 = 1;
const FLAG_IS_NAME: i64 = 2;
/// A `word_info` row holding a corpus review's analysis of one word.
pub(crate) const FLAG_REVIEWED: i64 = 4;

/// A resolved rendering, keyed by the surface and the OSHB tagging that
/// produced it. Tokens sharing both share a row.
#[derive(Clone, PartialEq, Eq, Hash)]
struct InfoKey {
    surface_id: i64,
    tagging: Option<(String, String, String)>,
}

/// A stored rendering: what the reader ends up displaying, with the strings
/// already interned. Distinct taggings that resolve to the same thing — the
/// common case, since a tagging differs by pointing the resolution discards —
/// share one row.
type InfoRow = (i64, String, Option<i64>, i64, i64);

struct Builder {
    cells: HashMap<MorphCell, i64>,
    glosses: Pool,
    infos: HashMap<InfoKey, i64>,
    /// Emitted `word_info` rows, in id order: (surface_id, root, gloss_id,
    /// cell_id, flags).
    info_rows: Vec<InfoRow>,
    /// Row content back to its id, so an identical rendering is stored once.
    row_ids: HashMap<InfoRow, i64>,
    /// How many of each surface's tokens resolved to each rendering, for the
    /// position-free default (see [`Builder::surface_default`]).
    token_infos: HashMap<i64, HashMap<i64, u32>>,
}

impl Builder {
    fn new() -> Self {
        Builder {
            cells: HashMap::new(),
            glosses: Pool::default(),
            infos: HashMap::new(),
            info_rows: Vec::new(),
            row_ids: HashMap::new(),
            token_infos: HashMap::new(),
        }
    }

    /// Record that one token of `surface_id` resolved to `info_id`.
    fn count_token(&mut self, surface_id: i64, info_id: i64) {
        *self
            .token_infos
            .entry(surface_id)
            .or_default()
            .entry(info_id)
            .or_default() += 1;
    }

    /// The position-free rendering of a surface, given the one resolved with
    /// no tagging (`untagged`). That one falls back on the parser's top
    /// analysis, whose root is sometimes a skeleton no lexeme is filed under
    /// (עָשׂוּ "they did" read under עושׂ, וַיָּמָת "and he died" under מתת),
    /// while the surface's own tokens, resolved through their tagging, name the
    /// real root. So a default whose root neither the lexicon nor a curated
    /// override knows gives way to the rendering most of its tokens get, when
    /// that one's root is known. A rootless default — a function word, looked
    /// up by its form — stays as it is, and a surface the untagged pass cannot
    /// read at all takes its tokens' rendering outright.
    fn surface_default(
        &self,
        filed_roots: &HashSet<String>,
        surface_id: i64,
        untagged: Option<i64>,
    ) -> Option<i64> {
        let filed = |root: &str| filed_roots.contains(root);
        let root_of = |id: i64| self.info_rows[id as usize - 1].1.as_str();
        let majority = self.token_infos.get(&surface_id).and_then(|counts| {
            counts
                .iter()
                .max_by_key(|&(id, n)| (*n, std::cmp::Reverse(*id)))
                .map(|(id, _)| *id)
        });
        let Some(untagged) = untagged else {
            return majority;
        };
        let root = root_of(untagged);
        if root.is_empty() || filed(root) {
            return Some(untagged);
        }
        match majority {
            Some(id) if !root_of(id).is_empty() && filed(root_of(id)) => Some(id),
            _ => Some(untagged),
        }
    }

    fn cell_id(&mut self, cell: MorphCell) -> i64 {
        let next = self.cells.len() as i64 + 1;
        *self.cells.entry(cell).or_insert(next)
    }

    /// Id of the `word_info` row for this (surface, tagging), resolving it on
    /// first sight. `None` when the surface carries no readable analysis at
    /// all — the reader shows the bare word.
    fn info_id(&mut self, db: &Connection, key: InfoKey, surface_text: &str) -> Option<i64> {
        if let Some(id) = self.infos.get(&key) {
            return Some(*id);
        }
        let tagging = key
            .tagging
            .as_ref()
            .map(|(source_word, lemma, morph)| TokenTagging {
                source_word,
                lemma,
                morph,
            });
        let word = resolve(db, key.surface_id, surface_text, tagging)?;
        let cell_id = self.cell_id(MorphCell::of(&word));
        let gloss_id = self.glosses.intern(&word.gloss);
        let flags = if word.vav_con { FLAG_VAV_CON } else { 0 }
            | if word.is_name { FLAG_IS_NAME } else { 0 };
        let row: InfoRow = (key.surface_id, word.root.clone(), gloss_id, cell_id, flags);
        let id = match self.row_ids.get(&row) {
            Some(id) => *id,
            None => {
                let id = self.info_rows.len() as i64 + 1;
                self.info_rows.push(row.clone());
                self.row_ids.insert(row, id);
                id
            }
        };
        self.infos.insert(key, id);
        Some(id)
    }
}

/// The four generation databases, attached under the schema names
/// [`haqor_core::resolve`] and this module's copy queries expect.
///
/// The generator opens them itself rather than through `Bible`, which now
/// opens the curated `haqor.db` — the very file this stage produces.
pub fn open_generation_dbs(data_dir: &Path) -> Result<Connection> {
    const SCHEMAS: [(&str, &str); 4] = [
        ("bible.db", "bibledb"),
        ("sedra.db", "sedradb"),
        ("hebrew.db", "hebrewdb"),
        ("lexicon.db", "lexdb"),
    ];
    let db = Connection::open_in_memory().context("opening the generation connection")?;
    for (file, schema) in SCHEMAS {
        let path = data_dir.join(file);
        if !path.exists() {
            bail!(
                "{} is missing; run the earlier db gen- stages first",
                path.display()
            );
        }
        db.execute(
            &format!("ATTACH DATABASE ?1 AS {schema}"),
            [path.to_string_lossy()],
        )
        .with_context(|| format!("attaching {}", path.display()))?;
    }

    attach_lexicon_views(&db)?;
    Ok(db)
}

/// Give `haqor-core`'s shared lexicon helpers the table names they expect, over
/// a connection with the *generation* `lexdb` attached.
///
/// Those helpers (`curated_gloss`, `bdb_rows`, the learner-gloss lookups) name
/// the runtime's tables without a schema, so that one implementation serves both
/// the app — where the names are real tables in `haqor.db` — and the build,
/// where they are these views.
///
/// `lexicon_entry.norm` is the one runtime column with no shim: it is computed
/// in Rust at copy time, and no build-time caller needs it (the concordance
/// queries that join on it run only in the app).
///
/// **Every build-time connection that calls into those helpers needs this.** The
/// shim is load-bearing, and its absence is silent: the helpers swallow a
/// "no such table" into `None`, so a connection without the views resolves
/// nothing and reports success. That is not hypothetical — `gen-hebrew`'s
/// lexical bridge ran without it and wrote an empty `lexical_analyses`, which
/// cost 930 function words (`לֹא`, `מִי`, `אֲנִי` …) their word info, and showed
/// up only when someone rebuilt with `--force`. The differential tests cannot
/// see this class of fault, because both sides of the comparison go through the
/// same helpers.
pub(crate) fn attach_lexicon_views(db: &Connection) -> Result<()> {
    db.execute_batch(
        "CREATE TEMP VIEW IF NOT EXISTS lexicon_entry AS
           SELECT bdb_id AS key, root, word, cons, pos, gloss,
                  content_json AS body, type AS kind
           FROM lexdb.bdb;
         CREATE TEMP VIEW IF NOT EXISTS entry_root AS
           SELECT bdb_id AS key, root, ord, label FROM lexdb.entry_root;
         CREATE TEMP VIEW IF NOT EXISTS surface_override AS
           SELECT surface, root, gloss FROM lexdb.lexicon_overrides;
         CREATE TEMP VIEW IF NOT EXISTS word_gloss AS
           SELECT surface, gloss, note, is_name, reader_override
           FROM lexdb.word_glosses;",
    )
    .context("creating the generation-side lexicon views")?;
    Ok(())
}

/// Build `haqor.db` from the four generation databases in `data_dir`, plus the
/// thematic cross references, syntax trees, English translation, and people,
/// places and word senses read from `src_texts`, the places Haqor identifies
/// itself from `data_dir`'s `place_overrides.json`, its account of people from
/// `person_overrides.json`, its journeys from
/// `journeys.json`, its corrections to the events from
/// `event_overrides.json`, its prophecies from `prophecies.json`, its
/// apologetics from `apologetics.json` and its book outlines from
/// `outlines.json`.
///
/// The output is created empty, then attached to the connection the generation
/// databases already live on: the bulk tables copy schema-to-schema in SQL, and
/// only the resolved renderings — which need the reader's own logic — travel
/// through Rust.
pub fn generate_runtime(
    data_dir: &Path,
    src_texts: &Path,
    output: &Path,
    codec: BlobCodec,
) -> Result<usize> {
    if output.exists() {
        std::fs::remove_file(output)
            .with_context(|| format!("removing existing {}", output.display()))?;
    }
    Connection::open(output)
        .with_context(|| format!("creating {}", output.display()))?
        .execute_batch(SCHEMA)
        .with_context(|| format!("writing the schema of {}", output.display()))?;

    let connection = open_generation_dbs(data_dir)?;
    let db = &connection;
    db.execute("ATTACH DATABASE ?1 AS out", [output.to_string_lossy()])
        .with_context(|| format!("attaching {}", output.display()))?;

    let mut encoder = Encoder::new(db, codec)?;
    let mut builder = Builder::new();
    let mut reader_glosses = Pool::default();
    let words = {
        let tx = db.unchecked_transaction()?;
        let verses = copy_verses(db, &mut encoder)?;
        let ketivs = copy_ketiv(db)?;
        copy_surfaces(db)?;
        copy_roots(db)?;
        copy_verse_stats(db)?;
        copy_lexicon(db, &mut encoder)?;
        let dictionary = copy_dictionary(db, &mut encoder)?;
        info!("  {dictionary} Klein and Jastrow entries");
        let entries = build_surface_entries(db)?;
        info!("  {entries} (surface, lexicon entry) links from the OSHB lemmas");
        let proclitics = build_word_proclitics(db)?;
        info!("  {proclitics} (token, prefixed particle) links");
        copy_syriac(db)?;

        let words = build_words(db, &mut builder, &mut reader_glosses)?;
        resolve_surfaces(db, &mut builder)?;
        write_word_info(db, &builder)?;
        write_glosses(db, &builder.glosses, &reader_glosses)?;
        write_meta(db, codec, &encoder)?;
        tx.commit()?;
        info!("Copied {verses} verses and {ketivs} ketiv readings");
        words
    };
    db.execute_batch(INDEXES)?;
    db.execute_batch("DETACH DATABASE out")?;

    let quotations = crate::quotations::build_quotations(&Connection::open(output)?)?;
    info!("Found {quotations} cross references (OT/NT quotations and parallels)");
    crate::tsk::build_thematic_references(&Connection::open(output)?, src_texts)?;
    crate::syntax::build_syntax_trees(&Connection::open(output)?, src_texts)?;
    crate::names::build_names(
        &Connection::open(output)?,
        src_texts,
        &data_dir.join(crate::names::PLACE_OVERRIDES),
        &data_dir.join(crate::person_overrides::PERSON_OVERRIDES),
        &data_dir.join(crate::journeys::JOURNEYS),
        &data_dir.join(crate::events::EVENT_OVERRIDES),
        &data_dir.join(crate::sequences::EVENT_SEQUENCES),
    )?;
    // After the names, whose people and places the finds name.
    crate::artifacts::build_artifacts(
        &Connection::open(output)?,
        &data_dir.join(crate::artifacts::ARTIFACTS),
        src_texts,
    )?;
    crate::tagnt::build_greek(&Connection::open(output)?, src_texts)?;
    // After the TR, which the New Testament's English is aligned to.
    crate::translation::build_translation(&Connection::open(output)?, src_texts, data_dir)?;
    // After the Greek, quotations and TSK, which its links are found from.
    crate::prophecy::build_prophecies(
        &Connection::open(output)?,
        &data_dir.join(crate::prophecy::PROPHECIES),
        src_texts,
    )?;
    crate::apologetics::build_apologetics(
        &Connection::open(output)?,
        &data_dir.join(crate::apologetics::APOLOGETICS),
        src_texts,
    )?;
    crate::outlines::build_outlines(
        &Connection::open(output)?,
        &data_dir.join(crate::outlines::OUTLINES),
        src_texts,
    )?;
    // After the verses and the BDB entries it is checked against.
    crate::haqor_lexicon::build_haqor_lexicon(
        &Connection::open(output)?,
        &data_dir.join(crate::haqor_lexicon::LEXICON_DIR),
        src_texts,
    )?;
    // After the verses and names its notes are checked against.
    crate::commentary::build_commentary(
        &Connection::open(output)?,
        &data_dir.join(crate::commentary::COMMENTARY_DIR),
    )?;

    // VACUUM cannot run on an attached database, so the reclaim happens on the
    // finished file. It matters: the bulk load leaves the free pages that make
    // up the difference between the working size and the shipped size.
    Connection::open(output)?.execute_batch("VACUUM")?;
    info!(
        "Wrote {words} words, {} renderings and {} morphology cells to {}",
        builder.info_rows.len(),
        builder.cells.len(),
        output.display()
    );
    Ok(words)
}

/// Columns the reviewed analysis of a word adds to `word_info` and `nt_word`.
const REVIEW_COLUMNS: [(&str, &str, &str); 14] = [
    ("word_info", "entry_id", "TEXT"),
    ("word_info", "lexeme", "INTEGER"),
    ("word_info", "sense_id", "TEXT"),
    ("word_info", "base_id", "INTEGER"),
    ("nt_word", "root", "TEXT"),
    ("nt_word", "gloss", "TEXT"),
    ("nt_word", "entry_id", "TEXT"),
    ("nt_word", "lexeme", "INTEGER"),
    ("nt_word", "sense_id", "TEXT"),
    ("nt_word", "cell_id", "INTEGER"),
    ("greek_word", "reviewed", "INTEGER"),
    ("greek_word", "base_lemma_id", "INTEGER"),
    ("greek_word", "base_english_id", "INTEGER"),
    ("greek_word", "base_grammar_id", "INTEGER"),
];

/// Interns texts into a `(id INTEGER PRIMARY KEY, text TEXT)` table.
struct TextIds<'a> {
    db: &'a Connection,
    table: &'static str,
    column: &'static str,
    ids: HashMap<String, i64>,
}

impl<'a> TextIds<'a> {
    fn new(
        db: &'a Connection,
        table: &'static str,
        column: &'static str,
        id: &str,
    ) -> Result<Self> {
        let ids = db
            .prepare(&format!("SELECT {column}, {id} FROM {table}"))?
            .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?
            .collect::<rusqlite::Result<_>>()?;
        Ok(Self {
            db,
            table,
            column,
            ids,
        })
    }
    fn id(&mut self, text: &str) -> Result<i64> {
        if let Some(id) = self.ids.get(text) {
            return Ok(*id);
        }
        self.db.execute(
            &format!("INSERT INTO {} ({}) VALUES (?1)", self.table, self.column),
            [text],
        )?;
        let id = self.db.last_insert_rowid();
        self.ids.insert(text.to_owned(), id);
        Ok(id)
    }
}

/// Interns morphology cells into `morph_cell`.
struct CellIds<'a> {
    db: &'a Connection,
    ids: HashMap<MorphCell, i64>,
}

impl<'a> CellIds<'a> {
    fn new(db: &'a Connection) -> Result<Self> {
        let ids = db
            .prepare(
                "SELECT part_of_speech, form, tense, person, gender, number, state, prefix, obj_suffix, cell_id
                 FROM morph_cell",
            )?
            .query_map([], |r| {
                Ok((
                    MorphCell {
                        part_of_speech: r.get(0)?,
                        form: r.get(1)?,
                        tense: r.get(2)?,
                        person: r.get(3)?,
                        gender: r.get(4)?,
                        number: r.get(5)?,
                        state: r.get(6)?,
                        prefix: r.get(7)?,
                        obj_suffix: r.get(8)?,
                    },
                    r.get(9)?,
                ))
            })?
            .collect::<rusqlite::Result<_>>()?;
        Ok(Self { db, ids })
    }
    fn id(&mut self, cell: &MorphCell) -> Result<i64> {
        if let Some(id) = self.ids.get(cell) {
            return Ok(*id);
        }
        self.db.execute(
            "INSERT INTO morph_cell(part_of_speech, form, tense, person, gender, number, state, prefix, obj_suffix)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
            params![
                cell.part_of_speech,
                cell.form,
                cell.tense,
                cell.person,
                cell.gender,
                cell.number,
                cell.state,
                cell.prefix,
                cell.obj_suffix
            ],
        )?;
        let id = self.db.last_insert_rowid();
        self.ids.insert(cell.clone(), id);
        Ok(id)
    }
}

/// Merge the reviewed analyses of `src_texts/Haqor-Review` into the word
/// tables, so the runtime holds one answer per word:
///
/// - an OT word's `info_id` names a reviewed `word_info` row: the reviewed
///   root, gloss in context, morphology cell, Haqor article and lexeme over the generated
///   analysis it refines (`base_id`), with [`FLAG_REVIEWED`] set;
/// - a Peshitta word's `nt_word` row takes the reviewed root, gloss,
///   morphology cell, article and lexeme;
/// - a Greek word's `english_id`, `lemma_id` and `grammar_id` name the
///   reviewed gloss, dictionary form and Robinson code, with `reviewed` set and the generated ids kept in
///   `base_*`.
///
/// Reapplying first restores every word to its generated analysis, so the
/// refresh is repeatable, and haqor-review reads the generated analysis
/// through the base references. Returns the completed verse
/// translations, which the caller applies.
pub(crate) fn apply_reviews(
    db: &rusqlite::Transaction,
    src_texts: &Path,
) -> Result<Vec<(String, i64, String)>> {
    // Databases from before the merge kept reviews in an overlay table.
    db.execute_batch("DROP TABLE IF EXISTS review_occurrence")?;
    for (table, column, kind) in REVIEW_COLUMNS {
        let present: bool = db.query_row(
            "SELECT EXISTS(SELECT 1 FROM pragma_table_info(?1) WHERE name = ?2)",
            [table, column],
            |r| r.get(0),
        )?;
        let exists: bool = db.query_row(
            "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name=?1)",
            [table],
            |r| r.get(0),
        )?;
        if exists && !present {
            db.execute(
                &format!("ALTER TABLE {table} ADD COLUMN {column} {kind}"),
                [],
            )?;
        }
    }
    let has = |table: &str| -> Result<bool> {
        Ok(db.query_row(
            "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type='table' AND name=?1)",
            [table],
            |r| r.get(0),
        )?)
    };
    let (ot, peshitta, greek) = (
        has("word_info")? && has("word")?,
        has("nt_word")?,
        has("greek_word")? && has("greek_lemma")? && has("greek_english")?,
    );
    if ot {
        db.execute_batch(
            "UPDATE word SET info_id = (SELECT base_id FROM word_info r WHERE r.info_id = word.info_id)
               WHERE info_id IN (SELECT info_id FROM word_info WHERE base_id IS NOT NULL);
             DELETE FROM word_info WHERE base_id IS NOT NULL;",
        )?;
    }
    if peshitta {
        db.execute_batch(
            "UPDATE nt_word SET root = NULL, gloss = NULL, entry_id = NULL, lexeme = NULL, sense_id = NULL, cell_id = NULL
               WHERE root IS NOT NULL OR gloss IS NOT NULL OR entry_id IS NOT NULL OR cell_id IS NOT NULL",
        )?;
    }
    if greek {
        db.execute_batch(
            "UPDATE greek_word SET lemma_id = base_lemma_id, english_id = base_english_id,
                 grammar_id = base_grammar_id, reviewed = NULL, base_lemma_id = NULL,
                 base_english_id = NULL, base_grammar_id = NULL
               WHERE reviewed IS NOT NULL",
        )?;
    }
    let root = src_texts.join("Haqor-Review");
    if !root.try_exists()? {
        return Ok(Vec::new());
    }
    let mut files = Vec::new();
    fn visit(dir: &Path, files: &mut Vec<std::path::PathBuf>) -> Result<()> {
        for entry in std::fs::read_dir(dir)? {
            let path = entry?.path();
            if path.is_dir() {
                visit(&path, files)?;
            } else if path.extension().and_then(|s| s.to_str()) == Some("json") {
                files.push(path);
            }
        }
        Ok(())
    }
    visit(&root, &mut files)?;
    files.sort();
    let mut glosses = if ot {
        Some(TextIds::new(db, "gloss", "text", "gloss_id")?)
    } else {
        None
    };
    let mut english = if greek {
        Some(TextIds::new(db, "greek_english", "text", "english_id")?)
    } else {
        None
    };
    let mut grammar = if greek {
        Some(TextIds::new(db, "greek_grammar", "code", "grammar_id")?)
    } else {
        None
    };
    let mut cells = if (ot || peshitta) && has("morph_cell")? {
        Some(CellIds::new(db)?)
    } else {
        None
    };
    let mut translations = Vec::new();
    let mut count = 0;
    for path in files {
        let packet: Value = serde_json::from_str(&std::fs::read_to_string(&path)?)
            .with_context(|| format!("parsing review packet {}", path.display()))?;
        // Word analyses are useful immediately. The verse translation is
        // intentionally handled separately and requires a completed review.
        let review = packet.get("review").cloned().unwrap_or(Value::Null);
        let source = packet["source"].as_str().context("review packet source")?;
        let reference = pack_ref(
            packet["book"].as_i64().context("review packet book")?,
            packet["chapter"]
                .as_i64()
                .context("review packet chapter")?,
            packet["verse"].as_i64().context("review packet verse")?,
        );
        let (book, chapter, verse) = (reference >> 16, (reference >> 8) & 255, reference & 255);
        let expected_path = root
            .join(source)
            .join(book.to_string())
            .join(chapter.to_string())
            .join(format!("{verse}.json"));
        ensure!(
            path == expected_path
                && chapter > 0
                && verse > 0
                && match source {
                    "ot" => (1..40).contains(&book),
                    "peshitta" | "greek" => (40..=66).contains(&book),
                    _ => false,
                },
            "invalid review passage in {}",
            path.display()
        );
        if !review.is_null() {
            let english = review["translation"]
                .as_str()
                .context("missing reviewed translation")?;
            haqor_core::translation::parse(english, chapter as u8, verse as u8)
                .with_context(|| format!("invalid reviewed translation in {}", path.display()))?;
            translations.push((source.to_owned(), reference, english.to_owned()));
        }
        let verse_glosses: HashMap<i64, &str> = review["glosses"]
            .as_array()
            .into_iter()
            .flatten()
            .filter_map(|g| Some((g["position"].as_i64()?, g["gloss"].as_str()?)))
            .collect();
        for word in packet["words"].as_array().context("review packet words")? {
            let position = word["position"].as_i64().context("review word position")?;
            let surface = word["surface"].as_str().context("review word surface")?;
            let actual: Option<String> = match source {
                "ot" => db
                    .query_row("SELECT s.text FROM word w JOIN surface s USING(surface_id) WHERE w.ref=?1 AND w.position=?2", params![reference, position], |r| r.get(0))
                    .optional()?,
                "peshitta" => db
                    .query_row("SELECT coalesce(nullif(w.vocalised,''),w.word) FROM nt_word n JOIN syriac_word w USING(word_id) WHERE n.ref=?1 AND n.ord=?2", params![reference, position], |r| r.get(0))
                    .optional()?,
                "greek" => db
                    .query_row("SELECT word FROM greek_word WHERE ref=?1 AND position=?2", params![reference, position], |r| r.get(0))
                    .optional()?,
                other => bail!("unsupported review source {other:?}"),
            };
            ensure!(
                actual.as_deref() == Some(surface),
                "review packet surface differs from runtime at {source} {reference:#x} position {position}"
            );
            let analysis = &word["analysis"];
            let text = |key: &str| analysis[key].as_str().filter(|s| !s.is_empty());
            // The gloss in context, where the verse review gave one.
            let gloss = verse_glosses
                .get(&position)
                .copied()
                .filter(|s| !s.is_empty())
                .or(text("gloss"));
            let entry_id = analysis["entry"]["existing"]
                .as_str()
                .or_else(|| analysis["entry"]["draft"]["article_id"].as_str());
            let lexeme = analysis["entry"]["word"].as_i64();
            let sense_id = analysis["entry"]["sense"]
                .as_str()
                .filter(|s| !s.is_empty());
            // The reviewed OSHB reading over the word's segments (Hebrew, Aramaic
            // and Syriac), or the Greek Robinson code.
            let reading = match (text("morph"), analysis["segments"].as_str()) {
                (Some(code), Some(parts)) if source != "greek" => {
                    Some(haqor_core::bible::decode_oshb_morph(code, parts))
                }
                _ => None,
            };
            match source {
                "ot" if ot => {
                    let base: Option<(i64, i64, String, Option<i64>, i64, i64)> = db
                        .query_row(
                            "SELECT i.info_id, w.surface_id, i.root, i.gloss_id, i.cell_id, i.flags
                             FROM word w JOIN word_info i ON i.info_id = w.info_id
                             WHERE w.ref = ?1 AND w.position = ?2",
                            params![reference, position],
                            |r| {
                                Ok((
                                    r.get(0)?,
                                    r.get(1)?,
                                    r.get(2)?,
                                    r.get(3)?,
                                    r.get(4)?,
                                    r.get(5)?,
                                ))
                            },
                        )
                        .optional()?;
                    // Every corpus word has a rendering; one without has
                    // nothing for the review to refine.
                    let Some((base_id, surface_id, base_root, base_gloss, cell_id, flags)) = base
                    else {
                        continue;
                    };
                    let gloss_id = match gloss {
                        Some(g) => Some(glosses.as_mut().unwrap().id(g)?),
                        None => base_gloss,
                    };
                    let (cell_id, flags) = match (&reading, cells.as_mut()) {
                        (Some(word), Some(cells)) => (
                            cells.id(&MorphCell::of(word))?,
                            if word.vav_con { FLAG_VAV_CON } else { 0 }
                                | if word.is_name { FLAG_IS_NAME } else { 0 },
                        ),
                        _ => (cell_id, flags),
                    };
                    db.execute(
                        "INSERT INTO word_info(surface_id, root, gloss_id, cell_id, flags, entry_id, lexeme, sense_id, base_id)
                         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
                        params![
                            surface_id,
                            text("root").map(str::to_owned).unwrap_or(base_root),
                            gloss_id,
                            cell_id,
                            flags | FLAG_REVIEWED,
                            entry_id,
                            lexeme,
                            sense_id,
                            base_id
                        ],
                    )?;
                    db.execute(
                        "UPDATE word SET info_id = ?3 WHERE ref = ?1 AND position = ?2",
                        params![reference, position, db.last_insert_rowid()],
                    )?;
                }
                "peshitta" if peshitta => {
                    let cell_id = match (&reading, cells.as_mut()) {
                        (Some(word), Some(cells)) => Some(cells.id(&MorphCell::of(word))?),
                        _ => None,
                    };
                    db.execute(
                        "UPDATE nt_word SET root = ?3, gloss = ?4, entry_id = ?5, lexeme = ?6, cell_id = ?7, sense_id = ?8
                         WHERE ref = ?1 AND ord = ?2",
                        params![reference, position, text("root"), gloss, entry_id, lexeme, cell_id, sense_id],
                    )?;
                }
                "greek" if greek => {
                    db.execute(
                        "UPDATE greek_word SET reviewed = 1, base_lemma_id = lemma_id,
                             base_english_id = english_id, base_grammar_id = grammar_id
                         WHERE ref = ?1 AND position = ?2",
                        params![reference, position],
                    )?;
                    if let Some(g) = gloss {
                        let id = english.as_mut().unwrap().id(g)?;
                        db.execute(
                            "UPDATE greek_word SET english_id = ?3 WHERE ref = ?1 AND position = ?2",
                            params![reference, position, id],
                        )?;
                    }
                    if let Some(code) = text("morph") {
                        let id = grammar.as_mut().unwrap().id(code)?;
                        db.execute(
                            "UPDATE greek_word SET grammar_id = ?3 WHERE ref = ?1 AND position = ?2",
                            params![reference, position, id],
                        )?;
                    }
                    if let (Some(lemma), Some(lexical)) = (text("lemma"), text("gloss")) {
                        let id: i64 = match db
                            .query_row(
                                "SELECT lemma_id FROM greek_lemma WHERE lemma = ?1 AND gloss = ?2",
                                [lemma, lexical],
                                |r| r.get(0),
                            )
                            .optional()?
                        {
                            Some(id) => id,
                            None => {
                                db.execute(
                                    "INSERT INTO greek_lemma(lemma, gloss) VALUES (?1, ?2)",
                                    [lemma, lexical],
                                )?;
                                db.last_insert_rowid()
                            }
                        };
                        db.execute(
                            "UPDATE greek_word SET lemma_id = ?3 WHERE ref = ?1 AND position = ?2",
                            params![reference, position, id],
                        )?;
                    }
                }
                _ => continue,
            }
            count += 1;
        }
    }
    info!("Merged {count} reviewed word analyses into the word tables");
    Ok(translations)
}

const SCHEMA: &str = "
CREATE TABLE meta(key TEXT PRIMARY KEY, value TEXT NOT NULL);

CREATE TABLE verse(ref INTEGER PRIMARY KEY, words BLOB NOT NULL);

-- What the consonantal text writes where `verse` shows the qere the Masoretes
-- read instead. `position` is the token in the verse the reading begins at and
-- `span` how many tokens it covers; `span` is 0 for the eight readings that are
-- written but never read, where `position` is where the word would have stood.
CREATE TABLE ketiv(
    ref      INTEGER NOT NULL,
    position INTEGER NOT NULL,
    span     INTEGER NOT NULL,
    text     TEXT    NOT NULL,
    PRIMARY KEY(ref, position)
) WITHOUT ROWID;

-- Present only when meta.blob_codec names a codec that needs it.
CREATE TABLE blob_dict(dict_id INTEGER PRIMARY KEY, data BLOB NOT NULL);

-- `cons` is the bare consonants, finals folded: the pointing-blind key a name
-- reaches its lexicon entry by. The two spellings of a name rarely agree on
-- pointing — the corpus writes Jedidiah with a mappiq (יְדִידְיָהּ) where BDB's
-- headword has a plain he — so a name's entry, and with it the roots the name is
-- built from, is only reachable this way.
CREATE TABLE surface(
    surface_id    INTEGER PRIMARY KEY,
    text          TEXT    NOT NULL,
    cons          TEXT    NOT NULL,
    occurrences   INTEGER NOT NULL,
    n_candidates  INTEGER NOT NULL,
    lexical_class TEXT,
    language      TEXT,
    info_id       INTEGER
);

CREATE TABLE word(
    ref        INTEGER NOT NULL,
    position   INTEGER NOT NULL,
    surface_id INTEGER NOT NULL,
    info_id    INTEGER,
    gloss_id   INTEGER,
    PRIMARY KEY(ref, position)
) WITHOUT ROWID;

-- `word` with its reference unpacked. The tutor scores whole-corpus
-- aggregates by book/chapter/verse; `ref` passes through so a query that
-- filters on a reference still uses the primary key.
CREATE VIEW verse_word AS
  SELECT ref >> 16 AS book, (ref >> 8) & 255 AS chapter, ref & 255 AS verse,
         position, surface_id, info_id, gloss_id, ref
  FROM word;

CREATE TABLE word_info(
    info_id    INTEGER PRIMARY KEY,
    surface_id INTEGER NOT NULL,
    root       TEXT    NOT NULL,
    gloss_id   INTEGER,
    cell_id    INTEGER NOT NULL,
    flags      INTEGER NOT NULL,
    -- A reviewed analysis (flags & 4) of one word: its Haqor lexicon article,
    -- the lexeme (its index in the article's `words`), the sense it bears (a
    -- sense `id` of that lexeme), and the generated analysis it refines.
    entry_id   TEXT,
    lexeme     INTEGER,
    sense_id   TEXT,
    base_id    INTEGER
);

CREATE TABLE morph_cell(
    cell_id        INTEGER PRIMARY KEY,
    part_of_speech TEXT NOT NULL,
    form           TEXT NOT NULL,
    tense          TEXT NOT NULL,
    person         TEXT NOT NULL,
    gender         TEXT NOT NULL,
    number         TEXT NOT NULL,
    state          TEXT NOT NULL,
    prefix         TEXT NOT NULL,
    obj_suffix     TEXT NOT NULL
);

CREATE TABLE gloss(gloss_id INTEGER PRIMARY KEY, text TEXT NOT NULL);
CREATE TABLE reader_gloss(gloss_id INTEGER PRIMARY KEY, text TEXT NOT NULL);

CREATE TABLE root(
    root_id       INTEGER PRIMARY KEY,
    root          TEXT    NOT NULL,
    gizra         TEXT    NOT NULL,
    n_forms       INTEGER NOT NULL,
    n_occurrences INTEGER NOT NULL
);

-- Keyed by lexeme text, not by root_id: a noun stem is a legitimate
-- concordance key and most stems are not generated verb roots.
--
-- `sources` records which side of the union the pair came from (1 = a verb
-- analysis carrying the root, 2 = a noun analysis whose stem it is). Root
-- concordance treats them differently — the noun side reaches its root through
-- the lexicon rather than carrying it — so collapsing them would change which
-- verses a root lists.
CREATE TABLE root_surface(
    lexeme     TEXT    NOT NULL,
    surface_id INTEGER NOT NULL,
    sources    INTEGER NOT NULL,
    PRIMARY KEY(lexeme, surface_id)
) WITHOUT ROWID;

CREATE TABLE verse_stat(
    ref            INTEGER PRIMARY KEY,
    word_count     INTEGER NOT NULL,
    distinct_count INTEGER NOT NULL,
    min_occ        INTEGER NOT NULL,
    sum_occ        INTEGER NOT NULL,
    mask           INTEGER NOT NULL
);

-- `norm` is the headword put through the same normalisation as a corpus
-- surface (cantillation dropped, combining marks ordered), which is the form
-- the generated analyses name a noun stem by. BDB points its citation forms
-- with accents (אֱלִיעֶ֫זֶר), so a raw `word = stem` join silently loses one
-- noun stem in eight — every one of those lexemes then missing from its root's
-- concordance.
CREATE TABLE lexicon_entry(
    entry_id INTEGER PRIMARY KEY,
    key      TEXT NOT NULL,
    root     TEXT NOT NULL,
    word     TEXT,
    norm     TEXT,
    cons     TEXT,
    pos      TEXT,
    gloss    TEXT,
    body     BLOB,
    kind     TEXT
);

-- Every root an entry belongs to, `ord 0` being the BDB section it is printed
-- in. A compound name has more than one: אֱלִיעֶ֫זֶר (God is help) is both אלה
-- and עזר, and BDB can only print it under one of them. The word-info sheet
-- offers the alternatives, and a root's lexeme tree and concordance both read
-- membership from here rather than from `lexicon_entry.root`, so a name stands
-- in the lists of every root it is made of.
CREATE TABLE entry_root(
    key   TEXT    NOT NULL,
    root  TEXT    NOT NULL,
    ord   INTEGER NOT NULL,
    label TEXT,
    PRIMARY KEY(key, root)
) WITHOUT ROWID;

-- Which lexicon entries a surface's own tagging names, via the OSHB Strong's
-- lemma and the lexical index. This is the editors' answer to which article a
-- word belongs to, where matching on spelling can only guess: it holds for a
-- proclitic form as much as a bare one, and needs the two lexicons to agree on
-- nothing.
CREATE TABLE surface_entry(
    surface_id INTEGER NOT NULL,
    key        TEXT    NOT NULL,
    PRIMARY KEY(surface_id, key)
) WITHOUT ROWID;

-- The particles prefixed to each token (וְ, הַ, בְּ, לְ …), by lexicon entry.
-- Per token, because one spelling can carry a prefix in one place and not in
-- another; apart from surface_entry because a prefix is not what the word is.
CREATE TABLE word_proclitic(
    key      TEXT    NOT NULL,
    ref      INTEGER NOT NULL,
    position INTEGER NOT NULL,
    PRIMARY KEY(key, ref, position)
) WITHOUT ROWID;

-- Klein and Jastrow (`source`), keyed by their Sefaria entry id. `body` is the
-- same span JSON as `lexicon_entry.body`, with `etymology`, `derivatives`,
-- `plural` and `alternatives` beside the senses, and a `dref` span naming
-- another entry of the same source where BDB spans carry `xref`.
CREATE TABLE dictionary_entry(
    entry_id INTEGER PRIMARY KEY,
    source   TEXT NOT NULL,
    key      TEXT NOT NULL,
    word     TEXT NOT NULL,
    cons     TEXT NOT NULL,
    lang     TEXT,
    pos      TEXT,
    gloss    TEXT,
    body     BLOB NOT NULL
);

-- Every consonant skeleton a dictionary entry is spelled with, headword and
-- alternatives. `lexicon_entry.cons` and `syriac_lexeme.lexeme` are skeletons
-- in the same form, so a BDB entry or a Peshitta lexeme finds its Klein and
-- Jastrow articles with one indexed lookup.
CREATE TABLE dictionary_form(
    cons     TEXT    NOT NULL,
    entry_id INTEGER NOT NULL,
    PRIMARY KEY(cons, entry_id)
) WITHOUT ROWID;

CREATE TABLE word_gloss(
    surface         TEXT PRIMARY KEY,
    gloss           TEXT NOT NULL,
    note            TEXT,
    is_name         INTEGER NOT NULL,
    reader_override INTEGER NOT NULL
);

CREATE TABLE surface_override(
    surface TEXT PRIMARY KEY,
    root    TEXT NOT NULL,
    gloss   TEXT NOT NULL
);

CREATE TABLE syriac_root(root_id INTEGER PRIMARY KEY, root TEXT);
CREATE TABLE syriac_lexeme(
    lexeme_id INTEGER PRIMARY KEY,
    root_id   INTEGER,
    lexeme    TEXT,
    -- SEDRA's grammatical category (`keyAttrCategory`: verb, noun, particle, …).
    category  INTEGER
);
-- The morphology keys are what the NT word-info sheet reads; SEDRA's other
-- ~15 columns per word are generation-only.
CREATE TABLE syriac_word(
    word_id        INTEGER PRIMARY KEY,
    lexeme_id      INTEGER,
    word           TEXT,
    vocalised      TEXT,
    gender         INTEGER,
    person         INTEGER,
    number         INTEGER,
    state          INTEGER,
    tense          INTEGER,
    form           INTEGER,
    suffix_person  INTEGER,
    suffix_gender  INTEGER,
    suffix_number  INTEGER
);
CREATE TABLE syriac_gloss(
    gloss_id  INTEGER PRIMARY KEY,
    lexeme_id INTEGER,
    before    TEXT,
    meaning   TEXT,
    after     TEXT
);
CREATE TABLE nt_word(
    ref     INTEGER NOT NULL,
    ord     INTEGER NOT NULL,
    word_id INTEGER NOT NULL,
    -- The corpus review's root, gloss in context, Haqor lexicon article and
    -- lexeme, where the word has been reviewed.
    root     TEXT,
    gloss    TEXT,
    entry_id TEXT,
    lexeme   INTEGER,
    sense_id TEXT,
    -- The reviewed morphology (morph_cell).
    cell_id  INTEGER,
    PRIMARY KEY(ref, ord)
) WITHOUT ROWID;
";

/// Indexes are created after the bulk load: building them once over sorted data
/// is faster than maintaining them per insert.
const INDEXES: &str = "
CREATE UNIQUE INDEX out.idx_surface_text ON surface(text);
CREATE INDEX out.idx_word_surface ON word(surface_id);
CREATE INDEX out.idx_word_info_surface ON word_info(surface_id);
CREATE INDEX out.idx_root_surface_surface ON root_surface(surface_id);
CREATE UNIQUE INDEX out.idx_lexicon_entry_key ON lexicon_entry(key);
CREATE INDEX out.idx_lexicon_entry_root ON lexicon_entry(root);
CREATE INDEX out.idx_lexicon_entry_norm ON lexicon_entry(norm);
CREATE INDEX out.idx_lexicon_entry_cons ON lexicon_entry(cons);
CREATE INDEX out.idx_entry_root_root ON entry_root(root);
CREATE INDEX out.idx_surface_entry_key ON surface_entry(key);CREATE INDEX out.idx_surface_cons ON surface(cons);
CREATE UNIQUE INDEX out.idx_dictionary_entry_key ON dictionary_entry(source, key);
CREATE INDEX out.idx_syriac_lexeme_root ON syriac_lexeme(root_id);
CREATE INDEX out.idx_syriac_word_lexeme ON syriac_word(lexeme_id);
CREATE INDEX out.idx_syriac_word_vocalised ON syriac_word(vocalised);
CREATE INDEX out.idx_syriac_gloss_lexeme ON syriac_gloss(lexeme_id);
CREATE INDEX out.idx_nt_word_word ON nt_word(word_id);
";

/// Compression level. Past ~12 zstd spends a lot of time for very little on
/// inputs this small, and every blob here is one verse or one lexicon entry.
const ZSTD_LEVEL: i32 = 12;

/// Trained-dictionary size. The blobs are a few hundred bytes each, far too
/// short for zstd to learn anything within one of them, so without a shared
/// dictionary compression barely pays; with one, every verse starts knowing
/// what Hebrew text looks like.
const ZSTD_DICT_BYTES: usize = 112_640;

/// Writes `verse.words` and `lexicon_entry.body` in whichever form `meta`
/// advertises.
enum Encoder {
    Plain,
    Zstd {
        dictionary: Vec<u8>,
        compressor: zstd::bulk::Compressor<'static>,
    },
}

impl Encoder {
    /// Build the encoder, training the dictionary from the corpus it is about
    /// to compress when one is called for.
    fn new(db: &Connection, codec: BlobCodec) -> Result<Self> {
        if codec == BlobCodec::None {
            return Ok(Encoder::Plain);
        }
        let mut samples: Vec<Vec<u8>> = Vec::new();
        // Every 4th verse and every 4th entry body: enough to characterise each
        // kind of blob without making training the slowest part of the build.
        let mut stmt = db.prepare(
            "SELECT words FROM bibledb.bible WHERE rowid % 4 = 0
             UNION ALL
             SELECT content_json FROM lexdb.bdb WHERE rowid % 4 = 0 AND content_json IS NOT NULL
             UNION ALL
             SELECT content_json FROM lexdb.dictionary WHERE rowid % 4 = 0",
        )?;
        let mut rows = stmt.query([])?;
        while let Some(row) = rows.next()? {
            samples.push(row.get::<_, String>(0)?.into_bytes());
        }
        let dictionary = zstd::dict::from_samples(&samples, ZSTD_DICT_BYTES)
            .context("training the zstd dictionary")?;
        let compressor = zstd::bulk::Compressor::with_dictionary(ZSTD_LEVEL, &dictionary)
            .context("preparing the zstd compressor")?;
        info!("Trained a {} byte blob dictionary", dictionary.len());
        Ok(Encoder::Zstd {
            dictionary,
            compressor,
        })
    }

    fn encode(&mut self, value: &str) -> Result<Vec<u8>> {
        match self {
            Encoder::Plain => Ok(value.as_bytes().to_vec()),
            Encoder::Zstd { compressor, .. } => compressor
                .compress(value.as_bytes())
                .context("compressing a blob"),
        }
    }

    /// The dictionary a reader needs to decompress what was written.
    fn dictionary(&self) -> Option<&[u8]> {
        match self {
            Encoder::Plain => None,
            Encoder::Zstd { dictionary, .. } => Some(dictionary),
        }
    }
}

fn copy_verses(db: &Connection, encoder: &mut Encoder) -> Result<usize> {
    let mut stmt = db.prepare("SELECT book, chapter, verse, words FROM bibledb.bible")?;
    let mut insert = db.prepare("INSERT INTO out.verse(ref, words) VALUES (?1, ?2)")?;
    let mut rows = stmt.query([])?;
    let mut count = 0;
    while let Some(row) = rows.next()? {
        let reference = pack_ref(row.get(0)?, row.get(1)?, row.get(2)?);
        let words: String = row.get(3)?;
        insert.execute(params![reference, encoder.encode(&words)?])?;
        count += 1;
    }
    Ok(count)
}

/// Carry the ketiv readings across, packing their references.
///
/// Small enough (about 1,250 rows) to copy in one statement; the text is left
/// uncompressed because it is queried per verse alongside the reader's other
/// per-word data rather than fetched whole like a verse or a lexicon article.
fn copy_ketiv(db: &Connection) -> Result<usize> {
    let copied = db.execute(
        "INSERT INTO out.ketiv(ref, position, span, text)
         SELECT (book << 16) | (chapter << 8) | verse, position, span, text
         FROM bibledb.ketiv",
        [],
    )?;
    Ok(copied)
}

fn copy_surfaces(db: &Connection) -> Result<()> {
    let mut stmt = db.prepare(
        "SELECT surface_id, text, occurrences, n_candidates, lexical_class, language
         FROM hebrewdb.surface",
    )?;
    let mut insert = db.prepare(
        "INSERT INTO out.surface(surface_id, text, cons, occurrences, n_candidates,
                                 lexical_class, language)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
    )?;
    let mut rows = stmt.query([])?;
    while let Some(row) = rows.next()? {
        let text: String = row.get(1)?;
        insert.execute(params![
            row.get::<_, i64>(0)?,
            &text,
            haqor_core::data_support::fold_consonants(&text),
            row.get::<_, i64>(2)?,
            row.get::<_, i64>(3)?,
            row.get::<_, Option<String>>(4)?,
            row.get::<_, Option<String>>(5)?,
        ])?;
    }
    Ok(())
}

/// `root` keeps the generated roots; `root_surface` keeps the surface breadth
/// that root concordance needs, which legitimately spans every candidate
/// analysis rather than only the resolved one.
fn copy_roots(db: &Connection) -> Result<()> {
    db.execute_batch(
        "INSERT INTO out.root(root, gizra, n_forms, n_occurrences)
           SELECT root, gizra, n_forms, n_occurrences FROM hebrewdb.roots;
         CREATE UNIQUE INDEX out.idx_root ON root(root);
         INSERT INTO out.root_surface(lexeme, surface_id, sources)
           SELECT lexeme, surface_id, sum(source) FROM (
             SELECT DISTINCT root AS lexeme, surface_id, 1 AS source FROM hebrewdb.analyses
             UNION ALL
             SELECT DISTINCT stem, surface_id, 2 FROM hebrewdb.noun_analyses)
           GROUP BY lexeme, surface_id",
    )?;
    Ok(())
}

/// The 28 one-bit concept columns become a bitmask; a view restores the column
/// names the tutor's generated `WHERE` clauses use.
const STAT_FLAGS: [&str; 28] = [
    "object_marker",
    "relative",
    "article",
    "conj_ve",
    "preposition",
    "prep_suffix",
    "prep_be",
    "prep_le",
    "prep_ke",
    "prep_min",
    "perfect",
    "imperfect",
    "wayyiqtol",
    "weqatal",
    "imperative",
    "infinitive",
    "participle",
    "jussive_cohortative",
    "binyan_niphal",
    "binyan_piel",
    "binyan_pual",
    "binyan_hiphil",
    "binyan_hophal",
    "binyan_hithpael",
    "noun_plural",
    "construct",
    "suffix_possessive",
    "object_suffix",
];

fn copy_verse_stats(db: &Connection) -> Result<()> {
    let mask = STAT_FLAGS
        .iter()
        .enumerate()
        .map(|(bit, name)| format!("({name} << {bit})"))
        .collect::<Vec<_>>()
        .join(" | ");
    let sql = format!(
        "SELECT book, chapter, verse, word_count, distinct_count, min_occ, sum_occ, {mask}
         FROM hebrewdb.verse_stats"
    );
    let mut stmt = db.prepare(&sql)?;
    let mut insert = db.prepare(
        "INSERT INTO out.verse_stat(ref, word_count, distinct_count, min_occ, sum_occ, mask)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
    )?;
    let mut rows = stmt.query([])?;
    while let Some(row) = rows.next()? {
        insert.execute(params![
            pack_ref(row.get(0)?, row.get(1)?, row.get(2)?),
            row.get::<_, i64>(3)?,
            row.get::<_, i64>(4)?,
            row.get::<_, i64>(5)?,
            row.get::<_, i64>(6)?,
            row.get::<_, i64>(7)?,
        ])?;
    }

    let columns = STAT_FLAGS
        .iter()
        .enumerate()
        .map(|(bit, name)| format!("((mask >> {bit}) & 1) AS {name}"))
        .collect::<Vec<_>>()
        .join(", ");
    db.execute_batch(&format!(
        "CREATE VIEW out.verse_stats AS SELECT ref, word_count, distinct_count, min_occ, sum_occ,
         {columns} FROM verse_stat"
    ))?;
    Ok(())
}

/// The lexicon and its curated overlay. `english` (Strong's) and
/// `lexical_index` stay behind: they bridge a token's Strong's lemma to an
/// entry, which is resolved here rather than at read time.
fn copy_lexicon(db: &Connection, encoder: &mut Encoder) -> Result<()> {
    let mut stmt = db.prepare(
        "SELECT bdb_id, root, word, cons, pos, gloss, content_json, type FROM lexdb.bdb",
    )?;
    let mut insert = db.prepare(
        "INSERT INTO out.lexicon_entry(key, root, word, norm, cons, pos, gloss, body, kind)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)",
    )?;
    let mut rows = stmt.query([])?;
    while let Some(row) = rows.next()? {
        let body: Option<String> = row.get(6)?;
        let body = body.map(|b| encoder.encode(&b)).transpose()?;
        let word: Option<String> = row.get(2)?;
        // The stem side of `root_surface` is normalised, so the headword is
        // stored in that form too and the join needs no runtime function.
        let norm = word
            .as_deref()
            .map(haqor_core::normalize_surface)
            .filter(|norm| !norm.is_empty());
        insert.execute(params![
            row.get::<_, String>(0)?,
            row.get::<_, String>(1)?,
            word,
            norm,
            row.get::<_, Option<String>>(3)?,
            row.get::<_, Option<String>>(4)?,
            row.get::<_, Option<String>>(5)?,
            body,
            row.get::<_, Option<String>>(7)?,
        ])?;
    }

    db.execute_batch(
        "INSERT INTO out.entry_root(key, root, ord, label)
           SELECT bdb_id, root, ord, label FROM lexdb.entry_root;
         INSERT INTO out.word_gloss(surface, gloss, note, is_name, reader_override)
           SELECT surface, gloss, note, is_name, reader_override FROM lexdb.word_glosses;
         INSERT INTO out.surface_override(surface, root, gloss)
           SELECT surface, root, gloss FROM lexdb.lexicon_overrides",
    )?;
    Ok(())
}

/// Klein and Jastrow, with their bodies encoded like `lexicon_entry.body`.
fn copy_dictionary(db: &Connection, encoder: &mut Encoder) -> Result<usize> {
    let mut stmt = db.prepare(
        "SELECT source, key, word, cons, lang, pos, gloss, content_json
         FROM lexdb.dictionary ORDER BY source, key",
    )?;
    let mut insert = db.prepare(
        "INSERT INTO out.dictionary_entry(source, key, word, cons, lang, pos, gloss, body)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)",
    )?;
    let mut rows = stmt.query([])?;
    let mut copied = 0;
    while let Some(row) = rows.next()? {
        let body = encoder.encode(&row.get::<_, String>(7)?)?;
        insert.execute(params![
            row.get::<_, String>(0)?,
            row.get::<_, String>(1)?,
            row.get::<_, String>(2)?,
            row.get::<_, String>(3)?,
            row.get::<_, Option<String>>(4)?,
            row.get::<_, Option<String>>(5)?,
            row.get::<_, Option<String>>(6)?,
            body,
        ])?;
        copied += 1;
    }
    db.execute_batch(
        "INSERT INTO out.dictionary_form(cons, entry_id)
           SELECT f.cons, e.entry_id
           FROM lexdb.dictionary_form f
           JOIN out.dictionary_entry e ON e.source = f.source AND e.key = f.key",
    )?;
    Ok(copied)
}

/// Link each surface to the lexicon entries its *tagging* names.
///
/// Every OT token carries an OSHB Strong's lemma, and the lexical index maps a
/// Strong's number to the BDB entries that print that lexeme — so this is the
/// bridge from a word in the text to its article, stated by the editors rather
/// than guessed from spelling. It reaches what pointing-based matching cannot: a
/// proclitic form (`c/3091`, וִיהוֹשֻׁעַ) is the same lemma as the bare one, and
/// the two lexicons need not spell the name alike.
///
/// A lemma is `[proclitic/]number[ homograph letter]` — `b/7225`, `1254 a` — and
/// several entries can answer to one number, so the table is many-to-many.
fn build_surface_entries(db: &Connection) -> Result<usize> {
    let mut stmt = db.prepare(
        "SELECT DISTINCT o.surface_id, o.lemma, substr(o.morph, 1, 1)
         FROM hebrewdb.oshb_primary o ORDER BY o.surface_id",
    )?;
    let mut entries = db.prepare(
        "SELECT DISTINCT bdb_id FROM lexdb.lexical_index WHERE strong = ?1 AND bdb_id IS NOT NULL",
    )?;
    let mut insert =
        db.prepare("INSERT OR IGNORE INTO out.surface_entry(surface_id, key) VALUES (?1, ?2)")?;
    let mut rows = stmt.query([])?;
    let mut linked = 0;
    while let Some(row) = rows.next()? {
        let surface_id: i64 = row.get(0)?;
        let lemma: String = row.get(1)?;
        let language: String = row.get(2)?;
        // The last segment is the lemma itself; anything before a slash is a
        // proclitic the tagging spells out separately.
        let last = lemma.rsplit('/').next().unwrap_or_default();
        if let Some(key) = proclitic_key(last, language == "A") {
            linked += insert.execute(params![surface_id, key])?;
            continue;
        }
        let Some(strong) = last
            .split_whitespace()
            .next()
            .and_then(|digits| digits.parse::<i64>().ok())
        else {
            continue;
        };
        for key in entries
            .query_map([strong], |r| r.get::<_, String>(0))?
            .collect::<rusqlite::Result<Vec<_>>>()?
        {
            linked += insert.execute(params![surface_id, key])?;
        }
    }
    Ok(linked)
}

/// The dictionary entries OSHB's proclitic codes stand for. A code is the
/// lemma of a prefix (`l/1755`, לְדֹרֹתֵיכֶם), and the whole lemma of a
/// preposition that carries only a pronoun suffix (לָהֶם, בּוֹ), which has no
/// Strong's number to look up. Biblical Aramaic has no prefixed article.
fn proclitic_key(code: &str, aramaic: bool) -> Option<&'static str> {
    Some(match (code, aramaic) {
        ("l", false) => "l.aa.ab",
        ("l", true) => "xl.aa.aa",
        ("b", false) => "b.ab.aa",
        ("b", true) => "xb.aa.aa",
        ("k", false) => "k.ab.aa",
        ("k", true) => "xk.aa.aa",
        ("m", false) => "m.cl.aa",
        ("m", true) => "xm.ak.aa",
        ("i", false) => "e.ac.aa",
        ("i", true) => "xe.aa.aa",
        ("c", false) => "f.ab.aa",
        ("c", true) => "xf.aa.aa",
        ("d", false) => ARTICLE,
        ("s", false) => "v.ab.aa",
        _ => return None,
    })
}

const ARTICLE: &str = "e.ab.aa";

/// `word_proclitic`: the particles prefixed to each token (וְ, הַ, בְּ, לְ,
/// כְּ, מִן, הֲ, שֶׁ), from the leading segments of its OSHB lemma. The
/// article swallowed by a preposition's vowel (בַּיּוֹם, `b/3117` tagged
/// `HRd/Ncmsa`) is in the morphology alone, as `Rd`.
///
/// Per token, not per spelling: one spelling can carry a prefix in one place
/// and none in another (Aramaic כָּל־קֳבֵל is כְּ + כֹּל, Hebrew כָּל is "all").
/// And apart from `surface_entry`, which says what a word *is*: the
/// concordance, word search and quotation alignment read that, and would file
/// every בְּ-prefixed word under the root ב. Only a particle's own use count
/// reads this table.
fn build_word_proclitics(db: &Connection) -> Result<usize> {
    let mut stmt = db.prepare(
        "SELECT o.book, o.chapter, o.verse, o.position, o.lemma, o.morph
         FROM hebrewdb.oshb_primary o WHERE instr(o.lemma, '/') OR instr(o.morph, 'Rd')",
    )?;
    let mut insert = db.prepare(
        "INSERT OR IGNORE INTO out.word_proclitic(key, ref, position) VALUES (?1, ?2, ?3)",
    )?;
    let mut rows = stmt.query([])?;
    let mut linked = 0;
    while let Some(row) = rows.next()? {
        let reference = pack_ref(row.get(0)?, row.get(1)?, row.get(2)?);
        let position: i64 = row.get(3)?;
        let lemma: String = row.get(4)?;
        let morph: String = row.get(5)?;
        let aramaic = morph.starts_with('A');
        let codes: Vec<&str> = lemma.split('/').collect();
        let tags: Vec<&str> = morph.get(1..).unwrap_or_default().split('/').collect();
        for (i, code) in codes[..codes.len() - 1].iter().enumerate() {
            // The morphology decides between the two ה: 87 interrogatives
            // (הַמְעַט) carry the article's lemma code but are tagged `Ti`.
            let code = match (*code, tags.get(i)) {
                ("d", Some(&"Ti")) => "i",
                _ => *code,
            };
            if let Some(key) = proclitic_key(code, aramaic) {
                linked += insert.execute(params![key, reference, position])?;
            }
            if !aramaic && tags.get(i).is_some_and(|tag| *tag == "Rd") {
                linked += insert.execute(params![ARTICLE, reference, position])?;
            }
        }
    }
    Ok(linked)
}

fn copy_syriac(db: &Connection) -> Result<()> {
    db.execute_batch(
        "INSERT INTO out.syriac_root(root_id, root)
           SELECT keyRoot, strRoot FROM sedradb.roots;
         INSERT INTO out.syriac_lexeme(lexeme_id, root_id, lexeme, category)
           SELECT keyLexeme, keyRoot, strLexeme, keyAttrCategory FROM sedradb.lexemes;
         INSERT INTO out.syriac_word(word_id, lexeme_id, word, vocalised, gender, person,
                                     number, state, tense, form, suffix_person,
                                     suffix_gender, suffix_number)
           SELECT keyWord, keyLexeme, strWord, strVocalised, keyGender, keyPerson,
                  keyNumber, keyState, keyTense, keyForm, keySuffixPerson,
                  keySuffixGender, keySuffixNumber
           FROM sedradb.words;
         INSERT INTO out.syriac_gloss(gloss_id, lexeme_id, before, meaning, after)
           SELECT keyEnglish, keyLexeme, strBefore, strMeaning, strAfter FROM sedradb.english",
    )?;

    // The NT reader walks a chapter's words in source-token order, which the
    // occurrence rowids preserve. Storing that order explicitly turns an
    // unindexed 109k-row scan per chapter into a covered range scan.
    let mut stmt =
        db.prepare("SELECT book, chapter, verse, keyWord FROM sedradb.occurrences ORDER BY rowid")?;
    let mut insert =
        db.prepare("INSERT INTO out.nt_word(ref, ord, word_id) VALUES (?1, ?2, ?3)")?;
    let mut rows = stmt.query([])?;
    let mut ordinals: HashMap<i64, i64> = HashMap::new();
    while let Some(row) = rows.next()? {
        let reference = pack_ref(row.get(0)?, row.get(1)?, row.get(2)?);
        let ord = ordinals.entry(reference).or_insert(0);
        insert.execute(params![reference, *ord, row.get::<_, i64>(3)?])?;
        *ord += 1;
    }
    Ok(())
}

/// One row per corpus token, pointing at the rendering it resolves to. This is
/// where the (surface, tagging) pairs are discovered: the reader's per-word
/// work happens once, here.
fn build_words(db: &Connection, builder: &mut Builder, reader_glosses: &mut Pool) -> Result<usize> {
    let mut stmt = db.prepare(
        "SELECT vw.book, vw.chapter, vw.verse, vw.position, vw.surface_id, s.text,
                vw.reader_gloss, p.source_word, p.lemma, p.morph
         FROM hebrewdb.verse_word vw
         JOIN hebrewdb.surface s ON s.surface_id = vw.surface_id
         LEFT JOIN hebrewdb.oshb_primary p
           ON p.book = vw.book AND p.chapter = vw.chapter AND p.verse = vw.verse
          AND p.position = vw.position AND p.surface_id = vw.surface_id
         ORDER BY vw.book, vw.chapter, vw.verse, vw.position",
    )?;
    let mut insert = db.prepare(
        "INSERT INTO out.word(ref, position, surface_id, info_id, gloss_id) VALUES (?1, ?2, ?3, ?4, ?5)",
    )?;
    let mut rows = stmt.query([])?;
    let mut count = 0;
    while let Some(row) = rows.next()? {
        let reference = pack_ref(row.get(0)?, row.get(1)?, row.get(2)?);
        let position: i64 = row.get(3)?;
        let surface_id: i64 = row.get(4)?;
        let text: String = row.get(5)?;
        let reader_gloss: String = row.get(6)?;
        let source_word: Option<String> = row.get(7)?;
        let tagging = match (
            source_word,
            row.get::<_, Option<String>>(8)?,
            row.get::<_, Option<String>>(9)?,
        ) {
            (Some(source_word), Some(lemma), Some(morph)) => Some((source_word, lemma, morph)),
            _ => None,
        };
        let info_id = builder.info_id(
            db,
            InfoKey {
                surface_id,
                tagging,
            },
            &text,
        );
        if let Some(id) = info_id {
            builder.count_token(surface_id, id);
        }
        insert.execute(params![
            reference,
            position,
            surface_id,
            info_id,
            reader_glosses.intern(&reader_gloss),
        ])?;
        count += 1;
        if count % 50_000 == 0 {
            info!("  resolved {count} tokens");
        }
    }
    Ok(count)
}

/// The position-free rendering of every surface, for callers with no verse
/// context (vocabulary lists, the tutor's surface pass, word lookup by text).
fn resolve_surfaces(db: &Connection, builder: &mut Builder) -> Result<()> {
    // The roots the lexicon files an entry under, or a curated override names,
    // for the default's check: a curator's root is never a parser's invention.
    let filed_roots: HashSet<String> = db
        .prepare("SELECT root FROM out.entry_root UNION SELECT root FROM out.surface_override")?
        .query_map([], |row| row.get(0))?
        .collect::<rusqlite::Result<_>>()?;
    let mut stmt = db.prepare("SELECT surface_id, text FROM hebrewdb.surface")?;
    let mut update = db.prepare("UPDATE out.surface SET info_id = ?2 WHERE surface_id = ?1")?;
    let mut rows = stmt.query([])?;
    while let Some(row) = rows.next()? {
        let surface_id: i64 = row.get(0)?;
        let text: String = row.get(1)?;
        let info_id = builder.info_id(
            db,
            InfoKey {
                surface_id,
                tagging: None,
            },
            &text,
        );
        let info_id = builder.surface_default(&filed_roots, surface_id, info_id);
        update.execute(params![surface_id, info_id])?;
    }
    Ok(())
}

fn write_word_info(db: &Connection, builder: &Builder) -> Result<()> {
    let mut insert = db.prepare(
        "INSERT INTO out.word_info(info_id, surface_id, root, gloss_id, cell_id, flags)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
    )?;
    for (index, (surface_id, root, gloss_id, cell_id, flags)) in
        builder.info_rows.iter().enumerate()
    {
        insert.execute(params![
            index as i64 + 1,
            surface_id,
            root,
            gloss_id,
            cell_id,
            flags
        ])?;
    }

    let mut cells: Vec<(&MorphCell, i64)> = builder.cells.iter().map(|(c, i)| (c, *i)).collect();
    cells.sort_unstable_by_key(|(_, id)| *id);
    let mut insert = db.prepare(
        "INSERT INTO out.morph_cell(cell_id, part_of_speech, form, tense, person, gender, number,
                                state, prefix, obj_suffix)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10)",
    )?;
    for (cell, id) in cells {
        insert.execute(params![
            id,
            cell.part_of_speech,
            cell.form,
            cell.tense,
            cell.person,
            cell.gender,
            cell.number,
            cell.state,
            cell.prefix,
            cell.obj_suffix,
        ])?;
    }
    Ok(())
}

fn write_glosses(db: &Connection, word_info: &Pool, reader: &Pool) -> Result<()> {
    let mut insert = db.prepare("INSERT INTO out.gloss(gloss_id, text) VALUES (?1, ?2)")?;
    for (id, text) in word_info.rows() {
        insert.execute(params![id, text])?;
    }
    let mut insert = db.prepare("INSERT INTO out.reader_gloss(gloss_id, text) VALUES (?1, ?2)")?;
    for (id, text) in reader.rows() {
        insert.execute(params![id, text])?;
    }
    Ok(())
}

/// The current time as a build stamp.
fn now_stamp() -> Result<String> {
    let seconds = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .context("reading the system clock")?
        .as_secs();
    Ok(format_timestamp(seconds))
}

/// Re-stamp a runtime database changed in place (`db gen-quotes`), so syncing
/// it to the app reinstalls it like a fresh build.
pub(crate) fn restamp_built(db: &Connection) -> Result<()> {
    db.execute(
        "UPDATE meta SET value = ?1 WHERE key = 'built'",
        [now_stamp()?],
    )?;
    Ok(())
}

fn write_meta(db: &Connection, codec: BlobCodec, encoder: &Encoder) -> Result<()> {
    // The build stamp is the database's version: nothing is maintained by hand,
    // the app compares it to decide whether to reinstall, and it orders so a
    // sync server can tell whether it holds a newer build (ADR 6).
    let mut insert = db.prepare("INSERT INTO out.meta(key, value) VALUES (?1, ?2)")?;
    insert.execute(params!["schema_version", SCHEMA_VERSION.to_string()])?;
    insert.execute(params!["built", now_stamp()?])?;
    insert.execute(params!["blob_codec", codec.as_str()])?;
    if let Some(dictionary) = encoder.dictionary() {
        // The blobs are too short to compress on their own, so a reader cannot
        // decode them without the dictionary they were trained against; it
        // ships in the database rather than in the app.
        db.execute(
            "INSERT INTO out.blob_dict(dict_id, data) VALUES (1, ?1)",
            [dictionary],
        )?;
    }
    Ok(())
}

/// UTC ISO-8601 from a Unix timestamp, without pulling in a date library for
/// the one string this crate formats.
fn format_timestamp(seconds: u64) -> String {
    let days = (seconds / 86_400) as i64;
    let time = seconds % 86_400;
    // Civil-from-days, Howard Hinnant's algorithm, shifted to a March-based
    // year so leap days land at the end.
    let z = days + 719_468;
    let era = z.div_euclid(146_097);
    let doe = z.rem_euclid(146_097);
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = era * 400 + yoe + i64::from(month <= 2);
    format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}Z",
        time / 3600,
        (time % 3600) / 60,
        time % 60
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn packs_and_orders_references() {
        assert_eq!(pack_ref(1, 1, 1), 65_793);
        assert!(pack_ref(1, 1, 2) > pack_ref(1, 1, 1));
        assert!(pack_ref(1, 2, 1) > pack_ref(1, 1, 255));
        assert!(pack_ref(2, 1, 1) > pack_ref(1, 255, 255));
    }

    #[test]
    fn formats_timestamps_as_utc_iso8601() {
        assert_eq!(format_timestamp(0), "1970-01-01T00:00:00Z");
        assert_eq!(format_timestamp(1_000_000_000), "2001-09-09T01:46:40Z");
        // A leap day, which the March-based civil algorithm has to place.
        assert_eq!(format_timestamp(1_709_164_800), "2024-02-29T00:00:00Z");
    }

    #[test]
    fn pool_skips_empty_and_reuses_ids() {
        let mut pool = Pool::default();
        assert_eq!(pool.intern(""), None);
        let first = pool.intern("and he said").unwrap();
        assert_eq!(pool.intern("and he said"), Some(first));
        assert_ne!(pool.intern("the king"), Some(first));
        assert_eq!(pool.rows().len(), 2);
    }
}
