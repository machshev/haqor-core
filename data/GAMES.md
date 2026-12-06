# Games

`games/` holds Haqor's games: a Bible quiz, the guessing game "who am
I?" (or "what am I?", "where am I?") and "where is it from?", each graded by
age. They are Haqor's own, written from the text; `db gen-games` (or `db
gen-runtime`) builds them into `haqor.db`, and the app plays them alone or
with teams keeping score.

## Reading

Every answer is backed by the verses that give it, and the questions follow
the Bible's own teaching as Haqor reads it everywhere else (see
`APOLOGETICS.md`): God is one, the Father; Jesus is his Son, born of Mary,
a man of our nature who did no sin; the holy spirit is God's power; the dead
sleep in the dust until the resurrection at Christ's return; the hope is the
kingdom of God on the earth, promised to Abraham and David; the devil and
satan are sin and adversaries, not a fallen angel; baptism is the immersion
of a believer. A question never assumes otherwise, even in passing ("went
to heaven when he died", "the devil tempted Eve", "God the Son").

Write as the text does: Jesus was put on a stake, not crucified, and on the
stake (`σταυρός`), not a cross; `כפר` is covering, never atonement; the divine
name in English is Yahweh, where a question names it at all. Creation is in
six days and the flood covered the whole earth. Ask only what the text says:
not tradition (three wise men, an apple, Mary Magdalene a sinful woman) and
not what Josephus or the rabbis add.

## Grades

`games.json` lists the grades, youngest first, and the categories. The
grades:

- `little` (4–7): the best-known stories, short questions, plain words.
  Answers a child hears in Sunday school: Noah's ark, David and Goliath.
- `junior` (8–11): the main people and events of each book, and the first
  steps of the teaching.
- `teen` (12–15): the story in its order and detail, the reasons behind it,
  and the teaching with its key verses.
- `adult` (16+): detail, connections across the Bible (type and fulfilment,
  quotation), and the teaching from the harder passages.

## References

Passages are written in STEP Bible's book abbreviations in the English
Bible's numbering (`Gen.3.15`, `1Sa.17.49`, `Mic.5.2`), as in
`prophecies.json`; the build renumbers the OT onto the Hebrew text. A
passage is a verse or a run of verses (`Gen.6.14-16`, `Isa.52.13-53.12`).
Cite the verse that settles the answer, not the chapter it is in.

## Files

Each grade has a file named by its id (`little.json`, …) with two lists.

`quiz`: multiple-choice questions, each with

- `id`, unique across all the files (`little-noah-boat`);
- `category`, one of `games.json`'s;
- `question`, a sentence ending in `?`;
- `answer`, short (a name, a number, a few words);
- `wrong`, two or more wrong answers of the same sort as the answer (three is
  usual), plausible but plainly wrong from the text;
- `refs`, the verses that give the answer;
- `note`, optional: a sentence shown after the answer, adding what the verses
  show.

`riddles`: "who/what/where am I?", each with

- `id` and `category`, as for the quiz;
- `kind`: `person` (who am I?), `thing` (what am I? — an object, an animal, an
  event) or `place` (where am I?);
- `answer`;
- `clues`, three or more, each `{ "text", "refs" }`, spoken by the answer in
  the first person ("I built a very big boat."), hardest first and easiest
  last: a player who guesses on an early clue scores more;
- `wrong`, optional: wrong answers to choose between when guessing. Without
  it, the app takes them from the grade's other riddles of the same kind;
- `note`, optional, shown with the answer.

`verses`, optional: well-known verses for "where is it from?", each a
reference to one verse or two (`"Jhn.3.16"`, `"Gen.1.1-2"`). The verse is
shown without its reference and the player names the book; harder games go
on to the chapter, and then the verse, chosen from their numbers. A grade without
them plays verses from anywhere in the Bible, as any grade can choose to.
Choose verses a player of the grade could know, and none that teach against
the reading above.

## Review

`db gen-games --show [--grade little]` prints every question, riddle and verse
with the English of its verses, to check each answer against the text.
