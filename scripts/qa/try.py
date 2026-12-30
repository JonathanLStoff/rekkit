#!/usr/bin/env python3
"""try.py MOD NAME REGEX [--drawn] [--rate N] [--limit SECONDS] [--build DIR] [--also MOD]   run the matching scenarios in one game and explain each failure
try.py --why NAME [REGEX]                          explain a run that is over: NAME of yours, of a suite (ic2s) or of one part of it (ic2s4)

NAME is yours alone (it names the world and the trace). It waits for the end: give the shell a timeout of
600000 ms and keep to 20 scenarios a run. For every failed scenario it prints the steps that matter with the
game's replies, so nobody needs to read the log or the trace."""
import json
import os
import re
import subprocess
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
QA = ROOT / "tmp/qa"
# What every scenario does before and after its own steps.
NOISE = re.compile(r"^command (forceload|gamemode (spectator|creative)$|effect clear @s$|difficulty peaceful|kill @e|tp @s|clear$|tick rate)"
                   r"|^(close|launch|quit|fill)\b|^wait ([45]|100)$")
SHOWN = 6


def why(name, only=""):
    # A suite has parts 1 to 12, and a part that restarts its game has traces a, b, ...
    logs = sorted((p for p in (QA / f"run_{name}.log", QA / f"{name}.log") if p.exists()), key=lambda p: -p.stat().st_mtime)[:1]
    # The newest: Windows ignores case, so an old run_rcN1.log answers to rcn1.
    parts = "" if logs else r"\d+"
    logs = logs or [p for n in range(1, 13) if (p := QA / f"{name}{n}.log").exists()]
    if not logs:
        raise SystemExit(f"No run is called {name}.")
    log = "\n".join(p.read_text(encoding="utf-8", errors="replace") for p in logs)
    traces = [p for p in sorted(QA.glob(f"trace_{name}*.jsonl")) if re.fullmatch(rf"trace_{re.escape(name)}{parts}[a-z]?", p.stem)]
    trace, held = {}, {}
    for line in (line for p in traces for line in p.read_text(encoding="utf-8").splitlines()):
        try:
            scenario, words, reply, *secs = json.loads(line)
        except ValueError:
            continue  # the last line of a run that was cut off
        if scenario:
            trace.setdefault(scenario, []).append((" ".join(words), reply))
            if words[:2] == ["mouse", "right"] and words[-1] == "click" and secs and secs[0] > 1.2:
                held.setdefault(scenario, secs[0])
    failed, current = {}, None
    for line in log.splitlines():
        if m := re.match(r"  \[ *\d+ s\] \[.*?\] (.*)$", line):
            current = m[1]
        elif line.startswith("  FAIL 10"):
            named = re.search(r"scenario ['\"](.*?)['\"]:", line)
            failed.setdefault(named[1] if named else current, []).append(line[7:330])
    failed = {k: v for k, v in failed.items() if re.search(only, k or "")}
    for scenario, lines in list(failed.items())[:SHOWN]:
        print(f"\nFAILED: {scenario}")
        if scenario in held:  # the game uses an item again every 4 ticks (run_part.CLICK_RATE) while the button is down
            print(f"  ? a click was held {held[scenario]:.2f} s (busy computer) and may have counted twice: play it again alone")
        for line in lines[:4]:
            print("  !", line)
        for words, reply in trace.get(scenario, []):
            if not NOISE.search(words):
                said = " ".join(reply["chat"]) if reply.get("chat") else json.dumps(reply)
                print(f"    {words[:220]}  =>  {said[:220]}")
    if len(failed) > SHOWN:
        print(f"\n{len(failed) - SHOWN} more failed: {list(failed)[SHOWN:]}\n(try.py --why {name} 'REGEX' explains them)")
    stopped = re.findall(r"^.*FAIL harness : (.*)$", log, re.M)
    print(f"\n{len(trace)} scenarios ran, {len(failed)} failed.")
    if stopped:
        print(f"NOT A PASS: the run stopped early, the rest never ran: {stopped[0][:300]}")
    elif not trace:
        print("NOT A PASS: nothing ran, the game did not start (see target/e2e-report/part_<run name>/latest.log).")
    return len(failed) + len(stopped) + (not trace)


