"""Thaumcraft 4 item content: item data, models, item definitions, equipment, tags, lang, creative tab and the art list.
Rerun after any change: python mods/thaumrust_4/gen_items.py"""

import json
from pathlib import Path

MOD = "thaumrust_4"
ROOT = Path(__file__).resolve().parents[2]
CONTENT = ROOT / "mods" / MOD / "content"
DATA, ASSETS = CONTENT / "data" / MOD, CONTENT / "assets" / MOD
ART = ROOT / "mods" / MOD / "art"
WHITE = 16777215
ELEMENTS = ("air", "fire", "water", "earth", "order", "entropy")
RODS = ("greatwood", "obsidian", "silverwood", "icy", "quartz", "reed", "blaze", "bone")
CAPS = ("iron", "gold", "copper", "silver", "thaumium", "void")
INERT = ("silver", "thaumium", "void")
FOCI = ("fire", "frost", "shock", "trade", "excavation", "hellbat", "warding", "primal", "portable_hole", "pech")
GOLEMS = ("straw", "wood", "tallow", "clay", "flesh", "stone", "iron", "thaumium")
CORES = ("blank", "fill", "empty", "gather", "harvest", "guard", "decanting", "alchemy", "chop", "use", "butcher", "sorting", "fishing")
UPGRADES = ("air", "earth", "fire", "water", "order", "entropy")
DECORATIONS = ("top_hat", "spectacles", "bowtie", "fez", "dart_launcher", "visor", "iron_plating", "mace_arm")
RESOURCES = ("alumentum", "nitor", "thaumium_ingot", "quicksilver", "magic_tallow", "amber", "enchanted_fabric", "vis_filter",
             "knowledge_fragment", "mirrored_glass", "tainted_goo", "taint_tendril", "jar_label", "salis_mundus", "primal_charm",
             "void_metal_ingot", "void_seed", "gold_coin")
NUGGETS = ("tin_nugget", "silver_nugget", "lead_nugget", "quicksilver_drop", "thaumium_nugget", "void_metal_nugget")
CLUSTERS = tuple(f"native_{m}_cluster" for m in ("iron", "copper", "tin", "silver", "lead", "gold", "cinnabar"))
SHARDS = tuple(f"{e}_shard" for e in ELEMENTS + ("balanced",))
ARROWS = tuple(f"{e}_arrow" for e in ELEMENTS)
TINTED = ("phial_of_essentia", "ethereal_essence", "crystallized_essence", "mana_bean")
SLOT = {"feet": 0, "legs": 1, "chest": 2, "head": 3}
BASE = {"feet": 13, "legs": 15, "chest": 16, "head": 11}
ARMOUR = {
    "thaumium": (25, (2, 6, 5, 2), 25),
    "special": (25, (1, 3, 2, 1), 25),
    "fortress": (40, (3, 7, 6, 3), 25),
    "void": (10, (3, 7, 6, 3), 10),
    "voidfortress": (18, (4, 8, 7, 4), 10),
}
TOOLMAT = {
    "thaumium": (7.0, 400, 2.0, 22, "thaumium_ingot"),
    "void": (8.0, 150, 3.0, 10, "void_metal_ingot"),
    "elemental": (10.0, 1500, 3.0, 18, "thaumium_ingot"),
    "crimson": (8.0, 200, 3.5, 20, "enchanted_fabric"),
    "primal": (8.0, 500, 4.0, 20, "void_metal_ingot"),
}
ADD = {"sword": 3.0, "axe": 5.0, "pickaxe": 1.0, "shovel": 1.0, "hoe": 0.0}
TEMPLATE = {"sword": "iron_sword", "pickaxe": "iron_pickaxe", "axe": "iron_axe", "shovel": "iron_shovel", "hoe": "iron_hoe"}
NAMES = {
    "focus_hellbat": "Wand Focus: Nine Hells", "focus_trade": "Wand Focus: Equal Trade", "focus_pech": "Wand Focus: Pech's Curse",
    "focus_pouch": "Focus Pouch", "glass_phial": "Glass Phial", "tin_nugget": "Tin Nugget",
    "mundane_amulet": "Mundane Amulet", "mundane_ring": "Mundane Ring", "mundane_belt": "Mundane Belt",
}
SMALL = ("of", "the", "and")
ITEMS, TEXTURES, EQUIP, TAGS, LANG = [], set(), set(), {}, {}
BLOCKS = []


