#!/usr/bin/env python3
"""played.py MOD [--names] | --backfill DIR...: which of a mod's scenarios were really played, and how each went.

Every run of scripts/qa/run_part.py writes what it played to planning/mods/<id>.played.json: a line for each scenario, by
the hash of its name and steps, so one that is edited counts as never played. A release waits for all of them
(release_plan.py). The result is:
  ok DATE          passed
  ok DATE proven   passed, and failed as it should when played without its key action (run_part.py --control)
  ok DATE old      passed before this ledger was kept: read from a saved report by --backfill
  failed DATE      failed
  weak DATE        passed without its key action too, so it proves nothing: rewrite it, or say "control": why in the scenario"""
import hashlib
import json
import re
import sys
import time
from collections import Counter
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT / "scripts"))

PLAYER = ("interact", "interact_entity", "use", "use_item", "key", "click_slot", "click_at", "insert", "attack", "break", "place", "craft", "smelt")
WORLD = ("command", "setblock", "ctl", "summon", "give", "equip", "remove", "build")
SCENERY = re.compile(r"^(gamemode|time|tick|gamerule|weather|tp|difficulty|clear|kill|tag|execute if|escape)\b")
SAME = re.compile(r"\b(nothing|no|never|keeps|kept|refuses?|stays?|not|cannot|without)\b", re.I)


def key(mod: str, scenario: dict) -> str:
    """The same after `make rename-mod`, which changes the mod's id in every step."""
    text = json.dumps([scenario.get("name"), scenario.get("steps")], sort_keys=True).replace(mod, "~")
    return hashlib.sha1(text.encode()).hexdigest()[:12]


def path(mod: str) -> Path:
    return ROOT / "planning" / "mods" / f"{mod}.played.json"


def read(mod: str) -> dict[str, str]:
    return json.loads(path(mod).read_text(encoding="utf-8")) if path(mod).is_file() else {}


def scenarios(mod: str) -> list[dict]:
    import contract_check
    return (contract_check.load_contract(mod) or {}).get("scenarios", [])


def write(mod: str, found: dict[str, str]) -> None:
    """Adds results; twelve parts of a suite end at about the same time, so one at a time. Forgets scenarios that are gone."""
    import checkout
    with checkout.machine_lock(f"played-{mod}"):
        now = {**read(mod), **found}
        kept = {key(mod, s) for s in scenarios(mod)}
        path(mod).write_text(json.dumps({k: now[k] for k in sorted(now.keys() & kept)}, indent=0) + "\n", encoding="utf-8", newline="\n")


def without_action(scenario: dict) -> dict | None:
    """The scenario without what the player does just before its last check (the steps since the check before it), or where the
    player does nothing, without the last command. None: nothing to leave out, or its name says that nothing changes, which
    is as true without it."""
    steps = scenario.get("steps", [])
    checks = [i for i, st in enumerate(steps) if any(k.startswith("expect") for k in st)]
    if not checks or scenario.get("control") or SAME.search(scenario.get("name", "")):
        return None

    def acts(i: int, kinds: tuple) -> bool:
        said = steps[i].get("command") or steps[i].get("key") or " ".join(map(str, (steps[i].get("ctl") or [])[1:]))
        return bool(set(steps[i]) & set(kinds)) and i not in checks and "save" not in steps[i] and not SCENERY.match(str(said))
    for first, last in reversed(list(zip([-1, *checks], checks))):
        if out := {i for i in range(first + 1, last) if acts(i, PLAYER)}:
            return {**scenario, "steps": [st for i, st in enumerate(steps) if i not in out]}
    last = next((i for i in reversed(range(checks[-1])) if acts(i, WORLD)), None)
    return None if last is None else {**scenario, "steps": steps[:last] + steps[last + 1:]}


def needs_control(mod: str) -> list[dict]:
    """Scenarios that passed and were not yet played without their key action, and the weak ones once more."""
    have = read(mod)
    return [s for s in scenarios(mod) if re.fullmatch(r"(ok|weak) \S+", have.get(key(mod, s), "")) and without_action(s)]


