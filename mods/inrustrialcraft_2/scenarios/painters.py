"""Painters: each paints a block of wool its colour, takes damage per use, and is used up on its 32nd use."""

from gen_lib import MOD
from gen_steps import became, put, test, wait
from scenario_text import attr, item
from scenarios.tools import survival

COLOURS = ["white", "orange", "magenta", "light_blue", "yellow", "lime", "pink", "gray",
           "light_gray", "cyan", "purple", "blue", "brown", "green", "red", "black"]


def painter(colour):
    name = f"{colour}_painter"
    source = "red" if colour == "white" else "white"
    wool = f"minecraft:{colour}_wool"
    return [
        test(f"{name} paints wool {colour} and takes 1 damage", 2, [], put(0, 0, 0, f"minecraft:{source}_wool"),
             {"give": item(name), "count": 1}, {"hold": item(name)}, {"use": item(name), "on": [0, 0, 0]}, wait(5),
             became(0, 0, 0, wool), {"ctl": ["inventory"], "expect": r'"damage": 1\b'}),
        test(f"{name} is used up on its 32nd use", 2, attr(name, "32 uses"), put(0, 0, 0, f"minecraft:{source}_wool"),
             {"hold": f"{MOD}:{name}[damage=31]"},
             {"interact": [0, 0, 0], "keep": True}, wait(5), became(0, 0, 0, wool), {"expect_item": [item(name), "==0"]}),
    ]


SCENARIOS = {f"{colour}_painter": survival(painter(colour)) for colour in COLOURS}
