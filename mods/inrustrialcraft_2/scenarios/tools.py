"""Tools: what a charged tool spends, what a scanner reports, and what a drill, saber or wrench does to a block."""

from gen_steps import became, put, shows, test, wait
from scenario_text import attr, charge_of, item, spends

STONE, DIRT = "minecraft:stone", "minecraft:dirt"


def scanner(name, cost, message, start):
    return spends(test, name, 2, attr(name, start), cost, put(0, 0, 0, STONE),
                  [{"use": item(name, 10000), "on": [0, 0, 0]}, {"expect_message": message}])


def drill(name, cost, start):
    return spends(test, name, 2, attr(name, start), cost, put(0, 0, 0, STONE),
                  [{"hold": item(name, 10000)}, {"break": [0, 0, 0]}, wait(5), became(0, 0, 0, "minecraft:air")])


SURVIVAL = {"command": "gamemode survival @s"}


def survival(tests):
    """The player in survival: in creative a tool does not wear, an item is not used up and a hit does no damage."""
    return [{**t, "steps": [SURVIVAL, *t["steps"]]} for t in tests]


def clock(name):
    """The game time, saved as `name`: `wait` lasts longer than asked, so per-tick bounds are divided by these clocks."""
    return {"ctl": ["command", "time query gametime"], "save": {"name": name, "regex": r"(\d+)"}}


SCENARIOS = {
    "treetap": [
        test("a click on rubber wood spends a use with no hole", 2, attr("treetap", "16 uses"), put(0, 0, 0, "rubber_wood"),
             {"give": item("treetap"), "count": 1}, {"hold": item("treetap")}, {"use": item("treetap"), "on": [0, 0, 0]},
             wait(5), {"ctl": ["inventory"], "expect": r'"damage": 1\b'}),
    ],
    "electric_treetap": [
        spends(test, "electric_treetap", 2, attr("electric_treetap", "50 EU per click"), 50, put(0, 0, 0, "rubber_wood"),
               [{"use": item("electric_treetap", 10000), "on": [0, 0, 0]}]),
    ],
    "od_scanner": [
        scanner("od_scanner", 50, "[Dd]ensity", "50 EU"),
    ],
    "ov_scanner": [
        scanner("ov_scanner", 250, "[Vv]alue", "250 EU"),
    ],
    "mining_drill": [
        drill("mining_drill", 50, "mines its block set"),
    ],
    "diamond_drill": [
        drill("diamond_drill", 80, "mines its block set"),
    ],
    "electric_hoe": [
        spends(test, "electric_hoe", 2, attr("electric_hoe", "speed 16"), 50, put(0, 0, 0, DIRT),
               [{"hold": item("electric_hoe", 10000)}, {"break": [0, 0, 0]}, wait(5), became(0, 0, 0, "minecraft:air")]),
    ],
    "chainsaw": [
        spends(test, "chainsaw", 2, attr("chainsaw", "a hit does 9"), 100, [],
               [{"hold": item("chainsaw", 10000)},
                {"summon": "minecraft:iron_golem", "at": [0, 0, 1], "nbt": "{NoAI:1b,PersistenceRequired:1b}"},
                {"attack": "minecraft:iron_golem", "save": {"name": "hit", "path": "health"}},
                {"expect_value": "$hit == 91"}]),
    ],
    "electric_wrench": [
        spends(test, "electric_wrench", 2, attr("electric_wrench", "a turn costs 50 EU"), 50, put(0, 0, 0, "batbox[facing=north]"),
               [{"command": "tp @s ~1.5 ~ ~1.5"}, {"use": item("electric_wrench", 12000), "on": [0, 0, 0], "face": "east"}, wait(5),
                shows(0, 0, 0, item("batbox"), r".*facing[^a-z]+(east|south|west)")], charge=12000),
    ],
    "wrench": [
        test("a wrench turns a machine, then removes it for 10 damage", 2, attr("wrench", "right-click turns"),
             put(0, 0, 0, "batbox[facing=north]"), {"give": item("wrench"), "count": 1}, {"hold": item("wrench")},
             {"command": "tp @s ~1.5 ~ ~1.5"}, {"use": item("wrench"), "on": [0, 0, 0], "face": "east"}, wait(5),
             shows(0, 0, 0, item("batbox"), r".*facing[^a-z]+(east|south|west)"),
             {"use": item("wrench"), "on": [0, 0, 0], "face": "east"},
             wait(5), became(0, 0, 0, "minecraft:air"), {"ctl": ["inventory"], "expect": r'"damage": 11\b'}),
    ],
    "nano_saber": [
        test("a nano saber toggles on for 16 EU and hits harder", 2, attr("nano_saber", "right-click toggles"),
             {"give": item("nano_saber", 40000), "count": 1}, {"hold": item("nano_saber", 40000)},
             {"summon": "minecraft:iron_golem", "at": [0, 0, 1], "nbt": "{NoAI:1b,PersistenceRequired:1b}"},
             {"attack": "minecraft:iron_golem", "save": {"name": "off", "path": "health"}}, charge_of("before"),
             {"use_item": 0.2}, {"attack": "minecraft:iron_golem", "save": {"name": "on", "path": "health"}},
             {"ctl": ["inventory"], "save": {"name": "after", "regex": r"charge\D+(\d+)"}},
             {"expect_value": "$off - $on > (100 - $off) * 2"}, {"expect_value": "$after <= $before - 16"}),
    ],
}
SCENARIOS = {name: survival(tests) for name, tests in SCENARIOS.items()}
