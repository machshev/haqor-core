//! Haqor's own lexicon: one JSON file per root in `data/lexicon/` (see
//! `data/lexicon/README.md` and ADR 7), read into typed structures and checked
//! so a malformed entry or an unsupported claim cannot ship.
//!
//! The checks are the schema's rules: every sense rests on scripture, every
//! cognate on a registered source, every doctrinal statement on scripture
//! alone; every reference names a verse of the text; every source is in
//! `sources.json`.
//!
//! The types live here, not in the generator, so that the build, the app's
//! review page and its reader all read one schema.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::Path;

use anyhow::{Context, Result, bail};
use rusqlite::Connection;
use serde::Deserialize;

/// A verse packed as the database packs it.
fn pack_ref(book: i64, chapter: i64, verse: i64) -> i64 {
    (book << 16) | (chapter << 8) | verse
}

/// The book abbreviations references are written with (`Gen`, `1Sa`, `Mat`),
/// in the English Bible's order.
const BOOKS: [&str; 66] = [
    "Gen", "Exo", "Lev", "Num", "Deu", "Jos", "Jdg", "Rut", "1Sa", "2Sa", "1Ki", "2Ki", "1Ch",
    "2Ch", "Ezr", "Neh", "Est", "Job", "Psa", "Pro", "Ecc", "Sng", "Isa", "Jer", "Lam", "Ezk",
    "Dan", "Hos", "Jol", "Amo", "Oba", "Jon", "Mic", "Nam", "Hab", "Zep", "Hag", "Zec", "Mal",
    "Mat", "Mrk", "Luk", "Jhn", "Act", "Rom", "1Co", "2Co", "Gal", "Eph", "Php", "Col", "1Th",
    "2Th", "1Ti", "2Ti", "Tit", "Phm", "Heb", "Jas", "1Pe", "2Pe", "1Jn", "2Jn", "3Jn", "Jud",
    "Rev",
];

/// Haqor's book numbers for the Old Testament books in [`BOOKS`]' order:
/// Haqor numbers them in the Tanakh's order.
const TANAKH_ORDER: [u8; 39] = [
    1, 2, 3, 4, 5, 6, 7, 31, 8, 9, 10, 11, 38, 39, 36, 37, 34, 29, 27, 28, 33, 30, 12, 13, 32, 14,
    35, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26,
];

/// A reference as entries write it (`Gen.2.7`): Haqor's book, chapter and
/// verse.
pub fn parse_reference(reference: &str) -> Option<(u8, u8, u8)> {
    let mut parts = reference.split('.');
    let abbreviation = parts.next()?;
    let index = BOOKS.iter().position(|b| *b == abbreviation)?;
    let chapter: u8 = parts.next()?.parse().ok()?;
    let verse: u8 = parts.next()?.parse().ok()?;
    if parts.next().is_some() || chapter == 0 || verse == 0 {
        return None;
    }
    let book = if index < 39 {
        TANAKH_ORDER[index]
    } else {
        index as u8 + 1
    };
    Some((book, chapter, verse))
}

/// The lexicon's directory in the data directory.
pub const LEXICON_DIR: &str = "lexicon";

/// The registry of external works, in the lexicon directory.
pub const SOURCES: &str = "sources.json";

/// The stems a verb's `stems` may name.
pub const STEMS: &[&str] = &[
    "qal",
    "niphal",
    "piel",
    "pual",
    "hiphil",
    "hophal",
    "hithpael",
    "polel",
    "polal",
    "hithpolel",
    "poel",
    "poal",
    "hithpoel",
    "pilpel",
    "pilpal",
    "palel",
    "hithpalpel",
    "pealal",
    "piel-passive",
    "hishtaphel",
    "tiphil",
    "nithpael",
    "hothpaal",
];

/// The languages a cognate may be in (see the README).
pub const COGNATE_LANGS: &[&str] = &[
    "akk", "uga", "phn", "arc", "syc", "ar", "gez", "sem", "grc", "egy",
];

/// Languages outside the Semitic family, whose words can only be loans.
pub const LOAN_ONLY_LANGS: &[&str] = &["grc"];

/// Afroasiatic languages outside Semitic: their words are loans, or kin from
/// the common Afroasiatic stock, which is never more than `possible`.
pub const AFROASIATIC_LANGS: &[&str] = &["egy"];

/// The languages a word of scripture may be in besides Hebrew, the default:
/// Biblical Aramaic, and the Syriac of the Peshitta.
pub const WORD_LANGS: &[&str] = &["arc", "syc"];

/// Hebrew's code in a word's `lang` list: only beside another language, where
/// one word serves the Hebrew text and scripture's Aramaic (כְּתָב in `ktb`).
/// A Hebrew word alone leaves `lang` out.
pub const HEBREW: &str = "he";

/// A word's `lang`: one code, or a list where scripture's languages write the
/// word alike and one word serves each text. Hebrew alone is the empty list.
fn word_lang<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Vec<String>, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Lang {
        One(String),
        Many(Vec<String>),
    }
    Ok(match Lang::deserialize(d)? {
        Lang::One(lang) => vec![lang],
        Lang::Many(langs) => langs,
    })
}

/// A `sedra_root`: a key, or a list of them.
fn one_or_many<'de, D: serde::Deserializer<'de>>(d: D) -> Result<Vec<i64>, D::Error> {
    #[derive(Deserialize)]
    #[serde(untagged)]
    enum Roots {
        One(i64),
        Many(Vec<i64>),
    }
    Ok(match Roots::deserialize(d)? {
        Roots::One(root) => vec![root],
        Roots::Many(roots) => roots,
    })
}

/// The languages of a word in an entry's JSON, as [`Word::lang`] reads them,
/// with `he` for a Hebrew word (no `lang`).
pub fn json_word_langs(word: &serde_json::Value) -> Vec<String> {
    match &word["lang"] {
        serde_json::Value::String(lang) => vec![lang.clone()],
        serde_json::Value::Array(langs) => langs
            .iter()
            .filter_map(|l| l.as_str().map(str::to_owned))
            .collect(),
        _ => vec!["he".to_owned()],
    }
}

/// The stems an Aramaic verb's `stems` may name, Biblical Aramaic's and the
/// Peshitta's.
pub const ARAMAIC_STEMS: &[&str] = &[
    "peal",
    "peil",
    "pael",
    "aphel",
    "haphel",
    "shaphel",
    "hophal",
    "hithpeel",
    "hithpaal",
    "ithpeel",
    "ithpaal",
    "hishtaphel",
    "ethpeel",
    "ethpaal",
    "ethpaual",
    "ettaphal",
    "eshtaphal",
    "palpel",
    "ethpalpal",
    "paiel",
    "pamel",
    "parel",
    "ethpali",
    "taphel",
    "ethaphal",
    "ithpolel",
];

/// The Hebrew letters that each stand for more than one older sound, with the
/// sounds a cognate may show behind them (see the README's "Sounds").
pub const MERGED_LETTERS: &[(&str, &[&str])] = &[
    ("ח", &["ḥ", "ḫ"]),
    ("ע", &["ʿ", "ġ"]),
    ("ש", &["š", "ṯ"]),
    ("ז", &["z", "ḏ"]),
    ("צ", &["ṣ", "ṣ\u{301}", "ṯ\u{323}"]),
];

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Entry {
    pub id: String,
    pub root: String,
    pub status: Status,
    /// The date the entry was signed off, while `status` is `reviewed`.
    #[serde(default)]
    pub reviewed: Option<String>,
    /// First added to the lexicon, for review ordering.
    #[serde(default)]
    pub created: Option<String>,
    pub updated: String,
    #[serde(default)]
    pub tags: Vec<String>,
    pub gloss: String,
    pub summary: String,
    /// Where the root's spelling stands for more than one older root, each of
    /// them, for every word to name in `origin`; empty otherwise.
    #[serde(default)]
    pub origins: Vec<Origin>,
    pub words: Vec<Word>,
    #[serde(default)]
    pub cognates: Vec<Cognate>,
    #[serde(default)]
    pub doctrine: Vec<Doctrine>,
    #[serde(default)]
    pub note: String,
}

/// The lexicon's subdirectory of name entries.
pub const NAMES_DIR: &str = "names";

/// The people and places STEP Bible's TIPNR tells apart, as prepared for the
/// build, under `src_texts`: what a name entry's `people` name.
pub const PEOPLE_RECORDS: &str = "STEPBible-Data/names.jsonl";

/// A proper name's own entry (`names/<id>.json`): what the name means, from
/// the root it is formed from, and the people who bear it. Its root's own
/// entry holds the evidence for the root's sense; the name cites what ties it
/// to that sense.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NameEntry {
    pub id: String,
    /// The pointed name as the text spells it (`שִׁפְרָה`).
    pub name: String,
    /// The name in English (`Shiphrah`).
    pub english: String,
    /// The language of the text that spells it so: `syc` for the Peshitta's
    /// Syriac, `arc` for Biblical Aramaic; `None` for Hebrew.
    #[serde(default)]
    pub lang: Option<String>,
    /// The root key the name is formed from.
    pub root: String,
    /// Other root keys in a compound name, in the order they occur.
    #[serde(default)]
    pub additional_roots: Vec<String>,
    /// The id of the root's entry, which this one links back to.
    pub entry: String,
    /// The lemma of the root entry's word the name is, or is formed from,
    /// where it is one of them.
    #[serde(default)]
    pub word: Option<String>,
    pub status: Status,
    #[serde(default)]
    pub reviewed: Option<String>,
    #[serde(default)]
    pub created: Option<String>,
    pub updated: String,
    /// The BDB keys whose tokens are this name.
    #[serde(default)]
    pub bdb: Vec<String>,
    /// The people, peoples or places that bear it, by their TIPNR key
    /// (`Shiphrah@Exo.1.15`, `Gomorrah@Gen.10.19`).
    pub people: Vec<String>,
    /// What the name means, in a few words.
    pub gloss: String,
    pub summary: String,
    /// What ties the name to its meaning: scripture's use of the root's
    /// words, and sources.
    pub evidence: Vec<Citation>,
    /// The root entry's cognates that bear on the name's meaning.
    #[serde(default)]
    pub cognate_ids: Vec<String>,
    #[serde(default)]
    pub note: String,
}

/// Whether an entry's text is a name entry's rather than a root's.
pub fn is_name_entry(text: &str) -> bool {
    serde_json::from_str::<serde_json::Value>(text)
        .ok()
        .is_some_and(|v| v.get("people").is_some() && v.get("words").is_none())
}

/// The id of the root entry a name entry's text links back to (`entry`).
pub fn name_entry_root(text: &str) -> Option<String> {
    serde_json::from_str::<serde_json::Value>(text)
        .ok()?
        .get("entry")?
        .as_str()
        .map(str::to_string)
}

