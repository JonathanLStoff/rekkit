SPEC = "planning/mods/twilight_forust.md"
NO_TICK = "same wood, no tick, no light"
STONE = "minecraft:stone"
AIR = "minecraft:air"
GRASS = "minecraft:grass_block"
ORE = "minecraft:iron_ore"
MINEWOOD_CORE = "twilight_forust:minewood_core"
TWILIGHT_LOG = "twilight_forust:twilight_oak_log"
LIGHT_PRED = '{"type":"minecraft:location_check","predicate":{"light":{"light":%d}}}'
ENCHANTED = "twilight_forust:enchanted_forest"


def transwood_turns_column():
    hearts = [
        {"setblock": [x, 1, z, "twilight_forust:heart_of_transformation[active=true]"]}
        for x in (-1, 0, 1)
        for z in (-1, 0, 1)
    ]
    return {
        "name": "heart_of_transformation: active hearts turn columns within 16 blocks to enchanted forest",
        "level": 1,
        "covers": ["once per tick turns a column in radius 16 to enchanted forest", "each tick converts one random column in radius 16 to enchanted forest and resends its chunk to watching players"],
        "text": f"{SPEC}: an active heart turns one random column in radius 16 to enchanted forest once per tick. Nine hearts for 1200 ticks (60 seconds) hit any one place almost surely.",
        "area": [56, 56],
        "steps": [
            {"ctl": ["command", "execute if biome {x} {y} {z} " + ENCHANTED], "at": [10, 1, 0], "expect": "Test failed"},
            *hearts,
            {"wait": 400},
            {"wait": 400},
            {"wait": 400},
            {"ctl": ["command", "execute if biome {x} {y} {z} " + ENCHANTED], "at": [10, 1, 0], "expect": "Test passed"},
            {"ctl": ["command", "execute if biome {x} {y} {z} " + ENCHANTED], "at": [24, 1, 0], "expect": "Test failed"},
        ],
    }


def dark_cell_steps(log):
    return [
        {"setblock": [0, 2, 0, log]},
        {"setblock": [1, 2, 0, AIR]},
        {"setblock": [2, 2, 0, STONE]},
        {"setblock": [1, 1, 0, STONE]},
        {"setblock": [1, 3, 0, STONE]},
        {"setblock": [1, 2, 1, STONE]},
        {"setblock": [1, 2, -1, STONE]},
    ]


def plain_log_light(name, log):
    return {
        "name": f"{name}: the plain log in a sealed dark cell gives light 0 beside it",
        "level": 1,
        "covers": [NO_TICK],
        "steps": dark_cell_steps(log)
        + [
            {"wait": 5},
            {"ctl": ["command", "execute positioned {x} {y} {z} if predicate " + LIGHT_PRED % 0], "at": [1, 2, 0], "expect": "Test passed"},
        ],
    }


def transwood_plain_biome():
    return {
        "name": "transwood_log (plain) leaves the biome in radius 16 alone",
        "level": 1,
        "covers": [NO_TICK],
        "area": [32, 32],
        "steps": [
            {"setblock": [0, 1, 0, "twilight_forust:transwood_log"]},
            {"wait": 60},
            {"ctl": ["command", "execute if biome {x} {y} {z} " + ENCHANTED], "at": [10, 1, 0], "expect": "Test failed"},
            {"ctl": ["command", "execute if biome {x} {y} {z} " + ENCHANTED], "at": [24, 1, 0], "expect": "Test failed"},
        ],
    }


def sorting_plain_chest():
    return {
        "name": "sortingwood_log (plain) moves no stack between chests",
        "level": 1,
        "covers": [NO_TICK],
        "steps": [
            {"setblock": [-2, 1, 0, "minecraft:chest"]},
            {"setblock": [2, 1, 0, "minecraft:chest"]},
            {"setblock": [0, 1, 0, "twilight_forust:sortingwood_log"]},
            {"wait": 2},
            {"ctl": ["command", "item replace block {x} {y} {z} container.0 with minecraft:cobblestone 64"], "at": [-2, 1, 0]},
            {"wait": 60},
            {"expect_container": [-2, 1, 0, "minecraft:cobblestone", "==64"]},
            {"expect_container": [2, 1, 0, "minecraft:cobblestone", "==0"]},
        ],
    }


def vein_plate():
    cells = [(y, z) for y in range(1, 8) for z in range(-3, 4)]
    return [{"setblock": [x, y, z, what]} for x, what in ((1, "minecraft:stone"), (2, ORE)) for y, z in cells]


