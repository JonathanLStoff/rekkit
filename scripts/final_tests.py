#!/usr/bin/env python3
"""final_tests.py MOD [--before-rename|--after-art]: what is left of a mod's final tests (planning/final-tests.md).

Every mod passes the 50 common tests and its own 5 after its code is complete, before the rename and the new art;
scripts/rename_mod.py and scripts/qa/run-workit.sh hold it until then. Results: planning/mods/<id>.final.json.
--before-rename (run-workit.sh) lets a mod through that already has its new name.
--after-art checks only the tests that need the new art (greenlight, before publishing).
Exits 1 when a test is left, 2 when the mod is unknown or its own 5 are not written."""
import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
TESTS = ROOT / "planning" / "final-tests.md"
MODS = ROOT / "mods"
COMMON, OWN = 50, 5
# Other people's mods: never tested, only added to our packs (scripts/pack_hpack.py).
THEIRS = {"applied_energistics", "computercraft", "enderstorage", "not_enough_items"}
AFTER_ART = {"50"}


def read_tests(mod: str) -> dict[str, str]:
    sections = {}
    for part in re.split(r"(?m)^## ", TESTS.read_text(encoding="utf-8"))[1:]:
        head, _, body = part.partition("\n")
        sections[head.strip()] = re.findall(r"(?m)^\d+\. (.+)$", body)
    common, own = sections.get("Every mod", []), sections.get(mod, [])
    if len(common) != COMMON:
        raise SystemExit(f"ERROR: {TESTS.name} has {len(common)} common tests, not {COMMON}")
    if len(own) < OWN:
        print(f"{mod} has {len(own)} tests of its own in planning/final-tests.md; write {OWN} for what only it does.")
        raise SystemExit(2)
    return {str(i): t for i, t in enumerate(common, 1)} | {f"u{i}": t for i, t in enumerate(own, 1)}


def scenario_names(mod: str) -> set[str]:
    names = set()
    for p in (ROOT / "planning" / "mods" / f"{mod}.contract").glob("*.json"):
        data = json.loads(p.read_text(encoding="utf-8"))
        names |= {s.get("name") for s in (data.get("scenarios") or []) if isinstance(data, dict)}
    return names


def problem(key: str, entry: dict | None, scenarios: set[str]) -> str | None:
    if not isinstance(entry, dict):
        return "not run"
    result = entry.get("result")
    if result == "n/a":
        if key.startswith("u"):
            return "a mod's own test is never n/a"
        return None if entry.get("why") else "n/a without a why"
    if result != "pass":
        return f"result is {result!r}"
    if entry.get("scenario"):
        return None if entry["scenario"] in scenarios else f"no scenario named {entry['scenario']!r}"
    return None if entry.get("how") else "a pass without a scenario or a how"


def left(mod: str, after_art: bool = False) -> list[str]:
    tests = read_tests(mod)
    path = ROOT / "planning" / "mods" / f"{mod}.final.json"
    results = json.loads(path.read_text(encoding="utf-8")) if path.is_file() else {}
    scenarios = scenario_names(mod)
    return [f"{key}. {why}: {text}" for key, text in tests.items()
            if (key in AFTER_ART) == after_art and (why := problem(key, results.get(key), scenarios))]


def renamed(mod: str) -> bool:
    for p in MODS.glob("*/rekkit-release.json"):
        data = json.loads(p.read_text(encoding="utf-8"))
        if data.get("brand_approved") and mod in (p.parent.name, data.get("original_id")):
            return True
    return False


def main() -> int:
    sys.stdout.reconfigure(errors="replace")
    args = [a for a in sys.argv[1:] if not a.startswith("-")]
    after_art = "--after-art" in sys.argv
    if len(args) != 1 or not args[0]:
        print(__doc__)
        return 2
    mod = args[0]
    if mod in THEIRS:
        print(f"{mod} is not ours: it is not tested, only added to the packs.")
        return 0
    if not (MODS / mod / "Cargo.toml").is_file() and not renamed(mod):
        print(f"No such mod: {mod}")
        return 2
    if "--before-rename" in sys.argv and renamed(mod):
        print(f"{mod} already has its new name.")
        return 0
    if after_art and not (ROOT / "planning" / "mods" / f"{mod}.final.json").is_file():
        print(f"{mod} was renamed before the final tests existed: nothing to check after its art.")
        return 0
    todo = left(mod, after_art)
    for line in todo:
        print(line)
    print(f"{mod}: {len(todo)} final test(s) left." if todo else f"{mod}: final tests passed.")
    return 1 if todo else 0


if __name__ == "__main__":
    sys.exit(main())
