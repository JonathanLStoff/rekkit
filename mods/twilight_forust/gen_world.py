import json
import pathlib

from gen_spawns import biome_spawns

ROOT = pathlib.Path(__file__).resolve().parent
CONTENT = ROOT / "content"
DATA = CONTENT / "data/twilight_forust"
LANG = ROOT / "lang/world.part.json"
ID = "twilight_forust"
SKY = 0x2B2E63
FOG = 0xC0FFD8
WATER = 0x3F76E4

STONE_REPLACEABLE = "minecraft:stone_ore_replaceables"
STEPS = [
    "raw_generation",
    "lakes",
    "local_modifications",
    "underground_structures",
    "surface_structures",
    "strongholds",
    "underground_ores",
    "underground_decoration",
    "fluid_springs",
    "vegetal_decoration",
    "top_layer_modification",
]
VEG = STEPS.index("vegetal_decoration")
ORE = STEPS.index("underground_ores")


def write(path, obj):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(obj, indent=2) + "\n", encoding="utf-8")


def pstate(block):
    return f"{ID}:{block}"


TREES = {
    "tf_oak": dict(base=5, rand=(2, 1), radius=2, height=3, log="twilight_oak_log", leaves="twilight_oak_leaves"),
    "tf_canopy": dict(base=6, rand=(2, 1), radius=3, height=3, log="canopy_log", leaves="canopy_leaves"),
    "tf_mangrove": dict(base=4, rand=(2, 1), radius=2, height=3, log="mangrove_log", leaves="mangrove_leaves"),
    "tf_darkwood": dict(base=7, rand=(3, 1), radius=3, height=3, log="darkwood_log", leaves="darkwood_leaves"),
    "tf_rainboak": dict(base=6, rand=(2, 1), radius=2, height=3, log="twilight_oak_log", leaves="rainbow_oak_leaves"),
}

PLANT_PATCHES = {
    "tf_grass": (pstate("fiddlehead"), 32),
}

VANILLA_PATCHES = {
    "tf_mushroom": ("minecraft:brown_mushroom", 16),
    "tf_dead_bush": ("minecraft:dead_bush", 8),
}

ORES = [
    ("coal", "minecraft:coal_ore", 17, 20, 0, 127),
    ("iron", "minecraft:iron_ore", 9, 10, 0, 63),
    ("gold", "minecraft:gold_ore", 9, 2, 0, 31),
    ("redstone", "minecraft:redstone_ore", 8, 4, 0, 15),
    ("diamond", "minecraft:diamond_ore", 8, 1, 0, 15),
    ("lapis", "minecraft:lapis_ore", 7, 1, 0, 31),
]

FEATURES = {}
PLACED = {}


TREE_KINDS = {"tf_oak": "oak", "tf_canopy": "canopy", "tf_mangrove": "mangrove", "tf_darkwood": "darkwood", "tf_rainboak": "rainbow", "tf_hollow": "hollow", "tf_huge_canopy": "huge_canopy"}


def tree_feature(kind):
    return {"type": f"{ID}:tree", "kind": kind}


PATCH_TRIES = {}


def patch_feature(key, state, tries):
    PATCH_TRIES[key] = tries
    return {"type": "minecraft:simple_block", "to_place": {"id": state}}


def spread(tries, xz, y):
    def axis(n):
        return {"type": "minecraft:trapezoid", "min": -n, "max": n, "plateau": 0}

    return [
        {"type": "minecraft:count", "count": tries},
        {"type": "minecraft:offset", "x": axis(xz), "y": axis(y), "z": axis(xz)},
        {
            "type": "minecraft:block_predicate_filter",
            "predicate": {"type": "minecraft:matching_block_tag", "tag": "minecraft:air"},
        },
    ]


def placed(key, count, heightmap="MOTION_BLOCKING_NO_LEAVES", chance=None, height=None):
    name = f"{key}_{count}" + (f"_r{chance}" if chance else "")
    mods = []
    if chance:
        mods.append({"type": "minecraft:rarity_filter", "chance": chance})
    mods.append({"type": "minecraft:count", "count": count})
    mods.append({"type": "minecraft:in_square"})
    if height is not None:
        mods.append(height)
    else:
        mods.append({"type": "minecraft:heightmap", "heightmap": heightmap})
    if key in PATCH_TRIES:
        mods += spread(PATCH_TRIES[key], 7, 3)
    PLACED[name] = {"feature": f"{ID}:{key}", "placement": mods}
    return f"{ID}:{name}"


def height_range(low, high):
    return {
        "type": "minecraft:height_range",
        "height": {
            "type": "minecraft:uniform",
            "min_inclusive": {"absolute": low},
            "max_inclusive": {"absolute": high},
        },
    }


for key, kind in TREE_KINDS.items():
    FEATURES[key] = tree_feature(kind)
