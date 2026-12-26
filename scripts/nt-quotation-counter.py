#!/usr/bin/env python3
"""Print fixed NT quotations whose Greek wording diverges from the LXX."""
import csv, json
from pathlib import Path
from unicodedata import normalize

ROOT=Path(__file__).resolve().parents[1]
MORPH=Path('/tmp/sabbath-morph')
LXX=ROOT/'src_texts/MACULA-LXX/lxx.tsv'
SYR=ROOT/'src_texts/Haqor-Review/peshitta'

CASES=[
 ('Matt 2:15','010215','40','2','15','HOS 11:1','quotation cited as Hos 11:1'),
 ('Matt 8:17','010817','40','8','17','ISA 53:4','quotation cited as Isa 53:4'),
 ('John 19:37','041937','43','19','37','ZEC 12:10','quotation cited as Zech 12:10'),
 ('Rom 11:35','061135','45','11','35','JOB 41:11','quotation cited as Job 41:11'),
]
def gr(s):
    s=normalize('NFD',s.lower()).replace('ς','σ')
    return ''.join(c for c in s if 'α'<=c<='ω')
def nt(ref):
    files={'01':'Mt','02':'Mk','03':'Lk','04':'Jn','05':'Ac','06':'Ro'}
    path=next(MORPH.glob(f'*-{files[ref[:2]]}-morphgnt.txt'))
    return ' '.join(c[4] for line in path.read_text(encoding='utf8').splitlines() if (c:=line.split()) and c[0]==ref)
def ot(ref):
    rows=[]
    with LXX.open(encoding='utf8') as f:
        for c in csv.reader(f,delimiter='\t'):
            if len(c)>=6 and c[0]==ref: rows.append(c)
    return ' '.join(c[4] for c in rows), ' '.join(c[2] for c in rows)
def syr(book,ch,verse):
    p=SYR/book/ch/f'{verse}.json'
    data=json.loads(p.read_text(encoding='utf8'))
    return ' '.join(w['surface'] for w in data['words'])
print('case\tGreek NT\tPeshitta Syriac\tLXX Greek\tHebrew\tnote')
for label,ref,b,ch,v,otref,note in CASES:
    og,he=ot(otref)
    print('\t'.join([label,nt(ref),syr(b,ch,v),og,he,note]))
