# Haqor's own account of people

TIPNR describes most people in a formula ("Man living at the time before the
Flood"), which says nothing of who they were and cannot tell two people of one
name apart. Here and there it also records what the text does not say. Edit
`person_overrides.json` to describe a person as the text does, then run
`db gen-names` (or `db gen-runtime`).

Each entry of `people` amends one TIPNR record, a person or other named thing
(places are amended in `place_overrides.json`):

- `key` is the record's Haqor key (`7eanwoke@Gen.5.18`; see `NAME_KEYS.md`),
  and `name` its name, checked against the record so a
  changed key cannot amend another person.
- `note` says what was wrong with TIPNR's record and on what evidence it is
  changed. It is for whoever edits the file, not shown in the app.
- `syriac_form`, if given, adds the pointed Peshitta dictionary form in
  Hebrew script to the record’s registered spellings.
- `description`, if given, replaces TIPNR's: a few words saying who this is,
  shown under the name in the family tree, on word sheets and in the list of
  others of the same name. Where several people share a name, say what tells
  this one from the others: whose son, of which line.
- `summary`, if given, replaces TIPNR's: a list of lines, each a sentence or
  two of what the text says, with the verses that say it.
- `category`, if given, replaces TIPNR's class of the record: `Male`,
  `Female` or `Group` for a person, or one of its classes of other things
  (`Musical`, `Other`, `Star`, `Time`, `Title`), or one of
  Haqor's own: `God`, which is Yahweh's alone, `False god`, for the gods of
  the nations and their idols, `Angel` and `Animal`. TIPNR's `Supernatural`
  is not used: every record it files so is given another category. The app shows it on the name's
  page.
- `names`, if given, replace the other names the record goes by (see below):
  each a `name`, a `kind` and a `note` saying where the text gives the name
  and on what the identification rests. An empty list says it has none.
- `links`, if given, replace all of the record's links. Each is
  `[relation, key, flag]`: `relation` one of `father`, `mother`, `sibling`,
  `partner`, `child`; `key` the other record's; `flag` TIPNR's `a` (an
  ancestor rather than a parent), `d` (a people descended from them), `f` (a
  founder), `?` (uncertain), Haqor's `m` (a maker rather than a parent) or
  `s` (a father "as was supposed"), or empty. A link is one-sided: amend the
  other record too where it should change with it.
- `unlink` and `link`, in place of `links`, change a record with many links
  a link at a time: `unlink` drops the links it names, each `[relation, key]`,
  and `link` adds links after those left. A flag changes by unlinking a link
  and linking it again. A build fails if a link to drop is not there, or one
  to add already is.

`drops`, beside `people`, remove records the text has no person for: the
generations and wives TIPNR infers to make its tree join up, a second record of
one mountain. Each names the
record by `key` and `name`, with a `note` of why. Nothing may still link to a
dropped record, be amended in `people`, or have a word tagged as it: unlink it
on the other side, and retag its words (in `retags`, below), first. Haqor's records need not be
TIPNR's, one for one.

`retags`, beside `people`, move words TIPNR tags to the wrong record. Each
names the record tagged (`from`, with its `name`), the verses (`refs`), and
the record the words name instead (`to`); without `to` the words are left
naming no one, where Haqor has no record of the one they name. `note` says
why.

A build fails if an entry's key matches no record, its name differs, it amends
nothing, a link names an unknown relation, flag or record, a category is
unknown or the one the record has, a drop is still linked to, another name has
an unknown kind or is the record's own, any record's other name is without a
note, or a retag names a verse with no word of its record.

Say what the text says and cite it. A tradition the text does not carry may be
named as one, with its source, where a reader is likely to meet it; it is not
recorded as a link. Josephus is the exception for people and events in or near
his own lifetime (the Herods, the governors, the high priests of the first
century): what he records of them is kept as a link, with the passage cited,
unless he plainly passes on hearsay. Of far earlier history (Maacah, the
mother of Abijah) he is a tradition like any other.

## Other names

A record has one name, and many people have two: a name changed (Abram to
Abraham), another name borne beside the first (Solomon, Jedidiah), or one name
spelled two ways (Kenan, Cainan). The build keeps them in `name_other`, each
with its `kind`:

- `earlier`, a name borne before the record's own: Abram, Sarai, Hoshea;
- `later`, a name taken after it;
- `also`, another name borne beside it: Edom, Jedidiah, Belteshazzar;
- `spelling`, the same name written otherwise: Cainan, Salma;
- `perhaps`, the name of one who may be the same person, where the text does
  not say so: Sheshbazzar for Zerubbabel, Bedan for Barak. The app shows it
  as "Perhaps the same as", and the note gives both sides.

The app shows them under the person's description, and lists under "others
of the same name" every record sharing any of them, so the Jacob of Matthew
1:15 finds the patriarch, whose record is named Israel.

TIPNR gives no verse for a record's other names. It lists Hebrew forms, each
marked a name or a spelling, and the Greek names in its summary, and the
build reads those as candidates only: some 260 names on 220 records. None is
taken unread. Every other name is given in `names` here with its note, and
the build fails on a record TIPNR gives other names that no entry has gone
through, so a new edition of TIPNR cannot add one silently.

What a note says depends on what the name rests on:

- **The text says so**: "Tabitha, which translated is Dorcas" (Acts 9:36),
  "Kelaiah (that is, Kelita)" (Ezra 10:23), "Saul, who is also Paul". The
  note quotes it.
- **Two accounts of one thing**: the same list or story told twice with
  another name in the same place, as David's mighty men in 2 Samuel 23 and
  1 Chronicles 11, the returning families in Ezra 2 and Nehemiah 7, Jacob's
  grandsons in Genesis 46 and Numbers 26, or Kings beside Chronicles. The
  note gives both verses and what else the two share (the father, the town,
  the office). These are `also`, or `spelling` where the two are forms of one
  name (a short and a full form, or letters alike in Hebrew such as d and r).
- **A reading of the manuscripts**: the Hebrew as written against as read
  (Jehoaddin, Shamlai), or a name other Greek manuscripts have (Joseph for
  Joses). The New Testament text here is the received text, so Asa and Amon
  in Matthew 1 are not "Asaph" and "Amos", and Peter's father is Jonah.
- **TIPNR's own identification**: two names joined because the people might
  be one, with nothing in the text saying it. These are `perhaps`, and the
  note says what joins them and what does not: Sheshbazzar and Zerubbabel,
  Pul and Tiglath-pileser, Clopas and Alphaeus, Ethan and Jeduthun, Ahijah
  and Ahimelech the sons of Ahitub, Jonadab and Jonathan the sons of
  Shimeah, Barachiah and Jehoiada (Matthew 23:35).

Where TIPNR's identification is against the text, or has nothing for it, the
name is left out and the verse retagged:

- **Sargon** (Isaiah 20:1) was tagged as Sennacherib. The text names him once
  and joins him to no one.
- **Shallum the son of Josiah** was kept as a man apart, his one other verse
  (Jeremiah 22:11) given to Jehoiachin, and Josiah's firstborn Johanan
  (1 Chronicles 3:15) tagged as Jehoahaz. Jeremiah 22:11 says Shallum
  "reigned in place of Josiah his father" and was taken away not to return,
  which is Jehoahaz (2 Kings 23:30-34); and Jehoahaz was younger than
  Jehoiakim, the second son (2 Kings 23:31, 36). Both Shallum verses now name
  Jehoahaz; Shallum's own record is left, without links, pointing to him.
  The wife TIPNR inferred for Josiah as Shallum's mother is dropped.
- **Eshek** (1 Chronicles 8:39) was tagged as Eleasah; he is the brother of
  Azel, Eleasah's son.
- **Ephron** (2 Chronicles 13:19, written Ephrain), a town, was tagged as
  Joseph's son Ephraim.
- **Shimei** (1 Chronicles 25:17) was tagged as Obed-edom, to make a sixth
  son of Jeduthun (25:3 names five and counts six).
- **Ahzai** (Nehemiah 11:13) was tagged as Meshullam; he stands where
  1 Chronicles 9:12 has Jahzerah, and names him now.
- Names that are no one's name are dropped: Uzzah's "Perez-uzzah" (a place)
  and Gera's "Heglam" ("he carried them away"). Hermes and Hermas (Romans
  16:14) are two men, not one with two names. The Septuagint's additions
  (Bougeon, Edem, Hodoua) are not in the text.
