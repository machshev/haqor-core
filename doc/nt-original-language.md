# Evaluating the original language of each New Testament book

Criteria for weighing the Peshitta against the Greek New Testament, book by
book. Written 2026-12-22. The results are in
[the book-by-book summary](nt-original-language/README.md); the expectations at
the end were written before them.

## The question

The working account is that different books had different originals, Hebrew,
Aramaic or Greek, according to their first audience, and that translations
followed early, probably within the authors' lifetimes, as the gospel spread
east and west. Josephus gives a parallel: he says he wrote the *War* in his
own language for readers in the east, then in Greek (*War* 1.3).

Two questions are scored separately, because a book could have an Aramaic
original and still have reached the Peshitta through Greek:

- **A.** What language was the book written in?
- **B.** How did the Syriac get its text: directly from Aramaic, or through
  Greek?

That the Peshitta is in Syriac rather than the Aramaic of Galilee or Judea is
not in itself a mark against it. Moving between dialects keeps most roots,
idioms and wordplay. A direct line could make it the better record of Jesus'
words; a text that came through Greek often lands on the original word again,
but by inference.

## A. The language of the book

| Criterion | What to look for | Weight |
|---|---|---|
| Translation errors | Odd Greek explained by a misread Hebrew or Aramaic word | High, but rare |
| Double translation | Greek readings that differ in sense, where one Aramaic word explains both | High |
| Argument | Reasoning that only works in one language | High |
| First audience | Who is addressed, and what they spoke | Medium |
| Explained words | Aramaic explained for readers who do not know it; the notes may be later | Medium |
| Early testimony | Papias, Clement, Origen: how early, how independent | Medium |
| Shared wording | Greek in common with another book; a translator reaches for familiar wording | Low |
| Semitic-sounding Greek | Word order and idiom; bilingual authors write this way too | Low |

## B. The route of the Syriac

| Criterion | What to look for | Weight |
|---|---|---|
| Obscure names | Semitic letters that Greek loses (ח, ע, ש/ס/צ) restored correctly, or guessed from the Greek | High |
| Shared errors | The Syriac repeats a mistake only possible in Greek | High |
| Double translation | The Syriac has the one word behind both Greek readings, or follows one side of the Greek | High |
| Older Syriac | Whether earlier forms stand further from the Greek; survives mostly for the gospels | High |
| Early Syriac quotations | The forms Aphrahat and Ephrem quote | Medium |
| Loanwords | A Greek word where a native one was normal | Low |

2 Peter, 2 and 3 John, Jude and Revelation were not in the original Peshitta,
so B cannot be scored for them. The same goes for passages it lacked, such as
Luke 22:17-18 and John 7:53-8:11. The SEDRA text Haqor uses includes these
books and both passages, supplied from other sources. It also has Acts 8:37
and 15:34, which the Khabouris codex lacks.

## No weight

- **Polished style, and wordplay that is only decoration.** A good translator
  can supply both, as the KJV shows.
- **Natural-sounding Aramaic.** A good translator into Syriac produces it.
- **Single Old Testament quotations, in either direction.** The text
  circulated in several forms, and writers join, shorten and adapt quotations
  as they expound them. This excludes Hebrews 10:5 ("a body") as evidence for
  Greek and Matthew 2:15 ("my son") as evidence for Hebrew.

## Rules

1. For each item ask whether it would be expected under the other view too. If
   so, it scores nothing.
2. Agreement is weak evidence, because familiarity can cause it. Errors and
   unexpected differences are stronger.
3. Fix the weights before looking at results.
4. Score sections separately where they may differ: sayings and narrative,
   Luke 1-2, Acts 1-12 and 13-28.
5. "Undecided" is an acceptable result.

### Double translation

Chance matches are easy to find, because Aramaic words have broad meanings. A
case counts only if:

1. No Greek cause explains it. "Burned" and "boast" in 1 Corinthians 13:3
   differ by one Greek letter (*kauthēsomai*, *kauchēsomai*).
2. The Aramaic word is attested in both senses, ideally near the period.
3. Both senses fit the context.
4. Influence back from Syriac or Latin is unlikely; Codex Bezae needs
   particular care.
5. The control book does not yield as many cases.

A saying that differs between two gospels shows at most an Aramaic *saying*.
Evidence for an Aramaic *book* needs cases in the narrative, or between
manuscripts of the same book.

## Method

Start with **1 Corinthians as the control**. It was almost certainly written
in Greek, so it shows what the Peshitta looks like when it is a translation
from Greek. Then score **Matthew**, the best candidate for a Semitic original.
If the two look alike under B, the Peshitta of Matthew probably came through
Greek too; if they clearly differ, that is evidence for a direct line.

Still needed:

- Greek manuscript variants (an apparatus), for double translation.
- More of the Old Syriac. Only Matthew 27 of the Sinaitic is transcribed, as
  an unchecked pilot (`src_texts/OldSyriac`).

## Observations so far

The [names test](nt-names-test.md) has been run on Matthew, Luke and Acts. It
points moderately to Greek behind the Syriac of Luke and Acts, and leaves
Matthew undecided.

Peshitta readings are from the SEDRA text. The Aramaic behind the Greek is a
proposal in each case. These were picked as examples, not found by a
systematic search, so they are not a score.

| Passage | Observation | Bears on |
|---|---|---|
| Matt 6:12 / Luke 11:4 | Greek "debts" / "sins"; Aramaic *ḥoba* means both. The Peshitta has *ḥobayn* / *ḥṭahayn*, following the Greek split | A: Aramaic saying. B: through Greek |
| Luke 13:2 / 13:4 | Greek "sinners" / "debtors", perhaps from the same root. The Peshitta has "sinners" in both | A: Aramaic saying |
| Matt 23:26 / Luke 11:41 | Greek "cleanse" / "give alms"; *dakko* and *zakko* look alike. The Peshitta has "cleanse" / *zedqta*, "alms". Disputed | A: Aramaic saying. B: through Greek |
| Mark 1:41 | "Had compassion"; Codex Bezae "was angry". *Etraḥam* and *etraʿem* differ by one letter. Disputed | A, with the caution on Bezae |
| Acts 1:19 | *Ḥaqel dma* "in the language of the country", then translated *qurit dem*. The ח is right, though any Aramaic speaker could restore it | B: weak either way |
| Mark 15:34 | *Il il lmana shbaqtani* is explained in Syriac; Matt 27:46 has no explanation | B: weak |
| Matt 27:16-17 | "Barabbas"; the Sinaitic has "Jesus bar Abba" | B: the Syriac text changed over time |
| Heb 9:15-18 | The argument needs a word for both "covenant" and "will". Greek *diathēkē* is one. Its Aramaic loan *diyatiqa*, which the Peshitta uses, is defined by Jastrow as both, but all his examples are wills. Hebrew *berit* is hard to read as "will" | A: against Hebrew; Greek easiest, Aramaic possible |

## Expectations before scoring

For A only:

- **Probably Greek:** Paul's letters; Luke as a finished book; Mark and John,
  which explain Aramaic words to their readers.
- **Leaning Greek:** Acts as a whole; 1 and 2 Peter; John's letters;
  Revelation, addressed to ecclesias in Asia though its Greek is strongly
  Semitic.
- **Open:** Matthew, Hebrews, James, Jude, and the sources behind Luke 1-2 and
  early Acts. Papias says Matthew wrote in the "Hebrew dialect". Clement, as
  Eusebius reports him, says Hebrews was written in Hebrew and translated by
  Luke; Origen says only God knows who wrote it.
