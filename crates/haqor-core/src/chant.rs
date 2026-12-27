//! What the accents (טעמים) of a verse give a singer, one syllable at a time:
//! the sign governing each syllable, the stresses and the breaks.
//!
//! This follows Suzanne Haïk-Vantoura's *reading rules*: a sign below the text
//! holds until the next one, and a verse opens on the tonic. It gives the signs
//! and not their notes, so a caller can sing them in her key or any other. The
//! rules and their sources are in `doc/accents-key.md`. That study found no
//! independent support for her key, so what is sung from this is an
//! experiment, not a recovered melody. Signs above the text are left out.

use std::collections::HashMap;

use crate::bible::Bible;
use crate::romanize::{consonant, vowel};

/// A sign below the text, in the order of Haïk-Vantoura's steps from low to
/// high. Psalms, Proverbs and Job have galgal where the other books have
/// tevir, and no darga.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum ChantSign {
    Darga = 0,
    /// Tevir, or galgal in the poetic books.
    Tevir = 1,
    Silluq = 2,
    Merkha = 3,
    /// Tipeha, or dehi in the poetic books.
    Tipeha = 4,
    Atnah = 5,
    Munah = 6,
    /// Mahpakh, or yetiv in the other books.
    Mahpakh = 7,
}

/// How strongly the accents divide the text after a syllable.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
#[repr(u8)]
pub enum ChantBreak {
    #[default]
    None = 0,
    Slight = 1,
    Medium = 2,
    HalfVerse = 3,
    Verse = 4,
}

/// One syllable to sing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChantSyllable {
    /// The word's lexical position in the verse, as the reader counts words.
    pub word: u32,
    /// Romanized as [`crate::romanize`] does: the consonants before the vowel,
    /// the vowel (one of a, e, i, o, u) and the consonants closing it.
    pub onset: String,
    pub vowel: char,
    pub coda: String,
    /// The signs sung on it, one after another; mostly one.
    pub signs: Vec<ChantSign>,
    pub stressed: bool,
    /// A vocal sheva or hataf vowel, sung short.
    pub light: bool,
    pub pause: ChantBreak,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChantVerse {
    pub verse: u8,
    /// Whether the verse has the accents of Psalms, Proverbs and Job.
    pub poetic: bool,
    pub syllables: Vec<ChantSyllable>,
}

/// The accents of the divine name, which the text leaves out: the import points
/// the name as it was spoken and drops the accents with the old pointing (ADR 5).
/// Written by `scripts/divine-name-accents.pl`, which describes the format.
const NAME_ACCENTS: &str = include_str!("divine_name_accents.txt");

const SILLUQ: char = '\u{05BD}';
const ATNAH: char = '\u{0591}';
const PASEQ: char = '\u{05C0}';
const MAQAF: char = '\u{05BE}';
/// The divine name as the text points it, its first letter, and its last.
const YAHWEH: &str = "\u{05D9}\u{05B7}\u{05D4}\u{05B0}\u{05D5}\u{05B6}\u{05D4}";
const YAHWEH_YOD: &str = "\u{05D9}\u{05B7}";
const HE: &str = "\u{05D4}";
const PSALMS: u8 = 27;
const PROVERBS: u8 = 28;
const JOB: u8 = 29;

/// Whether a verse of the Tanakh (books numbered as [`Bible`] does) has the
/// poetic accents: all Psalms and Proverbs, and the speeches of Job.
pub fn has_poetic_accents(book: u8, chapter: u8, verse: u8) -> bool {
    match book {
        PSALMS | PROVERBS => true,
        JOB => (3, 2) <= (chapter, verse) && (chapter, verse) <= (42, 6),
        _ => false,
    }
}

fn is_letter(c: char) -> bool {
    ('\u{05D0}'..='\u{05EA}').contains(&c)
}

fn is_accent(c: char) -> bool {
    ('\u{0591}'..='\u{05AE}').contains(&c)
}

fn sign(c: char, poetic: bool) -> Option<ChantSign> {
    Some(match (c, poetic) {
        (SILLUQ, _) => ChantSign::Silluq,
        ('\u{05A5}', _) => ChantSign::Merkha,
        ('\u{0596}', _) | ('\u{05AD}', true) => ChantSign::Tipeha,
        (ATNAH, _) => ChantSign::Atnah,
        ('\u{05A3}', _) => ChantSign::Munah,
        ('\u{05A4}', _) | ('\u{059A}', false) => ChantSign::Mahpakh,
        ('\u{05A7}', false) => ChantSign::Darga,
        ('\u{059B}', false) | ('\u{05AA}' | '\u{05A2}', true) => ChantSign::Tevir,
        _ => return None,
    })
}

