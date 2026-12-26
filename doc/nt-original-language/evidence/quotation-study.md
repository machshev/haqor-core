# NT–LXX quotation screen

## Frozen plan

Before inspecting the output, the test was fixed as an exact normalized Greek
four-word screen. Accents, breathing marks and final sigma are removed. Runs
must stay within one NT verse and one LXX verse. Runs occurring in more than 12
LXX verses are excluded as ordinary formulae. Every remaining hit is reported,
with the aligned Hebrew surface words from MACULA-LXX. The screen is a candidate
generator, not a quotation classifier. A strong candidate requires a coherent
contextual quotation, a distinctive Greek form, and a directional comparison
with the Hebrew and Peshitta. One quotation is not treated as evidence for the
composition language of its NT book.

## Run

```
python3 scripts/nt-quotation-study.py /tmp/sabbath-morph src_texts/MACULA-LXX doc/nt-original-language/evidence/quotation-screen.tsv
```

The checked-in script is reproducible against the local MorphGNT and aligned
MACULA-LXX snapshots. It prints the 40 rarest hits and writes the full TSV.

The run on the checked-in snapshots found 27 NT files, 22,933 LXX verses,
270,957 indexed four-grams and 2,581 retained hits. This is a broad screen, not
2,581 independent quotations. Luke contributes 653 hits and Acts 484, while
shorter books contribute few. Repeated Psalm and prophetic wording creates many
overlapping rows.

## Close review of the strongest hits

| NT | LXX | Greek span | Hebrew alignment | assessment |
|---|---|---|---|---|
| 2 Cor 6:2 | Isa 49:8 | καιρω δεκτω ... ημερα σωτηριας | עת רצון ... ביום ישועה | A clear extended citation. It follows the LXX's “acceptable time” and “day of salvation”. This is evidence that the Greek text used the Greek Bible for this citation. It does not decide the language of 2 Corinthians outside the quotation. |
| Heb 1:5 | Ps 2:7 | υιος μου ει συ εγω σημερον γεγεννηκα σε | בן ... ילד | A direct LXX-shaped citation. The Syriac follows the same inherited wording. It is strong evidence for a Greek-scriptural source at this point. |
| Heb 1:9 | Ps 45:8 | ηγαπησας δικαιοσυνην και εμισησας ανομιαν | אהב צדק ושנא רשע | The four-word runs continue across the complete clause. The alignment is close to the LXX and the Peshitta's wording is a translation of that inherited citation. |
| 1 Pet 2:7 | Ps 118:22 | εγενηθη εις κεφαλην γωνιας | היה לראש פנה | The Greek is the conventional LXX form. A Semitic author could quote a Greek liturgical text, so this is source evidence rather than composition-language evidence. |
| Heb 8:11 | Jer 31:34 | πολιτην αυτου ... γνωσονται | Hebrew has “his neighbour” | The distinctive Greek *politēs* is carried by the Syriac as “son of his city” in the checked Peshitta. This is a particularly useful preservation case, but it points to a Greek choice already present in the source quotation. |

The review therefore supplies a positive result for Greek-scriptural contact and a
small preservation result for the Peshitta. It does not support the stronger claim
that all NT books were first composed in a Semitic language. The strongest
Semitic-friendly interpretation is that Semitic authors could quote a Greek
scriptural form while composing speeches, sayings or surrounding prose in a
Semitic setting. That remains a possibility, not a result of this screen.

## Interpretation rules

An exact Greek/LXX run is expected when a Greek author quotes the Greek Bible,
and it can also arise when a Semitic author or translator works from a Greek
Bible. Therefore the screen tests the source used for a quotation, not directly
the language in which the NT book was composed. Hebrew alignment identifies
whether the same span is close to the Hebrew, while the Peshitta must be checked
from its actual Syriac wording for each promising case. Existing close checks
include Acts 15:16–18 (Amos), Hebrews 12:15 (Deuteronomy), 1 Peter 4:18
(Proverbs), and Matthew's mixed quotation set. Those checks remain mixed and
do not form a book-wide positive result.

## Limits

The screen has no apparatus for LXX textual variants, does not include
non-contiguous quotations or reordered syntax, and cannot tell whether an NT
author translated a Hebrew text into Greek. MACULA's tokenization and MorphGNT's
edition are fixed inputs. A negative result has no weight. The Aramaic/Peshitta
side requires manual lexical alignment, so this first pass reports Hebrew spans
for targeted review rather than manufacturing Syriac evidence.
