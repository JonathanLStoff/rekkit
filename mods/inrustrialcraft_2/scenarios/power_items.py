"""Power items: a single-use battery's charge, the jetpacks' flight and what the solar helmet charges."""

from gen_steps import check, holds, read, test, wait
from scenario_text import attr, charge_of, item


def flies(name, covers, charge=None):
    """Worn on the chest and Space held for two seconds: the player rises."""
    return test(f"{name} lifts the player", 2, covers, {"equip": item(name, charge), "slot": "chest"},
                {"state": "position.1", "save": "y0"}, {"key": "space", "seconds": 2},
                {"state": "position.1", "save": "y1"}, check("$y1 - $y0 > 5"))


SCENARIOS = {
    "single_use_battery": [
        test("a single-use battery right-clicked charges the electric item in the hotbar and is used up", 2,
             attr("single_use_battery", "right-click charges the electric items in the hotbar (1000 EU in all) and it is used up"), {"command": "gamemode survival"},
             {"give": item("electric_wrench"), "count": 1}, {"hold": item("single_use_battery")}, {"use_item": 0.2}, wait(5),
             {"expect_item": [item("single_use_battery"), "==0"]}, {"ctl": ["inventory"], "expect": r"charge\W+1000\b"}),
    ],
    "electric_jetpack": [
        flies("electric_jetpack", attr("electric_jetpack", "thrust 0.7"), charge=30000),
    ],
    "jetpack": [
        flies("jetpack", attr("jetpack", "holds 18000")),
    ],
    "solar_helmet": [
        test("a solar helmet charges the chest item in daylight", 2, attr("solar_helmet", "charges the chest-slot"),
             {"command": "time set noon"}, {"equip": item("solar_helmet"), "slot": "head"},
             {"equip": item("electric_jetpack", 0), "slot": "chest"}, charge_of("before"), wait(100), charge_of("after"),
             check("$after - $before >= 80")),
    ],
}
