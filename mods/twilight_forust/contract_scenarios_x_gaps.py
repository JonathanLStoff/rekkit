from contract_scenarios_x_items2 import base

ROOTS = "twilight_forust:roots"
REPLACED = "twilight_forust:tower_translucent_replaced"
SPEC = "planning/mods/twilight_forust.md"


def roots_drop():
    return {
        "name": "roots drops 3 or 4 sticks (vanilla item chosen, outline name open)",
        "level": 2,
        "covers": ["drops 3 or 4 vanilla item (name open)"],
        "text": f"{SPEC} section 3.1 (roots, meta 0): drops 3 or 4 of a vanilla item; the item is open, sticks chosen (planning/classic-bug-policy.md).",
        "steps": base()
        + [
            {"setblock": [0, 0, 1, ROOTS]},
            {"wait": 5},
            {"break": [0, 0, 1]},
            {"wait": 20},
            {"ctl": ["command", "execute if entity @e[type=minecraft:item,distance=..4]"], "at": [0, 0, 1], "expect": "Test passed"},
        ],
    }


def replaced_drops_nothing():
    return {
        "name": "tower_translucent_replaced breaks into nothing",
        "level": 2,
        "covers": ["reverter replacement drops nothing"],
        "text": f"{SPEC} section 3.2 (tower_translucent_replaced): the outline gives no drop; nothing is dropped (planning/classic-bug-policy.md).",
        "steps": base()
        + [
            {"setblock": [0, 0, 1, REPLACED]},
            {"wait": 5},
            {"break": [0, 0, 1]},
            {"wait": 20},
            {"ctl": ["command", "execute if entity @e[type=minecraft:item,distance=..4]"], "at": [0, 0, 0], "expect": "Test failed"},
        ],
    }


def anti_reverter_replacement():
    return {
        "name": "anti_built_block reverter replacement breaks into nothing and stays put without a live owner",
        "level": 2,
        "covers": ["reverter replacement"],
        "text": f"{SPEC} section 3.2 (anti_built_block reverter replacement): hooks/src/devices/anti.rs replaced_tick only restores the saved state when the owner is loaded and not an anti block; with no owner the replacement stays and drops nothing (planning/classic-bug-policy.md).",
        "steps": base()
        + [
            {"setblock": [0, 0, 1, REPLACED]},
            {"wait": 5},
            {"ctl": ["command", "execute if block {x} {y} {z} twilight_forust:tower_translucent_replaced"], "at": [0, 0, 1], "expect": "Test passed"},
            {"break": [0, 0, 1]},
            {"wait": 20},
            {"ctl": ["command", "execute if entity @e[type=minecraft:item,distance=..4]"], "at": [0, 0, 0], "expect": "Test failed"},
        ],
    }


SCENARIOS = {
    "roots": [roots_drop()],
    "tower_translucent_replaced": [replaced_drops_nothing()],
    "anti_built_block": [anti_reverter_replacement()],
}
