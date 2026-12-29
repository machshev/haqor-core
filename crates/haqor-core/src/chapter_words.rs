//! The words a run of chapters is built of, counted by root: what a word
//! cloud or a list of a chapter's commonest words shows.
//!
//! Every word of the text is counted once, under the root its reviewed
//! analysis gives it, so a root's count takes in its verbs, its nouns and
//! every inflection of them. Names are counted as names and small words
//! (prepositions, pronouns, particles and the like) as themselves, apart from
//! the root they are filed under: עַל "on" is not a burnt offering, עֹלָה, nor
//! Abraham a "father".

use std::collections::HashMap;
use std::ops::RangeInclusive;

use crate::bible::{Bible, chapters_range, decode_category, ref_chapter_verse};
use crate::transliterate::hebrew_display;

/// What kind of word a [`ChapterWord`] is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ChapterWordKind {
    /// A noun, verb or adjective, counted with the others of its root.
    Root,
    /// A person, place or other name.
    Name,
    /// A preposition, conjunction, pronoun, particle or adverb.
    Small,
}

impl ChapterWordKind {
    pub fn as_str(self) -> &'static str {
        match self {
            ChapterWordKind::Root => "root",
            ChapterWordKind::Name => "name",
            ChapterWordKind::Small => "small",
        }
    }
}

/// A dictionary word, with how many times the chapters use it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChapterLemma {
    pub lemma: String,
    pub gloss: String,
    pub count: u32,
}

/// A root, a name or a small word, with how many times the chapters use it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ChapterWord {
    pub kind: ChapterWordKind,
    /// As it is shown: the root's letters, or a name's or small word's
    /// dictionary form.
    pub label: String,
    /// The root key it is filed under; a Greek word's is its dictionary form.
    pub root: String,
    pub count: u32,
    /// Its dictionary words here, the commonest first. Never empty.
    pub lemmas: Vec<ChapterLemma>,
    /// The first of its words here, to open it by: where it stands, its place
    /// in the verse and how it is written.
    pub chapter: u8,
    pub verse: u8,
    pub position: u32,
    pub surface: String,
}

/// One word of the text, as [`tally`] counts it.
struct Token {
    kind: ChapterWordKind,
    /// The lexicon article and the word of it.
    entry: String,
    lexeme: i64,
    root: String,
    lemma: String,
    gloss: String,
    reference: i64,
    position: u32,
    surface: String,
}

/// Whether a part of speech, as `morph_cell` or [`decode_category`] names it,
/// is a small word's. An unknown one is not: better shown than hidden.
fn is_small(part_of_speech: &str) -> bool {
    matches!(
        part_of_speech,
        "Particle" | "Preposition" | "Pronoun" | "Conjunction" | "Adverb" | "Article"
    )
}

/// The kind of a Greek word by its grammar code (see
/// [`crate::greek::describe_grammar`]). TAGNT tags θεός and κύριος as titles
/// (`-T`), which are words like any other; people and places are names.
fn greek_kind(grammar: &str) -> ChapterWordKind {
    let mut parts = grammar.split('-');
    let head = parts.next().unwrap_or_default();
    if parts.any(|p| matches!(p, "P" | "L" | "LG" | "PG" | "PRI")) && matches!(head, "N" | "A") {
        ChapterWordKind::Name
    } else if matches!(head, "N" | "V" | "A" | "") {
        ChapterWordKind::Root
    } else {
        ChapterWordKind::Small
    }
}

/// Count `tokens`, given in reading order: the commonest first, and of equals
/// the first met.
fn tally(tokens: impl IntoIterator<Item = Token>) -> Vec<ChapterWord> {
    // A root is one word whatever its words; a name or small word is itself.
    let mut at: HashMap<(ChapterWordKind, String, i64), usize> = HashMap::new();
    let mut lemma_at: HashMap<(usize, i64), usize> = HashMap::new();
    let mut words: Vec<ChapterWord> = Vec::new();
    for t in tokens {
        let of_root = t.kind == ChapterWordKind::Root;
        let key = (t.kind, t.entry, if of_root { -1 } else { t.lexeme });
        let i = *at.entry(key).or_insert_with(|| {
            let (chapter, verse) = ref_chapter_verse(t.reference);
            words.push(ChapterWord {
                kind: t.kind,
                label: if of_root || t.lemma.is_empty() {
                    hebrew_display(&t.root)
                } else {
                    t.lemma.clone()
                },
                root: t.root,
                count: 0,
                lemmas: Vec::new(),
                chapter,
                verse,
                position: t.position,
                surface: t.surface,
            });
            words.len() - 1
        });
        let word = &mut words[i];
        word.count += 1;
        let j = *lemma_at.entry((i, t.lexeme)).or_insert_with(|| {
            word.lemmas.push(ChapterLemma {
                lemma: t.lemma,
                gloss: t.gloss,
                count: 0,
            });
            word.lemmas.len() - 1
        });
        word.lemmas[j].count += 1;
    }
    // Stable sorts: equals stay in reading order.
    for word in &mut words {
        word.lemmas.sort_by_key(|l| std::cmp::Reverse(l.count));
    }
    words.sort_by_key(|w| std::cmp::Reverse(w.count));
    words
}

