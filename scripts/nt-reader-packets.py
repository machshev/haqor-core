"""Rebuild the tool-free reader inputs in a supplied local folder."""

import csv
import pathlib
import runpy
import sys

d = pathlib.Path("doc/nt-original-language/evidence")


def sheet(name):
    return list(
        csv.DictReader(
            open(d / (name + ".tsv")), delimiter="\t", quoting=csv.QUOTE_NONE
        )
    )


def send(label, prompt, rows):
    if sys.argv[2:] == ["--remaining"]:
        if label.startswith(("audit", "prior")):
            return
        print(label)
    (pathlib.Path(sys.argv[1]) / (label + ".in")).write_text(
        prompt + "\n" + "\n".join(rows) + "\n"
    )


r = []
for name in ("peshitta-greek-slips", "old-syriac-greek-slips", "short-list"):
    for row in sheet(name):
        verse = row.get("verse") or row.get("passage")
        note = (
            row.get("what the Greek has, and the Syriac")
            or row["what"] + " " + row["reason and reply"]
        )
        r.append(f"{len(r) + 1} {name} {verse} {note}")
for i in range(0, len(r), 44):
    send(
        "audit" + str(i),
        "Reassess each claim for whether the local evidence requires Greek contact vs a surviving Semitic explanation. Greek influence could be later revision, Greek source, or a Greek copyist. Specific reason for EVERY item incl duplicates. No inventions. No other text. Return one row per input strictly ID|contact or open or neutral|a specific 10-20 word reason including the diagnostic word. contact means positive evidence for Greek mediation, open means genuinely ambiguous, neutral means ordinary language or uninformative. Do not claim independent witness verification.",
        r[i : i + 44],
    )
screen = runpy.run_path("scripts/nt-literary-screen.py")
sy, gr = screen["aligned"]()
extension = sys.argv[2:] == ["--remaining"]
for book in screen["remaining"]() if extension else screen["BOOKS"]:
    refs = [v for v in gr if v.split()[0] == book]
    for i in range(0, len(refs), 115):
        send(
            book + str(i),
            f"""Read every paired verse as a Semitic-origin advocate and critical philologist. Greek TR / unpointed Syriac in Hebrew letters ({"Revelation is later Syriac" if not extension else book + (" is later Syriac" if book in screen["BASE"]["LATE"] else " is Peshitta")}). Look especially for sustained Syriac literary effects disrupted in Greek, alternate parsing that resolves a real Greek difficulty or the reverse. Discount ordinary idioms, shared repetition, Greek variants or missing text. Do not invent. Output ONE compact row per verse: chapter:verse|S or G or E or X|specific observation in 4-10 words, citing diagnostic form where useful. S or G = concrete directional lead, E=even or weak, X=alignment concern. No headings. ID is mandatory.""",
            [
                v.split()[1]
                + " "
                + " ".join(w for w, _ in gr[v])
                + " / "
                + " ".join(w for w, _ in sy[v])
                for v in refs[i : i + 115]
            ],
        )

discovery = sheet("all-evidence")
for i in range(0, len(discovery), 86):
    send(
        "prior" + str(i),
        """Re-examine every observation as a critical advocate of Semitic originals. For each, can a Semitic base subsequently revised toward Greek explain it? Output a single row per original ID, no headings. ID|label|specific 6-12 word reason. Labels: G Greek contact compatible with translation or revision, R actual older contrasting reading favours revision, S positive Semitic lead, N nondiagnostic or other. Use R only if older wording explicitly supplied. Do not infer direction from style alone. Do not invent testimony. Include every ID in order.""",
        [
            " ".join(
                r[k] for k in ["id", "book", "passage", "observation or claim", "reply"]
            )
            for r in discovery[i : i + 86]
        ],
    )
