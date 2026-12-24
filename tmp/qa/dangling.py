#!/usr/bin/env python3.13
"""dangling.py MOD: ids in the mod's recipes, loot tables, tags, tabs, lang and models that name nothing."""
import json, re, sys
from pathlib import Path
R = Path(__file__).resolve().parents[2]; m = sys.argv[1]; C = R / f'mods/{m}/content'; D = C / f'data/{m}'
blocks = {p.stem: json.loads(p.read_text()) for p in (D / 'horizon/block').glob('*.json')}
items = {p.stem for p in (D / 'horizon/item').glob('*.json')} | {n for n, d in blocks.items() if d.get('item')}
van = json.loads(sorted((R / 'target/e2e/source').glob('*/.local/horizon-client/26.3/command-registries.json'))[-1].read_text())
def find(o, key):
    if isinstance(o, dict):
        for k, v in o.items():
            if k.endswith(key) and isinstance(v, (list, dict)): return {str(x).removeprefix('minecraft:') for x in v}
        for v in o.values():
            if r := find(v, key): return r
vi = {str(x).removeprefix('minecraft:') for x in van['items']}
def ids(o):
    if isinstance(o, dict):
        for v in o.values(): yield from ids(v)
    elif isinstance(o, list):
        for v in o: yield from ids(v)
    elif isinstance(o, str): yield o
n = 0
for sub in ('recipe', 'loot_table', 'horizon/creative_tab', 'tags', 'worldgen'):
    for f in sorted((D / sub).rglob('*.json')):
        own = {p.stem for s in ('configured_feature', 'placed_feature') for p in (D / 'worldgen' / s).glob('*.json')} if sub == 'worldgen' else set()
        for i in set(ids(json.loads(f.read_text()))):
            if i.startswith(m + ':') and '/' not in i and i.split(':')[1] not in items | set(blocks) | own | {p.stem for p in (D / 'horizon').rglob('*.json')}:
                print(f.relative_to(D), i); n += 1
            if sub == 'recipe' and vi and re.fullmatch(r'minecraft:\w+', i) and i.split(':')[1] not in vi and not i.startswith(('minecraft:crafting', 'minecraft:smelting', 'minecraft:blasting', 'minecraft:custom', 'minecraft:damage', 'minecraft:block_state')):
                print(f.relative_to(D), i); n += 1
print(n, 'dangling;', len(vi), 'vanilla items known')
