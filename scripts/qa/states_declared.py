#!/usr/bin/env python3
"""List the blockstate variant properties that a mod's block json does not declare.

Usage: python scripts/qa/states_declared.py <mod_id>

Every property named in a variant key (`rune=water`) of
mods/<id>/content/assets/<id>/blockstates/<block>.json must be a key of `state_properties`
in mods/<id>/content/data/<id>/horizon/block/<block>.json. Exits 1 when one is not.
"""
import json
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


def main():
    if len(sys.argv) != 2:
        sys.exit(__doc__)
    mod = sys.argv[1]
    content = ROOT / "mods" / mod / "content"
    states_dir = content / "assets" / mod / "blockstates"
    blocks_dir = content / "data" / mod / "horizon" / "block"
    if not states_dir.is_dir():
        sys.exit(f"no blockstates folder for {mod}: {states_dir}")

    problems = 0
    for path in sorted(states_dir.glob("*.json")):
        block = path.stem
        variants = json.loads(path.read_text(encoding="utf-8")).get("variants", {})
        block_path = blocks_dir / f"{block}.json"
        declared = set()
        if block_path.is_file():
            declared = set(json.loads(block_path.read_text(encoding="utf-8")).get("state_properties", {}))
        for key in variants:
            for part in key.split(","):
                if not part:
                    continue
                name = part.split("=", 1)[0]
                if name not in declared:
                    problems += 1
                    reason = "no block json" if not block_path.is_file() else "not in state_properties"
                    print(f'{block}: variant "{key}" uses undeclared property "{name}" ({reason})')

    if problems:
        print(f"{problems} undeclared propert{'y' if problems == 1 else 'ies'} in {mod}")
        return 1
    print(f"all blockstate properties declared in {mod}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
