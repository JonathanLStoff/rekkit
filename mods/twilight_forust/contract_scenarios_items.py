FLOWER = "minecraft:dandelion"
FAN = "twilight_forust:peacock_feather_fan"
ZOMBIE = "minecraft:zombie"
OBSIDIAN = "minecraft:obsidian"
STONE = "minecraft:stone"
DIRT = "minecraft:dirt"
FURNACE = "minecraft:furnace"
MAZESTONE = "twilight_forust:mazestone"
ZOMBIE_SCEPTER = "twilight_forust:zombie_scepter"
MAZEBREAKER = "twilight_forust:mazebreaker_pick"
MINOTAUR_AXE = "twilight_forust:minotaur_axe"
LOYAL = "twilight_forust:loyal_zombie"
IRON_SWORD = "twilight_forust:ironwood_sword"
STEEL_SWORD = "twilight_forust:steeleaf_sword"
FIERY_SWORD = "twilight_forust:fiery_sword"
IRON_PICK = "twilight_forust:ironwood_pick"
STEEL_PICK = "twilight_forust:steeleaf_pick"
FIERY_PICK = "twilight_forust:fiery_pick"
IRON_AXE = "twilight_forust:ironwood_axe"
STEEL_AXE = "twilight_forust:steeleaf_axe"
IRON_SHOVEL = "twilight_forust:ironwood_shovel"
STEEL_SHOVEL = "twilight_forust:steeleaf_shovel"
IRON_HOE = "twilight_forust:ironwood_hoe"
STEEL_HOE = "twilight_forust:steeleaf_hoe"
IRON_HELM = "twilight_forust:ironwood_helm"
IRON_PLATE = "twilight_forust:ironwood_plate"
IRON_LEGS = "twilight_forust:ironwood_legs"
IRON_BOOTS = "twilight_forust:ironwood_boots"
STEEL_HELM = "twilight_forust:steeleaf_helm"
STEEL_PLATE = "twilight_forust:steeleaf_plate"
STEEL_LEGS = "twilight_forust:steeleaf_legs"
STEEL_BOOTS = "twilight_forust:steeleaf_boots"
NAGA_TUNIC = "twilight_forust:naga_scale_tunic"
NAGA_LEGGINGS = "twilight_forust:naga_scale_leggings"
ORE_METER = "twilight_forust:ore_meter"
LIVEROOT_BLOCK = "twilight_forust:liveroot_block"
LIVEROOT = "twilight_forust:liveroot"
TORCH_PLANT = "twilight_forust:torchberry_plant"
TORCHBERRIES = "twilight_forust:torchberries"
ROOT_STRANDS = "twilight_forust:root_strands"
MEEF_RAW = "twilight_forust:meef_raw"
MEEF_STEAK = "twilight_forust:meef_steak"
VENISON_RAW = "twilight_forust:venison_raw"
VENISON_STEAK = "twilight_forust:venison_steak"
HYDRA_CHOP = "twilight_forust:hydra_chop"
MEEF_STROGANOFF = "twilight_forust:meef_stroganoff"
CHARM_K1 = "twilight_forust:charm_of_keeping_1"
CHARM_K2 = "twilight_forust:charm_of_keeping_2"
CHARM_K3 = "twilight_forust:charm_of_keeping_3"
CHARM_L1 = "twilight_forust:charm_of_life_1"
CHARM_L2 = "twilight_forust:charm_of_life_2"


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


def charm_setup(charm, count):
    return base() + [
        {"ctl": ["command", f"item replace entity @s inventory.5 with {charm} {count}"], "expect": "(?i)replaced"},
        {"wait": 5},
    ]


def one_left(charm):
    return {"ctl": ["command", f"execute if items entity @s container.* {charm}"], "expect": r"Count: 1\b"}


def equip_setup(item, slot):
    return base() + [{"give": item, "count": 1}, {"equip": item, "slot": slot}, {"wait": 5}]


def has(sel, item, present=True):
    word = "if" if present else "unless"
    return {"ctl": ["command", f"execute {word} items entity @s {sel} {item}"], "expect": "Test passed"}


def flower_patch():
    cells = []
    for x in range(-2, 3):
        for z in (1, 2):
            for y in (0, 1):
                cells.append({"setblock": [x, y, z, FLOWER]})
    return cells


