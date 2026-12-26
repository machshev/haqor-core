# Does the pace of the accents follow the feeling of the words?

Protocol fixed 2026-12-26, before any of the group measurements below were
run. Only the parser had been checked. Results go in
[accents-pace/results.md](accents-pace/results.md), not here. Any later
change to this page must be dated and say what had been seen.

## The question

If the accents (טעמים) carry how scripture was sung or read aloud, words of
haste might flow with few breaks and words of grief might halt more often.
This tests that idea without assuming any melody, so it stands apart from
Suzanne Haïk-Vantoura's key.

**What it cannot show.** No accent is known to be a mark of tempo. We measure
how often the text is divided, not how fast it was sung. A singer could take
an undivided line slowly. A link would show that phrasing follows feeling;
no link would leave tempo itself unknown.

## Text

- Main: the Leningrad text in `src_texts/morphhb/wlc`, with its lemmas.
- Repeat: `src_texts/morphhb/MAPM`, based on the Aleppo Codex and related
  manuscripts. The two share one tradition, so this checks copying and
  encoding, not independent evidence.
- The qere is read, not the ketiv.
- Psalms, Proverbs and Job 3:2-42:6 have their own accent system. They are
  never pooled with the other books.
- Left out: Gen 35:22, Exod 20:2-17 and Deut 5:6-21, which carry two sets of
  accents.

## Measures

A **beat** is a word, or words joined by maqqef. A **break** is a beat with
a dividing accent, a paseq (including legarmeh), or the end of the verse.
**Syllables** are full vowels; shewa and hatef vowels are not counted.
  יהוה counts as two, since the editions point it differently.

- **Flow (primary):** syllables per break. Higher means longer unbroken runs.
- **Patter (secondary):** syllables per beat.
- **Early pause (secondary):** pausal vowel forms per beat at places other
  than atnah and silluq. A form counts as pausal if it occurs at least twice
  at atnah or silluq and never with a joining accent, where the same
  consonants and parsing do occur with a joining accent.

Long verses divide differently from short ones, and books differ. So each
verse is compared with the other verses of its own book having the same
number of beats, widening by one beat at a time, up to three, until at least
five are found. The difference is the verse's **residual**. Effects are given
as a percentage of the mean flow for that accent system.

## Tests

Marker words are chosen by meaning, by Strong's number, before measuring.

- **Haste:** מהר 4116, רוץ 7323, נוס 5127, ברח 1272, חפז 2648 (verbs).
- **Grief:** בכה 1058, בכי 1065, דמעה 1832, אבל 56, אֵבֶל 60, ספד 5594,
  מספד 4553, קונן 6969, נהה 5091, נהי 5092, אנח 584, אנחה 585, אנק 602,
  אנקה 603, יגון 3015.
- **Joy:** שמח 8055, שָׂמֵחַ 8056, שמחה 8057, רנן 7442, רנה 7440, רננה 7445,
  שוש 7797, ששון 8342, גיל 1523, גיל 1524, עלז 5937, עלץ 5970, שיר 7891
  (verb; participles left out, as they are mostly lists of singers).

A verse with both grief and joy counts for neither.

| Test | Books | Prediction |
|---|---|---|
| P1 | Prose system | Haste flows more than its matched verses |
| P2 | Prose system | Grief flows less than joy |
| P3 | Psalms, Proverbs, Job | Grief flows less than joy |
| P4 | Prose system, whole passages | Laments flow less than songs of joy |

**P4 passages.** A lament is a poem the text calls קינה or נהי, or
Lamentations. A song of joy names itself a song, calls on its hearers to
sing, or says the heart exults. Songs of warning or mockery (Deut 32, Isa 5,
Isa 23:16) are left out.

- Laments: 2 Sam 1:19-27; 2 Sam 3:33-34; Jer 9:16-21 (Hebrew numbering);
  Ezek 19:1-14; 26:17-18; 27:3-9 with 27:25-36; 28:12-19; 32:2-15;
  Amos 5:1-3; Lamentations.
- Songs: Exod 15:1-18; Num 21:17-18; Judg 5:2-31; 1 Sam 2:1-10;
  2 Sam 22:2-51; Isa 12:1-6; 26:1-6; 42:10-13; Zeph 3:14-17;
  1 Chr 16:8-36.

Each passage counts once, however long. Its verses are compared by length
with all verses of the prose system, not only their own book, because
Lamentations is itself a book.

## Deciding

- P1-P3: 98.75% interval (four tests share 5%) from 10,000 resamplings of
  whole chapters, since neighbouring verses are not independent.
- **Any vocabulary control for P1-P3:** 1,000 random sets of words of the
  same kind and about the same number of verses go through the same steps.
  A result must also lie beyond the outer 5% (two-sided) of these.
- P4: shuffle the lament and song labels among the passages 100,000 times;
  two-sided p must be below 0.0125.
- A flow difference under **5%** is treated as too small to hear.

| Verdict | Rule |
|---|---|
| Supported | Predicted direction, passes interval and control (or P4's p), and at least 5% |
| Real but small | As above, but under 5% |
| Opposed | Passes, in the opposite direction |
| No audible effect | Interval wholly within ±5% |
| Unsettled | Anything else |

For P4 the interval comes from resampling passages within each group. The
secondary measures and the MAPM repeat are reported but cannot change a
verdict; a disagreement in the repeat is to be stated beside it.

**Also reported:** 2 Sam 22 beside Ps 18. The words are nearly the same
under two accent systems, which shows how far flow depends on the system
rather than the words.

## Running it

    perl scripts/accent-pace.pl --check   # parser only
    perl scripts/accent-pace.pl           # results, Leningrad
    perl scripts/accent-pace.pl --mapm    # results, second edition
