from collections import Counter

PEACOCK = "twilight_forust:peacock_feather_fan"
SCEPTER_TWILIGHT = "twilight_forust:scepter_twilight"
SCEPTER_LIFE = "twilight_forust:scepter_life_draining"
ORE_MAGNET = "twilight_forust:ore_magnet"
TOWER_KEY = "twilight_forust:tower_key"
IRONWOOD_RAW = "twilight_forust:ironwood_raw"
IRONWOOD_INGOT = "twilight_forust:ironwood_ingot"
HYDRA_CHOP = "twilight_forust:hydra_chop"
MINOTAUR_AXE = "twilight_forust:minotaur_axe"
TORCH_PLANT = "twilight_forust:torchberry_plant"
TORCHBERRIES = "twilight_forust:torchberries"
RAVENS_FEATHER = "twilight_forust:ravens_feather"
MAGIC_FOCUS = "twilight_forust:magic_map_focus"
MAZE_FOCUS = "twilight_forust:maze_map_focus"
FIERY_INGOT = "twilight_forust:fiery_ingot"
FIERY_BLOOD = "twilight_forust:fiery_blood"
FIERY_SWORD = "twilight_forust:fiery_sword"
FIERY_PICK = "twilight_forust:fiery_pick"
IRONWOOD_PICK = "twilight_forust:ironwood_pick"
IRONWOOD_HOE = "twilight_forust:ironwood_hoe"
STEELEAF = "twilight_forust:steeleaf"
LIVEROOT = "twilight_forust:liveroot"
MOONWORM_QUEEN = "twilight_forust:moonworm_queen"
PAPER = "minecraft:paper"
STICK = "minecraft:stick"
BLAZE_ROD = "minecraft:blaze_rod"
IRON_INGOT = "minecraft:iron_ingot"
GOLD_NUGGET = "minecraft:gold_nugget"
GLOWSTONE = "minecraft:glowstone_dust"
SPIDER_EYE = "minecraft:fermented_spider_eye"
ENDER_PEARL = "minecraft:ender_pearl"
FURNACE = "minecraft:furnace"
COAL = "minecraft:coal"
ZOMBIE = "minecraft:zombie"
CRAFTING_TABLE = "minecraft:crafting_table"
SCEPTER_CHARGES = "99 charges"


def base():
    return [
        {"command": "tick unfreeze"},
        {"command": "tick rate 20"},
        {"command": "kill @e[type=minecraft:item,distance=..24]"},
        {"command": "gamemode survival @s"},
        {"command": "clear @s"},
    ]


def setup(item):
    return base() + [{"give": item, "count": 1}, {"hold": item}, {"wait": 5}]


def has(sel, item, present=True):
    word = "if" if present else "unless"
    return {"ctl": ["command", f"execute {word} items entity @s {sel} {item}"], "expect": "Test passed"}


def shaped(pattern, key):
    cells = []
    for row in pattern:
        for ch in row.ljust(3):
            cells.append(key.get(ch))
    return cells + [None] * (9 - len(cells))


def shapeless(ingredients):
    return list(ingredients) + [None] * (9 - len(ingredients))


def craft(name, level, covers, grid, result, count=1, after=None, text=None):
    counts = Counter(g for g in grid if g)
    steps = base() + [{"setblock": [0, 0, 1, CRAFTING_TABLE]}, {"wait": 5}]
    for item, n in counts.items():
        steps.append({"give": item, "count": n})
    steps += [{"wait": 5}, {"interact": [0, 0, 1], "keep": True}, {"wait": 10}]
    for slot, item in enumerate(counts):
        steps.append({"click_slot": slot})
        for j, g in enumerate(grid):
            if g == item:
                steps.append({"click_slot": 100 + j, "right": True})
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
    if after:
        steps += after(result)
    scenario = {"name": name, "level": level, "covers": [covers], "steps": steps}
    if text:
        scenario["text"] = text
    return scenario


def enchant_check(enchant):
    def check(result):
        return [
            {"hold": result},
            {"wait": 5},
            has("weapon.mainhand", f"{result}[minecraft:enchantments={enchant}]"),
        ]
    return check


def armour_check(enchant, slot):
    def check(result):
        return [
            {"equip": result},
            {"wait": 5},
            has(f"armor.{slot}", f"{result}[minecraft:enchantments={enchant}]"),
        ]
    return check


