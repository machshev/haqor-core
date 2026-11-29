# Haqor's own place identifications

Edit `place_overrides.json` to place a TIPNR place where Haqor holds it was,
in place of OpenBible.info's identifications, then run `db gen-names` (or
`db gen-runtime`). Each entry replaces all of the place's locations:

- `key` is the TIPNR record's key, as in `src_texts/STEPBible-Data/names.jsonl`
  (`Sinai@Exo.3.1`), and `name` its name, checked against the record so a
  changed key cannot move another place.
- `note` says whose identification it is and where the position comes from.
  It is for whoever edits the file, not shown in the app.
- `locations` are drawn in order, the first as the likeliest. `kind` uses
  OpenBible.info's words (`mountain`, `spring`, `campsite`, …); `label` names
  the site. They carry no confidence: they are Haqor's choice, not a score.
- `estimated: true` marks a location as Haqor's estimate of a site no one
  has found, placed between the places either side of it on its journey. The
  app draws it faintly and marks it as of low certainty. Say in `note` how
  it was placed.
- `shape`, if given, is the course a river runs or the ground a region
  covers, as the database keeps it: `line:` or `area:`, then the parts
  split by `|`, each its points split by `;` and written
  `longitude,latitude`. A shape that cannot be read fails the build.
- `photos`, if given, is an OpenBible.info site's modern id (as in
  `src_texts/OpenBible-Geocoding/images.tsv`) whose photographs the location
  keeps, where Haqor redraws a place OpenBible.info pictures. An id with no
  photographs fails the build.
- `summary`, if given, replaces TIPNR's summary of the record, where it
  is wrong for the place as Haqor places it.

A build fails if an entry's key matches no place record, or its name differs.

## Splits

TIPNR sometimes gives two places one record. `splits` gives a new record for
one of them, taking from the record it splits:

- `from` and `from_name`, the record split, checked as an entry's `key` and
  `name` are;
- `id`, `key` and `name`, the new record's, which no TIPNR record may have:
  ids from 10001 up, keys in TIPNR's form;
- `forms`, the English names (each form's first) of the forms it takes;
- `refs`, the verses whose words of the old record name the new one instead,
  in STEP Bible's references and Haqor's numbering (as `journeys.json`);
- `summary` and `from_summary`, the two records' summaries, in TIPNR's words;
- `openbible`, the OpenBible.info place it is located by, unless an entry in
  `places` places it.

A build fails if a verse of `refs` has no word of the old record.

## The exodus

The exodus places follow the reading that the Israelites crossed the Gulf of
Aqaba from the Nuweiba beach into Midian, and that Mount Sinai is Jabal al-Lawz
(Ron Wyatt; Lennart Möller, *The Exodus Case*). OpenBible.info follows most
scholarship in placing the crossing by the Nile delta or the Gulf of Suez, and
the mountain in the south of the Sinai peninsula. Haqor departs from it here.
Massah and Meribah are at Rephidim (Exodus 17:7), and Mount Paran is taken as
another name for Mount Sinai (Deuteronomy 33:2), as OpenBible.info also does.

The reading gives no site for Marah, the wilderness of Sin, Dophkah and Alush,
or for Taberah, Kibroth-hattaavah and Hazeroth after Sinai. OpenBible.info's
sites for them are on the traditional route through the Sinai peninsula, so
Haqor places them as estimates between the places either side: Marah between
the shore at Baal-zephon and Elim; Sin, Dophkah and Alush evenly from Elim to
Rephidim; Taberah and Kibroth-hattaavah a third, and Hazeroth two thirds, of
the way from Jabal al-Lawz to Kadesh at Petra.

Succoth and Etham keep OpenBible.info's, by the delta, on the way into the
Sinai peninsula. So do Migdol, whose record is also Jeremiah's and Ezekiel's
Egyptian city; and Shur, also the region east of Egypt of Genesis and
1 Samuel.

Kadesh, where Israel came to the border of Edom (Numbers 20:16), is Petra:
the Targums call Kadesh Reqem, which Josephus gives as Petra's old name, and
Eusebius places it by Petra; Wadi Musa's spring is held to be where Moses
struck the rock. Mount Hor, where Aaron died, is Jebel Harun above it, where
his tomb is shown. TIPNR makes Kadesh-barnea the same record, but it stands on
the southern border of the land (Numbers 34:4; Joshua 15:3), so it is split
from Kadesh and keeps OpenBible.info's Ain el-Qudeirat. It takes the verses
naming Kadesh-barnea, and the Negev's Kadesh of Abraham and Hagar (Genesis
16:14; 20:1) and Judah's Kedesh (Joshua 15:23); the others are Kadesh's.

