# Continuous Greek and Syriac comparison across all 27 books

[Coverage and book hashes](continuous-coverage.tsv) ·
[Selected readings in all 19 additional Peshitta books](continuous-passages.md) ·
[Four later books](continuous-later.md) · [First four books](literary-review.md)

**Matthew 8:3–5** has the strongest combination of literary interest
and earlier Syriac support in the new search. One verb connects Jesus
touching a man, telling him to offer a gift, and a centurion approaching
Jesus. Burkitt also prints the sequence. **2 Corinthians 10:14–16** has
the most interesting result from testing ordinary translation. Hope
links the good news already brought to Corinth with preaching beyond it.
The Greek links the outer terms while Syriac links all three by sound.

The [full comparison](continuous-links.md) shows why these examples
deserve different weights. A mechanical choice of words using evidence
from other books recreated eight of nine observed three-verse root
patterns. It missed the one in 2 Corinthians. That makes deliberate
word choice worth investigating there. The choice could belong to an
author, translator or reviser.

## What was tested

The [initial plan](continuous-plan.md) preceded the new readings. Three
research agents investigated the two priority pairs and later comparators.
Their proposed readings were checked and revised during integration.
The [additional plan](continuous-links-plan.md) was recorded after the
screen began. Two fresh Opus 5.6 critiques led to the [translation and
word choice checks](continuous-control-plan.md) after the cases were known.

| Book | TR verse positions | Syriac runs vs shuffled mean | Greek runs vs shuffled mean |
|---|---:|---:|---:|
| Romans | 433 | 93 vs 42.4 | 75 vs 29.5 |
| Hebrews | 303 | 42 vs 18.3 | 26 vs 12.7 |
| Acts | 1,007 | 112 vs 54.4 | 66 vs 35.0 |
| Matthew | 1,071 | 123 vs 32.8 | 115 vs 28.5 |
| All 23 added books | 6,675 | 893 vs 329.5 | 700 vs 247.2 |

A run requires a root or lemma in at least three consecutive verses
within one chapter, with the 25 most frequent terms removed separately.
Syriac exceeded its shuffled mean in 21 books, Greek in 20. This
matches the prediction of clustering in both languages. The [92
comparisons](continuous-null.tsv) include written endings. With 499
shuffles per book the smallest upper-tail value is .002. The planned
threshold .05/92 is unreachable. No formal significance or rhyme claim
follows. See the [individual runs](continuous-runs.tsv) and
[per-verse data](continuous-ledger.tsv).

### Coverage and limits

The 23 new books and [1,282 earlier rows](literary-ledger.tsv) cover
7,957 TR positions in 260 chapters. The alignment check accounts for
109,655 Syriac and 140,633 Greek word positions. The last two Syriac
verses of 3 John share one Greek position. A leftover copy of 3 John
1:15 in the analysis dictionary was removed before calculating the
new results. Reader inputs were identical before and after the fix.
The previously recorded gap at 1 John 5:7 remains explicit.

The [new notes](continuous-readers.tsv) and [earlier notes](literary-readers.tsv)
are raw model judgements from tool-free Claude CLI Opus 5.6 batches
of at most 115 successive verses. The 69 new batches yielded 477 S,
1,136 G, 4,934 E and 128 X labels. Each verse went to one reader per
round. Sessions can share training, recognise the texts and make mistakes.
Batch boundaries can obscure connections. S and G flag possible Syriac
or Greek leads. E marks weak or even cases. X includes proposed alignment
issues and textual variants. The [coverage table](continuous-coverage.tsv)
supersedes the last four columns of the [earlier ledger](direction-ledger.tsv)
for review coverage. Its SHA-256 hashes cover the paired verse lines
in order with final newlines, excluding prompt text.

Some X labels mislead. Acts 8:37 is present on both sides of the local
pair, regardless of its earlier transmission. At John 7:19–20 the question
about killing Jesus falls across the verse boundary. At 2 Corinthians
5:17–18 “all things” can connect to both sides. In Hebrews 5:7–8 moving
“from fear” changes the possible interpretation, and in 1 Thessalonians
2:9–10 moving the proclamation changes clause order. A [sensitivity
test](continuous-boundaries.tsv) moved each disputed block back one verse
in memory. The John count rose by one run. The 2 Corinthians and Hebrews
ending counts each rose by one. No other observed run or ending count
in those four comparisons changed. The primary tables retain the
[earlier alignment](verse-alignment.tsv).

This is complete coverage of the comparison edition at the screening
level. Only selected leads received manual textual checks. Neither
reader labels nor repetition totals measure the probability of Semitic
composition. For the five later books, early Peshitta preservation would
require separate evidence.

## Rebuild

Use the local Haqor database and the repository root. Companion tables
are refreshed in the evidence directory. The last command validates
archived reviews without API calls. To reproduce the inputs, give
`nt-reader-packets.py` an existing output directory. Fresh model
judgements will vary.

```sh
out=$(mktemp -d)
python3 scripts/nt-reader-packets.py "$out" --remaining > "$out/list"
python3 scripts/nt-literary-screen.py --remaining > "$out/continuous-null.tsv"
python3 scripts/nt-continuous-links.py > "$out/continuous-link-counts.tsv"
python3 scripts/nt-continuous-links.py --lexemes > "$out/continuous-lexeme-counts.tsv"
python3 scripts/nt-continuous-news.py > "$out/continuous-news.tsv"
python3 scripts/nt-continuous-controls.py > "$out/continuous-controls.tsv"
python3 scripts/nt-continuous-boundaries.py > "$out/continuous-boundaries.tsv"
python3 scripts/nt-continuous-review.py > "$out/continuous-coverage.tsv"
```
