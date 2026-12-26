# Can the source wording predict rival readings?

**The strongest reproducible local result is Matthew 13:49.** A single
unpointed word predicts both variants, its two uses are demonstrable outside
Matthew, and the manuscript changes its rendering within the chapter.
The broader experiments do not identify a direction for the whole NT.

## Source-only readings

[Plan](direction-plan.md), [targets](direction-key.tsv), [prompt](direction-prompt.txt)
and [scores](direction-scores.tsv). The eight fresh tool-free CLI responses
are archived as direction-A1.txt through direction-D2.txt. Each pair saw
the same mixed order of short expressions, IDs and instructions. The
organiser knew the texts. References and target answers were withheld.
The CLI reported claude-opus-5-6 throughout. Repeated sessions from one
model have correlated memory, vocabulary and defaults.

Each rank digit is the position of a manual lexical match among three
guesses, zero for absent. Inflection and attached particles can differ.
Two predictions must supply two distinct diagnostics. No credit for merely
similar meaning. Recompute with `python3 scripts/nt-prediction-score.py`.

| Input and target | Reader | First target | Alternative | Both | Both outside self-reported recognition |
|---|---|---:|---:|---:|---:|
| A Syriac to Greek | 1 | 10/12 | 6/12 | 5/12 | 5/12 |
| A Syriac to Greek | 2 | 10/12 | 6/12 | 5/12 | 5/12 |
| B Greek to Syriac | 1 | 10/12 | 4/12 | 2/12 | 2/6 |
| B Greek to Syriac | 2 | 10/12 | 5/12 | 3/12 | 2/5 |
| C same places to Greek | 1 | 10/16 | 2/16 | 2/16 | 2/16 |
| C same places to Greek | 2 | 8/16 | 1/16 | 1/16 | 1/16 |
| D same places to Syriac | 1 and 2 each | 14/16 | 0/16 | 0/16 | 0/16 |

Each reader recovered **8/8** single targets in their direction, Daniel's
Aramaic to Theodotion or Greek to the later Syriac. These controls show
lexical competence. They do not calibrate the ability to predict two
transmissions. Both sessions agree on five A successes and two B successes.
Removing every item either recognised leaves 5/12 against 2/5. That small
gap is too fragile to interpret. For Luke
14:18 the guesses מן חדא and אכחדא do not reproduce the distinct adverb
מחדא under the strict construction rule. A looser score gives B another
hit. B04 gave the joined spelling without accents to permit both divisions.
The readers gave “others” but never the complete “but to those” phrase.

### What the successful predictions mean in context

- **Matthew 8:12** נפקונ yielded going out and being thrown out. Both
  readers supplied both exact Greek forms. The former is easier in context.
  The causative requires an understood object and a change of agency.
  Compare the set phrase in 22:13 and 25:30 and the [older Syriac](retention.md).
