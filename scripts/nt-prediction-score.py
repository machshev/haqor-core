"""Recount manual target matches from the archived source-only replies.

Each digit pair records the ranks of the two targets. Zero is absent.
The control items have no second target. A and C predict Greek.
"""

import csv
from pathlib import Path

E = Path("doc/nt-original-language/evidence")
RANKS = {
    "A1": "10 10 01 12 10 21 21 30 12 10 12 10 10 20 20 10 00 20 10 10",
    "A2": "10 10 01 21 10 21 21 30 13 10 12 10 10 20 10 10 00 20 10 10",
    "B1": "13 10 10 01 20 03 30 10 10 10 10 10 10 10 10 10 10 10 30 21",
    "B2": "13 10 10 01 20 03 10 10 20 10 10 10 10 10 10 10 13 10 20 21",
    "C1": "00 10 30 10 00 00 13 10 21 00 00 10 10 10 00 10",
    "C2": "00 10 00 00 00 00 10 10 21 00 00 10 10 10 00 10",
    "D1": "10 20 00 10 00 10 10 10 10 10 20 10 10 10 10 10",
    "D2": "10 20 00 10 00 10 10 10 10 10 20 10 10 10 10 10",
}


def load(name):
    with (E / f"direction-{name}.tsv").open() as f:
        return list(csv.DictReader(f, delimiter="\t"))


def scores(k):
    if k in "AB":
        cases = [r for r in load("key") if r["id"][0] == k]
    else:
        cases = load("paired")
    results = []
    for i, r in enumerate(cases):
        row = [
            k + f"{i + 1:02}",
            r["ref"],
            "control" if r.get("target2") == "-" else "test",
        ]
        for n in "12":
            reader = k + n
            answer = (
                (E / f"direction-{reader}.txt").read_text().splitlines()[i].split("|")
            )
            assert answer[0].split()[0] == ("A" if k in "AC" else "B") + row[0][1:]
            assert answer[1] in ("Y", "N") and len(answer) == 5
            ranks = RANKS[reader].split()[i]
            row.extend([answer[1], ranks])
        results.append(row)
    return results


if __name__ == "__main__":
    print(
        "item",
        "verse",
        "set",
        "recognised1",
        "ranks1",
        "recognised2",
        "ranks2",
        sep="\t",
    )
    for k in "ABCD":
        for row in scores(k):
            print(*row, sep="\t")
