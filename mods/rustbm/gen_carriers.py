"""Writes the RustBM carrier content JSON (no Rust) under mods/rustbm/content/.

Covers the 22 explosive blocks and the S-mine, the seven grenades, the thirteen explosive minecarts and the
toxin, virus and frost bite effects. Blockstates, models, loot tables, lang keys, creative tab and item
models come from `make content-gen` (run here after the data files); the effect names are merged into the
language file afterwards, so content-gen cannot drop them.

Run: python mods/rustbm/gen_carriers.py
"""
import json
import re
import subprocess
from pathlib import Path

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
CONTENT = HERE / "content"
LANG = CONTENT / "assets" / "rustbm" / "lang" / "en_us.json"
NS = "rustbm"

# Kind order is the Java id order (explosive.rs). Grenades exist for the first 7, minecarts for the first 13.
KINDS = [
    "condensed", "shrapnel", "incendiary", "chemical", "anvil", "repulsive", "attractive",
    "fragmentation", "contagious", "sonic", "breaching", "rejuvenation", "thermobaric",
    "nuclear", "emp", "exothermic", "endothermic", "anti_gravitational", "ender",
    "hypersonic", "antimatter", "red_matter",
]
GRENADE_KINDS = KINDS[:7]
MINECART_KINDS = KINDS[:13]
BLOCKS = [f"{k}_explosives" for k in KINDS] + ["s_mine"]

# Shared ingredients: string (Item.silk) and the empty minecart are vanilla; rekkit_core has no c: tag for them.
SILK = "minecraft:string"
MINECART = "minecraft:minecart"

# Explosive block (BZhaDan ctor): hardness 0 (c(0.0F)), no resistance set so 0, step sound grass (field g).
BLOCK_PROPERTIES = {"requires_tool": False, "hardness": 0, "explosion_resistance": 0.0, "sounds": "minecraft:grass_block"}

# Shaped recipes from each kind's init() (ExYaSuo, ExQunDan, ...). "@" "?" "!" etc. are the Java keys. A kind
# made from other kinds names their rustbm:<kind>_explosives. Ingredients with no rekkit_core tag use the
# conventional c: name and are listed in the report. Kinds not in this table have no recipe in the Java.
E = lambda k: f"{NS}:{k}_explosives"
RECIPES = {
    "condensed": (["@?@"], {"@": "minecraft:tnt", "?": "minecraft:redstone"}, 3),
    "shrapnel": (["???", "?@?", "???"], {"?": "minecraft:arrow", "@": E("repulsive")}, 1),
    "incendiary": (["@@@", "@?@", "@!@"], {"@": "#c:dusts/sulfur", "?": E("repulsive"), "!": "minecraft:lava_bucket"}, 1),
    "chemical": (["@@@", "@?@", "@@@"], {"@": f"{NS}:poison_powder", "?": E("repulsive")}, 1),
    "anvil": (["SSS", "SAS", "SSS"], {"A": "#minecraft:anvil", "S": E("shrapnel")}, 10),
    "repulsive": (["Y", "Y"], {"Y": E("condensed")}, 1),
    "attractive": (["YY"], {"Y": E("condensed")}, 1),
    "fragmentation": ([" @ ", "@?@", " @ "], {"?": E("incendiary"), "@": E("shrapnel")}, 1),
    "contagious": ([" @ ", "@?@", " @ "], {"?": "minecraft:rotten_flesh", "@": E("chemical")}, 2),
    "sonic": (["@?@", "?R?", "@?@"], {"R": E("repulsive"), "?": "minecraft:note_block", "@": "#c:ingots/bronze"}, 1),
    "breaching": (["GCG", "GCG", "GCG"], {"C": E("condensed"), "G": "minecraft:gunpowder"}, 2),
    "rejuvenation": (["ICI", "CDC", "ICI"], {"D": "minecraft:diamond_block", "C": "minecraft:clock", "I": "minecraft:iron_block"}, 1),
    "thermobaric": (["CIC", "IRI", "CIC"], {"R": E("repulsive"), "C": E("chemical"), "I": E("incendiary")}, 1),
    "nuclear": (["UUU", "UEU", "UUU"], {"E": E("thermobaric"), "U": "#c:ingots/uranium"}, 1),
    "emp": (["RBR", "BTB", "RBR"], {"T": E("repulsive"), "R": "minecraft:redstone", "B": "#c:batteries"}, 1),
    "exothermic": (["!!!", "!@!", "!!!"], {"@": "minecraft:glass", "!": E("incendiary")}, 1),
    "endothermic": (["?!?", "!@!", "?!?"], {"@": E("attractive"), "?": "minecraft:ice", "!": "minecraft:snow_block"}, 1),
    "anti_gravitational": (["EEE", "ETE", "EEE"], {"T": E("repulsive"), "E": "minecraft:ender_eye"}, 1),
    "ender": (["EPE", "ETE", "EPE"], {"P": "minecraft:ender_pearl", "E": "minecraft:end_stone", "T": E("attractive")}, 1),
    "hypersonic": ([" S ", "SSS", " S "], {"S": E("sonic")}, 1),
    "antimatter": (["AAA", "AEA", "AAA"], {"E": E("nuclear"), "A": "#c:dusts/antimatter"}, 1),
    "red_matter": (["AAA", "AEA", "AAA"], {"E": E("antimatter"), "A": "#c:dusts/strange_matter"}, 1),
}
S_MINE_RECIPE = (["S", "L", "R"], {"S": E("fragmentation"), "L": E("attractive"), "R": E("repulsive")}, 1)

