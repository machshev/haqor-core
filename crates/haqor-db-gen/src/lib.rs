//! Module generation: build Haqor data tables from original source texts.
//!
//! This is the Rust port of the `bible-modules` Python pipeline, moved over a
//! table at a time. Currently it generates the `bible` table (OT text from
//! UXLC plus NT Syriac transliterated into Hebrew letters from SEDRA).

mod apologetics;
mod artifacts;
mod cognate_search;
mod cognates;
mod commentary;
mod egyptian;
mod events;
mod games;
mod geocoding;
mod greek_lexicon;
mod haqor_lexicon;
mod harness;
mod hebrew_db;
mod idioms;
mod journeys;
mod lane;
mod lexicon_brief;
mod lexicon_db;
mod lxx;
mod murdock;
mod name_words;
mod names;
mod occurrences;
mod oshb;
mod other_names;
mod outlines;
mod person_overrides;
mod peshitta_greek;
mod prefilter;
mod proper_names;
mod prophecy;
mod quotations;
mod reviewed_names;
mod runtime_db;
mod sedra;
mod sedra_db;
mod sefaria;
mod sequences;
mod stepbible;
mod syntax;
mod tagged_words;
mod tagnt;
mod tipnr;
mod translation;
mod tsk;
mod uxlc;
mod xml;

pub use apologetics::{APOLOGETICS, ApologeticsSummary, build_apologetics, gen_apologetics};
pub use artifacts::{ARTIFACTS, ArtifactsSummary, build_artifacts, gen_artifacts};
pub use cognates::{Lang as CognateLang, cognate_keys};
pub use commentary::{COMMENTARY_DIR, CommentarySummary, build_commentary, gen_commentary};
pub use events::{EVENT_OVERRIDES, EventsSummary};
pub use games::{GAMES_DIR, GamesSummary, build_games, gen_games, show_games};
pub use haqor_core::normalize_surface;
pub use haqor_lexicon::{
    LEXICON_DIR, Lexicon, LexiconSummary, build_haqor_lexicon, check_lexicon, check_lexicon_dir,
    gen_haqor_lexicon, read_lexicon,
};
pub use harness::{eval_from_db, parse_eval};
pub use hebrew_db::{
    book_name, book_number, generate_hebrew, generate_hebrew_with_sources, parse_passage,
    preview_missing, refresh_reader_glosses,
};
pub use idioms::{IDIOMS, IdiomsSummary, build_idioms, gen_idioms};
pub use journeys::JOURNEYS;
pub use lane::{LaneSummary, arabic_root_key, buckwalter_to_arabic, import_lane};
pub use lexicon_brief::{lexicon_brief, lexicon_rank};
pub use lexicon_db::{
    generate_lexicon, load_noun_inventory, load_proper_inventory, load_root_inventory,
};
pub use lxx::{LxxSummary, import_lxx};
pub use names::{NamesSummary, build_names, gen_names, update_name_keys};
pub use occurrences::parse_ot_coverage;
pub use outlines::{OUTLINES, OutlinesSummary, build_outlines, gen_outlines};
pub use person_overrides::PERSON_OVERRIDES;
pub use prophecy::{PROPHECIES, ProphecySummary, build_prophecies, gen_prophecy};
pub use quotations::{
    GenQuotesOptions, KNOWN_FALSE, KNOWN_PARALLELS, KNOWN_QUOTATIONS, LinkKind, Matcher,
    MatcherParams, build_quotations, explain_pair, gen_quotes, ref_label,
};
pub use runtime_db::{BlobCodec, SCHEMA_VERSION, generate_runtime, open_generation_dbs, pack_ref};
pub use sefaria::{ImportSummary, import_sefaria};
pub use sequences::{EVENT_SEQUENCES, SequencesSummary};
pub use stepbible::source_dir as stepbible_source_dir;
pub use syntax::{SyntaxSummary, build_syntax_trees, gen_syntax};
pub use tagnt::{GreekSummary, build_greek, gen_greek};
pub use translation::{
    SUPPLEMENT as TRANSLATION_SUPPLEMENT, TranslationBuild, TranslationSummary, build_translation,
    drop_object_marker, gen_translation,
};
pub use tsk::{TskSummary, build_thematic_references, gen_tsk};

use std::path::Path;

use anyhow::{Context, Result};
use log::info;
use rusqlite::Connection;

/// Generate a standalone SQLite database containing the `bible` table.
///
/// `src_texts` is the directory holding `UXLC/Books` and `SEDRA`. `output` is
/// the SQLite file to (re)create.
pub fn generate_bible(src_texts: &Path, output: &Path) -> Result<usize> {
    let books_dir = src_texts.join("UXLC").join("Books");
    let sedra_dir = src_texts.join("SEDRA");

    info!("Parsing OT (UXLC) from {}", books_dir.display());
    let ot = uxlc::parse_all(&books_dir)?;
    info!("  {} OT verses", ot.len());

    info!("Parsing NT (SEDRA) from {}", sedra_dir.display());
    let nt = sedra::parse_all(&sedra_dir)?;
    info!("  {} NT verses", nt.len());

    if output.exists() {
        std::fs::remove_file(output)
            .with_context(|| format!("removing existing {}", output.display()))?;
    }

    let mut db =
        Connection::open(output).with_context(|| format!("opening {}", output.display()))?;
    db.execute(
        "CREATE TABLE bible(book INT, chapter INT, verse INT, words TEXT)",
        [],
    )?;
    // The written forms the running text shows a qere for. `span` counts the
    // running-text tokens the ketiv answers to, and is 0 for a ketiv that is
    // never read; see `uxlc::Ketiv`.
    db.execute(
        "CREATE TABLE ketiv(
             book     INT NOT NULL,
             chapter  INT NOT NULL,
             verse    INT NOT NULL,
             position INT NOT NULL,
             span     INT NOT NULL,
             text     TEXT NOT NULL,
             PRIMARY KEY (book, chapter, verse, position)
         )",
        [],
    )?;

    let mut ketivs = 0usize;
    let tx = db.transaction()?;
    {
        let mut stmt = tx.prepare("INSERT INTO bible VALUES (?1, ?2, ?3, ?4)")?;
        let mut ketiv_stmt = tx.prepare(
            "INSERT INTO ketiv(book, chapter, verse, position, span, text) \
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)",
        )?;
        for v in ot.iter().chain(nt.iter()) {
            stmt.execute((v.book, v.chapter, v.verse, &v.words))?;
            for k in &v.ketivs {
                ketiv_stmt.execute((v.book, v.chapter, v.verse, k.position, k.span, &k.text))?;
                ketivs += 1;
            }
        }
    }
    tx.commit()?;
    info!("  {ketivs} ketiv readings");

    let total = ot.len() + nt.len();
    info!("Wrote {total} rows to {}", output.display());
    Ok(total)
}

