"""Twilight Forust item content: item definitions, models, item tags and lang. Rerun after any change: python mods/twilight_forust/gen_items.py"""

import json
from pathlib import Path

MOD = "twilight_forust"
ROOT = Path(__file__).resolve().parents[2]
CONTENT = ROOT / "mods" / MOD / "content"
DATA, ASSETS = CONTENT / "data" / MOD, CONTENT / "assets" / MOD
WHITE = 16777215
ARMOUR = {
    "ironwood": (20, (2, 7, 5, 2), 15, "ironwood_ingot"),
    "fiery": (25, (4, 9, 7, 4), 10, "fiery_ingot"),
    "steeleaf": (10, (3, 8, 6, 3), 9, "steeleaf"),
    "naga": (21, (2, 7, 6, 3), 15, "naga_scale"),
}
SLOT_MULT = {"helm": 11, "chest": 16, "legs": 15, "boots": 13}
SLOT_ATTR = {"helm": "head", "chest": "chest", "legs": "legs", "boots": "feet"}
SLOT_IDX = {"helm": 0, "chest": 1, "legs": 2, "boots": 3}
ARMOUR_ENCH = {
    "ironwood": {"minecraft:protection": 1},
    "fiery": {"minecraft:fire_protection": 2},
    "steeleaf": {"minecraft:protection": 2},
    "naga": {"minecraft:protection": 3, "minecraft:fire_protection": 3},
}
TOOLMAT = {
    "ironwood": (2, 512, 6.5, 2, 25, "ironwood_ingot"),
    "fiery": (4, 1024, 9.0, 4, 10, "fiery_ingot"),
    "steeleaf": (3, 131, 8.0, 3, 9, "steeleaf"),
    "diamond": (3, 1561, 8.0, 3, 10, "minecraft:diamond"),
}
TOOL_TEMPLATE = {"sword": "iron_sword", "pickaxe": "iron_pickaxe", "axe": "iron_axe", "shovel": "iron_shovel", "hoe": "iron_hoe"}
TOOL_BASE = {"sword": 4.0, "pickaxe": 2.0, "axe": 3.0, "shovel": 1.5}
MINE_KIND = {"pickaxe": "pickaxe", "axe": "axe", "shovel": "shovel", "hoe": "hoe"}
TIERS = {1: "stone", 2: "iron", 3: "diamond"}
TOOLS = [
    ("ironwood_sword", "Ironwood Sword", "sword", "ironwood", {"minecraft:knockback": 1}, None),
    ("ironwood_shovel", "Ironwood Shovel", "shovel", "ironwood", {"minecraft:unbreaking": 1}, None),
    ("ironwood_pick", "Ironwood Pick", "pickaxe", "ironwood", {"minecraft:efficiency": 1}, None),
    ("ironwood_axe", "Ironwood Axe", "axe", "ironwood", {"minecraft:fortune": 1}, None),
    ("ironwood_hoe", "Ironwood Hoe", "hoe", "ironwood", None, None),
    ("fiery_sword", "Fiery Sword", "sword", "fiery", {"minecraft:fire_aspect": 2}, None),
    ("fiery_pick", "Fiery Pick", "pickaxe", "fiery", None, None),
    ("steeleaf_sword", "Steeleaf Sword", "sword", "steeleaf", {"minecraft:looting": 2}, None),
    ("steeleaf_shovel", "Steeleaf Shovel", "shovel", "steeleaf", {"minecraft:efficiency": 2}, None),
    ("steeleaf_pick", "Steeleaf Pick", "pickaxe", "steeleaf", {"minecraft:fortune": 2}, None),
    ("steeleaf_axe", "Steeleaf Axe", "axe", "steeleaf", {"minecraft:efficiency": 2}, None),
    ("steeleaf_hoe", "Steeleaf Hoe", "hoe", "steeleaf", None, None),
    ("minotaur_axe", "Minotaur Axe", "axe", "diamond", None, 7.0),
    ("mazebreaker_pick", "Mazebreaker", "pickaxe", "diamond", None, None),
]
FOOD = [
    ("venison_raw", "Raw Venison", "beef", 3, 0.3, 64, None),
    ("venison_steak", "Venison Steak", "cooked_beef", 8, 0.8, 64, None),
    ("hydra_chop", "Hydra Chop", "cooked_porkchop", 18, 2.0, 64, ("regeneration", 100, 1.0)),
    ("meef_raw", "Raw Meef", "porkchop", 2, 0.3, 64, None),
    ("meef_steak", "Meef Steak", "cooked_porkchop", 6, 0.6, 64, None),
    ("meef_stroganoff", "Meef Stroganoff", "mushroom_stew", 8, 0.6, 64, None),
    ("maze_wafer", "Maze Wafer", "bread", 4, 0.6, 64, None),
]
PLAIN = [
    ("naga_scale", "Naga Scale", "leather", 64, "common", None, False, None),
    ("ravens_feather", "Raven's Feather", "feather", 64, "common", None, False, None),
    ("torchberries", "Torchberries", "sweet_berries", 64, "common", None, False, None),
    ("liveroot", "Liveroot", "stick", 64, "common", None, False, None),
    ("fiery_blood", "Fiery Blood", "redstone", 64, "rare", None, False, None),
    ("borer_essence", "Borer Essence", "glowstone_dust", 64, "common", None, False, None),
    ("carminite", "Carminite", "redstone", 64, "rare", None, False, None),
    ("transformation_powder", "Transformation Powder", "sugar", 64, "rare", None, False, None),
    ("nagastone_body", "Nagastone Body", "stick", 64, "common", None, False, None),
    ("ironwood_raw", "Raw Ironwood Materials", "raw_iron", 64, "common", None, False, None),
    ("ironwood_ingot", "Ironwood Ingot", "iron_ingot", 64, "common", None, False, None),
    ("fiery_ingot", "Fiery Ingot", "gold_ingot", 64, "rare", None, False, None),
    ("steeleaf", "Steeleaf", "iron_ingot", 64, "common", None, False, None),
    ("magic_map", "Magic Map", "filled_map", 1, "common", None, False, None),
    ("maze_map", "Maze Map", "filled_map", 1, "common", None, False, None),
    ("maze_ore_map", "Maze/Ore Map", "filled_map", 1, "common", None, False, None),
    ("blank_magic_map", "Blank Magic Map", "map", 64, "common", None, False, None),
    ("blank_maze_map", "Blank Maze Map", "map", 64, "common", None, False, None),
    ("blank_maze_ore_map", "Blank Maze/Ore Map", "map", 64, "common", None, False, None),
    ("magic_map_focus", "Magic Map Focus", "ender_eye", 64, "common", None, False, None),
    ("maze_map_focus", "Maze Map Focus", "ender_eye", 64, "common", None, False, None),
    ("ore_meter", "Ore Meter [WIP]", "compass", 1, "common", None, True, None),
    ("ore_magnet", "Ore Magnet", "shears", 1, "common", 12, False, None),
    ("crumble_horn", "Crumble Horn", "goat_horn", 1, "common", 1024, False, None),
    ("peacock_feather_fan", "Peacock Feather Fan", "feather", 1, "common", 1024, False, None),
    ("moonworm_queen", "Moonworm Queen", "firework_star", 1, "common", 256, False, None),
    ("scepter_twilight", "Scepter of Twilight", "stick", 1, "common", 99, False, None),
    ("scepter_life_draining", "Scepter of Life Draining", "stick", 1, "common", 99, False, None),
    ("zombie_scepter", "Zombie Scepter", "stick", 1, "common", 9, False, None),
    ("charm_of_life_1", "Charm of Life I", "emerald", 64, "common", None, False, None),
    ("charm_of_life_2", "Charm of Life II", "emerald", 64, "common", None, False, None),
    ("charm_of_keeping_1", "Charm of Keeping I", "emerald", 64, "common", None, False, None),
    ("charm_of_keeping_2", "Charm of Keeping II", "emerald", 64, "common", None, False, None),
    ("charm_of_keeping_3", "Charm of Keeping III", "emerald", 64, "common", None, False, None),
    ("tower_key", "Tower Key", "tripwire_hook", 64, "common", None, False, None),
]
ITEMS, LANG, TAGS = [], {}, {}


