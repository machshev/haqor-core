"""Stress test the linked readings by moving four disputed clauses."""

import runpy
from collections import Counter
from pathlib import Path

screen = runpy.run_path(str(Path(__file__).with_name("nt-literary-screen.py")))
s, g = screen["aligned"]()
changes = [
    ("John 7:19", "John 7:20", 0, "מנא בעינ אנתונ למקטלני"),
    ("2Cor 5:17", "2Cor 5:18", 0, "וכל מדמ הוא חדתא"),
    ("1Thess 2:9", "1Thess 2:10", 4, "אכרזנ לכונ סברתה דאלהא"),
    ("Heb 5:7", "Heb 5:8", 4, "מנ דחלתא"),
]
common = {
    l
    for l, _ in Counter(l for words in s.values() for _, l in words if l).most_common(
        25
    )
}


def metrics(book):
    chapters = {}
    for ref in g:
        if not ref.startswith(book + " "):
            continue
        words = s[ref]
        sy = ({l for _, l in words if l} - common, screen["ending"](words[-1][0]))
        chapters.setdefault(ref.split(":")[0], []).append(
            (sy, (set(), ""), ref.split()[1])
        )
    runs, _, ends, _ = screen["measure"](chapters)
    return runs, ends


print(
    "first",
    "second",
    "move",
    "runs_before",
    "ends_before",
    "runs_after",
    "ends_after",
    sep="\t",
)
for first, second, start, phrase in changes:
    book = first.split()[0]
    before = metrics(book)
    end = start + len(phrase.split())
    block = s[second][start:end]
    assert " ".join(w for w, _ in block) == phrase, block
    del s[second][start:end]
    s[first].extend(block)
    print(first, second, phrase, *before, *metrics(book), sep="\t")
