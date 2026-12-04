# OT translation review

The [chapter and verse records](ot-translation-review/) track the second reading of the OT against the Hebrew and Biblical Aramaic. Each numbered TSV file uses Haqor’s book ID. Each row records one reviewed verse and the SHA-256 of its complete JSON packet in `src_texts/Haqor-Review/ot/<book>/<chapter>/<verse>.json`. A changed hash flags a verse for another reading. A missing row means the verse still awaits this pass.

Reviewers read the running English against the source in context, consult signed-off Haqor lexemes where relevant, and check the verse’s source-word links and contextual glosses. The [idiom list](ot-idioms.tsv) records literal expressions whose explanations appear in parentheses in the reader. The runtime build turns it into the `idiom` and `idiom_occurrence` tables behind the app's idiom viewer, checking every position against the verse; `haqor db gen-idioms` rebuilds just those tables in place.
