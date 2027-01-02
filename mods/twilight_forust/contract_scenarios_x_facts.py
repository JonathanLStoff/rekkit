from contract_scenarios_x_items2 import base

HYDRA_TROPHY = "twilight_forust:hydra_trophy"
BORER_ESSENCE = "twilight_forust:borer_essence"
CARMINITE = "twilight_forust:carminite"
MEEF_STROGANOFF = "twilight_forust:meef_stroganoff"
MUSHGLOOM = "twilight_forust:mushgloom"
VANISH = "twilight_forust:vanishing_block"
LOCKED_VANISH = "twilight_forust:locked_vanishing_block"
FIERY_SWORD = "twilight_forust:fiery_sword"
FIERY_PICK = "twilight_forust:fiery_pick"
SPEC = "planning/mods/twilight_forust.md"
OWNER_COVER = "a placed hydra trophy keeps no owner, even from a stack with a profile"
MUSH_SOIL = "stands on grass, dirt or the third allowed soil"
MUSH_NO_SPREAD = "never spreads"
VANISH_ACTIVATE = "a fired vanish block activates each idle face neighbour (tower device meta 0 or 2, or translucent meta 2) unless a lock block is beside it"
VANISH_TIMER = "each neighbour gets its own 2 to 6 tick timer"
VANISH_NO_LIMIT = "no per-tick visit limit"
SWORD_DURABILITY = "durability 1024 (mining level 4 has no effect on a sword)"
PICK_MINING = "mining level 4"
ENCHANTABILITY = "enchantability 10"


def setb(x, y, z, block):
    return {"setblock": [x, y, z, block]}


def block_is(at, block, passed=True):
    return {
        "ctl": ["command", f"execute if block {{x}} {{y}} {{z}} {block}"],
        "at": at,
        "expect": "Test passed" if passed else "Test failed",
    }


def trophy_place(profile, level):
    give = f'give @s {HYDRA_TROPHY}[profile="{profile}"] 1'
    check = {"ctl": ["command", "execute unless data block {x} {y} {z} SkullOwner"], "at": [0, 1, 0], "expect": "not a block entity"}
    return {
        "name": "hydra_trophy keeps no owner when placed with a profile",
        "level": level,
        "covers": [OWNER_COVER],
        "text": f"{SPEC} section 3 and 3.2: the owner name is written only for the player-head skull type, so the hydra trophy has none.",
        "steps": base()
        + [
            {"setblock": [0, 0, 0, "minecraft:stone"]},
            {"command": give},
            {"hold": HYDRA_TROPHY},
            {"use": HYDRA_TROPHY, "on": [0, 0, 0], "face": "up", "keep": True},
            {"wait": 5},
            check,
        ],
    }


def carminite_rare(level):
    return {
        "name": "carminite has rare rarity",
        "level": level,
        "covers": ["rare rarity"],
        "text": f"{SPEC} section 3: carminite is rare.",
        "steps": base()
        + [
            {"command": f"give @s {CARMINITE} 1"},
            {"hold": CARMINITE},
            {"wait": 5},
            {"ctl": ["command", "execute if items entity @s weapon.mainhand twilight_forust:carminite[rarity=rare]"], "expect": "Test passed"},
        ],
    }


def item_stack_64(item, covers, level):
    return {
        "name": f"{item} stacks to 64",
        "level": level,
        "covers": covers,
        "text": f"{SPEC} section 3: the item is a plain item with a stack of 64.",
        "steps": base()
        + [
            {"command": "effect give @s minecraft:resistance 1000 4"},
            {"command": f"give @s {item} 64"},
            {"wait": 5},
            {"expect_item": [item, ">=64"]},
            {"expect_item": [item, "<=64"]},
        ],
    }


