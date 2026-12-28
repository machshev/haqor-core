# Haqor's own place identifications

Edit `place_overrides.json` to place a TIPNR place where Haqor holds it was,
in place of OpenBible.info's identifications, then run `db gen-names` (or
`db gen-runtime`). Each entry replaces all of the place's locations:

- `key` is the record's Haqor key (`siynay@Exo.3.1`; see `NAME_KEYS.md`),
  and `name` its name, checked against the record so a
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
- `id`, `key` and `name`, the new record's, which no other record may have:
  ids from 10001 up, keys in Haqor's form (`NAME_KEYS.md`);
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

An added place that is no narrative setting says what it is in `description`
("Land of a people of Genesis 10", "Ancient gold mine"), which is shown under
its name in place of "Identified narrative site".

## Lands and their peoples

`lands` tie a place record to the people whose land it is, where TIPNR does
not: `key` and `name` are the place record's, checked as an entry's are;
`founders` the keys of the person records the land is named for (Media and
Madai), and `inhabitants` those of a people who lived in a place not named
for them (Jerusalem and the Jebusites). The place's page then shows the
people ("Founded by", "People of the place"), a founder's page the land
among those descended from him, as TIPNR has Cyprus under the Kittim, and an
inhabitant's page the land they "Dwelt in" (a `land` link, Haqor's own). `note`
gives the evidence. A build fails if the key is no place's, the name
differs, a person's key is no person's, or an entry names no people.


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
course, from the caldera floor out by its east ravine, the
caldera's outlet, 20.4 km down the mountain as the water runs today; the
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

## The mountains

TIPNR files several mountains under a town or a land of the same verse, and
Haqor splits them off: Abarim, Mount Jearim, Mount Zemaraim, the mountain of
Bashan, the two Zalmons, and the hill country of Ephraim, whose words TIPNR
tags as Joseph's son. Gilboa and Lebanon had two records each, and have one.

Mount Zion has a record apart from Jerusalem. It is on the eastern hill, since
the stronghold of Zion is the city of David (2 Samuel 5:7), not on the western
hill that bears the name today. It takes "mount Zion", and "my holy mountain"
where the verse or its neighbour names Zion or Jerusalem; Zion alone stays
Jerusalem's. "The mountain of Yahweh's house" is Moriah (2 Chronicles 3:1).

Where a passage says only "the mountain" and settles which it is (Sinai in
Exodus 19), `src_texts/Haqor-Names/named_words.json` tags the word.

## The table of the nations

Genesis 10 names peoples, not places, and TIPNR records them as people: some
seventy sons of Japheth, Ham and Shem, of whom it ties eighteen to a land.
`lands` ties the others to theirs where the text's own later use of the name
places it, and `added` gives a land to those with none of TIPNR's. The first
evidence is always the text: where the prophets, the histories or the border
lists use the name again. A name kept by an inscription or a classical writer
at a known place is added to it, quoted in the record's `note`, and where the
land rests on such a name alone its position is an estimate.

