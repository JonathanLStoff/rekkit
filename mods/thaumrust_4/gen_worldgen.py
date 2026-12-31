import json
import pathlib

ROOT = pathlib.Path(__file__).resolve().parent
DATA = ROOT / "content/data/thaumrust_4"
ID = "thaumrust_4"
STONE_REPLACEABLE = "minecraft:stone_ore_replaceables"

INFUSED = ["air", "fire", "water", "earth", "order", "entropy"]

PATCHES = []

ORES = [
    ("cinnabar_ore", 6, 18, (0, 50)),
    ("amber_bearing_stone", 6, 20, (20, 90)),
]
ORES += [(f"{name}_infused_stone", 6, 1, (0, 60)) for name in INFUSED]

OWN_ORES = [f"{ID}:{name}" for name, *_ in ORES]

VANILLA_ORES = [
    "minecraft:ore_dirt",
    "minecraft:ore_gravel",
    "minecraft:ore_granite_upper",
    "minecraft:ore_granite_lower",
    "minecraft:ore_diorite_upper",
    "minecraft:ore_diorite_lower",
    "minecraft:ore_andesite_upper",
    "minecraft:ore_andesite_lower",
    "minecraft:ore_tuff",
    "minecraft:ore_coal_upper",
    "minecraft:ore_coal_lower",
    "minecraft:ore_iron_upper",
    "minecraft:ore_iron_middle",
    "minecraft:ore_iron_small",
    "minecraft:ore_gold",
    "minecraft:ore_gold_lower",
    "minecraft:ore_redstone",
    "minecraft:ore_redstone_lower",
    "minecraft:ore_diamond",
    "minecraft:ore_diamond_medium",
    "minecraft:ore_diamond_large",
    "minecraft:ore_diamond_buried",
    "minecraft:ore_lapis",
    "minecraft:ore_lapis_buried",
    "minecraft:ore_copper",
    "minecraft:underwater_magma",
    "minecraft:disk_sand",
    "minecraft:disk_clay",
    "minecraft:disk_gravel",
]


def write(path, obj):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(obj, indent=2) + "\n", encoding="utf-8")


def height_range(low, high):
    return {
        "type": "minecraft:height_range",
        "height": {
            "type": "minecraft:uniform",
            "min_inclusive": {"absolute": low},
            "max_inclusive": {"absolute": high},
        },
    }


