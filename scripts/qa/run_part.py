#!/usr/bin/env python3
"""run_part.py MOD BINS PART/PARTS [--stages REGEX] [--only REGEX] [--affected [BASE]]:
Run the harness live session over a part of the plan (contract scenarios, stage 10, unless --stages
says otherwise). Use --affected to run only scenarios affected by uncommitted git changes (or changes
against BASE), reserving the full suite for once-per-batch verification.
A run that would play no test at all stops with exit code 2 before it starts a game, and says why.
Outputs (ignored by git): target/e2e-report/part_<name>/ and tmp/qa/part_<name>.json.
"""
import argparse
import builtins
import functools
import json
import os
import re
import shutil
import subprocess
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "scripts"))
import e2e_harness as h

QA_OUT = ROOT / "tmp" / "qa"
QA_OUT.mkdir(parents=True, exist_ok=True)


def affected_terms(mod: str, base_ref: str) -> tuple[set[str], list[str], bool]:
    """Return (affected block/item stems, changed paths, force_full) for `mod` against `base_ref`."""
    changed: list[str] = []
    for cmd in (
        ["git", "diff", "--name-only", base_ref],
        ["git", "diff", "--name-only", "--cached"],
        ["git", "ls-files", "--others", "--exclude-standard"],
    ):
        r = subprocess.run(cmd, cwd=ROOT, capture_output=True, text=True)
        if r.returncode == 0:
            for ln in r.stdout.splitlines():
                ln = ln.strip()
                if ln and ln not in changed:
                    changed.append(ln)

    mod_prefix = f"mods/{mod}/"
    contract_prefix = f"planning/mods/{mod}.contract/"
    relevant = [
        p for p in changed
        if p.startswith(mod_prefix)
        or p.startswith(contract_prefix)
        or p.startswith("crates/rekkit_core/")
        or p in (f"planning/mods/{mod}.features.json", "scripts/e2e_harness.py", "scripts/e2e_probes.py")
    ]
    if not relevant:
        return set(), [], False

    # Load known contract names for precise token matching.
    contract_dir = ROOT / "planning" / "mods" / f"{mod}.contract"
    known_names = {f.stem for f in contract_dir.glob("*.json")} if contract_dir.is_dir() else set()

    terms: set[str] = set()
    broad_files: list[str] = []
    generic_stems = {
        "lib", "mod", "main", "tick", "use_item_on", "screens", "containers",
        "block_entity_ticks", "runtime", "glue", "base", "traits", "foundation", "Cargo",
    }

    for p in relevant:
        path = Path(p)
        stem = path.stem
        if p.startswith(contract_prefix) and path.suffix == ".json":
            terms.add(stem)
        elif p.startswith(f"{mod_prefix}content/"):
            if stem in known_names:
                terms.add(stem)
            else:
                # Strip common suffixes like _on, _off, _side, _top, _front, _recipe
                for name in known_names:
                    if stem == name or stem.startswith(f"{name}_"):
                        terms.add(name)
        elif stem in known_names:
            terms.add(stem)
        elif stem not in generic_stems and len(stem) >= 3:
            matched = {n for n in known_names if stem in n or n in stem}
            if matched:
                terms.update(matched)
            else:
                broad_files.append(p)
        else:
            broad_files.append(p)

    # For shared/broad files (tick.rs, use_item_on.rs, screens.rs, rekkit_core, etc.), scan diff hunks
    # for explicit `<mod>:<id>` or known contract block/item names so we only run touched scenarios.
    if broad_files:
        diff_res = subprocess.run(
            ["git", "diff", "-U0", base_ref, "--", *broad_files],
            cwd=ROOT, capture_output=True, text=True, errors="replace",
        )
        added_lines = [
            ln[1:] for ln in diff_res.stdout.splitlines()
            if (ln.startswith("+") or ln.startswith("-")) and not ln.startswith(("+++", "---"))
        ]
        blob = "\n".join(added_lines)
        for m in re.finditer(rf"\b{re.escape(mod)}:([a-z0-9_]+)\b", blob):
            terms.add(m.group(1))
        for tok in set(re.findall(r"\b[a-z][a-z0-9_]{2,}\b", blob)):
            if tok in known_names:
                terms.add(tok)

    force_full = bool(broad_files) and not terms
    return terms, relevant, force_full


p = argparse.ArgumentParser()
p.add_argument("mod")
p.add_argument("bins", type=Path)
p.add_argument("part")
p.add_argument("--stages", default="^10_")
p.add_argument("--only", default="", help="a regex, or @FILE with one scenario name a line")
p.add_argument("--affected", nargs="?", const="HEAD", default=None,
               help="Run only scenarios affected by git diff against BASE (default: HEAD)")
