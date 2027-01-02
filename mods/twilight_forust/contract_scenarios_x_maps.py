MOD = "twilight_forust:"
FOCUS = MOD + "maze_map_focus"
BLANK_MAZE_MAP = MOD + "blank_maze_map"
UNCRAFTING_TABLE = MOD + "uncrafting_table"
CRAFTING_TABLE = "minecraft:crafting_table"
PAPER = "minecraft:paper"
MINOSHROOM = MOD + "minoshroom"
STROGANOFF = MOD + "meef_stroganoff"
LABYRINTH_ROOT = MOD + "chests/labyrinth_room"
MAZE_WAFER = MOD + "maze_wafer"
RAINBOW_LEAVES = MOD + "rainbow_oak_leaves"
BRICK = MOD + "mazestone_brick"
NETHERITE_EFF5 = 'minecraft:netherite_pickaxe[enchantments={"minecraft:efficiency":5}]'
OUTER = [0, 1, 2, 3, 5, 6, 7, 8]


def base():
    return [
        {"command": "tick unfreeze"},
        {"command": "tick rate 20"},
        {"command": "kill @e[type=minecraft:item,distance=..24]"},
        {"command": "kill @e[distance=..24,type=!minecraft:player]"},
        {"command": "gamemode survival @s"},
        {"command": "clear @s"},
    ]


def map_make_steps(blank, filled):
    return base() + [
        {"give": blank, "count": 1},
        {"use_item": 1},
        {"wait": 40},
        {"expect_slot": [0, filled, "==1"]},
    ]


def craft_steps(outer_item, outer_count, centre_item, result):
    steps = base() + [
        {"setblock": [0, 0, 1, CRAFTING_TABLE]},
        {"wait": 5},
        {"give": outer_item, "count": outer_count},
        {"give": centre_item, "count": 1},
        {"wait": 5},
        {"interact": [0, 0, 1], "keep": True},
        {"wait": 10},
        {"click_slot": 0},
    ]
    steps += [{"click_slot": 100 + j, "right": True} for j in OUTER]
    steps += [
        {"click_slot": 1},
        {"click_slot": 104, "right": True},
        {"wait": 5},
        {"expect_slot": [200, result, "==1"]},
        {"click_slot": 200},
        {"click_slot": 8},
        {"wait": 5},
        {"key": "escape"},
        {"wait": 10},
        {"expect_item": [result, "==1"]},
    ]
    return steps


def loot_steps():
    steps = base() + [
        {"setblock": [0, 1, 2, "minecraft:chest"]},
        {"wait": 2},
    ]
    steps += [{"ctl": ["command", "loot insert {x} {y} {z} loot " + LABYRINTH_ROOT], "at": [0, 1, 2]} for _ in range(20)]
    steps += [
        {"wait": 5},
        {"expect_container": [0, 1, 2, MAZE_WAFER, ">=1"]},
    ]
    return steps


def minoshroom_steps():
    return base() + [
        {"summon": MINOSHROOM, "at": [0, 1, -4], "nbt": "{NoAI:1b}"},
        {"wait": 5},
        {"setblock": [0, 1, 2, "minecraft:chest"]},
        {"wait": 2},
        {"ctl": ["command", "loot insert {x} {y} {z} kill @e[type=" + MINOSHROOM + ",limit=1]"], "at": [0, 1, 2]},
        {"wait": 5},
        {"expect_container": [0, 1, 2, STROGANOFF, ">=2"]},
    ]


def rainbow_rate_steps():
    return base() + [
        {"command": "fill ~2 ~1 ~2 ~11 ~5 ~11 " + RAINBOW_LEAVES},
        {"wait": 5},
        {"command": "fill ~2 ~1 ~2 ~11 ~5 ~11 minecraft:air destroy"},
        {"wait": 20},
        {"expect_entity": ["minecraft:item", ">=4"], "radius": 16},
    ]