- **Matthew 13:49** דעלמא prompted κόσμος and αἰών. In 13:38 the field
  represents the world, עלמא. The harvest in 13:39 and the conclusion in
  13:40 use forms of שולמה דעלמא. At 13:49 the Peshitta again has בשולמה
  דעלמא and Burkitt בסופה דעלמא. [Bezae's Greek](https://apostoliccodex.com/scripture/codex-bezae-greek/matt)
  has κόσμος in 38, αἰών in 39 and 40, then κόσμος at 49 against
  αἰών in the printed comparison. Its [Latin](https://apostoliccodex.com/scripture/codex-bezae-latin/matt)
  has *saeculi* at 49. An alternate translation is economical, but the
  nearby world metaphor and Latin vocabulary offer rival pathways. One
  bilingual witness cannot establish independent translations.
- **Mark 6:22** ברתה permits both possessive readings in isolation.
  Restoring דהרודיא favours “her daughter”, weakening the isolated result.
- **Luke 2:3** מדינתה produced city and region. The range across dialects
  does not establish equal senses in one scribe's language. The shortened
  matched prompt failed to reproduce this success.
- **Luke 22:26** זעורא gave younger and small. Counted at lemma level,
  though μικρός does not reproduce the comparative form. Rank and age
  both suit the contrast. A literal comparative rule would lose this hit.
- **Luke 2:25** παράκλησιν yielded both consolation and petition. The
  older petition reading recurs as a translation habit. This is evidence
  for Greek contact before the Peshitta in that line.
- **John 3:7** ἄνωθεν predicted “anew” and “from above”. The ambiguity
  fits the conversation. A Greek intermediary suffices to generate both.
- **Luke 20:46** only reader 2 supplied robes and porticoes. Both
  recognised the item. Greek στολαῖς versus στοαῖς makes an alternative
  Greek form or reading slip economical.

Two celebrated misses are instructive. At Mark 1:41 both readers predicted
compassion and neither anger. The proposed anger form is reconstructed.
At Acts 19:10 both predicted Bezae's ἕως, neither ὥστε. The phrase in
isolation naturally invites a temporal reading. These were positive probes
by design, so failure is informative about the method's limitations.

### Same places both ways

The [matched follow-up](direction-paired.md) used [16 pairs](direction-paired.tsv).
Only Matthew 27:4 survived both readers. Matthew 17:20 yielded unbelief
and little faith for one reader. Both successes remain when the two
weak alignments are excluded (2 and 1 of 14 versus zero) and when requiring
Peshitta input (2 and 1 of 12 versus zero on the corresponding rows).
Collapsing duplicate לחמא leaves 2 and 1 of 15, with zero reverse hits
even if both inflections of bread count as one input. In Mark 2:21
יתיר ביש translates “worse” as a unit. Treating its degree modifier as
a separate prediction of יתירא would erase the intersection advantage.
At Matthew 9:15 a noun for mourning alone did not count for the complete
Syriac construction. None of these scoring choices creates a robust lead.

In Matthew 27:4 both readers independently offered δίκαιος and ἀθῷος
for זכיא. The printed comparison lists WH only for the former, an edition.
[Hill, section 4.8](https://jbtc.org/v24/TC-2019-Hill.pdf#page=15) documents
the marginal reading and other witnesses. Burkitt has דמא דזדיקא, the
blood of a righteous one. Matthew 23:35 already has “righteous blood”
and 27:19 calls Jesus righteous. Separate Greek traditions can explain
the two Syriac forms. This success predicts vocabulary without resolving
priority.

## Corpus check without choosing difficult passages

[All counts](direction-counts.tsv) and [positive rows on either arm](direction-hits.tsv)
come from `python3 scripts/nt-direction.py`. For each book, remove it
from training before mapping either Greek surface to its most frequent
lemma and computing verse-presence Dice associations with Syriac lexemes.
Use the [verse repairs](verse-alignment.tsv). Each hit needs one lexeme
in the actual verse associated with both Greek lemmas elsewhere.
The counts field records each co-occurrence over Greek verse frequency
then the Syriac verse frequency. A real association need not be a translation.

Of 12,066 single-token rows, 6,223 lack a form elsewhere. 2,285 of
2,467 same-lemma rows hit, as expected. Of 3,376 different-lemma rows,
1,652 hit. For comparison take the next distinct alternative in table order
within book, four-letter length band and base-two frequency band, wrapping
and skipping collisions. This allows reuse. Omit unpairable rows from both
rates. The exploratory stricter check uses Dice .25 and a single cyclic
shift with collisions dropped. Removing 05 alone filters evaluated rows,
retaining the original comparator pools.

| Set | Real | Rotated | Difference |
|---|---:|---:|---:|
| 22 books | 1,243/2,560 | 971/2,560 | +10.6 points |
| Later five | 100/213 | 79/213 | +9.9 |
| 22 excluding Bezae-only | 934/1,988 | 741/1,988 | +9.7 |
| 22 strict | 319/1,858 | 184/1,858 | +7.3 |
| Later five strict | 28/170 | 11/170 | +10.0 |

The enrichment also occurs where Syriac is later. Random replacements
break sense and syntax, whereas scribal variants often preserve both.
These rows are clustered by passage and expression. No independent
probability estimate or directional weight follows.

### Inspecting high-scoring links

Rank distinct lemma pairs by their best weaker Dice link. The top cases
include Jerusalem spellings (1 Corinthians 16:3), forms of saying (Mark
2:8), and the spurious attachment of pronoun and article to ל (Revelation
18:6). At Luke 2:37 היכלא can cover ἱερόν and ναός. Both Syriac texts
use it, but the temple and its sanctuary are naturally related. Gold
(Revelation 17:4), star (12:4), testimony (John 1:7) and teaching
(Matthew 16:12) are routine lexical alternatives.

**Mark 6:56** is stronger. Peshitta and Burkitt share בשוקא. The Greek
alternatives mean marketplaces and streets. Outside Mark, 8/8 verses
with ἀγορά and 9/10 with the lemma mapped to πλατείαις contain שוקא.
[Bezae's Latin](https://apostoliccodex.com/scripture/codex-bezae-latin/mark)
also says *in plateis*, and Acts 5:15 places sick people in streets.
This is excellent lexical fit but poor discrimination. For Matthew 13:49
the independent training counts are 90/93 and 141/143 with עלמא. For
Hebrews 1:9 עולא fits both forms while [Psalm wording](quotation-study.md)
explains the Greek directly.
