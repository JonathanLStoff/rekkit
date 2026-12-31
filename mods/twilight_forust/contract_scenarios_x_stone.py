M = "twilight_forust:"
MAZE = M + "mazestone"
BRICK = M + "mazestone_brick"
PLANKS = M + "towerwood_planks"
AIR = "minecraft:air"
SIDE = [0, 22]
TOP = [0, 90]
SIDE_POS = [0.0, 2.5, -3.0]
TOP_POS = [0.0, 5.0, 0.0]
MIN = 300
SAME = 40


def photo_pair(block, other, tag, view, min_changed=None, max_changed=None):
    pos = TOP_POS if view == TOP else SIDE_POS
    check = {"name": f"{tag}_b", "diff_from": f"{tag}_a"}
    if min_changed is not None:
        check["min_changed"] = min_changed
    if max_changed is not None:
        check["max_changed"] = max_changed
    return [
        {"tp": pos},
        {"look": view},
        {"setblock": [0, 1, 0, other]},
        {"wait": 10},
        {"photo": f"{tag}_a"},
        {"setblock": [0, 1, 0, block]},
        {"wait": 10},
        {"photo": f"{tag}_b"},
        {"expect_photo": check},
    ]


def sprite(name, level, covers, block, other, views):
    steps = []
    for tag, (view, kind) in views.items():
        if kind == "differs":
            steps += photo_pair(block, other, tag, view, min_changed=MIN)
        else:
            steps += photo_pair(block, other, tag, view, max_changed=SAME)
    return {"name": name, "level": level, "covers": covers, "steps": steps, "area": [8, 8]}


def tnt(block_name, attribute, level=2):
    return {
        "name": f"{block_name}: a tnt touching it breaks it, a stone control beside it breaks too",
        "level": level,
        "covers": [attribute],
        "steps": [
            {"setblock": [0, 1, 0, block_name]},
            {"setblock": [0, 1, 8, "minecraft:stone"]},
            {"wait": 2},
            {"ctl": ["command", "summon minecraft:tnt {x} {y} {z} {fuse:1}"], "at": [1, 1, 0]},
            {"ctl": ["command", "summon minecraft:tnt {x} {y} {z} {fuse:1}"], "at": [1, 1, 8]},
            {"wait": 40},
            {"expect_block": [0, 1, 8, "minecraft:air(\\[.*\\])?"]},
            {"expect_block": [0, 1, 0, "minecraft:air(\\[.*\\])?"]},
        ],
    }


def facings(block, attribute, states, level=2):
    steps = []
    for state in states:
        steps += [
            {"setblock": [0, 1, 0, f"{block}[{state}]"]},
            {"wait": 2},
            {"expect_block": [0, 1, 0, f"\\[.*{state}"]},
        ]
    return {"name": f"{block}: each state keeps its facing", "level": level, "covers": [attribute], "steps": steps}


def spawner_range(spawner, mob, level, wait=820):
    return {
        "name": f"{spawner}: a player 30 blocks away starts it, a {mob} appears",
        "level": level,
        "covers": ["range 50"],
        "area": [40, 8],
        "steps": [
            {"command": "difficulty easy"},
            {"setblock": [0, 1, 0, spawner]},
            {"command": "gamemode survival @s"},
            {"command": "effect give @s minecraft:resistance 60 4"},
            {"tp": [30, 2, 0]},
            {"wait": wait},
            {"expect_entity": [mob, ">=1"], "radius": 40},
        ],
    }


def spawner_blocked(spawner, mob, attribute, level):
    return {
        "name": f"{spawner}: a {mob} already in the area stops it spawning another",
        "level": level,
        "covers": [attribute],
        "area": [24, 24],
        "steps": [
            {"command": "difficulty easy"},
            {"summon": mob, "at": [6, 1, 6], "nbt": "{NoAI:1b}"},
            {"setblock": [0, 1, 0, spawner]},
            {"command": "gamemode survival @s"},
            {"command": "effect give @s minecraft:resistance 60 4"},
            {"tp": [0, 2, 2]},
            {"wait": 820},
            {"expect_entity": [mob, "==1"], "radius": 20},
        ],
    }


