"""Index six cases against CNTR class 1 and public Syriac Corpus HTML."""

import hashlib
import re
import runpy
import sys
from collections import defaultdict
from pathlib import Path

base = runpy.run_path(str(Path(__file__).with_name("nt-literary-screen.py")))
s, g = base["aligned"]()
root = base["E"]
cntr, corpus = map(Path, sys.argv[1:])
cases = [
    ("Matt", 8, [3, 4, 5]),
    ("Rom", 5, [14]),
    ("Rom", 6, [5]),
    ("2Cor", 10, [14, 15, 16]),
    ("Titus", 3, range(2, 6)),
    ("Heb", 10, range(1, 12)),
    ("Phlm", 1, [13, 14]),
]
refs = {
    f"{base['BASE']['BOOKS'].index(b) + 40}{c:03}{v:03}": f"{b} {c}:{v}"
    for b, c, vs in cases
    for v in vs
}
tokens = defaultdict(dict)
for file in sorted((cntr / "class 1").glob("*.txt")):
    for line in file.read_text().splitlines():
        if line[:8] in refs:
            assert file.stem not in tokens[line[:8]]
            tokens[line[:8]][file.stem] = line
assert set(tokens) == set(refs)
with (root / "six-greek.tsv").open("w") as f:
    print(
        "verse",
        "key",
        "witness",
        "phase",
        "MES_marks_in_verse",
        "sha256_line",
        sep="\t",
        file=f,
    )
    for key, verse in refs.items():
        for name, line in tokens[key].items():
            print(
                verse,
                key,
                name,
                "context"
                if verse in [f"Heb 10:{n}" for n in (3, 5, 6, 7, 8, 9, 10)]
                else "target",
                "".join(c for c in "~+%^{}[]*&" if c in line[9:]) or "-",
                hashlib.sha256(line.encode()).hexdigest(),
                sep="\t",
                file=f,
            )

# Fold Syriac consonants to the same unpointed alphabet as the local text.
convert = str.maketrans("ܐܒܓܕܖܗܘܙܚܛܜܝܞܟܠܡܢܣܤܥܦܧܨܩܪܫܬ", "אבגדדהוזחטטייכלמנססעפפצקרשת")
index = defaultdict(list)
for v in refs.values():
    words = [w for w, l in s[v]]
    for i in range(len(words) - 2):
        index[tuple(words[i : i + 3])].append((v, i + 1))
with (
    (root / "six-echoes.tsv").open("w") as f,
    (root / "six-sources.tsv").open("w") as h,
):
    print(
        "document",
        "section",
        "position",
        "verse",
        "nt_position",
        "shared_words",
        sep="\t",
        file=f,
    )
    print("id", "words", "sha256_html", sep="\t", file=h)
    for n in [*range(1, 24), *range(549, 577)]:
        raw = (corpus / f"syr{n}").read_bytes()
        parts = re.split(r'id="Head-id\.+([^"]+)"', raw.decode())
        if len(parts) == 1:
            parts = ["", "whole", parts[0]]
        count = 0
        for sec, body in zip(parts[1::2], parts[2::2], strict=True):
            terms = re.findall(r'class="sedra">([^<]*)</a>', body)
            words = re.sub("[^ܐ-ܬ ]", "", " ".join(terms)).translate(convert).split()
            count += len(words)
            for j in range(len(words) - 2):
                key = tuple(words[j : j + 3])
                for ref, i in index.get(key, ()):
                    print(n, sec, j + 1, ref, i, " ".join(key), sep="\t", file=f)
        print(n, count, hashlib.sha256(raw).hexdigest(), sep="\t", file=h)
