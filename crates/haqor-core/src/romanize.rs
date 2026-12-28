//! Learner-facing romanization of pointed Hebrew — the tutor's "how it
//! sounds", ported from the app so cards arrive with their voicing attached
//! and the app stays presentation-only.
//!
//! This is deliberately *not* a scholarly transliteration. It makes pragmatic
//! choices so the output reads naturally for a learner: modern consonant
//! values (ח → "ch", צ → "ts"), aleph and ayin marked with an apostrophe,
//! vocal sheva voiced as "e" (silent sheva — word-final, or closing a
//! syllable after a short vowel — is dropped: לָךְ → "lakh", מִדְבָּר →
//! "midbar"), matres lectionis (a vowel-letter vav or yod) folded into the
//! vowel they lengthen, and furtive patah read before its guttural
//! (רוּחַ → "ruach"). Cantillation is ignored; spaces are kept and a maqaf
//! becomes a hyphen.
//!
//! The Peshitta New Testament is Syriac in pointed Hebrew letters and reads by
//! other rules: see [`romanize_peshitta`].
//!
//! Not to be confused with [`crate::transliterate`], the lossless SEDRA↔NT
//! Hebrew↔Syriac mapping used for storage.

use crate::bible::Bible;

/// Niqqud / dagesh / shin-sin dots we consume; cantillation (U+0591–U+05AF)
/// and meteg (U+05BD) are intentionally excluded so they're skipped as noise.
fn is_mark(c: char) -> bool {
    ('\u{05B0}'..='\u{05BC}').contains(&c) || c == '\u{05C1}' || c == '\u{05C2}' || c == '\u{05C7}'
}

fn is_base(c: char) -> bool {
    ('\u{05D0}'..='\u{05EA}').contains(&c)
}

/// A vowel point's collapsed word-level value (one of a/e/i/o/u), or "" for a
/// non-vowel mark.
pub(crate) fn vowel(c: char) -> &'static str {
    match c {
        '\u{05B0}' // sheva (voiced approximation)
        | '\u{05B1}' // hataf segol
        | '\u{05B5}' // tsere
        | '\u{05B6}' => "e", // segol
        '\u{05B2}' // hataf patah
        | '\u{05B7}' // patah
        | '\u{05B8}' => "a", // qamats
        '\u{05B4}' => "i", // hiriq
        '\u{05B3}' // hataf qamats
        | '\u{05B9}' // holam
        | '\u{05C7}' => "o", // qamats qatan
        '\u{05BB}' => "u", // qubuts
        _ => "",
    }
}

/// A vowel point's *distinguishing* respelling for a syllable quiz — a
/// friendly digraph for a long vowel (qamats "ah" vs patah "a", tsere "ey" vs
/// segol "e", holam "oh"), a superscript for the reduced vowels (sheva/hataf).
/// [`romanize`] collapses all of these to one of a/e/i/o/u, so syllable
/// voicing must keep them apart for the quiz options to differ.
pub fn vowel_vocalisation(c: char) -> &'static str {
    match c {
        '\u{05B7}' => "a",  // patah
        '\u{05B8}' => "ah", // qamats
        '\u{05B6}' => "e",  // segol
        '\u{05B5}' => "ey", // tsere
        '\u{05B4}' => "i",  // hiriq
        '\u{05B9}' => "oh", // holam
        '\u{05BB}' => "u",  // qubuts
        '\u{05B0}' => "ᵉ",  // sheva (vocal, superscript)
        '\u{05B1}' => "ᵉ",  // hataf segol
        '\u{05B2}' => "ᵃ",  // hataf patah
        '\u{05B3}' => "ᵒ",  // hataf qamats
        '\u{05C7}' => "o",  // qamats qatan
        _ => "",
    }
}

