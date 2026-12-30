#!/usr/bin/env python3
"""Writes Thermal Rustpansion's equipment (9 metals x 13 pieces less copper's VANILLA_COPPER ones: sword, shovel, pickaxe, axe, hoe, shears, fishing
rod, sickle, bow, helmet, chestplate, legs, boots) under mods/thermal_rustpansion/content/: item JSON, item models and
items/ definitions, textures copied from assets/extracted, equipment assets with their armour layers, and shaped
recipes. Lang and the creative tab are not written here: NAMES maps each id to its English name for the merge.

    python mods/thermal_rustpansion/gen_equipment.py
"""
import json
import shutil
from pathlib import Path

MOD = Path(__file__).resolve().parent
ROOT = MOD.parents[1]
NS = "thermal_rustpansion"
CONTENT = MOD / "content"
DATA = CONTENT / "data"
ASSETS = CONTENT / "assets" / NS
TF = ROOT / "assets/extracted/thermalfoundation/textures"
PROBLEMS = []

# planning/mods/thermal_rustpansion.parts/registry.md, "Equipment" table, per metal: harvest level, tool uses, tool
# speed, attack damage, enchantability (tool and armour), armour durability multiplier, armour points [helmet,
# chestplate, legs, boots]. Bow arrow damage is 1 + attack damage / 8 (hooks/src/glue/bows.rs). Shears keep the
# vanilla tool component: the original's ItemShearsAdv does not override ItemShears' speeds, whatever the metal.
MATERIALS = {
    "copper": (1, 175, 4.0, 0.75, 6, 6, (1, 3, 3, 1)),
    "tin": (1, 200, 4.5, 1.0, 7, 8, (1, 4, 3, 1)),
    "silver": (2, 200, 6.0, 1.5, 20, 11, (2, 4, 4, 1)),
    "lead": (1, 150, 5.0, 1.0, 9, 15, (2, 5, 4, 3)),
    "nickel": (2, 300, 6.5, 2.5, 18, 15, (2, 5, 5, 2)),
    "electrum": (0, 100, 14.0, 0.5, 30, 8, (2, 4, 4, 2)),
    "invar": (2, 450, 7.0, 3.0, 16, 21, (2, 7, 5, 2)),
    "bronze": (2, 500, 6.0, 2.0, 15, 18, (3, 6, 6, 2)),
    "platinum": (4, 1700, 9.0, 4.0, 9, 40, (3, 8, 6, 3)),
}
# Harvest level -> the vanilla tier whose incorrect_for tag holds the blocks this tool cannot drop (rustyrails's steel
# tools use the same iron tag). Level 4 is above every vanilla tier, so it gets no tag.
TIER = {0: "wooden", 1: "stone", 2: "iron", 3: "diamond"}
# Armour knockback resistance per piece (lead: all four; platinum: helmet and boots 0.2, plate and legs 0.25) and
# movement speed (multiplied total) for the two metals that have it.
KNOCKBACK = {"lead": {p: 0.25 for p in ("helmet", "chestplate", "legs", "boots")},
             "platinum": {"helmet": 0.2, "chestplate": 0.25, "legs": 0.25, "boots": 0.2}}
MOVE_SPEED = {"lead": -0.15, "platinum": -0.08}
# What the 1.7.10 item class adds to the material's damage (ItemSword 4, ItemAxe 3, ItemPickaxe 2, ItemSpade 1; a hoe
# adds no damage at all). The sickle's 3 (CoFH ItemSickleAdv) is not confirmed: its source is not in the extracted tree.
ATTACK = {"sword": 4, "axe": 3, "sickle": 3, "pickaxe": 2, "shovel": 1}
MINEABLE = {"pickaxe": "pickaxe", "axe": "axe", "shovel": "shovel", "hoe": "hoe", "sickle": "hoe"}

