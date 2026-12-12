//! Import the unfoldingWord® Literal Text, aligned word by word to the Hebrew.
//!
//! The ULT (unfoldingWord, CC BY-SA 4.0) is a literal English translation in
//! the line of the ASV. Its USFM wraps every English word in `\zaln-s`
//! milestones naming the Hebrew word or words it renders: their text
//! (`x-content`) and which occurrence of that text in the verse they are
//! (`x-occurrence`). Those Hebrew words are the unfoldingWord Hebrew Bible's
//! (UHB, CC BY-SA 4.0), which is also fetched, because neither text numbers
//! verses as Haqor's does: both follow the English numbering, so that
//! Malachi 4:1 is Haqor's 3:19 and a psalm's title is not its first verse.
//! `scripts/fetch-unfoldingword.sh` downloads the two and [`prepare`] reduces
//! them to the words and alignments the build reads, vendored in
//! `src_texts/unfoldingWord`.
//!
//! So the import goes by words, not references. The UHB's words, book by
//! book, are lined up against the corpus by their letters: the UHB is derived
//! from the same Leningrad text, and differs where it writes the ketiv
//! (Haqor's text is the qere), divides a word differently, or adds a verse
//! Leningrad lacks (Nehemiah 7:68). Each alignment then names a UHB word, and
//! through it a word of the corpus; and each English verse is filed under the
//! Haqor verse most of its words render.
//!
//! The New Testament goes the same way. The ULT's is aligned to the
//! unfoldingWord Greek New Testament (UGNT, CC BY-SA 4.0), a critical text,
//! whose words are lined up against the Textus Receptus (`greek_word`) by
//! their letters, unaccented. Where the two differ the TR's words go without
//! English, and English rendering a word the TR lacks renders nothing; a TR
//! verse the ULT has no English for at all (the Comma Johanneum) is given
//! Haqor's own, from [`SUPPLEMENT`].
//!
//! The results are two tables, one row per verse, written in the compact form
//! [`haqor_core::translation`] reads. `translation_verse` is the English of
//! the text the reader shows: the ULT for the Hebrew, and for the Peshitta
//! Murdock's translation ([`crate::murdock`]). Murdock remains the readable
//! fallback for every unreviewed Peshitta verse;
//! `src_texts/Haqor-Peshitta/translation.tsv` contains only reviewed, word-linked
//! overrides. A verse absent from this file remains unaligned. Missing
//! source files fail the build rather than silently discarding reviewed links.
//! `greek_translation_verse` is the ULT's New Testament,
//! its links naming words of the TR.

use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result, bail};
use haqor_core::data_support::bare_letters;
use log::{debug, info};
use rusqlite::{Connection, OptionalExtension, params};

use crate::runtime_db::pack_ref;

const PESHITTA_TRANSLATION: &str = "Haqor-Peshitta/translation.tsv";

pub const SCHEMA: &str = "
DROP TABLE IF EXISTS translation_verse;
DROP TABLE IF EXISTS greek_translation_verse;
CREATE TABLE translation_verse(ref INTEGER PRIMARY KEY, text BLOB NOT NULL);
CREATE TABLE greek_translation_verse(ref INTEGER PRIMARY KEY, text BLOB NOT NULL);
";

/// The English Haqor gives ἐκκλησία whatever a translation says: the
/// ecclesia, the assembly of those called out, not a "church". Applied to
/// every verse the build stores, and to the TR's English word by word.
pub(crate) const ECCLESIA: [(&str, &str); 2] = [("church", "ecclesia"), ("churches", "ecclesias")];

/// The English Haqor gives כִּפֶּר and the words made from it in the Old
/// Testament: what they say, a covering, not "atonement", a word made in
/// English for the at-one-ment the covering brings. The כַּפֹּרֶת is the
/// covering lid, not an "atonement lid", and יוֹם הַכִּפֻּרִים the Day of
/// Covering. Longer phrases first: see [`replace_words`].
pub(crate) const COVERING: [(&str, &str); 14] = [
    ("an atonement lid", "a covering lid"),
    ("atonement lid", "covering lid"),
    ("make atonement", "make a covering"),
    ("makes atonement", "makes a covering"),
    ("made atonement", "made a covering"),
    ("making atonement", "making a covering"),
    ("atonement", "covering"),
    ("atonements", "coverings"),
    ("atone for", "make a covering for"),
    ("atone", "make a covering"),
    ("is atoned for", "is covered over"),
    ("atoned for", "covered over"),
    ("atoned", "covered"),
    ("atoning", "covering"),
];

/// The same for the New Testament's English: ἱλάσκομαι is to propitiate
/// (Hebrews 2:17), and the ἱλαστήριον is the covering lid of the ark
/// (Hebrews 9:5), as in the Old.
pub(crate) const PROPITIATION: [(&str, &str); 4] = [
    ("atonement lid", "covering lid"),
    ("make atonement", "make propitiation"),
    ("atonement", "propitiation"),
    ("atone", "propitiate"),
];

/// The English Haqor gives שְׁאוֹל in the Old Testament: the grave, the one
/// place all the dead go down to, which Hebrew names without an article as it
/// names a place. Where the Hebrew sets a word before it ("the lowest Sheol")
/// or calls to it, [`HEBREW`] has "grave" alone first. A name no longer, it
/// takes a capital only to begin a sentence: see [`replace_name`].
pub(crate) const SHEOL: (&str, &str) = ("Sheol", "the grave");

/// The same for ᾅδης in the New Testament, the Greek's word for שְׁאוֹל
/// since the Septuagint: "you will not abandon my soul to Hades" (Acts 2:27)
/// is Psalm 16:10's "to Sheol", and Murdock has the Peshitta's ܫܝܘܠ as the
/// grave throughout.
pub(crate) const HADES: (&str, &str) = ("Hades", "the grave");

/// A word's place in a verse and its new English: see [`IMPERSONAL`].
type Occurrence = (&'static str, usize, &'static str);

