//! The differential test that lets `gen-runtime` precompute word info at all.
//!
//! `haqor.db` stores the reader's answer instead of the candidate space it used
//! to search (ADR 6). That is only safe if the stored answer is the same one
//! the live resolution produces, for every rendering in the corpus — so this
//! builds the database and then re-resolves every distinct (surface, OSHB
//! tagging) pair against the generation databases and compares.
//!
//! It is the guard for the follow-up too: when the resolution logic moves out
//! of `haqor-core` into this crate, this test is what says the move changed
//! nothing.

use std::path::{Path, PathBuf};

use haqor_core::bible::{Bible, HebrewWord};
use haqor_core::resolve::{TokenTagging, resolve};
use haqor_db_gen::{BlobCodec, gen_translation, generate_runtime, open_generation_dbs, pack_ref};
use rusqlite::OptionalExtension;

/// Workspace `data/`, which is two levels above this crate. Tests run with the
/// package directory as their cwd, so a relative "data" would silently skip.
fn data_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data")
}

/// Workspace `src_texts/`, for the thematic cross references.
fn src_texts() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../src_texts")
}

/// Skip when the generation databases have not been built, so a fresh
/// checkout's `cargo test` still passes — but fail when `HAQOR_REQUIRE_DATA`
/// is set, which CI does after generating them. Without that, a job that
/// silently skipped its whole reason for existing would report success.
macro_rules! require_data {
    () => {
        if !data_dir().join("bible.db").exists() {
            assert!(
                std::env::var_os("HAQOR_REQUIRE_DATA").is_none(),
                "HAQOR_REQUIRE_DATA is set but {} has no generation databases",
                data_dir().display()
            );
            eprintln!("skipping: data/*.db not generated in this checkout");
            return;
        }
    };
}

/// Rebuild the stored [`HebrewWord`] from its interned parts, exactly as a
/// runtime reader would.
fn stored_word(db: &rusqlite::Connection, info_id: i64, text: &str) -> Option<HebrewWord> {
    let some = |value: String| (!value.is_empty()).then_some(value);
    db.query_row(
        "SELECT wi.root, COALESCE(g.text, ''), c.part_of_speech, c.form, c.tense, c.person,
                c.gender, c.number, c.state, c.prefix, c.obj_suffix, wi.flags
         FROM rt.word_info wi
         JOIN rt.morph_cell c ON c.cell_id = wi.cell_id
         LEFT JOIN rt.gloss g ON g.gloss_id = wi.gloss_id
         WHERE wi.info_id = ?1",
        [info_id],
        |row| {
            let flags: i64 = row.get(11)?;
            Ok(HebrewWord {
                word: text.to_string(),
                root: row.get(0)?,
                gloss: row.get(1)?,
                part_of_speech: some(row.get(2)?),
                form: some(row.get(3)?),
                tense: some(row.get(4)?),
                person: some(row.get(5)?),
                gender: some(row.get(6)?),
                number: some(row.get(7)?),
                state: some(row.get(8)?),
                prefix: some(row.get(9)?),
                vav_con: flags & 1 != 0,
                obj_suffix: some(row.get(10)?),
                is_name: flags & 2 != 0,
                reviewed: flags & 4 != 0,
            })
        },
    )
    .optional()
    .expect("reading a stored rendering")
}

