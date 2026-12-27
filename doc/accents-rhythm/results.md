# Do the Psalms carry a regular beat? Results

Run 2026-12-27 under the [protocol](../accents-rhythm.md) fixed beforehand
(commit `e4a8c3242`). Full output: [full vowels](full-vowels.txt),
[with vocal shewa](with-shewa.txt), [later checks](after-the-fact.txt).

**The beats in the Psalms are spaced a little more evenly than chance, and more
than in prose. But Job and Proverbs are at least as even, and most of the
difference from prose comes from how words are joined by maqqef. So it is not
evidence of a pulse particular to sung psalms.**

| Test | Full vowels | With vocal shewa | Verdict |
|---|---|---|---|
| B1 even spacing in the Psalms | +5.0% (3.4 to 6.6) | +5.5% (4.0 to 7.1) | Supported, at the 5% line |
| B2 Psalms less prose | +3.2 (1.5 to 4.8) | +3.7 (2.1 to 5.4) | Real but small |
| B3 steady line lengths, Psalms less prose | +2.0 (-0.2 to 4.4) | the same | No audible effect |
| B4 psalms of movement and instruments | p = 0.34 | p = 0.12 | Unsettled |

Figures are the reduction in spread against shuffled order. For scale, a
planted beat (the most even of three shuffles) gave about 15%.

## The shape of a psalm line

- Half of all psalm lines have three beats (51%). In prose the commonest
  length, four, covers only 14%.
- Stresses are most often two syllables apart: 51.6% of intervals, against
  46.7% when the same words are shuffled.
- Psalms do not each keep their own line length much more than chapters of
  prose do. Three beats is the common stock of all of them.

## After the fact: is it a pulse?

These checks were added once the results above were known, so they decide
nothing on their own.

| Same measure | Joined words as one beat | Every word its own beat |
|---|---|---|
| Proverbs 10-31 | +10.0% | +5.4% |
| Job 4-41 | +5.7% | +5.9% |
| Psalms | +5.0% | +3.7% |
| Prose | +1.9% | +3.1% |
| Psalms less prose | +3.2 (1.5 to 4.8) | +0.6 (-1.2 to 2.4) |

- **Not particular to song.** Proverbs, which are sayings, are more even than
  the Psalms, and Job is about level with them.
- **Largely in the joining.** When words joined by maqqef are counted
  separately, the Psalms and prose no longer clearly differ. The joining is
  part of the reading tradition that the pointing records. So the evenness may
  belong to how the poetry was recited, more than to how it was composed.
- **Not line length.** Keeping only lines of two to four beats leaves the
  difference in place (+4.0).
- **Poetry in the prose system** shows +1.4%, but too loosely to say whether
  it differs from the Psalms.

## Limits

- Singers can hold or hurry syllables, so a beat needs no even spacing in the
  words. This test cannot rule out that psalms were sung to one.
- Stress was read from the accent in 91% of psalm beats, from the same word
  elsewhere in 7%, and assumed to be last in 2%.
- For words joined by maqqef and counted separately, stress mostly comes from
  the same word elsewhere, which is less certain.
- B4 had only 18 psalms, and naming an instrument does not show how a psalm
  was performed.

To repeat the later checks, add `--after`, with `--max=4`, `--split` or
`--shewa`.
