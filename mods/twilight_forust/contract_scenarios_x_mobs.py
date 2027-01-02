MOD = "twilight_forust:"
PLATFORM = {"setblock": [0, 0, 0, "minecraft:stone"]}
RESET = [{"command": "difficulty easy"}, {"command": "gamemode survival @a"}, {"command": "clear @a"}]
PARROT_BASED = ["tiny_bird", "mobile_firefly", "raven", "penguin", "mosquito_swarm"]
WOLF_BASED = ["deer", "bighorn", "boar", "bunny", "squirrel", "hostile_wolf", "mist_wolf"]
SUN_BURNING = ["tower_golem", "redcap", "redcap_sapper", "kobold", "boggard", "wraith"]


def selector(name):
    return f"@e[type={MOD}{name},limit=1]"


def pen(block="minecraft:glass", top=3, lid=False):
    steps = []
    for x in range(-2, 3):
        for z in range(-2, 3):
            if max(abs(x), abs(z)) == 2:
                for y in range(1, top + 1):
                    steps.append({"setblock": [x, y, z, block]})
            if lid:
                steps.append({"setblock": [x, top + 1, z, block]})
    return steps


def sun_scenario(name):
    return {
        "name": f"{name}: in noon sun for 200 ticks keeps full health and no fire",
        "level": 3,
        "covers": [],
        "steps": RESET + [
            PLATFORM,
            *pen(),
            {"command": "time set noon"},
            {"command": "difficulty easy"},
            {"summon": MOD + name, "at": [0, 1, 0]},
            {"command": "gamemode creative @a"},
            {"wait": 200},
            {"data": {"entity": selector(name), "path": "Fire"}, "save": "fire"},
            {"expect_value": "$fire == 0"},
            {"expect_entity": [MOD + name, ">=1"], "radius": 5},
        ],
    }


def water_scenario(name):
    return {
        "name": f"{name}: standing in water stays itself, no drowned appears",
        "level": 3,
        "covers": [],
        "steps": RESET + [
            PLATFORM,
            *pen(lid=True),
            {"tp": [1, 1, 1]},
            {"setblock": [0, 1, 0, "minecraft:water"]},
            {"command": "gamemode creative @s"},
            {"command": "difficulty easy"},
            {"summon": MOD + name, "at": [0, 1, 0]},
            {"wait": 200},
            {"expect_entity": [MOD + name, ">=1"], "radius": 5},
            {"expect_entity": ["minecraft:drowned", "==0"], "radius": 5},
        ],
    }


def untamed_steps(name, item):
    return RESET + [
        PLATFORM,
        {"command": f"summon {MOD}{name} ~ ~1 ~2 {{NoAI:1b}}"},
        {"hold": item},
        {"interact_entity": MOD + name},
        {"wait": 5},
        {"ctl": ["command", f"execute unless data entity {selector(name)} Owner"], "expect": "Test passed"},
    ]


def parrot_seed_scenario(name):
    return {
        "name": f"{name}: seeds do not tame it",
        "level": 3,
        "covers": [],
        "steps": untamed_steps(name, "minecraft:wheat_seeds"),
    }


def parrot_cookie_scenario(name):
    return {
        "name": f"{name}: a cookie does not kill it",
        "level": 3,
        "covers": [],
        "steps": RESET + [
            PLATFORM,
            *pen(lid=True),
            {"tp": [1, 1, 1]},
            {"summon": MOD + name, "at": [0, 1, 0]},
            {"hold": "minecraft:cookie"},
            {"interact_entity": MOD + name},
            {"wait": 5},
            {"expect_entity": [MOD + name, ">=1"], "radius": 5},
        ],
    }


def bone_scenario(name):
    return {
        "name": f"{name}: a bone does not tame it",
        "level": 3,
        "covers": [],
        "steps": untamed_steps(name, "minecraft:bone"),
    }


SCENARIOS = {}
for _name in SUN_BURNING:
    SCENARIOS.setdefault(f"{_name}_spawn_egg", []).append(sun_scenario(_name))
SCENARIOS["tower_golem_spawn_egg"].append(water_scenario("tower_golem"))
for _name in PARROT_BASED:
    SCENARIOS.setdefault(f"{_name}_spawn_egg", []).extend([parrot_seed_scenario(_name), parrot_cookie_scenario(_name)])
for _name in WOLF_BASED:
    SCENARIOS.setdefault(f"{_name}_spawn_egg", []).append(bone_scenario(_name))
