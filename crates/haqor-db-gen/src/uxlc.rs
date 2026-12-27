//! UXLC (Unicode/XML Leningrad Codex) OT source parser.
//!
//! Ported from `bm_tools.uxlc.bible`. Each OT book is one XML file under
//! `src_texts/UXLC/Books/`. The 39 books are listed in canonical (Haqor)
//! order together with their UXLC filename stem.

use std::collections::BTreeMap;
use std::path::Path;

use anyhow::{Context, Result};
use quick_xml::events::Event;

/// Canonical OT book order → UXLC filename stem. Book number is the 1-based
/// index into this list.
pub const OT_BOOKS: &[&str] = &[
    "Genesis",
    "Exodus",
    "Leviticus",
    "Numbers",
    "Deuteronomy",
    "Joshua",
    "Judges",
    "Samuel_1",
    "Samuel_2",
    "Kings_1",
    "Kings_2",
    "Isaiah",
    "Jeremiah",
    "Ezekiel",
    "Hosea",
    "Joel",
    "Amos",
    "Obadiah",
    "Jonah",
    "Micah",
    "Nahum",
    "Habakkuk",
    "Zephaniah",
    "Haggai",
    "Zechariah",
    "Malachi",
    "Psalms",
    "Proverbs",
    "Job",
    "Song_of_Songs",
    "Ruth",
    "Lamentations",
    "Ecclesiastes",
    "Esther",
    "Daniel",
    "Ezra",
    "Nehemiah",
    "Chronicles_1",
    "Chronicles_2",
];

/// Hebrew maqaf (U+05BE) — the word-joining hyphen.
const MAQAF: char = '\u{05BE}';

/// Strip a stray *word-internal* maqaf, one with a Hebrew letter still to come.
///
/// UXLC joins two words by trailing a maqaf on each `<w>`, so a maqaf is never
/// legitimately word-internal. The Leningrad source carries exactly one such
/// artifact: Psalm 67:2 spells יָאֵר as `יָאֵ֥־<x>c</x>ר`, the maqaf stranded on
/// the fragment before an inline editorial note. With the note dropped the
/// maqaf lands mid-word, and any downstream maqaf-splitting tokeniser (the
/// surface generator, and ../haqor's word-info panel) then breaks the word into
/// the stub יָאֵ and a bogus one-letter ר. Removing the internal maqaf restores
/// the WLC reading יָאֵר. A trailing maqaf (כָּל־, the normal word-joiner) is
/// kept untouched.
fn strip_internal_maqaf(word: &str) -> String {
    if !word.contains(MAQAF) {
        return word.to_string();
    }
    let chars: Vec<char> = word.chars().collect();
    chars
        .iter()
        .enumerate()
        .filter(|&(i, &c)| {
            !(c == MAQAF
                && chars[i + 1..]
                    .iter()
                    .any(|&d| (0x05D0..=0x05EA).contains(&(d as u32))))
        })
        .map(|(_, &c)| c)
        .collect()
}

/// A handful of UXLC `<w>` elements erroneously fuse two orthographic words
/// into one token with no separator (neither space nor maqaf) — e.g. Num 12:9
/// "וַיִּחַר אַף" is stored as the single glued `<w>וַיִּחַרְאַף`. The morphhb WLC
/// keeps these as two `<w>`, and so should we: a glued token is both
/// un-analysable by the morphology generator and visibly wrong in the app's
/// verse text. Keyed on the accent-stripped form (so the rule is robust to
/// ta'amim/meteg placement); the value is the restored space-separated words.
/// Deliberately precise — the legitimate one-word הַלְלוּיָהּ (shureq) does not
/// match the erroneous sheva-pointed הַלְלְויָהּ here.
fn split_glued_word(word: &str) -> Option<&'static str> {
    // (glued form, restored split). The glued keys are written in the readable
    // vowel-then-dagesh order; `glue_key` makes the comparison robust to UXLC's
    // dagesh-then-vowel mark ordering (and stray accents/meteg).
    const FIXES: &[(&str, &str)] = &[
        // וַיִּחַר אַף "and (the) anger burned" (Num 12:9; 2Sam 6:7 drops the sheva)
        ("וַיִּחַרְאַף", "וַיִּחַר אַף"),
        ("וַיִּחַראַף", "וַיִּחַר אַף"),
        // אֲבִי עַד "Everlasting Father" (Isa 9:5)
        ("אֲבִיעַד", "אֲבִי עַד"),
        // הַלְלוּ יָהּ "praise Yah" (Ps 106:1)
        ("הַלְלְויָהּ", "הַלְלוּ יָהּ"),
        // לְמַ בָּרִאשׁוֹנָה "because at the first" (1Chr 15:13)
        ("לְמַבָּרִאשׁוֹנָה", "לְמַ בָּרִאשׁוֹנָה"),
    ];
    let key = glue_key(word);
    FIXES
        .iter()
        .find(|(glued, _)| glue_key(glued) == key)
        .map(|(_, split)| *split)
}