def full(name):
    return name if ":" in name else f"{MOD}:{name}"


def write(path, data):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(data, indent=2, ensure_ascii=False) + "\n", encoding="utf-8", newline="\n")


def tag(path, *ids):
    TAGS.setdefault(path, set()).update(full(i) for i in ids)


def write_tags():
    for path, ids in TAGS.items():
        file = CONTENT / "data" / f"{path}.json"
        data = json.loads(file.read_text(encoding="utf-8")) if file.exists() else {"replace": False}
        data["values"] = sorted({*data.get("values", []), *ids})
        write(file, data)


def title(name):
    if name in NAMES:
        return NAMES[name]
    if name.startswith("golem_core_"):
        return "Golem Animation Core: " + title(name[len("golem_core_"):])
    words = name.split("_")
    return " ".join(w if i and w in SMALL else w.capitalize() for i, w in enumerate(words))


def item(name, template="clay_ball", stack=64, rarity="common", parent="item/generated", comp=None, overlay=False):
    ITEMS.append(name)
    data = {"template": f"minecraft:{template}", "max_stack_size": stack, "rarity": rarity}
    if comp:
        if "minecraft:max_damage" in comp:
            comp.setdefault("minecraft:damage", 0)
        data["components"] = comp
    write(DATA / f"horizon/item/{name}.json", data)
    write(ASSETS / f"models/item/{name}.json", {"parent": f"minecraft:{parent}", "textures": {"layer0": f"{MOD}:item/{name}"}})
    TEXTURES.add(name)
    base = {"type": "minecraft:model", "model": f"{MOD}:item/{name}"}
    model = base
    if overlay:
        write(ASSETS / f"models/item/{name}_overlay.json",
              {"parent": "minecraft:item/generated", "textures": {"layer0": f"{MOD}:item/{name}_overlay"}})
        TEXTURES.add(f"{name}_overlay")
        model = {"type": "minecraft:composite", "models": [base, {
            "type": "minecraft:model", "model": f"{MOD}:item/{name}_overlay",
            "tints": [{"type": "minecraft:custom_model_data", "index": 0, "default": WHITE}]}]}
    write(ASSETS / f"items/{name}.json", {"model": model})
    LANG[f"item.{MOD}.{name}"] = title(name)


def plain(name, **kw):
    item(name, **kw)


def armour(name, slot, mat, asset, rarity, repair, durability=None):
    mult, points, ench = ARMOUR[mat]
    EQUIP.add(asset)
    comp = {
        "minecraft:max_damage": durability or mult * BASE[slot],
        "minecraft:equippable": {"slot": slot, "asset_id": f"{MOD}:{asset}"},
        "minecraft:attribute_modifiers": [{"type": "minecraft:armor", "id": f"{MOD}:{name}", "amount": points[SLOT[slot]],
                                           "operation": "add_value", "slot": slot}],
        "minecraft:enchantable": {"value": ench},
        "minecraft:repairable": {"items": full(repair)},
    }
    item(name, "iron_ingot", stack=1, rarity=rarity, comp=comp)
    tag(f"minecraft/tags/item/{ {'head': 'head_armor', 'chest': 'chest_armor', 'legs': 'leg_armor', 'feet': 'foot_armor'}[slot] }", name)


def tool(name, kind, mat, rarity="common", kinds=None, attack=None):
    eff, uses, dmg, ench, rep = TOOLMAT[mat]
    comp = {
        "minecraft:max_damage": uses,
        "minecraft:enchantable": {"value": ench},
        "minecraft:repairable": {"items": full(rep)},
        "minecraft:attribute_modifiers": [{"type": "minecraft:attack_damage", "id": f"{MOD}:{name}",
                                           "amount": attack if attack is not None else dmg + ADD[kind],
                                           "operation": "add_value", "slot": "mainhand"}],
    }
    if kind != "sword":
        comp["minecraft:tool"] = {"default_mining_speed": 1.0, "damage_per_block": 1, "rules": [
            {"blocks": f"#minecraft:mineable/{k}", "speed": eff, "correct_for_drops": True} for k in (kinds or (kind,))]}
    item(name, TEMPLATE[kind], stack=1, rarity=rarity, parent="item/handheld", comp=comp)
    tag(f"minecraft/tags/item/{kind}s", name)