def full(name):
    return name if ":" in name else f"{MOD}:{name}"


def write(path, data):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(data, indent=2, ensure_ascii=False) + "\n", encoding="utf-8", newline="\n")


def tag(path, *ids):
    TAGS.setdefault(path, set()).update(full(i) for i in ids)


def write_tags():
    for path, ids in TAGS.items():
        file = CONTENT / "data" / f"{path}.json"
        data = json.loads(file.read_text(encoding="utf-8")) if file.exists() else {"replace": False}
        data["values"] = sorted({*data.get("values", []), *ids})
        write(file, data)


def item(name, shown, template, stack, rarity, comp, parent="item/generated"):
    ITEMS.append(name)
    data = {"template": f"minecraft:{template}", "max_stack_size": stack, "rarity": rarity}
    if comp:
        data["components"] = {k: v for k, v in comp.items() if v is not None}
        if "minecraft:max_damage" in data["components"]:
            data["components"].setdefault("minecraft:damage", 0)
    write(DATA / f"horizon/item/{name}.json", data)
    write(ASSETS / f"models/item/{name}.json", {"parent": f"minecraft:{parent}", "textures": {"layer0": f"{MOD}:item/{name}"}})
    write(ASSETS / f"items/{name}.json", {"model": {"type": "minecraft:model", "model": f"{MOD}:item/{name}"}})
    LANG[f"item.{MOD}.{name}"] = shown


