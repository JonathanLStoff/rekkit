"""Twilight Forust creature content: entity types, spawn eggs, loot tables and the creature lang part.
Rerun after any change: python mods/twilight_forust/gen_creatures.py
Numbers: planning/mods/twilight_forust.partN.md job 1; 'default' marks values not read in the source."""

import json
from pathlib import Path

MOD = "twilight_forust"
ROOT = Path(__file__).resolve().parents[2]
CONTENT = ROOT / "mods" / MOD / "content"
DATA = CONTENT / "data" / MOD
LANG = CONTENT.parent / "lang" / "creatures.part.json"
ASSETS = CONTENT / "assets" / MOD

FLESH = "minecraft:rotten_flesh"
BONE = "minecraft:bone"
STRING = "minecraft:string"
WHEAT = "minecraft:wheat"
GOLD = "minecraft:gold_nugget"
FEATHER = "minecraft:feather"
LEATHER = "minecraft:leather"
PORK = "minecraft:porkchop"
BEEF = "minecraft:beef"
VENISON = "twilight_forust:venison_raw"
TORCHBERRIES = "twilight_forust:torchberries"
MUTTON = "minecraft:mutton"
RABBIT = "minecraft:rabbit"
SPIDER_EYE = "minecraft:spider_eye"
GUNPOWDER = "minecraft:gunpowder"
ARROW = "minecraft:arrow"
GHAST_TEAR = "minecraft:ghast_tear"
COD = "minecraft:cod"
APPLE = "minecraft:apple"
WOOL = "minecraft:white_wool"
SLIME_BALL = "minecraft:slime_ball"
BLAZE_POWDER = "minecraft:blaze_powder"
IRON = "minecraft:iron_ingot"
MAZE_MAP_FOCUS = f"{MOD}:maze_map_focus"
SCEPTERS = [f"{MOD}:scepter_twilight", f"{MOD}:scepter_life_draining", f"{MOD}:zombie_scepter"]

