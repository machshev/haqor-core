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
  "title": "Yahweh Elohim \"Noah'ed\" the Adam",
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

- `title`: the note's heading, shown above its text and wherever the
  note is listed, as in a study's outline. One line, no links (the text
  links what the note is on), no closing stop; italics may mark a word
  (`Serve and keep *her*: the ground, not the garden`). The text goes on
  from it and does not repeat it.
- `anchors`: passages, by the app's 0-based book index in Tanakh order
  (Genesis 0, Psalms 26, Matthew 39), with `endChapter`/`endVerse` for a
  range, `wholeChapter` for a chapter, and `startWord`/`endWord` (lexical
  positions) for a phrase. Every verse named must exist.
- `refs`: other elements, as the app's `ElementRef` (`lib/src/element_ref.dart`
  in the app): `kind`, `id`, `label`, and the `detail` and `data` the kind
  needs. A word is `<language>:root:<root>` or `<language>:form:<letters>`
  with `data.surface` (and `data.root` for a root); a name is its record's Haqor key
  (`no7a@Gen.5.29`; see `NAME_KEYS.md`) with the same `data.record`, and its
  label must be the record's name, which catches a ref to the wrong one of
  a name. A text links one as `haqor:/name/<key>`.
- An idiom (one of the OT idioms in `doc/lexicon/ot-idioms.tsv`) is the key
  of its expression: lower case, apostrophes dropped, words joined by
  hyphens (`one’s nose burns` is `ones-nose-burns`). A text links one as
  `haqor:/idiom/ones-nose-burns?l=one%E2%80%99s%20nose%20burns`.
- A walkthrough (the app's 3D models, `lib/src/walkthrough/walk_refs.dart`)
  is `walkthrough` with the model's id (`tabernacle`), a station by its
  title as a slug (`tabernacle@the-ark`), or a view of one's own
  (`tabernacle@x,y,z,yaw,pitch,hidden,n|d`: the eye in cubits, its turn and
  tilt in degrees, the layer bits lifted away, night or day). One part of a
  model seen on its own is `walkItem`, `<model>:<part id>` (`tabernacle:ark`),
  or seen from a side, `tabernacle:ark@yaw,pitch,distance` (degrees round
  and above, cubits away). The app's "Reference this view" button gives the
  link; the build does not check these ids, as the models live in the app.
- A note has a title, is on at least one passage or element, and has text.

## Links in the text

The app links nothing it is not told to: a reference or a name in plain
text stays plain. Link one with a Markdown link whose address is `haqor:`
and the fragment of the element's share link:

- a passage: `[Exo 16:33](haqor:/Exod.16.33)`, `[Num 3:7–8](haqor:/Num.3.7-8)`,
  `[2:15](haqor:/Gen.2.15)` (a chapter and verse alone, for the note's own
  book), `haqor:/Ps.23` for a whole chapter;
- anything else: `haqor:/<kind>/<id>?l=<label>`, percent-encoded, e.g.
  `[Noah](haqor:/name/2199?l=Noah)`,
  `[וַיַּנִּחֵהוּ](haqor:/word/hebrew%3Aroot%3A%D7%A0%D7%95%D7%97?l=%D7%A0%D7%95%D7%97)`.

Write the reference alone, or after the words it supports in brackets:
`the river ([2:10](haqor:/Gen.2.10))`. Link a word or name once, at its first
mention outside the bold headings. Tapping a link previews the element over
the note, with a button to go to it.

Every anchor and every ref must be linked in the text: the build refuses a
note that leaves one out, naming it. A passage counts as linked when a
linked passage covers the verse it starts at. Where the argument does not
name a ref, write it in where it bears on the point (a find beside the claim
it illustrates, an event beside its verse) rather than drop it from `refs`.

## Hebrew

Follow each Hebrew word with its transliteration in italics, and its sense
where the text has not given it: `גַּן (*gan*, "garden")`, or inside brackets
already there, `(לִשְׁמֹר, *lishmor*)`. Transliterate as the app's romanizer
does (`'` for aleph and ayin, `ch` for chet, `kh` for khaf), correcting its
vowels by hand where it cannot know them (qamats qatan: לְעָבְדָהּ
*le'ovdah*). A bare root takes its usual verb form: נוח *nuach*, שמר
*shamar*.

`cargo run -p haqor-cli -- db gen-commentary` rebuilds the table in
`data/haqor.db` after checking every note; `db gen-runtime` builds it too.
