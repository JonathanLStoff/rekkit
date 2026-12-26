"""Building blocks: the reinforced door (iron), the wood scaffold that falls when it has no support, and the coloured foam wall."""

from gen_steps import put, shows, test, wait, became
from scenario_text import attr, item

PAINTER = "inrustrialcraft_2:red_painter"


def door_stays_shut():
    """The reinforced door is iron (BlockIC2Door on agi.f, the iron material): a right-click does nothing, only redstone opens it."""
    lower = "reinforced_door[half=lower,facing=north,open=false,hinge=left,powered=false]"
    upper = "reinforced_door[half=upper,facing=north,open=false,hinge=left,powered=false]"
    return test("reinforced door does not open on right-click (iron: only redstone opens it)", 2, [], put(0, 0, 0, lower), put(0, 1, 0, upper),
                {"interact": [0, 0, 0]}, wait(2), shows(0, 0, 0, item("reinforced_door"), ".*open[^a-z]+false"))


def door_opens_by_redstone():
    """A redstone block beside the reinforced door powers it: the iron door opens (BlockIC2Door takes redstone)."""
    lower = "reinforced_door[half=lower,facing=north,open=false,hinge=left,powered=false]"
    upper = "reinforced_door[half=upper,facing=north,open=false,hinge=left,powered=false]"
    return test("a redstone block beside a reinforced door opens it", 2, [], put(0, 0, 0, lower), put(0, 1, 0, upper),
                put(1, 0, 0, "minecraft:redstone_block"), wait(4), shows(0, 0, 0, item("reinforced_door"), ".*open[^a-z]+true"))

def scaffold_falls():
    """A scaffold in the air with no neighbour has no strength left: it is removed."""
    return test("a lone scaffold is removed", 2, [], put(0, 3, 0, "scaffold"), wait(5), became(0, 3, 0, "minecraft:air"))


def foam_wall_painted():
    """A red paint item used on a foam wall gives it colour red."""
    return test("foam wall takes a paint colour (not shown: the colour index 0 to 15)", 2,
                [attr("construction_foam_wall", "a paint colour item sets its colour 0 to 15")], put(0, 0, 0, "construction_foam_wall"),
                {"give": PAINTER, "count": 1}, {"hold": PAINTER}, {"use": PAINTER, "on": [0, 0, 0]}, wait(2),
                shows(0, 0, 0, item("construction_foam_wall"), ".*color[^a-z]+red"))


SCENARIOS = {
    "reinforced_door": [door_stays_shut(), door_opens_by_redstone()],
    "scaffold": [scaffold_falls()],
    "construction_foam_wall": [foam_wall_painted()],
}
