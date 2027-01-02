#!/usr/bin/env python3
"""Writes Thermal Rustpansion's step-1 content (no Rust) under mods/thermal_rustpansion/content/: the ore and storage
blocks, the material items, their textures, models, lang, creative tab, mining tags, c: tags, recipes and ore
generation. Ids and names come from names.py.

Textures are copied from assets/extracted/thermalfoundation/textures (ThermalFoundation 1.2.6). A missing one is
printed as a problem, never replaced.

    python mods/thermal_rustpansion/gen_items.py
"""
import json
import shutil
import sys
from pathlib import Path

MOD = Path(__file__).resolve().parent
ROOT = MOD.parents[1]
sys.path.insert(0, str(MOD))
from names import BLOCKS, ITEMS  # noqa: E402

NS = "thermal_rustpansion"
CONTENT = MOD / "content"
DATA = CONTENT / "data"
ASSETS = CONTENT / "assets" / NS
TEX = ROOT / "assets/extracted/thermalfoundation/textures"
PROBLEMS = []

METALS = ["tin", "silver", "lead", "nickel", "platinum", "mithril", "electrum", "invar", "bronze", "signalum",
          "lumium", "enderium"]
ORES = ["tin", "silver", "lead", "nickel", "platinum", "mithril"]
# Copper, iron and gold have Minecraft's own ingots, nuggets, ores and blocks where they exist.
VANILLA_INGOT = {"copper": "minecraft:copper_ingot", "iron": "minecraft:iron_ingot", "gold": "minecraft:gold_ingot"}
VANILLA_NUGGET = {"iron": "minecraft:iron_nugget", "gold": "minecraft:gold_nugget"}
VANILLA_ORE = {"copper": "minecraft:copper_ore"}
VANILLA_BLOCK = {"copper": "minecraft:copper_block"}
DUSTS = METALS + ["copper", "iron", "gold", "coal", "charcoal", "obsidian", "sulfur", "niter", "pyrotheum",
                  "cryotheum", "aerotheum", "petrotheum", "mana", "blizz", "blitz", "basalz"]
GEAR_METALS = METALS + ["copper", "iron", "gold"]

# Harvest levels from BlockOre and BlockStorage (registry.md). Storage meta order is inferred from the metal list.
ORE_LIGHT = {"silver": 4, "platinum": 4, "mithril": 8}  # BlockOre LIGHT
ORE_TIER = {"tin": "stone", "mithril": "diamond"}
STORAGE_TIER = {"tin": "stone", "mithril": "diamond", "enderium": "diamond"}
# Ore generation from ThermalFoundation-Ores.json: name, block, veins per chunk, vein size, min y, max y.
ORE_GEN = [
    ("tin", f"{NS}:tin_ore", 8, 8, 20, 55), ("silver", f"{NS}:silver_ore", 6, 8, 5, 30),
    ("lead", f"{NS}:lead_ore", 8, 8, 10, 35), ("nickel", f"{NS}:nickel_ore", 3, 4, 5, 20),
    ("platinum", f"{NS}:platinum_ore", 1, 3, 5, 30),
    ("copper", "minecraft:copper_ore", 10, 8, 40, 75), ("copper_high", "minecraft:copper_ore", 8, 8, 48, 96),
]
XP = {"copper": 0.6, "tin": 0.7, "silver": 0.9, "lead": 0.8, "nickel": 1.0, "platinum": 1.0, "mithril": 1.5}
TEMPLATE = {"ingot": "minecraft:iron_ingot", "nugget": "minecraft:iron_nugget", "gear": "minecraft:iron_ingot",
            "dust": "minecraft:sugar", "rod": "minecraft:stick", "cinnabar": "minecraft:redstone"}
FOLDER = {"ore": ("blocks/ore", "Ore_"), "block": ("blocks/storage", "Block_"), "ingot": ("items/material", "Ingot"),
          "nugget": ("items/material", "Nugget"), "dust": ("items/material", "Dust"),
          "gear": ("items/material", "Gear"), "rod": ("items/material", "Rod")}


def write(path, data):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(data, indent=2) + "\n", encoding="utf-8")


def ours(name):
    return f"{NS}:{name}"


def ingot(m):
    return VANILLA_INGOT.get(m) or ours(f"{m}_ingot")


def nugget(m):
    return VANILLA_NUGGET.get(m) or ours(f"{m}_nugget")


def ore(m):
    return VANILLA_ORE.get(m) or ours(f"{m}_ore")


def storage(m):
    return VANILLA_BLOCK.get(m) or ours(f"{m}_block")


def texture_source(name):
    if name == "crystal_cinnabar":
        return TEX / "items/material/CrystalCinnabar.png"
    base, kind = name.rsplit("_", 1)
    folder, prefix = FOLDER[kind]
    return TEX / folder / f"{prefix}{base.title()}.png"


