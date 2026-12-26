#!/usr/bin/env python3
"""Write src/emc.json: one sorted {id: emc} object built from the planning EMC facts."""

import json
import re
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
SRC = HERE.parents[1] / "planning/mods/equivalent_rust_2.parts/emc.json"
OUT = HERE / "src/emc.json"
NS = "equivalent_rust_2"
ID = re.compile(r"[a-z0-9_]+:[a-z0-9_]+")
# 1.2.5 wool order: alchemy_bag_<n> takes the colour WOOL[n].
WOOL = ["white", "orange", "magenta", "light_blue", "yellow", "lime", "pink", "gray",
        "light_gray", "cyan", "purple", "blue", "brown", "green", "red", "black"]
COVALENCE = ["low_covalence_dust", "medium_covalence_dust", "high_covalence_dust"]
RODS = ["divining_rod", "divining_rod_mk2", "divining_rod_mk3"]


def meta_of(entry):
    m = re.search(r"meta (\d+)$", entry.get("java", ""))
    return int(m.group(1)) if m else None


def real_id(entry):
    """The final namespaced id of an entry, or None when it has no real one."""
    item = entry.get("item")
    if not isinstance(item, str) or not ID.fullmatch(item):
        return None
    ns, name = item.split(":", 1)
    if ns == NS and name in ("covalence_dust", "divining_rod"):
        names = COVALENCE if name == "covalence_dust" else RODS
        meta = meta_of(entry)
        return f"{NS}:{names[meta]}" if meta in range(len(names)) else None
    if ns == NS and (m := re.fullmatch(r"alchemy_bag_(\d+)", name)):
        n = int(m.group(1))
        return f"{NS}:{WOOL[n]}_alchemical_bag" if n < len(WOOL) else None
    return item


def main():
    values = json.loads(SRC.read_text(encoding="utf-8"))["values"]
    table, bad = {}, []
    for entry in values:
        key, emc = real_id(entry), entry.get("emc")
        if key is None or type(emc) is not int or emc < 0:
            bad.append(entry)
            continue
        table[key] = emc  # a later entry overwrites an earlier one, as the game's table does
    if bad:
        for entry in bad:
            print(f"no real id or emc: {entry}", file=sys.stderr)
        sys.exit(1)
    OUT.write_text(json.dumps(dict(sorted(table.items())), indent=1) + "\n", encoding="utf-8")
    print(f"wrote {len(table)} ids to {OUT}")


if __name__ == "__main__":
    main()
