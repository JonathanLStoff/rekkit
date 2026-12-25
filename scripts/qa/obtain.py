"""Lists a mod's blocks and items a survival player has no way to get: no recipe result, no loot, no code gives it.
Usage: obtain.py MOD"""
import json,glob,os,re,sys
m=sys.argv[1]; D=f'mods/{m}/content/data/'
name=lambda f:os.path.basename(f)[:-5]
ids={f'{m}:{name(f)}' for k in('block','item') for f in glob.glob(f'{D}{m}/horizon/{k}/*.json')}
made=set()
for f in glob.glob(D+'**/recipe/**/*.json',recursive=True):
    r=json.load(open(f)); made|=set(re.findall(m+r':[a-z_0-9]+',json.dumps([r.get(k) for k in('result','results','output','outputs')])))
drops=set()
for f in glob.glob(D+'**/loot_table/**/*.json',recursive=True):
    own=f'{m}:{name(f)}'; drops|={i for i in re.findall(m+r':[a-z_0-9]+',open(f).read()) if i!=own}
gen=set()
for f in glob.glob(D+'**/worldgen/**/*.json',recursive=True): gen|=set(re.findall(m+r':[a-z_0-9]+',open(f).read()))
left=sorted(ids-made-drops-gen)
print(len(ids),'ids;',len(left),'without a recipe, drop or world generation:'); print(' '.join(i.split(':')[1] for i in left))