pub(crate) fn consonant(c: char, dagesh: bool, sin_dot: bool) -> &'static str {
    match c {
        '\u{05D0}' | '\u{05E2}' => "'", // alef / ayin — glottal stop
        '\u{05D1}' => {
            if dagesh {
                "b"
            } else {
                "v"
            }
        }
        '\u{05D2}' => "g",
        '\u{05D3}' => "d",
        '\u{05D4}' => "h",
        '\u{05D5}' => "v", // vav (consonantal; vowel use handled by caller)
        '\u{05D6}' => "z",
        '\u{05D7}' => "ch",
        '\u{05D8}' => "t",
        '\u{05D9}' => "y",
        // Final and medial kaf soften identically; the dagesh of a 2ms
        // suffix ־ךָּ keeps the hard value (מִמֶּךָּ → "mimeka").
        '\u{05DA}' | '\u{05DB}' => {
            if dagesh {
                "k"
            } else {
                "kh"
            }
        }
        '\u{05DC}' => "l",
        '\u{05DD}' | '\u{05DE}' => "m",
        '\u{05DF}' | '\u{05E0}' => "n",
        '\u{05E1}' => "s",
        '\u{05E3}' | '\u{05E4}' => {
            if dagesh {
                "p"
            } else {
                "f"
            }
        }
        '\u{05E5}' | '\u{05E6}' => "ts",
        '\u{05E7}' => "k",
        '\u{05E8}' => "r",
        '\u{05E9}' => {
            if sin_dot {
                "s"
            } else {
                "sh"
            }
        }
        '\u{05EA}' => "t",
        _ => "",
    }
}

/// Group the code points into clusters: each base consonant carries its
/// trailing marks; spaces and maqaf become their own one-element separators.
fn clusters(text: &str) -> Vec<Vec<char>> {
    let mut out: Vec<Vec<char>> = Vec::new();
    for c in text.chars() {
        if is_base(c) {
            out.push(vec![c]);
        } else if is_mark(c) {
            if let Some(last) = out.last_mut()
                && is_base(last[0])
            {
                last.push(c);
            }
        } else if c == ' ' {
            out.push(vec![' ']);
        } else if c == '\u{05BE}' {
            out.push(vec!['\u{05BE}']); // maqaf
        }
        // everything else (cantillation, sof pasuq, paseq, …) is dropped
    }
    out
}

/// True if no base-consonant cluster follows index `k` before a separator/end —
/// i.e. `k` is the last consonant of its word.
fn word_final(clusters: &[Vec<char>], k: usize) -> bool {
    match clusters.get(k + 1) {
        // A word's consonants are contiguous, so the next cluster decides it:
        // another base consonant means more letters follow; a separator means
        // this is the end.
        Some(next) => !is_base(next[0]),
        None => true,
    }
}

/// The onset sound of a single consonant glyph, for voicing a teaching
/// syllable (e.g. building `הֶ` → "he"). Unlike [`romanize`] this bypasses
/// the word-level heuristics (mater folding, furtive patah, vav-as-vowel),
/// which need neighbouring clusters and could otherwise swallow a lone host
/// consonant. A dagesh or sin dot carried in the glyph is honoured (בּ →
/// "b", שׂ → "s"); a bare begadkefat letter takes its soft value (ב → "v").
pub fn consonant_onset(glyph: &str) -> &'static str {
    let mut chars = glyph.chars();
    let Some(c) = chars.next() else { return "" };
    if !is_base(c) {
        return "";
    }
    let dagesh = glyph.chars().any(|m| m == '\u{05BC}');
    let sin_dot = glyph.chars().any(|m| m == '\u{05C2}');
    consonant(c, dagesh, sin_dot)
}

/// The voiced reading of a teaching syllable — `host`'s onset plus `vowel`'s
/// distinguishing respelling (בּ + qamats → "bah") — for a vowel quiz option.
pub fn voiced_syllable(host: &str, vowel: char) -> String {
    format!("{}{}", consonant_onset(host), vowel_vocalisation(vowel))
}