impl Bible {
    /// The roots, names and small words of a run of chapters of one book, the
    /// commonest first. The New Testament is counted in the Peshitta, or with
    /// `greek` in the Greek, whose words are counted by dictionary form. Empty
    /// for a database built before the words were reviewed.
    pub fn chapter_words(
        &self,
        book: u8,
        chapters: RangeInclusive<u8>,
        greek: bool,
    ) -> rusqlite::Result<Vec<ChapterWord>> {
        let tokens = if book < 40 {
            self.ot_word_tokens(book, &chapters)?
        } else if greek {
            self.greek_word_tokens(book, &chapters)?
        } else {
            self.nt_word_tokens(book, &chapters)?
        };
        Ok(tally(tokens))
    }

    fn ot_word_tokens(
        &self,
        book: u8,
        chapters: &RangeInclusive<u8>,
    ) -> rusqlite::Result<Vec<Token>> {
        if !self.has_table("haqor_dictionary")?
            || !self.has_column("word_info", "review_word_id")?
        {
            return Ok(Vec::new());
        }
        let (first, last) = chapters_range(book, chapters);
        let mut stmt = self.conn().prepare_cached(
            "SELECT w.ref, w.position, s.text, i.root, coalesce(i.entry_id, i.root), \
                    coalesce(i.review_word_id, -1), coalesce(c.part_of_speech, ''), \
                    i.flags & 2, coalesce(d.lemma, ''), coalesce(d.gloss, '') \
             FROM data.word w \
             JOIN data.surface s ON s.surface_id = w.surface_id \
             JOIN data.word_info i ON i.info_id = w.info_id \
             LEFT JOIN data.morph_cell c ON c.cell_id = i.cell_id \
             LEFT JOIN data.haqor_dictionary d \
               ON d.id = i.entry_id AND d.lexeme = i.review_word_id \
             WHERE w.ref BETWEEN ?1 AND ?2 AND i.root <> '' \
             ORDER BY w.ref, w.position",
        )?;
        stmt.query_map([first, last], |row| {
            let kind = if row.get::<_, i64>(7)? != 0 {
                ChapterWordKind::Name
            } else if is_small(&row.get::<_, String>(6)?) {
                ChapterWordKind::Small
            } else {
                ChapterWordKind::Root
            };
            Ok(Token {
                kind,
                reference: row.get(0)?,
                position: row.get(1)?,
                surface: row.get(2)?,
                root: row.get(3)?,
                entry: row.get(4)?,
                lexeme: row.get(5)?,
                lemma: row.get(8)?,
                gloss: row.get(9)?,
            })
        })?
        .collect()
    }

    fn nt_word_tokens(
        &self,
        book: u8,
        chapters: &RangeInclusive<u8>,
    ) -> rusqlite::Result<Vec<Token>> {
        if !self.has_table("haqor_dictionary")? || !self.has_column("nt_word", "review_word_id")? {
            return Ok(Vec::new());
        }
        let (first, last) = chapters_range(book, chapters);
        let mut stmt = self.conn().prepare_cached(
            "SELECT o.ref, o.ord, w.vocalised, o.root, coalesce(o.entry_id, o.root), \
                    coalesce(o.review_word_id, -1), l.category, \
                    coalesce(d.lemma, ''), coalesce(d.gloss, '') \
             FROM data.nt_word o \
             JOIN data.syriac_word w ON w.word_id = o.word_id \
             LEFT JOIN data.syriac_lexeme l ON l.lexeme_id = w.lexeme_id \
             LEFT JOIN data.haqor_dictionary d \
               ON d.id = o.entry_id AND d.lexeme = o.review_word_id \
             WHERE o.ref BETWEEN ?1 AND ?2 AND o.root <> '' \
             ORDER BY o.ref, o.ord",
        )?;
        stmt.query_map([first, last], |row| {
            let category = row
                .get::<_, Option<i64>>(6)?
                .and_then(decode_category)
                .unwrap_or_default();
            let kind = if category == "Proper noun" {
                ChapterWordKind::Name
            } else if is_small(category) {
                ChapterWordKind::Small
            } else {
                ChapterWordKind::Root
            };
            Ok(Token {
                kind,
                reference: row.get(0)?,
                position: row.get(1)?,
                surface: hebrew_display(&row.get::<_, String>(2)?),
                root: row.get(3)?,
                entry: row.get(4)?,
                lexeme: row.get(5)?,
                lemma: hebrew_display(&row.get::<_, String>(7)?),
                gloss: row.get(8)?,
            })
        })?
        .collect()
    }