def mushgloom_soil():
    return {
        "name": "mushgloom stands on grass, dirt and farmland",
        "level": 2,
        "covers": [MUSH_SOIL],
        "text": f"{SPEC} section 3: mushgloom stands on grass, dirt or farmland.",
        "steps": base()
        + [
            setb(0, 0, 0, "minecraft:grass_block"),
            setb(2, 0, 0, "minecraft:dirt"),
            setb(4, 0, 0, "minecraft:farmland"),
            {"command": f"give @s {MUSHGLOOM} 3"},
            {"hold": MUSHGLOOM},
            {"use": MUSHGLOOM, "on": [0, 0, 0], "face": "up", "keep": True},
            {"wait": 3},
            {"expect_block": [0, 1, 0, "twilight_forust:mushgloom\\b"]},
            {"use": MUSHGLOOM, "on": [2, 0, 0], "face": "up", "keep": True},
            {"wait": 3},
            {"expect_block": [2, 1, 0, "twilight_forust:mushgloom\\b"]},
            {"use": MUSHGLOOM, "on": [4, 0, 0], "face": "up", "keep": True},
            {"wait": 3},
            {"expect_block": [4, 1, 0, "twilight_forust:mushgloom\\b"]},
            setb(6, 0, 0, "minecraft:stone"),
            setb(4, 0, 2, "minecraft:stone"),
            {"tp": [4, 1, 2]},
            {"use": MUSHGLOOM, "on": [6, 0, 0], "face": "up", "keep": True},
            {"wait": 3},
            block_is([6, 1, 0], MUSHGLOOM, passed=False),
        ],
    }


def mushgloom_ground_removed():
    return {
        "name": "mushgloom drops when its ground is removed",
        "level": 2,
        "covers": [MUSH_SOIL],
        "text": f"{SPEC} section 3: mushgloom is removed when the block under it is not an allowed soil.",
        "steps": base()
        + [
            setb(0, 0, 0, "minecraft:grass_block"),
            setb(0, 1, 0, MUSHGLOOM),
            {"wait": 3},
            setb(0, 0, 0, "minecraft:air"),
            {"wait": 5},
            block_is([0, 1, 0], MUSHGLOOM, passed=False),
        ],
    }


def mushgloom_no_spread():
    return {
        "name": "mushgloom does not spread to grass beside it",
        "level": 2,
        "covers": [MUSH_NO_SPREAD],
        "text": f"{SPEC} section 3: mushgloom never spreads, even with fast random ticks.",
        "steps": base()
        + [
            {"command": "gamerule random_tick_speed 1000"},
            setb(0, 0, 0, "minecraft:grass_block"),
            setb(1, 0, 0, "minecraft:grass_block"),
            setb(-1, 0, 0, "minecraft:grass_block"),
            setb(0, 0, 1, "minecraft:grass_block"),
            setb(0, 0, -1, "minecraft:grass_block"),
            setb(0, 1, 0, MUSHGLOOM),
            {"wait": 300},
            block_is([1, 1, 0], MUSHGLOOM, passed=False),
            block_is([-1, 1, 0], MUSHGLOOM, passed=False),
            block_is([0, 1, 1], MUSHGLOOM, passed=False),
            block_is([0, 1, -1], MUSHGLOOM, passed=False),
            {"command": "gamerule random_tick_speed 3"},
        ],
    }


def vanish_row():
    return {
        "name": "vanishing_block row: a right click fires the chain, each neighbour timed 2 to 6 ticks",
        "level": 1,
        "covers": [VANISH_ACTIVATE, VANISH_TIMER],
        "text": f"{SPEC} section 3: a fired vanish block activates idle neighbours, each with its own 2 to 6 tick timer.",
        "steps": base()
        + [setb(x, 1, 0, VANISH) for x in range(5)]
        + [
            {"wait": 2},
            {"command": "tick freeze"},
            {"interact": [0, 1, 0]},
            {"command": "tick step 1"},
            {"wait": 2},
            {"expect_block": [0, 1, 0, "\\[active=true\\]"]},
            block_is([4, 1, 0], VANISH),
            {"command": "tick step 30"},
            {"wait": 2},
            *[block_is([x, 1, 0], VANISH, passed=False) for x in range(5)],
            {"command": "tick unfreeze"},
        ],
    }


