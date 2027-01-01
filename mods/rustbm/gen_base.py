"""Writes the RustBM plain content JSON (no Rust) under mods/rustbm/content/.

Covers the blocks and items that gen_carriers.py does not write (sulfur ore, spikes, camouflage, glass plate and
button, launcher parts, radar, detector, EMP tower, turrets, missiles, tools, bullets), the radioactive block the
decay blast makes, their recipes, the sulfur tags, the ore generation and the pickaxe tags.
Blockstates, models, loot tables, lang keys, creative tab and item models come from `make content-gen`, run here
after the data files. A value the spec does not give is left out, not guessed.

Run: python mods/rustbm/gen_base.py
Order: gen_contracts_sentry.py, then this (it runs content-gen, which writes the models), then gen_machine_models.py
(it overwrites the machine models content-gen wrote). Never by hand.
"""
import json
import re
import subprocess
from pathlib import Path

from gen_carriers import KINDS, facing_state, while_filled  # the Java id order, the facing state and the tag condition, shared (same folder)

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
CONTENT = HERE / "content"
NS = "rustbm"

# Machines (BlockMachine ctor: hardness 0.6), turrets and the platform (hardness 50, blast resistance 100).
MACHINE = {"hardness": 0.6, "explosion_resistance": 0.6}  # 1.4.7: resistance = max(5 * hardness, 3 * setResistance) / 5
TURRET = {"hardness": 50, "explosion_resistance": 60.0}

# block id -> (template, properties). Only values the spec gives; the rest are reported.
BLOCKS = {
    "sulfur_ore": ("minecraft:iron_ore", {"hardness": 3, "requires_tool": True}),
    "spikes": ("minecraft:stone", {"hardness": 1.0, "explosion_resistance": 1.0}),
    "poison_spikes": ("minecraft:stone", {"hardness": 1.0, "explosion_resistance": 1.0}),
    "flammable_spikes": ("minecraft:stone", {"hardness": 1.0, "explosion_resistance": 1.0}),
    "camouflage": ("minecraft:white_wool", {"hardness": 0.3, "explosion_resistance": 0.6, "sounds": "minecraft:white_wool", "occludes": False, "render_shape": "INVISIBLE"}),
    "glass_button": ("minecraft:oak_button", {"hardness": 0, "explosion_resistance": 0.0, "sounds": "minecraft:glass"}),
    "glass_pressure_plate": ("minecraft:oak_pressure_plate", {"hardness": 0.3, "explosion_resistance": 0.6, "sounds": "minecraft:glass"}),
    "radioactive_block": ("minecraft:stone", {"hardness": 0.2, "explosion_resistance": 0.2, "light": 1}),
    "multiblock_filler": ("minecraft:iron_block", {"hardness": 0.8, "explosion_resistance": 0.8}),
    "turret_platform": ("minecraft:iron_block", TURRET),
    "gun_turret": ("minecraft:iron_block", TURRET),
    "railgun": ("minecraft:iron_block", TURRET),
}
for _name in ["proximity_detector", "radar_station", "emp_tower", "cruise_launcher", "missile_coordinator"]:
    BLOCKS[_name] = ("minecraft:iron_block", MACHINE)
for _tier in (1, 2, 3):
    for _name in ["launcher_platform", "launcher_control_panel", "launcher_support_frame"]:
        BLOCKS[f"{_name}_t{_tier}"] = ("minecraft:iron_block", MACHINE)

# Spikes: no collision, a half-high outline (sentry-free spec, contraption.md Spikes).
SHAPES = {name: {"default": [[0.0, 0.0, 0.0, 1.0, 0.5, 1.0]]} for name in ["spikes", "poison_spikes", "flammable_spikes"]}
# Drawn by a renderer of their own, larger or smaller than the block: the original's outline is the whole block.
SHAPES |= {name: {"default": [[0.0, 0.0, 0.0, 1.0, 1.0, 1.0]]}
           for name in ["emp_tower", "missile_coordinator", "radar_station", "gun_turret", "railgun"]}

