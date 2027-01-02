POWDER = "twilight_forust:transformation_powder"
STEELEAF_SWORD = "twilight_forust:steeleaf_sword"
MAZE_MAP = "twilight_forust:maze_map"
MAZE_ORE_MAP = "twilight_forust:maze_ore_map"
GOLD_BLOCK = "minecraft:gold_block"
DIAMOND_BLOCK = "minecraft:diamond_block"
IRON_BLOCK = "minecraft:iron_block"
CRAFTING_TABLE = "minecraft:crafting_table"
OBSIDIAN = "minecraft:obsidian"
ZOMBIE_SCEPTER = "twilight_forust:zombie_scepter"
LOYAL_ZOMBIE = "twilight_forust:loyal_zombie"
ORE_METER = "twilight_forust:ore_meter"
DIAMOND_ORE = "minecraft:diamond_ore"


def zombie_steps():
    return base() + [
        {"command": "difficulty easy"},
        {"command": f"kill @e[type={LOYAL_ZOMBIE}]"},
        {"command": "tp @s ~ ~ ~ 0 75"},
        {"command": "fill ~-6 ~-1 ~-6 ~6 ~-1 ~6 minecraft:stone"},
        {"give": ZOMBIE_SCEPTER, "count": 1},
        {"hold": ZOMBIE_SCEPTER},
        {"wait": 5},
        {"use_item": 1.2},
        {"wait": 10},
        {"expect_entity": [LOYAL_ZOMBIE, "==0"]},
        {"use_item": 2.0},
        {"wait": 20},
        {"expect_entity": [LOYAL_ZOMBIE, "==1"]},
    ]


def rainbow_sapling_steps():
    return [
        {"command": "gamerule random_tick_speed 4096"},
        {"command": "time set noon"},
        {"setblock": [0, 0, 0, "minecraft:grass_block"]},
        {"setblock": [0, 1, 0, "twilight_forust:rainbow_oak_sapling"]},
        {"wait": 100},
        {"expect_blocks": [-8, 1, -8, 8, 20, 8, "twilight_forust:twilight_oak_log", ">=4"]},
        {"command": "gamerule random_tick_speed 3"},
    ]

PAIRS = [
    ("twilight_forust:minotaur", "minecraft:zombified_piglin"),
    ("twilight_forust:deer", "minecraft:cow"),
    ("twilight_forust:bighorn", "minecraft:sheep"),
    ("twilight_forust:boar", "minecraft:pig"),
    ("twilight_forust:hostile_wolf", "minecraft:wolf"),
    ("twilight_forust:hedge_spider", "minecraft:spider"),
    ("twilight_forust:swarm_spider", "minecraft:cave_spider"),
]


def base():
    return [
        {"command": "tick unfreeze"},
        {"command": "tick rate 20"},
        {"command": "kill @e[type=minecraft:item,distance=..24]"},
        {"command": "gamemode survival @s"},
        {"command": "clear @s"},
    ]


def pair_steps(src, dst):
    swarm = "twilight_forust:swarm_spider"
    lone = [
        {"command": f"kill @e[type={swarm},distance=..24,nbt=!{{NoAI:1b}}]"},
        {"wait": 40},
    ] if src == swarm else []
    return [
        {"command": "kill @e[distance=..24,type=!minecraft:player]"},
        {"wait": 40},
        {"tp": [0, 0, -2]},
        {"summon": src, "at": [0, 1, 0], "nbt": "{NoAI:1b}"},
        {"wait": 5},
    ] + lone + [
        {"interact_entity": src},
        {"wait": 5},
        {"expect_entity": [dst, ">=1" if dst == swarm else "==1"], "radius": 4},
        {"expect_entity": [src, "==0"], "radius": 4},
    ]


def powder_setup():
    return base() + [
        {"command": "fill ~-8 ~-1 ~-8 ~8 ~-1 ~8 minecraft:stone"},
        {"give": POWDER, "count": 30},
        {"hold": POWDER},
        {"wait": 5},
    ]


