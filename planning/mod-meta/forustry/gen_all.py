"""Runs every generator of the mod, one after another: they share the lang, tab and tag files."""
import subprocess
import sys
from pathlib import Path

HERE = Path(__file__).parent
for script in sorted(HERE.glob("gen_*.py")):
    if script.stem not in ("gen_all", "gen_lib", "gen_steps"):
        subprocess.run([sys.executable, script], check=True)