def write_ore(name, size, count, span):
    block = f"{ID}:{name}"
    feature = {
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
    write(DATA / "worldgen/feature" / f"{name}.json", feature)
    placed = {
        "feature": f"{ID}:{name}",
        "placement": [
            {"type": "minecraft:count", "count": count},
            {"type": "minecraft:in_square"},
            height_range(*span),
            {"type": "minecraft:biome"},
        ],
    }
    write(DATA / "worldgen/placed_feature" / f"{name}.json", placed)


def write_patch(name, block, tries, spread, span, under):
    feature = {"type": "minecraft:simple_block", "to_place": {"id": f"{ID}:{block}"}}

    def axis(n):
        return {"type": "minecraft:trapezoid", "min": -n, "max": n, "plateau": 0}

    predicates = [{"type": "minecraft:matching_block_tag", "tag": "minecraft:air"}]
    if under:
        predicates.append({"type": "minecraft:matching_block_tag", "offset": [0, -1, 0], "tag": under})
    write(DATA / f"worldgen/feature/{name}_patch.json", feature)
    placed = {
        "feature": f"{ID}:{name}_patch",
        "placement": [
            {"type": "minecraft:in_square"},
            height_range(*span),
            {"type": "minecraft:biome"},
            {"type": "minecraft:count", "count": tries},
            {"type": "minecraft:offset", "x": axis(spread), "y": axis(1), "z": axis(spread)},
            {
                "type": "minecraft:block_predicate_filter",
                "predicate": {"type": "minecraft:all_of", "predicates": predicates},
            },
        ],
    }
    write(DATA / f"worldgen/placed_feature/{name}_patch.json", placed)
    return f"{ID}:{name}_patch"


def write_patches():
    write_patch("shimmerleaf", "shimmerleaf", 8, 3, (50, 128), "minecraft:dirt")
    write_patch("cinderpearl", "cinderpearl", 6, 3, (50, 128), "minecraft:sand")
    write_patch("vishroom", "vishroom", 6, 3, (40, 128), "minecraft:dirt")
    PATCHES.append(("shimmerleaf", "is_magical_forest", "vegetal_decoration"))
    PATCHES.append(("cinderpearl", "is_desert", "vegetal_decoration"))
    PATCHES.append(("vishroom", "is_magical_forest", "vegetal_decoration"))
    fibres = write_patch("fibrous_taint", "fibrous_taint", 10, 3, (50, 128), "minecraft:dirt")
    blobs = write_patch("crusted_taint", "crusted_taint", {"type": "minecraft:uniform", "min_inclusive": 0, "max_inclusive": 2}, 3, (50, 128), None)
    write_patch("mana_pod", "mana_pod", 10, 8, (64, 64), None)
    return fibres, blobs


def write_trees():
    for wood, rarity, biome in (("greatwood", 25, "is_forest"), ("silverwood", 60, None)):
        write(DATA / f"worldgen/feature/{wood}_tree.json", {"type": f"{ID}:tree", "wood": wood})
        placed = {
            "feature": f"{ID}:{wood}_tree",
            "placement": [
                {"type": "minecraft:rarity_filter", "chance": rarity},
                {"type": "minecraft:in_square"},
                {"type": "minecraft:heightmap", "heightmap": "OCEAN_FLOOR"},
                {"type": "minecraft:biome"},
            ],
        }
        write(DATA / f"worldgen/placed_feature/{wood}_tree.json", placed)
        if biome:
            write(
                DATA / f"neoforge/biome_modifier/{wood}_tree.json",
                {
                    "type": "neoforge:add_features",
                    "biomes": f"#minecraft:{biome}",
                    "features": [f"{ID}:{wood}_tree"],
                    "step": "vegetal_decoration",
                },
            )
    for wood, rarity in (("silverwood", 14), ("greatwood", 10)):
        placed = {
            "feature": f"{ID}:{wood}_tree",
            "placement": [
                {"type": "minecraft:rarity_filter", "chance": rarity},
                {"type": "minecraft:in_square"},
                {"type": "minecraft:heightmap", "heightmap": "OCEAN_FLOOR"},
                {"type": "minecraft:biome"},
            ],
        }
        write(DATA / f"worldgen/placed_feature/{wood}_forest_tree.json", placed)
    (DATA / "neoforge/biome_modifier/silverwood_tree.json").unlink(missing_ok=True)


def write_nodes():
    write(DATA / "worldgen/feature/wild_node.json", {"type": f"{ID}:node", "aura": 40, "rarity": 25, "block": "aura_node"})
    placed = {
        "feature": f"{ID}:wild_node",
        "placement": [
            {"type": "minecraft:rarity_filter", "chance": 16},
            {"type": "minecraft:in_square"},
            {"type": "minecraft:heightmap", "heightmap": "WORLD_SURFACE"},
            {"type": "minecraft:biome"},
        ],
    }
    write(DATA / "worldgen/placed_feature/wild_node.json", placed)
    write(
        DATA / "neoforge/biome_modifier/wild_node.json",
        {
            "type": "neoforge:add_features",
            "biomes": "#minecraft:is_overworld",
            "features": [f"{ID}:wild_node"],
            "step": "vegetal_decoration",
        },
    )


def write_modifiers():
    write(
        DATA / "neoforge/biome_modifier/ores.json",
        {
            "type": "neoforge:add_features",
            "biomes": "#minecraft:is_overworld",
            "features": OWN_ORES,
            "step": "underground_ores",
        },
    )
    for name, biome_tag, step in PATCHES:
        write(
            DATA / f"neoforge/biome_modifier/{name}.json",
            {
                "type": "neoforge:add_features",
                "biomes": f"#{ID}:{biome_tag}",
                "features": [f"{ID}:{name}_patch"],
                "step": step,
            },
        )
    write(DATA / "tags/worldgen/biome/is_magical_forest.json", {"values": [f"{ID}:magical_forest"]})
    write(DATA / "tags/worldgen/biome/is_taint.json", {"values": [f"{ID}:taint"]})
    write(DATA / "tags/worldgen/biome/is_desert.json", {"values": ["minecraft:desert"]})


def common_underground():
    return {
        1: ["minecraft:lake_lava_underground", "minecraft:lake_lava_surface"],
        2: ["minecraft:amethyst_geode"],
        3: ["minecraft:monster_room", "minecraft:monster_room_deep"],
        6: VANILLA_ORES + OWN_ORES,
        8: ["minecraft:spring_water", "minecraft:spring_lava"],
    }


def features_for(name, fibres, blobs):
    steps = common_underground()
    vegetal = [f"{ID}:wild_node"]
    if name == "magical_forest":
        vegetal = [
            f"{ID}:silverwood_forest_tree",
            f"{ID}:greatwood_forest_tree",
            "minecraft:forest_flowers",
            "minecraft:flower_default",
            "minecraft:patch_grass_forest",
            "minecraft:brown_mushroom_normal",
            "minecraft:red_mushroom_normal",
            "minecraft:huge_brown_mushroom",
            "minecraft:huge_red_mushroom",
            f"{ID}:mana_pod_patch",
            f"{ID}:wild_node",
        ]
    elif name == "taint":
        vegetal = [fibres, blobs, f"{ID}:silverwood_tree", f"{ID}:wild_node"]
    elif name == "eerie":
        vegetal = [f"{ID}:silverwood_tree", f"{ID}:wild_node"]
    steps[9] = vegetal
    return [steps.get(index, []) for index in range(11)]


BIOMES = {
    "taint": {
        "temperature": 0.9,
        "downfall": 0.4,
        "sky": 8144127,
        "fog": 0x3B1B4A,
        "water": 13373832,
        "water_fog": 0x2A1238,
        "grass": 7160201,
        "foliage": 8154503,
        "monster": [],
        "creature": [],
    },
    "magical_forest": {
        "temperature": 0.7,
        "downfall": 0.8,
        "sky": 0x9FC8FF,
        "fog": 0xB8DCFF,
        "water": 0x3F7FD9,
        "water_fog": 0x2B5FB0,
        "grass": 5635969,
        "foliage": 6750149,
        "monster": [("minecraft:witch", 3, 1, 1), ("minecraft:enderman", 3, 1, 1), ("wisp", 10, 1, 2)],
        "creature": [("minecraft:wolf", 2, 1, 3), ("minecraft:horse", 2, 1, 3)],
    },
    "eerie": {
        "temperature": 0.5,
        "downfall": 0.5,
        "sky": 2237081,
        "fog": 0x4B5A6B,
        "water": 3035999,
        "water_fog": 0x1E2F3A,
        "grass": 4212800,
        "foliage": 4215616,
        "monster": [
            ("minecraft:witch", 8, 1, 1),
            ("minecraft:enderman", 4, 1, 1),
            ("brainy_zombie", 32, 1, 1),
            ("wisp", 3, 1, 1),
            ("eldritch_guardian", 1, 1, 1),
        ],
        "creature": [("minecraft:bat", 3, 1, 1)],
    },
}

GROUPS = (("monster", "monster"), ("creature", "creature"))


def spawn_entries(rows):
    return [
        {"type": name if ":" in name else f"{ID}:{name}", "weight": weight, "minCount": low, "maxCount": high}
        for name, weight, low, high in rows
    ]


def write_biomes(fibres, blobs):
    for name, spec in BIOMES.items():
        spawns = {}
        for group, _ in GROUPS:
            if spec[group]:
                spawns["ambient" if group == "creature" and spec[group][0][0] == "minecraft:bat" else group] = [
                    {
                        "type": row["type"],
                        "weight": row["weight"],
                        "count": row["minCount"]
                        if row["minCount"] == row["maxCount"]
                        else {
                            "type": "minecraft:uniform",
                            "min_inclusive": row["minCount"],
                            "max_inclusive": row["maxCount"],
                        },
                    }
                    for row in spawn_entries(spec[group])
                ]
        write(
            DATA / f"worldgen/biome/{name}.json",
            {
                "has_precipitation": True,
                "temperature": spec["temperature"],
                "downfall": spec["downfall"],
                "attributes": {
                    "minecraft:visual/sky_color": f"#{spec['sky']:06x}",
                    "minecraft:visual/fog_color": f"#{spec['fog']:06x}",
                    "minecraft:visual/water_fog_color": f"#{spec['water_fog']:06x}",
                    "minecraft:gameplay/natural_mob_spawns": {
                        "argument": {"spawn_costs": {}, "spawns_by_category": spawns},
                        "modifier": "overlay",
                    },
                },
                "effects": {
                    "water_color": f"#{spec['water']:06x}",
                    "grass_color": f"#{spec['grass']:06x}",
                    "foliage_color": f"#{spec['foliage']:06x}",
                },
                "carvers": ["minecraft:cave", "minecraft:cave_extra_underground", "minecraft:canyon"],
                "features": features_for(name, fibres, blobs),
            },
        )


def main():
    for name, size, count, span in ORES:
        write_ore(name, size, count, span)
    fibres, blobs = write_patches()
    write_biomes(fibres, blobs)
    write_trees()
    write_nodes()
    write_modifiers()


if __name__ == "__main__":
    main()
