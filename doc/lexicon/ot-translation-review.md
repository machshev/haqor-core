# OT translation review

The [chapter and verse records](ot-translation-review/) track the second reading of the OT against the Hebrew and Biblical Aramaic. Each numbered TSV file uses Haqor’s book ID. Each row records one reviewed verse and the SHA-256 of its complete JSON packet in `src_texts/Haqor-Review/ot/<book>/<chapter>/<verse>.json`. A changed hash flags a verse for another reading. A missing row means the verse still awaits this pass.

Reviewers read the running English against the source in context, consult signed-off Haqor lexemes where relevant, and check the verse’s source-word links and contextual glosses. The [idiom list](ot-idioms.tsv) records literal expressions whose explanations appear in parentheses in the reader. The runtime build turns it into the `idiom` and `idiom_occurrence` tables behind the app's idiom viewer, checking every position against the verse; `haqor db gen-idioms` rebuilds just those tables in place.

## Sensitive language

Preserve the degree of detail in the Hebrew or Aramaic. Keep a discreet expression discreet, and use formal, precise English where the source names a body part directly. For example, Leviticus 21:20 names a testicle, while Leviticus 22:24 lists injuries and leaves the affected organs implicit. Mark words supplied from context as supplied. Keep uncertain interpretations in the parenthetical explanation and identify them as possibilities. A more specific sense in a related language alone does not establish that sense in the verse.
