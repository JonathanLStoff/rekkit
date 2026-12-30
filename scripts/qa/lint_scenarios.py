#!/usr/bin/env python3.13
"""lint_scenarios.py MOD [--fix]: scenario steps the harness cannot mean what they say."""
import json, re, sys, glob
from pathlib import Path
m = sys.argv[1]; fix = '--fix' in sys.argv; n = 0
C = Path(f'mods/{m}/content/data/{m}/horizon'); own = {p.stem for k in ('block', 'item') for p in (C / k).glob('*.json')}
for p in (C / 'fluid').glob('*.json'):  # a fluid file makes its block and its bucket
    f = json.loads(p.read_text()); own |= {str(f.get(k, p.stem)).split(':')[-1] for k in ('block', 'bucket_item')}
sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import checkout  # noqa: E402
# A worktree has no prepared resources of its own: the main checkout's then.
FOUND = [p for base in (Path('.'), checkout.MAIN) for p in sorted((base / 'target/e2e/source').glob('*/.local/horizon-client/26.*/command-registries.json'))[-1:]]
van = json.loads(FOUND[0].read_text())
blocks = set(van['blocks']); items = set(van['items'])
known = lambda i: (i.split(':')[1] in own) if i.startswith(m + ':') else (i in blocks | items or i.removeprefix('minecraft:') in blocks | items)
STATE = re.compile(r'(?<!\\)\[((?:[a-z_]+=[a-z0-9_]+,?)+)\]')
for f in sorted(glob.glob(f'planning/mods/{m}.contract/*.json')) + [f'planning/mods/{m}.features.json']:
    d = json.loads(Path(f).read_text()); ch = False
    for s in d.get('scenarios', []):
        put = {}; say = lambda t: print(f'{Path(f).name}: L{s["level"]} {s["name"][:50]!r}: {t}')
        for st in s['steps']:
            for k, v in st.items():
                if k == 'setblock':
                    put[tuple(v[:3])] = v[3]
                    if not known(v[3].split('[')[0].split('{')[0]): say(f'no block {v[3]}'); n += 1
                if k == 'insert':
                    b = put.get(tuple(v[:3]))
                    if b is None: say(f'insert where nothing was put {v}'); n += 1
                    elif 'buffer' in b: say(f'insert into an unopened buffer {v}'); n += 1
                    if not isinstance(v[3], str) or not known(v[3]): say(f'insert {v}'); n += 1
                if k in ('hold', 'give', 'use') and isinstance(v, str) and not known(re.split(r'[\[{]', v)[0]): say(f'{k} {v}'); n += 1
                if k in ('expect_block', 'expect_data') and isinstance(v[3], str):
                    x = STATE.sub(lambda g: r'\[(?:[^\]]*,)?' + g[1].rstrip(',').replace(',', '[^]]*,') + r'[,\]]', v[3])
                    if x != v[3]:
                        say(f'{k} {v[3]}'); n += 1
                        if fix: v[3] = x; ch = True
                    if len(v) > 4: say(f'{k} has more than four parts {v}'); n += 1
                if k == 'expect_data' and re.search(r'rotation=|"energy"|: \d+\.0$', str(v[3])): say(f'{k} {v[3]}'); n += 1
    if ch:
        t = Path(f).read_text().split('\n')[1]
        Path(f).write_text(json.dumps(d, indent=len(t) - len(t.lstrip())) + '\n')
print(n)
