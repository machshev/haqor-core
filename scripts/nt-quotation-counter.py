"""Compare nine specific citations, including places missed by exact matching."""

import json
import runpy
import sys
from pathlib import Path
from xml.etree import ElementTree

study = runpy.run_path(str(Path(__file__).with_name("nt-quotation-study.py")))
nt = {code: words for (_, code), words in study["morph"](Path(sys.argv[1])).items()}
ot = study["lxx"](Path(sys.argv[2]))
cases = [
    ("Matt 2:15", "010215", "Hos.11.1", "Hosea.11.1"),
    ("Matt 8:17", "010817", "Isa.53.4", "Isaiah.53.4"),
    ("John 19:37", "041937", "Zech.12.10", "Zechariah.12.10"),
    ("Rom 11:35", "061135", "Job.41.3", "Job.41.3"),
    ("2Cor 6:2", "080602", "Isa.49.8", "Isaiah.49.8"),
    ("Heb 1:5", "190105", "Ps.2.7", "Psalms.2.7"),
    ("Heb 1:9", "190109", "Ps.44.8", "Psalms.45.8"),
    ("1Pet 2:7", "210207", "Ps.117.22", "Psalms.118.22"),
    ("Heb 8:11", "190811", "Jer.38.34", "Jeremiah.31.34"),
]


def hebrew(key):
    name, c, v = key.split(".")
    tree = ElementTree.parse(f"src_texts/UXLC/Books/{name}.xml")
    node = tree.find(f'.//c[@n="{c}"]/v[@n="{v}"]')
    return " ".join(w.text.replace("/", "") for w in node if w.tag in ("w", "k"))


def sy(code):
    b, c, v = (int(code[i : i + 2]) for i in (0, 2, 4))
    doc = json.loads(
        Path(f"src_texts/Haqor-Review/peshitta/{b + 39}/{c}/{v}.json").read_text()
    )
    return " ".join(w["surface"] for w in doc["words"])


print("NT", "Greek", "Syriac", "LXX", "Greek_OT", "MT", "Hebrew", sep="\t")
for name, ref, l, h in cases:
    print(name, " ".join(nt[ref]), sy(ref), l, " ".join(ot[l]), h, hebrew(h), sep="\t")
