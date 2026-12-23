# Control: "the Syriac misread the Greek", tested on the Old Testament

Run 2026-12-23. Much of the case that the Syriac New Testament came through
Greek rests on places where it seems to follow a Greek *look-alike* of the word
in the text. Nobody had asked how often such places turn up in Syriac that did
*not* come from Greek. This asks it.

## Result

**On this test the New Testament does not stand clearly above the Torah.** One
look-alike case says little by itself, and a handful in a long book says little
more.

| Set | Role | Verses | Script hits | Read blind | Possible or good (both readers) | Good (both) | Good per 1,000 verses |
|---|---|---|---|---|---|---|---|
| Torah | made from Hebrew | 5,721 | 149 | 149 | 9 | 1 | 0.2 |
| Wisdom, 2-4 Maccabees, Baruch, Letter of Jeremiah | taken as made from Greek | 1,845 | 339 | 150 | 10 | 4 | about 5 |
| New Testament, all | the question | 7,932 | 236 | 236 | 12 | 4 | 0.5 |
| - Gospels | | 3,774 | 49 | 49 | 1 | 1 | 0.3 |
| - Acts | | 1,006 | 53 | 53 | 5 | 0 | 0 |
| - 1 Corinthians | taken as Greek | 436 | 14 | 14 | 1 | 1 | 2.3 |
| - Other letters | | 2,204 | 107 | 107 | 5 | 2 | 0.9 |
| - 2 Peter, 2-3 John, Jude, Revelation | later Syriac, from Greek | 512 | 13 | 13 | 0 | 0 | 0 |

- New Testament against Torah, good cases per verse: chance gives a gap that big
  about two times in five. For "possible or good" the rates are the same, 1.5 and
  1.6 per 1,000 verses.
- The books from Greek stand well above both per verse, but they are also
  freer and wordier. *Per hit read* they do not differ clearly from the Torah.
- The later Syriac books came from Greek and gave no case at all. So **few cases
  do not show that a text is independent of Greek**, either.

The test weakens an argument. It does not decide between the three explanations.

**A [second control](ot-control-senses.md)** has since tested the other main argument,
that the Syriac took the wrong *sense* of a Greek word. That one survives.

## Why the Torah has them

Not mainly by accident. In at least seven of its nine cases the Syriac simply
follows the *Hebrew*, and the Greek is what departs from it:

| Verse | Greek | Syriac | Looks like a slip for | Hebrew |
|---|---|---|---|---|
| Lev 12:4 (good) | blood of her *uncleanness* | *clean* blood | ἀκαθάρτῳ / καθαρῷ | טהרה, "purifying" |
| Num 23:3 | will *appear* | will *call* | φαίνω / φωνέω | יקרה, "will meet"; the same letters suggest "call" |
| Gen 5:22 | *two* hundred | *three* hundred | διακόσια / τριακόσια | three hundred |
| Gen 31:39 | I *repaid* | you *demanded* | ἀποτίνω / ἀπαιτέω | תבקשנה, "you required it" |
| Num 22:11 | *strike* | *fight* | πατάσσω / παρατάσσω | להלחם, "fight" |
| Num 35:23 | not *knowing* | not *seeing* | εἰδώς / ἰδών | בלא ראות, "without seeing" |
| Deut 19:14 | *fathers* | *former ones* | πατέρες / πρότεροι | ראשנים, "former ones" |

The other two are Lev 23:12 (the Hebrew "wave" partly explains "set apart") and
Num 31:28, where the Hebrew agrees with the Greek "five hundred".

This matters for the New Testament. If a Greek book had a Semitic source, and
the Syriac kept what the source said, the result could look just like "the
Syriac misread the Greek". Lev 12:4 would be a strong example if the Hebrew were
lost. It does not show that this happened in the New Testament.

## The four good cases in the New Testament

| Verse | Greek | Syriac | Is the look-alike in Greek copies? |
|---|---|---|---|
| 1 Cor 2:1 | testimony, μαρτύριον | mystery | yes: P46, Sinaiticus, Alexandrinus, Ephraemi |
| John 20:25 | mark, τύπον | place | yes: Alexandrinus |
| 1 Tim 1:4 | stewardship, οἰκονομίαν | building | yes: Claromontanus, first hand (from [the book file](../54-1-timothy.md); not checked again) |
| 1 Pet 1:13 | grace, χάριν | joy | none known; still to be checked in an apparatus |

In the first three the *Greek copies themselves* differ. There the Syriac agrees
with one Greek reading. That is contact, not a misreading made in Syriac, and
by itself does not show direction. **1 Peter 1:13 is the one good case found
here that rests on the Syriac alone.**

## What this does to the earlier evidence

- Look-alike cases should count as **medium at most** one by one, and high only
  where a Semitic source could not give the same Syriac.
- It does **not** touch other kinds of evidence, which the test cannot see: one
  Greek word with two senses (1 Cor 11:20; Acts 19:38), names, Greek words
  explained, or Syriac following a Greek phrase.
- It misses some listed look-alike cases too. Acts 6:7 and Eph 4:19 were not
  found: the words are too unlike, or too rare to have a known rendering.
  1 Tim 1:4 was found. They stand or fall on their own, but now need the question
  "could a Semitic source give this?"

## How it was done

1. Every set went through the same steps. A Greek-Syriac word table was learnt
   from all of them together, so none had its own dictionary.
2. A verse gives a hit if a Syriac word fits no Greek word there, but is a usual
   rendering of another Greek word spelled or sounding like one that is left over.
   Up to 26% of the letters could differ. Links seen only in that verse did not
   count.
3. Chance was measured by giving each verse the leftover Syriac words of other
   verses in its set, 40 times. At 26% the Torah had 149 hits where chance gives
   92, the New Testament 236 where chance gives 80. **These raw counts are not
   evidence**: most of the excess is related words, such as "prostitute" and
   "prostitution".
4. So 535 hits were shuffled, with references removed and names masked. Two
   readers scored each from the line alone, under rules fixed first: 0 no slip
   needed, 1 possible, 2 good. They agreed on 524 of 535 whether there was
   anything to explain (kappa 0.84).

All items are in `ot-control-blind-test.tsv`, now unblinded, with a "your view"
column.

## Limits

- **The numbers are small.** Four against one cannot settle anything. A real but
  modest difference could be missed.
- **The blinding was partial.** The readers are one AI model, and said they
  recognised many passages, including most of the good ones. Their agreement
  is therefore worth less than the figure suggests.
- Some readers' "good" scores in the Torah may have been held down, and in the New
  Testament pushed up, by knowing the passages.
- The Septuagint differs from the Hebrew more than a Greek New Testament would be
  expected to differ from a Semitic source closely rendered. That may give the
  Torah more false cases. Septuagint influence on the Syriac Torah would also do
  so.
- Only the Torah was read, not Joshua-Kings or the prophets, which the script
  also ran. The Greek is one printed text on each side.
- That Wisdom and the others were made from Greek is the usual account, not
  tested here.
- About one word in eight of the Syriac Old Testament is not in the New Testament
  word list, and was matched by its letters only.

## Sources

- Syriac Old Testament: ETCBC Peshitta (after the Leiden edition), W. Th. van
  Peursen and others, github.com/ETCBC/peshitta, commit 9850f5a. Its text is
  stated to be CC BY-NC 4.0.
- Greek Old Testament: Rahlfs 1935, github.com/CenterBLC/LXX, commit 9cc8630,
  stated to be CC BY-NC 4.0; from the CATSS text.
- Neither text is kept in the repo; only single words are quoted.
- Scripts: `scripts/nt-ot-control.pl`, `scripts/nt-lookalikes.c`.