def sneak_use():
    return [
        {"key": "shift", "action": "down"},
        {"use_item": 0.1},
        {"key": "shift", "action": "up"},
    ]


def hit_zombie(save, mob=ZOMBIE):
    kind = mob.split(":")[1]
    return [
        {"command": "difficulty easy"},
        {"summon": mob, "at": [0, 1, 0], "nbt": '{NoAI:1b,attributes:[{id:"minecraft:armor",base:0d}]}'},
        {"wait": 5},
        {"attack": mob},
        {"command": f"data get entity @e[type=minecraft:{kind},limit=1] Health", "save": {"name": save, "regex": r"([0-9.]+)f"}},
        {"command": f"kill @e[type=minecraft:{kind}]"},
        {"wait": 5},
    ]


def sword_damage(item, bonus, mob=ZOMBIE):
    short = item.split(":")[1]
    diff = bonus + 3
    return {
        "name": f"{short} hits {diff} more than a bare hand",
        "level": 2,
        "covers": [f"damage {bonus}"],
        "text": f"planning/mods/twilight_forust.partB.md section 1b: {short} is a sword of 4 plus material damage {bonus}, so {4 + bonus} in total; bare hand 1; difference {diff}.",
        "steps": base() + hit_zombie("bare", mob) + setup(item) + hit_zombie("sword", mob) + [{"expect_value": f"$bare - $sword == {diff}"}],
    }


def pick_tier(item, harvest, mines):
    base_steps = [{"setblock": [0, 0, 1, OBSIDIAN]}, {"wait": 5}]
    scen = {
        "name": f"{item.split(':')[1]} {'mines' if mines else 'does not mine'} obsidian",
        "level": 2,
        "covers": [f"harvest {harvest}"],
        "text": f"planning/mods/twilight_forust.partB.md section 1: {item.split(':')[1]} harvest {harvest}; obsidian needs the diamond tier, 3.",
        "steps": setup(item)
        + base_steps
        + [
            {"command": "effect give @s minecraft:haste 60 200"},
            {"break": [0, 0, 1]},
            {"wait": 5},
            {"tp": [0, 0, 1]},
            {"wait": 20},
        ],
    }
    scen["steps"].append({"expect_item": [OBSIDIAN, ">=1" if mines else "==0"]})
    return scen


def enchant(item, sel, enchant_id, level, covers, armour=False):
    start = equip_setup(item, sel.split(".")[1]) if armour else setup(item)
    return {
        "name": f"{item.split(':')[1]} has {covers}",
        "level": 2,
        "covers": [covers],
        "text": f"planning/mods/twilight_forust.partB.md section 1a/1b and 1c: {item.split(':')[1]} is enchanted {covers} when fresh.",
        "steps": start + [has(sel, f'{item}[minecraft:enchantments={{"minecraft:{enchant_id}":{level}}}]')],
    }


def no_enchant(item, sel):
    return {
        "name": f"{item.split(':')[1]} has no enchant",
        "level": 2,
        "covers": ["no enchant"],
        "text": f"planning/mods/twilight_forust.partB.md section 1b: {item.split(':')[1]} ships with no enchantment.",
        "steps": setup(item) + [has(sel, f"{item}[minecraft:enchantments~[{{}}]]", present=False)],
    }


def armour_points(item, slot, points, durability):
    return {
        "name": f"{item.split(':')[1]} gives {points} armour points",
        "level": 2,
        "covers": ["steeleaf numbers"],
        "text": f"planning/mods/twilight_forust.partB.md section 1a: steeleaf armour uses its own numbers (partM item 9, the ironwood-based partB values are superseded): {slot} {points} points, durability {durability}.",
        "steps": base()
        + [
            {"attribute": "minecraft:armor", "target": "@s", "save": "a0"},
            {"equip": item, "slot": slot},
            {"wait": 5},
            {"attribute": "minecraft:armor", "target": "@s", "save": "a1"},
            {"expect_value": f"$a1 - $a0 == {points}"},
            has(f"armor.{slot}", f"{item}[minecraft:max_damage={durability}]"),
        ],
    }


def naga_protection(item, slot):
    sel = f"armor.{slot}"
    return {
        "name": f"{item.split(':')[1]} has Fire Protection and Protection",
        "level": 2,
        "covers": ["Fire Protection and Protection"],
        "text": "planning/mods/twilight_forust.partB.md section 1c: naga scale armour carries fire protection and protection.",
        "steps": equip_setup(item, slot)
        + [
            has(sel, f'{item}[minecraft:enchantments={{"minecraft:protection":3,"minecraft:fire_protection":3}}]'),
        ],
    }


