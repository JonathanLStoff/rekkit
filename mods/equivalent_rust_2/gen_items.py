"""Equivalent Rust 2's plain items, from planning/mods/equivalent_rust_2.parts/map_items.features.json: the
id changes (covalence dust per level, alchemy bags by colour, the divining rod per tier), stacks, the energy bar
of each charged item and tool, armour, the on and off icons of the rings and stones, and each item's contract.
Behaviour is the template's, not written here. Run from mods/equivalent_rust_2: `python gen_items.py`."""

import json

from gen_lib import ASSETS, MOD, ROOT, contract, item, scenario, write

FEATURES = ROOT / "planning" / "mods" / f"{MOD}.parts" / "map_items.features.json"
SHEET = "ee/art/sprites/eqexsheet.png"
# The 1.2.5 wool colour of each alchemy bag (damage 0-15); a 1.2.5 dye of damage d makes the bag 15 - d.
COLOURS = ("white", "orange", "magenta", "light_blue", "yellow", "lime", "pink", "gray",
           "light_gray", "cyan", "purple", "blue", "brown", "green", "red", "black")
# Charged items: (max charge, k), where k = 2 with canActivate2, 1 with canActivate, else 0 (items.md).
# The bar is (10 * max charge + 1 + k) << k. An item with no charge has no bar.
CHARGED = {
    "philosophers_stone": (4, 0), "destruction_catalyst": (3, 0), "hyperkinetic_lens": (3, 0),
    "catalytic_lens": (7, 0), "mercurial_eye": (4, 0), "evertide_amulet": (4, 0), "volcanite_amulet": (4, 0),
    "loot_ball": (1, 0), "ring_of_ignition": (4, 1), "zero_ring": (4, 1), "watch_of_flowing_time": (4, 1),
    "dark_matter_axe": (2, 0), "red_katar": (4, 1), "red_morning_star": (4, 1),
    **{f"dark_matter_{tool}": (2, 1) for tool in ("pickaxe", "shovel", "sword", "hoe", "shears", "hammer")},
    **{f"red_matter_{tool}": (3, 1) for tool in ("pickaxe", "shovel", "sword", "axe", "hoe", "shears", "hammer")},
}
# What an item leaves in the crafting grid when a recipe uses it: the stone stays (crafting_keeps.json).
REMAINDERS = {"philosophers_stone": f"{MOD}:philosophers_stone"}
# Tools: the vanilla tool each one's template is, and held like a tool.
TOOL_TEMPLATES = {"pickaxe": "minecraft:diamond_pickaxe", "shovel": "minecraft:diamond_shovel",
                  "axe": "minecraft:diamond_axe", "hoe": "minecraft:diamond_hoe", "sword": "minecraft:diamond_sword",
                  "shears": "minecraft:shears", "hammer": "minecraft:iron_pickaxe"}
TOOLS = {f"{matter}_matter_{tool}": template for matter in ("dark", "red")
         for tool, template in TOOL_TEMPLATES.items()}
TOOLS.update({"red_katar": "minecraft:diamond_sword", "red_morning_star": "minecraft:iron_sword"})


def rule(blocks, speed):
    return {"blocks": blocks, "speed": speed, "correct_for_drops": True}


def tool(default, damage, *rules, tier=None):
    """The original's 2-argument mining speed (`default` outside `rules`) and weapon damage (base player 1 added
    to it by the modifier). damage_per_block and item_damage_per_attack are 0: these tools never wear out."""
    picks = [{"blocks": f"#minecraft:incorrect_for_{tier}_tool", "correct_for_drops": False}] if tier else []
    return {"minecraft:tool": {"default_mining_speed": default, "damage_per_block": 0, "rules": [*picks, *rules]},
            "minecraft:weapon": {"item_damage_per_attack": 0},
            "minecraft:attribute_modifiers": [{
                "type": "minecraft:attack_damage", "id": f"{MOD}:attack_damage", "amount": damage - 1,
                "operation": "add_value", "slot": "mainhand"}]}