/// YHWH consonant skeleton (yod, he, vav, he) — the divine name.
const YHWH: [char; 4] = ['\u{05D9}', '\u{05D4}', '\u{05D5}', '\u{05D4}'];

/// Proclitic consonants that may attach to the front of the divine name: the
/// conjunction vav and the inseparable prepositions lamed / bet / kaf / mem
/// (one or two of them, e.g. וּבַ in וּבַיהוָה), the he that asks a question
/// (Jer 8:19) and the relative shin (Ps 144:15).
const PROCLITICS: [char; 7] = [
    '\u{05D5}', '\u{05DC}', '\u{05D1}', '\u{05DB}', '\u{05DE}', '\u{05D4}', '\u{05E9}',
];

/// The reconstructed pronunciation pointing of the divine name, "Yahweh"
/// (yod-patah, he-sheva, vav-segol, he).
const YAHWEH: &str = "\u{05D9}\u{05B7}\u{05D4}\u{05B0}\u{05D5}\u{05B6}\u{05D4}";

/// Restore the divine name's pronounced vocalisation. See ADR 0005.
///
/// The Masoretes never wrote the spoken vowels of the Tetragrammaton; they
/// pointed the consonants יהוה with the vowels of the *substitute* read in its
/// place — usually אֲדֹנָי ("Adonai"), giving יְהוָה, or אֱלֹהִים when Adonai
/// already stands adjacent, giving יְהוִה (with plene יְהֹוָה/יְהֹוִה and the
/// hataf-segol יֱהוִה variants). Romanising those points yields the non-word
/// "yehva", which misleads a reader-tutor and obscures the name. We re-point the
/// consonants to their reconstructed pronunciation יַהְוֶה ("Yahweh").
///
/// Matches the bare name and any form behind up to two proclitics (לַיהוָה,
/// וַיהוָה, מֵיְהוָה, וּבַיהוָה …): the proclitic letters and their pointing are
/// kept, only the four name-consonants are re-pointed. A trailing maqaf joining
/// the name to the next word is preserved. Returns `None` (leave untouched) for
/// anything else — the consonant string יהוה is, in the Masoretic text, reserved
/// for the divine name (יְהוּדָה "Judah" carries a dalet and does not match).
fn repoint_divine_name(word: &str) -> Option<String> {
    let bases: Vec<(usize, char)> = word
        .char_indices()
        .filter(|&(_, c)| (0x05D0..=0x05EA).contains(&(c as u32)))
        .collect();
    // YHWH, optionally behind one or two proclitic consonants.
    if !(4..=6).contains(&bases.len()) {
        return None;
    }
    let (prefix, name) = bases.split_at(bases.len() - 4);
    if name.iter().map(|&(_, c)| c).ne(YHWH)
        || prefix.iter().any(|&(_, c)| !PROCLITICS.contains(&c))
    {
        return None;
    }
    // Keep the proclitic (consonants + pointing) up to the name's yod, substitute
    // the canonical pointing for the four name-consonants, then keep whatever
    // follows the final he past its accents (a word-joining maqaf, if any).
    let name_start = name[0].0;
    let after_he = name[3].0 + '\u{05D4}'.len_utf8();
    let suffix = word[after_he..]
        .find(|c: char| !matches!(c as u32, 0x0591..=0x05AF | 0x05BD))
        .map_or("", |off| &word[after_he + off..]);
    Some(format!("{}{YAHWEH}{}", &word[..name_start], suffix))
}

