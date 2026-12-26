"""Bind continuous readers to paired texts, report verse counts and hashes."""

import argparse
import csv
import hashlib
import json
import runpy
from collections import Counter
from pathlib import Path

screen = runpy.run_path(str(Path(__file__).with_name("nt-literary-screen.py")))
d = screen["E"]
sy, gr = screen["aligned"]()


def collect(folder):
    rows = ["batch\titem\tvote\treviewer_note"]
    for book in screen["remaining"]():
        refs = [v for v in gr if v.startswith(book + " ")]
        for i in range(0, len(refs), 115):
            name = book + str(i)
            data = json.loads((folder / (name + ".json")).read_text())
            assert (
                list(data["modelUsage"]) == ["claude-opus-5-6"] and not data["is_error"]
            ), name
            packet = (folder / (name + ".in")).read_text().splitlines()[1:]
            for ref, src, line in zip(
                refs[i : i + 115], packet, data["result"].splitlines(), strict=True
            ):
                item, vote, note = map(str.strip, line.split("|", 2))
                assert src == pair(ref) and ref == book + " " + item, (name, ref, item)
                assert vote in tuple("SGEX") and note, (name, line)
                rows.append("\t".join((name, item, vote, note.replace("\t", " "))))
    (d / "continuous-readers.tsv").write_text("\n".join(rows) + "\n")


def pair(ref):
    return (
        ref.split()[1]
        + " "
        + " / ".join(" ".join(w for w, _ in layer[ref]) for layer in (gr, sy))
    )


def sheet(name):
    with (d / (name + ".tsv")).open() as f:
        return list(csv.DictReader(f, delimiter="\t", quoting=csv.QUOTE_NONE))


def summary():
    totals = Counter()
    seen = set()
    for stem in ("literary", "continuous"):
        for row, opinion in zip(
            sheet(stem + "-ledger"), sheet(stem + "-readers"), strict=True
        ):
            book = row["book"]
            v = book + " " + row["verse"]
            assert v in gr and v not in seen, v
            seen.add(v)
            assert (int(row["gr_words"]), int(row["sy_words"])) == (
                len(gr[v]),
                len(sy[v]),
            ), v
            assert (
                opinion["item"] == row["verse"]
                and opinion["vote"] in tuple("SGEX")
                and opinion["reviewer_note"]
            ), v
            assert opinion["batch"] == book + str(totals[book] // 115 * 115), v
            totals[book, opinion["vote"]] += 1
            totals[book] += 1
    assert seen == set(gr) == set(sy)
    print(
        "book",
        "witness",
        "verses",
        "chapters",
        "sy_words",
        "gr_words",
        "S",
        "G",
        "E",
        "X",
        "paired_sha256",
        sep="\t",
    )
    for book in screen["BASE"]["BOOKS"]:
        keys = [v for v in gr if v.startswith(book + " ")]
        content = "".join(pair(v) + "\n" for v in keys)
        print(
            book,
            "later" if book in screen["BASE"]["LATE"] else "Peshitta",
            totals[book],
            len({v.split(":")[0] for v in keys}),
            *(sum(len(t[v]) for v in keys) for t in (sy, gr)),
            *(totals[book, k] for k in "SGEX"),
            hashlib.sha256(content.encode()).hexdigest(),
            sep="\t",
        )


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "--collect",
        type=Path,
        help="Read original JSON results alongside the .in files",
    )
    args = parser.parse_args()
    if args.collect:
        collect(args.collect)
    summary()