/// Generate a standalone SQLite database mirroring the SEDRA source files
/// losslessly, with transliteration columns rendered into Hebrew Unicode.
pub fn generate_sedra(src_texts: &Path, output: &Path) -> Result<usize> {
    sedra_db::generate_sedra(src_texts, output)
}

/// A downloaded dataset that `prepare` reduces to the files vendored in
/// `src_texts`: what the build reads, in place of the dataset as published.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PreparedSource {
    Stepbible,
    MaculaHebrew,
    Unfoldingword,
    Murdock,
    OpenbibleGeocoding,
    Theographic,
}

impl PreparedSource {
    /// The dataset's directory in `src_texts`.
    pub fn default_dir(self, src_texts: &Path) -> std::path::PathBuf {
        match self {
            PreparedSource::Stepbible => stepbible::source_dir(src_texts),
            PreparedSource::MaculaHebrew => syntax::source_dir(src_texts),
            PreparedSource::OpenbibleGeocoding => geocoding::source_dir(src_texts),
            PreparedSource::Unfoldingword => translation::source_dir(src_texts),
            PreparedSource::Murdock => murdock::source_dir(src_texts),
            PreparedSource::Theographic => events::source_dir(src_texts),
        }
    }
}

impl std::str::FromStr for PreparedSource {
    type Err = String;

    fn from_str(name: &str) -> std::result::Result<Self, String> {
        match name {
            "stepbible" => Ok(PreparedSource::Stepbible),
            "macula-hebrew" => Ok(PreparedSource::MaculaHebrew),
            "openbible-geocoding" => Ok(PreparedSource::OpenbibleGeocoding),
            "unfoldingword" => Ok(PreparedSource::Unfoldingword),
            "murdock" => Ok(PreparedSource::Murdock),
            "theographic" => Ok(PreparedSource::Theographic),
            _ => Err(format!("unknown dataset {name:?}")),
        }
    }
}

/// `db prepare`: reduce the dataset downloaded at `from` to its prepared files
/// in `to`. Returns what was written, for the log.
pub fn prepare(source: PreparedSource, from: &Path, to: &Path) -> Result<String> {
    match source {
        PreparedSource::Stepbible => {
            let s = stepbible::prepare(from, to)?;
            Ok(format!(
                "{} TAHOT words ({} with a sense, {} naming a person or place; {} naming one \
                 TIPNR lacks), {} senses and {} TIPNR records; {} TR words as Scrivener has \
                 them ({} tagged as TAGNT has them, {} spelled alike, {} by their spelling \
                 elsewhere, {} untagged; {} of TAGNT's left out); {} of Abbott-Smith's {} entries \
                 and {} of Thayer's {} describing {} of the TR's {} dictionary forms, built \
                 on {} roots",
                s.words,
                s.sense_words,
                s.name_words,
                s.unknown_names,
                s.senses,
                s.names,
                s.tr.words,
                s.tr.same,
                s.tr.alike,
                s.tr.elsewhere,
                s.tr.untagged,
                s.tr.dropped,
                s.lexicon.abbott_smith.1,
                s.lexicon.abbott_smith.0,
                s.lexicon.thayer.1,
                s.lexicon.thayer.0,
                s.lexicon.described,
                s.lexicon.forms,
                s.lexicon.roots
            ))
        }
        PreparedSource::OpenbibleGeocoding => {
            let places = geocoding::prepare(from, to)?;
            Ok(format!("the positions of {places} places"))
        }
        PreparedSource::MaculaHebrew => {
            let verses = syntax::prepare(from, to)?;
            Ok(format!("the syntax trees of {verses} verses"))
        }
        PreparedSource::Unfoldingword => {
            let summary = translation::prepare(from, to)?;
            Ok(format!(
                "{} UHB words, {} UGNT words and {} ULT verses ({} alignments naming no \
                 word of either left out)",
                summary.hebrew_words, summary.greek_words, summary.verses, summary.unresolved
            ))
        }
        PreparedSource::Murdock => {
            let summary = murdock::prepare(from, to)?;
            Ok(format!(
                "{} verses of Murdock's Peshitta ({} corrections)",
                summary.verses, summary.fixes
            ))
        }
        PreparedSource::Theographic => {
            let (events, names) = events::prepare(from, to)?;
            Ok(format!(
                "{events} events and the {names} people and places they name"
            ))
        }
    }
}
