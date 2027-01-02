"""Behaviour of the augments and of the machines they change, which machines.py does not cover: an augment is given, held
and used on the machine (its install), then the machine runs. Each numeric check is the original's: the furnace's
vanilla smelt costs 1600 RF and food half of it (the food augment), the pulverizer's lamp gives 4 glowstone dust.
An item that must come after the augment is fed by a vanilla hopper or chest, or set with `item replace block`."""

import json
import re
from pathlib import Path

from gen_steps import holds, put, sees, test, use, wait
from scenarios.ticks import frozen

HERE = Path(__file__).resolve().parents[1]
MOD = "thermal_rustpansion"
FEATURES = HERE.parents[1] / "planning" / "mods" / f"{MOD}.features.json"
HOPPER = "minecraft:hopper"
SAND_ITEM = "minecraft:sand"
GLASS = "minecraft:glass"
COBBLE = "minecraft:cobblestone"
LAMP = "minecraft:redstone_lamp"
GLOWSTONE = "minecraft:glowstone_dust"
RAW_BEEF = "minecraft:beef"
COOKED_BEEF = "minecraft:cooked_beef"
REDSTONE = "minecraft:redstone"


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


def power():
    """A creative energy cell south of the machine: the RF source."""
    return put(0, 0, 1, "thermal_rustpansion:cell_creative")


def insert(x, y, z, item, n=1):
    """Puts `n` of `item` into a vanilla container (a chest or hopper): the machines' own containers refuse insert."""
    return {"insert": [x, y, z, item, n]}


def replace(slot, item, count=1):
    """Sets slot `slot` of the block at the origin to `count` of `item` (`item replace block`, not yet seen in a trace)."""
    return {"ctl": ["command", f"item replace block {{x}} {{y}} {{z}} container.{slot} with {item} {count}"], "at": [0, 0, 0]}


def install(augment, at=(0, 0, 0)):
    """Frees a slot on the machine at `at` (sneak, empty hand: its last default comes out, and a default gives no item),
    then gives the augment and holds it, ready to be used on the machine."""
    x, y, z = at
    return [{"key": "shift", "action": "down"}, {"interact": [x, y, z]}, {"key": "shift", "action": "up"},
            {"give": f"{MOD}:{augment}", "count": 1}, {"hold": f"{MOD}:{augment}"}]


def take_out(x, y, z):
    """Sneak, empty hand, right-click the machine at (x, y, z): takes its last augment out and gives it back once."""
    return [{"key": "shift", "action": "down"}, {"interact": [x, y, z]}, {"key": "shift", "action": "up"}]


def fluid_regex(amount):
    """A tank's fluid is water with one of these amounts (the saved text has the name, then the amount)."""
    return rf"water\D{{0,20}}({amount})\b"


def stored_near(value, tol, top=None):
    """A dynamo's RF (saved as stored_rf) within `tol` of `value`, and not above `top`: a tick's slack either way."""
    nums = [n for n in range(value - tol, value + tol + 1) if top is None or n <= top]
    return rf"stored_rf\W+(?:{'|'.join(str(n) for n in nums)})\D"


def weather(kind):
    return {"command": f"weather {kind}"}


def items(*stacks):
    """The slots from 0 on: "id", ("id", count) or None."""
    pairs = [(slot, stack if isinstance(stack, tuple) else (stack, 1)) for slot, stack in enumerate(stacks) if stack]
    return "[" + ",".join(f'{{Slot:{slot}b,id:"{item}",count:{count}}}' for slot, (item, count) in pairs) + "]"


# Dynamo output, after 300 ticks of one redstone (64000 RF, Enervation): the burn is calc * output mod per tick, and calc
# is 80 below 4000 RF, (40000 - stored) / 450 in between, 8 above 36000. Output 1 (x2) is 29264 RF, output 2 (x4) 37144,
# output 3 (x8) reaches the 40000 cap well before 300. Each window allows about five ticks of slack.
DYNAMO_OUTPUT = [
    ("augment_dynamo_output_1", "doubles a dynamo's output", 29264, 1600, None),
    ("augment_dynamo_output_2", "quadruples a dynamo's output", 37144, 1600, None),
    ("augment_dynamo_output_3", "multiplies a dynamo's output by 8", 40000, 100, 40000),
]

