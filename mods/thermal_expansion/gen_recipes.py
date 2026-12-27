#!/usr/bin/env python3
"""Writes the Thermal Expansion recipes the original has (TEAugments#postInit and the gear, dust and cell recipes
the scout read) that the port lacked: fifteen gears, three machine dusts, petrotheum dust, four augments and the
hardened cell upgraded from a basic cell. Only content/data/thermal_expansion/recipe/ is written.

Shapes are the original's grids, read row by row; `_` in the original is a space here. An upgrade is a plain shaped
recipe: the lesser item's stored data is kept by glue/keeps.rs, not by the recipe type.

    python mods/thermal_expansion/gen_recipes.py
"""
import json
from pathlib import Path

MOD = Path(__file__).resolve().parent
RECIPE = MOD / "content" / "data" / "thermal_expansion" / "recipe"
NS = "thermal_expansion"

GEARS = ["iron", "gold", "copper", "tin", "silver", "lead", "nickel", "platinum", "mithril", "electrum", "invar",
         "bronze", "signalum", "lumium", "enderium"]
REDSTONE = "minecraft:redstone"
COIL_GOLD = f"{NS}:power_coil_gold"
SERVO = f"{NS}:pneumatic_servo"


def ours(name):
    return f"{NS}:{name}"


def ingot(metal):
    return f"#c:ingots/{metal}"


def dust(metal):
    return f"#c:dusts/{metal}"


def shaped(pattern, key, result):
    return {"type": "minecraft:crafting_shaped", "category": "misc", "pattern": pattern, "key": key,
            "result": {"id": result, "count": 1}}


def shapeless(ingredients, result, count):
    return {"type": "minecraft:crafting_shapeless", "category": "misc", "ingredients": ingredients,
            "result": {"id": result, "count": count}}


RECIPES = {}
for metal in GEARS:
    RECIPES[f"{metal}_gear"] = shaped([" X ", "XIX", " X "], {"X": ingot(metal), "I": ingot("iron")},
                                      ours(f"{metal}_gear"))

RECIPES["signalum_dust"] = shapeless([dust("copper")] * 3 + [dust("silver"), ours("redstone_bucket")],
                                     ours("signalum_dust"), 4)
RECIPES["lumium_dust"] = shapeless([dust("tin")] * 3 + [dust("silver"), ours("glowstone_bucket")],
                                   ours("lumium_dust"), 4)
RECIPES["enderium_dust"] = shapeless([dust("tin")] * 2 + [dust("silver"), dust("platinum"), ours("ender_bucket")],
                                     ours("enderium_dust"), 4)
RECIPES["petrotheum_dust"] = shapeless(["minecraft:clay_ball", dust("obsidian"), REDSTONE, dust("basalz")],
                                       ours("petrotheum_dust"), 2)

RECIPES["augment_machine_speed_3"] = shaped(
    ["ZIZ", "IXI", "YIY"],
    {"Z": dust("pyrotheum"), "I": ingot("gold"), "X": COIL_GOLD, "Y": "minecraft:ender_pearl"},
    ours("augment_machine_speed_3"))
RECIPES["augment_machine_null"] = shaped(
    [" I ", "NXN", "YIY"],
    {"I": ingot("silver"), "N": ingot("invar"), "X": "minecraft:lava_bucket", "Y": REDSTONE},
    ours("augment_machine_null"))
RECIPES["augment_machine_furnace_food"] = shaped(
    [" I ", "NXN", "YIY"],
    {"I": ingot("silver"), "N": REDSTONE, "X": COIL_GOLD, "Y": "minecraft:bricks"},
    ours("augment_machine_furnace_food"))
RECIPES["augment_machine_extruder_boost_3"] = shaped(
    ["ZIZ", "IXI", "YIY"],
    {"I": ingot("gold"), "X": SERVO, "Y": "minecraft:obsidian", "Z": "minecraft:stone"},
    ours("augment_machine_extruder_boost_3"))

RECIPES["cell_hardened_from_basic"] = shaped([" I ", "IXI", " I "], {"I": ingot("invar"), "X": ours("cell_basic")},
                                             ours("cell_hardened"))
RECIPES["cell_resonant_from_reinforced"] = shaped([" I ", "IXI", " I "],
                                                  {"I": ingot("enderium"), "X": ours("cell_reinforced")},
                                                  ours("cell_resonant"))


def main():
    RECIPE.mkdir(parents=True, exist_ok=True)
    for name, data in RECIPES.items():
        (RECIPE / f"{name}.json").write_text(json.dumps(data, indent=2) + "\n", encoding="utf-8")
    print(f"recipes {len(RECIPES)}")


if __name__ == "__main__":
    main()