/// The voiced reading of a one-syllable string: a base consonant with its dot
/// marks (dagesh, sin/shin dot — e.g. בּ or שׂ) and a single vowel point, in
/// any combining order. The onset scan ignores the vowel and the vowel scan
/// ignores the dots, so no positional split is needed.
pub fn voiced_syllable_str(syllable: &str) -> String {
    match syllable
        .chars()
        .find(|&c| !vowel_vocalisation(c).is_empty())
    {
        Some(v) => voiced_syllable(syllable, v),
        None => consonant_onset(syllable).to_string(),
    }
}

/// Romanize pointed Hebrew text word-by-word (see the module docs for the
/// conventions). Cantillation is skipped; a maqaf becomes a hyphen.
/// Whether a vowel point is short — the kind that closes its syllable on the
/// next vowel-less consonant, making that consonant's sheva silent (the hiriq
/// of מִדְבָּר silences the dalet's sheva: "midbar", not "midebar"). Qamats
/// is treated as long: the corpus never marks qamats qatan, and a vocal "e"
/// is the safer guess under a long vowel.
fn is_short_vowel(m: char) -> bool {
    matches!(m, '\u{05B4}' | '\u{05B6}' | '\u{05B7}' | '\u{05BB}')
}

/// Romanize Hebrew, or the Aramaic of the Old Testament. The New Testament's
/// words want [`romanize_peshitta`].
pub fn romanize(text: &str) -> String {
    let clusters = clusters(text);
    let mut out = String::new();
    let mut last_vowel = "";
    // Whether the previous cluster ended in a short vowel (no mater) — the
    // condition under which a following sheva closes the syllable silently.
    let mut last_short = false;

    for (k, cl) in clusters.iter().enumerate() {
        let base = cl[0];

        if base == ' ' {
            out.push(' ');
            last_vowel = "";
            last_short = false;
            continue;
        }
        if base == '\u{05BE}' {
            out.push('-');
            last_vowel = "";
            last_short = false;
            continue;
        }

        let marks = &cl[1..];
        let dagesh = marks.contains(&'\u{05BC}');
        let sin_dot = marks.contains(&'\u{05C2}');
        let is_last = word_final(&clusters, k);
        // A sheva is silent word-finally (לָךְ → "lakh") or when it closes a
        // syllable after a short vowel (מִדְבָּר → "midbar") — unless its
        // consonant carries dagesh forte, whose second half opens a new
        // syllable (הַמְּלָכִים keeps its "e"). Word-initially and after a
        // long vowel or another sheva it stays vocal.
        let silent_sheva = marks.contains(&'\u{05B0}') && (is_last || (last_short && !dagesh));
        let vowels: Vec<&str> = marks
            .iter()
            .filter(|&&m| !(silent_sheva && m == '\u{05B0}'))
            .map(|&m| vowel(m))
            .filter(|v| !v.is_empty())
            .collect();
        let vstr = vowels.concat();

        // Vav serving as a vowel letter: holam male (וֹ → o) or shuruq (וּ → u).
        if base == '\u{05D5}' {
            if marks.contains(&'\u{05B9}') {
                out.push('o');
                last_vowel = "o";
                last_short = false;
                continue;
            }
            if dagesh && vowels.is_empty() {
                out.push('u');
                last_vowel = "u";
                last_short = false;
                continue;
            }
            // A consonantal vav with no point at all mid-word is a
            // defectively written holam (עָון → "avon", מִצְות → "mitsvot") —
            // fully pointed text gives every consonant a vowel or sheva.
            if marks.is_empty() && !is_last {
                out.push_str("vo");
                last_vowel = "o";
                last_short = false;
                continue;
            }
        }

        if base == '\u{05D9}' && vowels.is_empty() && !dagesh {
            // Yod as a mater lengthening a preceding hiriq (…ִי): fold into
            // the "i" — and the vowel is long now, so a following sheva
            // stays vocal.
            if last_vowel == "i" {
                last_short = false;
                continue;
            }
            // The silent yod of the 3ms plural suffix ־ָיו (עָלָיו →
            // "'alav"): qamats, then yod, then a bare word-final vav.
            if last_vowel == "a"
                && clusters
                    .get(k + 1)
                    .is_some_and(|n| n.len() == 1 && n[0] == '\u{05D5}')
                && word_final(&clusters, k + 1)
            {
                continue;
            }
        }

        // Furtive patah under a final guttural is sounded *before* it
        // (רוּחַ → ruach).
        if is_last
            && marks.contains(&'\u{05B7}')
            && (base == '\u{05D7}' || base == '\u{05E2}' || base == '\u{05D4}')
        {
            out.push('a');
            out.push_str(consonant(base, dagesh, sin_dot));
            last_vowel = "";
            last_short = false;
            continue;
        }

        out.push_str(consonant(base, dagesh, sin_dot));
        out.push_str(&vstr);
        last_vowel = vowels.last().copied().unwrap_or("");
        last_short = marks
            .iter()
            .rev()
            .copied()
            .find(|&m| !vowel(m).is_empty() || m == '\u{05B0}')
            .is_some_and(is_short_vowel);
    }

    out
}

