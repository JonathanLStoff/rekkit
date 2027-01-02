"""Thaumcraft 4 creature content: entity types, spawn eggs, loot tables and the creature lang part.
Rerun after any change: python mods/thaumrust_4/gen_creatures.py"""

import json
from pathlib import Path

MOD = "thaumrust_4"
ROOT = Path(__file__).resolve().parents[2]
CONTENT = ROOT / "mods" / MOD / "content"
DATA = CONTENT / "data" / MOD
LANG = CONTENT.parent / "lang" / "creatures.part.json"

ROTTEN = {"type": "minecraft:item", "name": "minecraft:rotten_flesh"}
BRAIN = {"type": "minecraft:item", "name": f"{MOD}:zombie_brain"}
GOO = {"type": "minecraft:item", "name": f"{MOD}:tainted_goo"}
TENDRIL = {"type": "minecraft:item", "name": f"{MOD}:taint_tendril"}
KNOWLEDGE = {"type": "minecraft:item", "name": f"{MOD}:knowledge_fragment"}
VOID_SEED = {"type": "minecraft:item", "name": f"{MOD}:void_seed"}
GOLD_COIN = {"type": "minecraft:item", "name": f"{MOD}:gold_coin"}
NOTHING = {"type": "minecraft:empty"}
LOOTING = {
    "type": "minecraft:random_chance_with_enchanted_bonus",
    "enchantment": "minecraft:looting",
    "unenchanted_chance": 0.5,
    "enchanted_chance": {"type": "minecraft:linear", "base": 0.5, "per_level_above_first": 0.1},
}
ONE_IN_THREE = {"type": "minecraft:random_chance", "chance": 1 / 3}
ONE_IN_SIX = {"type": "minecraft:random_chance", "chance": 1 / 6}
HALF = {"type": "minecraft:random_chance", "chance": 0.5}


def weighted(*pairs):
    return [{**entry, "weight": weight} for entry, weight in pairs]


TAINT_SPLIT = weighted((GOO, 1), (TENDRIL, 1))
CULTIST_FACES = weighted((KNOWLEDGE, 1), (VOID_SEED, 1), (GOLD_COIN, 3), (NOTHING, 5))

