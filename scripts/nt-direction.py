"""Leave-one-book-out associations for real Greek variants and rotated alternatives."""

import csv
import sqlite3
from collections import Counter, defaultdict
from pathlib import Path
from unicodedata import normalize

E = Path("doc/nt-original-language/evidence")
BOOKS = [
    "Matt",
    "Mark",
    "Luke",
    "John",
    "Acts",
    "Rom",
    "1Cor",
    "2Cor",
    "Gal",
    "Eph",
    "Phil",
    "Col",
    "1Thess",
    "2Thess",
    "1Tim",
    "2Tim",
    "Titus",
    "Phlm",
    "Heb",
    "Jas",
    "1Pet",
    "2Pet",
    "1John",
    "2John",
    "3John",
    "Jude",
    "Rev",
]
LATE = {"2Pet", "2John", "3John", "Jude", "Rev"}


def norm(s):
    return "".join(c for c in normalize("NFD", s.lower()) if "α" <= c <= "ω").replace(
        "ς", "σ"
    )


def ref(r):
    return f"{BOOKS[(r >> 16) - 40]} {(r >> 8) & 255}:{r & 255}"


def rows(name):
    with (E / name).open() as f:
        yield from csv.reader(
            (l for l in f if not l.startswith("#")),
            delimiter="\t",
            quoting=csv.QUOTE_NONE,
        )


def corpus():
    db = sqlite3.connect("file:data/haqor.db?mode=ro", uri=True)
    greek, sy = defaultdict(list), defaultdict(list)
    for r, w, l in db.execute(
        "select ref,word,lemma from greek_word join greek_lemma using(lemma_id) order by ref,position"
    ):
        greek[ref(r)].append((norm(w), l))
    for r, l in db.execute(
        "select ref,lexeme_id from nt_word join syriac_word using(word_id) order by ref,ord"
    ):
        sy[ref(r)].append(l)
    lex = dict(db.execute("select lexeme_id,lexeme from syriac_lexeme"))
    db.close()
    fixes = {}
    for kind, v, parts in rows("verse-alignment.tsv"):
        if kind != "Peshitta":
            continue
        fixes[v] = []
        for part in parts.split(" + "):
            if part == "-":
                continue
            key = " ".join(part.split()[:2])
            words = sy[key]
            if len(part.split()) == 3:
                a, b = part.split()[2].split("-")
                words = words[int(a) - 1 : None if b == "end" else int(b)]
            fixes[v].extend(words)
    sy.update(fixes)
    return greek, sy, lex


def study(strict=False):
    greek, sy, lex = corpus()
    variants = defaultdict(list)
    for i, row in enumerate(rows("variant-review-readings.tsv"), 1):
        v, x, y, w, *_ = row
        if i > 1 and len(x.split()) == len(y.split()) == 1:
            variants[v.split()[0]].append((i, v, norm(x), norm(y), w))
    # Verse presence, never multiple votes for repetition in a verse.
    forms = defaultdict(Counter)
    gf, sf, pairs = Counter(), Counter(), Counter()
    bybook = defaultdict(list)
    for v in greek:
        if not sy[v]:
            continue
        bybook[v.split()[0]].append(v)

    def update(book, delta):
        for v in bybook[book]:
            gl = {l for _, l in greek[v]}
            sl = set(sy[v])
            for word, l in greek[v]:
                forms[word][l] += delta
            for l in gl:
                gf[l] += delta
                for s in sl:
                    pairs[l, s] += delta
            for s in sl:
                sf[s] += delta

    for book in BOOKS:
        update(book, 1)
    for book in BOOKS:
        update(book, -1)
        groups = defaultdict(list)

        def lemma(x):
            opts = [l for l, n in forms[x].items() if n > 0]
            return min(opts, key=lambda l: (-forms[x][l], l)) if opts else ""

        def links(v, a, b):
            return sorted(
                s
                for s in set(sy[v])
                if all(
                    pairs[l, s] >= 3
                    and (8 if strict else 20) * pairs[l, s] >= gf[l] + sf[s]
                    for l in (a, b)
                )
            )

        for i, v, x, y, w in variants[book]:
            a, b = lemma(x), lemma(y)
            status = "mapped"
            if not sy[v]:
                status = "no Syriac"
            elif not a or not b:
                status = "unseen form"
            elif a == b:
                status = "same lemma"
            group = (status, len(y) // 4, gf[b].bit_length())
            groups[group].append((i, v, x, y, w, a, b))
        for (status, _, _), group in groups.items():
            for j, (i, v, x, y, w, a, b) in enumerate(group):
                real = links(v, a, b) if status in ("mapped", "same lemma") else []
                other = (
                    next(
                        (
                            group[(j + k) % len(group)][6]
                            for k in range(1, len(group))
                            if group[(j + k) % len(group)][6] not in {a, b}
                        ),
                        "",
                    )
                    if status == "mapped"
                    else ""
                )
                if strict and status == "mapped":
                    # One rotation, no re-use. Discard collisions as pairs.
                    other = group[(j + 1) % len(group)][6]
                    if other in (a, b):
                        other = ""
                fake = links(v, a, other) if other else []
                yield (
                    book,
                    i,
                    v,
                    x,
                    y,
                    w,
                    a,
                    b,
                    status,
                    other,
                    " ".join(lex[s] for s in real),
                    " ".join(lex[s] for s in fake),
                    " ".join(
                        f"{pairs[a, s]}/{gf[a]},{pairs[b, s]}/{gf[b]},{sf[s]}"
                        for s in real
                    ),
                )
        update(book, 1)


if __name__ == "__main__":
    results = sorted(study(), key=lambda r: r[1])
    with (E / "direction-hits.tsv").open("w") as f:
        print(
            "book",
            "row",
            "verse",
            "printed",
            "other",
            "witness",
            "lemma1",
            "lemma2",
            "status",
            "rotated",
            "shared",
            "rotated_shared",
            "counts",
            sep="\t",
            file=f,
        )
        for r in results:
            if r[8] == "mapped" and (r[10] or r[11]):
                print(*r[:-1], r[-1] or "-", sep="\t", file=f)
    strict = list(study(strict=True))
    print(
        "scope",
        "single",
        "unseen",
        "missing",
        "same",
        "same_hit",
        "different",
        "different_hit",
        "paired",
        "real",
        "rotated",
        sep="\t",
    )
    for name in [
        *BOOKS,
        "22",
        "later",
        "all",
        "22_without_05",
        "later_without_05",
        "22_strict",
        "later_strict",
    ]:
        group = [
            r
            for r in (strict if name.endswith("_strict") else results)
            if r[0] == name
            or name == "all"
            or (
                name.startswith(("22", "later"))
                and (r[0] in LATE) == name.startswith("later")
                and (not name.endswith("05") or r[5] != "05")
            )
        ]
        same = [r for r in group if r[8] == "same lemma"]
        diff = [r for r in group if r[8] == "mapped"]
        paired = [r for r in diff if r[9]]
        print(
            name,
            len(group),
            sum(r[8] == "unseen form" for r in group),
            sum(r[8] == "no Syriac" for r in group),
            len(same),
            sum(bool(r[10]) for r in same),
            len(diff),
            sum(bool(r[10]) for r in diff),
            len(paired),
            sum(bool(r[10]) for r in paired),
            sum(bool(r[11]) for r in paired),
            sep="\t",
        )
