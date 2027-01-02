"""Behaviour of the dynamos and the capacitors: what each dynamo pushes, burns, needs and keeps, and the capacitors' upgrades.
A dynamo burns 80 RF a tick while it stores under 4000 (its max power), so a fuel's remainder after a few ticks is its
value minus 80 a tick; the regexes take that range. A fuel refill is 50 mB, so one refill leaves 950 of a 1000 mB tank."""

import json
import re
from pathlib import Path

from gen_steps import holds, keeps, put, test, wait
from scenarios.crafting import scenario as craft_test
from scenarios.ticks import frozen

HERE = Path(__file__).resolve().parents[1]
MOD = "thermal_rustpansion"
FEATURES = HERE.parents[1] / "planning" / "mods" / f"{MOD}.features.json"
TE = "thermal_rustpansion:"
COAL = "minecraft:coal"
SUGAR = "minecraft:sugar"
REDSTONE = "minecraft:redstone"
LAVA = "minecraft:lava"
WATER = "minecraft:water"
ICE = "minecraft:ice"

# A machine's RF in its saved state is "stored_rf":N; 1 or more is RF it holds.
RF_SOME = r"stored_rf\W+[1-9]"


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


def below(value):
    """The digits of a number from value - 1000 to value - 1: a fuel's value less a few ticks of burning."""
    return str(value - 1000)[:-3] + "[0-9]{3}"


def amount(mb):
    """A fluid tank's amount in its saved state (Amount:N)."""
    return rf"Amount\W+{mb}\D"


def remains(name, value):
    """A dynamo's `name` field (fuel_rf, coolant_rf, reactant_rf) in its saved state, within `value` (a regex of digits)."""
    return r"" + name + r"\W+" + value + r"\D"


def setup(kind, x, tanks=(), item=None, cell=True):
    """The dynamo at (x, 0, 0) with these (fluid, mB) tanks and an item in its slot, placed with them (a merge into the
    placed entity is overwritten). With `cell`, a basic cell north of it (the side it faces) is the only receiver."""
    data = {}
    if tanks:
        data["fluids"] = fluids(*tanks)
    if item:
        data["Items"] = f'[{{Slot:0b,id:"{item}",count:1}}]'
    steps = [put(x, 0, 0, f"{TE}{kind}", **data)]
    if cell:
        steps.append(put(x, 0, -1, f"{TE}cell_basic"))
    return steps


SCENARIOS = {}


def add(name, scenario):
    SCENARIOS.setdefault(name, []).append(scenario)


# What each dynamo burns to generate, for the push and the persistence tests.
GENERATING = {
    "dynamo_magmatic": ([(LAVA, 4000)], None),
    "dynamo_steam": ([(WATER, 4000)], COAL),
    "dynamo_compression": ([(TE + "coal", 1000), (WATER, 1000)], None),
    "dynamo_reactant": ([(TE + "redstone", 4000)], SUGAR),
    "dynamo_enervation": ([], REDSTONE),
}

# Pushes into the receiver it faces (one cell above it, the only receiver): the cell takes RF.
for kind, (tanks, item) in GENERATING.items():
    add(kind, test(f"{kind} pushes its stored RF into the receiver on its facing side", 3,
                   attr(kind, "pushes its stored RF"), setup(kind, 0, tanks, item), wait(40),
                   {"expect_data": [0, 0, -1, RF_SOME]}))

# Persistence: the stored RF is still there after the chunk reloads from disk.
for kind in ("dynamo_compression", "dynamo_reactant", "dynamo_enervation"):
    tanks, item = GENERATING[kind]
    add(kind, keeps(f"{kind}'s RF", setup(kind, 0, tanks, item, cell=False), wait(40), seen=[RF_SOME]))

# Compression burns coal, biofuel or oil: a 50 mB refill leaves 950 mB and gives the fuel's RF (per 50 mB: 50000, 25000,
# 7500). After 4 ticks at 80 RF the remainder is 49680, 24680 and 7180. Coolant from the second tank is needed.
COMPRESSION_FUELS = [(TE + "coal", below(50000)), (TE + "biofuel", below(25000)), (TE + "oil", r"7[0-4][0-9]{2}")]
steps = []
for i, (fluid, value) in enumerate(COMPRESSION_FUELS):
    steps.append(setup("dynamo_compression", 2 * i, [(fluid, 1000), (WATER, 1000)], cell=False))
checks = []
for i, (fluid, value) in enumerate(COMPRESSION_FUELS):
    checks.append([{"expect_data": [2 * i, 0, 0, amount(950)]}, {"expect_data": [2 * i, 0, 0, remains("fuel_rf", value)]}])
add("dynamo_compression", test("dynamo_compression burns fuel fluid from its tank: coal, biofuel, oil", 3,
                               attr("dynamo_compression", "burns fuel fluid from its tank: coal"), frozen(steps, 4, checks)))

# Compression needs coolant: with none, its fuel is not burned (1000 mB stays). Water, ice and cryotheum each refill
# 50 mB into coolant_rf of 20000, 100000 and 200000 (per bucket 400000, 2000000 and 4000000).
COOLANTS = [(WATER, below(20000)), (ICE, below(100000)), (TE + "cryotheum", below(200000))]
steps = [setup("dynamo_compression", 0, [(TE + "coal", 1000)], cell=False)]
for i, (fluid, value) in enumerate(COOLANTS):
    steps.append(setup("dynamo_compression", 2 * (i + 1), [(TE + "coal", 1000), (fluid, 1000)], cell=False))
