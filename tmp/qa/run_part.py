#!/usr/bin/env python3.13
"""run_part.py MOD BINS PART/PARTS [--stages REGEX] [--only REGEX]: the harness's own live session over a part
of the plan: the contract scenarios (stage 10) unless --stages says otherwise, those whose name or block
matches --only. A command that times out ends the run (the game hangs). Needs a build (e2e_harness.py --setup-only)
and a packed mod. Report: target/e2e-report/part_<part>/ and tmp/qa/part_<part>.json."""
import argparse, functools, json, re, sys, time
from pathlib import Path
ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / 'scripts'))
import e2e_harness as h
p = argparse.ArgumentParser(); p.add_argument('mod'); p.add_argument('bins', type=Path); p.add_argument('part')
p.add_argument('--stages', default='^10_'); p.add_argument('--only', default=''); p.add_argument('--name', default=''); p.add_argument('--dry', action='store_true')
# Without a window: a locked screen starves one of frames. Steps that need the screen's pixels are left out.
p.add_argument('--headless', action='store_true')
# Ticks a second: the waits count the server's ticks, so a faster clock changes none of them.
p.add_argument('--rate', type=int, default=20)
a = p.parse_args(); k, n = map(int, a.part.split('/'))
full = h.build_action_plan
def part(spec, plot_index=0):
    steps = full(spec, plot_index=plot_index); head = []
    for s in steps:
        if re.match('^[0-9]_|^1[0-9]_', s['stage']): break
        head.append(s)
    groups = []; last = object()
    for s in steps[len(head):]:
        if not re.search(a.stages, s['stage']): continue
        key = (s.get('scenario'), tuple(s.get('for', []))) if s.get('scenario') else s.get('block') or s.get('recipe_id') or last
        if not groups or key != last: groups.append([])
        groups[-1].append(s); last = key
    if a.only: groups = [g for g in groups if re.search(a.only, json.dumps([g[0].get('scenario'), g[0].get('for'), g[0].get('block')]))]
    if a.headless: groups = [g for g in groups if not re.search('click[-_](at|slot)|"key", "|"type", "', json.dumps(g))]
    mine = groups[k - 1::n]
    print(f'{len(mine)} of {len(groups)} groups, {sum(map(len, mine))} steps')
    for g in mine:
        for s in g:
            if s['stage'] == '10_scenario_loads': s['args']['ticks'] = 100  # far chunks can take longer than 40
    # The player waits for far chunks as a spectator: anyone else falls out of a world that is not there yet,
    # dies, and stays dead for every later scenario. Survival in between ends the spectator's flight.
    out = []; mode = 'creative'; back = None
    def say(stage, text): return {**step, 'stage': stage, 'cmd': 'command', 'args': {'command': text}}
    for g in mine:
        for step in g:
            st = step['stage']; text = (step.get('args') or {}).get('command', '')
            if st == '10_scenario_reset' and text == 'gamemode creative': out.append(say('10_scenario_land', 'gamemode survival'))
            if text.startswith('gamemode '): mode = text.split()[1]
            if st in ('10_scenario_go', '10_scenario_away'): out.append(say('10_scenario_float', 'gamemode spectator'))
            if st == '10_scenario_back': back = step
            out.append(step)
            if st == '10_scenario_stand': out += [{**step, 'stage': '10_scenario_again', 'cmd': 'wait', 'args': {'ticks': 4}}, dict(step)]
            if st == '10_scenario_reload': out += [dict(back), say('10_scenario_land', 'gamemode survival'), say('10_scenario_land', f'gamemode {mode}'), {**step, 'stage': '10_scenario_settle', 'args': {'ticks': 5}}]
    return head + out
h.build_action_plan = part
h.creative_check = lambda *x: ([], set())
call = h.Ctl.__call__
def clock(self):
    r = call(self, 'command', 'time query gametime', timeout=60)[1]
    m = re.search(r'(\d+)\D*$', ' '.join(r.get('chat') or [])); return int(m[1]) if m else None
