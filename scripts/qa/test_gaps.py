#!/usr/bin/env python3
"""test_gaps.py MOD [--names]: which machines no scenario proves (planning/test-plan.md, "Proofs").

A block with energy needs `sides`; one whose GUI has gauges `repeat`, `stall` and `gauge` too (a store no `repeat`).
A contract that does not say (`energy`, `gui.gauges`) lacks `facts`: not known is never "needs none". A scenario
claims a proof in its `proves` list, and the claim only counts when its steps could show it:
  sides   blocks on all six sides of the machine
  repeat  three or more of an input in one stack, and a count of what is left or made
  stall   a wait, a reading, a block that comes or goes, a wait and another reading
  gauge   an `expect_photo` with a `gauge`, at two fills or more
Exits 1 when anything is missing, 2 when the mod has no contract to read (never a pass)."""
import json
import re
import sys
from collections import Counter
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
sys.path.insert(0, str(ROOT / "scripts"))
from contract_check import load_contract

SIDES = {(0, -1, 0), (0, 1, 0), (0, 0, -1), (0, 0, 1), (-1, 0, 0), (1, 0, 0)}


def spots(steps):
    for st in steps:
        if "setblock" in st:
            yield tuple(st["setblock"][:3])
        elif "at" in st and "setblock" in json.dumps(st.get("ctl", "")):
            yield tuple(st["at"])


def shows(proof, sc):
    """Whether the scenario's steps could fail for want of `proof`."""
    steps = sc.get("steps", [])
    text = json.dumps(steps)
    reads = ["data" in st or "expect_data" in st or "expect_container" in st or "save" in st for st in steps]
    if proof == "sides":
        at = set(spots(steps))
        return any(all((x + dx, y + dy, z + dz) in at for dx, dy, dz in SIDES) for x, y, z in at) and any(reads)
    if proof == "repeat":
        counts = [int(n) for n in re.findall(r"count:\s*(\d+)", text)]
        counts += [int(st["insert"][4]) for st in steps if len(st.get("insert", [])) > 4]
        return max(counts, default=0) >= 3 and "expect_container" in text
    if proof == "stall":
        order = "".join("w" if "wait" in st else "r" if read else "b" if list(spots([st])) else "" for st, read in zip(steps, reads))
        return re.search(r"w.*r.*b.*w.*r", order) is not None
    fills = {st["expect_photo"].get("fill") for st in steps if isinstance(st.get("expect_photo"), dict) and st["expect_photo"].get("gauge")}
    return len(fills) >= 2


def outline_blocks(mod):
    """The blocks the mod's outline lists; None when there is no outline or it says nothing of blocks."""
    try:
        return json.loads((Path(__file__).resolve().parents[2] / "planning" / "mods" / f"{mod}.features.json").read_text(encoding="utf-8")).get("blocks")
    except (OSError, ValueError):
        return None


def main():
    if len(sys.argv) < 2 or sys.argv[1].startswith("-"):
        raise SystemExit(__doc__)
    mod = sys.argv[1]
    contract = load_contract(mod) or {}
    blocks = contract.get("blocks", [])
    if not blocks:
        if contract.get("items") and outline_blocks(mod) == []:
            print(f"{mod}: no blocks: nothing to prove")
            return 0
        print(f"{mod}: no contract to read")
        return 2
    missing, need = Counter(), Counter()
    for block in blocks:
        gui, energy = block.get("gui"), block.get("energy") or {}
        gauges = gui.get("gauges") if isinstance(gui, dict) else []
        proofs = ["facts"] if gauges is None or "energy" not in block or "gui" not in block else []
        if energy and energy.get("role") != "conductor":
            proofs.append("sides")
        if gauges or (gauges is None and energy):
            proofs += ["stall", "gauge"] if energy.get("role") == "storage" else ["repeat", "stall", "gauge"]
        have = {p for sc in contract.get("scenarios", []) if block["id"] in sc.get("for", []) for p in sc.get("proves", []) if shows(p, sc)}
        lacks = [p for p in proofs if p not in have]
        need.update(proofs)
        missing.update(lacks)
        if lacks and "--names" in sys.argv:
            print(f"  {block['id']}: {', '.join(lacks)}")
    print(f"{mod}: " + ("; ".join(f"{p} missing on {missing[p]} of {need[p]}" for p in need) or "nothing to prove"))
    return 1 if missing else 0


if __name__ == "__main__":
    sys.exit(main())