def food_scenario(item, points, covers):
    return {
        "name": f"{item.split(':')[1]} restores {points} food",
        "level": 2,
        "covers": [covers],
        "text": f"planning/mods/twilight_forust.partB.md section 1c and 2: {item.split(':')[1]} food {points}.",
        "steps": [
            {"command": "difficulty easy"},
            {"command": "gamemode survival"},
            {"command": "effect give @s minecraft:hunger 10 255"},
            {"wait": 205},
            {"give": item, "count": 1},
            {"hold": item},
            {"state": "food", "save": "bf"},
            {"expect_value": "$bf < 3"},
            {"use_item": 2},
            {"wait": 10},
            {"state": "food", "save": "af"},
            {"expect_value": f"$af - $bf >= {points}"},
        ],
    }


def smelt(raw, steak, covers):
    return {
        "name": f"{raw.split(':')[1]} smelts to {steak.split(':')[1]}",
        "level": 2,
        "covers": [covers],
        "text": f"planning/mods/twilight_forust.partB.md section 2 smelting: {raw.split(':')[1]} gives {steak.split(':')[1]}.",
        "steps": base()
        + [
            {"setblock": [0, 0, 1, FURNACE]},
            {"wait": 5},
            {"insert": [0, 0, 1, raw, 1]},
            {"insert": [0, 0, 1, "minecraft:coal", 1]},
            {"wait": 300},
            {"expect_container": [0, 0, 1, steak, ">=1"]},
        ],
    }


def mazebreaker_no_damage():
    return {
        "name": "mazebreaker takes no damage on mazestone",
        "level": 2,
        "covers": ["no tool damage on mazestone"],
        "text": "planning/mods/twilight_forust.partB.md section 1c: mazebreaker mining mazestone costs no durability.",
        "steps": setup(MAZEBREAKER)
        + [
            {"setblock": [0, 0, 1, MAZESTONE]},
            {"wait": 5},
            {"break": [0, 0, 1]},
            {"wait": 40},
            {"expect_block": [0, 0, 1, "air"]},
            has("weapon.mainhand", f"{MAZEBREAKER}[minecraft:damage=0]"),
        ],
    }


def mazestone_damage():
    return {
        "name": "ironwood pick takes 16 damage on mazestone",
        "level": 2,
        "covers": ["non-mazebreaker tool takes 16 damage"],
        "text": "planning/mods/twilight_forust.partB.md section 1c: a tool that is not the mazebreaker loses 16 durability per mazestone block.",
        "steps": setup(IRON_PICK)
        + [
            {"setblock": [0, 0, 1, MAZESTONE]},
            {"wait": 5},
            {"break": [0, 0, 1]},
            {"wait": 40},
            has("weapon.mainhand", f"{IRON_PICK}[minecraft:damage=16]"),
        ],
    }


def diamond_numbers(item):
    return {
        "name": f"{item.split(':')[1]} uses diamond-tier durability",
        "level": 2,
        "covers": ["diamond-tier numbers (open)"],
        "text": f"planning/mods/twilight_forust.partB.md section 1b: {item.split(':')[1]} uses the diamond tier uses, 1561 (durability only is checked here).",
        "steps": setup(item) + [has("weapon.mainhand", f"{item}[minecraft:max_damage=1561]")],
    }


def unbreakable(item):
    return {
        "name": f"{item.split(':')[1]} is unbreakable",
        "level": 2,
        "covers": ["unbreakable"],
        "text": "planning/mods/twilight_forust.partB.md section 1c: ore meter has no durability.",
        "steps": setup(item) + [has("weapon.mainhand", f"{item}[minecraft:unbreakable]")],
    }


def drop(block, item, covers):
    return {
        "name": f"{block.split(':')[1]} drops {item.split(':')[1]}",
        "level": 2,
        "covers": [covers],
        "text": f"planning/mods/twilight_forust.partN.md drops: {block.split(':')[1]} gives {item.split(':')[1]}.",
        "steps": base()
        + [
            {"setblock": [0, 0, 1, block]},
            {"wait": 5},
            {"break": [0, 0, 1]},
            {"wait": 20},
            {"expect_item": [item, ">=1"]},
        ],
    }


