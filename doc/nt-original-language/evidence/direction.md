# How much can the Syriac predict?

26 December 2026 · [Earlier case for Semitic originals](semitic-case.md) ·
[Results for each of the 27 books](direction-ledger.tsv)

**The best case for the Peshitta is local.** In Matthew 13:49 one
Syriac word can explain why Greek readers encounter both “age” and
“world”. In 1 John 3:24 the Peshitta preserves a pointed promise that
a person who keeps the commandments is kept. Both deserve a place
alongside the Greek when interpreting the passages. Neither establishes
which wording came first.

The larger claim requires two additional steps. Evidence for a Semitic
saying or quotation must extend to the composition of the book. Evidence
for a Semitic book must then connect its early wording to the surviving
Syriac. The traditional Peshitta covers 22 books. The later versions of
2 Peter, 2 and 3 John, Jude and Revelation require their own histories.

## Six investigations

1. **Could a Greek difficulty reflect misreading a Semitic expression?**
   The [source-only predictions](direction-review.md) tested both
   directions. On the same 16 disputes both readers recovered both
   Greek alternatives from Syriac only at Matthew 27:4, “innocent” and
   “righteous”. No reverse pair passed both readers. The difference
   rests on one case and a defensible change in scoring could erase it.
2. **Could two Greek readings be independent renderings?** At Matthew
   13:49 the two meanings of עלמא are supported outside Matthew. The
   [corpus test](direction-review.md#corpus-check-without-choosing-difficult-passages)
   began with 12,066 single-word differences. Real pairs shared a
   plausible Syriac equivalent more often than rearranged pairs. The
   advantage was similar in the 22 books and the later five, 10.6 and
   9.9 percentage points. The method detects related meanings even
   where Syriac translation can readily explain the match.
3. **What survives continuous reading?** The [four-book review](literary-review.md)
   covers all 678 verses of Mark, 95 of Colossians, 105 of 1 John and
   404 of Revelation in the comparison edition. It includes weak readings
   and alignment problems. Particularly useful are Mark 14:35–40 on
   finding and being able, Colossians 1:18 on head and beginning,
   1 John 3:24 on keeping, and Revelation 3:7–11 on shutting and holding.
4. **Does the effect last beyond one verse?** Mark links handing over,
   fulfilment and death through שלמ across chapters in both Syriac
   traditions. The [controls](literary-controls.tsv) show how ordinary
   translation can produce repeated roots. No [ending test](literary-null.tsv) survived the
   allowance for multiple comparisons. The written endings are only
   a proxy for rhyme.
5. **Which Scripture text lies behind the quotations?** The
   [quotation study](quotation-study.md) retrieves 10,029 overlapping
   location pairs and examines nine passages closely. Matthew 2:15
   follows “my son” in Hebrew Hosea where the Greek OT edition has
   “his children”. Greek Matthew itself preserves the singular.
6. **Could a Greek-facing revision explain the difficult evidence?**
   The [revision audit](revision-audit.md) covers all 857 earlier
   observations, 197 proposed Greek influences and 60 overlapping
   shortlist entries. Mark 10:40 shows why revision is plausible and
   why the older Syriac can already reflect Greek.

## Checking the earlier claims of misunderstanding

The [initial table](whole-nt.md) and the [later decisions](three-passages.md)
must be read together. I rechecked the following expressions in the
local Greek and Syriac texts.

* Luke 23:54 has שבתא נגהא הות in both Syriac traditions, with a related
  form in Matthew 28:1. The previously located Greek night-time parallel
  removes the need for a mistranslation. Both remain set aside.
* Matthew 24:51 and Luke 12:46 have ונפלגיוהי ונסימ מנתה in both
  traditions. “Allot him” has support in Syriac Isaiah 53:12. It also
  doubles the following assignment of a portion. Literal punishment
  remains possible. Count this as one uncertain saying.
* Acts 2:24 has חבליה דשיול. “Loosing cords” makes sense, but the
  Greek Psalter already supplies the imagery of pains of death.
  There is no need to posit a new mistake by the translator of Acts.

## Reading and rebuilding the ledger

Each row of the [ledger](direction-ledger.tsv) names a book and its
witness group. The prior columns count observations and the G/R/S/N
judgements defined in the revision audit. A positive register margin
means closer to the Greek translation controls in the earlier study.
One-word counts include unscorable rows. Paired gives the denominator
for real and rotated hits. Quotation pairs count locations. Revision
and shortlist IDs point to the two focused tables. Contact flags count
only the former. The last four columns count verse leads for Syriac
or Greek, even or weak cases, and alignment concerns. A dash marks
no entries or an untested book. These counts overlap and have no
combined numerical weight.

Three research agents worked on separate parts. Claude CLI reported
Opus 5.6 for 39 fresh calls, comprising eight prediction runs, twelve
verse batches, six focused and ten broader reviews, and three critiques.
Repeated model calls share training and can recognise passages.
The saved opinions are research leads. No complete manuscript collation
was attempted.

Run from the repository root with the [pinned data](semitic-case.md)
and local corpora described in the linked reports. Some scripts refresh
companion tables directly. The last two scripts rebuild reader inputs
and check the saved judgements without calling Claude. Fresh judgements
can differ.

```sh
out=$(mktemp -d)
python3 scripts/nt-direction.py > "$out/direction-counts.tsv"
python3 scripts/nt-prediction-score.py > "$out/direction-scores.tsv"
python3 scripts/nt-literary-screen.py > "$out/literary-null.tsv"
python3 scripts/nt-literary-controls.py > "$out/literary-controls.tsv"
python3 scripts/nt-quotation-study.py "$MORPH" "$LXX" > "$out/quotation-screen.tsv"
python3 scripts/nt-quotation-counter.py "$MORPH" "$LXX" > "$out/quotation-counter.tsv"
python3 scripts/nt-reader-packets.py "$out"
python3 scripts/nt-revision-audit.py
```