p.add_argument("--name", default="")
p.add_argument("--dry", action="store_true")
# Without a window: a locked screen starves one of frames. Steps that need the screen's pixels are left out.
p.add_argument("--headless", action="store_true")
p.add_argument("--drawn", action="store_true", help="only the scenarios that --headless leaves out, drawn offscreen")
# Ticks a second: the waits count the server's ticks, so a faster clock changes none of them.
p.add_argument("--resources", type=Path, help="prepared resources of the build in BINS (default: the harness's own)")
p.add_argument("--rate", type=int, default=20)
p.add_argument("--start-pack", default="", help='start the game with a resource pack of plain textures: \'{"minecraft:block/obsidian": "#00ff00"}\'')
# BINS must hold them all: native_build.sh MOD+A+B. A scenario with "with": [A] is skipped without it.
p.add_argument("--with", dest="others", default="", help="other mods to load beside MOD, comma-separated; none of their steps run")
a = p.parse_args()
m = re.fullmatch(r"(\d+)/(\d+)", a.part)
k, n = map(int, m.groups()) if m else (0, 0)
if not 1 <= k <= n:
    p.error(f"part {a.part!r}: parts count from 1, so 1/1 is everything and 2/3 the second of three")
if a.only.startswith("@"):
    a.only = "|".join(re.escape(json.dumps(name)[1:-1]) for name in Path(a.only[1:]).read_text(encoding="utf-8").splitlines() if name)

AFFECTED_TERMS: set[str] | None = None
if a.affected is not None:
    terms, rel_files, force_full = affected_terms(a.mod, a.affected)
    if not rel_files:
        base = " Committed work is not in that: compare with origin/main." if a.affected == "HEAD" else ""
        print(f"NOTHING RAN: no file of {a.mod} changed since {a.affected}.{base}")
        raise SystemExit(0 if a.dry else 2)
    if force_full:
        print(f"Broad changes ({len(rel_files)} files) with no isolated block/item IDs; running full matched set.")
        AFFECTED_TERMS = None
    else:
        AFFECTED_TERMS = terms
        preview = ", ".join(sorted(terms)[:12]) + (f" (+{len(terms) - 12} more)" if len(terms) > 12 else "")
        print(f"Affected filter ({len(rel_files)} file(s) -> {len(terms)} target(s)): {preview}")

full = h.build_action_plan
matched = {"all": 0, "mode": 0, "mine": 0}  # tests: that match the filters, that this mode plays, in this part


def part(spec, plot_index=0):
    if spec["id"] != a.mod:
        return []  # loaded with --with, not tested
    steps = full(spec, plot_index=plot_index)
    head = []
    for s in steps:
        if re.match("^[0-9]_|^1[0-9]_", s["stage"]):
            break
        head.append(s)
    rules = [s for s in steps[len(head):] if s["stage"] in h.WORLD_RULES]
    groups = []
    last = object()
    for s in steps[len(head):]:
        if not re.search(a.stages, s["stage"]):
            continue
        key = (s.get("scenario"), tuple(s.get("for", []))) if s.get("scenario") else s.get("block") or s.get("recipe_id") or last
        if not groups or key != last:
            groups.append([])
        groups[-1].append(s)
        last = key
    if AFFECTED_TERMS is not None:
        rx = re.compile(r"\b(?:" + "|".join(re.escape(t) for t in sorted(AFFECTED_TERMS)) + r")\b")
        groups = [
            g for g in groups
            if any(t in AFFECTED_TERMS for t in (g[0].get("for") or []))
            or rx.search(json.dumps([g[0].get("scenario"), g[0].get("for"), g[0].get("block")]))
        ]
    if a.only:
        groups = [g for g in groups if re.search(a.only, json.dumps([g[0].get("scenario"), g[0].get("for"), g[0].get("block")]))]
    matched["all"] = len(groups)
    if a.headless or a.drawn:
        pixels = re.compile(r'click[-_](at|slot)|c_click_slot|photo_check|"key", "|"type", "|"cmd": "(ui|screen)"|"ui"|"screen"')
        groups = [g for g in groups if bool(pixels.search(json.dumps(g))) == a.drawn]
    mine = groups[k - 1::n]
    told_already = matched["mode"] or matched["mine"]
    matched.update(mode=len(groups), mine=len(mine))
    if not told_already:
        print(f"{len(mine)} of {len(groups)} groups, {sum(map(len, mine))} steps")
    for g in mine:
        for s in g:
            if s["stage"] == "10_scenario_loads":
                s["args"]["ticks"] = 100  # far chunks can take longer than 40
    # The player waits for far chunks as a spectator: anyone else falls out of a world that is not there yet,
    # dies, and stays dead for every later scenario. Survival in between ends the spectator's flight.
    out = []
    mode = "creative"
    back = None
    for g in mine:
        for step in g:
            st = step["stage"]
            text = (step.get("args") or {}).get("command", "")
            def say(stage, cmd_text, _step=step):
                return {**_step, "stage": stage, "cmd": "command", "args": {"command": cmd_text}}
            if st == "10_scenario_reset" and text == "gamemode creative":
                # No platform is there yet: on a busy computer survival can last long enough for a deadly fall.
                # The reset clears the effects right after.
                out.append(say("10_scenario_land", "effect give @s minecraft:resistance 30 255 true"))
                out.append(say("10_scenario_land", "gamemode survival"))
            if text.startswith("gamemode "):
                mode = text.split()[1]
            if st in ("10_scenario_go", "10_scenario_away"):
                out.append(say("10_scenario_float", "gamemode spectator"))
            if st == "10_scenario_back":
                back = step
            out.append(step)
            if st == "10_scenario_stand":
                out += [{**step, "stage": "10_scenario_again", "cmd": "wait", "args": {"ticks": 4}}, dict(step)]
            if st == "10_scenario_reload" and back is not None:
                out += [dict(back), say("10_scenario_land", "gamemode survival"),
                        say("10_scenario_land", f"gamemode {mode}"),
                        {**step, "stage": "10_scenario_settle", "args": {"ticks": 5}}]
    return head + rules + out