/// The Syriac linea occultans as the New Testament text stores it (see
/// [`crate::transliterate`]): it follows the letter it stands under.
const LINEA: char = '_';

const QAMATS: char = '\u{05B8}';

/// Qamats, the Syriac zqapha: "a", but "o" where a vav follows to spell it.
const LONG_A: &str = "ā";

/// One letter of a Peshitta word: what it is, its vowel (or ""), its hardening
/// dot, and whether a linea occultans stands under it.
struct SyriacLetter {
    base: char,
    vowel: &'static str,
    dagesh: bool,
    linea: bool,
}

/// Whether the linea under `letter` leaves it unsounded. SEDRA writes the same
/// line for the marhetana, which only says that a letter has no vowel (the mem
/// of אֵשתַּמ_עו), so the letters it truly silences are picked out here.
fn linea_silences(letter: char, next: Option<char>, first: bool) -> bool {
    if next == Some(letter) {
        return true; // written twice, said once: עַמ_מֵא → "'ame"
    }
    match letter {
        'ה' => next != Some('ר'),       // not אֵזדַּה_ר
        'א' => next != Some('ל'),       // not אֵשתַּא_ל
        'נ' => next != Some('ש'),       // not אֵתכַּנ_שו
        'ד' | 'ר' => next == Some('ת'), // חַד_תָא → "chata", בַּר_ת → "bat"
        'ח' => first,                   // the enclitic ח_נַנ → "nan"
        'ל' | 'ו' => true,              // אֵזַל_ת → "'ezat"
        _ => false,
    }
}

/// Romanize the Peshitta New Testament as it is spoken. Its words are stored as
/// pointed Hebrew letters but are spelled as Syriac is. Consonants and vowels are
/// written as [`romanize`] writes them, except that a consonantal vav is "w".
/// What differs is how the bare letters are read:
///
/// - a vav after qubuts, and a yod after hiriq or tsere, only lengthen it
///   (יֵשֻוע → "yeshu'"), and a vav after qamats makes it "o" (פֵּטרָוס →
///   "petros"); after another vowel they close a diphthong (יַומָא → "yawma",
///   בַּיתָא → "bayta");
/// - an opening vav, the prefix "and", is "u" (ולָא → "ula"), and "w" when it
///   carries a vowel itself (וַהוָא → "wahwa");
/// - a closing vav or yod after a vowelless consonant is written but not said
///   (שׁמַעו → "shma'", קֻומי → "kum", מָרי → "mar");
/// - an aleph without a vowel only carries the one before it and is not said
///   (מֵלתָא → "melta", וֵאמַר → "wemar"), so an apostrophe is always a sound;
/// - letters silenced by a linea occultans are dropped, as is the whole ־הי of
///   the suffix "his" (אִיתַוה_י → "'itaw"). The enclitic ה_וָא is so "wa" and
///   the full verb הוָא "hwa".
///
/// Give it the *stored* text, which has the linea: the display form
/// ([`crate::transliterate::hebrew_display`]) has lost it, and reads the same
/// but for the letters it would have silenced. [`Bible::verse_translit`] does so
/// for a whole verse.
pub fn romanize_peshitta(text: &str) -> String {
    let mut out = String::new();
    let mut word: Vec<SyriacLetter> = Vec::new();
    for c in text.chars() {
        if is_base(c) {
            word.push(SyriacLetter {
                base: c,
                vowel: "",
                dagesh: false,
                linea: false,
            });
        } else if c == ' ' || c == '-' || c == '\u{05BE}' {
            romanize_syriac_word(&word, &mut out);
            word.clear();
            out.push(if c == ' ' { ' ' } else { '-' });
        } else if let Some(letter) = word.last_mut() {
            match c {
                LINEA => letter.linea = true,
                '\u{05BC}' => letter.dagesh = true,
                QAMATS => letter.vowel = LONG_A,
                _ if !vowel(c).is_empty() => letter.vowel = vowel(c),
                _ => {} // rafe and seyame change no sound
            }
        }
    }
    romanize_syriac_word(&word, &mut out);
    out
}

