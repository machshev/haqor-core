# Old Syriac gospels

Transcriptions of the Old Syriac gospels, the Syriac text older than the
Peshitta, from the printed editions. Nothing imports them into the databases.

- `sinaitic.tsv`: Matthew 27 in the Sinaitic palimpsest, from Lewis, corrected by eye.
- `burkitt.tsv`: all four gospels from Burkitt, read by machine from the page images.
- `sinaitic-from-notes.tsv`: 1,333 verses where the Sinaitic differs from the text of `burkitt.tsv`,
  rebuilt from its footnotes by machine (`sinaitic-prompt.txt`). Eight were spot-checked against their notes.
  It leaves out 30 verses missing in the Sinaitic and 38 whose notes were unclear.

## Sources

- Sinaitic palimpsest: Agnes Smith Lewis, *The Old Syriac Gospels or
  Evangelion da-Mepharreshe* (London, 1910).
- Cross-check: F. C. Burkitt, *Evangelion da-Mepharreshe* (Cambridge, 1904),
  who prints the Sinaitic where the Curetonian is missing, Matthew 27 among
  those places.

Both are out of copyright. The scans and their text layers are local
reference copies (`src_texts/ReferenceScans/`, fetched by
`scripts/fetch-reference-scans.sh`); no machine-readable Old Syriac text was
found under an open licence.

## `burkitt.tsv`

3,530 rows: the reference, the text (consonants only), the Sinaitic readings in the
footnotes, and the page of the scan (printed page + 24). `?` marks a doubtful word, `…` a gap.
The text is the Curetonian where it survives and otherwise the Sinaitic. Where the
manuscripts put verses in another order, so does the file. Three verses have two rows.
Only footnotes naming S were copied. Curetonian and Aphrahat readings were left out, and
so were the brackets for words Burkitt supplied.

Made by `transcribe.sh` (one reading of each page image by `claude-opus-5-6`, told
that the text is not the Peshitta), then `burkitt.pl`, which works out the chapters. How good it is:

- **Matthew 27:** 811 of 821 words (98.8%) as in the corrected `sinaitic.tsv`. Some of the rest
  are differences between the two editions (`check-matthew27.pl`).
- **The scan's own text layer**, never shown to the reader, has 88.7% of the words of four letters or
  more on the same page. The next page has 20.7% of them by chance (`check-layer.pl`).
- **Known fault:** a doubled nun was sometimes copied as one, as in ܬܚܙܘܢܢܝ. Cases the text
  layer showed were put right. It has not been checked by eye throughout: look at the page before
  resting anything on one word.

## `sinaitic.tsv`

One verse a line: the reference, the words (consonants only, as the edition
prints them), and the words of that verse whose reading is doubtful. `…`
stands for a gap in the manuscript. Lewis's brackets for letters she could
not read with certainty are not recorded.

## How it was made

1. `scripts/old-syriac/merge.pl` aligns three text layers of Lewis's edition
   (three scans, recognised separately) page by page and line by line, votes
   on each word, and checks the result against Burkitt's print and SEDRA's
   word forms. The Peshitta supplies verse numbers only, never a reading.
   Each word gets a class: A (layers and Burkitt agree), B (layers agree on a
   known form, or Burkitt settles it), C (doubtful).
2. Every page is then read from the scan against that draft.
3. Where the reading from the page and a class A word disagree, the line is
   read again enlarged.

`scripts/old-syriac/score.pl` measures a draft against a corrected text. For
Matthew 27 (821 words): 732 class A and B words agreed with the corrected
text and 8 did not; the other 81 words had to be read from the page. Of the
8, two were mistakes in the first reading of the page that the layers had
right (27:51), so neither the layers nor a single reading is enough alone.

The scripts need Perl. The line ranges of each page in each layer are found
by hand from the page headings.
