"""Verify selected encoded forms in Silver and locate a Sinaiticus parallel."""

import re
import sys
from pathlib import Path

pages = Path(sys.argv[1]).read_text().split("\f")
# PDF text is visually ordered and uses legacy font codes. The index
# into the PDF differs from the printed page number.
targets = {
    (21, 16): {11: "qrB", 15: "wqrB qwrbn0", 17: "qrB"},
    (375, 368): {14: "mwF", 15: "bdmwF", 16: "dmwF"},
    (376, 369): {12: "bdmwF dmwth"},
    (435, 428): {23: "bsbrth", 25: "sbr0", 27: "lmsbrw"},
    (493, 486): {
        20: "bsymwthwJ",
        24: "wsny0yN",
        25: "snyN hwyN. * kd dyN 0tglyt bsymwth",
        26: "wmrxmnwth",
        27: "brxmwhY",
    },
    (495, 488): {7: "cb0 hwyt", 9: "cbyt", 10: "bcbyn<"},
    (507, 500): {17: "dngmrwJ", 18: "gmryN", 21: "0tdkyw", 23: "lmdkyw"},
    (508, 501): {5: "lmdkyw"},
}
for (i, page), tests in targets.items():
    p = pages[i].strip().splitlines()
    assert int(p[0].split()[-1]) == page
    lines = {
        int(m[1]): " ".join(m[2].split())[::-1]
        for row in p
        if (m := re.match(r"\s*(\d+)\s+(.*)", row))
    }
    for n, term in tests.items():
        assert term in lines[n], (page, n, term)
print("Silver line checks", sum(map(len, targets.values())))
# Locate the phrase for manual inspection. Strip correction readings,
# retaining first-hand text and expanded overlines in this project file.
xml = Path(sys.argv[2]).read_text()
found = []
for m in re.finditer(
    r'<ab xml:id="V-B(\d+)K(\d+)V(\d+)-([^"]+)".*?</ab>', xml, re.DOTALL
):
    if not 33 <= int(m[1]) <= 59:
        continue
    raw = re.sub(r'<rdg type="corr".*?</rdg>', "", m[0], flags=re.DOTALL)
    simple = re.sub("<[^>]*>", "", raw).replace("ϲ", "σ").replace("\n", "")
    if re.search("ενδ[ει]+κνυσθαι σπουδη", simple):
        found.append((m[4], m[2], m[3]))
print("Sinaiticus candidates", found)
assert found == [("46-HEB", "6", "11"), ("49-TITUS", "3", "2")]
