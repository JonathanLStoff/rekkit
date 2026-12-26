"""The nuclear reactor: what it sends out each tick while uranium runs, and what a reload keeps."""

from gen_steps import POWER, check, keeps, put, read, test, wait
from gen_steps import items as stacks
from scenario_text import attr, item


def sends():
    """A uranium cell in the grid, redstone-powered (the reactor needs a signal), sends 5 EU per tick into a batbox beside it: 2.5 to 5 EU per clock tick."""
    return test("sends 5 EU per tick to a neighbour", 3, attr("nuclear_reactor", "output sends 5 EU per tick until the next cycle"),
                put(0, 0, 0, "nuclear_reactor", Items=stacks(item("uranium_cell"))), put(0, 1, 0, POWER), put(1, 0, 0, "batbox", energy=0),
                {"ctl": ["command", "time query gametime"], "save": {"name": "t0", "regex": r"(\d+)"}}, read(1, 0, 0, "energy", "sink0"), wait(60),
                read(1, 0, 0, "energy", "sink"), {"ctl": ["command", "time query gametime"], "save": {"name": "t1", "regex": r"(\d+)"}},
                check("$sink - $sink0 >= 2.5 * ($t1 - $t0)"), check("$sink - $sink0 <= 5 * ($t1 - $t0)"))


SCENARIOS = {
    "nuclear_reactor": [sends(), keeps("reactor grid", put(0, 0, 0, "nuclear_reactor", Items=stacks(item("uranium_cell"))),
                                        seen=["uranium_cell"])],
}