for key, (state, tries) in PLANT_PATCHES.items():
    FEATURES[key] = patch_feature(key, state, tries)
for key, (block, tries) in VANILLA_PATCHES.items():
    FEATURES[key] = patch_feature(key, block, tries)
FEATURES["tf_small"] = {"type": f"{ID}:small"}
FEATURES["tf_hanging_roots"] = {"type": f"{ID}:hanging_roots"}
FEATURES["tf_canopy_mushroom"] = {"type": f"{ID}:canopy_mushroom"}
FEATURES["tf_plant_roots"] = {"type": f"{ID}:plant_roots"}
FEATURES["tf_wood_roots"] = {"type": f"{ID}:wood_roots"}
FEATURES["tf_cave_stalactite"] = {"type": f"{ID}:cave_stalactite"}
FEATURES["tf_mycelium_blob"] = {
    "type": "minecraft:disk",
    "state_provider": {"id": "minecraft:mycelium"},
    "target": {"type": "minecraft:matching_blocks", "blocks": ["minecraft:dirt", "minecraft:grass_block"]},
    "radius": {"type": "minecraft:uniform", "min_inclusive": 2, "max_inclusive": 4},
    "half_height": 1,
}
for name, block, size, _count, low, high in ORES:
    FEATURES[f"tf_ore_{name}"] = {
        "type": "minecraft:ore",
        "size": size,
        "discard_chance_on_air_exposure": 0.0,
        "targets": [
            {
                "target": {"predicate_type": "minecraft:tag_match", "tag": STONE_REPLACEABLE},
                "state": block,
            }
        ],
    }


FEATURES["tf_canopy_select"] = {
    "type": "minecraft:random_selector",
    "features": [{"chance": 1 / 24, "feature": placed("tf_huge_canopy", 1)}],
    "default": placed("tf_canopy", 1),
}


BIOMES = [
    # id, name, colour, temperature, downfall, precipitation, water, fog, features (step, key, count, chance)
    ("twilight_lake", "Twilight Lake", 0x0000FF, 0.66, 1.0, False, 0x0000FF, FOG,
     []),
    ("lake_border", "Lake Border", 0x3F5F2A, 0.7, 0.9, False, WATER, FOG,
     [(VEG, "tf_oak", 3, None), (VEG, "tf_grass", 4, None)]),
    ("twilight_forust", "Twilight Forust", 0x005500, 0.7, 0.8, False, WATER, FOG,
     [(VEG, "tf_oak", 10, None), (VEG, "tf_canopy_select", 1, None), (VEG, "tf_grass", 2, None)]),
    ("dense_twilight_forest", "Dense Twilight Forust", 0x005522, 0.7, 0.8, False, WATER, FOG,
     [(VEG, "tf_oak", 25, None), (VEG, "tf_grass", 15, None)]),
    ("major_feature", "Major Feature", 0x445533, 0.7, 0.6, False, WATER, FOG,
     [(VEG, "tf_oak", 6, None), (VEG, "tf_grass", 2, None)]),
    ("minor_feature", "Minor Feature", 0x4D6639, 0.7, 0.7, False, WATER, FOG,
     [(VEG, "tf_oak", 8, None), (VEG, "tf_grass", 2, None)]),
    ("highlands", "Highlands", 0x556644, 0.6, 0.4, False, WATER, FOG,
     [(VEG, "tf_oak", 10, None), (VEG, "tf_grass", 2, None)]),
    ("mushrooms", "Mushrooms", 0x446622, 0.7, 0.8, False, WATER, FOG,
     [(VEG, "tf_oak", 8, None), (VEG, "tf_mushroom", 8, None), (VEG, "tf_canopy_mushroom", 1, 5)]),
    ("twilight_swamp", "Twilight Swamp", 0x334422, 0.8, 0.9, False, 0xE0FFAE, FOG,
     [(VEG, "tf_mangrove", 3, None), (VEG, "tf_dead_bush", 1, None), (VEG, "tf_mushroom", 8, None)]),
    ("twilight_stream", "Twilight Stream", 0x3253B7, 0.5, 1.0, False, 0x3253B7, FOG,
     []),
    ("snowy_forest", "Snowy Forest", 0xCCFFFF, 0.125, 0.9, True, WATER, FOG,
     [(VEG, "tf_oak", 7, None), (VEG, "tf_grass", 1, None)]),
    ("glacier", "Glacier", 0x7777BB, 0.0, 0.1, True, WATER, FOG,
     [(VEG, "tf_oak", 1, None)]),
    ("twilight_clearing", "Twilight Clearing", 0x349B34, 0.8, 0.4, False, WATER, FOG,
     [(VEG, "tf_grass", 10, None)]),
    ("clearing_border", "Clearing Border", 0x349B34, 0.8, 0.5, False, WATER, FOG,
     [(VEG, "tf_grass", 6, None), (VEG, "tf_oak", 2, None)]),
    ("lots_of_mushrooms", "Lots of Mushrooms", 0x663322, 0.8, 1.0, False, WATER, FOG,
     [(VEG, "tf_oak", 1, None), (VEG, "tf_mushroom", 12, None), (VEG, "tf_mycelium_blob", 3, None)]),
    ("dark_forest", "Dark Forest", 0x003311, 0.7, 0.8, False, WATER, FOG,
     [(VEG, "tf_darkwood", 5, None), (VEG, "tf_oak", 10, None), (VEG, "tf_mushroom", 1, None), (VEG, "tf_dead_bush", 10, None)]),
    ("enchanted_forest", "Enchanted Forest", 0x115566, 0.7, 0.8, False, WATER, FOG,
     [(VEG, "tf_rainboak", 1, 15), (VEG, "tf_grass", 15, None)]),
    ("fire_swamp", "Fire Swamp", 0x42231A, 1.0, 0.4, False, 0x6C2C2C, 0x572E23,
     [(VEG, "tf_oak", 3, None), (VEG, "tf_dead_bush", 2, None), (VEG, "tf_mushroom", 8, None)]),
]