#[test]
fn stored_renderings_match_live_resolution() {
    require_data!();
    let output = std::env::temp_dir().join("haqor-runtime-differential.db");
    generate_runtime(&data_dir(), &src_texts(), &output, BlobCodec::None)
        .expect("generating haqor.db");

    let connection = open_generation_dbs(&data_dir()).expect("opening generation databases");
    let db = &connection;
    db.execute("ATTACH DATABASE ?1 AS rt", [output.to_string_lossy()])
        .expect("attaching the generated database");

    // Every distinct (surface, tagging) the corpus actually contains, with the
    // rendering the generator stored for it. One representative token per pair
    // is enough: the pair is what the resolution reads.
    let mut stmt = db
        .prepare(
            // A reviewed word's analysis refines a generated one (base_id); it
            // is the generated one that must match live resolution.
            "SELECT vw.surface_id, s.text, p.source_word, p.lemma, p.morph,
                    MIN(CASE WHEN wi.flags & 4 != 0 THEN wi.base_id ELSE w.info_id END)
             FROM hebrewdb.verse_word vw
             JOIN hebrewdb.surface s ON s.surface_id = vw.surface_id
             JOIN rt.word w ON w.ref = ((vw.book << 16) | (vw.chapter << 8) | vw.verse)
                           AND w.position = vw.position
             LEFT JOIN rt.word_info wi ON wi.info_id = w.info_id
             LEFT JOIN hebrewdb.oshb_primary p
               ON p.book = vw.book AND p.chapter = vw.chapter AND p.verse = vw.verse
              AND p.position = vw.position AND p.surface_id = vw.surface_id
             GROUP BY vw.surface_id, p.source_word, p.lemma, p.morph",
        )
        .expect("preparing the pair query");
    let pairs = stmt
        .query_map([], |row| {
            Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, Option<String>>(2)?,
                row.get::<_, Option<String>>(3)?,
                row.get::<_, Option<String>>(4)?,
                row.get::<_, Option<i64>>(5)?,
            ))
        })
        .expect("querying pairs")
        .collect::<rusqlite::Result<Vec<_>>>()
        .expect("collecting pairs");
    assert!(
        pairs.len() > 50_000,
        "expected the whole corpus, got {} pairs",
        pairs.len()
    );

    let mut checked = 0;
    let mut mismatches = Vec::new();
    for (surface_id, text, source_word, lemma, morph, info_id) in &pairs {
        let tagging = match (source_word, lemma, morph) {
            (Some(source_word), Some(lemma), Some(morph)) => Some(TokenTagging {
                source_word,
                lemma,
                morph,
            }),
            _ => None,
        };
        let live = resolve(db, *surface_id, text, tagging);
        let stored = info_id.and_then(|id| stored_word(db, id, text));
        if live != stored && mismatches.len() < 10 {
            mismatches.push(format!(
                "{text} (surface {surface_id}): {live:?} != {stored:?}"
            ));
        }
        checked += 1;
    }
    assert!(
        mismatches.is_empty(),
        "{} of {checked} renderings differ from live resolution:\n{}",
        mismatches.len(),
        mismatches.join("\n")
    );

    // The position-free path too: word lookup by text, vocabulary lists and the
    // tutor's surface pass all resolve without a token.
    let mut stmt = db
        .prepare("SELECT surface_id, text, info_id FROM rt.surface")
        .expect("preparing the surface query");
    let surfaces = stmt
        .query_map([], |row| {
            Ok((
                row.get::<_, i64>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, Option<i64>>(2)?,
            ))
        })
        .expect("querying surfaces")
        .collect::<rusqlite::Result<Vec<_>>>()
        .expect("collecting surfaces");
    // Where the untagged resolution has no root the lexicon (or a curated
    // override) knows, the generator stores the rendering most of the surface's
    // own tokens got instead — so a differing default must be one of those,
    // with a known root, standing in for an unknown or missing one.
    let known = |root: &str| -> bool {
        db.query_row(
            "SELECT EXISTS(SELECT 1 FROM rt.entry_root WHERE root = ?1) \
                 OR EXISTS(SELECT 1 FROM rt.surface_override WHERE root = ?1)",
            [root],
            |row| row.get(0),
        )
        .expect("checking a root")
    };
    let mut from_tokens = 0;
    for (surface_id, text, info_id) in &surfaces {
        let live = resolve(db, *surface_id, text, None);
        let stored = info_id.and_then(|id| stored_word(db, id, text));
        if live == stored {
            continue;
        }
        let token_info: bool = db
            .query_row(
                // Through a reviewed token to the generated rendering it refines.
                "SELECT EXISTS(SELECT 1 FROM rt.word w LEFT JOIN rt.word_info wi ON wi.info_id = w.info_id \
                 WHERE w.surface_id = ?1 AND CASE WHEN wi.flags & 4 != 0 THEN wi.base_id ELSE w.info_id END = ?2)",
                rusqlite::params![surface_id, info_id],
                |row| row.get(0),
            )
            .expect("checking the default's tokens");
        let stored_root = stored.as_ref().map(|w| w.root.as_str()).unwrap_or("");
        let live_unknown = live
            .as_ref()
            .is_none_or(|w| !w.root.is_empty() && !known(&w.root));
        assert!(
            token_info && live_unknown && (live.is_none() || known(stored_root)),
            "surface {text} ({surface_id}) differs: {live:?} != {stored:?}"
        );
        from_tokens += 1;
    }
    assert!(
        from_tokens < surfaces.len() / 10,
        "{from_tokens} defaults taken from tokens"
    );

    let _ = std::fs::remove_file(&output);
}

