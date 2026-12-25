# The strongest case for Semitic originals and Peshitta preservation

25 December 2026. This advocacy review asks how far the hypothesis can
be carried across all 27 books. The strongest defensible case combines
early testimony for particular books, Greek style consistent with
translation in others, and demonstrable survival of old readings in
Syriac. **No single chain of evidence yet connects all three for one
complete book.** The [earlier book assessments](../README.md) remain
available for the case against.

## What the historical claim predicts

[Papias in Eusebius 3.39.16](https://www.newadvent.org/fathers/250103.htm)
describes Matthew arranging oracles in Hebrew and multiple interpretations.
[Irenaeus in 5.8.2](https://www.newadvent.org/fathers/250105.htm) explicitly
speaks of a Gospel published among Hebrews in their language. That strengthens
the case for a written antecedent. They need not be independent, the referent
of the oracles remains uncertain and neither identifies our Syriac text.

[Clement in 6.14.2](https://www.newadvent.org/fathers/250106.htm) offers a
specific explanation for polished Greek in Hebrews. He attributes it to
Luke translating a Hebrew letter and points to Acts. That claim deserves
a direct test even though the Greek looks literary. Against 20 other
NT books of at least 1,000 words, Acts ranks fourth nearest to Hebrews,
fourth after masking Greek OT five-word matches and fifth comparing
500-word blocks. Luke ranks seventh, sixth and eleventh. Looking the
other way, Hebrews ranks third for Acts on the first two tests. The
[predicted top three](clement-plan.md) fails in the specified direction.
Luke ranks first for Acts throughout. The Corinthians pair also drops to
fifth in blocks, warning against treating this as disproof. [Full rankings](clement.tsv).

## Greek style across the NT

The [frozen test](register-plan.md) measures 25 common Greek words. A
positive margin is a smaller distance to the translated group. The
margin has no probability interpretation. All 12 training books classified
on the expected side with each book removed in turn. Both versions of
Daniel 2–7 did so with or without chapter 3. The two renderings share
source material. The selection includes Hebrew and additions.

| Book | Full margin | Lowest after dropping any one feature | Joint mask | Positive 500-word blocks |
|---|---:|---:|---:|---:|
| Mark | +.03507 | +.02069 | +.00635 | 19/22 |
| Colossians | +.04167 | +.01838 | +.01030 | 3/3 |
| 1 John | +.07387 | +.05939 | +.05977 | 4/4 |
| Revelation | +.12888 | +.10038 | +.08341 | 19/19 |
| Polycarp to the Philippians | +.02266 | −.00059 | −.00019 | 2/2 |

These four NT books passed the original rule across both halves, without
καί and after masking Greek OT five-word runs. [Scores](register.tsv).
The [follow-up](register-followup.md) tests repetition within a book
and parallels to other NT books (four words), then Greek OT matches
(three words). Joint masking excludes the union of the three sets of
positions in the original text. All four stay positive. Mark falls to
+.00078 under the OT mask alone. Colossians survives removing parallels
to Ephesians and others, while Ephesians itself changes sign. 1 John
survives removing its own repeated phrases. [All checks](register-check.tsv).

**The remaining books under the original rules**

- Closer to the composition group throughout, Matthew, Luke, Acts,
  Romans, 1–2 Corinthians, Galatians, Philippians, 2 Timothy, Hebrews
  and 1 Peter.
- Unstable, John, Ephesians, 1 Thessalonians, 1 Timothy, James and 2 Peter.
- Below the length threshold, 2 Thessalonians, Titus, Philemon, 2–3 John
  and Jude. Both short Johannine letters lean positive on the initial
  measures. Only 2 John stays positive under joint masking.

**Earlier local hypotheses** also survive a separate check. Luke 1:5–2:52
ranks first of 23 overlapping two-chapter windows (+.05103), then second
after joint masking (+.00267, 807 of 1,993 tokens left). Luke 3–24 scores
−.01878 and −.05240. This supports a distinctive opening that could
reflect a Semitic source or deliberate biblical narration. Revelation
11–13, 15 and 18 together score +.14269 against +.12293 elsewhere,
+.10306 against +.07768 after joint masking. The resemblance extends
well beyond the proposed sections. [All 260 chapters and windows](register-sections.tsv).

### Limits on the inference

- Job and Proverbs score negative despite translation. Ecclesiastes and
  Sirach score positive. Free rendering can defeat the screen. The Greek
  comparison group includes highly literary writing such as
  [4 Maccabees](https://ccat.sas.upenn.edu/nets/edition/23-4makk-nets.pdf).
- Of 15 additional early Christian texts only Polycarp to the Philippians
  scores positive in full. Its sensitivity shows why short letters need
  caution. These texts are comparison material with varying dependence
  on Scripture. None supplies a clean matched control for bilingual
  apocalyptic Greek. The follow-ups were exploratory, including joint
  masking after seeing individual results.
- Stripping accents conflates forms such as εἰς and εἷς. Elision and
  spelling can affect counts. Masking removes ordinary collocations too.
  The reference profiles remain fixed. Chunks discard tails, share authors
  and may disagree with whole books because distances are nonlinear.
  Neither repeated tests nor chapters are independent votes.

## How much does this establish for the Peshitta?

1. [Old Syriac agreement](retention.md) supplies the strongest direct
   preservation result. Matthew 8:12 is a specific case. The evidence
   permits inheritance from earlier Syriac, shared Greek ancestry or both.
2. [Variant sensitivity](variant-sensitivity.md) identifies a dependence on
   Bezae in the two leading cases. Mark 1:41 is especially worth pursuing
   alongside Mark's register, but a supplied Aramaic word cannot count as
   manuscript evidence. Acts 19:10 has a real connective with two uses.
3. [Root repetition](echoes.md) singles out Philemon 20, where both languages
   have a literary claim. There is no general Syriac advantage.
4. A Greek intermediate could hide a Semitic original. The [less familiar
   controls](less-familiar.md) already withdrew the old negative weight
   from the paucity of obvious mistranslations. The headline in
   [Daniel](daniel-control.md) should be read with that correction.
   The converse also matters. A Greek intermediary weakens any claim
   that Syriac routinely bypassed Greek.
5. The historical Peshitta corpus here covers 22 books. For 2 Peter,
   2–3 John, Jude and Revelation the [later Syriac](whole-nt.md) needs
   separate treatment. Revelation gives the clearest style signal and
   cannot establish preservation by the early Peshitta.

## Reproduction and independent review

Use the repository root and Python 3.13. The folders below refer to
[Eliran Wong's Rahlfs](https://github.com/eliranwong/LXX-Rahlfs-1935/tree/933c57a22a692a0b9659f59ab5235405713c07ae),
[Tauber's MorphGNT SBLGNT](https://github.com/morphgnt/sblgnt/tree/aaed91e57c8e4a8dc9a2383e129ca5e75fe6393d)
and [Tauber and Macdonald's Open Apostolic Fathers](https://github.com/jtauber/apostolic-fathers/tree/a07f9207902d2a7a88aa3e7c8fb3671d7ef6f0ff).

```sh
out=$(mktemp -d)
python3 scripts/nt-register.py "$LXX" "$MORPH" "$FATHERS" > "$out/register.tsv"
python3 scripts/nt-register-check.py "$LXX" "$MORPH" "$FATHERS" "$out" > "$out/register-check.tsv"
for test in echoes retention variant-sensitivity
do
    python3 "scripts/nt-$test.py" > "$out/$test.tsv"
done
for file in "$out"/*.tsv
do
    cmp "$file" "doc/nt-original-language/evidence/${file##*/}" || exit 1
done
```

Three research agents explored variant sensitivity, repetition and retention.
Their preliminary methods were revised during integration. Four fresh
tool-free Claude CLI sessions requesting Opus 5.6 reviewed the register
design, the Bezae cases, the four positive books and the combined results.
They prompted the Christian controls, joint masking and the caution over
Greek bilingual composition. They saw different summaries and supplied
methodological criticism, not four independent manuscript readings.
