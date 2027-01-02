#!/usr/bin/env python3
"""Writes Thermal Rustpansion's tools, energy tools, augments, capacitors, satchels, diagrams, florbs and the
lexicon under mods/thermal_rustpansion/content/: item JSON (stack size, durability, rarity), item models and
definitions, textures copied from assets/extracted, and crafting recipes. Also writes the c:tools/wrench tag
and a rockwool item tag that two recipes use.

Lang and the creative tab are not written: NAMES maps every id here to its English name, to be merged by hand.
Recipes the original does not have, or whose ingredients the facts leave unread, are not written (see the
report); a missing texture is printed, never replaced.

    python mods/thermal_rustpansion/gen_gear.py
"""
import json
import shutil
from pathlib import Path

MOD = Path(__file__).resolve().parent
ROOT = MOD.parents[1]
NS = "thermal_rustpansion"
DATA = MOD / "content" / "data"
ASSETS = MOD / "content" / "assets" / NS
TE = ROOT / "assets/extracted/thermalexpansion/textures"
TF = ROOT / "assets/extracted/thermalfoundation/textures"
PROBLEMS = []

NAMES = {
    "augment_general_auto_output": "General Auto Output", "augment_general_auto_input": "General Auto Input",
    "augment_general_reconfig_sides": "General Reconfig Sides",
    "augment_general_redstone_control": "General Redstone Control", "augment_dynamo_coil_duct": "Dynamo Coil Duct",
    "augment_dynamo_throttle": "Dynamo Throttle", "augment_dynamo_efficiency_1": "Dynamo Efficiency 1",
    "augment_dynamo_efficiency_2": "Dynamo Efficiency 2", "augment_dynamo_efficiency_3": "Dynamo Efficiency 3",
    "augment_dynamo_output_1": "Dynamo Output 1", "augment_dynamo_output_2": "Dynamo Output 2",
    "augment_dynamo_output_3": "Dynamo Output 3", "augment_machine_secondary_1": "Machine Secondary 1",
    "augment_machine_secondary_2": "Machine Secondary 2", "augment_machine_secondary_3": "Machine Secondary 3",
    "augment_machine_speed_1": "Machine Speed 1", "augment_machine_speed_2": "Machine Speed 2",
    "augment_machine_speed_3": "Machine Speed 3", "augment_machine_null": "Machine Null",
    "augment_machine_furnace_food": "Machine Furnace Food", "augment_machine_extruder_boost_1": "Machine Extruder Boost 1",
    "augment_machine_extruder_boost_2": "Machine Extruder Boost 2",
    "augment_machine_extruder_boost_3": "Machine Extruder Boost 3",
    "capacitor_creative": "Creative Capacitor", "capacitor_potato": "Potato Capacitor",
    "capacitor_basic": "Basic Capacitor", "capacitor_hardened": "Hardened Capacitor",
    "capacitor_reinforced": "Reinforced Capacitor", "capacitor_resonant": "Resonant Capacitor",
    "satchel_creative": "Creative Satchel", "satchel_basic": "Basic Satchel", "satchel_hardened": "Hardened Satchel",
    "satchel_reinforced": "Reinforced Satchel", "satchel_resonant": "Resonant Satchel",
    "diagram_schematic": "Schematic Diagram", "diagram_redprint": "Redprint Diagram",
    "diagram_pattern": "Pattern Diagram", "florb": "Florb", "florb_magmatic": "Magmatic Florb",
    "wrench": "Wrench", "battle_wrench": "Battle Wrench", "multimeter": "Multimeter", "debugger": "Debugger",
    "igniter": "Igniter", "chiller": "Chiller", "pump": "Pump", "transfuser": "Transfuser", "miner": "Miner",
    "lexicon": "Lexicon",
}

