"""Exact four-token matches in actual Greek verse order."""

import sys
from collections import defaultdict
from pathlib import Path
from unicodedata import normalize


def greek(s):
    s = normalize("NFD", s.lower()).replace("ς", "σ")
    return "".join(c for c in s if "α" <= c <= "ω")


def lxx(folder):
    verses = defaultdict(list)
    starts = {}
    for row in (
        (folder / "08_versification/001_verse_c_modified_KEEP.csv")
        .read_text()
        .splitlines()
    ):
        ref, start = row.split("\t")
        starts[int(start)] = ref
    for row in (
        (folder / "01_wordlist_unicode/text_accented.csv").read_text().splitlines()
    ):
        pos, *_, word = row.split("\t")
        if int(pos) in starts:
            ref = starts[int(pos)]
        verses[ref].append(word)
    return verses


def morph(folder):
    verses = defaultdict(list)
    for path in sorted(folder.glob("*-morphgnt.txt")):
        for line in path.read_text().splitlines():
            code, _, _, _, word, _, _ = line.split()
            verses[path.name.split("-")[1], code].append(word)
    if len({book for book, _ in verses}) != 27:
        raise ValueError("Expected 27 books")
    return verses


def grams(words):
    tokens = list(map(greek, words))
    for i in range(len(tokens) - 3):
        key = tuple(tokens[i : i + 4])
        if all(key):
            yield i + 1, key


if __name__ == "__main__":
    nt = morph(Path(sys.argv[1]))
    ot = lxx(Path(sys.argv[2]))
    index = defaultdict(set)
    for ref, words in ot.items():
        for _, key in grams(words):
            index[key].add(ref)
    print("lxx_count", "book", "nt_ref", "position", "greek_4gram", "lxx_ref", sep="\t")
    for (book, code), words in nt.items():
        for pos, key in grams(words):
            places = index.get(key, ())
            if len(places) <= 12:
                for ref in sorted(places):
                    print(len(places), book, code, pos, " ".join(key), ref, sep="\t")
    print(len(ot), len(index), file=sys.stderr)
