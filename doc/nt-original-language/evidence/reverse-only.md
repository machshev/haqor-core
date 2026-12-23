# What changes when reviewers look only for Greek mistakes?

**The count is sensitive to the question.** With a reverse-only prompt,
readers flagged the same NT22 verse in 11 of 655 screened verses and 7
of 220 opening verses. Two verses recur. None of those 16 distinct
candidates requires a Greek misunderstanding. Even in the five later
Syriac books the readers agreed twice in 52 screened verses. A flag is
a proposal to check, not a finding about direction.

This is the [original step 5](follow-up-plan.md) in 0ac2f4d6e.
Keep it separate from the concurrent [paired test](reverse-senses.md)
with its own prompt, additional screen and verse filter. In particular
the opening sample here includes all 320 verses. Reader agreement is on
**verses**, sometimes for different reasons. Do not pool the experiments
or use the opposite-direction discovery rates as a denominator.

| Sample | Distinct verses | Either | Both | Both compelling |
|---|---:|---:|---:|---:|
| Earlier screen, NT22 | 655 | 26 | 11 | 0 |
| Earlier screen, later five | 52 | 2 | 2 | 0 |
| Earlier screen, Hebrew source | 474 | 6 | 1 | 0 |
| Earlier screen, Greek-source OT comparison | 134 | 1 | 0 | 0 |
| Opening, NT22 | 220 | 14 | 7 | 0 |
| Opening, later five | 50 | 2 | 0 | 0 |
| Opening, Torah | 50 | 0 | 0 | 0 |

## How to audit the results

[Scores](reverse-only.tsv) include zeros. Old row is the one-based data
row in [the unblinded file](ot-control-senses.tsv), excluding its header.
The old input contained the Greek and Syriac windows and lexical labels
(columns 4–7) in original blind order. All 1,471 rows matched uniquely.
New pairs are the first ten verses of each Torah and NT book, in canonical
order then shuffled with Python Random(20261223). Use [Rahlfs and the OT
Peshitta](ot-control.md) plain 0.2, SBLGNT without apparatus and SEDRA
consonants in occurrence order. The input had no verse references or
previous verdicts. Familiarity and different scripts can reveal a passage
or set. Maximum per reader per verse, with 2 compelling, 1 possible, 0
otherwise. Two tool-free Claude CLI sessions per batch (190 old or 80 new,
last old batch 141), forward and reversed order, 24 sessions reporting
claude-opus-5-6. Same model, correlated judgments. One further session
challenged selected proposals. The operative instructions were

> Test ONLY whether Greek has misunderstood a Syriac word (Hebrew letters
> can represent Syriac), never the opposite. Require a specific double sense
> or plausible misreading of actual Semitic wording and contextual difficulty
> in Greek resolved by its other sense. Free translation, synonyms, omissions,
> stylistic awkwardness alone score 0. 1 possible, 2 compelling after
> alternatives, 0 otherwise. Consider the whole pair even if asterisks mark
> a word.

## Checking every shared proposal