def max_durability(item, value, covers, text, level=2):
    return {
        "name": f"{item.split(':')[1]} has {value} durability",
        "level": level,
        "covers": [covers],
        "text": text,
        "steps": setup(item) + [has("weapon.mainhand", f"{item}[minecraft:max_damage={value}]")],
    }


def jump_boost():
    return {
        "name": "peacock fan right click gives Jump Boost 1 for 45 ticks",
        "level": 2,
        "covers": ["Jump Boost 1 for 45 ticks"],
        "text": "planning/mods/twilight_forust.partK3.md: right click without sneaking gives jump boost amplifier 0 for 45 ticks (ItemTFPeacockFan JUMP_TICKS 45).",
        "steps": setup(PEACOCK)
        + [
            {"use_item": 0.1},
            {"ctl": ["command", "data get entity @s active_effects"], "expect": r"\{(?![^}]*amplifier:[1-9])[^}]*duration: (2[5-9]|3[0-9]|4[0-5]), show_icon: 1b, id: .{0,2}minecraft:jump_boost"},
            {"wait": 60},
            {"ctl": ["command", 'execute unless data entity @s active_effects[{id:"minecraft:jump_boost"}]'], "expect": "Test passed"},
        ],
    }


def kept_on_death():
    return {
        "name": "tower key is kept on death",
        "level": 2,
        "covers": ["looked for only, never taken, kept on death"],
        "text": "planning/mods/twilight_forust.partB.md section 4 death: any tower key in the inventory is kept on death regardless of charms.",
        "steps": [{"command": "gamerule keep_inventory false"}]
        + setup(TOWER_KEY)
        + [{"command": "damage @s 100 minecraft:generic"}, {"wait": 40}, {"ctl": ["respawn"]}, {"wait": 20}, has("container.*", TOWER_KEY)],
    }


def ironwood_two_ingots():
    return {
        "name": "ironwood raw smelts to two ironwood ingots",
        "level": 1,
        "covers": ["smelts to two ironwood ingots"],
        "text": "planning/mods/twilight_forust.partB.md section 2 smelting and partA item notes: one ironwood raw gives two ironwood ingots.",
        "steps": base()
        + [
            {"setblock": [0, 0, 1, FURNACE]},
            {"wait": 5},
            {"insert": [0, 0, 1, IRONWOOD_RAW, 1]},
            {"insert": [0, 0, 1, COAL, 1]},
            {"wait": 300},
            {"expect_container": [0, 0, 1, IRONWOOD_INGOT, ">=2"]},
        ],
    }


def hydra_chop_regen():
    return {
        "name": "hydra chop gives Regeneration amplifier 0",
        "level": 2,
        "covers": ["Regeneration amplifier 0, duration argument 5 (unit open)"],
        "text": "planning/mods/twilight_forust.partB.md section 2 food: hydra chop gives regeneration at amplifier 0.",
        "steps": [
            {"command": "difficulty easy"},
            {"command": "gamemode survival"},
            {"command": "effect give @s minecraft:hunger 5 255"},
            {"wait": 105},
            {"give": HYDRA_CHOP, "count": 1},
            {"hold": HYDRA_CHOP},
            {"command": "tick rate 20"},
            {"use_item": 2},
            {"wait": 10},
            {"ctl": ["command", "data get entity @s active_effects"], "expect": r"show_icon: 1b, id:[^}]*minecraft:regeneration"},
        ],
    }


def minotaur_attack():
    return {
        "name": "minotaur axe hits 6 more than a bare hand",
        "level": 2,
        "covers": ["attack 7"],
        "text": "planning/mods/twilight_forust.partB.md section 1b: minotaur axe attack 7 total, bare hand 1; difference 6.",
        "steps": base()
        + hit_zombie("bare")
        + setup(MINOTAUR_AXE)
        + hit_zombie("axe")
        + [{"expect_value": "$axe - $bare == 6"}],
    }


def hit_zombie(save):
    return [
        {"command": "difficulty easy"},
        {"command": "time set midnight"},
        {"summon": ZOMBIE, "at": [0, 1, 0], "nbt": '{NoAI:1b,attributes:[{id:"minecraft:armor",base:0d}]}'},
        {"wait": 25},
        {"attack": ZOMBIE, "save": save},
        {"command": "kill @e[type=minecraft:zombie]"},
        {"wait": 5},
    ]