sys.stdout.reconfigure(encoding="utf-8", errors="replace")  # a console line of the game may hold any byte
args = sys.argv[1:]
if len(args) < 2 or args[0] in ("-h", "--help"):
    raise SystemExit(__doc__)
if args[0] == "--why":
    raise SystemExit(bool(why(*args[1:3])))
mod, name, only = args[:3]
build = args[args.index("--build") + 1] if "--build" in args else (QA / f"bins_{mod}.txt").read_text(encoding="utf-8").strip()
base = [sys.executable, str(ROOT / "scripts/qa/run_part.py"), mod, build, "1/1", "--name", name, "--only", only,
        "--drawn" if "--drawn" in args else "--headless"]
if "--also" in args:  # another mod the build holds
    base[-1:-1] = ["--also", args[args.index("--also") + 1]]  # the mode stays last: it is swapped below
said = subprocess.run([*base, "--dry"], capture_output=True, text=True, cwd=ROOT)
count = re.search(r"^(\d+) of", said.stdout, re.M)
if not count or count[1] == "0":
    drawn = "--drawn" in args
    other = subprocess.run([*base[:-1], "--headless" if drawn else "--drawn", "--dry"], capture_output=True, text=True, cwd=ROOT)
    if there := re.search(r"^([1-9]\d*) of", other.stdout, re.M):
        raise SystemExit(f"{there[1]} scenarios match {only!r}, all of them "
                         f"{'without a window: leave --drawn out' if drawn else 'with clicks, keys or photos: add --drawn'}.")
    raise SystemExit(f"No scenario of {mod} matches {only!r}. Was it regenerated?\n{said.stderr[-600:]}")
print(f"{count[1]} scenarios match; running (only those {'with' if '--drawn' in args else 'without'} clicks, keys or photos).", flush=True)
limit = int(args[args.index("--limit") + 1]) if "--limit" in args else 560
log = QA / f"run_{name}.log"
with open(log, "w", encoding="utf-8") as out:
    game = subprocess.Popen([*base, "--rate", args[args.index("--rate") + 1] if "--rate" in args else "60"], stdout=out, stderr=subprocess.STDOUT, cwd=ROOT)
    try:
        code = game.wait(timeout=limit)
    except subprocess.TimeoutExpired:
        code = f"cut off after {limit} s"
        # Its own game only: the world's name is this run's.
        if os.name == "nt":
            subprocess.run(["taskkill", "/F", "/T", "/PID", str(game.pid)], capture_output=True)
            # The game is no child of the script any more: left open, it keeps its memory and a slot.
            subprocess.run(["powershell", "-NoProfile", "-Command", "Get-CimInstance Win32_Process -Filter \"Name='horizon-client.exe'\" | "
                            f"? CommandLine -match '--world E2E_part_{re.escape(name)}(--drawn)? ' | % {{ Stop-Process -Id $_.ProcessId -Force }}"],
                           capture_output=True)
        else:
            game.kill()
            subprocess.run(["pkill", "-f", f"horizon-client.*--world E2E_part_{name}"], capture_output=True)
bad = why(name)
# A step that hangs ends the game, and what comes after it is never played: no failure is printed for it.
played = {json.loads(line)[0] for p in QA.glob(f"trace_{name}.jsonl") for line in p.read_text(encoding="utf-8").splitlines() if line.endswith("]")}
if len(played - {None}) < int(count[1]):
    print(f"NOT A PASS: only {len(played - {None})} of the {count[1]} scenarios were played; the last one began and may not have ended.")
    bad = bad or 1
text = log.read_text(encoding="utf-8", errors="replace")
if not re.search(r"^done|errors$", text, re.M):
    print(f"The run did not end by itself ({code}); the last lines:\n{text[-500:]}")
    bad = bad or 1
raise SystemExit(bool(bad))
