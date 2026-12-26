"""Puts the scenarios of scenarios/<group>.py in the contract files, without making any content.
`python mods/equivalent_rust_2/gen_scenarios.py <group>`"""

import importlib
import json
import sys

from gen_lib import CONTRACT, write

for name, scenarios in importlib.import_module(f"scenarios.{sys.argv[1]}").SCENARIOS.items():
    path = CONTRACT / f"{name}.json"
    data = json.loads(path.read_text(encoding="utf-8"))
    ours = {s["name"] for s in scenarios}
    data["scenarios"] = [s for s in data["scenarios"] if s["name"] not in ours and not s["name"].endswith(" is given")] + [{"for": [name], **s} for s in scenarios]
    write(path, data)