/// A verse (book, chapter, verse) and the words to change in it: see
/// [`by_verse`].
type ByVerse = (i64, i64, i64, &'static [Occurrence]);

/// The Old Testament's English made literal, by verse. נֶפֶשׁ חַיָּה, a
/// living soul, is what the man became (Genesis 2:7) and what every animal
/// is (Genesis 1:20-30, 9:10-16): the ULT makes the one a "living being" and
/// the others "living creatures", hiding that the Hebrew says the same of
/// both. שָׂטָן has no article in 1 Chronicles 21:1, "an adversary", not
/// "the adversary"; and the שְׂעִירִם of Leviticus 17:7 are goats, as the
/// ULT has them in 2 Chronicles 11:15, not "goat demons". The rest set
/// [`SHEOL`]'s grave where "the grave" will not do.
#[rustfmt::skip]
const HEBREW: &[ByVerse] = &[
    (1, 1, 20, &[("creature", 1, "soul")]),
    (1, 1, 21, &[("creature", 1, "soul")]),
    (1, 1, 24, &[("creature", 1, "soul")]),
    (1, 1, 30, &[("has", 1, "has a"), ("breath", 1, "soul")]),
    (1, 2, 7, &[("being", 1, "soul")]),
    (1, 2, 19, &[("creature", 1, "soul")]),
    (1, 9, 10, &[("creature", 1, "soul")]),
    (1, 9, 12, &[("creature", 1, "soul")]),
    (1, 9, 15, &[("creature", 1, "soul")]),
    (1, 9, 16, &[("creature", 1, "soul")]),
    (3, 11, 10, &[("life", 1, "soul")]),
    (3, 11, 46, &[("life", 1, "soul")]),
    (14, 47, 9, &[("creature", 1, "soul")]),
    (38, 21, 1, &[("the adversary", 1, "an adversary")]),
    (3, 17, 7, &[("goat demons", 1, "goats")]),
    (5, 32, 22, &[("Sheol", 1, "grave")]),
    (15, 13, 14, &[("Sheol", 2, "grave")]),
    (27, 86, 13, &[("lowest", 1, "the lowest"), ("Sheol", 1, "grave")]),
];

/// The New Testament's English for σατανᾶς and διάβολος, by verse: what the
/// words say, an adversary and a false accuser, not the name of a being. The
/// article goes where the TR has one (ὁ σατανᾶς, "the adversary") and nowhere
/// else: "How is an adversary able to cast out an adversary?" (Mark 3:23),
/// "a messenger of an adversary" (2 Corinthians 12:7), and none in address,
/// "Get behind me, adversary!" The women and men who are διάβολοι (1 Timothy
/// 3:11, 2 Timothy 3:3, Titus 2:3) are false accusers too. Luke 4:5 and 4:8,
/// which the ULT's critical text lacks the words for, are in [`SUPPLEMENT`].
#[rustfmt::skip]
const ADVERSARY: &[ByVerse] = &[
    (40, 4, 1, &[("devil", 1, "false accuser")]),
    (40, 4, 5, &[("devil", 1, "false accuser")]),
    (40, 4, 8, &[("devil", 1, "false accuser")]),
    (40, 4, 10, &[("Satan", 1, "adversary")]),
    (40, 4, 11, &[("devil", 1, "false accuser")]),
    (40, 12, 26, &[("Satan", 1, "the adversary"), ("Satan", 2, "the adversary")]),
    (40, 13, 39, &[("devil", 1, "false accuser")]),
    (40, 16, 23, &[("Satan", 1, "adversary")]),
    (40, 25, 41, &[("devil", 1, "false accuser")]),
    (41, 1, 13, &[("Satan", 1, "the adversary")]),
    (41, 3, 23, &[("Satan", 1, "an adversary"), ("Satan", 2, "an adversary")]),
    (41, 3, 26, &[("Satan", 1, "the adversary")]),
    (41, 4, 15, &[("Satan", 1, "the adversary")]),
    (41, 8, 33, &[("Satan", 1, "adversary")]),
    (42, 4, 2, &[("devil", 1, "false accuser")]),
    (42, 4, 3, &[("devil", 1, "false accuser")]),
    (42, 4, 6, &[("devil", 1, "false accuser")]),
    (42, 4, 13, &[("devil", 1, "false accuser")]),
    (42, 8, 12, &[("devil", 1, "false accuser")]),
    (42, 10, 18, &[("Satan", 1, "the adversary")]),
    (42, 11, 18, &[("Satan", 1, "the adversary")]),
    (42, 13, 16, &[("Satan", 1, "the adversary")]),
    (42, 22, 3, &[("Satan", 1, "the adversary")]),
    (42, 22, 31, &[("Satan", 1, "the adversary")]),
    (43, 6, 70, &[("devil", 1, "false accuser")]),
    (43, 8, 44, &[("devil", 1, "false accuser")]),
    (43, 13, 2, &[("devil", 1, "false accuser")]),
    (43, 13, 27, &[("Satan", 1, "the adversary")]),
    (44, 5, 3, &[("Satan", 1, "the adversary")]),
    (44, 10, 38, &[("devil", 1, "false accuser")]),
    (44, 13, 10, &[("the devil", 1, "a false accuser")]),
    (44, 26, 18, &[("Satan", 1, "the adversary")]),
    (45, 16, 20, &[("Satan", 1, "the adversary")]),
    (46, 5, 5, &[("Satan", 1, "the adversary")]),
    (46, 7, 5, &[("Satan", 1, "the adversary")]),
    (47, 2, 11, &[("Satan", 1, "the adversary")]),
    (47, 11, 14, &[("Satan", 1, "the adversary")]),
    (47, 12, 7, &[("Satan", 1, "an adversary")]),
    (49, 4, 27, &[("devil", 1, "false accuser")]),
    (49, 6, 11, &[("devil", 1, "false accuser")]),
    (52, 2, 18, &[("Satan", 1, "the adversary")]),
    (53, 2, 9, &[("Satan", 1, "the adversary")]),
    (54, 1, 20, &[("Satan", 1, "the adversary")]),
    (54, 3, 6, &[("devil", 1, "false accuser")]),
    (54, 3, 7, &[("devil", 1, "false accuser")]),
    (54, 3, 11, &[("slanderers", 1, "false accusers")]),
    (54, 5, 15, &[("Satan", 1, "the adversary")]),
    (55, 2, 26, &[("devil", 1, "false accuser")]),
    (55, 3, 3, &[("slanderous", 1, "false accusers")]),
    (56, 2, 3, &[("slanderers", 1, "false accusers")]),
    (58, 2, 14, &[("devil", 1, "false accuser")]),
    (59, 4, 7, &[("devil", 1, "false accuser")]),
    (60, 5, 8, &[("the devil", 1, "a false accuser")]),
    (62, 3, 8, &[("devil", 1, "false accuser"), ("devil", 2, "false accuser"),
                 ("devil", 3, "false accuser")]),
    (62, 3, 10, &[("devil", 1, "false accuser")]),
    (65, 1, 9, &[("devil", 1, "false accuser")]),
    (66, 2, 9, &[("Satan", 1, "the adversary")]),
    (66, 2, 10, &[("devil", 1, "false accuser")]),
    (66, 2, 13, &[("Satan", 1, "the adversary"), ("Satan", 2, "the adversary")]),
    (66, 2, 24, &[("Satan", 1, "the adversary")]),
    (66, 3, 9, &[("Satan", 1, "the adversary")]),
    (66, 12, 9, &[("Diabolos", 1, "a false accuser"), ("Satan", 1, "the adversary")]),
    (66, 12, 12, &[("devil", 1, "false accuser")]),
    (66, 20, 2, &[("the devil", 1, "a false accuser"), ("Satan", 1, "an adversary")]),
    (66, 20, 7, &[("Satan", 1, "the adversary")]),
    (66, 20, 10, &[("devil", 1, "false accuser")]),
];

/// The New Testament's English for γέεννα, by verse: the valley of Hinnom
/// outside Jerusalem, whose Hebrew name (גֵּי הִנֹּם) the Greek spells, and
/// where the Old Testament's English names it, not the "Gehenna" of a
/// place apart. "The" goes before it as before any valley's name, unless the
/// ULT has one there already (Matthew 5:22, 18:9).
#[rustfmt::skip]
const HINNOM: &[ByVerse] = &[
    (40, 5, 22, &[("Gehenna", 1, "valley of Hinnom")]),
    (40, 5, 29, &[("Gehenna", 1, "the valley of Hinnom")]),
    (40, 5, 30, &[("Gehenna", 1, "the valley of Hinnom")]),
    (40, 10, 28, &[("Gehenna", 1, "the valley of Hinnom")]),
    (40, 18, 9, &[("Gehenna", 1, "valley of Hinnom")]),
    (40, 23, 15, &[("Gehenna", 1, "the valley of Hinnom")]),
    (40, 23, 33, &[("Gehenna", 1, "the valley of Hinnom")]),
    (41, 9, 43, &[("Gehenna", 1, "the valley of Hinnom")]),
    (41, 9, 45, &[("Gehenna", 1, "the valley of Hinnom")]),
    (41, 9, 47, &[("Gehenna", 1, "the valley of Hinnom")]),
    (42, 12, 5, &[("Gehenna", 1, "the valley of Hinnom")]),
    (59, 3, 6, &[("Gehenna", 1, "the valley of Hinnom")]),
];

/// The New Testament's English for σταυρόω and συσταυρόω, by verse: to put
/// on a stake ([`STAUROS`]), not to "crucify", the Latin's word for fixing to
/// a crux. Where the English puts the one put on it after the verb, it moves
/// between "put" and "on a stake", both linked to the verb, as "they put him
/// on a stake"; the brackets of the stored form are matched with it.
#[rustfmt::skip]
const CRUCIFY: &[ByVerse] = &[
    (40, 20, 19, &[("to crucify him", 1, "to put him on a stake")]),
    (40, 23, 34, &[("crucify", 1, "put on stakes")]),
    (40, 26, 2, &[("be crucified", 1, "be put on a stake")]),
    (40, 27, 22, &[("be crucified", 1, "be put on a stake")]),
    (40, 27, 23, &[("be crucified", 1, "be put on a stake")]),
    (40, 27, 26, &[("be crucified", 1, "be put on a stake")]),
    (40, 27, 31, &[("crucify|19,18] {[him|19,18]}", 1,
                    "put|19,18] {[him|19,18]} [on a stake|19,18]")]),
    (40, 27, 35, &[("having crucified|0] [him|2]", 1, "having put|0] [him|2] [on a stake|0]")]),
    (40, 27, 38, &[("are being crucified", 1, "are being put on stakes")]),
    (40, 27, 44, &[("having being crucified", 1, "having been put on stakes")]),
    (40, 28, 5, &[("having been crucified", 1, "having been put on a stake")]),
    (41, 15, 13, &[("Crucify|4] [him|5]", 1, "Put|4] [him|5] [on a stake|4]")]),
    (41, 15, 14, &[("Crucify|13] [him|14]", 1, "Put|13] [him|14] [on a stake|13]")]),
    (41, 15, 15, &[("be crucified", 1, "be put on a stake")]),
    (41, 15, 20, &[("crucify|19] [him|20]", 1, "put|19] [him|20] [on a stake|19]")]),
    (41, 15, 24, &[("having crucified|1] [him|2]", 1, "having put|1] [him|2] [on a stake|1]")]),
    (41, 15, 25, &[("crucified|5] [him|6]", 1, "put|5] [him|6] [on a stake|5]")]),
    (41, 15, 27, &[("crucify|3] [two|4] [robbers|5]", 1,
                    "put|3] [two|4] [robbers|5] [on stakes|3]")]),
    (41, 15, 32, &[("having been crucified", 1, "having been put on stakes")]),
    (41, 16, 6, &[("having been crucified", 1, "having been put on a stake")]),
    (42, 23, 21, &[("Crucify, crucify [him|6]", 1,
                    "Put on a stake, put [him|6] on a stake")]),
    (42, 23, 23, &[("be crucified", 1, "be put on a stake")]),
    (42, 23, 33, &[("crucified|10] [him|11]", 1, "put|10] [him|11] [on a stake|10]")]),
    (42, 24, 7, &[("be crucified", 1, "be put on a stake")]),
    (42, 24, 20, &[("crucified|14] [him|15]", 1, "put|14] [him|15] [on a stake|14]")]),
    (43, 19, 6, &[("Crucify him", 1, "Put him on a stake"), ("crucify him", 1, "put him on a stake"),
                  ("crucify him", 2, "put him on a stake")]),
    (43, 19, 10, &[("crucify|13] [you|19]", 1, "put|13] [you|19] [on a stake|13]")]),
    (43, 19, 15, &[("Crucify|5] [him|6]", 1, "Put|5] [him|6] [on a stake|5]"),
                   ("crucify|14] [your|13] [king|12,11]", 1,
                    "put|14] [your|13] [king|12,11] [on a stake|14]")]),
    (43, 19, 16, &[("be crucified", 1, "be put on a stake")]),
    (43, 19, 18, &[("crucified|2] [him|1]", 1, "put|2] [him|1] [on a stake|2]")]),
    (43, 19, 20, &[("was crucified", 1, "was put on a stake")]),
    (43, 19, 23, &[("crucified|4] [Jesus|6,5]", 1, "put|4] [Jesus|6,5] [on a stake|4]")]),
    (43, 19, 32, &[("having been crucified with", 1, "having been put on a stake with")]),
    (43, 19, 41, &[("was crucified", 1, "was put on a stake")]),
    (44, 2, 36, &[("crucified", 1, "put on a stake")]),
    (44, 4, 10, &[("crucified", 1, "put on a stake")]),
    (45, 6, 6, &[("was crucified together", 1, "was put on the stake together")]),
    (46, 1, 13, &[("crucified", 1, "put on a stake")]),
    (46, 1, 23, &[("crucified", 1, "put on a stake")]),
    (46, 2, 2, &[("crucified", 1, "put on a stake")]),
    (46, 2, 8, &[("have crucified|17,12] [the|13] [Lord|14] [of glory|16,15]", 1,
                  "have put|17,12] [the|13] [Lord|14] [of glory|16,15] [on a stake|17,12]")]),
    (47, 13, 4, &[("crucified", 1, "put on a stake")]),
    (48, 2, 20, &[("I have been crucified with", 1, "I have been put on the stake with")]),
    (48, 3, 1, &[("crucified", 1, "put on a stake")]),
    (48, 5, 24, &[("have crucified|6] [the|4] [flesh|5]", 1,
                   "have put|6] [the|4] [flesh|5] [on the stake|6]")]),
    (48, 6, 14, &[("has been crucified", 1, "has been put on a stake")]),
    (58, 6, 6, &[("are crucifying again|6] [for themselves|7] [the|8] [Son|9] [of God|11,10]", 1,
                  "are putting again|6] [for themselves|7] [the|8] [Son|9] [of God|11,10] \
                   [on a stake|6]")]),
    (66, 11, 8, &[("was crucified", 1, "was put on a stake")]),
];

/// The New Testament's English for σταυρός, by verse: a stake, the upright
/// pole the word names from Homer on, not the "cross" of a later symbol. The
/// Peshitta's ܙܩܝܦܐ, from ܙܩܦ "to raise up", is the same, and Haqor's English
/// of it says stake too. Mark 10:21's "having taken up the stake", which the
/// ULT's critical text lacks, is in [`SUPPLEMENT`].
#[rustfmt::skip]
const STAUROS: &[ByVerse] = &[
    (40, 10, 38, &[("cross", 1, "stake")]),
    (40, 16, 24, &[("cross", 1, "stake")]),
    (40, 27, 32, &[("cross", 1, "stake")]),
    (40, 27, 40, &[("cross", 1, "stake")]),
    (40, 27, 42, &[("cross", 1, "stake")]),
    (41, 8, 34, &[("cross", 1, "stake")]),
    (41, 15, 21, &[("cross", 1, "stake")]),
    (41, 15, 30, &[("cross", 1, "stake")]),
    (41, 15, 32, &[("cross", 1, "stake")]),
    (42, 9, 23, &[("cross", 1, "stake")]),
    (42, 14, 27, &[("cross", 1, "stake")]),
    (42, 23, 26, &[("cross", 1, "stake")]),
    (43, 19, 17, &[("cross", 1, "stake")]),
    (43, 19, 19, &[("cross", 1, "stake")]),
    (43, 19, 25, &[("cross", 1, "stake")]),
    (43, 19, 31, &[("cross", 1, "stake")]),
    (46, 1, 17, &[("cross", 1, "stake")]),
    (46, 1, 18, &[("cross", 1, "stake")]),
    (48, 5, 11, &[("cross", 1, "stake")]),
    (48, 6, 12, &[("cross", 1, "stake")]),
    (48, 6, 14, &[("cross", 1, "stake")]),
    (49, 2, 16, &[("cross", 1, "stake")]),
    (50, 2, 8, &[("cross", 1, "stake")]),
    (50, 3, 18, &[("cross", 1, "stake")]),
    (51, 1, 20, &[("cross", 1, "stake")]),
    (51, 2, 14, &[("cross", 1, "stake")]),
    (58, 12, 2, &[("cross", 1, "stake")]),
];

/// Murdock's English made literal, by verse, as [`ADVERSARY`] and [`HINNOM`]
/// make the ULT's. The Syriac's ܣܛܢܐ is the adversary, as σατανᾶς is (and
/// stands for διάβολος too, John 6:70, where Murdock has "a devil"); its
/// ܐܟܠܩܪܨܐ, Murdock's "Calumniator", "Deceiver" and "Accuser", is the false
/// accuser. Syriac has no article, so each takes the Greek's. His "hell" is
/// ܓܗܢܐ, the valley of Hinnom, but for ܫܝܘܠ in Luke 10:15 and 16:23, which
/// is the grave, as he has it elsewhere.
#[rustfmt::skip]
const MURDOCK: &[ByVerse] = &[
    (40, 4, 1, &[("Calumniator", 1, "false accuser")]),
    (40, 4, 5, &[("Calumniator", 1, "false accuser")]),
    (40, 4, 8, &[("Calumniator", 1, "false accuser")]),
    (40, 4, 10, &[("Satan", 1, "adversary")]),
    (40, 4, 11, &[("Calumniator", 1, "false accuser")]),
    (40, 5, 22, &[("hell-fire", 1, "the valley of Hinnom of fire")]),
    (40, 5, 29, &[("hell", 1, "the valley of Hinnom")]),
    (40, 5, 30, &[("hell", 1, "the valley of Hinnom")]),
    (40, 10, 28, &[("hell", 1, "the valley of Hinnom")]),
    (40, 12, 26, &[("Satan", 1, "the adversary"), ("Satan", 2, "the adversary")]),
    (40, 13, 39, &[("Satan", 1, "the adversary")]),
    (40, 16, 23, &[("Satan", 1, "adversary")]),
    (40, 18, 9, &[("hell", 1, "valley of Hinnom")]),
    (40, 23, 15, &[("hell", 1, "the valley of Hinnom")]),
    (40, 23, 33, &[("hell", 1, "the valley of Hinnom")]),
    (40, 25, 41, &[("Calumniator", 1, "false accuser")]),
    (41, 1, 13, &[("Satan", 1, "the adversary")]),
    (41, 3, 23, &[("Satan", 1, "an adversary"), ("Satan", 2, "an adversary")]),
    (41, 3, 26, &[("Satan", 1, "the adversary")]),
    (41, 4, 15, &[("Satan", 1, "the adversary")]),
    (41, 8, 33, &[("Satan", 1, "adversary")]),
    (41, 9, 43, &[("hell", 1, "the valley of Hinnom")]),
    (41, 9, 45, &[("hell", 1, "the valley of Hinnom")]),
    (41, 9, 47, &[("hell", 1, "valley of Hinnom")]),
    (42, 4, 2, &[("Calumniator", 1, "false accuser")]),
    (42, 4, 3, &[("Calumniator", 1, "false accuser")]),
    (42, 4, 5, &[("Satan", 1, "the adversary")]),
    (42, 4, 6, &[("Calumniator", 1, "false accuser")]),
    (42, 4, 13, &[("Calumniator", 1, "false accuser")]),
    (42, 10, 15, &[("hell", 1, "the grave")]),
    (42, 10, 18, &[("Satan", 1, "the adversary")]),
    (42, 11, 18, &[("Satan", 1, "the adversary")]),
    (42, 12, 5, &[("hell", 1, "the valley of Hinnom")]),
    (42, 13, 16, &[("Calumniator", 1, "false accuser")]),
    (42, 16, 23, &[("hell", 1, "the grave")]),
    (42, 22, 3, &[("Satan", 1, "the adversary")]),
    (42, 22, 31, &[("Satan", 1, "the adversary")]),
    (43, 6, 70, &[("a devil", 1, "an adversary")]),
    (43, 8, 44, &[("calumniator", 1, "false accuser")]),
    (43, 13, 2, &[("Satan", 1, "the adversary")]),
    (43, 13, 27, &[("Satan", 1, "the adversary")]),
    (44, 5, 3, &[("Satan", 1, "the adversary")]),
    (44, 13, 10, &[("the calumniator", 1, "a false accuser")]),
    (44, 26, 18, &[("Satan", 1, "the adversary")]),
    (45, 16, 20, &[("Satan", 1, "the adversary")]),
    (46, 5, 5, &[("Satan", 1, "the adversary")]),
    (46, 7, 5, &[("Satan", 1, "the adversary")]),
    (47, 2, 11, &[("Satan", 1, "the adversary")]),
    (47, 6, 15, &[("Satan", 1, "an adversary")]),
    (47, 11, 14, &[("Satan", 1, "the adversary")]),
    (47, 12, 7, &[("Satan", 1, "an adversary")]),
    (49, 4, 27, &[("Accuser", 1, "false accuser")]),
    (49, 6, 11, &[("Accuser", 1, "false accuser")]),
    (52, 2, 18, &[("Satan", 1, "the adversary")]),
    (53, 2, 9, &[("Satan", 1, "the adversary")]),
    (54, 1, 20, &[("Satan", 1, "the adversary")]),
    (54, 3, 6, &[("Satan", 1, "the adversary")]),
    (54, 3, 7, &[("Satan", 1, "the adversary")]),
    (54, 5, 15, &[("Satan", 1, "the adversary")]),
    (55, 2, 26, &[("Satan", 1, "the adversary")]),
    (58, 2, 14, &[("Satan", 1, "the adversary")]),
    (59, 4, 7, &[("Satan", 1, "the adversary")]),
    (60, 5, 8, &[("Satan your adversary", 1, "an adversary, your opponent")]),
    (62, 3, 8, &[("Satan", 1, "the adversary"), ("Satan", 2, "the adversary"),
                 ("Satan", 3, "the adversary")]),
    (62, 3, 10, &[("Satan", 1, "the adversary")]),
    (65, 1, 9, &[("Accuser", 1, "false accuser")]),
    (66, 2, 9, &[("Satan", 1, "the adversary")]),
    (66, 2, 10, &[("Accuser", 1, "false accuser")]),
    (66, 2, 13, &[("Satan", 1, "the adversary"), ("Satan", 2, "the adversary")]),
    (66, 2, 24, &[("Satan", 1, "the adversary")]),
    (66, 3, 9, &[("Satan", 1, "the adversary")]),
    (66, 12, 9, &[("the Deceiver", 1, "a false accuser"), ("Satan", 1, "the adversary")]),
    (66, 12, 12, &[("Deceiver", 1, "false accuser")]),
    (66, 20, 2, &[("the Deceiver", 1, "a false accuser"), ("Satan", 1, "an adversary")]),
    (66, 20, 7, &[("Satan", 1, "the adversary")]),
    (66, 20, 10, &[("Accuser", 1, "false accuser")]),
];

/// The New Testament's English for the Spirit and the Word, by verse (book,
/// chapter, verse), as each word's place in the verse: (word, which time it
/// stands there as a whole word, counting from 1, its English). The ULT
/// makes them persons; the Greek does not. πνεῦμα is neuter, and so are the
/// pronouns that stand for it (ὅ, αὐτό, αὐτὸ τὸ πνεῦμα: "which", "it",
/// "itself"). Where John calls it the παράκλητος, a masculine noun, the
/// pronouns agree with that noun, and ἐκεῖνος is "that one", not "he". The
/// λόγος of John 1:2-4 is "this one" (οὗτος) and "it", as Tyndale has it,
/// until it becomes flesh (John 1:14). A verse the ULT words differently
/// fails the build rather than going unchanged.
#[rustfmt::skip]
const IMPERSONAL: [(i64, i64, i64, &[Occurrence]); 22] = [
    (43, 1, 2, &[("He", 1, "This one")]),
    (43, 1, 3, &[("him", 1, "it"), ("him", 2, "it")]),
    (43, 1, 4, &[("him", 1, "it")]),
    (43, 7, 39, &[("whom", 1, "which")]),
    (43, 14, 16, &[("he", 2, "it")]),
    (43, 14, 17, &[("whom", 1, "which"), ("him", 1, "it"), ("him", 2, "it"), ("him", 3, "it"),
                   ("he", 1, "it")]),
    (43, 14, 26, &[("whom", 1, "which"), ("he", 1, "that one"), ("he", 2, "it")]),
    (43, 15, 26, &[("whom", 1, "which"), ("who", 1, "which"), ("he", 1, "that one")]),
    (43, 16, 7, &[("him", 1, "it")]),
    (43, 16, 13, &[("he", 1, "it"), ("he", 2, "it"), ("himself", 1, "itself"), ("he", 3, "it"),
                   ("he", 4, "it"), ("he", 5, "it")]),
    (43, 16, 14, &[("he", 1, "it"), ("he", 2, "it")]),
    (43, 16, 15, &[("he", 1, "it"), ("he", 2, "it")]),
    (44, 5, 32, &[("whom", 1, "which")]),
    (44, 6, 10, &[("whom", 1, "which")]),
    (45, 8, 16, &[("himself", 1, "itself")]),
    (45, 8, 26, &[("himself", 1, "itself")]),
    (45, 8, 27, &[("he", 1, "it")]),
    (46, 6, 19, &[("whom", 1, "which")]),
    (46, 12, 11, &[("he", 1, "it")]),
    (49, 4, 30, &[("whom", 1, "which")]),
    (59, 4, 5, &[("whom", 1, "which")]),
    (62, 3, 24, &[("whom", 1, "which")]),
];

/// `text` with the nth whole-word occurrence of each of `words` (word, n
/// from 1, replacement) replaced, all counted in `text` as given. An error
/// if one is not there.
fn replace_occurrences(text: &str, words: &[Occurrence]) -> Result<String> {
    let mut found: Vec<(usize, usize, &str)> = Vec::new();
    for &(word, nth, new) in words {
        let start = text
            .match_indices(word)
            .map(|(i, _)| i)
            .filter(|&i| {
                let before = text[..i].chars().next_back();
                let after = text[i + word.len()..].chars().next();
                !before.is_some_and(|c| c.is_ascii_alphabetic())
                    && !after.is_some_and(|c| c.is_ascii_alphabetic())
            })
            .nth(nth - 1)
            .with_context(|| format!("no \"{word}\" {nth} times"))?;
        found.push((start, start + word.len(), new));
    }
    found.sort();
    let mut out = String::new();
    let mut from = 0;
    for (start, end, new) in found {
        out.push_str(&text[from..start]);
        out.push_str(new);
        from = end;
    }
    out.push_str(&text[from..]);
    Ok(out)
}

/// Each of `table`'s verses among `verses` with its words replaced (see
/// [`replace_occurrences`]). A verse missing, or worded otherwise than the
/// table expects, fails the build rather than going unchanged.
fn by_verse(verses: &mut [(i64, String)], table: &[ByVerse], what: &str) -> Result<()> {
    for &(book, chapter, verse, words) in table {
        let reference = pack_ref(book, chapter, verse);
        let Some((_, english)) = verses.iter_mut().find(|(r, _)| *r == reference) else {
            bail!("{book} {chapter}:{verse}: no verse for {what}");
        };
        *english = replace_occurrences(english, words)
            .with_context(|| format!("{what} in {book} {chapter}:{verse}"))?;
    }
    Ok(())
}

/// `text` with `name` replaced by a common noun where it stands as a whole
/// word: `new` as given, capitalised only where a sentence begins, which is
/// to say at the start of the verse or after a full stop, question mark,
/// exclamation mark or opening quotation mark, the stored form's brackets and
/// links passed over.
pub(crate) fn replace_name(text: &str, (name, new): (&str, &str)) -> String {
    let mut out = String::new();
    let mut from = 0;
    for (start, _) in text.match_indices(name) {
        let end = start + name.len();
        let whole = !text[..start]
            .chars()
            .next_back()
            .is_some_and(|c| c.is_ascii_alphabetic())
            && !text[end..]
                .chars()
                .next()
                .is_some_and(|c| c.is_ascii_alphabetic());
        if !whole {
            continue;
        }
        out.push_str(&text[from..start]);
        if begins_sentence(&text[..start]) {
            let mut chars = new.chars();
            out.extend(chars.next().into_iter().flat_map(char::to_uppercase));
            out.push_str(chars.as_str());
        } else {
            out.push_str(new);
        }
        from = end;
    }
    out.push_str(&text[from..]);
    out
}

/// Whether the stored English `before` ends where a sentence begins: see
/// [`replace_name`].
fn begins_sentence(before: &str) -> bool {
    let mut chars = before.chars().rev().peekable();
    while let Some(c) = chars.next() {
        match c {
            // A span's links, `|3,4]`, back to the bar, if it has any.
            ']' => {
                let mut links = chars.clone();
                while let Some(c) = links.next() {
                    match c {
                        '|' => {
                            chars = links;
                            break;
                        }
                        '[' => break,
                        _ => {}
                    }
                }
            }
            '[' | '{' | '}' => {}
            c if c.is_whitespace() => {}
            c => return matches!(c, '.' | '?' | '!' | '“' | '‘'),
        }
    }
    true
}

/// The object marker אֵת has no English word. The reviews give it one so the
/// English still links it, a supplied "(object)" (`{([object|n])}` or
/// `{[(object)|n]}`), which reads as noise: it is taken out, with the space
/// after it (or before it, at the end of the verse), and its links go to the
/// object it marks, the next English word (the word before, at the end of a
/// verse), so every Hebrew word stays linked. "Object" as a word of the
/// English ("an object of hissing") is left alone.
pub fn drop_object_marker(text: &str) -> String {
    const FORMS: [(&str, &str); 2] = [("([object|", "])"), ("[(object)|", "]")];
    let mut out = String::new();
    let mut rest = text.to_string();
    loop {
        let found = FORMS
            .iter()
            .filter_map(|(open, close)| rest.find(open).map(|at| (at, *open, *close)))
            .min_by_key(|(at, ..)| *at);
        let Some((at, open, close)) = found else {
            break;
        };
        let after_open = &rest[at + open.len()..];
        let Some(end) = after_open.find(close) else {
            break;
        };
        let links = after_open[..end].to_string();
        let mut start = at;
        let mut after = &after_open[end + close.len()..];
        // The supplied-word braces round it go with it.
        if rest[..start].ends_with('{') && after.starts_with('}') {
            start -= 1;
            after = &after[1..];
        }
        out.push_str(&rest[..start]);
        if let Some(next) = after.strip_prefix(' ') {
            after = next;
        } else if out.ends_with(' ') {
            out.pop();
        }
        // The next word's links end at the first "]" after its "|".
        let next_close = after.find('[').and_then(|open| {
            let bar = open + after[open..].find('|')?;
            Some(bar + after[bar..].find(']')?)
        });
        rest = match next_close {
            Some(close) => format!("{},{links}{}", &after[..close], &after[close..]),
            None => {
                if let Some(close) = out.rfind(']') {
                    out.insert_str(close, &format!(",{links}"));
                }
                after.to_string()
            }
        };
    }
    out.push_str(&rest);
    out
}

/// `text` with each of `words` replaced where it stands as a whole word, or
/// a run of whole words a single space apart, a capital kept. The first of
/// `words` to match at a place wins, so a phrase goes before its own words.
pub(crate) fn replace_words(text: &str, words: &[(&str, &str)]) -> String {
    let mut out = String::new();
    let mut rest = text;
    let mut after_letter = false;
    while let Some(c) = rest.chars().next() {
        let found = if after_letter || !c.is_ascii_alphabetic() {
            None
        } else {
            words.iter().find(|(old, _)| {
                rest.get(..old.len())
                    .is_some_and(|head| head.eq_ignore_ascii_case(old))
                    && !rest[old.len()..].starts_with(|c: char| c.is_ascii_alphabetic())
            })
        };
        match found {
            Some((old, new)) => {
                let mut chars = new.chars();
                if c.is_uppercase() {
                    out.extend(chars.next().into_iter().flat_map(char::to_uppercase));
                }
                out.extend(chars);
                rest = &rest[old.len()..];
                after_letter = true;
            }
            None => {
                out.push(c);
                rest = &rest[c.len_utf8()..];
                after_letter = c.is_ascii_alphabetic();
            }
        }
    }
    out
}

/// Haqor's English for verses of the TR the ULT has none for, in
/// `data_dir`: see [`read_supplement`].
pub const SUPPLEMENT: &str = "tr_translation_supplement.tsv";

/// Haqor's reviewed revisions of the ULT's English, in `data_dir`: see
/// [`apply_revisions`].
pub const ULT_REVISIONS: &str = "ult_revisions.tsv";

/// The translation's own zstd dictionary in `blob_dict`, beside the one the
/// rest of the build trains (1). A dictionary trained on Hebrew verses knows
/// nothing useful about English, and each compressed frame names the
/// dictionary it needs, so a reader holding both decodes either.
const DICT_ID: i64 = 2;

/// As for the other blobs: a trained dictionary is what makes compressing
/// verse-sized text worthwhile, and past level 12 zstd spends much for little.
const ZSTD_DICT_BYTES: usize = 65_536;
const ZSTD_LEVEL: i32 = 12;

/// `src_texts/unfoldingWord`.
pub fn source_dir(src_texts: &Path) -> PathBuf {
    src_texts.join("unfoldingWord")
}

/// A chapter and verse, in whichever numbering the text at hand uses.
type ChapterVerse = (u8, u8);

/// What a USFM file says, as far as the import cares.
#[derive(Debug, Clone, PartialEq)]
enum Event {
    Chapter(u8),
    Verse(u8),
    /// `\d`, a psalm's title, which may come before its chapter's first
    /// verse.
    Title,
    /// The start of an alignment: the Hebrew text it names, and which
    /// occurrence of that text in the verse.
    AlignStart {
        content: String,
        occurrence: u16,
    },
    AlignEnd,
    /// A word, `\w text|attributes\w*`.
    Word(String),
    /// Text between words: spaces, punctuation, the braces round supplied
    /// words.
    Text(String),
}

/// Markers whose content runs to the end of the line and is not verse text:
/// the book's headers, a chapter's label, Psalms' book divisions, and the
/// letters heading an acrostic's stanzas.
const LINE_MARKERS: [&str; 11] = [
    "id", "ide", "usfm", "h", "toc1", "toc2", "toc3", "mt", "mt1", "ms1", "cl",
];

/// The value of `key="…"` in a USFM attribute list.
fn attribute<'a>(attributes: &'a str, key: &str) -> Option<&'a str> {
    let start = attributes.find(&format!("{key}=\""))? + key.len() + 2;
    let len = attributes[start..].find('"')?;
    Some(&attributes[start..start + len])
}

