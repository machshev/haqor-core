# Where the Old Syriac seems to misread Greek: the 56 verses checked

Done 2026-12-23. In the [Old Syriac test](old-syriac-test.md) both blind readers flagged 56 verses where the
Syriac seems to take a Greek word wrongly. The [rules](follow-up-plan.md) for checking them were committed
(bbc13e227) after I had read the list but before I looked anything up. This bears on **question B**,
the Syriac's own route, not on what language the gospels were written in.

## Result

**Most fall, but a core survives, and it is in Luke.** Greek lay behind the Old Syriac of Luke.
For Mark there is one good case. For Matthew and John there are only arguable ones.

| Finding | Verses | Separate cases |
|---|---:|---:|
| **Survives, strong** | **6** | **4** |
| Survives, arguable | 9 | 8 |
| Undecided: a Semitic source could give the same Syriac | 9 | 8 |
| The Syriac follows a reading found in Greek copies | 4 | 4 |
| Zero: ordinary Syriac, or a fair sense of the Greek | 28 | 13 |

All 56 are in [`old-syriac-greek-slips.tsv`](old-syriac-greek-slips.tsv), with a "your view" column.

## The four strong cases

C = Curetonian, S = Sinaitic. I checked all of these on Burkitt's pages.

| Passage | Greek | Old Syriac | Why only Greek explains it |
|---|---|---|---|
| **Luke 2:25, 3:18, 6:24** (S) | *parakalein, paraklēsis*: comfort, urge, entreat | Simeon was "receiving the *supplication* of Israel"; John preached "while *entreating*"; the rich "have received your *supplication*" | One Greek word has all these senses. I know of no Hebrew or Aramaic word that does |
| **Luke 6:17** (S) | *paralios*, the "sea coast" of Tyre and Sidon | "from Jerusalem and from *Parhalai* and from Tyre and from Sidon" | The Greek word is left in Syriac letters, פרהלי, as if it were a town |
| **Luke 19:4** (C, S; Peshitta too) | *sykomōraia*, sycomore | "a *tasteless* fig tree" | The Greek name was split into "fig" and *mōros*, "insipid". Syriac had a word for the tree, שקמא (1 Chr 27:28) |
| **Mark 10:40** (S) | *all' hois*, "but for those for whom" | "but *for others* it is prepared" | Early Greek was written without gaps, and ΑΛΛΟΙΣ can be read either way |

- **The first is the best.** Aphrahat has the same "supplication" at Luke 6:24, and the same sense at Matt 5:4
  ("they shall be entreated for") and Luke 16:25. It was no single slip of the pen. But the translator knew the
  other sense, and S has "comforted" at Matt 5:4.
- **Mark 10:40** may have been misread in the Greek copy before it reached the translator. That
  still needs Greek. I recall Old Latin copies with "for others", but could not confirm it.
- Luke 4:29 belongs with these: *Pros* for the "brow" of the hill, found in the [earlier check](old-syriac-check.md#luke-429).
  The readers did not flag it, so it is not counted.

## The arguable ones

- **John 7:35:** the "*seed*" of the Gentiles for the *diaspora*. Burkitt thought the translator did not know the
  term. But Hebrew and Syriac also say "sow" for scattering a people (Zech 10:9).
- **Luke 20:46, and S at Mark 12:38:** scribes walk "in *porches*", not "robes": Greek *stoais* for *stolais*.
  None of the early Greek copies checked has "porches". But Aramaic borrowed both words, and they differ by one letter there too.
- **Matt 6:24, Luke 16:13:** "*endure* the one" for "hold to the one".
- **Luke 23:9:** "*wise* words" for "many words".
- **Matt 19:10, Luke 1:39, Mark 14:25:** "blame", "diligence", "offspring of the vine". The Peshitta has these too.
- **Matt 5:18:** "one horn" for the stroke of a letter. C only.

## What fell, and why it matters

- **"Village" for "field", 15 verses, is not a slip.** קריתא also means "farmland" in the dictionary, and a servant
  comes in from ploughing one at Luke 17:7. This was the largest group.
- **Luke 22:18, "this *kind* of the vine", is not a slip.** The readers did not know the word.
  אדשא is *new wine* in the Syriac Old Testament, made from Hebrew (Judg 9:13; 2 Kgs 18:32).
- **Luke 19:44, "the day of your *greatness*", drops to undecided.** Cureton and Burkitt took it as Greek *episkopē*
  misread as an overseer's office. But the Hebrew word פקדה also means both "visitation" (Jer 8:12) and "office"
  (Num 4:16). S has "visitation" here. This was counted as confirmed before.

## Against the Peshitta

The rule was to count again on what survives. I also asked whether the other text has the same slip,
flagged or not.

- **15 verses survive in the Old Syriac. The Peshitta shares 4 and is right, or nearer the Greek, in 11.**
- The other way, 3 of the Peshitta's flagged verses survive that the Old Syriac does not share in
  the same form (Mark 6:25; Luke 12:42, 12:58). At Luke 12:58 the Old Syriac stumbles in its own way.
- 11 against 3 gives p = 0.06, so **the clear difference in the raw count (p = 0.0009) weakens to a likely one**.

The direction fits a Peshitta corrected against Greek, as the [earlier check](old-syriac-check.md) found.

## What it weighs

- **Luke: high weight** that Greek lay behind the Old Syriac, by the rule of three strong cases.
- **Mark: medium.** One strong case.
- **Matthew and John: zero** by the rule, which is not evidence that they were free of Greek.
- **Made from Greek, or revised against it?** For Luke the slips favour *made from*. Someone correcting an
  understood Aramaic text would hardly bring in "Parhalai" or "tasteless fig". They run from chapter 2
  to 19. But this does not exclude older Aramaic material in parts.
- **For the case that Luke was written in Aramaic:** the Old Syriac is not that original. An Aramaic
  Luke remains possible, but would have to be lost. The idiom at [Luke 6:22](old-syriac-test.md#luke-622-the-new-case)
  may then be the translator's own, so it leans less towards a Semitic source than it seemed.

## Limits

- **I judged each case, knowing which text it came from.** Move "sycomore" out of the strong cases
  and Luke has two, which is medium.
- "No Semitic word does this" means none that I know or found, not that none exists.
- Dictionary meanings are from Payne Smith's *Compendious Syriac Dictionary* (1903), partly read through poor OCR.
- The early Greek copies are the handful for each verse in the CNTR transcriptions. Later copies were not searched.
- The readers misjudged at least one Syriac word. Many of the [120 whole-NT cases](peshitta-greek-slips.md) fell in the same way.
- Found since: Syriac לבב is both "comfort" and "exhort". It is not "entreat", so the *parakalein* case stands.
