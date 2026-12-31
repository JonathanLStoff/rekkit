#!/usr/bin/env python3
"""Writes the menus of Thermal Rustpansion's dynamos and energy cells. art/gen/gui.py draws the pictures.

    python mods/thermal_rustpansion/gen_screens.py
"""
import json
from pathlib import Path

MOD = Path(__file__).resolve().parent
MENU = MOD / "content/data/thermal_rustpansion/horizon/menu"

# Menus: dynamos have 2 slots and 7 data slots; cells have 2 slots and 10 data slots.
MENUS = {f"dynamo_{n}": {"slots": 2, "data_slots": 7} for n in ("steam", "magmatic", "compression", "reactant", "enervation")}
MENUS.update({f"cell_{n}": {"slots": 2, "data_slots": 10} for n in ("creative", "basic", "hardened", "reinforced", "resonant")})


def main():
    MENU.mkdir(parents=True, exist_ok=True)
    for name, menu in MENUS.items():
        (MENU / f"{name}.json").write_text(json.dumps(menu, indent=2) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
