//! What the accents (טעמים) of a verse give a singer, one syllable at a time:
//! the sign governing each syllable, the stresses and the breaks.
//!
//! This follows Suzanne Haïk-Vantoura's *reading rules*: a sign below the text
//! holds until the next one, and a verse opens on the tonic. It gives the signs
//! and not their notes, so a caller can sing them in her key or any other. The
//! rules and their sources are in `doc/accents-key.md`. That study found no
//! independent support for her key, so what is sung from this is an
//! experiment, not a recovered melody.
//!
//! Signs above the text are ornaments of the note already sounding, lasting no
//! longer than their syllable. Their figures are from her own account of them
//! (*The Music of the Bible Revealed*, pp. 233-243, 259-278 and 329-346).

use std::borrow::Cow;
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

/// One note of a syllable: a sign's note, or an ornament's step from it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ChantNote {
    pub sign: ChantSign,
    /// How far from the sign's note, in half degrees of the scale: 2 is the
    /// next degree up, and an odd number a semitone above the degree below it.
    pub offset: i8,
}

/// How the consonants are said. The divine name is Yahweh either way.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ChantSpeech {
    /// As in modern Hebrew.
    #[default]
    Modern,
    /// With the older sounds modern Hebrew has lost, written `w ḥ ʿ ṭ ṣ q`, and
    /// the soft `ḡ ḏ ṯ`: the values of the Tiberian pointing, but for vav, which
    /// is the still older w. A letter that stood for two sounds (ʿ and ġ, ḥ and
    /// ḫ) has the one the pointing knows.
    Old,
}

impl ChantSpeech {
    fn consonant(self, letter: char, dagesh: bool, sin_dot: bool) -> &'static str {
        match (self, letter) {
            (Self::Old, '\u{05D5}') => "w",
            (Self::Old, '\u{05D7}') => "ḥ",
            (Self::Old, '\u{05D8}') => "ṭ",
            (Self::Old, '\u{05E2}') => "ʿ",
            (Self::Old, '\u{05E5}' | '\u{05E6}') => "ṣ",
            (Self::Old, '\u{05E7}') => "q",
            (Self::Old, '\u{05D2}') if !dagesh => "ḡ",
            (Self::Old, '\u{05D3}') if !dagesh => "ḏ",
            (Self::Old, '\u{05EA}') if !dagesh => "ṯ",
            _ => consonant(letter, dagesh, sin_dot),
        }
    }
}

/// One syllable to sing.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChantSyllable {
    /// The word's lexical position in the verse, as the reader counts words.
    pub word: u32,
    /// Its letters as written, with their points and accents. A letter that
    /// both closes one syllable and opens the next goes with the next.
    pub text: String,
    /// Romanized as [`crate::romanize`] does, or see [`ChantSpeech::Old`]: the consonants before the vowel,
    /// the vowel (one of a, e, i, o, u) and the consonants closing it.
    pub onset: String,
    pub vowel: char,
    pub coda: String,
    /// The signs below the text sung on it, one after another; mostly one.
    pub signs: Vec<ChantSign>,
    /// The same with the ornaments of the signs above the text.
    pub ornate: Vec<ChantNote>,
    pub stressed: bool,
    /// A vocal sheva or hataf vowel, sung short.
    pub light: bool,
    pub pause: ChantBreak,
    /// Whether its word is selah, a direction to the singers of unknown meaning.
    pub selah: bool,
    /// Whether it belongs to "for his kindness is for ever", which Scripture
    /// has the people answer with (Ezra 3:11, Ps 118:1-4; see
    /// `doc/singing-in-scripture.md`).
    pub refrain: bool,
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
/// "For his kindness is for ever", by its consonants; Ps 136:3 has it without
/// the vav.
const REFRAINS: [[&str; 3]; 2] = [["כי", "לעולם", "חסדו"], ["כי", "לעלם", "חסדו"]];
const SELAH: &str = "סלה";
const SEGOL: char = '\u{05B6}';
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
        ('\u{05A5}', _) | ('\u{05A6}', false) => ChantSign::Merkha,
        ('\u{0596}', _) | ('\u{05AD}', true) => ChantSign::Tipeha,
        (ATNAH, _) => ChantSign::Atnah,
        ('\u{05A3}', _) => ChantSign::Munah,
        ('\u{05A4}', _) | ('\u{059A}', false) => ChantSign::Mahpakh,
        ('\u{05A7}', false) => ChantSign::Darga,
        ('\u{059B}', false) | ('\u{05AA}', _) | ('\u{05A2}', true) => ChantSign::Tevir,
        _ => return None,
    })
}

