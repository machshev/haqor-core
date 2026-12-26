"""Outside-book checks for individual observations in continuous-passages.md."""

import runpy
from pathlib import Path

s, g = runpy.run_path(str(Path(__file__).with_name("nt-literary-screen.py")))[
    "aligned"
]()
print("held_book", "lemma", "root", "hits", "total", "hits_outside_book", sep="\t")
for b, l, r in [
    ("Titus", "πραΰτης", "בסמ"),
    ("Titus", "χρηστότης", "בסמ"),
    ("Titus", "φιλανθρωπία", "רחמ"),
    ("Titus", "ἔλεος", "רחמ"),
    ("Phlm", "βούλομαι", "צבא"),
    ("Phlm", "θέλω", "צבא"),
    ("Phlm", "ἑκούσιος", "צבא"),
    ("2Cor", "παρρησία", "גלא"),
]:
    assert any(
        v.startswith(b + " ") and any(k == l for _, k in words)
        for v, words in g.items()
    ), l
    refs = [v for v in g if any(k == l for _, k in g[v]) and not v.startswith(b + " ")]
    hits = [v for v in refs if any(k == r for _, k in s[v])]
    print(b, l, r, len(hits), len(refs), ",".join(hits) or "-", sep="\t")