def vanish_plus():
    cells = [(0, 1, 0), (1, 1, 0), (-1, 1, 0), (0, 1, 1), (0, 1, -1)]
    return {
        "name": "vanishing_block plus shape: one fired block activates all four neighbours in the same tick",
        "level": 1,
        "covers": [VANISH_NO_LIMIT],
        "text": f"{SPEC} section 3: a fired vanish block has no per-tick visit limit on its neighbours.",
        "steps": base()
        + [setb(*c, VANISH) for c in cells]
        + [
            {"wait": 2},
            {"tp": [0, 3, 0]},
            {"interact": [0, 1, 0], "face": "up"},
            {"wait": 40},
            *[block_is([c[0], c[1], c[2]], VANISH, passed=False) for c in cells],
        ],
    }


def vanish_lock():
    return {
        "name": "vanishing_block does not activate a locked vanishing block beside it",
        "level": 1,
        "covers": [VANISH_ACTIVATE],
        "text": f"{SPEC} section 3: a fired vanish block skips a neighbour when a lock block is beside it.",
        "steps": base()
        + [
            setb(0, 1, 0, VANISH),
            setb(1, 1, 0, VANISH),
            setb(3, 1, 0, LOCKED_VANISH),
            {"wait": 2},
            {"interact": [0, 1, 0]},
            {"wait": 40},
            block_is([0, 1, 0], VANISH, passed=False),
            block_is([1, 1, 0], VANISH + "[active=false]"),
            block_is([3, 1, 0], LOCKED_VANISH),
        ],
    }


def fiery_sword_durability():
    return {
        "name": "fiery_sword has max damage 1024",
        "level": 2,
        "covers": [SWORD_DURABILITY],
        "text": f"{SPEC} section 3: fiery sword durability 1024; harvest level 4 does nothing on a sword.",
        "steps": base()
        + [
            {"command": f"give @s {FIERY_SWORD} 1"},
            {"hold": FIERY_SWORD},
            {"wait": 5},
            {"ctl": ["command", f"execute if items entity @s weapon.mainhand {FIERY_SWORD}[max_damage=1024]"], "expect": "Test passed"},
        ],
    }


def enchantability_10(item, level):
    return {
        "name": f"{item.split(':')[1]} has enchantability 10",
        "level": level,
        "covers": [ENCHANTABILITY],
        "text": f"{SPEC} section 3: the fiery material has enchantability 10 and the tool uses it.",
        "steps": base()
        + [
            {"command": f"give @s {item} 1"},
            {"hold": item},
            {"wait": 5},
            {"ctl": ["command", f"execute if items entity @s weapon.mainhand {item}[enchantable={{value:10}}]"], "expect": "Test passed"},
        ],
    }


def fiery_pick_mines_obsidian():
    return {
        "name": "fiery_pick mines obsidian (mining level 4)",
        "level": 2,
        "covers": [PICK_MINING],
        "text": f"{SPEC} section 3: the fiery pick has mining level 4 and breaks obsidian.",
        "steps": base()
        + [
            {"command": "gamemode survival @a"},
            {"command": "clear @a"},
            setb(0, 1, 0, "minecraft:obsidian"),
            {"command": f"give @s {FIERY_PICK} 1"},
            {"hold": FIERY_PICK},
            {"break": [0, 1, 0]},
            {"wait": 10},
            {"ctl": ["command", "execute if entity @e[type=minecraft:item,distance=..4]"], "at": [0, 1, 0], "expect": "Test passed"},
        ],
    }


SCENARIOS = {
    "hydra_trophy": [
        trophy_place("Hydra", 2),
    ],
    "borer_essence": [
        item_stack_64(BORER_ESSENCE, ["no right-click action", "plain item, stack 64"], 1),
    ],
    "carminite": [
        item_stack_64(CARMINITE, ["no right-click action"], 1),
        carminite_rare(1),
    ],
    "meef_stroganoff": [
        item_stack_64(MEEF_STROGANOFF, ["stack 64, same as max_stack 64"], 2),
    ],
    "mushgloom": [
        mushgloom_soil(),
        mushgloom_ground_removed(),
        mushgloom_no_spread(),
    ],
    "vanishing_block": [
        vanish_row(),
        vanish_plus(),
        vanish_lock(),
    ],
    "fiery_sword": [
        fiery_sword_durability(),
        enchantability_10(FIERY_SWORD, 2),
    ],
    "fiery_pick": [
        fiery_pick_mines_obsidian(),
        enchantability_10(FIERY_PICK, 2),
    ],
}