- **Lucifer** was described as an angel. Isaiah 14 is a taunt against the
  king of Babylon (14:4), who is called a man (14:16); the record says so.

Still as TIPNR has them, and worth knowing: it keeps one record for the
Alphaeus who is father of James and the one who is father of Levi; for
Jezaniah the son of Hoshaiah and the son of the Maacathite; and for the
Rehum of Ezra 2:2 and the priestly house of Nehemiah 12:3. Each note says so.

Set by hand before this review:

## Adam to Abraham

The records of Genesis 1 to 11 are all described by hand: the line from Adam
through Seth to Noah, Cain's line, the nations of Genesis 10, and the line
from Shem to Terah's household.

- **Adam** has no parents. Luke's genealogy, which goes back from son to
  father, ends "Adam, of God" (Luke 3:38), so Yahweh is linked as his father
  with the flag `m`, which the app shows as "by creation". TIPNR made Eve his
  sister as well as his wife; she was built from his side (Genesis 2:21-23),
  and the sibling links are removed.
- **Noah's wife** is not named in the text (Genesis 6:18; 7:7, 13; 8:16, 18).
  TIPNR linked Naamah, the daughter of Lamech in Cain's line (Genesis 4:22), to
  Noah as wife and to Shem, Ham and Japheth as mother, each marked uncertain.
  The identification is Rabbi Abba bar Kahana's in Genesis Rabbah 23:3, where
  the other rabbis read her name otherwise; Jubilees 4:33 names Noah's wife
  Emzara. The text gives Naamah one clause and no descendants. The links are
  removed, and both summaries say why.
- **Shem, Ham, Japheth and Tubal-cain** were dated to the time of the
  patriarchs. The three sons were born before the flood and came through it
  (Genesis 5:32; 7:13); Tubal-cain is of Cain's line before it.
- **Eber's son Joktan** was marked uncertain. Genesis 10:25 says two sons were
  born to Eber, Peleg and Joktan.
- **Cainan** stands between Arpachshad and Shelah in Luke 3:36 alone; Genesis
  10:24 and 11:12-13 and 1 Chronicles 1:18 pass from Arpachshad straight to
  Shelah. TIPNR's links follow Luke, and are kept, since Luke's line holds
  every person of Genesis's in the same order; the three summaries say what
  each text has.
- **People of one name** are told apart in their descriptions and summaries:
  the two Enochs and the two Lamechs (Cain's line and Seth's), the two Nahors
  (Abraham's grandfather and brother), the two Havilahs and the two Shebas of
  Genesis 10 (Cush's line and Joktan's), Kenan and Luke's Cainan, and the
  Naamah of Genesis 4 and Rehoboam's mother.

## Abraham to David

The line from Abraham through Isaac, Jacob, Judah and Perez to Boaz, Jesse and
David is described by hand, with the households around it: Abraham's sons by
Hagar and Keturah, Nahor's and Ishmael's children, Esau's wives and sons, the
twelve sons of Jacob and their mothers, the sons of Judah and of Hezron, and
David's brothers, sisters and wives.

- **David's mother** is not named. TIPNR made the Nahash of 2 Samuel 17:25 a
  woman, the wife of Jesse and the mother of David and of all his brothers
  and sisters. The verse says only that Abigail was "the daughter of Nahash,
  sister of Zeruiah". Nahash keeps Abigail alone as a child, marked
  uncertain; Jesse has no wife recorded, and his sons no mother.
- **Abigail, the mother of Amasa,** was marked an uncertain sister of David.
  1 Chronicles 2:16 counts her and Zeruiah as sisters of Jesse's sons, so the
  sibling links are certain; her link to Jesse as father stays uncertain,
  with Nahash.
- **Rahab** was marked an uncertain mother of Boaz. Matthew 1:5 says "Salmon
  fathered Boaz by Rahab".
- **Tamar** was made the wife of Judah. She was the wife of Er and then of
  Onan, and Judah's daughter-in-law, whom "he did not know again" (Genesis
  38:26). Perez and Zerah still name Judah and Tamar as father and mother.
- **Ram's mother** is not named. TIPNR made Ephrathah the wife of Hezron and
  mother of Ram, from one reading of 1 Chronicles 2:24, where the Hebrew has a
  place, Caleb-ephrathah, and names Abijah as Hezron's wife. Ephrath is the
  wife of Caleb and mother of Hur (1 Chronicles 2:19). Ram was also dated to
  the united monarchy; he is of the generations in Egypt.
- **Adah, Esau's wife,** was dated before the flood, as the Adah of Genesis 4.
- **Jacob** is the record TIPNR names Israel, which the nation's name is
  tagged to as well. The name is kept, and the description begins "Jacob".
- **Esau's wives** are named differently in Genesis 26:34 and 28:9 and in
  36:2-3; TIPNR's merging of the two lists is kept, and Esau's summary says
  the lists differ.

## Jesus

