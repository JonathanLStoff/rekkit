"""Twilight Forust recipes as vanilla recipe types (part B3 section 1). Rerun after any change: python mods/twilight_forust/gen_recipes.py"""

import json
from pathlib import Path

MOD = "twilight_forust"
ROOT = Path(__file__).resolve().parents[2]
DATA = ROOT / "mods" / MOD / "content" / "data" / MOD
LOGS = ("twilight_oak_log", "canopy_log", "mangrove_log", "darkwood_log")


def potion(kind):
    return {"type": "neoforge:components", "items": "minecraft:potion",
            "components": {"minecraft:potion_contents": {"potion": kind}}}

SHAPED = [
    ("planks_from_log_0", ["#"], {"#": f"{MOD}:twilight_oak_log"}, "minecraft:oak_planks", 4),
    ("planks_from_log_1", ["#"], {"#": f"{MOD}:canopy_log"}, "minecraft:spruce_planks", 4),
    ("planks_from_log_2", ["#"], {"#": f"{MOD}:mangrove_log"}, "minecraft:birch_planks", 4),
    ("planks_from_log_3", ["#"], {"#": f"{MOD}:darkwood_log"}, "minecraft:spruce_planks", 4),
    ("naga_scale_tunic", ["# #", "###", "###"], {"#": f"{MOD}:naga_scale"}, f"{MOD}:naga_scale_tunic", 1),
    ("naga_scale_leggings", ["###", "# #", "# #"], {"#": f"{MOD}:naga_scale"}, f"{MOD}:naga_scale_leggings", 1),
    ("empty_magic_map", ["###", "#X#", "###"], {"#": "minecraft:paper", "X": f"{MOD}:magic_map_focus"}, f"{MOD}:blank_magic_map", 1),
    ("empty_maze_map", ["###", "#X#", "###"], {"#": "minecraft:paper", "X": f"{MOD}:maze_map_focus"}, f"{MOD}:blank_maze_map", 1),
    ("arrow_x4", ["X", "#", "Y"], {"X": "minecraft:flint", "#": "minecraft:stick", "Y": f"{MOD}:ravens_feather"}, "minecraft:arrow", 4),
    ("torch_x5", ["B", "S"], {"B": f"{MOD}:torchberries", "S": "minecraft:stick"}, "minecraft:torch", 5),
    ("ironwood_helm", ["###", "# #"], {"#": f"{MOD}:ironwood_ingot"}, f"{MOD}:ironwood_helm", 1),
    ("ironwood_plate", ["# #", "###", "###"], {"#": f"{MOD}:ironwood_ingot"}, f"{MOD}:ironwood_plate", 1),
    ("ironwood_legs", ["###", "# #", "# #"], {"#": f"{MOD}:ironwood_ingot"}, f"{MOD}:ironwood_legs", 1),
    ("ironwood_boots", ["# #", "# #"], {"#": f"{MOD}:ironwood_ingot"}, f"{MOD}:ironwood_boots", 1),
    ("ironwood_sword", ["#", "#", "X"], {"#": f"{MOD}:ironwood_ingot", "X": "minecraft:stick"}, f"{MOD}:ironwood_sword", 1),
    ("ironwood_shovel", ["#", "X", "X"], {"#": f"{MOD}:ironwood_ingot", "X": "minecraft:stick"}, f"{MOD}:ironwood_shovel", 1),
    ("ironwood_pick", ["###", " X ", " X "], {"#": f"{MOD}:ironwood_ingot", "X": "minecraft:stick"}, f"{MOD}:ironwood_pick", 1),
    ("ironwood_axe", ["##", "#X", " X"], {"#": f"{MOD}:ironwood_ingot", "X": "minecraft:stick"}, f"{MOD}:ironwood_axe", 1),
    ("ironwood_hoe", ["##", " X", " X"], {"#": f"{MOD}:ironwood_ingot", "X": "minecraft:stick"}, f"{MOD}:ironwood_hoe", 1),
    ("uncrafting_table", ["###", "#X#", "###"], {"#": "minecraft:crafting_table", "X": f"{MOD}:maze_map_focus"}, f"{MOD}:uncrafting_table", 1),
    ("fiery_helm", ["###", "# #"], {"#": f"{MOD}:fiery_ingot"}, f"{MOD}:fiery_helm", 1),
    ("fiery_plate", ["# #", "###", "###"], {"#": f"{MOD}:fiery_ingot"}, f"{MOD}:fiery_plate", 1),
    ("fiery_legs", ["###", "# #", "# #"], {"#": f"{MOD}:fiery_ingot"}, f"{MOD}:fiery_legs", 1),
    ("fiery_boots", ["# #", "# #"], {"#": f"{MOD}:fiery_ingot"}, f"{MOD}:fiery_boots", 1),
    ("fiery_sword", ["#", "#", "X"], {"#": f"{MOD}:fiery_ingot", "X": "minecraft:blaze_rod"}, f"{MOD}:fiery_sword", 1),
    ("fiery_pick", ["###", " X ", " X "], {"#": f"{MOD}:fiery_ingot", "X": "minecraft:blaze_rod"}, f"{MOD}:fiery_pick", 1),
    ("steeleaf_helm", ["###", "# #"], {"#": f"{MOD}:steeleaf"}, f"{MOD}:steeleaf_helm", 1),
    ("steeleaf_plate", ["# #", "###", "###"], {"#": f"{MOD}:steeleaf"}, f"{MOD}:steeleaf_plate", 1),
    ("steeleaf_legs", ["###", "# #", "# #"], {"#": f"{MOD}:steeleaf"}, f"{MOD}:steeleaf_legs", 1),
    ("steeleaf_boots", ["# #", "# #"], {"#": f"{MOD}:steeleaf"}, f"{MOD}:steeleaf_boots", 1),
    ("steeleaf_sword", ["#", "#", "X"], {"#": f"{MOD}:steeleaf", "X": "minecraft:stick"}, f"{MOD}:steeleaf_sword", 1),
    ("steeleaf_shovel", ["#", "X", "X"], {"#": f"{MOD}:steeleaf", "X": "minecraft:stick"}, f"{MOD}:steeleaf_shovel", 1),
    ("steeleaf_pick", ["###", " X ", " X "], {"#": f"{MOD}:steeleaf", "X": "minecraft:stick"}, f"{MOD}:steeleaf_pick", 1),
    ("steeleaf_axe", ["##", "#X", " X"], {"#": f"{MOD}:steeleaf", "X": "minecraft:stick"}, f"{MOD}:steeleaf_axe", 1),
    ("steeleaf_hoe", ["##", " X", " X"], {"#": f"{MOD}:steeleaf", "X": "minecraft:stick"}, f"{MOD}:steeleaf_hoe", 1),
    ("tower_wood_x4", ["##", "##"], {"#": f"{MOD}:darkwood_log"}, f"{MOD}:towerwood_planks", 4),
]
SHAPELESS = [
    ("firefly_jar", [f"{MOD}:firefly", "minecraft:glass_bottle"], f"{MOD}:firefly_jar", 1),
    ("scepter_twilight_recharge", [f"{MOD}:scepter_twilight", "minecraft:ender_pearl"], f"{MOD}:scepter_twilight", 1),
    ("scepter_life_draining_recharge", [f"{MOD}:scepter_life_draining", "minecraft:fermented_spider_eye"], f"{MOD}:scepter_life_draining", 1),
    ("magic_map_focus", [f"{MOD}:ravens_feather", f"{MOD}:torchberries", "minecraft:glowstone_dust"], f"{MOD}:magic_map_focus", 1),
    ("empty_ore_map", [f"{MOD}:maze_map", "minecraft:gold_block", "minecraft:diamond_block", "minecraft:iron_block"], f"{MOD}:blank_maze_ore_map", 1),
    ("ironwood_raw", [f"{MOD}:liveroot", "minecraft:iron_ingot", "minecraft:gold_nugget"], f"{MOD}:ironwood_raw", 1),
    ("fiery_ingot", [f"{MOD}:fiery_blood", "minecraft:iron_ingot"], f"{MOD}:fiery_ingot", 1),
    ("moonworm_queen_refill", [f"{MOD}:moonworm_queen"] + [f"{MOD}:torchberries"] * 3, f"{MOD}:moonworm_queen", 1),
    ("charm_of_keeping_2", [f"{MOD}:charm_of_keeping_1"] * 4, f"{MOD}:charm_of_keeping_2", 1),
    ("charm_of_keeping_3", [f"{MOD}:charm_of_keeping_2"] * 4, f"{MOD}:charm_of_keeping_3", 1),
    ("stick_from_plant", [f"{MOD}:root_strands"], "minecraft:stick", 1),
    ("zombie_scepter_recharge_strength", [f"{MOD}:zombie_scepter", "minecraft:rotten_flesh", potion("minecraft:strength")], f"{MOD}:zombie_scepter", 1),
    ("zombie_scepter_recharge_strong_strength", [f"{MOD}:zombie_scepter", "minecraft:rotten_flesh", potion("minecraft:strong_strength")], f"{MOD}:zombie_scepter", 1),
    ("zombie_scepter_recharge_long_strength", [f"{MOD}:zombie_scepter", "minecraft:rotten_flesh", potion("minecraft:long_strength")], f"{MOD}:zombie_scepter", 1),
    ("charm_of_life_2", [f"{MOD}:charm_of_life_1"] * 4, f"{MOD}:charm_of_life_2", 1),
    ("clone_magic_map", [f"{MOD}:magic_map", f"{MOD}:blank_magic_map"], f"{MOD}:magic_map", 1),
    ("clone_maze_map", [f"{MOD}:maze_map", f"{MOD}:blank_maze_map"], f"{MOD}:maze_map", 1),
    ("clone_ore_map", [f"{MOD}:maze_ore_map", f"{MOD}:blank_maze_ore_map"], f"{MOD}:maze_ore_map", 1),
]
SMELTING = [
    ("charcoal_from_log", f"#{MOD}:logs", "minecraft:charcoal", 1, 0.1),
    ("ironwood_ingot_from_raw", f"{MOD}:ironwood_raw", f"{MOD}:ironwood_ingot", 2, 1.0),
    ("venison_steak_from_raw", f"{MOD}:venison_raw", f"{MOD}:venison_steak", 1, 0.3),
    ("meef_steak_from_raw", f"{MOD}:meef_raw", f"{MOD}:meef_steak", 1, 0.3),
]