## The cities of the plain

Sodom, Gomorrah, Admah, Zeboiim and Zoar follow Joel Kramer (Expedition Bible),
who takes the five Early Bronze sites Walter Rast and Thomas Schaub surveyed
south-east of the Dead Sea for the five cities: Bab edh-Dhra, Numeira, Feifa
and Khanazir burned and were abandoned, and es-Safi, Zoar, lived on. Zoar's
entry carries Lot's cave (Genesis 19:30), which has no record of its own, as a
second location labelled as the cave.

## Estimated narrative sites

`added` creates a standalone place for an unnamed narrative setting, without
splitting or assigning a word tag in TIPNR. Each has a unique `id` from 10001,
a unique reference-shaped `key`, a nonempty `name` and `summary`. A matching
entry in `places` must give valid coordinates and mark **every** location
`estimated: true`, unless the entry is `identified: true`: a site Haqor
identifies at a known point, drawn as surely as its other identifications. The
generator rejects collisions and unmarked estimates. These records have origin
`Haqor estimate` (or `Haqor identification`) and no forms. They name no words
but those an entry's `words` give: each a verse `ref` (`Gen.2.8`) and the
consonants `cons` of a word in it as the database keeps them, final letters
written plain (`גנ` for גַּן), every word of which in the verse names the
place, so that the verse shows it. A build fails if a verse has no such word,
or the word already names another; the review of TIPNR's names leaves them be.
The Gospel settings and the reasoning for their points are documented in
`GOSPEL_JOURNEYS.md` and each record's summary.

## Rachel's tomb

Rachel died on the way from Bethel "but a little way to come to Ephrath"
(Genesis 35:16-19), and her sepulchre was "in the border of Benjamin at
Zelzah" (1 Samuel 10:2), near Ramah where she weeps for her children
(Jeremiah 31:15). Haqor places it, and Zelzah with it, at Qubur Bani Isra'il
between Hizma and Geva Binyamin, after Clermont-Ganneau and Macalister, not at
the traditional tomb by Bethlehem where OpenBible.info places Zelzah.

## Eden and the ark

Eden and the ark's resting place follow Kevin McFarland (intofarlands.com,
"Eden and the Ark", 2026), who holds that the ark came to rest on Mount
Aragats, not on Mount Ararat (Ağrı Dağı), and that Aragats is Eden, the
mountain of God (Ezekiel 28:13-14): "Where Noah stepped off the Ark is where
Adam was formed from the dust." OpenBible.info places Ararat at the peak of
Ağrı Dağı and gives Eden, the garden, the Pishon and the Gihon of Eden no site.