# piece -> (texture name in items/tool/<metal>/<Metal><name>.png, vanilla template whose components we replace)
TOOLS = {
    "sword": ("Sword", "minecraft:iron_sword"), "shovel": ("Shovel", "minecraft:iron_shovel"),
    "pickaxe": ("Pickaxe", "minecraft:iron_pickaxe"), "axe": ("Axe", "minecraft:iron_axe"),
    "hoe": ("Hoe", "minecraft:iron_hoe"), "shears": ("Shears", "minecraft:shears"),
    "fishing_rod": ("FishingRod", "minecraft:fishing_rod"), "sickle": ("Sickle", "minecraft:iron_hoe"),
    "bow": ("Bow", "minecraft:bow"),
}
# piece -> (texture name in items/armor/<metal>/<Metal><name>.png, template, equipment slot, vanilla base durability).
# Vanilla 1.7.10 ItemArmor.maxDamageArray is {11, 16, 15, 13} (not read in the extracted tree); durability is base x multiplier.
ARMOUR = {
    "helmet": ("Helmet", "minecraft:iron_helmet", "head", 11),
    "chestplate": ("Chestplate", "minecraft:iron_chestplate", "chest", 16),
    "legs": ("Legs", "minecraft:iron_leggings", "legs", 15),
    "boots": ("Boots", "minecraft:iron_boots", "feet", 13),
}
# Shaped recipes from Equipment#postInitv. I = the metal's ingot tag, S = stick, # = string.
RECIPES = {
    "helmet": ["III", "I I"], "chestplate": ["I I", "III", "III"], "legs": ["III", "I I", "I I"],
    "boots": ["I I", "I I"], "sword": ["I", "I", "S"], "shovel": ["I", "S", "S"],
    "pickaxe": ["III", " S ", " S "], "axe": ["II", "IS", " S"], "hoe": ["II", " S", " S"],
    "shears": [" I", "I "], "fishing_rod": ["  I", " I#", "S #"], "sickle": [" I ", "  I", "SI "],
    "bow": [" I#", "S #", " I#"],
}
PIECE_NAMES = {"sword": "Sword", "shovel": "Shovel", "pickaxe": "Pickaxe", "axe": "Axe", "hoe": "Hoe",
               "shears": "Shears", "fishing_rod": "Fishing Rod", "sickle": "Sickle", "bow": "Bow",
               "helmet": "Helmet", "chestplate": "Chestplate", "legs": "Legs", "boots": "Boots"}
# Minecraft 26.4.1 has these copper pieces itself, on the same grids: they are its own, as the copper ingot is.
VANILLA_COPPER = {"helmet", "chestplate", "legs", "boots", "sword", "shovel", "pickaxe", "axe", "hoe"}
NAMES = {f"{m}_{p}": f"{m.title()} {n}" for m in MATERIALS for p, n in PIECE_NAMES.items()
         if m != "copper" or p not in VANILLA_COPPER}


def write(path, data):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(data, indent=2) + "\n", encoding="utf-8")


def copy(src, dst):
    if dst.exists():
        return  # the mod's own art (art/gen/) stays
    if not src.exists():
        PROBLEMS.append(f"missing texture {src.relative_to(ROOT).as_posix()}")
        return
    dst.parent.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(src, dst)


def model_ref(name):
    return {"type": "minecraft:model", "model": f"{NS}:item/{name}"}


def tool_rules(piece, harvest, speed):
    if piece == "sword":
        return [{"blocks": "#minecraft:sword_efficient", "speed": speed, "correct_for_drops": False}]
    if piece not in MINEABLE:
        return None
    rules = []
    if harvest in TIER:
        rules.append({"blocks": f"#minecraft:incorrect_for_{TIER[harvest]}_tool", "correct_for_drops": False})
    rules.append({"blocks": f"#minecraft:mineable/{MINEABLE[piece]}", "correct_for_drops": True, "speed": speed})
    return rules


def armour_modifiers(m, piece, slot, points):
    uid = f"{NS}:{m}_{piece}"
    mods = [{"type": "minecraft:armor", "id": uid, "amount": points, "operation": "add_value", "slot": slot}]
    if m in KNOCKBACK:
        mods.append({"type": "minecraft:knockback_resistance", "id": f"{uid}_knockback",
                     "amount": KNOCKBACK[m][piece], "operation": "add_value", "slot": slot})
        mods.append({"type": "minecraft:movement_speed", "id": f"{uid}_speed", "amount": MOVE_SPEED[m],
                     "operation": "add_multiplied_total", "slot": slot})
    return mods


def item_model_def(item, piece):
    base = model_ref(item)
    if piece == "bow":
        pull = {"type": "minecraft:range_dispatch", "property": "minecraft:use_duration", "scale": 0.05,
                "entries": [{"threshold": 0.65, "model": model_ref(f"{item}_pulling_1")},
                            {"threshold": 0.9, "model": model_ref(f"{item}_pulling_2")}],
                "fallback": model_ref(f"{item}_pulling_0")}
        return {"model": {"type": "minecraft:condition", "property": "minecraft:using_item",
                          "on_false": base, "on_true": pull}}
    if piece == "fishing_rod":
        return {"model": {"type": "minecraft:condition", "property": "minecraft:fishing_rod/cast",
                          "on_false": base, "on_true": model_ref(f"{item}_cast")}}
    return {"model": base}


def write_model(item, parent, texture=None):
    texture = texture or item
    write(ASSETS / "models/item" / f"{item}.json", {"parent": parent, "textures": {"layer0": f"{NS}:item/{texture}"}})