/// Order-insensitive match key: drop cantillation accents and meteg, then sort
/// the combining marks within each consonant cluster, so a vowel-then-dagesh
/// spelling compares equal to UXLC's dagesh-then-vowel one.
fn glue_key(word: &str) -> Vec<char> {
    let mut out: Vec<char> = Vec::new();
    let mut cluster: Vec<char> = Vec::new();
    let flush = |cluster: &mut Vec<char>, out: &mut Vec<char>| {
        cluster.sort_unstable();
        out.append(cluster);
    };
    for c in word.chars() {
        let cp = c as u32;
        if matches!(cp, 0x0591..=0x05AF | 0x05BD) {
            continue; // cantillation accent / meteg
        }
        if (0x05D0..=0x05EA).contains(&cp) {
            flush(&mut cluster, &mut out); // base letter → close prior cluster
            out.push(c);
        } else {
            cluster.push(c); // point (vowel / dagesh / sin-shin dot)
        }
    }
    flush(&mut cluster, &mut out);
    out
}

/// A single verse: book, chapter, verse, and the space-joined words.
pub struct Verse {
    pub book: u8,
    pub chapter: u8,
    pub verse: u8,
    pub words: String,
    /// The *ketiv* readings this verse carries, if any — the written forms that
    /// `words` shows the qere for instead.
    pub ketivs: Vec<Ketiv>,
}

/// One *ketiv* — what the consonantal text writes where the running text shows
/// what the Masoretes say to read.
///
/// The two are not paired word-for-word: Ezek 42:9 answers two written words
/// with two read ones and then one with one, Deut 5:10 answers one with two,
/// 2 Chr 34:6 answers two with one. So a ketiv is anchored to a *range* of the
/// running text rather than to a single word.
pub struct Ketiv {
    /// Token index in the verse of the first qere word this stands behind, in
    /// the same token space the corpus uses everywhere else: split on
    /// whitespace and maqaf, tokens without a Hebrew letter skipped.
    pub position: u16,
    /// How many running-text tokens the ketiv answers to.
    ///
    /// Zero for the eight *ketiv wela qere* — written, but explicitly not read,
    /// so there is nothing in the running text at all. `position` is then where
    /// the word would have stood, and a reader that shows it is showing
    /// something between two words rather than under one.
    pub span: u16,
    /// The written form, space-joined when the ketiv is more than one word.
    /// Usually bare consonants: the Masoretes did not point what they did not
    /// read.
    pub text: String,
}

/// Parse every OT book and return verses in book/chapter/verse order.
pub fn parse_all(books_dir: &Path) -> Result<Vec<Verse>> {
    let mut verses = Vec::new();
    for (idx, stem) in OT_BOOKS.iter().enumerate() {
        let book = (idx + 1) as u8;
        let path = books_dir.join(format!("{stem}.xml"));
        parse_book(&path, book, &mut verses)
            .with_context(|| format!("parsing OT book {stem} ({})", path.display()))?;
    }
    Ok(verses)
}

/// How many corpus tokens one assembled `<w>`/`<q>` contributes.
///
/// This has to agree exactly with the tokenising the rest of the pipeline does
/// (`hebrew_db`, `occurrences`), because [`Ketiv::position`] indexes into the
/// positions that tokenising produces: whitespace and maqaf separate, and a
/// token with no Hebrew letter — a lone paseq — takes no position. Most words
/// count 1; a maqaf-joined `<w>` still counts 1 because the maqaf trails it,
/// and the handful of glued words this module splits count 2.
fn corpus_tokens(assembled: &str) -> u16 {
    let tokens = assembled
        .split(|c: char| c.is_whitespace() || c == MAQAF)
        .filter(|t| t.chars().any(|c| (0x05D0..=0x05EA).contains(&(c as u32))))
        .count();
    u16::try_from(tokens).unwrap_or(u16::MAX)
}

/// One verse under construction, with the ketiv group currently open.
#[derive(Default)]
struct VerseAcc {
    words: Vec<String>,
    /// Corpus tokens contributed so far; the position the next token will take.
    tokens: u16,
    ketivs: Vec<Ketiv>,
    /// Written words of the group being read, empty when no group is open.
    pending: Vec<String>,
    /// Token position where the open group's qere begins.
    pending_at: u16,
    /// Tokens the open group's qere has contributed.
    pending_span: u16,
    /// Whether the open group has seen a qere yet. A `k` arriving after one
    /// starts a fresh group rather than extending this one — Ezek 42:9 writes
    /// `k k q q k q`, which is a two-for-two followed by a one-for-one.
    pending_read: bool,
}