By the text's own use: Madai is Media (מָדַי); Asshur, Assyria; Togarmah,
Beth-togarmah; Ashkenaz, the kingdom by Ararat and Minni (Jeremiah 51:27);
Elishah, the isles TIPNR records with Kittim as Cyprus; Put, Libya; Raamah,
Ezekiel's Raamah; the Pathrusim, Pathros; the Caphtorim, Caphtor; the
Arvadites, Arvad; the Hamathites, Hamath; the Jebusites, the inhabitants of
Jerusalem, and the Hivites of Gibeon. The Dodanim are tied to Rhodes on the
reading Rodanim of 1 Chronicles 1:7 (and the Septuagint's Rhodians). The
Arabian Havilah (Genesis 25:18) is linked to both Havilahs of the table, and
Sheba to both Shebas: the text does not say which each land is named for.

The Hittites, the Hivites and the Amorites have no land of TIPNR's and are
added from the verses that bound them: "all the land of the Hittites" between
Lebanon and the Euphrates (Joshua 1:4), with Hebron (Genesis 23); the Hivite
"under Hermon in the land of Mizpeh" (Joshua 11:3), with Gibeon and Shechem;
"the mount of the Amorites" (Deuteronomy 1:7), with Heshbon. The pin within
each region is an estimate; the cities are their records' own.

Six are added on a name kept outside the text, with Luckenbill's *Ancient
Records of Assyria and Babylonia* for the Assyrian kings:

- Gomer, with Togarmah "of the north quarters" (Ezekiel 38:6): Asia Minor,
  where Esarhaddon "cut down with the sword in the land of Hubushna"
  "Teushpa, the Cimmerian" (II §530). An estimate, with OpenBible.info's
  outline.
- The Arkites: Tell Arqa, the Irqata of Amarna letter EA 100 and the Arka of
  Tiglath-pileser III (I §772).
- The Zemarites and the Sinites: Tell Kazel and Tell Sianu, for the Simirra
  and Siannu the same king lists with Arka, "which lie on the seacoast", as
  Genesis 10:17-18 lists the three with the Arvadite. Both estimates: Tell
  Kazel is a proposal for Simirra, and Sinite and Siannu share only their
  consonants and their company.
- Hazarmaveth: Hadramawt, which bears the name still, at Shabwa, the Sabata
  of Strabo's Chatramotitae (16.4.2).
- Lud: Lydia, the Luddi of Ashurbanipal's Gyges (II §784). An estimate, since
  the prophets also set Lud with Cush and Put beside Egypt (Ezekiel 30:5;
  Jeremiah 46:9), where Egypt's Ludim (Genesis 10:13) may be meant.

TIPNR gave Sheba and Seba one point in Ethiopia with no site. Sheba is now the
Sabaean kingdom of southern Arabia, at Marib, with OpenBible.info's outline:
the land of spices, gold and incense, which the kings of Assyria name from
Tiglath-pileser III to Sennacherib's "Karibi-ilu, king of Saba'" (II §440).
Seba, which the text sets with Egypt and Cush and apart from Sheba (Isaiah
43:3; 45:14; Psalm 72:10), is an estimate at Meroe, on Josephus's word that
it was once called Saba (*Antiquities* 2.10.2).

Twenty-two more are named only in the table, or are given no place by the
text. Their oldest witnesses were read through: the Septuagint's spellings,
Jubilees 8-9 and the Genesis Apocryphon, Josephus (*Antiquities* 1.6), the
Targums, Genesis Rabbah 37, Jerome, Saadia Gaon's Arabic, the Egyptian,
Assyrian, Ugaritic and Sabaean records, the Greek and Roman geographers and
the Arab ones. Eleven are placed on the most likely candidate, every one an
estimate, with the case and what tells against it in the record's `note`:

- Tiras: Lemnos, for the Tyrsenoi of the north Aegean (Herodotus 1.57;
  Thucydides 4.109) and Egypt's sea people Teresh, whose names have its
  consonants, and for the islands Jubilees 9:13 gives it. Josephus's Thracians
  share two consonants of three.
- Sabtah: Shabwa, the Sabata of Strabo (16.4.2) and Sabota of Pliny (6.32),
  all but the Septuagint's Sabatha. The city's own name, šbwt, is less like,
  and the land is already Hazarmaveth's.
- The Girgashites: Kursi, the Gergesa of Origen and Eusebius by the Sea of
  Galilee. The name is old (grgš at Ugarit), but the town is first heard of
  in the third century AD and may be named from the Septuagint.
- The Lehabim: the coast west of the Delta, as the Lubim (2 Chronicles 12:3;
  Nahum 3:9), Egypt's Libu. The spellings differ by a ה.
- The Naphtuhim: the Delta, because they stand next to the Pathrusim of
  Upper Egypt. No inscription has the name.
- The Casluhim: the road from Egypt to Gaza, at Mount Casius, because the
  Philistines came out "from there". The weakest of the eleven.
- Arpachshad: the lower Euphrates, for Ur of the Chaldees (Genesis 11:28),
  the כשד in the name, Jubilees 9:4 and Josephus. Arrapha (Kirkuk) has only
  the name's first half.
- Mash: the Syrian desert, for the Meshech of 1 Chronicles 1:17 beside Kedar
  (Psalm 120:5) and the desert Ashurbanipal crossed against the Kedarites,
  read by some as Mash. That reading was not confirmed in a current edition.
- Hul: the Hula valley, the same consonants in Aram's country, as Saadia
  renders it. The valley's name is first found in Josephus.
- Sheleph: al-Salaf in the Yemen highlands, a tribe and district of the Arab
  geographers (al-Hamdānī, Yāqūt), letter for letter. The witnesses are
  medieval.
- Hadoram: Dawram by Sanaa, the Dwrm of a Sabaean inscription as Glaser
  reports it. It lacks the name's first letter.

Eleven are left without a land. Riphath: Josephus's Paphlagonians have no
likeness of name and no ground given, and the rabbis say Adiabene. Sabteca:
the name has the shape of the Kushite king's, Shebitku (Sargon II's
Shapataku), which sets it in Cush but at no place; Jerome says its later name
is unknown. The Ludim: bowmen in Egypt's army (Jeremiah 46:9), with no
homeland known; the only attested Lud is Lydia, where Lud is pinned. The
Anamim: the "A-na-mi" once read in an Assyrian text is now read otherwise,
and the rest is late. Gether: Josephus says Bactria, Jerome Caria, Saadia
Beth Garmai, the Arabs Thamud; none has the name. Of Joktan's sons, Almodad
and Abimael have the form of Sabaean names but no place; Jerah ("moon") and
Diklah ("palm") are common words, matched only by a medieval fort Yarākh and
a palm grove Diqla; Obal is matched by a modern village ʿAbāl, with other
vowels; Jobab is reported as a Sabaean tribe yhybb (Glaser) whose seat is not
known. Their dwelling the text bounds as "from Mesha, as thou goest unto
Sephar" (Genesis 10:30).

