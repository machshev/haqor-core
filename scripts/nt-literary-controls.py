"""Check reviewed links elsewhere. A verse match is an upper bound on rendering."""

import runpy
from pathlib import Path

sy, gr = runpy.run_path(str(Path(__file__).with_name("nt-literary-screen.py")))[
    "aligned"
]()
tests = {
    "Mark": {
        "שלמ": "παραδίδωμι πληρόω ἐκπνέω",
        "צד": "δίκτυον ἁλιεύς",
        "אשכח": "εὑρίσκω δυνατός ἰσχύω",
        "קרב": "ἅπτω προσφέρω",
    },
    "Col": {"ריש": "κεφαλή ἀρχή", "עבד": "δοῦλος ποιέω ἐργάζομαι παρέχω"},
    "1John": {"נטר": "μένω τηρέω", "קוא": "μένω"},
    "Rev": {"אחד": "κλείω κρατέω"},
}
print(
    "book",
    "lemma",
    "root",
    "inside",
    "inside_total",
    "outside",
    "outside_total",
    "inside_hit_refs",
    sep="\t",
)
for book, checks in tests.items():
    for root, lemmas in checks.items():
        for lemma in lemmas.split():
            counts = []
            inside = []
            for same in (True, False):
                verses = [
                    v
                    for v, words in gr.items()
                    if ((v.split()[0] == book) == same)
                    and any(l == lemma for _, l in words)
                ]
                hits = [v for v in verses if any(s == root for _, s in sy[v])]
                counts.extend([len(hits), len(verses)])
                if same:
                    inside = [v.split()[1] for v in hits]
            print(book, lemma, root, *counts, ",".join(inside) or "-", sep="\t")
