MOD = "twilight_forust:"
LICH = MOD + "lich"
HYDRA = MOD + "hydra"
CHOP = MOD + "hydra_chop"
SCEPTER_TWILIGHT = MOD + "scepter_twilight"
SCEPTER_LIFE = MOD + "scepter_life_draining"
ZOMBIE_SCEPTER = MOD + "zombie_scepter"
ENDER_PEARL = "minecraft:ender_pearl"
ROTTEN_FLESH = "minecraft:rotten_flesh"
BLAZE_POWDER = "minecraft:blaze_powder"
GOLD_INGOT = "minecraft:gold_ingot"
CRAFTING_TABLE = "minecraft:crafting_table"


def base():
    return [
        {"command": "tick unfreeze"},
        {"command": "tick rate 20"},
        {"command": "difficulty easy"},
        {"command": "kill @e[type=minecraft:item,distance=..24]"},
        {"command": "kill @e[distance=..24,type=!minecraft:player]"},
        {"command": "gamemode survival @s"},
        {"command": "clear @s"},
    ]


def boss_kill_steps(boss, at, drops):
    return base() + [
        {"summon": boss, "at": at, "nbt": "{NoAI:1b}"},
        {"wait": 5},
        {"setblock": [0, 1, 2, "minecraft:chest"]},
        {"wait": 2},
        {"ctl": ["command", "loot insert {x} {y} {z} kill @e[type=" + boss + ",limit=1]"], "at": [0, 1, 2]},
        {"wait": 5},
    ] + [{"expect_container": [0, 1, 2, item, check]} for item, check in drops]


def shapeless_steps(items, result):
    steps = base() + [
        {"setblock": [0, 0, 1, CRAFTING_TABLE]},
        {"wait": 5},
    ]
    steps += [{"give": item, "count": 1} for item in items]
    steps += [
        {"wait": 5},
        {"interact": [0, 0, 1], "keep": True},
        {"wait": 10},
    ]
    for slot in range(len(items)):
        steps += [{"click_slot": slot}, {"click_slot": 100 + slot}]
    steps += [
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


SCENARIOS = {
    "scepter_twilight": [
        {
            "name": "lich: a kill into a chest leaves at most one of each scepter",
            "for": [SCEPTER_TWILIGHT, SCEPTER_LIFE, ZOMBIE_SCEPTER],
            "level": 2,
            "covers": [],
            "area": [10, 10],
            "steps": boss_kill_steps(LICH, [0, 1, 0], [
                (SCEPTER_TWILIGHT, "<=1"),
                (SCEPTER_LIFE, "<=1"),
                (ZOMBIE_SCEPTER, "<=1"),
            ]),
        },
        {
            "name": "zombie scepter recharge: a spent scepter, rotten flesh, blaze powder and gold ingot craft a fresh one",
            "for": [ZOMBIE_SCEPTER],
            "level": 1,
            "covers": [],
            "steps": shapeless_steps([ZOMBIE_SCEPTER, ROTTEN_FLESH, BLAZE_POWDER, GOLD_INGOT], ZOMBIE_SCEPTER),
        },
        {
            "name": "twilight scepter recharge: a scepter and an ender pearl craft a fresh one",
            "for": [SCEPTER_TWILIGHT],
            "level": 1,
            "covers": [],
            "steps": shapeless_steps([SCEPTER_TWILIGHT, ENDER_PEARL], SCEPTER_TWILIGHT),
        },
    ],
    "hydra_chop": [
        {
            "name": "hydra: a kill into a chest leaves 25 to 35 hydra chops with no looting",
            "for": [CHOP],
            "level": 2,
            "covers": [],
            "area": [24, 24],
            "steps": boss_kill_steps(HYDRA, [10, 1, 10], [(CHOP, ">=25"), (CHOP, "<=35")]),
        },
    ],
}