def placement(item, covers):
    return {
        "name": f"{item.split(':')[1]} needs roots, root strand, grass or dirt above",
        "level": 2,
        "covers": [covers],
        "text": "planning/mods/twilight_forust.partB.md section 1c: plant placement needs a roots, root strand, grass or dirt block below.",
        "steps": base()
        + [
            {"give": item, "count": 2},
            {"hold": item},
            {"setblock": [0, 0, 1, DIRT]},
            {"setblock": [0, 0, 2, STONE]},
            {"wait": 5},
            {"use": item, "on": [0, 0, 1]},
            {"wait": 5},
            {"expect_block": [0, 1, 1, item]},
            {"use": item, "on": [0, 0, 2]},
            {"wait": 5},
            {"expect_block": [0, 1, 2, "air"]},
        ],
    }


def fan_scenarios():
    flowers = {
        "name": "peacock fan sneaking use clears flowers in front",
        "level": 2,
        "covers": ["sneaking clears flowers"],
        "text": "twilight_forust.partK3 line 179: sneaking with the fan blows flowers 3 blocks ahead; ItemTFPeacockFan blow radius 2, each harvestable flower removed one in three.",
        "steps": setup(FAN)
        + flower_patch()
        + [{"wait": 5}, {"blocks": [-2, 0, 1, 2, 1, 2, FLOWER], "save": "flowers_before"}]
        + sneak_use()
        + [
            {"wait": 10},
            {"blocks": [-2, 0, 1, 2, 1, 2, FLOWER], "save": "flowers_after"},
            {"expect_value": "$flowers_after < $flowers_before"},
        ],
    }
    durability = {
        "name": "peacock fan loses 1 durability per sneaking use",
        "level": 2,
        "covers": ["1 durability per sneaking use"],
        "text": "twilight_forust.partK3 line 178: sneaking use costs 1 durability per use; the block removal does not cost durability.",
        "steps": setup(FAN) + sneak_use() + [{"wait": 5}, has("weapon.mainhand", f"{FAN}[minecraft:damage=1]")],
    }
    return [flowers, durability]


def lethal_hit(charm, name, covers, checks):
    return {
        "name": name,
        "level": 2,
        "covers": covers,
        "text": f"planning/mods/twilight_forust.partB.md section 4: {charm.split(':')[1]} saves the player from a lethal hit (100 damage here).",
        "steps": charm_setup(charm, 2) + [{"command": "damage @s 100 minecraft:generic"}, {"wait": 10}] + checks,
    }


def no_regen(scenario):
    scenario["steps"] = (
        [{"command": "difficulty easy"}, {"command": "gamerule natural_health_regeneration false"}]
        + scenario["steps"]
        + [{"command": "gamerule natural_health_regeneration true"}]
    )
    return scenario


def keep_death(charm, name, covers, extra, checks):
    return {
        "name": name,
        "level": 2,
        "covers": covers,
        "text": f"planning/mods/twilight_forust.partB.md section 4 death: {charm.split(':')[1]} keeps what it names on death and is used up.",
        "steps": [{"command": "gamerule keep_inventory false"}]
        + charm_setup(charm, 2 if charm == CHARM_K3 else 1)
        + extra
        + [{"command": "damage @s 100 minecraft:generic"}, {"wait": 40}, {"ctl": ["respawn"]}]
        + checks,
    }


def zombie_use(name, covers, checks):
    return {
        "name": name,
        "level": 2,
        "covers": covers,
        "text": "planning/mods/twilight_forust.partB.md section 1c: zombie scepter right click spawns a loyal zombie with Strength 2 for 1200 ticks.",
        "steps": setup(ZOMBIE_SCEPTER)
        + [
            {"command": "difficulty easy"},
            {"command": "tp @s ~ ~ ~ 0 75"},
            {"wait": 5},
            {"use_item": 1.7},
        ]
        + checks,
    }


def strength_ctl(regex):
    return {"ctl": ["command", f"data get entity @e[type={LOYAL},limit=1] active_effects"], "expect": regex}


def life_regen_ctl(regex):
    return {"ctl": ["command", "data get entity @s active_effects"], "expect": regex}


def food_list():
    return [
        food_scenario(HYDRA_CHOP, 18, "food 18"),
    ]


