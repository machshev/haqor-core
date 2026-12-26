# Romans and Hebrews in the continuous review

The first extension of the continuous reading covers Romans and Hebrews in
the local Greek and Peshitta editions. It is a useful stress test because both
books are argument-heavy and have obvious Greek rhetorical structure.

## Measured repetition

The same within-chapter permutation test used for the first four books gives
the following observations. A run is a non-frequent root or lemma sustained
for at least three consecutive verses. The null distribution shuffles verses
within each chapter 499 times.

| Book | language | observed runs | null mean | null upper count | p upper |
|---|---|---:|---:|---:|---:|
| Romans | Syriac roots | 93 | 42.429 | 0 | .002 |
| Romans | Greek lemmas | 75 | 29.541 | 0 | .002 |
| Hebrews | Syriac roots | 42 | 18.271 | 0 | .002 |
| Hebrews | Greek lemmas | 26 | 12.737 | 0 | .002 |

The Syriac signal is substantial in both books, but Greek rises in the same
chapters. This is expected from sustained argument, parallel clauses,
quotation and translation. The result does not identify the language of
composition. Written verse endings are weak in the same test. Romans gives
Syriac 26 versus a null mean of 24.880 and Greek 18 versus 16.255. Hebrews
gives Syriac 13 versus 11.251. Neither survives a directional interpretation.

## Readings worth preserving

Romans 2:25–29 sustains circumcision, law and circumcision of the heart. The
Peshitta uses גזר and נמוסא across the paragraph while Greek uses
περιτομή and νόμος. This is coherent Syriac repetition, but it is also exactly
what a faithful translation of Paul's argument should produce.

Romans 4:3–12 repeatedly uses חשב for Abraham's reckoning and for the
scriptural argument about faith. Greek likewise repeats λογίζομαι and the
faith vocabulary. The shared argumentative shape is real, with no isolated
Syriac feature that predicts the Greek wording.

Hebrews 11 repeatedly begins its examples with בהימנותא, corresponding to
πίστις. The long catalogue is rhetorically deliberate in both languages.
Hebrews 12:5–11 repeats רדא through the discipline argument while Greek
uses παιδεία and related forms. These are strong literary continuities and weak evidence for
translation direction.

Hebrews 1:1 opens with five prominent Greek words beginning with π,
Πολυμερῶς, πολυτρόπως, πάλαι, πατράσιν and προφήταις. Syriac has a
different balance in בכל מנונ ובכל דמונ, repeating “in every” with
matching endings. Both openings are crafted. Either translator could
have recreated the rhetoric. The [verse repairs](verse-alignment.tsv)
include the first six words of Syriac 1:2 here.

## Reproduction and limits

The complete verse ledger is [continuous-ledger.tsv](continuous-ledger.tsv),
the sustained runs are [continuous-runs.tsv](continuous-runs.tsv), and the
permutation output is [continuous-null.tsv](continuous-null.tsv). Rebuild the
tables from the repository root.

```sh
python3 scripts/nt-literary-screen.py --remaining > doc/nt-original-language/evidence/continuous-null.tsv
```

The extension currently contains Romans, Hebrews, Acts and Matthew followed
by the remaining books in the same output. This file records only Romans and
Hebrews. The p values are descriptive and are not an independent proof. Verse
alignment follows the existing repair table, and the editions are not a full
manuscript collation.
