from contract_scenarios_x_items2 import base

MOD = "twilight_forust:"
BLANK_MAZE = MOD + "blank_maze_map"
BLANK_ORE = MOD + "blank_maze_ore_map"
MAZE = MOD + "maze_map"
ORE = MOD + "maze_ore_map"
DIAMOND = "minecraft:diamond_ore"
STONE = "minecraft:stone"
MAP_REGION = [0.55, 0.55, 0.98, 0.98]
FIELD = [(x, z) for x in range(-3, 4) for z in range(-3, 4)]


def map_photo(blank, filled, name):
    return [
        {"give": blank, "count": 1},
        {"use_item": 1},
        {"wait": 40},
        {"expect_slot": [0, filled, "==1"]},
        {"hold": filled},
        {"wait": 20},
        {"photo": name},
    ]


def ore_steps():
    steps = base() + [{"command": "time set noon"}]
    for x, z in FIELD:
        steps.append({"setblock": [x, 0, z, DIAMOND]})
    steps += map_photo(BLANK_MAZE, MAZE, "maze_ore_field")
    steps += map_photo(BLANK_ORE, ORE, "ore_map_field")
    for x, z in FIELD:
        steps.append({"setblock": [x, 0, z, STONE]})
    steps += [{"wait": 60}, {"hold": MAZE}, {"wait": 20}, {"photo": "maze_stone_field"}]
    return steps


SCENARIOS = {
    "maze_map": [
        {
            "name": "maze_map: no ores: a maze map drawn over diamond ore matches the same ground with stone",
            "level": 1,
            "covers": ["no ores"],
            "steps": ore_steps() + [
                {"expect_photo": {"name": "maze_stone_field", "diff_from": "maze_ore_field", "max_changed": 300, "region": MAP_REGION}},
            ],
        },
    ],
    "maze_ore_map": [
        {
            "name": "maze_ore_map: ores shown: the ore map draws diamond ore that the maze map leaves out",
            "level": 1,
            "covers": ["ores shown"],
            "steps": ore_steps() + [
                {"expect_photo": {"name": "ore_map_field", "diff_from": "maze_ore_field", "min_changed": 1500, "region": MAP_REGION}},
            ],
        },
    ],
}

PART_VIEW = [0, 2.5, -3]
PART_LOOK = [0, 22]
PART_REGION = [0.3, 0.3, 0.7, 0.9]
LEFT_REGION = [0.05, 0.3, 0.4, 0.9]
STONE = "minecraft:stone"
TRANS = MOD + "transwood_leaves"
TIME = MOD + "timewood_leaves"


def stage(setup):
    return [{"command": "time set noon"}, {"tp": PART_VIEW}, {"look": PART_LOOK}] + setup


def particle_scenario(name, level, covers, setup, first, later, expect):
    return {
        "name": name,
        "level": level,
        "covers": covers,
        "steps": stage(setup) + [{"wait": 10}, {"photo": first}, {"wait": 40}, {"photo": later}] + expect,
    }


AIR_REGION = [0.35, 0.1, 0.65, 0.4]
SIDE_REGION = [0.25, 0.1, 0.75, 0.9]
FID_REGION = [0.49, 0.36, 0.56, 0.5]
TB_REGION = [0.69, 0.31, 0.84, 0.52]
WALL = [[x, y, 3, "minecraft:white_concrete"] for x in range(-3, 4) for y in range(0, 6)]


def clean_stage(setup):
    return [
        {"command": "time set noon"},
        {"command": "weather clear"},
        {"build": WALL},
        {"tp": [0, 0, -2]},
        {"look": [0, 10]},
        {"key": "f1", "action": "tap"},
    ] + setup


def clean_end():
    return [{"wait": 10}, {"key": "f1", "action": "tap"}]


def frames(tag, count=4, gap=7):
    return [step for i in range(count) for step in ({"wait": gap}, {"photo": f"{tag}_{i}"})]