/// The people, places and other named records of the runtime database
/// `db`: each by its Haqor key (see [`crate::name_keys`]), with its
/// `name_entity.entity_id`, kind and category.
pub fn people_records(db: &rusqlite::Connection) -> Result<HashMap<String, (i64, String, String)>> {
    let mut out = HashMap::new();
    let mut rows = db.prepare("SELECT key, entity_id, kind, category FROM name_entity")?;
    for row in rows.query_map([], |r| {
        Ok((
            r.get::<_, String>(0)?,
            (
                r.get::<_, i64>(1)?,
                r.get::<_, String>(2)?,
                r.get::<_, String>(3)?,
            ),
        ))
    })? {
        let (key, record) = row?;
        out.insert(key, record);
    }
    Ok(out)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Draft,
    Reviewed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Pos {
    Verb,
    Noun,
    Adjective,
    Adverb,
    Preposition,
    Conjunction,
    Particle,
    Pronoun,
    Numeral,
    Interjection,
    Name,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum Gender {
    #[serde(rename = "m")]
    Masculine,
    #[serde(rename = "f")]
    Feminine,
    #[serde(rename = "mf")]
    Common,
}

/// One of the older roots an entry's spelling stands for (ערב "evening" and
/// "pledge"): the app lists each one's words under it.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Origin {
    /// Kebab case, unique in the entry, for a word's `origin` to name.
    pub id: String,
    /// A few words: this older root's meaning, heading its words.
    pub gloss: String,
    /// The older sound behind a merged letter of the root
    /// (`MERGED_LETTERS`), where that is what tells the roots apart.
    #[serde(default)]
    pub sounds: BTreeMap<String, String>,
    /// What ties these words together and apart from the others.
    #[serde(default)]
    pub note: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Word {
    /// Stable within this article. Only legacy JSON can lack it.
    #[serde(default)]
    pub word_id: Option<u32>,
    pub lemma: String,
    /// `arc` or `syc` for a word of scripture's Aramaic, or a list where
    /// scripture's languages spell it alike (`he` among them for Hebrew);
    /// empty for Hebrew alone, when absent.
    #[serde(default, deserialize_with = "word_lang")]
    pub lang: Vec<String>,
    /// The word's own root key where its spelling differs from the entry's
    /// (Aramaic דהב under Hebrew זהב).
    #[serde(default)]
    pub root: Option<String>,
    /// SEDRA's key (`keyRoot`) for a Peshitta word's root, where SEDRA has
    /// more than one root spelled like it (ܒܪ "son" and "outside"): the
    /// Peshitta word sheet finds the entry by this, not by the letters. A list
    /// where the word covers several of them (ܡܫܚ "anoint" and "measure").
    #[serde(default, deserialize_with = "one_or_many")]
    pub sedra_root: Vec<i64>,
    /// The `id` of the entry's origin (older root) this word is formed from,
    /// where the entry lists `origins`.
    #[serde(default)]
    pub origin: Option<String>,
    /// The BDB keys (`a.ea.ab`) whose tokens in the text are this word, as
    /// the brief lists them: how its uses in scripture are counted.
    #[serde(default)]
    pub bdb: Vec<String>,
    /// The entry's cognates whose sounds go with this word (see `Cognate::id`).
    #[serde(default)]
    pub cognate_ids: Vec<String>,
    pub pos: Pos,
    #[serde(default)]
    pub gender: Option<Gender>,
    pub gloss: String,
    #[serde(default)]
    pub summary: String,
    #[serde(default)]
    pub stems: Vec<Stem>,
    #[serde(default)]
    pub senses: Vec<Sense>,
    #[serde(default)]
    pub greek: Vec<Greek>,
    #[serde(default)]
    pub usage: Usage,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Stem {
    pub stem: String,
    pub gloss: String,
    #[serde(default)]
    pub cognate_ids: Vec<String>,
    pub senses: Vec<Sense>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Sense {
    /// Kebab case, unique in the entry, so a sense of a sibling word can name
    /// it in `kin` and a reviewed occurrence can name the sense it bears.
    /// Required; kept as an option so the validator can name the missing one.
    #[serde(default)]
    pub id: Option<String>,
    pub gloss: String,
    pub definition: String,
    pub evidence: Vec<Citation>,
    #[serde(default)]
    pub tags: Vec<String>,
    #[serde(default)]
    pub cognate_ids: Vec<String>,
    /// The senses of the entry's other words (by `id`) that share this
    /// sense's meaning, so their evidence supports it too.
    #[serde(default)]
    pub kin: Vec<String>,
    #[serde(default)]
    pub senses: Vec<Sense>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Relation {
    Cognate,
    Possible,
    Loan,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Cognate {
    /// Kebab case, unique in the entry, so a word, stem or sense can name the
    /// cognates that go with it in `cognate_ids`.
    #[serde(default)]
    pub id: Option<String>,
    /// The `id` of the entry's origin (older root) this cognate is kin to,
    /// where the entry lists `origins`; left out for one that goes with
    /// more than one, or is unsettled.
    #[serde(default)]
    pub origin: Option<String>,
    pub lang: String,
    /// For a letter of the root that stands for more than one older sound
    /// (`MERGED_LETTERS`), the sound this cognate shows behind it: `{"ע": "ġ"}`.
    #[serde(default)]
    pub sounds: BTreeMap<String, String>,
    pub form: String,
    #[serde(default)]
    pub translit: String,
    pub gloss: String,
    pub relation: Relation,
    #[serde(default)]
    pub note: String,
    pub evidence: Vec<Citation>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Greek {
    pub lemma: String,
    #[serde(default)]
    pub gloss: String,
    /// Whether the Greek word renders the Hebrew (the Septuagint's bridge, no
    /// evidence of meaning) or is the Hebrew word itself, borrowed.
    #[serde(default)]
    pub relation: GreekRelation,
    pub evidence: Vec<Citation>,
}

#[derive(Debug, Default, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Usage {
    #[serde(default)]
    pub parallels: Vec<Related>,
    #[serde(default)]
    pub opposites: Vec<Related>,
    #[serde(default)]
    pub phrases: Vec<Phrase>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Related {
    pub lemma: String,
    #[serde(default)]
    pub note: String,
    pub evidence: Vec<Citation>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Phrase {
    pub phrase: String,
    pub gloss: String,
    pub evidence: Vec<Citation>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Doctrine {
    pub topic: String,
    pub statement: String,
    pub evidence: Vec<Citation>,
}

/// How a word's Greek is related to it.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum GreekRelation {
    /// The Greek the Septuagint renders the word by: the bridge to the New
    /// Testament's vocabulary, no evidence of the Hebrew's meaning.
    #[default]
    Rendering,
    /// The Hebrew or Aramaic word borrowed into Greek (ἀρραβών from
    /// עֵרָבוֹן): the New Testament's use of it is scripture's use of the word.
    Loan,
}

/// A citation: a verse of scripture or a place in a registered source.
#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub enum Citation {
    Scripture(ScriptureCitation),
    Source(SourceCitation),
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ScriptureCitation {
    #[serde(rename = "ref")]
    pub reference: String,
    #[serde(default)]
    pub to: Option<String>,
    #[serde(default)]
    pub role: Role,
    #[serde(default)]
    pub note: String,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    Defining,
    #[default]
    Example,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SourceCitation {
    pub source: String,
    pub locator: String,
    #[serde(default)]
    pub url: String,
    #[serde(default)]
    pub note: String,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct SourcesFile {
    sources: Vec<Source>,
}

/// An external work citations may name.
#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Source {
    pub id: String,
    pub citation: String,
    pub lang: String,
    pub licence: String,
    pub url: String,
    #[serde(default)]
    pub local: String,
}

/// The lexicon as read from its directory.
#[derive(Debug)]
pub struct Lexicon {
    pub sources: Vec<Source>,
    pub entries: Vec<Entry>,
    /// The name entries, from [`NAMES_DIR`].
    pub names: Vec<NameEntry>,
}

/// What a check found, for the log and the tests.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct LexiconSummary {
    pub entries: usize,
    pub reviewed: usize,
    pub words: usize,
    pub senses: usize,
    pub citations: usize,
    pub names: usize,
}

/// The entry files in `dir` (not `sources.json`), in name order; none where
/// `dir` does not exist and `optional`.
fn entry_paths(dir: &Path, optional: bool) -> Result<Vec<std::path::PathBuf>> {
    if optional && !dir.exists() {
        return Ok(Vec::new());
    }
    let mut paths = Vec::new();
    for dirent in std::fs::read_dir(dir).with_context(|| format!("reading {}", dir.display()))? {
        let path = dirent?.path();
        if path.is_file()
            && path.extension().is_some_and(|e| e == "json")
            && path.file_name() != Some(SOURCES.as_ref())
        {
            paths.push(path);
        }
    }
    paths.sort();
    Ok(paths)
}

/// Read the JSON files at `paths` as `T`, each named by the id `id_of` gives.
fn read_entries<T: serde::de::DeserializeOwned>(
    paths: Vec<std::path::PathBuf>,
    id_of: impl Fn(&T) -> &str,
) -> Result<Vec<T>> {
    let mut entries = Vec::new();
    for path in paths {
        let raw = std::fs::read_to_string(&path)
            .with_context(|| format!("reading {}", path.display()))?;
        let entry: T =
            serde_json::from_str(&raw).with_context(|| format!("parsing {}", path.display()))?;
        let stem = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or_default();
        if stem != id_of(&entry) {
            bail!(
                "{} holds entry `{}`: the file must be named by its id",
                path.display(),
                id_of(&entry)
            );
        }
        entries.push(entry);
    }
    Ok(entries)
}

/// Read every entry, every name entry and the source registry from `dir`,
/// entries in file name order. Fails on JSON that does not fit the schema,
/// naming the file.
pub fn read_lexicon(dir: &Path) -> Result<Lexicon> {
    let sources_path = dir.join(SOURCES);
    let raw = std::fs::read_to_string(&sources_path)
        .with_context(|| format!("reading {}", sources_path.display()))?;
    let sources = serde_json::from_str::<SourcesFile>(&raw)
        .with_context(|| format!("parsing {}", sources_path.display()))?
        .sources;
    // Every word sits under its root: the old one-word entries under
    // `nouns/` are refused rather than silently left out.
    if !entry_paths(&dir.join("nouns"), true)?.is_empty() {
        bail!(
            "nouns/ holds word entries: every word belongs in its root's entry, at the top level"
        );
    }
    let entries = read_entries(entry_paths(dir, false)?, |e: &Entry| &e.id)?;
    for entry in &entries {
        let mut ids = HashSet::new();
        for word in &entry.words {
            let id = word
                .word_id
                .with_context(|| format!("{}: missing word_id for {}", entry.id, word.lemma))?;
            if !ids.insert(id) {
                bail!("{}: duplicate word_id {id}", entry.id);
            }
        }
    }
    let names = read_entries(entry_paths(&dir.join(NAMES_DIR), true)?, |e: &NameEntry| {
        &e.id
    })?;
    Ok(Lexicon {
        sources,
        entries,
        names,
    })
}

/// Every name entry file's id and text as written, in file name order.
pub fn read_name_texts(dir: &Path) -> Result<Vec<(String, String)>> {
    texts_of(entry_paths(&dir.join(NAMES_DIR), true)?)
}

/// One root entry file's text as written, by id.
pub fn read_entry_text(dir: &Path, id: &str) -> Result<String> {
    if id.is_empty() || !id.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-') {
        bail!("`{id}` is no entry id");
    }
    let file = Some(dir.join(format!("{id}.json")))
        .filter(|f| f.is_file())
        .with_context(|| format!("no entry `{id}` in {}", dir.display()))?;
    std::fs::read_to_string(&file).with_context(|| format!("reading {}", file.display()))
}

/// Every root entry file's id and text as written, in file name order. What the review page
/// shows and edits; [`read_name_texts`] reads the names.
pub fn read_entry_texts(dir: &Path) -> Result<Vec<(String, String)>> {
    texts_of(entry_paths(dir, false)?)
}

fn texts_of(paths: Vec<std::path::PathBuf>) -> Result<Vec<(String, String)>> {
    let mut out = Vec::new();
    for path in paths {
        let id = path
            .file_stem()
            .and_then(|s| s.to_str())
            .unwrap_or_default()
            .to_string();
        let text = std::fs::read_to_string(&path)
            .with_context(|| format!("reading {}", path.display()))?;
        out.push((id, text));
    }
    Ok(out)
}

/// The scripture references an entry's text cites (`ref` and `to`), each once
/// with the verse it names, in the Bible's order. A reference that names no
/// book is left out; the checks report it.
pub fn references_in(text: &str) -> Vec<(String, (u8, u8, u8))> {
    fn walk(value: &serde_json::Value, out: &mut Vec<(String, (u8, u8, u8))>) {
        match value {
            serde_json::Value::Object(fields) => {
                for key in ["ref", "to"] {
                    if let Some(reference) = fields.get(key).and_then(|v| v.as_str())
                        && !out.iter().any(|(r, _)| r == reference)
                        && let Some(verse) = parse_reference(reference)
                    {
                        out.push((reference.to_string(), verse));
                    }
                }
                fields.values().for_each(|v| walk(v, out));
            }
            serde_json::Value::Array(items) => items.iter().for_each(|v| walk(v, out)),
            _ => {}
        }
    }
    let mut out = Vec::new();
    if let Ok(value) = serde_json::from_str::<serde_json::Value>(text) {
        walk(&value, &mut out);
    }
    out.sort_by_key(|(_, (book, chapter, verse))| (*book, *chapter, *verse));
    out
}

/// Save one entry's text into the lexicon in `dir`, replacing the entry of
/// the same id, after checking the whole lexicon with it in place against the
/// text's `verses`. Nothing is written when it fails. The text is written as
/// given, so the editor keeps the file's order and layout.
pub fn save_entry(dir: &Path, text: &str, verses: &HashSet<i64>) -> Result<LexiconSummary> {
    let mut lexicon = read_lexicon(dir)?;
    let (id, dir) = if is_name_entry(text) {
        let name: NameEntry =
            serde_json::from_str(text).context("the name entry does not fit the schema")?;
        let id = name.id.clone();
        lexicon.names.retain(|e| e.id != id);
        lexicon.names.push(name);
        (id, dir.join(NAMES_DIR))
    } else {
        let entry: Entry =
            serde_json::from_str(text).context("the entry does not fit the schema")?;
        let id = entry.id.clone();
        let dir = dir.to_path_buf();
        lexicon.entries.retain(|e| e.id != id);
        lexicon.entries.push(entry);
        (id, dir)
    };
    let summary = check_lexicon(&lexicon, verses, None, None)?;
    std::fs::create_dir_all(&dir).with_context(|| format!("creating {}", dir.display()))?;
    let path = dir.join(format!("{id}.json"));
    let temporary = dir.join(format!(".{id}.json.{}.tmp", std::process::id()));
    let mut text = text.trim_end().to_string();
    text.push('\n');
    std::fs::write(&temporary, &text)
        .with_context(|| format!("writing {}", temporary.display()))?;
    if let Err(error) = std::fs::rename(&temporary, &path) {
        let _ = std::fs::remove_file(&temporary);
        return Err(error).with_context(|| format!("replacing {}", path.display()));
    }
    Ok(summary)
}

/// Every verse of the text, packed, from a runtime database's `verse` table.
pub fn verses_of(db: &Connection) -> Result<HashSet<i64>> {
    let mut stmt = db.prepare("SELECT ref FROM verse")?;
    let verses = stmt
        .query_map([], |row| row.get(0))?
        .collect::<rusqlite::Result<_>>()?;
    Ok(verses)
}

// ---------------------------------------------------------------------------
// Article ids: a lossless ASCII transliteration of the Hebrew.
//
// A root entry is named by its root key (`נפש` → `npx`) and a name entry by
// its pointed name (`שִׁפְרָה` → `xiperaah`). Each consonant is one character, so an id turns back into
// exactly the Hebrew it was made from ([`root_of_id`], [`word_of_id`]) and
// two entries can only share an id by sharing a spelling. The emphatics and
// gutturals take the digits the Arabic chat alphabet gives them, and shin
// takes Maltese `x`; the vowels are runs of `a e i o u`, one run per
// consonant. Dagesh doubles its consonant's letter; `0` parts two letters
// that would otherwise read as one with dagesh; `1` is rafe; a space is `-`
// and maqaf `--`. A literal hyphen in a Syriac compound is `4`. Cantillation, meteg
// and the grapheme joiner are left out. The table is in the README.
// ---------------------------------------------------------------------------

const SHIN_DOT: char = '\u{05C1}';
const SIN_DOT: char = '\u{05C2}';
const DAGESH: char = '\u{05BC}';
const RAFE: char = '\u{05BF}';
const MAQAF: char = '\u{05BE}';
const CGJ: char = '\u{034F}';

/// Each consonant's letter in an id. Shin and sin are `x` and `c`.
const ID_CONSONANTS: &[(char, char)] = &[
    ('א', '2'),
    ('ב', 'b'),
    ('ג', 'g'),
    ('ד', 'd'),
    ('ה', 'h'),
    ('ו', 'w'),
    ('ז', 'z'),
    ('ח', '7'),
    ('ט', '6'),
    ('י', 'y'),
    ('כ', 'k'),
    ('ל', 'l'),
    ('מ', 'm'),
    ('נ', 'n'),
    ('ס', 's'),
    ('ע', '3'),
    ('פ', 'p'),
    ('צ', '9'),
    ('ק', 'q'),
    ('ר', 'r'),
    ('ת', 't'),
];

/// The final forms and the letters they end a word for.
const FINAL_FORMS: &[(char, char)] = &[('ך', 'כ'), ('ם', 'מ'), ('ן', 'נ'), ('ף', 'פ'), ('ץ', 'צ')];

/// Each vowel point's run of vowel letters in an id.
const ID_VOWELS: &[(char, &str)] = &[
    ('\u{05B0}', "e"),   // sheva
    ('\u{05B1}', "eae"), // hataf segol
    ('\u{05B2}', "ea"),  // hataf patah
    ('\u{05B3}', "eao"), // hataf qamats
    ('\u{05B4}', "i"),   // hireq
    ('\u{05B5}', "ee"),  // tsere
    ('\u{05B6}', "ae"),  // segol
    ('\u{05B7}', "a"),   // patah
    ('\u{05B8}', "aa"),  // qamats
    ('\u{05C7}', "ao"),  // qamats qatan
    ('\u{05B9}', "o"),   // holam
    ('\u{05BA}', "oo"),  // holam haser for vav
    ('\u{05BB}', "u"),   // qubbuts
];

/// Marks that are not part of the word: cantillation, meteg, the grapheme
/// joiner and zero-width characters.
fn id_ignores(c: char) -> bool {
    matches!(c as u32, 0x0591..=0x05AF | 0x05BD | 0x200B..=0x200D)
}

fn id_letter(base: char, dot: Option<char>) -> Option<char> {
    match (base, dot) {
        ('ש', Some(SHIN_DOT)) => Some('x'),
        ('ש', Some(SIN_DOT)) => Some('c'),
        ('ש', None) => Some('j'),
        ('ש', _) => None,
        (_, Some(_)) => None,
        _ => ID_CONSONANTS
            .iter()
            .find(|(h, _)| *h == base)
            .map(|(_, a)| *a),
    }
}

fn hebrew_letter(letter: char) -> Option<(char, Option<char>)> {
    match letter {
        'x' => Some(('ש', Some(SHIN_DOT))),
        'c' => Some(('ש', Some(SIN_DOT))),
        'j' => Some(('ש', None)),
        _ => ID_CONSONANTS
            .iter()
            .find(|(_, a)| *a == letter)
            .map(|(h, _)| (*h, None)),
    }
}

/// The id of a root key (`נפש` → `npx`, `עשׂה` → `3ch`): one letter per
/// consonant, shin written bare in the key and sin `שׂ`.
pub fn root_id(root: &str) -> Result<String> {
    let mut out = String::new();
    let mut chars = root.chars().filter(|&c| !id_ignores(c)).peekable();
    while let Some(c) = chars.next() {
        let dot = if c == 'ש' {
            match chars.peek() {
                Some(&SIN_DOT) => chars.next(),
                _ => Some(SHIN_DOT),
            }
        } else {
            None
        };
        match id_letter(c, dot) {
            Some(letter) => out.push(letter),
            None => bail!(
                "root `{root}` has `{c}` ({:04X}), not a root letter",
                c as u32
            ),
        }
    }
    if out.is_empty() {
        bail!("root `{root}` has no letters");
    }
    Ok(out)
}

/// The root key a root id stands for ([`root_id`] backwards).
pub fn root_of_id(id: &str) -> Result<String> {
    let mut out = String::new();
    for c in id.chars() {
        match hebrew_letter(c) {
            Some(('ש', Some(SHIN_DOT))) => out.push('ש'),
            Some(('ש', None)) => bail!("`{id}` is not a root id: `j`"),
            Some((base, dot)) => {
                out.push(base);
                out.extend(dot);
            }
            None => bail!("`{id}` is not a root id: `{c}`"),
        }
    }
    Ok(out)
}

/// One consonant of a pointed word with its points.
#[derive(PartialEq)]
struct Letter {
    base: char,
    dot: Option<char>,
    dagesh: bool,
    vowel: Option<char>,
    /// A second vowel after the grapheme joiner (ירושלַ͏ִם's patah and hireq).
    vowel2: Option<char>,
    rafe: bool,
    /// Written in its final form (`ך` for `כ`).
    final_form: bool,
}

enum Piece {
    Letter(Letter),
    Space,
    Maqaf,
    Hyphen,
}

/// The id of a pointed word (`נֶפֶשׁ` → `naepaex`): every consonant and point
/// of it, so that [`word_of_id`] gives the word back.
pub fn word_id(word: &str) -> Result<String> {
    let mut pieces: Vec<Piece> = Vec::new();
    let mut prev = None;
    for c in word.trim().chars().filter(|&c| !id_ignores(c)) {
        let joined = std::mem::replace(&mut prev, Some(c)) == Some(CGJ);
        let last = match pieces.last_mut() {
            Some(Piece::Letter(letter)) => Some(letter),
            _ => None,
        };
        match c {
            ' ' => pieces.push(Piece::Space),
            MAQAF => pieces.push(Piece::Maqaf),
            '-' => pieces.push(Piece::Hyphen),
            SHIN_DOT | SIN_DOT => match last {
                Some(l) if l.base == 'ש' && l.dot.is_none() => l.dot = Some(c),
                _ => bail!("`{word}`: a shin or sin dot off a ש"),
            },
            DAGESH => match last {
                Some(l) if !l.dagesh => l.dagesh = true,
                _ => bail!("`{word}`: a dagesh with no letter of its own"),
            },
            RAFE => match last {
                Some(l) if !l.rafe => l.rafe = true,
                _ => bail!("`{word}`: a rafe with no letter of its own"),
            },
            _ if ID_VOWELS.iter().any(|(v, _)| *v == c) => match last {
                Some(l) if l.vowel.is_none() => l.vowel = Some(c),
                Some(l) if joined && l.vowel2.is_none() => l.vowel2 = Some(c),
                _ => bail!("`{word}`: two vowels on one letter"),
            },
            CGJ => {}
            _ => {
                let (base, last_form) = match FINAL_FORMS.iter().find(|(f, _)| *f == c) {
                    Some((_, base)) => (*base, true),
                    None => (c, false),
                };
                if base != 'ש' && id_letter(base, None).is_none() {
                    bail!("`{word}` has `{c}` ({:04X}), not part of a word", c as u32);
                }
                pieces.push(Piece::Letter(Letter {
                    base,
                    dot: None,
                    dagesh: false,
                    vowel: None,
                    vowel2: None,
                    rafe: false,
                    final_form: last_form,
                }));
            }
        }
    }
    let mut out = String::new();
    for (i, piece) in pieces.iter().enumerate() {
        match piece {
            Piece::Space => out.push('-'),
            Piece::Maqaf => out.push_str("--"),
            Piece::Hyphen => out.push('4'),
            Piece::Letter(l) => {
                let ends_word = !matches!(pieces.get(i + 1), Some(Piece::Letter(_)));
                let has_final = FINAL_FORMS.iter().any(|(_, b)| *b == l.base);
                let letter = id_letter(l.base, l.dot).context("a letter with no id letter")?;
                out.push(letter);
                if l.dagesh {
                    out.push(letter);
                }
                // A letter not in the form its place calls for.
                if has_final && l.final_form != ends_word {
                    out.push('5');
                }
                if let Some(v) = l.vowel {
                    out.push_str(ID_VOWELS.iter().find(|(p, _)| *p == v).unwrap().1);
                }
                if let Some(v) = l.vowel2 {
                    out.push('8');
                    out.push_str(ID_VOWELS.iter().find(|(p, _)| *p == v).unwrap().1);
                }
                if l.rafe {
                    out.push('1');
                }
                if !l.dagesh
                    && l.vowel.is_none()
                    && !l.rafe
                    && !(has_final && l.final_form != ends_word)
                    && let Some(Piece::Letter(next)) = pieces.get(i + 1)
                    && id_letter(next.base, next.dot) == Some(letter)
                {
                    out.push('0');
                }
            }
        }
    }
    if out.is_empty() {
        bail!("`{word}` has no letters");
    }
    Ok(out)
}

/// The pointed word a word id stands for ([`word_id`] backwards), its points
/// in the canonical order.
pub fn word_of_id(id: &str) -> Result<String> {
    let chars: Vec<char> = id.chars().collect();
    let mut pieces: Vec<Piece> = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c == '4' {
            pieces.push(Piece::Hyphen);
            i += 1;
            continue;
        }
        if c == '-' {
            let run = chars[i..].iter().take_while(|&&d| d == '-').count();
            pieces.push(match run {
                1 => Piece::Space,
                2 => Piece::Maqaf,
                _ => bail!("`{id}`: {run} hyphens"),
            });
            i += run;
            continue;
        }
        let (base, dot) =
            hebrew_letter(c).with_context(|| format!("`{id}`: `{c}` is no letter"))?;
        i += 1;
        let dagesh = chars.get(i) == Some(&c);
        if dagesh {
            i += 1;
        }
        let flip = chars.get(i) == Some(&'5');
        if flip {
            i += 1;
        }
        let vowel_at = |i: &mut usize| -> Result<Option<char>> {
            let run: String = chars[*i..]
                .iter()
                .take_while(|d| "aeiou".contains(**d))
                .collect();
            *i += run.chars().count();
            if run.is_empty() {
                return Ok(None);
            }
            Ok(Some(
                ID_VOWELS
                    .iter()
                    .find(|(_, r)| *r == run)
                    .with_context(|| format!("`{id}`: `{run}` is no vowel"))?
                    .0,
            ))
        };
        let vowel = vowel_at(&mut i)?;
        let vowel2 = if vowel.is_some() && chars.get(i) == Some(&'8') {
            i += 1;
            Some(vowel_at(&mut i)?.with_context(|| format!("`{id}`: `8` with no vowel after"))?)
        } else {
            None
        };
        let rafe = chars.get(i) == Some(&'1');
        if rafe {
            i += 1;
        }
        if chars.get(i) == Some(&'0') {
            if dagesh || flip || vowel.is_some() || rafe || chars.get(i + 1) != Some(&c) {
                bail!("`{id}`: `0` only parts a bare letter from the same letter");
            }
            i += 1;
        }
        pieces.push(Piece::Letter(Letter {
            base,
            dot,
            dagesh,
            vowel,
            vowel2,
            rafe,
            final_form: flip,
        }));
    }
    let mut out = String::new();
    for (i, piece) in pieces.iter().enumerate() {
        match piece {
            Piece::Space => out.push(' '),
            Piece::Maqaf => out.push(MAQAF),
            Piece::Hyphen => out.push('-'),
            Piece::Letter(l) => {
                let ends_word = !matches!(pieces.get(i + 1), Some(Piece::Letter(_)));
                // `final_form` holds whether the id flipped the form its place calls for.
                let base = match FINAL_FORMS.iter().find(|(_, b)| *b == l.base) {
                    Some((form, _)) if ends_word != l.final_form => *form,
                    _ => l.base,
                };
                out.push(base);
                // Canonical order: vowel, dagesh, rafe, then the shin/sin dot.
                out.extend(l.vowel);
                if let Some(v) = l.vowel2 {
                    out.push(CGJ);
                    out.push(v);
                }
                if l.dagesh {
                    out.push(DAGESH);
                }
                if l.rafe {
                    out.push(RAFE);
                }
                out.extend(l.dot);
            }
        }
    }
    Ok(out)
}

/// A pointed word as [`word_of_id`] gives it back: its points in canonical
/// order, cantillation and meteg left out. Two spellings with the same id
/// are the same word.
pub fn canonical_word(word: &str) -> Result<String> {
    word_of_id(&word_id(word)?)
}

/// The id an entry must have: its root's ([`root_id`]).
pub fn entry_id(entry: &Entry) -> Result<String> {
    root_id(&entry.root)
}

/// The id a name entry must have: its pointed name's ([`word_id`]).
pub fn name_entry_id(name: &NameEntry) -> Result<String> {
    word_id(&name.name)
}

/// Where an entry's file is, from the lexicon directory, as faults name it.
pub fn entry_file(entry: &Entry) -> String {
    format!("{}.json", entry.id)
}

/// Where an article's JSON text belongs: its id and the lexicon
/// subdirectory it is filed in (`""` for a root entry, [`NAMES_DIR`] for a
/// name). What the harness and the review page name new articles by.
pub fn article_id(text: &str) -> Result<(String, &'static str)> {
    if is_name_entry(text) {
        let name: NameEntry =
            serde_json::from_str(text).context("the name entry does not fit the schema")?;
        Ok((name_entry_id(&name)?, NAMES_DIR))
    } else {
        let entry: Entry =
            serde_json::from_str(text).context("the entry does not fit the schema")?;
        Ok((entry_id(&entry)?, ""))
    }
}

pub(crate) fn is_kebab(s: &str) -> bool {
    !s.is_empty()
        && s.split('-').all(|part| {
            !part.is_empty()
                && part
                    .bytes()
                    .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit())
        })
}

pub(crate) fn is_date(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() == 10
        && b[4] == b'-'
        && b[7] == b'-'
        && b.iter()
            .enumerate()
            .all(|(i, c)| i == 4 || i == 7 || c.is_ascii_digit())
}

/// A root key as the database files roots: consonants, finals folded, a sin
/// kept apart from a bare shin.
fn is_root(s: &str) -> bool {
    is_hebrew(s) && crate::bible::fold_consonants(s) == s
}

fn is_hebrew(s: &str) -> bool {
    s.chars().any(|c| ('\u{05D0}'..='\u{05EA}').contains(&c))
}

/// A root key's letters, each with the marks that follow it (sin is `שׂ`).
fn root_letters(root: &str) -> Vec<String> {
    let mut letters: Vec<String> = Vec::new();
    for c in root.chars() {
        match letters.last_mut() {
            Some(last) if !('\u{05D0}'..='\u{05EA}').contains(&c) => last.push(c),
            _ => letters.push(c.to_string()),
        }
    }
    letters
}

/// Collects every fault with the path to it, so one run reports them all.
struct Checker<'a> {
    /// The text's verses, or `None` to leave citations' verses unchecked.
    verses: Option<&'a HashSet<i64>>,
    sources: HashSet<&'a str>,
    /// The `id`s of the cognates of the entry being checked, with the origin
    /// each goes with, if it names one.
    cognates: HashMap<String, Option<String>>,
    /// The `id`s of the origins of the entry being checked.
    origins: HashSet<String>,
    /// The origin of the word being checked, if it names one.
    word_origin: Option<String>,
    /// The `id`s of the entry's senses, with the index of the word each is in.
    sense_ids: HashMap<String, usize>,
    /// The index of the word being checked.
    word: usize,
    faults: Vec<String>,
    summary: LexiconSummary,
}

/// Which kinds of citation a list accepts.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Accepts {
    Scripture,
    Source,
    Either,
}

impl Checker<'_> {
    fn fault(&mut self, at: &str, what: impl std::fmt::Display) {
        self.faults.push(format!("{at}: {what}"));
    }

    fn text(&mut self, at: &str, field: &str, value: &str) {
        if value.trim().is_empty() {
            self.fault(at, format_args!("`{field}` must not be empty"));
        }
    }

    fn tags(&mut self, at: &str, tags: &[String]) {
        for tag in tags {
            if !is_kebab(tag) {
                self.fault(at, format_args!("tag `{tag}` must be kebab case"));
            }
        }
    }

    fn verse(&mut self, at: &str, reference: &str) -> Option<i64> {
        let Some((book, chapter, verse)) = parse_reference(reference) else {
            self.fault(at, format_args!("unreadable reference `{reference}`"));
            return None;
        };
        let packed = pack_ref(book.into(), chapter.into(), verse.into());
        if self.verses.is_some_and(|verses| !verses.contains(&packed)) {
            self.fault(at, format_args!("`{reference}` is no verse of the text"));
            return None;
        }
        Some(packed)
    }

    fn evidence(&mut self, at: &str, evidence: &[Citation], accepts: Accepts) {
        if evidence.is_empty() {
            self.fault(at, "`evidence` must cite at least one");
        }
        for (i, citation) in evidence.iter().enumerate() {
            let at = format!("{at}.evidence[{i}]");
            self.summary.citations += 1;
            match citation {
                Citation::Scripture(c) => {
                    if accepts == Accepts::Source {
                        self.fault(&at, "must cite a source, not scripture");
                    }
                    let first = self.verse(&at, &c.reference);
                    if let Some(to) = &c.to {
                        let last = self.verse(&at, to);
                        if let (Some(first), Some(last)) = (first, last)
                            && last <= first
                        {
                            self.fault(&at, format_args!("`to` {to} must follow {}", c.reference));
                        }
                    }
                }
                Citation::Source(c) => {
                    if accepts == Accepts::Scripture {
                        self.fault(&at, "must cite scripture only");
                    }
                    if !self.sources.contains(c.source.as_str()) {
                        self.fault(
                            &at,
                            format_args!("source `{}` is not in {SOURCES}", c.source),
                        );
                    }
                    self.text(&at, "locator", &c.locator);
                }
            }
        }
    }

    fn senses(&mut self, at: &str, senses: &[Sense]) {
        for (i, sense) in senses.iter().enumerate() {
            let at = format!("{at}.senses[{i}]");
            self.summary.senses += 1;
            self.text(&at, "gloss", &sense.gloss);
            // Reviewed occurrences of the text name the sense they bear by it.
            if sense.id.is_none() {
                self.fault(&at, "a sense needs an `id`");
            }
            self.text(&at, "definition", &sense.definition);
            self.tags(&at, &sense.tags);
            self.cognate_ids(&at, &sense.cognate_ids);
            for kin in &sense.kin {
                match self.sense_ids.get(kin) {
                    None => self.fault(&at, format_args!("`kin` names no sense `{kin}` of the entry")),
                    Some(&word) if word == self.word => self.fault(
                        &at,
                        format_args!("`kin` `{kin}` is a sense of the same word: kin are a sibling word's senses"),
                    ),
                    Some(_) => {}
                }
            }
            self.evidence(&at, &sense.evidence, Accepts::Scripture);
            self.senses(&at, &sense.senses);
        }
    }

    fn cognate_ids(&mut self, at: &str, ids: &[String]) {
        for id in ids {
            match (self.cognates.get(id), &self.word_origin) {
                (None, _) => {
                    self.fault(at, format_args!("names no cognate `{id}` of the entry"));
                }
                (Some(Some(theirs)), Some(ours)) if theirs != ours => {
                    let what =
                        format!("names cognate `{id}` of origin `{theirs}`, not its own `{ours}`");
                    self.fault(at, what);
                }
                _ => {}
            }
        }
    }

    fn sounds(&mut self, at: &str, root: &str, sounds: &BTreeMap<String, String>) {
        let letters = root_letters(root);
        for (letter, sound) in sounds {
            let Some((_, allowed)) = MERGED_LETTERS.iter().find(|(l, _)| l == letter) else {
                self.fault(at, format_args!("`{letter}` stands for only one sound"));
                continue;
            };
            if !letters.iter().any(|l| l == letter) {
                self.fault(
                    at,
                    format_args!("`{letter}` is no letter of the root `{root}`"),
                );
            }
            if !allowed.contains(&sound.as_str()) {
                self.fault(
                    at,
                    format_args!(
                        "`{letter}` stands for {}, not `{sound}`",
                        allowed.join(" or ")
                    ),
                );
            }
        }
    }

    fn word(&mut self, at: &str, word: &Word) {
        self.summary.words += 1;
        if !is_hebrew(&word.lemma) {
            self.fault(at, format_args!("lemma `{}` must be Hebrew", word.lemma));
        }
        if word.lang == [HEBREW] {
            self.fault(at, "leave `lang` out for a Hebrew word");
        }
        for (i, lang) in word.lang.iter().enumerate() {
            if !WORD_LANGS.contains(&lang.as_str()) && lang != HEBREW {
                self.fault(at, format_args!("unknown language `{lang}`"));
            } else if word.lang[..i].contains(lang) {
                self.fault(at, format_args!("language `{lang}` twice"));
            }
        }
        let hebrew = word.lang.is_empty() || word.lang.iter().any(|l| l == HEBREW);
        let aramaic = word.lang.iter().any(|l| l != HEBREW);
        if let Some(root) = &word.root
            && !is_root(root)
        {
            self.fault(at, format_args!("root `{root}` must be a root key"));
        }
        match &word.origin {
            Some(origin) if !self.origins.contains(origin) => {
                self.fault(at, format_args!("names no origin `{origin}` of the entry"));
            }
            None if !self.origins.is_empty() => {
                self.fault(at, "the entry lists `origins`: name the word's in `origin`");
            }
            _ => {}
        }
        self.cognate_ids(at, &word.cognate_ids);
        self.text(at, "gloss", &word.gloss);
        if word.pos == Pos::Verb {
            if word.stems.is_empty() || !word.senses.is_empty() {
                self.fault(at, "a verb has `stems` and no `senses`");
            }
        } else if word.senses.is_empty() || !word.stems.is_empty() {
            self.fault(at, "a word other than a verb has `senses` and no `stems`");
        }
        let mut seen = HashSet::new();
        for (i, stem) in word.stems.iter().enumerate() {
            let at = format!("{at}.stems[{i}]");
            let name = stem.stem.as_str();
            if !(hebrew && STEMS.contains(&name) || aramaic && ARAMAIC_STEMS.contains(&name)) {
                self.fault(&at, format_args!("unknown stem `{}`", stem.stem));
            }
            if !seen.insert(stem.stem.as_str()) {
                self.fault(&at, format_args!("stem `{}` listed twice", stem.stem));
            }
            self.text(&at, "gloss", &stem.gloss);
            self.cognate_ids(&at, &stem.cognate_ids);
            if stem.senses.is_empty() {
                self.fault(&at, "a stem needs at least one sense");
            }
            self.senses(&at, &stem.senses);
        }
        self.senses(at, &word.senses);
        for (i, greek) in word.greek.iter().enumerate() {
            let at = format!("{at}.greek[{i}]");
            self.text(&at, "lemma", &greek.lemma);
            self.evidence(&at, &greek.evidence, Accepts::Either);
            if greek.relation == GreekRelation::Loan
                && !greek
                    .evidence
                    .iter()
                    .any(|c| matches!(c, Citation::Scripture(_)))
            {
                self.fault(&at, "a loan cites the New Testament verses that use it");
            }
        }
        for (field, related) in [
            ("parallels", &word.usage.parallels),
            ("opposites", &word.usage.opposites),
        ] {
            for (i, related) in related.iter().enumerate() {
                let at = format!("{at}.usage.{field}[{i}]");
                self.text(&at, "lemma", &related.lemma);
                self.evidence(&at, &related.evidence, Accepts::Scripture);
            }
        }
        for (i, phrase) in word.usage.phrases.iter().enumerate() {
            let at = format!("{at}.usage.phrases[{i}]");
            self.text(&at, "phrase", &phrase.phrase);
            self.text(&at, "gloss", &phrase.gloss);
            self.evidence(&at, &phrase.evidence, Accepts::Scripture);
        }
    }

    fn entry(&mut self, entry: &Entry) {
        let at = entry_file(entry);
        self.summary.entries += 1;
        if entry.status == Status::Reviewed {
            self.summary.reviewed += 1;
        }
        match entry_id(entry) {
            Ok(id) if id == entry.id => {}
            Ok(id) => self.fault(
                &at,
                format_args!("`id` must be `{id}`, the transliteration of its root"),
            ),
            Err(error) => self.fault(&at, format_args!("no id: {error:#}")),
        }
        if !is_root(&entry.root) {
            self.fault(
                &at,
                format_args!(
                    "root `{}` must be a root key (consonants, no finals, sin as שׂ, shin bare)",
                    entry.root
                ),
            );
        }
        if !is_date(&entry.updated) {
            self.fault(&at, "`updated` must be YYYY-MM-DD");
        }
        if entry.created.as_ref().is_some_and(|date| !is_date(date)) {
            self.fault(&at, "`created` must be YYYY-MM-DD");
        }
        match (entry.status, &entry.reviewed) {
            (Status::Reviewed, None) => {
                self.fault(
                    &at,
                    "a `reviewed` entry needs its sign-off date in `reviewed`",
                );
            }
            (Status::Draft, Some(_)) => {
                self.fault(&at, "a `draft` entry has no `reviewed` date");
            }
            (_, Some(date)) if !is_date(date) => {
                self.fault(&at, "`reviewed` must be YYYY-MM-DD");
            }
            _ => {}
        }
        self.tags(&at, &entry.tags);
        self.text(&at, "gloss", &entry.gloss);
        self.text(&at, "summary", &entry.summary);
        if entry.words.is_empty() {
            self.fault(&at, "an entry needs at least one word");
        }
        self.origins.clear();
        if entry.origins.len() == 1 {
            self.fault(&at, "list two or more `origins`, or none");
        }
        for (i, origin) in entry.origins.iter().enumerate() {
            let at = format!("{at}.origins[{i}]");
            if !is_kebab(&origin.id) {
                self.fault(&at, "`id` must be kebab case");
            }
            if !self.origins.insert(origin.id.clone()) {
                self.fault(&at, format_args!("origin `{}` listed twice", origin.id));
            }
            self.text(&at, "gloss", &origin.gloss);
            self.sounds(&at, &entry.root, &origin.sounds);
        }
        self.cognates.clear();
        for (i, cognate) in entry.cognates.iter().enumerate() {
            let at = format!("{at}.cognates[{i}]");
            if let Some(id) = &cognate.id {
                if !is_kebab(id) {
                    self.fault(&at, "`id` must be kebab case");
                }
                if self
                    .cognates
                    .insert(id.clone(), cognate.origin.clone())
                    .is_some()
                {
                    self.fault(&at, format_args!("cognate `{id}` listed twice"));
                }
            }
            if let Some(name) = &cognate.origin {
                match entry.origins.iter().find(|o| &o.id == name) {
                    None => {
                        self.fault(&at, format_args!("names no origin `{name}` of the entry"));
                    }
                    Some(origin) => {
                        for (letter, sound) in &cognate.sounds {
                            if let Some(theirs) = origin.sounds.get(letter)
                                && theirs != sound
                            {
                                let what = format!(
                                    "shows {letter} = {sound}, but its origin `{name}` has {letter} = {theirs}"
                                );
                                self.fault(&at, what);
                            }
                        }
                    }
                }
            }
            if !COGNATE_LANGS.contains(&cognate.lang.as_str()) {
                self.fault(&at, format_args!("unknown language `{}`", cognate.lang));
            }
            if LOAN_ONLY_LANGS.contains(&cognate.lang.as_str())
                && cognate.relation != Relation::Loan
            {
                self.fault(
                    &at,
                    format_args!(
                        "`{}` is not a Semitic language: its words can only be loans",
                        cognate.lang
                    ),
                );
            }
            if AFROASIATIC_LANGS.contains(&cognate.lang.as_str())
                && cognate.relation == Relation::Cognate
            {
                self.fault(
                    &at,
                    format_args!(
                        "`{}` is not a Semitic language: its words are a `loan`, \
                         or Afroasiatic kin marked `possible`",
                        cognate.lang
                    ),
                );
            }
            self.text(&at, "form", &cognate.form);
            self.text(&at, "gloss", &cognate.gloss);
            self.sounds(&at, &entry.root, &cognate.sounds);
            // Its own language's dictionary. Scripture's own Aramaic is a word of
            // the entry, not a cognate.
            self.evidence(&at, &cognate.evidence, Accepts::Source);
        }
        self.sense_ids.clear();
        for (i, word) in entry.words.iter().enumerate() {
            let mut ids = Vec::new();
            sense_ids_of(word, &mut ids);
            for id in ids {
                if !is_kebab(id) {
                    self.fault(
                        &format!("{at}.words[{i}]"),
                        format_args!("sense `id` `{id}` must be kebab case"),
                    );
                }
                if self.sense_ids.insert(id.to_string(), i).is_some() {
                    self.fault(
                        &format!("{at}.words[{i}]"),
                        format_args!("sense `id` `{id}` is used twice"),
                    );
                }
            }
        }
        for (i, word) in entry.words.iter().enumerate() {
            self.word = i;
            self.word_origin = word.origin.clone();
            self.word(&format!("{at}.words[{i}]"), word);
        }
        self.word_origin = None;
        for (i, doctrine) in entry.doctrine.iter().enumerate() {
            let at = format!("{at}.doctrine[{i}]");
            if !is_kebab(&doctrine.topic) {
                self.fault(&at, "`topic` must be kebab case");
            }
            self.text(&at, "statement", &doctrine.statement);
            self.evidence(&at, &doctrine.evidence, Accepts::Scripture);
        }
    }

    fn status(&mut self, at: &str, status: Status, reviewed: &Option<String>, updated: &str) {
        if !is_date(updated) {
            self.fault(at, "`updated` must be YYYY-MM-DD");
        }
        match (status, reviewed) {
            (Status::Reviewed, None) => {
                self.fault(
                    at,
                    "a `reviewed` entry needs its sign-off date in `reviewed`",
                );
            }
            (Status::Draft, Some(_)) => self.fault(at, "a `draft` entry has no `reviewed` date"),
            (_, Some(date)) if !is_date(date) => self.fault(at, "`reviewed` must be YYYY-MM-DD"),
            _ => {}
        }
    }

    /// A name entry, against the root entries it links back to and, where
    /// they are at hand, the people records it names.
    fn name(
        &mut self,
        name: &NameEntry,
        entries: &[Entry],
        people: Option<&HashMap<String, (i64, String, String)>>,
        registered_forms: &HashSet<(i64, String)>,
    ) {
        let at = format!("{NAMES_DIR}/{}.json", name.id);
        self.summary.names += 1;
        match name_entry_id(name) {
            Ok(id) if id == name.id => {}
            Ok(id) => self.fault(
                &at,
                format_args!("`id` must be `{id}`, the transliteration of its name"),
            ),
            Err(error) => self.fault(&at, format_args!("no id: {error:#}")),
        }
        if !is_hebrew(&name.name) {
            self.fault(&at, format_args!("name `{}` must be Hebrew", name.name));
        }
        self.text(&at, "english", &name.english);
        if let Some(lang) = &name.lang
            && !WORD_LANGS.contains(&lang.as_str())
        {
            self.fault(&at, format_args!("unknown language `{lang}`"));
        }
        // A draft can record a real name and its bearers before etymology is
        // established. Empty `root` and `entry` are the explicit unknown-
        // etymology marker. Do not allow partial links or inherited root
        // metadata in that form.
        let unassigned =
            name.status == Status::Draft && name.root.is_empty() && name.entry.is_empty();
        if unassigned {
            if !name.additional_roots.is_empty()
                || name.word.is_some()
                || !name.cognate_ids.is_empty()
            {
                self.fault(&at, "an unassigned name draft cannot contain root links");
            }
        } else {
            if !is_root(&name.root) {
                self.fault(&at, format_args!("root `{}` must be a root key", name.root));
            }
            let mut roots = HashSet::from([name.root.as_str()]);
            for root in &name.additional_roots {
                if !is_root(root) {
                    self.fault(
                        &at,
                        format_args!("additional root `{root}` must be a root key"),
                    );
                }
                if !roots.insert(root) {
                    self.fault(&at, format_args!("root `{root}` listed twice"));
                }
            }
        }
        self.status(&at, name.status, &name.reviewed, &name.updated);
        if name.created.as_ref().is_some_and(|date| !is_date(date)) {
            self.fault(&at, "`created` must be YYYY-MM-DD");
        }
        self.text(&at, "gloss", &name.gloss);
        self.text(&at, "summary", &name.summary);
        if unassigned {
            // There is no root entry to cross-check until the etymology is
            // researched. The name, bearer and evidence checks still apply.
        } else {
            match entries.iter().find(|e| e.id == name.entry) {
                None => self.fault(
                    &at,
                    format_args!("`entry` names no root entry `{}`", name.entry),
                ),
                Some(entry) => {
                    let roots_match = entry.root == name.root
                        || entry
                            .words
                            .iter()
                            .any(|w| w.root.as_deref() == Some(&name.root));
                    if !roots_match {
                        self.fault(
                            &at,
                            format_args!(
                                "root `{}` is not the root of entry `{}`",
                                name.root, entry.id
                            ),
                        );
                    }
                    if let Some(word) = &name.word
                        && !entry.words.iter().any(|w| &w.lemma == word)
                    {
                        self.fault(
                            &at,
                            format_args!("`word` `{word}` is no word of `{}`", entry.id),
                        );
                    }
                    for id in &name.cognate_ids {
                        if !entry.cognates.iter().any(|c| c.id.as_deref() == Some(id)) {
                            self.fault(
                                &at,
                                format_args!("names no cognate `{id}` of `{}`", entry.id),
                            );
                        }
                    }
                }
            }
        }
        if name.people.is_empty() {
            self.fault(&at, "`people` must name at least one");
        }
        let mut seen = HashSet::new();
        for key in &name.people {
            if !seen.insert(key) {
                self.fault(&at, format_args!("`{key}` listed twice"));
            }
            if !key.contains('@') {
                self.fault(&at, format_args!("`{key}` is no TIPNR key (`Name@Ref`)"));
            } else if let Some(people) = people {
                match people.get(key) {
                    None => self.fault(&at, format_args!("`{key}` is the key of no named record")),
                    // A month, a title or another thing may also have a registered alternate name.
                    Some((entity_id, kind, category))
                        if kind != "person"
                            && kind != "place"
                            && !matches!(category.as_str(), "God" | "False god" | "Angel")
                            && !(matches!(category.as_str(), "Title" | "Time" | "Other")
                                && (key.split_once('@').is_some_and(|(id, _)| id == name.id)
                                    || registered_forms
                                        .contains(&(*entity_id, name.id.clone()))))
                            && !(kind == "other"
                                && matches!(category.as_str(), "Group" | "Other" | "Star")
                                && key.split_once('@').is_some_and(|(id, _)| id == name.id)) =>
                    {
                        self.fault(&at, format_args!("`{key}` is no bearer of this name"));
                    }
                    Some(_) => {}
                }
            }
        }
        self.evidence(&at, &name.evidence, Accepts::Either);
    }
}

/// Check the lexicon against the text's `verses` and, where `src_texts` is
/// given, the copies of its sources kept there. Fails listing every fault.
pub fn check_lexicon(
    lexicon: &Lexicon,
    verses: &HashSet<i64>,
    src_texts: Option<&Path>,
    people: Option<&HashMap<String, (i64, String, String)>>,
) -> Result<LexiconSummary> {
    check_lexicon_with_registered_forms(lexicon, Some(verses), src_texts, people, &HashSet::new())
}

/// Validate against the runtime verses and registered spellings of titles and months.
pub fn check_runtime_lexicon(
    db: &Connection,
    lexicon: &Lexicon,
    src_texts: &Path,
    people: &HashMap<String, (i64, String, String)>,
) -> Result<LexiconSummary> {
    let mut query = db.prepare(
        "SELECT entity_id, hebrew FROM name_form JOIN name_entity USING(entity_id)
         WHERE category IN ('Title', 'Time', 'Other')",
    )?;
    let mut forms = HashSet::new();
    for row in query.query_map([], |r| Ok((r.get::<_, i64>(0)?, r.get::<_, String>(1)?)))? {
        let (entity_id, spelling) = row?;
        if let Ok(id) = word_id(&spelling) {
            forms.insert((entity_id, id));
        }
    }
    check_lexicon_with_registered_forms(
        lexicon,
        Some(&verses_of(db)?),
        Some(src_texts),
        Some(people),
        &forms,
    )
}

fn check_lexicon_with_registered_forms(
    lexicon: &Lexicon,
    verses: Option<&HashSet<i64>>,
    src_texts: Option<&Path>,
    people: Option<&HashMap<String, (i64, String, String)>>,
    registered_forms: &HashSet<(i64, String)>,
) -> Result<LexiconSummary> {
    let mut checker = Checker {
        verses,
        sources: HashSet::new(),
        cognates: HashMap::new(),
        word_origin: None,
        origins: HashSet::new(),
        sense_ids: HashMap::new(),
        word: 0,
        faults: Vec::new(),
        summary: LexiconSummary::default(),
    };
    let mut ids = HashSet::new();
    for source in &lexicon.sources {
        let at = format!("{SOURCES} `{}`", source.id);
        if !is_kebab(&source.id) {
            checker.fault(&at, "`id` must be kebab case");
        }
        if !ids.insert(source.id.as_str()) {
            checker.fault(&at, "listed twice");
        }
        checker.text(&at, "citation", &source.citation);
        checker.text(&at, "licence", &source.licence);
        if let Some(src_texts) = src_texts
            && !source.local.is_empty()
            && !src_texts.join(&source.local).exists()
        {
            checker.fault(&at, format_args!("no copy at src_texts/{}", source.local));
        }
    }
    checker.sources = ids;
    let mut roots: HashMap<&str, &str> = HashMap::new();
    let mut bdb_keys: HashMap<&str, &str> = HashMap::new();
    for entry in &lexicon.entries {
        if let Some(other) = roots.insert(entry.root.as_str(), &entry.id) {
            checker.fault(
                &entry_file(entry),
                format_args!(
                    "root `{}` also has `{other}`: one root, one entry, so merge them",
                    entry.root
                ),
            );
        }
        checker.entry(entry);
        for key in entry.words.iter().flat_map(|w| &w.bdb) {
            if let Some(other) = bdb_keys.insert(key, &entry.id) {
                checker.fault(
                    &format!("{}.json", entry.id),
                    format_args!("BDB key `{key}` is also in `{other}`"),
                );
            }
        }
    }
    // One article per person per name: two workers drafting the same bearer's
    // name split its occurrences between them. A person may bear two names
    // (Abram, Abraham), or two names of one spelling (Shomer שֹׁמֵר and Shemer
    // שֶׁמֶר, 1Ch 7:32, 34). Each language has its own pointed name articles.
    let mut bearers = HashMap::new();
    let mut name_ids = HashSet::new();
    for name in &lexicon.names {
        if !name_ids.insert(name.id.as_str()) {
            checker.fault(&format!("{NAMES_DIR}/{}.json", name.id), "id used twice");
        }
        let pointed = crate::normalize_surface(&name.name);
        for key in &name.people {
            let bearer = (name.lang.as_deref(), pointed.clone(), key);
            if let Some(other) = bearers.insert(bearer, &name.id) {
                checker.fault(
                    &format!("{NAMES_DIR}/{}.json", name.id),
                    format_args!("`{key}` already bears this name in `{other}`: merge the two"),
                );
            }
        }
        checker.name(name, &lexicon.entries, people, registered_forms);
        for key in &name.bdb {
            if let Some(other) = bdb_keys.insert(key, &name.id) {
                checker.fault(
                    &format!("{NAMES_DIR}/{}.json", name.id),
                    format_args!("BDB key `{key}` is also in `{other}`"),
                );
            }
        }
    }
    if !checker.faults.is_empty() {
        bail!(
            "the lexicon has {} faults:\n  {}",
            checker.faults.len(),
            checker.faults.join("\n  ")
        );
    }
    Ok(checker.summary)
}

/// `db check-lexicon`: read and check the lexicon in `dir` against the text
/// of the runtime database at `db`.
pub fn check_lexicon_dir(dir: &Path, db: &Path, src_texts: &Path) -> Result<LexiconSummary> {
    let lexicon = read_lexicon(dir)?;
    let db = Connection::open(db).with_context(|| format!("opening {}", db.display()))?;
    let people = people_records(&db)?;
    let summary = check_runtime_lexicon(&db, &lexicon, src_texts, &people)?;
    let unknown = unknown_bdb_keys(&db, "", &lexicon)?;
    if !unknown.is_empty() {
        bail!(
            "the lexicon has {} faults:\n  {}",
            unknown.len(),
            unknown.join("\n  ")
        );
    }
    Ok(summary)
}

/// Where cognates show which older sound stands behind a merged letter of an
/// entry's root, the senses that go with each sound: one line per sense.
#[derive(Debug, PartialEq, Eq)]
pub struct SoundSplit {
    pub entry: String,
    pub root: String,
    pub letter: String,
    /// Each sound the entry's senses show behind `letter`, with the senses
    /// (`lemma stem: gloss`) that go with it.
    pub sounds: BTreeMap<String, Vec<String>>,
}

/// Every entry's sounds behind each merged letter of its root, as its words,
/// stems and senses name them through `cognate_ids` (a sense inherits its
/// word's and stem's). An entry with two sounds behind one letter is a split.
pub fn sound_splits(lexicon: &Lexicon) -> Vec<SoundSplit> {
    fn walk<'a>(
        label: &str,
        senses: &'a [Sense],
        inherited: &[&'a str],
        out: &mut Vec<(String, Vec<&'a str>)>,
    ) {
        for sense in senses {
            let mut ids = inherited.to_vec();
            ids.extend(sense.cognate_ids.iter().map(String::as_str));
            out.push((format!("{label}: {}", sense.gloss), ids.clone()));
            walk(label, &sense.senses, &ids, out);
        }
    }
    let mut splits = Vec::new();
    for entry in &lexicon.entries {
        let sounds_of: BTreeMap<&str, &BTreeMap<String, String>> = entry
            .cognates
            .iter()
            .filter_map(|c| Some((c.id.as_deref()?, &c.sounds)))
            .collect();
        let mut senses = Vec::new();
        for word in &entry.words {
            let ids: Vec<&str> = word.cognate_ids.iter().map(String::as_str).collect();
            walk(&word.lemma, &word.senses, &ids, &mut senses);
            for stem in &word.stems {
                let mut ids = ids.clone();
                ids.extend(stem.cognate_ids.iter().map(String::as_str));
                walk(
                    &format!("{} {}", word.lemma, stem.stem),
                    &stem.senses,
                    &ids,
                    &mut senses,
                );
            }
        }
        let mut by_letter: BTreeMap<String, BTreeMap<String, Vec<String>>> = BTreeMap::new();
        for (label, ids) in &senses {
            let mut seen = BTreeSet::new();
            for sounds in ids.iter().filter_map(|id| sounds_of.get(id)) {
                for (letter, sound) in sounds.iter() {
                    if seen.insert((letter, sound)) {
                        by_letter
                            .entry(letter.clone())
                            .or_default()
                            .entry(sound.clone())
                            .or_default()
                            .push(label.clone());
                    }
                }
            }
        }
        for (letter, sounds) in by_letter {
            splits.push(SoundSplit {
                entry: entry.id.clone(),
                root: entry.root.clone(),
                letter,
                sounds,
            });
        }
    }
    splits
}

/// [`sound_splits`] as Markdown, grouped by letter: the splits first, then the
/// entries whose senses all show one sound.
pub fn sound_splits_report(lexicon: &Lexicon) -> String {
    use std::fmt::Write;
    let splits = sound_splits(lexicon);
    let mut out = String::new();
    for (letter, sounds) in MERGED_LETTERS {
        let here: Vec<_> = splits.iter().filter(|s| s.letter == *letter).collect();
        if here.is_empty() {
            continue;
        }
        let _ = writeln!(out, "## {letter} ({})\n", sounds.join(" / "));
        let (split, single): (Vec<&SoundSplit>, Vec<&SoundSplit>) =
            here.iter().copied().partition(|s| s.sounds.len() > 1);
        for s in split.iter().chain(&single) {
            let kind = if s.sounds.len() > 1 {
                "split"
            } else {
                "one sound"
            };
            let _ = writeln!(out, "- **{}** `{}` ({kind})", s.root, s.entry);
            for (sound, senses) in &s.sounds {
                let _ = writeln!(out, "  - {sound}: {}", senses.join("; "));
            }
        }
        out.push('\n');
    }
    if out.is_empty() {
        out.push_str("No entry yet names the sound behind a merged letter.\n");
    }
    out
}

/// Every sense `id` of a word, in its stems and nested senses.
fn sense_ids_of<'a>(word: &'a Word, out: &mut Vec<&'a str>) {
    fn walk<'a>(senses: &'a [Sense], out: &mut Vec<&'a str>) {
        for sense in senses {
            out.extend(sense.id.as_deref());
            walk(&sense.senses, out);
        }
    }
    walk(&word.senses, out);
    for stem in &word.stems {
        walk(&stem.senses, out);
    }
}

/// Every sense of a word, in its stems and nested senses, with the cognate
/// ids each inherits from its word and stem, and a label (`lemma stem: gloss`).
fn senses_of(word: &Word) -> Vec<(String, &Sense, Vec<&str>)> {
    fn walk<'a>(
        label: &str,
        senses: &'a [Sense],
        inherited: &[&'a str],
        out: &mut Vec<(String, &'a Sense, Vec<&'a str>)>,
    ) {
        for sense in senses {
            let mut ids = inherited.to_vec();
            ids.extend(sense.cognate_ids.iter().map(String::as_str));
            out.push((format!("{label}: {}", sense.gloss), sense, ids.clone()));
            walk(label, &sense.senses, &ids, out);
        }
    }
    let mut out = Vec::new();
    let ids: Vec<&str> = word.cognate_ids.iter().map(String::as_str).collect();
    walk(&word.lemma, &word.senses, &ids, &mut out);
    for stem in &word.stems {
        let mut ids = ids.clone();
        ids.extend(stem.cognate_ids.iter().map(String::as_str));
        walk(
            &format!("{} {}", word.lemma, stem.stem),
            &stem.senses,
            &ids,
            &mut out,
        );
    }
    out
}

/// A cognate language's name, by the schema's code.
pub fn language_name(code: &str) -> &str {
    match code {
        "akk" => "Akkadian",
        "uga" => "Ugaritic",
        "phn" => "Phoenician",
        "arc" => "Aramaic",
        "syc" => "Syriac",
        "ar" => "Arabic",
        "gez" => "Ge'ez",
        "sem" => "Semitic",
        "grc" => "Greek",
        "egy" => "Egyptian",
        other => other,
    }
}

/// Whether two root keys are one root, the weak ו and י aside (the
/// morphology may spell a hollow root בוא where BDB has ביא).
fn same_root(a: &str, b: &str) -> bool {
    let strong = |s: &str| -> String {
        crate::data_support::bare_letters(s)
            .chars()
            .filter(|c| *c != 'ו' && *c != 'י')
            .collect()
    };
    strong(a) == strong(b)
}

/// The Old Testament tokens of BDB `key`, as `db lexicon-brief` counts them:
/// leaving out tokens filed under it by spelling whose own analysis is a verb
/// of another root BDB has verbs for. A prefixed particle's tokens include the
/// words it is prefixed to (`word_proclitic`). `schema` prefixes the runtime
/// database's tables (`"data."` through a `Bible`, `""` opened directly).
pub fn bdb_tokens(db: &Connection, schema: &str, key: &str, root: &str) -> rusqlite::Result<usize> {
    bdb_tokens_in(db, schema, key, root, 0..NT_START)
}

/// The packed first verse of the New Testament, where Hebrew uses end.
const NT_START: i64 = 40 << 16;

/// [`bdb_tokens`] counted over the packed verses `refs` only.
fn bdb_tokens_in(
    db: &Connection,
    schema: &str,
    key: &str,
    root: &str,
    refs: std::ops::Range<i64>,
) -> rusqlite::Result<usize> {
    let mut stmt = db.prepare_cached(&format!(
        "SELECT coalesce(i.root, ''), coalesce(c.part_of_speech = 'Verb', 0), count(*) \
         FROM {schema}surface_entry se \
         JOIN {schema}word w ON w.surface_id = se.surface_id \
         LEFT JOIN {schema}word_info i ON i.info_id = w.info_id \
         LEFT JOIN {schema}morph_cell c ON c.cell_id = i.cell_id \
         WHERE se.key = ?1 AND w.ref >= ?2 AND w.ref < ?3 GROUP BY 1, 2"
    ))?;
    let rows: Vec<(String, bool, usize)> = stmt
        .query_map(rusqlite::params![key, refs.start, refs.end], |r| {
            Ok((r.get(0)?, r.get(1)?, r.get::<_, i64>(2)? as usize))
        })?
        .collect::<rusqlite::Result<_>>()?;
    let mut verb_root = db.prepare_cached(&format!(
        "SELECT EXISTS(SELECT 1 FROM {schema}lexicon_entry WHERE root = ?1 AND pos LIKE 'vb%')"
    ))?;
    let mut total = 0;
    for (analysed, verb, n) in rows {
        let elsewhere = verb
            && !same_root(&analysed, root)
            && verb_root.query_row([&analysed], |r| r.get::<_, bool>(0))?;
        if !elsewhere {
            total += n;
        }
    }
    // A prefixed particle (the בְּ of בַּיּוֹם) is a use of its own, which the
    // word it joins is not, so the filter above does not apply. Databases built
    // before `word_proclitic` count the free forms only.
    let has_proclitics: bool = db.query_row(
        &format!(
            "SELECT EXISTS(SELECT 1 FROM {schema}sqlite_master \
             WHERE type = 'table' AND name = 'word_proclitic')"
        ),
        [],
        |r| r.get(0),
    )?;
    if has_proclitics {
        let mut stmt = db.prepare_cached(&format!(
            "SELECT count(*) FROM {schema}word_proclitic WHERE key = ?1 AND ref >= ?2 AND ref < ?3"
        ))?;
        total += stmt.query_row(rusqlite::params![key, refs.start, refs.end], |r| {
            r.get::<_, i64>(0)
        })? as usize;
    }
    Ok(total)
}

/// The `bdb` keys the lexicon's words name that the runtime database has no
/// entry for, as `entry: key`.
pub fn unknown_bdb_keys(db: &Connection, schema: &str, lexicon: &Lexicon) -> Result<Vec<String>> {
    let mut stmt = db.prepare(&format!(
        "SELECT EXISTS(SELECT 1 FROM {schema}lexicon_entry WHERE key = ?1)"
    ))?;
    let mut unknown = Vec::new();
    for entry in &lexicon.entries {
        for word in &entry.words {
            for key in &word.bdb {
                if !stmt.query_row([key], |r| r.get::<_, bool>(0))? {
                    unknown.push(format!(
                        "{}: {} names no BDB key `{key}`",
                        entry.id, word.lemma
                    ));
                }
            }
        }
    }
    for name in &lexicon.names {
        for key in &name.bdb {
            if !stmt.query_row([key], |r| r.get::<_, bool>(0))? {
                unknown.push(format!(
                    "{}: {} names no BDB key `{key}`",
                    name.id, name.name
                ));
            }
        }
    }
    Ok(unknown)
}

/// A sibling word's sense that shares a sense of the word (`Sense::kin`).
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct KinSupport {
    /// The sibling's sense, `lemma stem: gloss`.
    pub sense: String,
    /// The sibling word's uses in scripture, where its `bdb` keys count them.
    pub uses: Option<usize>,
    /// Verses its sense cites, and how many of them fix the meaning.
    pub cited: usize,
    pub defining: usize,
    /// Cognates sharing its meaning (`cognate`, or a loan into Hebrew).
    pub cognates: usize,
}

/// The cognate evidence for a word or one of its senses, counted.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize)]
pub struct CognateCount {
    /// The cognates it names (through `cognate_ids`, its own or inherited)
    /// that share its meaning: `cognate`, or a loan into Hebrew. Each as
    /// `Language form`.
    pub sharing: Vec<String>,
    /// How many languages those come from.
    pub sharing_languages: usize,
    /// The root's other Semitic cognates when neither the word nor its kin
    /// names a cognate sharing its meaning. Cognates of another older root
    /// in the same Hebrew spelling do not count against a supported word.
    pub differing: Vec<String>,
    pub differing_languages: usize,
    /// Cognates it names only as `possible`.
    pub possible: Vec<String>,
    /// Languages sharing its meaning less twice those with another meaning:
    /// opposing evidence weighs double.
    pub balance: i64,
}

/// The evidence for one sense of a word, counted.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct SenseSupport {
    /// `lemma stem: gloss`.
    pub sense: String,
    /// Verses it cites, and how many of them fix its meaning.
    pub cited: usize,
    pub defining: usize,
    pub cognates: CognateCount,
    /// Sibling words' senses sharing its meaning.
    pub kin: Vec<KinSupport>,
}