def copy_texture(src, dst):
    if dst.exists():
        return  # the mod's own art (art/gen/) stays
    if not src.exists():
        PROBLEMS.append(f"missing texture {src.relative_to(ROOT).as_posix()}")
        return
    dst.parent.mkdir(parents=True, exist_ok=True)
    shutil.copyfile(src, dst)


def write_items():
    for i in ITEMS:
        kind = i.rsplit("_", 1)[1]
        data = {"template": TEMPLATE[kind], "max_stack_size": 64, "rarity": "common"}
        if i == "pyrotheum_dust":
            data["components"] = {"minecraft:cooking_fuel": {"burn_time": 24000, "speed_multiplier": 1.0}}
        if i == "sulfur_dust":  # TFProps.dropSulfurFireImmune
            data["components"] = {"minecraft:damage_resistant": {"types": "#minecraft:is_fire"}}
        write(DATA / NS / "horizon/item" / f"{i}.json", data)
        write(ASSETS / "items" / f"{i}.json", {"model": {"type": "minecraft:model", "model": f"{NS}:item/{i}"}})
        write(ASSETS / "models/item" / f"{i}.json", {"parent": "minecraft:item/generated",
                                                     "textures": {"layer0": f"{NS}:item/{i}"}})
        copy_texture(texture_source(i), ASSETS / "textures/item" / f"{i}.png")


def write_blocks():
    for b in BLOCKS:
        if b.endswith("_ore"):
            props = {"hardness": 3.0, "explosion_resistance": 5.0, "sounds": "minecraft:stone", "requires_tool": True}
            if ORE_LIGHT.get(b[:-4]):
                props["light"] = ORE_LIGHT[b[:-4]]
            template = "minecraft:stone"
        else:
            props = {"hardness": 5.0, "explosion_resistance": 10.0, "sounds": "minecraft:iron_block",
                     "requires_tool": True}
            template = "minecraft:iron_block"
        write(DATA / NS / "horizon/block" / f"{b}.json", {"template": template, "properties": props, "item": True,
                                                          "state_properties": {}, "default_state": {}})
        write(DATA / NS / "loot_table/blocks" / f"{b}.json", {"type": "minecraft:block", "pools": [
            {"rolls": 1, "entries": [{"type": "minecraft:item", "name": ours(b)}]}]})
        write(ASSETS / "blockstates" / f"{b}.json", {"variants": {"": {"model": f"{NS}:block/{b}"}}})
        write(ASSETS / "models/block" / f"{b}.json", {"parent": "minecraft:block/cube_all",
                                                      "textures": {"all": f"{NS}:block/{b}"}})
        write(ASSETS / "items" / f"{b}.json", {"model": {"type": "minecraft:model", "model": f"{NS}:block/{b}"}})
        copy_texture(texture_source(b), ASSETS / "textures/block" / f"{b}.png")


def write_mining_tags():
    harvest = [(f"{m}_ore", ORE_TIER.get(m, "iron")) for m in ORES]
    harvest += [(f"{m}_block", STORAGE_TIER.get(m, "iron")) for m in METALS]
    write(DATA / "minecraft/tags/block/mineable/pickaxe.json", {"values": [ours(b) for b, _ in harvest]})
    for tier in ("stone", "iron", "diamond"):
        write(DATA / f"minecraft/tags/block/needs_{tier}_tool.json",
              {"values": [ours(b) for b, t in harvest if t == tier]})


def write_tags():
    def tag(kind, folder, name, values):
        write(DATA / "c/tags" / kind / folder / f"{name}.json", {"values": values})

    for m in METALS + ["copper", "iron", "gold"]:
        tag("item", "ingots", m, [ingot(m)])
    for m in METALS + ["iron", "gold"]:
        tag("item", "nuggets", m, [nugget(m)])
    for m in GEAR_METALS:
        tag("item", "gears", m, [ours(f"{m}_gear")])
    for d in DUSTS:
        tag("item", "dusts", "saltpeter" if d == "niter" else d, [ours(f"{d}_dust")])
    for m in ORES + ["copper"]:
        tag("item", "ores", m, [ore(m)])
        tag("block", "ores", m, [ore(m)])
    for m in METALS + ["copper"]:
        tag("item", "storage_blocks", m, [storage(m)])
        tag("block", "storage_blocks", m, [storage(m)])


def recipe(name, data):
    write(DATA / NS / "recipe" / f"{name}.json", data)


def shapeless(name, ingredients, result, count):
    recipe(name, {"type": "minecraft:crafting_shapeless", "category": "misc", "ingredients": ingredients,
                  "result": {"id": result, "count": count}})


def smelt(name, ingredient, result, xp):
    recipe(name, {"type": "minecraft:smelting", "category": "misc", "ingredient": ingredient,
                  "result": {"id": result, "count": 1}, "experience": xp, "cookingtime": 200})


