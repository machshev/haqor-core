# Theodotion's Daniel: a control for the reverse test

Run 2026-12-23. The [reverse test](reverse-senses.md) found only one place where
the Greek New Testament might misread the Syriac, but could not say whether it would
notice more if they were there. Daniel 2:4b–7:28 is Aramaic, and Theodotion's Greek
was made from Aramaic. This runs the test on it. The [rules](follow-up-plan.md)
were committed (72f346d83) before reading.

## Result

**The test does work on Greek made from Aramaic, and the New Testament does not
look like it.** I had expected the opposite.

Whole verses, mixed and shuffled, flagged by *both* readers:

| Set | Verses | Greek misreads Aramaic or Syriac (R) | The reverse (F) |
|---|---:|---:|---:|
| 1. Theodotion against the Peshitta | 198 | **6** (3.0%) | 0 |
| 2. Theodotion against the Aramaic itself | 198 | 21 (10.6%) | 0 |
| 3. Old Greek, chapters 2, 3, 7, against the Peshitta | 103 | 7 (6.8%) | 0 |
| Theodotion's Hebrew chapters against the Peshitta | 156 | 3 (1.9%) | 0 |
| 4. New Testament, random verses, against the Peshitta | 400 | **1** (0.3%) | 7 (1.8%) |

- **Main measure:** set 1 against set 4, p = 0.006. That is outcome 2 of the plan.
- **What the Peshitta lets us see.** The six in set 1 are all among the 21 in set 2.
  So even with a different Aramaic text as the witness, over a quarter show.
- **What to expect.** Greek as literal as Theodotion's, made from a text as near to
  the Peshitta as Daniel's Aramaic is, should give about 12 cases in 400 verses.
  The New Testament gives 1.
- That one is Matt 6:19, *brōsis*, [already discussed](reverse-senses.md#the-one-new-testament-case-matthew-61920).
  The Septuagint had the word before it, so it is not counted as an error.
- **F again points the other way:** 7 in the New Testament, none in the 457 Daniel
  verses compared with the Peshitta (p = 0.005).

## What it weighs

> **Withdrawn 2026-12-24.** The weight below is now zero: see [less familiar books](less-familiar.md).

As fixed in advance: **low weight against** the Greek New Testament having been made
from an Aramaic text close to the Peshitta. This bears on question A. It says
little about:

- **an Aramaic source unlike the Peshitta**, which mostly could not be seen;
- **sources and sayings**, a small part of the sample. The 400 verses are 193 from the
  gospels, 50 from Acts and 157 from the letters, too few to judge any one book;
- **a translation by the author or a close companion**, who would know what was
  meant. Theodotion worked long after Daniel, on hard court vocabulary.

## The six cases, checked

I compared each with the Aramaic. Three are plain errors. Three are arguable.

| Verse | Greek | Aramaic word | Needed | Taken as | |
|---|---|---|---|---|---|
| Dan 5:19 | whom he wished he *struck* | מַחֵא | kept alive | מחא, strike | plain |
| Dan 5:12 | announcing *things held* | אחידן | riddles | אחד, hold | plain |
| Dan 4:26 | on the *temple* of his kingdom | היכל | palace | temple | plain |
| Dan 4:24 | *redeem* your sins | פרק | break off | redeem | arguable |
| Dan 2:35 | crushed *once for all* | כחדה | all together | at one time | arguable |
| Dan 4:16 | about one *hour* | שעה | a moment | an hour | arguable |

Verses are numbered as in the Aramaic.

**This matters for the strength of the result.** With only the three plain cases, and
Matt 6:19 still counted, p = 0.11. Without Matt 6:19 it is 0.04. The direction holds, but
the exact figure rests on a few verses.

Dan 5:19 shows what the test looks for. The king killed whom he wished and *kept
alive* whom he wished. The same letters can say "struck", and the Greek took that.
No undoubted case like it has turned up in the New Testament verses read.

## Limits

- **The readers could recognise Daniel.** This is the main weakness. They are one AI
  model, which knows that Daniel is Aramaic and that the New Testament is
  usually held to be Greek. That could raise R in Daniel and lower it in the New
  Testament. Names were masked and theories ruled out in the prompt, but a
  furnace and four beasts are not hard to place.
- **The kinds of text differ.** Rare words invite mistakes. The New
  Testament is mostly plainer.
- Theodotion is usually taken as a revision of an older Greek version, so some of
  its errors may be inherited. The Old Greek is freer and shows more.
- The Peshitta of Daniel was made from a text much like ours. How near an Aramaic
  source of the New Testament would stand to the Peshitta is unknown.

## How it was done

`perl scripts/nt-ot-control.pl PESHITTA LXX WORKDIR daniel` builds the packet
(about 45 seconds). 1,055 verse pairs went to two fresh `claude-opus-5-6` sessions
a batch, 33 pairs each, without tools or project notes. The New Testament verses
leave out the opening verses read before. The prompt is kind D in
`scripts/nt-blind-prompt.pl`. The Old Greek of chapters 4–6 was left out, as its text
differs too far. All 78 flagged items are in [`daniel-control.tsv`](daniel-control.tsv),
with a "your view" column.

## Next

Point 2 is done: see [the whole New Testament](whole-nt.md).

1. **Remove the clue.** Compare plain narrative with plain narrative: the Greek *Acts
   of Thomas* beside its Syriac, or the Aramaic chapters of Ezra and their Greek.
2. **Read all of the New Testament** this way, about 7,000 more verses, so that single books
   and the sayings can be judged apart from the narrative.
