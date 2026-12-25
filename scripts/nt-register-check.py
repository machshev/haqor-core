"""Pass LXX, MorphGNT, Apostolic Fathers directories and output evidence directory."""

import runpy
import sys
from collections import Counter
from math import dist
from pathlib import Path
from statistics import mean

base = runpy.run_path(str(Path(__file__).with_name("nt-register.py")))
books, five, nt = base["load"](*map(Path, sys.argv[1:3]))
clean = base["clean"]
features = base["FEATURES"]


def vector(words):
    freq = Counter(words)
    return [(freq[f] / len(words)) ** 0.5 for f in features]


centres = [
    list(map(mean, zip(*(vector(books[n]) for n in group)))) for group in base["TRAIN"]
]


def margin(words, omit=None):
    v = vector(words)
    a, b = centres
    if omit is not None:
        a, b = a.copy(), b.copy()
        v[omit] = a[omit] = b[omit] = 0
    return dist(v, b) - dist(v, a)


def runs(words, k):
    return zip(*(words[i:] for i in range(k)))


def indices(words, k, matches):
    drop = set()
    for i, run in enumerate(runs(words, k)):
        if matches(run):
            drop.update(range(i, i + k))
    return drop


def remove(words, drop):
    return [w for i, w in enumerate(words) if i not in drop]


def clement():
    full = {n: w for n, w in nt.items() if len(w) >= 1000}
    stripped = {n: remove(w, indices(w, 5, five.__contains__)) for n, w in full.items()}
    with (Path(sys.argv[4]) / "clement.tsv").open("w") as out:
        print("test", "target", "nearest_first", sep="\t", file=out)
        for label, texts in [
            ("full", full),
            ("masked", stripped),
            ("chunks", stripped),
        ]:

            def profiles(w, label=label):
                if label == "chunks":
                    return [vector(w[i : i + 500]) for i in range(0, len(w) - 499, 500)]
                return [vector(w)]

            vectors = {n: profiles(w) for n, w in texts.items()}
            for target in ["Heb", "Ac", "Lk", "1Co", "2Co"]:
                ranks = sorted(
                    (mean(dist(a, b) for a in vectors[target] for b in seq), n)
                    for n, seq in vectors.items()
                    if n != target
                )
                print(
                    label,
                    target,
                    " ".join(f"{n}={d:.5f}" for d, n in ranks),
                    sep="\t",
                    file=out,
                )


clement()


lxx = {
    r
    for name, text in books.items()
    if not name.startswith(("DanOG-", "DanTh-", "DanOG2", "DanTh2"))
    for r in runs(text, 3)
}
shared = Counter(r for text in nt.values() for r in set(runs(text, 4)))
print(
    "book\tmin_omit\tmax_omit\tunique4\tno_NT4\tno_OT3\tjoint\tpositive_chunks\tchunks"
)
nt_names = set(nt)
for path in sorted((Path(sys.argv[3]) / "texts").glob("*.txt")):
    nt[path.stem] = [w for s in path.read_text().split() if (w := clean(s))]
masks = {}
for name, words in nt.items():
    scores = [margin(words, i) for i in range(len(features))]
    own = Counter(runs(words, 4))
    threshold = int(name in nt_names)
    repeat = indices(words, 4, lambda r, own=own: own[r] > 1)
    parallel = indices(words, 4, lambda r, threshold=threshold: shared[r] > threshold)
    ot = indices(words, 3, lxx.__contains__)
    masks[name] = repeat | parallel | ot
    measures = [min(scores), max(scores)] + [
        margin(remove(words, drop))
        for drop in (repeat, parallel, ot, repeat | parallel | ot)
    ]
    chunks = [margin(words[i : i + 500]) for i in range(0, len(words) - 499, 500)]
    print(
        name,
        *(f"{s:.5f}" for s in measures),
        sum(s > 0 for s in chunks),
        len(chunks),
        sep="\t",
    )


def section(label, select):
    sample = [w for i, w in enumerate(words) if select(*refs[i])]
    kept = [w for i, w in enumerate(words) if i not in masks[name] and select(*refs[i])]
    print(
        name,
        label,
        len(sample),
        len(kept),
        f"{margin(sample):.5f}",
        f"{margin(kept):.5f}",
        sep="\t",
        file=out,
    )


with (Path(sys.argv[4]) / "register-sections.tsv").open("w") as out:
    print("text\tsection\tn\tkept\tfull\tjoint", file=out)
    for path in sorted(Path(sys.argv[2]).glob("*-morphgnt.txt")):
        name = path.name.split("-")[1]
        words = nt[name]
        refs = [(int(s[2:4]), int(s[4:6])) for s in path.read_text().splitlines()]
        for chapter in sorted({c for c, _ in refs}):
            section(chapter, lambda c, v, k=chapter: c == k)
        if name == "Lk":
            for start in range(1, 24):
                section(
                    f"{start}-{start + 1}",
                    lambda c, v, k=start: k <= c <= k + 1 and (c > 1 or v >= 5),
                )
            section("3-end", lambda c, v: c >= 3)
        if name == "Re":
            subset = {11, 12, 13, 15, 18}
            section("selected", lambda c, v, subset=subset: c in subset)
            section("others", lambda c, v, subset=subset: c not in subset)
