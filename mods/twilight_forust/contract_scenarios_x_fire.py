import json
from pathlib import Path

from contract_scenarios_x_items2 import base

PORTAL_JSON = Path(__file__).resolve().parents[2] / "planning/mods/twilight_forust.contract/twilight_portal.json"
L1_BACK = "twilight_portal: L1: the player goes back through the arrival portal to the overworld"
TWILIGHT = "twilight_forust:twilight_forest"
OAK_LOG = "twilight_forust:twilight_oak_log"
OAK_LEAVES = "twilight_forust:twilight_oak_leaves"
JET = "twilight_forust:fire_jet"
COVER_LOG = "burn 5/5"
COVER_LEAVES = "burn 30/60"
COVER_JET = "5x5x5 fire box, 2 damage every 5 ticks"
COVER_BOUNCE = "10-tick bounce timer"


def fire_row(block, vanilla, covers, level, name):
    steps = base() + [
        {"command": "gamerule fire_spread_radius_around_player 128"},
        {"command": "gamerule random_tick_speed 3"},
        {"command": "time set noon"},
    ]
    rows = ((0, block), (2, vanilla), (4, "minecraft:stone"))
    for z, kind in rows:
        for x in range(12):
            steps.append({"setblock": [x, 0, z, kind]})
            steps.append({"setblock": [x, 1, z, "minecraft:fire"]})
    steps += [
        {"wait": 400},
        {"wait": 400},
        {"wait": 400},
        {"expect_blocks": [0, 0, 0, 11, 0, 0, block.split("[")[0], "<=11"]},
        {"expect_blocks": [0, 0, 2, 11, 0, 2, vanilla.split("[")[0], "<=11"]},
        {"expect_blocks": [0, 0, 4, 11, 0, 4, "minecraft:stone", ">=12"]},
        {"command": "gamerule fire_spread_radius_around_player 128"},
    ]
    return {
        "name": name,
        "level": level,
        "covers": covers,
        "area": [16, 8],
        "steps": steps,
    }


def jet_steps():
    steps = base() + [{"command": "gamerule random_tick_speed 4096"}]
    for x in range(-2, 7):
        for z in range(-2, 3):
            steps.append({"setblock": [x, 0, z, "minecraft:stone"]})
    steps += [
        {"setblock": [9, 0, 0, "minecraft:stone"]},
        {"tp": [9, 1, 0]},
        {"setblock": [0, 0, 0, "minecraft:lava"]},
        {"setblock": [0, 1, 0, JET]},
        {"ctl": ["command", 'summon minecraft:cow {x} {y} {z} {NoAI:1b,Tags:["tfjet_in"],Attributes:[{id:"minecraft:max_health",base:100d}]}'], "at": [1, 1, 1]},
        {"ctl": ["command", 'summon minecraft:cow {x} {y} {z} {NoAI:1b,Tags:["tfjet_out"],Attributes:[{id:"minecraft:max_health",base:100d}]}'], "at": [4, 1, 0]},
        {"wait": 5},
        {"data": {"entity": "@e[tag=tfjet_in,limit=1]", "path": "Health"}, "save": "h_in0"},
        {"data": {"entity": "@e[tag=tfjet_out,limit=1]", "path": "Health"}, "save": "h_out0"},
        {"wait": 100},
        {"data": {"entity": "@e[tag=tfjet_in,limit=1]", "path": "Health"}, "save": "h_in1"},
        {"data": {"entity": "@e[tag=tfjet_out,limit=1]", "path": "Health"}, "save": "h_out1"},
        {"expect_value": "$h_in0 - $h_in1 >= 2"},
        {"expect_value": "$h_in0 - $h_in1 <= 24"},
        {"expect_value": "$h_out0 - $h_out1 <= 0"},
        {"command": "gamerule random_tick_speed 3"},
    ]
    return steps


def portal_steps():
    data = json.loads(PORTAL_JSON.read_text(encoding="utf-8"))
    l1 = next(s["steps"] for s in data["scenarios"] if s["name"] == L1_BACK)
    enter = next(i for i, s in enumerate(l1) if s.get("tp") == [0, 0.5, 0])
    return l1[: enter + 1] + [
        {"wait": 90},
        {"command": f"execute if dimension {TWILIGHT} run say IN_TWILIGHT"},
        {"expect_message": "IN_TWILIGHT"},
        {"wait": 20},
        {"command": f"execute if dimension {TWILIGHT} run say STILL_IN_TWILIGHT"},
        {"expect_message": "STILL_IN_TWILIGHT"},
        {"command": "tp @s ~ ~3 ~"},
        {"wait": 40},
        {"wait": 100},
        {"command": "execute if dimension minecraft:overworld run say BACK_IN_OVERWORLD"},
        {"expect_message": "BACK_IN_OVERWORLD"},
    ]


SCENARIOS = {
    "twilight_oak_log": [
        fire_row(OAK_LOG, "minecraft:oak_log", [COVER_LOG], 1, "twilight_oak_log: burn 5/5: fire burns a row of logs like vanilla oak logs"),
    ],
    "twilight_oak_leaves": [
        fire_row(OAK_LEAVES + "[persistent=true]", "minecraft:oak_leaves[persistent=true]", [COVER_LEAVES], 2,
                 "twilight_oak_leaves: burn 30/60: fire burns a row of leaves like vanilla oak leaves"),
    ],
    "fire_jet": [
        {
            "name": "fire_jet: 5x5x5 box: a lit jet hurts a cow inside the box and not one outside",
            "level": 1,
            "covers": [COVER_JET],
            "area": [16, 8],
            "steps": jet_steps(),
        },
    ],
    "twilight_portal": [
        {
            "name": "twilight_portal: L2: a player in the arrival portal is not sent back in the first ticks",
            "level": 2,
            "covers": [COVER_BOUNCE],
            "steps": portal_steps(),
        },
    ],
}
