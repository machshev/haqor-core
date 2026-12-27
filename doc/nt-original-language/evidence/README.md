# Evidence to review

[Aphrahat across all 23 Demonstrations](aphrahat.md) compares quotation wording at Greek variants.

[Six manuscript and quotation checks](six.md) follow up the strongest literary readings.

The raw material behind [the summary](../README.md), set out so it can be
weighed afresh. Verdicts and strength ratings are left out.
The [continuous review](continuous.md) covers all 27 books and links to the per-verse reader notes.

## Witness review

Read the [predictions](witness-predictions.md), the [60-case audit](witness-audit.md)
and the [Syriac quotations and Matthew comparison](syriac-quotations.md)
alongside the original observations. The [book reassessment](../README.md#reassessment-after-the-witness-checks)
explains which inferences changed.

The [second pass](second-pass.md) covers the three publication checks,
Ephrem's commentaries and the remaining thirteen controls. Compare the
[continuous Matthew passages](matthew-continuity.md) and the
[reverse-only and Daniel tests](reverse-only.md) with the separate
[paired screen](reverse-senses.md).

## What is here

- **One file per book** (`40-matthew.md` to `66-revelation.md`): 857 items in
  passage order, not sorted by side. Each has the full Greek, the Syriac in
  Hebrew letters, Haqor's English of the Syriac, the observation or claim, the
  reply to it, the source, and a space for your view.
- **`all-evidence.tsv`**: the same items as a spreadsheet, without the verse
  texts, with empty columns for scoring each against three explanations.
- **Complete lists that nobody selected:**
  - `all-names.tsv`: all 585 name entries in the Syriac New Testament, with the
    forms used and the closest Greek name. The Greek is matched by shared verses,
    so where several names stand in one verse it can be the wrong one.
  - `all-explained-words.md`: all 29 verses where the Greek uses a word for
    "translate" or "in Hebrew", with the Syriac.
- **[`variants.md`](variants.md)**: Greek manuscript variants tested against
  Syriac, and Syriac variants against Greek, with all 3,233 Greek ones in
  `greek-variants.tsv`.
- **[`variant-review.md`](variant-review.md)**: 27,817 Greek variants read beside the Peshitta and Old Syriac, with made-up variants and Daniel as controls. **Inconclusive.** It
  replaces the machine check above. All readings are in `variant-review-readings.tsv`, the 289 that fit in `variant-review-cases.tsv`. The Syriac verses that needed realigning are in `verse-alignment.tsv`. Codex's independent review is in
  [`variant-review-codex.md`](variant-review-codex.md).
- **[`published-claims.md`](published-claims.md)**: Lataster's "split words", each checked against the manuscripts and all three Syriac texts.
- **[`bezae.md`](bezae.md)**: Codex Bezae's own readings in the gospels and Acts,
  with 854 of them listed for review in `bezae-readings.tsv`.
- **[`short-list.md`](short-list.md): start here.** The 60 cases that may show
  direction, each asked the same two questions, with full verses in
  `short-list.tsv`.
- **[`old-syriac-check.md`](old-syriac-check.md)**: the gospel cases of the short
  list read in the Sinaitic and Curetonian, with every translation note in the
  gospels compared.
- **[`ot-control.md`](ot-control.md)**: the same search for Greek look-alike
  misreadings run on the Syriac Old Testament, with a blind reading of 535 hits
  in `ot-control-blind-test.tsv`.
- **[`ot-control-senses.md`](ot-control-senses.md)**: the same test for places where
  the Syriac takes the wrong sense of a Greek word; items in `ot-control-senses.tsv`.
- **[`reverse-senses.md`](reverse-senses.md)**: the sense test in reverse, asking whether the
  Greek misread the Syriac, with both directions read blind.
- **[`daniel-control.md`](daniel-control.md)**: the reverse test on Theodotion's Daniel, Greek
  known to come from Aramaic, beside 400 New Testament verses.
- **[`whole-nt.md`](whole-nt.md)**: every New Testament verse read blind in both
  directions, with Theodotion's Daniel hidden among them, and the 19 Greek cases checked.
- **[`old-syriac-test.md`](old-syriac-test.md)**: the same reading of the gospels with the Old Syriac in place
  of the Peshitta, and the 18 Greek cases checked.
- **[`old-syriac-greek-slips.md`](old-syriac-greek-slips.md)**: the 56 verses where the Old Syriac seems to misread
  Greek, checked. Four strong cases survive, three of them in Luke.
- **[`peshitta-greek-slips.md`](peshitta-greek-slips.md)**: the 120 verses where the Peshitta seems to misread
  Greek, checked beside 21 from the five later books. Nine strong cases survive, most clearly in Hebrews.
- **[`less-familiar.md`](less-familiar.md)**: the reverse test on Ezra, Nehemiah, Judges to Kings and Maccabees, whose routes are known. It
  withdraws the weight given to the whole-NT count. Items in `less-familiar.tsv`.
- **[`three-passages.md`](three-passages.md)**: Luke 23:54, Luke 6:22, and Matt 24:51 with Luke 12:46, each with the case for and against, and
  space for your view.

The book files and `all-*` files are built by `scripts/nt-evidence.pl`. **Running the
script again overwrites those files**, so keep your own notes in a copy.

## How to read an item

- The **verse texts** are straight from the databases. They are the raw evidence.
- The **observation and reply** are the agents' words, and they argue. Some still
  carry judgements ("the best case"). Test them against the verse texts.
- **Source marks:** [text] was looked up in the repo; [memory] was not checked by
  anyone; [web: ...] was often read through a summariser; (own) is the agent's
  own idea.
- The Old Syriac is quoted only inside the observations, mostly from Burkitt's
  English. The Greek is one printed text and shows no variants.

## Three explanations for the route of the Syriac

The first round asked whether the Syriac came "directly" from Aramaic or
"through Greek". That left out a third possibility:

1. **G**: the Syriac was translated from Greek.
2. **S**: the Syriac was made from Aramaic source material.
3. **R**: it was made from Aramaic source material and *later revised* towards
   the Greek.

| Kind of evidence | G | S | R |
|---|---|---|---|
| Syriac shows a demonstrated misreading requiring Greek | expected | not expected | possible where a reviser worked |
| Syriac agrees with one group of Greek copies | expected | **also possible**: both may go back to the same source | expected |
| Syriac explains a word its readers knew | expected | odd | expected |
| Greek misreads an Aramaic word, and the Syriac has the right one | check what could prompt a repair | expected | expected |
| One Syriac word covers two Greek readings | possible through ordinary synonymy | possible | possible |
| The older Syriac differs more from the Greek than the later | possible | possible | expected |
| Syriac reads more smoothly | no weight | no weight | no weight |

So a Greek misreading in the Peshitta counts against S **at that spot**. It
does not by itself separate G from R. The useful question for that is whether
the *oldest* Syriac already misreads Greek, and whether anything in it cannot be
explained from Greek at all.

## Where bias could have entered

1. **The question was framed in two options**, as above. Evidence of revision
   was counted as evidence of translation.
2. **The brief leaned.** It listed more ways to find Greek behind the Syriac than
   the reverse. It called some variants "later Greek" readings, which takes the
   usual dating of Greek copies for granted.
3. **The control assumes its answer.** 1 Corinthians was taken as Greek because
   of its audience. If that is wrong, the control tells us little.
4. **Chance was tested on one side only.** Apparent Aramaic cases were
   discounted because 1 Corinthians gave eight. Nobody asked how many apparent
   *Greek* misreadings turn up in a Syriac text that did not come from Greek.
   Since tested for look-alikes: [as many in the Torah](ot-control.md).
5. **Repair was used as an answer on one side.** Where the Syriac made better
   sense than the Greek, the reply was often "a translator smoothed it". That
   can always be said, so it should not cancel an item by itself.
6. **The reading behind it.** The agents are one AI model, trained on writing
   that mostly takes a Greek New Testament for granted. They can recall Greek
   variants and arguments more readily than Aramaic ones. The main
   Aramaic-priority books were mostly not available in full.

The complete lists are less exposed to 1, 2, 4 and 6, because nothing in them was
chosen. The choice of the 857 items was not neutral in that sense.

## How to use the revised criteria

The [rules](../../nt-original-language.md#rules) were revised after the
short list and its first Old Syriac check. Keep the 857 items as a discovery
record. The 60 cases were selected from them, so the directional totals
cannot measure the relative likelihood of the routes.

Continue the [method](../../nt-original-language.md#method) for further witnesses.
Record what would distinguish G, S and R before consulting unread evidence.
For any proposed change, give its trigger and mechanism in either direction.
Name the witnesses that agree before inferring which reading came first.
