"""Records the sprites and shapes read from the original's renderers and .obj files in the contracts."""
import json,sys
from pathlib import Path
sys.path.insert(0,'scripts')
import contract_check as cc
C=Path('planning/mods/rustpower_2.contract'); mod=cc.Mod('rustpower_2')
SHEET={'array1':'eloraam/logic/array1.png','machine1':'eloraam/machine/machine1.png','machine2':'eloraam/machine/machine2.png','logic1':'eloraam/logic/logic1.png'}
def put(name,**kw):
    p=C/f'{name}.json'
    if not p.exists(): print('no contract',name);return
    t=p.read_text();d=json.loads(t);d.update(kw)
    p.write_text(json.dumps(d,indent=2,ensure_ascii=False)+('\n' if t.endswith('\n') else ''))
W='eloraam/world/world1.png#';M=SHEET['machine1']+'#'
for i,o in enumerate(('ruby','green_sapphire','sapphire','silver','tin','copper','tungsten','nikolite')):
    if (C/f'ore_{o}.json').exists(): put(f'ore_{o}',faces={'all':W+str(32+i)})
put('solar_panel',faces={'top':M+'85','bottom':M+'85','side':M+'86'})
put('grate',faces={'north':M+'45','top':M+'43','bottom':M+'43','south':M+'44','east':M+'44','west':M+'44'})
put('diamond_drawplate',sprite='eloraam/base/items1.png#27');put('wool_card',sprite='eloraam/base/items1.png#28')
put('indigo_dye',sprite='eloraam/base/items1.png#80');put('flax_seeds',sprite='eloraam/world/worlditems1.png#3')
S=SHEET['array1']
def drawn(name):
    """From the .obj the model was generated of: the sprite on each side and the extent."""
    v=cc.default_variant(mod.json(mod.assets/'blockstates'/f'{name}.json'))
    faces,tex,shape=mod.model(v['model']);y=int(v.get('y',0));out={}
    for d in cc.DIRS:
        m=d if d not in cc.HORIZONTAL else cc.HORIZONTAL[(cc.HORIZONTAL.index(d)-y//90)%4]
        for r in faces.get(m) or []:
            n=mod.resolve(r,tex).split('/')[-1].split('_')
            if n[0] in SHEET and n[1].isdigit(): out[d]=f'{SHEET[n[0]]}#{int(n[1])}';break
    return {'faces':out,'shape':'full' if shape==cc.CUBE else list(shape)}
for n in ('accelerator','pump','transformer','null_cell','invert_cell','non_invert_cell','bus_transceiver','pipe'): put(n,**drawn(n))
for n in ('lamp_lit','lamp_inverted_lit','lumar_fixture_lit','lumar_fixture_inverted_lit','cage_lamp_lit','cage_lamp_inverted_lit'):
    if (C/f'{n}.json').exists(): put(n,shape=drawn(n)['shape'])