# A plate on the side it is attached to, 2 pixels thick, 1 when pressed; its 6 pixel side lies across its facing.
def _button_box(face, facing, powered):
    depth = 0.0625 if powered else 0.125
    wide, tall = (0.3125, 0.6875), (0.375, 0.625)
    if face != "wall":
        y = (0.0, depth) if face == "floor" else (1.0 - depth, 1.0)
        x, z = (wide, tall) if facing in ("north", "south") else (tall, wide)
    else:
        y = tall
        near = facing in ("south", "east")  # attached to the block behind it
        away = (0.0, depth) if near else (1.0 - depth, 1.0)
        x, z = (wide, away) if facing in ("north", "south") else (away, wide)
    return [[x[0], y[0], z[0], x[1], y[1], z[1]]]


SHAPES["glass_button"] = {
    "properties": ["face", "facing", "powered"],
    "default": _button_box("floor", "north", False),
    "values": {f"{face},{facing},{str(powered).lower()}": _button_box(face, facing, powered)
               for face in ("floor", "wall", "ceiling") for facing in ("north", "south", "west", "east")
               for powered in (False, True)},
}
# Walked through, as an arrow passes into them: the original gives them no collision box.
FULL_CUBES = {"sulfur_ore", "radioactive_block", "proximity_detector", "turret_platform"}  # the rest must not hide the ground beside them
NO_COLLISION = {"spikes", "poison_spikes", "flammable_spikes", "glass_button", "glass_pressure_plate"}

# Item id -> template (the native behaviour's vanilla stand-in); missiles share one.
MISSILE_KINDS = [f"{k}_missile" for k in KINDS] + ["anti_ballistic_missile", "cluster_missile", "nuclear_cluster_missile", "homing_missile"]
ITEMS = {
    "sulfur": "minecraft:gunpowder",
    "poison_powder": "minecraft:sugar",
    "antidote": "minecraft:stick",
    "radar_gun": "minecraft:stick",
    "remote_detonator": "minecraft:stick",
    "defuser": "minecraft:stick",
    "laser_designator": "minecraft:stick",
    "signal_disrupter": "minecraft:stick",
    "tracker": "minecraft:compass",
    "rocket_launcher": "minecraft:stick",
    "missile_module": "minecraft:iron_nugget",
    "bullet_shell": "minecraft:iron_nugget",
    "bullet": "minecraft:arrow",
    "railgun_bullet": "minecraft:arrow",
    "antimatter_bullet": "minecraft:arrow",
}
ITEMS.update({name: "minecraft:iron_ingot" for name in MISSILE_KINDS})


def ref(x):
    """Plain names are rustbm ids; 'minecraft:' ids and '#c:' tags pass through."""
    return x if x.startswith(("#", "minecraft:")) else f"{NS}:{x}"


def shaped(pattern, key, result, count=1):
    return {
        "type": "minecraft:crafting_shaped",
        "category": "misc",
        "key": {k: ref(v) for k, v in key.items()},
        "pattern": pattern,
        "result": {"count": count, "id": ref(result)},
    }


def shapeless(ingredients, result, count=1):
    return {
        "type": "minecraft:crafting_shapeless",
        "category": "misc",
        "ingredients": [ref(i) for i in ingredients],
        "result": {"count": count, "id": ref(result)},
    }


def smelt(ingredient, result, count, experience):
    return {
        "type": "minecraft:smelting",
        "category": "misc",
        "ingredient": ref(ingredient),
        "result": {"id": ref(result), "count": count},
        "experience": experience,
        "cookingtime": 200,
    }


