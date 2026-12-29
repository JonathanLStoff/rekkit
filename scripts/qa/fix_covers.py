"""Puts a mod's contract scenarios in the form contract_check.py counts: `covers` without the outline's "L3: " prefix,
`for` with bare ids, never empty. Usage: python scripts/qa/fix_covers.py MOD"""

import json
import re
import sys
from pathlib import Path

mod = sys.argv[1]
root = Path(__file__).resolve().parents[2] / "planning" / "mods" / f"{mod}.contract"
fixed = 0
for path in sorted(root.glob("*.json")):
    text = path.read_text(encoding="utf-8")
    data = json.loads(text)
    before = json.dumps(data)
    for scenario in data.get("scenarios", []):
        if "covers" in scenario:
            scenario["covers"] = [re.sub(r"^L\d: ", "", c) for c in scenario["covers"]]
        if "for" in scenario:
            scenario["for"] = [f.removeprefix(f"{mod}:") for f in scenario["for"]] or [data.get("id", path.stem)]
    if json.dumps(data) != before:
        path.write_text(json.dumps(data, indent=2, ensure_ascii=False) + "\n", encoding="utf-8", newline="\n")
        fixed += 1
print(f"{mod}: {fixed} contract file(s) corrected")
