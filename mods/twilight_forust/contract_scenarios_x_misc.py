ZOMBIE = "minecraft:zombie"
ARMOUR_SLOT = {"helm": "head", "plate": "chest", "legs": "legs", "boots": "feet"}


FIRE_HITS = 100
BARE_HITS = 40


def fire_run(save, hits, equip=None):
    steps = [
        {"command": "effect clear @s"},
        {"command": "effect give @s minecraft:regeneration 700 4"},
        {"command": "clear @s"},
        {"command": f"kill @e[type={ZOMBIE}]"},
        {"command": f"execute at @s run summon {ZOMBIE} ~ ~ ~1 {{NoAI:1b,Silent:1b}}"},
    ]
    if equip:
        steps += [
            {"command": "item replace entity @s armor.%s with %s" % (ARMOUR_SLOT[equip.split("_")[-1]], equip)},
        ]
    steps += [{"command": "scoreboard objectives add tf_hits minecraft.custom:minecraft.damage_taken"},
              {"command": "scoreboard players set @s tf_hits 0"}]
    for i in range(hits):
        steps += [
            {"command": f"damage @s 1 minecraft:mob_attack by @e[type={ZOMBIE},limit=1]"},
            {"wait": 2},
            {"command": f"data get entity @e[type={ZOMBIE},limit=1] Fire",
             "save": {"name": f"{save}_{i}", "regex": r"(-?[0-9]+)s"}},
            {"wait": 8},
        ]
    return steps + [
        {"command": "scoreboard players get @s tf_hits", "save": {"name": f"{save}_hits", "regex": r"has (\d+)"}},
        {"expect_value": f"${save}_hits >= {hits * 4}"},
        {"command": "scoreboard objectives remove tf_hits"},
    ]


def fire_scenario(piece, item):
    bare_sum = " + ".join(f"$bare_{i}" for i in range(BARE_HITS))
    armoured_sum = " + ".join(f"$armoured_{i}" for i in range(FIRE_HITS))
    return {
        "name": f"{piece}: a zombie that hits the wearer catches fire, a bare player's does not",
        "for": [piece],
        "level": 2,
        "covers": ["fire reaction 2"],
        "steps": [
            {"command": "difficulty easy"},
            {"command": "gamemode survival"},
            {"tp": [0, 1, 0]},
            {"command": "time set midnight"},
            {"command": "attribute @s minecraft:knockback_resistance base set 1"},
        ] + fire_run("bare", BARE_HITS) + fire_run("armoured", FIRE_HITS, equip=item) + [
            {"command": "attribute @s minecraft:knockback_resistance base reset"},
            {"command": f"kill @e[type={ZOMBIE}]"},
            {"expect_value": f"{armoured_sum} > 0"},
            {"expect_value": f"{bare_sum} == 0"},
        ],
    }


SCENARIOS = {
    "fiery_helm": [fire_scenario("fiery_helm", "twilight_forust:fiery_helm")],
    "fiery_plate": [fire_scenario("fiery_plate", "twilight_forust:fiery_plate")],
    "fiery_legs": [fire_scenario("fiery_legs", "twilight_forust:fiery_legs")],
    "fiery_boots": [fire_scenario("fiery_boots", "twilight_forust:fiery_boots")],
}
