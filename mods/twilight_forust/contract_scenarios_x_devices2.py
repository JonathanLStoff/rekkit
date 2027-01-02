from contract_scenarios_x_items2 import base

VANISHING = "twilight_forust:vanishing_block"
LOCKED = "twilight_forust:locked_vanishing_block"
STONE = "minecraft:stone"
TNT = "minecraft:tnt"
AIR = "minecraft:air"
SPEC = "planning/mods/twilight_forust.md"


def not_obtainable(item, covers):
    return {
        "name": f"{item} has no recipe",
        "level": 2,
        "covers": covers,
        "text": f"{SPEC}: {item} is drawn by its thrown entity, not crafted, not in the creative tab, not dropped by a loot table; this step checks the recipe only.",
        "steps": base()
        + [
            {"ctl": ["command", f"recipe give @s twilight_forust:{item}"], "expect": f"Can't find element 'twilight_forust:{item}'"},
        ],
    }


def blast_resists(block, name, covers, state, after=()):
    return {
        "name": name,
        "level": 3,
        "covers": covers,
        "for":[block.split(":")[-1]],
        "text": f"{SPEC}: a strong explosion beside the block leaves it standing while a stone block at the same distance is destroyed, so its blast resistance is above stone's.",
        "steps": base()
        + [
            {"setblock": [0, 1, 3, block]},
            {"setblock": [0, 1, 5, STONE]},
            {"wait": 5},
            {"command": "gamemode creative @s"},
            {"ctl": ["command", "summon minecraft:tnt {x}.5 {y} {z}.5 {fuse:1}"], "at": [0, 1, 4]},
            {"wait": 40},
            {"expect_block": [0, 1, 3, block]},
            {"expect_block": [0, 1, 3, state]},
            {"expect_block": [0, 1, 5, AIR]},
        ]
        + list(after),
    }


SCENARIOS = {
    "hydra_mortar": [
        not_obtainable("hydra_mortar", ["drawn by the thrown hydra mortar, not obtainable"]),
    ],
    "lich_bolt": [
        not_obtainable("lich_bolt", ["drawn by the thrown lich bolt, not obtainable"]),
    ],
    "lich_bomb": [
        not_obtainable("lich_bomb", ["drawn by the thrown lich bomb, not obtainable"]),
    ],
    "vanishing_block": [
        blast_resists(VANISHING, "vanishing block survives a strong blast that destroys stone", ["blast 6000"],
                      "\\[active=false\\]",
                      [{"interact": [0, 1, 3]}, {"wait": 2}, {"expect_block": [0, 1, 3, "\\[active=true\\]"]}]),
    ],
    "locked_vanishing_block": [
        blast_resists(LOCKED, "locked vanishing block survives a strong blast that destroys stone", ["blast 6000000"],
                      "\\[locked=true\\]"),
    ],
}
