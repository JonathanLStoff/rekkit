"""The canning machine: fuel mode fills an empty fuel can from coalfuel cells (one per 100 ticks, 600 ticks, 1 EU per tick)
and food mode cans food at half its hunger, rounded up, 50 ticks per can."""

from gen_steps import check, holds, items, put, read, test, wait
from scenario_text import attr, item

CELLS = item("coalfuel_cell")


def fills_fuel_can():
    """Six coalfuel cells and an empty fuel can in the mode slot: after the 600 tick job a filled fuel can is in the output
    and all six cells are used up."""
    return test("canning machine fills an empty fuel can from coalfuel cells", 4, attr("empty_fuel_can", "canning machine mode 2 fills it"),
                put(0, 0, 0, "canning_machine", energy=1000, Items=items((CELLS, 6), None, None, item("empty_fuel_can"))),
                wait(620), holds(0, 0, 0, item("filled_fuel_can")), holds(0, 0, 0, CELLS, "==0"))


def one_eu_per_tick():
    """A 300 tick fuel job draws about 300 EU."""
    return test("canning machine draws 1 EU per tick", 2, attr("canning_machine", "1 EU per tick"),
                put(0, 0, 0, "canning_machine", energy=1000, Items=items((CELLS, 6), None, None, item("empty_fuel_can"))),
                read(0, 0, 0, "energy", "before"), wait(300), read(0, 0, 0, "energy", "after"),
                check("$before - $after >= 270"), check("$before - $after <= 330"))


def tin_cans():
    """Bread (hunger 5) makes 3 cans at 50 ticks each: nothing at 100 ticks, 3 filled cans after 150 and the 3 tins used up."""
    return test("canning machine cans bread into 3 cans in 150 ticks", 2, attr("tin_can", "canning machine mode 1"),
                put(0, 0, 0, "canning_machine", energy=1000, Items=items("minecraft:bread", None, None, (item("tin_can"), 3))),
                wait(100), holds(0, 0, 0, item("filled_tin_can"), "==0"), wait(60),
                holds(0, 0, 0, item("filled_tin_can"), "==3"), holds(0, 0, 0, item("tin_can"), "==0"))


SCENARIOS = {
    "canning_machine": [one_eu_per_tick()],
    "empty_fuel_can": [fills_fuel_can()],
    "tin_can": [tin_cans()],
}
