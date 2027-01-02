"""Behaviour of the links and their ends: the energy and liquid conduits (a creative cell or a tank as the source, a basic
cell or a tank as the sink), the cells' comparator reading, the charger's working slot and its hoppers, and the
accumulator's auto output and its persistence. A conduit's, a cell's and a machine's saved state is text, so a check is a
pattern over it; a comparator's reading is its OutputSignal."""

import json
import re
from pathlib import Path

from gen_steps import put, test, wait, water
from scenarios.storage import rf_between
from scenarios.ticks import frozen

HERE = Path(__file__).resolve().parents[1]
MOD = "thermal_rustpansion"
FEATURES = HERE.parents[1] / "planning" / "mods" / f"{MOD}.features.json"
CREATIVE = f"{MOD}:cell_creative"
CELL = f"{MOD}:cell_basic"
CONDUIT_E = f"{MOD}:conduit_energy"
CONDUIT_L = f"{MOD}:conduit_liquid"
TANK = f"{MOD}:tank_basic"
ACCUMULATOR = f"{MOD}:accumulator"
CHARGER = f"{MOD}:charger"
CAP = f"{MOD}:capacitor_basic"
WRENCH = f"{MOD}:wrench"
HOPPER = "minecraft:hopper"
COMPARATOR = "minecraft:comparator[facing=west]"
STONE = "minecraft:stone"
# A conduit's saved joint is text: its mode is Output or Input, and a node's grid RF is "rf":N.
MODE_OUTPUT = r"mode\W+Output\b"
MODE_INPUT = r"mode\W+Input\b"
CONDUIT_RF = r"\brf\W+[1-9]\d*\b"
# A tank's saved fluid is Amount:N; 1 or more is fluid it holds.
AMOUNT_SOME = r"Amount\W+[1-9]\d*\D"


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


def cap_with(slot, energy):
    """A basic capacitor holding `energy` RF in its custom data, in `slot`."""
    return f'[{{Slot:{slot}b,id:"{CAP}",count:1,components:{{"minecraft:custom_data":{{energy:{energy}}}}}}}]'


def open_screen(x, y, z):
    return [{"use": "minecraft:stick", "on": [x, y, z], "keep": True}, wait(8)]