def write_recipes():
    for m, xp in XP.items():
        smelt(f"{m}_ore_to_ingot", f"#c:ores/{m}", ingot(m), xp)
    for m in METALS + ["copper", "iron", "gold"]:
        smelt(f"{m}_dust_to_ingot", f"#c:dusts/{m}", ingot(m), 0.0)
    smelt("copper_ingot_to_dust", "#c:ingots/copper", ours("copper_dust"), 0.0)
    for m in METALS:
        shapeless(f"{m}_ingot_to_nuggets", [f"#c:ingots/{m}"], nugget(m), 9)
        shapeless(f"{m}_nuggets_to_ingot", [f"#c:nuggets/{m}"] * 9, ingot(m), 1)
    for m in METALS + ["copper"]:
        shapeless(f"{m}_block_to_ingots", [f"#c:storage_blocks/{m}"], ingot(m), 9)
    shapeless("alloy_electrum", ["#c:dusts/gold", "#c:dusts/silver"], ours("electrum_dust"), 2)
    shapeless("alloy_invar", ["#c:dusts/iron", "#c:dusts/iron", "#c:dusts/nickel"], ours("invar_dust"), 3)
    shapeless("alloy_bronze", ["#c:dusts/copper"] * 3 + ["#c:dusts/tin"], ours("bronze_dust"), 4)
    shapeless("pyrotheum_dust", ["#c:dusts/coal", "#c:dusts/sulfur", "minecraft:redstone",
                                 "minecraft:blaze_powder"], ours("pyrotheum_dust"), 2)
    shapeless("cryotheum_dust", ["minecraft:snowball", "#c:dusts/saltpeter", "minecraft:redstone",
                                 ours("blizz_dust")], ours("cryotheum_dust"), 2)
    shapeless("aerotheum_dust", ["minecraft:sand", "#c:dusts/saltpeter", "minecraft:redstone",
                                 ours("blitz_dust")], ours("aerotheum_dust"), 2)
    for k in ("blizz", "blitz", "basalz"):
        shapeless(f"{k}_dust", [ours(f"{k}_rod")], ours(f"{k}_dust"), 2)


def write_worldgen():
    for name, block, count, size, lo, hi in ORE_GEN:
        write(DATA / NS / f"worldgen/feature/ore_{name}.json", {
            "type": "minecraft:ore", "size": size, "discard_chance_on_air_exposure": 0.0,
            "targets": [{"target": {"predicate_type": "minecraft:tag_match",
                                    "tag": "minecraft:stone_ore_replaceables"}, "state": block}]})
        write(DATA / NS / f"worldgen/placed_feature/ore_{name}.json", {
            "feature": f"{NS}:ore_{name}", "placement": [
                {"type": "minecraft:count", "count": count}, {"type": "minecraft:in_square"},
                {"type": "minecraft:height_range", "height": {
                    "type": "minecraft:uniform", "min_inclusive": {"absolute": lo},
                    "max_inclusive": {"absolute": hi}}},
                {"type": "minecraft:biome"}]})
    write(DATA / NS / "neoforge/biome_modifier/ore.json", {
        "type": "neoforge:add_features", "biomes": "#minecraft:is_overworld",
        "features": [f"{NS}:ore_{n}" for n, *_ in ORE_GEN], "step": "underground_ores"})


def write_lang():
    names = {f"block.{NS}.{b}": n for b, n in BLOCKS.items()}
    names |= {f"item.{NS}.{i}": n for i, n in ITEMS.items()}
    names[f"itemGroup.{NS}.{NS}"] = "Thermal Rustpansion"
    write(ASSETS / "lang/en_us.json", dict(sorted(names.items())))


def write_tab():
    items = [ours(b) for b in BLOCKS] + [ours(i) for i in ITEMS]
    write(DATA / NS / "horizon/creative_tab" / f"{NS}.json", {
        "title": f"itemGroup.{NS}.{NS}", "icon": ours("tin_ingot"), "items": items})


def check():
    lang = json.loads((ASSETS / "lang/en_us.json").read_text(encoding="utf-8"))
    for i in ITEMS:
        if f"item.{NS}.{i}" not in lang:
            PROBLEMS.append(f"no lang for item {i}")
    for b in BLOCKS:
        if f"block.{NS}.{b}" not in lang:
            PROBLEMS.append(f"no lang for block {b}")


def main():
    write_items()
    write_blocks()
    write_mining_tags()
    write_tags()
    write_recipes()
    write_worldgen()
    write_lang()
    write_tab()
    check()
    recipes = len(list((DATA / NS / "recipe").glob("*.json")))
    print(f"blocks {len(BLOCKS)}, items {len(ITEMS)}, recipes {recipes}")
    print(f"problems {len(PROBLEMS)}")
    for p in PROBLEMS:
        print("  " + p)


if __name__ == "__main__":
    main()