# Augment id -> (texture file without .png, level). Textures are indexed from 0 for level 1 (TEAugments#initialize
# 88-96: the efficiency, output, secondary, speed and boost loops name item n+1 with texture index n).
# Rarity follows the level: tooltip colour white, gold, aqua (ItemAugment#getRarity 168-177).
AUGMENTS = {
    "general_auto_output": ("GeneralAutoOutput", 1), "general_auto_input": ("GeneralAutoInput", 1),
    "general_reconfig_sides": ("GeneralReconfigSides", 1), "general_redstone_control": ("GeneralRedstoneControl", 1),
    "dynamo_coil_duct": ("DynamoCoilDuct", 1), "dynamo_throttle": ("DynamoThrottle", 2),
    "dynamo_efficiency_1": ("DynamoEfficiency0", 1), "dynamo_efficiency_2": ("DynamoEfficiency1", 2),
    "dynamo_efficiency_3": ("DynamoEfficiency2", 3),
    "dynamo_output_1": ("DynamoOutput0", 1), "dynamo_output_2": ("DynamoOutput1", 2),
    "dynamo_output_3": ("DynamoOutput2", 3),
    "machine_secondary_1": ("MachineSecondary0", 1), "machine_secondary_2": ("MachineSecondary1", 2),
    "machine_secondary_3": ("MachineSecondary2", 3),
    "machine_speed_1": ("MachineSpeed0", 1), "machine_speed_2": ("MachineSpeed1", 2),
    "machine_speed_3": ("MachineSpeed2", 3), "machine_null": ("MachineNull", 1),
    "machine_furnace_food": ("MachineFurnaceFood", 1),
    "machine_extruder_boost_1": ("MachineExtruderBoost0", 1), "machine_extruder_boost_2": ("MachineExtruderBoost1", 2),
    "machine_extruder_boost_3": ("MachineExtruderBoost2", 3),
}
RARITY = {1: "common", 2: "uncommon", 3: "rare"}
ROCKWOOL = ["white", "orange", "magenta", "light_blue", "yellow", "lime", "pink", "gray", "light_gray", "cyan",
            "purple", "blue", "brown", "green", "red", "black"]

# id -> spec. template: a vanilla item the Horizon item is built on. dmg: max durability (None: no bar).
# Energy tools: ItemEnergyContainerBase.getMaxDamage = 1 + maxEnergy (80000 default, 80001). Capacitor: 1 (its
# energy bar is the display damage). Stack size 1 for ItemToolBase, ItemSwordAdv and the satchel and capacitor.
SPECS = {}


def add(name, texture, template="minecraft:iron_ingot", stack=64, dmg=None, rarity="common", root=TE, glint=False):
    SPECS[name] = dict(template=template, stack=stack, dmg=dmg, rarity=rarity, glint=glint,
                       tex=None if texture is None else root / texture)


for aug, (tex, level) in AUGMENTS.items():
    add(f"augment_{aug}", f"items/augment/{tex}.png", rarity=RARITY[level])
for c in ["creative", "potato", "basic", "hardened", "reinforced", "resonant"]:
    add(f"capacitor_{c}", f"items/capacitor/Capacitor{c.title()}.png", stack=1, dmg=1)
for t in ["creative", "basic", "hardened", "reinforced", "resonant"]:
    add(f"satchel_{t}", f"items/satchel/Satchel{t.title()}.png", stack=1, glint=True)
add("diagram_schematic", "items/diagram/Schematic.png")
add("diagram_redprint", "items/diagram/Redprint.png")
add("diagram_pattern", None)  # no Pattern texture in assets/extracted: reported
add("florb", "items/florb/Florb.png", stack=16)
add("florb_magmatic", "items/florb/FlorbMagmatic.png", stack=16)
add("wrench", "items/tool/Wrench.png", template="minecraft:stick", stack=1)
add("battle_wrench", "items/tool/BattleWrench.png", template="minecraft:iron_sword", stack=1, dmg=450)
add("multimeter", "items/tool/Multimeter.png", stack=1)
add("debugger", "items/tool/Debugger.png", stack=1)
add("igniter", "items/tool/Igniter.png", stack=1, dmg=80001)
add("chiller", "items/tool/Chiller.png", stack=1, dmg=80001)
add("pump", "items/tool/Pump_Input.png", stack=1, dmg=80001)  # the item's icon is per mode; input used
add("transfuser", "items/tool/Transfuser_Input.png", stack=1)
add("miner", None, stack=1, dmg=80001)  # never registered in the original; no texture: reported
add("lexicon", "items/tome/Lexicon.png", root=TF)  # stack size not read: 64 assumed

