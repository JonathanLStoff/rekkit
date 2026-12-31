"""Behaviour of the gear: the metal tools and armour (durability and worn armour, and their crafting), the wrench and
battle wrench (turning a block's facing), the igniter (its RF per light).
Each scenario checks a value that differs when the behaviour is missing: the durability as the inventory reads it,
the armour attribute while worn, the block after a use, the count of unlit TNT."""

import re

from gen_steps import put, shows, test, wait
from scenarios.crafting import DATA, FEATURE_ENTRIES, SCENARIOS as CRAFTING, scenario as crafted

MOD = "thermal_rustpansion"
METALS = ["copper", "tin", "silver", "lead", "nickel", "platinum", "electrum", "invar", "bronze"]
TOOLS = ["axe", "pickaxe", "shovel", "hoe", "sword", "bow", "fishing_rod", "shears", "sickle"]
# The worn slot and the vanilla base durability of each armour piece (the original's maxDamageArray).
ARMOUR = {"helmet": ("head", 11), "chestplate": ("chest", 16), "legs": ("legs", 15), "boots": ("feet", 13)}
IGNITER = f"{MOD}:igniter[custom_data={{energy:800}}]"
IGNITER_399 = f"{MOD}:igniter[custom_data={{energy:399}}]"


def attr(item, start):
    """The attribute text of `item` that starts with `start`, without its level prefix (as `covers` takes it), or None."""
    for text in FEATURE_ENTRIES.get(item, []):
        body = re.sub(r"^L\d: ", "", text)
        if body.startswith(start):
            return body
    return None


def has_recipe(item):
    return (DATA / MOD / "recipe" / f"{item}.json").exists()


def lasts(item):
    """A new tool reads its max durability as the inventory's durability left."""
    text = attr(item, "lasts ")
    if text is None:
        return []
    uses = int(re.search(r"lasts (\d+) uses", text).group(1))
    return [test(f"{item} has {uses} durability", 2, text, {"give": f"{MOD}:{item}", "count": 1},
                 {"ctl": ["inventory"], "expect": rf'"durability_left": {uses}\b'})]


def armour(item):
    """A new piece has the base durability times its multiplier, and worn it gives its damage reduction as armor points."""
    text = attr(item, "durability multiplier")
    if text is None:
        return []
    multiplier, reduction = map(int, re.search(r"durability multiplier (\d+); damage reduction (\d+)", text).groups())
    slot, base = ARMOUR[item.rsplit("_", 1)[1]]
    return [test(f"{item} has {multiplier * base} durability and {reduction} armour when worn", 2, text,
                 {"give": f"{MOD}:{item}", "count": 1},
                 {"ctl": ["inventory"], "expect": rf'"durability_left": {multiplier * base}\b'},
                 {"equip": f"{MOD}:{item}", "slot": slot},
                 {"attribute": "minecraft:armor", "target": "@s", "save": "armor"},
                 {"expect_value": f"$armor == {reduction}"})]


def turns(tool, covers):
    """A wrench on a furnace facing north turns it: its facing is no longer north."""
    return test(f"{tool} turns a furnace's facing", 2, covers, put(0, 0, 0, f"{MOD}:furnace[facing=north]"),
                {"use": f"{MOD}:{tool}", "on": [0, 0, 0]}, wait(5),
                shows(0, 0, 0, f"{MOD}:furnace", r"\[.*facing=(?!north)"))


def igniter():
    """Lighting a TNT is free (the igniter in hand keeps its 800 RF); an igniter with 399 RF lights nothing, 8 blocks on."""
    return test("igniter lights TNT while it has 400 RF and not below", 2, attr("igniter", "takes 400 RF"),
                {"command": "gamemode survival"},  # creative pays no RF
                put(0, 0, 0, "minecraft:tnt"), {"hold": IGNITER}, {"use": IGNITER, "on": [0, 0, 0]}, wait(2),
                {"command": "kill @e[type=minecraft:tnt]"},  # before it goes off beside the player
                {"ctl": ["inventory"], "expect": r"energy\W+800\b"}, {"expect_blocks": [0, 0, 0, 0, 0, 0, "minecraft:tnt", "==0"]},  # air is not counted
                {"command": "clear"}, put(2, 0, 0, "minecraft:tnt"), {"hold": IGNITER_399}, {"use": IGNITER_399, "on": [2, 0, 0]}, wait(5),
                {"expect_blocks": [2, 0, 0, 2, 0, 0, "minecraft:tnt", "==1"]})


SCENARIOS = {}


def add(item, found):
    if found:
        SCENARIOS.setdefault(item, []).extend(found)


def crafting_of(item):
    """The hand craft (or upgrade) of an item whose recipe file has its own name, unless crafting.py already has it."""
    if item in CRAFTING or not has_recipe(item):
        return []
    for start in ("crafted from", "upgraded from"):
        text = attr(item, start)
        if text:
            return [crafted(item, text, [item])]
    return []


for metal in METALS:
    for tool in TOOLS:
        item = f"{metal}_{tool}"
        add(item, lasts(item) + crafting_of(item))
    for part in ARMOUR:
        item = f"{metal}_{part}"
        add(item, armour(item) + crafting_of(item))

for item in ["lexicon", "wrench", "battle_wrench", "satchel_hardened", "satchel_reinforced", "satchel_resonant"]:
    add(item, crafting_of(item))

add("wrench", [turns("wrench", attr("wrench", "right-click rotates"))])
add("battle_wrench", [turns("battle_wrench", attr("battle_wrench", "right-click on a block works like the wrench"))])
add("igniter", [igniter()])
# The fluid's own file (horizon/fluid) makes the bucket: it has no item file.