h.build_action_plan = part
h.creative_check = lambda *x: ([], set())
call = h.Ctl.__call__


def clock(self):
    r = call(self, "command", "time query gametime", timeout=60)[1]
    m = re.search(r"(\d+)\D*$", " ".join(r.get("chat") or []))
    return int(m[1]) if m else None


# What the running scenario set with /tick: a rate of its own (one that races a fuse, at 20: a `break` alone
# can take a second or two), or a frozen world, whose ticks nothing can count.
own = {"scenario": None, "rate": None, "frozen": False}


CLICK_RATE = 3


def rate_now():
    return own["rate"] or (a.rate if len(seen) > 2 else 20)


def tick_command(self, words):
    """Keep track of /tick, and undo a scenario's once the next one starts."""
    if own["scenario"] != seen[0]:
        if own["frozen"]:
            call(self, "command", "tick unfreeze", timeout=60)
        if own["rate"]:
            call(self, "command", f"tick rate {a.rate}", timeout=60)
        own.update(scenario=seen[0], rate=None, frozen=False)
    if words[0] == "command" and (m := re.match(r"tick (freeze|unfreeze|rate (\d+))$", str(words[1]))):
        if m[2]:
            own["rate"] = int(m[2])
        else:
            own["frozen"] = m[1] == "freeze"


def hung(words):
    """Where a client that stopped answering is, for the report."""
    if shutil.which("pgrep") and shutil.which("sample"):
        pid = subprocess.run(["pgrep", "-f", f"horizon-client --world E2E_part_{a.name or k}"], capture_output=True, text=True).stdout.split()
        if pid:
            subprocess.run(["sample", pid[-1], "2", "-file", str(QA_OUT / f"hang_{a.name or k}.txt")], capture_output=True)
    raise h.HarnessError(f"the game hangs on {words}")