/// The differential test cannot see a fault that hits both sides of the
/// comparison: the stored rendering and the live one share every helper, so a
/// lexicon lookup that silently fails during generation agrees with itself.
/// That is not hypothetical — it happened, and every curated override
/// disappeared from the build while the differential test stayed green.
///
/// So this checks the built database against the curated *source* instead:
/// every override in `lexicon_overrides` has to be visible in what the reader
/// would show for that surface.
#[test]
fn curated_overrides_survive_into_the_build() {
    require_data!();
    let output = std::env::temp_dir().join("haqor-runtime-curated.db");
    generate_runtime(&data_dir(), &src_texts(), &output, BlobCodec::None)
        .expect("generating haqor.db");

    let db = open_generation_dbs(&data_dir()).expect("opening generation databases");
    db.execute("ATTACH DATABASE ?1 AS rt", [output.to_string_lossy()])
        .expect("attaching the generated database");

    let mut stmt = db
        .prepare(
            "SELECT o.surface, o.root, o.gloss,
                    COALESCE(wi.root, ''), COALESCE(g.text, '')
             FROM lexdb.lexicon_overrides o
             JOIN rt.surface s ON s.text = o.surface
             LEFT JOIN rt.word_info wi ON wi.info_id = s.info_id
             LEFT JOIN rt.gloss g ON g.gloss_id = wi.gloss_id",
        )
        .expect("preparing");
    let rows = stmt
        .query_map([], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, String>(3)?,
                row.get::<_, String>(4)?,
            ))
        })
        .expect("querying")
        .collect::<rusqlite::Result<Vec<_>>>()
        .expect("collecting");
    assert!(
        rows.len() > 50,
        "expected the curated overrides to reach the build, matched {}",
        rows.len()
    );

    // Not every override wins: the table is consulted as one input to the
    // resolution, and a surface with a strong verb or noun reading can keep it.
    // So this is a floor, not an equality — the fault it guards against took
    // *all* of them to zero. Currently 84 of 99 glosses and 46 roots survive.
    let glosses_kept = rows
        .iter()
        .filter(|(_, _, gloss, _, stored)| !gloss.is_empty() && stored == gloss)
        .count();
    let roots_kept = rows
        .iter()
        .filter(|(_, root, _, stored, _)| !root.is_empty() && stored == root)
        .count();
    assert!(
        glosses_kept > 60,
        "only {glosses_kept} of {} curated glosses reached the build",
        rows.len()
    );
    assert!(
        roots_kept > 30,
        "only {roots_kept} of {} curated roots reached the build",
        rows.len()
    );

    let _ = std::fs::remove_file(&output);
}