/// Whether the letters after a qamats open with a bare vav that spells "o",
/// past a bare aleph (תָּאומַא → "toma"). Before a yod the vav is a consonant
/// instead (הָויָא → "hawya").
fn vav_spells_o(rest: &[SyriacLetter]) -> bool {
    let bare = |l: &SyriacLetter, base| l.base == base && l.vowel.is_empty();
    let rest = match rest {
        [aleph, after @ ..] if bare(aleph, 'א') => after,
        _ => rest,
    };
    match rest {
        [vav, after @ ..] => bare(vav, 'ו') && after.first().is_none_or(|l| l.base != 'י'),
        [] => false,
    }
}

fn romanize_syriac_word(word: &[SyriacLetter], out: &mut String) {
    // The suffix "his" after a diphthong or long vowel: its he and yod are both
    // silent. The enclitic ה_י "she is", a word of its own, is not it, nor is
    // אַלָהי "my God", whose he follows a full consonant.
    let word = match word {
        [stem @ .., before, he, yod]
            if he.base == 'ה'
                && he.vowel.is_empty()
                && yod.base == 'י'
                && yod.vowel.is_empty()
                && (he.linea || (before.vowel.is_empty() && matches!(before.base, 'ו' | 'י'))) =>
        {
            &word[..stem.len() + 1]
        }
        _ => word,
    };

    // The vowel still sounding: a bare aleph or a silenced letter does not
    // close it (בֻּאורכָא → "burcha").
    let mut last_vowel = "";
    let start = out.len();
    for (k, letter) in word.iter().enumerate() {
        let next = word.get(k + 1);
        if letter.linea && linea_silences(letter.base, next.map(|n| n.base), k == 0) {
            let sounded = if letter.vowel == LONG_A {
                "a"
            } else {
                letter.vowel
            };
            out.push_str(sounded);
            if !sounded.is_empty() {
                last_vowel = sounded;
            }
            continue;
        }
        let first = out.len() == start;
        if letter.vowel.is_empty() {
            let sound = match (letter.base, last_vowel) {
                ('ו', _) if first => Some(if next.is_some() { "u" } else { "w" }),
                ('ו', "u") => Some(""),
                ('ו', "o") => Some(""),
                ('ו', "") if next.is_none() => Some(""),
                ('י', "i" | "e") => Some(""),
                ('י', "") if next.is_none() && !first => Some(""),
                // One with a line here is the marhetana's, and is sounded.
                // Before a vav that is itself "u" it parts two vowels.
                ('א', _)
                    if !letter.linea && !next.is_some_and(|n| n.base == 'ו' && n.vowel == "u") =>
                {
                    Some("")
                }
                _ => None,
            };
            if let Some(sound) = sound {
                out.push_str(sound);
                continue;
            }
        }
        // The "u" of חזַאוֻה_י is written on the vav that spells it.
        let spells_u = letter.base == 'ו'
            && letter.vowel == "u"
            && k > 0
            && word[k - 1].base == 'א'
            && word[k - 1].vowel.is_empty()
            && next.is_none_or(|n| n.base != 'ו');
        if !spells_u {
            out.push_str(match letter.base {
                'ו' => "w",
                base => consonant(base, letter.dagesh, false),
            });
        }
        let sounded = match letter.vowel {
            LONG_A if vav_spells_o(&word[k + 1..]) => "o",
            LONG_A => "a",
            v => v,
        };
        out.push_str(sounded);
        if !sounded.is_empty() || letter.base != 'א' {
            last_vowel = sounded;
        }
    }
}

