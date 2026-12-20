# Old Syriac gospels

A transcription in progress of the Old Syriac gospels, the Syriac text older
than the Peshitta, from the printed editions. So far one chapter of one
witness: Matthew 27 in the Sinaitic palimpsest (`sinaitic.tsv`). It is a
pilot, read once and not yet checked by a second reader, and nothing imports
it into the databases.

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
