import json
import pathlib

ROOT = pathlib.Path(__file__).resolve().parents[2]
WORLDGEN = ROOT / "mods/rustybiomes_xl/content/data/rustybiomes_xl/worldgen"
SLICE = ROOT / "target/fleet/slices/ebxl-own-features.json"
NS = "rustybiomes_xl"
AUTUMN = [("brown_autumn", 90), ("orange_autumn", 90), ("purple_autumn", 90), ("yellow_autumn", 90)]
AUTUMN_BIG = [("brown_autumn_big", 10), ("orange_autumn_big", 10), ("purple_autumn_big", 10), ("yellow_autumn_big", 10)]
OAK = ("minecraft:oak", 90)
BIG_OAK = ("minecraft:fancy_oak", 10)
NO_SUFFIX = {"minecraft:jungle_bush", "minecraft:jungle_tree"}

STRAY_TREE = 10

TREES = {
    "alpine": (7, [("fir", 100)]),
    "autumn_woods": (9, AUTUMN + AUTUMN_BIG + [OAK, BIG_OAK]),
    "birch_forest": (7, [("minecraft:oak", 99), ("minecraft:fancy_oak", 1), ("minecraft:birch", 9900)]),
    "extreme_jungle": (50, [("minecraft:fancy_oak", 2), ("minecraft:jungle_bush", 9), ("minecraft:mega_jungle_tree", 3), ("minecraft:jungle_tree", 6)]),
    "forested_hills": (7, [OAK, BIG_OAK]),
    "forested_island": (7, [OAK, BIG_OAK]),
    "green_swamplands": (4, [("minecraft:oak", 20), ("swamp", 80)]),
    "mini_jungle": (15, [("swamp", 100), ("minecraft:oak", 1), ("minecraft:fancy_oak", 99)]),
    "mountain_taiga": (10, [("minecraft:spruce", 50), ("minecraft:pine", 100)]),
    "pine_forest": (10, [("minecraft:spruce", 50), ("minecraft:pine", 100)]),
    "rainforest": (7, [("minecraft:birch", 2), ("minecraft:oak", 149997), ("minecraft:fancy_oak", 49999)]),
    "redwood_forest": (17, [("redwood", 100)]),
    "lush_redwoods": (17, [("redwood", 50), ("fir", 50)]),
    "snow_forest": (8, [OAK, BIG_OAK]),
    "snowy_rainforest": (17, [("huge_fir", 200), ("fir", 100)]),
    "temperate_rainforest": (17, [("huge_fir", 200), ("fir", 100)]),
    "woodlands": (8, [OAK, BIG_OAK]),
    "savanna": (0, [("acacia", 100)]),
    "shrubland": (0, [("minecraft:jungle_bush", 100)]),
    **{biome: (0, [OAK, BIG_OAK]) for biome in (
        "glacier", "green_hills", "ice_wasteland", "marsh", "meadow", "mountainous_desert", "mountain_ridge", "tundra", "wasteland")},
}

PLANTS = {
    "autumn_woods": [("autumn_shrub", 2, 64), ("toadstool", 2, 64)],
    "snowy_rainforest": [("toadstool", 2, 64)],
    "temperate_rainforest": [("toadstool", 2, 64)],
    "tundra": [("toadstool", 2, 64)],
    "green_hills": [("buttercup", 3, 64), ("calla_lily", 3, 64)],
    "green_swamplands": [("hydrangea", 1, 64), ("root", 5, 10), ("leaf_pile", 2, 128), ("cat_tail", 1, 20)],
    "lush_redwoods": [("root", 5, 10), ("leaf_pile", 2, 128)],
    "mountain_ridge": [("tiny_cactus", 62, 10), ("leaf_pile", 2, 128)],
    "savanna": [("purple_flower", 15, 64)],
    "wasteland": [("minecraft:short_grass", 1, 128)],
    "woodlands": [("leaf_pile", 2, 128)],
}

SURFACE = {
    "alpine": ("minecraft:stone", "minecraft:stone"),
    "glacier": ("minecraft:snow_block", "minecraft:ice"),
    "ice_wasteland": ("minecraft:snow_block", "minecraft:snow_block"),
    "mountainous_desert": ("minecraft:sand", "minecraft:sand"),
    "mountain_ridge": ("minecraft:red_sand", "minecraft:red_sandstone"),
    "wasteland": ("rustybiomes_xl:cracked_sand", "minecraft:sand"),
}