# Recipes from the registry (ZhuYao, ZhuYaoWanYi, ZhuYaoZhaPin, RustBMSentry). Circuit, wire, motor and plate tags
# are the conventional c: names (no such tag file in the repo yet, listed in the report). Unsure ones are left out.
RECIPES = {
    "sulfur_smelt": smelt("sulfur_ore", "sulfur", 4, 0.8),
    "gunpowder_coal": shaped(["SSS", "SCS", "SSS"], {"S": "#c:dusts/sulfur", "C": "minecraft:coal"}, "minecraft:gunpowder", 3),
    "gunpowder_charcoal": shaped(["SSS", "SCS", "SSS"], {"S": "#c:dusts/sulfur", "C": "minecraft:charcoal"}, "minecraft:gunpowder", 3),
    "tnt": shaped(["GGG", "GRG", "GGG"], {"G": "minecraft:gunpowder", "R": "minecraft:redstone"}, "minecraft:tnt"),
    "poison_powder": shapeless(["minecraft:spider_eye", "minecraft:rotten_flesh"], "poison_powder", 3),
    "spikes": shaped(["CCC", "BBB"], {"C": "minecraft:cactus", "B": "#c:ingots/bronze"}, "spikes", 6),
    "spikes_iron": shaped(["CCC", "BBB"], {"C": "minecraft:cactus", "B": "minecraft:iron_ingot"}, "spikes", 6),
    "poison_spikes": shaped(["P", "S"], {"P": "poison_powder", "S": "spikes"}, "poison_spikes"),
    "flammable_spikes": shaped(["D", "S"], {"D": "#c:dusts/sulfur", "S": "spikes"}, "flammable_spikes"),
    "camouflage": shaped(["WGW", "GCG", "WGW"], {"W": "#minecraft:wool", "G": "minecraft:glass", "C": "#c:circuits/basic"}, "camouflage", 12),
    "tracker": shaped([" Z ", "SBS", "SCS"], {"Z": "minecraft:compass", "C": "#c:circuits/basic", "B": "#c:batteries", "S": "#c:ingots/steel"}, "tracker"),
    "glass_pressure_plate": shaped(["GG"], {"G": "minecraft:glass"}, "glass_pressure_plate"),
    "glass_button": shaped(["G", "G"], {"G": "minecraft:glass"}, "glass_button", 2),
    "proximity_detector": shaped(["SSS", "STS", "SSS"], {"S": "#c:ingots/steel", "T": "tracker"}, "proximity_detector"),
    "signal_disrupter": shaped(["WWW", "SCS", "SSS"], {"W": "#c:wires/copper", "C": "#c:circuits/basic", "S": "#c:ingots/steel"}, "signal_disrupter"),
    "antidote_x6": shaped(["XXX", "XXX", "XXX"], {"X": "minecraft:pumpkin_seeds"}, "antidote", 6),
    "antidote": shaped(["XXX", "XXX", "XXX"], {"X": "minecraft:wheat_seeds"}, "antidote"),
    "rocket_launcher": shaped(["SCR", "SB "], {"S": "#c:ingots/steel", "C": "cruise_launcher", "R": "radar_gun", "B": "minecraft:stone_button"}, "rocket_launcher"),
    "radar_gun": shaped(["@#!", " $!", "  !"], {"@": "minecraft:glass", "#": "#c:circuits/basic", "!": "#c:ingots/steel", "$": "minecraft:stone_button"}, "radar_gun"),
    "remote_detonator": shaped(["?@@", "@#$", "@@@"], {"?": "minecraft:redstone", "@": "#c:ingots/steel", "#": "#c:circuits/advanced", "$": "minecraft:stone_button"}, "remote_detonator"),
    "laser_designator": shaped(["!  ", " ? ", "  @"], {"!": "radar_gun", "?": "#c:circuits/elite", "@": "remote_detonator"}, "laser_designator"),
    "defuser": shaped(["I  ", " W ", "  C"], {"I": "#c:wires/copper", "W": "#c:tools/wrench", "C": "#c:circuits/advanced"}, "defuser"),
    "launcher_platform_t1": shaped(["! !", "!C!", "!!!"], {"!": "#c:ingots/bronze", "C": "#c:circuits/basic"}, "launcher_platform_t1"),
    "launcher_platform_t2": shaped(["! !", "!C!", "!@!"], {"!": "#c:ingots/steel", "C": "#c:circuits/advanced", "@": "launcher_platform_t1"}, "launcher_platform_t2"),
    "launcher_platform_t3": shaped(["! !", "!C!", "!@!"], {"!": "#c:plates/steel", "C": "#c:circuits/elite", "@": "launcher_platform_t2"}, "launcher_platform_t3"),
    "launcher_control_panel_t1": shaped(["!!!", "!#!", "!?!"], {"!": "minecraft:glass", "#": "#c:circuits/basic", "?": "#c:wires/copper"}, "launcher_control_panel_t1"),
    "launcher_control_panel_t2": shaped(["!$!", "!#!", "!?!"], {"!": "#c:ingots/steel", "$": "launcher_control_panel_t1", "#": "#c:circuits/advanced", "?": "#c:wires/copper"}, "launcher_control_panel_t2"),
    "launcher_control_panel_t3": shaped(["!$!", "!#!", "!?!"], {"!": "minecraft:gold_ingot", "$": "launcher_control_panel_t2", "#": "#c:circuits/elite", "?": "#c:wires/copper"}, "launcher_control_panel_t3"),
    "launcher_support_frame_t1": shaped(["! !", "!!!", "! !"], {"!": "#c:ingots/bronze"}, "launcher_support_frame_t1"),
    "launcher_support_frame_t2": shaped(["! !", "!@!", "! !"], {"!": "#c:ingots/steel", "@": "launcher_support_frame_t1"}, "launcher_support_frame_t2"),
    "launcher_support_frame_t3": shaped(["! !", "!@!", "! !"], {"!": "#c:plates/steel", "@": "launcher_support_frame_t2"}, "launcher_support_frame_t3"),
    "radar_station": shaped(["?@?", " ! ", "!#!"], {"?": "minecraft:gold_ingot", "@": "radar_gun", "!": "#c:plates/steel", "#": "#c:circuits/basic"}, "radar_station"),
    "emp_tower": shaped(["?W?", "@!@", "?#?"], {"?": "#c:plates/steel", "W": "#c:wires/copper", "@": "#c:batteries", "!": "#c:circuits/elite", "#": "#c:motors"}, "emp_tower"),
    "cruise_launcher": shaped(["?! ", "@@@"], {"?": "launcher_support_frame_t3", "!": "launcher_platform_t3", "@": "#c:plates/steel"}, "cruise_launcher"),
    "missile_module": shaped([" @ ", "@#@", "@?@"], {"@": "#c:ingots/steel", "#": "#c:circuits/basic", "?": "minecraft:coal"}, "missile_module"),
    "homing_missile": shaped([" B ", " C ", "BMB"], {"B": "#c:ingots/bronze", "C": "#c:circuits/basic", "M": "missile_module"}, "homing_missile"),
    "anti_ballistic_missile": shaped(["!", "?", "@"], {"!": "#c:circuits/basic", "?": "condensed_explosives", "@": "missile_module"}, "anti_ballistic_missile"),
    "cluster_missile": shaped([" ! ", " ? ", "!@!"], {"!": "condensed_missile", "?": "fragmentation_missile", "@": "missile_module"}, "cluster_missile"),
    "nuclear_cluster_missile": shaped([" N ", "NCN"], {"N": "nuclear_explosives", "C": "cluster_missile"}, "nuclear_cluster_missile"),
    "bullet_shell": shaped(["T", "T"], {"T": "#c:ingots/tin"}, "bullet_shell", 16),
    "bullet": shaped(["SBS", "SGS", "SSS"], {"S": "bullet_shell", "B": "minecraft:iron_ingot", "G": "minecraft:gunpowder"}, "bullet", 16),
    "railgun_bullet": shaped(["D", "B", "B"], {"D": "minecraft:diamond", "B": "bullet"}, "railgun_bullet", 2),
    "antimatter_bullet": shaped(["A", "B"], {"A": "#c:dusts/antimatter", "B": "railgun_bullet"}, "antimatter_bullet"),
    "turret_platform": shaped(["SPS", "CBC", "SAS"], {"S": "#c:plates/steel", "P": "minecraft:piston", "C": "minecraft:chest", "B": "#c:circuits/basic", "A": "#c:batteries"}, "turret_platform"),
    "gun_turret": shaped(["SSS", "CS "], {"S": "#c:ingots/steel", "C": "#c:circuits/basic"}, "gun_turret"),
    "railgun": shaped(["DDD", "CS ", "GS "], {"D": "minecraft:diamond", "S": "#c:plates/steel", "C": "#c:circuits/elite", "G": "gun_turret"}, "railgun"),
}
# One shapeless recipe per missile kind: a missile module and that kind's explosive (kinds in Java id order).
for _meta, _kind in enumerate(KINDS):
    RECIPES[f"{_kind}_missile"] = shapeless(["missile_module", f"{_kind}_explosives"], f"{_kind}_missile")