def strict(self, *words, timeout=120):
    began, took = time.time(), None
    if a.headless and words[0] == "launch":
        words = tuple("--headless" if w == "--offscreen" else w for w in words)
    if words[0] == "command" and a.rate != 20 and not seen[2:]:
        seen.append(call(self, "command", f"tick rate {a.rate}", timeout=60))
        print(seen[2][1])
    tick_command(self, words)
    if a.headless and words[0] == "screenshot":
        return 0, {"ok": True, "skipped": "headless"}
    # The clock below answers in chat: the checks that read it see past those lines.
    if words[0] == "messages":
        call(self, "wait", 5, timeout=60)  # a reply reaches the log a moment after its command
        code, r = call(self, "messages", 90, timeout=timeout)
        for key, v in list(r.items()):
            if isinstance(v, list):
                r[key] = [m for m in v if not re.search("The game time is|Set the target tick rate", json.dumps(m))][:int(words[1])]
        return code, r
    # The harness's wait counts the client's ticks; a busy machine's server falls behind them.
    if words[0] == "wait" and int(words[1]) >= 4 and not own["frozen"] and (t0 := clock(self)) is not None:
        now = t0
        for _ in range(200):
            left = int(words[1]) - (now - t0)
            if left <= 0:
                break
            # The client's wait runs at 20 a second whatever the server's rate: scaled, so a fast clock is not overshot.
            # In pieces of 40 s: a wait past the time limit goes on in the game and the next one finds it busy.
            call(self, "wait", min(800, max(1, left * 20 // rate_now())), timeout=60)
            now = clock(self)
            if now is None:
                hung(words)
        with open(QA_OUT / f"trace_{a.name or k}.jsonl", "a", encoding="utf-8") as t:
            t.write(json.dumps([seen[0], [str(w) for w in words], {"ok": True, "server_ticks": now - t0}, round(time.time() - began, 2)]) + "\n")
        return 0, {"ok": True, "server_ticks": now - t0}
    if words[0] == "launch":
        code, reply = call(self, *words, timeout=timeout)
        if not code:
            call(self, "wait", 200, timeout=120)  # a new world's sky light comes in its own time
    elif words[0] == "mouse" and words[2:] == ("click",):
        # A click shorter than a tick can be lost: the button stays down for one. A screen it opens refuses the release.
        # The right button held for 4 ticks clicks again, and a busy computer holds it for up to a second: at 3 ticks
        # a second that is still one click. The left one does not repeat, and a slowed hit on an entity is lost.
        slow = words[1] == "right" and seen[0] is not None and not own["frozen"]
        if slow:
            call(self, "command", f"tick rate {CLICK_RATE}", timeout=60)
        began = time.time()
        code, reply = call(self, "mouse", words[1], "down", timeout=60)
        if not code:
            call(self, "wait", 1, timeout=60)
            call(self, "mouse", words[1], "up", timeout=60)
        took = time.time() - began
        if slow:
            call(self, "command", f"tick rate {rate_now()}", timeout=60)
    else:
        code, reply = call(self, *words, timeout=min(timeout, 60))
        # A scenario that killed the player fails by itself; the ones after it need a living one.
        if words[0] == "close" and "use: respawn" in str(reply.get("error")):
            call(self, "respawn", timeout=60)
            call(self, "wait", 20, timeout=60)
    # The client hears of a move a few ticks later, and lands before a scenario goes to survival.
    if words[0] == "command" and words[1].startswith("tp @s") and "~" not in words[1]:
        call(self, "wait", 6, timeout=60)
        x, y, z = (int(float(v) // 1) for v in words[1].split()[2:5])
        for _ in range(60):  # and the ground there takes its time to load
            near = [call(self, "block", x + d, y, z + e, timeout=60)[1].get("loaded") for d, e in ((0, 0), (12, 6), (-3, 6))]
            if all(near):
                break
            call(self, "wait", 10, timeout=60)
    with open(QA_OUT / f"trace_{a.name or k}.jsonl", "a", encoding="utf-8") as t:
        t.write(json.dumps([seen[0], [str(w) for w in words], reply, round(took or time.time() - began, 2)]) + "\n")
    if code == 124 and words[0] != "quit":
        hung(words)
    return code, reply


h.Ctl.__call__ = strict
builtins.print = functools.partial(print, flush=True)
words_of = h.step_words
seen = [None, time.time()]


def told(step, shots):
    if step.get("scenario") != seen[0]:
        print(f"  [{time.time() - seen[1]:5.0f} s] {step.get('for')} {step.get('scenario')}")
        seen[0] = step.get("scenario")
    return words_of(step, shots)


h.step_words = told
(QA_OUT / f"trace_{a.name or k}.jsonl").write_text("", encoding="utf-8")
spec = h.discover_mod_spec(ROOT / "mods" / a.mod)
others = [{**h.discover_mod_spec(ROOT / "mods" / o), "blocks": [], "scenarios": [], "creative_expected": []}
          for o in a.others.split(",") if o]
part(spec)
if a.dry:
    raise SystemExit(0)
if not matched["mine"]:
    mode, other = ("--headless", "--drawn") if a.headless else ("--drawn", "--headless")
    if matched["mode"]:
        why = f"part {a.part} is empty, there are only {matched['mode']} tests: use fewer parts"
    elif matched["all"]:
        why = (f"all {matched['all']} matching tests need {'the screen (clicks, keys, photos)' if a.headless else 'no screen'}, "
               f"which {mode} leaves out: use {other}")
    else:
        why = f"no test of {a.mod} matches (--only {a.only!r}, --stages {a.stages!r}{', --affected' if a.affected else ''})"
    print(f"NOTHING RAN: {why}.")
    raise SystemExit(2)
res = a.resources or next(h.checkout.shared("target/e2e/source").glob("*/.local/horizon-client/26.*"))
class Args:
    keep_home = False
if a.start_pack:
    os.environ["REKKIT_START_PACK"] = a.start_pack
out = h.run_live_session(f"part_{a.name or k}", [spec, *others], a.bins.resolve(), res, Args)
(QA_OUT / f"part_{a.name or k}.json").write_text(json.dumps(out, indent=1), encoding="utf-8")
print(out.get("status"), len(out.get("errors", [])), "errors")
