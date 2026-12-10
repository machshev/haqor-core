# Games

`games/` holds Haqor's games: a Bible quiz, the guessing game "who am
I?" (or "what am I?", "where am I?"), "where is it from?", "put it in order",
"where in the land?", "promise and fulfilment", "finish the verse", "who was
whose?" and "who said it?", each graded by age. They are Haqor's own, written from the text; `db gen-games` (or `db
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
name in English is Yahweh, where a question names it at all; the
assembly of believers is the ecclesia, never the church. No wrong answer
states a false teaching either (a trinity, an immortal soul, heaven at
death): take wrong answers from the text instead.

Write in plain modern English, in the app's own wording, not the KJV's
(stairway, acacia wood, bronze serpent; Hebrew forms of Old Testament
names: Enosh, Jonah, Elijah). A question asks one thing; an answer is
short and of the same form as its wrong answers. British spelling, except
inside a quote. Creation is in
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

`events`, optional: the grade's events for "put it in order", **in the order
they happened** (not the order of the books: Job, Chronicles and the prophets
fall where their events do). Each is an `id`, a short `text` ("Noah builds
the ark", "Saul is made king") and its `refs`. The game draws a few and asks
for them in order, so any two events of the list must be in a certain order
from the text: leave out an event whose place is unsure (Job's life) and
events too close to tell apart (two things of one day). A grade with events
has at least eight.

`places`, optional: places for "where in the land?", each with an `id`, a
`question` ("Where was Jesus born?"), the `answer` as shown ("Bethlehem"),
the `place` (a place record's key in `haqor.db`, `bbeeyt-lae7aem@Gen.35.16`,
whose first location is where the answer is drawn) and `refs`; `wrong` and
`note` as for the quiz. The youngest choose from names, taking `wrong` or
the grade's other answers; the others tap the map. Choose places whose site
is known. A grade with places has at least four.

`family`, optional: "who was whose?", each with an `id`, a `person` ("Isaac"),
a `relation` (`father`, `mother`, `son`, `daughter`, `wife`, `husband`,
`brother`, `sister`, `grandfather`, `grandmother`, `grandson`,
`granddaughter`, `uncle`, `nephew`, `cousin` and the in-laws:
`father-in-law`, …), the `answer`, `wrong` (two or more), `refs` and an
optional `note`. The question is "Who was Isaac's father?", so the answer is
the one person the text gives.

`sayings`, optional: "who said it?", each with an `id`, a `category`, the
`quote` (a phrase or a sentence, as the app's English gives it, without the
speaker's name), the `speaker`, `wrong` (two or more), `refs` (the verse it
is said in) and an optional `note`.

"Promise and fulfilment" plays the curated prophecies (`prophecies.json`)
and "finish the verse" the grades' `verses`; neither needs a list here.

## Review

`db gen-games --show [--grade little]` prints every question, riddle and verse
with the English of its verses, to check each answer against the text.

## Chapter questions

`games/chapters/` holds quiz questions on one chapter at a time, for a reader
who has just read it: the reader's menu offers the chapter's quiz, and the
games' "Chapter quiz" plays any chapter that has questions. They follow the
reading and style above, and are graded by age like the rest; a chapter's
questions for the youngest ask what a child takes from it (who wrote it, who
is greeted, what Abraham believed), an adult's its argument and its
quotations.

Each chapter is a file `chapters/<book>/<chapter>.json` (`chapters/Rom/3.json`)
with the book's abbreviation (`"book": "Rom"`), the `chapter` and its
`questions`, the youngest grade's first and each grade's in the chapter's
order. A question has

- `id`, kebab case, unique across every chapter, beginning with the book and
  chapter and the grade (`rom3-junior-all-sinned`);
- `grade`, one of `games.json`'s;
- `status`: `draft` until the user has signed it off, then `reviewed`, with
  the day in `reviewed` (`YYYY-MM-DD`) straight after it;
- `created` and `updated`, the days it was written and last changed; an
  `updated` later than `reviewed` means it has changed since sign-off;
- `question`, `answer`, `wrong` (two or more, three usual) and an optional
  `note`, as for the quiz;
- `refs`, the verses that give the answer: at least one in the chapter
  itself; others (an Old Testament verse it quotes) may follow. A reference
  is a verse or a run of verses in one chapter (`Rom.3.23`, `Rom.3.21-26`),
  numbered as the reader numbers the text: the Hebrew Bible's numbering in the
  Old Testament (`Psa.51.6`, not the English Bible's 51:4), as the lexicon's
  references are.

Only signed-off questions unchanged since are played; drafts are seen only on
the review page. `db gen-games` checks them with the rest (`--show` prints
them with their verses' English) and builds them into `chapter_question`.

### Reviewing in the app

The app's **Question review** page (reader menu, in admin mode) lists the
chapter questions by book, chapter and grade, marks each signed off, draft or
changed since sign-off, and shows a question as it is played with the text
of its verses. On the desktop it reads this directory (found beside the app's
checkout, or named by `HAQOR_GAMES_DIR=$HOME/base/haqor-core/data/games`),
edits a question's text and signs it off: **Sign off** sets `status` to
`reviewed` and `reviewed` to the day and saves at once; **Withdraw sign-off**
puts it back to `draft`; saving an edit moves `updated` to the day. A save is
checked first (every chapter file, ids, grades, references) and nothing is
written if it fails. Files are written in the layout `jq .` writes.

On a phone the page reads the bundled `haqor.db` and offers **Approve** for a
question needing no edit, or a review note on it. These sync with progress,
and `cargo run -p haqor-admin -- review-questions` opens the synced queue in
the terminal (`c` copies an item for an LLM session, `s` handles selected
items). An approval signs off the question in its file only if it still
matches the version approved on the phone.
