# Can ordinary translation reproduce the links?

**Eight of nine three-verse root patterns reappeared when a simple rule
assigned Syriac roots to Greek words.** The exception, 2 Corinthians
10:14–16, rewards closer attention.

## Gospel, hope and preaching

Paul describes bringing the gospel to Corinth (בסברתה), expresses
hope (סברא), then speaks of preaching beyond Corinth (למסברו).
The middle word links the two ends by sound. Greek εὐαγγέλιον and
εὐαγγελίζομαι already frame the thought, with ἐλπίς in the middle.
Syriac gains a link across the central turn in the argument.
Compare [Jennings on the vocabulary](https://apostoliccodex.com/library/dictionary/syriac-lexicon/s/sata).
The three forms have separate lexeme IDs. The effect depends on
the consonants, irrespective of the deeper etymology.

The native word was a choice. In Colossians 1:5 hope and gospel are
סברא and סברתא. In 1:23 the adjacent “hope of the gospel” has סברא
דאונגליונ using the loanword. This internal control cuts both ways.
A writer could cultivate the pattern and a translator could create it.

One of two fresh Opus 5.6 critics suggested testing the choice near
hope vocabulary. The [follow-up plan](continuous-control-plan.md)
followed those observations. The [full table](continuous-news.tsv)
counts verses with the Greek noun once each. Near means within two
verses of ἐλπίς or ἐλπίζω in the same chapter, including the verse
itself. The columns here count the two specific Syriac noun entries
2061 and 50 anywhere in the aligned verse.

| Greek εὐαγγέλιον | סברתא alone | Loan alone | Both | Neither |
|---|---:|---:|---:|---:|
| Near | 4 | 1 | 0 | 2 |
| Elsewhere | 37 | 26 | 3 | 1 |

The four are 1 Corinthians 9:12, 2 Corinthians 10:14, Philippians
2:22 and Colossians 1:5. The one loan is Colossians 1:23. The two
other near cases, 1 Thessalonians 1:5 and 2 Thessalonians 2:14, have
מסברנותא forms. In 1 Thessalonians 2:9 the proclamation clause
occurs inside the Syriac of 2:10, after the appeal to witnesses.
Counting the sense across that boundary would move one “neither”
to the first column. The fixed alignment is preserved for comparison.
The two nearby verb cases (2 Corinthians 10:16 and 1 Peter 1:12)
both use lexeme 2060. Seven noun anchors, including the discovery
passage, cannot establish a deliberate preference across books.

## Three verses, three meanings

The [original test](continuous-links-plan.md) works in both directions.
Strip the top 25 terms per language. Count a term in three consecutive
verses within one chapter as a triple. Count a gap when no term of the
other language spans those verses. For each verse take the strongest
association with the repeated term in all other books by verse Dice
(2 × shared / sum of verse frequencies). Require at least five matches
and .20 Dice each. Break ties by lexically greatest label. Keep three
distinct choices. Table entries show shared / repeated / opposite
verse counts. These are co-occurrences, so check the sense by hand.

| Repeated term | Triples | Gaps | Three distinct matches |
|---|---:|---:|---:|
| Syriac root, traditional 22 | 1,449 | 448 | 9 |
| Greek lemma, same books | 1,137 | 193 | 0 |
| Syriac root, later five | 130 | 28 | 0 |
| Greek lemma, same books | 123 | 19 | 0 |

[Book counts](continuous-link-counts.tsv) and [all gaps](continuous-links.tsv).
The prediction of qualifying examples in the later books failed.
The smaller comparator group does have 28 root gaps. The gap criterion
misses links where an unrelated word happens to repeat in all three.

I checked all nine against the actual forms.

| Passage | Syriac connection | Greek control |
|---|---|---|
| Acts 9:6–8 | קומ, קימינ, וקמ connect the order to rise, the standing companions and Saul rising | ἀνίστημι already shares a stem with ἵστημι before ἐγείρω |
| Acts 13:43–45 | כנושתא, כנשת, כנשא move from synagogue to assembled city to crowd | συναγωγή and συνάγω also link the first two |
| Acts 16:24–27, two windows | The prison, prisoners and bonds share אסר. When the bonds are released the name of the prison still carries the sound | Greek δέσμιος and δεσμός already link prisoner and bond. φυλακή adds a different family |
| Romans 6:2–4 | Dying, death and the dead share מת | Greek ἀποθνήσκω and θάνατος already belong together. Verse 4 has both death and the dead |
| 2 Corinthians 9:2–4 | Forms of boasting share בהר | καυχάομαι, καύχημα and καύχησις are one obvious family |
| 2 Corinthians 10:14–16 | Gospel, hope and preaching | See above |
| 1 Timothy 1:15–17 and 1 Peter 5:9–11 | Both move through world, eternal and ages with עלמא | Both have κόσμος, αἰώνιος and αἰών. The last two are related. Both end in praise |

## Replacing roots with dictionary entries

The exploratory [lexeme counts](continuous-lexeme-counts.tsv) and
[gaps](continuous-lexemes.tsv) reduce the nine to three and add one.
Acts 9 and both world-to-ages passages survive. No reverse case passes.

**Matthew 8:3–5** is the addition. Jesus touches the man (קרב לה),
commands him to offer a gift (וקרב קורבנא), and a centurion approaches
Jesus (קרב לה). The first and last exchange the role of Jesus across
a change of scene. I checked the three verbs against Burkitt's printed
Syriac, vol. 1 p. 38, scan 062 in the [local edition](../../../src_texts/OldSyriac/README.md).
This places the connection in an older Syriac tradition. Outside Matthew
the same verb entry occurs in 25/29 verses with ἅπτω, 28/30 with
προσφέρω and 32/36 with προσέρχομαι. The four exceptions to the
first involve lighting lamps or fire (Luke 8:16, 11:33, 15:8, 22:55).
The broader root missed this window because its higher frequency
reduced the first Dice score below the threshold.

## A mechanical comparison

The other critic proposed replacing terms with their best outside-book
matches. For each qualifying source term project its single highest
Dice associate. Use sets, discard unsupported words and repeat the gap
test using the real source terms. Apply the same procedure in reverse.
This is a check for ordinary lexical convergence. It uses associations
learned from these versions and cannot reconstruct their history.

* The [root projection](continuous-links-projected.tsv) produced 13
  Syriac windows, eight actually observed, and zero Greek windows.
* The [lexeme projection](continuous-lexemes-projected.tsv) produced
  only Acts 9:6–8 and zero Greek windows. A global best association
  can miss a very common rendering when competing senses differ.

The asymmetry is real under these definitions. Its size changes sharply
with the linguistic unit and a similar imbalance arises mechanically.
The strongest positive result is a set of specific literary readings
to preserve when translating the Syriac. No count here settles priority.
