#!/usr/bin/env python3
"""Writes the 36 machine upgrade recipes (12 machines, tiers 1 to 3) to content/data/thermal_rustpansion/recipe/ as
<machine>_<tier>.json. Standalone: it imports nothing from gen_blocks or gen_items (importing those rewrites files).

    python mods/thermal_rustpansion/gen_tiers.py

Pattern "IGI" / " X " / "I I". X is the same machine item at any tier: a recipe item cannot name a tier, so
src/glue/keeps.rs reads the tier from the ingredients (the ingot and gear tags below) and clears the result when X
is not exactly one tier lower.
"""
import json
from pathlib import Path

RECIPES = Path(__file__).resolve().parent / "content" / "data" / "thermal_rustpansion" / "recipe"
NS = "thermal_rustpansion"
MACHINES = [
    "furnace", "pulverizer", "sawmill", "smelter", "crucible", "transposer", "precipitator", "extruder",
    "accumulator", "assembler", "charger", "insolator",
]
# tier: (ingot tag, gear tag)
UPGRADES = {
    1: ("#c:ingots/invar", "#c:gears/electrum"),
    2: ("#c:glass_blocks/hardened", "#c:gears/signalum"),
    3: ("#c:ingots/silver", "#c:gears/enderium"),
}


def main():
    RECIPES.mkdir(parents=True, exist_ok=True)
    for machine in MACHINES:
        for tier, (ingot, gear) in UPGRADES.items():
            item = f"{NS}:{machine}"
            recipe = {
                "type": "minecraft:crafting_shaped",
                "category": "misc",
                "pattern": ["IGI", " X ", "I I"],
                "key": {"I": ingot, "G": gear, "X": item},
                "result": {"id": item, "count": 1},
            }
            (RECIPES / f"{machine}_{tier}.json").write_text(json.dumps(recipe, indent=2) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