checks = [{"expect_data": [0, 0, 0, amount(1000)]}]
for i, (fluid, value) in enumerate(COOLANTS):
    x = 2 * (i + 1)
    checks.append([{"expect_data": [x, 0, 0, remains("coolant_rf", value)]}, {"expect_data": [x, 0, 0, amount(950)]}])
add("dynamo_compression", test("dynamo_compression needs coolant from its second tank", 3,
                               attr("dynamo_compression", "needs coolant"), frozen(steps, 4, checks)))

# Reactant burns a fuel fluid: a 50 mB refill of redstone (30000 RF) or glowstone (37500 RF), with a reactant item to start.
REACTANT_FLUIDS = [(TE + "redstone", below(30000)), (TE + "glowstone", r"37[0-4][0-9]{2}")]
steps = []
for i, (fluid, _) in enumerate(REACTANT_FLUIDS):
    steps.append(setup("dynamo_reactant", 2 * i, [(fluid, 4000)], SUGAR, cell=False))
checks = []
for i, (fluid, value) in enumerate(REACTANT_FLUIDS):
    checks.append({"expect_data": [2 * i, 0, 0, remains("fuel_rf", value)]})
add("dynamo_reactant", test("dynamo_reactant burns fuel fluid from its tank: redstone, glowstone", 3,
                            attr("dynamo_reactant", "burns fuel fluid from its tank"), frozen(steps, 4, checks)))

# Reactant burns one reactant item in its slot into reactant_rf: the item's value (regex of its digits, 1000 less to 1 less).
REACTANT_ITEMS = [("minecraft:sugar", 16000), ("minecraft:gunpowder", 160000), ("minecraft:blaze_powder", 640000),
                  ("minecraft:ghast_tear", 1600000), ("minecraft:nether_star", 6400000)]
steps = []
for i, (item, value) in enumerate(REACTANT_ITEMS):
    steps.append(setup("dynamo_reactant", 2 * i, [(TE + "redstone", 4000)], item, cell=False))
checks = []
for i, (item, value) in enumerate(REACTANT_ITEMS):
    checks.append({"expect_data": [2 * i, 0, 0, remains("reactant_rf", below(value))]})
add("dynamo_reactant", test("dynamo_reactant burns a reactant item in its slot", 3,
                            attr("dynamo_reactant", "burns a reactant item"), frozen(steps, 4, checks)))

# Enervation turns the redstone dust in its slot into 64000 RF (fuel_rf, less a few ticks of burning).
add("dynamo_enervation", test("dynamo_enervation turns redstone dust in its slot into 64000 RF", 3,
                              attr("dynamo_enervation", "turns redstone dust"),
                              frozen(setup("dynamo_enervation", 0, [], REDSTONE, cell=False), 4,
                                     {"expect_data": [0, 0, 0, remains("fuel_rf", below(64000))]})))

# Steam: a buffer of 40000 RF that gives at most 80 RF a tick (max_extract_rf is its output per tick).
add("dynamo_steam", test("dynamo_steam makes up to 80 RF per tick into a 40000 RF buffer", 3,
                         attr("dynamo_steam", "makes up to 80 RF"),
                         setup("dynamo_steam", 0, [(WATER, 4000)], COAL, cell=False), wait(20),
                         {"expect_data": [0, 0, 0, r"capacity_rf\W+40000\D"]},
                         {"expect_data": [0, 0, 0, r"max_extract_rf\W+80\D"]}))

# Steam makes steam from water (40 mB a time check drains the water: 3000 to 3999 left), and with less water than its
# max power (80 mB) it does not take the coal (the coal stays in its slot).
add("dynamo_steam", test("dynamo_steam makes steam from water and stops below max power", 3,
                         attr("dynamo_steam", "makes steam from water"),
                         setup("dynamo_steam", 0, [(WATER, 4000)], COAL, cell=False),
                         setup("dynamo_steam", 2, [(WATER, 40)], COAL, cell=False), wait(20),
                         {"expect_data": [0, 0, 0, amount(r"3[0-9]{3}")]},
                         holds(2, 0, 0, COAL, "==1")))

# A lava bucket clicked on the empty magmatic dynamo fills its tank (it burns at once: the lava is in the tank
# or in the fuel, and a new dynamo has neither).
add("dynamo_magmatic", test("dynamo_magmatic: a lava bucket clicked on it fills its tank", 2,
                            attr("dynamo_magmatic", "right-click with a fluid container fills its tank"),
                            put(0, 0, 0, f"{TE}dynamo_magmatic"), {"use": "minecraft:lava_bucket", "on": [0, 0, 0]}, wait(4),
                            {"expect_data": [0, 0, 0, r"Amount\W+1000\D|fuel_rf\W+[1-9]"]}))

# Capacitors: the upgrades keep the lesser capacitor's RF (recipes in the port's data).
for name, start, stem in (("capacitor_hardened", "upgraded from a basic capacitor", "capacitor_hardened"),
                          ("capacitor_reinforced", "upgraded from a hardened capacitor", "capacitor_reinforced"),
                          ("capacitor_resonant", "upgraded from a reinforced capacitor", "capacitor_resonant")):
    add(name, craft_test(name, start, [stem]))
