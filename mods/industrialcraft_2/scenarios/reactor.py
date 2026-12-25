"""The nuclear reactor: what it sends out each tick while uranium runs, and what a reload keeps."""

from gen_steps import check, keeps, put, read, test, wait
from gen_steps import items as stacks
from scenario_text import attr, item


def sends():
    """A uranium cell in the grid sends 5 EU per tick into a batbox beside it: 60 ticks give 150 to 300."""
    return test("sends 5 EU per tick to a neighbour", 3, attr("nuclear_reactor", "output sends 5 EU per tick until the next cycle"),
                put(0, 0, 0, "nuclear_reactor", Items=stacks(item("uranium_cell"))), put(1, 0, 0, "batbox", energy=0), wait(60),
                read(1, 0, 0, "energy", "sink"), check("$sink >= 150"), check("$sink <= 300"))


SCENARIOS = {
    "nuclear_reactor": [sends(), keeps("reactor grid", put(0, 0, 0, "nuclear_reactor", Items=stacks(item("uranium_cell"))),
                                        seen=["uranium_cell"])],
}
