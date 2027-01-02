#!/usr/bin/env python3.13
"""show.py 'regex': steps of every contract scenario above level 1 whose name or item matches. show.py -t RUN 'regex': its trace."""
import json,glob,re,sys
if sys.argv[1]=='-t':
    for l in open(f'tmp/qa/trace_{sys.argv[2]}.jsonl'):
        s,w,r,*t=json.loads(l)
        if s and re.search(sys.argv[3],s) and w[0] not in('fill','close') and not re.match('forceload|difficulty|clear|effect|kill|gamemode c',' '.join(w[1:2])): print(' '.join(w)[:170],'=>',json.dumps(r)[:int(sys.argv[4]) if len(sys.argv)>4 else 330])
else:
    for f in sorted(glob.glob('planning/mods/rustpower_2.contract/*.json')):
        n=f.split('/')[-1][:-5]
        for s in json.load(open(f)).get('scenarios',[]):
            if s['level']>1 and re.search(sys.argv[1],n+' '+s['name']): print('##',n,s['level'],s['name'],'\n  ',json.dumps(s['steps']))