# Recipes: (name, result, pattern, key) for shaped, (name, result, ingredients, count) for shapeless.
SHAPED = []
SHAPELESS = []


def ours(name):
    return f"{NS}:{name}"


def c(kind, name):
    return f"#c:{kind}/{name}"


REDSTONE = "minecraft:redstone"
SERVO = ours("pneumatic_servo")
COIL_SILVER = ours("power_coil_silver")
COIL_GOLD = ours("power_coil_gold")
COIL_ELECTRUM = ours("power_coil_electrum")
HARDENED_GLASS = ours("hardened_glass")
WOOL = "#minecraft:wool"
ROCKWOOL_TAG = f"#{NS}:rockwool"
PAPER = "minecraft:paper"

# Tools
SHAPED += [
    ("wrench", ours("wrench"), ["I I", " T ", " I "], {"I": c("ingots", "iron"), "T": c("ingots", "tin")}),
    ("battle_wrench", ours("battle_wrench"), ["I I", " G ", " W "],
     {"I": c("ingots", "invar"), "G": c("gears", "invar"), "W": ours("wrench")}),
    ("multimeter", ours("multimeter"), ["C C", "LPL", " G "],
     {"C": c("ingots", "copper"), "L": c("ingots", "lead"), "P": COIL_ELECTRUM, "G": c("gears", "electrum")}),
    ("igniter", ours("igniter"), [" R ", "IXI", " G "],
     {"R": REDSTONE, "I": c("ingots", "iron"), "X": ours("capacitor_basic"), "G": "minecraft:flint"}),
    ("pump", ours("pump"), [" R ", "IXI", " G "],
     {"R": REDSTONE, "I": c("ingots", "invar"), "X": ours("capacitor_basic"), "G": c("gears", "bronze")}),
    ("transfuser", ours("transfuser"), ["RR ", "RGI", " IY"],
     {"R": REDSTONE, "G": c("gears", "electrum"), "I": c("ingots", "invar"), "Y": COIL_ELECTRUM}),
    ("lexicon", ours("lexicon"), [" D ", "GBI", " R "],
     {"D": "minecraft:diamond", "G": c("ingots", "gold"), "B": "minecraft:book", "I": c("ingots", "iron"),
      "R": REDSTONE}),
]

# Capacitors (upgrades keep their contents in the original: RecipeUpgrade, not written as a keep-contents recipe)
CAP_SHAPE = [" R ", "IXI", "RYR"]
SHAPED += [
    ("capacitor_basic", ours("capacitor_basic"), CAP_SHAPE,
     {"R": REDSTONE, "I": c("ingots", "lead"), "X": c("ingots", "copper"), "Y": c("dusts", "sulfur")}),
    ("capacitor_hardened", ours("capacitor_hardened"), CAP_SHAPE,
     {"R": REDSTONE, "I": c("ingots", "invar"), "X": ours("capacitor_basic"), "Y": c("ingots", "tin")}),
    ("capacitor_reinforced", ours("capacitor_reinforced"), CAP_SHAPE,
     {"R": REDSTONE, "I": c("ingots", "electrum"), "X": ours("capacitor_hardened"), "Y": "minecraft:diamond"}),
    ("capacitor_resonant", ours("capacitor_resonant"), CAP_SHAPE,
     {"R": REDSTONE, "I": c("ingots", "enderium"), "X": ours("capacitor_reinforced"), "Y": c("dusts", "pyrotheum")}),
]
SHAPELESS += [
    ("capacitor_potato", ours("capacitor_potato"), ["minecraft:potato", REDSTONE, c("nuggets", "lead")], 1),
    ("capacitor_potato_poisonous", ours("capacitor_potato"),
     ["minecraft:poisonous_potato", REDSTONE, c("nuggets", "lead")], 1),
]