STEP_TREES = "vegetal_decoration"
STEP_PLANTS = "vegetal_decoration"
STEP_SURFACE = "raw_generation"


def feature_ref(name):
    if ":" not in name:
        return f"{NS}:tree_{name}"
    return name if name in NO_SUFFIX else f"{name}_checked"


def weighted(entries):
    total = sum(weight for _, weight in entries)
    chosen = []
    remaining = total
    for index, (feature, weight) in enumerate(entries):
        if index == len(entries) - 1:
            return {"features": chosen, "default": feature}
        chosen.append({"chance": weight / remaining, "feature": feature})
        remaining -= weight
    return {"features": chosen, "default": ""}


def write(kind, name, obj):
    folder = WORLDGEN / kind
    if "config" in obj:
        obj = {"type": obj["type"], **obj["config"]}
    folder.mkdir(parents=True, exist_ok=True)
    (folder / f"{name}.json").write_text(json.dumps(obj, indent=2) + "\n", encoding="utf-8")


def inner(feature, placement):
    return {"feature": feature, "placement": placement}


def tree_placement(kind):
    placement = [{"type": "minecraft:heightmap", "heightmap": "OCEAN_FLOOR"}]
    if kind != "swamp":
        placement.append({"type": "minecraft:surface_water_depth_filter", "max_water_depth": 0})
    return placement


def placed(feature, count):
    return {
        "feature": feature,
        "placement": [
            {"type": "minecraft:count", "count": count} if count else rarity(STRAY_TREE),
            {"type": "minecraft:in_square"},
            {"type": "minecraft:heightmap", "heightmap": "WORLD_SURFACE"},
            {"type": "minecraft:biome"},
        ],
    }


def rarity(chance):
    return {"type": "minecraft:rarity_filter", "chance": chance}


def spread(*extra):
    return [*extra, {"type": "minecraft:in_square"}, {"type": "minecraft:biome"}]


def uniform(low, high):
    return {"type": "minecraft:uniform", "min_inclusive": low, "max_inclusive": high}


def heights(low, high):
    return {"type": "minecraft:height_range", "height": uniform({"absolute": low}, {"absolute": high})}


def ore_config(block, size):
    return {
        "type": "minecraft:ore",
        "config": {
            "targets": [{"target": {"predicate_type": "minecraft:tag_match", "tag": "minecraft:base_stone_overworld"}, "state": block}],
            "size": size,
            "discard_chance_on_air_exposure": 0.0,
        },
    }


def quicksand_config():
    return {
        "type": "minecraft:disk",
        "config": {
            "state_provider": {"id": f"{NS}:quicksand"},
            "target": {"type": "minecraft:matching_blocks", "blocks": ["minecraft:sand", "minecraft:grass_block", "minecraft:dirt"]},
            "radius": 1,
            "half_height": 1,
        },
    }


def add_extra(table, biome, step, name, feature, placement):
    if isinstance(feature, dict):
        write("feature", name, feature)
        feature = f"{NS}:{name}"
    write("placed_feature", name, inner(feature, placement))
    table.setdefault(biome, {}).setdefault(step, []).append(f"{NS}:{name}")