def food(name, template, nutrition, sat, seconds=1.6, effect=None):
    consumable = {"consume_seconds": seconds, "animation": "eat", "has_consume_particles": True}
    if effect:
        consumable["on_consume_effects"] = [{"type": "minecraft:apply_effects", "effects": [
            {"id": f"minecraft:{effect[0]}", "amplifier": 0, "duration": effect[1]}], "probability": effect[2]}]
    comp = {"minecraft:food": {"nutrition": nutrition, "saturation": round(nutrition * sat * 2, 2), "can_always_eat": True},
            "minecraft:consumable": consumable}
    item(name, template, comp=comp)


def bow(name):
    def model(n):
        return {"type": "minecraft:model", "model": f"{MOD}:item/{name}_pulling_{n}"}
    for n in range(3):
        write(ASSETS / f"models/item/{name}_pulling_{n}.json",
              {"parent": "minecraft:item/bow", "textures": {"layer0": f"{MOD}:item/{name}_pulling_{n}"}})
        TEXTURES.add(f"{name}_pulling_{n}")
    write(ASSETS / f"items/{name}.json", {"model": {
        "type": "minecraft:condition", "property": "minecraft:using_item",
        "on_false": {"type": "minecraft:model", "model": f"{MOD}:item/{name}"},
        "on_true": {"type": "minecraft:range_dispatch", "property": "minecraft:use_duration", "scale": 0.05,
                    "entries": [{"threshold": 0.65, "model": model(1)}, {"threshold": 0.9, "model": model(2)}],
                    "fallback": model(0)}}})


def equipment_assets():
    for asset in sorted(EQUIP):
        write(ASSETS / f"equipment/{asset}.json", {"layers": {
            "humanoid": [{"texture": f"{MOD}:{asset}"}], "humanoid_leggings": [{"texture": f"{MOD}:{asset}"}]}})


