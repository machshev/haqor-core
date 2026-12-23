# Syriac quotations and two further passages in Matthew

2026-12-23. The [witness audit](witness-audit.md#next-comparison-fixed-before-opening-further-pages)
specified these comparisons. Burkitt's reports about Luke 2:14 and 19:44,
and the earlier Matthew 8:6 discussion, were already known. The direct
checks establish the wording and show how the authors used it.

## What the Syriac authors actually say

The numbers in the first column are [short-list cases](short-list.md).
The links lead to Syriac texts. Use the section numbers within each work.
The short English renderings here are my own.

| Case | Source and context | What follows |
|---|---|---|
| 8 · Luke 2:14 | [Aphrahat, Demonstration 9 §6](https://syriaccorpus.org/9#id.6) introduces the watchers praising at the birth. He places peace in heaven and glory on earth, then gives ܘܣܒܪܐ ܛܒܐ ܠܒܢܝ ܐܢܫܐ, “and good hope to human beings”. [20 §11](https://syriaccorpus.org/20#id.11) gives glory to God in heaven and the same hope phrase, skipping the peace clause. | Two attributed angelic sayings from one author. “Peace in heaven” also occurs at Luke 19:38. This is a possible source of the wording in 9 §6, though that verse places glory in the heights, not on earth. Neither supplies an exact copy of the whole Peshitta verse. |
| 8 · Luke 2:14 | [Ephrem, Nativity 23 §6](https://syriaccorpus.org/571#id..6) says the heavenly ones announced ܣܒܪܐ ܛܒܐ to humanity. The stanza plays repeatedly on hope and announcing news. | A poetic echo. It attests use of the phrase, without deciding which Greek ending the author knew. Aphrahat and Ephrem could share a liturgical tradition. |
| 14 · Luke 19:44 | [Aphrahat, 21 §18](https://syriaccorpus.org/21#id.18) explicitly introduces Jesus speaking about Jerusalem. Stone on stone is followed by ܝܘܡܐ ܕܪܒܘܬܗ, “the day of her greatness”. | The unusual noun agrees with the Curetonian against the visitation reading in Khabouris. The change to third person fits reporting speech. [2 §13](https://syriaccorpus.org/2#id.13) and [11 §12](https://syriaccorpus.org/11#id.12) share the stone image but do not test the noun. |
| 53 · Heb 8:11 | [Aphrahat, 16 §5](https://syriaccorpus.org/16#id.5) joins pouring out the spirit and prophesying to the promise about teaching one's ܒܪ ܡܕܝܢܬܗ, “fellow citizen”. [11 §11](https://syriaccorpus.org/11#id.11) has the covenant promise without that noun. | A combined prophetic citation. The distinctive wording occurs in Syriac, but the introduction does not identify Hebrews as the source. Keep the single quotation at zero weight for composition. |

The first two Luke readings confirm that more than one Syriac form circulated.
“Good hope” cannot be dated solely by its presence in the Peshitta. “Greatness”
cannot be dismissed as a peculiarity confined to the surviving Curetonian copy.
Neither establishes an unbroken line to an Aramaic original.

## Scope of the search

I screened the Syriac text of the 23 *Demonstrations* (Digital Syriac Corpus
IDs 1–23, Parisot edition) and Ephrem's *Nativity* 1–28 (IDs 549–576,
Beck edition). I compared all 60 printed Syriac verses against these works.
For a repeatable first pass, take the word links labelled `sedra` within each
numbered section, treating Nativity 22 as one block. Remove pointing, map
Syriac letters to the corresponding Hebrew consonants, fold Hebrew final
forms and split hyphens in the shortlist. Search contiguous three-word
sequences within a section. Also search shorter distinctive expressions
such as ܣܒܪܐ ܛܒܐ and ܝܘܡܐ ܕܪܒܘܬܗ and read the surrounding argument.
The shorter search matters because Ephrem changes the syntax.

Run `python3 scripts/nt-quotation-check.py DIRECTORY` from the repository
root with the saved HTML files named `syr1`, `syr2` and so on. The script
reports candidates. The classifications below require reading the context.

The three-word pass returned 21 distinct case and section combinations.
Cases 8, 14 and 53 are discussed above. The remaining matches were:

| Case | Demonstration and section | Why the shared words do not settle the case |
|---|---|---|
| 6 | 8.14, 20.9 | Calling loudly in the two Lazarus accounts gives no wording of the crucifixion cry. |
| 13 | 20.9 | The request is from the rich man to Abraham, a different story. |
| 16 | 5.13 | A common reciprocal expression in the discussion of kingdoms, without the heart reading. |
| 23 | 22.2 | The hearer is Death rather than Pilate. |
| 32 | 12.6, 12.7, 20.12, 21.9, 21.16, 21.19, 23.12 | “From the dead” does not test how the author read the disputed assurance clause. |
| 36 | 20.5 | The order to go occurs in the judgement scene. It supplies no military term. |
| 40 | 15.7 | Eating and drinking in a prophetic argument about fasting gives no day or supper reading. |

This is a search for parallels, not a catalogue of every allusion. Joining
words, clitics, different spelling, a reordered sentence or a missing link
can defeat the screen. Negative results have no evidential weight. The
Nativity hymns cover only one part of Ephrem's writings.

## Matthew outside the short list

I checked the Syriac pages and apparatus in F. C. Burkitt, *Evangelion
da-Mepharreshe* I (1904), [pp. 20–21](https://archive.org/details/cu31924092359680/page/20/mode/2up)
and [38–41](https://archive.org/details/cu31924092359680/page/38/mode/2up).
C means Curetonian, S Sinaitic. For Khabouris (K), Vaticanus (03) and
the edition apparatus see the [source key](witness-audit.md#how-to-read-the-tables).
K references are printed page and lines.

| Matthew | Witnesses | Assessment |
|---|---|---|
| 5:14 | C, S and K 009.10–11 have the light and hill city. The Syriac describes a city built on the hill where 03 has a city situated there. | Ordinary wording. No direction. |
| 5:15 | 03 μόδιον. C uses the borrowed measure, S and K 009.11–13 the native סאתא. All have lamp and stand. | Here K agrees with the native wording against the loan. [Aphrahat 1 §10](https://syriaccorpus.org/1#id.10) has the native term too, alongside bed and hiding place. That is a combined saying. [14 §37](https://syriaccorpus.org/14#id.37) alludes to the lamp under the measure beside salt. |
| 5:16 | C and S retain the link between deeds and glorifying the Father, as does K 009.14–15. CNTR marks works as an addition in 03. | A correction within 03 cannot date the Syriac line. The exhortation makes the object easy to supply. |
| 8:5 | 03 has a centurion. C names Capernaum and a centurion. S lacks the entry phrase and calls the officer a commander of a thousand. K 016.16–17 gives Capernaum and קנטרונא. | K is closer to 03 than S on rank, but C already has that rank. Greek uses a Greek title where K uses a loan ultimately from Latin. |
| 8:6 | C and S have my slave. K 016.18–19 has my lad. In 03 the word is παῖς here and again in 8:8. | K preserves the repetition. Luke 7:2 offers a prompt for calling him a slave. The difference was partly known from the earlier file. |
| 8:7 | Burkitt distinguishes Jesus in C from the implicit subject in S. K 016.19 names Jesus. The SBL apparatus records Greek forms with and without the name. | An explicit subject is easy to add. No priority. |
| 8:8 | C and S both say my lad, despite their slave in 8:6. S omits “only” in the request to speak. K 016.20–22 retains the limiting word and lad. | [Aphrahat 1 §17](https://syriaccorpus.org/1#id.17) has the request and lad but calls the petitioner a royal servant. The following “his lad was healed” makes ܥܒܕ ܡܠܟܐ a description of the petitioner. The title recalls John 4:46. The combination suggests harmonisation but cannot decide the officer’s rank. |
| 8:9 | C has being under authority and having it. S stresses having authority. K 016.22–26 and 03 speak of being under authority with soldiers subordinate. All preserve go, come, do. | The command sequence is natural in either language. The relation to authority varies, consistent with explanation or compression. |
| 8:10 | C and S both say house of Israel. K 016.26–28 has Israel. The edition apparatus distinguishes “in no one” from “not even in Israel”. | Comparing the force of the negatives matters more than counting shared words. Neither the expanded house idiom nor the agreement fixes the route. |

The native measure in 5:15 is compatible with all three routes and
receives no directional weight. In 8:6 and 8:8 K repeats
the same term where both older witnesses vary it. That is weak evidence of convergence
on Greek repetition, but a Syriac editor could also regularise the same
person's description. These nine verses cannot decide Matthew as a whole.