The "mountains of Ararat" (Genesis 8:4) are the region, and the ark rested on
the highest of them, whose tops were the first seen (8:5); Aragats, a massif
of four peaks about a collapsed caldera, he takes to have stood higher than
Ararat, a younger volcano. The resting place is Tirinkatar (Kizil Ziyaret, "the
place of pilgrimage"), a hill and meadow at about 2,850 m on the south slope
by the sources of the Amberd, where he reports a soil mark the shape of an
ark, about 155 m long. He withholds its exact position; the resting place is
added as a record of its own, identified at the mark as Haqor places it
(40°24'52.45"N 44°09'08.24"E), and names the ark's resting (וַתָּנַח) in
Genesis 8:4. Ararat itself is the region alone, the mountains and the land of
Urartu of the later books, with OpenBible.info's outline.

Of what followed, the text places nothing, and the three are added as
estimates, each naming its word. Noah's altar (8:20) is the hill of Kizil
Ziyaret (Gora Kizyl-Ziarat on Soviet maps) beside the resting place: not
known to be the place, but, for its long tradition of worship, a reasonable
candidate. His vineyard (9:20) is Agarak, which McFarland takes for the first
plateau below the resting place, an ancient site of the third millennium BC.
His tomb (9:29, where he died) is McFarland's candidate, the Nerkin and Verin
Naver ("ships") burial mounds between Oshakan and Ashtarak, placed between the
two. The garden names its word (גַּן) in each of its verses of Genesis 2 and 3.

Eden is placed at the highest peak of Aragats. The garden is "eastward in
Eden" (Genesis 2:8), and "a river went out of Eden to water the garden; and
from thence it was parted, and became into four heads" (2:10): one river comes
into the garden and four go out of it. So the one river is drawn as Eden's
course, from the peak into the caldera and out by its east ravine, the
caldera's outlet, 22.8 km down the mountain as the water runs today; the
garden lies along it on the eastern slope; and the four heads part at the
garden's lower edge. The waters of the house Ezekiel saw go out the same way,
eastward and as one river (Ezekiel 47:1-12), and the way into the garden is
from the east (Genesis 3:24). McFarland puts the garden "towards the top of
the mountain", on ground that is not "a steep, jagged peak", at no site; the
estimate here is lower than his, on the gentle ground of that slope: from
where the river first falls less than fifty metres in a kilometre (about
2,100 m up, 11.6 km below the caldera) to where it first reaches level ground
at the east foot (about 1,830 m, 20.4 km), since a river parts only on level
ground. The garden's pin is the middle of that stretch.

Of the rivers, the Pishon is the Rioni, the Phasis of Colchis, whose gold is
Havilah's; and the Gihon the Araxes, about the land of the Kassites, which he
takes for Cush; the Hiddekel is the Tigris. TIPNR gives the Gihon of Eden and
the spring of Jerusalem where Solomon was anointed one record, so the spring
is split from it and keeps OpenBible.info's site.

McFarland's rivers are Augustin Calmet's (*Commentaire littéral*, *La
Genèse*, Paris 1707, pp. 50-66): "le Paradis terrestre étoit situé dans
l'Armenie, entre les sources du Tigre, de l'Euphrate, du Phase & de
l'Araxe"; "le Phison; c'est-à-dire, le Phasis, Fleuve celebre de la
Colchide"; the Gihon fits nothing better "qu'à l'Araxe, … qui va se décharger
dans la mer Caspie". Chamich's *History of Armenia* (tr. Avdall, 1827, I,
pp. 12-13) has the river of Armavir, in the plain of Aragats, once named
Gihon: Aramais built his city "near the banks of the river before mentioned,
which had received the name of Gihon … and the name of the river he changed
to Arax, after his son Arast". Movses Khorenatsi, his source (I.12), names the
river after Erast but not the Gihon; Issaverdens (1874) repeats that "Araxe,
is the Gihon of the Scriptures". Nansen (*Armenia and the Near East*, 1928),
of the plain between Ararat and Aragats: "Here, or at any rate somewhere near,
was the site of the Garden of Eden with the four river-heads." Strabo has the Euphrates and the Araxes
rise in one mountain of Armenia, "Mt. Abus, whence flow both the Euphrates and
the Araxes" (*Geography* 11.14.2), and the Phasis "having its sources in
Armenia" (11.2.17). Each record's `note` gives the full quotations and
references; Josephus's Ganges and Nile (*Antiquities* 1.1.3) and the
Septuagint's Ethiopia for Cush are the reading set aside.

Havilah, the land of gold the Pishon goes around (2:11-12), is therefore
Colchis, the land of the Rioni, which McFarland finds "just north of Armenia",
the "gold capital of the ancient world", and Calmet before him ("il suffit de
montrer un Hevilah sur le Phasis"). Its gold is the golden fleece's: Strabo's
Soanes take the gold the torrents carry down "by means of perforated troughs
and fleecy skins, and … this is the origin of the myth of the golden fleece"
(11.2.19), and Pliny's Saulaces of Colchis "extracted from it a large amount
of gold and silver" (*Natural History* 33.15). TIPNR places Havilah in Arabia;
Haqor draws the Colchian lowland and the Rioni's basin, with the pin at Vani.

Cush, the land the Gihon goes around (2:13), shares TIPNR's record with the
Cush of the later books, south of Egypt, so it is split off for that verse
(`Cush_of_Eden@Gen.2.13`), the review of names (`src_texts/Haqor-Names/
review.json` and `src_texts/Haqor-Review/ot/1/2/13.json`) naming the split.
McFarland takes it for the Kassites (Akkadian Kaššû, Greek Κοσσαῖοι), and
Delitzsch (*Wo lag das Paradies?*, 1881) and Sayce (1894) also equated the
Cush of 2:13 with the Kassites, though in Babylonia; Delitzsch rejects the
Armenian "Gichon-Araxes, Pischon-Phasis, Kusch-Kossäer". But the Kassites of
the classical writers lived east of Media, "as far as the Caspian Gates"
(Strabo 16.1.17), not on the Araxes. Calmet puts Cush on the Araxes itself:
"il s'agit ici de trouver le pays de Cusch sur l'Araxe … leur pays est celui
qui est arrosé par l'Araxe". Haqor draws it, as an estimate, along the
Araxes from Nakhchivan to the Caspian, which the river goes around, as
Strabo has it bend "towards the west and towards the north" and "passing
through the Araxene Plain, empt[y] into the Caspian Sea" (11.14.3); its lower
course was Caspianê, "named after the Caspian tribe, as was also the sea"
(11.4.5).

Assyria (2:14), east of which the Hiddekel goes, is the Mesopotamian land on
any reading and keeps OpenBible.info's.

`artifacts.json` has the finds bearing on these places: the Sakdrisi gold
mine, the oldest known, and the gold of Vani's graves, for Havilah; Strabo and
Pliny; the obsidian of Pokr Arteni on Aragats, which McFarland reads as the
shoham stone (2:12); the vishap stelae of Tirinkatar, raised about 4200-4000 BC
by the high springs of Aragats, monuments of a cult of water (2:10), carved as
fish and hides, not serpents; the Areni-1 winery, the oldest known (9:20); the
Naver burial mounds, his candidate for the tombs of
Noah's family (9:29), with what of his account is unconfirmed; and the Noah
coins of Apamea in Phrygia, which witness the story but claim the ark for a
rival site.

McFarland does not claim that the four rise at Aragats today; the text says
that a river went out of Eden to water the garden and from there parted into
four heads (2:10). Each river is drawn with its course before the flood, from
the parting, as its first location, so that it is the one shown. McFarland's
map of the four rivers of Aragats has the four heads part in the middle of
the caldera and run down four sides of the mountain; the text has them part
only after the one river has watered the garden, so here they part at the
garden's lower edge, at the east foot. From the parting each goes on to where
it first meets the river it became, then on down that river. The courses are
estimated by the haqor app's `tool/build_eden_courses.dart` over its Terrain
Tiles relief: the one river and the Gihon as the water runs, and the other
three by the way of least climbing (a metre climbed costs fifty metres of
length), each kept apart from the heads already drawn.

The Gihon is the one river's own water going on: it alone runs downhill all
the way, 67 km south by the valley of the Kasakh to the Araxes in the Ararat
plain. Over today's land the Pishon, north-west from the parting and round
the north-east of the mountain, must climb about 1,200 m to reach the Rioni
below Kutaisi; the Euphrates, south-west over the southern skirts of the
mountain, about 1,570 m to reach its head by Diyadin; and the Hiddekel,
south-west beside it, west of Mount Ararat and past Lake Van, about 1,950 m
to reach the Tigris between Hasankeyf and Cizre: the land, on this reading,
was reshaped by the flood, as a canyon
shows land can be; the courses are a theoretical approximation, not a survey.
The Pishon's and the Gihon's pins are where they meet the Rioni and the
Araxes, and those rivers are drawn only from there down: above, their courses
are the land's since the flood, and the Araxes's, from the Bingöl mountains,
would cross the heads of the Euphrates and the Hiddekel. The Tigris too is
drawn only from where the Hiddekel meets it, below Hasankeyf, not from its
head at Lake Hazar; its pin stays OpenBible.info's, so it keeps its place in
the later books. The Euphrates, met at its head, is drawn whole. The Euphrates and the Tigris keep
OpenBible.info's pins and courses below the junction, and the Tigris its
photograph, so they keep their places in the later books. Every head goes on
to the sea: the Pishon by the Rioni to the Black Sea, the Gihon by the Araxes
and then the Kura to the Caspian, and the Euphrates and the Hiddekel, once
they meet at Qurna, by the Shatt al-Arab to the Gulf, on Natural Earth's
courses (ne_10m_rivers_lake_centerlines, v5.1.2). These lower channels are
today's: Strabo has the Araxes reach the Caspian by its own mouth, and the
Euphrates and the Tigris reached the sea apart.

The places page's "Eden and the ark" chip shows these places alone: Eden, the
garden, the four rivers, Havilah and Cush, Assyria, which the Hiddekel goes
east of (2:14), Ararat, the resting place of the ark, and Noah's altar,
vineyard and tomb, on the Armenian highlands and the land below them.
