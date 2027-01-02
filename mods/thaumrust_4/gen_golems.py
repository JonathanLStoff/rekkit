"""Thaumcraft 4 golem content: entity types, loot tables and the golem lang part.
Stats and AI live in the rules crate and the hooks, not here.
Rerun after any change: python mods/thaumrust_4/gen_golems.py"""

import json
from pathlib import Path

MOD = "thaumrust_4"
ROOT = Path(__file__).resolve().parents[2]
CONTENT = ROOT / "mods" / MOD / "content"
DATA = CONTENT / "data" / MOD
LANG = CONTENT.parent / "lang" / "golems.part.json"

MATERIALS = {
    "straw": ("Straw Golem", "minecraft:hay_block", 0.6, 1.5),
    "wood": ("Wooden Golem", "minecraft:oak_planks", 0.6, 1.6),
    "tallow": ("Tallow Golem", "minecraft:slime_ball", 0.6, 1.6),
    "clay": ("Clay Golem", "minecraft:clay_ball", 0.6, 1.7),
    "flesh": ("Flesh Golem", "minecraft:rotten_flesh", 0.6, 1.7),
    "stone": ("Stone Golem", "minecraft:cobblestone", 0.7, 1.8),
    "iron": ("Iron Golem", "minecraft:iron_ingot", 0.7, 1.8),
    "thaumium": ("Thaumium Golem", f"{MOD}:thaumium_ingot", 0.7, 1.8),
}


def loot(item):
    return {
        "type": "minecraft:entity",
        "pools": [{
            "rolls": 1,
            "entries": [{"type": "minecraft:item", "name": item}],
        }],
    }


def write(path, data):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(data, indent=2) + "\n", encoding="utf-8")


def main():
    lang = {}
    for material, (title, drop, width, height) in MATERIALS.items():
        name = f"{material}_golem"
        write(DATA / "horizon" / "entity_type" / f"{name}.json", {
            "template": "minecraft:zombie",
            "width": width,
            "height": height,
            "attributes": {"minecraft:max_health": 10.0, "minecraft:attack_damage": 2.0},
        })
        write(DATA / "loot_table" / "entities" / f"{name}.json", loot(drop))
        lang[f"entity.{MOD}.{name}"] = title
    LANG.parent.mkdir(parents=True, exist_ok=True)
    LANG.write_text(json.dumps(lang, indent=2) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