ROWS = [
    {"name": "bighorn", "label": "Bighorn", "template": "minecraft:wolf", "w": 0.9, "h": 1.3, "hp": 8.0, "atk": 0.0, "speed": 0.23,
     "loot": [(WOOL, 1, 2), (MUTTON, 1, 2)]},
    {"name": "boar", "label": "Boar", "template": "minecraft:wolf", "w": 0.9, "h": 0.9, "hp": 10.0, "atk": 2.0, "speed": 0.25,
     "loot": [(PORK, 1, 3)]},
    {"name": "deer", "label": "Deer", "template": "minecraft:wolf", "w": 0.7, "h": 2.3, "hp": 10.0, "atk": 0.0, "speed": 0.2,
     "loot": [(VENISON, 1, 3), (LEATHER, 0, 2)]},
    {"name": "tiny_bird", "label": "Tiny Bird", "template": "minecraft:parrot", "w": 0.3, "h": 0.7, "hp": 1.0, "atk": 0.0, "speed": 0.18,
     "loot": [(FEATHER, 0, 1)]},
    {"name": "raven", "label": "Raven", "template": "minecraft:parrot", "w": 0.3, "h": 0.7, "hp": 10.0, "atk": 0.0, "speed": 0.25,
     "loot": [(FEATHER, 0, 2)]},
    {"name": "penguin", "label": "Penguin", "template": "minecraft:parrot", "w": 0.4, "h": 0.7, "hp": 10.0, "atk": 0.0, "speed": 0.2,
     "loot": [(FEATHER, 1, 2), (COD, 0, 1)]},
    {"name": "squirrel", "label": "Squirrel", "template": "minecraft:wolf", "w": 0.3, "h": 0.7, "hp": 1.0, "atk": 0.0, "speed": 0.38,
     "loot": [(APPLE, 0, 1)]},
    {"name": "bunny", "label": "Bunny", "template": "minecraft:wolf", "w": 0.3, "h": 0.7, "hp": 1.0, "atk": 0.0, "speed": 0.25,
     "loot": [(RABBIT, 1, 1)]},
    {"name": "redcap", "label": "Redcap", "template": "minecraft:zombie", "w": 0.9, "h": 1.4, "hp": 20.0, "atk": 4.0, "speed": 0.28,
     "loot": [(FLESH, 0, 2)]},
    {"name": "redcap_sapper", "label": "Redcap Sapper", "template": "minecraft:zombie", "w": 0.6, "h": 1.95, "hp": 30.0, "atk": 6.0, "speed": 0.28,
     "loot": [(GUNPOWDER, 0, 2)]},
    {"name": "kobold", "label": "Kobold", "template": "minecraft:zombie", "w": 0.8, "h": 1.1, "hp": 13.0, "atk": 3.0, "speed": 0.28,
     "loot": [(WHEAT, 1, 2), (GOLD, 1, 1, 0.5)]},
    {"name": "hostile_wolf", "label": "Hostile Wolf", "template": "minecraft:wolf", "w": 0.6, "h": 0.85, "hp": 8.0, "atk": 4.0, "speed": 0.3,
     "loot": [(BONE, 0, 2)]},
    {"name": "mist_wolf", "label": "Mist Wolf", "template": "minecraft:wolf", "w": 1.4, "h": 1.9, "hp": 30.0, "atk": 6.0, "speed": 0.3,
     "loot": [(BONE, 0, 2)]},
    {"name": "hedge_spider", "label": "Hedge Spider", "template": "minecraft:spider", "w": 1.4, "h": 0.9, "hp": 16.0, "atk": 2.0, "speed": 0.3,
     "loot": [(STRING, 0, 2), (SPIDER_EYE, 0, 1)]},
    {"name": "swarm_spider", "label": "Swarm Spider", "template": "minecraft:cave_spider", "w": 0.8, "h": 0.4, "hp": 3.0, "atk": 2.0, "speed": 0.3,
     "loot": [(STRING, 0, 1)]},
    {"name": "king_spider", "label": "King Spider", "template": "minecraft:spider", "w": 1.6, "h": 1.6, "hp": 30.0, "atk": 6.0, "speed": 0.35,
     "loot": [(STRING, 1, 3), (SPIDER_EYE, 0, 2)]},
    {"name": "mosquito_swarm", "label": "Mosquito Swarm", "template": "minecraft:parrot", "w": 0.7, "h": 1.9, "hp": 12.0, "atk": 1.0, "speed": 0.23,
     "loot": []},
    {"name": "skeleton_druid", "label": "Skeleton Druid", "template": "minecraft:skeleton", "w": 0.6, "h": 1.99, "hp": 20.0, "atk": 0.0, "speed": 0.25,
     "loot": [(BONE, 0, 2), (ARROW, 0, 2), (TORCHBERRIES, 0, 2)]},
    {"name": "wraith", "label": "Wraith", "template": "minecraft:skeleton", "w": 0.6, "h": 1.99, "hp": 20.0, "atk": 5.0, "speed": 0.5,
     "loot": [(GHAST_TEAR, 0, 1), (BONE, 0, 2)]},
    {"name": "minotaur", "label": "Minotaur", "template": "minecraft:zombie", "w": 1.2, "h": 2.2, "hp": 30.0, "atk": 7.0, "speed": 0.25,
     "loot": [(BEEF, 1, 2)]},
    {"name": "naga", "label": "Naga", "template": "minecraft:zombie", "w": 1.75, "h": 3.0, "hp": 200.0, "atk": 6.0, "speed": 0.6,
     "loot": [(f"{MOD}:naga_scale", 6, 11)]},
    {"name": "naga_segment", "label": "Naga Segment", "template": "minecraft:zombie", "w": 1.75, "h": 1.95, "hp": 20.0, "atk": 2.0, "speed": 0.6,
     "loot": []},
    {"name": "maze_slime", "label": "Maze Slime", "template": "minecraft:slime", "w": 1.0, "h": 1.0, "hp": 16.0, "atk": 5.0, "speed": 0.2,
     "loot": [(SLIME_BALL, 0, 2)]},
    {"name": "slime_beetle", "label": "Slime Beetle", "template": "minecraft:spider", "w": 0.9, "h": 1.75, "hp": 20.0, "atk": 4.0, "speed": 0.23,
     "loot": [(SLIME_BALL, 0, 2)]},
    {"name": "fire_beetle", "label": "Fire Beetle", "template": "minecraft:spider", "w": 1.1, "h": 0.75, "hp": 20.0, "atk": 2.0, "speed": 0.23,
     "loot": [(BLAZE_POWDER, 0, 2)]},
    {"name": "pinch_beetle", "label": "Pinch Beetle", "template": "minecraft:spider", "w": 1.2, "h": 1.1, "hp": 20.0, "atk": 3.0, "speed": 0.23,
     "loot": [(STRING, 0, 2)]},
    {"name": "tower_golem", "label": "Tower Golem", "template": "minecraft:zombie", "w": 1.6, "h": 2.8, "hp": 40.0, "atk": 9.0, "speed": 0.25,
     "loot": [(IRON, 0, 2), (IRON, 3, 5)]},
    {"name": "towerwood_borer", "label": "Towerwood Borer", "template": "minecraft:silverfish", "w": 0.3, "h": 0.7, "hp": 15.0, "atk": 5.0, "speed": 0.27,
     "loot": []},
    {"name": "tower_broodling", "label": "Tower Broodling", "template": "minecraft:cave_spider", "w": 0.8, "h": 0.4, "hp": 3.0, "atk": 2.0, "speed": 0.3,
     "loot": [(STRING, 0, 1)]},
    {"name": "mobile_firefly", "label": "Mobile Firefly", "template": "minecraft:parrot", "w": 0.5, "h": 0.5, "hp": 6.0, "atk": 0.0, "speed": 0.1,
     "loot": []},
    {"name": "death_tome", "label": "Death Tome", "template": "minecraft:parrot", "w": 0.6, "h": 0.6, "hp": 20.0, "atk": 0.0, "speed": 0.25,
     "loot": [("minecraft:enchanted_book", 0, 1)]},
    {"name": "boggard", "label": "Boggard", "template": "minecraft:zombie", "w": 0.8, "h": 1.1, "hp": 14.0, "atk": 5.0, "speed": 0.28,
     "loot": [(MAZE_MAP_FOCUS, 0, 1)]},
    {"name": "loyal_zombie", "label": "Loyal Zombie", "template": "minecraft:zombie", "w": 0.6, "h": 1.8, "hp": 40.0, "atk": 7.0, "speed": 0.3,
     "loot": [(FLESH, 0, 2)]},
    {"name": "lich","label": "Twilight Lich", "template": "minecraft:zombie", "w": 1.1, "h": 2.5, "hp": 100.0, "atk": 6.0, "speed": 0.3,
     "loot": [("minecraft:ender_pearl", 1, 4), (BONE, 5, 9), (GOLD, 2, 4), (SCEPTERS, 1, 1)]},
    {"name": "lich_minion", "label": "Lich Minion", "template": "minecraft:zombie", "w": 0.6, "h": 1.95, "hp": 20.0, "atk": 4.0, "speed": 0.3,
     "loot": []},
    {"name": "lich_bolt", "label": "Lich Bolt", "template": "minecraft:snowball", "w": 0.3, "h": 0.3, "hp": 1.0, "atk": 0.0, "speed": 0.0,
     "loot": []},
    {"name": "lich_bomb", "label": "Lich Bomb", "template": "minecraft:snowball", "w": 0.5, "h": 0.5, "hp": 1.0, "atk": 0.0, "speed": 0.0,
     "loot": []},
    {"name": "tower_boss", "label": "Ur-Ghast", "template": "minecraft:ghast", "w": 16.0, "h": 24.0, "hp": 30.0, "atk": 0.0, "speed": 0.0,
     "loot": [(GHAST_TEAR, 3, 6)]},
    {"name": "mini_ghast", "label": "Mini Ghast", "template": "minecraft:ghast", "w": 1.1, "h": 1.5, "hp": 10.0, "atk": 0.0, "speed": 0.0,
     "loot": [(GHAST_TEAR, 0, 1)]},
    {"name": "tower_ghast", "label": "Tower Ghast", "template": "minecraft:ghast", "w": 4.0, "h": 6.0, "hp": 30.0, "atk": 0.0, "speed": 0.0,
     "loot": []},
    {"name": "minoshroom", "label": "Minoshroom", "template": "minecraft:zombie", "w": 1.49, "h": 2.9, "hp": 120.0, "atk": 7.0, "speed": 0.25,
     "loot": [(f"{MOD}:meef_stroganoff", 2, 5)]},
    {"name": "quest_ram", "label": "Quest Ram", "template": "minecraft:wolf", "w": 1.25, "h": 2.9, "hp": 7.0, "atk": 0.0, "speed": 0.23,
     "loot": []},
    {"name": "hydra", "label": "Hydra", "template": "minecraft:zombie", "w": 16.0, "h": 12.0, "hp": 360.0, "atk": 0.0, "speed": 0.0,
     "loot": [(f"{MOD}:hydra_chop", 25, 35), (f"{MOD}:fiery_blood", 7, 10), (f"{MOD}:hydra_trophy", 1, 1)]},
    {"name": "hydra_head", "label": "Hydra Head", "template": "minecraft:zombie", "w": 3.0, "h": 3.0, "hp": 120.0, "atk": 0.0, "speed": 0.0,
     "loot": []},
    {"name": "hydra_mortar", "label": "Hydra Mortar", "template": "minecraft:snowball", "w": 0.5, "h": 0.5, "hp": 1.0, "atk": 0.0, "speed": 0.0,
     "loot": []},
    {"name": "nature_bolt", "label": "Nature Bolt", "template": "minecraft:snowball", "w": 0.3, "h": 0.3, "hp": 1.0, "atk": 0.0, "speed": 0.0,
     "loot": [], "sprite": False},
    {"name": "tome_bolt", "label": "Tome Bolt", "template": "minecraft:snowball", "w": 0.3, "h": 0.3, "hp": 1.0, "atk": 0.0, "speed": 0.0,
     "loot": [], "sprite": False},
]


