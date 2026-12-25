<!-- Written by OpenAI Codex (gpt-6.3-astra) on 2026-12-25. Its text is unchanged below this note. -->
> **Note.** This is the independent review that Codex wrote of the first version of [`variant-review.md`](variant-review.md) (commit `7fe0f526a`). Line
> numbers refer to that version. The raw files it names were in a temporary folder. What was accepted, and what was not, is in
> [the report](variant-review.md#what-the-independent-review-changed).

# Independent review

**I would reject the study’s headline conclusions in their present form.** The principal numerical table is reproducible. The experimental controls and several of the individual judgements are defective. In particular, the study has not established a reliable chance rate, its Daniel control contains substantial reference errors, and its claim that Acts has three strong cases does not survive scrutiny.

I found no evidence of deliberate manipulation. There are, however, demonstrable errors that favour the reported conclusion, as well as overlooked evidence that strengthens some Aramaic proposals.

I made no changes, used no external services and did not browse the web.

For brevity, file references below use `report` for `variant-review.md`, `plan` for `variant-review-plan.md`, `claims` for `published-claims.md`, and `cases` and `readings` for the two committed TSVs. Raw reading IDs are also line numbers in `scored.tsv`.

## 1. Most serious findings

### 1. CONFIRMED — The Daniel positive control is broken

**Evidence:** `scripts/nt-variant-packet.pl:39–45`, raw blocks `b/613:89–119`, `b/614:14–92`, and `mt.txt:110–137`.

The script assumes that the chapter and verse numbers in the Greek and Aramaic Daniel correspond. They do not.

| Greek reference supplied | Actual Greek subject | Aramaic supplied |
|---|---|---|
| 3:24 | The three men walking in the fire, praising God | Nebuchadnezzar rising in astonishment |
| 3:26 | Blessing the God of the fathers | Nebuchadnezzar approaching the furnace |
| 4:10 | The great tree | A watcher descending from heaven |
| 4:23 | The command to cut down the tree | The explanation of leaving its stump |
| 4:34 | Nebuchadnezzar lifting his eyes | His concluding praise |

The Greek additions to chapter 3 and the three-verse displacement in chapter 4 account for **45 of the 277 control readings**. All 45 received `n` for Aramaic support.

Four of the twelve Daniel A2 results come from this defective section. They are IDs 28888, 28893, 28908 and 28924.

Removing those 45 as a diagnostic gives:

| | A2 | Rate |
|---|---:|---:|
| Daniel as reported | 12/277 | 4.33% |
| Daniel excluding the mismatched section | 8/232 | 3.45% |
| Decoys | 50/1,431 | 3.49% |

The latter comparison gives two-sided Fisher **p = 1.000**.

That exclusion is a sensitivity check, not a repaired experiment. The correct passages need to be supplied and scored afresh.

There is a second problem. IDs 28934, 28940 and 28947 all count essentially the same Daniel 5 interpretation of “third” versus “a third part”. The machine aligned **ἐν** against **μέρους** each time. Neither of these words means “third”.

Other supposedly well-aligned pairs include λόγος versus γῆς and ὕψιστος versus χόρτον at Daniel 4:17, IDs 28897–8.

**Effect:** The positive control cannot demonstrate the sensitivity of this test. Its failure cannot establish that a genuine Aramaic source would leave no detectable signal.

### 2. CONFIRMED — The report draws the conclusion expressly forbidden by its own plan

**Evidence:** `plan:46–56`, `report:8–11,41–43,94–98`, `README.md:26–27,135`.

The plan distinguishes three outcomes. The third says that if Daniel does no better than the decoys, the count means nothing either way.

The report expressly selects that outcome at line 43. Yet its first conclusion is that one Aramaic text is not a general explanation of the Greek variants. The README repeats that conclusion.

These propositions cannot both be presented as findings of this experiment.

There is a further distinction. Failure to demonstrate a difference between Daniel and decoys does not establish equivalence between them. The experiment may simply lack power.

**Effect:** The defensible conclusion is that this experiment failed to establish whether the proposed explanation operates generally. The observed lower rate among real readings remains an observation about these particular datasets.

### 3. CONFIRMED — The stated strong-case comparison is numerically wrong

**Evidence:** `report:13,49–66,102–103`, `cases:2–15`, joined to `scored.tsv` by verse and readings.

Only **three** of the ten strong places belong to the 8,010 real readings used in the comparison.

| Strong place | Scored classification | In the 8,010? |
|---|---|---|
| Matthew 8:12 | Other word | Yes |
| Mark 1:41 | Longer | No |
| Mark 6:22 | Longer | No |
| Luke 2:3 | Other word | Yes |
| Luke 21:36 | Form not listed, three readings | No |
| Acts 14:27 | Longer | No |
| Acts 19:10 | Longer | No |
| Acts 28:21 | Other word | Yes |
| 1 Corinthians 9:15 | Longer, three readings | No |
| 2 John 9 | Form not listed | No |

Consequently:

- The published comparison is **5/8,010 against 8/1,431**.
- The comparison using the published classifications is **3/8,010 against 8/1,431**.
- Those rates are 0.0375% and 0.559%.
- Two-sided Fisher gives **p = 0.0000294** for the corrected comparison.

Five appears to be the number of strong places with a single Greek word on each side, including the unlisted forms at Luke 21:36 and 2 John 9. Their denominator would have to include unlisted forms too.

There are 11,168 scored one-word real readings when those forms are included.

**Effect:** The arithmetic correction increases the apparent decoy advantage. It does nothing to validate the comparison, because the decoy experiment has more fundamental defects.

### 4. CONFIRMED — The decoys systematically differ from the real variants

**Evidence:** `plan:43–45`, `nt-variant-packet.pl:20,30–37`, `scored.tsv`.

The plan promises matching variants by kind. The actual generator samples 1,600 targets from the recognized one-word pool, attempts replacements elsewhere in the same book, and silently gives up after 400 unsuccessful attempts.

For the different-word category it selects replacements with a shared English gloss and matching grammatical parse. The real different-word variants have no equivalent requirement.

Using the script’s own first-listed morphological parse, I recovered:

| Different-word readings | Same grammatical parse | First reader G2 |
|---|---:|---:|
| Real | 1,060/2,734 (38.8%) | 1,581/2,734 (57.8%) |
| Decoy | 406/450 (90.2%) | 70/450 (15.6%) |

The parse comparison is approximate because the script itself loses homograph information. The discrepancy is enormous nevertheless.

Across all three categories, G2 was assigned to **80.7% of real readings and 45.1% of decoys**.

The strong-case criterion requires G below 2. The experiment therefore preferentially manufactures readings capable of passing another necessary condition of the strong-case test.

The same problem is visible before hand adjudication:

| Both readers A2 and both G below 2 | Count |
|---|---:|
| Real comparison pool | 21/8,010 |
| Decoys | 20/1,431 |

The resulting p value is approximately **0.000000393**. It measures the difference between two differently constructed populations.

The claim that no copy has the decoys is also too absolute. IDs 7628 and 22728 coincide exactly with entries at the same positions in `listed.tsv:10002,30184`. Both involve a final nu represented by an overline in the manuscript transcription. These expose a normalization defect as well as a failure to exclude all listed forms.

**Effect:** The experiment cannot estimate how often historically plausible Greek variants accidentally admit an Aramaic explanation. It estimates the behaviour of its own replacement generator.

### 5. JUDGEMENT — Several of the eight supposedly strong decoys fail the ordinary contextual test

**Evidence:** `report:102–103`, `plan:63–70`, `doc/nt-original-language.md:110–125`, and the eight raw IDs below.

The failure here is especially serious because the report relies on these eight to discount the real examples.

| Decoy | Assessment |
|---|---|
| Matt 2:3, ID 56 | **Fails.** “All Jerusalem was troubled with her” has no satisfactory independent feminine referent. Jerusalem itself is the subject. |
| Matt 19:2, ID 1833 | **Fails.** The crowds follow Jesus. There is no woman to follow. The replacement also changes the construction from dative to accusative. |
| Luke 1:72, ID 7605 | **Arguable.** The prefix ambiguity is genuine. The proposed first-person plural disrupts the surrounding infinitival construction and changes the agent. |
| Luke 17:5, ID 11110 | **Fails as a strong case.** The imperative and past form are attested. “The apostles said to the Lord, he was adding faith to us” does not preserve a natural reading of the sentence. |
| 1 Cor 16:8, ID 22616 | **Fails.** “I shall keep in Ephesus until Pentecost” lacks the object required by the proposed sense of τηρήσω. The proposed Aramaic word is also supplied. |
| Gal 1:18, ID 23250 | **Fails.** Spatial “behind three years” does not fit the chronology. The generated ὄπισθεν also sits before an accusative expression. |
| 1 Tim 5:4, ID 24591 | **Fails the difference-in-sense requirement.** TAGNT itself glosses the printed προγόνοις as parents here. The proposed γονεῦσιν need not change the meaning at all. |
| 2 Tim 4:21, ID 24760 | **Fails.** Physical “in front of winter” is not a credible alternative instruction about travel. |

These are often legitimate dictionary ambiguities. The plan requires both interpretations to fit the passage.

**Effect:** I would retain no unequivocally strong decoy from the eight published examples. An independent blind adjudication could produce a different number. The published eight cannot be used as a validated false-positive rate.

### 6. CONFIRMED — All nine supposedly unanswered readings actually received A2

**Evidence:** `report:28`, `nt-variant-score.pl:13–15`, raw reader output.

The score parser rejects lines with a missing G column. I inspected the rejected lines.

| IDs | Passage |
|---|---|
| 2506 | Matt 24:28 |
| 5371, 5388 | Mark 9:12,14 |
| 14868, 14873 | John 10:7,8 |
| 19070, 19071 | Acts 15:33 |
| 26616 | Jude 1:1 decoy |
| 26620 | Jude 1:3 |

Every one contains a support score, an A2, an Aramaic proposal and a reason. The Greek score is missing.

The tenth malformed line in `report2.txt` is a duplicate of ID 13283, subsequently supplied correctly.

For example, `r1/312:28` proposes a door/shepherd confusion for the genuine P75 reading at John 10:7. It disappeared from both committed tables and was never sent to reader two.

Recovering the A scores alone changes the main comparison to **167/8,011 against 51/1,432**, p = 0.00110. All real A2 readings become **379/27,318**.

**Effect:** The main direction is unchanged. The omitted readings are highly selected positive findings, however, and the single-case review is incomplete.

### 7. CONFIRMED — “Every Greek variant” is materially inaccurate

The collation has several independent failure modes.

| Defect | Checked example | Consequence |
|---|---|---|
| Whole-verse omissions discarded | `nt-collate.pl:22`; 242 explicit absent-verse records across 108 distinct references in the manuscript files | The omissions of passages including Mark 16:9 onwards, John 7:53 onwards and Acts 8:37 are excluded even from the list. |
| Long omissions at verse boundaries discarded | `nt-collate.pl:31`; 03:6811 and P46:1667 at Col 3:6 | Both omit the final disobedience clause, but `readings:22987` attributes the omission only to WH. |
| Verse boundaries treated as textual changes | `readings:1306–1313`; RP at Matt 15:5–6 | The same clause is counted as an omission followed by an addition. |
| Article filter confuses different words | `nt-collate.pl:19,39`; `listed.tsv:656,2817` | The conjunction ἤ, “or”, is thrown out as an article at Matt 7:10 and 20:15. |
| Genuine inflections discarded as nonwords | `nt-variant-packet.pl:26`; `listed.tsv:8592`; Vaticanus 03:1580 | ἀκούητε, a valid present subjunctive at Mark 13:7, is discarded. |
| Sacred abbreviations counted as variants | `nt-collate.pl:11–14`; `readings:23273`; 03:6962 | **146 scored look-alikes** are simply θεω versus θω. The transcription explicitly marks the latter as a sacred abbreviation. |
| Repeated occurrences collapsed | `nt-collate.pl:28,36`; raw `col/all.tsv:123` | Bezae changes παιδίον to παῖδα twice in Matt 2:13. A single position survives. I found 322 collation rows with repeated witness IDs. |
| Reordered clauses become fictitious lexical variants | `readings:11788–94`; Bezae 05:2724 | Luke 23:12 supposedly contrasts “friends” and “in displeasure”. Bezae actually contains both, in a reordered sentence. The fictitious contrast received A2. |

The sacred-name error alone constitutes 7.6% of the entire real look-alike category. Removing those 146 rows changes its rate from 38/1,910 to 38/1,764.

There are also 237 readings in the main real pool supported solely by RP, WH or both editions. Five received A2. Calling every such reading a manuscript variant obscures an important difference.

**Effect:** The lists are useful machine-generated candidates. They are not a comprehensive critical apparatus, and their witness lists cannot be treated as exhaustive.

### 8. CONFIRMED — New Testament reference mismatches corrupt the Syriac support results

**Evidence:** `nt-variant-packet.pl:14–18,49`.

I checked these examples against the actual database and blocks.

- **Matthew 23:13–14**, `b/52:35–48`. The Peshitta has the two woes in reverse order. The reader receives the wrong Peshitta beside both passages.
- **Romans 16:25–27**, `b/457:45–60`. The Peshitta doxology begins at 16:24. Its 16:27 contains the grace blessing. The Greek doxology is compared with the wrong Syriac verses throughout.
- **3 John 14**, `b/565:21–27`, `readings:25297–98`. The closing greetings assigned to Greek verse 14 occur in Syriac verse 15. RP also prints them at verse 15, explicitly marked with the alternate numbering. The experiment scores the greetings as omitted.
- **Mark 10:11–12**, `src_texts/OldSyriac/burkitt.tsv:1350–51`. The Old Syriac reverses the husband and wife sayings. The case at `cases:24` takes its proposed verb from the opposite saying.

The Old Syriac labels are also less precise than `report:111–112` suggests. `burkitt.tsv` can contain either manuscript. The second Old Syriac text is generally added only where a differing Sinaitic reconstruction exists. See `src_texts/OldSyriac/README.md:5–10,23–30`.

**Effect:** Any inference about which Syriac version follows particular Greek witnesses requires a reference-aligned recalculation.

---

## 2. Numerical audit

### CONFIRMED — The main table reproduces

I independently aggregated `scored.tsv` and calculated Fisher probabilities from the hypergeometric distribution.

| Class | Real A2 | Decoy A2 | Daniel A2 | Real vs decoy p | Daniel vs decoy p |
|---|---:|---:|---:|---:|---:|
| Same word | 51/3,366 | 22/659 | 0/70 | .003420 | .256747 |
| Look-alike | 38/1,910 | 9/322 | 0/15 | .398044 | 1.000 |
| Other word | 77/2,734 | 19/450 | 12/192 | .134605 | .314635 |
| **Combined** | **166/8,010** | **50/1,431** | **12/277** | **.001980** | **.483386** |

The table at `report:34–39` is accurate.

**The reported Daniel p = 0.3 is ambiguous.** A one-sided pooled test gives .296663. A two-sided test restricted to different words gives .314635. The pooled two-sided test used by the script’s Fisher implementation gives .483386. The report does not specify which was intended.

### CONFIRMED — The second-reader totals reproduce

| Group | First A2 | Confirmed A2 | Other readings sampled | Newly A2 | Both A2, both G below 2 |
|---|---:|---:|---:|---:|---:|
| Real | 371 | 282 | 410 | 2 | 73 |
| Decoy | 50 | 35 | 17 | 0 | 20 |
| Daniel | 12 | 11 | 6 | 1 | 9 |

The intended sample of 433 positives and 433 other readings was selected correctly from the parsed scores. I reproduced the fixed-seed selection with zero missing IDs.

The script’s figures of 101, 26 and 10 use **either** reader giving G below 2. The final adjudication requires **both**. That distinction matters.

The report’s confirmation percentages describe agreement conditional on reader one having awarded A2. They are not general inter-reader agreement statistics. Both readings also used the same AI model.

### CONFIRMED — The committed case counts reproduce, with overlapping verses

| Category | Rows | Distinct verses |
|---|---:|---:|
| Strong | 14 | 10 |
| Arguable | 48 | 43 |
| Greek explanation | 209 | 178 |
| Fails | 11 | 9 |
| Total | 282 | 238 |

John 12:41 and Revelation 19:9 occur in more than one category.

I checked all 27,310 exported real readings against their source rows and the selection of all 282 case rows. They correspond, allowing for removal of quotation marks during export.

### CONFIRMED — The pair-count claim is slightly false

`report:41` says real readings are never higher with pairs counted once.

| Distinct unordered surface-form pairs | Real | Decoy | p |
|---|---:|---:|---:|
| Same word | 30/1,609 | 21/585 | .02397 |
| Look-alike | **20/689 (2.90%)** | **5/208 (2.40%)** | .81414 |
| Other word | 65/1,677 | 13/273 | .50420 |
| Combined | 115/3,975 | 39/1,066 | .19372 |

Real look-alikes are higher, though trivially and nonsignificantly.

`nt-variant-score.pl:20` keeps the first occurrence of an unordered pair of surface forms. It discards later contexts, even when their meanings and Aramaic equivalents differ.

Counting by printed word position instead gives 159/7,671 real against 50/1,431 decoys, p = .00195. Counting once per verse gives 158/4,636 against 49/1,313, p = .552. Neither is a definitive statistical correction. The difference demonstrates the importance of specifying the unit of analysis.

### CONFIRMED — The Bezae sensitivity result is broadly sound

| Real pool | A2 | p against decoys |
|---|---:|---:|
| All | 166/8,010 | .001980 |
| Exclude Bezae-only | 143/6,758 | .002824 |
| Exclude every reading including Bezae | 129/5,855 | .007347 |
| Bezae-only | 23/1,252 | .008746 |

The script actually performs the second comparison. The direction also survives the stricter third comparison.

### CONFIRMED — The published Syriac support percentages reproduce

Using packet headers, the reader’s support letters and the witness grouping in the raw `tally.pl`, I obtained:

| Witness group | Peshitta agrees with variant | Old Syriac agrees with variant |
|---|---:|---:|
| Bezae alone | 808/4,141 = 19.5% | 1,151/3,761 = 30.6% |
| 01 and 03 | 728/2,102 = 34.6% | 632/1,456 = 43.4% |
| RP without 01 or 03 | 93/234 = 39.7% | 54/127 = 42.5% |
| One other | 1,112/6,756 = 16.5% | 1,013/4,727 = 21.4% |

Seven real rows have support-letter counts inconsistent with their packet headers and were excluded. Another 322 have nonstandard support formatting that needs cleaning.

### JUDGEMENT — The historical inference from that table is overstated

`report:88–90,98` compares different populations. Peshitta totals include books unavailable in Old Syriac. Differing Old Syriac verses may contribute twice, while agreeing verses usually contribute once.

I recalculated using only Gospel readings where the Peshitta and at least one Old Syriac text decide, weighting each reading once and averaging the available decisive Old Syriac votes.

| Witness group | Peshitta | Old Syriac | Paired readings |
|---|---:|---:|---:|
| Bezae alone | 17.2% | 29.4% | 2,685 |
| 01 and 03 | 30.6% | 42.8% | 1,075 |
| RP without 01 or 03 | 44.9% | 41.0% | 89 |
| One other | 15.3% | 22.2% | 3,473 |

The Old Syriac difference for Bezae and 01/03 survives. That is a worthwhile finding.

The Byzantine result rests on just 89 comparable readings and a small difference. Moreover, the witness grouping does not establish that the alternative to a variant is necessarily Byzantine. Neither does agreement establish a direction of revision.

**The data support differing Greek textual affinities. They provide considerably weaker evidence for when and how revision occurred.**

---

## 3. Did it follow the preregistered rules?

### CONFIRMED — The main commitment order is genuine, with qualifications

I checked the git history.

| Time on 24 December | Commit | Contents |
|---|---|---|
| 21:26:14 | `8c3df7715` | Plan, collation, packet generator and prompt |
| 21:27:08 | `56fb2ae4b` | Daniel alignment restriction |
| 21:35:50 | `b8523ed94` | Published claims and scoring script |
| 21:44:55 | `7fe0f526a` | Final study, tables and second-reader script |

The main rules preceded the full reading. I found no later alteration of the committed plan.

However, the raw `pilot/` folder contains **283 answers dated 21:25**, before the rules commit. Five were A2. They include Matthew 13:48–49, Mark 6:39 and an Ephesian decoy. Twenty-eight A scores differed when repeated.

The original collation was also already available at 21:22.

The final reading can reasonably be described as following rules committed before the full run. Describing the design as entirely fixed before seeing any pilot evidence is inaccurate.

### CONFIRMED — Several adjudication rules were introduced or changed

- `plan:68–70` says an unattested sense fails. `cases:21–22,25,39,41,56–58` classify examples as arguable while expressly saying the requisite sense was not found.
- The raw export script `../out.pl` contains a manually selected list of ten strong verses. Other low-G cases default to an arguable classification unless given a separate reason.
- There is no corresponding complete hand-adjudication table for the decoys.
- The second-reader selection uses the correctly parsed A2 population, but the malformed positives were omitted.
- The plan promises counting by place and by pair. The published headline counts readings, including multiple spellings at the same location.
- The plan requires three strong cases meeting the stated conditions to reopen a book. No book has three strong decoys in the eight listed. Matthew has two, Luke has two, and the others are scattered. `README.md:217–218` suggests that the decoys themselves reach the stated mark. They do not.

### JUDGEMENT — The Acts decision is being handled retrospectively

The author deserves credit for acknowledging the problem at `report:95–97`.

Under the author's own ten classifications, Acts meets the prespecified rule. Reopening the question was required. Reopening need not result in changing the assessment.

Discounting the threshold because the decoys supposedly reach it is a new criterion introduced after observing the results. The appropriate treatment would have been to report the trigger, reassess the three cases independently, and distinguish any revised statistical standard as retrospective.

My own reassessment below removes the trigger on substantive grounds.

---

## 4. The ten strong places

These are **JUDGEMENT** classifications. I checked the underlying forms, transcribed witnesses, relevant Syriac passages and available lexical evidence. I applied the complete double-translation requirements in `doc/nt-original-language.md:110–125`, including whether ordinary Greek variation explains the difference as well.

| Passage | My decision | Evidence and reason |
|---|---|---|
| **Mark 6:22** | **Arguable** | `cases:4`, `b/97:78–85`. 01, 03 and 05 genuinely have αὐτοῦ. P45's corresponding words are supplied in the transcription. Both possessive readings of ברתה are genuinely attested, including masculine at Luke 2:36. But **דהרודיא remains in the phrase**. Changing the suffix does not naturally turn “daughter of Herodias” into “his daughter, Herodias”. Greek correction of an awkward family relationship is straightforward. Bezae also has the same striking reading in Matthew 14:6, where both readers gave G2 (`cases:74`). That parallel substantially weakens the claim that this is the best independent example. |
| **Mark 1:41** | **Strong, with reservations** | `cases:3`, 05:2862, Bezae Latin `b.txt:40905`. The Greek anger reading is genuine. The report substantially understates its lexical support. **Payne Smith, `lexicon.txt:71695–71715`, explicitly gives the Ethpeel of the thunder root as “to be angry, enraged, indignant”.** The proposed word is therefore much better supported than the appeal to murmuring suggests. Confusion of the gutturals is possible. Against it stand the supplied second form, ordinary softening of anger, the stern context and Latin contact. This is a good candidate for further investigation, not proof of direction. |
| **Luke 2:3** | **Arguable** | `cases:5`, 04:1461, 05:1753. Ephraemi reads χωρα with an overlined final nu. Bezae reads πατρίδα. Jastrow supports the city/province range for מדינתא. The Peshitta has the word, but the Old Syriac is damaged and continues with לאתרה, “to his place” (`burkitt.tsv:1694`). Greek “own city”, “own district” and “homeland” are natural contextual alternatives. The difference is much less diagnostic than presented. |
| **Luke 21:36** | **Arguable** | `cases:6–8`. The report omits **029**, which reads κατισχυσητε at line 48 of its transcription. 01 agrees. 03 and 032 have differing endings. The proposed זכא is supplied. The Peshitta and Old Syriac have תשוון. SEDRA gives זכא “overcome”, and Jastrow offers related merit/success senses. The comparison mixes dialects and senses. Luke 20:35 already uses καταξιωθέντες in a closely related eschatological context. Greek contextual assimilation is a serious explanation. |
| **Matthew 8:12** | **Arguable** | `cases:2`, 01:213. Sinaiticus originally had the going-out reading, subsequently corrected. All three supplied Syriac texts have נפקונ. Both stems are real, as demonstrated by Matthew 13:49 and Mark 16:17. But the causative needs an implicit agent and an unexpressed object. The Syriac naturally means “they will go out”. Matthew 22:13 and 25:30 contain the exact familiar casting-into-outer-darkness formula. Luke 13:28 supplies another close parallel. G2 is defensible. |
| **Acts 19:10** | **Strong, provisionally** | `cases:10`, 05:4110, `b/414:23–28`. עדמא ד genuinely expresses temporal limit and result. Compare Mark 3:10, 1 Corinthians 5:1 and 2 Corinthians 1:8. The Latin at `b.txt:58668` has *ita ut*, unlike Bezae’s Greek. This is a genuine source-language ambiguity. But Bezae rewrites the entire construction, changing cases, verb form and other wording. A Greek paraphrase after a stated duration of two years is entirely plausible. The Latin discrepancy rules out simple direct agreement here, not influence in general. |
| **Acts 14:27** | **Fails** | `cases:9`, `readings:18005–8`, 05:3956. The full Bezae reading is **ἐποίησεν αὐτοῖς μετὰ τῶν ψυχῶν αὐτῶν**. The proposed reflexive does not explain the additional αὐτοῖς. The actual Peshitta has עמהון. More seriously, the proposed נפשהון is singular with a plural possessor. The Peshitta's actual expression for plural “their souls/lives” is נפשתהון at Acts 14:22 and 15:26. Bezae's Latin has *illis cum animabus eorum* (`b.txt:56065–66`). The explanation requires several additional assumptions. |
| **Acts 28:21** | **Arguable** | `cases:11`, 01:7112. עליך certainly can mean about or against someone. Compare Matthew 5:23. But the same Greek verse concludes with “anything evil about you”. Letters against Paul are an obvious contextual specification of letters about him. Both readings can arise naturally in Greek, and the significance of this preposition has been overstated. |
| **1 Corinthians 9:15** | **Arguable** | `cases:12–14`, `readings:21054–56`. 03 and P46 read οὐδείς, 01 has ουδισ, and **02 has the additional form οὐθεὶς μή**, omitted from the summary. The Aramaic comparative construction is genuine, but the actual phrase is ולא דאנש, with the subordinate marker ד. Deriving an independent “no one will” requires a syntactic reinterpretation. Greek anacoluthon followed by attempts to repair the sentence already explains the family of variants well. The three readings should not all be treated as identical confirmation. |
| **2 John 9** | **Arguable** | `cases:15`, `readings:25243`. 01, 02 and 03 support προάγων. The damaged 0232 also preserves προαγων with a marked damaged final letter. SEDRA supports crossing/passing and transgressing for עבר. But “going ahead” contrasted with remaining in the teaching can be clarified naturally as transgression. The surviving Syriac is independently known here to derive from Greek. It provides an actual example of how a Greek translation can create the proposed broad Aramaic equivalent. |

My count is therefore **two provisional strong, seven arguable, one failure**. The two strong classifications concern the lexical mechanism. I would assign neither enough weight to establish the language of composition independently.

**Acts does not meet the three-case threshold on this review.**

### Cases that deserved more attention

**JUDGEMENT — Acts 4:15 is the most conspicuous inconsistent rejection.**

`cases:45`, `readings:16400`, raw ID 17232, Bezae 05:3613.

The two readers both scored A2/G1. The word is precisely the same ambiguity accepted at Matthew 8:12:

- ἀπελθεῖν — go out.
- ἀπαχθῆναι — be led out.
- דנפקון — potentially either stem.

The database confirms both vocalizations of דנפקון. The following אנון supports the causative, and Acts 5:34 supplies a particularly close parallel. Bezae's Latin appears to retain the going-out construction (`b.txt:51074–77`).

Under the report’s treatment of Matthew 8:12, **Acts 4:15 deserved promotion to strong**. Under my stricter standard I would retain both as arguable.

Other inconsistent or missed candidates:

- **Acts 20:21**, `cases:51`. Faith *in* or *through* the Lord, with actual דבמרן. Both readers gave A2/G1. The Latin appears to retain *in*. It deserves a specific explanation for exclusion, particularly alongside the promotion of Acts 28:21.
- **Acts 22:24**, `readings:19336`. The same על ambiguity as Acts 28:21. Reader two declined A2. The contextual distinction is similarly small in both passages.
- **Hebrews 11:4**, `cases:55`. Active “speaks” versus passive “is spoken of” deserves a morphological investigation. The runtime corpus consistently analyses ממלל as active. I could not establish the proposed passive reading from that corpus.
- **John 10:7**, omitted ID 14868. P75 genuinely reads “the shepherd”. A second review was warranted. The proposed תרעה/רעה is weakened by the actual Syriac shepherd form רעיא and the explicit shepherd saying in John 10:11.
- **Matthew 24:28**, omitted ID 2506. פגרא covers body and corpse, but the two Greek readings refer to the same thing in context. I would reject it as strong.

I found no additional case that I could confidently promote under the full stricter test.

---

## 5. Errors and omissions in the published-claims review

### CONFIRMED — A numbered split-word claim is missing

Lataster's local text, `../lat/l.txt:853–880`, has item 8, **Luke 13:24, gate or door**.

It is absent from `published-claims.md`. The study's own `readings:10105` records πύλης/θύρας with 01, 03, 05, P75 and WH. SEDRA gives תרעא the senses door, gate and portal.

This is a particularly straightforward example of a real lexical ambiguity that fails to establish direction. It should have been listed.

### CONFIRMED — The 27 wrong-sense cases were not individually reported

`plan:75–78` promises their inclusion.

`claims:68–81` discusses five individually, summarizes a handful and dismisses the rest collectively. Lataster's numbered list is recoverable locally at `l.txt:2307–3438`.

Examples missing an individual assessment include Romans 5:7, Mark 9:49, Acts 8:23, Acts 14:17, James 3:18, Acts 12:20 and Mark 1:44.

The general statement that these are places where every Greek copy agrees is also too broad. Several have other Greek variants, even where those variants do not supply Lataster’s proposed alternative.

### CONFIRMED — Several particular claims need correction

| Location | Finding |
|---|---|
| `claims:22` | The anger sense at Mark 1:41 is explicitly attested in the local Payne Smith dictionary. Calling it a stretch understates the evidence. |
| `claims:35` | ἀπ᾽ ἀρχῆς and ἀπαρχήν are **not identical letters divided differently**. The final sigma versus nu also differs. `readings:23276`. A Greek explanation remains very plausible. |
| `claims:37` | Lataster himself reverses the English interpretations of εἰσῆλθον and εἰσῆλθεν at `l.txt:1416–23`. This is a more specific factual error than the report identifies. |
| `claims:49` | “No Greek copy differs” at Colossians 3:6–7 is false. Vaticanus and P46 omit the relevant clause. Neither supplies “deeds”, so Lataster's particular argument still fails. |
| `claims:62` | Lataster's actual heading is “Given to her or it?” (`l.txt:2071`). Greek αὐτῷ can be masculine or neuter. The report's “him or her” loses the immediate neuter possibility. |
| `claims:78` | The Peshitta at Luke 13:33 includes both אסעור and אזל. It is more complicated than simply substituting “work” for “walk”. `b/` passage header and following texts for Luke 13:33. |

### CONFIRMED — Published cases receive different scores from the main review

Some examples:

| Passage | Published A/G | Main reader A/G | Readings line |
|---|---:|---:|---:|
| Matt 11:19 | 1/2 | 2/2 | 832 |
| Luke 7:35 | 1/2 | 2/2 | 8486 |
| John 11:31 | 2/1 | 1/2 | 14435 |
| Rom 8:24 | 2/1 | 2/2 | 20179 |
| 1 Pet 3:13 | 1/1 | 2/1 | 24700s, also `cases:56–58` |
| Acts 3:14 | 2/1 | 0/1 | 16296 |

Different proposed Aramaic words explain some discrepancies, particularly Acts 3:14. Independent assessments may legitimately differ. But the report promises the same test and gives no reconciliation of these material disagreements.

### JUDGEMENT — Some dismissals are stronger than the evidence permits

- Matthew 9:8 is a reasonable semantic proposal involving fear, awe and amazement. Greek contextual influence makes it arguable at best. The report does not explain why similar semantic distance is accepted elsewhere.
- At 1 Peter 3:13, Lataster's quoted lexicon explicitly includes “emulator” (`l.txt:401–403`). Payne Smith also gives the root an emulation sense (`lexicon.txt:23233–39,23271`). That does not establish the exact nominal meaning “imitator”, but the lexical issue deserves more than a negative SEDRA lookup.
- At Matthew 22:10, the full reader proposed בית משתותא as the connection between wedding feast and wedding hall (`readings:2148`). The published judgement that these mean much the same in context is defensible. It illustrates how readily the adjudicator can downgrade a candidate on contextual grounds, a standard which should also have been applied to the decoys.

## 6. What I found sound

The following parts survived the audit.

- The main score table and its three category denominators.
- The 433-positive, 433-other second-reader sampling procedure, conditional on the parser accepting the first answer.
- The committed reading exports and selection of the 282 double-A2 cases.
- The approximately 11,000 listed-only count. The exact number is 10,986.
- The existence of 191 manuscript transcription files in the supplied CNTR checkout.
- The general direction of the Bezae sensitivity comparison.
- The reported Old Syriac versus Peshitta differences for Bezae and 01/03, including after restricting the comparison to paired Gospel observations.
- The transcribed witness correction concerning Luke 7:35 versus Matthew 11:19.
- The distinction between the later Syriac books and the ordinary Peshitta in the generated packets.
- The report's caution that an Aramaic ambiguity alone cannot establish translation direction.

## 7. Limits of this audit

I inspected all the requested scripts and documents, traversed the complete score and reading files, examined the candidate list, recomputed the numerical results, inspected the rejected answers, and checked the ten headline passages against the available local transcriptions.

I also checked the local Lataster text, the Bezae Latin text, SEDRA, relevant Jastrow entries, Payne Smith's OCR and the available Old Syriac transcriptions.

I did not independently transcribe manuscript photographs, verify every word of the Old Syriac OCR, reconstruct the entire original collation from scratch, or independently adjudicate all 27,310 readings in their full literary contexts. The Payne Smith anger entry merits confirmation against its printed page because the Syriac OCR is poor. I could not independently establish the complete Old Latin, Harklean or Palestinian Aramaic witness situation from the supplied material.

## Final assessment

**The main result should be recorded as inconclusive.**

There is good evidence that ordinary Greek textual variation and broad Aramaic vocabulary can produce apparently impressive examples. There is also genuine lexical evidence worth investigating, particularly Mark 1:41 and Acts 19:10.

The experiment does not quantify the relative probability of these explanations reliably. Its strongest negative conclusion depends on an invalid positive control and a badly matched comparison population.

I would retain the underlying data, withdraw the headline generalization, repair the alignment and missing-score defects, and require a genuinely blind contextual adjudication of identically selected real and artificial readings before using the counts to change any book's original-language assessment.

