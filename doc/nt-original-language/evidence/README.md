# Evidence to review

The raw material behind [the summary](../README.md), set out so it can be
weighed afresh. Verdicts and strength ratings are left out.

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

## Three explanations, not two

The first round asked whether the Syriac came "directly" from Aramaic or
"through Greek". That left out a third possibility:

1. **G**: the Syriac was translated from Greek.
2. **S**: the Syriac was made from Aramaic source material.
3. **R**: it was made from Aramaic source material and *later revised* towards
   the Greek.

| Kind of evidence | G | S | R |
|---|---|---|---|
| Syriac misreads a Greek word or look-alike | expected | not expected | possible where a reviser worked |
| Syriac agrees with one group of Greek copies | expected | **also possible**: both may go back to the same source | expected |
| Syriac explains a word its readers knew | expected | odd | expected |
| Greek misreads an Aramaic word, and the Syriac has the right one | only as a lucky repair | expected | expected |
| Greek copies or gospels differ, and the Syriac has the one word behind both | not expected | expected | possible |
| The older Syriac differs more from the Greek than the later | possible | possible | expected |
| Syriac reads more smoothly; Greek loanwords | no weight | no weight | no weight |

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

## Possible changes to the criteria

For discussion; none has been adopted.

- Score each item against G, S and R, instead of "for" and "against".
- Count only evidence that shows **direction**: a mistake that can be made one
  way and not the other. Agreement shows contact, not direction.
- Give a "through Greek" item full weight only if the *Old Syriac* has it too,
  where that survives.
- The missing control, the Peshitta **Old Testament**, has now been
  [run for look-alikes](ot-control.md). It suggests rating those cases medium at
  most, unless a Semitic source could not give the same Syriac.
- Say "agrees with the Byzantine text" or "agrees with the older copies", rather
  than "later" or "original".
