"""Behaviour of the metals: the enchantability of the metal tools and armour, the mining speed of the tools whose port
declares a harvest level, the knockback and movement speed of the lead and platinum armour when worn, and the furnace
smelting of dusts, ores and compressed sawdust. Each scenario checks a value that differs when the behaviour is missing:
the enchantability the item in hand or worn reads, the tool rule of the item in hand, the attribute while worn, the
furnace's output after 200 ticks. Attribute texts come from FEATURE_ENTRIES by lookup."""

import re

from gen_steps import holds, items, put, test, wait
from scenarios.crafting import FEATURE_ENTRIES
from scenarios.gear import ARMOUR, METALS, MOD, TOOLS, attr

COAL = "minecraft:coal"
FURNACE = "minecraft:furnace"
# Each tool's block tag. The sword drops nothing more for being the right tool.
MINING = {
    "axe": "#minecraft:mineable/axe", "pickaxe": "#minecraft:mineable/pickaxe", "shovel": "#minecraft:mineable/shovel",
    "hoe": "#minecraft:mineable/hoe", "sickle": "#minecraft:mineable/hoe", "sword": "#minecraft:sword_efficient",
}
# What a harvest level cannot mine; level 4 mines everything.
TOO_HARD = {0: "wooden", 1: "stone", 2: "iron", 3: "diamond", 4: None}


def enchantable(item, slot):
    """The item in hand (a tool) or worn (armour, at its slot) reads the enchantability the attribute gives."""
    text = attr(item, "enchantability ")
    if text is None:
        return []
    value = text.split()[-1]
    if slot is None:
        where, equip = "weapon.mainhand", [{"give": f"{MOD}:{item}", "count": 1}, {"hold": f"{MOD}:{item}"}]
    else:
        where, equip = f"armor.{slot}", [{"give": f"{MOD}:{item}", "count": 1}, {"equip": f"{MOD}:{item}", "slot": slot}]
    check = {"ctl": ["command", f"execute if items entity @s {where} {MOD}:{item}[minecraft:enchantable={{value:{value}}}]"],
             "at": [0, 0, 0], "expect": "Test passed"}
    return [test(f"{item} has enchantability {value}", 2, text, *equip, check)]


def mining(item, tool):
    """The tool in hand has the attribute's speed on its block tag, and refuses the blocks above its harvest level.
    The game compares the whole component, so every rule is written out."""
    text = attr(item, "mining speed ")
    if text is None or tool not in MINING:
        return []
    speed, level = re.search(r"speed ([\d.]+) at harvest level (\d)", text).groups()
    hard = TOO_HARD[int(level)] if tool != "sword" else None
    rules = [f'{{blocks:"#minecraft:incorrect_for_{hard}_tool",correct_for_drops:false}}'] if hard else []
    rules.append(f'{{blocks:"{MINING[tool]}",speed:{speed},correct_for_drops:{"false" if tool == "sword" else "true"}}}')
    check = {"ctl": ["command", f"execute if items entity @s weapon.mainhand {MOD}:{item}[minecraft:tool={{rules:[{','.join(rules)}]}}]"],
             "at": [0, 0, 0], "expect": "Test passed"}
    return [test(f"{item} mines at speed {speed} and harvest level {level}", 2, text, {"give": f"{MOD}:{item}", "count": 1},
                 {"hold": f"{MOD}:{item}"}, check)]


