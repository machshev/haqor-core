# Control: "the Syriac took the wrong sense", tested on the Old Testament

Run 2026-12-23. The [first control](ot-control.md) tested Greek *look-alikes*. This
one tests the other main argument: that the Syriac New Testament sometimes has a
**different sense** of a Greek word from the one the passage needs, or takes the word
**by its parts**. How often does that seem to happen in Syriac made from Hebrew?

## Result

**Readers flagged proportionally more verses in the NT than in the Torah.**

| Set | Role | Verses | Word matches read | Verses possible or good (both readers) | Verses good (both) |
|---|---|---|---|---|---|
| Torah | made from Hebrew | 5,721 | 255 | 1 | 0 |
| Joshua-Kings, prophets (part) | made from Hebrew | sample | 245 | 2 | 0 |
| Wisdom, 2-4 Maccabees and others | taken as made from Greek | sample | 150 | 4 | 1 |
| 2 Peter, 2-3 John, Jude, Revelation | later Syriac, from Greek | 512 | 59 | 4 | 2 |
| **New Testament, original Peshitta** | the question | 7,420 | 762 | **17** | **6** |
| - Gospels | | 3,774 | 216 | 2 | 2 |
| - Acts | | 1,006 | 162 | 6 | 1 |
| - 1 Corinthians | taken as Greek | 436 | 35 | 1 | 1 |
| - Other letters | | 2,204 | 349 | 8 | 2 |

## Recount after the witness audit

The two readers flagged **17 distinct verses** in the 22-book NT.
Acts 17:22 generated two positive rows, one for fear and one for demons,
from a single compound. The original per-hit comparison divided a verse
count by a word-match count. Here are the two units kept separate, from
[the unblinded table](ot-control-senses.tsv). For each verse count it
once if both readers scored the same row at least 1, or both 2 for good.

| Unit | Original Peshitta NT | Comparison | Two-sided Fisher p |
|---|---:|---:|---:|
| All verses, possible or good | 17 / 7,420 | Torah 1 / 5,721 | 0.00059 |
| All verses, good | 6 / 7,420 | Torah 0 / 5,721 | 0.039 |
| Screened word matches, possible or good | 18 / 762 | Hebrew-source sets 3 / 500 | 0.022 |
| Screened word matches, good | 7 / 762 | Hebrew-source sets 0 / 500 | 0.047 |
| Distinct screened verses, possible or good | 17 / 655 | Hebrew-source sets 3 / 474 | 0.020 |
| Distinct screened verses, good | 6 / 655 | Hebrew-source sets 0 / 474 | 0.043 |

The tests describe the original screen. Repeated words, related verses,
differences in genre and the NT dictionary limit the independence and
comparability assumed by these tests. The screened Hebrew-source comparison
includes selected rows from Joshua–Kings and the prophets as well as Torah.

| Original positive verses | Also in the [60-case audit](witness-audit.md) | Outside that audit |
|---|---|---|
| Gospels | None | Matt 19:10, Luke 1:1 |
| Acts | 17:22 (31), 23:23 (36) | 1:4, 11:12, 15:20, 17:18 |
| Letters | 1 Cor 11:20 (40), Eph 1:10 (42) | 2 Cor 2:14, 7:2, 10:10, Gal 4:18, Eph 6:13, Heb 6:11, 7:28 |