def torchberry_drop():
    return {
        "name": "torchberry plant drops torchberries",
        "level": 2,
        "covers": ["drops torchberries"],
        "text": "planning/mods/twilight_forust.partA.md drops: meta 13 drops one torchberry item.",
        "steps": base()
        + [
            {"setblock": [0, 0, 1, TORCH_PLANT]},
            {"wait": 5},
            {"break": [0, 0, 1]},
            {"wait": 20},
            {"tp": [0, 0, 1]},
            {"wait": 20},
            {"expect_item": [TORCHBERRIES, ">=1"]},
        ],
    }


def scepter_life_drain():
    return {
        "name": "scepter of life draining drains a zombie every 5 ticks and slows it",
        "level": 1,
        "covers": ["drain every 5 ticks", "Slowness 3"],
        "text": "planning/mods/twilight_forust.partB.md section 1: drain every 5 ticks, Slowness 3 for 20 ticks on the target.",
        "steps": base()
        + [
            {"command": "difficulty easy"},
            {"summon": ZOMBIE, "at": [0, 1, 0], "nbt": "{NoAI:1b}"},
            {"wait": 5},
            {"give": SCEPTER_LIFE, "count": 1},
            {"hold": SCEPTER_LIFE},
            {"wait": 5},
            {"use_item": 0.6},
            {"ctl": ["command", "data get entity @e[type=minecraft:zombie,limit=1] active_effects"], "expect": r"(?=.*minecraft:slowness)(?=.*amplifier:\s*2b)"},
            {"command": "data get entity @e[type=minecraft:zombie,limit=1] Health", "save": {"name": "hp", "regex": r"([0-9.]+)f"}},
            {"expect_value": "$hp < 20"},
            {"command": "kill @e[type=minecraft:zombie]"},
        ],
    }


def scepter_twilight_bolt():
    return {
        "name": "scepter of twilight fires a bolt every 6 ticks and loses charge",
        "level": 1,
        "covers": ["fireball every 6 ticks"],
        "text": "planning/mods/twilight_forust.partB.md section 1: fireball every 6 ticks, one charge each.",
        "steps": setup(SCEPTER_TWILIGHT)
        + [
            {"use_item": 1},
            {"wait": 5},
            {"ctl": ["select", SCEPTER_TWILIGHT], "save": {"name": "dmg", "path": "held.damage"}},
            {"expect_value": "$dmg >= 2"},
            {"expect_value": "$dmg <= 4"},
        ],
    }


def magic_focus_craft(name, level, covers):
    return craft(
        name,
        level,
        covers,
        shapeless([RAVENS_FEATHER, TORCHBERRIES, GLOWSTONE]),
        MAGIC_FOCUS,
    )