TIPNR made Joseph the father of Jesus. His Father is God: "the holy one to be
born will be called the Son of God" (Luke 1:35), so Yahweh is linked as his
father, with Mary his mother. Joseph was his father "as was supposed" (Luke
3:23): Joseph's record keeps him as a child with the flag `s`, so the line of
Matthew 1 still reaches him, and the app says how.

Yahweh's record lists the two the text calls "of God" in a line of descent:
Adam, whom he formed, and Jesus, his Son. Adam is not linked as a brother of
Jesus: the text calls him a type of him, and Jesus "the last Adam" (Romans
5:14; 1 Corinthians 15:45), and Jesus is Adam's descendant (Luke
3:23-38). Both summaries say so.


## David to Jesus

Every descendant of David that TIPNR records is described by hand: David's
sons, the kings of Judah from Solomon to Zedekiah with their wives, mothers
and brothers, the house of Jeconiah to the end of 1 Chronicles 3, and the two
lines down to Joseph and Mary, Matthew's from Solomon and Luke's from Nathan.

- **Matthan and Jacob** had nine unnamed generations put between them,
  "inferred from the number of generations in Luke 3". Matthew 1:15 says
  "Matthan fathered Jacob", and 1:17 counts the generations. Jacob is linked
  as Matthan's son, and the nine records are dropped.
- **Jeconiah's sons** are the seven of 1 Chronicles 3:17-18. TIPNR made
  Shealtiel his son uncertainly and the other six sons of Shealtiel; Matthew
  1:12 says Jeconiah fathered Shealtiel, and the list is headed "the sons of
  Jeconiah".
- **Zerubbabel** had Pedaiah alone for a father, from 1 Chronicles 3:19.
  Everywhere else he is the son of Shealtiel (Ezra 3:2; Haggai 1:1; Matthew
  1:12). Both are linked, Shealtiel first, and the summaries say what each
  text has.
- **Luke's Shealtiel and Zerubbabel** (Luke 3:27, "of Neri") are records
  apart from Jeconiah's son and grandson, as TIPNR has them. The text does
  not say whether they are the same two men; each summary gives both sides.
- **Mary's parents** are not named. TIPNR made Heli her father, by an
  unnamed wife it makes Elizabeth's sister, with Salome a second daughter.
  Luke 3:23 writes "Joseph, of Heli". Heli is kept as Mary's father, marked
  uncertain, since Jesus is of David's seed according to the flesh (Romans
  1:3) and Luke's line is the one that could be hers; the wife is dropped,
  and Salome is no daughter of his. Salome stays Mary's sister, uncertainly (John 19:25 beside
  Mark 15:40).
- **Alphaeus** was an uncertain son of Jacob and brother of Joseph. That is
  Hegesippus on Clopas (Eusebius, Church History 3.11), with Clopas taken for
  Alphaeus; the links are removed.
- **Maacah, the mother of Abijah,** is "the daughter of Absalom" (2
  Chronicles 11:20-21; Abishalom in 1 Kings 15:2, 10) and "Micaiah the
  daughter of Uriel of Gibeah" (2 Chronicles 13:2). TIPNR joined the two by
  making Absalom's daughter Tamar the wife of Uriel, as Josephus does
  (Antiquities 8.10.1). Uriel stays her father; Tamar as his wife and her
  mother is marked uncertain.
- **Abihail** was made a wife of Rehoboam. 2 Chronicles 11:18-19 names one
  wife there, Mahalath, the daughter of Jerimoth and of Abihail, and goes on
  "she bore him sons".
- **Jehosheba** had Athaliah for a mother and Zechariah for a son. She is the
  daughter of King Jehoram and wife of Jehoiada (2 Kings 11:2; 2 Chronicles
  22:11); the text names neither her mother nor Zechariah's, and both links
  are marked uncertain.
- **The sons of Hananiah** are Pelatiah and Jeshaiah. 1 Chronicles 3:21 goes
  on "the sons of Rephaiah, the sons of Arnan, the sons of Obadiah, the sons
  of Shecaniah" without saying whose sons those four were; TIPNR made them
  Hananiah's, and the links are marked uncertain.
- **Solomon's wife, Pharaoh's daughter,** had Tahpenes for a mother, who is
  the queen of the Pharaoh that sheltered Hadad (1 Kings 11:19). **Jerimoth**,
  David's son, had David's Jerusalem wives for a mother; he is in none of the
  lists of David's sons. Both links are removed.
- Matthew leaves out Ahaziah, Joash and Amaziah after Joram, and Jehoiakim
  after Josiah (Matthew 1:8, 11); TIPNR's links follow Kings and are kept,
  and the summaries of Jehoram, Josiah and Jehoiakim say so.
- The names of Luke's line are TIPNR's (Josech, Joda, Joanan, Menna), where
  the received text has Joseph, Judah, Joanna and Menan (Luke 3:26-27, 31).

## Moses to Saul

Levi's sons and the house of Amram, Moses and Aaron with their wives and
sons, Joshua and Caleb, the judges from Othniel to Samson with their fathers
and sons, the household of Elimelech, Eli and his sons, Samuel and his
parents, and the house of Saul with Abner.

- **Eli's father** is not named. TIPNR hung four unnamed generations from
  Ithamar down to him, "inferred from 1 Kings 2:27". That his house is of
  Ithamar the text gives: Abiathar, of Eli's line (1 Samuel 14:3; 22:20), was
  put out to fulfil the word against Eli's house (1 Kings 2:27), and his son
  Ahimelech is "of the sons of Ithamar" (1 Chronicles 24:3, 6). Eli is linked
  to Ithamar as an ancestor (flag `a`), and the four records are dropped.
- **Ehud** was made a son of Benjamin's son Gera. He is "the son of Gera, the
  Benjamite" (Judges 3:15), of that clan; Gera is linked as an ancestor. The
  five "sons of Ehud" of 1 Chronicles 8:6-7, where the name is written with
  heth for he, are marked uncertain.
- **Kenaz** was a son of Jephunneh and brother of Caleb. "Othniel the son of
  Kenaz, Caleb's younger brother" (Judges 1:13) may say it of either; the
  link is marked uncertain.
- **Elimelech** was an uncertain son of Salma. The text names no father of
  his; the link is removed.
- **Kish and Ner** had Maacah for a mother, the wife of the father of Gibeon
  (1 Chronicles 8:29-30), since TIPNR keeps one record for that man, Jeiel,
  and for Abiel. The links are marked uncertain; the record itself is still
  one, with Jeiel given as a name Abiel perhaps bears.
- **Abimelech** is called a judge by TIPNR; the lords of Shechem made him
  king (Judges 9:6), and his description says so. **Lappidoth** was classed a
  woman; Deborah is his wife (Judges 4:4), and his category is amended.

