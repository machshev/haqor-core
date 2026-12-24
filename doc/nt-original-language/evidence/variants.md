# Variants: does one word in the other language explain both readings?

**Replaced 2026-12-24** by a [reading of every variant](variant-review.md) beside the Peshitta and the Old Syriac.

Run 2026-12-23. The proposal is that where Greek copies differ, a single
Aramaic or Syriac word often lies behind both. The reverse was tested too: where
Syriac copies differ, does a single Greek word lie behind both?

## Forward: Greek variants, one Syriac word

**Witnesses.** The Textus Receptus was compared, word by word, with
transcriptions of the early manuscripts: Sinaiticus, Vaticanus, Alexandrinus,
Ephraemi, Bezae, Washington and the papyri, with the Byzantine and
Westcott-Hort editions. This gave **3,233 places** where a witness has a
different content word (`greek-variants.tsv`).

**Test.** The table of which Greek words each Peshitta word renders across the
New Testament was used to ask whether one Syriac word covers both readings. Any
language has words that cover two Greek synonyms, so the same was asked of
English, which cannot be the source, and of Hebrew through the Septuagint.

**Result.** 867 places can be compared fairly: the Greek words are not
look-alikes, and both are known to the Syriac, English and Hebrew tables.
("Say"/"said" pairs are left out.)

| | one word covers both |
|---|---|
| Syriac | 169 (19%) |
| English | 154 (18%) |
| Hebrew | 189 (22%) |

The same two Greek lemmas always give the same dictionary result, even
when reversed. Count each unordered pair once within each comparison.
“Only” compares Syriac with English. The two-sided exact binomial test
uses just the pairs or places where they disagree.

| Selection | Unit | Total | Syriac only | English only | p |
|---|---|---:|---:|---:|---:|
| All | Places | 867 | 45 | 30 | 0.11 |
| All | Distinct pairs | 492 | 25 | 16 | 0.21 |
| Bezae alone | Places | 201 | 19 | 9 | 0.09 |
| Bezae alone | Distinct pairs | 152 | 10 | 9 | 1.00 |

Neither comparison gives clear evidence of a Syriac advantage. In Bezae,
παιδίον / παῖς occurs six times and θεωρέω / ὁράω three times. Those two
pairs account for seven of the ten extra Syriac-only places. The place
counts describe frequency. Repetitions are dependent, and even distinct
pairs can share words, so the probabilities are approximate guides.

- **About four in five of these variants are not covered by one Syriac word**, so
  this is not a general explanation of the variants.
- Random pairs of words are covered about 1% of the time or less. So the matches
  are real, but as English gives nearly as many, most need nothing more than
  copyists swapping synonyms.
- **Words one confusable letter apart** (ד/ר, ח/ע and so on): one case found, one
  expected by chance.

Pairs worth reading for yourself, where the Greek words differ in sense and one
Syriac word covers both:

| Passage | Greek readings | Syriac |
|---|---|---|
| Matt 8:12 | "be cast out" / "go out" (Sinaiticus) | נפק |
| Mark 6:56 | "marketplaces" / "broad streets" (Bezae) | שוקא |
| Matt 13:49 | "age" / "world" (Bezae) | עלמא |
| Luke 2:3 | "city" / "home country" (Bezae) | מדינתא |
| Luke 11:14 | "went out" / "was cast out" (Alexandrinus, Ephraemi) | נפק |

**What it cannot show.**

- It tests the proposal as a *general* explanation. A few genuine cases could
  hide among many ordinary ones.
- It knows only meanings the Peshitta itself uses. An Aramaic word with a sense
  not found there is missed, and so are rare Greek words: 1,430 places could
  not be tested, among them Acts 3:14 in Bezae. Mark 1:41 was tested, but its
  proposed second word, אתרעם, is not in the table for "be angry".
- It covers one word swapped for one word, not longer rewordings, which are
  common in Bezae.
- It compares words by dictionary form, matched by machine. Some pairs are
  misaligned.

## Reverse: Syriac variants, one Greek word

**Matthew 27, Sinaitic against Peshitta.** 821 words: 601 the same, 108 different
in the same place. Only 72 could be tested by machine, and in 7 one Greek word
covers both. Many of the 108 are misaligned, so reading them is more use:

| Verse | Peshitta | Sinaitic | Greek |
|---|---|---|---|
| 27:7-10 | אגורסא | קוריתא | *agros*, field |
| 27:24 | מחסי | זכי | *athōos*, innocent |
| 27:27 | אספיר | כנשא | *speira*, cohort |
| 27:28 | כלמיס | נחתא | *chlamys*, cloak |
| 27:33 | דוכתא | אתרא | *topos*, place |
| 27:38 | לסטיא | עבדי בישתא | *lēstai*, robbers |
| 27:43 | נפרקיוהי | נפלטיוהי | *rhysasthō*, let him rescue |
| 27:60 | כאפא | שועא | *petra*, rock |

One Greek word does lie behind each pair. **But by the same rule this shows
little**: these are synonyms, and one Syriac writer revising another would
produce them too. What does stand out is that four times (27:7-10, 27, 28, 38)
the Sinaitic has a native word and the Peshitta the *Greek word itself*. That
fits a later revision towards Greek.

**Cases that do point one way.** These differ in *sense*, or follow Greek
look-alikes. They were picked by hand from the book files, not counted:

| Passage | Syriac witnesses | Greek |
|---|---|---|
| Heb 2:9 | "by his grace" (printed Peshitta) / "apart from God" (Khabouris) | *chariti* / *chōris*, look-alikes; the Syriac words are not alike |
| John 3:7 | "anew" (Peshitta) / "from above" (Curetonian) | *anōthen*, both senses |
| Luke 12:58 | "trade" / "his work" (Sinaitic) / "his profit" (Curetonian) | *ergasia* |
| Luke 20:46 | "robes" (Peshitta) / "porches" (Old Syriac) | *stolais* / *stoais*; the Syriac loanwords are also alike |

**One that points the other way:** Luke 11:48, where the Curetonian has "you are
sons" and the Sinaitic "you build". Both are בנין in Syriac, and Matthew 23:31
has "sons" in Greek.

**Not tested:** the whole of the Old Syriac gospels, which are not in a usable
electronic text here, and the Khabouris against the printed Peshitta. Hebrew
variants were not tested; no Hebrew New Testament text here is early enough to
bear on it.

## Sources

- Early manuscripts: Center for New Testament Restoration transcriptions, © Alan
  Bunning, CC BY-SA 4.0, github.com/Center-for-New-Testament-Restoration/transcriptions.
- Word forms: STEPBible TAGNT, CC BY 4.0. Hebrew-Greek pairs: MACULA-LXX.
- Scripts: `scripts/nt-variants.pl`, `scripts/nt-variants-syriac.pl`.