/// The figure of a sign above the text, in half degrees from the note it
/// adorns. The double merkha, though below, also has one.
fn ornament(c: char, poetic: bool, on: ChantSign) -> &'static [i8] {
    match (c, poetic) {
        // Qadma and pashta are one shape, and so are geresh and its early form.
        ('\u{05A8}' | '\u{0599}', _) => &[2],
        ('\u{059C}' | '\u{059D}', _) => &[4],
        ('\u{0594}', _) | ('\u{0597}', true) => &[-2],
        ('\u{0597}', false) => &[0, -2],
        ('\u{059E}', _) => &[4, 0, 4],
        ('\u{0595}', _) => &[-2, -4],
        ('\u{05A1}', _) => &[4, 2],
        ('\u{05A9}', _) => &[2, 4, 6],
        ('\u{05A0}', _) => &[6, 4, 2],
        ('\u{059F}', _) => &[6, 4, 2, 0, 2, 4, 6],
        // Zarqa and tsinnor.
        ('\u{0598}' | '\u{05AE}', _) => &[-2, 2],
        ('\u{0592}', _) => &[-2, 0, -2],
        ('\u{0593}', _) => &[-4, -3, -2],
        ('\u{05AB}', _) => &[6, 0],
        // Iluy leaps a fifth up, or from a note already high a fourth down. She
        // does not say how high; munah and mahpakh are taken as high here.
        ('\u{05AC}', _) if matches!(on, ChantSign::Munah | ChantSign::Mahpakh) => &[-6],
        ('\u{05AC}', _) => &[8],
        ('\u{05A6}', false) => &[0, 2],
        _ => &[],
    }
}