LEAVES, WOOL = ("minecraft:vine", "minecraft:cobweb", "#minecraft:leaves"), "#minecraft:wool"
# Per tool: its components. Block lists are the mineable tags (the original's lists are not ported one by one).
TOOL_PARTS = {
    "dark_matter_pickaxe": tool(1.0, 9, rule("#minecraft:mineable/pickaxe", 12.0), tier="diamond"),
    "dark_matter_shovel": tool(1.0, 7, rule("#minecraft:mineable/shovel", 14.0), tier="diamond"),
    "dark_matter_axe": tool(1.0, 1, rule("#minecraft:mineable/axe", 14.0)),
    "dark_matter_sword": tool(1.5, 12, rule("minecraft:cobweb", 15.0)),
    "dark_matter_hoe": tool(1.0, 9, rule("#minecraft:mineable/shovel", 14.0)),
    "dark_matter_shears": tool(1.0, 12, rule(LEAVES, 15.0), rule(WOOL, 5.0)),
    "dark_matter_hammer": tool(1.0, 15, rule("#minecraft:mineable/pickaxe", 14.0), tier="diamond"),
    "red_matter_pickaxe": tool(2.0, 11, rule("#minecraft:mineable/pickaxe", 16.0)),
    "red_matter_shovel": tool(2.0, 10, rule("#minecraft:mineable/shovel", 18.0)),
    "red_matter_axe": tool(2.0, 17, rule("#minecraft:mineable/axe", 18.0)),
    "red_matter_hoe": tool(2.0, 13, rule("#minecraft:mineable/shovel", 18.0)),
    "red_matter_hammer": tool(2.0, 19, rule("#minecraft:mineable/pickaxe", 14.0)),
    "red_matter_shears": tool(2.0, 17, rule(LEAVES, 15.0), rule(WOOL, 5.0)),
    "red_matter_sword": tool(1.5, 14, rule("minecraft:cobweb", 15.0)),
    "red_katar": tool(2.0, 23, rule(LEAVES, 15.0), rule(WOOL, 5.0), rule("#minecraft:mineable/axe", 18.0),
                      rule("#minecraft:mineable/shovel", 18.0)),
    "red_morning_star": tool(2.0, 21, rule("#minecraft:mineable/pickaxe", 16.0),
                             rule("#minecraft:mineable/shovel", 18.0)),
}
# Armour: (slot, armour set). Protection is ISpecialArmor's, so the vanilla armour is 0 and no modifier is written.
ARMOUR = {
    "dark_matter_helmet": ("head", "darkmatter"), "dark_matter_armor": ("chest", "darkmatter"),
    "dark_matter_greaves": ("legs", "darkmatter"), "dark_matter_boots": ("feet", "darkmatter"),
    "red_matter_helmet": ("head", "redmatter"), "red_matter_armor": ("chest", "redmatter"),
    "red_matter_greaves": ("legs", "redmatter"), "red_matter_boots": ("feet", "redmatter"),
    "abyss_helmet": ("head", "redmatterplus"), "infernal_armor": ("chest", "redmatterplus"),
    "gravity_greaves": ("legs", "redmatterplus"), "hurricane_boots": ("feet", "redmatterplus"),
}
# Two icons: sprite is off, sprite + 1 is on; the item's custom_model_data flag 0 picks one.
SWITCHED = {"ring_of_ignition", "zero_ring", "black_hole_band", "void_ring", "body_stone", "life_stone",
            "mind_stone", "soul_stone", "harvest_goddess_band", "gem_of_eternal_density", "watch_of_flowing_time"}


