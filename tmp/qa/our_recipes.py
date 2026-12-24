import json,glob,os,sys,re
m=sys.argv[1]; skip=re.compile(sys.argv[2]) if len(sys.argv)>2 else None
sh=lambda i:(lambda t:t.replace(m+':','').replace('minecraft:','~'))(i if isinstance(i,str) else json.dumps(i,separators=(',',':')).replace('"',''))
for f in sorted(glob.glob(f'mods/{m}/content/data/{m}/recipe/**/*.json',recursive=True)):
    n=os.path.basename(f)[:-5]
    if skip and skip.search(n): continue
    r=json.load(open(f)); t=r['type'].split(':')[1].replace('crafting_','')
    res=r.get('result'); res=(sh(res.get('id',res.get('item','?')))+'x'+str(res.get('count',1))) if isinstance(res,dict) else sh(res)
    if 'pattern' in r: b='/'.join(r['pattern'])+' '+' '.join(f'{k}={sh(v)}' for k,v in r['key'].items())
    else: b=' + '.join(sh(x) for x in r.get('ingredients',[r.get('ingredient')]))
    print(f"{n}: {t} {res} <- {b}")
