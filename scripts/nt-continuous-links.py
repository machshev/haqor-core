"""Find asymmetric three-verse runs with held-out translation checks."""

import runpy
import sys
from collections import Counter, defaultdict
from pathlib import Path

screen = runpy.run_path(str(Path(__file__).with_name("nt-literary-screen.py")))
lexemes = sys.argv[1:] == ["--lexemes"]
texts = screen["aligned"](lexemes=lexemes)
name = "continuous-lexemes" if lexemes else "continuous-links"
e = screen["E"]
index = defaultdict(set)
chapters = defaultdict(list)
features = {}
for lang, text in zip(("sy", "gr"), texts, strict=True):
    common = {
        l
        for l, _ in Counter(
            l for words in text.values() for _, l in words if l
        ).most_common(25)
    }
    features[lang] = {}
    for v in texts[1]:
        labels = {l for _, l in text.get(v, []) if l} - common
        features[lang][v] = labels
        for l in labels:
            index[lang, l].add(v)
        if lang == "gr":
            chapters[v.split(":")[0]].append(v)


def check(lang, word, other, v, held):
    left = index[lang, word] - held
    candidates = []
    for target in sorted(features[other][v]):
        right = index[other, target] - held
        hits = len(left & right)
        if hits < 5:
            continue
        score = 2 * hits / (len(left) + len(right))
        if score >= 0.20:
            candidates.append((score, target, hits, len(left), len(right)))
    if not candidates:
        return "-", "-"
    score, target, hits, a, b = max(candidates)
    return target, f"{target}({hits}/{a}/{b})"


def projection(lang, other, held):
    result = {}
    for word in {w for v in held for w in features[other][v]}:
        source = index[other, word] - held
        choices = []
        if len(source) >= 5:
            for term, hits in Counter(
                t for v in source for t in features[lang][v]
            ).items():
                if hits < 5:
                    continue
                score = 2 * hits / (len(source) + len(index[lang, term] - held))
                if score >= 0.2:
                    choices.append((score, term))
        if choices:
            result[word] = max(choices)[1]
    return {v: {result[w] for w in features[other][v] if w in result} for v in held}


with (e / f"{name}.tsv").open("w") as f, (e / f"{name}-projected.tsv").open("w") as out:
    print("book", "start", "end", "target", "term", "observed", sep="\t", file=out)
    print(
        "book",
        "start",
        "end",
        "language",
        "term",
        "first",
        "second",
        "third",
        "distinct",
        sep="\t",
        file=f,
    )
    print("book", "witness", "language", "triples", "gaps", "distinct", sep="\t")
    for book in screen["BASE"]["BOOKS"]:
        held = {v for v in texts[1] if v.startswith(book + " ")}
        for lang, other in [("sy", "gr"), ("gr", "sy")]:
            synthetic = projection(lang, other, held)
            triples = gaps = distinct = 0
            for vs in chapters.values():
                if vs[0] not in held:
                    continue
                for i in range(len(vs) - 2):
                    window = vs[i : i + 3]
                    terms = set.intersection(*(features[lang][v] for v in window))
                    triples += len(terms)
                    if set.intersection(*(features[other][v] for v in window)):
                        continue
                    for word in sorted(
                        set.intersection(*(synthetic[v] for v in window))
                    ):
                        chosen = {check(lang, word, other, v, held)[0] for v in window}
                        if len(chosen) == 3 and "-" not in chosen:
                            print(
                                book,
                                window[0].split()[1],
                                window[-1].split()[1],
                                lang,
                                word,
                                int(word in terms),
                                sep="\t",
                                file=out,
                            )
                    for word in sorted(terms):
                        gaps += 1
                        targets, detail = zip(
                            *(check(lang, word, other, v, held) for v in window)
                        )
                        ok = int("-" not in targets and len(set(targets)) == 3)
                        distinct += ok
                        print(
                            book,
                            window[0].split()[1],
                            window[-1].split()[1],
                            lang,
                            word,
                            *detail,
                            ok,
                            sep="\t",
                            file=f,
                        )
            print(
                book,
                "later" if book in screen["BASE"]["LATE"] else "Peshitta",
                lang,
                triples,
                gaps,
                distinct,
                sep="\t",
            )
