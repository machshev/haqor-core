# The animals, false gods and Elohim of scripture

`animals.json` gives a record to every animal the Bible names, and says which
words name it. `false_gods.json` does the same for the false gods and idols with
no name of their own (the queen of heaven, the golden calf, the host of
heaven), and has one record, Idols, for the common words. Those with a name are
TIPNR's, described in `data/person_overrides.json`, and `named_words.json` tags
the other words for them (see `NAMED_WORDS.md`).

`elohim.json` and `angels.json` have one record each, for the standalone word
אֱלֹהִים, "mighty ones". It is no name of Yahweh by itself. `angels.json` has the
places where Scripture shows that angels are meant, with Genesis 1-3 and
a few more by the project's own reading (see its `note`); `elohim.json` has the set phrases ("the house of the
Elohim") and the places the passage leaves open. The word stays Yahweh's where
the passage says so or is a prayer to him, beside his name outside Genesis 2-3,
and in "my God", "your God" and the like.

The files have the one layout. TIPNR has only Leviathan and Behemoth, which are described in
`data/person_overrides.json`; the rest are Haqor's own. The app lists them in
the Bible encyclopedia, and on the sheet of each word naming one.

Run `db gen-names` after an edit. Each record has:

- `key`: Haqor's key (see `data/NAME_KEYS.md`): its `form` and the first verse
  it is tagged in when the record is made. It is kept from then on.
- `form`: its chief word, pointed, or a Greek lemma where only the New
  Testament names it.
- `name`, `description` and `summary`, as in `data/PERSON_OVERRIDES.md`. Where
  the species is not known the description says so.
- `words`: every word naming it.
  - `heb:<word>|<gloss>` is a Hebrew or Aramaic word in one of its senses, as
    `src_texts/STEPBible-Data/senses.tsv` has them: אַיִל the ram, apart from
    the leader and the pilaster.
  - `grc:<lemma>` is a word of the Greek New Testament, and `syr:<id>` a SEDRA
    lexeme of the Peshitta's.
  - `cons:<consonants>` is every Old Testament word written just so, prefixes
    and suffixes too, final letters plain (`cons:אלהיהמ`, "their god"). It
    needs `only`. The word for "god", אֱלֹהִים, is reached by this alone.
  - `except` leaves out verses where the word is not the record's, and `only`
    takes no others. Verses are numbered as in the Hebrew. `1Ki.11.33#6` is
    one word of a verse, by its place in it counted from 1.
- `note`: doubts and exclusions, for whoever edits the file.

One record holds an animal's male, female and young. A figure drawn from the
animal (the Lion of the tribe of Judah) still names it. A word already naming a
person, a place or a god is no animal's: the golden calf is the idol.

The build fails on a word found nowhere, a verse without the word, a key taken
by another record, and a word two records claim. TIPNR has nearly every singular
אֱלֹהִים as Yahweh, so a word tagged as him may be taken where `only` gives its
verse.
