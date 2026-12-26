"""Runs every content generator of the mod."""

import runpy
from pathlib import Path

for path in sorted(Path(__file__).parent.glob("gen_*.py")):
    if path.name not in ("gen_all.py", "gen_lib.py"):
        runpy.run_path(str(path), run_name="__main__")
        print(path.name)
