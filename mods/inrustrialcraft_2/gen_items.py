"""InrustrialCraft 2's plain items, from planning/mods/inrustrialcraft_2.parts/map_items.features.json: stacks,
durability, sprites (item_0.png sliced to textures/item/item_NNN.png), models, lang, the creative tab, the
item tags the recipes use, and each item's contract. Behaviour is the template's, not written here.
Run from mods/inrustrialcraft_2: `python gen_items.py` writes the tags only. The item files and contracts have been
corrected by hand since: `--items` overwrites those corrections."""

import json
import sys

from gen_lib import ASSETS, CONTENT, MOD, ROOT, contract, item, merge, write

FEATURES = ROOT / "planning" / "mods" / f"{MOD}.parts" / "map_items.features.json"
# Tools are held like a tool; everything else is a flat item (armour included, as in vanilla).
HANDHELD = {
    "bronze_pickaxe", "bronze_axe", "bronze_sword", "bronze_shovel", "bronze_hoe", "mining_drill",
    "diamond_drill", "chainsaw", "electric_hoe", "electric_treetap", "mining_laser", "electric_wrench",
    "wrench", "insulation_cutter", "nano_saber", "treetap",
}
# The facts the outline gives beyond the common ones.
FACTS = ("max_charge", "tier", "transfer", "not_shared")
COLORS = ("black", "blue", "brown", "cyan", "gray", "green", "light_blue", "light_gray", "lime", "magenta",
          "orange", "pink", "purple", "red", "white", "yellow")
# c: item tags the recipes use: our items, then the vanilla ones that belong there. Empty where neither exists.
TAGS = {
    "dusts/clay": ["inrustrialcraft_2:clay_dust"],
    "dusts/coal": ["inrustrialcraft_2:coal_dust"],
    "dusts/copper": ["inrustrialcraft_2:copper_dust"],
    "dusts/gold": ["inrustrialcraft_2:gold_dust"],
    "dusts/silver": ["inrustrialcraft_2:silver_dust"],
    "dusts/tin": ["inrustrialcraft_2:tin_dust"],
    "ingots/bronze": ["inrustrialcraft_2:bronze_ingot"],
    "ingots/copper": ["minecraft:copper_ingot"],
    "ingots/refined_iron": ["inrustrialcraft_2:refined_iron"],
    "ingots/silver": [],
    "ingots/tin": ["inrustrialcraft_2:tin_ingot"],
    "ingots/uranium": ["inrustrialcraft_2:refined_uranium"],
    "rods/wooden": ["minecraft:stick"],
    "storage_blocks/uranium": ["inrustrialcraft_2:uranium_block"],
    "ores/copper": ["minecraft:copper_ore"],
    "ores/silver": [],
    "ores/tin": ["inrustrialcraft_2:tin_ore"],
    "ores/uranium": ["inrustrialcraft_2:uranium_ore"],
    **{f"dyes/{color}": [f"minecraft:{color}_dye"] for color in COLORS},
}



def digs(speed, tier, *kinds):
    """What a tool breaks, and how fast: the blocks above its tier drop nothing."""
    rules = [{"blocks": f"#minecraft:incorrect_for_{tier}_tool", "correct_for_drops": False}]
    rules += [{"blocks": f"#minecraft:mineable/{kind}", "correct_for_drops": True, "speed": speed} for kind in kinds]
    return {"minecraft:tool": {"rules": rules}}


BRONZE = {"minecraft:enchantable": {"value": 13}, "minecraft:repairable": {"items": f"{MOD}:bronze_ingot"}}
# Template and components of what digs or fights. An electric tool without charge digs like a hand:
# hooks/src/glue/gear.rs. The diamond sword's damage, 7, is the bronze one's.
TOOLS = {
    "bronze_pickaxe": ("minecraft:iron_pickaxe", {**BRONZE, **digs(5.0, "iron", "pickaxe")}),
    "bronze_axe": ("minecraft:iron_axe", {**BRONZE, **digs(5.0, "iron", "axe")}),
    "bronze_shovel": ("minecraft:iron_shovel", {**BRONZE, **digs(5.0, "iron", "shovel")}),
    "bronze_sword": ("minecraft:diamond_sword", BRONZE),
    "bronze_hoe": ("minecraft:iron_hoe", BRONZE),
    "mining_drill": ("minecraft:iron_ingot", digs(8.0, "iron", "pickaxe", "shovel")),
    "diamond_drill": ("minecraft:iron_ingot", digs(16.0, "diamond", "pickaxe", "shovel")),
    "electric_hoe": ("minecraft:iron_ingot", {"minecraft:tool": {"rules": [
        {"blocks": ["minecraft:dirt", "minecraft:grass_block", "minecraft:mycelium"], "speed": 16.0}]}}),
    "chainsaw": ("minecraft:iron_ingot", digs(12.0, "iron", "axe", "hoe")),
}


