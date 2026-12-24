#!/usr/bin/env python3.13
"""states_check.py MOD: our block files against vanilla's prepared state table, by the rules of the
engine's mod_content.rs, and each blockstate file against the states the block really has."""
import itertools, json, sys
from pathlib import Path
mod = sys.argv[1]
facts = next(Path('target/e2e/source').glob('*/.local/horizon-client/26.3')).rglob('facts.json')
facts = json.loads(next(facts).read_text())
van = {}
for row in facts['states']:
    van.setdefault(row[0], []).append(row[4].get('properties') or {})
def matches(cond, st):
    if 'OR' in cond: return any(matches(c, st) for c in cond['OR'])
    if 'AND' in cond: return all(matches(c, st) for c in cond['AND'])
    return all(st.get(k) in str(v).split('|') for k, v in cond.items())
bad = 0; total = 0
def say(n, t):
    global bad; bad += 1; print(f'{n}: {t}')
root = Path(f'mods/{mod}/content')
for f in sorted(root.glob('data/*/horizon/block/*.json')):
    d = json.loads(f.read_text()); n = f.stem; ns = f.parts[-4]
    states = van.get(d['template'])
    if not states: say(n, f"no template {d['template']}"); continue
    own = {k: ['false', 'true'] if p['type'] == 'boolean' else p['values'] for k, p in d.get('state_properties', {}).items()}
    for k in own:
        if k in states[0]: say(n, f"declares {k}, which {d['template']} has")
    for k, v in d.get('default_state', {}).items():
        if k in own and v not in own[k]: say(n, f'default {k}={v} is no value')
        if k not in own and not any(s.get(k) == v for s in states): say(n, f"default {k}={v}: not on {d['template']}")
    if 'shapes' in d:
        p = d['shapes']['property']; have = {s.get(p) for s in states}
        if have != set(d['shapes']['values']): say(n, f"shapes by {p}: template has {have}")
    alls = [{**s, **dict(zip(own, c))} for s in states for c in itertools.product(*own.values())]
    total += len(alls)
    bs = root / f'assets/{ns}/blockstates/{n}.json'
    if not bs.exists(): say(n, 'no blockstates file'); continue
    b = json.loads(bs.read_text())
    if 'variants' in b:
        conds = [dict(x.split('=') for x in k.split(',') if x) for k in b['variants']]
        unknown = {k for c in conds for k in c if k not in alls[0]}
        if unknown: say(n, f'blockstates name {unknown}, states have {sorted(alls[0])}')
        miss = sum(not any(matches(c, s) for c in conds) for s in alls)
        if miss: say(n, f'{miss} of {len(alls)} states have no model')
print(bad, 'problems,', total, 'states')
