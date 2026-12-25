"""Compare Peshitta and Old Syriac preferences conditional on a Greek variant."""

import csv
from collections import Counter, defaultdict
from pathlib import Path

folder = Path("doc/nt-original-language/evidence")
stats = defaultdict(Counter)
with (folder / "variant-review-readings.tsv").open() as f:
    for row in csv.DictReader(f, delimiter="\t", quoting=csv.QUOTE_NONE):
        book = row["verse"].split()[0]
        support = row["Syriac texts support"]
        if book not in ("Matt", "Mark", "Luke", "John") or support[0] not in "pv":
            continue
        if support[1:] not in ("pp", "vv", "p", "v", "pv", "vp"):
            continue
        w = row["witnesses"].split()
        for key in (
            "all",
            book,
            "05 alone"
            if w == ["05"]
            else "01+03"
            if {"01", "03"} <= set(w)
            else "other",
        ):
            stats[key][support[1:], support[0]] += 1
print("group\tOld\tP_printed\tP_variant\tvariant_percent")
for group, counts in stats.items():
    for old in ("p", "v", "pp", "vv", "pv", "vp"):
        a, b = counts[old, "p"], counts[old, "v"]
        if a + b:
            print(group, old, a, b, round(100 * b / (a + b), 1), sep="\t")