def minewood_plain_ore():
    return {
        "name": "minewood_log (plain) pulls no ore vein",
        "level": 1,
        "covers": [NO_TICK],
        "area": [24, 24],
        "steps": [{"command": "tick unfreeze"}, {"command": "tick rate 20"}]
        + vein_plate()
        + [
            {"setblock": [0, 4, 0, "twilight_forust:minewood_log"]},
            {"wait": 400},
            {"wait": 400},
            {"expect_blocks": [1, 1, -3, 1, 7, 3, ORE, "==0"]},
        ],
    }


def minewood_core_vein():
    return {
        "name": "minewood_core: once per second pulls an iron ore vein from the plate next to it",
        "level": 3,
        "covers": ["once per second pulls an ore vein within 32 blocks, 24 cap"],
        "area": [24, 24],
        "steps": [{"command": "tick unfreeze"}, {"command": "tick rate 20"}]
        + vein_plate()
        + [
            {"setblock": [0, 4, 0, MINEWOOD_CORE]},
            {"wait": 2},
            {"interact": [0, 4, 0]},
            {"wait": 2},
            {"expect_block": [0, 4, 0, "active=true"]},
            {"wait": 400},
            {"wait": 400},
            {"expect_blocks": [1, 1, -3, 1, 7, 3, ORE, ">=1"]},
        ],
    }


def clear_diamonds():
    steps = []
    for y0 in range(-64, 20, 2):
        for ore in ("minecraft:diamond_ore", "minecraft:deepslate_diamond_ore"):
            steps.append({"command": f"fill ~-50 {y0} ~-62 ~61 {y0 + 1} ~49 minecraft:stone replace {ore}"})
    return steps


def ore_meter_once():
    return {
        "name": "ore_meter: the centre chunk counts once (5 diamonds read as 5)",
        "level": 2,
        "covers": ["counts centre chunk once"],
        "area": [24, 24],
        "steps": [
            {"command": "tick unfreeze"},
            {"command": "tick rate 20"},
            {"command": "kill @e[type=minecraft:item,distance=..24]"},
            {"command": "gamemode survival @s"},
            {"command": "clear @s"},
            *clear_diamonds(),
            {"give": "twilight_forust:ore_meter", "count": 1},
            {"hold": "twilight_forust:ore_meter"},
            {"wait": 5},
            {"setblock": [2, 1, 2, "minecraft:diamond_ore"]},
            {"setblock": [3, 1, 2, "minecraft:diamond_ore"]},
            {"setblock": [4, 1, 2, "minecraft:diamond_ore"]},
            {"setblock": [5, 1, 2, "minecraft:diamond_ore"]},
            {"setblock": [6, 1, 2, "minecraft:diamond_ore"]},
            {"use_item": 1.0},
            {"wait": 240},
            {"expect_message": "Ore Meter!"},
            {"expect_message": "Diamond - 5 "},
        ],
    }


def rainbow_grid():
    steps = [{"command": "gamerule random_tick_speed 4096"}, {"command": "time set noon"}]
    for i in range(12):
        for j in range(5):
            steps.append({"setblock": [8 * i, 0, 8 * j, GRASS]})
            steps.append({"setblock": [8 * i, 1, 8 * j, "twilight_forust:rainbow_oak_sapling"]})
    steps += [
        {"wait": 100},
        {"expect_blocks": [0, 6, 0, 88, 6, 32, TWILIGHT_LOG, ">=1"]},
        {"command": "gamerule random_tick_speed 3"},
    ]
    return steps


def rainbow_large():
    return {
        "name": "rainbow_oak_sapling: 60 saplings, a large rainboak trunk (6+ logs) appears at least once",
        "level": 3,
        "covers": ["1 in 7 large rainboak, else small rainboak"],
        "area": [96, 48],
        "steps": rainbow_grid(),
    }


SCENARIOS = {
    "transwood_log": [
        transwood_turns_column(),
        plain_log_light("transwood_log", "twilight_forust:transwood_log"),
        transwood_plain_biome(),
    ],
    "timewood_log": [
        plain_log_light("timewood_log", "twilight_forust:timewood_log"),
    ],
    "sortingwood_log": [
        plain_log_light("sortingwood_log", "twilight_forust:sortingwood_log"),
        sorting_plain_chest(),
    ],
    "minewood_log": [
        plain_log_light("minewood_log", "twilight_forust:minewood_log"),
        minewood_plain_ore(),
        minewood_core_vein(),
    ],
    "ore_meter": [
        ore_meter_once(),
    ],
    "rainbow_oak_sapling": [
        rainbow_large(),
    ],
}