/// The compressed build has to be readable, and readable *only* with what the
/// database itself carries: the blobs are too short to compress alone, so they
/// are written against a trained dictionary that ships in `blob_dict`.
///
/// Two readers, and both matter. The C library below says the bytes are a
/// faithful round trip; [`Bible::get_chapter`] at the end says the *reader*
/// can decode them, which is the part that shipped broken — this test used to
/// claim it covered the runtime read path while only ever using the library
/// that wrote the file.
#[test]
fn compressed_verse_text_round_trips_through_the_shipped_dictionary() {
    require_data!();
    // Named haqor.db in a directory of its own: `Bible::open` takes the
    // directory and expects the runtime database under its shipping name.
    let dir = std::env::temp_dir().join("haqor-runtime-zstd");
    std::fs::create_dir_all(&dir).expect("creating the output directory");
    let output = dir.join("haqor.db");
    generate_runtime(&data_dir(), &src_texts(), &output, BlobCodec::Zstd)
        .expect("generating a compressed build");

    let db = rusqlite::Connection::open(&output).expect("opening the compressed build");
    let codec: String = db
        .query_row("SELECT value FROM meta WHERE key = 'blob_codec'", [], |r| {
            r.get(0)
        })
        .expect("reading the codec");
    assert_eq!(codec, "zstd");
    let dictionary: Vec<u8> = db
        .query_row("SELECT data FROM blob_dict WHERE dict_id = 1", [], |r| {
            r.get(0)
        })
        .expect("reading the blob dictionary");
    let mut decompressor =
        zstd::bulk::Decompressor::with_dictionary(&dictionary).expect("preparing the decompressor");

    let source = open_generation_dbs(&data_dir()).expect("opening generation databases");
    let mut stmt = source
        .prepare("SELECT book, chapter, verse, words FROM bibledb.bible")
        .expect("preparing");
    let mut rows = stmt.query([]).expect("querying");
    let mut checked = 0;
    while let Some(row) = rows.next().expect("reading a verse") {
        let reference = pack_ref(
            row.get(0).unwrap(),
            row.get(1).unwrap(),
            row.get(2).unwrap(),
        );
        let expected: String = row.get(3).unwrap();
        let stored: Vec<u8> = db
            .query_row("SELECT words FROM verse WHERE ref = ?1", [reference], |r| {
                r.get(0)
            })
            .unwrap_or_else(|e| panic!("verse {reference} missing from the build: {e}"));
        // 64 KiB is far above the longest verse (Esther 8:9, ~1 KiB).
        let plain = decompressor
            .decompress(&stored, 64 * 1024)
            .unwrap_or_else(|e| panic!("verse {reference} does not decompress: {e}"));
        assert_eq!(
            String::from_utf8(plain).expect("verse text is not UTF-8"),
            expected,
            "verse {reference} does not round trip"
        );
        checked += 1;
    }
    assert_eq!(checked, 31_171, "the whole corpus should be stored");

    // Klein and Jastrow bodies share the dictionary, and are what a BDB entry
    // and a Peshitta lexeme reach through `dictionary_form`.
    let mut stmt = source
        .prepare("SELECT source, key, content_json FROM lexdb.dictionary")
        .expect("preparing");
    let mut rows = stmt.query([]).expect("querying");
    let mut entries = 0;
    while let Some(row) = rows.next().expect("reading an entry") {
        let (kind, key, expected): (String, String, String) = (
            row.get(0).unwrap(),
            row.get(1).unwrap(),
            row.get(2).unwrap(),
        );
        let stored: Vec<u8> = db
            .query_row(
                "SELECT body FROM dictionary_entry WHERE source = ?1 AND key = ?2",
                [&kind, &key],
                |r| r.get(0),
            )
            .unwrap_or_else(|e| panic!("{kind} {key} missing from the build: {e}"));
        let plain = decompressor
            .decompress(&stored, 1024 * 1024)
            .unwrap_or_else(|e| panic!("{kind} {key} does not decompress: {e}"));
        assert_eq!(String::from_utf8(plain).unwrap(), expected, "{kind} {key}");
        entries += 1;
    }
    assert!(entries > 20_000, "only {entries} dictionary entries");
    let reaches = |sql: &str| -> Vec<String> {
        let mut stmt = db.prepare(sql).expect("preparing");
        stmt.query_map([], |r| r.get(0))
            .expect("querying")
            .map(Result::unwrap)
            .collect()
    };
    let from_bdb = reaches(
        "SELECT d.source FROM lexicon_entry l
         JOIN dictionary_form f ON f.cons = l.cons
         JOIN dictionary_entry d ON d.entry_id = f.entry_id
         WHERE l.cons = 'שלומ'",
    );
    assert!(
        from_bdb.iter().any(|s| s == "klein"),
        "BDB שלום reaches {from_bdb:?}"
    );
    let from_peshitta = reaches(
        "SELECT d.source FROM syriac_lexeme l
         JOIN dictionary_form f ON f.cons = l.lexeme
         JOIN dictionary_entry d ON d.entry_id = f.entry_id
         WHERE l.lexeme = 'מלכותא'",
    );
    assert!(
        from_peshitta.iter().any(|s| s == "jastrow"),
        "Syriac מלכותא reaches {from_peshitta:?}"
    );

    // Now the reader's own path: pure-Rust decoding, through the dictionary the
    // database carries, with nothing but the shipped file to go on.
    drop(db);
    let bible = Bible::open(&dir).expect("opening the compressed build as the app does");
    let genesis = bible.get_chapter(1, 1, false).expect("reading Genesis 1");
    assert_eq!(genesis.len(), 31, "Genesis 1 has 31 verses");
    // Consonants only: pointing and cantillation are compared byte for byte
    // against the source above, and their order in the decoded string is no
    // business of this assertion.
    let consonants: String = genesis[0]
        .1
        .chars()
        .filter(|c| !('\u{0591}'..='\u{05C7}').contains(c))
        .collect();
    assert!(
        consonants.starts_with("בראשית ברא אלהים"),
        "Genesis 1:1 decoded as {:?}",
        genesis[0].1
    );

    let _ = std::fs::remove_file(&output);
}