/// Whether an accent stands on the stressed syllable, rather than at the edge
/// of its word whatever the stress.
fn marks_stress(c: char) -> bool {
    is_accent(c)
        && !matches!(
            c,
            '\u{0592}'
                | '\u{0599}'
                | '\u{059A}'
                | '\u{059D}'
                | '\u{05A0}'
                | '\u{05A9}'
                | '\u{05AB}'
                | '\u{05AD}'
                | '\u{05AE}'
        )
}

/// How far a word's accents divide it from the next.
fn dividing(word: &str, poetic: bool) -> ChantBreak {
    word.chars()
        .map(|c| match (c, poetic) {
            (ATNAH, _) => ChantBreak::HalfVerse,
            ('\u{0592}'..='\u{0595}' | '\u{0597}', false) | ('\u{0597}' | '\u{05AE}', true) => {
                ChantBreak::Medium
            }
            ('\u{0596}' | '\u{0598}'..='\u{05A1}' | '\u{05AE}', false)
            | ('\u{059D}' | '\u{05A1}' | '\u{05AD}', true)
            | (PASEQ, _) => ChantBreak::Slight,
            _ => ChantBreak::None,
        })
        .max()
        .unwrap_or_default()
}

/// Each verse of a chapter with the divine name, and the marks on each
/// occurrence: those on its yod, then the rest.
fn name_accents(book: u8, chapter: u8) -> HashMap<u8, Vec<(String, String)>> {
    let marks = |hex: &str| -> String {
        (0..hex.len() / 2)
            .filter_map(|i| u32::from_str_radix(&hex[2 * i..2 * i + 2], 16).ok())
            .filter_map(|low| char::from_u32(0x0500 + low))
            .collect()
    };
    let key = format!("{book}.{chapter} ");
    let line = NAME_ACCENTS.lines().find_map(|l| l.strip_prefix(&key));
    line.unwrap_or_default()
        .split(' ')
        .filter_map(|verse| {
            let (number, names) = verse.split_once(':')?;
            let names = names
                .split(',')
                .map(|name| name.split_once('/').unwrap_or(("", name)))
                .map(|(yod, rest)| (marks(yod), marks(rest)))
                .collect();
            Some((number.parse().ok()?, names))
        })
        .collect()
}

/// Puts the divine name's accents back on it: on the yod, or on the stressed
/// last syllable.
fn accent_names(text: &str, names: &[(String, String)]) -> String {
    let mut names = names.iter();
    text.split_whitespace()
        .map(
            |word| match word.find(YAHWEH).and_then(|at| Some((at, names.next()?))) {
                Some((at, (yod, rest))) => {
                    let name = &word[at..at + YAHWEH.len()];
                    let (ya, ve) = name.split_at(YAHWEH_YOD.len());
                    let (ve, he) = ve.split_at(ve.len() - HE.len());
                    let after = &word[at + YAHWEH.len()..];
                    format!("{}{ya}{yod}{ve}{rest}{he}{after}", &word[..at])
                }
                None => word.to_string(),
            },
        )
        .collect::<Vec<_>>()
        .join(" ")
}

/// A consonant with its marks.
struct Cluster {
    letter: char,
    marks: Vec<char>,
}

impl Cluster {
    fn has(&self, mark: char) -> bool {
        self.marks.contains(&mark)
    }
    fn point(&self) -> Option<char> {
        self.marks.iter().copied().find(|&m| !vowel(m).is_empty())
    }
}

fn clusters(word: &str) -> Vec<Cluster> {
    let mut out: Vec<Cluster> = Vec::new();
    for c in word.chars() {
        if is_letter(c) {
            out.push(Cluster {
                letter: c,
                marks: Vec::new(),
            });
        } else if let Some(last) = out.last_mut() {
            last.marks.push(c);
        }
    }
    out
}