def add_extras(table):
    height_count = {"type": "minecraft:count", "count": 1}
    add_extra(table, "mountain_ridge", "underground_ores", "ore_emerald", "minecraft:ore_emerald",
              [{"type": "minecraft:count", "count": uniform(3, 8)}, {"type": "minecraft:in_square"}, heights(4, 31), {"type": "minecraft:biome"}])
    add_extra(table, "mountain_ridge", "underground_ores", "ore_silverfish", ore_config("minecraft:infested_stone", 8),
              [{"type": "minecraft:count", "count": 7}, {"type": "minecraft:in_square"}, heights(0, 63), {"type": "minecraft:biome"}])
    add_extra(table, "extreme_jungle", "vegetal_decoration", "vines", "minecraft:vines",
              [{"type": "minecraft:count", "count": 50}, {"type": "minecraft:in_square"},
               {"type": "minecraft:height_range", "height": {"type": "minecraft:constant", "value": {"absolute": 64}}}, {"type": "minecraft:biome"}])
    add_extra(table, "mini_jungle", "raw_generation", "quicksand", quicksand_config(),
              [height_count, {"type": "minecraft:in_square"}, {"type": "minecraft:heightmap", "heightmap": "WORLD_SURFACE"}, {"type": "minecraft:biome"}])
    add_extra(table, "mountainous_desert", "vegetal_decoration", "desert_well", "minecraft:desert_well",
              spread(rarity(1000), {"type": "minecraft:heightmap", "heightmap": "WORLD_SURFACE"}))
    for biome in ("extreme_jungle", "mini_jungle", "temperate_rainforest"):
        add_extra(table, biome, "vegetal_decoration", "melon_patch", "minecraft:melon",
                  spread(rarity(48), {"type": "minecraft:heightmap", "heightmap": "WORLD_SURFACE"}))
    once = {"type": "minecraft:count", "count": 1}
    add_extra(table, "marsh", "vegetal_decoration", "marsh_grass", {"type": f"{NS}:marsh", "config": {"mode": "grass", "walks": 127}}, [once, *spread()])
    add_extra(table, "marsh", "vegetal_decoration", "marsh_dirt", {"type": f"{NS}:marsh", "config": {"mode": "dirt", "walks": 128}}, [once, *spread()])
    add_extra(table, "mountain_ridge", "vegetal_decoration", "oasis", {"type": f"{NS}:oasis", "config": {"tries": 40}}, [once, *spread()])


def print_trees():
    print(f"{'biome':24} {'trees/chunk':>11}  entries (weight)")
    for biome, (count, entries) in TREES.items():
        print(f"{biome:24} {count:>11}  " + ", ".join(f"{name}({weight})" for name, weight in entries))


def build_trees(table):
    kinds = sorted({k for _, entries in TREES.values() for k, _ in entries if ":" not in k})
    for kind in sorted({*kinds, "huge_fir", "legend_oak"}):
        write("feature", f"tree_{kind}", {"type": f"{NS}:tree", "config": {"kind": kind}})
        write("placed_feature", f"tree_{kind}", inner(f"{NS}:tree_{kind}", tree_placement(kind)))
    for biome, (count, entries) in TREES.items():
        name = f"{biome}_trees"
        write("feature", name, {"type": "minecraft:random_selector", "config": weighted([(feature_ref(k), w) for k, w in entries])})
        write("placed_feature", name, placed(f"{NS}:{name}", count))
        table.setdefault(biome, {}).setdefault(STEP_TREES, []).append(f"{NS}:{name}")


def build_plants(table):
    for biome, calls in PLANTS.items():
        names = []
        for block, count, tries in calls:
            block_id = block if ":" in block else f"{NS}:{block}"
            short = f"{biome}_patch_{block.split(':')[-1]}"
            cat_tail = block == "cat_tail"
            config = {"block": block_id, "tries": tries, "spread": 3 if cat_tail else 7, "vspread": 3, "beside_water": int(cat_tail)}
            write("feature", short, {"type": f"{NS}:patch", "config": config})
            write("placed_feature", short, inner(f"{NS}:{short}", []))
            names.append((f"{NS}:{short}", count))
        name = f"{biome}_plants"
        write("feature", name, {"type": "minecraft:random_selector", "config": weighted(names)})
        write("placed_feature", name, placed(f"{NS}:{name}", sum(c for _, c in names)))
        table.setdefault(biome, {}).setdefault(STEP_PLANTS, []).append(f"{NS}:{name}")


def build_surfaces(table):
    for biome, (top, filler) in SURFACE.items():
        name = f"surface_{biome}"
        write("feature", name, {"type": f"{NS}:surface", "config": {"top": top, "filler": filler, "depth": 3}})
        write("placed_feature", name, placed(f"{NS}:{name}", 1))
        table.setdefault(biome, {}).setdefault(STEP_SURFACE, []).append(f"{NS}:{name}")


def build():
    table = {}
    build_trees(table)
    build_plants(table)
    build_surfaces(table)
    add_extras(table)
    return table


def main():
    table = build()
    SLICE.parent.mkdir(parents=True, exist_ok=True)
    SLICE.write_text(json.dumps(table, indent=2) + "\n", encoding="utf-8")
    for biome in sorted(table):
        for step, names in table[biome].items():
            print(f"{biome:24} {step:24} {', '.join(names)}")


if __name__ == "__main__":
    main()