def rate_now(): return a.rate if len(seen) > 2 else 20
def hung(words):
    """Where a client that stopped answering is, for the report."""
    import subprocess
    pid = subprocess.run(['pgrep', '-f', f'horizon-client --world E2E_part_{a.name or k}'], capture_output=True, text=True).stdout.split()
    if pid: subprocess.run(['sample', pid[-1], '2', '-file', str(ROOT / f'tmp/qa/hang_{a.name or k}.txt')], capture_output=True)
    raise h.HarnessError(f'the game hangs on {words}')
def strict(self, *words, timeout=120):
    began = time.time()
    if a.headless and words[0] == 'launch': words = tuple('--headless' if w == '--offscreen' else w for w in words)
    if words[0] == 'command' and a.rate != 20 and not seen[2:]: seen.append(call(self, 'command', f'tick rate {a.rate}', timeout=60)); print(seen[2][1])
    if a.headless and words[0] == 'screenshot': return 0, {'ok': True, 'skipped': 'headless'}
    # The clock below answers in chat: the checks that read it see past those lines.
    if words[0] == 'messages':
        call(self, 'wait', 5, timeout=60)  # a reply reaches the log a moment after its command
        code, r = call(self, 'messages', 90, timeout=timeout)
        for k, v in list(r.items()):
            if isinstance(v, list): r[k] = [m for m in v if 'The game time is' not in json.dumps(m)][:int(words[1])] 
        return code, r
    # The harness's wait counts the client's ticks; a busy machine's server falls behind them.
    if words[0] == 'wait' and int(words[1]) >= 4 and (t0 := clock(self)) is not None:
        now = t0
        for _ in range(20):
            left = int(words[1]) - (now - t0)
            if left <= 0: break
            # The client's wait runs at 20 a second whatever the server's rate: scaled, so a fast clock is not overshot.
            call(self, 'wait', max(1, left * 20 // rate_now()), timeout=60)
            now = clock(self)
            if now is None: hung(words)
        with open(ROOT / f'tmp/qa/trace_{a.name or k}.jsonl', 'a') as t: t.write(json.dumps([seen[0], [str(w) for w in words], {'ok': True, 'server_ticks': now - t0}, round(time.time() - began, 2)]) + '\n')
        return 0, {'ok': True, 'server_ticks': now - t0}
    if words[0] == 'launch':
        code, reply = call(self, *words, timeout=timeout)
        if not code: call(self, 'wait', 200, timeout=120)  # a new world's sky light comes in its own time
    else: code, reply = call(self, *words, timeout=min(timeout, 60))
    # The client hears of a move a few ticks later, and lands before a scenario goes to survival.
    if words[0] == 'command' and words[1].startswith('tp @s') and '~' not in words[1]:
        call(self, 'wait', 6, timeout=60)
        x, y, z = (int(float(v) // 1) for v in words[1].split()[2:5])
        for _ in range(60):  # and the ground there takes its time to load
            near = [call(self, 'block', x + d, y, z + e, timeout=60)[1].get('loaded') for d, e in ((0, 0), (12, 6), (-3, 6))]
            if all(near): break
            call(self, 'wait', 10, timeout=60)
    with open(ROOT / f'tmp/qa/trace_{a.name or k}.jsonl', 'a') as t: t.write(json.dumps([seen[0], [str(w) for w in words], reply, round(time.time() - began, 2)]) + '\n')
    if code == 124 and words[0] != 'quit': hung(words)
    return code, reply
h.Ctl.__call__ = strict
import builtins
builtins.print = functools.partial(print, flush=True)
words_of = h.step_words; seen = [None, time.time()]
def told(step, shots):
    if step.get('scenario') != seen[0]:
        print(f'  [{time.time() - seen[1]:5.0f} s] {step.get("for")} {step.get("scenario")}'); seen[0] = step.get('scenario')
    return words_of(step, shots)
h.step_words = told
(ROOT / f'tmp/qa/trace_{a.name or k}.jsonl').write_text('')
spec = h.discover_mod_spec(ROOT / 'mods' / a.mod)
if a.dry: part(spec); raise SystemExit
res = next((ROOT / 'target/e2e/source').glob('*/.local/horizon-client/26.3'))
class Args: keep_home = False
out = h.run_live_session(f'part_{a.name or k}', [spec], a.bins.resolve(), res, Args)
(ROOT / f'tmp/qa/part_{a.name or k}.json').write_text(json.dumps(out, indent=1))
print(out.get('status'), len(out.get('errors', [])), 'errors')