SCENARIOS = {
    "conduit_energy": [
        test("conduit_energy carries a creative cell's RF through two conduits into a basic cell with no loss", 4,
             attr("conduit_energy", "carries energy between"),
             put(0, 0, 0, CREATIVE), put(1, 0, 0, CONDUIT_E), put(2, 0, 0, CONDUIT_E), put(3, 0, 0, CONDUIT_E),
             put(4, 0, 0, CELL), wait(30), {"expect_data": [4, 0, 0, rf_between(6_000, 17_400)]}),
        # The output node at [1,0,0] gives the cell at [2,0,0] its RF; the input node at [1,0,3] (wrenched to input) takes
        # the creative cell's RF at [0,0,3] into its own store.
        test("conduit_energy node gives RF to the machine on its output side and takes it from its input side", 4,
             attr("conduit_energy", "a node gives energy"),
             put(0, 0, 0, CREATIVE), put(1, 0, 0, CONDUIT_E), put(2, 0, 0, CELL),
             put(0, 0, 3, CREATIVE), put(1, 0, 3, CONDUIT_E), {"tp": [1, 0, 1]}, wait(5), {"use": WRENCH, "on": [1, 0, 3]},
             wait(30), {"expect_data": [2, 0, 0, rf_between(6_000, 60_000)]}, {"expect_data": [1, 0, 3, CONDUIT_RF]}),
        test("conduit_energy wrench on a node flips it from output to input mode", 2,
             attr("conduit_energy", "a wrench on a node flips"),
             put(0, 0, 0, CONDUIT_E), put(1, 0, 0, CREATIVE), wait(5), {"expect_data": [0, 0, 0, MODE_OUTPUT]},
             {"use": WRENCH, "on": [0, 0, 0]}, wait(5), {"expect_data": [0, 0, 0, MODE_INPUT]}),
        # The grid of five conduits holds RF in its nodes; breaking the middle conduit leaves the node on the creative side
        # holding RF, and the cell beyond the break gets none.
        test("breaking a conduit_energy splits its grid and the node left keeps the stored RF", 4,
             attr("conduit_energy", "breaking a conduit splits"),
             put(0, 0, 0, CREATIVE), put(1, 0, 0, CONDUIT_E), put(2, 0, 0, CONDUIT_E), put(3, 0, 0, CONDUIT_E),
             put(4, 0, 0, CELL), wait(30), put(2, 0, 0, "minecraft:air"), wait(5),
             {"expect_data": [1, 0, 0, CONDUIT_RF]}),
    ],
    "conduit_liquid": [
        # The input node at [1,0,0] (wrenched to input) pulls from the tank at [0,0,0]; the output node at [2,0,0] pushes into
        # the tank at [3,0,0] on its side. The rate by viscosity is not checked, so its attribute stays open.
        test("conduit_liquid moves a tank's water along two conduits into the tank at the far end", 4,
             attr("conduit_liquid", "pushes fluid into a tank"),
             put(0, 0, 0, TANK, fluids=water(4000)), put(1, 0, 0, CONDUIT_L), put(2, 0, 0, CONDUIT_L), put(3, 0, 0, TANK),
             wait(3), {"use": WRENCH, "on": [1, 0, 0]}, wait(30), {"expect_data": [3, 0, 0, AMOUNT_SOME]}),
    ],
    "charger": [
        test("charger charges a capacitor_basic in its working slot from its buffer, at most 200 RF per tick", 3,
             attr("charger", "charges an energy item"),
             frozen([put(0, 0, 0, CHARGER, Items=items(CAP)), put(0, 0, 1, CREATIVE)], 40,
                    {"expect_data": [0, 0, 0, r"energy\W+(?:[1-9]\d{0,2}|[1-7]\d{3}|8000)\b"]})),
        test("charger moves a full capacitor_basic from its working slot to slot 2", 3,
             attr("charger", "charges an energy item"),
             put(0, 0, 0, CHARGER, Items=cap_with(0, 79_800)), put(0, 0, 1, CREATIVE), wait(40), open_screen(0, 0, 0),
             {"expect_slot": [302, CAP, "==1"]}),
        {**test("charger charges certus quartz for 3200 RF", 3, attr("charger", "runs a charger recipe"),
                put(0, 0, 0, CHARGER, Items='[{Slot:0b,id:"ae2:certus_quartz_crystal",count:1}]'), put(0, 0, 1, CREATIVE), wait(400),
                open_screen(0, 0, 0), {"expect_slot": [302, "ae2:charged_certus_quartz_crystal", "==1"]}), "with": ["ae2"]},
        # Charger A takes a capacitor from the hopper above into slot 0; charger B gives its slot 2 to the hopper on its east.
        test("charger takes a capacitor into slot 0 from a hopper above and gives slot 2 to a hopper on its east side", 6,
             attr("charger", "input sides fill slot 0"),
             put(0, 0, 0, CHARGER), put(0, 0, 1, CREATIVE), put(0, 1, 0, HOPPER), {"insert": [0, 1, 0, CAP, 1]},
             put(3, 0, 0, CHARGER, Items=items(None, None, CAP)), put(3, 0, 1, CREATIVE), put(4, 0, 0, HOPPER),
             wait(20), {"expect_container": [0, 1, 0, CAP, "==0"]}, {"expect_container": [0, 0, 0, CAP, "==1"]},
             {"expect_container": [4, 0, 0, CAP, "==1"]}),
    ],
    "accumulator": [
        test("accumulator's auto output moves its water into a tank on its side, up to 500 mB per tick", 4,
             attr("accumulator", "with the auto-output augment"),
             frozen([put(0, 0, 0, ACCUMULATOR, fluids=water(4000)), put(1, 0, 0, TANK)], 2,
                    {"expect_data": [1, 0, 0, r"Amount\W+(?:[1-9]\d{0,2}|1000)\D"]})),
        test("accumulator keeps its water through a chunk reload", 5, [],
             put(0, 0, 0, ACCUMULATOR, fluids=water(4000)), wait(5), {"reload_chunk": True}, wait(5),
             {"expect_data": [0, 0, 0, r"Amount\W+4000\D"]}),
    ],
}

for tier in ("basic", "hardened", "reinforced", "resonant"):
    name = f"cell_{tier}"
    block = f"{MOD}:{name}"
    # Cell A is empty and reads 0; cell B gets 200 to 800 RF/t from the creative cell at [0,0,3] for 300 ticks, a reading of
    # 1 to 14. Each comparator sits beside its cell, which its `facing` names (the input side), on a stone block.
    SCENARIOS.setdefault(name, []).append(
        test(f"comparator beside {name} reads 0 when empty and 1 to 14 when charged", 3,
             attr(name, "comparator output rises"),
             put(0, 0, 0, block), put(1, 0, 0, COMPARATOR), put(1, -1, 0, STONE),
             put(0, 0, 2, block), put(0, 0, 3, CREATIVE), put(1, 0, 2, COMPARATOR), put(1, -1, 2, STONE),
             wait(300), {"expect_data": [1, 0, 0, r"OutputSignal\W+0\b"]},
             {"expect_data": [1, 0, 2, r"OutputSignal\W+(?:[1-9]|1[0-4])\b"]}))
