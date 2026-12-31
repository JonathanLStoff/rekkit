import json
from fractions import Fraction
from math import ceil

M = "twilight_forust:"
MAZE = M + "mazestone"

TOOLS = {
    "minecraft:wooden_hoe": ("hoe", Fraction(2)),
    "minecraft:iron_axe": ("axe", Fraction(6)),
    "minecraft:iron_pickaxe": ("pickaxe", Fraction(6)),
    "minecraft:netherite_pickaxe": ("pickaxe", Fraction(9)),
}

ROWS = [
    {"block": "mazestone", "level": 2, "attr": "hardness 100", "need": "pickaxe", "hardness": 100, "held": "minecraft:netherite_pickaxe", "mult": Fraction(1), "requires": True},
    {"block": "built_tower_block", "level": 1, "attr": "hardness 50", "need": "pickaxe", "hardness": 50, "held": "minecraft:netherite_pickaxe", "mult": Fraction(1), "requires": True},
    {"block": "anti_built_block", "level": 2, "attr": "mines at 0.3", "need": "pickaxe", "hardness": 50, "held": "minecraft:iron_pickaxe", "mult": Fraction(3, 10), "requires": True},
    {"block": "towerwood_planks", "level": 1, "attr": "hardness 40", "need": "pickaxe", "hardness": 40, "held": "minecraft:netherite_pickaxe", "mult": Fraction(1), "requires": True},
    {"block": "infested_towerwood", "level": 3, "attr": "break speed x0.75", "need": "pickaxe", "hardness": 40, "held": "minecraft:iron_pickaxe", "mult": Fraction(3, 4), "requires": True},
    {"block": "nagastone", "level": 1, "attr": "hardness 1.5", "need": "pickaxe", "hardness": Fraction(3, 2), "held": None, "mult": Fraction(1), "requires": True},
    {"block": "naga_spawner", "level": 2, "attr": "hardness 20", "need": "pickaxe", "hardness": 20, "held": None, "mult": Fraction(1), "requires": False},
    {"block": "roots", "level": 2, "attr": "hardness 2.0", "need": None, "hardness": 2, "held": None, "mult": Fraction(1), "requires": False},
    {"block": "hedge", "level": 2, "attr": "hardness 2.0", "need": "hoe", "hardness": 2, "held": None, "mult": Fraction(1), "requires": False},
    {"block": "twilight_oak_leaves", "level": 2, "attr": "hardness 0.2", "need": "hoe", "hardness": Fraction(1, 5), "held": None, "mult": Fraction(1), "requires": False},
    {"block": "uncrafting_table", "level": 1, "attr": "hardness 2.5", "need": "axe", "hardness": Fraction(5, 2), "held": None, "mult": Fraction(1), "requires": False},
    {"block": "twilight_oak_log", "level": 1, "attr": "hardness 2.0", "need": "axe", "hardness": 2, "held": None, "mult": Fraction(1), "requires": False},
    {"block": "canopy_log", "level": 1, "attr": "hardness 2.0", "need": "axe", "hardness": 2, "held": None, "mult": Fraction(1), "requires": False},
    {"block": "darkwood_log", "level": 1, "attr": "hardness 2.0", "need": "axe", "hardness": 2, "held": None, "mult": Fraction(1), "requires": False},
    {"block": "mangrove_log", "level": 1, "attr": "hardness 2.0", "need": "axe", "hardness": 2, "held": None, "mult": Fraction(1), "requires": False},
]

OWNED = {
    "ctl": ["command", 'data merge block {x} {y} {z} {owner:"[1000000,100,1000000]"}'],
    "at": [0, 1, 0],
    "expect": "(?i)modified",
}

CONTROL = {"block": "minecraft:oak_log", "need": "axe", "hardness": 2, "held": "minecraft:iron_axe", "mult": Fraction(1), "requires": True, "expected": 10}


def expected_damage(row):
    cat, speed = TOOLS.get(row["held"], (None, Fraction(1)))
    effective = cat is not None and cat == row["need"]
    if not effective:
        speed = Fraction(1)
    speed = speed * row["mult"]
    divisor = 30 if (effective or not row["requires"]) else 100
    return speed / Fraction(row["hardness"]) / divisor


def expected_ticks(row):
    return ceil(1 / expected_damage(row))


def timed_dig(row):
    ticks = expected_ticks(row)
    early = max(1, round(ticks * Fraction(3, 5)))
    late = round(ticks * Fraction(13, 10)) + 10
    block_id = M + row["block"]
    steps = [{"command": "gamemode survival"}, {"command": "tick rate 20"}]
    steps += [
        {"setblock": [0, 1, 2, "minecraft:stone"]},
        {"tp": [0, 2.0, 2.0]},
        {"setblock": [0, 1, 0, block_id]},
        *([OWNED] if row["block"] == "built_tower_block" else []),
        {"command": "clear @s"},
        *([{"hold": row["held"]}] if row["held"] else []),
        {"look": [180, 45]},
        {"wait": 5},
        *([{"ctl": ["mouse", "left", "click"]}] if early < 6 else [
            {"ctl": ["mouse", "left", "down"]},
            {"wait": early},
            {"ctl": ["mouse", "left", "up"]},
        ]),
        {"wait": 5},
        {"expect_block": [0, 1, 0, block_id + "\\b"]},
        {"ctl": ["mouse", "left", "down"]},
        {"wait": late},
        {"ctl": ["mouse", "left", "up"]},
        {"wait": 5},
        {"expect_block": [0, 1, 0, "minecraft:air(\\[.*\\])?"]},
    ]
    return {
        "name": "%s: %s, timed dig stands at %d ticks, gone at %d" % (row["block"], row["attr"], early, late),
        "level": row["level"],
        "covers": [row["attr"]],
        "area": [8, 8],
        "steps": steps,
    }


SCENARIOS = {
    "mazestone": [
        {
            "name": "mazestone: an iron pickaxe takes 16 durability for one block",
            "level": 2,
            "covers": ["non-mazebreaker tool takes 16 damage"],
            "area": [8, 8],
            "steps": [
                {"command": "gamemode survival"},
                {"command": "tick rate 20"},
                {"command": "effect give @s minecraft:haste 1000 9"},
                {"setblock": [0, 1, 2, "minecraft:stone"]},
                {"tp": [0, 2.0, 2.0]},
                {"setblock": [0, 1, 0, MAZE]},
                {"command": "clear @s"},
                {"hold": "minecraft:iron_pickaxe"},
                {"look": [180, 45]},
                {"wait": 5},
                {"ctl": ["mouse", "left", "down"]},
                {"wait": 300},
                {"ctl": ["mouse", "left", "up"]},
                {"wait": 4},
                {"expect_block": [0, 1, 0, "minecraft:air(\\[.*\\])?"]},
                {"ctl": ["inventory"], "expect": "\"durability_left\": 234\\b"},
            ],
        }
    ],
}

for _row in ROWS:
    SCENARIOS.setdefault(_row["block"], []).append(timed_dig(_row))