## The New Testament

Every person and group the New Testament names is described by hand: the
apostles and their families, the households of Bethany and of Zechariah, the
Herods, the governors and high priests, Paul's companions and the people he
greets, the parties (Pharisees, Sadducees, Herodians) and the gods of Lystra
and Ephesus.

- **Inferred people** are dropped: a father of Elizabeth, of Barnabas, of
  Lazarus, of Eunice, and a husband of Mary the mother of Mark. TIPNR made
  them to join records the text does not join. Mary the mother of Mark is not
  Barnabas's sister; Mark is his cousin (Colossians 4:10), through whom is
  not said. Timothy's father, "a Greek" (Acts 16:1), is kept.
- **Lois** is Timothy's grandmother (2 Timothy 1:5), on whose side is not
  said; her link to Eunice is uncertain.
- **The Herods**: the text gives Herod the king a son Archelaus (Matthew
  2:22), and Herod the tetrarch his brothers Philip, the husband of Herodias
  (Mark 6:17) and the tetrarch of Ituraea (Luke 3:1). The rest of the family
  is Josephus's, and kept: Herod the Great as father of the tetrarchs
  (Antiquities 17.1.3), Herodias as sister of the Herod of Acts 12 and mother
  of Salome, who married Philip the tetrarch (18.5.4), and Agrippa, Bernice
  and Drusilla as that Herod's children (19.9.1). The text calls Salome only
  "the daughter of Herodias".
- **Salome** at the cross (Mark 15:40) and **the mother of Zebedee's sons**
  (Matthew 27:56) are one record in TIPNR; her links to James and John are
  uncertain. So are Matthew's to James and Joses, which rest on Levi's father
  Alphaeus being James's, and on him being the husband of the Mary at the
  cross.
- **Judas of James** (Luke 6:16) may be son or brother; the link is uncertain.
- **Simon the tanner** was keyed by Acts 8:13, a verse of Simon the sorcerer;
  the verse is retagged.

Still as TIPNR has them: Simon the leper of Bethany keeps Luke 7's Simon the
Pharisee, and Alphaeus keeps Cleopas of Luke 24:18 and Clopas of John 19:25;
each summary says the text does not join them.

## The kings of Israel and the prophets

Every king of the ten tribes from Jeroboam to Hoshea, with Jezebel, and every
prophet TIPNR names, from Balaam to Malachi, is described by hand, with the
fathers, wives and children the text gives them: Isaiah's and Hosea's
children, Baruch and Seraiah, Huldah's husband, Zephaniah's line.

- **Hilkiah's father** is not named. TIPNR made one to join Hilkiah and
  Shallum as brothers, Shallum being Jeremiah's uncle (Jeremiah 32:7); the
  father is dropped and the two are left brothers.
- **Joash, "the king's son"** (1 Kings 22:26), to whom Ahab handed Micaiah,
  was made a son of Ahab and Jezebel. The phrase is used of others whose
  fathers are not kings in the text (Jeremiah 36:26; 38:6); his links are
  marked uncertain.
- **Hosea's children**: Gomer "bore him a son", Jezreel (Hosea 1:3); of
  Lo-ruhamah and Lo-ammi the text says only that she bore them (1:6, 8).
  Hosea's links to those two are marked uncertain.
- **Nathan's sons** Azariah and Zabud (1 Kings 4:5) are not said to be the
  prophet's; the links are marked uncertain.
- **Deborah, Rebekah's nurse** (Genesis 35:8), and **Iddo, the head at
  Casiphia** (Ezra 8:17), were called a prophetess and a prophet.
- **Hanani** keeps one record for Jehu's father and the seer who rebuked Asa:
  "Jehu the son of Hanani the seer" (2 Chronicles 19:2) may give the title to
  either. **Daniel** keeps Ezekiel's Danel (Ezekiel 14:14, 20; 28:3).

## The nations around Israel

The kings, princes and officials of the nations the text names are described
by hand, with their families: Aram of Damascus and Zobah, Hamath, Tyre,
Ammon, Moab, Midian, Amalek, the Amorites beyond the Jordan, Gath and Gerar,
the kings of Genesis 14, Edom with the Horites of Genesis 36, Egypt and
Cush, Assyria, Babylon with the court of Daniel, and Persia with the court
of Esther and the officials of Ezra and Nehemiah; and the foreigners of
Israel's own story, from Ephron the Hittite and Hamor the Hivite to Goliath
and the giants of Gath, Uriah the Hittite, Doeg, Ittai, Ornan and
Ebed-melech, with Gedaliah and the captains of his day.

- **Shimeath's husband** is not named. TIPNR made one, as father of Jozacar,
  who killed King Joash; the text names his mother alone, "Shimeath the
  Ammonitess" (2 Kings 12:21; 2 Chronicles 24:26). The husband is dropped.
- **Eliphaz's wife and Matred's husband** are not named. TIPNR made a
  wife of Eliphaz as mother of all his sons but Amalek, whose mother Timna is
  the one named (Genesis 36:11-12), and a husband of Matred as father of
  Mehetabel, "the daughter of Matred, the daughter of Mezahab" (36:39). Both
  are dropped.
- **Mamre, Eshcol and Aner** had a father TIPNR inferred to join them; the
  text calls them brothers (Genesis 14:13), and the father is dropped.
- **Zohar** of 1 Chronicles 4:7, one of the sons of Helah of Judah (written
  Izhar, read Zohar), was tagged as the Hittite father of Ephron; the verse
  is retagged to his own record.
- **Ariel** (2 Samuel 23:20) was dated to the exile and return; the two
  "ariels of Moab" Benaiah struck down are of David's day.
- **Tahpenes** and her sister had a father TIPNR inferred to join them; the
  text calls them sisters (1 Kings 11:19), and the father is dropped.
- **Bithiah** (1 Chronicles 4:18) was an uncertain wife of Mered; the verse
  says she is "the daughter of Pharaoh, whom Mered took".
- **Jarha** the Egyptian married Sheshan's daughter, who is not named
  (1 Chronicles 2:34-35). TIPNR took her for Ahlai, Sheshan's one child named
  (2:31); the links are marked uncertain.
- **The kings of Persia** had a family TIPNR took from outside the text, and
  wrongly: Darius the Mede a son of Xerxes and Vashti and brother of
  Artaxerxes, Ahasuerus a son of Darius (Ezra 4:5), Artaxerxes his son by
  Vashti. Ezra 4:5-7 names the kings in turn, and says nothing of fathers
  and sons; Daniel 9:1 calls Darius the Mede "the son of Ahasuerus, of the
  seed of the Medes", and nothing joins that Ahasuerus to Esther's Persian
  king. The links are removed, Daniel 9:1 is retagged, and Esther is linked
  as Ahasuerus's wife, which TIPNR had not done.