def craft(name, level, covers, grid, result, count=1):
    steps = base() + [{"setblock": [0, 0, 1, CRAFTING_TABLE]}, {"wait": 5}]
    for item in grid:
        steps.append({"give": item, "count": 1})
    steps += [{"wait": 5}, {"interact": [0, 0, 1], "keep": True}, {"wait": 10}]
    for slot, item in enumerate(grid):
        steps.append({"click_slot": slot})
        steps.append({"click_slot": 100 + slot, "right": True})
    steps += [
        {"wait": 5},
        {"expect_slot": [200, result, f"=={count}"]},
        {"click_slot": 200},
        {"click_slot": 8},
        {"wait": 5},
        {"key": "escape"},
        {"wait": 10},
        {"expect_item": [result, f"=={count}"]},
    ]
    return {"name": name, "level": level, "covers": [covers], "steps": steps}


SCENARIOS = {
    "transformation_powder": [
        {
            "name": "transformation powder turns a deer into a cow and back",
            "level": 2,
            "covers": ["right click changes listed creature to its pair"],
            "steps": powder_setup()
            + pair_steps("twilight_forust:deer", "minecraft:cow")
            + pair_steps("minecraft:cow", "twilight_forust:deer"),
        },
        {
            "name": "transformation powder converts seven of the 12 pairs both ways",
            "level": 2,
            "covers": ["12 two-way pairs"],
            "steps": [{"command": "difficulty easy"}]
            + powder_setup()
            + [
                step
                for a, b in PAIRS
                for step in pair_steps(a, b) + pair_steps(b, a)
            ],
        },
    ],
    "maze_ore_map": [
        craft(
            "maze ore map is made from a maze map and gold, diamond, iron blocks",
            1,
            "made from maze map and gold, diamond, iron blocks",
            [MAZE_MAP, GOLD_BLOCK, DIAMOND_BLOCK, IRON_BLOCK],
            MAZE_ORE_MAP,
        ),
    ],
    "ore_meter": [
        {
            "name": "ore_meter: right click in the air prints the header and one total per ore",
            "level": 2,
            "covers": ["right click in the air meters the 7 by 7 chunk area and prints one total per ore"],
            "area": [24, 24],
            "steps": base()
            + [
                {"give": ORE_METER, "count": 1},
                {"hold": ORE_METER},
                {"wait": 5},
                {"setblock": [2, 1, 2, DIAMOND_ORE]},
                {"setblock": [3, 1, 2, DIAMOND_ORE]},
                {"setblock": [4, 1, 2, DIAMOND_ORE]},
                {"setblock": [5, 1, 2, DIAMOND_ORE]},
                {"setblock": [6, 1, 2, DIAMOND_ORE]},
                {"use_item": 1.0},
                {"wait": 240},
                {"expect_message": "Ore Meter!"},
                {"expect_message": "Metering chunk "},
                {"expect_message": "Diamond - (?:[5-9]|\\d{2,}) "},
            ],
        }
    ],
    "zombie_scepter": [
        {
            "name": "zombie_scepter: a loyal zombie is summoned only after 30 ticks of use",
            "level": 2,
            "covers": ["use 30 ticks"],
            "area": [24, 24],
            "steps": zombie_steps(),
        }
    ],
    "rainbow_oak_sapling": [
        {
            "name": "rainbow_oak_sapling: in daylight a random tick grows a rainbow tree",
            "level": 3,
            "covers": [],
            "area": [24, 24],
            "steps": rainbow_sapling_steps(),
        }
    ],
    "steeleaf_sword": [
        {
            "name": "steeleaf sword breaks obsidian without a drop (a sword cannot harvest it)",
            "level": 2,
            "covers": ["harvest 3"],
            "steps": base()
            + [
                {"give": STEELEAF_SWORD, "count": 1},
                {"hold": STEELEAF_SWORD},
                {"wait": 5},
                {"setblock": [0, 1, 0, OBSIDIAN]},
                {"wait": 5},
                {"command": "effect give @s minecraft:haste 60 255"},
                {"break": [0, 1, 0]},
                {"command": "effect clear @s"},
                {"wait": 5},
                {"expect_item": [OBSIDIAN, "==0"]},
            ],
        },
    ],
}