SCENARIOS = {
    "peacock_feather_fan": [jump_boost()],
    "scepter_twilight": [
        max_durability(SCEPTER_TWILIGHT, 99, SCEPTER_CHARGES, "planning/mods/twilight_forust.partB.md section 1 and tooltip: Scepter of Twilight durability 99 charges.", 1),
        scepter_twilight_bolt(),
        craft(
            "scepter of twilight recharges with an ender pearl",
            1,
            "recharge with ender pearl",
            shapeless([SCEPTER_TWILIGHT, ENDER_PEARL]),
            SCEPTER_TWILIGHT,
        ),
    ],
    "scepter_life_draining": [
        max_durability(SCEPTER_LIFE, 99, SCEPTER_CHARGES, "planning/mods/twilight_forust.partB.md section 1 and tooltip: Scepter of Life Draining durability 99 charges.", 1),
        scepter_life_drain(),
        craft(
            "scepter of life draining recharges with a fermented spider eye",
            1,
            "recharge with fermented spider eye",
            shapeless([SCEPTER_LIFE, SPIDER_EYE]),
            SCEPTER_LIFE,
        ),
    ],
    "ore_magnet": [max_durability(ORE_MAGNET, 12, "durability 12", "planning/mods/twilight_forust.partB.md section 1 (ItemTFOreMagnet): durability 12, stack 1.")],
    "tower_key": [kept_on_death()],
    "ironwood_raw": [
        ironwood_two_ingots(),
        craft(
            "ironwood raw is crafted from liveroot, iron and gold nugget",
            1,
            "ironwood raw ingredient",
            shapeless([LIVEROOT, IRON_INGOT, GOLD_NUGGET]),
            IRONWOOD_RAW,
        ),
    ],
    "liveroot": [
        craft(
            "liveroot is an ironwood raw ingredient",
            1,
            "ironwood raw ingredient",
            shapeless([LIVEROOT, IRON_INGOT, GOLD_NUGGET]),
            IRONWOOD_RAW,
        ),
    ],
    "hydra_chop": [hydra_chop_regen()],
    "minotaur_axe": [minotaur_attack()],
    "torchberry_plant": [torchberry_drop()],
    "torchberries": [
        magic_focus_craft("torchberries are a torch and magic focus ingredient", 1, "torch and magic focus ingredient"),
    ],
    "ravens_feather": [
        magic_focus_craft("raven feather is a crafting ingredient", 1, "crafting ingredient"),
    ],
    "magic_map_focus": [
        magic_focus_craft("magic map focus is crafted from raven feather, torchberries, glowstone dust", 2, "raven feather, torchberries, glowstone dust"),
    ],
    "blank_magic_map": [
        craft(
            "blank magic map is crafted from 8 paper and magic map focus",
            1,
            "8 paper and magic map focus",
            shaped(["###", "#X#", "###"], {"#": PAPER, "X": MAGIC_FOCUS}),
            "twilight_forust:blank_magic_map",
        ),
    ],
    "blank_maze_map": [
        craft(
            "blank maze map is crafted from 8 paper and maze map focus",
            1,
            "8 paper and maze map focus",
            shaped(["###", "#X#", "###"], {"#": PAPER, "X": MAZE_FOCUS}),
            "twilight_forust:blank_maze_map",
        ),
    ],
    "fiery_ingot": [
        craft(
            "fiery pick is crafted from fiery ingots",
            1,
            "fiery material",
            shaped(["###", "X", "X"], {"#": FIERY_INGOT, "X": BLAZE_ROD}),
            FIERY_PICK,
        ),
    ],
    "fiery_blood": [
        craft(
            "fiery blood with an iron ingot makes a fiery ingot",
            2,
            "fiery ingot ingredient",
            shapeless([FIERY_BLOOD, IRON_INGOT]),
            FIERY_INGOT,
        ),
    ],
    "fiery_sword": [
        craft(
            "fiery sword is crafted from fiery ingots and a blaze rod with fire aspect 2",
            2,
            "enchant level 2",
            shaped(["#", "#", "X"], {"#": FIERY_INGOT, "X": BLAZE_ROD}),
            FIERY_SWORD,
            after=enchant_check('{"minecraft:fire_aspect":2}'),
        ),
    ],
    "ironwood_ingot": [
        craft(
            "ironwood pick is crafted from ironwood ingots",
            2,
            "tool material",
            shaped(["###", "X", "X"], {"#": IRONWOOD_INGOT, "X": STICK}),
            IRONWOOD_PICK,
        ),
    ],
    "steeleaf": [
        craft(
            "steeleaf helm is crafted from steeleaf",
            1,
            "steeleaf material",
            shaped(["###", "##"], {"#": STEELEAF}),
            "twilight_forust:steeleaf_helm",
        ),
    ],
    "steeleaf_helm": [
        craft(
            "steeleaf helm carries protection 2",
            2,
            "enchant level 2",
            shaped(["###", "##"], {"#": STEELEAF}),
            "twilight_forust:steeleaf_helm",
            after=armour_check('{"minecraft:protection":2}', "head"),
        ),
    ],
    "steeleaf_plate": [
        craft(
            "steeleaf plate carries protection 2",
            2,
            "enchant level 2",
            shaped(["##", "###", "###"], {"#": STEELEAF}),
            "twilight_forust:steeleaf_plate",
            after=armour_check('{"minecraft:protection":2}', "chest"),
        ),
    ],
    "steeleaf_legs": [
        craft(
            "steeleaf legs carries protection 2",
            2,
            "enchant level 2",
            shaped(["###", "##", "##"], {"#": STEELEAF}),
            "twilight_forust:steeleaf_legs",
            after=armour_check('{"minecraft:protection":2}', "legs"),
        ),
    ],
    "steeleaf_boots": [
        craft(
            "steeleaf boots carries protection 2",
            2,
            "enchant level 2",
            shaped(["##", "##"], {"#": STEELEAF}),
            "twilight_forust:steeleaf_boots",
            after=armour_check('{"minecraft:protection":2}', "feet"),
        ),
    ],
    "moonworm_queen": [
        craft(
            "moonworm queen is refilled by three torchberries",
            2,
            "refill recipe",
            shapeless([MOONWORM_QUEEN, TORCHBERRIES, TORCHBERRIES, TORCHBERRIES]),
            MOONWORM_QUEEN,
        ),
    ],
}
