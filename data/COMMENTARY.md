# Haqor commentary

`data/commentary/` holds Haqor's own commentary: notes every reader sees
beside the commentary they write themselves. The reader's own notes live in
their `progress.db` and sync between their devices; these are built into the
runtime `haqor.db` (`commentary` table) and change only with a release.

A note can be on passages and on any other element the app shows: a word, a
person or place, a prophecy, a find, a doctrine, a quotation, a timeline
event, a reference card. The app shows it on each of them, and the reader can
add it to a study or link their own notes to it, but not change it.

## A note

One file per note, named by its id (`<id>.json`, lower-case letters, digits
and hyphens), in the app's own commentary shape:

```json
{
  "id": "gen-2-15-set-down",
  "anchors": [
    {"book": 0, "chapter": 2, "verse": 15},
    {"book": 3, "chapter": 3, "verse": 7, "endVerse": 8}
  ],
  "refs": [
    {"kind": "word", "id": "hebrew:root:נוח", "label": "נוח",
     "detail": "come to rest; (hiphil) set down",
     "data": {"root": "נוח", "surface": "וַיַּנִּחֵהוּ", "language": "hebrew"}},
    {"kind": "name", "id": "2199", "label": "Noah",
     "data": {"record": 2199, "nameKind": "person"}}
  ],
  "text": "Markdown.",
  "created": "2026-11-29",
  "updated": "2026-11-29"
}
```

- `anchors`: passages, by the app's 0-based book index in Tanakh order
  (Genesis 0, Psalms 26, Matthew 39), with `endChapter`/`endVerse` for a
  range, `wholeChapter` for a chapter, and `startWord`/`endWord` (lexical
  positions) for a phrase. Every verse named must exist.
- `refs`: other elements, as the app's `ElementRef` (`lib/src/element_ref.dart`
  in the app): `kind`, `id`, `label`, and the `detail` and `data` the kind
  needs. A word is `<language>:root:<root>` or `<language>:form:<letters>`
  with `data.surface` (and `data.root` for a root); a name is its record id
  (`name_entity.entity_id`) with `data.record`, and its label must be the
  record's name, which catches an id a rebuild has moved.
- A note is on at least one passage or element, and has text.

`cargo run -p haqor-cli -- db gen-commentary` rebuilds the table in
`data/haqor.db` after checking every note; `db gen-runtime` builds it too.