Ten of those eleven are set with their families, since the table says of each
line that it is "after their families ... in their lands" (Genesis 10:5, 20,
31) and the families that can be placed do lie together: Joktan's sons in
southern Arabia, Gomer's in Asia Minor and Armenia. They are not given pins
of their own, which would claim a site, but are made the people of a family
land (`inhabitants` in `lands`): Almodad, Jerah, Diklah, Obal, Abimael and
Jobab of the "Dwelling of Joktan's sons", an added region whose outline is
drawn by hand round their placed brothers, as Genesis 10:30 bounds all
thirteen; Riphath of Gomer; Gether of Syria, Aram; the Ludim and the Anamim
of Egypt. The rule is used only within one father's sons: Noah's grandsons
lie far apart (Madai and Tarshish; Elam and Lud), and even among brothers the
Caphtorim dwell apart from Egypt. Sabteca is still left out, because Cush's
sons lie on both sides of the Red Sea and the family does not say which.

Magog, Meshech, Tubal, Tarshish, Ophir, Uzal, Raamah, and Nimrod's Accad,
Calneh and Resen keep OpenBible.info's lists of candidates, unweighed.

The places page's "Table of the nations" chip shows these lands with the
places the chapter names: `tableOfNationsPlaces` in the haqor app's
`places_page.dart`, the places of Genesis 10 and every place a person of the
chapter founds or inhabits.

## Gold mines

Three ancient gold workings are added as places, each also a find in
`artifacts.json`, which has its sources and is sited at the record. None is
named in the text; each bears on a land whose gold the text speaks of:

- Sakdrisi in Georgia, the oldest gold mine known, for the gold of Havilah
  (Genesis 2:11-12); it is among the places of "Eden and the ark".
- Mahd adh-Dhahab in the Hijaz, worked about 3,000 years ago by the date of
  its slag, which the geologists who dated it proposed for Ophir (1 Kings
  9:28). Ophir's own record is left as OpenBible.info has it.
- Jabal Mokhyat in southern Najd, placer workings of about 645 BC whose gold,
  on their surveyors' reckoning, went south to Sheba (Ezekiel 27:22).

Looked at and left out: the gold of Svaneti, which Strabo describes but no
dated working attests; Umm Garayat in the Wadi Allaqi, for the gold of Cush,
whose position was not confirmed; Bir Umm Fawakhir, the gold-working
settlement of the Turin papyrus map, which bears on no land the text names
for gold; and Al Maraziq in Yemen, with no confirmed position or date.
