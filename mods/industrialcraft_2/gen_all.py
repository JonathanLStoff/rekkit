"""Runs every content generator of the mod."""

import runpy
from pathlib import Path

# These add to files that other generators write whole.
LAST = ("gen_armour.py", "gen_crops.py")

for path in sorted(Path(__file__).parent.glob("gen_*.py"), key=lambda path: (path.name in LAST, path.name)):
    if path.name not in ("gen_all.py", "gen_lib.py", "gen_scenarios.py"):
        runpy.run_path(str(path), run_name="__main__")
        print(path.name)