def results(mod: str, out: dict, control: bool = False) -> dict[str, str]:
    """What a report says of each scenario it played."""
    have, today = read(mod), time.strftime("%Y-%m-%d")
    bad = {e.get("scenario") for e in out.get("errors", [])}
    ran = {r["scenario"] for r in out.get("steps", []) if r.get("scenario")}
    if any(str(e.get("stage", "")).startswith(("0_launch", "harness")) for e in out.get("errors", [])):
        return {}  # the game died: nothing it played counts
    found = {}
    for s in scenarios(mod):
        if s.get("name") in ran:
            was = have.get(key(mod, s), "")
            if control:
                found[key(mod, s)] = f"ok {today} proven" if s["name"] in bad else f"weak {today}"
            elif s["name"] in bad:
                found[key(mod, s)] = f"failed {today}"
            elif not was.startswith("weak"):
                found[key(mod, s)] = f"ok {today}" + "".join(f" {w}" for w in ("proven", "old") if was.endswith(w))
    return found


def open_ends(mod: str) -> dict[str, list[str]]:
    """Why each scenario that does not count yet does not: reason -> names."""
    have, out = read(mod), {}
    for s in scenarios(mod):
        got = have.get(key(mod, s), "")
        why = (got.split()[0] if got.startswith(("failed", "weak")) else None if got.endswith(("old", "proven")) else
               ("not played without its action" if without_action(s) else None) if got else
               f"never played (needs {', '.join(s['with'])})" if s.get("with") else "never played")
        if why:
            out.setdefault(why, []).append(s.get("name", "?"))
    return out


def backfill(folders: list[str]) -> None:
    """Takes the passes of saved reports: the newest of each scenario, if it made as many checks as the scenario has now.
    A mod renamed since is read under its old name."""
    import functools

    import mod_claim

    @functools.cache
    def name_now(mod: str) -> str:
        names = [mod, *sorted(mod_claim.mod_aliases(mod))]
        return next((m for m in names if (ROOT / "mods" / m / "content").is_dir()), mod)
    newest: dict[tuple, tuple] = {}
    for f in sorted((p for d in folders for p in Path(d).glob("part_*.json")), key=lambda p: p.stat().st_mtime):
        try:
            out = json.loads(f.read_text(encoding="utf-8"))
        except ValueError:
            continue
        if len(out.get("mods") or []) < 1:
            continue
        was = out["mods"][0]
        mod = name_now(was)
        bad = {e.get("scenario") for e in out.get("errors", [])}
        checks = Counter(r["scenario"] for r in out.get("steps", []) if r.get("scenario") and "expect" in r["stage"])
        for name in {r["scenario"] for r in out.get("steps", []) if r.get("scenario")}:
            newest[mod, name.replace(was, mod)] = (name not in bad, checks[name], time.strftime("%Y-%m-%d", time.localtime(f.stat().st_mtime)))
    import e2e_harness as h
    for mod in sorted({m for m, _ in newest}):
        if not (ROOT / "mods" / mod / "content").is_dir():
            continue
        plan = Counter(s["scenario"] for s in h.build_action_plan(h.discover_mod_spec(ROOT / "mods" / mod)) if s.get("scenario") and "expect" in s["stage"])
        have = read(mod)
        found = {}
        for s in scenarios(mod):
            ok, checks, day = newest.get((mod, s.get("name")), (False, 0, ""))
            if ok and checks == plan[s["name"]] and key(mod, s) not in have:
                found[key(mod, s)] = f"ok {day} old"
        if found:
            write(mod, found)
        print(f"{mod}: {len(found)} of {len(scenarios(mod))} from saved reports", flush=True)


def main() -> int:
    if len(sys.argv) < 2:
        raise SystemExit(__doc__)
    if sys.argv[1] == "--backfill":
        backfill(sys.argv[2:])
        return 0
    mod = sys.argv[1]
    ends = open_ends(mod)
    print(f"{mod}: {len(scenarios(mod))} scenarios, {sum(map(len, ends.values()))} do not count yet")
    for why, names in sorted(ends.items(), key=lambda kv: -len(kv[1])):
        print(f"  {len(names)} {why}" + (":" if "--names" in sys.argv else f", as '{names[0][:80]}'"))
        for name in names if "--names" in sys.argv else []:
            print(f"    {name}")
    return 1 if ends else 0


if __name__ == "__main__":
    sys.exit(main())
