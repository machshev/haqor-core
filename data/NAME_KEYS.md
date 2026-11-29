# Haqor's keys of people and places

Every person, place or other thing the text names is known in Haqor by a key
of its own, made from the words of the text: the name, as the text writes it,
and the verse that first names it.

- `no7a@Gen.5.29` is Noah: נֹחַ written as the Haqor lexicon writes a word's
  id (`haqor_core::haqor_lexicon::word_id`), every letter and point of it,
  then the verse.
- `ihsous@Mat.1.1` is Jesus: a name the New Testament alone gives is written
  in its Greek letters, plainly (Beta Code's letters, with no accents or
  breathings).
- `a-wife-of-lot@Gen.19.15`: a record with no name of its own is written by
  its English description.
- `3eazareyaahww@2Ch.23.1a` and `…1b`: two records that would have one key
  each take a letter after the verse.

Everything Haqor keeps outside the database names a record by its key: the
overrides of people and places, the journeys, events and sequences, the
finds, the lexicon's name entries (`people`), the commentary's name refs and
`haqor:/name/<key>` links, and a reader's studies and share links in the app.
The database keeps it in `name_entity.key`. `name_entity.entity_id` is the
build's own number, which may change with any build: nothing outside the
database may keep it.

## Kept, not recomputed

`name_keys.json` gives the key of every one of TIPNR's records, by TIPNR's own
key. A key is made once, when TIPNR first has the record, and kept from then
on: a later edition of TIPNR that renumbers its records, renames one, or
changes its first verse changes at most a line here, and no reference to the
person.

The build fails on a TIPNR record with no key, and on a key whose TIPNR record
is gone:

- For new records, run `haqor db name-keys`, which gives each a key and keeps
  every key already given. A new record whose key is taken is given the next
  free letter.
- For a record TIPNR has renamed, move its key to TIPNR's new key by hand, so
  the person keeps it.
- For a record TIPNR has dropped, remove its line, and anything naming it.

Records Haqor adds itself (a place split off TIPNR's in
`place_overrides.json`, a place it adds, a name the reviewed names add) are
given their key where they are made, in the same form.