ROWS = {
    "brainy_zombie": {
        "name": "Brainy Zombie",
        "entity": {"template": "minecraft:zombie", "width": 0.6, "height": 1.95, "attributes": {
            "minecraft:max_health": 25.0, "minecraft:attack_damage": 5.0, "minecraft:armor": 3.0}},
        "loot": [
            {"rolls": 3, "entries": [ROTTEN], "condition": {"type": "minecraft:random_chance", "chance": 0.5}},
            {"rolls": 1, "entries": [BRAIN], "condition": LOOTING},
        ],
    },
    "giant_brainy_zombie": {
        "name": "Giant Brainy Zombie",
        "entity": {"template": "minecraft:zombie", "width": 0.6, "height": 1.8, "attributes": {
            "minecraft:max_health": 60.0, "minecraft:attack_damage": 7.0, "minecraft:scale": 2.2}},
        "loot": [
            {"rolls": 12, "entries": [{**ROTTEN, "functions": [{"function": "minecraft:set_count", "count": 2}]}],
             "condition": {"type": "minecraft:random_chance", "chance": 0.5}},
            {"rolls": 1, "entries": [{**BRAIN, "functions": [{"function": "minecraft:set_count", "count": 2}]}],
             "condition": LOOTING},
        ],
    },
    "fire_bat": {
        "name": "Fire Bat",
        "entity": {"template": "minecraft:parrot", "width": 0.5, "height": 0.9, "attributes": {
            "minecraft:max_health": 5.0, "minecraft:attack_damage": 1.0}},
        "loot": [],
    },
    "wisp": {
        "name": "Wisp",
        "entity": {"template": "minecraft:parrot", "width": 0.9, "height": 0.9, "attributes": {
            "minecraft:max_health": 22.0, "minecraft:attack_damage": 3.0}},
        "loot": [],
    },
    "pech": {
        "name": "Pech",
        "entity": {"template": "minecraft:zombie", "width": 0.6, "height": 1.8, "attributes": {
            "minecraft:max_health": 30.0, "minecraft:attack_damage": 6.0, "minecraft:armor": 2.0}},
        "loot": [],
    },
    "taintacle": {
        "name": "Taintacle",
        "entity": {"template": "minecraft:zombie", "width": 0.66, "height": 3.0, "attributes": {
            "minecraft:max_health": 50.0, "minecraft:attack_damage": 7.0}},
        "loot": [{"rolls": 1, "entries": TAINT_SPLIT}],
    },
    "taint_chicken": {
        "name": "Taint Chicken",
        "entity": {"template": "minecraft:parrot", "width": 0.5, "height": 0.8, "attributes": {
            "minecraft:max_health": 8.0, "minecraft:attack_damage": 3.0, "minecraft:armor": 2.0}},
        "loot": [{"rolls": 1, "entries": weighted((GOO, 1), (TENDRIL, 3))}],
    },
    "taint_cow": {
        "name": "Taint Cow",
        "entity": {"template": "minecraft:wolf", "width": 0.9, "height": 1.3, "attributes": {
            "minecraft:max_health": 40.0, "minecraft:attack_damage": 6.0}},
        "loot": [{"rolls": 1, "entries": TAINT_SPLIT}],
    },
    "taint_pig": {
        "name": "Taint Pig",
        "entity": {"template": "minecraft:wolf", "width": 0.9, "height": 0.9, "attributes": {
            "minecraft:max_health": 20.0, "minecraft:attack_damage": 4.0, "minecraft:armor": 2.0}},
        "loot": [{"rolls": 1, "entries": TAINT_SPLIT, "condition": ONE_IN_THREE}],
    },
    "taint_sheep": {
        "name": "Taint Sheep",
        "entity": {"template": "minecraft:wolf", "width": 0.9, "height": 1.3, "attributes": {
            "minecraft:max_health": 20.0, "minecraft:attack_damage": 3.0, "minecraft:armor": 1.0}},
        "loot": [{"rolls": 1, "entries": TAINT_SPLIT, "condition": ONE_IN_THREE}],
    },
    "taint_spider": {
        "name": "Taint Spider",
        "entity": {"template": "minecraft:spider", "width": 0.4, "height": 0.3, "attributes": {
            "minecraft:max_health": 5.0, "minecraft:attack_damage": 2.0}},
        "loot": [{"rolls": 1, "entries": TAINT_SPLIT, "condition": ONE_IN_SIX}],
    },
    "taint_swarm": {
        "name": "Taint Swarm",
        "entity": {"template": "minecraft:parrot", "width": 2.0, "height": 2.0, "attributes": {
            "minecraft:max_health": 30.0, "minecraft:attack_damage": 2.0}},
        "loot": [{"rolls": 1, "entries": [GOO], "condition": HALF}],
    },
    "thaumic_slime": {
        "name": "Thaumic Slime",
        "entity": {"template": "minecraft:slime", "width": 0.5, "height": 0.5, "attributes": {
            "minecraft:max_health": 1.0, "minecraft:attack_damage": 1.0}},
        "loot": [{"rolls": 1, "entries": [GOO], "condition": ONE_IN_THREE}],
    },
    "eldritch_guardian": {
        "name": "Eldritch Guardian",
        "entity": {"template": "minecraft:zombie", "width": 0.8, "height": 2.25, "attributes": {
            "minecraft:max_health": 50.0, "minecraft:attack_damage": 7.0}},
        "loot": [],
    },
    "mind_spider": {
        "name": "Mind Spider",
        "entity": {"template": "minecraft:spider", "width": 0.3, "height": 0.3, "attributes": {
            "minecraft:max_health": 1.0, "minecraft:attack_damage": 1.0}},
        "loot": [],
    },
    "cultist_knight": {
        "name": "Cultist Knight",
        "entity": {"template": "minecraft:husk", "width": 0.6, "height": 1.8, "attributes": {
            "minecraft:max_health": 36.0, "minecraft:attack_damage": 4.0}},
        "loot": [{"rolls": 1, "entries": CULTIST_FACES}],
    },
    "cultist_cleric": {
        "name": "Cultist Cleric",
        "entity": {"template": "minecraft:husk", "width": 0.6, "height": 1.8, "attributes": {
            "minecraft:max_health": 30.0, "minecraft:attack_damage": 4.0, "minecraft:armor": 4.0}},
        "loot": [{"rolls": 1, "entries": CULTIST_FACES}],
    },
    "eldritch_warden": {
        "name": "Eldritch Warden",
        "entity": {"template": "minecraft:zombie", "width": 1.2, "height": 3.0, "attributes": {
            "minecraft:max_health": 200.0, "minecraft:attack_damage": 10.0}},
        "loot": [],
    },
    "eldritch_golem": {
        "name": "Eldritch Golem",
        "entity": {"template": "minecraft:zombie", "width": 1.4, "height": 3.0, "attributes": {
            "minecraft:max_health": 250.0, "minecraft:attack_damage": 10.0}},
        "loot": [],
    },
    "cultist_leader": {
        "name": "Cultist Leader",
        "entity": {"template": "minecraft:husk", "width": 0.6, "height": 1.8, "attributes": {
            "minecraft:max_health": 125.0, "minecraft:attack_damage": 5.0}},
        "loot": [],
    },
    "taintacle_giant": {
        "name": "Taintacle Giant",
        "entity": {"template": "minecraft:zombie", "width": 1.1, "height": 6.0, "attributes": {
            "minecraft:max_health": 125.0, "minecraft:attack_damage": 9.0}},
        "loot": [],
    },
    "cultist_portal": {
        "name": "Cultist Portal",
        "entity": {"template": "minecraft:zombie", "width": 1.5, "height": 3.0, "attributes": {
            "minecraft:max_health": 500.0}},
        "loot": [],
    },
}

