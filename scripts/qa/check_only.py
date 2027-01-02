"""check_only.py MOD LIST...: names in --only lists that match no scenario of the mod's contract (run_part.py skips them silently). Exit 1 if any."""
import json
import re
import sys
from pathlib import Path

mod, *lists = sys.argv[1:]
real = set()
for path in Path(f"planning/mods/{mod}.contract").glob("*.json"):
    data = json.loads(path.read_text(encoding="utf-8"))
    if isinstance(data, dict):
        real |= {s["name"] for s in data.get("scenarios", [])}
bad = 0
for name in lists:
    lines = [l.strip() for l in Path(name).read_text(encoding="utf-8").splitlines() if l.strip()]
    missing = [l for l in lines if not any(l in r or l in f"{mod}:{r}" for r in real)]
    bad += len(missing)
    print(f"{name}: {len(lines) - len(missing)} of {len(lines)} match")
    for line in missing:
        print(f"  no such scenario: {line[:140]}")
sys.exit(bool(bad))