ITEM_SCENARIOS = {
    "peacock_feather_fan": fan_scenarios(),
    "ironwood_sword": [
        sword_damage(IRON_SWORD, 2),
        enchant(IRON_SWORD, "weapon.mainhand", "knockback", 1, "Knockback I"),
    ],
    "steeleaf_sword": [
        sword_damage(STEEL_SWORD, 3),
        enchant(STEEL_SWORD, "weapon.mainhand", "looting", 2, "Looting II"),
    ],
    "fiery_sword": [sword_damage(FIERY_SWORD, 4, "minecraft:cow")],
    "ironwood_pick": [
        pick_tier(IRON_PICK, 2, False),
        enchant(IRON_PICK, "weapon.mainhand", "efficiency", 1, "Efficiency I"),
    ],
    "steeleaf_pick": [
        pick_tier(STEEL_PICK, 3, True),
        enchant(STEEL_PICK, "weapon.mainhand", "fortune", 2, "Fortune II"),
    ],
    "fiery_pick": [pick_tier(FIERY_PICK, 4, True), no_enchant(FIERY_PICK, "weapon.mainhand")],
    "ironwood_axe": [enchant(IRON_AXE, "weapon.mainhand", "fortune", 1, "Fortune I")],
    "steeleaf_axe": [enchant(STEEL_AXE, "weapon.mainhand", "efficiency", 2, "Efficiency II")],
    "ironwood_shovel": [enchant(IRON_SHOVEL, "weapon.mainhand", "unbreaking", 1, "Unbreaking I")],
    "steeleaf_shovel": [enchant(STEEL_SHOVEL, "weapon.mainhand", "efficiency", 2, "Efficiency II")],
    "ironwood_hoe": [no_enchant(IRON_HOE, "weapon.mainhand")],
    "steeleaf_hoe": [no_enchant(STEEL_HOE, "weapon.mainhand")],
    "ironwood_helm": [enchant(IRON_HELM, "armor.head", "protection", 1, "Protection I", armour=True)],
    "ironwood_plate": [enchant(IRON_PLATE, "armor.chest", "protection", 1, "Protection I", armour=True)],
    "ironwood_legs": [enchant(IRON_LEGS, "armor.legs", "protection", 1, "Protection I", armour=True)],
    "ironwood_boots": [enchant(IRON_BOOTS, "armor.feet", "protection", 1, "Protection I", armour=True)],
    "steeleaf_helm": [armour_points(STEEL_HELM, "head", 3, 110)],
    "steeleaf_plate": [armour_points(STEEL_PLATE, "chest", 8, 160)],
    "steeleaf_legs": [armour_points(STEEL_LEGS, "legs", 6, 150)],
    "steeleaf_boots": [armour_points(STEEL_BOOTS, "feet", 3, 130)],
    "naga_scale_tunic": [naga_protection(NAGA_TUNIC, "chest")],
    "naga_scale_leggings": [naga_protection(NAGA_LEGGINGS, "legs")],
    "mazebreaker_pick": [mazebreaker_no_damage(), diamond_numbers(MAZEBREAKER)],
    "mazestone": [mazestone_damage()],
    "minotaur_axe": [diamond_numbers(MINOTAUR_AXE)],
    "zombie_scepter": [
        {
            "name": "zombie scepter holds 9 charges",
            "level": 2,
            "covers": ["9 charges"],
            "text": "planning/mods/twilight_forust.partB.md section 1c: zombie scepter durability 9.",
            "steps": setup(ZOMBIE_SCEPTER) + [has("weapon.mainhand", f"{ZOMBIE_SCEPTER}[minecraft:max_damage=9]")],
        },
        zombie_use("zombie scepter spawns a loyal zombie", ["loyal zombie"], [{"expect_entity": [LOYAL, ">=1"], "radius": 10}]),
        zombie_use(
            "loyal zombie has Strength 2 for 1200 ticks",
            ["Strength 2 for 1200 ticks"],
            [strength_ctl(r"(?=.*minecraft:strength)(?=.*amplifier:\s*1b)"), strength_ctl(r"duration:\s*11[6-9]\d")],
        ),
    ],
    "ore_meter": [unbreakable(ORE_METER)],
    "charm_of_keeping_1": [
        keep_death(
            CHARM_K1,
            "keeping I keeps armour and held sword",
            ["keeps armour and held item", "used up on death"],
            [
                {"give": IRON_SWORD, "count": 1},
                {"hold": IRON_SWORD},
                {"equip": IRON_PLATE, "slot": "chest"},
                {"wait": 5},
            ],
            [
                has("armor.chest", IRON_PLATE),
                has("weapon.mainhand", IRON_SWORD),
                has("container.*", CHARM_K1, present=False),
            ],
        )
    ],
    "charm_of_keeping_2": [
        keep_death(
            CHARM_K2,
            "keeping II keeps armour and hotbar sword",
            ["keeps armour and hotbar", "used up on death"],
            [
                {"give": IRON_SWORD, "count": 1},
                {"equip": IRON_PLATE, "slot": "chest"},
                {"wait": 5},
            ],
            [
                has("armor.chest", IRON_PLATE),
                has("hotbar.*", IRON_SWORD),
                has("container.*", CHARM_K2, present=False),
            ],
        )
    ],
    "charm_of_keeping_3": [
        keep_death(
            CHARM_K3,
            "keeping III keeps everything",
            ["keeps everything", "used up on death"],
            [
                {"give": IRON_SWORD, "count": 1},
                {"give": STONE, "count": 1},
                {"equip": IRON_PLATE, "slot": "chest"},
                {"wait": 5},
            ],
            [
                has("armor.chest", IRON_PLATE),
                has("container.*", IRON_SWORD),
                has("container.*", STONE),
                one_left(CHARM_K3),
            ],
        )
    ],
    "charm_of_life_1": [
        no_regen(
            lethal_hit(
                CHARM_L1,
                "life I saves at 8 health",
                ["saves at 8 health"],
                [{"state": "health", "save": "hp"}, {"expect_value": "$hp == 8"}],
            )
        ),
        lethal_hit(
            CHARM_L1,
            "life I is used up on save",
            ["used up on save"],
            [{"state": "health", "save": "hp"}, {"expect_value": "$hp > 0"}, one_left(CHARM_L1)],
        ),
        lethal_hit(
            CHARM_L1,
            "life I gives Regeneration 1 for 100 ticks",
            ["Regeneration 1 for 100 ticks"],
            [life_regen_ctl("duration: (8[0-9]|9[0-9]|100), show_icon: 1b, id: .{0,2}minecraft:regeneration")],
        ),
    ],
    "charm_of_life_2": [
        lethal_hit(
            CHARM_L2,
            "life II full heal and used up on save",
            ["full heal", "used up on save"],
            [
                {"state": "health", "save": "hp"},
                {"expect_value": "$hp == 20"},
                one_left(CHARM_L2),
            ],
        ),
        lethal_hit(
            CHARM_L2,
            "life II gives Regeneration 4, Resistance 1, Fire Resistance 1 for 600 ticks",
            ["Regeneration 4, Resistance 1, Fire Resistance 1 for 600 ticks"],
            [
                life_regen_ctl("duration: (57[0-9]|58[0-9]|59[0-9]|600), show_icon: 1b, amplifier: 3b, id: .{0,2}minecraft:regeneration"),
                life_regen_ctl("show_icon: 1b, id: .{0,2}minecraft:resistance"),
                life_regen_ctl("show_icon: 1b, id: .{0,2}minecraft:fire_resistance"),
            ],
        ),
    ],
    "liveroot_block": [drop(LIVEROOT_BLOCK, LIVEROOT, "drops one liveroot")],
    "torchberry_plant": [
        drop(TORCH_PLANT, TORCHBERRIES, "drops torchberries"),
        placement(TORCH_PLANT, "needs roots, root strand, grass or dirt above"),
    ],
    "root_strands": [placement(ROOT_STRANDS, "needs roots, root strand, grass or dirt above")],
    "hydra_chop": [food_scenario(HYDRA_CHOP, 18, "food 18")],
    "meef_raw": [food_scenario(MEEF_RAW, 2, "food"), smelt(MEEF_RAW, MEEF_STEAK, "smelts to meef steak")],
    "meef_steak": [food_scenario(MEEF_STEAK, 6, "food")],
    "meef_stroganoff": [food_scenario(MEEF_STROGANOFF, 8, "food")],
    "venison_raw": [food_scenario(VENISON_RAW, 3, "food"), smelt(VENISON_RAW, VENISON_STEAK, "smelts to venison steak")],
    "venison_steak": [food_scenario(VENISON_STEAK, 8, "food")],
}
