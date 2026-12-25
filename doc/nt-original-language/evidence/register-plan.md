# Greek register test, 25 December 2026

Fixed before computing. The strongest testable version here predicts resemblance
to translations in **all** books, especially narrative, Revelation and James.
Expect Hebrews to resist. A free translation might escape this test.

Compare unaccented function-word frequencies per token, using
και δε γαρ μεν τε ουν αλλα οτι ινα ει εαν ου μη εν εις εκ απο προς επι δια κατα μετα περι συν υπερ.
Take Euclidean distance after square-root transformation to each group's
mean transformed profile, weighting books equally. Positive margin means
closer to translation (distance to composition minus distance to translation).
Train on Genesis, Exodus, Deuteronomy, 1 Samuel, 2 Kings, Psalms, Isaiah,
Jeremiah versus Wisdom and 2, 3, 4 Maccabees as working Greek comparators.
Check leave-one-book-out, require at least 3/4 correct each side.
Hold Daniel OG and Theodotion chapters 2–7 out as further checks
(include additions, then remove chapter 3). Repeat without και, then separately
mask NT words in exact five-word runs from the Greek OT. Check both halves.
One weak register observation per book only if calibrated and positive
throughout, zero if unstable. Apply the reverse rule symmetrically.
Under 1,000 tokens descriptive only. No weight for route or preservation.
Biblical imitation, genre, era, author and bilingualism can all mimic translation.