CARVERS = ["minecraft:cave", "minecraft:cave_extra_underground", "minecraft:canyon"]


def spawns_for(bid):
    return {
        "creature" if category == "animal" else category: [
            {"type": f"{ID}:{name}", "count": hi if lo == hi else {"type": "minecraft:uniform", "min_inclusive": lo, "max_inclusive": hi}, "weight": weight}
            for name, weight, lo, hi in rows
        ]
        for category, rows in biome_spawns(bid).items()
    }


def biome_json(bid, colour, temp, down, precip, water, fog, feats):
    steps = [[] for _ in STEPS]
    for step, key, count, chance in feats:
        if count:
            steps[step].append(placed(key, count, chance=chance))
    return {
        "has_precipitation": precip,
        "temperature": temp,
        "downfall": down,
        "effects": {
            "water_color": f"#{water:06x}",
            "foliage_color": f"#{colour:06x}",
            "grass_color": f"#{colour:06x}",
        },
        "attributes": {
            "minecraft:visual/sky_color": f"#{SKY:06x}",
            "minecraft:visual/fog_color": f"#{fog:06x}",
            "minecraft:visual/water_fog_color": f"#{water:06x}",
            "minecraft:gameplay/natural_mob_spawns": {
                "argument": {"spawn_costs": {}, "spawns_by_category": spawns_for(bid)},
            },
        },
        "carvers": CARVERS,
        "features": steps,
    }


def ore_placements():
    out = []
    for name, _block, _size, count, low, high in ORES:
        key = f"tf_ore_{name}"
        out.append(placed(key, count, height=height_range(low, high)))
    return out


ORE_ROWS = ore_placements()


def clear(folder):
    for path in folder.glob("*.json"):
        path.unlink()


def main():
    for bid, name, colour, temp, down, precip, water, fog, feats in BIOMES:
        obj = biome_json(bid, colour, temp, down, precip, water, fog, feats)
        if feats:
            obj["features"][VEG].append(placed("tf_small", 1, chance=6))
            obj["features"][STEPS.index("underground_decoration")].append(
                placed("tf_hanging_roots", 3, height=height_range(64, 64))
            )
            obj["features"][STEPS.index("underground_decoration")].append(
                placed("tf_plant_roots", 12, height=height_range(64, 64))
            )
            obj["features"][STEPS.index("underground_decoration")].append(
                placed("tf_wood_roots", 4, height=height_range(64, 64))
            )
            obj["features"][STEPS.index("underground_decoration")].append(
                placed("tf_cave_stalactite", 8, height=height_range(16, 48))
            )
            obj["features"][VEG].append(placed("tf_hollow", 1, chance=24))
        for ore in ORE_ROWS:
            obj["features"][ORE].append(ore)
        write(DATA / "worldgen/biome" / f"{bid}.json", obj)

    for folder in ("worldgen/feature", "worldgen/placed_feature", "dimension", "dimension_type"):
        clear(DATA / folder)
    for key, obj in FEATURES.items():
        write(DATA / "worldgen/feature" / f"{key}.json", obj)
    for name, obj in PLACED.items():
        write(DATA / "worldgen/placed_feature" / f"{name}.json", obj)

    lang = {f"biome.{ID}.{bid}": name for bid, name, *_ in BIOMES}
    lang[f"dimension.{ID}.{ID}"] = "Twilight Forust"
    LANG.parent.mkdir(parents=True, exist_ok=True)
    LANG.write_text(json.dumps(lang, indent=2) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
