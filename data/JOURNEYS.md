# Journeys

`journeys.json` lists journeys the Bible narrates, each as the places it
passes in order, for the app to draw on its map and list with the places.
They are Haqor's own, written from the text; `db gen-names` (or
`db gen-runtime`) builds them into `haqor.db` with the places.

Each journey has a `name`, a `summary` of a sentence or two, and its `stops`:

- `key` is the record's Haqor key (`7aaraan@Gen.11.31`; see `NAME_KEYS.md`),
  and `name` its name, checked against the record as in
  `place_overrides.json`. The stop is drawn where the place is: OpenBible.info's
  likeliest identification, or Haqor's own (see `PLACE_OVERRIDES.md`).
- `ref` is the verse that takes the journey there, in STEP Bible's book
  abbreviations (`Gen.12.6`, `1Sa.24.1`, `Act.13.4`) and Haqor's numbering,
  which in the Old Testament is the Hebrew Bible's: David reaches En-gedi at
  1 Samuel 24:1, which English Bibles number 23:29.
- `label`, if given, is what the stop is called in place of the record's name:
  `Ptolemais` for Acco, `Mount Hor` for TIPNR's `Hor Mount`.
- `by` is `sea` for a stop reached by ship (or, for the Red Sea, through the
  sea); otherwise it is reached by land. `via` gives points, longitude then
  latitude, that a sea leg passes on its way, so that it is not drawn across
  the land: round Cyprus, along the south coast of Crete.
- `drawn: false` lists a stop without drawing it, for a station Haqor gives no
  site: its line runs from the stop before to the stop after.
- `note` is a short line shown with the stop.

A journey gives its stops, not its way. The app draws a land leg along the
highways of its own map data where the leg keeps to them (Itiner-e's Roman
roads, and its own down the Euphrates and up the Balikh: see
`tool/build_roads.dart` in the app). Where no road runs near, the road goes
far round, or the leg is short, it is drawn along a trail the app works out
ahead of time over the lie of the land (`tool/build_trails.dart`): the way a
traveller on foot would take by the heights of the ground, keeping to the
valleys and level ground and onto a highway where one serves, round the sea
and the lakes. Legs under two kilometres, and any whose straight line crosses
the sea, stay straight. A sea leg follows its `via`. Changing a stop's place
or position means rebuilding the app's trails (`tool/build-trails.sh`) after
syncing the database.

A build fails if a stop's key matches no place record, its name differs, the
place has no position, or its `ref` cannot be read. An Old Testament stop's
verse must name the place itself, by TIPNR's tag on its words, which catches a
slip in the numbering; New Testament words are not tagged, so those stops are
checked by hand.

## The exodus

The exodus and the wilderness journeys follow Haqor's own reading of the
crossing (see `PLACE_OVERRIDES.md`): through the Gulf of Aqaba from Nuweiba,
to Mount Sinai at Jabal al-Lawz in Midian. The stations that reading gives no
site for (Marah, the wilderness of Sin, Dophkah and Alush on the way to Sinai,
and Taberah, Kibroth-hattaavah and Hazeroth after it) are drawn where Haqor
estimates them, between the places either side, and the app marks them as of
low certainty. Shur alone is listed but not drawn: its record is also the
region east of Egypt of Genesis and 1 Samuel.

## Left out

- Ezra's return from Babylon: TIPNR's tags are missing from the words of Ezra,
  so its stops could not be checked against the text.
- Numbers 33's stations that no one has placed.

## Gospel journeys

The ministry is now covered in separate, referenced sections through the
resurrection appearances and ascension. See `GOSPEL_JOURNEYS.md` for the coverage
ledger, harmony choices and uncertain sites. Unknown settings use explicit
estimated narrative sites; arrows do not assert recovered roads or dates.