/// A word's syllables, each with the clusters whose signs it carries.
fn syllables(word: &[Cluster], position: u32) -> Vec<(ChantSyllable, Vec<usize>)> {
    let mut out: Vec<(ChantSyllable, Vec<usize>)> = Vec::new();
    let open = |onset: String, vowel: char, light: bool| ChantSyllable {
        word: position,
        onset,
        vowel,
        coda: String::new(),
        signs: Vec::new(),
        stressed: false,
        light,
        pause: ChantBreak::None,
    };
    // Vowelless consonants waiting to see whether a vowel letter follows.
    let mut waiting: Vec<usize> = Vec::new();
    let sound = |k: usize| {
        consonant(
            word[k].letter,
            word[k].has('\u{05BC}'),
            word[k].has('\u{05C2}'),
        )
    };
    let voiced = |k: usize| word[k].point().is_some() || word[k].has('\u{05BC}');
    let mut short = false;
    for (k, c) in word.iter().enumerate() {
        let last = k + 1 == word.len();
        let dagesh = c.has('\u{05BC}');
        let holam = c.has('\u{05B9}') || c.has('\u{05BA}');
        let point = c.point();
        // A vav that is itself a vowel: holam or shureq after a bare consonant,
        // or a conjunction opening the word.
        let bare_before =
            k > 0 && word[k - 1].point().is_none() && waiting.last() == Some(&(k - 1));
        if c.letter == '\u{05D5}' && (bare_before || k == 0) {
            let vowel = if holam && bare_before {
                Some('o')
            } else if dagesh && point.is_none() {
                Some('u')
            } else {
                None
            };
            if let Some(vowel) = vowel {
                let host = waiting.pop();
                close(&mut out, &mut waiting, sound, voiced);
                let onset = host.map(sound).unwrap_or_default().to_string();
                out.push((
                    open(onset, vowel, false),
                    host.into_iter().chain([k]).collect(),
                ));
                short = false;
                continue;
            }
        }
        let sheva = point == Some('\u{05B0}');
        let silent = sheva && (last || (short && !dagesh));
        let Some(point) = point.filter(|_| !silent) else {
            waiting.push(k);
            // A yod after hiriq lengthens it.
            if c.letter == '\u{05D9}' || silent {
                short = false;
            }
            continue;
        };
        close(&mut out, &mut waiting, sound, voiced);
        let light = matches!(point, '\u{05B0}'..='\u{05B3}');
        let value = vowel(point).chars().next().unwrap_or('a');
        let furtive = last
            && point == '\u{05B7}'
            && !out.is_empty()
            && matches!(c.letter, '\u{05D7}' | '\u{05E2}' | '\u{05D4}');
        let mut syllable = open(sound(k).to_string(), value, light);
        if furtive {
            syllable.coda = std::mem::take(&mut syllable.onset);
        }
        out.push((syllable, vec![k]));
        short = matches!(point, '\u{05B4}' | '\u{05B6}' | '\u{05B7}' | '\u{05BB}');
    }
    close(&mut out, &mut waiting, sound, voiced);
    // A word written with no vowel at all is still sung.
    if out.is_empty() && !word.is_empty() {
        out.push((
            open(sound(0).to_string(), 'a', false),
            (0..word.len()).collect(),
        ));
    }
    out
}

/// Ends the last syllable with the consonants still waiting, dropping the
/// letters that only lengthen its vowel.
fn close(
    out: &mut [(ChantSyllable, Vec<usize>)],
    waiting: &mut Vec<usize>,
    sound: impl Fn(usize) -> &'static str,
    voiced: impl Fn(usize) -> bool,
) {
    let Some((syllable, carried)) = out.last_mut() else {
        return;
    };
    for k in waiting.drain(..) {
        let s = sound(k);
        let silent = match s {
            "'" => true,
            // A he with no point of its own only marks the vowel before it.
            "h" => !voiced(k),
            "y" => matches!(syllable.vowel, 'i' | 'e'),
            _ => false,
        };
        if !silent {
            syllable.coda.push_str(s);
        }
        carried.push(k);
    }
}