impl Bible {
    /// How a verse sounds, for a learner: [`romanize`] for the Old Testament,
    /// [`romanize_peshitta`] for the New (in the Peshitta, not the Greek). One
    /// romanized word for each word of [`Bible::get`].
    pub fn verse_translit(&self, book: u8, chapter: u8, verse: u8) -> rusqlite::Result<String> {
        if book < 40 {
            Ok(romanize(&self.get(book, chapter, verse)?))
        } else {
            Ok(romanize_peshitta(
                &self.peshitta_stored(book, chapter, verse)?,
            ))
        }
    }

    /// A New Testament verse as it is stored, linea occultans and all, which
    /// [`Bible::get`] drops for display. The Syriac text keeps everything, and
    /// converts back exactly.
    pub(crate) fn peshitta_stored(
        &self,
        book: u8,
        chapter: u8,
        verse: u8,
    ) -> rusqlite::Result<String> {
        Ok(crate::transliterate::syriac_to_hebrew(
            &self.get_syriac(book, chapter, verse)?,
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn common_words_read_naturally() {
        assert_eq!(romanize("שָׁלוֹם"), "shalom");
        assert_eq!(romanize("בַּיִת"), "bayit");
        assert_eq!(romanize("תּוֹרָה"), "torah"); // final he voiced
        assert_eq!(romanize("בְּרֵאשִׁית"), "bere'shit"); // aleph → '
    }

    #[test]
    fn dagesh_hardens_begadkefat() {
        assert_eq!(romanize("בּ"), "b");
        assert_eq!(romanize("ב"), "v");
        assert_eq!(romanize("כּ"), "k");
        assert_eq!(romanize("כ"), "kh");
    }

    #[test]
    fn sin_vs_shin_dot() {
        assert_eq!(romanize("שׁ"), "sh");
        assert_eq!(romanize("שׂ"), "s");
    }

    #[test]
    fn furtive_patah_is_read_before_the_guttural() {
        assert_eq!(romanize("רוּחַ"), "ruach");
    }

    #[test]
    fn maqaf_becomes_a_hyphen() {
        assert_eq!(romanize("עַל־כֵּן"), "'al-ken"); // ayin → '
    }

    #[test]
    fn silent_sheva_is_dropped() {
        // Word-final sheva (the 2fs suffix hosts of the pronoun drill).
        assert_eq!(romanize("לָךְ"), "lakh");
        assert_eq!(romanize("עִמָּךְ"), "'imakh");
        // A sheva closing a syllable after a short vowel is silent…
        assert_eq!(romanize("מִדְבָּר"), "midbar");
        // …but stays vocal word-initially, and under dagesh forte.
        assert_eq!(romanize("בְּרֵאשִׁית"), "bere'shit");
        assert_eq!(romanize("הַמְּלָכִים"), "hamelakhim");
    }

    #[test]
    fn silent_yod_of_the_3ms_plural_suffix() {
        assert_eq!(romanize("עָלָיו"), "'alav");
        assert_eq!(romanize("אֵלָיו"), "'elav");
        assert_eq!(romanize("דְּבָרָיו"), "devarav");
        // A word-final consonantal yod still sounds (גּוֹי "goy").
        assert_eq!(romanize("גּוֹי"), "goy");
    }

    #[test]
    fn defective_holam_on_consonantal_vav() {
        // The corpus writes these with a bare, vowel-less vav; the missing
        // holam must still be read.
        assert_eq!(romanize("עָון"), "'avon");
        assert_eq!(romanize("מִצְות"), "mitsvot");
        assert_eq!(romanize("מִצְותָיו"), "mitsvotav");
    }

    #[test]
    fn final_kaf_and_pe_honour_dagesh() {
        assert_eq!(romanize("מִמֶּךָּ"), "mimeka"); // ־ךָּ hard k
        assert_eq!(romanize("מִמְּךָ"), "mimekha"); // ־ךָ soft kh
    }

    #[test]
    fn spaces_between_words_are_kept() {
        assert_eq!(romanize("בַּיִת שָׁלוֹם"), "bayit shalom");
    }

    #[test]
    fn cantillation_is_ignored() {
        // Genesis 1:1 opener with an accent mark on the first word.
        assert_eq!(romanize("בְּרֵאשִׁ֖ית"), "bere'shit");
    }

    /// Romanize a Peshitta word given in SEDRA's letters, as the text stores it.
    fn peshitta(sedra: &str) -> String {
        romanize_peshitta(&crate::transliterate::sedra_to_hebrew(sedra))
    }

    #[test]
    fn peshitta_words_as_shown() {
        for (word, sound) in [
            ("יֵשֻוע", "yeshu'"),
            ("להֻון", "lhun"),
            ("רֻוחָא", "rucha"),
            ("מַלכֻּותָא", "malkuta"),
            ("קֻומי", "kum"),
            ("יַומָנָא", "yawmana"),
            ("הֻו", "hu"),
            ("פֵּטרָוס", "petros"),
            ("מֵלתָא", "melta"),
            ("אַלָהָא", "'alaha"),
            ("לַחמָא", "lachma"),
            ("ולָא", "ula"),
            ("אִיתַוהי", "'itaw"),
            ("דֵּין", "den"),
        ] {
            assert_eq!(romanize_peshitta(word), sound, "{word}");
        }
    }

    #[test]
    fn peshitta_vowel_letters() {
        for (word, sound) in [
            ("OeAMaR", "wemar"),    // "and" with a vowel of its own
            ("OC,aD,", "ukhad"),    // and without
            ("NeHOuON", "nehwun"),  // a consonantal vav, then a silent one
            ("NeHO;oN", "nehwyan"), // a bare vav that is no vowel
            ("HoO;oA", "hawya"),    // nor is one before a yod
            ("T'oAOMaA", "toma"),   // the vowel letter past a bare aleph
            ("B'uAORKoA", "burcha"),
            ("KZaAOuH_;", "chza'u"), // qubuts on the vav that spells it
            ("HoNaO", "hanaw"),
            ("Ho;", "hay"),
            ("WMaEO", "shma'"), // the plural verb's silent ending
            ("B'iA;D,eH", "bideh"),
            ("B'aR-;oONaA", "bar-yona"),
        ] {
            assert_eq!(peshitta(word), sound, "{word}");
        }
    }

    #[test]
    fn peshitta_linea_occultans() {
        for (word, sound) in [
            ("H_OoA", "wa"), // the enclitic "was"
            ("HOoA", "hwa"), // the full verb
            ("H_uO", "u"),
            ("H_O", "w"),
            ("H_;", "y"),
            ("A_NoWoA", "nasha"),
            ("AaN_T'uON", "'atun"),
            ("MD,i;N_T'oA", "mdita"),
            ("T'aLMi;D,aOH_;", "talmidaw"),
            ("NeKZe;OH_;", "nechzew"),
            ("KZo;H_;", "chzay"),
            ("AaLoH;", "'alah"), // "my God": its he is sounded
            ("EaM_MeA", "'ame"),
            ("B'aR_T,", "bat"),
            ("AeWT'aM_EO", "'eshtam'"), // a marhetana: the mem is sounded
            ("AeZD'aH_RO", "'ezdahr"),
        ] {
            assert_eq!(peshitta(word), sound, "{word}");
        }
    }

    #[test]
    fn whole_verses_are_voiced_by_testament() {
        let data = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
        if !data.join("haqor.db").exists() {
            return;
        }
        let bible = Bible::open(&data).expect("open data dbs");
        let voiced = |b, c, v| bible.verse_translit(b, c, v).expect("a verse");
        assert_eq!(
            voiced(43, 1, 1),
            "brishit 'itaw wa melta uhu melta 'itaw wa lwat 'alaha \
             walaha 'itaw wa hu melta"
        );
        // The Old Testament reads as it always has.
        assert_eq!(
            voiced(1, 1, 1),
            romanize(&bible.get(1, 1, 1).expect("Genesis 1:1"))
        );
        assert!(voiced(1, 1, 1).starts_with("bere'shit bara' 'elohim"));
        // A word for each word of the text shown.
        for (book, chapter, verse) in [(40, 1, 21), (45, 8, 28), (66, 22, 20)] {
            let text = bible.get(book, chapter, verse).expect("a verse");
            assert_eq!(
                voiced(book, chapter, verse).split(' ').count(),
                text.split(' ').count()
            );
        }
    }

    #[test]
    fn onset_voices_a_lone_consonant() {
        // Word-level heuristics must NOT apply to a syllable host.
        assert_eq!(consonant_onset("ה"), "h");
        assert_eq!(consonant_onset("מ"), "m");
        assert_eq!(consonant_onset("ח"), "ch");
        assert_eq!(consonant_onset("ב"), "v"); // bare host: soft begadkefat
        assert_eq!(consonant_onset("א"), "'"); // aleph
        assert_eq!(consonant_onset("ע"), "'"); // ayin
    }

    #[test]
    fn onset_honours_dot_marks_carried_by_the_glyph() {
        assert_eq!(consonant_onset("בּ"), "b"); // dagesh hardens begadkefat
        assert_eq!(consonant_onset("כּ"), "k");
        assert_eq!(consonant_onset("פּ"), "p");
        assert_eq!(consonant_onset("שׁ"), "sh"); // shin dot
        assert_eq!(consonant_onset("שׂ"), "s"); // sin dot
    }

    #[test]
    fn non_consonants_have_no_onset() {
        assert_eq!(consonant_onset(""), "");
        assert_eq!(consonant_onset("ֶ"), ""); // a bare vowel point
    }

    #[test]
    fn voiced_syllables_keep_vowel_lengths_apart() {
        assert_eq!(voiced_syllable("בּ", '\u{05B8}'), "bah"); // qamats
        assert_eq!(voiced_syllable("בּ", '\u{05B7}'), "ba"); // patah
        assert_eq!(voiced_syllable("ב", '\u{05B8}'), "vah"); // soft bet
        assert_eq!(voiced_syllable("שׂ", '\u{05B9}'), "soh"); // sin + holam
        assert_eq!(voiced_syllable("שׁ", '\u{05B0}'), "shᵉ"); // shin + sheva
        assert_eq!(voiced_syllable("ח", '\u{05B2}'), "chᵃ"); // hataf patah
    }

    #[test]
    fn voiced_syllable_str_splits_marks_from_the_vowel() {
        assert_eq!(voiced_syllable_str("בְּ"), "bᵉ"); // bet+dagesh+sheva
        assert_eq!(voiced_syllable_str("שֹׂ"), "soh"); // shin+sin-dot+holam
        assert_eq!(voiced_syllable_str("רֶ"), "re");
        assert_eq!(voiced_syllable_str("ב"), "v"); // bare consonant
        assert_eq!(voiced_syllable_str(""), "");
    }
}