- **Belshazzar** is linked to Nebuchadnezzar as his son, uncertainly: the
  text calls Nebuchadnezzar his father (Daniel 5:2, 11, 13, 18, 22), where
  "father" may name a forefather or a predecessor.
- **Zeresh** is Haman's wife (Esther 5:10); the text does not say she is the
  mother of his ten sons, and the links are uncertain. Nor is Tobiah's son
  Jehohanan said to be the son of Shecaniah's daughter (Nehemiah 6:18).
- **Adrammelech and Anammelech**, the gods of Sepharvaim (2 Kings 17:31),
  and **Michael**, "one of the chief princes" (Daniel 10:13), were classed as
  men. **Rab-saris** and **Rab-mag** of Jeremiah 39 are titles, borne by
  Sarsechim, Nebushazban and Nergal-sharezer.

Still as TIPNR has them, with the reason in each summary: one record for the
Ben-hadad son of Tabrimmon of Asa's day and the Ben-hadad of Ahab's (1 Kings
20, whose father fought Omri, 20:34); one for the Abimelech of Gerar of
Abraham's day and of Isaac's (Genesis 20; 26); one for Achish son of Maoch,
David's host, and Achish son of Maacah of Solomon's third year (1 Kings
2:39); one for the Pharaoh whose daughter Solomon married and the Pharaoh who
sheltered Hadad (1 Kings 11:18-22); and Hophra keeps the Pharaoh of Ezekiel
29-32, whom the text does not name. The three records of Nahash of Ammon
(Saul's enemy, Hanun's father, Shobi's father) stay three; the text does not
join them. In Genesis 36 TIPNR keeps one record for Timna the concubine of
Eliphaz and Timna the sister of Lotan (36:12, 22), and one for Anah son of
Zibeon and Anah son of Seir (36:20, 24).


## The kingdom of David and Solomon

David's mighty men in both lists (2 Samuel 23; 1 Chronicles 11), with the
sons of Zeruiah and Benaiah; the men who came over to David at Ziklag and in
the wilderness (1 Chronicles 12); and the captains of the months, the
leaders of the tribes and the stewards of his property (1 Chronicles 27).
TIPNR dated most of the Chronicler's names to the divided monarchy.

- **Zeruiah's husband** is not named. TIPNR made one, as father of Joab,
  Abishai and Asahel; the text names their mother alone, and says only that
  Asahel was buried in his father's tomb at Bethlehem (2 Samuel 2:32). He
  is dropped. So is the father it made for **Joel and Nathan**, whom 1
  Chronicles 11:38 calls brothers, and a son it made from "the sons of
  Jashen" (2 Samuel 23:32), who are not named.
- **Adino** (2 Samuel 23:8) was a man apart from Jashobeam. The verse says
  of Josheb-basshebeth, "he was Adino the Eznite"; the word is retagged to
  Jashobeam, and the name is one he bore.
- **Hagri** was classed a warrior, the father of Mibhar. The record's words
  are the Hagrites, a people (1 Chronicles 5:10, 19-20; Psalm 83:6), and
  Mibhar is "the son of the Hagrite" (11:38); the category is amended and
  the link removed.
- **Jashobeam** son of Zabdiel, captain of the first month (1 Chronicles
  27:2), is linked to the chief of the mighty men uncertainly. Most of the
  captains of the months are men of the thirty, but the text does not say
  it of him.

David's court is described by hand too: Ahithophel and Hushai, Ziba,
Machir and Barzillai, Shimei son of Gera, Sheba son of Bichri, Jonadab, the
recorder and secretaries, Ish-bosheth's murderers, Abishag, Nabal, Palti,
and the house of Abinadab that kept the ark.

- **Jonathan, "David's uncle"** (1 Chronicles 27:32), was tagged as Jonadab,
  who is David's nephew, the son of his brother Shimeah (2 Samuel 13:3).
  The verse is retagged to no one. TIPNR's joining of Jonadab to Jonathan
  son of Shimeah, the giant-killer (2 Samuel 21:21), is kept as "perhaps".
- **Fathers of Solomon's officers** were taken for David's men of the same
  name: Hushai the Archite for Baana's father (1 Kings 4:16), Seraiah the
  secretary for Shisha, father of Elihoreph and Ahijah (4:3), Ahilud for
  both Jehoshaphat's and Baana's father (4:12), and Shimei of 1 Kings 1:8
  for the son of Ela (4:18). The links are marked uncertain.

Where the two lists of mighty men have different men in one place (Paarai
and Naarai, Eliphelet and Eliphal, Bani and Mibhar, Igal and Joel), TIPNR's
two records are kept, and each summary names the other.

The priests and singers of David's day: Abiathar and Zadok with their
fathers and sons, Ahimelech of Nob, Samuel's forefathers, Heman, Asaph and
Jeduthun with their sons and the twenty-four lots of the singers (1
Chronicles 25), and the Levites, singers, gatekeepers and priests who
brought up the ark (1 Chronicles 15-16).

- **Jeduthun** was linked to Kishi as his father. 1 Chronicles 6:44 makes
  Kishi the father of Ethan, who stands with Heman and Asaph where Jeduthun
  stands from 16:41; TIPNR takes the two for one man, and the link is
  marked uncertain.
- **The sons of Heman and of Jeduthun** in Hezekiah's day (2 Chronicles
  29:14) were linked as their sons. They are of their line, and are linked
  as descendants (flag `a`).
