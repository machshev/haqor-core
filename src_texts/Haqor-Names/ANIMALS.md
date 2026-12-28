# The animals of scripture

`animals.json` gives a record to every animal the Bible names, and says which
words name it. TIPNR has only Leviathan and Behemoth, which are described in
`data/person_overrides.json`; the rest are Haqor's own. The app lists them in
the Bible encyclopedia, and on the sheet of each word naming one.

Run `db gen-names` after an edit. Each animal has:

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
  - `except` leaves out verses where the word is not the animal, and `only`
    takes no others. Verses are numbered as in the Hebrew.
- `note`: doubts and exclusions, for whoever edits the file.

One record holds an animal's male, female and young. A figure drawn from the
animal (the Lion of the tribe of Judah) still names it. A word already naming a
person or a place keeps that name.

The build fails on a word found nowhere, a verse without the word, a key taken
by another record, and a word two animals claim.