/// The syllables of one pointed and accented verse. With `final_silluq_only`,
/// the silluq-shaped mark inside a verse is taken as meteg and not sung;
/// Haïk-Vantoura sings every one.
pub fn chant_verse(text: &str, poetic: bool, final_silluq_only: bool) -> Vec<ChantSyllable> {
    let mut out: Vec<ChantSyllable> = Vec::new();
    let mut now = ChantSign::Silluq;
    let words: Vec<&str> = text.split_whitespace().collect();
    let last_word = words.iter().rposition(|w| w.chars().any(is_letter));
    let mut position = 0;
    // An oleh whose merkha is on the next word breaks after that word.
    let mut oleh = false;
    for (i, word) in words.iter().enumerate() {
        if !word.chars().any(is_letter) {
            if word.contains(PASEQ)
                && let Some(s) = out.last_mut()
            {
                s.pause = s.pause.max(ChantBreak::Slight);
            }
            continue;
        }
        let is_last = Some(i) == last_word;
        let letters = clusters(word);
        let final_silluq = letters.iter().rposition(|c| is_last && c.has(SILLUQ));
        let mut sung = syllables(&letters, position);
        position += 1;
        let mut stress = None;
        for (n, (syllable, carried)) in sung.iter_mut().enumerate() {
            carried.sort_unstable();
            for &k in carried.iter() {
                let mut signs: Vec<(bool, ChantSign)> = letters[k]
                    .marks
                    .iter()
                    .filter(|&&m| m != SILLUQ || !final_silluq_only || final_silluq == Some(k))
                    .filter_map(|&m| sign(m, poetic).map(|s| (m == SILLUQ, s)))
                    .collect();
                // Where silluq shares a syllable it is sung last.
                signs.sort_by_key(|&(silluq, _)| silluq);
                syllable.signs.extend(signs.into_iter().map(|(_, s)| s));
                if letters[k].marks.iter().any(|&m| marks_stress(m)) || final_silluq == Some(k) {
                    stress = Some(n);
                }
            }
            if syllable.signs.is_empty() {
                syllable.signs.push(now);
            } else if let Some(&s) = syllable.signs.last() {
                now = s;
            }
        }
        let joined = word.contains(MAQAF) || !(is_last || word.chars().any(is_accent));
        let mut pause = dividing(word, poetic);
        if poetic {
            let (has_oleh, merkha) = (word.contains('\u{05AB}'), word.contains('\u{05A5}'));
            if (has_oleh || oleh) && merkha {
                pause = pause.max(ChantBreak::HalfVerse);
            }
            oleh = has_oleh && !merkha;
        }
        if is_last {
            pause = ChantBreak::Verse;
        }
        let count = sung.len();
        for (n, (mut syllable, _)) in sung.into_iter().enumerate() {
            syllable.stressed = !joined && n == stress.unwrap_or(count - 1);
            if n + 1 == count {
                syllable.pause = pause;
            }
            out.push(syllable);
        }
    }
    out
}