- **Obed-edom** keeps one record for the Gittite in whose house the ark
  stayed (2 Samuel 6:10-12) and the Levite gatekeeper and harpist of
  Chronicles, whom the Chronicler seems to mean as one man (God "blessed
  him", 1 Chronicles 13:14; 26:5). His link to Jeduthun rests on
  "Obed-edom the son of Jeduthun" (16:38), where the verse names Obed-edom
  twice, and is marked uncertain, with his links to Jeduthun's sons.

Still as TIPNR has them, with the reason in each summary: one record for
Benaiah the Levite who played the lyre and Benaiah the priest who blew the
trumpet (1 Chronicles 15:18, 24), for Chenaniah of the carrying of the ark
and Chenaniah the Izharite (15:22; 26:29), and for Asaph's father Berechiah
and the gatekeeper of the ark (6:39; 15:23).

The divisions David made of the Levites, the twenty-four courses of the
priests, the gatekeepers and the treasurers (1 Chronicles 23-24; 26), which
TIPNR dated to the divided monarchy, are described as of his day.

- **Jeshua the son of Jozadak** (Ezra 10:18) was tagged to the head of the
  ninth course of priests under David (1 Chronicles 24:11), and Jozadak made
  his father. He is the high priest of the return, Joshua the son of
  Jehozadak (Ezra 3:2; Haggai 1:1); both words are retagged to the high
  priest and his father, and the record of Jozadak is left pointing to
  Jehozadak.
- **Shelomoth**, the treasurer of the dedicated gifts (1 Chronicles 26:25),
  was classed a woman. "This Shelomoth and his brothers" (26:26); the name
  is written Shelomith.

Still as TIPNR has them: Harim keeps the sons of Harim among the priests and
among the people (Ezra 10:21, 31); Zechariah the son of Meshelemiah keeps
the Zechariah of the singers and the priest of the trumpets (1 Chronicles
15:18, 24); and Jehiel the Gershonite keeps Jahath the son of Libni (6:20,
43) as a name he perhaps bore.

Solomon's officials and his twelve officers over Israel (1 Kings 4), the
wise men he surpassed (4:31), Agur the son of Jakeh (Proverbs 30:1), and
the name some read in Song of Songs 6:12.

- **Solomon's daughters** Taphath and Basemath had a mother TIPNR inferred;
  the text names their father alone (1 Kings 4:11, 15). She is dropped.
- **Fathers of Solomon's officers** taken for other men of the name are
  marked uncertain on both sides (see above): Geber son of Uri as the father
  of Ben-geber (4:13, 19), and Mahol as the father of Ethan the Ezrahite,
  where "the sons of Mahol" are Heman, Calcol and Darda (4:31).
- **Azariah "the son of Zadok"** (4:2) keeps Azariah the son of Ahimaaz,
  Zadok's son (1 Chronicles 6:9), as TIPNR has him.

The rest of the records TIPNR dates to the united monarchy: Saul's
forefathers (1 Samuel 9:1), the house of the father of Gibeon (1 Chronicles
8:29-32; 9:35-38), Micah son of Mephibosheth and his sons, and the sons of
Jerahmeel (2:25-26).

- **Abiel** keeps Jeiel, "the father of Gibeon", as a name he perhaps bore
  (see Moses to Saul); his links to Maacah and to the sons of the father of
  Gibeon, and theirs to him, are marked uncertain, as Kish's and Ner's to
  Maacah already were.
- **Jerahmeel's first wife** is not named. TIPNR made one, as mother of
  Ram, Bunah, Oren, Ozem and Ahijah, from "Jerahmeel also had another wife"
  (1 Chronicles 2:26); she is dropped. Ahijah, the last named in 2:25, may be
  read as the first wife.
- **Hodiah and Naham** had a father TIPNR inferred to make them siblings,
  from "the wife of Hodiah, the sister of Naham" (1 Chronicles 4:19), which
  may make Hodiah the wife or her husband. The father is dropped and the
  sibling link marked uncertain.

The house of Judah in 1 Chronicles 2: the sons of Jerahmeel, Sheshan's line
through his Egyptian servant Jarha, the houses of Caleb the son of Hezron by
his wives and concubines, Hur and his sons, and Machir, Gilead and Jair of
Manasseh, whom Hezron's marriage brings into Judah's list.

- **A wife of Hezron**, whom TIPNR inferred as the mother of Jerahmeel and
  Caleb, is dropped. His wives named are the daughter of Machir and Abijah
  (1 Chronicles 2:21, 24).
- **The sons of Jahdai** (2:47) were made Caleb's sons, with Jahdai his wife
  marked uncertain. The verse does not join Jahdai to Caleb; the sons' links
  to him are marked uncertain too.
- **Jerioth** (2:18) was made the mother of Mesha, Caleb's firstborn (2:42),
  on no verse; the link is dropped.
- **Mareshah, "the father of Hebron"** (2:42), keeps Mesha for his father,
  marked uncertain, and **Hammath, "the father of the house of Rechab"**
  (2:55), keeps Rechab for his son, marked uncertain: the house's forebear,
  not his father.
- **Mesha** (2:42) is described, though the word naming him there is not
  tagged to him.

Still as TIPNR has them: one Hur for the man who held up Moses's hands and
for Bezalel's grandfather, the son of Caleb and Ephrath; and Achsah the
daughter of Caleb (2:49) kept apart from Achsah the daughter of Caleb the son
of Jephunneh (Joshua 15:16).

The rest of Judah and Simeon in 1 Chronicles 4: the clans of the Zorathites,
the sons of Ashhur the father of Tekoa by Helah and Naarah, Jabez and his
prayer, the men of Recah, the house of Mered and Bithiah the daughter of
Pharaoh, the sons of Shelah, the line of Shaul son of Simeon, the chiefs of
Simeon who took the pasture of Gedor in Hezekiah's day, and the sons of Ishi
who went to Mount Seir. With them, the sons of Simeon who went down to Egypt
(Genesis 46:10).

- **A wife of Simeon**, whom TIPNR inferred as the mother of all his sons
  but Shaul, is dropped. Shaul's mother, "the Canaanite woman", is the only
  one named (Genesis 46:10).
- **The Zerahites of Judah** (Numbers 26:20; Joshua 7:17; 1 Chronicles
  27:11, 13), Achan's clan and David's captains Sibbecai's and Maharai's,
  were tagged to Zerah the son of Simeon, and are retagged to Zerah the son
  of Judah.
- **Soco** (2 Chronicles 11:7; 28:18), the town Rehoboam fortified and the
  Philistines took, was tagged to Soco the son of Heber (1 Chronicles 4:18);
  the words are retagged to Socoh of the lowland.
- **Harum**, father of Aharhel (4:8), was made a son of Koz; the link is
  marked uncertain.
- **Ishbah** (4:17) keeps Mered and Bithiah for his parents, marked
  uncertain as his brother and sister Shammai's and Miriam's already were:
  the verses do not say whose "she" and "his" are.

The tribes east of the Jordan in 1 Chronicles 5: the sons of Reuben and the
line of Beerah whom Tiglath-pileser carried away, the chiefs of Gad enrolled
under Jotham and Jeroboam, and the heads of the half-tribe of Manasseh. With
them, the line of the high priests from Eleazar to the exile (6:1-15,
Hebrew 5:27-41), Manasseh the son of Joseph, and Ezra.

- **Ezra** was made the son of Seraiah the chief priest, whom Nebuchadnezzar
  killed at Riblah (2 Kings 25:18-21), and so Jehozadak's brother. He came up
  under Artaxerxes, and "Ezra the son of Seraiah" (Ezra 7:1) is of his line;
  the link is marked as to an ancestor, and the brother dropped.
- **Gemariah the son of Hilkiah**, Zedekiah's envoy (Jeremiah 29:3), was made
  the son of Hilkiah the high priest; the link is marked uncertain.

Still as TIPNR has them: Meraioth the son of Zerahiah keeps the Meraioth
that 1 Chronicles 9:11 and Nehemiah 11:11 set between the later Ahitub and
Zadok.

The Levites of 1 Chronicles 6 (Hebrew 6:1-38): the lines of Gershom, Kohath
and Merari, and the forefathers of Heman, Asaph and Ethan the singers, with
Korah who rose against Moses, his sons, and Ephraim the son of Joseph. The
records keep the names TIPNR gives the men of the first lines in the
singers' lines (Iddo as Adaiah, Jeatherai as Ethni, Joah as Ethan, Uriel as
Zephaniah, Uzziah as Azariah, Shaul as Joel), and each summary says which
the other list has.

