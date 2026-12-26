#!/usr/bin/env python3
"""Screen Greek NT four-word runs against the aligned MACULA LXX."""
import csv, sys
from collections import defaultdict
from pathlib import Path
from unicodedata import normalize

ROOT = Path(__file__).resolve().parents[1]
MORPH = Path(sys.argv[1]) if len(sys.argv) > 1 else Path('/tmp/sabbath-morph')
LXX = Path(sys.argv[2]) if len(sys.argv) > 2 else ROOT / 'src_texts/MACULA-LXX/lxx.tsv'
OUT = Path(sys.argv[3]) if len(sys.argv) > 3 else ROOT / 'doc/nt-original-language/evidence/quotation-screen.tsv'
if LXX.is_dir(): LXX = LXX / 'lxx.tsv'

def greek(s):
    s = normalize('NFD', s.lower()).replace('ς', 'σ')
    return ''.join(c for c in s if 'α' <= c <= 'ω')

def nt_words(path):
    rows=[]
    for line in path.read_text(encoding='utf8').splitlines():
        c=line.split()
        if len(c)>=5: rows.append((c[0], greek(c[4])))
    return rows

ot=[]
with LXX.open(encoding='utf8') as f:
    for c in csv.reader(f, delimiter='\t'):
        if len(c)>=6: ot.append((c[0], c[1], c[2], c[4], greek(c[4])))
n=4
index=defaultdict(list)
for i in range(len(ot)-n+1):
    if len({ot[j][0] for j in range(i,i+n)}) != 1: continue
    key=tuple(ot[j][4] for j in range(i,i+n))
    if all(key): index[key].append(i)
hits=[]
for path in sorted(MORPH.glob('*-morphgnt.txt')):
    words=nt_words(path)
    for i in range(len(words)-n+1):
        # MorphGNT's six-digit location is book/chapter/verse.  Keep all four
        # tokens inside one verse, not merely one chapter.
        if words[i][0][:6] != words[i+n-1][0][:6]: continue
        key=tuple(words[j][1] for j in range(i,i+n))
        places=index.get(key, [])
        if not places or len(places)>12: continue
        for p in places:
            heb=' '.join(ot[p+j][2] for j in range(n))
            hits.append((len(places), path.name.split('-')[1], words[i][0], ' '.join(key), ot[p][0], heb))
hits.sort(key=lambda x:(x[0],x[1],x[2],x[4]))
OUT.parent.mkdir(parents=True, exist_ok=True)
with OUT.open('w',encoding='utf8',newline='') as f:
    w=csv.writer(f,delimiter='\t'); w.writerow(['lxx_count','book','nt_ref','greek_4gram','lxx_ref','hebrew_span']); w.writerows(hits)
print(f'nt_files={len(list(MORPH.glob("*-morphgnt.txt")))} distinct_lxx_verses={len({x[0] for x in ot})} indexed_4grams={len(index)} hits={len(hits)} output={OUT}')
for row in hits[:40]: print('\t'.join(map(str,row)))