impl VerseAcc {
    /// Close the open ketiv group, if there is one.
    fn flush_ketiv(&mut self) {
        if self.pending.is_empty() {
            return;
        }
        self.ketivs.push(Ketiv {
            position: self.pending_at,
            span: self.pending_span,
            text: std::mem::take(&mut self.pending).join(" "),
        });
        self.pending_span = 0;
        self.pending_read = false;
    }

    /// Record a written (ketiv) word.
    fn push_ketiv(&mut self, text: String) {
        if self.pending_read {
            self.flush_ketiv();
        }
        if self.pending.is_empty() {
            // Where the qere will land, and — for a ketiv that is never read —
            // where the word would have stood.
            self.pending_at = self.tokens;
        }
        self.pending.push(text);
    }

    /// Record a running-text word: an ordinary `w`, or a `q` standing in for the
    /// open group's ketiv.
    fn push_word(&mut self, text: String, is_qere: bool) {
        let tokens = corpus_tokens(&text);
        if is_qere && !self.pending.is_empty() {
            self.pending_read = true;
            self.pending_span += tokens;
        } else {
            // An ordinary word ends any open group, including a ketiv that
            // never got a qere.
            self.flush_ketiv();
        }
        self.tokens += tokens;
        self.words.push(text);
    }
}

/// Parse one UXLC book file, appending its verses to `out`.
fn parse_book(path: &Path, book: u8, out: &mut Vec<Verse>) -> Result<()> {
    let mut reader = crate::xml::Reader::open(path)?;

    // chapter -> verse -> accumulator. BTreeMap keeps numeric order regardless
    // of the order elements appear in the source (mirrors the Python sort()).
    let mut chapters: BTreeMap<u8, BTreeMap<u8, VerseAcc>> = BTreeMap::new();

    let mut chapter: u8 = 0;
    let mut verse: u8 = 0;
    let mut in_word = false;
    let mut in_ketiv = false;
    let mut in_verse = false;
    let mut word = String::new();

    loop {
        match reader.next()? {
            Event::Start(e) => match e.name().as_ref() {
                "c" => chapter = attr_n(&e)?,
                "v" => {
                    verse = attr_n(&e)?;
                    in_verse = true;
                    chapters
                        .entry(chapter)
                        .or_default()
                        .entry(verse)
                        .or_default();
                }
                // `w` is an ordinary word; `q` is a qere — the form the
                // Masoretes direct the reader to say in place of what the
                // consonantal text has written. Both belong to the running
                // text of a reading edition, so both are collected the same
                // way. A qere may span a different number of words than the
                // ketiv it replaces (one for two, two for one), which is why
                // this keys off the elements themselves rather than pairing
                // them up.
                "w" | "q" => {
                    in_word = true;
                    word.clear();
                }
                // `k` is a ketiv: superseded by its qere and so not read, and
                // for the eight *ketiv wela qere* (Jer 38:16, 2 Kgs 5:18, Ruth
                // 3:12 …) not read at all. It stays out of the running text
                // either way, and is recorded alongside it so a reader can show
                // what the consonantal text actually writes.
                "k" => {
                    in_ketiv = true;
                    word.clear();
                }
                // Section markers, a scribal note, and the large/small/
                // suspended letters, which wrap a letter *inside* a `w` and so
                // are already carried by the text events below.
                "samekh" | "pe" | "reversednun" | "x" | "s" => {}
                // Anything else inside a verse is text this parser does not
                // know how to place. Silently ignoring it is what lost every
                // qere in the corpus, so an unrecognised element is an error
                // rather than a shrug: a UXLC revision that introduces one
                // fails the build instead of quietly shrinking the text.
                other if in_verse => {
                    anyhow::bail!(
                        "unhandled UXLC element <{}> inside {} {chapter}:{verse} — \
                         decide whether it belongs in the running text",
                        other,
                        path.display(),
                    );
                }
                _ => {}
            },
            Event::End(e) => {
                let name = e.name();
                if name.as_ref() == "v" {
                    in_verse = false;
                    // A verse cannot end mid-group, but a ketiv that is never
                    // read has nothing following it to close the group either.
                    chapters
                        .entry(chapter)
                        .or_default()
                        .entry(verse)
                        .or_default()
                        .flush_ketiv();
                } else if name.as_ref() == "k" {
                    in_ketiv = false;
                    let written = std::mem::take(&mut word);
                    chapters
                        .entry(chapter)
                        .or_default()
                        .entry(verse)
                        .or_default()
                        .push_ketiv(written);
                } else if name.as_ref() == "w" || name.as_ref() == "q" {
                    in_word = false;
                    let assembled = strip_internal_maqaf(&std::mem::take(&mut word));
                    let assembled = split_glued_word(&assembled).map_or(assembled, str::to_string);
                    let assembled = repoint_divine_name(&assembled).unwrap_or(assembled);
                    chapters
                        .entry(chapter)
                        .or_default()
                        .entry(verse)
                        .or_default()
                        .push_word(assembled, name.as_ref() == "q");
                }
            }
            Event::Text(t) if in_word || in_ketiv => {
                let text = t.xml10_content();
                // Keep only Hebrew fragments, dropping nested <x> note text.
                // Mirrors the Python `e > "z"` filter: UTF-8 byte ordering
                // matches code-point ordering for this comparison.
                if text.as_ref() > "z" {
                    word.push_str(text.as_ref());
                }
            }
            Event::Eof => break,
            _ => {}
        }
    }

    for (chapter, vmap) in chapters {
        for (verse, acc) in vmap {
            out.push(Verse {
                book,
                chapter,
                verse,
                words: acc.words.join(" "),
                ketivs: acc.ketivs,
            });
        }
    }

    Ok(())
}