def variants(entry):
    """The items one feature entry stands for: (id, title, sprite number)."""
    name, sprite = entry["id"], int(entry["sprite"].split("#")[1])
    if name == "covalence_dust":
        return [(f"{level}_covalence_dust", f"{level.title()} Covalence Dust", sprite + n)
                for n, level in enumerate(("low", "medium", "high"))]
    if name.startswith("alchemy_bag_"):
        colour = COLOURS[int(name.rsplit("_", 1)[1])]
        return [(f"{colour}_alchemical_bag", f"{colour.replace('_', ' ').title()} Alchemical Bag", sprite)]
    if name == "divining_rod":
        return [("divining_rod", "Divining Rod", sprite), ("divining_rod_mk2", "Divining Rod Mk2", sprite + 1),
                ("divining_rod_mk3", "Divining Rod Mk3", sprite + 2)]
    return [(name, entry["name"], sprite)]


def wear(name, entry):
    """The max damage of the energy bar, or the feature's (Klein star 1001); None for no bar."""
    if name in CHARGED:
        charge, k = CHARGED[name]
        return (10 * charge + 1 + k) << k
    return entry["durability"] if isinstance(entry["durability"], int) and entry["durability"] else None


def switch(name, on_sprite):
    """The off model is the item's own; the on one is sprite + 1."""
    write(ASSETS / "models" / "item" / f"{name}_on.json",
          {"parent": "minecraft:item/generated", "textures": {"layer0": f"{MOD}:item/item_{on_sprite:03d}"}})
    write(ASSETS / "items" / f"{name}.json", {"model": {
        "type": "minecraft:condition", "property": "minecraft:custom_model_data", "index": 0,
        "on_true": {"type": "minecraft:model", "model": f"{MOD}:item/{name}_on"},
        "on_false": {"type": "minecraft:model", "model": f"{MOD}:item/{name}"}}})


def make(name, title, entry, n):
    texture, sprite = f"item_{n:03d}", f"{SHEET}#{n}"
    bar = wear(name, entry)
    components = {"minecraft:max_damage": bar, "minecraft:damage": 0} if bar else {}
    if name in ARMOUR:
        slot, armour_set = ARMOUR[name]
        components["minecraft:equippable"] = {"slot": slot, "asset_id": f"{MOD}:{armour_set}",
                                              "equip_sound": "minecraft:item.armor.equip_generic"}
    # Stacks: the features give them; NOT READ ones are 1 (charged, tools, rings, armour, bags).
    max_stack = entry["stack"] if isinstance(entry["stack"], int) else 1
    components.update(TOOL_PARTS.get(name, {}))
    data = {"components": components} if components else {}
    if name in TOOLS:
        data["template"] = TOOLS[name]
    if name in REMAINDERS:
        data["crafting_remainder"] = REMAINDERS[name]
    item(name, title, texture, max_stack=max_stack, **data)
    if name in TOOLS:
        write(ASSETS / "models" / "item" / f"{name}.json",
              {"parent": "minecraft:item/handheld", "textures": {"layer0": f"{MOD}:item/{texture}"}})
    if name in SWITCHED:
        switch(name, n + 1)
    facts = {"max_charge": CHARGED[name][0]} if name in CHARGED else {}
    contract(name, [scenario(f"{title} is given", 1, "give", [{"give": f"{MOD}:{name}", "count": 1}])],
             type="item", sprite=sprite, max_stack=max_stack, durability=bar, **facts)


def main():
    features = json.loads(FEATURES.read_text(encoding="utf-8"))["items"]
    made = 0
    for entry in features:
        for name, title, n in variants(entry):
            make(name, title, entry, n)
            made += 1
    for armour_set in ("darkmatter", "redmatter", "redmatterplus"):
        # The red pieces all wear the _1 texture (ItemRedArmor compares the dark ids), so one set each.
        write(ASSETS / "equipment" / f"{armour_set}.json",
              {"layers": {layer: [{"texture": f"{MOD}:{armour_set}"}] for layer in ("humanoid", "humanoid_leggings")}})
    print(f"{made} items")


if __name__ == "__main__":
    main()