/// Read the events of a USFM file. Footnotes are skipped (the UHB's give the
/// qere of a ketiv, the ULT's alternative renderings), as are alternative
/// verse and chapter numbers and the headings [`LINE_MARKERS`] names.
fn read_usfm(usfm: &str) -> Result<Vec<Event>> {
    let mut events = Vec::new();
    let mut rest = usfm;
    // Text before the next marker.
    let text_end = |rest: &str| rest.find('\\').unwrap_or(rest.len());
    while !rest.is_empty() {
        if !rest.starts_with('\\') {
            let end = text_end(rest);
            events.push(Event::Text(rest[..end].to_string()));
            rest = &rest[end..];
            continue;
        }
        let name_len = rest[1..]
            .find(|c: char| !(c.is_ascii_alphanumeric() || c == '-'))
            .unwrap_or(rest.len() - 1);
        let name = &rest[1..1 + name_len];
        rest = &rest[1 + name_len..];
        // A closing marker (`\qs*`), or a milestone's end (`\zaln-e\*`).
        if let Some(r) = rest.strip_prefix('*') {
            rest = r;
            continue;
        }
        if let Some(r) = rest.strip_prefix("\\*") {
            rest = r;
            if name == "zaln-e" {
                events.push(Event::AlignEnd);
            }
            continue;
        }
        // Up to (not including) `end`, after which reading resumes.
        let mut until = |end: &str| -> Result<&str> {
            let at = rest
                .find(end)
                .with_context(|| format!("\\{name} without {end}"))?;
            let content = &rest[..at];
            rest = &rest[at + end.len()..];
            Ok(content)
        };
        match name {
            "c" | "v" => {
                let content = rest.trim_start();
                let len = content
                    .find(|c: char| !c.is_ascii_digit())
                    .unwrap_or(content.len());
                let number = content[..len]
                    .parse()
                    .with_context(|| format!("\\{name} without a number"))?;
                rest = &content[len..];
                events.push(if name == "c" {
                    Event::Chapter(number)
                } else {
                    Event::Verse(number)
                });
            }
            "d" => events.push(Event::Title),
            "zaln-s" => {
                let attributes = until("\\*")?;
                let content =
                    attribute(attributes, "x-content").context("an alignment without x-content")?;
                let occurrence = attribute(attributes, "x-occurrence")
                    .and_then(|o| o.parse().ok())
                    .context("an alignment without x-occurrence")?;
                events.push(Event::AlignStart {
                    content: content.to_string(),
                    occurrence,
                });
            }
            "w" => {
                let word = until("\\w*")?;
                let text = word.split_once('|').map_or(word, |(text, _)| text);
                events.push(Event::Word(text.trim().to_string()));
            }
            "f" => {
                until("\\f*")?;
            }
            "va" => {
                until("\\va*")?;
            }
            "ca" => {
                until("\\ca*")?;
            }
            "qa" => {
                // The ULT closes an acrostic heading (`\qa Aleph\qa*`), but
                // USFM allows it to run to the end of its line.
                let end = rest.find('\n').unwrap_or(rest.len());
                match rest[..end].find("\\qa*") {
                    Some(at) => rest = &rest[at + 4..],
                    None => rest = &rest[end..],
                }
            }
            name if LINE_MARKERS.contains(&name) => {
                rest = &rest[rest.find('\n').unwrap_or(rest.len())..];
            }
            // Paragraph and poetry markers, and the ULT's chunk breaks: their
            // text is the verse's, and their layout is not kept.
            _ => events.push(Event::Text(" ".into())),
        }
    }
    Ok(events)
}

/// A Hebrew word's identity as the alignments name it: its text, without
/// the word joiners the UHB puts between morphemes, and with the marks on
/// each letter in a fixed order (the ULT and UHB order a dagesh and a vowel
/// differently here and there). With `accents` false, also without
/// cantillation, which a few alignments count occurrences without.
fn identity(word: &str, accents: bool) -> String {
    let mut out = String::new();
    let mut marks: Vec<char> = Vec::new();
    for c in word.chars().filter(|&c| c != '\u{2060}') {
        let is_mark = ('\u{591}'..='\u{5c7}').contains(&c)
            && !matches!(c, '\u{5be}' | '\u{5c0}' | '\u{5c3}' | '\u{5c6}');
        if is_mark {
            // Without accents, also without meteg, which the accents govern.
            if accents || !(('\u{591}'..='\u{5af}').contains(&c) || c == '\u{5bd}') {
                marks.push(c);
            }
            continue;
        }
        marks.sort_unstable();
        out.extend(marks.drain(..));
        out.push(c);
    }
    marks.sort_unstable();
    out.extend(marks);
    out
}

/// Which source text a book of the ULT is aligned to.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Testament {
    /// The UHB, lined up against Haqor's Hebrew.
    Old,
    /// The UGNT, lined up against the TR.
    New,
}

impl Testament {
    /// The testament of a book, in the English order (1 Genesis … 39
    /// Malachi, 40 Matthew … 66 Revelation).
    fn of(number: usize) -> Self {
        if number <= 39 { Self::Old } else { Self::New }
    }

    /// A source word's identity as the alignments name it. For the Hebrew,
    /// see [`identity`]. A Greek word is its text with each accented vowel
    /// written one way (the ULT and UGNT write some acute accents as tonos
    /// and some as oxia), or, without accents, its bare letters.
    fn identity(self, word: &str, accents: bool) -> String {
        match (self, accents) {
            (Self::Old, _) => identity(word, accents),
            (Self::New, true) => crate::tagnt::canonical(word),
            (Self::New, false) => crate::tagnt::robinson(word),
        }
    }

    /// The letters a source word is lined up against its corpus by.
    fn letters(self, word: &str) -> String {
        match self {
            Self::Old => bare_letters(word),
            Self::New => crate::tagnt::robinson(word),
        }
    }
}

/// A word of the UHB or the UGNT.
#[derive(Debug)]
struct SourceWord {
    /// Its verse, in the text's (English) numbering; verse 0 for a psalm
    /// title set before its chapter's first verse.
    verse: ChapterVerse,
    /// Its [`Testament::identity`] and the occurrence of that in its verse,
    /// with and without accents.
    identity: (String, u16),
    bare_identity: (String, u16),
    /// The word as it is written: its letters line it up against the corpus.
    text: String,
}

fn source_words(events: &[Event], testament: Testament) -> Vec<SourceWord> {
    let mut words = Vec::new();
    let mut verse = (0, 0);
    let mut seen: HashMap<String, u16> = HashMap::new();
    let occurrence = |seen: &mut HashMap<String, u16>, identity: String| {
        let n = seen.entry(identity.clone()).or_default();
        *n += 1;
        (identity, *n)
    };
    for event in events {
        match event {
            Event::Chapter(c) => {
                verse = (*c, 0);
                seen.clear();
            }
            Event::Verse(v) => {
                verse.1 = *v;
                seen.clear();
            }
            Event::Word(text) => words.push(SourceWord {
                verse,
                identity: occurrence(&mut seen, testament.identity(text, true)),
                bare_identity: occurrence(
                    &mut seen,
                    format!("~{}", testament.identity(text, false)),
                ),
                text: text.clone(),
            }),
            _ => {}
        }
    }
    words
}

