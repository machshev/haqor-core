# Do the Psalms carry a regular beat?

Protocol fixed 2026-12-27, before any rhythm in the text was measured. Only
the reading of stress, and a planted beat, had been checked. Results go in
[accents-rhythm/results.md](accents-rhythm/results.md). Any later change must
be dated and say what had been seen.

## The question

D. C. Mitchell (*JSOT* 36.3, 2012) argues that processions, dances and drums
need a pulse, so many psalms were probably sung to one. If words were chosen
to fit a beat, stressed syllables should fall more evenly in the Psalms than
chance or prose would give. No melody is assumed.

**What it cannot show.** Singers can stretch or hurry syllables to fit a beat,
and music can put a beat on words that have none. An even text would be evidence
for a pulse; an uneven one would not rule it out.

## Text and stress

The Leningrad text in `src_texts/morphhb/wlc`, qere read. A **beat** is a word
or words joined by maqqef, stressed once, in its last accented word. The
syllable carrying the accent is the stressed one. Some accents are written at
the edge of the word whatever the stress. For words with only those, the stress
is taken from the same pointed word elsewhere, and otherwise put on the last
syllable. Syllables are full vowels; יהוה counts as two, stressed on the last.
Everything is repeated counting vocal shewa and hatef vowels too (`--shewa`).

- **Psalms:** all 150, without verse 1 (and verse 2 of Pss 51, 52, 54 and 60),
  since those often hold headings.
- **Prose:** Genesis to 2 Kings, Ruth, Esther, Ezra, Nehemiah and Chronicles,
  without the songs and poems in Gen 49; Exod 15; Num 21, 23 and 24; Deut 32
  and 33; Judg 5; 1 Sam 2; 2 Sam 1, 22 and 23; 1 Chr 16. Aramaic is included.
- **Lines:** a verse is split at atnah. Verses without one are left out.

The Psalms and prose have different accent systems. **Poetry in the prose
system** (Lamentations, Song of Songs, Isa 40-55) is reported beside them, to
show whether a difference comes from poetry or from the system.

## Tests

**B1. Even spacing in the Psalms.** The interval is the number of syllables
from one stress to the next within a line. Its spread (standard deviation) in
each psalm is compared with 200 shuffles of that psalm's own beats. Line-final
beats are shuffled only among themselves. Vocabulary and word length are
therefore the same; only the order differs. Lines over six beats are left out
here, because prose has many more of them.

**B2. More so than prose.** The same reduction in spread, Psalms less prose.

**B3. Steady line lengths.** Do the lines of one psalm resemble each other in
number of beats? The spread within psalms is compared with the spread when all
lines are shared out at random among the psalms. The reduction must also be
greater than that between chapters of prose.

**B4. Psalms for movement and instruments.** Psalms that name a drum (8596),
dance (4234), cymbals (6767) or trumpets (2689), and the Songs of Ascents
(120-134), against the rest. Score: spread of intervals divided by their mean,
for each psalm. Labels are shuffled 100,000 times.

## Deciding

- Four tests share 5%: 98.75% intervals from 10,000 resamplings of whole
  chapters, and p below 0.0125 for B4 (two-sided).
- A reduction in spread under **5%** is treated as too small to hear.

| Verdict | Rule |
|---|---|
| Supported | Predicted direction, interval clear of zero (B3: for both parts), at least 5% |
| Real but small | As above, under 5% |
| Opposed | Clear of zero in the other direction |
| No audible effect | Interval wholly within ±5% |
| Unsettled | Anything else |

B1 and B2 together would be evidence for a pulse. B1 without B2 would show only
that Hebrew avoids crowded stresses, which its rules of stress retreat
(nesiga) already do. B3 alone would show a steady line, as in 3+3 verse, but not
an even beat.

**Planted beat.** To show the method can see a pulse, `--check` replaces every
line with the most even of three shuffles of its own beats and measures that.

## Running it

    perl scripts/accent-rhythm.pl --check
    perl scripts/accent-rhythm.pl
    perl scripts/accent-rhythm.pl --shewa