# Tags and the ore generation (GenLiu): 25 tries per chunk, one ore each, y 0 to 39.
TAGS = {
    "data/c/tags/item/dusts/sulfur.json": {"values": ["rustbm:sulfur"]},
    "data/c/tags/block/ores/sulfur.json": {"values": ["rustbm:sulfur_ore"]},
    "data/c/tags/item/ores/sulfur.json": {"values": ["rustbm:sulfur_ore"]},
    "data/minecraft/tags/block/mineable/pickaxe.json": {"replace": False, "values": ["rustbm:sulfur_ore"]},
    "data/minecraft/tags/block/needs_stone_tool.json": {"replace": False, "values": ["rustbm:sulfur_ore"]},
}
# What Universal Electricity's Basic Components gave (circuits, batteries, wire) comes from the mods we have until that
# one is ported; each entry is optional. Antimatter and strange matter dusts are Atomic Science's: still empty.
STAND_INS = {
    "circuits/basic": ["inrustrialcraft_2:electronic_circuit"],
    "circuits/advanced": ["inrustrialcraft_2:advanced_circuit"],
    "circuits/elite": ["inrustrialcraft_2:iridium_plate"],
    "batteries": ["inrustrialcraft_2:re_battery"],
    "wires/copper": ["inrustrialcraft_2:insulated_copper_cable", "inrustrialcraft_2:uninsulated_copper_cable"],
    "motors": ["rustpower_2:bl_motor"],
    "ingots/uranium": ["inrustrialcraft_2:refined_uranium"],
    "tools/wrench": ["inrustrialcraft_2:wrench", "inrustrialcraft_2:electric_wrench", "buildrust:wrench"],
}
for _tag, _items in STAND_INS.items():
    TAGS[f"data/c/tags/item/{_tag}.json"] = {"values": [{"id": _item, "required": False} for _item in _items]}