NO_EGG = {"hydra_head", "hydra_mortar", "lich_bolt", "lich_bomb", "loyal_zombie", "nature_bolt", "tome_bolt"}
LOOTING = {
    "deer": 1,
    "kobold": {GOLD: 1},
    "minotaur": 1,
    "skeleton_druid": 1,
    "boggard": 1,
    "lich": 1,
    "minoshroom": 1,
    "hydra": {f"{MOD}:hydra_chop": 5, f"{MOD}:fiery_blood": 1},
}


def count_function(low, high):
    return {"type": "minecraft:set_count", "count": {"type": "minecraft:uniform", "min": low, "max": high}}


def looting_per_level(name, item):
    amount = LOOTING.get(name, 0)
    return amount.get(item, 0) if isinstance(amount, dict) else amount


def loot_pool(name, drop):
    item, low, high = drop[:3]
    if isinstance(item, list):
        return {"rolls": 1, "entries": [{"type": "minecraft:item", "name": choice} for choice in item]}
    functions = [count_function(low, high)]
    per_level = looting_per_level(name, item)
    if per_level:
        functions.append({"type": "minecraft:enchanted_count_increase", "enchantment": "minecraft:looting", "count": float(per_level)})
    entry = {"type": "minecraft:item", "name": item, "modifier": functions}
    if len(drop) > 3:
        entry["condition"] = {"type": "minecraft:random_chance", "chance": drop[3]}
    return {"rolls": 1, "entries": [entry]}


