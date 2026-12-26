"""Machine upgrades in a macerator's upgrade slots (3 to 6): what an overclocker and a storage upgrade change in EU and time."""

from gen_steps import holds, items, put, read, test, wait
from scenario_text import attr, item
from scenarios.tools import clock

COBBLE, SAND = "minecraft:cobblestone", "minecraft:sand"
MACERATOR = "macerator[facing=north]"


def macerator(x, *upgrades, energy=3000):
    """A macerator with cobblestone in its input and these upgrades in its slots from 3 on."""
    return put(x, 0, 0, MACERATOR, energy=energy, Items=items(COBBLE, None, None, *upgrades))


SCENARIOS = {
    "overclocker_upgrade": [
        test("an overclocker uses 1.6 times the EU per tick and finishes the op early", 2, [],
             macerator(0, item("overclocker_upgrade")), macerator(2, energy=3000),
             clock("c0"), read(0, 0, 0, "energy", "before"), read(2, 0, 0, "energy", "bare_before"), clock("c1"), wait(100),
             clock("c2"), read(0, 0, 0, "energy", "after"), read(2, 0, 0, "energy", "bare_after"), clock("c3"),
             {"expect_value": "$before - $after >= 2.8 * ($c2 - $c1)"}, {"expect_value": "$bare_before - $bare_after <= 2.4 * ($c3 - $c0)"},
             wait(200), holds(0, 0, 0, SAND, ">=1")),
    ],
    "energy_storage_upgrade": [
        test("an energy storage upgrade adds 10000 EU to the buffer", 2,
             attr("energy_storage_upgrade", "in a machine's upgrade slot: buffer +10000 EU per upgrade"),
             macerator(0, item("energy_storage_upgrade"), energy=10500), macerator(2, energy=10000), wait(5),
             read(0, 0, 0, "energy", "kept"), read(2, 0, 0, "energy", "bare"),
             {"expect_value": "$kept >= 10400"}, {"expect_value": "$bare < 10000"}),
    ],
}