def brick_steps():
    return [
        {"command": "gamemode survival"},
        {"command": "tick rate 20"},
        {"command": "effect give @s minecraft:haste 1000 1"},
        {"command": "clear @s"},
        {"give": "minecraft:iron_pickaxe", "count": 1},
        {"give": NETHERITE_EFF5, "count": 1},
        {"setblock": [0, 1, 2, "minecraft:stone"]},
        {"tp": [0, 2.0, 2.0]},
        {"setblock": [0, 1, 0, BRICK]},
        {"hold": "minecraft:iron_pickaxe"},
        {"look": [180, 45]},
        {"wait": 5},
        {"ctl": ["mouse", "left", "down"]},
        {"wait": 250},
        {"expect_block": [0, 1, 0, BRICK + "\\b"]},
        {"wait": 260},
        {"ctl": ["mouse", "left", "up"]},
        {"wait": 5},
        {"expect_block": [0, 1, 0, "minecraft:air(\\[.*\\])?"]},
        {"ctl": ["inventory"], "expect": "\"damage\": 16[,}\\s]"},
        {"setblock": [0, 1, 0, BRICK]},
        {"wait": 4},
        {"hold": NETHERITE_EFF5},
        {"look": [180, 45]},
        {"wait": 5},
        {"ctl": ["mouse", "left", "down"]},
        {"wait": 30},
        {"ctl": ["mouse", "left", "up"]},
        {"wait": 5},
        {"expect_block": [0, 1, 0, BRICK + "\\b"]},
        {"ctl": ["mouse", "left", "down"]},
        {"wait": 120},
        {"ctl": ["mouse", "left", "up"]},
        {"wait": 5},
        {"expect_block": [0, 1, 0, "minecraft:air(\\[.*\\])?"]},
    ]


MAP_REGION = [0.55, 0.55, 0.98, 0.98]


def map_photo_steps(blank, filled, name, minimum):
    return base() + [
        {"give": blank, "count": 1},
        {"use_item": 1},
        {"wait": 40},
        {"expect_slot": [0, filled, "==1"]},
        {"hold": filled},
        {"wait": 20},
        {"photo": name},
        {"expect_photo": {"name": name, "region": MAP_REGION, "min_colors": minimum}},
    ]


SCENARIOS = {
    "maze_map_focus": [
        {
            "name": "maze map focus: eight paper around it crafts a blank maze map",
            "level": 1,
            "covers": ["maze map focus recipe item"],
            "steps": craft_steps(PAPER, 8, FOCUS, BLANK_MAZE_MAP),
        },
        {
            "name": "maze map focus: eight crafting tables around it crafts an uncrafting table",
            "level": 1,
            "covers": ["maze map focus recipe item"],
            "steps": craft_steps(CRAFTING_TABLE, 8, FOCUS, UNCRAFTING_TABLE),
        },
    ],
    "maze_wafer": [
        {
            "name": "maze wafer is rolled into labyrinth room chests (20 rolls of the table)",
            "level": 1,
            "covers": ["treasure ingredient"],
            "steps": loot_steps(),
        },
    ],
    "meef_stroganoff": [
        {
            "name": "meef stroganoff: minoshroom drops two or more when killed",
            "level": 2,
            "covers": ["minoshroom drop"],
            "steps": [{"command": "difficulty easy"}, *minoshroom_steps()],
        },
    ],
    "rainbow_oak_leaves": [
        {
            "name": "rainbow oak leaves: 500 broken leaves drop at least 4 saplings (1 in 40 expected 12)",
            "level": 3,
            "covers": [],
            "steps": rainbow_rate_steps(),
        },
    ],
    "mazestone_brick": [
        {
            "name": "mazestone brick: iron pickaxe takes 16 damage, netherite (eff 5, haste 2) digs in 62 ticks",
            "level": 1,
            "covers": ["same rules as mazestone"],
            "area": [8, 8],
            "steps": brick_steps(),
        },
    ],
    "magic_map": [
        {
            "name": "magic map: a blank magic map used in the air becomes a filled magic map in hand",
            "level": 3,
            "covers": [],
            "steps": map_make_steps(MOD + "blank_magic_map", MOD + "magic_map"),
        },
        {
            "name": "magic map: the picture in hand shows several biome colours, not one flat colour",
            "level": 1,
            "covers": ["biome colours"],
            "steps": map_photo_steps(MOD + "blank_magic_map", MOD + "magic_map", "magic_map", 4),
        },
    ],
    "maze_map": [
        {
            "name": "maze map: a blank maze map used in the air becomes a filled maze map in hand",
            "level": 3,
            "covers": [],
            "steps": map_make_steps(MOD + "blank_maze_map", MOD + "maze_map"),
        },
        {
            "name": "maze map: the picture in hand shows labyrinth walls and floor in different colours",
            "level": 1,
            "covers": ["labyrinth map"],
            "steps": map_photo_steps(MOD + "blank_maze_map", MOD + "maze_map", "maze_map", 3),
        },
    ],
    "maze_ore_map": [
        {
            "name": "maze ore map: a blank ore map used in the air becomes a filled ore map in hand",
            "level": 3,
            "covers": [],
            "steps": map_make_steps(MOD + "blank_maze_ore_map", MOD + "maze_ore_map"),
        },
    ],
}
