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
        test("a single-use battery in a charge slot adds 1000 EU and is used up", 2,
             attr("single_use_battery", "in a machine's or electric block's charge slot"), {"setblock": [0, 0, 0, "industrialcraft_2:batbox"]},
             {"insert": [0, 0, 0, item("single_use_battery"), 1]}, wait(40),
             holds(0, 0, 0, item("single_use_battery"), "==0"), read(0, 0, 0, "Energy", "e"), check("$e >= 1000")),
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
