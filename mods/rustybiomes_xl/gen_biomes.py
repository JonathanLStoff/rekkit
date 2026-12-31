import copy
import graphlib
import json
import pathlib
import sys
import zipfile

import gen_features

ROOT = pathlib.Path(__file__).resolve().parent
JAR = pathlib.Path(sys.argv[1] if len(sys.argv) > 1 else "C:/Users/legoc/AppData/Roaming/.minecraft/versions/26.4.1/26.4.1.jar")
NS = "rustybiomes_xl"
BIOME_DIR = ROOT / "content/data" / NS / "worldgen/biome"
TAG_DIR = ROOT / "content/data/minecraft/tags/worldgen/biome"
LANG_FILE = ROOT / "content/assets" / NS / "lang/biomes.part.json"
TEMPLATE_FILES = {
    "plains": "plains",
    "forest": "forest",
    "desert": "desert",
    "jungle": "jungle",
    "snowy": "snowy_plains",
}
NATURAL = "minecraft:gameplay/natural_mob_spawns"
VEGETAL = 9
CREATURE_WEIGHT_COUNT = 4
OWN_FEATURES = {}
STEP_INDEX = {"raw_generation": 0, "underground_ores": 6, "vegetal_decoration": 9, "top_layer_modification": 10}
WARM_TAG = "minecraft:spawns_warm_variant_farm_animals"
COLD_TAG = "minecraft:spawns_cold_variant_farm_animals"

BIOMES = [
    ("alpine", "Alpine", 0.0, 0.1, "snow", "snowy", None, None, 8, False, {}),
    ("autumn_woods", "Autumn Woods", 0.7, 0.8, "rain", "forest", None, "minecraft:trees_plains", 5, False, {}),
    ("birch_forest", "Birch Forest", 0.4, 0.7, "rain", "forest", None, "minecraft:trees_birch", 5, False, {}),
    ("extreme_jungle", "Extreme Jungle", 1.2, 0.9, "rain", "jungle", None, "minecraft:trees_jungle", None, False, {}),
    ("forested_hills", "Forested Hills", 0.6, 0.8, "rain", "forest", None, "minecraft:trees_plains", 5, False, {}),
    ("forested_island", "Forested Island", 0.8, 0.8, "rain", "forest", None, "minecraft:trees_plains", 5, False, {}),
    ("glacier", "Glacier", 0.0, 0.0, "snow", "snowy", None, "minecraft:trees_plains", None, True, {}),
    ("green_hills", "Green Hills", 0.6, 0.9, "rain", "plains", None, "minecraft:trees_plains", None, False, {}),
    ("green_swamplands", "Green Swamplands", 0.7, 0.9, "rain", "forest", None, "minecraft:trees_swamp", None, False, {"minecraft:slime": 1}),
    ("ice_wasteland", "Ice Wasteland", 0.0, 0.1, "snow", "snowy", None, "minecraft:trees_plains", None, True, {}),
    ("marsh", "Marsh", 0.8, 0.9, "rain", "forest", None, "minecraft:trees_plains", None, False, {}),
    ("meadow", "Meadow", 0.5, 0.5, "rain", "plains", None, "minecraft:trees_plains", None, False, {}),
    ("mini_jungle", "Mini Jungle", 1.2, 0.9, "rain", "jungle", "24B01C", "minecraft:trees_swamp", None, False, {}),
    ("mountainous_desert", "Mountainous Desert", 2.0, 0.0, "none", "desert", None, "minecraft:trees_plains", None, True, {}),
    ("mountain_ridge", "Mountain Ridge", 2.0, 0.0, "none", "desert", None, "minecraft:trees_plains", None, True, {}),
    ("mountain_taiga", "Mountain Taiga", 0.0, 0.8, "rain", "forest", None, "minecraft:trees_taiga", 8, False, {}),
    ("pine_forest", "Pine Forest", 0.7, 0.8, "rain", "forest", None, "minecraft:trees_taiga", 5, False, {}),
    ("rainforest", "Rainforest", 1.1, 1.0, "rain", "jungle", None, "minecraft:trees_plains", None, False, {}),
    ("redwood_forest", "Redwood Forest", 1.1, 1.0, "rain", "jungle", None, None, None, False, {}),
    ("lush_redwoods", "Lush Redwoods", 1.1, 1.0, "rain", "forest", None, None, None, False, {}),
    ("savanna", "Savanna", 2.0, 0.0, "rain", "desert", None, None, None, False, {}),
    ("shrubland", "Shrubland", 0.4, 0.6, "rain", "plains", None, None, None, False, {}),
    ("snow_forest", "Snow Forest", 0.25, 0.8, "snow", "snowy", None, "minecraft:trees_plains", 5, False, {}),
    ("snowy_rainforest", "Snowy Rainforest", 0.25, 1.0, "snow", "snowy", None, None, 5, False, {}),
    ("temperate_rainforest", "Temperate Rainforest", 0.6, 0.9, "rain", "forest", None, None, 5, False, {}),
    ("tundra", "Tundra", 0.0, 0.0, "rain", "snowy", None, "minecraft:trees_plains", None, False, {}),
    ("wasteland", "Wasteland", 2.0, 0.0, "none", "desert", "F08000", "minecraft:trees_plains", None, True, {}),
    ("woodlands", "Woodlands", 0.7, 0.8, "rain", "forest", None, "minecraft:trees_plains", 5, False, {}),
]

