"""Plants and trees: the rubber sapling grown by bone meal, the rubber leaves that decay when their wood is cut."""

from gen_steps import became, put, test, wait
from scenario_text import attr, item

STONE = "minecraft:stone"
BONE_MEAL = "minecraft:bone_meal"
DECAY = "breaking it marks rubber leaves within 4 blocks to decay"


def grows():
    """Bone meal on a sapling makes a rubber tree at once: at least four rubber wood blocks stand around it."""
    return test("bone meal grows a rubber tree", 2, [attr("rubber_tree_sapling", "bone meal grows it into a rubber tree at once")],
                put(0, -1, 0, STONE), put(0, 0, 0, "rubber_tree_sapling"), {"give": BONE_MEAL, "count": 1},
                {"hold": BONE_MEAL}, {"use": BONE_MEAL, "on": [0, 0, 0]}, wait(5),
                {"expect_blocks": [-2, 0, -2, 2, 8, 2, item("rubber_wood"), ">=4"]}, area=[8, 12, 8])


def decays(name):
    """Leaves four blocks from a rubber wood block: when the wood is broken the leaves are gone."""
    return test(f"{name} marks leaves four blocks off to decay", 3, [attr(name, DECAY)] if name == "rubber_wood" else
                [attr(name, "decays once a rubber wood block within 4 blocks breaks")],
                put(0, 0, 0, "rubber_wood"), put(4, 0, 0, "rubber_leaves"), wait(2), {"break": [0, 0, 0]}, wait(20),
                became(4, 0, 0, "minecraft:air"))


SCENARIOS = {
    "rubber_tree_sapling": [grows()],
    "rubber_leaves": [decays("rubber_leaves")],
    "rubber_wood": [decays("rubber_wood")],
}