/// The evidence for one word of an entry, counted.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize)]
pub struct WordSupport {
    pub lemma: String,
    /// The word's languages, as [`Word::lang`]: empty for Hebrew.
    pub lang: Vec<String>,
    /// Its uses in scripture: the Old Testament tokens of its `bdb` keys.
    /// `None` when it names none.
    pub uses: Option<usize>,
    /// The verses its senses cite, and how many of them fix a meaning
    /// (`role: defining`).
    pub cited: usize,
    pub defining: usize,
    /// Across its senses: the cognates sharing any sense's meaning, and those
    /// with a meaning other than every sense's.
    pub cognates: CognateCount,
    /// Its senses' kin, each once.
    pub kin: Vec<KinSupport>,
    pub senses: Vec<SenseSupport>,
}

/// The entry's evidence for each of its words and their senses. `uses`
/// counts a word's uses in scripture from its `bdb` keys (see `bdb_tokens`);
/// it returns `None` when they cannot be counted.
pub fn entry_support(entry: &Entry, uses: &dyn Fn(&Word) -> Option<usize>) -> Vec<WordSupport> {
    let by_cognate_id: HashMap<&str, &Cognate> = entry
        .cognates
        .iter()
        .filter_map(|c| Some((c.id.as_deref()?, c)))
        .collect();
    // A loan into Greek is scripture's use, not a cognate's.
    let shares = |c: &Cognate| match c.relation {
        Relation::Cognate => true,
        Relation::Loan => c.lang != "grc",
        Relation::Possible => false,
    };
    let verses = |senses: &[&Sense]| {
        let mut cited = BTreeSet::new();
        let mut defining = BTreeSet::new();
        for sense in senses {
            for citation in &sense.evidence {
                if let Citation::Scripture(c) = citation {
                    cited.insert(c.reference.as_str());
                    if c.role == Role::Defining {
                        defining.insert(c.reference.as_str());
                    }
                }
            }
        }
        (cited.len(), defining.len())
    };
    // Count the cognates `own` names, and the root's cognates that count
    // against them. `named` is every cognate that goes with the meaning (its
    // own and its kin's). Where none of them shares it, cognates show no
    // connection to the root, and each of the root's other cognates counts
    // against it. Where one does, cognates assigned to another word or to
    // another older root in the same spelling do not weaken its support.
    let count = |own: &BTreeSet<&str>, named: &BTreeSet<&str>| {
        let mut out = CognateCount::default();
        let mut sharing = BTreeSet::new();
        let mut differing = BTreeSet::new();
        for c in own.iter().filter_map(|id| by_cognate_id.get(id)) {
            let name = format!("{} {}", language_name(&c.lang), c.form);
            if shares(c) {
                sharing.insert(c.lang.as_str());
                out.sharing.push(name);
            } else if c.relation == Relation::Possible {
                out.possible.push(name);
            }
        }
        let connected = named
            .iter()
            .filter_map(|id| by_cognate_id.get(id))
            .any(|c| shares(c));
        if !connected {
            for c in &entry.cognates {
                let is_named = c.id.as_deref().is_some_and(|id| named.contains(id));
                if c.relation == Relation::Cognate
                    && !LOAN_ONLY_LANGS.contains(&c.lang.as_str())
                    && !is_named
                {
                    differing.insert(c.lang.as_str());
                    out.differing.push(format!(
                        "{} {} ({})",
                        language_name(&c.lang),
                        c.form,
                        c.gloss
                    ));
                }
            }
        }
        out.sharing_languages = sharing.len();
        out.differing_languages = differing.len();
        // Opposing evidence weighs double.
        out.balance = sharing.len() as i64 - 2 * differing.len() as i64;
        out
    };
    let words: Vec<Vec<(String, &Sense, Vec<&str>)>> = entry.words.iter().map(senses_of).collect();
    let mut by_id: HashMap<&str, (usize, &str, &Sense, &[&str])> = HashMap::new();
    for (w, senses) in words.iter().enumerate() {
        for (label, sense, ids) in senses {
            if let Some(id) = &sense.id {
                by_id.insert(id.as_str(), (w, label.as_str(), *sense, ids.as_slice()));
            }
        }
    }
    entry
        .words
        .iter()
        .zip(&words)
        .map(|(word, senses)| {
            let mut sense_supports = Vec::new();
            let mut sense_named = Vec::new();
            let mut all_own = BTreeSet::new();
            let mut all_kin: Vec<KinSupport> = Vec::new();
            for (label, sense, ids) in senses {
                let own: BTreeSet<&str> = ids.iter().copied().collect();
                let mut named = own.clone();
                let mut kin = Vec::new();
                for id in &sense.kin {
                    let Some(&(w, kin_label, kin_sense, kin_ids)) = by_id.get(id.as_str()) else {
                        continue;
                    };
                    named.extend(kin_ids.iter().copied());
                    let (cited, defining) = verses(&[kin_sense]);
                    let kin_ids: BTreeSet<&str> = kin_ids.iter().copied().collect();
                    kin.push(KinSupport {
                        sense: kin_label.to_string(),
                        uses: uses(&entry.words[w]),
                        cited,
                        defining,
                        cognates: kin_ids
                            .iter()
                            .filter_map(|id| by_cognate_id.get(id))
                            .filter(|c| shares(c))
                            .count(),
                    });
                }
                let (cited, defining) = verses(&[*sense]);
                sense_supports.push(SenseSupport {
                    sense: label.clone(),
                    cited,
                    defining,
                    cognates: count(&own, &named),
                    kin: kin.clone(),
                });
                all_own.extend(own);
                for k in kin {
                    if !all_kin.iter().any(|seen| seen.sense == k.sense) {
                        all_kin.push(k);
                    }
                }
                sense_named.push(named);
            }
            // The word goes with every cognate any of its senses goes with.
            let all_named: BTreeSet<&str> = sense_named.into_iter().flatten().collect();
            let cognates = count(&all_own, &all_named);
            let all_senses: Vec<&Sense> = senses.iter().map(|(_, s, _)| *s).collect();
            let (cited, defining) = verses(&all_senses);
            WordSupport {
                lemma: word.lemma.clone(),
                lang: word.lang.clone(),
                uses: uses(word),
                cited,
                defining,
                cognates,
                kin: all_kin,
                senses: sense_supports,
            }
        })
        .collect()
}

