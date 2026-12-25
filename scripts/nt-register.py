"""Compare NT function words with Greek reference books. See register-plan.md."""

import sys
from collections import Counter, defaultdict
from math import dist, sqrt
from pathlib import Path
from statistics import mean
from unicodedata import normalize

FEATURES = [
    "και",
    "δε",
    "γαρ",
    "μεν",
    "τε",
    "ουν",
    "αλλα",
    "οτι",
    "ινα",
    "ει",
    "εαν",
    "ου",
    "μη",
    "εν",
    "εις",
    "εκ",
    "απο",
    "προς",
    "επι",
    "δια",
    "κατα",
    "μετα",
    "περι",
    "συν",
    "υπερ",
]
TRAIN = [
    ["Gen", "Exod", "Deut", "1Sam", "2Kgs", "Ps", "Isa", "Jer"],
    ["Wis", "2Macc", "3Macc", "4Macc"],
]


def clean(s):
    return "".join(c for c in normalize("NFD", s.lower()) if "α" <= c <= "ω").replace(
        "ς", "σ"
    )


def load(lxx, morph):
    starts = {}
    for row in (
        (lxx / "08_versification/001_verse_c_modified_KEEP.csv")
        .read_text()
        .splitlines()
    ):
        ref, pos = row.split("\t")
        starts[int(pos)] = ref.split(".")[:2]
    books = defaultdict(list)
    runs = set()
    for row in (lxx / "01_wordlist_unicode/text_accented.csv").read_text().splitlines():
        pos, *_, token = row.split("\t")
        if int(pos) in starts:
            name, chapter = starts[int(pos)]
        word = clean(token)
        if not word:
            continue
        seq = books[name]
        seq.append(word)
        if len(seq) >= 5:
            runs.add(tuple(seq[-5:]))
        if name in ("DanTh", "DanOG") and chapter in ["2", "3", "4", "5", "6", "7"]:
            books[name + "2-7"].append(word)
            if chapter != "3":
                books[name + "-no3"].append(word)
    nt = {}
    for path in sorted(morph.glob("*-morphgnt.txt")):
        nt[path.name.split("-")[1]] = [
            clean(row.split()[4]) for row in path.read_text().splitlines()
        ]
    if len(nt) != 27:
        raise ValueError("Expected 27 NT books")
    return books, runs, nt


def score(words, books, exclude=None, skip=0):
    def profile(seq):
        counts = Counter(seq)
        return [sqrt(counts[f] / len(seq)) for f in FEATURES[skip:]]

    point = profile(words)
    distances = []
    for group in TRAIN:
        points = [profile(books[n]) for n in group if n != exclude]
        distances.append(dist(point, list(map(mean, zip(*points)))))
    return distances[1] - distances[0]


def report(name, words, books, runs=None):
    mask = set()
    if runs:
        for i in range(len(words) - 4):
            if tuple(words[i : i + 5]) in runs:
                mask.update(range(i, i + 5))
    mid = len(words) // 2
    samples = [
        words,
        words[:mid],
        words[mid:],
        words,
        [w for i, w in enumerate(words) if i not in mask],
    ]
    values = [score(seq, books, name, int(i == 3)) for i, seq in enumerate(samples)]
    print(name, len(words), len(mask), *(f"{v:.5f}" for v in values), sep="\t")


if __name__ == "__main__":
    controls, runs, nt = load(*map(Path, sys.argv[1:3]))
    print(
        "text",
        "words",
        "masked",
        "full",
        "first",
        "second",
        "no_kai",
        "after_mask",
        sep="\t",
    )
    for name in (
        TRAIN[0]
        + TRAIN[1]
        + [
            "DanOG2-7",
            "DanTh2-7",
            "DanOG-no3",
            "DanTh-no3",
            "Job",
            "Prov",
            "Eccl",
            "Sir",
        ]
    ):
        report(name, controls[name], controls)
    for name, words in nt.items():
        report(name, words, controls, runs)
    for path in sorted((Path(sys.argv[3]) / "texts").glob("*.txt")):
        words = [w for s in path.read_text().split() if (w := clean(s))]
        if words:
            report(path.stem, words, controls, runs)