def write_items():
    for m, (harvest, uses, speed, damage, ench, mult, points) in MATERIALS.items():
        metal = m.title()
        for piece in list(TOOLS) + list(ARMOUR):
            item = f"{m}_{piece}"
            if item not in NAMES:
                continue
            comps = {"minecraft:enchantable": {"value": ench},
                     "minecraft:repairable": {"items": f"#c:ingots/{m}"}}
            if piece in ARMOUR:
                tex, template, slot, base = ARMOUR[piece]
                comps["minecraft:max_damage"] = base * mult
                comps["minecraft:equippable"] = {"slot": slot, "asset_id": f"{NS}:{m}",
                                                 "equip_sound": "minecraft:item.armor.equip_generic"}
                comps["minecraft:attribute_modifiers"] = armour_modifiers(m, piece, slot, points[list(ARMOUR).index(piece)])
                copy(TF / "items/armor" / m / f"{metal}{tex}.png", ASSETS / "textures/item" / f"{item}.png")
                write_model(item, "minecraft:item/generated")
            else:
                tex, template = TOOLS[piece]
                comps["minecraft:max_damage"] = uses
                rules = tool_rules(piece, harvest, speed)
                if rules:
                    comps["minecraft:tool"] = {"rules": rules}
                if piece in ATTACK:
                    comps["minecraft:attribute_modifiers"] = [{"type": "minecraft:attack_damage", "id": "minecraft:base_attack_damage",
                                                               "amount": ATTACK[piece] + damage, "operation": "add_value",
                                                               "slot": "mainhand"}]
                elif piece == "hoe":
                    comps["minecraft:attribute_modifiers"] = []
                parent = "minecraft:item/generated" if piece in ("shears", "bow") else "minecraft:item/handheld"
                copy(TF / "items/tool" / m / f"{metal}{tex}_Uncast.png" if piece == "fishing_rod"
                     else TF / "items/tool" / m / f"{metal}{tex}.png", ASSETS / "textures/item" / f"{item}.png")
                write_model(item, parent)
                if piece == "bow":
                    for i in range(3):
                        copy(TF / "items/tool" / m / f"{metal}Bow_{i}.png",
                             ASSETS / "textures/item" / f"{item}_pulling_{i}.png")
                        write_model(f"{item}_pulling_{i}", "minecraft:item/generated")
                if piece == "fishing_rod":
                    copy(TF / "items/tool" / m / f"{metal}FishingRod_Cast.png",
                         ASSETS / "textures/item" / f"{item}_cast.png")
                    write_model(f"{item}_cast", "minecraft:item/handheld")
            comps["minecraft:damage"] = 0
            data = {"template": template, "max_stack_size": 1, "rarity": "common", "components": comps}
            write(DATA / NS / "horizon/item" / f"{item}.json", data)
            write(ASSETS / "items" / f"{item}.json", item_model_def(item, piece))


def write_equipment():
    for m in MATERIALS:
        if f"{m}_helmet" not in NAMES:
            continue
        write(ASSETS / "equipment" / f"{m}.json", {"layers": {
            "humanoid": [{"texture": f"{NS}:{m}"}], "humanoid_leggings": [{"texture": f"{NS}:{m}"}]}})
        copy(TF / "armor" / f"{m.title()}_1.png", ASSETS / "textures/entity/equipment/humanoid" / f"{m}.png")
        copy(TF / "armor" / f"{m.title()}_2.png", ASSETS / "textures/entity/equipment/humanoid_leggings" / f"{m}.png")


def write_recipes():
    for m in MATERIALS:
        key_all = {"I": f"#c:ingots/{m}", "S": "minecraft:stick", "#": "minecraft:string"}
        for piece, rows in RECIPES.items():
            if f"{m}_{piece}" not in NAMES:
                continue
            used = {c for r in rows for c in r} - {" "}
            write(DATA / NS / "recipe" / f"{m}_{piece}.json", {
                "type": "minecraft:crafting_shaped", "category": "misc", "pattern": rows,
                "key": {k: v for k, v in key_all.items() if k in used},
                "result": {"id": f"{NS}:{m}_{piece}", "count": 1}})


def merge_names():
    """Adds this file's items to the shared language file and creative tab; gen_items.py rewrites both first."""
    path = ASSETS / "lang/en_us.json"
    lang = json.loads(path.read_text(encoding="utf-8"))
    lang |= {f"item.{NS}.{i}": n for i, n in NAMES.items()}
    write(path, dict(sorted(lang.items())))
    path = DATA / NS / "horizon/creative_tab" / f"{NS}.json"
    tab = json.loads(path.read_text(encoding="utf-8"))
    tab["items"] = list(dict.fromkeys(tab["items"] + [f"{NS}:{i}" for i in NAMES]))
    write(path, tab)


def main():
    merge_names()
    write_items()
    write_equipment()
    write_recipes()
    print(f"metals {len(MATERIALS)}, items {len(NAMES)}, names {len(NAMES)}")
    print(f"problems {len(PROBLEMS)}")
    for p in PROBLEMS:
        print("  " + p)


if __name__ == "__main__":
    main()