def enchants(levels):
    return levels or None


def armour(name, shown, slot, mat):
    base, points, ench, repair = ARMOUR[mat]
    comp = {
        "minecraft:max_damage": base * SLOT_MULT[slot],
        "minecraft:attribute_modifiers": [{"type": "minecraft:armor", "id": f"{MOD}:{name}", "amount": points[SLOT_IDX[slot]],
                                           "operation": "add_value", "slot": SLOT_ATTR[slot]}],
        "minecraft:enchantable": {"value": ench},
        "minecraft:repairable": {"items": full(repair)},
        "minecraft:enchantments": enchants(ARMOUR_ENCH[mat]),
        "minecraft:equippable": {"slot": SLOT_ATTR[slot], "asset_id": f"{MOD}:{mat}", "equip_sound": "minecraft:item.armor.equip_generic"},
    }
    item(name, shown, "iron_ingot", 1, "common", comp)
    tag(f"minecraft/tags/item/{ {'helm': 'head_armor', 'chest': 'chest_armor', 'legs': 'leg_armor', 'boots': 'foot_armor'}[slot] }", name)


def tool(name, shown, kind, mat, ench, attack):
    harvest, uses, speed, dmg, enchantability, repair = TOOLMAT[mat]
    if kind == "sword":
        rules = [{"blocks": "minecraft:cobweb", "speed": 15.0, "correct_for_drops": True},
                 {"blocks": "#minecraft:sword_instantly_mines", "speed": 3.4028235e38, "correct_for_drops": True},
                 {"blocks": "#minecraft:sword_efficient", "speed": 1.5, "correct_for_drops": False}]
        speed_amount = -2.4
    else:
        rules = [{"blocks": f"#minecraft:incorrect_for_{TIERS[harvest]}_tool", "correct_for_drops": False}] if harvest < 3 else []
        rules.append({"blocks": f"#minecraft:mineable/{MINE_KIND[kind]}", "speed": speed, "correct_for_drops": True})
        speed_amount = {"pickaxe": -2.8, "shovel": -3.0, "axe": -3.1 if harvest == 2 else -3.0}.get(kind, -1.0 if harvest == 2 else 0.0)
    comp = {
        "minecraft:max_damage": uses,
        "minecraft:enchantable": {"value": enchantability},
        "minecraft:repairable": {"items": full(repair)},
        "minecraft:enchantments": enchants(ench),
        "minecraft:attribute_modifiers": [
            {"type": "minecraft:attack_damage", "id": f"{MOD}:{name}",
             "amount": -1.0 if kind == "hoe" else (attack if attack is not None else TOOL_BASE[kind] + dmg) - 1,
             "operation": "add_value", "slot": "mainhand"},
            {"type": "minecraft:attack_speed", "id": f"{MOD}:{name}", "amount": speed_amount,
             "operation": "add_value", "slot": "mainhand"},
        ],
        "minecraft:tool": {"default_mining_speed": 1.0, "damage_per_block": 1, "rules": rules},
    }
    template = {"minotaur_axe": "diamond_axe", "mazebreaker_pick": "diamond_pickaxe"}.get(name, TOOL_TEMPLATE[kind])
    item(name, shown, template, 1, "common", comp, parent="item/handheld")
    tag(f"minecraft/tags/item/{kind}s", name)