# Satchels (creative: the secure recipe only, which copies the satchel's owner data: not written)
SAT_SHAPE = [" Y ", "IXI", "Y Y"]
SHAPED += [
    ("satchel_basic", ours("satchel_basic"), SAT_SHAPE,
     {"I": c("ingots", "tin"), "X": WOOL, "Y": "minecraft:string"}),
    ("satchel_basic_rockwool", ours("satchel_basic"), SAT_SHAPE,
     {"I": c("ingots", "tin"), "X": WOOL, "Y": ROCKWOOL_TAG}),
    ("satchel_hardened", ours("satchel_hardened"), SAT_SHAPE,
     {"I": c("ingots", "invar"), "X": ours("satchel_basic"), "Y": c("nuggets", "tin")}),
    ("satchel_reinforced", ours("satchel_reinforced"), SAT_SHAPE,
     {"I": HARDENED_GLASS, "X": ours("satchel_hardened"), "Y": c("nuggets", "invar")}),
    ("satchel_resonant", ours("satchel_resonant"), SAT_SHAPE,
     {"I": c("ingots", "enderium"), "X": ours("satchel_reinforced"), "Y": c("nuggets", "electrum")}),
]

# Diagrams (pattern has no recipe in the original)
SHAPELESS += [
    ("diagram_schematic", ours("diagram_schematic"), [PAPER, PAPER, "minecraft:blue_dye"], 1),
    ("diagram_redprint", ours("diagram_redprint"), [PAPER, PAPER, REDSTONE], 1),
]

# Florb (the magmatic florb's second and third ingredients are unread, so it has no recipe)
SHAPELESS += [("florb", ours("florb"), [ours("sawdust"), ours("slag"), "minecraft:slime_ball"], 4)]

