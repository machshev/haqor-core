//! App-facing Bible access and Hebrew learning core.

/// Version of this crate, so an app can report which core it is running
/// without hard-coding a number that drifts from `Cargo.toml`. Shown in the
/// app's About view alongside the data build from [`bible::Bible::data_version`].
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Biblical Hebrew verb/noun paradigm generator (algorithmic, not DB-backed).
pub use haqor_morphology as morphology;

/// Utilities for interacting with Bible resources.
pub mod archaeology;
pub mod bible;

/// The syllables, signs and breaks the accents give a singer.
pub mod chant;

/// The Greek New Testament (the Textus Receptus, from STEP Bible's TAGNT),
/// as `haqor.db` stores it.
pub mod greek;

/// Quiz questions on one chapter at a time, each signed off on its own.
pub mod chapter_quiz;

/// The words of a run of chapters, counted by root.
pub mod chapter_words;

/// Haqor's games: a Bible quiz and "who/what/where am I?", graded by age.
pub mod games;

/// Grammar concepts and learner-facing teaching content.
pub mod grammar;

/// Haqor's own lexicon (ADR 7): its schema, checks and review I/O.
pub mod haqor_lexicon;

/// Hand-maintained lexicon and learner-gloss overlays.
pub mod lexicon_overlay;

/// Learning passages by heart, a verse at a time, with spaced repetition.
pub mod memorise;

/// Pronominal-ending inventory and stem/suffix splitting.
pub mod pronoun_suffix;

pub mod lexicon_review;
/// Safe snapshot and merge support for synchronising learner progress.
pub mod progress_sync;

/// The reader's Bible reading plans, kept in the progress database so they sync.
pub mod reading_plans;

/// Learner-facing romanization of pointed Hebrew.
pub mod romanize;

/// Build-time resolution of a surface to word info, searching the generation
/// databases. `gen-runtime` precomputes its output into `haqor.db`.
pub mod resolve;

/// People, places and word senses (STEP Bible's TIPNR and TBESH, with
/// OpenBible.info's geocoding), as `haqor.db` stores them.
pub mod name_keys;
pub mod names;
pub mod people;
pub mod reviewed_names;

/// Verse syntax trees (MACULA Hebrew), as `haqor.db` stores them.
pub mod syntax;

/// The English translation (adapted from the unfoldingWord Literal Text),
/// aligned word by word to the Hebrew, as `haqor.db` stores it.
pub mod translation;

mod surface;
pub use surface::normalize_surface;

/// Lossless SEDRA-to-Hebrew and Hebrew-to-Syriac conversion.
pub mod transliterate;

/// Spaced-repetition reading tutor.
pub mod tutor;

/// Finding the Bible's words by what a reader types, in any of its languages
/// or in English.
pub mod word_search;

/// Curated learner glosses for high-frequency surfaces.
pub mod vocab_gloss;

/// Narrow bridge used by the generated-data crate.
#[doc(hidden)]
pub mod data_support {
    use rusqlite::Connection;

    pub fn decode_pgn(pgn: &str) -> (Option<String>, Option<String>, Option<String>) {
        crate::bible::decode_pgn(pgn)
    }

    pub fn decode_noun_label(label: &str) -> (Option<String>, Option<String>) {
        crate::bible::decode_noun_label(label)
    }

    pub fn lexicon_fallback(db: &Connection, surface: &str) -> Option<(String, String, String)> {
        crate::bible::lexicon_fallback(db, surface)
    }

    /// A word's consonants, finals folded and a sin kept apart from a shin —
    /// the key roots and lexemes are filed under, the key the pointing-blind
    /// rung of the lexicon bridge matches on, and what `surface.cons` stores
    /// so the runtime can match a name against its entry without a SQL
    /// function.
    pub fn fold_consonants(word: &str) -> String {
        crate::bible::fold_consonants(word)
    }

    /// [`fold_consonants`] with sin and shin both a bare ש, as Syriac spells
    /// them: the key shared with SEDRA.
    pub fn bare_letters(word: &str) -> String {
        crate::bible::bare_letters(word)
    }

    /// How many consonants a [`fold_consonants`] key spells, a sin counting
    /// once.
    pub fn key_len(key: &str) -> usize {
        crate::bible::key_letters(key).count()
    }

    /// The root key for a root spelled with the bare letters `bare` (as the
    /// morphology generator knows it), read off a pointed `surface` of it: a
    /// sin wherever the surface's ש are all sins. `None` when the surface
    /// does not decide — no ש, or both kinds.
    pub fn root_key_from_surface(bare: &str, surface: &str) -> Option<String> {
        crate::bible::root_key_from_surface(bare, surface)
    }

    /// The connection the generation databases are attached to, so the
    /// curation stage can copy between schemas in SQL instead of ferrying
    /// every row through Rust.
    pub fn connection(bible: &crate::bible::Bible) -> &Connection {
        bible.conn()
    }
}