[Source key](witness-audit.md#how-to-read-the-tables). I checked the
flagged NT verses in Greek transcriptions (03 where available, otherwise
01), edition notes, Latin and K where extant. K numbers identify the
start of the verse. The [second pass](second-pass.md) supplies Acts 1:4.
SEDRA's glosses test whether a proposed sense is actually indexed there.
Their silence alone cannot disprove a sense.

| Passage | K | What happens to the proposed repair |
|---|---|---|
| 1 Tim 6:19 | 479.5 | One reader gave 2. Greek 03 and Latin both store up a foundation. The Syriac lays one. ונסימונ is a verb, not the noun for treasure. The marked Greek seize belongs to the next clause. Smoothing a mixed metaphor works without a misreading. |
| Rom 3:9 | 365.2 | One 2. Greek 03 προεχόμεθα with an explicit negative differs from Syriac holding an advantage without that negative. The [Cambridge report](https://www.bibliaplus.org/en/commentaries/236/cambridge-greek-testament-for-schools-and-colleges-commentary/romans/0/introduction) gives προκατέχομεν περισσόν in D* and G. [Meyer](https://www.biblehub.com/commentaries/meyer/romans/3.htm) discusses loss of the negative. That combination explains more than passive-looking אחידיננ alone. The following דקדמנ belongs with the following charge. |
| 2 Thess 1:7 | 469.15 | One 2. חילא permits host or power, but turning host of his angels into angels of his power also reverses the relationship. Greek 03 and Latin agree on the order. |
| John 5:35 | 211.16 | A lamp makes being illuminated attractive. SEDRA indexes glory and pride for בהר here. Greek rejoicing in the light and Latin exulting make sense. No independently demonstrated need for a light sense in this stem. |
| Luke 16:16 | 173.9 | Pressing to enter and Greek forcing one's way in overlap. Latin also expresses force. The Syriac adds the explicit verb of entry. |
| Acts 1:12 | 258.16 | Seven stadia versus a Sabbath journey in 03 and Latin. שבעא and שבתא differ, and a word confusion would still leave the change of distance unit unexplained. |
| Acts 16:12 | 302.14 | Syriac head of Macedonia lacks the district noun. Compare 03 πρώτη μερίδος and the edition alternative πρώτης μερίδος, of a first district. Head versus beginning alone cannot restore the syntax. |
| 1 Cor 4:6 | 392.16 | Applying this to my person and Apollos interprets the Greek figurative transfer. A person or face sense does not generate the verb and argument unaided. |
| Gal 1:10 | 434.13 | Greek πείθω and Syriac מפיס both admit persuasion here. The following question about pleasing people supplies the rhetorical point. Latin also uses persuasion. |
| Eph 1:10 | 443.13 | From the head can mean anew. Greek has its own parallel for summing up in Rom 13:9. The same wordplay generated opposite proposals. Count neither as forced. |
| Phil 1:8 and Phlm 1:7 | 451.30 and 487.28 | Inward parts for affection is intelligible Greek. Compare Phlm 12 and 20. Friends fails to explain the repeated imagery as well. These two flags share a mechanism. |
| Col 2:15 | 460.16 | Readers picked different verbs, removing and exposing. Syriac also supplies his body. Compare the fuller Greek and Latin reports in [case 46](witness-audit.md). A lexical ambiguity alone leaves that object unexplained. |
| Heb 1:2 | 488.29 | Ages and world overlap in creation language. Compare Greek Heb 11:3 and Latin *saecula*. No required mistake. |
| Heb 10:34 | 502.10 | 03 has my bonds, SBL prisoners, as in K. A Greek alternative already exists. Receiving loss joyfully and enduring it joyfully both fit the stated hope. |
| Jas 1:5 | 338.11 | SEDRA gives simply and freely for פשיטאית. Giving without reproach already supplies the relevant generosity. Compare Greek simplicity in giving in Rom 12:8. |
| 2 Pet 1:20 and 2:14 | outside K | The proposed beginning changes the spelling of שריא. The second proposal needs to derive a feminine person from adultery. Greek interpretation and eyes full of an adulteress are both intelligible. These later translations show false positives. |
| Ezek 27:16 | OT | UXLC ארם, Syriac אדומ, Greek ἀνθρώπους. Aram, Edom and people suggest competing consonantal readings. Greek already mentions human merchandise in v. 13. A Hebrew reading אדם is a possibility, not an attested exemplar in this check. |

## Single-reader proposals and extra mechanisms

These also score zero for direction. The references below complete the
union, including secondary suggestions on verses already counted.

* **Hebrew controls.** Deut 33:13 is particularly informative. Hebrew
  מברכת admits a participle or a reading with prefixed *from*, explaining
  Greek ἀπ᾽ εὐλογίας. The parallel *from* phrases motivate that construal.
  Syriac מברכתא alone does not establish a prefixed preposition. In
  Isa 18:7 Hebrew נורא allows an imposing people. Greek greatness need
  not come from splitting דחילא. The extra time in Isa 9:6 recurs in
  the Greek formula in 18:7, without requiring confusion of עדמא and
  עדנא. In Isa 41:29 מעשיהם already supplies works. A move to makers
  also changes the pronoun. In 57:21 Hebrew שלום can explain a greeting
  association as easily as Syriac שלמא. Greek repeats χαίρειν in 48:22.
  In the Greek-source control 4 Macc 5:4 the first individual singled
  out of a group is coherent without a misread before him.
* **Narrative.** Mark 15:44 (116.3) has Greek alternatives “already” and
  “long ago”. Luke 1:2 (117.22) allows servants of the word, and 17:21
  (175.23) permits debate over within and among without a graphic error.
  In Acts 1:4 (257.26) bread to salt requires rearranging letters as
  well as changing the construction. Acts 28:30 (337.31) can use rent
  for the place rented.
* **Letters.** 1 Cor 4:13 (393.1) pairs two images of refuse, weakening
  an atonement reading. In 8:8 (399.3) presenting and bringing near
  overlap. Public display in 2 Cor 2:14 (418.16) fits a triumph. In
  6:13 (423.7) an imperative unpacks a reciprocal appeal. Gal 3:1
  (436.29) already has before the eyes in Greek. Gal 4:18 (439.21)
  has a Greek ending discussed in the [control audit](second-pass.md). In 5:26
  (441.26) provoking suits envy without deriving a voice from slighting.
  In 2 Tim 2:26 (482.2) reference to the snare can clarify Greek
  pronouns. The temporal formula recurs in 2 Tim 1:9 and Titus 1:2
  (479.28 and 484.16). Old age suits the appeal in Phlm 9 (487.31).
* **Hebrews and catholic letters.** Heb 9:1 (498.9) contrasts earthly
  and heavenly sanctuaries. In 9:19 (499.21) compare Exod 24:5 before
  requiring the heifer of Num 19. In 11:33 (508 second sheet, line 28)
  kingdoms are conquered in a list of victories. Living hope and
  glorious joy in 1 Pet 1:3,8 (345.21,31) fit the discourse. Love in
  2 John 6 resumes v. 5. In v. 9 the Greek παραβαίνων alternative
  already explains transgression alongside προάγων.

## Direct comparison with Daniel

After the screens I [fixed a separate control](direct-control-plan.md)
in 42c9e2694. This asks what the method can detect with an actual
Semitic text instead of a related language's translation. Two fresh
Opus 5.6 CLI readers received 97 pairs in opposite orders, same rubric
with Hebrew or Aramaic replacing Syriac. A third assessed difficult
readings against both Greek versions. Inputs were local UXLC Daniel
1, 2 and 7 in that order, consonants with qere where given, paired
by verse with Rahlfs DanTh, shuffled with the same seed. Chapter and
verse boundaries matched at the endpoints. The mixed verse 2:4 is
excluded. Old Greek (Dan) was withheld for the follow-up comparison.
These are printed editions, not a reconstruction of the translator's
exemplar. See [Rahlfs data](https://github.com/CenterBLC/LXX) and the
[Westminster text](https://tanach.us/).

| Source | Verses | Either | Both | Both compelling |
|---|---:|---:|---:|---:|
| Hebrew | 24 | 4 | 2 | 0 |
| Aramaic | 73 | 10 | 7 | 6 |

**Daniel 2:35 is the best positive control.** In ונשא המון רוחא the
wind carries [them](https://freely-given.org/OBD/ref/HebWrd/DANc2v35w15.htm)
away. The immediately preceding verse ends with the same object pronoun
and DanTh represents it there with αὐτούς. In v. 35 Old Greek has the
wind scattering them. [DanTh](https://www.thekoinebible.com/text/rahlfs/daniel-theodotion/02.html)
has both αὐτά and τὸ πλῆθος τοῦ πνεύματος, an unexpected abundance
of wind. Hebrew המון can denote a multitude, as in Dan 11:11. A reader
taking the Aramaic pronoun as a Hebrew noun could supply the object
from context. Alternatively a second rendering could have entered beside
the first. Both readers gave 2 and the independent challenge noticed
the preserved pronoun. **Medium for detecting a Semitic mechanism**.
The history of the double rendering remains open.

The other shared flags show why high reader scores need checking.

* **2:5,8** count once. Taking אזדא as departed competes with a firm
  decree. [NET's note](https://classic.net.bible.org/passage.php?passage=Dan+2%3A5)
  discusses the problem. Old Greek also has departure in v. 8. A word
  going out from the king need not entail a forgotten dream.
* **2:15,41**. A harsh order can be called shameless. Old Greek uses
  bitterness. Root of iron is unusual beside the firmness of iron,
  but the image of a base or root is possible. Old Greek has no clear
  equivalent of the root clause here.
* **7:10,25**. A river drawing along without an object is unusual,
  but the single Greek verb can compress the two Aramaic verbs. Old
  Greek has going out. Ageing the saints and wearing them down are close
  metaphors, with Old Greek expressing the latter.
* **1:12,16**. Seeds versus pulses need not be a dietary contradiction.
  Both occurrences belong to the same request. At 1:16 one reader
  also queried the steward's title, as at 1:11. Both versions give
  names, but different ones. The initial article invites scrutiny.

The other single-reader flags were 2:1 (disturbed sleep expressed
differently in Old Greek), 2:6 (a restrictive connective before the
renewed demand), 2:11 (heavy for difficult in both Greek forms) and
2:32 (extra hands in DanTh beside breast and arms). The last could
reflect a double reading of חדוהי and ידוהי. Old Greek has breast
and arms alone. Expansion of a body list is also easy.

This control detects a plausible error where the actual Aramaic is
available. That is a different task from recovering a hypothetical
source through later Syriac. Genre, quotation, shared Greek ancestry
and the frequency of literal equivalents all vary. No NT book receives
a score from the Daniel rates.
