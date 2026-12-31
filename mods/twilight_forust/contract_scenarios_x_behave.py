from contract_scenarios_x_items2 import base, craft, has, setup, shapeless

ORE_MAGNET = "twilight_forust:ore_magnet"
CRUMBLE = "twilight_forust:crumble_horn"
FIERY_BLOOD = "twilight_forust:fiery_blood"
NAGA_SCALE = "twilight_forust:naga_scale"
MAGIC_MAP = "twilight_forust:magic_map"
MAZE_MAP = "twilight_forust:maze_map"
BLANK_MAGIC = "twilight_forust:blank_magic_map"
BLANK_MAZE = "twilight_forust:blank_maze_map"
BLANK_ORE = "twilight_forust:blank_maze_ore_map"
BUILT_TOWER = "twilight_forust:built_tower_block"
IRON_ORE = "minecraft:iron_ore"
STONE = "minecraft:stone"
CRACKED_BRICKS = "minecraft:cracked_stone_bricks"
BRICKS = "minecraft:stone_bricks"
GOLD_BLOCK = "minecraft:gold_block"
DIAMOND_BLOCK = "minecraft:diamond_block"
IRON_BLOCK = "minecraft:iron_block"
TNT = "minecraft:tnt"
DIRT = "minecraft:dirt"
AIR = "minecraft:air"

SPEC = "planning/mods/twilight_forust.partB.md"


def ore_magnet_pull():
    return {
        "name": "ore magnet pulls a buried iron ore block to the first stone block on its ray after 10 ticks",
        "level": 2,
        "covers": ["pull after 10 ticks", "durability 12 per block moved"],
        "text": f"{SPEC} section 5 (Ore Magnet pull rule): the ray runs through blocks to the first ore; the first natural ground block passed is the destination; the vein shifts by the offset from ore to ground; stone fills each vacated cell.",
        "steps": setup(ORE_MAGNET)
        + [
            {"setblock": [0, 1, 2, STONE]},
            {"setblock": [0, 1, 6, IRON_ORE]},
            {"wait": 5},
            {"use_item": 1.0},
            {"wait": 20},
            {"expect_block": [0, 1, 2, IRON_ORE]},
            {"expect_block": [0, 1, 6, STONE]},
            has("weapon.mainhand", f"{ORE_MAGNET}[minecraft:damage=1]"),
        ],
    }


def crumble_box():
    layer = ["BBBBB"] * 5
    return {
        "name": "crumble horn cracks stone bricks in the box 3 ahead",
        "level": 2,
        "covers": ["4x4x4 box 3 ahead every 5 ticks"],
        "text": f"{SPEC} section 1 (ItemTFCrumbleHorn): from tick 10, every 5 ticks, a 4x4x4 box 3 blocks ahead; stone brick meta 0 becomes meta 2 at 1/5.",
        "area": [6, 8],
        "steps": setup(CRUMBLE)
        + [
            {"build": {"layers": [layer] * 5, "key": {"B": BRICKS}, "at": [-2, 0, 0]}},
            {"wait": 5},
            {"use_item": 3.0},
            {"wait": 10},
            {"expect_blocks": [-2, 0, 0, 2, 4, 4, CRACKED_BRICKS, ">=1"]},
        ],
    }


def loot_roll(name, key, table, item, low, high, level, covers):
    return {
        "name": name,
        "level": level,
        "covers": covers,
        "text": f"{SPEC} section 1 and the loot table {table}: one roll of the drop, a count from {low} to {high}.",
        "steps": base()
        + [
            {"command": f"loot give @s loot {table}"},
            {"wait": 5},
            {"expect_item": [item, f">={low}"]},
            {"expect_item": [item, f"<={high}"]},
        ],
    }


def leaf_sapling(block, sapling, rolls, low, high, level, covers):
    return {
        "name": f"{block} drops its sapling at the original's rate",
        "level": level,
        "covers": covers,
        "text": f"{SPEC} section 3 and planning/mods/twilight_forust.partA2.md: a sapling roll on each leaf break, 1 in 40 (1 in 20 for mangrove).",
        "steps": base()
        + [{"command": f"loot give @s loot twilight_forust:blocks/{block}"} for _ in range(rolls)]
        + [
            {"expect_item": [sapling, f">={low}"]},
            {"expect_item": [sapling, f"<={high}"]},
        ],
    }


OWNED = {
    "ctl": ["command", 'data merge block {x} {y} {z} {owner:"[1000000,100,1000000]"}'],
    "at": [0, 1, 0],
    "expect": "(?i)modified",
}