SCENARIOS = {
    "augment_general_auto_input": [
        test("auto-input augment pulls sand from the chest above the furnace into its input", 3,
             attr("augment_general_auto_input", "on a machine, pulls items into input slots"),
             put(0, 0, 0, "thermal_rustpansion:furnace"), power(), put(0, 1, 0, "minecraft:chest"), insert(0, 1, 0, SAND_ITEM, 1),
             install("augment_general_auto_input"), use(f"{MOD}:augment_general_auto_input", 0, 0, 0), wait(200),
             holds(0, 0, 0, GLASS, "==1"), holds(0, 1, 0, SAND_ITEM, "==0")),
    # augment_general_auto_output is removed: a new machine starts with that augment (augment.rs MACHINE_DEFAULTS), so
    # the scenario passed without the item. A machine saved without it needs the full saved state, which is not written here.
    # Taking the augment out: its item comes back once (the give clears the hand first, so no copy is left in it), and
    # the effect is gone, so the chest's sand stays there.
        test("taking the auto-input augment out gives its item back once and stops the pull", 3,
             attr("augment_general_auto_input", "on a machine, pulls items into input slots"),
             put(0, 0, 0, "thermal_rustpansion:furnace"), power(), put(0, 1, 0, "minecraft:chest"),
             install("augment_general_auto_input"), use(f"{MOD}:augment_general_auto_input", 0, 0, 0),
             take_out(0, 0, 0), insert(0, 1, 0, SAND_ITEM, 1), wait(200), {"expect_item": [f"{MOD}:augment_general_auto_input", "==1"]},
             holds(0, 1, 0, SAND_ITEM, "==1"), holds(0, 0, 0, GLASS, "==0")),
    ],
    "augment_machine_furnace_food": [
        # Food halves the furnace's RF per beef (800 for cooked beef, 400 with the augment): the augmented furnace is done by
        # tick 120 (it finishes at 87 to 94), a plain one not (155 to 158), so only the halved cost reaches tick 120.
        # The beef comes down a hopper on the top face, after the augment is installed.
        test("furnace food augment makes 2 cooked beef from 1 raw beef, at half the energy", 3,
             attr("augment_machine_furnace_food", "a furnace takes food only"),
             frozen([put(0, 0, 0, "thermal_rustpansion:furnace"), power(), put(0, 1, 0, HOPPER),
                     install("augment_machine_furnace_food"), use(f"{MOD}:augment_machine_furnace_food", 0, 0, 0),
                     insert(0, 1, 0, RAW_BEEF, 1)], 120, holds(0, 0, 0, COOKED_BEEF, "==2"))),
        test("furnace without the food augment has no cooked beef after 120 ticks", 3,
             attr("augment_machine_furnace_food", "a furnace takes food only"),
             frozen([put(0, 0, 0, "thermal_rustpansion:furnace"), power(), put(0, 1, 0, HOPPER), insert(0, 1, 0, RAW_BEEF, 1)], 120,
                    holds(0, 0, 0, COOKED_BEEF, "==0"))),
        test("furnace food augment takes no sand", 3, attr("augment_machine_furnace_food", "a furnace takes food only"),
             put(0, 0, 0, "thermal_rustpansion:furnace"), power(), put(0, 1, 0, HOPPER),
             install("augment_machine_furnace_food"), use(f"{MOD}:augment_machine_furnace_food", 0, 0, 0),
             insert(0, 1, 0, SAND_ITEM, 1), wait(200), holds(0, 0, 0, GLASS, "==0"), holds(0, 1, 0, SAND_ITEM, "==1")),
    ],
    "augment_machine_null": [
        # The item goes in after the augment, so the augment is what lets the full, unmatched secondary slot start.
        test("null augment lets the pulverizer start with a full, unmatched secondary slot", 3,
             attr("augment_machine_null", "skips the machine's secondary output space check"),
             put(0, 0, 0, "thermal_rustpansion:pulverizer"), power(), install("augment_machine_null"),
             use(f"{MOD}:augment_machine_null", 0, 0, 0), replace(0, LAMP), replace(3, COBBLE, 64), wait(300),
             holds(0, 0, 0, GLOWSTONE, "==4")),
    ],
    "pulverizer": [
        test("pulverizer overflow slot takes its glass-to-sand output when slot 1 holds another item", 3,
             attr("pulverizer", "an overflow slot takes primary output"),
             put(0, 0, 0, "thermal_rustpansion:pulverizer", Items=items(GLASS, COBBLE)), power(), wait(300),
             holds(0, 0, 0, SAND_ITEM, "==1"), holds(0, 0, 0, GLASS, "==0")),
    ],
    "crucible": [
        test("crucible turns 1 blaze rod into 250 mB lava and removes the rod", 3,
             attr("crucible", "turns its input item into a fluid"),
             put(0, 0, 0, "thermal_rustpansion:crucible", Items=items(("minecraft:blaze_rod", 1))), power(), wait(200),
             sees(0, 0, 0, r"lava\D{0,20}250\b"), holds(0, 0, 0, "minecraft:blaze_rod", "==0")),
    ],
    # The accumulator fills 800 mB (its rate) on each tick whose game time is a multiple of 8, up to its 4000 mB cap. The
    # check is any amount that is a multiple of 800 (not 0), since the count of fills is not fixed by the wait.
    "accumulator": [
        test("accumulator fills 800 mB per cycle from two water blocks touching it", 3,
             attr("accumulator", "fills its tank with 800 mB per cycle"),
             frozen([put(0, 0, 0, "thermal_rustpansion:accumulator"), put(1, 0, 0, "minecraft:water"),
                     put(-1, 0, 0, "minecraft:water")], 8, sees(0, 0, 0, fluid_regex("800")))),
        # The rain level ramps 0.01 a tick and the port's check needs it above 0.5 (growers.rs surroundings), so the rain
        # has to run 50+ ticks before the fill is checked.
        test("accumulator fills while it rains under open sky", 3, attr("accumulator", "also fills while it rains"),
             weather("rain"), put(0, 0, 0, "thermal_rustpansion:accumulator"), wait(70),
             sees(0, 0, 0, fluid_regex("800|1600|2400|3200|4000")), weather("clear")),
    ],
    # Port gaps, no scenario: speed (machine.rs install_augment tier check, every machine is Basic from sides.rs),
    # extruder boost (no item in augment.rs, set_extruder_boost in fluid_machine.rs has no caller),
    # secondary (the augmented chance 75 always hits, but a plain machine passes 75% of runs).
}

for augment, start, value, tol, top in DYNAMO_OUTPUT:
    SCENARIOS[augment] = [
        # The redstone comes into the fuel slot after the augment is installed (`item replace block`, not yet seen in a trace).
        test(f"dynamo_enervation with {augment} stores its RF at that output after 300 ticks", 3, attr(augment, start),
             put(0, 0, 0, "thermal_rustpansion:dynamo_enervation"), install(augment), use(f"{MOD}:{augment}", 0, 0, 0),
             replace(0, REDSTONE), wait(300), sees(0, 0, 0, stored_near(value, tol, top))),
    ]