/// Line up two word sequences by their letters: for each word of `from`, the
/// index of the word of `to` it falls in, if any.
///
/// Mostly the two agree word for word. Where they divide words differently,
/// a run of up to three words on each side spelling the same letters is
/// matched by where each word of `from` starts. Anything else is a stretch
/// one text has and the other lacks or spells differently; reading resumes
/// at the nearest place both agree for three words running, words of the
/// stretch pairing off in order. A long stretch (a whole verse one text
/// lacks) widens the search until it is found. With `pair_all` false, words of
/// such a stretch pair off only where they are spelled alike: the Greek texts
/// differ in their words, where the Hebrew ones differ only in spelling.
fn line_up(from: &[&str], to: &[&str], pair_all: bool) -> Vec<Option<usize>> {
    const AGREE: usize = 3;
    let mut placed = vec![None; from.len()];
    let (mut i, mut j) = (0, 0);
    while i < from.len() && j < to.len() {
        if from[i] == to[j] {
            placed[i] = Some(j);
            i += 1;
            j += 1;
            continue;
        }
        if let Some((k, l)) = regrouped(&from[i..], &to[j..]) {
            let mut owner = Vec::new();
            for (n, word) in to[j..j + l].iter().enumerate() {
                owner.extend(std::iter::repeat_n(j + n, word.chars().count()));
            }
            let mut offset = 0;
            for (n, word) in from[i..i + k].iter().enumerate() {
                placed[i + n] = owner.get(offset).or(owner.last()).copied();
                offset += word.chars().count();
            }
            i += k;
            j += l;
            continue;
        }
        let agree = |di: usize, dj: usize| {
            let (a, b) = (&from[i + di..], &to[j + dj..]);
            let n = AGREE.min(a.len()).min(b.len());
            n > 0 && a[..n] == b[..n]
        };
        let mut window = 8;
        let resume = loop {
            let found = (1..=2 * window).find_map(|distance| {
                (0..=distance)
                    .map(|di| (di, distance - di))
                    .filter(|&(di, dj)| di <= window && dj <= window)
                    .filter(|&(di, dj)| i + di < from.len() && j + dj < to.len())
                    .find(|&(di, dj)| agree(di, dj))
            });
            if found.is_some() || window >= 1024 {
                break found;
            }
            window *= 4;
        };
        let Some((di, dj)) = resume else { break };
        for n in 0..di.min(dj) {
            let (a, b) = (from[i + n], to[j + n]);
            if pair_all || a == b || crate::tagnt::alike(a, b) {
                placed[i + n] = Some(j + n);
            }
        }
        i += di;
        j += dj;
    }
    placed
}

/// Place the words [`line_up`] left out where the two texts order words
/// differently, as the TR and the UGNT often do: each goes to the nearest
/// word of `to` not yet taken that is spelled the same, or failing that
/// alike, near where its placed neighbours say it belongs.
fn place_leftovers(from: &[&str], to: &[&str], placed: &mut [Option<usize>]) {
    /// How far, in words of `to`, a word may be from where it is expected.
    const WINDOW: usize = 40;
    let mut taken = vec![false; to.len()];
    for &j in placed.iter().flatten() {
        taken[j] = true;
    }
    let exact = |a: &str, b: &str| a == b;
    let alike = |a: &str, b: &str| crate::tagnt::alike(a, b);
    for matches in [&exact as &dyn Fn(&str, &str) -> bool, &alike] {
        for i in 0..from.len() {
            if placed[i].is_some() {
                continue;
            }
            let before = (0..i).rev().find_map(|k| placed[k].map(|j| (k, j)));
            let after = (i + 1..from.len()).find_map(|k| placed[k].map(|j| (k, j)));
            let expected = match (before, after) {
                (Some((k, j)), _) => j + (i - k),
                (None, Some((k, j))) => j.saturating_sub(k - i),
                (None, None) => continue,
            };
            let low = expected.saturating_sub(WINDOW);
            let high = (expected + WINDOW + 1).min(to.len());
            let best = (low..high)
                .filter(|&j| !taken[j] && matches(from[i], to[j]))
                .min_by_key(|&j| j.abs_diff(expected));
            if let Some(j) = best {
                placed[i] = Some(j);
                taken[j] = true;
            }
        }
    }
}

/// The shortest runs at the start of `from` and `to`, of up to three words
/// each and not both a single word, that spell the same letters.
fn regrouped(from: &[&str], to: &[&str]) -> Option<(usize, usize)> {
    for k in 1..=3.min(from.len()) {
        let spelled: String = from[..k].concat();
        for l in 1..=3.min(to.len()) {
            if (k, l) != (1, 1) && to[..l].concat() == spelled {
                return Some((k, l));
            }
        }
    }
    None
}

/// A word of the corpus: its verse's ref and its position in the verse.
type CorpusWord = (i64, u16);

/// A piece of an English verse as read: a word with the Hebrew it renders,
/// or text between words.
#[derive(Debug)]
enum Piece {
    Word {
        text: String,
        supplied: bool,
        renders: Vec<CorpusWord>,
    },
    Text(String),
}

/// A verse of the ULT, its alignments resolved to the corpus.
#[derive(Debug)]
struct EnglishVerse {
    verse: ChapterVerse,
    pieces: Vec<Piece>,
}

/// How a book's alignments resolved, for the log and the tests.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct TranslationSummary {
    /// Verses written.
    pub verses: usize,
    /// English words, and how many of them render a word of the corpus.
    pub words: usize,
    pub linked: usize,
    /// Words of the corpus, and how many of them some English renders.
    pub corpus_words: usize,
    pub rendered: usize,
    /// Alignments naming a source word the corpus does not have: for the
    /// Hebrew mostly a ketiv read differently, or never read at all; for the
    /// Greek a reading of the UGNT's the TR does not have.
    pub unplaced: usize,
    /// English verses rendering no word of the corpus, which have nowhere to
    /// go (Nehemiah 7:68, which Leningrad lacks).
    pub dropped: usize,
}

impl std::ops::AddAssign for TranslationSummary {
    fn add_assign(&mut self, other: Self) {
        self.verses += other.verses;
        self.words += other.words;
        self.linked += other.linked;
        self.corpus_words += other.corpus_words;
        self.rendered += other.rendered;
        self.unplaced += other.unplaced;
        self.dropped += other.dropped;
    }
}

/// A piece of an English verse as the prepared files keep it: a word with
/// the source words (by index in its book) it renders, or text between words.
#[derive(Debug, Clone, PartialEq)]
enum SourcePiece {
    Word {
        text: String,
        supplied: bool,
        renders: Vec<usize>,
    },
    Text(String),
}

/// A verse of the ULT, in its own numbering, its alignments resolved to its
/// source text but not yet to the corpus.
#[derive(Debug, Clone, PartialEq)]
struct SourceVerse {
    verse: ChapterVerse,
    pieces: Vec<SourcePiece>,
}

/// One book as the prepared files keep it: the UHB's or UGNT's words in
/// order, and the ULT's verses aligned to them. Everything the build needs, and nothing that
/// depends on Haqor's corpus.
#[derive(Debug, Default, Clone, PartialEq)]
struct PreparedBook {
    source: Vec<String>,
    verses: Vec<SourceVerse>,
}

/// Read a book of the ULT, resolving each word's alignments to the words of
/// the text it is aligned to (`source`). Returns its verses and the
/// alignments that named a word the text does not have where they say.
fn source_verses(
    events: &[Event],
    source: &[SourceWord],
    testament: Testament,
) -> (Vec<SourceVerse>, usize) {
    let mut by_identity: HashMap<(ChapterVerse, &(String, u16)), usize> = HashMap::new();
    for (index, word) in source.iter().enumerate() {
        by_identity.insert((word.verse, &word.identity), index);
        by_identity
            .entry((word.verse, &word.bare_identity))
            .or_insert(index);
    }
    // A source word by its verse and identity. A psalm title is verse 0 in one
    // text and part of verse 1 in the other as often as not, so each also
    // tries the other.
    let find = |verse: ChapterVerse, content: &str, occurrence: u16| -> Option<usize> {
        let alternative = match verse.1 {
            0 => Some((verse.0, 1)),
            1 => Some((verse.0, 0)),
            _ => None,
        };
        let full = (testament.identity(content, true), occurrence);
        let bare = (
            format!("~{}", testament.identity(content, false)),
            occurrence,
        );
        [Some(verse), alternative]
            .into_iter()
            .flatten()
            .find_map(|v| {
                by_identity
                    .get(&(v, &full))
                    .or_else(|| by_identity.get(&(v, &bare)))
                    .copied()
            })
    };

    let mut verses: Vec<SourceVerse> = Vec::new();
    let mut unresolved = 0;
    let mut chapter = 0;
    // The open alignments, outermost first.
    let mut open: Vec<(String, u16)> = Vec::new();
    let mut supplied = false;
    for event in events {
        match event {
            Event::Chapter(c) => {
                chapter = *c;
                // A title opens the chapter's first verse when it comes before it.
                verses.push(SourceVerse {
                    verse: (chapter, 0),
                    pieces: Vec::new(),
                });
            }
            Event::Verse(v) => {
                supplied = false;
                match verses.last_mut() {
                    // No words before the first verse: no title.
                    Some(last) if last.verse == (chapter, 0) && !has_source_words(last) => {
                        last.verse.1 = *v;
                        last.pieces.clear();
                    }
                    _ => verses.push(SourceVerse {
                        verse: (chapter, *v),
                        pieces: Vec::new(),
                    }),
                }
            }
            Event::Title => {}
            Event::AlignStart {
                content,
                occurrence,
            } => open.push((content.clone(), *occurrence)),
            Event::AlignEnd => {
                if open.pop().is_none() {
                    debug!("ULT {chapter}: an alignment closed that was never opened");
                }
            }
            Event::Word(text) => {
                let Some(verse) = verses.last_mut() else {
                    continue;
                };
                let mut renders = Vec::new();
                // Innermost first: the word the English most nearly renders.
                for (content, occurrence) in open.iter().rev() {
                    let Some(index) = find(verse.verse, content, *occurrence) else {
                        debug!(
                            "ULT {:?}: no {content} #{occurrence} in its source text",
                            verse.verse
                        );
                        unresolved += 1;
                        continue;
                    };
                    if !renders.contains(&index) {
                        renders.push(index);
                    }
                }
                verse.pieces.push(SourcePiece::Word {
                    text: text.clone(),
                    supplied,
                    renders,
                });
            }
            Event::Text(text) => {
                let Some(verse) = verses.last_mut() else {
                    continue;
                };
                let mut plain = String::new();
                for c in text.chars() {
                    match c {
                        '{' => supplied = true,
                        '}' => supplied = false,
                        c => plain.push(c),
                    }
                }
                // Text between two words is one piece, however many markers
                // it was read between.
                match verse.pieces.last_mut() {
                    Some(SourcePiece::Text(last)) => last.push_str(&plain),
                    _ => verse.pieces.push(SourcePiece::Text(plain)),
                }
            }
        }
    }
    verses.retain(has_source_words);
    (verses, unresolved)
}

fn has_source_words(verse: &SourceVerse) -> bool {
    verse
        .pieces
        .iter()
        .any(|p| matches!(p, SourcePiece::Word { .. }))
}

/// Resolve a book's prepared verses to the corpus: `placed` says where each
/// source word fell in it (`corpus`).
fn english_verses(
    verses: &[SourceVerse],
    placed: &[Option<usize>],
    corpus: &[CorpusWord],
    summary: &mut TranslationSummary,
) -> Vec<EnglishVerse> {
    let mut out = Vec::new();
    for verse in verses {
        let mut pieces = Vec::new();
        for piece in &verse.pieces {
            match piece {
                SourcePiece::Text(text) => pieces.push(Piece::Text(text.clone())),
                SourcePiece::Word {
                    text,
                    supplied,
                    renders: source,
                } => {
                    summary.words += 1;
                    let mut renders = Vec::new();
                    for &index in source {
                        let Some(at) = placed.get(index).copied().flatten() else {
                            summary.unplaced += 1;
                            continue;
                        };
                        if !renders.contains(&corpus[at]) {
                            renders.push(corpus[at]);
                        }
                    }
                    if !renders.is_empty() {
                        summary.linked += 1;
                    }
                    pieces.push(Piece::Word {
                        text: text.clone(),
                        supplied: *supplied,
                        renders,
                    });
                }
            }
        }
        out.push(EnglishVerse {
            verse: verse.verse,
            pieces,
        });
    }
    out
}

/// The Haqor verse an English verse is filed under: the one most of its
/// words render, the earliest of those tied.
fn home_verse(verse: &EnglishVerse) -> Option<i64> {
    let mut counts: HashMap<i64, usize> = HashMap::new();
    for piece in &verse.pieces {
        if let Piece::Word { renders, .. } = piece {
            for (reference, _) in renders {
                *counts.entry(*reference).or_default() += 1;
            }
        }
    }
    counts
        .into_iter()
        .max_by_key(|&(reference, count)| (count, std::cmp::Reverse(reference)))
        .map(|(reference, _)| reference)
}

/// The first word of `home` some English renders, by position; past every
/// word when it renders none.
fn first_rendered(pieces: &[Piece], home: i64) -> u16 {
    pieces
        .iter()
        .filter_map(|piece| match piece {
            Piece::Word { renders, .. } => Some(renders),
            Piece::Text(_) => None,
        })
        .flatten()
        .filter(|(reference, _)| *reference == home)
        .map(|(_, position)| *position)
        .min()
        .unwrap_or(u16::MAX)
}

/// An English verse divided by the verses of the words it renders: each run
/// of words whose main word is in one verse goes to that verse, with the
/// text and unaligned words after it. A word alone rendering another verse
/// does not divide it (a word the two texts place differently), and English
/// rendering nothing goes to `home`.
fn divided(pieces: Vec<Piece>, home: i64) -> Vec<(i64, Vec<Piece>)> {
    let verse_of = |piece: &Piece| match piece {
        Piece::Word { renders, .. } => renders.first().map(|(reference, _)| *reference),
        Piece::Text(_) => None,
    };
    // Each run's verse, pieces and how many of them render a word.
    let mut runs: Vec<(i64, Vec<Piece>, usize)> = Vec::new();
    let mut leading = Vec::new();
    for piece in pieces {
        match (verse_of(&piece), runs.last_mut()) {
            (Some(verse), Some(run)) if run.0 == verse => {
                run.1.push(piece);
                run.2 += 1;
            }
            (Some(verse), _) => {
                let mut run = std::mem::take(&mut leading);
                run.push(piece);
                runs.push((verse, run, 1));
            }
            (None, Some(run)) => run.1.push(piece),
            (None, None) => leading.push(piece),
        }
    }
    if runs.is_empty() {
        return vec![(home, leading)];
    }
    let mut merged: Vec<(i64, Vec<Piece>, usize)> = Vec::new();
    for run in runs {
        match merged.last_mut() {
            Some(last) if last.0 == run.0 || run.2 == 1 => {
                last.1.extend(run.1);
                last.2 += run.2;
            }
            _ => merged.push(run),
        }
    }
    // A lone word that starts the verse goes with what follows it.
    if merged.len() > 1 && merged[0].2 == 1 {
        let first = merged.remove(0);
        let mut pieces = first.1;
        pieces.append(&mut merged[0].1);
        merged[0].1 = pieces;
        merged[0].2 += 1;
    }
    merged
        .into_iter()
        .map(|(verse, pieces, _)| (verse, pieces))
        .collect()
}

/// A link from a verse filed under `home` to `word`, as short as it can be
/// written.
fn link(home: i64, (reference, position): CorpusWord) -> String {
    let (chapter, verse) = ((reference >> 8) & 0xff, reference & 0xff);
    if reference == home {
        position.to_string()
    } else if reference >> 8 == home >> 8 {
        format!("{verse}:{position}")
    } else {
        format!("{chapter}:{verse}:{position}")
    }
}

fn push_escaped(out: &mut String, text: &str, special: &[char]) {
    for c in text.chars() {
        if c == '\\' || special.contains(&c) {
            out.push('\\');
        }
        out.push(c);
    }
}

/// A run of an English verse as it is written: words rendering the same
/// Hebrew (none, for plain text), all supplied or none.
#[derive(Debug)]
struct Run {
    text: String,
    supplied: bool,
    renders: Vec<CorpusWord>,
    /// Text between words, which a following word may not join.
    between: bool,
}

