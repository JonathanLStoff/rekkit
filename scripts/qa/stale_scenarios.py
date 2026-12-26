"""Contract scenarios that no mods/<id>/scenarios/*.py makes any more (a rename leaves the old one behind).
Those a gen_*.py or a person wrote are listed too: look before removing.
`python scripts/qa/stale_scenarios.py MOD [--remove REGEX]`"""

import argparse
import collections
import importlib
import json
import re
import sys
from pathlib import Path

p = argparse.ArgumentParser(description=__doc__)
p.add_argument("mod")
p.add_argument("--remove", metavar="REGEX", help="take out the listed ones whose name matches")
a = p.parse_args()
root = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(root / "mods" / a.mod))
from gen_lib import CONTRACT, write  # noqa: E402

made = collections.defaultdict(set)
for f in (root / "mods" / a.mod / "scenarios").glob("[!_]*.py"):
    for name, scenarios in importlib.import_module(f"scenarios.{f.stem}").SCENARIOS.items():
        made[name] |= {s["name"] for s in scenarios}
for path in sorted(CONTRACT.glob("*.json")):
    data = json.loads(path.read_text(encoding="utf-8"))
    stale = [s["name"] for s in data.get("scenarios", []) if s["name"] not in made[path.stem]]
    gone = {n for n in stale if a.remove and re.search(a.remove, n)}
    for n in stale:
        print("removed" if n in gone else "stale", path.stem, "|", n)
    if gone:
        data["scenarios"] = [s for s in data["scenarios"] if s["name"] not in gone]
        write(path, data)
