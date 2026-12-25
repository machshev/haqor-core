# Does Syriac preserve more local repetition?

[Rules](echoes-plan.md) and [all 27 books](echoes.tsv). Run
`python3 scripts/nt-echoes.py` with the project SEDRA and Haqor databases.
Values are percentage point differences of match rates within versus across
verses, averaged over distances 1–8. Use SEDRA occurrence insertion order
and Greek word position. Compare each text internally to avoid requiring
one-to-one verse alignment. Greek lemmas and Syriac root spellings differ
in granularity. A shared spelling can include homonyms and a shared Greek
root can span multiple lemmas. Verse boundaries and tokenisation matter.

**Only Philemon** exceeds the Greek contrast both with all words and after
filtering. None of the later five do. All four Gospels favour Syriac after
filtering and Greek before it. The broad prediction fails. Short books have
very few boundary pairs. Philemon's unfiltered lead owes much to the
Greek cross-boundary rate exceeding its internal rate.

The local evidence is more interesting. At verse 20, אתתניח … אניח
makes Paul's own refreshment and his request to refresh his heart echo
one another and recalls אתתניחו at verse 7. Verse 11 doubles חשח in
the contrast between uselessness and usefulness. The Greek also contrasts
ἄχρηστον and εὔχρηστον, a link the lemma count misses. At verse 20 Greek
ὀναίμην … ἀνάπαυσον gives a possible echo of Onesimus in exchange for
the Syriac repetition. Either a Greek translator exploiting the name or
a Syriac translator unifying the two verbs could create this pattern.
The [earlier review](../57-philemon.md) already observed the merger.
The count rediscovers a passage worth reading, with zero directional weight.

This work makes use of the Syriac Electronic Data Retrieval Archive
(SEDRA) by George A. Kiraz, distributed by the Syriac Computing Institute.
See G. Kiraz, “Automatic Concordance Generation of Syriac Texts,” VI Symposium
Syriacum 1992, ed. R. Lavenant, Orientalia Christiana Analecta 247 (Rome, 1994).