def food(name, shown, template, nutrition, sat, stack, effect):
    consumable = {"consume_seconds": 1.6, "animation": "eat", "has_consume_particles": True}
    if effect:
        consumable["on_consume_effects"] = [{"type": "minecraft:apply_effects", "effects": [
            {"id": f"minecraft:{effect[0]}", "amplifier": 0, "duration": effect[1]}], "probability": effect[2]}]
    comp = {"minecraft:food": {"nutrition": nutrition, "saturation": round(nutrition * sat * 2, 2)},
            "minecraft:consumable": consumable}
    item(name, shown, template, stack, "common", comp)


def plain(name, shown, template, stack, rarity, dur, unbreakable, ench):
    comp = {}
    if dur:
        comp["minecraft:max_damage"] = dur
    if unbreakable:
        comp["minecraft:unbreakable"] = {}
    item(name, shown, template, stack, rarity, comp or None)


UNOBTAINABLE = {"hydra_mortar", "lich_bolt", "lich_bomb", "nature_bolt", "tome_bolt"}


def creative_tab():
    ids = []
    for folder in ("item", "block"):
        for file in sorted((DATA / "horizon" / folder).glob("*.json")):
            data = json.loads(file.read_text(encoding="utf-8"))
            if file.stem in UNOBTAINABLE or data.get("item") is False:
                continue
            ids.append(f"{MOD}:{file.stem}")
    LANG[f"itemGroup.{MOD}.{MOD}"] = "Twilight Forust"
    write(DATA / "horizon/creative_tab/twilight_forust.json",
          {"title": f"itemGroup.{MOD}.{MOD}", "icon": f"{MOD}:nagastone_head", "items": sorted(set(ids))})


def main():
    for name, shown, mat in (("naga_scale_tunic", "Naga Scale Tunic", "chest"), ("naga_scale_leggings", "Naga Scale Leggings", "legs")):
        armour(name, shown, mat, "naga")
    for mat, label in (("ironwood", "Ironwood"), ("fiery", "Fiery"), ("steeleaf", "Steeleaf")):
        for slot, part in (("helm", "Helm"), ("chest", "Plate"), ("legs", "Legs"), ("boots", "Boots")):
            armour(f"{mat}_{ {'helm': 'helm', 'chest': 'plate', 'legs': 'legs', 'boots': 'boots'}[slot] }", f"{label} {part}", slot, mat)
    for name, shown, kind, mat, ench, attack in TOOLS:
        tool(name, shown, kind, mat, ench, attack)
    for name, shown, template, nutrition, sat, stack, effect in FOOD:
        food(name, shown, template, nutrition, sat, stack, effect)
    for row in PLAIN:
        plain(*row)
    for mat in ARMOUR:
        write(ASSETS / f"equipment/{mat}.json", {"layers": {"humanoid": [{"texture": f"{MOD}:{mat}"}], "humanoid_leggings": [{"texture": f"{MOD}:{mat}"}]}})
    tag("c/tags/item/ingots", "ironwood_ingot", "fiery_ingot", "steeleaf")
    tag("c/tags/item/raw_materials", "ironwood_raw")
    creative_tab()
    write(CONTENT.parent / "lang/items.part.json", dict(sorted(LANG.items())))
    write_tags()
    print(f"items {len(ITEMS)}")


for _name in ("hydra_mortar", "lich_bolt", "lich_bomb", "nature_bolt"):
    write(ASSETS / f"models/item/{_name}.json", {"parent": "minecraft:item/generated", "textures": {"layer0": "minecraft:item/snowball"}})
    write(ASSETS / f"items/{_name}.json", {"model": {"type": "minecraft:model", "model": f"{MOD}:item/{_name}"}})
write(ASSETS / "models/item/tome_bolt.json", {"parent": "minecraft:item/generated", "textures": {"layer0": "minecraft:item/paper"}})
write(ASSETS / "items/tome_bolt.json", {"model": {"type": "minecraft:model", "model": f"{MOD}:item/tome_bolt"}})


if __name__ == "__main__":
    main()
