"""Explosives: what lights the industrial TNT and placed dynamite, and what a placed stick does when its support goes."""

from gen_steps import put, test, wait, became
from scenario_text import attr, item

STONE = "minecraft:stone"
FLINT = "minecraft:flint_and_steel"


def tnt_lit():
    """Flint and steel on industrial TNT: the block is gone at once and the blast is over before 80 ticks."""
    return test("industrial TNT lit by flint goes off", 3, [], put(0, 0, 0, "industrial_tnt"), {"give": FLINT, "count": 1},
                {"hold": FLINT}, {"use": FLINT, "on": [0, 0, 0]}, wait(80), became(0, 0, 0, "minecraft:air"))


def stick_lit():
    """Flint and steel on a placed stick lights it: the block is gone a few ticks later."""
    return test("placed dynamite lit by flint goes off", 3, [], put(0, 0, 0, "placed_dynamite[facing=up]"),
                {"give": FLINT, "count": 1}, {"hold": FLINT}, {"use": FLINT, "on": [0, 0, 0]}, wait(10),
                became(0, 0, 0, "minecraft:air"))


def support_gone():
    """A stick on a stone top loses its stone: the stick is gone within a few ticks, a dynamite entity takes it."""
    return test("placed dynamite on a stone top goes when the stone goes", 3, [], put(0, 0, 0, STONE),
                put(0, 1, 0, "placed_dynamite[facing=up]"), {"remove": [0, 0, 0]}, wait(3),
                became(0, 1, 0, "minecraft:air"))


SCENARIOS = {
    "industrial_tnt": [tnt_lit()],
    "placed_dynamite": [stick_lit(), support_gone()],
}
