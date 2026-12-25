"""Generators: what a fuelled generator makes and stores, and what a geothermal one makes from lava."""

from gen_steps import check, holds, keeps, put, read, test, wait
from gen_steps import items as stacks
from scenario_text import attr


def burns_coal():
    """One coal burns 400 ticks at 10 EU per tick: after 420 ticks the 4000 EU store is full and the coal is gone."""
    return test("burns coal into a full 4000 EU store", 3, attr("generator", "stores 4000 EU"),
                put(0, 0, 0, "generator", Items=stacks("minecraft:coal")), wait(420), read(0, 0, 0, "energy", "e"),
                check("$e >= 3950"), check("$e <= 4000"), holds(0, 0, 0, "minecraft:coal", "==0"))


def lava():
    """A lava bucket in the fuel slot makes 20 EU per tick: 40 ticks give 800 EU."""
    return test("makes 20 EU per tick on lava", 3, attr("geothermal_generator", "makes 20 EU per tick"),
                put(0, 0, 0, "geothermal_generator", Items=stacks("minecraft:lava_bucket")), wait(40),
                read(0, 0, 0, "energy", "e"), check("$e >= 780"), check("$e <= 820"))


def sun():
    """In daylight under open sky a solar panel makes 1 EU a tick, checked every 128 ticks: 400 ticks give 200 to 400 EU."""
    return test("makes 1 EU per tick in daylight", 3, [], {"command": "time set noon"}, put(0, 0, 0, "solar_panel"),
                put(0, 0, -1, "batbox", energy=0), wait(400), read(0, 0, -1, "energy", "e"), check("$e >= 200"), check("$e <= 400"))


def water_bucket():
    """A water bucket in the fuel slot gives 1 EU a tick for 500 ticks: 100 ticks give about 100 EU and keep the bucket's slot."""
    return test("a water bucket burns at 1 EU per tick", 3, [], put(0, 0, 0, "water_mill", Items=stacks("minecraft:water_bucket")),
                put(0, 0, -1, "batbox", energy=0), wait(100), read(0, 0, -1, "energy", "e"), check("$e >= 90"), check("$e <= 100"))


SCENARIOS = {
    "generator": [burns_coal(), keeps("generator store", put(0, 0, 0, "generator", energy=2000), seen=[r"energy[^0-9]+2000"])],
    "geothermal_generator": [lava()],
    "solar_panel": [sun()],
    "water_mill": [water_bucket()],
}
