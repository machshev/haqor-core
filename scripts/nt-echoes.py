"""Within-verse minus across-verse repetition rates, at equal token distances."""

import sqlite3
from collections import Counter, defaultdict
from statistics import mean

SYRIAC = """select book,chapter,verse,strRoot from occurrences o
join words using(keyWord) join lexemes using(keyLexeme) join roots using(keyRoot)
where book between 40 and 66 order by o.rowid"""
GREEK = """select (ref>>16)&255,(ref>>8)&255,ref&255,lemma from greek_word
left join greek_lemma using(lemma_id) order by ref, position"""


def measure(db, query):
    chapters = defaultdict(list)
    counts = Counter()
    with sqlite3.connect(f"file:data/{db}.db?mode=ro", uri=True) as conn:
        for b, c, v, w in conn.execute(query):
            chapters[b, c].append((v, w))
            counts[w] += 1
    common = {w for w, _ in counts.most_common(25)}
    totals = defaultdict(Counter)
    for (book, _), words in chapters.items():
        for gap in range(1, 9):
            for (v, w), (x, y) in zip(words, words[gap:]):
                if not w or not y:
                    continue
                for mode in [0, 1]:
                    if mode and (w in common or y in common):
                        continue
                    stat = totals[book, mode, gap]
                    stat[v == x, "n"] += 1
                    stat[v == x, "hit"] += w == y
    for b in range(40, 67):
        for mode in [0, 1]:

            def rate(gap, same, b=b, mode=mode):
                s = totals[b, mode, gap]
                return s[same, "hit"] / s[same, "n"]

            yield mean(rate(k, True) - rate(k, False) for k in range(1, 9))


sy = iter(measure("sedra", SYRIAC))
gr = iter(measure("haqor", GREEK))
print("book\tsy\tgr\tsy_filtered\tgr_filtered\tdifference\tfiltered_difference")
for b in range(40, 67):
    s, g, sf, gf = next(sy), next(gr), next(sy), next(gr)
    print(b, *(f"{100 * n:.4f}" for n in (s, g, sf, gf, s - g, sf - gf)), sep="\t")