def shears(item):
    """The shears in hand shear a sheep for one use, and leaves and a cobweb broken with them drop themselves."""
    uses = int(attr(item, "lasts ").split()[1])
    return [test(f"{item} mines as vanilla shears do and shears a sheep", 2, attr(item, "shears and mines"),
                 {"command": "gamemode survival"}, {"give": f"{MOD}:{item}", "count": 1}, {"hold": f"{MOD}:{item}"},
                 {"summon": "minecraft:sheep", "at": [0, 0, 0], "nbt": "{NoAI:1b}"}, {"interact_entity": "minecraft:sheep"}, wait(5),
                 {"ctl": ["command", "execute if entity @e[type=minecraft:sheep,distance=..8,nbt={Sheared:1b}]"],
                  "at": [0, 0, 0], "expect": "Test passed"}, {"command": "kill @e[type=minecraft:sheep]"},
                 put(0, 0, 0, "minecraft:oak_leaves[persistent=true]"), put(1, 0, 0, "minecraft:cobweb"),
                 {"hold": f"{MOD}:{item}"}, {"break": [0, 0, 0]}, {"break": [1, 0, 0]},
                 {"tp": [0, 0, 0]}, wait(20), {"tp": [1, 0, 0]}, wait(20),
                 {"ctl": ["inventory"], "expect": r'"minecraft:oak_leaves": 1\b'},
                 {"ctl": ["inventory"], "expect": r'"minecraft:cobweb": 1\b'},
                 {"ctl": ["inventory"], "expect": rf'"durability_left": {uses - 3}\b'})]


def worn(item, slot):
    """Worn, the piece gives the knockback resistance and movement speed the attribute gives: the player's attribute reads it."""
    text = attr(item, "knockback resistance")
    if text is None:
        return []
    knockback = re.search(r"knockback resistance \+([\d.]+)", text)
    knock_check = f"$kb == {knockback.group(1)}" if knockback else "$kb > 0"
    return [test(f"{item} gives knockback resistance and lower movement speed when worn", 2, text,
                 {"give": f"{MOD}:{item}", "count": 1}, {"equip": f"{MOD}:{item}", "slot": slot},
                 {"attribute": "minecraft:knockback_resistance", "target": "@s", "save": "kb"},
                 {"attribute": "minecraft:movement_speed", "target": "@s", "save": "speed"},
                 {"expect_value": knock_check}, {"expect_value": "$speed < 0.1"})]


def smelting(item, text):
    """The input and output of a furnace smelt the attribute names, or None for an attribute that is not one."""
    if text.startswith("smelted from its dust in a furnace") and item.endswith("_ingot"):
        return f"{MOD}:{item[:-6]}_dust", f"{MOD}:{item}"
    if text.startswith("smelted into its ingot in a furnace"):
        own = f"{item[:-5]}_ingot"  # copper's is vanilla's
        return f"{MOD}:{item}", f"{MOD if own in FEATURE_ENTRIES else 'minecraft'}:{own}"
    match = re.match(r"smelted into an? (\w+) ingot", text)
    if match:
        return f"{MOD}:{item}", f"minecraft:{match.group(1)}_ingot"
    match = re.match(r"smelts to an? (\w+) ingot in a furnace", text)
    if match:
        return f"{MOD}:{item}", f"{MOD}:{match.group(1)}_ingot"
    if text.startswith("smelts into charcoal"):
        return f"{MOD}:{item}", "minecraft:charcoal"
    return None


SCENARIOS = {}


def add(item, found):
    if found:
        SCENARIOS.setdefault(item, []).extend(found)


for metal in METALS:
    for tool in TOOLS:
        item = f"{metal}_{tool}"
        add(item, enchantable(item, None) + (shears(item) if tool == "shears" else mining(item, tool)))
    for part, (slot, _) in ARMOUR.items():
        add(f"{metal}_{part}", enchantable(f"{metal}_{part}", slot))

for metal in ["lead", "platinum"]:
    for part, (slot, _) in ARMOUR.items():
        add(f"{metal}_{part}", worn(f"{metal}_{part}", slot))

for item, entries in FEATURE_ENTRIES.items():
    for entry in entries:
        text = re.sub(r"^L\d: ", "", entry)
        pair = smelting(item, text)
        if pair:
            source, output = pair
            add(item, [test(f"{item} smelts into {output.split(':')[1]} in a furnace", int(entry[1]), text,
                            put(0, 0, 0, FURNACE, Items=items(source, COAL)), wait(240), holds(0, 0, 0, output))])