/// Write an English verse, filed under `home`, in the compact form: words
/// rendering the same Hebrew next to each other gather into one span, spaces
/// are collapsed, and supplied words are braced.
fn write_verse(pieces: &[Piece], home: i64) -> String {
    let mut runs: Vec<Run> = Vec::new();
    for piece in pieces {
        match piece {
            Piece::Text(text) => match runs.last_mut() {
                Some(last) if last.between => last.text.push_str(text),
                _ => runs.push(Run {
                    text: text.clone(),
                    supplied: false,
                    renders: Vec::new(),
                    between: true,
                }),
            },
            Piece::Word {
                text,
                supplied,
                renders,
            } => {
                let joins = |run: &Run| {
                    !run.between && run.supplied == *supplied && run.renders == *renders
                };
                let len = runs.len();
                // Only a space between this and a run it joins.
                if len >= 2
                    && runs[len - 1].between
                    && runs[len - 1].text.trim().is_empty()
                    && joins(&runs[len - 2])
                {
                    runs.pop();
                    let run = runs.last_mut().unwrap();
                    run.text.push(' ');
                    run.text.push_str(text);
                } else if let Some(run) = runs.last_mut().filter(|r| joins(r)) {
                    run.text.push_str(text);
                } else {
                    runs.push(Run {
                        text: text.clone(),
                        supplied: *supplied,
                        renders: renders.clone(),
                        between: false,
                    });
                }
            }
        }
    }

    let mut out = String::new();
    for run in &runs {
        if run.between {
            let mut last_space = false;
            for c in run.text.chars() {
                if c.is_whitespace() {
                    if !last_space {
                        out.push(' ');
                    }
                    last_space = true;
                } else {
                    push_escaped(&mut out, c.encode_utf8(&mut [0; 4]), &['[', '{', '}']);
                    last_space = false;
                }
            }
            continue;
        }
        if run.supplied {
            out.push('{');
        }
        if run.renders.is_empty() {
            push_escaped(&mut out, &run.text, &['[', '{', '}']);
        } else {
            out.push('[');
            push_escaped(&mut out, &run.text, &['|']);
            out.push('|');
            let links: Vec<String> = run.renders.iter().map(|&w| link(home, w)).collect();
            out.push_str(&links.join(","));
            out.push(']');
        }
        if run.supplied {
            out.push('}');
        }
    }
    out.trim().to_string()
}

/// Read one book's USFM, the ULT's and its source text's, into its prepared
/// form. Returns the book and the alignments that named a word the source
/// text does not have where they say.
#[cfg(test)]
fn prepare_book(ult: &str, source: &str, testament: Testament) -> Result<(PreparedBook, usize)> {
    let words = source_words(&read_usfm(source)?, testament);
    let (verses, unresolved) = source_verses(&read_usfm(ult)?, &words, testament);
    let source = words.into_iter().map(|word| word.text).collect();
    Ok((PreparedBook { source, verses }, unresolved))
}

/// One prepared book, and the corpus's words for the book in order, each with
/// its letters ([`Testament::letters`]). Returns each verse's compact English
/// by ref.
fn build_book(
    book: &PreparedBook,
    testament: Testament,
    corpus: &[(CorpusWord, String)],
    summary: &mut TranslationSummary,
) -> Vec<(i64, String)> {
    let letters: Vec<String> = book.source.iter().map(|w| testament.letters(w)).collect();
    let from: Vec<&str> = letters.iter().map(String::as_str).collect();
    let to: Vec<&str> = corpus.iter().map(|(_, l)| l.as_str()).collect();
    let mut placed = line_up(&from, &to, testament == Testament::Old);
    if testament == Testament::New {
        place_leftovers(&from, &to, &mut placed);
    }
    let words: Vec<CorpusWord> = corpus.iter().map(|(w, _)| *w).collect();
    let english = english_verses(&book.verses, &placed, &words, summary);
    let rendered: std::collections::HashSet<CorpusWord> = english
        .iter()
        .flat_map(|verse| &verse.pieces)
        .filter_map(|piece| match piece {
            Piece::Word { renders, .. } => Some(renders),
            Piece::Text(_) => None,
        })
        .flatten()
        .copied()
        .collect();
    summary.corpus_words += words.len();
    summary.rendered += rendered.len();

    // Each source verse's English, as one or more parts.
    let mut parts_of: Vec<(i64, Vec<(u16, String)>)> = Vec::new();
    for verse in english {
        let Some(home) = home_verse(&verse) else {
            debug!("ULT {:?}: renders no word of the corpus", verse.verse);
            summary.dropped += 1;
            continue;
        };
        // The UGNT divides verses differently from the TR here and there,
        // so its English is divided again by the TR's verses.
        let parts = match testament {
            Testament::Old => vec![(home, verse.pieces)],
            Testament::New => divided(verse.pieces, home),
        };
        for (home, pieces) in parts {
            // Where two English verses render the same source verse, the
            // ULT's order holds for the Hebrew; for the Greek, whose verses
            // the two texts sometimes order differently (Philippians
            // 1:16-17), the first word each renders decides.
            let first = match testament {
                Testament::Old => 0,
                Testament::New => first_rendered(&pieces, home),
            };
            let text = write_verse(&pieces, home);
            match parts_of.iter_mut().find(|(r, _)| *r == home) {
                Some((_, parts)) => parts.push((first, text)),
                None => parts_of.push((home, vec![(first, text)])),
            }
        }
    }
    let mut verses: Vec<(i64, String)> = parts_of
        .into_iter()
        .map(|(home, mut parts)| {
            parts.sort_by_key(|(first, _)| *first);
            let texts: Vec<String> = parts.into_iter().map(|(_, text)| text).collect();
            (home, texts.join(" "))
        })
        .collect();
    verses.sort_by_key(|(r, _)| *r);
    summary.verses += verses.len();
    verses
}

/// A book's USFM file in `dir`, by the number its name starts with.
fn book_file(dir: &Path, number: usize) -> Result<PathBuf> {
    let prefix = format!("{number:02}-");
    std::fs::read_dir(dir)
        .with_context(|| format!("reading {}", dir.display()))?
        .filter_map(|entry| entry.ok().map(|e| e.path()))
        .find(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with(&prefix) && n.ends_with(".usfm"))
        })
        .with_context(|| format!("no book {number} in {}", dir.display()))
}

/// The prepared files in `src_texts/unfoldingWord`. Each line starts with
/// the book's number in the English order (`01` Genesis … `39` Malachi, `40`
/// Matthew … `66` Revelation) and a chapter and verse in the texts' own
/// numbering, which only make the files readable: the build goes by words.
///
/// - `uhb.tsv`: every word of the UHB, in order, as it is written.
/// - `ugnt.tsv`: every word of the UGNT, likewise.
/// - `ult.tsv`: every verse of the ULT, in the form [`write_pieces`] writes.
const PREPARED_UHB: &str = "uhb.tsv";
const PREPARED_UGNT: &str = "ugnt.tsv";
const PREPARED_ULT: &str = "ult.tsv";

/// The books of the English order, and the directory each testament's source
/// text is fetched into. unfoldingWord numbers its files as the English order
/// does but for skipping 40, so that Matthew is `41-MAT.usfm`.
const BOOKS: std::ops::RangeInclusive<usize> = 1..=66;
const UHB_DIR: &str = "hbo_uhb";
const UGNT_DIR: &str = "el-x-koine_ugnt";

fn file_number(number: usize) -> usize {
    match Testament::of(number) {
        Testament::Old => number,
        Testament::New => number + 1,
    }
}

/// Characters a backslash escapes in the prepared ULT: the escape itself,
/// the brackets that delimit a word and the braces round a supplied one, the
/// bar between a word and its links, and the line and field separators
/// (written `\n` and `\t`).
fn push_prepared(out: &mut String, text: &str) {
    for c in text.chars() {
        match c {
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            '\\' | '[' | ']' | '{' | '}' | '|' => {
                out.push('\\');
                out.push(c);
            }
            c => out.push(c),
        }
    }
}

/// Write a verse's pieces: text between words as it is, escaped; a word as
/// `[text|links]`, its links the indices of the source words it renders in
/// its book, comma separated; a supplied word braced, `{[text|links]}`.
fn write_pieces(pieces: &[SourcePiece]) -> String {
    let mut out = String::new();
    for piece in pieces {
        match piece {
            SourcePiece::Text(text) => push_prepared(&mut out, text),
            SourcePiece::Word {
                text,
                supplied,
                renders,
            } => {
                if *supplied {
                    out.push('{');
                }
                out.push('[');
                push_prepared(&mut out, text);
                out.push('|');
                let links: Vec<String> = renders.iter().map(usize::to_string).collect();
                out.push_str(&links.join(","));
                out.push(']');
                if *supplied {
                    out.push('}');
                }
            }
        }
    }
    out
}

/// Read pieces written by [`write_pieces`].
fn parse_pieces(line: &str) -> Result<Vec<SourcePiece>> {
    let mut pieces = Vec::new();
    let mut chars = line.chars();
    let mut text = String::new();
    let mut supplied = false;
    let escaped = |c: Option<char>| -> Result<char> {
        Ok(match c.context("a trailing backslash")? {
            'n' => '\n',
            't' => '\t',
            c => c,
        })
    };
    while let Some(c) = chars.next() {
        match c {
            '\\' => text.push(escaped(chars.next())?),
            '{' => supplied = true,
            '}' => supplied = false,
            '[' => {
                if !text.is_empty() {
                    pieces.push(SourcePiece::Text(std::mem::take(&mut text)));
                }
                let mut word = String::new();
                loop {
                    match chars.next().context("an unterminated word")? {
                        '\\' => word.push(escaped(chars.next())?),
                        '|' => break,
                        c => word.push(c),
                    }
                }
                let links: String = chars.by_ref().take_while(|&c| c != ']').collect();
                let renders = links
                    .split(',')
                    .filter(|l| !l.is_empty())
                    .map(|l| l.parse().with_context(|| format!("a link {l:?}")))
                    .collect::<Result<_>>()?;
                pieces.push(SourcePiece::Word {
                    text: word,
                    supplied,
                    renders,
                });
            }
            c => text.push(c),
        }
    }
    if !text.is_empty() {
        pieces.push(SourcePiece::Text(text));
    }
    Ok(pieces)
}

/// What `db prepare unfoldingword` wrote, for the log.
#[derive(Debug, Default)]
pub struct PrepareSummary {
    pub hebrew_words: usize,
    pub greek_words: usize,
    pub verses: usize,
    /// Alignments naming a word the UHB or UGNT does not have where they say,
    /// which the prepared files leave out.
    pub unresolved: usize,
}

/// `db prepare unfoldingword`: read the ULT's, UHB's and UGNT's USFM from
/// `from`'s `en_ult`, `hbo_uhb` and `el-x-koine_ugnt` and write the prepared
/// files into `out_dir`.
pub fn prepare(from: &Path, out_dir: &Path) -> Result<PrepareSummary> {
    let mut summary = PrepareSummary::default();
    let (mut uhb_out, mut ugnt_out, mut ult_out) = (String::new(), String::new(), String::new());
    for number in BOOKS {
        let testament = Testament::of(number);
        let read = |name: &str| -> Result<String> {
            let path = book_file(&from.join(name), file_number(number))?;
            std::fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))
        };
        let (source_dir, source_out) = match testament {
            Testament::Old => (UHB_DIR, &mut uhb_out),
            Testament::New => (UGNT_DIR, &mut ugnt_out),
        };
        let words = source_words(&read_usfm(&read(source_dir)?)?, testament);
        let (verses, unresolved) = source_verses(&read_usfm(&read("en_ult")?)?, &words, testament);
        summary.unresolved += unresolved;
        for word in &words {
            if word.text.contains(['\t', '\n']) {
                bail!(
                    "a source word the prepared form cannot hold: {:?}",
                    word.text
                );
            }
            let (chapter, verse) = word.verse;
            source_out.push_str(&format!("{number:02}\t{chapter}:{verse}\t{}\n", word.text));
        }
        for verse in &verses {
            let (chapter, v) = verse.verse;
            ult_out.push_str(&format!(
                "{number:02}\t{chapter}:{v}\t{}\n",
                write_pieces(&verse.pieces)
            ));
        }
        match testament {
            Testament::Old => summary.hebrew_words += words.len(),
            Testament::New => summary.greek_words += words.len(),
        }
        summary.verses += verses.len();
    }
    std::fs::create_dir_all(out_dir)?;
    for (name, text) in [
        (PREPARED_UHB, uhb_out),
        (PREPARED_UGNT, ugnt_out),
        (PREPARED_ULT, ult_out),
    ] {
        let path = out_dir.join(name);
        std::fs::write(&path, text).with_context(|| format!("writing {}", path.display()))?;
    }
    Ok(summary)
}

/// The prepared books, by number (1 Genesis … 66 Revelation).
fn read_prepared(dir: &Path) -> Result<HashMap<usize, PreparedBook>> {
    let read = |name: &str| -> Result<String> {
        let path = dir.join(name);
        std::fs::read_to_string(&path).with_context(|| {
            format!(
                "reading {} (run scripts/fetch-unfoldingword.sh)",
                path.display()
            )
        })
    };
    let fields = |line: &str| -> Result<(usize, String)> {
        let mut parts = line.splitn(3, '\t');
        let number = parts.next().and_then(|n| n.parse().ok());
        let _verse = parts.next();
        match (number, parts.next()) {
            (Some(number), Some(rest)) => Ok((number, rest.to_string())),
            _ => bail!("an unreadable prepared line: {line:?}"),
        }
    };
    let mut books: HashMap<usize, PreparedBook> = HashMap::new();
    for name in [PREPARED_UHB, PREPARED_UGNT] {
        for line in read(name)?.lines() {
            let (number, word) = fields(line)?;
            books.entry(number).or_default().source.push(word);
        }
    }
    for line in read(PREPARED_ULT)?.lines() {
        let (number, pieces) = fields(line)?;
        let verse = line.split('\t').nth(1).unwrap_or_default();
        let verse = verse
            .split_once(':')
            .and_then(|(c, v)| Some((c.parse().ok()?, v.parse().ok()?)))
            .with_context(|| format!("an unreadable verse {verse:?}"))?;
        books.entry(number).or_default().verses.push(SourceVerse {
            verse,
            pieces: parse_pieces(&pieces)?,
        });
    }
    Ok(books)
}

/// The source words a verse's English renders, each once, in order.
fn rendered(pieces: &[SourcePiece]) -> Vec<usize> {
    let mut out: Vec<usize> = Vec::new();
    for piece in pieces {
        if let SourcePiece::Word { renders, .. } = piece {
            for &word in renders {
                if !out.contains(&word) {
                    out.push(word);
                }
            }
        }
    }
    out.sort_unstable();
    out
}

/// Replace verses of the prepared ULT with Haqor's reviewed revisions, from
/// [`ULT_REVISIONS`] when the file exists. Each line is `book \t chapter:verse
/// \t English \t why`, the book and verse as the ULT numbers them and the
/// English in the prepared form (`[word|source index]`, `{supplied}`). A
/// revision changes only the English: it must render exactly the source words
/// the ULT's verse renders, so no alignment is lost or invented. Blank lines
/// and lines starting `#` are comments.
fn apply_revisions(books: &mut HashMap<usize, PreparedBook>, path: &Path) -> Result<usize> {
    if !path.exists() {
        return Ok(0);
    }
    let text =
        std::fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
    let mut applied = 0;
    for (index, line) in text.lines().enumerate() {
        let at = || format!("{}:{}", path.display(), index + 1);
        if line.trim().is_empty() || line.starts_with('#') {
            continue;
        }
        let fields: Vec<&str> = line.split('\t').collect();
        let [book, verse, english, why] = fields[..] else {
            bail!("{}: expected book, verse, English and why", at());
        };
        if why.trim().is_empty() {
            bail!("{}: a revision must say why", at());
        }
        let book: usize = book
            .parse()
            .with_context(|| format!("{}: unreadable book", at()))?;
        let verse: ChapterVerse = verse
            .split_once(':')
            .and_then(|(c, v)| Some((c.parse().ok()?, v.parse().ok()?)))
            .with_context(|| format!("{}: unreadable verse {verse:?}", at()))?;
        let pieces = parse_pieces(english).with_context(at)?;
        let target = books
            .get_mut(&book)
            .and_then(|b| b.verses.iter_mut().find(|v| v.verse == verse))
            .with_context(|| format!("{}: the ULT has no verse {book} {verse:?}", at()))?;
        if rendered(&pieces) != rendered(&target.pieces) {
            bail!(
                "{}: the revision renders source words {:?}, the ULT's verse {:?}",
                at(),
                rendered(&pieces),
                rendered(&target.pieces)
            );
        }
        target.pieces = pieces;
        applied += 1;
    }
    Ok(applied)
}

