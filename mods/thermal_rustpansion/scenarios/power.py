"""Behaviour of the power blocks: the magmatic and steam dynamos, the basic cell and the tanks' push. Each is placed at the
patch origin; a creative energy cell south of it is the RF source where a cell needs one. Energy and fluid are read from
the machine's saved state, which keeps them as text, so a check is a pattern over that text. A machine's contents are
set with its block (setblock with its saved data): a merge into a loaded block entity is overwritten by the entity."""

import json
import re
from pathlib import Path

from gen_steps import keeps, put, test, wait, water
from scenarios.ticks import frozen
from scenarios.storage import rf_between

HERE = Path(__file__).resolve().parents[1]
MOD = "thermal_rustpansion"
FEATURES = HERE.parents[1] / "planning" / "mods" / f"{MOD}.features.json"
COAL = "minecraft:coal"
LAVA = "minecraft:lava"
WATER = "minecraft:water"
WRENCH = "thermal_rustpansion:wrench"

# A machine's RF in its saved state is "stored_rf":N; a value of 1 to 9999 is one the port keeps under a rate or cap.
RF_SOME = r"stored_rf\W+[1-9]"
# A fluid tank's amount in its saved fluids list is Amount:N; 0 to 3999 is one that has burned from a full 4000 mB.
AMOUNT_BURNED = r"Amount\W+[0-3]?[0-9]{1,3}\D"


def power():
    """A creative energy cell south of the machine: the RF source."""
    return put(0, 0, 1, "thermal_rustpansion:cell_creative")


def attr(item, start):
    """The attribute text of `item` that starts with `start`, without its level prefix (as `covers` takes it)."""
    entries = {}
    for key in ("blocks", "items"):
        for entry in json.loads(FEATURES.read_text(encoding="utf-8"))[key]:
            entries.setdefault(entry["id"], []).extend(entry["attributes"])
    for text in entries[item]:
        body = re.sub(r"^L\d: ", "", text)
        if body.startswith(start):
            return body
    raise KeyError(f"{item}: no attribute starts with {start!r}")


def items(*stacks):
    """The machine's slots from 0 on, as its saved Items: "id", ("id", count) or None."""
    pairs = [(slot, stack if isinstance(stack, tuple) else (stack, 1)) for slot, stack in enumerate(stacks) if stack]
    return "[" + ",".join(f'{{Slot:{slot}b,id:"{item}",count:{count}}}' for slot, (item, count) in pairs) + "]"


MAGMATIC = "dynamo_magmatic"
STEAM = "dynamo_steam"
CELL = "cell_basic"
TANKS = ["tank_basic", "tank_hardened"]

SCENARIOS = {
    MAGMATIC: [
        test("dynamo_magmatic burns lava from its tank into RF", 3, attr(MAGMATIC, "burns 50 mB of lava"),
             put(0, 0, 0, f"thermal_rustpansion:{MAGMATIC}", fluids=water(4000, LAVA)), wait(40),
             {"expect_data": [0, 0, 0, AMOUNT_BURNED]}, {"expect_data": [0, 0, 0, RF_SOME]}),
        keeps("dynamo_magmatic's RF", put(0, 0, 0, f"thermal_rustpansion:{MAGMATIC}", fluids=water(4000, LAVA)), wait(40),
              seen=[RF_SOME]),
    ],
    STEAM: [
        test("dynamo_steam burns coal from its slot into RF with water in its tank", 3,
             attr(STEAM, "burns fuel from its one slot"),
             put(0, 0, 0, f"thermal_rustpansion:{STEAM}", fluids=water(4000), Items=items(COAL)), wait(60),
             {"expect_container": [0, 0, 0, COAL, "==0"]}, {"expect_data": [0, 0, 0, RF_SOME]}),
        keeps("dynamo_steam's RF", put(0, 0, 0, f"thermal_rustpansion:{STEAM}", fluids=water(4000), Items=items(COAL)), wait(60),
              seen=[RF_SOME]),
    ],
    CELL: [
        # A basic cell takes 200 RF/t: 30 frozen ticks store 6000 RF (a tick more is 6200).
        test("cell_basic takes RF from a creative cell on its input sides", 3, [],
             frozen([put(0, 0, 0, f"thermal_rustpansion:{CELL}"), power()], 30, {"expect_data": [0, 0, 0, rf_between(6_000, 6_400)]})),
        # The source goes first: a cell that is still charging holds more after the reload than before it.
        keeps("cell_basic's RF", put(0, 0, 0, f"thermal_rustpansion:{CELL}"), power(), wait(40), {"remove": [0, 0, 1]},
              seen=[rf_between(6_000, 40_000)]),
    ],
}


for tank in TANKS:
    SCENARIOS.setdefault(tank, []).append(
        # The source's 4000 mB goes to the tank below in a few ticks: the source is empty and the target holds all of it.
        test(f"{tank} with its output mode pushes its fluid into the tank below", 4,
             attr(tank, "with mode 1"),
             put(0, 0, 0, f"thermal_rustpansion:{tank}", fluids=water(4000)), {"use": WRENCH, "on": [0, 0, 0]},
             put(0, -1, 0, f"thermal_rustpansion:{tank}"), wait(10),
             {"expect_data": [0, -1, 0, r"Amount\W+4000\D"]}, {"expect_data": [0, 0, 0, r"Amount\W+0\D"]}))
