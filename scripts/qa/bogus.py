"""Lists contract scenarios that cannot test anything: unknown blocks, or a check that matches anything.
Usage: bogus.py MOD [FILE ...]"""
import json,glob,re,os,sys
m=sys.argv[1]; C=f'mods/{m}/content/'
known={os.path.basename(f)[:-5] for f in glob.glob(C+'data/**/*.json',recursive=True)}
rows=[]
for f in sorted(glob.glob(f'planning/mods/{m}.contract/*.json')):
    n=os.path.basename(f)[:-5]
    for x in json.load(open(f)).get('scenarios',[]):
        t=json.dumps(x['steps']); ids=set(re.findall(m+r':([a-z_0-9]+)',t))-known; why=[]
        if ids: why.append('unknown '+','.join(sorted(ids)))
        if '".*"' in t: why.append('matches anything')
        for s in x['steps']:
            e=s.get('expect_block')
            if e and len(e)>4 and isinstance(e[4],dict) and set(e[4])-{'facing','lit','powered','axis','color','age','triggered','delay','persistent','distance'}: why.append('properties '+','.join(e[4]))
        if why: rows.append((n,x['level'],x['name'][:60],'; '.join(dict.fromkeys(why))[:140]))
for r in rows: print(*r,sep=' | ')
print(len(rows),'scenarios')
