# Haqor's own account of people

TIPNR describes most people in a formula ("Man living at the time before the
Flood"), which says nothing of who they were and cannot tell two people of one
name apart. Here and there it also records what the text does not say. Edit
`person_overrides.json` to describe a person as the text does, then run
`db gen-names` (or `db gen-runtime`).

Each entry of `people` amends one TIPNR record, a person or other named thing
(places are amended in `place_overrides.json`):

- `key` is the TIPNR record's key, as in `src_texts/STEPBible-Data/names.jsonl`
  (`Enoch@Gen.5.18`), and `name` its name, checked against the record so a
  changed key cannot amend another person.
- `note` says what was wrong with TIPNR's record and on what evidence it is
  changed. It is for whoever edits the file, not shown in the app.
- `description`, if given, replaces TIPNR's: a few words saying who this is,
  shown under the name in the family tree, on word sheets and in the list of
  others of the same name. Where several people share a name, say what tells
  this one from the others: whose son, of which line.
- `summary`, if given, replaces TIPNR's: a list of lines, each a sentence or
  two of what the text says, with the verses that say it.
- `names`, if given, replace the other names the record goes by (see below):
  each a `name`, a `kind` and, if wanted, a `note` saying where the text
  gives the name, or how. An empty list says it has none.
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

A build fails if an entry's key matches no record, its name differs, it amends
nothing, a link names an unknown relation, flag or record, or another name has
an unknown kind or is the record's own.

Say what the text says and cite it. A tradition the text does not carry may be
named as one, with its source, where a reader is likely to meet it; it is not
recorded as a link.

## Other names

A record has one name, and many people have two: a name changed (Abram to
Abraham), another name borne beside the first (Solomon, Jedidiah), or one name
spelled two ways (Kenan, Cainan). The build keeps them in `name_other`, each
with its `kind`:

- `earlier`, a name borne before the record's own: Abram, Sarai, Hoshea;
- `later`, a name taken after it;
- `also`, another name borne beside it: Edom, Jedidiah, Belteshazzar;
- `spelling`, the same name written otherwise: Cainan, Salma.

The app shows them under the person's description, and lists under "others
of the same name" every record sharing any of them, so the Jacob of Matthew
1:15 finds the patriarch, whose record is named Israel.

Without an entry here a record's other names are read from TIPNR: the first
English name of each Hebrew form it marks as a name (`also`) or as a spelling,
Aramaic or Septuagint form (`spelling`), then the names its summary gives
Greek for ("Peter, or Simon, or Cephas"). Gentilics, titles and paraphrases
("Israelite", "Caesar", "the man") are left out. That finds some 280 names,
most of them the variants of parallel passages (Araunah and Ornan, Eshbaal
and Ish-bosheth). It cannot tell an earlier name from another name, and it
repeats what TIPNR conflates, so the well-known ones are given by hand, each
with the verse: `names` in an entry replaces TIPNR's list whole.

- Jehoiachin's Shallum is left out: the Shallum of Jeremiah 22:11 is
  Jehoahaz, Josiah's son.
- Merab's "Michal" (2 Samuel 21:8) and Javan's "Greek" are left out.
- Luke 3's variant spellings of Ram and Salmon (Admin, Arni, Sala) are left
  out; Matthew's Aram and the Hebrew Salmah and Salma are given.
- Yahweh's titles are given by the Hebrew behind each.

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

