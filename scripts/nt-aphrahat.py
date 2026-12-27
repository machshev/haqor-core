"""Find maximal consonantal matches in the archived Syriac Corpus pages."""

import hashlib
import re
import runpy
import sys
import xml.etree.ElementTree as ET
from collections import defaultdict
from pathlib import Path

base = runpy.run_path(str(Path(__file__).with_name("nt-literary-screen.py")))
sy, _ = base["aligned"]()
root = base["E"]
corpus, apparatus, cntr = map(Path, sys.argv[1:4])
focus = set(sys.argv[4:])
assert (
    hashlib.sha256(apparatus.read_bytes()).hexdigest()
    == "7784061eec3efcf48aebb9aad12b2a783eed4983c3faa724b2b73f64b3d2e954"
)
variants = defaultdict(list)
books = ET.parse(apparatus).findall(".//{*}div[@type='book']")
for book, div in zip(base["BASE"]["BOOKS"], books, strict=True):
    for app in div.iterfind(".//{*}app"):
        chapter, span = app.attrib["loc"].split(":")
        ends = list(map(int, span.split("-")))
        for v in range(ends[0], ends[-1] + 1):
            variants[f"{book} {chapter}:{v}"].append(
                " / ".join(" ".join("".join(r.itertext()).split()) or "-" for r in app)
            )
index = defaultdict(list)
verses = {ref: [w for w, _ in tokens] for ref, tokens in sy.items()}
for ref, words in verses.items():
    for i in range(len(words) - 3):
        index[tuple(words[i : i + 4])].append((ref, i))

convert = str.maketrans("ܐܒܓܕܖܗܘܙܚܛܜܝܞܟܠܡܢܣܤܥܦܧܨܩܪܫܬ", "אבגדדהוזחטטייכלמנססעפפצקרשת")
manifest = (root / "six-sources.tsv").read_text().splitlines()
with (root / "aphrahat.tsv").open("w") as f:
    print(
        "work",
        "section",
        "start",
        "verse",
        "nt_start",
        "length",
        "apps",
        "match",
        sep="\t",
        file=f,
    )
    for n in range(1, 24):
        raw = (corpus / f"syr{n}").read_bytes()
        parts = re.split(r'id="Head-id\.+([^"]+)"', raw.decode())
        assert parts[1::2] == [str(i) for i in range(1, len(parts) // 2 + 1)]
        count = hits = long = 0
        for sec, body in zip(parts[1::2], parts[2::2], strict=True):
            terms = re.findall(r'class="sedra">([^<]*)</a>', body)
            a = re.sub("[^ܐ-ܬ ]", "", " ".join(terms)).translate(convert).split()
            count += len(a)
            for j in range(len(a) - 3):
                for ref, i in index.get(tuple(a[j : j + 4]), ()):
                    b = verses[ref]
                    if i and j and a[j - 1] == b[i - 1]:
                        continue
                    k = 4
                    while i + k < len(b) and j + k < len(a) and a[j + k] == b[i + k]:
                        k += 1
                    hits += 1
                    print(
                        n,
                        sec,
                        j + 1,
                        ref,
                        i + 1,
                        k,
                        len(variants[ref]),
                        " ".join(b[i : i + k]),
                        sep="\t",
                        file=f,
                    )
                    if k >= 8 and variants[ref]:
                        long += 1
                    if ref in focus or (not focus and k >= 8 and variants[ref]):
                        print(" ".join(a[max(j - 9, 0) : j + k + 12]))
                        print(
                            n,
                            sec,
                            ref,
                            " ".join(b[:i]),
                            "[",
                            " ".join(b[i : i + k]),
                            "]",
                            " ".join(b[i + k :]),
                            *variants[ref],
                        )
        assert manifest[n] == f"{n}\t{count}\t{hashlib.sha256(raw).hexdigest()}"
        print(n, count, hits, long, file=sys.stderr)

# Preserve line checksums, including damaged and correction-bearing rows.
targets = {
    "40005044",
    "40009013",
    "40018028",
    "40026028",
    "41002017",
    "41010021",
    "41010024",
    "41014024",
    "42016009",
    "43003013",
    "46006005",
    "46013003",
    "48003012",
}
with (root / "aphrahat-greek.tsv").open("w") as f:
    print("key", "witness", "sha256_line", sep="\t", file=f)
    found = set()
    for path in sorted((cntr / "class 1").glob("*.txt")):
        for line in path.read_text().splitlines():
            if line[:8] in targets:
                found.add(line[:8])
                print(
                    line[:8],
                    path.stem,
                    hashlib.sha256(line.encode()).hexdigest(),
                    sep="\t",
                    file=f,
                )
    assert found == targets
