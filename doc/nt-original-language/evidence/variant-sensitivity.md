# Does the argument depend on Bezae?

The [original plan](variant-sensitivity-plan.md) could only be partly
executed. The published table contains the real readings. The individual
decoy and Daniel keys and scores needed for a stratified rerun are absent.
The published aggregate rates are **160/7,130 real**, **51/1,431 made up**
and **14/291 Daniel** for the specified subset. No new significance claim.
See the [corrected review](variant-review.md) for the non-comparable controls.

The broader [table](variant-sensitivity.tsv) covers all 27,817 real units,
including omissions and additions. A2 means the first reader supplied
an Aramaic explanation for a sense difference. Of 369 A2 rows, 247 also
have a plain Greek explanation. The other 122 are a screening yield.
Count unordered Greek string pairs once if ever flagged and there are
330 A2 pairs among 16,487, with all A2 rows spread over 319 verses.
This collapse loses context and gives repeated pairs more chances to qualify.

Within Gospels and Acts, Bezae alone gives 83/6,027 A2 (1.38%) against
106/7,790 (1.36%) for other single labels. Requiring G below 2 changes
this to 44/6,027 (0.73%) versus 34/7,790 (0.44%). Some labels represent
editions. The differences in clause length, book coverage and rewording
are uncontrolled. Removing every row naming 05 leaves 263 A2 and 72
with G below 2 across the NT, **neither of the two final strong cases**.
This removes whole rows even where other witnesses share a reading.
Run `python3 scripts/nt-variant-sensitivity.py` for each label with at
least 100 rows.

Mark 1:41 and Acts 19:10 are separate linguistic mechanisms but share
one Greek witness in this sample. The Peshitta actually reads compassion
in Mark. Anger requires a supplied alternative אתרעמ to אתרחמ. Greek
softening or influence from 1:43 remains possible. Acts has the stronger
claim to the exact connective עדמא ד, but Bezae also changes the subject
case and verb. Ordinary temporal recasting after two years is plausible.
Both failed both blind strict passes. Preserve them as leads for early
contact without counting two independent Greek traditions.
