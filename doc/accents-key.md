# Does Haïk-Vantoura's key stand out from every other key?

Protocol fixed 2026-12-27, before any key was scored. Results go in
[accents-key/results.md](accents-key/results.md). Any later change to this
page must be dated and say what had been seen.

**Already seen:** her key; Mitchell's staves of Ps 114:2-4 under her key and
of the traditional melody; Mitchell's claim that they resemble each other; and
the results of the [pace test](accents-pace/results.md).

## The claim

Suzanne Haïk-Vantoura read each sign below the text as a step of a scale,
held until the next sign. Signs above the text are ornaments and are left
out here.

| Step (tonic = 0) | -2 | -1 | 0 | 1 | 2 | 3 | 4 | 5 |
|---|---|---|---|---|---|---|---|---|
| Prose books | darga | tevir | silluq | merkha | tipeha | atnah | munah | mahpakh, yetiv |
| Psalms, Proverbs, Job | | galgal | silluq | merkha | tipeha, dehi | atnah | munah | mahpakh |

Steps are used, not semitones, because she let the mode vary from text to
text while the order of the steps stayed fixed.

Sources: D. C. Mitchell, "Resinging the Temple Psalmody", *JSOT* 36.3
(2012), 355-378, with the darga, tevir and yetiv values from Bob MacDonald's
blog (meafar.blogspot.com). Her own book is online only as a scan and has not
been checked.

Reading rules, from the same sources:

- A verse opens on the tonic until a sign appears.
- Every silluq-shaped mark counts as silluq, including those usually read as
  meteg. Mitchell's stave of Ps 114:4 does this. The tests are repeated with
  only the verse-final mark counted.
- Merkha kefula, yerah ben yomo (prose) and illuy have no value in these
  sources; the previous note is held.

## Every possible key

Keep her steps and shuffle which sign gets which. That gives 40,320 prose keys
and 5,040 poetic keys, few enough to score all of them. A key's **place** is
the share of all keys that score as well as hers or better, ties included. The
lower, the better.

## Tests

**K1. Smoothness** (does not count as evidence for her). Mean size of the
step between one sign and the next different sign in a verse. Song everywhere
favours small steps. But she kept the key that sounded coherent to her, so a
good place here shows that she tuned it well, not that it is old.

The other tests use evidence that, as far as the sources say, she did not
tune to.

**K2. Twin passages in the prose books.** Where scripture gives the same text
twice, the accents often differ. If the signs are notes, a differing sign
should tend to be a *near* note. Words are matched by consonants, in order.
The score is the mean distance between the notes held at the end of each
matched word.

2 Kgs 18:13-20:19 with Isa 36-39; 2 Kgs 24:18-25:30 with Jer 52; 2 Sam 7 with
1 Chr 17; 1 Kgs 8:12-50 with 2 Chr 6; 1 Kgs 10 with 2 Chr 9; 1 Kgs 22:1-35
with 2 Chr 18; 2 Kgs 22:1-23:3 with 2 Chr 34; 2 Sam 24 with 1 Chr 21; Isa
2:2-4 with Mic 4:1-3; Ezra 2 with Neh 7.

**K3. The same song under both systems.** 2 Sam 22 with Ps 18; 1 Chr 16:8-22
with Ps 105:1-15; 1 Chr 16:23-33 with Ps 96. Scored as K2. Each shuffled prose
key is carried over to the poetic signs of the same name, with galgal taking
tevir's step. Otherwise her key would win merely by treating the same sign alike.

**K4. Psalm 114 and its traditional melody.** Mitchell's strongest evidence
is that her Ps 114 resembles the *tonus peregrinus*, which church and
synagogue sing to that psalm. The three forms Mitchell prints, in steps:

| Form | First half | Second half |
|---|---|---|
| Gregorian | 4 5 4 4 4 4 3 5 4 3 2 | 3 3 3 3 3 3 3 0 2 2 1 0 |
| Lithuanian | 2 3 4 4 4 5 4 3 2 | 3 3 3 3 0 2 1 0 |
| Moroccan | 4 4 4 3 4 2 3 4 5 4 3 | 3 3 3 3 2 1 0 3 2 1 0 |

Each syllable is compared with the note at the same point of its half-verse.
The score is the mean distance over eight verses and three forms. Every key may be
moved up or down as a whole to fit best. Also reported: how closely every
*other* psalm fits the same melody under her key. If most fit as well, the
likeness comes from the shape of a psalm verse, not from a memory of this one.

## Deciding

K2, K3 and K4 each pass if her key's place is **1% or lower**.

| Passes | Reading |
|---|---|
| All three | Strong support for the order of her steps |
| Two | Some support; look for further tests |
| One | Weak; could be a side effect of phrasing |
| None | Nothing here favours her key over others |

- K4 also needs Ps 114 to be among the best-fitting tenth of psalms.
  Otherwise a pass is recorded as "generic".
- For K2 and K3 the place is repeated with each passage pair left out, to
  show whether one pair decides it.
- If counting only the verse-final silluq changes a pass or fail, that is
  stated beside it.

## What it cannot show

- A pass would favour the *order* of her steps. It would not date the signs to
  the Temple, nor confirm her modes, ornaments or manner of singing.
- A fail would not show that the signs were never musical, only that her
  values are no better supported than others by these tests.
- The accents follow the grouping of words. Signs that do similar work may be
  swapped in twin passages for that reason alone, which could help or hurt
  her key in K2 and K3.

## Running it

    perl scripts/accent-key.pl --check   # the reading of Ps 114, no scores
    perl scripts/accent-key.pl           # results
    perl scripts/accent-key.pl --final   # verse-final silluq only