# Augments: the shapes of TEAugments#postInit 119-218 (the ingredient list is the features text where the
# registry gives two readings; dynamo efficiency 1 and dynamo output 1 use redstone, as their features say)
GEN = [" I ", "IXI", " I "]
SHAPED += [
    ("augment_general_auto_output", ours("augment_general_auto_output"), GEN,
     {"I": c("nuggets", "tin"), "X": SERVO}),
    ("augment_general_auto_input", ours("augment_general_auto_input"), GEN,
     {"I": c("nuggets", "iron"), "X": SERVO}),
    ("augment_general_reconfig_sides", ours("augment_general_reconfig_sides"), GEN,
     {"I": c("nuggets", "tin"), "X": c("ingots", "gold")}),
    ("augment_general_redstone_control", ours("augment_general_redstone_control"), GEN,
     {"I": c("nuggets", "tin"), "X": REDSTONE}),
    ("augment_dynamo_coil_duct", ours("augment_dynamo_coil_duct"), GEN,
     {"I": c("nuggets", "lead"), "X": c("ingots", "copper")}),
    ("augment_dynamo_throttle", ours("augment_dynamo_throttle"), [" I ", "IXI", "YIY"],
     {"I": c("nuggets", "lead"), "X": c("ingots", "electrum"), "Y": REDSTONE}),
    ("augment_dynamo_efficiency_1", ours("augment_dynamo_efficiency_1"), [" N ", "NXN", "YNY"],
     {"N": c("ingots", "lead"), "X": COIL_SILVER, "Y": REDSTONE}),
    ("augment_dynamo_efficiency_2", ours("augment_dynamo_efficiency_2"), ["ZIZ", "NXN", "YIY"],
     {"Z": REDSTONE, "I": c("ingots", "electrum"), "N": c("ingots", "lead"), "X": COIL_SILVER,
      "Y": "minecraft:glowstone_dust"}),
    ("augment_dynamo_efficiency_3", ours("augment_dynamo_efficiency_3"), ["ZIZ", "IXI", "YIY"],
     {"Z": "minecraft:glowstone_dust", "I": c("ingots", "electrum"), "X": COIL_SILVER, "Y": c("dusts", "cryotheum")}),
    ("augment_dynamo_output_1", ours("augment_dynamo_output_1"), [" N ", "NXN", "YNY"],
     {"N": c("ingots", "copper"), "X": COIL_SILVER, "Y": REDSTONE}),
    ("augment_dynamo_output_2", ours("augment_dynamo_output_2"), ["ZIZ", "NXN", "YIY"],
     {"Z": REDSTONE, "I": c("ingots", "silver"), "N": c("ingots", "copper"), "X": COIL_SILVER,
      "Y": "minecraft:glowstone_dust"}),
    ("augment_dynamo_output_3", ours("augment_dynamo_output_3"), ["ZIZ", "IXI", "YIY"],
     {"Z": "minecraft:glowstone_dust", "I": c("ingots", "silver"), "X": COIL_SILVER, "Y": c("dusts", "cryotheum")}),
    ("augment_machine_secondary_1", ours("augment_machine_secondary_1"), [" N ", "NXN", "YNY"],
     {"N": c("ingots", "bronze"), "X": WOOL, "Y": WOOL}),
    ("augment_machine_secondary_2", ours("augment_machine_secondary_2"), ["ZIZ", "NXN", "YIY"],
     {"Z": WOOL, "I": HARDENED_GLASS, "N": c("ingots", "bronze"), "X": ROCKWOOL_TAG,
      "Y": "minecraft:glowstone_dust"}),
    ("augment_machine_secondary_3", ours("augment_machine_secondary_3"), ["ZIZ", "IXI", "YIY"],
     {"Z": "minecraft:glowstone_dust", "I": HARDENED_GLASS, "X": SERVO, "Y": c("dusts", "cryotheum")}),
    ("augment_machine_speed_1", ours("augment_machine_speed_1"), [" N ", "NXN", "YNY"],
     {"N": c("ingots", "bronze"), "X": COIL_GOLD, "Y": REDSTONE}),
    ("augment_machine_speed_2", ours("augment_machine_speed_2"), ["ZIZ", "NXN", "YIY"],
     {"Z": REDSTONE, "N": c("ingots", "bronze"), "I": c("ingots", "gold"), "X": COIL_GOLD,
      "Y": c("dusts", "pyrotheum")}),
    ("augment_machine_extruder_boost_1", ours("augment_machine_extruder_boost_1"), [" N ", "NXN", "YNY"],
     {"N": c("ingots", "bronze"), "X": SERVO, "Y": "minecraft:cobblestone"}),
    ("augment_machine_extruder_boost_2", ours("augment_machine_extruder_boost_2"), ["ZIZ", "NXN", "YIY"],
     {"Z": "minecraft:cobblestone", "N": c("ingots", "bronze"), "I": c("ingots", "gold"), "X": SERVO,
      "Y": "minecraft:stone"}),
]
# No recipe written, the ingredient is unread (registry 'Ex field_...' UNSURE): augment_machine_speed_3 (Y),
# augment_machine_null (X), augment_machine_furnace_food (Y), augment_machine_extruder_boost_3 (Y).
# No recipe in the original: capacitor_creative, satchel_creative (secure recipe only), diagram_pattern,
# debugger, chiller (G unread), florb_magmatic (unread), miner (none).


def write(path, data):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(data, indent=2) + "\n", encoding="utf-8")


def copy_texture(src, dst):
    if dst.exists():
        return  # the mod's own art (art/gen/) stays
    if not src.exists():
        PROBLEMS.append(f"missing texture {src.relative_to(ROOT).as_posix()}")
        return
    dst.parent.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(src, dst)