def main():
    for w in CAPS:
        plain(f"{w}_wand_cap", template="stick", rarity="uncommon" if w in ("thaumium", "void") else "common")
    for w in INERT:
        plain(f"inert_{w}_wand_cap", template="stick")
    for r in RODS:
        plain(f"{r}_wand_rod", template="stick")
        plain(f"{r}_staff_core", template="stick")
    plain("primal_staff_core", template="stick", rarity="rare")
    for f in FOCI:
        plain(f"focus_{f}", template="stick", rarity="uncommon")
    plain("focus_pouch", template="stick", rarity="rare")
    plain("glass_phial", template="glass_bottle")
    plain("phial_of_essentia", template="glass_bottle", overlay=True)
    plain("ethereal_essence", template="ender_pearl", rarity="uncommon", overlay=True)
    plain("crystallized_essence", template="amethyst_shard", rarity="uncommon", overlay=True)
    for r in RESOURCES:
        plain(r, template="iron_ingot" if r.endswith("ingot") else "clay_ball")
    tag("c/tags/item/ingots", "thaumium_ingot", "void_metal_ingot")
    for s in SHARDS:
        plain(s, template="amethyst_shard")
    for n in NUGGETS:
        plain(n, template="iron_nugget")
    tag("c/tags/item/nuggets", *NUGGETS)
    for c in CLUSTERS:
        plain(c, template="raw_iron")
    food("chicken_nugget", "cooked_chicken", 1, 0.3, seconds=0.5)
    food("beef_nugget", "cooked_beef", 1, 0.3, seconds=0.5)
    food("pork_nugget", "cooked_porkchop", 1, 0.3, seconds=0.5)
    food("fish_nugget", "cooked_cod", 1, 0.3, seconds=0.5)
    food("triple_meat_treat", "cooked_beef", 6, 0.8, effect=("regeneration", 100, 0.66))
    food("zombie_brain", "rotten_flesh", 4, 0.2, effect=("hunger", 600, 0.8))
    plain("mana_bean", template="melon_seeds", overlay=True)
    plain("thaumonomicon", template="book", stack=1)
    plain("thaumometer", template="compass", stack=1, rarity="uncommon")
    plain("scribing_tools", template="ink_sac", stack=1, comp={"minecraft:max_damage": 100})
    plain("research_notes", template="paper")
    for g in GOLEMS:
        plain(f"{g}_golem", template="carved_pumpkin")
    plain("golemancers_bell", template="bell", stack=1, rarity="uncommon")
    for c in CORES:
        plain(f"golem_core_{c}", template="stick")
    for u in UPGRADES:
        plain(f"golem_upgrade_{u}", template="stick")
    for d in DECORATIONS:
        plain(f"golem_{d}", template="stick", rarity="uncommon")
    plain("traveling_trunk", template="chest", stack=1, rarity="uncommon")
    plain("iron_arcane_key", template="iron_ingot")
    plain("gold_arcane_key", template="gold_ingot", rarity="uncommon")
    plain("magic_hand_mirror", template="clock", stack=1)
    plain("essentia_resonator", template="compass", stack=1, rarity="uncommon")
    plain("purifying_bath_salts", template="sugar")
    plain("sanitizing_soap", template="sugar", comp={"minecraft:consumable": {"consume_seconds": 10, "animation": "drink", "has_consume_particles": False}})
    plain("sanity_checker", template="clock", stack=1, rarity="uncommon")
    plain("bottled_taint", template="glass_bottle")
    plain("purifying_fluid_bucket", template="bucket", stack=1)
    plain("liquid_death_bucket", template="bucket", stack=1)
    plain("eldritch_eye", template="ender_eye")
    plain("crimson_rites", template="paper", rarity="rare")
    plain("runed_tablet", template="paper", rarity="uncommon")
    plain("primordial_pearl", template="ender_pearl", rarity="rare")
    for lvl, rarity in (("common", "common"), ("uncommon", "uncommon"), ("rare", "rare")):
        plain(f"{lvl}_treasure_bag", template="paper", stack=16, rarity=rarity)
    for name in ("amulet_of_runic_shielding", "amulet_of_emergency_shielding", "ring_of_protection", "ring_of_runic_shielding",
                 "charged_ring_of_shielding", "revitalizing_ring_of_shielding", "girdle_of_runic_shielding",
                 "kinetic_girdle_of_shielding", "apprentices_ring"):
        plain(name, template="gold_ingot", stack=1)
    plain("hover_girdle", template="leather", stack=1, rarity="rare")
    plain("sinister_lodestone", template="compass", rarity="uncommon")
    plain("vis_stone", template="emerald", stack=1, rarity="uncommon")
    plain("amulet_of_vis_storage", template="emerald", stack=1, rarity="rare")
    for blank in ("mundane_amulet", "mundane_ring", "mundane_belt"):
        plain(blank, template="gold_ingot", stack=1)
    tag(f"{MOD}/tags/item/shards", *SHARDS)
    for kind in ("shovel", "pickaxe", "axe", "hoe", "sword"):
        tool(f"thaumium_{kind}", kind, "thaumium")
        tool(f"void_metal_{kind}", kind, "void", rarity="uncommon")
    tool("shovel_of_the_earthmover", "shovel", "elemental", rarity="rare")
    tool("pickaxe_of_the_core", "pickaxe", "elemental", rarity="rare")
    tool("axe_of_the_stream", "axe", "elemental", rarity="rare")
    tool("hoe_of_growth", "hoe", "elemental", rarity="rare")
    tool("sword_of_the_zephyr", "sword", "elemental", rarity="rare")
    tool("crimson_blade", "sword", "crimson", rarity="rare")
    tool("primal_crusher", "pickaxe", "primal", rarity="rare", kinds=("pickaxe", "shovel"), attack=3.5)
    plain("bone_bow", parent="item/bow", stack=1, comp={"minecraft:max_damage": 512})
    bow("bone_bow")
    for e in ELEMENTS:
        plain(f"{e}_arrow", template="arrow")
    tag("minecraft/tags/item/arrows", *ARROWS)
    armour("thaumium_helmet", "head", "thaumium", "thaumium", "common", "thaumrust_4:thaumium_ingot")
    armour("thaumium_chestplate", "chest", "thaumium", "thaumium", "common", "thaumrust_4:thaumium_ingot")
    armour("thaumium_leggings", "legs", "thaumium", "thaumium", "common", "thaumrust_4:thaumium_ingot")
    armour("thaumium_boots", "feet", "thaumium", "thaumium", "common", "thaumrust_4:thaumium_ingot")
    armour("void_metal_helmet", "head", "void", "void", "uncommon", "void_metal_ingot")
    armour("void_metal_chestplate", "chest", "void", "void", "uncommon", "void_metal_ingot")
    armour("void_metal_leggings", "legs", "void", "void", "uncommon", "void_metal_ingot")
    armour("void_metal_boots", "feet", "void", "void", "uncommon", "void_metal_ingot")
    armour("fortress_helmet", "head", "fortress", "fortress", "rare", "thaumium_ingot")
    armour("fortress_cuirass", "chest", "fortress", "fortress", "rare", "thaumium_ingot")
    armour("fortress_thigh_guards", "legs", "fortress", "fortress", "rare", "thaumium_ingot")
    armour("robe_chestplate", "chest", "special", "robe", "uncommon", "enchanted_fabric")
    armour("robe_leggings", "legs", "special", "robe", "uncommon", "enchanted_fabric")
    armour("robe_boots", "feet", "special", "robe", "uncommon", "enchanted_fabric")
    armour("void_robe_hood", "head", "voidfortress", "void_robe", "epic", "void_metal_ingot")
    armour("void_robe_robe", "chest", "voidfortress", "void_robe", "epic", "void_metal_ingot")
    armour("void_robe_leggings", "legs", "voidfortress", "void_robe", "epic", "void_metal_ingot")
    armour("crimson_robe_hood", "head", "special", "crimson_robe", "uncommon", "minecraft:iron_ingot")
    armour("crimson_robe_robe", "chest", "special", "crimson_robe", "uncommon", "minecraft:iron_ingot")
    armour("crimson_robe_leggings", "legs", "special", "crimson_robe", "uncommon", "minecraft:iron_ingot")
    armour("crimson_boots", "feet", "special", "crimson_robe", "uncommon", "minecraft:iron_ingot")
    armour("crimson_plate_helmet", "head", "void", "crimson_plate", "uncommon", "minecraft:iron_ingot")
    armour("crimson_plate_chestplate", "chest", "void", "crimson_plate", "uncommon", "minecraft:iron_ingot")
    armour("crimson_plate_leggings", "legs", "void", "crimson_plate", "uncommon", "minecraft:iron_ingot")
    armour("crimson_praetor_helmet", "head", "voidfortress", "crimson_praetor", "rare", "minecraft:iron_ingot")
    armour("crimson_praetor_chestplate", "chest", "voidfortress", "crimson_praetor", "rare", "minecraft:iron_ingot")
    armour("crimson_praetor_leggings", "legs", "voidfortress", "crimson_praetor", "rare", "minecraft:iron_ingot")
    armour("goggles_of_revealing", "head", "special", "special", "rare", "minecraft:leather", durability=350)
    armour("boots_of_the_traveler", "feet", "special", "special", "rare", "minecraft:leather", durability=350)
    armour("thaumostatic_harness", "chest", "special", "harness", "epic", "minecraft:leather", durability=400)
    equipment_assets()
    write(DATA / "horizon/creative_tab/thaumrust_4.json", {
        "title": f"itemGroup.{MOD}.{MOD}", "icon": f"{MOD}:thaumonomicon", "items": [full(n) for n in BLOCKS + ITEMS]})
    LANG[f"itemGroup.{MOD}.{MOD}"] = "Thaumcraft 4"
    write(CONTENT.parent / "lang/items.part.json", dict(sorted(LANG.items())))
    write_tags()
    art = [f"item/{n}.png" for n in ITEMS]
    art += [f"item/{n}_overlay.png" for n in TINTED] + [f"item/bone_bow_pulling_{i}.png" for i in range(3)]
    art += [f"entity/equipment/{part}/{a}.png" for a in sorted(EQUIP) for part in ("humanoid", "humanoid_leggings")]
    ART.mkdir(parents=True, exist_ok=True)
    (ART / "needed_items.txt").write_text("\n".join(art) + "\n", encoding="utf-8", newline="\n")
    print(f"items {len(ITEMS)}, textures {len(art)}, equipment {len(EQUIP)}")


if __name__ == "__main__":
    main()
