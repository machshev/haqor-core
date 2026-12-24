# The Old Syriac gospels, read in both directions

Run 2026-12-23. The [whole-NT reading](whole-nt.md) used the Peshitta, which may have been revised
towards the Greek. That could hide places where the Greek misread Aramaic. So the
gospels were read again with the Old Syriac in its place. The [rules](follow-up-plan.md)
were committed (442dd46d7) before reading.

## Result

**The Old Syriac does not show a hidden layer of misreadings.** It gives about as many
as the Peshitta, far fewer than Theodotion's Daniel. But it does add **one good case and one
arguable one, both in Luke**, where the Peshitta has the Greek wording and the older text has an
Aramaic idiom.

| Verses both readers flagged | Read | Greek misreads Syriac (R) | Syriac misreads Greek (F) |
|---|---:|---:|---:|
| Theodotion, made from Aramaic (hidden) | 198 | **14** (7.1%) | 0 |
| Old Syriac: Curetonian, else Sinaitic | 3,483 | **18** (0.5%) | **56** (1.6%) |
| Peshitta, the same verses | 3,483 | 15 (0.4%) | 32 (0.9%) |
| Sinaitic, where it differs from the text above | 1,326 | 6 (0.5%) | 22 (1.7%) |
| Peshitta, the same verses | 1,326 | 5 (0.4%) | 10 (0.8%) |

- **R, Old Syriac against Theodotion:** p = 0.0000000002.
- **R, Old Syriac against the Peshitta:** 10 verses flagged only in the Old Syriac, 7 only in the
  Peshitta, p = 0.63. No excess.
- **F, the same comparison:** 37 against 13, p = 0.0009. After [checking](old-syriac-greek-slips.md) it is 11 against 3, p = 0.06. Many of these are one habit, "village" for Greek
  *agros*, "field". Without them it is 30 against 11, p = 0.004.

## What it weighs

- **Against a Greek gospel made from an Aramaic text close to the Syriac:** low weight, **withdrawn to zero 2026-12-24** ([why](less-familiar.md)).
  It now covers the older Syriac too, for each of the four gospels.
