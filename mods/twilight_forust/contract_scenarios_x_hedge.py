from contract_scenarios_x_items2 import base

HEDGE = "twilight_forust:hedge"
SPEC = "planning/mods/twilight_forust.md"


def hedge_hurts():
    return base() + [
        {"ctl": ["command", f"setblock {{x}} {{y}} {{z}} {HEDGE}"], "at": [0, 2, 0]},
        {"tp": [0, 1, -2]},
        {"look": [0, 0]},
        {"wait": 5},
        {"state": "health", "save": "hp0"},
        {"ctl": ["mouse", "left", "down"]},
        {"ctl": ["mouse", "left", "up"]},
        {"wait": 12},
        {"state": "health", "save": "hp1"},
        {"expect_value": "$hp1 == $hp0 - 3"},
        {"wait": 12},
        {"state": "health", "save": "hp2"},
        {"expect_value": "$hp2 == $hp1 - 3"},
        {"look": [180, 0]},
        {"wait": 2},
        {"state": "health", "save": "hp3"},
        {"wait": 25},
        {"state": "health", "save": "hp4"},
        {"expect_value": "$hp4 == $hp3"},
    ]


OWNED = {
    "ctl": ["command", 'data merge block {x} {y} {z} {owner:"[1000000,100,1000000]"}'],
    "at": [0, 1, 0],
    "expect": "(?i)modified",
}


def rests_on(block, state, top, level, covers):
    return {
        "name": f"{block} {state} holds an armor stand at height {top}",
        "level": level,
        "covers": covers,
        "text": f"{SPEC} section 3: the block's shape decides where a falling entity rests.",
        "steps": base()
        + [
            {"ctl": ["command", f"setblock {{x}} {{y}} {{z}} {block}{state}"], "at": [0, 1, 0]},
            *([OWNED] if "built_tower" in block else []),
            {"ctl": ["command", 'summon minecraft:armor_stand {x} {y} {z} {Tags:["t1"]}'], "at": [0.5, 3, 0.5]},
            {"wait": 60},
            {
                "ctl": ["command", "execute positioned {x} {y} {z} if entity @e[tag=t1,distance=..0.15]"],
                "at": [0.5, 1 + top, 0.5],
                "expect": "Test passed",
            },
            {"command": "kill @e[tag=t1]"},
        ],
    }


SCENARIOS = {
    "hedge": [
        {
            "name": "hedge hurts a player who looks at it, 3 damage per 10-tick check, and stops when they look away",
            "level": 2,
            "covers": ["left click schedules a 10-tick check that hurts players still looking"],
            "text": f"{SPEC} section 3: a left click schedules a 10-tick check; players within 4 blocks who look at the hedge take 3 damage and the check repeats only while someone looks.",
            "steps": hedge_hurts(),
        },
    ],
    "built_tower_block": [
        rests_on("twilight_forust:built_tower_block", "", 0.625, 1, ["small box"]),
        rests_on("twilight_forust:built_tower_block", "[active=true]", 1.0, 3, ["full cube"]),
    ],
    "firefly_jar": [
        rests_on("twilight_forust:firefly_jar", "", 1.0, 1, ["3/16 inset full height"]),
    ],
}