The northern tribes of 1 Chronicles 7: Issachar's sons and the house of
Tola, Benjamin's sons Bela, Becher and Jediael and their houses, Naphtali's
sons, Machir's house in Manasseh with Zelophehad and his daughters, the line
of Ephraim to Joshua, and the house of Asher, with the sons of Jacob's sons
who went down to Egypt (Genesis 46).

- **A husband of Hammolecheth**, inferred as father of Ishhod, Abiezer and
  Mahlah (7:18), is dropped.
- **Maacah, Machir's wife**, was made the daughter of Ir and sister of
  Huppim and Shuppim, one reading of 7:15; the link to Ir is marked
  uncertain.

Still as TIPNR has them: Helem (7:35) as Hotham, Shual as Ulla and Ithran
as Jether (7:37-39); Asriel "the son of Manasseh" (7:14) apart from Asriel
the son of Gilead (Numbers 26:31); and Hushim "the son of Aher" (7:12)
apart from Hushim the son of Dan (Genesis 46:23).

The house of Benjamin in 1 Chronicles 8: Bela's sons, Shaharaim's in Moab,
the heads of Aijalon and of Jerusalem, and the later line of Saul from
Jehoaddah to the archers of Ulam. With them, the sons of Benjamin who went
down to Egypt (Genesis 46:21).

- **Binea's line** (8:37; 9:43), "Raphah his son, Eleasah his son, Azel his
  son", was made four brothers, sons of Binea. Each is now the son of the one
  before.
- **Ulam, Jeush and Eliphelet** (8:39) were made Eleasah's sons; they are the
  sons of Eshek, Azel's brother, and so his grandsons. Their links to him are
  marked as to an ancestor. Eshek has no record (see the retag of 8:39).

The first to live again in Jerusalem, in 1 Chronicles 9 and their fellows
in Nehemiah 11: the men of Judah and Benjamin, the priests of the houses of
Pashhur and Immer, the Levites of Asaph's and Jeduthun's lines, and the
gatekeepers under Shallum.

- **Shallum, the chief gatekeeper** (9:17), had no father, though he is "the
  son of Kore, the son of Ebiasaph, the son of Korah" (9:19). **Kore**, dated
  to the wilderness as Ebiasaph's son, is the father of Meshelemiah, David's
  gatekeeper (26:1). Kore is now linked to Meshelemiah as father and to
  Shallum as forefather, and Ebiasaph to Kore as forefather.
- **Malchijah, Pashhur's father** (9:12), was made the son of "Hammelech",
  "the king" of Jeremiah 38:6; the link is marked uncertain.

The rest of the Levites of David's divisions (1 Chronicles 23-24) whom TIPNR
dated to the wilderness, Elizaphan the son of Uzziel, and Nacon of the
threshing floor. With them every record named in 1 Chronicles is described.

- **Shebuel "the son of Gershom, the son of Moses"** was over the treasuries
  under David (1 Chronicles 26:24); his link to Gershom is marked as to an
  ancestor.

Those who came up from the exile with Zerubbabel (Ezra 2; Nehemiah 7): the
leaders, Joshua the high priest among them, and the forefathers of the
families of the people, the priests, Levites, gatekeepers, temple servants
and sons of Solomon's servants, and of those who could not prove their
descent. Each family's summary names where the text meets its sons again,
in Ezra 8 and 10 and in Nehemiah.

Still as TIPNR has them: Rehum of the leaders (Ezra 2:2) keeps the priest
Rehum and Harim of Nehemiah 12:3, 15 and 10:5; Seraiah of the leaders keeps
the priest Seraiah of Nehemiah 12:1, 12 and 10:2; and Elam keeps "the other
Elam" (Ezra 2:31).

Those who came up with Ezra (Ezra 8): the heads of fathers' houses and the
men with them, the leaders he sent to Iddo for Levites, the Levites who came
to him at Ahava, and the priests and Levites who received the silver and
gold in Jerusalem; and Henadad, whose sons oversaw the building of the house
(3:9).

- **Shelomith the son of Josiphiah** (8:10), head of a fathers' house of 160
  men, was classed a woman.

Still as TIPNR has them: Parosh of Ezra 8:3 apart from Parosh of 2:3, though
they are one forefather; three records for the three men named Elnathan in
8:16, all of whose words are tagged to the first; and Meremoth the son of
Uriah keeping the Meremoth who came up with Zerubbabel (Nehemiah 12:3, 15).

Those who had married foreign wives (Ezra 10): Shecaniah who first confessed
it, Jehohanan to whose chamber Ezra withdrew, the four who stood against the
putting away, and the priests, Levites, singers, gatekeepers and men of
Israel named in the list. With them every record named in Ezra is described.

Nehemiah and the builders of the wall (Nehemiah 1-7): Nehemiah, his brother
Hanani and father Hacaliah, Asaph the keeper of the king's forest, Eliashib
the high priest and those who repaired the wall and its gates, Shemaiah the
hired prophet and Noadiah the prophetess, Tobiah's kin by marriage, and
Hananiah the governor of the castle.

Still as TIPNR has them: three records for Eliashib, the high priest who
built the Sheep Gate (3:1), the son of Joiakim (12:10) and the priest who
gave Tobiah a chamber (13:4), and two for Henadad, the father of Bavvai and
of Binnui (3:18, 24).

The reading of the law, the confession and the covenant (Nehemiah 8-10):
those who stood beside Ezra on the platform, the Levites who helped the
people understand and led the confession, and the priests, Levites and
heads of the people who set their seal to the covenant (10:1-27, Hebrew
10:2-28). Many of the sealers bear the names of houses of the return or of
heads of the priests who came up with Zerubbabel; each summary says so, and
where TIPNR keeps the sealer and the head of the house in one record.

