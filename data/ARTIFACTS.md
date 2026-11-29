# Archaeological finds

`artifacts.json` lists finds that bear on the Bible: inscriptions naming its
people and places, sites it describes, early copies of its text, and ancient
writings outside it that name them (Josephus, Tacitus, Herodotus). Each find
says what it attests and how strongly, and cites where the identification
comes from. It builds into the runtime database (`db gen-artifacts`).

A find corroborates a person, a place or an event. It does not prove the Bible
as a whole, and finds are not all equally certain, so every link carries its
own strength rather than the find carrying one.

## Sources

`sources` lists the works links cite, by `id`:

- `mykytiuk-2014` and `mykytiuk-2017`: Lawrence Mykytiuk's lists, in Biblical
  Archaeology Review, of Bible people identified in inscriptions of known
  authenticity. He counts a person only when the inscription matches the
  Bible's in name and in at least one of father's name and title, and in time.
  The file records the identifications he makes, in Haqor's own words, not his
  text.
- `wikipedia`: the find's Wikipedia article, for facts Mykytiuk does not cover
  (most passages, and finds that name no one).
- The rest cite a work for the finds it covers: `gordon-1940` for the Nuzi
  tablets, and for Eden and the ark on Aragats (`PLACE_OVERRIDES.md`, "Eden
  and the ark") McFarland's series (`mcfarland-2026`), where a link is his
  argument, Calmet, Strabo and Pliny in translation, and the excavators'
  reports or the museums' and coin catalogues' records. A link to McFarland
  is his claim, which the find's `note` says where others confirm or
  contradict. Unlike Mykytiuk's, these links quote their sources.

## Dates before Abraham

Haqor dates the Bible by Floyd Nolen Jones's chronology (`EVENTS.md`):
creation in 4004 BC, the flood in 2348 BC, Babel in 2246 BC, Abraham born in
1997 BC. Radiocarbon dates and the conventional dates of the third millennium
put much of the archaeological record before the flood, and some before
creation; Haqor holds that radiocarbon dating is not accurate about the
flood, and that most of that record is after it. A find's `year` is
therefore its place on the Bible's chronology, and its `date` gives that
first and the measured or conventional date in brackets. The rule, on the
conventional or radiocarbon year `c` (BC negative):

- from 1750 BC on (Hammurabi, Mari), `c` itself: the conventional and the
  Bible's chronology roughly agree;
- from Sargon of Akkad (2320 BC) to 1750 BC, scaled so that Sargon begins in
  2200 BC, after Babel, as Douglas Petrovich's Nimrod = Sargon requires
  (Nimrod reigned "in a later historical era" than the tower):
  `-1750 + (c + 1750) × 450 / 570`. Ur III (conventionally 2111–2004 BC)
  falls in 2035–1950 BC, the Ur of Abram's youth;
- before Sargon, scaled so that the end of the Ice Age (10,000 BC) is the
  ark's landing (2347 BC): `-2200 + (c + 2320) × 147 / 7680`. Babel then
  falls in the Ubaid period, where Petrovich puts the tower at Eridu; the
  Kura–Araxes culture, Sakdrisi and the vishaps of Aragats just after it.

The rule keeps the archaeological order and is an estimate, not a
measurement; `event_overrides.json` dates Nimrod's kingdom by it.

## A find

- `id`: Haqor's own, kebab case, never reused.
- `name`, and `other_names` it is known by.
- `kind`: stele, inscription, relief, prism, cylinder, tablet, seal, bulla,
  coin, ostracon, papyrus, amulet, ossuary, manuscript, temple, site, or
  text: an ancient writing known from its copies rather than found, which
  has no `found`.
- `date` as a reader would write it, and `year` (negative for BC) to sort by.
- `script`: the language or script, and what it is written on where that is
  notable.
- `found`: `site`, `year` of discovery, and `key`, the TIPNR place record of
  the site where there is one, or a record Haqor adds for the site
  (`place_overrides.json`), as for a mine that no verse names.
- `museum`: where it is now, or "In place". Left out where not confirmed.
- `wikipedia` (the article title) and `wikidata`, where the find has them.
- `summary`: what it is and what it says, a sentence or two, for the app.
- `attests`: the people and places it names (below).
- `passages`: the passages it bears on (below).
- `note`: for whoever edits the file, not shown in the app. Notes flag
  what a reviewer should check.

## Links

Each of `attests` and `passages` has:

- `strength`:
  - `strong`: the find names the person in a way that can only be the Bible's
    (Mykytiuk's test), or matches the passage directly.
  - `reasonable`: likely, but the reading is restored or damaged, the
    identification is debated, or the match is to the circumstances rather
    than the words.
  - `possible`: argued for by some, doubted by many.
- `how`: in a sentence, what the find says and how it matches.
- `source`: the `sources` id it comes from.

An attestation has `key` and `name`, the TIPNR person or place record as in
`src_texts/STEPBible-Data/names.jsonl`, checked against each other so a changed
key cannot move a link. A passage has `from` and, for more than one verse,
`to`, in STEP Bible's references and Haqor's (Hebrew) numbering, as
`journeys.json`: Daniel 4:30 in English Bibles is `Dan.4.27`.

## In a chapter

A chapter's finds are those with a passage in it and those attesting a person
it names. The first are about the chapter; the second about someone in it, so
the app should keep them apart. A famous name reaches far: David is named in
256 chapters, and the Tel Dan Stele would be in all of them.

## Known gaps

- TIPNR files Sargon under Sennacherib's record, so Sargon II's annals link by
  passage only.
- TIPNR has no record for Israel as a people, so the Merneptah Stele links
  only to Ashkelon and Gezer, which it also names.

## Places

A find naming a place shows on the place's page with those found there, but
not in each chapter naming the place: Jerusalem is named in some 700
chapters. A find bears on a chapter through a place only by a passage.