Of these four overlaps, Acts 23:23 has a Greek variant that supplies
“throwers” directly. Setting it aside leaves **16 candidates** for a
possible new misinterpretation, including all six originally rated good.
This is a sensitivity check. The remaining 16 include 13 outside that first audit. The [second pass](second-pass.md#completing-the-control-audit) now covers all thirteen.
Even the three other overlaps allow alternative explanations, including
ordinary Syriac idiom in Eph 1:10. Cases 43, 44, 48 and 60 contributed
nothing to the 17. The withdrawal below concerns a separate test.

## The good cases

| Verse | Greek in its context | Syriac | My view |
|---|---|---|---|
| 1 Cor 11:20 | the *Lord's* supper | the *day* of our Lord | strong |
| Acts 17:22 | very *religious* | excessive in the *fear of demons* | strong. The Greek word is made of "fear" and "demon"; it spoils Paul's polite opening |
| Eph 1:10 | to *sum up* all things | made new *from the head* | fair. "From the head" is also ordinary Syriac for "anew" |
| 2 Cor 10:10 | bodily *presence* | the *coming* of his body | fair. The Syriac word is glossed "presence" too |
| Matt 19:10 | if such is the *case* | if there is such *blame* | fair. The Old Syriac already has it |
| Luke 1:1 | things *fulfilled* among us | things we are *persuaded* of | weak as a slip: the Greek can mean that. The Sinaitic has "fulfilled", so it came in later |

The later Syriac gives Jude 12 ("reefs" as "stained") and Rev 12:3 ("red" as "of
fire"): what this looks like in books known to come from Greek.

## The three cases in books made from Hebrew

In each the Syriac simply follows the Hebrew, as in the first control:

| Verse | Greek | Syriac | Hebrew |
|---|---|---|---|
| Deut 11:6 | their *substance* | what *stood* on their feet | היקום אשר ברגליהם, "what stands at their feet" |
| Isa 57:21 | no *rejoicing* | no *peace* | אין שלום, "no peace" |
| Mic 1:7 | she *gathered* | they shall *return* | ישובו, "they shall return" |

So a Semitic source *can* produce this effect. It does so rarely.

## Eph 1:14: a claim withdrawn

The short list had *peripoiēsis* as a strong case because its five places have "five
unlike" Syriac renderings. Two things are wrong with that:

- **Two of the five share a root.** "Possession" (1 Thess 5:9) and "obtains"
  (Heb 10:39) are both from קנא. That was my mistake.
- **Spread is not a sign of Greek.** I counted Greek words found in exactly five verses,
  and asked how often the Syriac is different in every one:

| Set | Different every time |
|---|---|
| New Testament gospels | 7 of 118, 6% |
| New Testament Acts and letters | 16 of 152, 11% |
| Later Syriac books | 3 of 39, 8% |
| Prophets | 15 of 60, 25% |
| Joshua-Kings | 20 of 55, 36% |
| Torah | 15 of 27, 56% |
| Wisdom, 2-4 Maccabees and others | 29 of 85, 34% |

**The same table shows something about the whole New Testament.** Over words used in
three to eight verses, the commonest Syriac rendering covers 81% of the verses in the
gospels and 71% in Acts and the letters. In the books made from Hebrew it covers
52-60%. The Greek and Syriac New Testament stay much closer to each other. That may
mean one was made from the other, either way round, or carefully corrected to it. But
Wisdom and the others, taken as made from Greek, reach only 49%. So this measures how
*literal* a version is as much as where it came from.

## What this means for the three explanations

- **Syriac from Greek:** compatible with the concentration in Acts and the letters.
- **Syriac from Aramaic, independent of Greek:** the Torah gives fewer candidates,
  but it cannot establish the expected rate for independent Aramaic letters.
- **Syriac from Aramaic, then revised to Greek:** still open. A reviser can take a
  Greek word wrongly too, as Luke 1:1 may show. For the gospels it fits well.

None of this says what language a *book* was first written in.

## How it was done

1. The word table and texts were those of the first control.
2. A verse gives a hit when a Greek word has no known rendering there, and a Syriac
   word left over matches **another sense** in Abbott-Smith's dictionary, a word **cited** in
   that entry, or a **part** of the Greek word. Its plain meaning was left out.
3. References were removed, names masked and all sets shuffled: 1,471 items. One reader
   scored each. A second scored the 30 above zero mixed with 170 zeros.
4. The second reader agreed on 29 of the 30, and gave a 1 to four of the 170 zeros.
   So the first reading missed some: perhaps 2% of the zeros are weak cases.

## Limits

- **The readers were not truly blind.** They are the same AI model, and recognised
  every passage they scored above zero. The second also said that its starting notes named
  this study. Knowing the subject could favour New Testament cases. **This is the main
  weakness, and a reader who does not know the study should repeat it.**
- **The dictionary is a New Testament one.** It lists the senses New Testament passages
  need, so it finds more there: 762 hits against 255 in the Torah. The per-hit figures
  allow for this in part.
- It cannot see a wrong sense that is also the *usual* rendering, such as "faith" at
  Acts 17:31. It also missed Acts 19:38, Luke 12:58 and 19:44, Phil 2:16, James 3:6 and
  1 Peter 2:2.
- The numbers of good cases are small.

All 1,471 items, unblinded, are in `ot-control-senses.tsv` with a "your view" column.
To rebuild: `perl scripts/nt-ot-control.pl PESHITTA LXX WORKDIR senses` (about 45
seconds). Texts and their terms are listed in [the first control](ot-control.md).
