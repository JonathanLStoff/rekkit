"""Behaviour of the makers: the extruder, precipitator, charger, insolator, crucible and transposer. Each is placed at the
patch origin with a creative energy cell south of it where it takes RF. Tanks are set with their saved fluids and items
with their saved Items; a check reads the saved text or a container's count. The modes and the lock are set by GUI
buttons, which the steps cannot press, so those attributes have no scenario here."""

import re

from gen_steps import holds, items, put, sees, test, wait, water
from scenarios.ticks import frozen
from scenarios.crafting import FEATURE_ENTRIES

MOD = "thermal_rustpansion"
LAVA = "minecraft:lava"
WATER = "minecraft:water"
COBBLE = "minecraft:cobblestone"
MOSSY_COBBLE = "minecraft:mossy_cobblestone"
WHEAT_SEEDS = "minecraft:wheat_seeds"
WHEAT = "minecraft:wheat"
FERTILIZER = "thermal_rustpansion:fertilizer"
BLAZE_ROD = "minecraft:blaze_rod"
SNOWBALL = "minecraft:snowball"
RF_SOME = r"stored_rf\W+[1-9]"
TWO_TANKS = f'[{{Fluid:"{LAVA}",Amount:1000}},{{Fluid:"{WATER}",Amount:1000}}]'


def attr(item, start):
    """The attribute text of `item` that starts with `start`, without its level prefix (as `covers` takes it)."""
    for text in FEATURE_ENTRIES.get(item, []):
        body = re.sub(r"^L\d: ", "", text)
        if body.startswith(start):
            return body
    raise KeyError(f"{item}: no attribute starts with {start!r}")


def power():
    """A creative energy cell south of the machine: the RF source."""
    return put(0, 0, 1, f"{MOD}:cell_creative")


def kept(machine, what, *steps):
    """A level-5 check: the machine keeps `what` through its chunk being saved and read back. No attribute names it."""
    return test(f"{machine} keeps {what} through a chunk reload", 5, [], *steps)


EXTRUDER = f"{MOD}:extruder"
INSOLATOR = f"{MOD}:insolator"
CRUCIBLE = f"{MOD}:crucible"
TRANSPOSER = f"{MOD}:transposer"
PRECIPITATOR = f"{MOD}:precipitator"
CHARGER = f"{MOD}:charger"

SCENARIOS = {
    "extruder": [
        kept("extruder", "its tanks and its cycle",
             put(0, 0, 0, EXTRUDER, fluids=TWO_TANKS), wait(30), {"reload_chunk": True}, wait(5),
             sees(0, 0, 0, r"lava\D{0,20}1000\b"), wait(20), holds(0, 0, 0, COBBLE, ">=1")),
    ],
    "precipitator": [
        kept("precipitator", "its water and its process",
             # 500 mB a cycle, and the output slot is full after four: 4000 mB outlasts the slow reload.
             frozen([put(0, 0, 0, PRECIPITATOR, fluids=water(4000)), power()], 100), {"reload_chunk": True}, wait(5),
             sees(0, 0, 0, r"water\D{0,20}[1-9][0-9]{0,3}\b"), wait(300), holds(0, 0, 0, SNOWBALL, ">=1")),
    ],
    "charger": [
        # The charger has no recipe in the port, so its only kept state is its RF buffer.
        kept("charger", "its RF",
             put(0, 0, 0, CHARGER), power(), wait(30), sees(0, 0, 0, RF_SOME), {"reload_chunk": True}, wait(5),
             sees(0, 0, 0, RF_SOME)),
    ],
    "insolator": [
        test("insolator grows 1 wheat and a seed from wheat seeds and fertilizer, drawing its tank", 3,
             attr("insolator", "grows a primary and secondary input"),
             put(0, 0, 0, INSOLATOR, Items=items(WHEAT_SEEDS, FERTILIZER), fluids=water(4000)), power(), wait(700),
             holds(0, 0, 0, WHEAT, "==1"),
             # the seed comes back at 150 %: one, or two
             holds(0, 0, 0, WHEAT_SEEDS, ">=1"),
             sees(0, 0, 0, r"water\D{0,20}(?:[1-2][0-9]{3}|3[0-9]{3})\b")),
        kept("insolator", "its inputs and its growing",
             put(0, 0, 0, INSOLATOR, Items=items(WHEAT_SEEDS, FERTILIZER), fluids=water(4000)), power(), wait(100),
             {"reload_chunk": True}, wait(5), holds(0, 0, 0, WHEAT_SEEDS, ">=1"), wait(600),
             holds(0, 0, 0, WHEAT, "==1")),
    ],
    "crucible": [
        # The fluid is checked; the item half is checked only as the input's removal, since its output id is unknown.
        test("crucible's output is 250 mB of lava, and no item output", 3, attr("crucible", "produces no item output"),
             put(0, 0, 0, CRUCIBLE, Items=items(BLAZE_ROD)), power(), wait(200), sees(0, 0, 0, r"lava\D{0,20}250\b"),
             holds(0, 0, 0, BLAZE_ROD, "==0")),
        kept("crucible", "its input and its process",
             # The reload takes some 300 ticks: with 16 rods some are left after it, and more than one has melted at the end.
             put(0, 0, 0, CRUCIBLE, Items=items((BLAZE_ROD, 16))), power(), wait(10), {"reload_chunk": True}, wait(5),
             holds(0, 0, 0, BLAZE_ROD, ">=1"), wait(200), sees(0, 0, 0, r"lava\D{0,20}(?:[5-9][0-9]{2}|[1-4][0-9]{3})\b")),
    ],
    "transposer": [
        kept("transposer", "its input and its process",
             put(0, 0, 0, TRANSPOSER, Items=items(COBBLE), fluids=water(1000)), power(), wait(20),
             {"reload_chunk": True}, wait(5), holds(0, 0, 0, COBBLE, "==1"), wait(480),
             holds(0, 0, 0, MOSSY_COBBLE, "==1")),
    ],
}