    fn greek_word_tokens(
        &self,
        book: u8,
        chapters: &RangeInclusive<u8>,
    ) -> rusqlite::Result<Vec<Token>> {
        if !self.has_greek()? {
            return Ok(Vec::new());
        }
        let (first, last) = chapters_range(book, chapters);
        let mut stmt = self.conn().prepare_cached(
            "SELECT w.ref, w.position, w.word, l.lemma, l.gloss, coalesce(g.code, '') \
             FROM data.greek_word w \
             JOIN data.greek_lemma l ON l.lemma_id = w.lemma_id \
             LEFT JOIN data.greek_grammar g ON g.grammar_id = w.grammar_id \
             WHERE w.ref BETWEEN ?1 AND ?2 AND l.lemma <> '' \
             ORDER BY w.ref, w.position",
        )?;
        stmt.query_map([first, last], |row| {
            let lemma: String = row.get(3)?;
            Ok(Token {
                kind: greek_kind(&row.get::<_, String>(5)?),
                reference: row.get(0)?,
                position: row.get(1)?,
                surface: row.get(2)?,
                root: lemma.clone(),
                entry: lemma.clone(),
                lexeme: 0,
                lemma,
                gloss: row.get(4)?,
            })
        })?
        .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn bible() -> Option<Bible> {
        let data = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../data");
        if !data.join("haqor.db").exists() {
            eprintln!("skipping: haqor.db not found");
            return None;
        }
        Some(Bible::open(&data).unwrap())
    }

    fn token(kind: ChapterWordKind, entry: &str, lexeme: i64, position: u32) -> Token {
        Token {
            kind,
            entry: entry.into(),
            lexeme,
            root: entry.into(),
            lemma: format!("{entry}{lexeme}"),
            gloss: String::new(),
            reference: 65793,
            position,
            surface: String::new(),
        }
    }

    #[test]
    fn a_root_gathers_its_words_and_a_small_word_stands_alone() {
        use ChapterWordKind::{Root, Small};
        let words = tally([
            token(Small, "עלה", 0, 0),
            token(Root, "עלה", 1, 1),
            token(Root, "עלה", 2, 2),
            token(Root, "הלכ", 0, 3),
            token(Root, "עלה", 2, 4),
        ]);
        let seen: Vec<_> = words
            .iter()
            .map(|w| (w.kind, w.label.as_str(), w.count, w.position))
            .collect();
        assert_eq!(
            seen,
            [
                (Root, "עלה", 3, 1),
                (Small, "עלה0", 1, 0),
                (Root, "הלך", 1, 3)
            ]
        );
        let lemmas: Vec<_> = words[0]
            .lemmas
            .iter()
            .map(|l| (l.lemma.as_str(), l.count))
            .collect();
        assert_eq!(lemmas, [("עלה2", 2), ("עלה1", 1)]);
    }

    #[test]
    fn greek_words_are_sorted_by_their_grammar() {
        for (code, kind) in [
            ("N-NSF", ChapterWordKind::Root),
            ("N-ASM-T", ChapterWordKind::Root),
            ("N-GSM-P", ChapterWordKind::Name),
            ("N-GSF-L", ChapterWordKind::Name),
            ("V-PAP-NSM", ChapterWordKind::Root),
            ("T-NSM", ChapterWordKind::Small),
            ("P-1DP", ChapterWordKind::Small),
            ("CONJ", ChapterWordKind::Small),
        ] {
            assert_eq!(greek_kind(code), kind, "{code}");
        }
    }

    #[test]
    fn genesis_22_counts_abraham_and_his_son() {
        let Some(bible) = bible() else { return };
        let words = bible.chapter_words(1, 22..=22, false).unwrap();
        assert!(words.is_sorted_by(|a, b| a.count >= b.count));
        assert!(words.iter().all(|w| {
            !w.lemmas.is_empty() && w.lemmas.iter().map(|l| l.count).sum::<u32>() == w.count
        }));
        let find = |kind, root: &str| {
            words
                .iter()
                .find(|w| w.kind == kind && w.root == root)
                .unwrap_or_else(|| panic!("no {root}"))
        };
        let son = find(ChapterWordKind::Root, "בנה");
        assert_eq!((son.count, son.lemmas[0].lemma.as_str()), (12, "בֵּן"));
        assert_eq!((son.chapter, son.verse), (22, 2));
        assert_eq!(find(ChapterWordKind::Name, "אבה").count, 20);
        // Going up and the burnt offering, without the preposition עַל.
        assert_eq!(find(ChapterWordKind::Root, "עלה").count, 8);
    }

    #[test]
    fn the_new_testament_is_counted_in_either_text() {
        let Some(bible) = bible() else { return };
        for greek in [false, true] {
            let words = bible.chapter_words(43, 1..=1, greek).unwrap();
            assert!(words.iter().any(|w| w.kind == ChapterWordKind::Name));
            let light = words
                .iter()
                .find(|w| w.lemmas.iter().any(|l| l.gloss.starts_with("light")))
                .unwrap();
            assert!(light.count >= 6);
        }
        // A wider run holds every word of a narrower one.
        let total = |chapters| -> u32 {
            let words = bible.chapter_words(43, chapters, false).unwrap();
            words.iter().map(|w| w.count).sum()
        };
        assert_eq!(total(1..=2), total(1..=1) + total(2..=2));
    }
}