# Mob effects, one file each (shape of inrustrialcraft_2's radiation.json). Java "bad effect false" means neutral.
EFFECTS = {"toxin": "harmful", "virus": "neutral", "frost_bite": "neutral"}
EFFECT_COLOR = 5149489
EFFECT_NAMES = {"toxin": "Toxin", "virus": "Virus", "frost_bite": "Frost Bite"}


def write(path, obj):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(obj, indent=2) + "\n", encoding="utf-8")


# Contract "facing" -> the values the blockstate variants and state_properties name (the model faces north).
FACING_VALUES = {
    "all": ["down", "up", "north", "south", "west", "east"],
    "horizontal": ["north", "south", "west", "east"],
}


def facing_state(bid):
    # Blocks whose contract turns them get the facing state; the rest name none.
    path = ROOT / "planning" / "mods" / f"{NS}.contract" / f"{bid}.json"
    facing = json.loads(path.read_text(encoding="utf-8")).get("facing") if path.exists() else None
    if facing not in FACING_VALUES:
        return {}
    return {
        "state_properties": {"facing": {"type": "enum", "values": FACING_VALUES[facing]}},
        "default_state": {"facing": "north"},
    }


def block_data(bid):
    # Template for the explosive's behaviour is the native hook's (priming, placement); hardness and sound from BZhaDan.
    props = {"occludes": False, **BLOCK_PROPERTIES} if bid == "s_mine" else BLOCK_PROPERTIES
    return {"template": "minecraft:stone", "properties": props, "item": True, **facing_state(bid)}


def block_recipe(bid, pattern, key, count):
    return {
        "type": "minecraft:crafting_shaped",
        "category": "misc",
        "key": key,
        "pattern": pattern,
        "result": {"count": count, "id": f"{NS}:{bid}"},
    }


def while_filled(recipe):
    """The recipe, loaded only while installed mods fill every c: tag it takes; else the game warns for each ingredient."""
    tags = sorted(set(re.findall(r'"#(c:[a-z_/]+)"', json.dumps(recipe))) - {"c:dusts/sulfur"})  # rustbm fills sulfur itself
    if not tags:
        return recipe
    return {"neoforge:conditions": [{"type": "neoforge:not", "value": {"type": "neoforge:tag_empty", "tag": t}} for t in tags], **recipe}


def grenade_item():
    # Thrown like a snowball; the stack size 64 and durability come from the contract via content-gen.
    return {"template": "minecraft:snowball"}


def minecart_item():
    # Placed on a rail like a vanilla minecart.
    return {"template": "minecraft:minecart"}


def grenade_recipe(kind):
    return {
        "type": "minecraft:crafting_shaped",
        "category": "misc",
        "key": {"?": SILK, "@": f"{NS}:{kind}_explosives"},
        "pattern": ["?", "@"],
        "result": {"count": 1, "id": f"{NS}:{kind}_grenade"},
    }


def minecart_recipe(kind):
    return {
        "type": "minecraft:crafting_shaped",
        "category": "transportation",
        "key": {"?": f"{NS}:{kind}_explosives", "@": MINECART},
        "pattern": ["?", "@"],
        "result": {"count": 1, "id": f"{NS}:{kind}_minecart"},
    }


def effect_data(name):
    return {"category": EFFECTS[name], "color": EFFECT_COLOR}


def merge_lang():
    lang = json.loads(LANG.read_text(encoding="utf-8")) if LANG.exists() else {}
    for name, label in EFFECT_NAMES.items():
        lang[f"effect.{NS}.{name}"] = label
    LANG.parent.mkdir(parents=True, exist_ok=True)
    LANG.write_text(json.dumps(dict(sorted(lang.items())), indent=2, ensure_ascii=False) + "\n", encoding="utf-8")


def main():
    data = CONTENT / "data" / NS
    for bid in BLOCKS:
        write(data / "horizon" / "block" / f"{bid}.json", block_data(bid))
    for kind in KINDS:
        pattern, key, count = RECIPES[kind]
        write(data / "recipe" / f"{kind}_explosives.json", while_filled(block_recipe(f"{kind}_explosives", pattern, key, count)))
    write(data / "recipe" / "s_mine.json", block_recipe("s_mine", *S_MINE_RECIPE))
    for kind in GRENADE_KINDS:
        write(data / "horizon" / "item" / f"{kind}_grenade.json", grenade_item())
        write(data / "recipe" / f"{kind}_grenade.json", grenade_recipe(kind))
    for kind in MINECART_KINDS:
        write(data / "horizon" / "item" / f"{kind}_minecart.json", minecart_item())
        write(data / "recipe" / f"{kind}_minecart.json", minecart_recipe(kind))
    for name in EFFECTS:
        write(data / "horizon" / "mob_effect" / f"{name}.json", effect_data(name))

    names = BLOCKS + [f"{k}_grenade" for k in GRENADE_KINDS] + [f"{k}_minecart" for k in MINECART_KINDS]
    subprocess.run(["make", "content-gen", f"MOD={NS}", f"NAME={','.join(names)}"], cwd=ROOT, check=True)
    merge_lang()


if __name__ == "__main__":
    main()
