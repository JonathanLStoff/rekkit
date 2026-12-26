"""Painters: each paints a block of wool its colour (a sheep is painted by the same tool, not shown here), and with automatic
refill on its last use takes one dye of its colour from the inventory. Sneaking stands for the mode key in every tool."""

from gen_lib import MOD
from gen_steps import became, put, test, wait
from scenario_text import attr, item
from scenarios.tools import survival

COLOURS = ["white", "orange", "magenta", "light_blue", "yellow", "lime", "pink", "gray",
           "light_gray", "cyan", "purple", "blue", "brown", "green", "red", "black"]


def paints(colour):
    name = f"{colour}_painter"
    source = "red" if colour == "white" else "white"
    return test(f"{name} paints a wool block {colour} (not shown: sheep)", 2,
                [attr(name, f"paints a paintable block or a sheep {colour.replace('_', ' ')}")],
                put(0, 0, 0, f"minecraft:{source}_wool"), {"give": item(name), "count": 1}, {"hold": item(name)},
                {"use": item(name), "on": [0, 0, 0]}, wait(5), became(0, 0, 0, f"minecraft:{colour}_wool"))


def refill(colour):
    """With refill on, the last use takes one dye and the painter is back at damage 0."""
    name = f"{colour}_painter"
    source = "red" if colour == "white" else "white"
    painter = f"{MOD}:{name}[damage=31,custom_data={{autoRefill:1b}}]"
    dye = f"minecraft:{colour}_dye"
    return test(f"{name} refill on: the last use takes one dye (not shown: the mode key, sneaking stands for it)", 3,
                [attr(name, "with auto refill on")], put(0, 0, 0, f"minecraft:{source}_wool"),
                {"give": dye, "count": 1}, {"hold": painter},
                {"interact": [0, 0, 0], "keep": True}, wait(5), became(0, 0, 0, f"minecraft:{colour}_wool"),
                {"expect_item": [dye, "==0"]}, {"expect_item": [item(name), "==1"]},
                {"ctl": ["inventory"], "expect": rf'"durability_left": 32\b[^{{}}]*"item": "{MOD}:{name}"'})


def plain(colour):
    """With refill off the last use leaves a plain painter, with no dye taken."""
    name = f"{colour}_painter"
    source = "red" if colour == "white" else "white"
    return test(f"{name} refill off: the last use leaves a plain painter", 3, [],
                put(0, 0, 0, f"minecraft:{source}_wool"),
                {"hold": f"{MOD}:{name}[damage=31]"}, {"interact": [0, 0, 0], "keep": True}, wait(5),
                {"expect_item": [f"{MOD}:painter", "==1"]}, {"expect_item": [item(name), "==0"]})


SCENARIOS = {f"{colour}_painter": survival([paints(colour), refill(colour), plain(colour)]) for colour in COLOURS}