SCENARIOS = {
    "chiseled_mazestone": [
        sprite("chiseled mazestone: pillar sides differ from plain mazestone", 1, ["pillar sides"], M + "chiseled_mazestone", MAZE, {"side": (SIDE, "differs")}),
        sprite("chiseled mazestone: top and bottom are plain", 1, ["plain top and bottom"], M + "chiseled_mazestone", MAZE, {"top": (TOP, "same")}),
    ],
    "mazestone": [tnt(MAZE, "blast 3")],
    "mazestone_brick": [
        sprite("mazestone brick: brick sprite differs from plain mazestone", 1, ["brick sprite"], BRICK, MAZE, {"side": (SIDE, "differs")}),
    ],
    "mazestone_border": [
        sprite("mazestone border: brick sides match the brick block", 1, ["brick sides"], M + "mazestone_border", BRICK, {"side": (SIDE, "same")}),
        sprite("mazestone border: top and bottom differ from plain mazestone", 1, ["border top and bottom"], M + "mazestone_border", MAZE, {"top": (TOP, "differs")}),
    ],
    "mazestone_mosaic": [
        sprite("mazestone mosaic: brick sides match the brick block", 1, ["brick sides"], M + "mazestone_mosaic", BRICK, {"side": (SIDE, "same")}),
        sprite("mazestone mosaic: top and bottom differ from plain mazestone", 1, ["mosaic top and bottom"], M + "mazestone_mosaic", MAZE, {"top": (TOP, "differs")}),
    ],
    "decorative_mazestone_brick": [
        sprite("decorative brick: decorated sides differ from the brick block", 1, ["decorated sides"], M + "decorative_mazestone_brick", BRICK, {"side": (SIDE, "differs")}),
        sprite("decorative brick: top and bottom match the brick block", 1, ["brick top and bottom"], M + "decorative_mazestone_brick", BRICK, {"top": (TOP, "same")}),
    ],
    "cracked_mazestone_brick": [
        sprite("cracked brick: cracked sprite on sides and top", 1, ["cracked sprite all faces"], M + "cracked_mazestone_brick", BRICK, {"side": (SIDE, "differs"), "top": (TOP, "differs")}),
    ],
    "mossy_mazestone_brick": [
        sprite("mossy brick: mossy sprite on sides and top", 1, ["mossy sprite all faces"], M + "mossy_mazestone_brick", BRICK, {"side": (SIDE, "differs"), "top": (TOP, "differs")}),
    ],
    "towerwood_planks": [tnt(PLANKS, "blast 6", level=1)],
    "encased_towerwood": [
        sprite("encased towerwood: encased sprite differs from planks", 1, ["encased sprite"], M + "encased_towerwood", PLANKS, {"side": (SIDE, "differs")}),
    ],
    "cracked_towerwood": [
        sprite("cracked towerwood: cracked sprite differs from planks", 1, ["cracked sprite"], M + "cracked_towerwood", PLANKS, {"side": (SIDE, "differs")}),
    ],
    "mossy_towerwood": [
        sprite("mossy towerwood: mossy sprite differs from planks", 1, ["mossy sprite"], M + "mossy_towerwood", PLANKS, {"side": (SIDE, "differs")}),
    ],
    "nagastone_head": [facings(M + "nagastone_head", "horizontal facing", ["facing=north", "facing=east", "facing=south", "facing=west"], level=1)],
    "naga_spawner": [
        spawner_range(M + "naga_spawner", M + "naga", 2),
        spawner_blocked(M + "naga_spawner", M + "naga", "no naga in 100x20x100", 2),
    ],
    "lich_spawner": [spawner_blocked(M + "lich_spawner", M + "lich", "no lich in 30x30x30", 3)],
    "hydra_spawner": [
        spawner_range(M + "hydra_spawner", M + "hydra", 3),
        spawner_blocked(M + "hydra_spawner", M + "hydra", "no hydra in 100x20x100", 3),
    ],
    "torchberry_plant": [
        {
            "name": "torchberry plant: stays on roots or grass, breaks on stone",
            "level": 2,
            "covers": ["needs roots, root strand, grass or dirt above"],
            "area": [8, 8],
            "steps": [
                {"setblock": [0, 1, 0, M + "roots"]},
                {"setblock": [0, 0, 0, M + "torchberry_plant"]},
                {"setblock": [0, 1, 0, "minecraft:stone"]},
                {"setblock": [2, 1, 0, M + "roots"]},
                {"setblock": [2, 0, 0, M + "torchberry_plant"]},
                {"setblock": [2, 1, 0, "minecraft:grass_block"]},
                {"setblock": [4, 1, 0, M + "roots"]},
                {"setblock": [4, 0, 0, M + "torchberry_plant"]},
                {"setblock": [4, 1, 0, M + "roots"]},
                {"wait": 40},
                {"expect_block": [0, 0, 0, "minecraft:air(\\[.*\\])?"]},
                {"expect_block": [2, 0, 0, "twilight_forust:torchberry_plant(\\[.*\\])?"]},
                {"expect_block": [4, 0, 0, "twilight_forust:torchberry_plant(\\[.*\\])?"]},
            ],
        }
    ],
    "fiddlehead": [
        {
            "name": "fiddlehead: plant meta 8 stays on grass",
            "level": 1,
            "covers": ["plant meta 8 (Fiddlehead)"],
            "area": [8, 8],
            "steps": [
                {"setblock": [0, 0, 0, "minecraft:grass_block"]},
                {"setblock": [0, 1, 0, M + "fiddlehead"]},
                {"wait": 20},
                {"expect_block": [0, 1, 0, M + "fiddlehead"]},
            ],
        }
    ],
    "uncrafting_table": [
        {
            "name": "uncrafting table: right click opens the uncrafting screen",
            "level": 1,
            "covers": ["opens uncrafting screen"],
            "area": [8, 8],
            "steps": [
                {"tp": SIDE_POS},
                {"look": SIDE},
                {"setblock": [0, 1, 0, M + "uncrafting_table"]},
                {"wait": 10},
                {"photo": "closed"},
                {"interact": [0, 1, 0]},
                {"wait": 20},
                {"photo": "open"},
                {"expect_photo": {"name": "open", "diff_from": "closed", "min_changed": 2000}},
            ],
        },
        {
            "name": "uncrafting table: right click consumes nothing",
            "level": 1,
            "covers": ["consumes nothing"],
            "area": [8, 8],
            "steps": [
                {"hold": "minecraft:diamond"},
                {"setblock": [0, 1, 0, M + "uncrafting_table"]},
                {"wait": 2},
                {"interact": [0, 1, 0], "keep": True},
                {"wait": 20},
                {"expect_item": ["minecraft:diamond", "==1"]},
            ],
        },
    ],
}
