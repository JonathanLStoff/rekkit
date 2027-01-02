from pathlib import Path

from gen_lib import DATA, write

ID = "twilight_forust"
LAYOUT = Path(__file__).resolve().parent / "src" / "structures"
SALT = 9100
NORMAL = [
    "twilight_forust", "dense_twilight_forest", "highlands", "mushrooms",
    "twilight_swamp", "twilight_stream", "snowy_forest", "lots_of_mushrooms",
    "dark_forest", "lake_border",
]
KINDS = {
    "hollow_hill_1": NORMAL,
    "hollow_hill_2": NORMAL,
    "hollow_hill_3": NORMAL,
    "hedge_maze": NORMAL,
    "naga_courtyard": NORMAL,
    "quest_grove": ["enchanted_forest"],
    "hydra_lair": ["fire_swamp", "twilight_swamp"],
    "lich_tower": NORMAL,
    "labyrinth": ["twilight_clearing", "clearing_border"],
    "dark_tower": ["dark_forest"],
    "hollow_tree_trunk": NORMAL,
    "leaf_sphere": NORMAL,
}
PLACEMENT = {"hollow_tree_trunk": (5, 0), "leaf_sphere": (10, 0)}
SPAWNS = {
    "hollow_hill_1": [("redcap", 10, 4, 4), ("swarm_spider", 10, 4, 4), ("kobold", 10, 4, 8), ("minecraft:spider", 10, 4, 4), ("minecraft:zombie", 10, 4, 4)],
    "dark_tower": [("tower_golem", 10, 4, 4), ("minecraft:skeleton", 10, 4, 4), ("minecraft:creeper", 10, 4, 4), ("minecraft:enderman", 2, 1, 4), ("mini_ghast", 10, 1, 4), ("tower_broodling", 10, 8, 8), ("pinch_beetle", 10, 2, 4), ("tower_ghast", 10, 1, 4)],
    "labyrinth": [("minotaur", 20, 2, 4), ("minecraft:cave_spider", 10, 4, 4), ("minecraft:enderman", 1, 1, 4), ("maze_slime", 10, 4, 4), ("fire_beetle", 10, 4, 4), ("slime_beetle", 10, 4, 4), ("pinch_beetle", 10, 2, 4)],
    "hollow_hill_2": [("redcap", 10, 4, 4), ("kobold", 10, 4, 8), ("swarm_spider", 10, 4, 4), ("fire_beetle", 5, 4, 4), ("minecraft:spider", 10, 4, 4), ("minecraft:skeleton", 10, 4, 4), ("minecraft:creeper", 10, 4, 4)],
    "hollow_hill_3": [("redcap_sapper", 1, 1, 4), ("slime_beetle", 5, 4, 4), ("redcap", 10, 4, 4), ("redcap_sapper", 2, 1, 4), ("wraith", 2, 1, 4), ("fire_beetle", 10, 4, 4), ("slime_beetle", 10, 4, 4), ("pinch_beetle", 10, 2, 4), ("minecraft:skeleton", 10, 4, 4), ("minecraft:creeper", 10, 4, 4), ("minecraft:cave_spider", 10, 4, 4), ("minecraft:enderman", 1, 1, 4)],
}
FILES = {"hollow_hill_1": "hollow_hill", "hollow_hill_2": "hollow_hill", "hollow_hill_3": "hollow_hill", "hollow_tree_trunk": "hollow_tree"}


def spawn_overrides(name):
    if name not in SPAWNS:
        return {}
    return {"monster": {"bounding_box": "piece", "spawns": [
        {"type": mob if ":" in mob else f"{ID}:{mob}", "weight": weight, "minCount": low, "maxCount": high}
        for mob, weight, low, high in SPAWNS[name]
    ]}}


def implemented(name):
    return (LAYOUT / f"{FILES.get(name, name)}.rs").exists()


for path in (DATA / "worldgen" / "structure_set").glob("*.json"):
    path.unlink()

for index, (name, biomes) in enumerate(KINDS.items()):
    if not implemented(name):
        continue
    key = f"{ID}:{name}"
    write(DATA / "tags" / "worldgen" / "biome" / "has_structure" / f"{name}.json", {
        "values": [f"{ID}:{biome}" if ":" not in biome else biome for biome in biomes],
    })
    write(DATA / "worldgen" / "structure" / f"{name}.json", {
        "type": key,
        "biomes": f"#{ID}:has_structure/{name}",
        "step": "surface_structures",
        "spawn_overrides": spawn_overrides(name),
        "terrain_adaptation": "none",
    })
    write(DATA / "worldgen" / "structure_set" / f"{name}.json", {
        "structures": [{"structure": key, "weight": 1}],
        "placement": {
            "type": "minecraft:random_spread",
            "spacing": PLACEMENT.get(name, (1, 0))[0],
            "separation": PLACEMENT.get(name, (1, 0))[1],
            "salt": SALT + index,
        },
    })
