#!/usr/bin/env python3
"""Aligned literary observations, maximal runs and within-chapter nulls."""

import csv
import random
import runpy
import sqlite3
import sys
from collections import Counter, defaultdict
from pathlib import Path
from statistics import mean
from unicodedata import normalize

BASE = runpy.run_path(str(Path(__file__).with_name("nt-direction.py")))
E = BASE["E"]
BOOKS = ["Mark", "Col", "1John", "Rev"]


def remaining():
    first = ["Rom", "Heb", "Acts", "Matt"]
    return first + [b for b in BASE["BOOKS"] if b not in BOOKS + first]


def aligned(*, lexemes=False):
    db = sqlite3.connect("file:data/haqor.db?mode=ro", uri=True)
    gr, sy = defaultdict(list), defaultdict(list)
    for ref, word, l in db.execute(
        "select ref,word,lemma from greek_word left join greek_lemma using(lemma_id) order by ref,position"
    ):
        gr[BASE["ref"](ref)].append((word, l))
    for ref, word, l, lexeme, num in db.execute(
        "select ref,word,sr.root,syriac_lexeme.lexeme,lexeme_id from nt_word join syriac_word using(word_id) join syriac_lexeme using(lexeme_id) join syriac_root sr using(root_id) order by ref,ord"
    ):
        sy[BASE["ref"](ref)].append((word, f"{lexeme}#{num}" if lexemes else l))
    assert (
        sum(map(len, gr.values()))
        == db.execute("select count(*) from greek_word").fetchone()[0]
    )
    assert (
        sum(map(len, sy.values()))
        == db.execute("select count(*) from nt_word").fetchone()[0]
    )
    db.close()
    # Repairs move existing tuples. Track identities so identical spellings
    # at different positions cannot mask a duplicate plus a dropped token.
    tokens = Counter(id(token) for words in sy.values() for token in words)
    fixes = {}
    for kind, v, parts in BASE["rows"]("verse-alignment.tsv"):
        if kind != "Peshitta":
            continue
        fixes[v] = []
        for part in parts.split(" + "):
            if part == "-":
                continue
            words = sy[" ".join(part.split()[:2])]
            if len(part.split()) == 3:
                a, b = part.split()[2].split("-")
                words = words[int(a) - 1 : None if b == "end" else int(b)]
            fixes[v].extend(words)
    sy.update(fixes)
    # Both Syriac closing verses are already included in the final TR verse.
    extra = sy.pop("3John 1:15")
    assert extra and fixes["3John 1:14"][-len(extra) :] == extra
    assert tokens == Counter(id(token) for words in sy.values() for token in words)
    assert sy.keys() == gr.keys()
    return sy, gr


def ending(w):
    s = "".join(
        c
        for c in normalize("NFD", w.lower())
        if "א" <= c <= "ת" or ("α" <= c <= "ω" and c not in "αεηιουω")
    ).replace("ς", "σ")
    return s[-2:] if len(s) >= 2 else ""


def measure(chapters, detail=None):
    result = [0] * 4
    for chapter, verses in chapters.items():
        for lang in range(2):
            last = ""
            running = {}
            for i, verse in enumerate([*verses, None]):
                terms, end = verse[lang] if verse else (set(), "")
                if end and end == last:
                    result[lang + 2] += 1
                last = end
                for w in sorted(running.keys() - terms):
                    start = running.pop(w)
                    if i - start >= 3:
                        result[lang] += 1
                        if detail is not None:
                            print(
                                chapter,
                                ("Syriac", "Greek")[lang],
                                w,
                                verses[start][2],
                                verses[i - 1][2],
                                i - start,
                                sep="\t",
                                file=detail,
                            )
                for w in terms:
                    running.setdefault(w, i)
    return result


def main():
    extension = sys.argv[1:] == ["--remaining"]
    prefix = "continuous" if extension else "literary"
    texts = aligned()
    common = [
        {
            x
            for x, _ in Counter(
                l for verse in text.values() for _, l in verse if l
            ).most_common(25)
        }
        for text in texts
    ]
    randomizer = random.Random(26122026)
    print("book", "metric", "observed", "null_mean", "null_ge", "p_upper", sep="\t")
    with (
        (E / f"{prefix}-ledger.tsv").open("w") as f,
        (E / f"{prefix}-runs.tsv").open("w") as out,
    ):
        writer = csv.writer(f, delimiter="\t", lineterminator="\n")
        writer.writerow(
            [
                "book",
                "verse",
                "sy_words",
                "gr_words",
                "repeated_roots",
                "repeated_lemmas",
                "next_roots",
                "next_lemmas",
            ]
        )
        print(
            "chapter", "language", "type", "first", "last", "length", sep="\t", file=out
        )
        for book in remaining() if extension else BOOKS:
            keys = [v for v in texts[1] if v.startswith(book + " ")]
            assert not ({v for v in texts[0] if v.startswith(book + " ")} - set(keys))
            chapters = defaultdict(list)
            for i, v in enumerate(keys):
                ch = v.split(":")[0]
                start = (
                    keys[i + 1]
                    if i + 1 < len(keys) and keys[i + 1].split(":")[0] == ch
                    else ""
                )
                data = []
                repeated = []
                adj = []
                for text, skip in zip(texts, common, strict=True):
                    words = text[v]
                    counts = Counter(l for _, l in words if l)
                    terms = set(counts) - skip
                    data.append((terms, ending(words[-1][0]) if words else ""))
                    repeated.append(
                        ";".join(
                            f"{w}({counts[w]})" for w in sorted(terms) if counts[w] > 1
                        )
                    )
                    adj.append(
                        ";".join(sorted(terms & {l for _, l in text.get(start, [])}))
                    )
                writer.writerow(
                    [
                        book,
                        v.split()[1],
                        *(len(t[v]) for t in texts),
                        *repeated,
                        *(w or "-" for w in adj),
                    ]
                )
                chapters[ch].append((*data, v.split()[1]))
            obs = measure(chapters, out)
            null = []
            for _ in range(499):
                for seq in chapters.values():
                    randomizer.shuffle(seq)
                null.append(measure(chapters))
            for name, stat, dist in zip(
                ("sy_runs", "gr_runs", "sy_end", "gr_end"), obs, zip(*null), strict=True
            ):
                ge = sum(n >= stat for n in dist)
                print(
                    book, name, stat, round(mean(dist), 3), ge, (ge + 1) / 500, sep="\t"
                )


if __name__ == "__main__":
    main()
