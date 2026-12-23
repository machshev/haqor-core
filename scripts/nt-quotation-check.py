"""Find shared three-word sequences in local Digital Syriac Corpus HTML.

Pass a directory containing files named syr1 through syr23 and syr549 through
syr576, each saved from https://syriaccorpus.org/<number>. See the discussion
of manual follow-up and false matches in evidence/syriac-quotations.md.
"""
import argparse
import csv
import re
from collections import defaultdict
from pathlib import Path

SHORTLIST = (Path(__file__).resolve().parents[1] / "doc" /
             "nt-original-language" / "evidence" / "short-list.tsv")
LETTERS = str.maketrans("ܐܒܓܕܖܗܘܙܚܛܜܝܞܟܠܡܢܣܤܥܦܧܨܩܪܫܬ",
                        "אבגדדהוזחטטייכלמנססעפפצקרשת")
FINAL = str.maketrans("ךםןףץ-", "כמנפצ ")


def sections(directory):
    for number in [*range(1, 24), *range(549, 577)]:
        path = directory / f"syr{number}"
        page = path.read_text(encoding="utf-8")
        parts = re.split(r'id="Head-id[.]+([^"]+)"', page)
        if len(parts) == 1:
            if number != 570:
                raise ValueError(f"No section markers in {path}")
            parts = ["", "whole", page]
        for section, body in zip(parts[1::2], parts[2::2], strict=True):
            tokens = re.findall(r'class="sedra">([^<]*)</a>', body)
            words = re.sub("[^ܐ-ܬ ]", "", " ".join(tokens)).translate(LETTERS)
            yield number, section, words.split()


def triples(words):
    return zip(words, words[1:], words[2:])


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path)
    args = parser.parse_args()
    index = defaultdict(set)
    with SHORTLIST.open(encoding="utf-8") as source:
        for row in csv.DictReader(source, delimiter="\t", quoting=csv.QUOTE_NONE):
            for phrase in triples(row["Peshitta verse"].translate(FINAL).split()):
                index[phrase].add(int(row["nr"]))
    seen = set()
    hits = defaultdict(set)
    for number, section, words in sections(args.directory):
        if words:
            seen.add(number)
        for phrase in triples(words):
            for case in index.get(phrase, ()):
                hits[case, number, section].add(" ".join(phrase))
    if len(seen) != 51:
        raise ValueError(f"Expected 51 texts with word links, found {len(seen)}")
    print("case\tcorpus_id\tsection\tmatching phrases")
    for key, phrases in sorted(hits.items()):
        print(*key, " / ".join(sorted(phrases)), sep="\t")


if __name__ == "__main__":
    main()
