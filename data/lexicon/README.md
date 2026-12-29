# The Haqor lexicon

Haqor's own lexicon of scripture's Hebrew and Aramaic: one JSON file per root
spelling, written a root at a time, the most frequent first. The Aramaic of
scripture (Daniel, Ezra, the Peshitta) sits in the same entries as words of the
Hebrew root it answers to. Why it is built this way is in
[ADR 7](../../doc/adr/0007-haqor-lexicon.md); this file is the schema and the
rules for writing an entry.

Further reading:

- [Building an entry, step by step](../../doc/lexicon/building-an-entry.md):
  the process from choosing a root to review, and how evidence is weighed.
- [The origin of the Hebrew alphabet](../../doc/lexicon/alphabet-origin.md):
  how the letters were made (including Douglas Petrovich's proposal), why
  they carry sounds and not meanings, and the older sounds behind merged
  letters.
- [Jeff Benner's letter-meaning approach](../../doc/lexicon/benner-evaluation.md):
  an evaluation: what the lexicon takes from it and what it does not.

## Principles

- **The entry stands on its own.** Other lexicons are where to look for
  evidence, never what an entry cites. Follow a lexicon's conclusion back to
  its evidence (a verse, a cognate in its own language's dictionary, an
  inscription) and cite that. Never write "BDB
  gives…", and never compare lexicons.
- **Every claim cites its evidence.** A sense cites the verses that show it, a
  cognate cites its own language's dictionary or text, and a doctrinal
  statement cites scripture only.
- **Weighing evidence.** Scripture's own use of the Hebrew decides its
  meaning, including the New Testament where it quotes or expounds the
  passage, and the Peshitta, whose New Testament may be the original of some
  books and is at least a translation from the apostles' own time. Cognates
  in the other Semitic languages come next. The Septuagint
  is a translation and no evidence of the Hebrew's meaning; it is kept only
  as the bridge from the New Testament's Greek back to the Hebrew word.
- **One root, all its words.** Every word that is not a proper name is a word
  of its root's entry; no word has an entry apart from its root. Where scripture
  has no verb or other word of the root, the root is reconstructed from the
  word itself and the cognates, and the entry may hold that one word. Every
  word is taken to go back to a root, even where no one has yet reconstructed
  how its meaning does. Keep all the
  root's words in its entry, even where a dictionary files them apart, and
  never leave a word out because its link to the root's sense is not yet
  understood: keep it and say in its `summary` that the link is not clear.
  Leave a word out only when the evidence puts it under another root (a loan,
  or cognates pointing elsewhere); proper names have their own entries (see
  "A name entry").
- **One spelling, one entry.** Where cognates show that one Hebrew spelling
  covers two older roots (ערב "raven" behind ġ, "pledge" behind ʿ), the
  entry stays one, and each sense names the cognates that go with it
  (`cognate_ids`), whose `sounds` record the older sound behind the merged
  letter. `db lexicon-splits` lists these across the lexicon. Two roots that
  share a spelling are one entry too, with no numbering to tell them apart.
- **One pointed spelling, one word.** Within an entry, and within one language,
  a pointed spelling is likewise one word: its different meanings are its
  senses, each naming its own cognates, and one the text does not settle is
  marked "(uncertain)". Two words may share a spelling only where cognates
  show different older sounds behind them (פַּחַד "dread", ḥ, and "thigh", ḫ),
  or where one is a verb, which holds `stems` and not `senses`.
- **Hebrew and Aramaic together.** Scripture's Aramaic words are words of the
  entry, marked by `lang`, with their own `root` where the spelling differs
  (Aramaic דְּהַב under Hebrew זָהָב). Their meaning is shown from their own
  verses, as the Hebrew's is. Other Aramaic (Targums, inscriptions) is a
  cognate.
- **Distilled first.** `gloss`, then `summary`, then the detail that backs them
  up. Someone who reads only the first two should come away with the right
  idea.
- **Scripture interprets scripture.** Meaning comes from how the text uses the
  word: where its use fixes the sense, and its parallels and opposites. Doctrine rests on scripture
  alone, never on tradition or commentators, and is written evidence-first:
  what the verses show, then what follows from them.
- **Hebrew names.** Use the text's own names for months and feasts, with any
  translation second. In English prose write the divine name as Yahweh; keep
  יַהְוֶה only inside Hebrew phrases and quotations.

## Files

- `<id>.json`: a root entry: a root and all its words.
- `names/<id>.json`: a name entry (below): a person, a people or a place.
- `sources.json`: every external work an entry cites (below).

### Ids

An entry's `id`, and so its file name, is never chosen: it is the Hebrew
itself, transliterated without loss. A root entry is named by its `root`
(`נפש` → `npx`, `עשׂה` → `3ch`) and a name entry by its pointed `name`
(`שִׁפְרָה` → `xiperaah`).
`root_id`, `word_id` and `article_id` in `haqor_lexicon.rs` make them, and
`root_of_id` and `word_of_id` turn them back into the Hebrew. Two entries can
only share an id by sharing a spelling, and then they are one entry.

| Hebrew | Id | Hebrew | Id | Hebrew | Id |
|---|---|---|---|---|---|
| א | `2` | ט | `6` | ע | `3` |
| ב | `b` | י | `y` | פ | `p` |
| ג | `g` | כ | `k` | צ | `9` |
| ד | `d` | ל | `l` | ק | `q` |
| ה | `h` | מ | `m` | ר | `r` |
| ו | `w` | נ | `n` | שׁ | `x` |
| ז | `z` | ס | `s` | שׂ | `c` |
| ח | `7` | | | ת | `t` |

| Point | Id | Point | Id | Point | Id |
|---|---|---|---|---|---|
| sheva ְ | `e` | tsere ֵ | `ee` | holam ֹ | `o` |
| hataf patah ֲ | `ea` | segol ֶ | `ae` | holam for vav ֺ | `oo` |
| hataf segol ֱ | `eae` | patah ַ | `a` | qubbuts ֻ | `u` |
| hataf qamats ֳ | `eao` | qamats ָ | `aa` | qamats qatan ׇ | `ao` |
| hireq ִ | `i` | | | | |

The gutturals and emphatics take the digits the Arabic chat alphabet gives
them, and shin takes Maltese `x`. A dagesh or mappiq doubles its letter
(`עַמּוּד` → `3ammwwd`). A final form is written as its letter, since the end
of the word says which form it takes; `5` after a letter marks one written
in the other form. `0` parts a bare letter from the same letter after it,
which would otherwise read as one letter with dagesh; `1` is rafe; `8` puts a
second vowel on a letter after the grapheme joiner (`יְרוּשָׁלַ͏ִם` →
`yerwwxaala8im`); a ש with no dot is `j`. A space is `-` and maqaf `--`. A literal hyphen in a Syriac compound is `4`.
Cantillation and meteg are not part of the word and are left out.

## An entry

| Field | |
|---|---|
| `id` | The root transliterated (see "Ids"): `npx` for `נפש`. The file is `<id>.json`. |
| `root` | The root as the database keys roots, so entries join to the words: bare consonants with no final forms, sin written `שׂ` and shin a bare `ש` (`נפש`, `מלכ`, `עשׂה`). A word with no attested verb still has a root: reconstruct it from the word (strip vowel letters and endings: `עֲלָטָה` → `עלט`), or for a particle with no root anywhere keep its own consonants (`לא`). |
| `status` | `draft` until the user has signed it off, then `reviewed`. |
| `created` | Date the entry was first added to the lexicon, `YYYY-MM-DD`. Existing entries use their first Git addition date. |
| `reviewed` | The date it was signed off, `YYYY-MM-DD`, while `status` is `reviewed`; left out of a draft. An `updated` later than it means the entry has changed since. |
| `updated` | The date of the last substantive change, `YYYY-MM-DD`. |
| `tags` | Kebab case topics to filter by (`life`, `death`, `body`, `speech`). |
| `gloss` | A few words: the root's core meaning, as the word sheet shows it. |
| `summary` | Two to four sentences: the core meaning and how scripture uses it. Markdown: a long one may be set in paragraphs (a blank line between) and lists; the app renders it, and shows it as plain text where it is cut short. A passage named in it (`Ezk 16:8–13`, then `16:15–18` alone for the same book) is linked by the app; write no link yourself. |
| `origins` | Optional: where the spelling stands for two or more older roots (ערב "mingle" and "raven"), each of them: `id` (kebab case, unique in the entry), `gloss` (a few words, heading its words in the app), optional `sounds` (the older sound behind a merged letter, as on a cognate, where that is what tells them apart) and `note`. Every word then names one in `origin`. It is the editor's judgment, from whatever evidence shows it: cognates, sounds, meaning, BDB's numbered roots. |
| `words` | The words formed from the root (below), commonest first. |
| `cognates` | The root in the other Semitic languages (below). |
| `doctrine` | What the word's use teaches (below). May be empty. |
| `note` | For whoever edits the file: open questions, things to check. Not shown in the app. |

### A word

| Field | |
|---|---|
| `word_id` | A stable non-negative integer unique within this article. Start at 0 and allocate a fresh number for each new word. Keep it when editing or moving a word and never reuse a retired ID. A passage’s `entry.word` stores this ID. Only the generated database uses the current list position for display. |
| `lemma` | The pointed dictionary form (`נֶפֶשׁ`, `אָמַר`), in Hebrew script for the Aramaic too (`אֲמַר`). |
| `lang` | `arc` for Biblical Aramaic, `syc` for the Peshitta's Syriac; left out for Hebrew. A word both write alike is one word with both, `["arc", "syc"]` (קְרָא "call, read" in `qr2`): its stems and senses hold both texts' verses, and the passive stems keep each language's name (hithpeel, ethpeel). Where the Hebrew and an Aramaic write it alike, the list names Hebrew as `he`, `["he", "arc"]` (כְּתָב "a writing" in `ktb`); `he` alone is never written. |
| `root` | The word's own root key, where its spelling differs from the entry's (`דהב`, `אתר`); left out otherwise. |
| `sedra_root` | For a `syc` word: SEDRA's root key (`syriac_root.root_id`), required where SEDRA has more than one root spelled like the word's root (its `root`, else the entry's). It may name a root spelled otherwise where SEDRA files the word there (חַן under `חנ` in the entry of `חננ`). ܒܪ is 314 for "son" (בְּרָא) but 313 for "outside", so the Peshitta word sheet finds the entry by this key and "outside" no longer opens the entry for "son". A word that covers several of SEDRA's roots lists them, `[1117, 1118]` (מְשַׁח "anoint" and "measure" in `mx7`). The build names each word that lacks one, with the candidates; left out otherwise. |
| `origin` | The `id` of the entry's origin (older root) the word is formed from, where the entry lists `origins`; left out otherwise. |
| `bdb` | Optional: the BDB keys (`a.gj.ab`, as the brief lists them) whose tokens in the text are this word, so its uses are counted. Where BDB lists the same occurrences under two keys, name one. |
| `cognate_ids` | Optional: the `id`s of the entry's cognates that go with this word. Its stems and senses inherit them. |
| `pos` | `verb`, `noun`, `adjective`, `adverb`, `preposition`, `conjunction`, `particle`, `pronoun`, `numeral`, `interjection` or `name`. |
| `gender` | `m`, `f` or `mf`, for nouns where it applies. |
| `gloss` | A few words. |
| `summary` | Optional, a sentence or two where the word differs from the root's summary. Markdown, as the entry's. |
| `stems` | For a verb: each stem it occurs in (`qal`, `niphal`, `piel`, `pual`, `hiphil`, `hophal`, `hithpael`, or a rarer one such as `polel`), or for an Aramaic verb `peal`, `pael`, `aphel`, `haphel`, `hithpeel`, `hithpaal`, `ethpeel`, `ethpaal` and the rest), each with its own `gloss`, `senses` and optional `cognate_ids`. |
| `senses` | For anything else: its senses (below). |
| `greek` | Greek words that render it (below). |
| `usage` | `parallels`, `opposites` and `phrases` (below). |

A verb has `stems` and no `senses`; any other word has `senses` and no `stems`.

### A sense

| Field | |
|---|---|
| `id` | Kebab case, unique in the entry (`right-path-is`). A sibling word's `kin` names a sense by it, and so does each reviewed occurrence of the text that bears it, so an id is never renamed or removed once given. |
| `gloss` | A few words. |
| `definition` | A sentence or two, drawn from the evidence. |
| `evidence` | At least one scripture citation. Mark the verses whose use fixes the sense `"role": "defining"`. |
| `tags` | Optional. |
| `cognate_ids` | Optional: the entry's cognates that go with this sense, as on a word. |
| `kin` | Optional: the `id`s of sibling words' senses that share this sense's meaning (אֶשֶׁר "on the right path is…!" and the piel of אָשַׁר "call on the right path"). Never a sense of the same word. |
| `senses` | Optional narrower senses, in the same shape. |

### A cognate

| Field | |
|---|---|
| `id` | Optional, kebab case, unique in the entry (`ar-gharb`), for `cognate_ids` to name. |
| `origin` | Optional, where the entry lists `origins`: the `id` of the older root the cognate is kin to, so the app lists it with that root's words. Left out for one that goes with more than one, or is unsettled. A word may not name a cognate of another origin, and the cognate's `sounds` must agree with its origin's. |
| `lang` | `akk` Akkadian, `uga` Ugaritic, `phn` Phoenician, `arc` Aramaic, `syc` Syriac, `ar` Arabic, `gez` Ge'ez, `sem` other Semitic; and two languages that are not Semitic: `grc` Greek, whose words can only be a `loan` (a Hebrew or Aramaic word borrowed into Greek), and `egy` Egyptian, a sister branch of Semitic in the Afroasiatic family. An Egyptian word is a `loan` (borrowed either way: פַּרְעֹה from *pr-ꜥꜣ*, or a Semitic word in the New Kingdom's group writing), or, where it is native Egyptian and matches the Semitic cognates in form and meaning, Afroasiatic kin marked `possible`, never `cognate`. Give a Coptic form, if any, in the `note`, and for kin say why it is not a loan (an Old Kingdom word in native spelling, say). |
| `form` | The word in its own script. |
| `translit` | A transliteration. |
| `gloss` | Its meaning in its own language. |
| `relation` | `cognate`, `possible` (argued but uncertain), or `loan` (borrowed one way or the other). |
| `note` | Optional: how its meaning bears on the Hebrew. |
| `sounds` | Optional: for each letter of the root that stands for more than one older sound, the sound this cognate shows (`{"ע": "ġ"}`; see Sounds). |
| `evidence` | At least one citation of its dictionary entry or the text it occurs in. Scripture's own Aramaic is not a cognate but a word of the entry. |

## A name entry

A proper name (of a person, a people or a place) has its own entry in
`names/<id>.json`, linked back to the entry of the root it is formed from, and
tagged with the people, peoples or places that bear it. Every other word is a
word of its root's entry.
Name entries also record `created` and `updated` dates.
The root's entry holds the evidence for the root's sense; the name entry
cites what ties the name to it.

| Field | |
|---|---|
| `id` | The pointed `name` transliterated (see "Ids"): `xiperaah` for `שִׁפְרָה`. The file is `names/<id>.json`. |
| `name` | The pointed name as the text spells it (`שִׁפְרָה`). |
| `english` | The name in English (`Shiphrah`). |
| `lang` | `syc` for a name as the Peshitta spells it (its Syriac name articles), `arc` for Biblical Aramaic; left out for Hebrew. The word sheet shows a Syriac name only on the Peshitta's words, and a Hebrew one on the Hebrew text's. |
| `root` | The root key it is formed from: the root entry's own, or one of its words' `root`s. A draft whose etymology is unknown leaves this and `entry` empty. |
| `additional_roots` | The root keys of a compound name's other elements, in name order: every element the entry explains has its root here or in `root` (אֲחִירָם is `root` רומ with `additional_roots` `["אחה"]`). These need not have entries yet; `root` and `entry` identify the linked root entry. Each one that leads to an entry (that entry's own root, else a word's) links to it, and the name is listed under it too (`haqor_lexicon_name_root`). |
| `entry` | The `id` of that root's entry, which must exist. An unassigned draft leaves it empty and also omits `word`, `additional_roots` and `cognate_ids`. |
| `word` | Optional: the `lemma` of the root entry's word the name is, where it is one (Shiphrah is the noun שִׁפְרָה, "fairness"). |
| `status`, `reviewed`, `updated` | As for an entry. |
| `bdb` | Optional: the BDB keys whose tokens are the name. A key is in one entry or name only. |
| `people` | Who or what bears it, by Haqor key (`xiperaah@Exo.1.15`, `3eamoraah@Gen.10.19`; see `data/NAME_KEYS.md`): a person or group (a people, TIPNR's `Group`), a place, or a `God`, `False god` or `Angel` record (Yahweh, Baal, Gabriel). A named object may use its own record when the name portion of its key matches the article ID. A month or title can use its own key or another Hebrew or Aramaic spelling registered for that record in `name_form`. A bearer TIPNR lacks is added to `src_texts/Haqor-Names/review.json`. A spelling borne by several names them all. Where one record is named by several words (TIPNR's Deity by יהוה, אֱלֹהִים, אֲדֹנָי…), `bdb` says which: the word sheet shows the name entry only on words filed under its `bdb` keys. |
| `gloss` | What the name means, in a few words. Where its root is uncertain, the readings (`girl; or one who cries out`). |
| `summary` | Who bears it, and how the name comes from the root. |
| `evidence` | Citations, scripture or sources, for the name and its meaning: the verse naming the person, and the verses or cognates the meaning rests on. |
| `cognate_ids` | Optional: the root entry's cognates the meaning rests on. Naming one here counts as naming it on a word. |
| `note` | For editors, as for an entry. |

The build puts each name in `haqor_lexicon_name` and its people in
`haqor_lexicon_person` (by `name_entity` id), so the app shows the name's
entry for a word naming one of them, and the root entry lists the names
formed from it.

### Counting the evidence

`cargo run -- db lexicon-support` counts the evidence for each word, and for
each sense where a word's senses differ:

| Column | What it counts |
|---|---|
| Uses | The word's Old Testament tokens, from its `bdb` keys. One use is a word scripture barely fixes. |
| Verses cited (defining) | The verses its senses cite, and how many of them fix a meaning. |
| Cognates sharing its meaning | The cognates it names in `cognate_ids` (its own or inherited) as `cognate`, or as a loan into Hebrew, and how many languages they come from. |
| Cognates against it | Where it and its kin name no cognate sharing its meaning, the root's other Semitic cognates: nothing yet ties it to the root. Once a word has its own cognate support, cognates assigned to other words or another older root in the same spelling do not count against it. |
| Balance | Languages sharing the meaning, less **twice** the languages against it: opposing evidence weighs double. |
| Possible | Cognates it names only as `possible`; they count neither way. |
| Kin senses | Sibling senses sharing its meaning, with their own uses, verses and cognates: support from the rest of the root. |

So naming a cognate in `cognate_ids` says it shares that meaning. Name each
cognate on every word and sense whose meaning it shares, and on none other: a
cognate named on no word is listed under the table. The balance is there to
find the words with no evident tie to their root: a word no cognate shares
(the tree תְּאַשּׁוּר of אשר, whose cognates mean "footstep, trace") counts
the root's other cognates against it, which says the root's sense is not yet
understood, or the word belongs to another root, or its own sense is not.
Where two older roots merged into one Hebrew spelling, each supported word
is scored by its assigned cognates; the other root does not lower its balance.

### Sounds

The 22 letters cover about 29 older consonants, so five letters each stand for
more than one. A cognate in a language that keeps them apart (Arabic,
Ugaritic, South Arabian, Ge'ez, and Aramaic for some) shows which one stands
behind the letter in a given word, and `sounds` records it:

| Letter | Sounds |
|---|---|
| ח | `ḥ`, `ḫ` |
| ע | `ʿ`, `ġ` |
| ש | `š`, `ṯ` |
| ז | `z`, `ḏ` |
| צ | `ṣ`, `ṣ́`, `ṯ̣` |

(Sin, `שׂ`, is its own letter in a root key and stands for one sound.) The
sound is what the cognates show, not a reconstructed root, and says nothing of
which language came first. Two senses showing different sounds behind a letter
are two older roots in one spelling; two senses showing the same sound are
evidence that their meanings belong together. `cargo run -- db
lexicon-splits` lists each entry's sounds by letter, splits first. Once an
entry's split is settled, record it in `origins`, so the app lists each older
root's words apart.

### Greek

The Greek words that connect the New Testament to this Hebrew word: `lemma`
(`ψυχή`), `gloss`, and `evidence`: New Testament verses that quote or expound
a passage using the Hebrew word (scripture citations), and the Septuagint's
rendering as a source citation. The Septuagint here is the bridge to the New
Testament's vocabulary, not evidence of the Hebrew's meaning; that rests on the
senses' verses and the cognates.

A Greek word is either kind, as its `relation` says:

- `rendering` (the default): the Greek the Septuagint renders the Hebrew by,
  as above.
- `loan`: the Hebrew or Aramaic word itself, borrowed into Greek (ἀρραβών
  from עֵרָבוֹן, σάκκος from שַׂק, σάββατον from Aramaic שַׁבָּתָא). The
  New Testament's use of a loan is scripture's use of the word, so its
  verses are evidence of the word's sense, and a loan must cite at least one.
  Cite the Greek lexicon's etymology as a source too. A loan's use in
  classical Greek is weaker evidence than a Semitic cognate (a borrowed word
  can drift); record it, if at all, as a `grc` cognate with `relation:
  "loan"`.

Greek is not related to Hebrew by descent, so only a loan a Greek lexicon
derives from the Hebrew or Aramaic counts: never a Greek word that only looks
or sounds like a Hebrew one.

### Usage

- `parallels`: words set beside it in parallelism, each `lemma`, `note`,
  `evidence`.
- `opposites`: words set against it, the same shape.
- `phrases`: fixed expressions it forms, each `phrase` (pointed Hebrew),
  `gloss`, `evidence`.

### Doctrine

Each item has a kebab case `topic` (`mortality`, `resurrection`,
`kingdom-of-god`), a `statement`, and `evidence`, which must be scripture
citations only. The statement is Markdown, as a summary is: a long one may be set in
paragraphs and lists.

The statement is written evidence-first: what the verses show, in their own
terms, and then what follows from them. It is not a creed with proof texts
attached; a reader should be able to check each step against the verses cited.

## Citations

An `evidence` list holds citations of two kinds.

Scripture:

```json
{ "ref": "Gen.2.7", "role": "defining", "note": "Man becomes a living נֶפֶשׁ when God breathes into him." }
```

- `ref` is the book abbreviation, chapter and verse as elsewhere in `data`
  (`Gen`, `1Sa`, `Mat`). Add `to` for a range (`"to": "Gen.2.9"`).
- `role` is `defining` or `example` (the default).
- `note`: what the verse shows. Optional, but say why when it is not obvious.

A source in `sources.json`:

```json
{ "source": "lane", "locator": "Book I, p. 2826, art. نفس", "note": "breath; self" }
```

- `locator`: where in the work: entry, page, column, line or text number.
- `url`: optional, a direct link where the work has one per entry.

## Sources

`sources.json` lists the works citations name, each with:

- `id`: kebab case, used by citations.
- `citation`: the full bibliographic citation.
- `lang`: the language it is a dictionary or text of.
- `licence`: as the source states it.
- `url`: where it is published.
- `local`: its path under `src_texts` to a required, vendored copy; empty for
  remote references and optional consultation copies. The validator and
  database generator require every nonempty path to exist.
  Optional reference scans, mapped to source IDs in their download manifest,
  and their fetch instructions are in
  [ReferenceScans](../../src_texts/ReferenceScans/README.md).

## Writing an entry

1. `cargo run -- db lexicon-rank -n 50` lists the roots by how often they
   occur in the Old Testament, with the entry each already has. Take the next
   one without an entry.
2. `cargo run -- db lexicon-brief <root> > brief.md` gathers the evidence: the
   words BDB files under the root, their tokens by stem with how the English
   renders each and examples spread across the canon, every reference, the New
   Testament's quotations of verses using the root (`--min-score` to widen),
   the Peshitta's cognate root, the Greek words Abbott-Smith or Thayer derive
   from the root's words (loans) with their New Testament verses, and the
   other lexicons' text, as leads only.
3. Write the entry from the brief, filed under its id (see "Ids"), following the evidence back to the verses
   and to the cognate languages' own dictionaries.
4. `cargo run -- db check-lexicon` checks it, listing every fault.
   `cargo run -- db lexicon-support` counts each word's evidence (see
   "Counting the evidence").
5. Leave it `draft` until the user has reviewed it.

## Reviewing in the app

The app's **Lexicon review** page (reader menu, in admin mode) shows each
entry as readers will see it, with every cited verse's Hebrew or Greek and
English a tap away, and can edit its text and sign it off. Its list marks each entry signed off,
draft, or changed since sign-off, and filters to the entries still to review
or searches them by id, root or gloss. **Sign off** sets `status` to
`reviewed` and `reviewed` to the day and saves at once (any unsaved edits
with it); **Withdraw sign-off** puts the entry back to `draft`. Saving an
edit to a signed-off entry moves `updated` past `reviewed`, so it shows as
changed since sign-off until it is signed off again. Run the
desktop app with this directory named:

```sh
HAQOR_LEXICON_DIR=$HOME/base/haqor-core/data/lexicon flutter run -d linux
```

On a phone, the same page reads the bundled `haqor.db` when the source
directory is unavailable. It offers **Approve** for an entry needing no edit,
or review notes on the entry, a word, a sense, or doctrine. These decisions
sync with progress. In this checkout, `cargo run -p haqor-admin -- review-lexicon`
opens the synced queue in the terminal; `c` copies a selected item for an LLM
session, and `s` handles selected items. An approval changes the source file
only if it still matches the version reviewed on the phone.

A save is checked first (schema, verses, sources, across the whole lexicon)
and nothing is written if it fails. Files are kept in the layout `jq .`
writes, which is also the layout the page saves in, so a save's diff shows
only what changed.

## Links to other roots

A root named in a summary or a doctrine statement is a link to its entry in the
app. Write the root without points (כון, שׁוב; the dot of a shin or sin is
allowed) and a word with them (כֵּן): only unpointed letters are read as a root.
"written מאן" describes a spelling and is not linked.