/// Haqor's own English for verses of the TR, in `data_dir`'s [`SUPPLEMENT`]:
/// a line a verse, its reference as `1Jn.5.7`, a tab, and its English in the
/// stored form, its links naming the verse's TR words by position. Blank
/// lines and lines starting `#` are skipped. Each replaces whatever English
/// the ULT gives its verse.
fn read_supplement(path: &Path) -> Result<Vec<(i64, String)>> {
    let text =
        std::fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;
    let mut verses = Vec::new();
    for line in text.lines() {
        if line.trim().is_empty() || line.starts_with('#') {
            continue;
        }
        let (reference, english) = line
            .split_once('\t')
            .with_context(|| format!("{}: a line without a tab: {line:?}", path.display()))?;
        let (book, chapter, verse) = crate::journeys::parse_ref(reference)
            .with_context(|| format!("{}: an unreadable verse {reference:?}", path.display()))?;
        if book < 40 {
            bail!(
                "{}: {reference} is not in the New Testament",
                path.display()
            );
        }
        if haqor_core::translation::parse(english, chapter, verse).is_none() {
            bail!("{}: {reference}'s English does not parse", path.display());
        }
        verses.push((
            pack_ref(book.into(), chapter.into(), verse.into()),
            english.to_string(),
        ));
    }
    Ok(verses)
}

/// What [`build_translation`] wrote, for the log.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct TranslationBuild {
    /// The ULT, against the Hebrew and against the TR.
    pub hebrew: TranslationSummary,
    pub greek: TranslationSummary,
    /// TR verses given Haqor's English, of them how many the ULT had none for.
    pub supplemented: usize,
    pub supplied_missing: usize,
    /// Verses of the Peshitta given Murdock's English, and those left without.
    pub peshitta: usize,
    pub peshitta_missing: usize,
    /// Bytes stored, compressed or not, all verses together.
    pub bytes: usize,
}

/// Read the reviewed, word-linked Peshitta translation overrides. The file is
/// a required source file: verses absent from it retain Murdock's translation
/// and remain unaligned. Each override must account for every Peshitta word
/// at least once. English word order may differ from source order, and a
/// source word's prefixes and stem may own separate English spans. Punctuation
/// and spaces may stand alone.
fn read_peshitta_overrides(
    src_texts: &Path,
    db: &Connection,
    peshitta: &HashSet<i64>,
) -> Result<HashMap<i64, String>> {
    let path = src_texts.join(PESHITTA_TRANSLATION);
    let text = fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?;
    let mut overrides = HashMap::new();
    for (line_no, line) in text.lines().enumerate() {
        let line_no = line_no + 1;
        let line = line.trim_end_matches('\r');
        if line.trim().is_empty() || line.trim_start().starts_with('#') {
            continue;
        }
        let mut fields = line.splitn(3, '\t');
        let book: u8 = fields
            .next()
            .with_context(|| format!("{path:?}:{line_no}: missing book"))?
            .parse()
            .with_context(|| format!("{path:?}:{line_no}: invalid book"))?;
        let cv = fields
            .next()
            .with_context(|| format!("{path:?}:{line_no}: missing chapter:verse"))?;
        let (chapter, verse) = cv
            .split_once(':')
            .with_context(|| format!("{path:?}:{line_no}: invalid chapter:verse"))?;
        let chapter: u8 = chapter.parse().context("invalid chapter")?;
        let verse: u8 = verse.parse().context("invalid verse")?;
        let english = fields
            .next()
            .with_context(|| format!("{path:?}:{line_no}: missing translation"))?;
        let mut supplied = false;
        let mut escaped = false;
        for c in english.chars() {
            if escaped {
                escaped = false;
            } else if c == '\\' {
                escaped = true;
            } else if c == '{' {
                if supplied {
                    bail!("{path:?}:{line_no}: nested supplied markup");
                }
                supplied = true;
            } else if c == '}' {
                if !supplied {
                    bail!("{path:?}:{line_no}: unmatched supplied markup close");
                }
                supplied = false;
            }
        }
        if escaped || supplied {
            bail!("{path:?}:{line_no}: unclosed markup escape or supplied span");
        }
        let reference = pack_ref(book.into(), chapter.into(), verse.into());
        if !peshitta.contains(&reference) {
            bail!("{path:?}:{line_no}: {book}:{chapter}:{verse} is not a Peshitta verse");
        }
        if overrides.insert(reference, english.to_owned()).is_some() {
            bail!("{path:?}:{line_no}: duplicate {book}:{chapter}:{verse}");
        }
        let spans = haqor_core::translation::parse(english, chapter, verse)
            .with_context(|| format!("{path:?}:{line_no}: translation does not parse"))?;
        // These are the exact source-token ordinals copied by gen-runtime.
        // Reading verse.words as UTF-8 would fail for --blob-codec zstd.
        let expected = db
            .prepare("SELECT ord FROM nt_word WHERE ref = ?1 ORDER BY ord")?
            .query_map([reference], |row| row.get::<_, u16>(0))?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        if expected.is_empty() {
            bail!("{path:?}:{line_no}: Peshitta verse has no words");
        }
        let mut linked = Vec::new();
        for span in &spans {
            let mut span_positions = HashSet::new();
            if !span.words.is_empty() && !span.text.chars().any(char::is_alphanumeric) {
                bail!("{path:?}:{line_no}: linked text is empty");
            }
            if span.words.is_empty() && span.text.chars().any(|c| c.is_alphanumeric()) {
                bail!("{path:?}:{line_no}: unlinked lexical text {:?}", span.text);
            }
            for word in &span.words {
                if (word.chapter, word.verse) != (chapter, verse) {
                    bail!("{path:?}:{line_no}: link leaves {book}:{chapter}:{verse}");
                }
                if !span_positions.insert(word.position) {
                    bail!("{path:?}:{line_no}: duplicate source position within one span");
                }
                linked.push(word.position);
            }
        }
        linked.sort_unstable();
        linked.dedup();
        if linked != expected {
            bail!(
                "{path:?}:{line_no}: linked positions {:?}, expected {:?}",
                linked,
                expected
            );
        }
    }
    Ok(overrides)
}

