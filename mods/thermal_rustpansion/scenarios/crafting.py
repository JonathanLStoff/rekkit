"""Hand crafting: the recipe the port has for each crafting attribute, made in a crafter whose grid is the recipe's
ingredients, with the result checked in the chest under it. The grid and result come from the port's recipe JSON, and
an ingredient tag is the port's own item when it has one. A scenario fails if the recipe is missing or gives another
item or count. Machines, tools and armour are not here."""

import json
import re
from pathlib import Path

from gen_steps import CHEST, POWER, holds, items, put, test, wait

HERE = Path(__file__).resolve().parents[1]
MOD = "thermal_rustpansion"
DATA = HERE / "content" / "data"
FEATURES = HERE.parents[1] / "planning" / "mods" / f"{MOD}.features.json"
CRAFTER = "minecraft:crafter[orientation=down_north]"
# Vanilla tags the port does not define, with one member each.
VANILLA = {"#minecraft:wool": "minecraft:white_wool", "#c:gems/diamond": "minecraft:diamond"}

# Attribute text that is not crafting: cut from `covers`. Installing the throttle needs the redstone control augment.
CUT = {"augment_dynamo_throttle": "; needs the redstone control augment first"}

METALS = ["tin", "silver", "lead", "nickel", "platinum", "mithril", "electrum", "invar", "bronze", "signalum", "lumium", "enderium"]
GEARS = ["iron", "gold", "copper", *METALS]

# (item, start of its attribute text, recipe files in the port). Two recipes make two crafts in one scenario.
SPECS = [
    *[(f"{m}_block", "crafts back into 9", [f"{m}_block_to_ingots"]) for m in METALS],
    *[(f"{m}_ingot", "crafts into 9 nuggets and back", [f"{m}_ingot_to_nuggets", f"{m}_nuggets_to_ingot"]) for m in METALS],
    *[(f"{m}_nugget", "9 nuggets craft one ingot", [f"{m}_nuggets_to_ingot"]) for m in METALS],
    ("blizz_rod", "crafts into 2 blizz dust", ["blizz_dust"]),
    ("blitz_rod", "crafts into 2 blitz dust", ["blitz_dust"]),
    ("basalz_rod", "crafts into 2 basalz dust", ["basalz_dust"]),
    ("blizz_dust", "2 crafted from 1 blizz rod", ["blizz_dust"]),
    ("blitz_dust", "2 crafted from 1 blitz rod", ["blitz_dust"]),
    ("basalz_dust", "2 crafted from 1 basalz rod", ["basalz_dust"]),
    ("pyrotheum_dust", "2 crafted from coal", ["pyrotheum_dust"]),
    ("cryotheum_dust", "2 crafted from snowball", ["cryotheum_dust"]),
    ("aerotheum_dust", "2 crafted from sand", ["aerotheum_dust"]),
    ("electrum_dust", "2 crafted from 1 gold dust", ["alloy_electrum"]),
    ("invar_dust", "3 crafted from 2 iron dust", ["alloy_invar"]),
    ("bronze_dust", "4 crafted from 3 copper dust", ["alloy_bronze"]),
    ("niter_dust", "2 gunpowder are crafted", ["gunpowder"]),
    ("power_coil_gold", "crafted from redstone dust and gold", ["power_coil_gold"]),
    ("power_coil_silver", "crafted from redstone dust and silver", ["power_coil_silver"]),
    ("power_coil_electrum", "crafted from redstone dust and electrum", ["power_coil_electrum"]),
    ("fertilizer", "8 crafted from", ["fertilizer_8"]),
    ("fertilizer", "32 crafted from", ["fertilizer_32"]),
    ("rich_fertilizer", "8 crafted from", ["rich_fertilizer_8"]),
    ("rich_fertilizer", "32 crafted from", ["rich_fertilizer_32"]),
    ("tank_hardened", "upgraded from a basic tank", ["tank_hardened", "tank_hardened_from_basic"]),
    ("capacitor_potato", "crafted from a potato", ["capacitor_potato"]),
    ("satchel_basic", "crafted from tin ingots", ["satchel_basic"]),
    ("diagram_schematic", "crafted from 2 paper", ["diagram_schematic"]),
    ("diagram_redprint", "crafted from 2 paper", ["diagram_redprint"]),
    *[(f"{m}_gear", "crafted from", [f"{m}_gear"]) for m in GEARS],
    ("signalum_dust", "4 crafted from", ["signalum_dust"]),
    ("lumium_dust", "4 crafted from", ["lumium_dust"]),
    ("enderium_dust", "4 crafted from", ["enderium_dust"]),
    ("petrotheum_dust", "2 crafted from", ["petrotheum_dust"]),
    ("cell_hardened", "upgraded from a basic cell", ["cell_hardened_from_basic", "cell_hardened_from_basic_frame"]),
    ("tank_reinforced", "upgraded from a hardened tank", ["tank_reinforced_from_hardened", "tank_reinforced_from_basic"]),
    ("dynamo_magmatic", "crafted from invar gears", ["dynamo_magmatic"]),
    ("dynamo_compression", "crafted from tin gears", ["dynamo_compression"]),
    ("dynamo_reactant", "crafted from bronze gears", ["dynamo_reactant"]),
    ("dynamo_enervation", "crafted from electrum gears", ["dynamo_enervation"]),
    *[(name, "crafted from", [name]) for name in (
        "pneumatic_servo", "lock", "compressed_sawdust", "capacitor_basic", "tesseract", "machine_frame",
        "frame_cell_basic", "conduit_energy", "conduit_liquid", "augment_dynamo_throttle",
        "augment_machine_speed_3", "augment_machine_null", "augment_machine_furnace_food",
        "augment_machine_extruder_boost_3",
        "machine_frame_hardened", "machine_frame_reinforced", "machine_frame_resonant", "frame_cell_hardened",
        "frame_cell_reinforced_empty", "frame_cell_resonant_empty", "frame_tesseract_empty", "dynamo_steam",
        "cell_basic", "cell_reinforced", "tank_basic", "augment_general_auto_output", "augment_general_auto_input",
        "augment_general_reconfig_sides", "augment_general_redstone_control", "augment_dynamo_coil_duct",
        "augment_dynamo_efficiency_1", "augment_dynamo_efficiency_2", "augment_dynamo_efficiency_3",
        "augment_dynamo_output_1", "augment_dynamo_output_2", "augment_dynamo_output_3",
        "augment_machine_secondary_1", "augment_machine_secondary_2", "augment_machine_secondary_3",
        "augment_machine_speed_1", "augment_machine_speed_2", "augment_machine_extruder_boost_1",
        "augment_machine_extruder_boost_2")],
]

