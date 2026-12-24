#!/usr/bin/env python3.13
"""play.py start MOD BINS: opens one game with the mod and leaves it running; play.py stop ends it.
play.py do 'words...' ['words...' ...]: horizon-ctl commands, one reply a line ("/x" is the chat command x; "~n" waits n ticks)."""
import json, os, shlex, subprocess, sys, tempfile
from pathlib import Path
ROOT = Path(__file__).resolve().parents[2]; sys.path.insert(0, str(ROOT / 'scripts'))
import e2e_harness as h
STATE = ROOT / 'tmp/qa/play.json'
if sys.argv[1] == 'start':
    mod, bins = sys.argv[2], Path(sys.argv[3]).resolve()
    work = Path(tempfile.mkdtemp(prefix='rekkit-play-')).resolve(); sock = Path(tempfile.mkdtemp(prefix='rk-', dir='/tmp')) / 'c.sock'
    res = next((ROOT / 'target/e2e/source').glob('*/.local/horizon-client/26.3'))
    (work / '.local/horizon-client').mkdir(parents=True); h.link_dir(res, work / '.local/horizon-client/26.3')
    (work / 'options.txt').write_text('onboardAccessibility:false\n'); (work / 'horizon-extras.txt').write_text('agentControl:true\n')
    (work / 'horizon-mods').mkdir(); hm = ROOT / f'mods/{mod}/target/horizon-mod/{mod}.hmod'
    (work / 'horizon-mods' / hm.name).write_bytes(hm.read_bytes()); (work / 'horizon-mods.txt').write_text(f'mod.{mod}:true\n')
    env = {'HORIZON_HOME': str(work), 'HORIZON_NO_AUDIO': '1', 'HORIZON_TELEMETRY_URL': 'off', 'HORIZON_LAUNCHER_NO_SELF_UPDATE': '1', 'HORIZON_NO_DISCORD': '1'}
    for k in ('HORIZON_LAUNCHER_HOME', 'XDG_DATA_HOME', 'XDG_CONFIG_HOME'): (work / k.lower()).mkdir(); env[k] = str(work / k.lower())
    STATE.write_text(json.dumps({'work': str(work), 'sock': str(sock), 'env': env, 'bins': str(bins), 'res': str(res)}))
st = json.loads(STATE.read_text())
ctl = h.Ctl(Path(st['bins']) / f'horizon-ctl{h.EXE}', Path(st['sock']), Path(st['work']), {**os.environ, **st['env']})
if sys.argv[1] == 'start':
    print(ctl('launch', '--game', Path(st['bins']) / f'horizon-client{h.EXE}', '--world', 'PLAY', '--creative', '--offscreen' if 'draw' in sys.argv else '--headless', '--wait', '--resources', st['res'], timeout=300))
elif sys.argv[1] == 'stop': print(ctl('quit', timeout=60))
else:
    for line in sys.argv[2:]:
        words = ['wait', line[1:]] if line.startswith('~') and line[1:].isdigit() else ['command', line[1:]] if line.startswith('/') else shlex.split(line)
        code, r = ctl(*words, timeout=60)
        if words[0] != 'wait': print(line[:90], '=>', json.dumps(r.get('chat') if words[0] == 'command' and 'chat' in r else r)[:900])
