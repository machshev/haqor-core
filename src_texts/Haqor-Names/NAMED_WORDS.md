# Further words naming a record

`named_words.json` tags words with a person, place or other thing Haqor has a
record of already, where TIPNR's own tagging does not: another name (Beelzebul
for Baal-zebub), or a common word where the passage settles what it names
("the mountain" of Exodus 19, which is Sinai).

Run `db gen-names` after an edit, and `db gen-greek` too after taking a `grc:`
word away. Each entry has the record's `key` and `name`, checked against it;
its `words`, written as in `RECORDS.md`; and a `note` of why they name it.

`unnamed` lists words TIPNR tags as Yahweh which name no one, each with a
`note`: "a god to Pharaoh" (Exodus 7:1, Moses), "what god is there".

The build fails on a word that names something else already. Take that name
away first, by the `retags` of `data/person_overrides.json` or the `splits` of
`data/place_overrides.json`.
