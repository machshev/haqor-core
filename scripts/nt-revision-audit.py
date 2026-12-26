"""Bind tool-free reviewer opinions to the original rows and rebuild the book ledger."""

import csv
import re
import runpy
from collections import Counter
from pathlib import Path

base = runpy.run_path(str(Path(__file__).with_name("nt-direction.py")))
E = base["E"]
BOOKS = base["BOOKS"]
MORPH = [
    "Mt",
    "Mk",
    "Lk",
    "Jn",
    "Ac",
    "Ro",
    "1Co",
    "2Co",
    "Ga",
    "Eph",
    "Php",
    "Col",
    "1Th",
    "2Th",
    "1Ti",
    "2Ti",
    "Tit",
    "Phm",
    "Heb",
    "Jas",
    "1Pe",
    "2Pe",
    "1Jn",
    "2Jn",
    "3Jn",
    "Jud",
    "Re",
]
NAMES = [
    "Matthew",
    "Mark",
    "Luke",
    "John",
    "Acts",
    "Romans",
    "1 Corinthians",
    "2 Corinthians",
    "Galatians",
    "Ephesians",
    "Philippians",
    "Colossians",
    "1 Thessalonians",
    "2 Thessalonians",
    "1 Timothy",
    "2 Timothy",
    "Titus",
    "Philemon",
    "Hebrews",
    "James",
    "1 Peter",
    "2 Peter",
    "1 John",
    "2 John",
    "3 John",
    "Jude",
    "Revelation",
]


def sheet(name):
    with (E / (name + ".tsv")).open() as f:
        return list(csv.DictReader(f, delimiter="\t", quoting=csv.QUOTE_NONE))


def write(name, rows):
    with (E / (name + ".tsv")).open("w") as f:
        print(*rows[0].keys(), sep="\t", file=f)
        for row in rows:
            print(*row.values(), sep="\t", file=f)


def audit():
    readers = sheet("revision-readers")
    slips = []
    shortlist = []
    for name in ("peshitta-greek-slips", "old-syriac-greek-slips", "short-list"):
        for n, r in enumerate(sheet(name), 1):
            short = name == "short-list"
            i = len(slips) + len(shortlist)
            response = readers[i]
            assert (
                int(response["item"]) == i + 1
                and response["batch"] == f"audit{i // 44 * 44}"
            )
            ref = r["passage"] if short else r["verse"]
            book = ref.rsplit(" ", 1)[0].replace(" ", "")
            assert book in BOOKS, ref
            vote = response["vote"]
            assert vote in ("contact", "open", "neutral")
            prior = r["from a Semitic source?"] if short else r["finding"]
            desc = r["what"] if short else r["what the Greek has, and the Syriac"]
            if vote == "contact":
                route = (
                    "already possible in older Syriac"
                    if name.startswith("old")
                    else (
                        "later version"
                        if book in base["LATE"]
                        else "translation or revision unresolved"
                    )
                )
            else:
                route = "no route assigned"
            (shortlist if short else slips).append(
                {
                    "id": i + 1,
                    "source": name,
                    "row": n,
                    "book": book,
                    "ref": ref,
                    "prior": prior,
                    "probe": desc,
                    "vote": vote,
                    "route": route,
                    "reason": response["reviewer_note"],
                }
            )
    assert len(readers) == len(slips) + len(shortlist) == 257
    survivors = [r for r in slips if r["prior"].startswith("Survives")]
    for label, group in [
        ("audit", slips),
        ("survivors", survivors),
        ("shortlist", shortlist),
    ]:
        write("revision-" + label, group)
        print(label, len(group), Counter(r["vote"] for r in group))
    for k in sorted({r["prior"] for r in slips}):
        print(k, Counter(r["vote"] for r in slips if r["prior"] == k))
    return slips, shortlist


def ledger():
    slips, shortlist = audit()
    discovery = sheet("all-evidence")
    original = Counter(r["book"] for r in discovery)
    prior = Counter()
    for i, (src, vote) in enumerate(
        zip(discovery, sheet("revision-prior"), strict=True)
    ):
        assert all(src[k] == vote[k] for k in ("id", "book", "passage"))
        assert vote["batch"] == f"prior{i // 86 * 86}"
        assert vote["vote"] in tuple("GRSN")
        prior[src["book"], vote["vote"]] += 1
    quotations = Counter(r["book"] for r in sheet("quotation-screen"))
    reviews = sheet("literary-readers")
    verses = sheet("literary-ledger")
    counts = Counter()
    for row, verse in zip(reviews, verses, strict=True):
        b = re.sub("[0-9]+$", "", row["batch"])
        assert (b, row["item"]) == (verse["book"], verse["verse"])
        assert row["vote"] in ("S", "G", "E", "X")
        counts[b, row["vote"]] += 1
    direction = sheet("direction-counts")
    register = {r["text"]: r for r in sheet("register")}
    rows = []
    for i, (book, morph, name) in enumerate(zip(BOOKS, MORPH, NAMES, strict=True)):
        r = direction[i]
        assert book == r["scope"]
        reads = [s for s in slips if s["book"] == book]

        def refs(data, b=book):
            return ",".join(str(x["id"]) for x in data if x["book"] == b) or "-"

        rows.append(
            dict(
                book=name,
                witness="later" if book in base["LATE"] else "Peshitta",
                prior_records=original[name],
                **{"prior_" + k: prior[name, k] for k in "GRSN"},
                register=register[morph]["full"],
                one_word=r["single"],
                paired=r["paired"],
                real=r["real"],
                rotated=r["rotated"],
                quotation_pairs=quotations[morph],
                revision_ids=refs(slips),
                shortlist_ids=refs(shortlist),
                contact_flags=sum(x["vote"] == "contact" for x in reads),
                **{
                    k: counts[book, k] if (book, "E") in counts else "-" for k in "SGEX"
                },
            )
        )
    assert sum(r["prior_records"] for r in rows) == 857
    assert sum(r["quotation_pairs"] for r in rows) == len(sheet("quotation-screen"))
    write("direction-ledger", rows)


if __name__ == "__main__":
    ledger()