def still(tag, region, count=4):
    return [{"expect_photo": {"name": f"{tag}_{i}", "diff_from": f"{tag}_{i - 1}", "max_changed": 20, "region": region}}
            for i in range(1, count)]


def moves(tag, region, least, last):
    return [{"expect_photo": {"name": f"{tag}_{last}", "diff_from": f"{tag}_0", "min_changed": least, "region": region}}]


def moving(name, level, covers, block, tag, region, control=STONE, count=4, gap=7, least=60):
    return {
        "name": name,
        "level": level,
        "covers": covers,
        "steps": clean_stage([{"setblock": [0, 0, 1, control]}, {"wait": 40}])
        + frames(f"{tag}_ctl") + still(f"{tag}_ctl", region)
        + [{"setblock": [0, 0, 1, block]}, {"wait": 40}]
        + frames(tag, count, gap) + moves(tag, region, least, count - 1) + clean_end(),
    }


SCENARIOS.update({
    "fire_jet": [
        moving("fire_jet: popping jet sprays lava particles", 3, ["lava particles"],
               MOD + "fire_jet[state=popping]", "jet", AIR_REGION),
    ],
    "firefly_jar": [
        moving("firefly_jar: glow particles drift from the jar", 1, ["two particles per tick"],
               MOD + "firefly_jar", "jar", SIDE_REGION),
    ],
    "transwood_leaves": [
        moving("transwood_leaves: rune particles spray from an open face", 1, ["rune particle per tick on a free face"],
               TRANS, "tl", SIDE_REGION),
    ],
    "timewood_leaves": [
        moving("timewood_leaves: no sparkle where transwood on the same spot sparkles", 1, ["no sparkle"],
               TRANS, "tw", SIDE_REGION, control=TIME),
    ],
    "fiddlehead": [
        {
            "name": "fiddlehead: tint follows the biome grass colour",
            "level": 1,
            "covers": ["metas 8 and 11 take the biome grass colour"],
            "steps": clean_stage([
                {"setblock": [0, 0, 1, "minecraft:dirt"]},
                {"setblock": [0, 1, 1, MOD + "fiddlehead"]},
                {"command": "fillbiome ~-8 ~-4 ~-8 ~8 ~4 ~8 minecraft:plains"},
                {"wait": 20},
                {"photo": "fid_plains"},
                {"command": "fillbiome ~-8 ~-4 ~-8 ~8 ~4 ~8 minecraft:swamp"},
                {"wait": 20},
                {"photo": "fid_swamp"},
            ]) + [
                {"expect_photo": {"name": "fid_swamp", "mean": {"from": "fid_plains", "r": (-80, -3), "g": (-120, -10), "b": (-60, -2)}, "region": FID_REGION}},
            ] + clean_end(),
        },
        {
            "name": "fiddlehead: another plant keeps its colour when the biome changes",
            "level": 1,
            "covers": ["every other plant meta is white 16777215"],
            "steps": clean_stage([
                {"setblock": [0, 0, 1, "minecraft:dirt"]},
                {"setblock": [0, 1, 1, MOD + "fiddlehead"]},
                {"setblock": [-2, 2, 1, "minecraft:dirt"]},
                {"setblock": [-2, 1, 1, MOD + "torchberry_plant"]},
                {"command": "fillbiome ~-8 ~-4 ~-8 ~8 ~4 ~8 minecraft:plains"},
                {"wait": 20},
                {"photo": "fb_plains"},
                {"command": "fillbiome ~-8 ~-4 ~-8 ~8 ~4 ~8 minecraft:swamp"},
                {"wait": 20},
                {"photo": "fb_swamp"},
            ]) + [
                {"expect_photo": {"name": "fb_swamp", "mean": {"from": "fb_plains", "r": (-3, 3), "g": (-3, 3), "b": (-3, 3)}, "region": TB_REGION}},
            ] + clean_end(),
        },
    ],
})
