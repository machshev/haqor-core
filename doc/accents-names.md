# Do the names of the signs fit Haïk-Vantoura's ornaments?

Protocol fixed 2026-12-27, before any judge had been asked. Results go in
[accents-names/results.md](accents-names/results.md). Any later change must be
dated and say what had been seen.

## The question

Haïk-Vantoura gave each sign above the words a short figure of notes
([accents-ornaments](accents-ornaments.md)). She says she worked from the signs'
shapes and by trial, then found that their names fitted "without a single
contradiction", and takes this as proof. But she knew the answers when she judged
the fit. Would someone who does not know them pair the names with the same
figures?

**What it cannot show.** A pass would show that names and figures go together,
not that either is ancient or that the signs were notes. She knew the names, so
they may have guided her unawares. Several names describe the *shape* of the
sign (cluster, horns, chain), and she worked from the shapes, so names and
figures could agree through the shapes alone. The third set tests that link.

## Method

Twelve signs: pashta, geresh, zaqef, revia, pazer, zarqa, segolta, telisha,
qarne para, shalshelet, oleh, iluy. The second of each pair (gershayim, zaqef
gadol, telisha gedola) is left out: "double" and "great" would give the pairing
away. The twelve figures are described in words, as steps from a held note.

Judges rate how well each of the 12 descriptions suits each of the 12 figures,
from 0 to 10. They are fresh language-model sessions, told nothing of the source,
of Hebrew or of each other, and told not to look anything up. Items come in a
different order for each. Three judges rate each set:

- **N1, plain names:** the everyday meaning of each name.
- **N2, her glosses:** the meanings she prints on p. 98 (qarne para, which she
  does not list there, as in N1).
- **N3, shapes:** a description of each written sign, no names.

Each judge is asked at the end whether they recognised where the items come from.
Any who name cantillation are reported, and the result given without them too.

## Score

The ratings of a set's judges are averaged. The score is the sum of the ratings
for her twelve pairings. It is compared with 1,000,000 random pairings of the
same twelve with the same twelve; p is the share scoring at least as high. Also
given: how far her pairing lies from the average pairing (0%) to the best
possible one (100%).

| Verdict | Rule |
|---|---|
| Supported | p under 1%, and still under 5% without oleh and iluy |
| Weak | p under 5% |
| Not supported | anything else |

Oleh ("going up") and iluy ("raising up") name their direction outright, so a
pass resting on them alone would say little about the other ten.

N1 decides. N2 shows what her own wording adds, and N3 whether shapes do as well.

**Limits.** Language models share habits, so three judges are not three
independent people. They may have met her book. Twelve items can show a strong fit
but not a slight one.

## Change, 2026-12-27, before any rating was scored or read

The first nine judges were helpers started from within this project. One reported
that its starting context named Haïk-Vantoura's ornaments and the question of the
names, so none of the nine was blind. All are void and none has been scored. They
are replaced by nine fresh sessions of `claude -p`, started in an empty folder
with no tools, settings or project context. A first question, unrelated to the
ratings, checks that nothing about the project reaches them. Questions, orders
and rules are unchanged.

## Running it

    perl scripts/accent-names.pl --prompt N1 1   # one judge's question
    perl scripts/accent-names.pl                 # scores ratings/*.json
