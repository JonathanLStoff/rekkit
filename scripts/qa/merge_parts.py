#!/usr/bin/env python3
"""Makes target/e2e-report/summary.json out of runs played in parts, for `make fleet-contract`.

    py -3 scripts/qa/merge_parts.py <mod> <build> <session or part> ...

Each argument is the name of a part (`run_part.py --name P1` writes tmp/qa/part_P1.json) or the path of a summary.json
of the harness. Give them oldest first: a scenario (or a block's check) played again counts as it went the last time, and
the report lists every one that failed before, under "replayed". <build> is the build all of them ran on; it is written
into the report. Errors that belong to no scenario or block (the game log's) are kept from every part.
A scenario of the contract that no part played is listed under "unplayed", and the exit code is then 1: parts started while
a contract file changed cut different lists into quarters, and leave some out without a word.
"""
import json
import sys
import time
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent.parent
OUT = ROOT / "target" / "e2e-report" / "summary.json"


def sessions(name: str, mod: str) -> list[dict]:
    path = Path(name) if name.endswith(".json") else ROOT / "tmp" / "qa" / f"part_{name}.json"
    data = json.loads(path.read_text(encoding="utf-8"))
    found = data["phases"].get("isolated", []) if "phases" in data else [data]
    return [s for s in found if mod in s.get("mods", [])]


def subject(record: dict) -> str | None:
    """What a step or an error is of: its scenario, else its block, item or entity."""
    for key in ("scenario", "block", "item", "entity"):
        if record.get(key):
            return f"{key}:{record[key]}"
    return None


def unplayed(mod: str, merged: list[dict]) -> list[str]:
    """The contract's scenarios that no step of the merged runs belongs to (a level shows as " [b]" in some records)."""
    plain = lambda name: name.replace(" [b]", "")
    ran = {plain(r["scenario"]) for s in merged for r in s.get("steps", []) if r.get("scenario") and "cmd" in r}
    names = {s["name"]: None for p in sorted((ROOT / "planning" / "mods" / f"{mod}.contract").glob("*.json"))
             for s in json.loads(p.read_text(encoding="utf-8")).get("scenarios", [])
             if s.get("world") != "flat"}  # scripts/qa/flat_world.py plays and reports those
    return [n for n in names if plain(n) not in ran]


def main() -> int:
    if len(sys.argv) < 4:
        print(__doc__)
        return 2
    mod, build, names = sys.argv[1], sys.argv[2], sys.argv[3:]
    merged: list[dict] = []
    replayed: dict[str, str] = {}
    for name in names:
        for new in sessions(name, mod):
            ran = {subject(r) for r in new.get("steps", []) if "cmd" in r} - {None}
            for old in merged:
                for e in old["errors"]:
                    if subject(e) in ran:
                        replayed.setdefault(subject(e), str(e.get("error"))[:300])
                old["errors"] = [e for e in old["errors"] if subject(e) not in ran]
                old["steps"] = [r for r in old["steps"] if subject(r) not in ran]
            merged.append(new)
    for s in merged:
        s["status"] = "failed" if s["errors"] else "passed"
    missing = unplayed(mod, merged)
    report = {"timestamp": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()), "build": build, "merged_from": names,
              "replayed": replayed, "unplayed": missing, "phases": {"isolated": merged}}
    OUT.write_text(json.dumps(report, indent=1), encoding="utf-8")
    left = [e for s in merged for e in s["errors"]]
    print(f"{OUT}: {len(merged)} sessions of build {build}, {len(replayed)} played again after a failure, {len(left)} errors left")
    for e in left[:40]:
        print(f"  {e.get('stage')}: {subject(e) or '-'}: {str(e.get('error'))[:200]}")
    if missing:
        print(f"{len(missing)} scenarios of the contract were played by none of them:")
        for n in missing[:60]:
            print(f"  {n[:160]}")
    return 1 if missing else 0


if __name__ == "__main__":
    sys.exit(main())
