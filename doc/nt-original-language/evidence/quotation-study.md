# Which Scriptures does the NT quotation follow?

The strongest positive results are the **singular son in Matthew 2:15**
and **piercing in John 19:37**. Each preserves a specific Hebrew feature
lost in the compared Greek OT. Greek NT and Syriac agree in both places,
so either could transmit that feature to the other.

## Correcting the experiment

The plan was exact Greek runs of four words within a single verse on
each side, excluding runs in over twelve Greek OT verses. The first
implementation allowed crossing NT verse boundaries. Its correction
still took Greek words from the MACULA Hebrew alignment in Hebrew order.
That resource drops unaligned Greek words and can manufacture adjacency.
Discard the earlier 2,581 and 2,347 counts. The final screen uses the
[continuous Greek text](semitic-case.md#reproduction-and-independent-review)
and counts distinct OT verse IDs per run. This also expands coverage to
books and parallel editions outside the Hebrew alignment.

The [screen](quotation-screen.tsv) has 10,029 location pairs in 2,054 NT
verses, at 4,659 NT starting positions, against 30,637 Greek OT verse
IDs. It keeps 1-based positions. Common phrases, parallel recensions and
overlapping windows contribute many hits. This is a retrieval index.
It gives no estimate of quotation frequency. A screen requiring agreement
will miss precisely the passages most favourable to the working thesis.

## Readings where Greek diverges

These four probes were picked from known proposals independently of exact
overlap. [All nine comparisons](quotation-counter.tsv) include MorphGNT,
local Peshitta, Rahlfs and UXLC readings. Here MT denotes the Hebrew text
in that edition. A different Greek recension remains possible throughout.

| Passage | Diagnostic feature | Limits |
|---|---|---|
| Matthew 2:15 and Hosea 11:1 | Hebrew לבני and Syriac לברי have “my son”, matching Greek υἱόν μου. Greek Hosea has τέκνα αὐτοῦ, “his children”. | Strong for a Hebrew-like quotation. A Greek writer could have translated or adapted Hosea. |
| Matthew 8:17 and Isaiah 53:4 | Hebrew illness and pain correspond to Greek ἀσθενείας and νόσους, Syriac כאבין and כורהנין. Greek Isaiah leads with sins, ἁμαρτίας. | Supports the physical sense of the Hebrew. The nouns and their sequence are not a literal copy. Healing in context also motivates adaptation. |
| John 19:37 and Zechariah 12:10 | דקרו and Syriac דדקרו share the piercing verb, matching ἐξεκέντησαν. Greek Zechariah has κατωρχήσαντο. | John omits the Hebrew first-person “to me”. Shared Semitic vocabulary matters, but Greek also transmits the sense. |
| Romans 11:35 and Job 41:3 | Job 41:11 in common English numbering was initially misindexed. Hebrew הקדימני ואשלם speaks of preceding and repayment. Greek Job has resisting and enduring. Romans προέδωκεν and Syriac קדם יהב make giving first explicit. | A plausible allusion with a change of person. Syriac continues with receiving from him. This is looser than Matthew's citations. |

## Checks where the Greek agrees

- 2 Corinthians 6:2 agrees for the whole citation with Isaiah 49:8, including
  ἐπήκουσά σου. Syriac עניתכ “I answered you” also fits Hebrew עניתיך.
- Hebrews 1:5 quotes Psalm 2:7. The son declaration and “today” are shared
  across the witnesses, including ברי and יומנא. Low discrimination.
- Hebrews 1:9 follows Psalm 44:8 (MT 45:8) extensively. Syriac עולא fits
  both ἀνομία and the Greek NT alternative ἀδικία. Quotation harmonisation
  can account for the former independently of Syriac.
- 1 Peter 2:7 reproduces most of Psalm 117:22 (MT 118:22), with nominative
  λίθος against accusative λίθον. The [local Syriac lacks that line](../60-1-peter.md).
  The nearby stone language in 2:6 and 2:8 makes accidental skipping possible.
- Hebrews 8:11 shares πολίτην with Jeremiah 38:34 (MT 31:34). Syriac
  בר מדינתה, a fellow citizen, agrees specifically with that choice where
  Hebrew says his neighbour. Stronger evidence of Greek contact than an
  ordinary shared image, still compatible with revision at the citation.

The counterexamples support access to Semitic wording at the quotation.
The inherited Greek choices show why a single route for every citation
would be too simple. These nine probes are a case series without a
population denominator. No exhaustive Greek OT apparatus was collated.

Run with the pinned folders in the [register report](semitic-case.md).

```sh
python3 scripts/nt-quotation-study.py "$MORPH" "$LXX" > quotation-screen.tsv
python3 scripts/nt-quotation-counter.py "$MORPH" "$LXX" > quotation-counter.tsv
```