/// The `uses` for `entry_support` from the runtime database: the tokens of a
/// word's `bdb` keys, `None` when it names none.
pub fn bdb_uses<'a>(
    db: &'a Connection,
    schema: &'a str,
    entry: &'a Entry,
) -> impl Fn(&Word) -> Option<usize> + 'a {
    move |word: &Word| {
        if word.bdb.is_empty() {
            return None;
        }
        let root = word.root.as_deref().unwrap_or(&entry.root);
        word.bdb
            .iter()
            .map(|key| bdb_tokens(db, schema, key, root).ok())
            .sum()
    }
}

/// `db lexicon-support`: each entry's words, and where their senses differ,
/// their senses, with the evidence counted; and the cognates no word names.
pub fn support_report(lexicon: &Lexicon, db: &Connection, schema: &str) -> String {
    use std::fmt::Write;
    fn listed(items: &[String], languages: usize) -> String {
        if items.is_empty() {
            return "0".to_string();
        }
        format!(
            "{} in {languages} language{}: {}",
            items.len(),
            if languages == 1 { "" } else { "s" },
            items.join(", ")
        )
    }
    fn kin(kin: &[KinSupport]) -> String {
        if kin.is_empty() {
            return "–".to_string();
        }
        kin.iter()
            .map(|k| {
                format!(
                    "{} ({} uses, {} cited ({} defining), {} cognates)",
                    k.sense,
                    k.uses.map_or("–".to_string(), |n| n.to_string()),
                    k.cited,
                    k.defining,
                    k.cognates
                )
            })
            .collect::<Vec<_>>()
            .join("; ")
    }
    let row = |out: &mut String,
               name: &str,
               uses: &str,
               cited: usize,
               defining: usize,
               c: &CognateCount,
               k: &[KinSupport]| {
        let possible = if c.possible.is_empty() {
            "0".to_string()
        } else {
            format!("{}: {}", c.possible.len(), c.possible.join(", "))
        };
        let _ = writeln!(
            out,
            "| {name} | {uses} | {cited} ({defining}) | {} | {} | {} | {possible} | {} |",
            listed(&c.sharing, c.sharing_languages),
            listed(&c.differing, c.differing_languages),
            c.balance,
            kin(k)
        );
    };
    let mut out = String::new();
    out.push_str(
        "Uses: the word's Old Testament tokens (its `bdb` keys). Balance: languages \
         with cognates sharing the meaning, less twice the languages with cognates \
         against it (opposing evidence weighs double). Against a word with no \
         cognate of its own (nor its kin's) count the root's other cognates. \
         Cognates assigned to another older root do not count against a word \
         with its own support. Its senses are listed under it where they differ.\n\n",
    );
    for entry in &lexicon.entries {
        let _ = writeln!(out, "## {} `{}`\n", entry.root, entry.id);
        let _ = writeln!(
            out,
            "| Word | Uses | Verses cited (defining) | Cognates sharing its meaning | Cognates against it | Balance | Possible | Kin senses |"
        );
        let _ = writeln!(out, "|---|---|---|---|---|---|---|---|");
        let uses = bdb_uses(db, schema, entry);
        for s in entry_support(entry, &uses) {
            let lang = if s.lang.is_empty() {
                String::new()
            } else {
                format!(" ({})", s.lang.join(", "))
            };
            let n = s.uses.map_or("–".to_string(), |n| n.to_string());
            row(
                &mut out,
                &format!("**{}**{lang}", s.lemma),
                &n,
                s.cited,
                s.defining,
                &s.cognates,
                &s.kin,
            );
            let differ = s
                .senses
                .windows(2)
                .any(|w| w[0].cognates != w[1].cognates || w[0].kin != w[1].kin);
            if differ {
                for sense in &s.senses {
                    let gloss = sense
                        .sense
                        .rsplit_once(": ")
                        .map_or(sense.sense.as_str(), |(_, gloss)| gloss);
                    let stem = sense
                        .sense
                        .strip_prefix(&s.lemma)
                        .and_then(|rest| rest.split_once(':'))
                        .map(|(stem, _)| stem.trim())
                        .filter(|stem| !stem.is_empty())
                        .map(|stem| format!("{stem}: "))
                        .unwrap_or_default();
                    row(
                        &mut out,
                        &format!("↳ {stem}{gloss}"),
                        "",
                        sense.cited,
                        sense.defining,
                        &sense.cognates,
                        &sense.kin,
                    );
                }
            }
        }
        let named: BTreeSet<&str> = entry
            .words
            .iter()
            .flat_map(|w| {
                senses_of(w)
                    .into_iter()
                    .flat_map(|(_, _, ids)| ids)
                    .collect::<Vec<_>>()
            })
            .chain(entry.words.iter().flat_map(|w| {
                w.cognate_ids
                    .iter()
                    .chain(w.stems.iter().flat_map(|s| &s.cognate_ids))
                    .map(String::as_str)
            }))
            // A name formed from the root names the cognates its meaning rests on.
            .chain(
                lexicon
                    .names
                    .iter()
                    .filter(|n| n.entry == entry.id)
                    .flat_map(|n| n.cognate_ids.iter().map(String::as_str)),
            )
            .collect();
        let unnamed: Vec<String> = entry
            .cognates
            .iter()
            .filter(|c| c.id.as_deref().is_none_or(|id| !named.contains(id)))
            .map(|c| format!("{} {}", language_name(&c.lang), c.form))
            .collect();
        if !unnamed.is_empty() {
            let _ = writeln!(
                out,
                "\nCognates no word names (give them an `id` and name them in `cognate_ids`): {}",
                unnamed.join(", ")
            );
        }
        out.push('\n');
    }
    out
}

