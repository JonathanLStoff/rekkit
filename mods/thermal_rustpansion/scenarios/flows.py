"""Behaviour of the dynamos' item NBT (what a broken dynamo keeps), the dynamo efficiency augments and the energy item
a dynamo of Enervation takes. Numbers are the original's: a redstone refill is 64000 RF, its efficiency augment adds
10, 25 or 50 percent to the fuel (fuel_mod 110, 125, 150), and a burn is 80 RF a tick below 4000 stored, so after 4
ticks the remainder is 80 less than the refill. The broken item's custom data keeps the stored RF as "[RF,[augments]]"."""

import json
import re
from pathlib import Path

from gen_steps import put, test, use, wait

HERE = Path(__file__).resolve().parents[1]
MOD = "thermal_rustpansion"
FEATURES = HERE.parents[1] / "planning" / "mods" / f"{MOD}.features.json"
TE = "thermal_rustpansion:"
COAL = "minecraft:coal"
SUGAR = "minecraft:sugar"
REDSTONE = "minecraft:redstone"
LAVA = "minecraft:lava"
WATER = "minecraft:water"

# The dropped item's custom data keeps a dynamo's stored RF as a [RF,[augments]] pair; a nonzero RF is "[N,".
KEPT_RF = r"dynamo\W+\[[1-9][0-9]*,"
# A dynamo augment is saved as its effect's name and level: Efficiency with level 1.
KEPT_EFFICIENCY_1 = r"Efficiency\W+1\D"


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


def fluids(*entries):
    """A tank list of (fluid, mB) entries, tank 0 first."""
    return "[" + ",".join(f'{{Fluid:"{fluid}",Amount:{mb}}}' for fluid, mb in entries) + "]"


def items(*stacks):
    """The slots from 0 on: "id" or None."""
    return "[" + ",".join(f'{{Slot:{slot}b,id:"{item}",count:1}}' for slot, item in enumerate(stacks) if item) + "]"


def install(augment):
    """Frees a slot on the dynamo at the origin (sneak, empty hand), then gives the augment and holds it."""
    return [{"key": "shift", "action": "down"}, {"interact": [0, 0, 0]}, {"key": "shift", "action": "up"},
            {"give": f"{MOD}:{augment}", "count": 1}, {"hold": f"{MOD}:{augment}"}]


def replace(slot, item, count=1):
    """Sets slot `slot` of the block at the origin to `count` of `item` (`item replace block`)."""
    return {"ctl": ["command", f"item replace block {{x}} {{y}} {{z}} container.{slot} with {item} {count}"], "at": [0, 0, 0]}


def pick_up():
    """Breaks the dynamo at the origin, then walks onto its drop so the item is in the inventory."""
    return [{"break": [0, 0, 0]}, {"tp": [0, 0, 0]}, wait(20)]


SCENARIOS = {}


def add(name, scenario):
    SCENARIOS.setdefault(name, []).append(scenario)


# A dynamo that burns fuel keeps its stored RF in the item it drops when broken. Each has its fuel in place, then breaks.
KEEP = {
    "dynamo_magmatic": {"fluids": fluids((LAVA, 4000))},
    "dynamo_steam": {"fluids": fluids((WATER, 4000)), "item": COAL},
    "dynamo_compression": {"fluids": fluids((TE + "coal", 1000), (WATER, 1000))},
    "dynamo_reactant": {"fluids": fluids((TE + "redstone", 4000)), "item": SUGAR},
    "dynamo_enervation": {"item": REDSTONE},
}
for kind, spec in KEEP.items():
    data = {}
    if "fluids" in spec:
        data["fluids"] = spec["fluids"]
    if "item" in spec:
        data["Items"] = items(spec["item"])
    add(kind, test(f"{kind} keeps its RF in the item it drops when broken", 2,
                   attr(kind, "keeps its energy and augments"),
                   put(0, 0, 0, f"{TE}{kind}", **data), wait(40), pick_up(),
                   {"ctl": ["inventory"], "expect": KEPT_RF}))

# The augment is kept in the dropped item too: a Enervation with efficiency 1 installed, then broken.
add("dynamo_enervation", test("dynamo_enervation keeps its efficiency augment in the item it drops", 2,
                              attr("dynamo_enervation", "keeps its energy and augments"),
                              put(0, 0, 0, f"{TE}dynamo_enervation", Items=items(REDSTONE)), wait(40),
                              install("augment_dynamo_efficiency_1"), use(f"{MOD}:augment_dynamo_efficiency_1", 0, 0, 0),
                              wait(10), {"command": "gamemode survival"}, {"hold": "minecraft:iron_pickaxe"}, pick_up(),
                              {"ctl": ["inventory"], "expect": KEPT_EFFICIENCY_1}))

# A Enervation with an energy item in its slot: the item's whole stored energy (1000 RF) is burned into its
# own store, and the item reads energy 0 after (checked with the block's saved items).
add("dynamo_enervation", test("dynamo_enervation takes the whole energy of an energy item in its slot", 3,
                              attr("dynamo_enervation", "an energy item in its slot"),
                              put(0, 0, 0, f"{TE}dynamo_enervation"),
                              replace(0, TE + "capacitor_basic[custom_data={energy:1000}]"), wait(60),
                              {"expect_data": [0, 0, 0, r"stored_rf\W+(?:9|10)[0-9]{2}\D"]},
                              {"ctl": ["command", "data get block {x} {y} {z} Items"], "at": [0, 0, 0], "expect": r"energy:\W*0\b"}))

# Efficiency augments: the augment raises the refill of 64000 RF (after 4 ticks of 80 RF) to 70400, 80000 or 96000;
# a busy machine reads it many ticks late, so each only has to be above the one before.
EFFICIENCY = [
    ("augment_dynamo_efficiency_1", "adds 10% fuel efficiency", r"fuel_rf\W+(?:6[5-9]|70)[0-9]{3}\D"),
    ("augment_dynamo_efficiency_2", "adds 25% fuel efficiency", r"fuel_rf\W+7[1-9][0-9]{3}\D"),
    ("augment_dynamo_efficiency_3", "adds 50% fuel efficiency", r"fuel_rf\W+9[0-6][0-9]{3}\D"),
]
for augment, start, remains in EFFICIENCY:
    add(augment, test(f"{augment} raises a dynamo_enervation's fuel refill from 64000 RF", 3, attr(augment, start),
                      put(0, 0, 0, f"{TE}dynamo_enervation"), install(augment), use(f"{MOD}:{augment}", 0, 0, 0),
                      replace(0, REDSTONE), wait(4), {"expect_data": [0, 0, 0, remains]}))