SULFUR_LOOT = {"type": "minecraft:block", "pools": [{"rolls": 1, "entries": [{"type": "minecraft:alternatives", "children": [
    {"type": "minecraft:item", "condition": "minecraft:tool/can_silk_touch", "name": f"{NS}:sulfur_ore"},
    {"type": "minecraft:item", "name": f"{NS}:sulfur", "modifier": [
        {"type": "minecraft:set_count", "count": {"type": "minecraft:uniform", "min": 3, "max": 5}},
        {"type": "minecraft:apply_bonus", "enchantment": "minecraft:fortune", "formula": "minecraft:uniform_bonus_count",
         "parameters": {"bonusMultiplier": 1}},
        {"type": "minecraft:explosion_decay"}]}]}]}], "random_sequence": f"{NS}:blocks/sulfur_ore"}

def _fluid_at(offset):
    return {"type": "minecraft:matching_fluids", "fluids": "minecraft:lava", "offset": offset}


def _air_at(offset):
    return {"type": "minecraft:matching_blocks", "blocks": ["minecraft:air"], "offset": offset}


# Original: a lava neighbour, or lava straight below through 0 to 4 air blocks (offsets stay within the engine's 16 limit).
LAVA_NEAR = [_fluid_at(o) for o in ([1, 0, 0], [-1, 0, 0], [0, 0, 1], [0, 0, -1])]
for _depth in range(1, 6):
    LAVA_NEAR.append({"type": "minecraft:all_of",
                      "predicates": [_air_at([0, -k, 0]) for k in range(1, _depth)] + [_fluid_at([0, -_depth, 0])]})
# The tested position itself becomes ore: a vanilla ore vein would land up to 2 blocks below it.
_ORE_TAGS = ("minecraft:stone_ore_replaceables", "minecraft:deepslate_ore_replaceables")
_LAVA_INNER = {
    "feature": {"type": "minecraft:simple_block",
                "to_place": {"type": "minecraft:simple", "state": "rustbm:sulfur_ore"}},
    "placement": [{"type": "minecraft:block_predicate_filter", "predicate": {
        "type": "minecraft:all_of", "predicates": [
            {"type": "minecraft:any_of",
             "predicates": [{"type": "minecraft:matching_block_tag", "tag": tag} for tag in _ORE_TAGS]},
            {"type": "minecraft:any_of", "predicates": LAVA_NEAR}]}}],
}
# The filter sits inside the feature, so that /place feature obeys it too; the chance of 1.0 always takes it.
FEATURE = {"type": "minecraft:random_selector",
           "features": [{"chance": 1.0, "feature": _LAVA_INNER}],
           "default": _LAVA_INNER}