/// `db lexicon-support` on the lexicon in `dir`, counting uses in the
/// runtime database at `db`.
pub fn support_report_dir(dir: &Path, db: &Path) -> Result<String> {
    let lexicon = read_lexicon(dir)?;
    let db = Connection::open(db).with_context(|| format!("opening {}", db.display()))?;
    Ok(support_report(&lexicon, &db, ""))
}

/// The evidence for each word of the entry written as `json`, counting uses
/// in `bible`'s text, as JSON (a list of `WordSupport`): for the review page.
pub fn entry_support_json(bible: &crate::bible::Bible, json: &str) -> Result<String> {
    let entry: Entry = serde_json::from_str(json)?;
    let db = bible.conn();
    let uses = bdb_uses(db, "data.", &entry);
    Ok(serde_json::to_string(&entry_support(&entry, &uses))?)
}

/// How often the entry written as `json` is used in the Hebrew Bible: the
/// tokens of its `bdb` keys, all its words' together for a root entry, its
/// own for a name entry. Zero when it names no keys or does not parse. The
/// review page sorts by it.
pub fn entry_uses(bible: &crate::bible::Bible, json: &str) -> usize {
    uses_in(bible.conn(), "data.", json)
}

/// Whether the entry written as `json` bears on chapter `chapter` of Haqor's
/// book `book`: its words (for a name entry, the name) are used there, as
/// [`entry_uses`] counts them, or it cites a verse of it. The review page
/// filters by it, to review the entries met in the chapter being read.
pub fn entry_in_chapter(bible: &crate::bible::Bible, json: &str, book: u8, chapter: u8) -> bool {
    in_chapter(bible.conn(), "data.", json, book, chapter)
}