/// Read the `n` attribute of an element as a number.
fn attr_n(e: &quick_xml::events::BytesStart) -> Result<u8> {
    let attr = e
        .try_get_attribute("n")?
        .context("element missing `n` attribute")?;
    let value = attr.normalized_value(crate::xml::VERSION)?;
    Ok(value.parse()?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_only_word_internal_maqaf() {
        // Ps 67:2 יָאֵ֥־ר → the stray internal maqaf is removed, recovering יָאֵר.
        assert_eq!(strip_internal_maqaf("יָאֵ֥־ר"), "יָאֵ֥ר");
        // A trailing maqaf (the normal word-joiner, e.g. כָּל־) is left untouched.
        assert_eq!(strip_internal_maqaf("כָּל־"), "כָּל־");
        // A word with no maqaf is returned verbatim.
        assert_eq!(strip_internal_maqaf("שָׁמַיִם"), "שָׁמַיִם");
    }

    #[test]
    fn repoints_divine_name_and_its_variants() {
        // All qere-perpetuum pointings of the bare name → reconstructed Yahweh.
        for src in ["יְהוָה", "יְהוִה", "יְהֹוָה", "יְהֹוִה", "יֱהוִה"]
        {
            assert_eq!(repoint_divine_name(src).as_deref(), Some(YAHWEH));
        }
        // Cantillation on the bare name is dropped with the old pointing.
        assert_eq!(repoint_divine_name("יְהוָ֖ה").as_deref(), Some(YAHWEH));
    }

    #[test]
    fn repoints_proclitic_forms_keeping_the_prefix() {
        // The proclitic and its vowel survive; only the name is re-pointed.
        assert_eq!(repoint_divine_name("הַיהוָה").as_deref(), Some("הַיַהְוֶה"));
        assert_eq!(repoint_divine_name("שֶׁיֲהוָה").as_deref(), Some("שֶׁיַהְוֶה"));
        assert_eq!(repoint_divine_name("לַיהוָה").as_deref(), Some("לַיַהְוֶה"));
        assert_eq!(repoint_divine_name("וַיהוָה").as_deref(), Some("וַיַהְוֶה"));
        assert_eq!(repoint_divine_name("בַּיהוָה").as_deref(), Some("בַּיַהְוֶה"));
        assert_eq!(repoint_divine_name("מֵיְהוָה").as_deref(), Some("מֵיַהְוֶה"));
        // Two proclitics (vav + bet).
        assert_eq!(repoint_divine_name("וּבַיהוָה").as_deref(), Some("וּבַיַהְוֶה"));
    }

    #[test]
    fn leaves_other_words_untouched() {
        // Judah shares the yod-he-vav skeleton but carries a dalet.
        assert_eq!(repoint_divine_name("יְהוּדָה"), None);
        assert_eq!(repoint_divine_name("בִּיהוּדָה"), None);
        // The short form יָהּ (Yah) is only two consonants — not the Tetragrammaton.
        assert_eq!(repoint_divine_name("יָהּ"), None);
        assert_eq!(repoint_divine_name("שָׁמַיִם"), None);
    }
}
