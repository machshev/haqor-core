# The sense test in reverse: did the Greek misread the Syriac?

Run 2026-12-23. The [first sense test](ot-control-senses.md) asked whether the
Syriac took the wrong sense of a Greek word. This asks the opposite, and puts
both questions to the same readers. The [rules and weights](follow-up-plan.md)
were committed (f0b9a08fc) before any item was read.

> **Since tested on Greek known to come from Aramaic.** The [Daniel control](daniel-control.md)
> shows that reading whole verses can detect it. The low New Testament count now has
> low weight, not zero. That was withdrawn to zero on 2026-12-24: see [less familiar books](less-familiar.md). The text below stands as first written.

## Result

**The reverse test cannot decide the question.** It finds almost no Greek
misreadings of Syriac in the New Testament. But it finds almost none in the
Greek Old Testament either, and that *was* made from a Semitic text.

Distinct verses that both readers flagged, over all three packets:

| Set | Verses read | Greek misreads Syriac (R) | Syriac misreads Greek (F) |
|---|---:|---:|---:|
| New Testament, original Peshitta | 1,227 | 1 | 12 |
| Old Testament (Greek from Hebrew) | 1,111 | 4 | 0 |
| Wisdom and others, five later NT books (taken as Syriac from Greek) | 436 | 0 | 12 |

- **R.** The Old Testament does not clearly exceed the from-Greek sets (4 to 0,
  p = 0.58). That is outcome 1 of the plan, so the low NT count **scores zero**.
- **How little it could have shown.** The reverse screen's Old Testament rate, scaled
  for the share read, is about 0.3 per 1,000 verses. A New Testament made from
  a Semitic text at that rate would give about 2 cases. It gives 1.
- **F.** These readers, who were not told of the study, also find the Syriac
  misreading Greek in the New Testament and never in the Old
  (12 to 0, p = 0.0006). This removes one doubt about the first test.

F concerns question B, contact with Greek at those passages. It does not
separate translation from later revision, nor say what language a book was
written in.

## A looser count points a little further

Counting verses that *either* reader flagged gives R 2 in the New Testament,
11 in the Old and 1 in the from-Greek sets. The New Testament is then below the
Old (p = 0.01). If that holds, the Greek New Testament does not behave like the
Septuagint beside its Hebrew. This was not the measure fixed in advance,
and the Septuagint is often further from its source than a careful translation
would be. I give it no weight for now.

## The one New Testament case: Matthew 6:19–20

| | |
|---|---|
| Greek | where neither moth nor *brōsis* ("eating") destroys |
| Peshitta | where neither moth nor *akla* ("devourer", a pest) destroys |

"Eating" is odd as the name of a pest, which is why English Bibles guess "rust".
אכלא, from the root "eat", is exactly right beside "moth".

**But the Greek had a precedent.** At Malachi 3:11 the Hebrew has אֹכֵל,
"the devourer", for the pest that ruins the crop. The Septuagint renders it
*brōsis*, with a verb for "destroy". The Syriac of Malachi has אכלא. So:

- *Brōsis* for a devouring pest is Greek made from a Semitic word. That is
  real evidence of a Semitic idiom behind the saying.
- It need not be a fresh misreading of an Aramaic Matthew. A Greek writer who
  knew the Septuagint had the word ready. Under the rules an attested
  equivalent scores **zero as an error**.
- A Syriac translator from Greek could also have recovered אכלא from
  Malachi, or simply from the sense.
- Luke 12:33 has the moth alone. The two verses in Matthew are one case.

It belongs with the Semitic *sayings* of Jesus, not with evidence for a whole
book. The surviving Sinaitic transcription in the repository does not cover it.

One reader also flagged 2 Thess 1:7, "host" and "power", already
[undecided](witness-audit.md) as case 47.

## The Old Testament cases

These show what a real case looks like. The Hebrew explains each one:

| Verse | Greek | Syriac | Hebrew |
|---|---|---|---|
| Lev 11:47 | those that *give life* | *animals* | החיה, "the living creature" |
| Isa 41:29 | those who *make* you | their *works* | מעשיהם, "their works" |
| Hos 7:14 | they were *disciplined* | they *rebelled* | יסורו, "they turn away"; the letters suggest יסר, "discipline" |
| Ezek 21:31 | *put on* the crown | *lay aside* | הרים, "lift off" |

In each the Greek took the wrong sense or root of a *Hebrew* word. The Syriac only
reveals it because it understood the Hebrew better.

## The forward cases

Of the 17 verses in the [first test](ot-control-senses.md#recount-after-the-witness-audit):

- **Both readers again, 7:** Matt 19:10, Luke 1:1, Acts 1:4, 17:22, 1 Cor 11:20,
  Gal 4:18, Eph 1:10.
- **One reader, 4:** 2 Cor 7:2, 10:10, Heb 6:11, 7:28.
- **Neither, 6:** Acts 11:12, 15:20, 17:18, 23:23, 2 Cor 2:14, Eph 6:13.

Five are new: Luke 1:6, John 8:25, Rom 15:1, 2 Tim 1:7, Titus 1:9. They are
**unchecked**. Greek variants and ordinary Syriac usage could remove some.
Eph 1:10 stays weak, since its phrase is ordinary Syriac for "anew".

## How it was done

1. **Reverse screen.** A Greek word with no known counterpart in its verse, matched
   to a leftover Syriac word through another of its senses, another word with the
   same consonants, or another word of its root. It gave 709 hits in the New
   Testament, all read, and 1,207 in the four Old Testament and Greek-source sets,
   250 read from each.
2. **Old screen.** The 1,471 items of the first test, read again.
3. **Opening verses.** Verses 1–10 of the first chapter of the five Torah books and
   the 27 of the New Testament, whole: 318 after dropping those of unequal length.
4. The first two were mixed and shuffled, without references, with names masked. Two
   fresh `claude-opus-5-6` sessions read each batch, without tools or project
   notes, and scored R and F side by side in opposite orders.
5. I then unblinded the scores and checked the R cases against the Hebrew.

| Both readers | R: NT | R: from Hebrew | R: from Greek | F: NT | F: from Hebrew | F: from Greek |
|---|---:|---:|---:|---:|---:|---:|
| Reverse screen | 1 / 595 | 3 / 699 | 0 / 272 | 2 / 595 | 0 / 699 | 4 / 272 |
| Old screen | 0 / 655 | 1 / 474 | 0 / 186 | 7 / 655 | 0 / 474 | 5 / 186 |
| Opening verses | 0 / 218 | 0 / 50 | 0 / 50 | 6 / 218 | 0 / 50 | 3 / 50 |

Tests are two-sided Fisher tests on verses, and treat verses as independent. The
packets overlap in places, and the totals count each verse once.

## Limits

- **The test is only as good as its control.** Hebrew is not Syriac, so a Greek slip
  over Hebrew shows only where the two share a root. A slip over Aramaic might
  show more easily. No Greek text known to be made from Syriac was available.
- **It assumes a source close to the Peshitta.** Greek made from a different Aramaic
  text would mostly be missed.
- **The Syriac senses come from a New Testament word list**, which gives few senses
  per word. The Greek side of the first test had a fuller dictionary.
- The readers are the same AI model and could recognise passages, even unnamed.
  They read quickly, about 110 items a batch, so faint cases will be missed.

All 64 flagged items are in [`reverse-senses.tsv`](reverse-senses.tsv) with a
"your view" column. To rebuild the packets, run `perl scripts/nt-ot-control.pl
PESHITTA LXX WORKDIR reverse` (about 45 seconds). The readers' wording is in
`scripts/nt-blind-prompt.pl`.

## Next

Part done: see the [Daniel control](daniel-control.md). A stronger control: Greek known to be made from Syriac or Aramaic, such as the
Greek of the *Acts of Thomas* (usually taken as from Syriac) or Theodotion's
Daniel 2–7. If the test finds R there, a New Testament null would
start to mean something.