fn in_chapter(db: &Connection, schema: &str, json: &str, book: u8, chapter: u8) -> bool {
    let cited = references_in(json)
        .iter()
        .any(|(_, (b, c, _))| *b == book && *c == chapter);
    cited || {
        let start = pack_ref(book.into(), chapter.into(), 0);
        uses_over(db, schema, json, start..start + 256) > 0
    }
}

fn uses_in(db: &Connection, schema: &str, json: &str) -> usize {
    uses_over(db, schema, json, 0..NT_START)
}

/// The tokens of the entry's `bdb` keys over the packed verses `refs`.
fn uses_over(db: &Connection, schema: &str, json: &str, refs: std::ops::Range<i64>) -> usize {
    // Only the keys are read, so an entry that fails the full schema still
    // counts.
    #[derive(Deserialize)]
    struct Keys {
        #[serde(default)]
        root: String,
        #[serde(default)]
        bdb: Vec<String>,
        #[serde(default)]
        words: Vec<WordKeys>,
    }
    #[derive(Deserialize)]
    struct WordKeys {
        #[serde(default)]
        root: Option<String>,
        #[serde(default)]
        bdb: Vec<String>,
    }
    let Ok(keys) = serde_json::from_str::<Keys>(json) else {
        return 0;
    };
    let count =
        |key: &str, root: &str| bdb_tokens_in(db, schema, key, root, refs.clone()).unwrap_or(0);
    let own: usize = keys.bdb.iter().map(|key| count(key, &keys.root)).sum();
    let words: usize = keys
        .words
        .iter()
        .flat_map(|word| {
            let root = word.root.as_deref().unwrap_or(&keys.root);
            word.bdb.iter().map(move |key| (key, root))
        })
        .map(|(key, root)| count(key, root))
        .sum();
    own + words
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn entry_uses_counts_words_and_names_keys() {
        let db = Connection::open_in_memory().unwrap();
        db.execute_batch(
            "CREATE TABLE surface_entry (surface_id INTEGER, key TEXT);
             CREATE TABLE word (surface_id INTEGER, ref INTEGER, info_id INTEGER);
             CREATE TABLE word_info (info_id INTEGER, root TEXT, cell_id INTEGER);
             CREATE TABLE morph_cell (cell_id INTEGER, part_of_speech TEXT);
             CREATE TABLE lexicon_entry (key TEXT, root TEXT, pos TEXT);
             INSERT INTO surface_entry VALUES (1, 'a.aa'), (2, 'a.ab'), (3, 'n.aa');
             INSERT INTO word VALUES (1, 1, NULL), (1, 2, NULL), (1, 3, NULL),
                                     (2, 4, NULL), (3, 5, NULL),
                                     (1, 2621441, NULL);",
        )
        .unwrap();
        let root = r#"{"id": "r", "root": "אמר", "words": [
            {"lemma": "x", "bdb": ["a.aa"]},
            {"lemma": "y", "bdb": ["a.ab"]},
            {"lemma": "z"}
        ]}"#;
        // Only Old Testament tokens count: the last `a.aa` is in Matthew.
        assert_eq!(uses_in(&db, "", root), 4);
        let name = r#"{"id": "n", "root": "אמר", "bdb": ["n.aa"], "people": []}"#;
        assert_eq!(uses_in(&db, "", name), 1);
        assert_eq!(
            uses_in(&db, "", r#"{"id": "q", "root": "q", "words": []}"#),
            0
        );
        assert_eq!(uses_in(&db, "", "not json"), 0);
    }

    #[test]
    fn entry_in_chapter_by_use_or_citation() {
        let db = Connection::open_in_memory().unwrap();
        db.execute_batch(
            "CREATE TABLE surface_entry (surface_id INTEGER, key TEXT);
             CREATE TABLE word (surface_id INTEGER, ref INTEGER, info_id INTEGER);
             CREATE TABLE word_info (info_id INTEGER, root TEXT, cell_id INTEGER);
             CREATE TABLE morph_cell (cell_id INTEGER, part_of_speech TEXT);
             CREATE TABLE lexicon_entry (key TEXT, root TEXT, pos TEXT);
             INSERT INTO surface_entry VALUES (1, 'a.aa'), (2, 'n.aa');",
        )
        .unwrap();
        // `a.aa` in Genesis 2:7; `n.aa` in Genesis 3:1.
        db.execute(
            "INSERT INTO word VALUES (1, ?1, NULL), (2, ?2, NULL)",
            [pack_ref(1, 2, 7), pack_ref(1, 3, 1)],
        )
        .unwrap();
        let root = r#"{"id": "r", "root": "אמר", "words": [{"lemma": "x", "bdb": ["a.aa"]}]}"#;
        assert!(in_chapter(&db, "", root, 1, 2));
        assert!(!in_chapter(&db, "", root, 1, 3));
        let name = r#"{"id": "n", "root": "אמר", "bdb": ["n.aa"], "people": []}"#;
        assert!(in_chapter(&db, "", name, 1, 3));
        // Cited only: Romans 1:20, which no `bdb` key counts.
        let cited = r#"{"id": "c", "root": "q", "words": [], "x": {"ref": "Rom.1.20"}}"#;
        assert!(in_chapter(&db, "", cited, 45, 1));
        assert!(!in_chapter(&db, "", cited, 45, 2));
    }

    fn verses() -> HashSet<i64> {
        [pack_ref(1, 2, 7), pack_ref(1, 2, 8), pack_ref(1, 1, 24)]
            .into_iter()
            .collect()
    }

    fn sources() -> Vec<Source> {
        vec![Source {
            id: "lane".into(),
            citation: "Lane, Arabic-English Lexicon".into(),
            lang: "ar".into(),
            licence: "Public domain".into(),
            url: String::new(),
            local: String::new(),
        }]
    }

    const ENTRY: &str = r#"{
        "id": "npx",
        "root": "נפש",
        "status": "draft",
        "updated": "2026-11-06",
        "tags": ["life"],
        "gloss": "breath; living being",
        "summary": "A living, breathing creature.",
        "words": [{
            "lemma": "נֶפֶשׁ",
            "pos": "noun",
            "gender": "f",
            "gloss": "living being",
            "senses": [{
                "id": "living-being",
                "gloss": "living being",
                "definition": "A creature that breathes.",
                "evidence": [
                    { "ref": "Gen.2.7", "role": "defining" },
                    { "ref": "Gen.1.24" }
                ]
            }]
        }],
        "cognates": [{
            "lang": "ar", "form": "نفس", "gloss": "breath", "relation": "cognate",
            "evidence": [{ "source": "lane", "locator": "p. 2826" }]
        }],
        "doctrine": [{
            "topic": "mortality",
            "statement": "Animals are also living beings.",
            "evidence": [{ "ref": "Gen.1.24" }]
        }]
    }"#;

    fn check(json: &str) -> Result<LexiconSummary> {
        let entry: Entry = serde_json::from_str(json)?;
        let lexicon = Lexicon {
            sources: sources(),
            entries: vec![entry],
            names: Vec::new(),
        };
        check_lexicon(&lexicon, &verses(), None, None)
    }

    const NAME: &str = r#"{
        "id": "naapiyx",
        "name": "נָפִישׁ",
        "english": "Naphish",
        "root": "נפש",
        "entry": "npx",
        "word": "נֶפֶשׁ",
        "status": "draft",
        "updated": "2026-11-08",
        "people": ["Naphish@Gen.25.15"],
        "gloss": "refreshed",
        "summary": "A son of Ishmael.",
        "evidence": [{ "ref": "Gen.2.7", "role": "defining" }]
    }"#;

    fn check_name(name: &str) -> Result<LexiconSummary> {
        let lexicon = Lexicon {
            sources: sources(),
            entries: vec![serde_json::from_str(ENTRY)?],
            names: vec![serde_json::from_str(name)?],
        };
        check_lexicon(&lexicon, &verses(), None, None)
    }

    #[test]
    fn accepts_a_name_entry_linked_to_its_root() {
        assert!(is_name_entry(NAME));
        assert!(!is_name_entry(ENTRY));
        assert_eq!(check_name(NAME).unwrap().names, 1);
    }

    #[test]
    fn a_name_lang_is_a_word_language() {
        let with = |lang: &str| {
            NAME.replace(
                r#""english": "Naphish","#,
                &format!(r#""english": "Naphish", "lang": "{lang}","#),
            )
        };
        assert_eq!(check_name(&with("syc")).unwrap().names, 1);
        let error = format!("{:#}", check_name(&with("grc")).unwrap_err());
        assert!(error.contains("unknown language `grc`"), "{error}");
    }

    #[test]
    fn groups_months_and_objects_use_their_own_name_record() -> Result<()> {
        let mut lexicon = Lexicon {
            sources: sources(),
            entries: vec![serde_json::from_str(ENTRY)?],
            names: vec![serde_json::from_str(NAME)?],
        };
        for category in ["Group", "Time", "Other", "Title", "Star"] {
            for (key, valid) in [("naapiyx@Gen.25.15", true), ("another@Gen.25.15", false)] {
                lexicon.names[0].people = vec![key.into()];
                let records = HashMap::from([(key.into(), (1, "other".into(), category.into()))]);
                let result = check_lexicon(&lexicon, &verses(), None, Some(&records));
                assert_eq!(result.is_ok(), valid, "{category} {key}: {result:?}");
            }
        }
        Ok(())
    }

    #[test]
    fn alternate_title_or_month_spelling_must_belong_to_the_linked_record() -> Result<()> {
        let key = "another@Gen.25.15";
        let mut name: NameEntry = serde_json::from_str(NAME)?;
        name.people = vec![key.into()];
        let id = name.id.clone();
        let lexicon = Lexicon {
            sources: sources(),
            entries: vec![serde_json::from_str(ENTRY)?],
            names: vec![name],
        };
        for category in ["Title", "Time"] {
            let records = HashMap::from([(key.into(), (1, "other".into(), category.into()))]);
            for (entity_id, valid) in [(1, true), (2, false)] {
                let forms = HashSet::from([(entity_id, id.clone())]);
                let result = check_lexicon_with_registered_forms(
                    &lexicon,
                    Some(&verses()),
                    None,
                    Some(&records),
                    &forms,
                );
                assert_eq!(result.is_ok(), valid, "{result:?}");
            }
        }
        Ok(())
    }

    #[test]
    fn one_article_per_bearer_and_name() {
        let names = |second: &str| -> Result<LexiconSummary> {
            let lexicon = Lexicon {
                sources: sources(),
                entries: vec![serde_json::from_str(ENTRY)?],
                names: vec![serde_json::from_str(NAME)?, serde_json::from_str(second)?],
            };
            check_lexicon(&lexicon, &verses(), None, None)
        };
        // The same bearer's same name drafted twice is one article split in two.
        let twin = NAME.replace(r#""id": "naapiyx""#, r#""id": "naapiyx-2""#);
        let error = names(&twin).unwrap_err().to_string();
        assert!(
            error.contains("already bears this name in `naapiyx`"),
            "{error}"
        );
        // A second name of the same bearer, even one spelled alike, is its own.
        let other = twin
            .replace(r#""name": "נָפִישׁ""#, r#""name": "נֶפֶשׁ""#)
            .replace(r#""id": "naapiyx-2""#, r#""id": "naepaex""#);
        assert_eq!(names(&other).unwrap().names, 2);
        // Rafe distinguishes the Syriac article ID but is dropped in lookup.
        let syriac = NAME
            .replace("נָפִישׁ", "נָפִֿישׁ")
            .replace(r#""id": "naapiyx""#, r#""id": "naapi1yx", "lang": "syc""#);
        assert_eq!(names(&syriac).unwrap().names, 2);
        assert!(names(&syriac.replace(r#", "lang": "syc""#, "")).is_err());
    }

    #[test]
    fn accepts_a_draft_name_with_explicitly_unknown_etymology() {
        let json = NAME
            .replace(r#""root": "נפש""#, r#""root": """#)
            .replace(r#""entry": "npx""#, r#""entry": """#)
            .replace("        \"word\": \"נֶפֶשׁ\",\n", "")
            .replace(r#", "additional_roots": ["צדק"]"#, "")
            .replace(r#", "cognate_ids": ["lane"]"#, "");
        assert_eq!(check_name(&json).unwrap().names, 1);
    }

    #[test]
    fn accepts_a_compound_name_with_an_additional_root() {
        let json = NAME.replace(
            r#""root": "נפש""#,
            r#""root": "נפש", "additional_roots": ["צדק"]"#,
        );
        assert_eq!(check_name(&json).unwrap().names, 1);
        let name: NameEntry = serde_json::from_str(&json).unwrap();
        assert_eq!(name.additional_roots, ["צדק"]);
    }

    #[test]
    fn rejects_a_name_entry_with_broken_links() {
        let json = NAME
            .replace(r#""entry": "npx""#, r#""entry": "ruach""#)
            .replace(r#"["Naphish@Gen.25.15"]"#, r#"["Naphish"]"#);
        let error = check_name(&json).unwrap_err().to_string();
        assert!(error.contains("names no root entry `ruach`"), "{error}");
        assert!(error.contains("is no TIPNR key"), "{error}");
        let json = NAME
            .replace(r#""root": "נפש""#, r#""root": "רוח""#)
            .replace(r#""word": "נֶפֶשׁ""#, r#""word": "רוּחַ""#);
        let error = check_name(&json).unwrap_err().to_string();
        assert!(error.contains("is not the root of entry `npx`"), "{error}");
        assert!(error.contains("is no word of `npx`"), "{error}");
    }

    #[test]
    fn accepts_a_well_formed_entry() {
        let summary = check(ENTRY).unwrap();
        assert_eq!(
            summary,
            LexiconSummary {
                entries: 1,
                reviewed: 0,
                words: 1,
                senses: 1,
                citations: 4,
                names: 0,
            }
        );
    }

    #[test]
    fn a_signed_off_entry_carries_its_date() {
        let signed = ENTRY.replace(
            "\"status\": \"draft\",",
            "\"status\": \"reviewed\", \"reviewed\": \"2026-11-08\",",
        );
        assert_eq!(check(&signed).unwrap().reviewed, 1);

        let undated = ENTRY.replace("\"status\": \"draft\",", "\"status\": \"reviewed\",");
        let error = check(&undated).unwrap_err().to_string();
        assert!(error.contains("needs its sign-off date"), "{error}");

        let draft = ENTRY.replace(
            "\"status\": \"draft\",",
            "\"status\": \"draft\", \"reviewed\": \"2026-11-08\",",
        );
        let error = check(&draft).unwrap_err().to_string();
        assert!(error.contains("has no `reviewed` date"), "{error}");

        let bad = ENTRY.replace(
            "\"status\": \"draft\",",
            "\"status\": \"reviewed\", \"reviewed\": \"8 Nov\",",
        );
        let error = check(&bad).unwrap_err().to_string();
        assert!(error.contains("`reviewed` must be YYYY-MM-DD"), "{error}");
    }

    #[test]
    fn rejects_an_unknown_field() {
        let json = ENTRY.replace(
            "\"tags\": [\"life\"],",
            "\"tags\": [\"life\"], \"extra\": 1,",
        );
        assert!(check(&json).is_err());
    }

    #[test]
    fn doctrine_rests_on_scripture_only() {
        let json = ENTRY.replace(
            "\"evidence\": [{ \"ref\": \"Gen.1.24\" }]\n        }]\n    }",
            "\"evidence\": [{ \"source\": \"lane\", \"locator\": \"p. 1\" }]\n        }]\n    }",
        );
        let error = check(&json).unwrap_err().to_string();
        assert!(
            error.contains("doctrine[0].evidence[0]: must cite scripture only"),
            "{error}"
        );
    }

    #[test]
    fn a_cognate_cites_a_registered_source() {
        let json = ENTRY.replace("\"source\": \"lane\"", "\"source\": \"nowhere\"");
        let error = check(&json).unwrap_err().to_string();
        assert!(
            error.contains("source `nowhere` is not in sources.json"),
            "{error}"
        );
    }

    #[test]
    fn rejects_a_reference_to_no_verse() {
        let json = ENTRY.replace("Gen.2.7", "Gen.2.99");
        let error = check(&json).unwrap_err().to_string();
        assert!(
            error.contains("`Gen.2.99` is no verse of the text"),
            "{error}"
        );
    }

    #[test]
    fn a_root_is_a_root_key() {
        for root in ["נפשׁ", "מלך"] {
            let json = ENTRY.replace("\"root\": \"נפש\"", &format!("\"root\": \"{root}\""));
            let error = check(&json).unwrap_err().to_string();
            assert!(error.contains("must be a root key"), "{root}: {error}");
        }
    }

    #[test]
    fn a_verb_has_stems() {
        let json = ENTRY.replace("\"pos\": \"noun\"", "\"pos\": \"verb\"");
        let error = check(&json).unwrap_err().to_string();
        assert!(
            error.contains("a verb has `stems` and no `senses`"),
            "{error}"
        );
    }

    #[test]
    fn references_name_haqor_books() {
        assert_eq!(parse_reference("Gen.2.7"), Some((1, 2, 7)));
        assert_eq!(parse_reference("Psa.33.9"), Some((27, 33, 9)));
        assert_eq!(parse_reference("Dan.3.19"), Some((35, 3, 19)));
        assert_eq!(parse_reference("Rom.10.6"), Some((45, 10, 6)));
        assert_eq!(parse_reference("Xyz.1.1"), None);
        assert_eq!(parse_reference("Gen.0.1"), None);
    }

    #[test]
    fn lists_an_entrys_references_once() {
        let refs: Vec<String> = references_in(ENTRY).into_iter().map(|(r, _)| r).collect();
        assert_eq!(refs, ["Gen.1.24", "Gen.2.7"]);
    }

    #[test]
    fn saves_only_a_sound_entry() {
        let dir = std::env::temp_dir().join(format!("haqor-lexicon-save-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join(SOURCES),
            r#"{"sources": [{"id": "lane", "citation": "Lane", "lang": "ar", "licence": "PD", "url": ""}]}"#,
        )
        .unwrap();
        let summary = save_entry(&dir, ENTRY, &verses()).unwrap();
        assert_eq!(summary.entries, 1);
        let saved = std::fs::read_to_string(dir.join("npx.json")).unwrap();
        assert_eq!(saved.trim_end(), ENTRY.trim_end());

        // A citation of no verse is refused, and the file is left as it was.
        let broken = ENTRY.replace("Gen.2.7", "Gen.2.99");
        assert!(save_entry(&dir, &broken, &verses()).is_err());
        assert_eq!(
            std::fs::read_to_string(dir.join("npx.json")).unwrap(),
            saved
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }

    /// The checked-in lexicon passes every check that needs no database (ids,
    /// schema, links between entries, sources), so a data-only change cannot
    /// break the Lexicon review page's saves where `data/haqor.db` is absent.
    #[test]
    fn the_lexicon_checks_without_the_database() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let lexicon = read_lexicon(&root.join("data").join(LEXICON_DIR)).unwrap();
        check_lexicon_with_registered_forms(
            &lexicon,
            None,
            Some(&root.join("src_texts")),
            None,
            &HashSet::new(),
        )
        .unwrap();
    }

    /// The checked-in lexicon passes its own checks, `db check-lexicon`'s
    /// whole set, against the runtime database.
    #[test]
    fn the_lexicon_checks() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let database = root.join("data/haqor.db");
        if !database.exists() {
            assert!(
                std::env::var_os("HAQOR_REQUIRE_DATA").is_none(),
                "HAQOR_REQUIRE_DATA is set but data/haqor.db is missing"
            );
            eprintln!("skipping: data/haqor.db unavailable");
            return;
        }
        let summary = check_lexicon_dir(
            &root.join("data").join(LEXICON_DIR),
            &database,
            &root.join("src_texts"),
        )
        .unwrap();
        eprintln!("{summary:?}");
    }

    /// One spelling, two older roots: evening behind ġ, pledge behind ʿ, with
    /// an Aramaic word of scripture inside the entry.
    const EREV: &str = r#"{
        "id": "3rb",
        "root": "ערב",
        "status": "draft",
        "updated": "2026-11-07",
        "gloss": "evening; pledge",
        "summary": "Two older roots spelled alike.",
        "words": [{
            "lemma": "עֶרֶב",
            "pos": "noun",
            "gloss": "evening",
            "cognate_ids": ["ar-gharb"],
            "senses": [{
                "id": "evening",
                "gloss": "evening",
                "definition": "The end of the day.",
                "evidence": [{ "ref": "Gen.1.24" }]
            }]
        }, {
            "lemma": "עָרַב",
            "pos": "verb",
            "gloss": "stand surety",
            "stems": [{
                "stem": "qal",
                "gloss": "stand surety",
                "cognate_ids": ["ar-arabun"],
                "senses": [{
                    "id": "pledge",
                    "gloss": "pledge",
                    "definition": "Give a pledge.",
                    "evidence": [{ "ref": "Gen.2.7" }]
                }]
            }]
        }, {
            "lemma": "עֲרַב",
            "lang": "arc",
            "pos": "verb",
            "gloss": "mix",
            "stems": [{
                "stem": "hithpaal",
                "gloss": "be mixed",
                "senses": [{
                    "id": "be-mixed",
                    "gloss": "be mixed",
                    "definition": "Be mixed together.",
                    "evidence": [{ "ref": "Gen.2.8" }]
                }]
            }]
        }],
        "cognates": [{
            "id": "ar-gharb", "lang": "ar", "form": "غرب", "gloss": "set (of the sun)",
            "relation": "cognate", "sounds": { "ע": "ġ" },
            "evidence": [{ "source": "lane", "locator": "p. 2238" }]
        }, {
            "id": "ar-arabun", "lang": "ar", "form": "عربون", "gloss": "earnest money",
            "relation": "cognate", "sounds": { "ע": "ʿ" },
            "evidence": [{ "source": "lane", "locator": "p. 1995" }]
        }]
    }"#;

    #[test]
    fn kin_names_a_sibling_words_sense() {
        let with_kin = |kin: &str| {
            EREV.replace(
                r#""gloss": "evening",
                "definition""#,
                &format!(
                    r#""gloss": "evening",
                "kin": ["{kin}"],
                "definition""#
                ),
            )
        };
        check(&with_kin("pledge")).unwrap();
        let error = check(&with_kin("dusk")).unwrap_err().to_string();
        assert!(error.contains("`kin` names no sense `dusk`"), "{error}");
        // The evening sense is the same word's own (its id is `evening`).
        let same = with_kin("evening");
        let error = check(&same).unwrap_err().to_string();
        assert!(error.contains("is a sense of the same word"), "{error}");
    }

    #[test]
    fn every_sense_has_an_id() {
        let without = EREV.replace(
            r#""id": "pledge",
"#,
            "",
        );
        assert_ne!(without, EREV, "the fixture names its pledge sense");
        let error = check(&without).unwrap_err().to_string();
        assert!(error.contains("a sense needs an `id`"), "{error}");
    }

    #[test]
    fn a_cognate_of_another_root_does_not_penalize_a_supported_word() {
        let entry: Entry = serde_json::from_str(EREV).unwrap();
        let support = entry_support(&entry, &|word| (word.lemma == "עֶרֶב").then_some(134));
        let evening = &support[0];
        assert_eq!(evening.uses, Some(134));
        assert_eq!((evening.cited, evening.defining), (1, 0));
        assert_eq!(evening.cognates.sharing, ["Arabic غرب"]);
        assert!(evening.cognates.differing.is_empty());
        assert_eq!(evening.cognates.balance, 1);
        // The Aramaic "be mixed" shares neither cognate's meaning.
        assert_eq!(support[2].cognates.differing_languages, 1);
        assert_eq!(support[2].cognates.balance, -2);
    }

    #[test]
    fn am_words_keep_their_two_older_roots_apart() {
        let entry: Entry =
            serde_json::from_str(include_str!("../../../data/lexicon/3mm.json")).unwrap();
        let support = entry_support(&entry, &|_| None);
        let people = &support[0].cognates;
        let dim = &support[3].cognates;
        assert!(people.sharing.iter().any(|c| c.contains("عَمٌّ")));
        assert!(!people.sharing.iter().any(|c| c.contains("غَمَّ")));
        assert!(people.differing.is_empty());
        assert!(dim.sharing.iter().any(|c| c.contains("غَمَّ")));
        assert!(!dim.sharing.iter().any(|c| c.contains("عَمٌّ")));
        assert!(dim.differing.is_empty());
    }

    #[test]
    fn another_word_of_the_same_older_root_does_not_count_against_it() {
        // A second ġ cognate, "west", named on no word: another word of the
        // evening's older root, so no evidence against it.
        let json = EREV.replace(
            r#""cognates": [{"#,
            r#""cognates": [{
            "id": "ar-maghrib", "lang": "ar", "form": "مغرب", "gloss": "west",
            "relation": "cognate", "sounds": { "ע": "ġ" },
            "evidence": [{ "source": "lane", "locator": "p. 2239" }]
        }, {"#,
        );
        let entry: Entry = serde_json::from_str(&json).unwrap();
        let support = entry_support(&entry, &|_| None);
        let evening = &support[0];
        // Both older roots are present, but only the word's own cognate supports it.
        assert!(evening.cognates.differing.is_empty());
        // The Aramaic "be mixed" names no cognate: every one counts against it.
        assert_eq!(support[2].cognates.differing.len(), 3);
    }

    #[test]
    fn a_kin_senses_cognates_do_not_count_against_it() {
        let json = EREV.replace(
            r#""gloss": "be mixed",
                    "definition""#,
            r#""gloss": "be mixed",
                    "kin": ["pledge"],
                    "definition""#,
        );
        let entry: Entry = serde_json::from_str(&json).unwrap();
        let support = entry_support(&entry, &|_| None);
        let mixed = &support[2];
        assert_eq!(mixed.kin.len(), 1);
        assert_eq!(mixed.kin[0].sense, "עָרַב qal: pledge");
        assert_eq!(mixed.kin[0].cognates, 1);
        // عربون goes with its kin; the other root does not count against it.
        assert!(mixed.cognates.differing.is_empty());
    }

    #[test]
    fn accepts_aramaic_words_and_sounds() {
        let summary = check(EREV).unwrap();
        assert_eq!(summary.words, 3);
    }

    #[test]
    fn an_aramaic_verb_has_aramaic_stems() {
        let error = check(&EREV.replace("\"hithpaal\"", "\"hithpael\""))
            .unwrap_err()
            .to_string();
        assert!(error.contains("unknown stem `hithpael`"), "{error}");
        let error = check(&EREV.replace("\"qal\"", "\"peal\""))
            .unwrap_err()
            .to_string();
        assert!(error.contains("unknown stem `peal`"), "{error}");
        let error = check(&EREV.replace("\"arc\"", "\"aram\""))
            .unwrap_err()
            .to_string();
        assert!(error.contains("unknown language `aram`"), "{error}");
    }

    #[test]
    fn a_word_may_be_both_biblical_aramaic_and_the_peshittas() {
        let both = EREV.replace("\"lang\": \"arc\"", "\"lang\": [\"arc\", \"syc\"]");
        assert_ne!(both, EREV);
        assert_eq!(check(&both).unwrap().words, 3);
        let entry: Entry = serde_json::from_str(&both).unwrap();
        let word = entry.words.iter().find(|w| !w.lang.is_empty()).unwrap();
        assert_eq!(word.lang, ["arc", "syc"]);
        assert_eq!(entry_support(&entry, &|_| None)[2].lang, ["arc", "syc"]);
        let error = check(&both.replace("[\"arc\", \"syc\"]", "[\"arc\", \"arc\"]"))
            .unwrap_err()
            .to_string();
        assert!(error.contains("language `arc` twice"), "{error}");
        let error = check(&both.replace("[\"arc\", \"syc\"]", "[\"arc\", \"aram\"]"))
            .unwrap_err()
            .to_string();
        assert!(error.contains("unknown language `aram`"), "{error}");
        let json: serde_json::Value = serde_json::from_str(&both).unwrap();
        let langs: Vec<_> = json["words"]
            .as_array()
            .unwrap()
            .iter()
            .map(json_word_langs)
            .collect();
        assert!(langs.contains(&vec!["he".to_owned()]));
        assert!(langs.contains(&vec!["arc".to_owned(), "syc".to_owned()]));
    }

    #[test]
    fn a_word_may_be_both_hebrew_and_aramaic() {
        let both = EREV.replace("\"lang\": \"arc\"", "\"lang\": [\"he\", \"arc\"]");
        assert_eq!(check(&both).unwrap().words, 3);
        // Either language's stems: the Aramaic hithpaal, or a Hebrew qal.
        check(&both.replace("\"hithpaal\"", "\"qal\"")).unwrap();
        let error = check(&both.replace("\"hithpaal\"", "\"aphel_x\""))
            .unwrap_err()
            .to_string();
        assert!(error.contains("unknown stem `aphel_x`"), "{error}");
        // Hebrew alone leaves `lang` out.
        let error = check(&EREV.replace("\"lang\": \"arc\"", "\"lang\": [\"he\"]"))
            .unwrap_err()
            .to_string();
        assert!(
            error.contains("leave `lang` out for a Hebrew word"),
            "{error}"
        );
        let error = check(&EREV.replace("\"lang\": \"arc\"", "\"lang\": \"he\""))
            .unwrap_err()
            .to_string();
        assert!(
            error.contains("leave `lang` out for a Hebrew word"),
            "{error}"
        );
        let json: serde_json::Value = serde_json::from_str(&both).unwrap();
        assert!(
            json["words"]
                .as_array()
                .unwrap()
                .iter()
                .any(|w| json_word_langs(w) == ["he", "arc"])
        );
    }

    #[test]
    fn a_sound_is_one_its_letter_can_stand_for() {
        let error = check(&EREV.replace("\"ע\": \"ġ\"", "\"ע\": \"ḫ\""))
            .unwrap_err()
            .to_string();
        assert!(error.contains("`ע` stands for ʿ or ġ, not `ḫ`"), "{error}");
        let error = check(&EREV.replace("\"ע\": \"ġ\"", "\"ח\": \"ḫ\""))
            .unwrap_err()
            .to_string();
        assert!(
            error.contains("`ח` is no letter of the root `ערב`"),
            "{error}"
        );
        let error = check(&EREV.replace("\"ע\": \"ġ\"", "\"ר\": \"r\""))
            .unwrap_err()
            .to_string();
        assert!(error.contains("`ר` stands for only one sound"), "{error}");
    }

    #[test]
    fn every_word_names_one_of_the_entrys_origins() {
        let with_origins = |evening: &str, pledge: &str, mix: &str| {
            EREV.replace(
                r#""summary": "Two older roots spelled alike.","#,
                r#""summary": "Two older roots spelled alike.",
                "origins": [
                    { "id": "evening", "gloss": "evening; mix", "sounds": { "ע": "ġ" } },
                    { "id": "pledge", "gloss": "pledge", "sounds": { "ע": "ʿ" } }
                ],"#,
            )
            .replace(
                r#""lemma": "עֶרֶב","#,
                &format!(r#""lemma": "עֶרֶב", {evening}"#),
            )
            .replace(
                r#""lemma": "עָרַב","#,
                &format!(r#""lemma": "עָרַב", {pledge}"#),
            )
            .replace(r#""lemma": "עֲרַב","#, &format!(r#""lemma": "עֲרַב", {mix}"#))
        };
        let evening = r#""origin": "evening","#;
        let pledge = r#""origin": "pledge","#;
        check(&with_origins(evening, pledge, evening)).unwrap();

        let error = check(&with_origins(evening, pledge, ""))
            .unwrap_err()
            .to_string();
        assert!(
            error.contains("words[2]: the entry lists `origins`"),
            "{error}"
        );
        let error = check(&with_origins(evening, r#""origin": "surety","#, evening))
            .unwrap_err()
            .to_string();
        assert!(error.contains("names no origin `surety`"), "{error}");
        let error = check(&EREV.replace(
            r#""lemma": "עֶרֶב","#,
            r#""lemma": "עֶרֶב", "origin": "evening","#,
        ))
        .unwrap_err()
        .to_string();
        assert!(error.contains("names no origin `evening`"), "{error}");
        let error = check(
            &with_origins(evening, evening, evening)
                .replace(
                    r#"{ "id": "pledge", "gloss": "pledge", "sounds": { "ע": "ʿ" } }"#,
                    "",
                )
                .replace(r#"{ "ע": "ġ" } },"#, r#"{ "ע": "ġ" } }"#),
        )
        .unwrap_err()
        .to_string();
        assert!(error.contains("list two or more `origins`"), "{error}");
    }

    #[test]
    fn a_cognate_goes_with_the_origin_of_the_words_naming_it() {
        let entry = |gharb: &str, arabun: &str| {
            EREV.replace(
                r#""summary": "Two older roots spelled alike.","#,
                r#""summary": "Two older roots spelled alike.",
                "origins": [
                    { "id": "evening", "gloss": "evening; mix", "sounds": { "ע": "ġ" } },
                    { "id": "pledge", "gloss": "pledge", "sounds": { "ע": "ʿ" } }
                ],"#,
            )
            .replace(
                r#""lemma": "עֶרֶב","#,
                r#""lemma": "עֶרֶב", "origin": "evening","#,
            )
            .replace(
                r#""lemma": "עָרַב","#,
                r#""lemma": "עָרַב", "origin": "pledge","#,
            )
            .replace(
                r#""lemma": "עֲרַב","#,
                r#""lemma": "עֲרַב", "origin": "evening","#,
            )
            .replace(
                r#""id": "ar-gharb","#,
                &format!(r#""id": "ar-gharb", {gharb}"#),
            )
            .replace(
                r#""id": "ar-arabun","#,
                &format!(r#""id": "ar-arabun", {arabun}"#),
            )
        };
        check(&entry(r#""origin": "evening","#, r#""origin": "pledge","#)).unwrap();
        // A cognate may go with no one origin.
        check(&entry(r#""origin": "evening","#, "")).unwrap();

        let error = check(&entry(r#""origin": "evening","#, r#""origin": "evening","#))
            .unwrap_err()
            .to_string();
        assert!(
            error.contains("names cognate `ar-arabun` of origin `evening`, not its own `pledge`"),
            "{error}"
        );
        assert!(
            error.contains("shows ע = ʿ, but its origin `evening` has ע = ġ"),
            "{error}"
        );
        let error = check(&entry(r#""origin": "dusk","#, ""))
            .unwrap_err()
            .to_string();
        assert!(error.contains("names no origin `dusk`"), "{error}");
    }

    #[test]
    fn a_bare_shin_is_not_a_sin() {
        assert_eq!(root_letters("עשׂה"), ["ע", "שׂ", "ה"]);
        assert!(!root_letters("עשׂה").iter().any(|l| l == "ש"));
    }

    #[test]
    fn cognate_ids_name_the_entrys_cognates() {
        let error = check(&EREV.replace("[\"ar-arabun\"]", "[\"ar-urbun\"]"))
            .unwrap_err()
            .to_string();
        assert!(error.contains("names no cognate `ar-urbun`"), "{error}");
    }

    #[test]
    fn scriptures_aramaic_is_a_word_not_a_cognate() {
        let json = ENTRY.replace(
            r#""lang": "ar", "form": "نفس", "gloss": "breath", "relation": "cognate",
            "evidence": [{ "source": "lane", "locator": "p. 2826" }]"#,
            r#""lang": "arc", "form": "נְפַשׁ", "gloss": "self", "relation": "cognate",
            "evidence": [{ "ref": "Gen.2.7" }]"#,
        );
        let error = check(&json).unwrap_err().to_string();
        assert!(
            error.contains("must cite a source, not scripture"),
            "{error}"
        );
    }

    #[test]
    fn finds_a_sound_split() {
        let lexicon = Lexicon {
            sources: sources(),
            entries: vec![serde_json::from_str(EREV).unwrap()],
            names: Vec::new(),
        };
        let splits = sound_splits(&lexicon);
        assert_eq!(splits.len(), 1);
        assert_eq!(splits[0].letter, "ע");
        assert_eq!(splits[0].sounds["ġ"], ["עֶרֶב: evening"]);
        assert_eq!(splits[0].sounds["ʿ"], ["עָרַב qal: pledge"]);
        assert!(sound_splits_report(&lexicon).contains("**ערב** `3rb` (split)"));
    }

    #[test]
    fn greek_cognates_are_loans_only() {
        let json = ENTRY.replace(
            r#""lang": "ar", "form": "نفس""#,
            r#""lang": "grc", "form": "ψυχή""#,
        );
        let error = check(&json).unwrap_err().to_string();
        assert!(error.contains("`grc` is not a Semitic language"), "{error}");
        let loan = json.replace(r#""relation": "cognate""#, r#""relation": "loan""#);
        check(&loan).unwrap();
    }

    #[test]
    fn egyptian_words_are_loans_or_possible_kin() {
        let json = ENTRY.replace(
            r#""lang": "ar", "form": "نفس""#,
            r#""lang": "egy", "form": "pr-ꜥꜣ""#,
        );
        let error = check(&json).unwrap_err().to_string();
        assert!(error.contains("`egy` is not a Semitic language"), "{error}");
        let loan = json.replace(r#""relation": "cognate""#, r#""relation": "loan""#);
        check(&loan).unwrap();
        let kin = json.replace(r#""relation": "cognate""#, r#""relation": "possible""#);
        check(&kin).unwrap();
    }

    #[test]
    fn a_greek_loan_cites_its_verses() {
        let with = |evidence: &str| {
            ENTRY.replace(
                r#""gloss": "living being",
            "senses""#,
                &format!(
                    r#""gloss": "living being",
            "greek": [{{ "lemma": "ἀρραβών", "relation": "loan", "evidence": [{evidence}] }}],
            "senses""#
                ),
            )
        };
        check(&with(r#"{ "ref": "Gen.2.7" }"#)).unwrap();
        let error = check(&with(r#"{ "source": "lane", "locator": "p. 1" }"#))
            .unwrap_err()
            .to_string();
        assert!(
            error.contains("a loan cites the New Testament verses"),
            "{error}"
        );
    }

    #[test]
    fn article_ids_transliterate_roots_and_words() {
        assert_eq!(root_id("נפש").unwrap(), "npx");
        assert_eq!(root_id("עשׂה").unwrap(), "3ch");
        assert_eq!(root_id("קבב").unwrap(), "qbb");
        assert_eq!(root_of_id("3ch").unwrap(), "עשׂה");
        assert!(root_id("נפשׁ").is_err(), "shin is bare in a root key");
        assert!(root_id("מלך").is_err(), "a root key has no final forms");
        for (word, id) in [
            ("נֶפֶשׁ", "naepaex"),
            ("עֵץ", "3ee9"),
            ("אֱלֹהִים", "2eaelohiym"),
            ("שָׂדֶה", "caadaeh"),
            ("חִנְנִי", "7ineniy"),
            ("בְּאֵר שֶׁבַע", "bbe2eer-xaeba3"),
            ("בְּלִי־מָה", "bbeliy--maah"),
            ("רַבֿ-כֻומרָא", "rab14kuwmraa2"),
            ("יִשָּׂשכָר", "yiccaajkaar"),
            ("שלֵימָונ", "jleeymaawn5"),
            ("עַמּוּד", "3ammwwd"),
            ("שִׁפְרָה", "xiperaah"),
            ("יְרוּשָׁלַ͏ִם", "yerwwxaala8im"),
        ] {
            assert_eq!(word_id(word).unwrap(), id, "{word}");
            assert_eq!(word_of_id(id).unwrap(), word, "{id}");
        }
        // Cantillation and meteg are not part of the word.
        assert_eq!(word_id("כֶּ֫סֶל").unwrap(), word_id("כֶּסֶל").unwrap());
        // `0` parts a bare letter from the same letter with dagesh.
        let id = word_id("הִנְנִי").unwrap();
        assert_eq!(word_of_id(&id).unwrap(), "הִנְנִי");
        assert_eq!(word_of_id("b0bba").unwrap(), "בבַּ");
        assert!(word_of_id("ba0b").is_err());
    }

    #[test]
    fn every_lexicon_spelling_has_a_lossless_id() {
        let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data/lexicon");
        let lexicon = read_lexicon(&dir).unwrap();
        for entry in &lexicon.entries {
            let root = root_id(&entry.root).unwrap();
            assert_eq!(root_of_id(&root).unwrap(), entry.root);
            for word in &entry.words {
                let id = word_id(&word.lemma).unwrap();
                assert_eq!(
                    word_of_id(&id).unwrap(),
                    canonical_word(&word.lemma).unwrap()
                );
                assert_eq!(word_id(&word_of_id(&id).unwrap()).unwrap(), id);
            }
        }
        for name in &lexicon.names {
            let id = name_entry_id(name).unwrap();
            assert_eq!(word_id(&word_of_id(&id).unwrap()).unwrap(), id);
        }
    }
}