def result(item, count):
    return {"id": item, "count": count}


def write(path, data):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(data, indent=2, ensure_ascii=False) + "\n", encoding="utf-8", newline="\n")


def main():
    recipes = DATA / "recipe"
    write(DATA / "tags/item/logs.json", {"replace": False, "values": [f"{MOD}:{log}" for log in LOGS]})
    for name, pattern, key, item, count in SHAPED:
        write(recipes / f"{name}.json", {"type": "minecraft:crafting_shaped", "category": "misc", "pattern": pattern,
                                         "key": key, "result": result(item, count)})
    for name, ingredients, item, count in SHAPELESS:
        write(recipes / f"{name}.json", {"type": "minecraft:crafting_shapeless", "category": "misc",
                                         "ingredients": ingredients, "result": result(item, count)})
    for name, ingredient, item, count, xp in SMELTING:
        write(recipes / f"{name}.json", {"type": "minecraft:smelting", "category": "misc", "cooking_time": 200,
                                         "experience": xp, "ingredient": ingredient, "result": result(item, count)})
    print(f"recipes {len(SHAPED) + len(SHAPELESS) + len(SMELTING)}: shaped {len(SHAPED)}, shapeless {len(SHAPELESS)}, smelting {len(SMELTING)}")


if __name__ == "__main__":
    main()
