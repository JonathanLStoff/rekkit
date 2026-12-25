"""Building blocks: the reinforced door, the wood scaffold that falls when it has no support, and the coloured foam wall."""

from gen_steps import put, shows, test, wait, became
from scenario_text import item

PAINTER = "industrialcraft_2:red_painter"


def door_opens():
    """Right-click the lower half of a reinforced door: it is open."""
    lower = "reinforced_door[half=lower,facing=north,open=false,hinge=left,powered=false]"
    upper = "reinforced_door[half=upper,facing=north,open=false,hinge=left,powered=false]"
    return test("reinforced door opens on right-click", 2, [], put(0, 0, 0, lower), put(0, 1, 0, upper),
                {"interact": [0, 0, 0]}, wait(2), shows(0, 0, 0, item("reinforced_door"), ".*open[^a-z]+true"))


def scaffold_falls():
    """A scaffold with no neighbour has no strength left: it is removed."""
    return test("a lone scaffold is removed", 2, [], put(0, 0, 0, "scaffold"), wait(5), became(0, 0, 0, "minecraft:air"))


def foam_wall_painted():
    """A red paint item used on a foam wall gives it colour red."""
    return test("foam wall takes a paint colour", 2, [], put(0, 0, 0, "construction_foam_wall"),
                {"give": PAINTER, "count": 1}, {"hold": PAINTER}, {"use": PAINTER, "on": [0, 0, 0]}, wait(2),
                shows(0, 0, 0, item("construction_foam_wall"), ".*color[^a-z]+red"))


SCENARIOS = {
    "reinforced_door": [door_opens()],
    "scaffold": [scaffold_falls()],
    "construction_foam_wall": [foam_wall_painted()],
}
