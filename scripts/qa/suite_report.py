"""suite_report.py PREFIX [--names]: what a suite.sh run found, from its parts' traces and reports (`suite_report.py buildcraft_`).

--names prints only the failed scenarios' names, one a line, for `ONLY=<file> suite.sh`."""

import collections
import json
import re
import sys
from pathlib import Path

QA = Path(__file__).resolve().parents[2] / "tmp" / "qa"
prefix = sys.argv[1]
ran, bad, log, other = set(), {}, collections.Counter(), []
for path in QA.glob(f"trace_{prefix}[0-9]*.jsonl"):
    for line in path.read_text(encoding="utf-8").splitlines():
        try:
            ran.add(json.loads(line)[0])
        except ValueError:  # a part still writing its last line
            continue
reports = list(QA.glob(f"part_{prefix}[0-9]*.json"))
for path in reports:
    for e in json.loads(path.read_text(encoding="utf-8"))["errors"]:
        if e.get("scenario"):
            what = {k: v for k, v in e.items() if k not in ("reply", "i", "scenario")}
            bad.setdefault(e["scenario"], str(e.get("error") or e.get("expected") or what)[:230])
        elif e["stage"] == "8_game_log":
            log[re.sub(r"^\[.*?\] |\d+", "", str(e["error"]))[:170]] += 1
        else:
            other.append(f"{path.stem}: {str(e)[:300]}")
if "--names" in sys.argv:
    print("\n".join(re.sub(r" \(\d\)$", "", name) for name in bad))
    raise SystemExit
empty = sum("NOTHING RAN: part" in p.read_text(encoding="utf-8", errors="replace") for p in QA.glob(f"{prefix}[0-9]*.log"))
print(f"{len(reports)} of 12 parts reported{f' ({empty} more had no test to play)' if empty else ''}; {len(ran - {None})} scenarios started, {len(bad)} failed")
for name, why in bad.items():
    print("-", name, "|", why)
for text, count in log.most_common(12):
    print("LOG", count, text)
print("\n".join(other[:8]))