WARM = {"extreme_jungle", "mini_jungle", "rainforest", "mountainous_desert", "mountain_ridge", "savanna", "wasteland"}
COLD = {"alpine", "glacier", "ice_wasteland", "mountain_taiga", "pine_forest", "snow_forest", "snowy_rainforest", "tundra"}
FOREST_KIND = {"autumn_woods", "birch_forest", "forested_hills", "forested_island", "mountain_taiga", "pine_forest",
               "woodlands", "green_swamplands", "marsh", "lush_redwoods", "redwood_forest", "temperate_rainforest"}
HILLS = {"forested_hills", "green_hills"}
MOUNTAINS = {"alpine", "glacier", "mountain_taiga", "mountainous_desert", "mountain_ridge"}
FORESTS = {"autumn_woods", "birch_forest", "forested_hills", "forested_island", "woodlands", "redwood_forest",
           "lush_redwoods", "pine_forest", "temperate_rainforest", "snow_forest"}
JUNGLES = {"extreme_jungle", "mini_jungle", "rainforest"}
TAIGAS = {"mountain_taiga", "pine_forest", "snow_forest", "snowy_rainforest"}

_cache = {}


def load_template(key):
    if key not in _cache:
        with zipfile.ZipFile(JAR) as z:
            _cache[key] = json.loads(z.read(f"data/minecraft/worldgen/biome/{TEMPLATE_FILES[key]}.json"))
    return _cache[key]


def upsert(entries, kind, weight):
    for entry in entries:
        if entry["type"] == kind:
            entry["weight"] = weight
            return
    entries.append({"type": kind, "count": CREATURE_WEIGHT_COUNT, "weight": weight})


def build(row):
    name, _, temp, rain, precip, template, water, tree, wolf, clear, hostile = row
    base = copy.deepcopy(load_template(template))
    spawns = base["attributes"][NATURAL]["argument"]["spawns_by_category"]
    if clear:
        spawns["creature"] = []
    if wolf is not None:
        upsert(spawns.setdefault("creature", []), "minecraft:wolf", wolf)
    for kind, weight in hostile.items():
        upsert(spawns["monster"], kind, weight)
    features = base["features"]
    features[VEGETAL] = [f for f in features[VEGETAL] if not f.startswith("minecraft:trees_")]
    own = OWN_FEATURES.get(name, {})
    own_trees = any(n.endswith("_trees") for n in own.get("vegetal_decoration", []))
    if tree and not own_trees:
        features[VEGETAL].insert(0, tree)
    for step, names in own.items():
        features[STEP_INDEX[step]].extend(names)
    effects = dict(base["effects"])
    if water:
        effects["water_color"] = "#" + water.lower()
    base["effects"] = effects
    base["temperature"] = temp
    base["downfall"] = min(rain, 1.0)
    base["has_precipitation"] = precip != "none"
    return base


def vanilla_order():
    after = [{} for _ in range(11)]
    with zipfile.ZipFile(JAR) as z:
        for path in sorted(z.namelist()):
            if path.startswith("data/minecraft/worldgen/biome/") and path.endswith(".json"):
                for step, names in enumerate(json.loads(z.read(path))["features"]):
                    for name in names:
                        after[step].setdefault(name, set())
                    for first, second in zip(names, names[1:]):
                        after[step][second].add(first)
    return [{name: rank for rank, name in enumerate(graphlib.TopologicalSorter(step).static_order())} for step in after]


def order_features(biomes):
    for step, rank in enumerate(vanilla_order()):
        for biome in biomes:
            if step < len(biome["features"]):
                names = set(biome["features"][step])
                biome["features"][step] = sorted(names, key=lambda n: (rank.get(n, len(rank)), n))


def village_tag(row):
    name, template = row[0], row[5]
    if name == "savanna":
        return "village_savanna"
    if template == "snowy":
        return "village_snowy"
    if template == "desert":
        return "village_desert"
    return "village_plains"


def write_json(path, data):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(data, indent=2) + "\n", encoding="utf-8")


def main():
    OWN_FEATURES.update(gen_features.build())
    ids = [f"{NS}:{row[0]}" for row in BIOMES]
    built = {row[0]: build(row) for row in BIOMES}
    order_features(built.values())
    for name, biome in built.items():
        write_json(BIOME_DIR / f"{name}.json", biome)
    tags = {
        "is_overworld": ids,
        "is_forest": [f"{NS}:{n}" for n in sorted(FORESTS)],
        "is_jungle": [f"{NS}:{n}" for n in sorted(JUNGLES)],
        "is_taiga": [f"{NS}:{n}" for n in sorted(TAIGAS)],
        "is_mountain": [f"{NS}:{n}" for n in sorted(MOUNTAINS)],
        "is_hill": [f"{NS}:{n}" for n in sorted(HILLS)],
        "is_savanna": [f"{NS}:savanna"],
        WARM_TAG.split(":")[1]: [f"{NS}:{n}" for n in sorted(WARM)],
        COLD_TAG.split(":")[1]: [f"{NS}:{n}" for n in sorted(COLD)],
    }
    for tag_name, values in tags.items():
        write_json(TAG_DIR / f"{tag_name}.json", {"replace": False, "values": values})
    villages = {}
    for row in BIOMES:
        villages.setdefault(village_tag(row), []).append(f"{NS}:{row[0]}")
    for tag_name, values in villages.items():
        write_json(TAG_DIR / "has_structure" / f"{tag_name}.json", {"replace": False, "values": values})
    write_json(LANG_FILE, {f"biome.{NS}.{row[0]}": row[1] for row in BIOMES})
    print(f"wrote {len(BIOMES)} biomes, {len(tags)} tags, {len(villages)} village tags")
    gen_features.print_trees()


if __name__ == "__main__":
    main()