/// Signs written before their word, sung before any sign below its first
/// letter, and those written after it.
fn prepositive(c: char) -> bool {
    matches!(c, '\u{059D}' | '\u{05A0}')
}
fn postpositive(c: char) -> bool {
    matches!(c, '\u{0592}' | '\u{0599}' | '\u{05A9}' | '\u{05AE}')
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

/// A word with the divine name pointed as it was spoken, where the text has it
/// pointed for the word read instead: databases built before the import knew
/// every prefix have two such (Jer 8:19, Ps 144:15).
fn respoken(word: &str) -> Option<String> {
    let letters: Vec<_> = word.char_indices().filter(|&(_, c)| is_letter(c)).collect();
    let name = letters.last_chunk::<4>()?;
    if name.map(|(_, c)| c) != ['\u{05D9}', '\u{05D4}', '\u{05D5}', '\u{05D4}'] {
        return None;
    }
    let after: String = word[name[3].0 + HE.len()..]
        .chars()
        .filter(|&c| !is_accent(c) && c != SILLUQ)
        .collect();
    Some(format!("{}{YAHWEH}{after}", &word[..name[0].0]))
}

/// Puts the divine name's accents back on it: on the yod, on the stressed last
/// syllable, or on the final he for those written after their word.
fn accent_names(text: &str, names: &[(String, String)]) -> String {
    let mut names = names.iter();
    text.split_whitespace()
        .map(|word| {
            let respoken = (!word.contains(YAHWEH)).then(|| respoken(word)).flatten();
            respoken.map_or(Cow::Borrowed(word), Cow::Owned)
        })
        .map(
            |word| match word.find(YAHWEH).and_then(|at| Some((at, names.next()?))) {
                Some((at, (yod, rest))) => {
                    let name = &word[at..at + YAHWEH.len()];
                    let (ya, ve) = name.split_at(YAHWEH_YOD.len());
                    let (ve, he) = ve.split_at(ve.len() - HE.len());
                    let (end, rest): (String, String) =
                        rest.chars().partition(|&c| postpositive(c));
                    let after = &word[at + YAHWEH.len()..];
                    format!("{}{ya}{yod}{ve}{rest}{he}{end}{after}", &word[..at])
                }
                None => word.into_owned(),
            },
        )
        .collect::<Vec<_>>()
        .join(" ")
}

/// A consonant with its marks and whatever punctuation follows it.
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

/// Where the vav of the divine name is in a word, if it has the name.
fn name_vav(word: &[Cluster]) -> Option<usize> {
    let name = clusters(YAHWEH);
    let at = word.windows(name.len()).position(|w| {
        w.iter()
            .zip(&name)
            .all(|(a, b)| a.letter == b.letter && a.point() == b.point())
    })?;
    Some(at + 2)
}

/// A word's syllables, each with the clusters whose signs it carries.
fn syllables(
    word: &[Cluster],
    position: u32,
    speech: ChantSpeech,
) -> Vec<(ChantSyllable, Vec<usize>)> {
    let mut out: Vec<(ChantSyllable, Vec<usize>)> = Vec::new();
    let open = |onset: String, vowel: char, light: bool| ChantSyllable {
        word: position,
        text: String::new(),
        onset,
        vowel,
        coda: String::new(),
        signs: Vec::new(),
        ornate: Vec::new(),
        stressed: false,
        light,
        pause: ChantBreak::None,
        selah: false,
        refrain: false,
    };
    // Vowelless consonants waiting to see whether a vowel letter follows.
    let mut waiting: Vec<usize> = Vec::new();
    let name_vav = name_vav(word);
    let sound = |k: usize| {
        if name_vav == Some(k) {
            return "w";
        }
        speech.consonant(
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
pub fn chant_verse(
    text: &str,
    poetic: bool,
    final_silluq_only: bool,
    speech: ChantSpeech,
) -> Vec<ChantSyllable> {
    let mut out: Vec<ChantSyllable> = Vec::new();
    let mut now = ChantSign::Silluq;
    let words: Vec<&str> = text.split_whitespace().collect();
    let last_word = words.iter().rposition(|w| w.chars().any(is_letter));
    let mut position = 0;
    let mut bare: Vec<String> = Vec::new();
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
        let mut sung = syllables(&letters, position, speech);
        position += 1;
        bare.push(word.chars().filter(|&c| is_letter(c)).collect());
        // Pointed otherwise, the same letters are "he trampled" (Lam 1:15).
        let selah = bare.last().is_some_and(|w| w == SELAH) && word.contains(SEGOL);
        let mut stress = None;
        for (n, (syllable, carried)) in sung.iter_mut().enumerate() {
            carried.sort_unstable();
            for &k in carried.iter() {
                syllable.text.push(letters[k].letter);
                syllable.text.extend(&letters[k].marks);
            }
            for &k in carried.iter() {
                let marks = &letters[k].marks;
                let opens = k == carried[0];
                let adorn = |notes: &mut Vec<ChantNote>, m: char, sign: ChantSign| {
                    let mut figure = ornament(m, poetic, sign);
                    let plain = ChantNote { sign, offset: 0 };
                    // Past the syllable's first letter, the plain note is heard
                    // before the ornament.
                    if notes.is_empty() && !opens && figure.first().is_some_and(|&f| f != 0) {
                        notes.push(plain);
                    }
                    if notes.last() == Some(&plain) && figure.first() == Some(&0) {
                        figure = &figure[1..];
                    }
                    notes.extend(figure.iter().map(|&offset| ChantNote { sign, offset }));
                };
                for &m in marks.iter().filter(|&&m| prepositive(m)) {
                    adorn(&mut syllable.ornate, m, now);
                }
                let mut signs: Vec<(bool, ChantSign)> = marks
                    .iter()
                    .filter(|&&m| m != SILLUQ || !final_silluq_only || final_silluq == Some(k))
                    .filter_map(|&m| sign(m, poetic).map(|s| (m == SILLUQ, s)))
                    .collect();
                // Where silluq shares a syllable it is sung last.
                signs.sort_by_key(|&(silluq, _)| silluq);
                for (_, sign) in signs {
                    now = sign;
                    syllable.signs.push(sign);
                    syllable.ornate.push(ChantNote { sign, offset: 0 });
                }
                for &m in marks.iter().filter(|&&m| !prepositive(m)) {
                    adorn(&mut syllable.ornate, m, now);
                }
                // A sign written after its word is written twice where the
                // stress falls earlier, first on the stress.
                let doubled =
                    |m: char| postpositive(m) && letters[k + 1..].iter().any(|after| after.has(m));
                if marks.iter().any(|&m| marks_stress(m) || doubled(m)) || final_silluq == Some(k) {
                    stress = Some(n);
                }
            }
            if syllable.signs.is_empty() {
                syllable.signs.push(now);
            }
            if syllable.ornate.is_empty() {
                syllable.ornate.push(ChantNote {
                    sign: now,
                    offset: 0,
                });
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
            syllable.selah = selah;
            if n + 1 == count {
                syllable.pause = pause;
            }
            out.push(syllable);
        }
    }
    for (at, _) in bare
        .windows(3)
        .enumerate()
        .filter(|(_, w)| REFRAINS.iter().any(|r| *w == r))
    {
        for s in out.iter_mut() {
            s.refrain |= (at..at + 3).contains(&(s.word as usize));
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
        speech: ChantSpeech,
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
                    syllables: chant_verse(&text, poetic, final_silluq_only, speech),
                }
            })
            .collect())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sing(text: &str, poetic: bool, final_silluq_only: bool) -> Vec<ChantSyllable> {
        chant_verse(text, poetic, final_silluq_only, ChantSpeech::Modern)
    }

    /// Notes with E for silluq, light syllables left out, `|` at atnah.
    fn notes(text: &str, poetic: bool) -> String {
        let mut out = String::new();
        for s in sing(text, poetic, false) {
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

    /// The notes of each syllable with its ornaments, in the white-note scale
    /// from low C, `#` for a half degree.
    fn ornate(text: &str, poetic: bool) -> Vec<String> {
        sing(text, poetic, false)
            .iter()
            .map(|s| {
                s.ornate
                    .iter()
                    .map(|n| {
                        let half = 2 * n.sign as i8 + n.offset;
                        let name = b"ABCDEFGabcdefg"[(half.div_euclid(2) + 2) as usize] as char;
                        format!("{name}{}", if half % 2 != 0 { "#" } else { "" })
                    })
                    .collect()
            })
            .collect()
    }

    /// Mitchell's staves of Gen 22:11, Exod 3:4 and Ps 114:2 (JSOT 36.3, pp.
    /// 367, 368 and 373).
    #[test]
    fn ornaments_are_sung_as_published() {
        assert_eq!(
            ornate("וַיִּקְרָ֨א אֵלָ֜יו מַלְאַ֤ךְ יְהוָה֙ מִן־ הַשָּׁמַ֔יִם וַיֹּ֖אמֶר", false),
            [
                "E", "E", "F", "E", "G", "E", "c", "c", "cd", "c", "c", "c", "b", "c", "c", "G",
                "G"
            ]
        );
        let s = ornate("לִרְא֑וֹת וַיִּקְרָא֩ אֵלָ֨יו אֱלֹהִ֜ים מִתּ֣וֹךְ הַסְּנֶ֗ה", false);
        assert_eq!(
            s,
            [
                "E", "a", "a", "a", "abcd", "a", "b", "a", "a", "c", "a", "b", "b", "b", "ba"
            ]
        );
        assert_eq!(ornate("לְקָדְשׁ֑וֹ יִ֝שְׂרָאֵ֗ל מַמְשְׁלוֹתָֽיו׃", true)[4..7], ["c", "a", "G"]);
    }

    /// Figures from Haïk-Vantoura's own examples: pp. 280, 283, 267, 270, 272,
    /// 274, 275, 277, 341, 343 and 344, here on munah (b) or as she has them.
    #[test]
    fn each_sign_above_has_its_figure() {
        let on = |sign: char, poetic| ornate(&format!("בָ֣ בָ{sign}"), poetic)[1].clone();
        for (sign, figure) in [
            ('\u{059E}', "dbd"),
            ('\u{0595}', "aG"),
            ('\u{05A1}', "dc"),
            ('\u{05A9}', "cde"),
            ('\u{05A0}', "edc"),
            ('\u{059F}', "edcbcde"),
            ('\u{05AE}', "ac"),
            ('\u{0592}', "aba"),
            ('\u{0593}', "GG#a"),
            ('\u{0597}', "ba"),
        ] {
            assert_eq!(on(sign, false), figure, "{:04X}", sign as u32);
        }
        assert_eq!(on('\u{0597}', true), "a");
        assert_eq!(on('\u{05AB}', true), "eb");
        assert_eq!(on('\u{05AC}', true), "F");
        assert_eq!(ornate("בָ֖ בָ֬", true)[1], "d");
        assert_eq!(ornate("בָ֦", false), ["FG"]);
    }

    #[test]
    fn an_early_geresh_comes_before_the_sign_below_it() {
        // Mitchell's note 46: C from the atnah before, then E.
        assert_eq!(ornate("בָ֑ בָֽ֝", true), ["a", "cE"]);
    }

    #[test]
    fn a_doubled_pashta_marks_the_stress() {
        let s = sing("מֶ֙לֶךְ֙", false, false);
        assert_eq!([s[0].stressed, s[1].stressed], [true, false]);
        assert_eq!(ornate("מֶ֙לֶךְ֙", false), ["F", "EF"]);
    }

    #[test]
    fn each_syllable_keeps_its_letters() {
        let text = "וַֽיְהִי־ א֑וֹר וּבֵ֣ין לְקָדְשׁ֑וֹ ר֣וּחַ בְּרֵאשִׁ֖ית אֶחָֽד׃";
        let sung = sing(text, false, false);
        let written: Vec<_> = sung.iter().map(|s| s.text.as_str()).collect();
        assert_eq!(written.concat(), text.replace(' ', ""));
        assert_eq!(written[written.len() - 5..], ["בְּ", "רֵא", "שִׁ֖ית", "אֶ", "חָֽד׃"]);
    }

    fn spoken(text: &str) -> Vec<String> {
        sing(text, true, false)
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

    #[test]
    fn the_old_sounds_are_told_apart_and_the_name_is_always_yahweh() {
        let said = |text: &str, speech| {
            chant_verse(text, false, false, speech)
                .iter()
                .map(|s| format!("{}{}{}", s.onset, s.vowel, s.coda))
                .collect::<Vec<_>>()
                .join("-")
        };
        for (text, modern, old) in [
            ("יַהְוֶה", "yah-we", "yah-we"),
            ("וַיהִי לַיַהְוֶה־", "vay-hi-la-yah-we", "way-hi-la-yah-we"),
            ("חֶסֶד", "che-sed", "ḥe-seḏ"),
            ("קֹדֶשׁ", "ko-desh", "qo-ḏesh"),
            ("צַדִּיק", "tsa-dik", "ṣa-diq"),
            ("טוֹב", "tov", "ṭov"),
            ("שָׁמַע", "sha-ma", "sha-maʿ"),
            ("רוּחַ", "ru-ach", "ru-aḥ"),
            ("בֵּית", "bet", "beṯ"),
        ] {
            assert_eq!(said(text, ChantSpeech::Modern), modern, "{text}");
            assert_eq!(said(text, ChantSpeech::Old), old, "{text}");
        }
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
        let s = sing("וַֽיְהִי־ א֑וֹר וְלַחֹ֖שֶׁךְ אֶחָֽד׃", false, false);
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
            sing("הֶֽ֭הָרִים צֹֽאן׃", true, last_only)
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
        let s = sing("אֱלֹהִ֤ים ׀ לָאוֹר֙", false, false);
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
        let s = sing(&text, false, false);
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
    fn the_name_is_yahweh_after_any_prefix() {
        for (book, chapter, verse, text) in [(13, 8, 19, "הַֽיהוָה֙"), (27, 144, 15, "שֶׁיֲהוָ֥ה")]
        {
            let text = format!(
                "{} אָֽב",
                accent_names(text, &name_accents(book, chapter)[&verse])
            );
            let s = sing(&text, false, false);
            let said: Vec<_> = s
                .iter()
                .map(|s| format!("{}{}{}", s.onset, s.vowel, s.coda))
                .collect();
            assert_eq!(said[1..3], ["yah", "we"]);
            assert!(s[2].stressed);
        }
    }

    #[test]
    fn the_refrain_and_selah_are_known_by_their_words() {
        let words = |text: &str, wanted: fn(&ChantSyllable) -> bool| {
            let mut words: Vec<u32> = sing(text, true, false)
                .iter()
                .filter(|s| wanted(s))
                .map(|s| s.word)
                .collect();
            words.dedup();
            words
        };
        let psalm = "הוֹד֣וּ לַיַהְוֶה כִּי־ ט֑וֹב כִּ֖י לְעוֹלָ֣ם חַסְדּֽוֹ׃";
        assert_eq!(words(psalm, |s| s.refrain), [4, 5, 6]);
        assert_eq!(words("אֵ֤ין יְֽשׁוּעָ֓תָה לּ֬וֹ בֵֽאלֹהִ֬ים סֶֽלָה׃", |s| s.selah), [4]);
        // "He trampled" (Lam 1:15), and "rock".
        assert!(words("סִלָּ֨ה כׇל־אַבִּירַ֤י סֶ֥לַע", |s| s.selah).is_empty());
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
