"""contact.py OUT items|blocks [REGEX]: a labelled sheet of what each item or block model shows (its first textures)."""
import json,re,sys
from pathlib import Path
from PIL import Image,ImageDraw
A=Path('mods/rustpower_2/content/assets/rustpower_2'); out,kind=sys.argv[1:3]; rx=re.compile(sys.argv[3] if len(sys.argv)>3 else '')
def tex(r):
    ns,_,p=r.partition(':'); 
    if not p: ns,p='minecraft',r
    f=A/f'textures/{p}.png' if ns=='rustpower_2' else None
    return Image.open(f).convert('RGBA').crop((0,0,16,16)) if f and f.exists() else None
rows=[]
skip=re.compile(r'^(cover|half|panel|gate|cell|bus_transceiver_|fixture_|cage_lamp_|lamp_|.*_paint_|frame_|array)')
for f in sorted((A/('models/item' if kind=='items' else 'models/block')).glob('*.json')):
    if f.is_dir() or not rx.search(f.stem) or skip.search(f.stem): continue
    t=json.loads(f.read_text()).get('textures',{}); seen=[]
    for k in ('layer0','all','up','north','south','east','west','down',*t):
        v=t.get(k); v=v.get('sprite') if isinstance(v,dict) else v
        if v and not v.startswith('#') and v not in seen: seen.append(v)
    rows.append((f.stem,seen[:3]))
W=8; im=Image.new('RGB',(W*125,(len(rows)+W-1)//W*52),(70,90,90)); d=ImageDraw.Draw(im)
for i,(n,ts) in enumerate(rows):
    x,y=i%W*125,i//W*52
    for j,t in enumerate(ts):
        s=tex(t)
        if s: s=s.resize((36,36),0); im.paste(s,(x+2+j*39,y+1),s)
        else: d.text((x+4+j*39,y+10),t.split('/')[-1][:7],fill=(255,255,0))
    d.text((x+2,y+39),n[:20],fill=(255,255,255))
im.save(out,quality=70); print(len(rows),im.size)
