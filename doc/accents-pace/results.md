# Pace of the accents: results

Run 2026-12-26 under the [protocol](../accents-pace.md) fixed beforehand
(commit `ad7215760`). Full output: [Leningrad](leningrad.txt),
[second edition](mapm.txt).

**The accents do not divide the text more in grief, or less in haste, by an
amount we could expect to hear.** This says nothing against singers changing
speed with the words. It means the density of the accents does not record it.

| Test | Difference in flow | Interval | Verdict |
|---|---|---|---|
| P1 haste v matched verses | +2.5% | 0.4 to 4.6 | No audible effect |
| P2 grief v joy, prose system | -0.8% | -4.2 to 2.7 | No audible effect |
| P3 grief v joy, Psalms, Proverbs, Job | -0.4% | -12.4 to 13.5 | Unsettled |
| P4 laments v songs of joy | +6.5% | -0.5 to 14.7 | Unsettled |

Flow is syllables per break, so a higher figure means fewer breaks.

- **P1 is on the edge of its control.** Random sets of verbs reach +2.5 or
  +2.6%. With the planned 1,000 sets it just passed ("real but small"); with
  10,000, under three seeds and in the reported run, it did not. MAPM still
  reads "real but small" at 10,000. Either way it is under the 5% line.
- **P1 comes from longer words, not longer runs.** Haste verses have 4.0%
  more syllables per beat, but slightly fewer beats per break (-1.5%).
- **P4 leans against the prediction.** Laments had fewer breaks than songs,
  not more (p = 0.05, where 0.0125 was needed). Passages vary widely within
  each group: David's lament for Saul and Jonathan is among the most broken
  up (-9.9%), and his two verses for Abner the least (+18.1%).
- **P3 had only 29 grief verses**, too few to tell.
- **The accent system matters more than the feeling.** 2 Sam 22 and Ps 18
  have nearly the same words and 815 syllables each, yet the first has 234
  breaks and the second 198: 3.48 against 4.12 syllables per break.
- **Early pausal forms** are too rare for a reading either way.

## Changes after the first run

- The first run printed zeros for two secondary P4 measures, and glued words
  together in MAPM's song tables. That moved MAPM's P4 figure to +3.1%; with
  the fault fixed it is +6.5%, as in Leningrad. No Leningrad flow figure
  changed.
- Random word sets were raised from 1,000 to 10,000 because P1 lay on the
  edge of the control.
- Beats per break ("run") was added to explain P1. It decides nothing.

## Limits

- Break density is only a stand-in for pace. The accents have no known tempo
  marks, and this test cannot detect a change of speed they do not record.
- All breaks count alike. Strong and weak dividers were not weighed apart.
- Marker words are blunt: "do not weep" counts as grief.
- The two editions share one tradition, so their agreement checks the
  encoding only.

To repeat the reported runs, add `--sets=10000` to the commands in the
protocol.