PLACED = {
    "feature": "rustbm:ore_sulfur",
    "placement": [
        {"type": "minecraft:count", "count": 25},
        {"type": "minecraft:in_square"},
        {"type": "minecraft:height_range", "height": {"type": "minecraft:uniform",
                                                     "min_inclusive": {"absolute": 0},
                                                     "max_inclusive": {"absolute": 39}}},
        {"type": "minecraft:biome"},
    ],
}


def write(path, obj):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(obj, indent=2) + "\n", encoding="utf-8")


def spike_models():
    """Four rows of upright pictures each way: as a box, the picture would also lie flat on top and the middle be empty."""
    def row(at, x):
        face = {"texture": "#all", "uv": [0, 8, 16, 16]}
        return {"from": [at, 0, 0] if x else [0, 0, at], "to": [at, 8, 16] if x else [16, 8, at],
                "faces": {side: face for side in (("east", "west") if x else ("north", "south"))}}

    for bid in ("spikes", "poison_spikes", "flammable_spikes"):
        picture = f"{NS}:block/{bid}_all"
        write(CONTENT / "assets" / NS / "models" / "block" / f"{bid}.json",
              {"parent": "minecraft:block/block", "ambientocclusion": False, "textures": {"all": picture, "particle": picture},
               "elements": [row(at, x) for x in (False, True) for at in (2, 6, 10, 14)]})


def main():
    data = CONTENT / "data" / NS
    for bid, (template, props) in BLOCKS.items():
        if template in ("minecraft:stone", "minecraft:iron_block"):
            # Those templates drop only to a pickaxe; the original's machine, cactus and TNT materials drop to a bare hand.
            props = {"requires_tool": False, **props}
            if bid not in FULL_CUBES:
                props = {"occludes": False, **props}
        block = {"template": template, "properties": props, "item": True, **facing_state(bid)}
        if bid in SHAPES:
            block["shapes"] = SHAPES[bid]
        if bid in NO_COLLISION:
            block["collision_shapes"] = {"default": []}
        if bid == "proximity_detector":  # its redstone output
            block.setdefault("state_properties", {})["powered"] = {"type": "boolean"}
            block.setdefault("default_state", {})["powered"] = "false"
        if bid == "camouflage":  # the sneak wrench turns its collision off (isYing)
            block["state_properties"] = {"solid": {"type": "boolean"}}
            block["default_state"] = {"solid": "true"}
            block["collision_shapes"] = {"properties": ["solid"], "values": {"true": [[0, 0, 0, 1, 1, 1]], "false": []}}
        write(data / "horizon" / "block" / f"{bid}.json", block)
    for iid, template in ITEMS.items():
        write(data / "horizon" / "item" / f"{iid}.json", {"template": template})
    for rid, recipe in RECIPES.items():
        write(data / "recipe" / f"{rid}.json", while_filled(recipe))
    for rel, obj in TAGS.items():
        write(CONTENT / rel, obj)
    # An ingredient tag must exist even when no installed mod fills it: ours are empty and merge with theirs.
    used = {m for f in (data / "recipe").glob("*.json") for m in re.findall(r'"#c:([a-z_/]+)"', f.read_text(encoding="utf-8"))}
    for tag in sorted(used):
        rel = f"data/c/tags/item/{tag}.json"
        if rel not in TAGS:
            write(CONTENT / rel, {"values": []})
    write(data / "worldgen" / "feature" / "ore_sulfur.json", FEATURE)
    write(data / "worldgen" / "placed_feature" / "ore_sulfur.json", PLACED)

    # The original drops nothing for these; content-gen keeps a loot table that is already there.
    for bid in ("glass_pressure_plate", "glass_button", "multiblock_filler"):
        write(data / "loot_table" / "blocks" / f"{bid}.json",
              {"type": "minecraft:block", "pools": [], "random_sequence": f"{NS}:blocks/{bid}"})

    # Sulfur ore: itself with silk touch, else 3 to 5 sulfur plus rand(fortune + 1).
    write(data / "loot_table" / "blocks" / "sulfur_ore.json", SULFUR_LOOT)

    names = list(BLOCKS) + list(ITEMS)
    subprocess.run(["make", "content-gen", f"MOD={NS}", f"NAME={','.join(names)}"], cwd=ROOT, check=True)
    spike_models()


if __name__ == "__main__":
    main()
