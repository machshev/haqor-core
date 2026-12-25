"""Sensitivity of first-reader scores to including individual witnesses."""

import csv
from collections import Counter
from pathlib import Path

folder = Path("doc/nt-original-language/evidence")
with (folder / "variant-review-readings.tsv").open() as f:
    next(f)
    rows = [
        (set(w.split()), a, g, tuple(sorted((x, y))), v)
        for v, x, y, w, _, a, g, *_ in csv.reader(
            f, delimiter="\t", quoting=csv.QUOTE_NONE
        )
    ]
assert len(rows) == 27817
print("scope\trows\tA2\tA2_Gbelow2\tdistinct_pairs\tpairs_ever_A2\tverses_ever_A2")


def report(label, group):
    hits = [r for r in group if r[1] == "2"]
    print(
        label,
        len(group),
        len(hits),
        sum(r[2] in ("0", "1") for r in hits),
        len({r[3] for r in group}),
        len({r[3] for r in hits}),
        len({r[4] for r in hits}),
        sep="\t",
    )


report("all", rows)
narrative = [
    r for r in rows if r[4].split()[0] in ("Matt", "Mark", "Luke", "John", "Acts")
]
report("Gospels Acts without 05", [r for r in narrative if "05" not in r[0]])
report(
    "Gospels Acts other sole",
    [r for r in narrative if len(r[0]) == 1 and "05" not in r[0]],
)
report("05 alone", [r for r in rows if r[0] == {"05"}])
report("with 05", [r for r in rows if "05" in r[0]])
for score in "012":
    report("G" + score, [r for r in rows if r[2] == score])
for witness, n in sorted(Counter(w for r in rows for w in r[0]).items()):
    if n >= 100:
        report("without " + witness, [r for r in rows if witness not in r[0]])