FEATURE_ENTRIES = {}
for key in ("blocks", "items"):
    for entry in json.loads(FEATURES.read_text(encoding="utf-8"))[key]:
        FEATURE_ENTRIES.setdefault(entry["id"], []).extend(entry["attributes"])


def attr(item, start):
    """The attribute text of `item` that starts with `start`, without its level prefix (as `covers` takes it)."""
    for text in FEATURE_ENTRIES[item]:
        body = re.sub(r"^L\d: ", "", text)
        if body.startswith(start):
            return body
    raise KeyError(f"{item}: no attribute starts with {start!r}")


def member(tag):
    """One item of an ingredient tag: the port's own when it has one, else the first plain value."""
    if tag in VANILLA:
        return VANILLA[tag]
    namespace, _, path = tag[1:].partition(":")
    file = DATA / namespace / "tags" / "item" / f"{path}.json"
    values = json.loads(file.read_text(encoding="utf-8"))["values"]
    own = [v for v in values if v.startswith(f"{MOD}:")]
    plain = [v for v in values if not v.startswith("#")]
    return (own or plain)[0]


def ingredient(text):
    return member(text) if text.startswith("#") else text


def grid(recipe):
    """The nine slots of a 3x3 crafter for this recipe: shapeless in order, shaped row by row from the top left."""
    if recipe["type"].endswith("shapeless"):
        slots = [ingredient(x) for x in recipe["ingredients"]]
    else:
        slots = [None] * 9
        for row, line in enumerate(recipe["pattern"]):
            for column, char in enumerate(line):
                if char != " ":
                    slots[row * 3 + column] = ingredient(recipe["key"][char])
    assert len(slots) <= 9, "more ingredients than a 3x3 grid holds"
    return slots + [None] * (9 - len(slots))


def craft(x, stem):
    """Steps that make the recipe `stem` at the chest (x, 0, 0) and check its result there."""
    recipe = json.loads((DATA / MOD / "recipe" / f"{stem}.json").read_text(encoding="utf-8"))
    result = recipe["result"]
    return [put(x, 0, 0, CHEST), put(x, 1, 0, CRAFTER, Items=items(*grid(recipe))), wait(4),
            put(x + 1, 1, 0, POWER), wait(12), holds(x, 0, 0, result["id"], f"=={result.get('count', 1)}")]


def scenario(item, start, stems):
    text = attr(item, start)
    if item in CUT:
        text = text.replace(CUT[item], "")
    return test(f"hand craft: {item}, {start}", 2, text, [craft(3 * i, stem) for i, stem in enumerate(stems)])


EXCLUDED = re.compile(r"helmet|chestplate|legs|boots|^(wrench|battle_wrench|multimeter|lexicon|pump|assembler|cell_creative)$")
SCENARIOS = {}
for item, start, stems in SPECS:
    SCENARIOS.setdefault(item, []).append(scenario(item, start, stems))