/// One testament of a prepared ULT, built against its corpus: `query` reads
/// a book's words in order (ref, position, text) between two refs.
fn build_testament(
    db: &Connection,
    books: &HashMap<usize, PreparedBook>,
    testament: Testament,
    query: &str,
    summary: &mut TranslationSummary,
) -> Result<Vec<(i64, String)>> {
    let mut words = db.prepare(query)?;
    let mut verses = Vec::new();
    for number in BOOKS.filter(|&n| Testament::of(n) == testament) {
        // Both texts number their books in the English order, as the TSK's
        // book keys do.
        let book = crate::tsk::book_of_key(number).context("a book of the Bible")?;
        let prepared = books
            .get(&number)
            .with_context(|| format!("no book {number} in the prepared ULT"))?;
        let first = pack_ref(book.into(), 0, 0);
        let corpus = words
            .query_map([first, first | 0xffff], |row| {
                Ok((
                    (row.get(0)?, row.get(1)?),
                    testament.letters(&row.get::<_, String>(2)?),
                ))
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        if corpus.is_empty() {
            bail!("book {book} has no words in the corpus");
        }
        let mut book_summary = TranslationSummary::default();
        verses.extend(build_book(prepared, testament, &corpus, &mut book_summary));
        debug!("ULT book {number}: {book_summary:?}");
        *summary += book_summary;
    }
    Ok(verses)
}

/// Rebuild the translation tables of a runtime database in place: the ULT
/// from the prepared files in `src_texts/unfoldingWord`, Haqor's supplement
/// to it from `data_dir`, and Murdock's from `src_texts/Murdock` with reviewed
/// links from `src_texts/Haqor-Peshitta/translation.tsv`. The New
/// Testament's are left out of a database without the TR (`greek_word`).
pub fn build_translation(
    db: &Connection,
    src_texts: &Path,
    data_dir: &Path,
) -> Result<TranslationBuild> {
    let mut books = read_prepared(&source_dir(src_texts))?;
    apply_revisions(&mut books, &data_dir.join(ULT_REVISIONS))?;
    let tx = db.unchecked_transaction()?;
    tx.execute_batch(SCHEMA)?;
    let mut build = TranslationBuild::default();
    let mut verses = build_testament(
        &tx,
        &books,
        Testament::Old,
        "SELECT w.ref, w.position, s.text FROM word w JOIN surface s USING(surface_id) \
         WHERE w.ref BETWEEN ?1 AND ?2 ORDER BY w.ref, w.position",
        &mut build.hebrew,
    )?;
    let mut greek = Vec::new();
    if has_table(&tx, "greek_word")? {
        greek = build_testament(
            &tx,
            &books,
            Testament::New,
            "SELECT ref, position, word FROM greek_word WHERE ref BETWEEN ?1 AND ?2 \
             ORDER BY ref, position",
            &mut build.greek,
        )?;
        let mut has_words =
            tx.prepare("SELECT count(*), max(position) FROM greek_word WHERE ref = ?1")?;
        for (reference, english) in read_supplement(&data_dir.join(SUPPLEMENT))? {
            let (count, last): (i64, Option<i64>) =
                has_words.query_row([reference], |row| Ok((row.get(0)?, row.get(1)?)))?;
            let (chapter, verse) = (((reference >> 8) & 0xff) as u8, (reference & 0xff) as u8);
            let spans = haqor_core::translation::parse(&english, chapter, verse)
                .context("a supplemented verse")?;
            let beyond = spans.iter().flat_map(|s| &s.words).any(|w| {
                (w.chapter, w.verse) != (chapter, verse)
                    || last.is_none_or(|l| i64::from(w.position) > l)
            });
            if count == 0 || beyond {
                bail!("{SUPPLEMENT}: verse {reference:#x} links a word the TR does not have");
            }
            build.supplemented += 1;
            match greek.iter_mut().find(|(r, _)| *r == reference) {
                Some((_, existing)) => *existing = english,
                None => {
                    build.supplied_missing += 1;
                    greek.push((reference, english));
                }
            }
        }
        greek.sort_by_key(|(r, _)| *r);
    } else {
        info!("No TR in the database: building the Old Testament's English only");
    }
    let murdock = crate::murdock::read_prepared(&crate::murdock::source_dir(src_texts))?;
    let peshitta: std::collections::HashSet<i64> = tx
        .prepare("SELECT ref FROM verse WHERE ref >= ?1")?
        .query_map([pack_ref(40, 0, 0)], |row| row.get(0))?
        .collect::<rusqlite::Result<_>>()?;
    let before = verses.len();
    for (reference, english) in murdock {
        if peshitta.contains(&reference) {
            verses.push((reference, english));
        } else {
            debug!("Murdock: verse {reference:#x} is not the Peshitta's");
        }
    }
    build.peshitta = verses.len() - before;
    build.peshitta_missing = peshitta.len() - build.peshitta;
    by_verse(&mut verses, HEBREW, "the Hebrew's English")?;
    by_verse(&mut verses, MURDOCK, "Murdock's English")?;
    // Reviewed links are loaded from versioned sources on every rebuild.
    // Unreviewed Peshitta verses keep
    // Murdock's readable text but deliberately remain unaligned.
    let peshitta_overrides = read_peshitta_overrides(src_texts, &tx, &peshitta)?;
    let mut verse_indices: HashMap<i64, usize> = verses
        .iter()
        .enumerate()
        .map(|(index, (reference, _))| (*reference, index))
        .collect();
    for (reference, english) in peshitta_overrides {
        if let Some(&index) = verse_indices.get(&reference) {
            verses[index].1 = english;
        }
    }
    let new_testament = pack_ref(40, 0, 0);
    by_verse(&mut greek, ADVERSARY, "the TR's English")?;
    by_verse(&mut greek, HINNOM, "the TR's English")?;
    by_verse(&mut greek, STAUROS, "the TR's English")?;
    by_verse(&mut greek, CRUCIFY, "the TR's English")?;
    for (reference, english) in verses.iter_mut().chain(greek.iter_mut()) {
        let ecclesia = replace_words(english, &ECCLESIA);
        *english = if *reference < new_testament {
            replace_name(&replace_words(&ecclesia, &COVERING), SHEOL)
        } else {
            replace_name(&replace_words(&ecclesia, &PROPITIATION), HADES)
        };
    }
    by_verse(&mut greek, &IMPERSONAL, "the Spirit's pronouns")?;
    // Apply reviewed text last, after all fallback editions have been normalized.
    let mut greek_indices: HashMap<_, _> = greek
        .iter()
        .enumerate()
        .map(|(i, (r, _))| (*r, i))
        .collect();
    for (source, reference, english) in crate::runtime_db::apply_reviews(&tx, src_texts)? {
        let (rows, indices) = if source == "greek" {
            (&mut greek, &mut greek_indices)
        } else {
            (&mut verses, &mut verse_indices)
        };
        let i = *indices.entry(reference).or_insert(rows.len());
        if i == rows.len() {
            rows.push((reference, english));
        } else {
            rows[i].1 = english;
        }
    }
    for (_, english) in verses.iter_mut().chain(greek.iter_mut()) {
        *english = drop_object_marker(english);
    }
    build.bytes = write_verses(
        &tx,
        &[
            ("translation_verse", &verses),
            ("greek_translation_verse", &greek),
        ],
    )?;
    // Full generation imports the articles later. Incremental translation
    // builds must refresh the dictionary links to the new token reviews.
    if tx.table_exists(None, "haqor_lexicon")? {
        tx.execute_batch(include_str!("dictionary.sql"))?;
    }
    tx.commit()?;
    for (name, summary) in [("Hebrew", build.hebrew), ("TR", build.greek)] {
        info!(
            "Translation against the {name}: {} verses; {} of {} English words linked ({} on \
             words the corpus lacks; {} verses dropped); {} of {} words rendered",
            summary.verses,
            summary.linked,
            summary.words,
            summary.unplaced,
            summary.dropped,
            summary.rendered,
            summary.corpus_words
        );
    }
    info!(
        "Translation: {} TR verses supplemented ({} the ULT has none for), {} Peshitta verses \
         from Murdock ({} without), {} KiB",
        build.supplemented,
        build.supplied_missing,
        build.peshitta,
        build.peshitta_missing,
        build.bytes / 1024
    );
    Ok(build)
}

pub(crate) fn has_table(db: &Connection, name: &str) -> Result<bool> {
    Ok(db.query_row(
        "SELECT EXISTS(SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = ?1)",
        [name],
        |row| row.get(0),
    )?)
}

/// Whether the database stores its blobs compressed (`meta.blob_codec`).
/// A database without a `meta` table, as the tests build, does not.
pub(crate) fn compresses_blobs(db: &Connection) -> Result<bool> {
    if !has_table(db, "meta")? {
        return Ok(false);
    }
    let codec: Option<String> = db
        .query_row(
            "SELECT value FROM meta WHERE key = 'blob_codec'",
            [],
            |row| row.get(0),
        )
        .optional()?;
    match codec.as_deref() {
        None | Some("none") => Ok(false),
        Some("zstd") => Ok(true),
        Some(other) => bail!("unknown blob codec {other:?}"),
    }
}

/// The id a zstd dictionary declares in its header, which the frames
/// compressed with it repeat.
pub(crate) fn dictionary_id(dictionary: &[u8]) -> Option<u32> {
    Some(u32::from_le_bytes(dictionary.get(4..8)?.try_into().ok()?))
}

/// Write each table's verses in the form `meta.blob_codec` asks for: as they
/// are, or compressed against one dictionary trained on them all, stored as
/// [`DICT_ID`]. Returns the bytes written.
fn write_verses(db: &Connection, tables: &[(&str, &[(i64, String)])]) -> Result<usize> {
    let mut bytes = 0;
    if !compresses_blobs(db)? {
        for (table, verses) in tables {
            let mut insert =
                db.prepare(&format!("INSERT INTO {table}(ref, text) VALUES (?1, ?2)"))?;
            for (reference, text) in verses.iter() {
                insert.execute(params![reference, text.as_bytes()])?;
                bytes += text.len();
            }
        }
        return Ok(bytes);
    }
    let samples: Vec<&[u8]> = tables
        .iter()
        .flat_map(|(_, verses)| verses.iter().map(|(_, t)| t.as_bytes()))
        .collect();
    let dictionary = zstd::dict::from_samples(&samples, ZSTD_DICT_BYTES)
        .context("training the translation's zstd dictionary")?;
    // The two dictionaries must differ in id for a frame to name its own.
    let others: Vec<Vec<u8>> = db
        .prepare("SELECT data FROM blob_dict WHERE dict_id != ?1")?
        .query_map([DICT_ID], |row| row.get(0))?
        .collect::<rusqlite::Result<_>>()?;
    let id = dictionary_id(&dictionary).context("an unreadable trained dictionary")?;
    if others.iter().any(|other| dictionary_id(other) == Some(id)) {
        bail!("the translation's zstd dictionary has the same id ({id}) as another");
    }
    db.execute(
        "INSERT OR REPLACE INTO blob_dict(dict_id, data) VALUES (?1, ?2)",
        params![DICT_ID, dictionary],
    )?;
    let mut compressor = zstd::bulk::Compressor::with_dictionary(ZSTD_LEVEL, &dictionary)
        .context("preparing the translation's zstd compressor")?;
    for (table, verses) in tables {
        let mut insert = db.prepare(&format!("INSERT INTO {table}(ref, text) VALUES (?1, ?2)"))?;
        for (reference, text) in verses.iter() {
            let blob = compressor
                .compress(text.as_bytes())
                .context("compressing a verse")?;
            bytes += blob.len();
            insert.execute(params![reference, blob])?;
        }
    }
    info!(
        "Trained a {} byte dictionary for the translation",
        dictionary.len()
    );
    Ok(bytes)
}

/// `db gen-translation`: rebuild the translation tables of the runtime
/// database at `path` in place and re-stamp it, so syncing it to the app
/// reinstalls it.
pub fn gen_translation(path: &Path, src_texts: &Path, data_dir: &Path) -> Result<TranslationBuild> {
    let db = Connection::open(path).with_context(|| format!("opening {}", path.display()))?;
    let build = build_translation(&db, src_texts, data_dir)?;
    crate::runtime_db::restamp_built(&db)?;
    Ok(build)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn object_marker_is_dropped() {
        // Genesis 31:1, both forms the reviews write, and "object" as a word.
        assert_eq!(
            drop_object_marker(
                "[has taken|6] {([object|8])} [everything|9], [he has gained|14] {([object|15])} [all|16]"
            ),
            "[has taken|6] [everything|9,8], [he has gained|14] [all|16,15]"
        );
        assert_eq!(
            drop_object_marker("[and I will charge|9] {[(object)|10]} [the bloodshed of|11]"),
            "[and I will charge|9] [the bloodshed of|11,10]"
        );
        assert_eq!(
            drop_object_marker("“{([object|3,4])} [him|5]—{([object|6])} [her|7]"),
            "“[him|5,3,4]—[her|7,6]"
        );
        assert_eq!(drop_object_marker("[saw|1] {([object|2])}."), "[saw|1,2].");
        assert_eq!(
            drop_object_marker("[an object of hissing|7] [object|8]"),
            "[an object of hissing|7] [object|8]"
        );
    }

    fn exodus_3_14() -> HashMap<usize, PreparedBook> {
        let mut books = HashMap::new();
        books.insert(
            2,
            PreparedBook {
                source: Vec::new(),
                verses: vec![SourceVerse {
                    verse: (3, 14),
                    pieces: parse_pieces(r"“[I|810]\n[AM|810]\n[WHO|811]\n[I|812]\n[AM|812].”")
                        .unwrap(),
                }],
            },
        );
        books
    }

    fn revise(books: &mut HashMap<usize, PreparedBook>, file: &str) -> Result<usize> {
        let path = std::env::temp_dir().join(format!(
            "haqor-ult-revisions-{}-{}.tsv",
            std::process::id(),
            file.len()
        ));
        std::fs::write(&path, file).unwrap();
        let result = apply_revisions(books, &path);
        std::fs::remove_file(&path).unwrap();
        result
    }

    #[test]
    fn reads_completed_review_packets_and_ignores_partial_translation() {
        let src = std::env::temp_dir().join(format!("haqor-review-packets-{}", std::process::id()));
        let root = src.join("Haqor-Review");
        let path = root.join("peshitta/40/1/2.json");
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(
            &path,
            r#"{"source":"peshitta","book":40,"chapter":1,"verse":2,"words":[],"review":{"translation":"[one|0]"}}"#,
        )
        .unwrap();
        std::fs::write(
            root.join("peshitta/40/1/3.json"),
            r#"{"source":"peshitta","book":40,"chapter":1,"verse":3,"words":[]}"#,
        )
        .unwrap();
        let db = Connection::open_in_memory().unwrap();
        let tx = db.unchecked_transaction().unwrap();
        let result = crate::runtime_db::apply_reviews(&tx, &src).unwrap();
        assert_eq!(
            result,
            vec![(
                "peshitta".to_owned(),
                pack_ref(40, 1, 2),
                "[one|0]".to_owned()
            )]
        );
        std::fs::remove_dir_all(src).unwrap();
    }

    #[test]
    fn a_revision_replaces_the_ults_english() {
        let mut books = exodus_3_14();
        let applied = revise(
            &mut books,
            "# comment\n02\t3:14\t“[I|810]\\n[WILL|810]\\n[BE|810]\\n[WHO|811]\\n[I|812]\\n[WILL|812]\\n[BE|812].”\timperfect\n",
        )
        .unwrap();
        assert_eq!(applied, 1);
        let words: Vec<&str> = books[&2].verses[0]
            .pieces
            .iter()
            .filter_map(|p| match p {
                SourcePiece::Word { text, .. } => Some(text.as_str()),
                SourcePiece::Text(_) => None,
            })
            .collect();
        assert_eq!(words, ["I", "WILL", "BE", "WHO", "I", "WILL", "BE"]);
    }

    #[test]
    fn a_revision_keeps_every_alignment() {
        let mut books = exodus_3_14();
        // Drops 812: refused, and the verse is left as it was.
        let error = revise(
            &mut books,
            "02\t3:14\t“[I|810]\\n[WILL|810]\\n[BE|810].”\twhy\n",
        )
        .unwrap_err()
        .to_string();
        assert!(error.contains("renders source words"), "{error}");
        // A revision must give its reason.
        assert!(revise(&mut books, "02\t3:14\t[I|810]\\n[WHO|811]\\n[I|812]\t \n").is_err());
        // And name a verse the ULT has.
        assert!(revise(&mut books, "02\t3:15\t[I|810]\twhy\n").is_err());
    }

    /// Genesis 1:1-2 as the UHB has them, abridged.
    const UHB: &str = "\\id GEN unfoldingWord® Hebrew Bible
\\c 1
\\p
\\v 1
\\w בְּ\u{2060}רֵאשִׁ֖ית|lemma=\"רֵאשִׁית\"\\w*
\\w בָּרָ֣א|lemma=\"בָּרָא\"\\w*
\\w אֱלֹהִ֑ים|lemma=\"אֱלֹהִים\"\\w*
\\w אֵ֥ת|lemma=\"אֵת\"\\w*
\\w הַ\u{2060}שָּׁמַ֖יִם|lemma=\"שָׁמַיִם\"\\w*׃
\\v 2
\\w וְ\u{2060}חֹ֖שֶׁךְ|lemma=\"חֹשֶׁךְ\"\\w*
\\w עַל|lemma=\"עַל\"\\w*־\\w פְּנֵ֣י|lemma=\"פָּנִים\"\\w*
\\w תְה֑וֹם|lemma=\"תְּהוֹם\"\\w*
\\f + \\ft Q \\+w תְּה֑וֹם|lemma=\"תְּהוֹם\"\\+w*\\f*
";

    /// Their ULT, abridged: \"the heavens\" renders two words, nested, and
    /// \"was\" is supplied.
    const ULT: &str = "\\id GEN EN_ULT
\\h Genesis
\\c 1
\\p
\\v 1 \\zaln-s |x-content=\"בְּ\u{2060}רֵאשִׁ֖ית\" x-occurrence=\"1\"\\*\\w In|x-occurrence=\"1\"\\w*
\\w the|x-occurrence=\"1\"\\w*
\\w beginning|x-occurrence=\"1\"\\w*\\zaln-e\\*
\\zaln-s |x-content=\"אֱלֹהִ֑ים\" x-occurrence=\"1\"\\*\\w God|x-occurrence=\"1\"\\w*\\zaln-e\\*
\\zaln-s |x-content=\"בָּרָ֣א\" x-occurrence=\"1\"\\*\\w created|x-occurrence=\"1\"\\w*\\zaln-e\\*
\\zaln-s |x-content=\"אֵ֥ת\" x-occurrence=\"1\"\\*\\zaln-s |x-content=\"הַ\u{2060}שָּׁמַ֖יִם\" x-occurrence=\"1\"\\*\\w the|x-occurrence=\"2\"\\w*
\\w heavens|x-occurrence=\"1\"\\w*\\zaln-e\\*\\zaln-e\\*.

\\ts\\*
\\v 2 \\zaln-s |x-content=\"וְ\u{2060}חֹ֖שֶׁךְ\" x-occurrence=\"1\"\\*\\w and|x-occurrence=\"1\"\\w*
\\w darkness|x-occurrence=\"1\"\\w*\\zaln-e\\* {\\zaln-s |x-content=\"עַל\" x-occurrence=\"1\"\\*\\w was|x-occurrence=\"1\"\\w*}
\\w over|x-occurrence=\"1\"\\w*\\zaln-e\\*
\\zaln-s |x-content=\"פְּנֵ֣י\" x-occurrence=\"1\"\\*\\w the|x-occurrence=\"1\"\\w*
\\w surface|x-occurrence=\"1\"\\w*
\\w of|x-occurrence=\"1\"\\w*\\zaln-e\\*
\\zaln-s |x-content=\"תְה֑וֹם\" x-occurrence=\"1\"\\*\\w the|x-occurrence=\"2\"\\w*
\\w deep|x-occurrence=\"1\"\\w*\\zaln-e\\*\\f + \\ft Or \\fqa the abyss\\fqa*\\f*.
";

    fn corpus(verses: &[&[&str]]) -> Vec<(CorpusWord, String)> {
        verses
            .iter()
            .enumerate()
            .flat_map(|(v, words)| {
                words
                    .iter()
                    .enumerate()
                    .map(move |(p, w)| ((pack_ref(1, 1, v as i64 + 1), p as u16), bare_letters(w)))
            })
            .collect()
    }

    fn import(ult: &str, uhb: &str, corpus: &[(CorpusWord, String)]) -> Vec<(i64, String)> {
        let mut summary = TranslationSummary::default();
        let (book, _) = prepare_book(ult, uhb, Testament::Old).unwrap();
        // Through the prepared form, as the build reads it.
        let ult: String = book
            .verses
            .iter()
            .map(|v| write_pieces(&v.pieces) + "\n")
            .collect();
        let reread: Vec<_> = ult.lines().map(|l| parse_pieces(l).unwrap()).collect();
        let original: Vec<_> = book.verses.iter().map(|v| v.pieces.clone()).collect();
        assert_eq!(reread, original);
        build_book(&book, Testament::Old, corpus, &mut summary)
    }

    #[test]
    fn writes_aligned_english() {
        let corpus = corpus(&[
            &["בְּרֵאשִׁית", "בָּרָא", "אֱלֹהִים", "אֵת", "הַשָּׁמַיִם"],
            &["וְחֹשֶׁךְ", "עַל", "פְּנֵי", "תְהוֹם"],
        ]);
        let verses = import(ULT, UHB, &corpus);
        assert_eq!(
            verses,
            [
                (
                    pack_ref(1, 1, 1),
                    "[In the beginning|0] [God|2] [created|1] [the heavens|4,3].".to_string()
                ),
                (
                    pack_ref(1, 1, 2),
                    "[and darkness|0] {[was|1]} [over|1] [the surface of|2] [the deep|3]."
                        .to_string()
                ),
            ]
        );
        // And the core reads back what was written.
        let spans = haqor_core::translation::parse(&verses[1].1, 1, 2).unwrap();
        let text: String = spans.iter().map(|s| s.text.as_str()).collect();
        assert_eq!(text, "and darkness was over the surface of the deep.");
        assert!(spans[2].supplied, "{spans:?}");
    }

    /// The English numbering does not decide where a verse goes: the Hebrew
    /// its words render does. Here the UHB's verse 1 is the corpus's verse 2.
    #[test]
    fn files_verses_by_the_hebrew_they_render() {
        let corpus = corpus(&[
            &["שִׁיר", "הַמַּעֲלוֹת"],
            &["בְּרֵאשִׁית", "בָּרָא", "אֱלֹהִים", "אֵת", "הַשָּׁמַיִם"],
            &["וְחֹשֶׁךְ", "עַל", "פְּנֵי", "תְהוֹם"],
        ]);
        let verses = import(ULT, UHB, &corpus);
        assert_eq!(verses[0].0, pack_ref(1, 1, 2));
        assert_eq!(verses[1].0, pack_ref(1, 1, 3));
    }

    /// The corpus writes the qere where the UHB writes the ketiv: the word
    /// still pairs off with its neighbours agreeing.
    #[test]
    fn lines_up_across_differences() {
        let placed = line_up(
            &["א", "כתיב", "ב", "ג", "ד", "הללו", "יה", "ה"],
            &["א", "קרי", "ב", "ג", "ד", "הללויה", "ה"],
            true,
        );
        assert_eq!(
            placed,
            [
                Some(0),
                Some(1),
                Some(2),
                Some(3),
                Some(4),
                Some(5),
                Some(5),
                Some(6)
            ]
        );
        // A verse one text lacks is stepped over.
        let extra: Vec<String> = (0..40).map(|n| format!("x{n}")).collect();
        let mut from = vec!["א", "ב", "ג"];
        from.extend(extra.iter().map(String::as_str));
        from.extend(["ד", "ה", "ו", "ז"]);
        let placed = line_up(&from, &["א", "ב", "ג", "ד", "ה", "ו", "ז"], true);
        assert_eq!(placed[43..], [Some(3), Some(4), Some(5), Some(6)]);
        assert!(placed[3..43].iter().all(Option::is_none));
    }

    #[test]
    fn identity_ignores_mark_order_and_joiners() {
        // Patah then dagesh, and dagesh then patah.
        assert_eq!(
            identity("מִ\u{2060}מַּתָּנָה", true),
            identity("מִמּ\u{5b7}תָּנָה", true)
        );
        assert_ne!(identity("תֹ֨הוּ֙", true), identity("תֹהוּ", true));
        assert_eq!(identity("תֹ֨הוּ֙", false), identity("תֹהוּ", false));
    }

    #[test]
    fn calls_the_church_the_ecclesia() {
        assert_eq!(
            replace_words(
                "Church [the church|6,5] [of the churches|3]; churchyard",
                &ECCLESIA
            ),
            "Ecclesia [the ecclesia|6,5] [of the ecclesias|3]; churchyard"
        );
    }

    #[test]
    fn replaces_the_nth_word() {
        assert_eq!(
            replace_occurrences(
                "[he will give|3] [the] [he] [himself|4], [whom] he",
                &[
                    ("he", 3, "it"),
                    ("he", 2, "that one"),
                    ("himself", 1, "itself")
                ]
            )
            .unwrap(),
            "[he will give|3] [the] [that one] [itself|4], [whom] it"
        );
        assert!(replace_occurrences("[the] [Spirit]", &[("him", 1, "it")]).is_err());
    }

    #[test]
    fn calls_sheol_the_grave() {
        assert_eq!(
            replace_name(
                "[my soul|5] [to Sheol|6]. [Sheol|7] [trembles|8]; “{[Sheol|9]}, [the] \
                 Sheol, [Sheolx|10]",
                SHEOL
            ),
            "[my soul|5] [to the grave|6]. [The grave|7] [trembles|8]; “{[The grave|9]}, \
             [the] the grave, [Sheolx|10]"
        );
        assert_eq!(
            replace_name("Sheol [is|1] [deep]", SHEOL),
            "The grave [is|1] [deep]"
        );
        assert_eq!(
            replace_name("[In the] Sheol [Sheol|2]", SHEOL),
            "[In the] the grave [the grave|2]"
        );
    }

    #[test]
    fn makes_verses_literal_by_verse() {
        let table: &[ByVerse] = &[(40, 4, 10, &[("Satan", 1, "adversary")])];
        let mut verses = vec![(pack_ref(40, 4, 10), "[Go away|5], [Satan|6]!".to_string())];
        by_verse(&mut verses, table, "test").unwrap();
        assert_eq!(verses[0].1, "[Go away|5], [adversary|6]!");
        assert!(by_verse(&mut verses, table, "test").is_err());
        assert!(by_verse(&mut [], table, "test").is_err());
    }

    #[test]
    fn calls_atonement_a_covering() {
        assert_eq!(
            replace_words(
                "[make atonement|3] {[for|4]} [the atonement lid|5]; [an atonement lid|6] \
                 on [the Day of] [Atonement|7]. Atonement [is atoned for|8]; atonementx",
                &COVERING
            ),
            "[make a covering|3] {[for|4]} [the covering lid|5]; [a covering lid|6] \
             on [the Day of] [Covering|7]. Covering [is covered over|8]; atonementx"
        );
        assert_eq!(
            replace_words(
                "[to make atonement|5] {for} [the atonement lid|6]",
                &PROPITIATION
            ),
            "[to make propitiation|5] {for} [the covering lid|6]"
        );
    }

    #[test]
    fn reads_usfm_events() {
        let events = read_usfm(
            "\\c 3\n\\d \\w A|x\\w* \\v 1 \\qa Aleph\\qa*\\q1 \\w b|x\\w*\\f + \\ft note\\f*.",
        )
        .unwrap();
        assert_eq!(
            events,
            [
                Event::Chapter(3),
                Event::Text("\n".into()),
                Event::Title,
                Event::Text(" ".into()),
                Event::Word("A".into()),
                Event::Text(" ".into()),
                Event::Verse(1),
                Event::Text(" ".into()),
                Event::Text(" ".into()),
                Event::Text(" ".into()),
                Event::Word("b".into()),
                Event::Text(".".into()),
            ]
        );
    }

    /// A database storing its blobs compressed gets the translation
    /// compressed too, against a dictionary of its own beside the build's.
    #[test]
    fn compresses_when_the_database_does() {
        let verses: Vec<(i64, String)> = (0..2000)
            .map(|n| {
                (
                    n,
                    format!("[And God|{n}] [said|1], “[Let there be|2] [light|3].” {n}"),
                )
            })
            .collect();
        let db = Connection::open_in_memory().unwrap();
        db.execute_batch(SCHEMA).unwrap();
        db.execute_batch(
            "CREATE TABLE meta(key TEXT PRIMARY KEY, value TEXT);
             CREATE TABLE blob_dict(dict_id INTEGER PRIMARY KEY, data BLOB NOT NULL);
             INSERT INTO meta VALUES ('blob_codec', 'zstd');",
        )
        .unwrap();
        let hebrew: Vec<Vec<u8>> = (0..400)
            .map(|n| format!("בְּרֵאשִׁית בָּרָא אֱלֹהִים {n}").into_bytes())
            .collect();
        let other = zstd::dict::from_samples(&hebrew, 4096).unwrap();
        db.execute("INSERT INTO blob_dict VALUES (1, ?1)", [&other])
            .unwrap();

        let bytes = write_verses(&db, &[("translation_verse", &verses)]).unwrap();
        let plain: usize = verses.iter().map(|(_, t)| t.len()).sum();
        assert!(bytes * 2 < plain, "{bytes} of {plain}");

        let dictionary: Vec<u8> = db
            .query_row("SELECT data FROM blob_dict WHERE dict_id = 2", [], |row| {
                row.get(0)
            })
            .unwrap();
        assert_ne!(dictionary_id(&dictionary), dictionary_id(&other));
        let mut decompressor = zstd::bulk::Decompressor::with_dictionary(&dictionary).unwrap();
        let stored: Vec<u8> = db
            .query_row(
                "SELECT text FROM translation_verse WHERE ref = 7",
                [],
                |row| row.get(0),
            )
            .unwrap();
        let text = decompressor.decompress(&stored, 1024).unwrap();
        assert_eq!(String::from_utf8(text).unwrap(), verses[7].1);
    }

    /// The whole source against the built corpus.
    #[test]
    fn complete_source_imports() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
        let src_texts = root.join("src_texts");
        let database = root.join("data/haqor.db");
        if !source_dir(&src_texts).exists() || !database.exists() {
            eprintln!("skipping: prepared unfoldingWord texts or data/haqor.db unavailable");
            return;
        }
        // Into a copy: the test must not rewrite the shared database.
        let db = Connection::open_in_memory().unwrap();
        db.execute("ATTACH DATABASE ?1 AS src", [database.to_string_lossy()])
            .unwrap();
        let has_greek: bool = db
            .query_row(
                "SELECT EXISTS(SELECT 1 FROM src.sqlite_master WHERE name = 'greek_word')",
                [],
                |row| row.get(0),
            )
            .unwrap();
        if !has_greek {
            eprintln!("skipping: data/haqor.db has no TR");
            return;
        }
        db.execute_batch(
            "CREATE TABLE word(ref INTEGER, position INTEGER, surface_id INTEGER,
                               PRIMARY KEY(ref, position)) WITHOUT ROWID;
             INSERT INTO word SELECT ref, position, surface_id FROM src.word
               WHERE ref < (40 << 16);
             CREATE TABLE surface(surface_id INTEGER PRIMARY KEY, text TEXT);
             INSERT INTO surface SELECT surface_id, text FROM src.surface;
             CREATE TABLE verse(ref INTEGER PRIMARY KEY, words BLOB NOT NULL);
             INSERT INTO verse SELECT ref, words FROM src.verse;
             CREATE TABLE nt_word(ref INTEGER, ord INTEGER, word_id INTEGER,
                                  PRIMARY KEY(ref, ord)) WITHOUT ROWID;
             INSERT INTO nt_word SELECT ref, ord, word_id FROM src.nt_word;
             CREATE TABLE syriac_word(word_id INTEGER PRIMARY KEY, word TEXT, vocalised TEXT);
             INSERT INTO syriac_word SELECT word_id, word, vocalised FROM src.syriac_word;
             CREATE TABLE greek_word(ref INTEGER, position INTEGER, word TEXT,
                                     PRIMARY KEY(ref, position)) WITHOUT ROWID;
             INSERT INTO greek_word SELECT ref, position, word FROM src.greek_word;
             DETACH DATABASE src;",
        )
        .unwrap();
        let build = build_translation(&db, &src_texts, &root.join("data")).unwrap();
        eprintln!("{build:?}");
        // Nearly every Hebrew verse has its English, and nearly every English
        // word renders a word of the corpus.
        let hebrew = build.hebrew;
        assert!(hebrew.verses > 23_150, "{}", hebrew.verses);
        assert!(hebrew.linked * 1000 > hebrew.words * 999, "{hebrew:?}");
        assert!(hebrew.dropped < 5, "{}", hebrew.dropped);
        // Every verse of the TR has English, nearly every English word
        // renders a word of it, and most of its words have English.
        let greek = build.greek;
        let tr_verses: i64 = db
            .query_row("SELECT count(DISTINCT ref) FROM greek_word", [], |row| {
                row.get(0)
            })
            .unwrap();
        let english: i64 = db
            .query_row("SELECT count(*) FROM greek_translation_verse", [], |row| {
                row.get(0)
            })
            .unwrap();
        assert_eq!(english, tr_verses);
        assert!(greek.linked * 100 > greek.words * 97, "{greek:?}");
        assert!(greek.rendered * 100 > greek.corpus_words * 95, "{greek:?}");
        // And every verse of the Peshitta has Murdock's.
        assert_eq!(build.peshitta, 7958);
        assert_eq!(build.peshitta_missing, 0);

        let text: Vec<u8> = db
            .query_row(
                "SELECT text FROM translation_verse WHERE ref = ?1",
                [pack_ref(1, 1, 1)],
                |row| row.get(0),
            )
            .unwrap();
        let text = String::from_utf8(text).unwrap();
        assert!(
            text.starts_with("[In the beginning|0] [God|2] [created|1]"),
            "{text}"
        );
        // Every verse parses.
        let mut stmt = db
            .prepare(
                "SELECT ref, text FROM translation_verse \
                 UNION ALL SELECT ref, text FROM greek_translation_verse",
            )
            .unwrap();
        let rows = stmt
            .query_map([], |row| {
                Ok((row.get::<_, i64>(0)?, row.get::<_, Vec<u8>>(1)?))
            })
            .unwrap();
        for row in rows {
            let (reference, text) = row.unwrap();
            let text = String::from_utf8(text).unwrap();
            let (chapter, verse) = (((reference >> 8) & 0xff) as u8, (reference & 0xff) as u8);
            assert!(
                haqor_core::translation::parse(&text, chapter, verse).is_some(),
                "{reference}: {text}"
            );
        }
    }

    #[test]
    fn peshitta_override_covers_every_word_in_english_order() {
        let db = Connection::open_in_memory().unwrap();
        db.execute(
            "CREATE TABLE verse(ref INTEGER PRIMARY KEY, words BLOB NOT NULL)",
            [],
        )
        .unwrap();
        let reference = pack_ref(40, 1, 1);
        db.execute(
            "INSERT INTO verse(ref, words) VALUES (?1, ?2)",
            params![reference, "ܐ ܒ ܓ".as_bytes()],
        )
        .unwrap();
        db.execute_batch("CREATE TABLE nt_word(ref INTEGER, ord INTEGER, PRIMARY KEY(ref, ord))")
            .unwrap();
        for ord in 0..3 {
            db.execute(
                "INSERT INTO nt_word VALUES (?1, ?2)",
                params![reference, ord],
            )
            .unwrap();
        }
        let root = std::env::temp_dir().join(format!(
            "haqor-peshitta-override-{}-{}",
            std::process::id(),
            reference
        ));
        fs::create_dir_all(root.join("Haqor-Peshitta")).unwrap();
        fs::write(
            root.join(PESHITTA_TRANSLATION),
            "# reviewed\n40\t1:1\t[and by|1] [another|0] [way|1] [there|2].\n",
        )
        .unwrap();
        let mut peshitta = HashSet::new();
        peshitta.insert(reference);
        let overrides = read_peshitta_overrides(&root, &db, &peshitta).unwrap();
        assert_eq!(
            overrides[&reference],
            "[and by|1] [another|0] [way|1] [there|2]."
        );
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn peshitta_override_rejects_unlinked_words() {
        let db = Connection::open_in_memory().unwrap();
        db.execute(
            "CREATE TABLE verse(ref INTEGER PRIMARY KEY, words BLOB NOT NULL)",
            [],
        )
        .unwrap();
        let reference = pack_ref(40, 1, 1);
        db.execute(
            "INSERT INTO verse(ref, words) VALUES (?1, ?2)",
            params![reference, "ܐ".as_bytes()],
        )
        .unwrap();
        db.execute_batch("CREATE TABLE nt_word(ref INTEGER, ord INTEGER, PRIMARY KEY(ref, ord))")
            .unwrap();
        for ord in 0..1 {
            db.execute(
                "INSERT INTO nt_word VALUES (?1, ?2)",
                params![reference, ord],
            )
            .unwrap();
        }
        let root = std::env::temp_dir().join(format!(
            "haqor-peshitta-override-bad-{}-{}",
            std::process::id(),
            reference
        ));
        fs::create_dir_all(root.join("Haqor-Peshitta")).unwrap();
        fs::write(root.join(PESHITTA_TRANSLATION), "40\t1:1\tword [one|0]\n").unwrap();
        let mut peshitta = HashSet::new();
        peshitta.insert(reference);
        assert!(read_peshitta_overrides(&root, &db, &peshitta).is_err());
        fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn peshitta_override_rejects_invalid_links_and_markup() {
        let db = Connection::open_in_memory().unwrap();
        db.execute_batch("CREATE TABLE verse(ref INTEGER PRIMARY KEY, words BLOB NOT NULL)")
            .unwrap();
        let reference = pack_ref(40, 1, 1);
        db.execute(
            "INSERT INTO verse VALUES (?1, ?2)",
            params![reference, "ܐ ܒ".as_bytes()],
        )
        .unwrap();
        db.execute_batch("CREATE TABLE nt_word(ref INTEGER, ord INTEGER, PRIMARY KEY(ref, ord))")
            .unwrap();
        for ord in 0..2 {
            db.execute(
                "INSERT INTO nt_word VALUES (?1, ?2)",
                params![reference, ord],
            )
            .unwrap();
        }
        let root =
            std::env::temp_dir().join(format!("haqor-peshitta-invalid-{}", std::process::id()));
        fs::create_dir_all(root.join("Haqor-Peshitta")).unwrap();
        let peshitta = HashSet::from([reference]);
        for text in [
            "[one|0]",
            "[one|0] [two|0]", // Repetition cannot substitute for a missing word.
            "[one|0,0] [two|1]",
            "[one|0] [two|2]",
            "[one|0] [two|2:1]",
            "[|0] [two|1]",
            "[.|0] [two|1]",
            "{[one|0] [two|1]",
            "[one|0] [two|1]}",
            "word [one|0] [two|1]",
            "[one|0] [two|1",
            "[one|0] [two]",
        ] {
            fs::write(
                root.join(PESHITTA_TRANSLATION),
                format!("40\t1:1\t{text}\n"),
            )
            .unwrap();
            assert!(
                read_peshitta_overrides(&root, &db, &peshitta).is_err(),
                "accepted {text}"
            );
        }
        for rows in [
            "40\t1:1\t[one|0] [two|1]\n40\t1:1\t[one|0] [two|1]\n",
            "40\t1:2\t[one|0] [two|1]\n",
        ] {
            fs::write(root.join(PESHITTA_TRANSLATION), rows).unwrap();
            assert!(read_peshitta_overrides(&root, &db, &peshitta).is_err());
        }
        fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn peshitta_source_is_required_and_reloaded_from_source_directory() {
        let db = Connection::open_in_memory().unwrap();
        db.execute_batch("CREATE TABLE verse(ref INTEGER PRIMARY KEY, words BLOB NOT NULL)")
            .unwrap();
        let reference = pack_ref(40, 1, 1);
        db.execute(
            "INSERT INTO verse VALUES (?1, ?2)",
            params![reference, "ܐ".as_bytes()],
        )
        .unwrap();
        db.execute_batch("CREATE TABLE nt_word(ref INTEGER, ord INTEGER, PRIMARY KEY(ref, ord))")
            .unwrap();
        for ord in 0..1 {
            db.execute(
                "INSERT INTO nt_word VALUES (?1, ?2)",
                params![reference, ord],
            )
            .unwrap();
        }
        let root =
            std::env::temp_dir().join(format!("haqor-peshitta-source-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        fs::create_dir_all(root.join("Haqor-Peshitta")).unwrap();
        let peshitta = HashSet::from([reference]);
        assert!(read_peshitta_overrides(&root, &db, &peshitta).is_err());
        for rendering in ["first", "changed"] {
            let encoded = format!("[{rendering}|0]");
            fs::write(
                root.join(PESHITTA_TRANSLATION),
                format!("40\t1:1\t{encoded}\n"),
            )
            .unwrap();
            assert_eq!(
                read_peshitta_overrides(&root, &db, &peshitta).unwrap()[&reference],
                encoded
            );
        }
        fs::remove_dir_all(root).unwrap();
    }
    #[test]
    fn peshitta_links_use_source_ordinals_with_compressed_verse_blobs() {
        let db = Connection::open_in_memory().unwrap();
        db.execute_batch(
            "CREATE TABLE verse(ref INTEGER PRIMARY KEY, words BLOB NOT NULL);
                          CREATE TABLE nt_word(ref INTEGER, ord INTEGER, PRIMARY KEY(ref, ord));",
        )
        .unwrap();
        let reference = pack_ref(40, 1, 1);
        let compressed = zstd::bulk::compress("ܐ ܒ".as_bytes(), 3).unwrap();
        db.execute(
            "INSERT INTO verse VALUES (?1, ?2)",
            params![reference, compressed],
        )
        .unwrap();
        for ord in 0..2 {
            db.execute(
                "INSERT INTO nt_word VALUES (?1, ?2)",
                params![reference, ord],
            )
            .unwrap();
        }
        let root =
            std::env::temp_dir().join(format!("haqor-peshitta-compressed-{}", std::process::id()));
        fs::create_dir_all(root.join("Haqor-Peshitta")).unwrap();
        fs::write(
            root.join(PESHITTA_TRANSLATION),
            "40\t1:1\t[one|0] [two|1]\n",
        )
        .unwrap();
        let peshitta = HashSet::from([reference]);
        assert_eq!(
            read_peshitta_overrides(&root, &db, &peshitta).unwrap()[&reference],
            "[one|0] [two|1]"
        );
        fs::remove_dir_all(root).unwrap();
    }
}