impl Bible {
    /// A Tanakh chapter's verses ready to sing (see [`chant_verse`]); empty for
    /// the New Testament, whose text has no accents.
    pub fn chapter_chant(
        &self,
        book: u8,
        chapter: u8,
        final_silluq_only: bool,
    ) -> rusqlite::Result<Vec<ChantVerse>> {
        if book > 39 {
            return Ok(Vec::new());
        }
        let names = name_accents(book, chapter);
        Ok(self
            .get_chapter(book, chapter, false)?
            .into_iter()
            .map(|(verse, text)| {
                let poetic = has_poetic_accents(book, chapter, verse);
                let text = match names.get(&verse) {
                    Some(names) => accent_names(&text, names),
                    None => text,
                };
                ChantVerse {
                    verse,
                    poetic,
                    syllables: chant_verse(&text, poetic, final_silluq_only),
                }
            })
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Notes with E for silluq, light syllables left out, `|` at atnah.
    fn notes(text: &str, poetic: bool) -> String {
        let mut out = String::new();
        for s in chant_verse(text, poetic, false) {
            if !s.light {
                for &sign in &s.signs {
                    out.push(b"CDEFGABc"[sign as usize] as char);
                }
            }
            if s.pause == ChantBreak::HalfVerse {
                out.push('|');
            }
        }
        out
    }

    fn spoken(text: &str) -> Vec<String> {
        chant_verse(text, true, false)
            .iter()
            .map(|s| {
                format!(
                    "{}{}{}{}",
                    s.onset,
                    s.vowel,
                    s.coda,
                    if s.stressed { "!" } else { "" }
                )
            })
            .collect()
    }

    /// Mitchell's staves of Ps 114:2-4 (JSOT 36.3, p. 373), in full vowels.
    #[test]
    fn psalm_114_is_sung_as_published() {
        assert_eq!(
            notes("הָיְתָ֣ה יְהוּדָ֣ה לְקָדְשׁ֑וֹ יִ֝שְׂרָאֵ֗ל מַמְשְׁלוֹתָֽיו׃", true),
            "EBBBBA|AAAAAE"
        );
        assert_eq!(
            notes("הַיָּ֣ם רָ֭אָה וַיָּנֹ֑ס הַ֝יַּרְדֵּ֗ן יִסֹּ֥ב לְאָחֽוֹר׃", true),
            "EBGGGGA|AAAAFFE"
        );
        assert_eq!(
            notes("הֶֽ֭הָרִים רָקְד֣וּ כְאֵילִ֑ים גְּ֝בָע֗וֹת כִּבְנֵי־ צֹֽאן׃", true),
            "GEEEEBBA|AAAAE"
        );
    }

    #[test]
    fn syllables_are_split_and_stressed() {
        assert_eq!(
            spoken("הָיְתָ֣ה יְהוּדָ֣ה לְקָדְשׁ֑וֹ"),
            [
                "ha", "ye", "ta!", "ye", "hu", "da!", "le", "ka", "de", "sho!"
            ]
        );
        assert_eq!(spoken("מֶ֣לֶךְ"), ["me!", "lekh"]);
        assert_eq!(spoken("ר֣וּחַ"), ["ru!", "ach"]);
        assert_eq!(spoken("וּבֵ֣ין"), ["u", "ven!"]);
    }

    #[test]
    fn joined_words_are_not_stressed_and_breaks_follow_the_accents() {
        let s = chant_verse("וַֽיְהִי־ א֑וֹר וְלַחֹ֖שֶׁךְ אֶחָֽד׃", false, false);
        assert!(s.iter().filter(|s| s.word == 0).all(|s| !s.stressed));
        let breaks: Vec<_> = s
            .iter()
            .map(|s| s.pause)
            .filter(|&p| p != ChantBreak::None)
            .collect();
        assert_eq!(
            breaks,
            [ChantBreak::HalfVerse, ChantBreak::Slight, ChantBreak::Verse]
        );
    }

    #[test]
    fn meteg_can_be_left_unsung() {
        let sung = |last_only| {
            chant_verse("הֶֽ֭הָרִים צֹֽאן׃", true, last_only)
                .into_iter()
                .flat_map(|s| s.signs)
                .collect::<Vec<_>>()
        };
        assert_eq!(sung(false)[..2], [ChantSign::Tipeha, ChantSign::Silluq]);
        assert_eq!(sung(true)[..2], [ChantSign::Tipeha, ChantSign::Tipeha]);
        assert_eq!(sung(true).last(), Some(&ChantSign::Silluq));
    }

    #[test]
    fn a_standing_paseq_is_not_a_word() {
        let s = chant_verse("אֱלֹהִ֤ים ׀ לָאוֹר֙", false, false);
        assert_eq!(s.last().map(|s| s.word), Some(1));
        assert_eq!(
            s.iter().rfind(|s| s.word == 0).map(|s| s.pause),
            Some(ChantBreak::Slight)
        );
    }

    #[test]
    fn the_divine_name_is_sung_with_its_own_accents() {
        let names = name_accents(1, 2);
        assert_eq!(names[&4], [(String::new(), "\u{05A5}".to_string())]);
        let text = accent_names("עֲשׂ֛וֹת יַהְוֶה אֱלֹהִ֖ים", &names[&4]);
        let s = chant_verse(&text, false, false);
        let name: Vec<_> = s.iter().filter(|s| s.word == 1).collect();
        assert_eq!(name.len(), 2);
        assert_eq!(
            (name[0].coda.as_str(), name[0].signs[0]),
            ("h", ChantSign::Tevir)
        );
        assert_eq!(
            (name[1].stressed, name[1].signs[0]),
            (true, ChantSign::Merkha)
        );
    }

    #[test]
    fn job_has_both_systems() {
        assert!(!has_poetic_accents(JOB, 3, 1));
        assert!(has_poetic_accents(JOB, 3, 2));
        assert!(has_poetic_accents(JOB, 42, 6));
        assert!(!has_poetic_accents(JOB, 42, 7));
        assert!(!has_poetic_accents(1, 1, 1));
    }
}
