"""Brewing facts: a barrel takes wheat and hops from the hand, and a booze mug leaves a stone mug when drunk."""

from gen_steps import put, test, wait
from scenario_text import attr, item

WHEAT = "minecraft:wheat"


def barrel_takes_wheat():
    """Three wheat in hand, one right-click on a barrel: all three go in (rightclick: wantgive = cur.a unless sneaking)."""
    return test("barrel takes wheat from a right-click (not shown: water, sugar, the 64 cap)", 2,
                attr("barrel", "right-click with a water bucket or cell"),
                SURVIVAL, put(0, 0, 0, "barrel"), {"give": WHEAT, "count": 3},
                {"use": WHEAT, "on": [0, 0, 0]}, wait(5), {"expect_item": [WHEAT, "==0"]})


def barrel_takes_hops():
    """Sixty-four hops in hand, one right-click on a barrel: all 64 go in, the cap is 64 (rightclick: wantgive = cur.a)."""
    return test("barrel takes hops from a right-click (not shown: the 64 cap)", 2, attr("hops", "a barrel takes up to 64"),
                SURVIVAL, put(0, 0, 0, "barrel"), {"give": item("hops"), "count": 64},
                {"use": item("hops"), "on": [0, 0, 0]}, wait(5), {"expect_item": [item("hops"), "==0"]})


SURVIVAL = {"command": "gamemode survival @s"}


def drink_mug():
    """A booze mug drunk from the hand leaves an empty stone mug in the player's inventory."""
    return test("drinking a booze mug leaves a stone mug (not shown: beer and rum durations)", 2,
                attr("booze_mug", "leaves a stone mug"),
                SURVIVAL, put(0, 0, 0, "minecraft:stone"), {"give": item("booze_mug"), "count": 1}, {"hold": item("booze_mug")},
                {"use_item": 2}, wait(5), {"expect_item": [item("stone_mug"), ">=1"]})


SCENARIOS = {
    "barrel": [barrel_takes_wheat()],
    "hops": [barrel_takes_hops()],
    "booze_mug": [drink_mug()],
    "stone_mug": [test("the empty mug is left after drinking booze", 2, attr("stone_mug", "the empty mug left after drinking booze"),
                       SURVIVAL, put(0, 0, 0, "minecraft:stone"), {"give": item("booze_mug"), "count": 1}, {"hold": item("booze_mug")},
                       {"use_item": 2}, wait(5), {"expect_item": [item("stone_mug"), ">=1"]})],
}
