from contract_scenarios_x_items2 import base

MOD = "twilight_forust:"
PLATFORM = {"setblock": [0, 0, 0, "minecraft:stone"]}
SPEC = "planning/mods/twilight_forust.md"


def selector(name):
    return f"@e[type={MOD}{name}]"


def hostile_wolf_peaceful():
    return {
        "name": "hostile_wolf: removes itself in peaceful difficulty",
        "level": 3,
        "covers": ["hostile wolf removed in peaceful"],
        "text": f"{SPEC} section 5: hostile wolf removes itself on every tick in peaceful.",
        "steps": base()
        + [
            PLATFORM,
            {"command": "difficulty peaceful"},
            {"summon": MOD + "hostile_wolf", "at": [0, 1, 0]},
            {"wait": 40},
            {"expect_entity": [MOD + "hostile_wolf", "<=0"], "radius": 6},
        ],
    }


def swarm_spider_companions():
    return {
        "name": "swarm_spider: spawns one or two companions on its first tick, once",
        "level": 3,
        "covers": ["swarm spider companions on first tick"],
        "text": f"{SPEC} section 5: on the first tick spawns one or two more swarm spiders; the spawned ones do not spawn again.",
        "steps": base()
        + [
            PLATFORM,
            {"command": "difficulty hard"},
            {"summon": MOD + "swarm_spider", "at": [0, 1, 0]},
            {"wait": 10},
            {"expect_entity": [MOD + "swarm_spider", ">=2"], "radius": 6},
            {"wait": 200},
            {"expect_entity": [MOD + "swarm_spider", "<=3"], "radius": 6},
        ],
    }


def maze_slime_splits():
    return {
        "name": "maze_slime: a large one splits into smaller maze slimes when killed",
        "level": 3,
        "covers": ["maze slime splits on death", "maze slime health is 2 x size squared"],
        "text": f"{SPEC} section 5: maze slime splits when killed into maze slimes only; children are never larger than half and stop at size one. Health is 2 x size squared.",
        "steps": base()
        + [
            PLATFORM,
            {"command": "difficulty easy"},
            {"command": "summon " + MOD + "maze_slime 0 2 0 {Size:3}"},
            {"wait": 10},
            {"command": "kill " + selector("maze_slime")},
            {"wait": 40},
            {"expect_entity": [MOD + "maze_slime", ">=2"], "radius": 6},
            {"expect_entity": [MOD + "maze_slime", "<=4"], "radius": 6},
            {"expect_entity": ["minecraft:slime", "<=0"], "radius": 6},
            {"command": "summon " + MOD + "maze_slime 0 2 0 {Size:1}"},
            {"wait": 10},
            {"command": "attribute " + selector("maze_slime") + " minecraft:max_health base get"},
            {"expect_message": "8"},
        ],
    }


def king_spider_rider():
    return {
        "name": "king_spider: spawns with a skeleton druid riding it",
        "level": 3,
        "covers": ["king spider rider on first tick"],
        "text": f"{SPEC} section 5: king spider spawns a skeleton druid that rides it.",
        "steps": base()
        + [
            PLATFORM,
            {"command": "difficulty hard"},
            {"summon": MOD + "king_spider", "at": [0, 1, 0]},
            {"wait": 20},
            {"expect_entity": [MOD + "skeleton_druid", ">=1"], "radius": 6},
        ],
    }


SCENARIOS = {
    "hostile_wolf": [hostile_wolf_peaceful()],
    "swarm_spider": [swarm_spider_companions()],
    "maze_slime": [maze_slime_splits()],
    "king_spider": [king_spider_rider()],
}