def entity_type(row):
    attributes = {"minecraft:max_health": row["hp"], "minecraft:movement_speed": row["speed"]}
    if row["atk"] > 0:
        attributes["minecraft:attack_damage"] = row["atk"]
    if row["template"] == "minecraft:snowball":
        return {"template": row["template"], "item": f"{MOD}:{row['name']}"}
    return {"template": row["template"], "width": row["w"], "height": row["h"], "attributes": attributes}


def write(path, data):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(data, indent=2) + "\n", encoding="utf-8")


def main():
    lang = {}
    for row in ROWS:
        name = row["name"]
        write(DATA / "horizon" / "entity_type" / f"{name}.json", entity_type(row))
        if name not in NO_EGG and not name.endswith("_segment"):
            write(DATA / "horizon" / "item" / f"{name}_spawn_egg.json", {
                "template": "minecraft:zombie_spawn_egg",
                "max_stack_size": 64,
                "components": {"minecraft:entity_data": {"id": f"{MOD}:{name}"}},
            })
            write(DATA.parent.parent / "assets" / MOD / "models" / "item" / f"{name}_spawn_egg.json",
                  {"parent": "minecraft:item/generated", "textures": {"layer0": "minecraft:item/egg"}})
            write(DATA.parent.parent / "assets" / MOD / "items" / f"{name}_spawn_egg.json",
                  {"model": {"type": "minecraft:model", "model": f"{MOD}:item/{name}_spawn_egg"}})
        if row["template"] == "minecraft:snowball":
            sprite = row.get("sprite", False)
            item = {"template": "minecraft:snowball", "max_stack_size": 16}
            if sprite:
                write(ASSETS / "models" / "item" / f"{name}.json", {"parent": "minecraft:item/generated", "textures": {"layer0": f"{MOD}:item/{name}"}})
                write(ASSETS / "items" / f"{name}.json", {"model": {"type": "minecraft:model", "model": f"{MOD}:item/{name}"}})
            write(DATA / "horizon" / "item" / f"{name}.json", item)
            lang[f"item.{MOD}.{name}"] = row["label"]
        write(DATA / "loot_table" / "entities" / f"{name}.json", {
            "type": "minecraft:entity",
            "pools": [loot_pool(name, drop) for drop in row["loot"]],
        })
        lang[f"entity.{MOD}.{name}"] = row["label"]
        if name not in NO_EGG and not name.endswith("_segment"):
            lang[f"item.{MOD}.{name}_spawn_egg"] = f"{row['label']} Spawn Egg"
    LANG.parent.mkdir(parents=True, exist_ok=True)
    LANG.write_text(json.dumps(lang, indent=2) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