/// Root concordance is the one place the candidate space is not collapsed:
/// looking up a lexeme finds every surface that *any* analysis reads that way,
/// not only the surfaces whose resolved reading agrees. `root_surface` has to
/// reproduce that union exactly — including noun stems, most of which are not
/// generated verb roots and would vanish if the table were keyed by root id.
#[test]
fn root_surface_reproduces_the_concordance_union() {
    require_data!();
    let output = std::env::temp_dir().join("haqor-runtime-roots.db");
    generate_runtime(&data_dir(), &src_texts(), &output, BlobCodec::None)
        .expect("generating haqor.db");

    let connection = open_generation_dbs(&data_dir()).expect("opening generation databases");
    let db = &connection;
    db.execute("ATTACH DATABASE ?1 AS rt", [output.to_string_lossy()])
        .expect("attaching the generated database");

    let missing: i64 = db
        .query_row(
            "SELECT COUNT(*) FROM (
               SELECT root AS lexeme, surface_id FROM hebrewdb.analyses
               UNION
               SELECT stem, surface_id FROM hebrewdb.noun_analyses
               EXCEPT
               SELECT lexeme, surface_id FROM rt.root_surface)",
            [],
            |row| row.get(0),
        )
        .expect("counting missing concordance pairs");
    let extra: i64 = db
        .query_row(
            "SELECT COUNT(*) FROM (
               SELECT lexeme, surface_id FROM rt.root_surface
               EXCEPT
               SELECT root, surface_id FROM hebrewdb.analyses
               EXCEPT
               SELECT stem, surface_id FROM hebrewdb.noun_analyses)",
            [],
            |row| row.get(0),
        )
        .expect("counting extra concordance pairs");
    assert_eq!((missing, extra), (0, 0), "concordance pairs differ");

    // Which side of the union a pair came from has to survive: root
    // concordance reaches a noun's root through the lexicon, so a pair known
    // only as a noun stem must not answer as if a verb analysis carried it.
    let verb_wrong: i64 = db
        .query_row(
            "SELECT COUNT(*) FROM (
               SELECT DISTINCT root AS lexeme, surface_id FROM hebrewdb.analyses
               EXCEPT
               SELECT lexeme, surface_id FROM rt.root_surface WHERE sources & 1)",
            [],
            |row| row.get(0),
        )
        .expect("counting verb-sourced pairs");
    let noun_wrong: i64 = db
        .query_row(
            "SELECT COUNT(*) FROM (
               SELECT DISTINCT stem AS lexeme, surface_id FROM hebrewdb.noun_analyses
               EXCEPT
               SELECT lexeme, surface_id FROM rt.root_surface WHERE sources & 2)",
            [],
            |row| row.get(0),
        )
        .expect("counting noun-sourced pairs");
    assert_eq!(
        (verb_wrong, noun_wrong),
        (0, 0),
        "concordance sources differ"
    );

    let stems_kept: i64 = db
        .query_row(
            "SELECT COUNT(DISTINCT n.stem) FROM hebrewdb.noun_analyses n
             WHERE n.stem NOT IN (SELECT root FROM hebrewdb.roots)
               AND EXISTS(SELECT 1 FROM rt.root_surface rs WHERE rs.lexeme = n.stem)",
            [],
            |row| row.get(0),
        )
        .expect("counting kept noun stems");
    assert!(
        stems_kept > 6_000,
        "noun stems outside the generated roots were dropped ({stems_kept} kept)"
    );

    // A preposition with a pronoun suffix (לָהֶם, בּוֹ) is tagged with the bare
    // prefix code and no Strong's number; it still has to reach its entry.
    let unlinked: Vec<(String, String)> = db
        .prepare(
            "SELECT DISTINCT o.lemma, o.source_word FROM hebrewdb.oshb_primary o
             WHERE o.lemma NOT GLOB '*[0-9]*'
               AND NOT EXISTS(SELECT 1 FROM rt.surface_entry se
                              WHERE se.surface_id = o.surface_id)",
        )
        .expect("preparing")
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?)))
        .expect("querying")
        .collect::<rusqlite::Result<_>>()
        .expect("collecting");
    assert!(
        unlinked.is_empty(),
        "suffixed prefixes left unlinked: {unlinked:?}"
    );
    let lamed: i64 = db
        .query_row(
            "SELECT COUNT(*) FROM hebrewdb.oshb_primary o
             JOIN rt.surface_entry se ON se.surface_id = o.surface_id
             WHERE o.lemma = 'l' AND o.morph LIKE 'H%' AND se.key = 'l.aa.ab'",
            [],
            |row| row.get(0),
        )
        .expect("counting suffixed lamed");
    assert!(lamed > 4_000, "only {lamed} suffixed lamed tokens reach לְ");

    // Prefixed particles are linked per token, to tokens that exist, and stay
    // out of surface_entry, which the concordance reads as what a word is.
    let prefix = |key: &str, book: i64, chapter: i64, verse: i64, position: i64| -> bool {
        db.query_row(
            "SELECT EXISTS(SELECT 1 FROM rt.word_proclitic
                           WHERE key = ?1 AND ref = ?2 AND position = ?3)",
            rusqlite::params![key, pack_ref(book, chapter, verse), position],
            |row| row.get(0),
        )
        .expect("querying word_proclitic")
    };
    // Lev 23:14 וְלֶחֶם, הַיּוֹם, לְדֹרֹתֵיכֶם, בְּכֹל. Lev 23:3 וּבַיּוֹם, whose
    // article is in the morphology alone; לַיהוָה, whose vowel is no article.
    assert!(prefix("f.ab.aa", 3, 23, 14, 0));
    assert!(prefix("e.ab.aa", 3, 23, 14, 7));
    assert!(prefix("l.aa.ab", 3, 23, 14, 16));
    assert!(prefix("b.ab.aa", 3, 23, 14, 17));
    assert!(prefix("b.ab.aa", 3, 23, 3, 4));
    assert!(prefix("e.ab.aa", 3, 23, 3, 4));
    assert!(prefix("l.aa.ab", 3, 23, 3, 16));
    assert!(!prefix("e.ab.aa", 3, 23, 3, 16));
    // Hebrew כָּל is "all", though Aramaic כָּל־קֳבֵל spells כְּ + כֹּל alike.
    let kaph_on_kol: i64 = db
        .query_row(
            "SELECT COUNT(*) FROM rt.word_proclitic p
             JOIN rt.word w ON w.ref = p.ref AND w.position = p.position
             JOIN rt.surface s ON s.surface_id = w.surface_id
             WHERE p.key = 'xk.aa.aa' AND s.text = 'כָּל'",
            [],
            |row| row.get(0),
        )
        .expect("counting כָּל");
    assert!(kaph_on_kol < 30, "{kaph_on_kol} כָּל tokens given Aramaic כְּ");
    let (rows, dangling, in_entry): (i64, i64, i64) = db
        .query_row(
            "SELECT COUNT(*),
                    SUM(NOT EXISTS(SELECT 1 FROM rt.word w
                                   WHERE w.ref = p.ref AND w.position = p.position)),
                    (SELECT COUNT(*) FROM rt.surface_entry
                     WHERE key IN ('f.ab.aa', 'e.ab.aa'))
             FROM rt.word_proclitic p",
            [],
            |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)),
        )
        .expect("checking word_proclitic");
    assert!(rows > 120_000, "only {rows} prefixed particles linked");
    assert_eq!(
        dangling, 0,
        "prefixed particles on tokens that do not exist"
    );
    assert_eq!(in_entry, 0, "prefix-only entries leaked into surface_entry");

    let _ = std::fs::remove_file(&output);
}