# Food and drink (ItemTerraWart, ItemTinCan, ItemMugCoffee, ItemBooze): a drink is 32 ticks and leaves
# the empty mug; a food's nutrition and saturation are the Java's (saturation = 2 * modifier * nutrition).
# The toolbox's packed state is damage 1, which the game keeps only with a max damage.
DRINK = {
    "minecraft:consumable": {"consume_seconds": 1.6, "animation": "drink"},
    "minecraft:use_remainder": {"id": f"{MOD}:stone_mug", "count": 1},
}
EATEN = {
    "terra_wart": {"minecraft:food": {"nutrition": 0, "saturation": 0, "can_always_eat": True},
                   "minecraft:consumable": {"consume_seconds": 1.6, "animation": "eat"}},
    "filled_tin_can": {"minecraft:food": {"nutrition": 2, "saturation": 3.8},
                       "minecraft:consumable": {"consume_seconds": 1.0, "animation": "eat"},
                       "minecraft:use_remainder": {"id": f"{MOD}:tin_can", "count": 1}},
    "booze_mug": DRINK,
    "coffee": DRINK,
    "dark_coffee": DRINK,
    "coffee_with_milk": DRINK,
    "toolbox": {"minecraft:max_damage": 2, "minecraft:damage": 0},
}


def toolbox_models():
    """ItemToolbox#b: the empty toolbox is sprite cl+1 (item_163), the packed one cl (item_162); damage
    1 is the packed model."""
    for name, sprite in (("toolbox", "item_163"), ("toolbox_packed", "item_162")):
        write(ASSETS / "models" / "item" / f"{name}.json",
              {"parent": "minecraft:item/generated", "textures": {"layer0": f"{MOD}:item/{sprite}"}})
    write(ASSETS / "items" / "toolbox.json", {"model": {
        "type": "minecraft:range_dispatch", "property": "minecraft:damage", "normalize": False,
        "entries": [{"threshold": 1, "model": {"type": "minecraft:model", "model": f"{MOD}:item/toolbox_packed"}}],
        "fallback": {"type": "minecraft:model", "model": f"{MOD}:item/toolbox"},
    }})


def main():
    features = json.loads(FEATURES.read_text(encoding="utf-8"))["items"]
    missing = []
    for entry in features if "--items" in sys.argv else []:
        name, sprite = entry["id"], entry["sprite"].split("#")[1]
        texture = f"item_{int(sprite):03d}"
        if not (ASSETS / "textures" / "item" / f"{texture}.png").exists():
            # The sheet slices stop at item_226: these keep their model and contract; the sprite is missing.
            missing.append(f"{name}={texture}")
        # 27 is the number of steps in an electric item's charge bar: it does not wear.
        wear = None if "max_charge" in entry else entry["durability"]
        more = {"components": {"minecraft:max_damage": wear, "minecraft:damage": 0}} if wear else {}
        template, parts = TOOLS.get(name, (None, {}))
        if parts:
            more = {"template": template, "components": {**more.get("components", {}), **parts}}
        components = {**more.get("components", {}), **EATEN.get(name, {})}
        more = {**more, "components": components} if components else more
        item(name, entry["name"], texture, max_stack=entry["max_stack"], **more)
        if name == "toolbox":
            toolbox_models()
        if name in HANDHELD:
            write(ASSETS / "models" / "item" / f"{name}.json",
                  {"parent": "minecraft:item/handheld", "textures": {"layer0": f"{MOD}:item/{texture}"}})
        facts = {key: entry[key] for key in FACTS if key in entry}
        contract(name, [], type="item", sprite=entry["sprite"], max_stack=entry["max_stack"],
                 durability=wear, **facts)
    for path, members in TAGS.items():
        merge(CONTENT / "data" / "c" / "tags" / "item" / f"{path}.json",
              lambda tag, add=members: tag.update(values=sorted({*tag.get("values", []), *add})))
    print(f"{len(TAGS)} tags; missing sprites: {missing}")


if __name__ == "__main__":
    main()
