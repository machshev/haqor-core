# Where the Peshitta seems to misread Greek: the 120 verses checked

Done 2026-12-23. In the [reading of the whole New Testament](whole-nt.md) both blind readers flagged 120 verses
in the 22 older books where the Peshitta seems to take a Greek word wrongly. The [rules](follow-up-plan.md) for checking
were committed (5253fd98e) before I read the list, apart from the 32 gospel verses. This bears on
**question B**, the Syriac's own route, not on what language the books were written in.

As a yardstick I checked the 21 flagged verses of the five later books (2 Peter, 2-3 John, Jude, Revelation) in the same way.
**Their Syriac is known to come from Greek.**

## Result

**Most fall, but nine strong cases survive, spread over nine books.** The clearest book is Hebrews.

| Finding | 22 books: verses | Separate cases | Five later books: verses |
|---|---:|---:|---:|
| **Survives, strong** | **12** | **9** | **2** |
| Survives, arguable | 25 | 20 | 5 |
| Undecided: a Semitic source could give the same Syriac | 10 | 10 | 5 |
| The Syriac follows a reading found in Greek copies | 2 | 2 | 2 |
| Zero: ordinary Syriac, or a fair sense of the Greek | 71 | 52 | 7 |
| All | 120 | | 21 |

All 141 are in [`peshitta-greek-slips.tsv`](peshitta-greek-slips.tsv), with a "your view" column.
I expected about a third to survive; 37 of 120 did (31%).

## The strong cases

| Passage | Greek | Peshitta |
|---|---|---|
| **Romans 9:22** | God *ēnenken*, "endured with much patience the vessels of wrath" | "in the abundance of his patience he *brought* wrath upon the vessels of wrath". The verb is both "bear" and "bring" |
| **Hebrews 5:2** | *metriopathein*, "deal gently" | "*humble himself and suffer with*": the word taken apart |
| **Hebrews 9:28** | *anenenkein*, to "bear" the sins of many | "he *sacrificed* the sins of many". The verb is both "bear" and "offer up". The Syriac Isa 53:12 has "bore" |
| **1 Thess 3:2; 1 Tim 4:13; Titus 2:15; Heb 3:13** | *parakalein*, "exhort" | "*ask*": "to strengthen you and *ask of you*"; "reading and *petition* and teaching"; "speak and *ask* and rebuke"; "*ask of yourselves* every day" |
| **Philippians 2:16** | *logon epechontes*, "holding the word of life" | "you are to them *in the place of* life", a Greek idiom |
| **1 Corinthians 11:20** | *kyriakon* supper, "the Lord's supper" | "as is right for *the day of our Lord*": *kyriakē* is the Lord's day |
| **1 Peter 1:13** | *charin*, "grace" | "*joy*", *charan*. May have been misread already in the Greek copy |
| **Luke 12:58** | *dos ergasian*, "make an effort" | "give *trade*", the word's other sense |
| **Luke 19:4** | *sykomōraia*, sycomore | "*tasteless* fig". The Old Syriac has it too |

- **Rom 9:22 and Heb 5:2 are the best.** I know of no Semitic word that would lead to either.
- ***Parakalein* is the same slip as in the Old Syriac of Luke**, so it was a habit among Syriac translators.
  It counts once here. It depends on the setting: Greek could also use this verb for a plain "ask".
- In the later books: Jude 12, "whose fruit has withered" for "late-autumn trees"; and Rev 2:17, "a white *reckoning*" for
  a white pebble.

## What fell

- **"Village" for "field"**, 13 verses. The word also means farmland.
- **Ordinary Syriac the readers did not know:** "sick" is also "weak" (1 Cor 1:25, 27); "judge" is also "decide"
  (1 Cor 2:2); "bear" is also "contain" (2 Cor 7:2); "envy" is also "be zealous for" (Gal 4:17); "fingernail" is also
  onyx (Rev 21:20); "loosen" is also "demolish" (Rev 9:11).
- **Old Testament wording:** "head of the book" at Heb 10:7 is the Syriac Ps 40:8. "The redeemed" at 1 Pet 2:9
  is Isa 62:12.
- **Greek copies:** Acts 6:6 follows Bezae; Rev 2:13 a spelling in Alexandrinus.
- **"Holy ones" for "sanctuary", Heb 9:8**, looked strong, but Hebrew קדשים is both. Undecided.
- **"Division of a feast", Col 2:16**, looked strong too, but the Syriac word is also "distinctions". Arguable.

## The yardstick

- **The check is strict.** Even where the Syriac certainly came from Greek, only 2 of 21 flagged verses come through as strong, and
  5 are lost to "a Semitic source could do it". Jude 6 is an example: "*unknown* bonds" for "eternal" looks like
  a plain slip, but Hebrew עלם is both "eternal" and "hidden".
- **The older books pass at the same rate:** 12 of 120 strong (10%) against 2 of 21 (10%). So their slips
  look like those of a text made from Greek.
- **They are fewer for the length.** Counting all survivors, 0.50% of verses against 1.37%, p = 0.02. It was
  1.6% against 4.1% before checking. Either the older translators were freer and better, or the older books owe less to
  Greek. This test cannot say which.

## What it weighs

By the rule, for Greek lying behind the Peshitta of each book:

- **High: Hebrews.** Three strong cases.
- **Medium: Luke** (two); **Romans, 1 Corinthians, Philippians, 1 Thessalonians, 1 Timothy, Titus, 1 Peter** (one each).
- **Zero: the rest**, among them Matthew, Mark, John and Acts. That is not evidence that they were free of Greek.
- **Made from Greek, or revised against it?** Both could leave these. Taking a word apart, as at Heb 5:2, fits making better
  than revising.
- **For the case that the New Testament was written in Aramaic:** the Peshitta as we have it is not the original of these books.
  An Aramaic original would have to be another text, now lost.

## Limits

- **I judged each case knowing which text it came from**, the yardstick too.
- The letters have no Old Syriac to compare. A later reviser may have brought in some slips.
- "No Semitic word does this" means none that I know or found.
- The Peshitta text is the printed one in the database, with its traditional vowels. No manuscript was checked.
- "Pain" for "passion" (Rom 1:26, Gal 5:24, Col 3:5) could be moved up to strong. That would make Romans
  two, Colossians and Galatians one each, and change no other book.
- Early Greek copies are the handful for each verse in the CNTR transcriptions, and were looked up only where a variant seemed likely.