- **For a Semitic stage at two more passages in Luke:** medium at 6:22, less at 14:18.
- **Luke reaches the count of three** set in the rules: 6:22, 12:46 and 23:54, with 14:18 as a possible
  fourth. See [below](#luke-and-the-count-of-three).
- **On the Syriac's own route:** Greek already lay behind the Old Syriac, and in Luke the case is strong.
  The [56 verses have been checked](old-syriac-greek-slips.md): 15 survive, 6 of them strong. A text free of Greek is not to be found here.

## The eighteen R verses, checked

"New" means that the flagged word differs from the Peshitta's.

| Passage | Greek, and the Syriac | New? | Finding |
|---|---|---|---|
| **Luke 6:22** | "*cast out* your name as evil"; "*put out* on you a name that is evil", to slander | **yes** | **Survives** |
| **Luke 14:18** | they began "*from one*" to make excuses; מחדא, "at once" | **yes** | **Arguable** |
| Luke 23:54, Matt 28:1 | the sabbath "was *dawning*"; נגה | no | Survives, [as before](whole-nt.md#the-two-that-survive) |
| Luke 12:46, Matt 24:51 | "*cut him in two*"; פלג, "divide, allot" | no | Survives, weaker. See the Sinaitic below |
| John 8:56 | "*rejoiced* that he might see"; "*longed* to see" | no | Undecided, [discussed under John](../43-john.md). It needs an Aramaic verb meaning both |
| Luke 11:48 | "you *build*"; "you are *sons* of those murderers" | yes | Zero: the Greek suits the passage. Matt 23:31 has "sons" |
| Luke 12:49 | "*what* do I wish"; "*how* I wish" | yes | Zero: Septuagint, 2 Sam 6:20, Song 7:7 (7:6). A Semitic turn of phrase, but ready in Greek |
| John 20:10 | went off "*to themselves*"; אזלו להון, "went off" | yes | Zero: Septuagint, Num 24:25, of going home |
| Matt 10:31 | worth more than "*many* sparrows"; "*much* more than sparrows" | yes | Zero: the Greek makes sense |
| Matt 11:5 | the poor "*hear good news*"; "are *fed*" | yes | Zero: Isa 61:1. The clause is not in the Sinaitic |
| Luke 24:32 | hearts "*burning*"; "*heavy*" | no | Zero: "burning" fits. One letter apart in Syriac |
| Luke 22:56 | sitting by the "*light*"; "fire" | no | Zero: Greek uses it of fire, 1 Macc 12:29 |
| Matt 5:13, Luke 14:34 | salt becomes "*foolish*" | no | Zero: [ordinary Greek](whole-nt.md#salt-a-well-known-case-loses-its-force) |
| Luke 7:45, Matt 16:22 | "since *I* came in"; "*merciful* to you" | no | Zero, as before |

### Luke 6:22, the new case

- **Greek:** "when they *cast out* your name as evil". Six early Greek copies were checked. The five
  that have the verse all have this verb.
- **Old Syriac:** מפקין עליכון שמא דביש, "put out about you a name that is evil". That is the Hebrew
  idiom for slander (Deut 22:14, 19). The Peshitta has instead the Greek's wording, "put out your name as evil".
- **For a misreading:** one verb means "bring out" and "drive out". The Greek took the second. The
  Septuagint has the idiom, but with other verbs, so Luke is not copying it. Matt 5:11 has the plain sense,
  "say every evil thing against you".
- **Against:** "reject your name as evil" is possible Greek. A Syriac translator could have
  recognised the idiom through the Greek.
- **This is a saying of Jesus.** It was already on our list of candidates, so the test confirms it rather than finds it.

### Luke 14:18

"They all began *from one*" is obscure Greek. A Greek reader can supply a noun, "with one mind" or
"voice". Aramaic מן חדא is simply "at once". The Greek sense is not wrong here, only odd, so this is a
Semitic *phrase* and not clearly a mistake. One reader of the Sinaitic flagged it the other way as well.

### The Sinaitic at Luke 12:46

Where the Greek has "cut him in two *and* set his portion", the Sinaitic has ונפלגיהי **מנתה** ונסימיהי:
"divide *his portion* and set it", or "divide him as his portion and set him". The words as written are awkward.
This is the sense the Aramaic explanation needs: the verb goes with the *portion*.

Burkitt (1904, vol. 2, on this verse) thought the Greek "probably a mere misrendering of some Aramaic
equivalent" of "cut off". He took the Sinaitic, though, as a later attempt to mend the difficulty.
He also took the shared odd word as strong evidence that Matthew and Luke used a common *Greek* source.
So a mistake, if it is one, came before both gospels.

## Luke and the count of three

The rules said a book needs three independent surviving cases before the test says anything for a
Semitic text of it. Luke now has them. Weigh these points before leaning on that:

- **Three of the four are sayings of Jesus**, two of them shared with Matthew. That fits an Aramaic
  source for the sayings as well as an Aramaic Luke. Only 23:54 is narrative.
- **Greek lay behind the Old Syriac of Luke** ([checked since](old-syriac-greek-slips.md)). So the idiom at 6:22 could
  be the translator's own.
- **The rate is still low:** 10 in 1,085 verses (0.9%), against 7.1% for Theodotion.
- **I decided what survives**, knowing the count needed.
- An author who thought in Aramaic could have written 23:54 himself. A pagan horoscope also has [the same usage in Greek](three-passages.md#1-luke-2354-the-sabbath-dawning-at-evening), found after this test.

**Decided 2026-12-24:** the [summary](../README.md#luke) records this as Aramaic behind some sayings, not behind the whole book.
Luke 23:54 was then set aside, so **the count is now two**, with 14:18 as a possible third.

## Limits

- **The text was copied by machine** from the page images. It agrees with the corrected Matthew 27 in 98.8% of
  words. Most of the rest of the gospels has not been read by eye. The words behind the new cases were
  checked on the page, today or in the [earlier check](old-syriac-check.md).
- **The Sinaitic was rebuilt from Burkitt's footnotes** where he prints the Curetonian. 38 verses with unclear notes
  were left out.
- **The readers can recognise the texts**, as before.
- **The Peshitta was read in an earlier run.** Single verses vary from run to run: Theodotion gave 9, 14 and 10. Compare
  the totals, not one verse.
- **The Old Syriac may itself come from Greek.** Then it cannot show what an Aramaic source had, only
  how a Syriac translator understood the Greek.

## How it was done

`burkitt.tsv` was made as described in [its notes](../../../src_texts/OldSyriac/README.md). `scripts/nt-old-syriac.pl` puts it
in place of the Peshitta in the whole-NT packet. The prompt, model, batch size and length filter are the same:
two readers, 33 verses at a time. The main packet took 224 sessions and the Sinaitic 94. All flagged
verses are in [`old-syriac-test.tsv`](old-syriac-test.tsv), with a "your view" column. CAL has these texts too,
but asks not to be copied by machine, so it was not used.