def tower_blast():
    return {
        "name": "built tower block survives a tnt blast beside it",
        "level": 1,
        "covers": ["blast 1200"],
        "text": "planning/mods/twilight_forust.md built tower block: setHardness 50, setResistance 2000 gives blast resistance 1200.",
        "steps": base()
        + [
            {"setblock": [0, 1, 0, BUILT_TOWER]},
            OWNED,
            {"setblock": [3, 1, 0, DIRT]},
            {"wait": 2},
            {"ctl": ["command", "summon minecraft:tnt {x} {y} {z} {fuse:1}"], "at": [1, 1, 0]},
            {"wait": 40},
            {"expect_block": [0, 1, 0, "twilight_forust:built_tower_block"]},
            {"expect_block": [3, 1, 0, AIR]},
        ],
    }


def naga_blast():
    return {
        "name": "nagastone: a tnt blast beside it breaks it, as stone does (blast resistance 6)",
        "level": 1,
        "covers": ["blast 6"],
        "text": "planning/mods/twilight_forust.md nagastone: setHardness 1.5, setResistance 10 gives blast resistance 6.",
        "steps": base()
        + [
            {"setblock": [0, 1, 0, "twilight_forust:nagastone"]},
            {"wait": 2},
            {"command": "gamemode creative @s"},
            {"ctl": ["command", "summon minecraft:tnt {x} {y} {z} {fuse:1}"], "at": [1, 1, 0]},
            {"wait": 40},
            {"expect_block": [0, 1, 0, AIR]},
        ],
    }


def fiery_blood_kill():
    return {
        "name": "hydra drops 7 to 10 fiery blood",
        "level": 2,
        "covers": ["hydra drop 7 to 10"],
        "text": "planning/mods/twilight_forust.md section 1 and the loot table twilight_forust:entities/hydra: one roll of the drop, a count from 7 to 10.",
        "area": [24, 24],
        "steps": base()
        + [
            {"command": "difficulty easy"},
            {"summon": "twilight_forust:hydra", "at": [10, 1, 10], "nbt": "{NoAI:1b}"},
            {"wait": 5},
            {"setblock": [0, 1, 2, "minecraft:chest"]},
            {"wait": 2},
            {"ctl": ["command", "loot insert {x} {y} {z} kill @e[type=twilight_forust:hydra,limit=1]"], "at": [0, 1, 2]},
            {"wait": 5},
            {"expect_container": [0, 1, 2, FIERY_BLOOD, ">=7"]},
            {"expect_container": [0, 1, 2, FIERY_BLOOD, "<=10"]},
        ],
    }


SCENARIOS = {
    "ore_magnet": [ore_magnet_pull()],
    "crumble_horn": [crumble_box()],
    "fiery_blood": [fiery_blood_kill()],
    "naga_scale": [loot_roll("naga drops 6 to 11 naga scales", "naga_scale", "twilight_forust:entities/naga", NAGA_SCALE, 6, 11, 2, ["dropped 6 to 11 by naga"])],
    "darkwood_leaves": [leaf_sapling("darkwood_leaves", "twilight_forust:darkwood_sapling", 400, 2, 25, 3, ["drops sapling 1 in 40"])],
    "canopy_leaves": [leaf_sapling("canopy_leaves", "twilight_forust:canopy_sapling", 400, 2, 25, 2, ["sapling drop 1 in 40"])],
    "twilight_oak_leaves": [leaf_sapling("twilight_oak_leaves", "twilight_forust:twilight_oak_sapling", 400, 2, 25, 2, ["sapling drop 1 in 40"])],
    "mangrove_leaves": [leaf_sapling("mangrove_leaves", "twilight_forust:mangrove_sapling", 400, 6, 40, 2, ["sapling drop 1 in 20"])],
    "built_tower_block": [tower_blast()],
    "nagastone": [naga_blast()],
    "blank_maze_ore_map": [
        craft(
            "blank ore map is made from a maze map and gold, diamond and iron blocks",
            1,
            "ore map recipe",
            shapeless([MAZE_MAP, GOLD_BLOCK, DIAMOND_BLOCK, IRON_BLOCK]),
            BLANK_ORE,
        ),
    ],
    "magic_map": [
        craft(
            "magic map clones with a blank magic map",
            1,
            "clone recipe",
            shapeless([MAGIC_MAP, BLANK_MAGIC]),
            MAGIC_MAP,
        ),
    ],
    "maze_map": [
        craft(
            "maze map clones with a blank maze map",
            1,
            "clone recipe",
            shapeless([MAZE_MAP, BLANK_MAZE]),
            MAZE_MAP,
        ),
    ],
}
