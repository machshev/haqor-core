"""Greek hope and gospel vocabulary and explicit Syriac renderings."""

import runpy
from pathlib import Path

screen = runpy.run_path(str(Path(__file__).with_name("nt-literary-screen.py")))
s, g = screen["aligned"](lexemes=True)
print(
    "book",
    "verse",
    "greek",
    "near_hope",
    "native_noun",
    "loan",
    "native_verb",
    "hope_verses",
    sep="\t",
)
for v, words in g.items():
    for lemma in ("εὐαγγέλιον", "εὐαγγελίζομαι"):
        if not any(l == lemma for _, l in words):
            continue
        ch, i = v.split(":")
        labels = {l for _, l in s[v]}
        near = [
            str(n)
            for n in range(int(i) - 2, int(i) + 3)
            if any(l in ("ἐλπίς", "ἐλπίζω") for _, l in g.get(f"{ch}:{n}", []))
        ]
        print(
            *v.split(),
            lemma,
            int(bool(near)),
            *(int(key in labels) for key in ("סברתא#2061", "אונגליונ#50", "סבר#2060")),
            ",".join(near) or "-",
            sep="\t",
        )