BIOME_SPAWNS = {
    "taint_creatures": {
        "biomes": f"#{MOD}:is_taint",
        "spawners": {
            "taint_chicken": 10, "taint_cow": 8, "taint_pig": 8, "taint_sheep": 8,
            "taint_spider": 6, "taint_swarm": 4, "thaumic_slime": 4, "taintacle": 1,
        },
    },
    "pech": {
        "biomes": f"#{MOD}:is_magical_forest",
        "spawners": {"pech": 8},
    },
}


def write(path, data):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(data, indent=2) + "\n", encoding="utf-8")


def write_spawns():
    for name, spec in BIOME_SPAWNS.items():
        write(DATA / f"neoforge/biome_modifier/{name}_spawns.json", {
            "type": "neoforge:add_spawns",
            "biomes": spec["biomes"],
            "spawners": [
                {"type": f"{MOD}:{kind}", "weight": weight, "minCount": 1, "maxCount": 2}
                for kind, weight in spec["spawners"].items()
            ],
        })
    write(DATA / "tags/worldgen/biome/is_taint.json", {"values": []})


def main():
    lang = {}
    for name, row in ROWS.items():
        write(DATA / "horizon" / "entity_type" / f"{name}.json", row["entity"])
        write(DATA / "horizon" / "item" / f"{name}_spawn_egg.json", {
            "template": "minecraft:zombie_spawn_egg",
            "max_stack_size": 64,
            "components": {"minecraft:entity_data": {"id": f"{MOD}:{name}"}},
        })
        write(DATA / "loot_table" / "entities" / f"{name}.json", {
            "type": "minecraft:entity",
            "pools": [{"rolls": pool["rolls"], "entries": pool["entries"], "conditions": [pool["condition"]]}
                      if "condition" in pool else pool for pool in row["loot"]],
        })
        lang[f"entity.{MOD}.{name}"] = row["name"]
        lang[f"item.{MOD}.{name}_spawn_egg"] = f"{row['name']} Spawn Egg"
    write_spawns()
    LANG.parent.mkdir(parents=True, exist_ok=True)
    LANG.write_text(json.dumps(lang, indent=2) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