The rest of Nehemiah (11-13): those who lived in Jerusalem and their
overseers, the heads of the priests and Levites who came up with
Zerubbabel and of their houses in the days of Joiakim, the high priests
from Joiakim to Jaddua, those who went in the processions at the
dedication of the wall, Eliashib who lodged Tobiah, and Nehemiah's
treasurers. With them every record named in Nehemiah is described.

- **The kinsmen of Zechariah the trumpeter** (12:36), Shemaiah, Azarel,
  Milalai, Gilalai, Maai, Nethanel, Judah and Hanani, were made sons of his
  father Jonathan; "his kinsmen" need not be brothers, and the links are
  marked uncertain.
- **The son of Joiada** who married Sanballat's daughter (13:28) is
  described as the text has him, unnamed.

Four records of Ezra and Nehemiah with no word tagged to them: Bani the
forefather of Uthai (1 Chronicles 9:4), Zabbai the father of Baruch
(Nehemiah 3:20, whose word is tagged to Zaccai), Asen, a name the Greek
alone gives in Nehemiah 10:19, and Jeremoth of the sons of Bani (Ezra
10:29).

- **Jeremoth**, written Ramoth (Ezra 10:29), was tagged to the town
  Baalath-beer, Ramoth of the Negeb; the word is retagged to him.

The rest of 2 Chronicles and its parallels in Kings: Zerah the Cushite,
Jehoshaphat's teachers and commanders, Zedekiah the son of Chenaanah and
Amon of Samaria, Jahaziel and Eliezer the prophets, Jehoiada's commanders,
Mattan the priest of Baal, Uzziah's officers and Azariah who withstood
him, the chiefs of Ephraim who sent Judah's captives home, the Levites of
Hezekiah's cleansing and contributions, Shaphan the secretary and those
sent to Huldah, and the Levites of Josiah's repairs and Passover. With them
every record named in 2 Chronicles is described.

- **A father of Conaniah and Shimei** (2 Chronicles 31:12), inferred to
  make them brothers, is dropped; the verse calls Shimei his brother.

Still as TIPNR has them: one Conaniah for the Levite over Hezekiah's
contributions and the chief of the Levites at Josiah's Passover (31:12;
35:9); and two records for Joah, the son of Zimmah and the father of Eden
(29:12).

The rest of Numbers: the leaders of the tribes and their fathers (Numbers
1-2, 7, 10), the chiefs of the Gershonites and Merarites, Eldad and Medad,
the twelve spies and their fathers, Dathan, Abiram and On, Zimri the son of
Salu, the sons of Gad, Zebulun and Dan who went down to Egypt and their
clans, Gilead's sons and Zelophehad's daughters, Nobah, and the leaders
chosen to divide the land (Numbers 34). With them every record named in
Numbers is described.

The rest of Jeremiah: the two Pashhurs, Zephaniah the second priest,
Hananiah of Gibeon and the lying prophets in Babylon, Shemaiah the
Nehelamite, the Rechabites and Jonadab their father, the officials who
heard Jeremiah's scroll and Jehudi who read it to the king, those sent to
seize Baruch and Jeremiah, the officials who had him imprisoned and thrown
into the cistern, the captains who came to Gedaliah, and Jeremiah of Libnah.
With them every record named in Jeremiah is described.

Still as TIPNR has them: Jezaniah the son of Hoshaiah (Jeremiah 42:1) as
Jaazaniah the son of the Maacathite (2 Kings 25:23), and Malchiah the
father of Pashhur keeping "the king's son" of Jeremiah 38:6.

The last records TIPNR described "living at the time of" an age: those of
Genesis, Exodus and Leviticus (Eliezer of Damascus, Hirah, Shiloh, the
midwives Shiphrah and Puah, Izhar's and Uzziel's sons, Putiel, Oholiab,
Shelomith the daughter of Dibri, Lot's wife and daughters), of Kings and
Isaiah (Tibni, Shemer, Hiel and his sons, Obadiah, Naboth, Baal-zebub,
Gehazi, Uriah the priest, Eliakim, Shebna and Joah, the kings' mothers'
fathers), of Ezekiel, Amos and Zechariah, and Job, his friends and his
daughters.

- **Baal-zebub**, the god of Ekron (2 Kings 1:2), is classed a deity, and
  **Oholah and Oholibah**, Samaria and Jerusalem in Ezekiel's parable
  (Ezekiel 23:4), as other named things.

The records TIPNR described in its other formulas, "living before Israel's
Monarchy", "Man or town at the time of" and "People living in": Achan and
his fathers, the sons of Zerah, the kings Joshua defeated, the oppressors
and enemies of the days of the judges (Cushan-rishathaim, Eglon, Jabin,
Sisera, Oreb and Zeeb, Zebah and Zalmunna), Heber and Jael, Gaal and Zebul,
Micah of Ephraim and Jonathan the Levite, the house of Heber of Asher, the
names in Chronicles that may be towns, the Parthians and the Scythians.
With them no record keeps a TIPNR formula for its description.

- **Jashar** (Joshua 10:13; 2 Samuel 1:18) is a book, not a man, and is
  classed as another named thing.

Summaries for the records first given only a description: those of
Genesis (Cain's line, the table of the nations, Nahor's, Keturah's and
Ishmael's sons, Esau's wives and sons, Jacob's sons and daughter, Levi's
sons).

- The Medes and Media (מָדַי: 2 Kings 17:6, Daniel 5:28 and the rest) are
  retagged from **Medan** the son of Keturah (מְדָן) to Media, and Nodab
  (1 Chronicles 5:19) from **Kedemah**, whose name stands next to it.

Then those of the rest of the Old Testament: Moses' and Aaron's houses,
the judges and their fathers, Samuel's, Saul's and David's households, the
kings' mothers, the house of Elimelech, David's line after the exile in
1 Chronicles 3, and Rehoboam's and Jehoshaphat's sons.

Then those of the New Testament: Luke's and Matthew's genealogies, Jesus'
brothers, the people of Acts and those Paul greets. With them every record
with a hand description has a hand summary.

- The Caesar to whom Paul appealed (Acts 25:8-12, 21; 26:32; 27:24;
  28:19) is retagged from **Claudius** to Nero, who sent Festus (Josephus,
  Antiquities 20.8.9); Demetrius of 3 John 12 is taken off the silversmith
  of Ephesus.

Last, the sixty peoples and clans TIPNR left with its own guessed
description ("People from Zuz(?)"): the early peoples of the land, the
Hebrews, Kenites and Rephaim, David's guard and the clans of his mighty
men, the gentilics of Job's friends, Chronicles' clans of Judah, Ashtaroth
and the Tartan. "His wife the Judahite" (1 Chronicles 4:18) is retagged
from Judah to **Jehudijah**. No record keeps a TIPNR summary, and the
names test asserts it.