#[test]
fn packed_references_round_trip_the_corpus() {
    require_data!();
    let connection = open_generation_dbs(&data_dir()).expect("opening generation databases");
    let db = &connection;
    // Chapters and verses both exceed a byte's range in no book, which is what
    // the 8-bit packing assumes; a Psalm 119 or a 176-verse chapter would show
    // up here first.
    let (max_chapter, max_verse): (i64, i64) = db
        .query_row(
            "SELECT MAX(chapter), MAX(verse) FROM bibledb.bible",
            [],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .expect("reading corpus bounds");
    assert!(max_chapter <= 255, "chapter {max_chapter} overflows a byte");
    assert!(max_verse <= 255, "verse {max_verse} overflows a byte");

    let mut stmt = db
        .prepare("SELECT book, chapter, verse FROM bibledb.bible")
        .expect("preparing");
    let refs = stmt
        .query_map([], |row| {
            Ok(pack_ref(row.get(0)?, row.get(1)?, row.get(2)?))
        })
        .expect("querying")
        .collect::<rusqlite::Result<Vec<_>>>()
        .expect("collecting");
    let mut sorted = refs.clone();
    sorted.sort_unstable();
    sorted.dedup();
    assert_eq!(sorted.len(), refs.len(), "packed references collide");
}

#[test]
fn reviewed_translation_packets_round_trip_through_reader() {
    require_data!();
    let packet_root = src_texts().join("Haqor-Review");
    if !packet_root.exists() {
        eprintln!("skipping: no tracked review packets");
        return;
    }
    let temp = std::env::temp_dir().join(format!("haqor-reviewed-reader-{}", std::process::id()));
    std::fs::create_dir_all(&temp).unwrap();
    let output = temp.join("haqor.db");
    std::fs::copy(data_dir().join("haqor.db"), &output).expect("copying runtime fixture");
    gen_translation(&output, &src_texts(), &data_dir()).expect("refreshing runtime translations");
    let bible = Bible::open(&temp).expect("opening generated runtime");
    // Both reviewed books have an English rendering and a root/lexeme link for
    // every source position, including readings with no generated analysis.
    let db = rusqlite::Connection::open(&output).unwrap();
    let mut counts = db.prepare(
        "SELECT count(*), count(i.lexeme), count(nullif(i.root,'')), count(nullif(i.entry_id,''))
         FROM word w LEFT JOIN word_info i USING(info_id) WHERE w.ref = ?1",
    ).unwrap();
    for (book, name, chapters, expected) in [
        (1, "Genesis", 50, (1533, 20614)),
        (2, "Exodus", 40, (1213, 16714)),
    ] {
        let mut verse_total = 0;
        let mut word_total = 0;
        for chapter in 1..=chapters {
            for (verse, spans) in bible.chapter_translation(book, chapter).unwrap() {
                let reference = pack_ref(book.into(), chapter.into(), verse.into());
                let (words, lexemes, roots, articles): (i64, i64, i64, i64) = counts
                    .query_row([reference], |r| {
                        Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?))
                    })
                    .unwrap();
                assert_eq!(
                    (lexemes, roots, articles),
                    (words, words, words),
                    "{name} {chapter}:{verse}"
                );
                let mut linked = vec![false; usize::try_from(words).unwrap()];
                for span in spans {
                    let lexical = span.text.chars().any(char::is_alphanumeric);
                    if lexical || !span.words.is_empty() {
                        assert!(
                            lexical && span.words.len() == 1,
                            "{name} {chapter}:{verse} {span:?}"
                        );
                        let owner = &span.words[0];
                        assert_eq!((owner.chapter, owner.verse), (chapter, verse));
                        linked[usize::from(owner.position)] = true;
                    }
                }
                assert!(
                    linked.iter().all(|covered| *covered),
                    "{name} {chapter}:{verse}"
                );
                verse_total += 1;
                word_total += words;
            }
        }
        assert_eq!((verse_total, word_total), expected);
    }
    let mut files = Vec::new();
    fn visit(dir: &Path, files: &mut Vec<PathBuf>) {
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            if path.is_dir() {
                visit(&path, files);
            } else if path.extension().and_then(|s| s.to_str()) == Some("json") {
                files.push(path);
            }
        }
    }
    visit(&packet_root, &mut files);
    let expected = files
        .iter()
        .filter(|path| {
            std::fs::read_to_string(path)
                .ok()
                .and_then(|raw| serde_json::from_str::<serde_json::Value>(&raw).ok())
                .and_then(|packet| packet["review"]["translation"].as_str().map(str::to_owned))
                .is_some()
        })
        .count();
    let mut checked = 0;
    for path in files {
        let packet: serde_json::Value =
            serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap();
        let Some(translation) = packet["review"]["translation"].as_str() else {
            continue;
        };
        let book = packet["book"].as_u64().unwrap() as u8;
        let chapter = packet["chapter"].as_u64().unwrap() as u8;
        let verse = packet["verse"].as_u64().unwrap() as u8;
        let expected = haqor_core::translation::parse(translation, chapter, verse).unwrap();
        let actual = if packet["source"] == "greek" {
            bible.greek_chapter_translation(book, chapter).unwrap()
        } else {
            bible.chapter_translation(book, chapter).unwrap()
        }
        .into_iter()
        .find(|(v, _)| *v == verse)
        .unwrap()
        .1;
        assert_eq!(
            actual, expected,
            "review translation changed for {book}:{chapter}:{verse}"
        );
        if chapter == 1 && verse == 1 && packet["source"] != "greek" {
            let chapter_data = bible
                .chapter_reader_metadata(book, chapter, true, true, false, true)
                .unwrap();
            let reader = &chapter_data[&verse];
            for w in packet["words"].as_array().unwrap() {
                let pos = w["position"].as_u64().unwrap() as usize;
                let analysis = &w["analysis"];
                let contextual = packet["review"]["glosses"]
                    .as_array()
                    .into_iter()
                    .flatten()
                    .find(|g| g["position"] == w["position"])
                    .and_then(|g| g["gloss"].as_str())
                    .filter(|s| !s.is_empty())
                    .or_else(|| analysis["gloss"].as_str())
                    .expect("reviewed word gloss");
                assert_eq!(
                    reader.glosses[pos], contextual,
                    "{book}:{chapter}:{verse}.{pos}"
                );
                // The word's analysis is the reviewed OSHB reading.
                if let (Some(code), Some(parts)) =
                    (analysis["morph"].as_str(), analysis["segments"].as_str())
                {
                    let reviewed = haqor_core::bible::decode_oshb_morph(code, parts);
                    let surface = w["surface"].as_str().unwrap();
                    let stored = bible
                        .hebrew_word_info_at(surface, book, chapter, verse, pos)
                        .expect("reviewed word has an analysis");
                    assert_eq!(
                        (
                            &stored.part_of_speech,
                            &stored.form,
                            &stored.tense,
                            &stored.person,
                            &stored.gender,
                            &stored.number,
                            &stored.state,
                            &stored.obj_suffix,
                        ),
                        (
                            &reviewed.part_of_speech,
                            &reviewed.form,
                            &reviewed.tense,
                            &reviewed.person,
                            &reviewed.gender,
                            &reviewed.number,
                            &reviewed.state,
                            &reviewed.obj_suffix,
                        ),
                        "{surface} at {book}:{chapter}:{verse} {pos}"
                    );
                }
            }
        }
        checked += 1;
    }
    assert_eq!(
        checked, expected,
        "all completed tracked translations must be checked"
    );
    drop(bible);
    std::fs::remove_dir_all(temp).unwrap();
}