def write_items():
    for i, s in SPECS.items():
        data = {"template": s["template"], "max_stack_size": s["stack"], "rarity": s["rarity"]}
        comps = {"minecraft:max_damage": s["dmg"], "minecraft:damage": 0} if s["dmg"] is not None else {}
        if s["glint"]:
            comps["minecraft:enchantment_glint_override"] = True
        if comps:
            data["components"] = comps
        write(DATA / NS / "horizon/item" / f"{i}.json", data)
        write(ASSETS / "items" / f"{i}.json", {"model": {"type": "minecraft:model", "model": f"{NS}:item/{i}"}})
        write(ASSETS / "models/item" / f"{i}.json", {"parent": "minecraft:item/generated",
                                                     "textures": {"layer0": f"{NS}:item/{i}"}})
        if s["tex"] is None:
            PROBLEMS.append(f"no texture for item {i}")
        else:
            copy_texture(s["tex"], ASSETS / "textures/item" / f"{i}.png")


def write_recipes():
    for name, result, pattern, key in SHAPED:
        write(DATA / NS / "recipe" / f"{name}.json", {"type": "minecraft:crafting_shaped", "category": "misc",
                                                       "pattern": pattern, "key": key,
                                                       "result": {"id": result, "count": 1}})
    for name, result, ingredients, count in SHAPELESS:
        write(DATA / NS / "recipe" / f"{name}.json", {"type": "minecraft:crafting_shapeless", "category": "misc",
                                                       "ingredients": ingredients,
                                                       "result": {"id": result, "count": count}})


def write_menus():
    # The satchel's slot counts: CoFHProps.STORAGE_SIZE[meta + holding] for meta 0 (creative) to 4, holding 0 to 4.
    for n in (1, 9, 18, 27, 36, 45, 54, 63, 72):
        write(DATA / NS / f"horizon/menu/satchel_{n}.json", {"slots": n, "data_slots": 0})
    write(DATA / NS / "enchantment/holding.json", {
        "description": {"translate": "enchantment.thermal_rustpansion.holding"},
        "supported_items": "#thermal_rustpansion:satchels", "weight": 2, "max_level": 4,
        "min_cost": {"base": 1, "per_level_above_first": 10}, "max_cost": {"base": 16, "per_level_above_first": 10},
        "anvil_cost": 1, "slots": ["any"]})
    write(DATA / NS / "tags/item/satchels.json", {"values": [ours(f"satchel_{t}") for t in
          ("creative", "basic", "hardened", "reinforced", "resonant")]})


def write_tags():
    write(DATA / NS / "tags/item/rockwool.json", {"values": [ours(f"rockwool_{c_}") for c_ in ROCKWOOL]})
    write(DATA / "c/tags/item/tools/wrench.json", {"values": [ours("wrench"), ours("battle_wrench")]})


def check():
    for i in SPECS:
        if i not in NAMES:
            PROBLEMS.append(f"no name for {i}")
    for n in NAMES:
        if n not in SPECS:
            PROBLEMS.append(f"name without an item {n}")


def merge_names():
    """Adds this file's items to the shared language file and creative tab; gen_items.py rewrites both first."""
    path = ASSETS / "lang/en_us.json"
    lang = json.loads(path.read_text(encoding="utf-8"))
    lang |= {f"item.{NS}.{i}": n for i, n in NAMES.items()}
    lang["enchantment.thermal_rustpansion.holding"] = "Holding"
    write(path, dict(sorted(lang.items())))
    path = DATA / NS / "horizon/creative_tab" / f"{NS}.json"
    tab = json.loads(path.read_text(encoding="utf-8"))
    tab["items"] = list(dict.fromkeys(tab["items"] + [f"{NS}:{i}" for i in NAMES]))
    write(path, tab)


def main():
    merge_names()
    write_items()
    write_recipes()
    write_tags()
    write_menus()
    check()
    print(f"items {len(SPECS)}, recipes {len(SHAPED) + len(SHAPELESS)}, names {len(NAMES)}")
    print(f"problems {len(PROBLEMS)}")
    for p in PROBLEMS:
        print("  " + p)


if __name__ == "__main__":
    main()
