"""Plants and trees: the rubber sapling grown by bone meal, the rubber leaves that decay when their wood is cut."""

from gen_steps import put, test, wait
from scenario_text import attr, item

STONE = "minecraft:stone"
BONE_MEAL = "minecraft:bone_meal"
DECAY = "breaking it marks rubber leaves within 4 blocks to decay"


def grows():
    """Bone meal on a sapling makes a rubber tree at once: at least four rubber wood blocks stand around it."""
    return test("bone meal grows a rubber tree", 2, [attr("rubber_tree_sapling", "bone meal grows it into a rubber tree at once")],
                put(0, -1, 0, "minecraft:grass_block"), put(0, 0, 0, "rubber_tree_sapling"), {"give": BONE_MEAL, "count": 1},
                {"hold": BONE_MEAL}, {"use": BONE_MEAL, "on": [0, 0, 0]}, wait(5),
                {"expect_blocks": [-2, 0, -2, 2, 8, 2, item("rubber_wood"), ">=4"]}, area=[8, 12, 8])


def decays(name):
    """A branch of four leaves on a rubber wood block: when the wood is broken the last one is marked (distance 7).
    A marked leaf falls on a random tick, so the test checks the mark, not the removal."""
    return test(f"{name} marks leaves four blocks off to decay", 3, [attr(name, DECAY)] if name == "rubber_wood" else
                [attr(name, "decays once a rubber wood block within 4 blocks breaks")],
                put(0, 0, 0, "rubber_wood"), *[put(x, 0, 0, f"rubber_leaves[distance={x},persistent=false]") for x in (1, 2, 3, 4)], wait(2),
                {"break": [0, 0, 0]}, wait(40),
                {"ctl": ["command", "execute unless block {x} {y} {z} inrustrialcraft_2:rubber_leaves[distance=4]"], "at": [4, 0, 0], "expect": "Test passed"})


SCENARIOS = {
    "rubber_tree_sapling": [grows()],
    "rubber_leaves": [decays("rubber_leaves")],
    "rubber_wood": [decays("rubber_wood")],
}
