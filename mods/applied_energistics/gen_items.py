#!/usr/bin/env python3
"""Write applied_energistics' item content: manifests, items, textures, models, lang, creative tab, recipes,
tags and the quartz ore's world generation. Ids and names come from planning/mods/applied_energistics.parts
(design.md, registry.md). Blocks, blockstates, block models, menus and loot tables are written elsewhere.

    python gen_items.py
"""
import json
import re
from pathlib import Path

from PIL import Image

MOD = Path(__file__).resolve().parent
ROOT = MOD.parents[1]
NS = "applied_energistics"
CONTENT = MOD / "content"
DATA = CONTENT / "data"
ASSETS = CONTENT / "assets" / NS
GFX = ROOT / "assets/extracted" / NS / "appeng/gfx"
DESIGN = ROOT / "planning/mods" / (NS + ".parts") / "design.md"

COLOURS = ["blue", "black", "white", "brown", "red", "yellow", "green"]
CABLES = [f"{c}_cable" for c in COLOURS] + ["dark_cable", "cable"]

# Creative tab order: registry 1.1 (crank_top is no item), then the four cells, then the rest.
BLOCK_ORDER = [
    "blue_cable", "pattern_provider", "controller", "drive", "pattern_encoder", "wireless_access_point",
    "access_terminal", "chest", "interface", "preformatter", "black_cable", "white_cable", "brown_cable",
    "red_cable", "yellow_cable", "green_cable", "export_bus", "import_bus", "crafting_terminal", "level_emitter",
    "crafting_cpu", "heat_vent", "containment_wall", "dark_cable", "storage_bus", "io_port", "crafting_monitor",
    "storage_monitor", "cable", "quartz_ore", "quartz_grindstone",
]
BLOCK_NAMES = {
    "pattern_provider": "ME Pattern Provider", "controller": "ME Controller", "drive": "ME Drive",
    "pattern_encoder": "ME Pattern Encoder", "wireless_access_point": "ME Wireless Access Point",
    "access_terminal": "ME Access Terminal", "crafting_terminal": "ME Crafting Terminal",
    "crafting_monitor": "ME Crafting Monitor", "storage_monitor": "ME Storage Monitor", "chest": "ME Chest",
    "interface": "ME Interface", "preformatter": "ME Preformatter", "io_port": "ME IO Port",
    "crafting_cpu": "ME Crafting CPU", "heat_vent": "ME Heat Vent",
    "containment_wall": "ME Assembler Containment Wall", "quartz_ore": "Quartz Crystal",
    "quartz_grindstone": "Quartz Grind Stone", "dark_cable": "ME Dark Cable", "cable": "ME Cable",
    "import_bus": "ME Import Bus", "export_bus": "ME Export Bus", "storage_bus": "ME Storage Bus",
    "level_emitter": "ME Level Emitter", "crank_top": "Crank",
} | {f"{c}_cable": f"ME Cable - {c.capitalize()}" for c in COLOURS}

# id, sheet ("item" = item.png, "material" = material.png), cell, English name, template, stack, durability, tool
ITEMS = [
    ("storage_cell_1k", "item", 0, "ME 1k Storage", "minecraft:paper", 1, None, False),
    ("storage_cell_4k", "item", 7, "ME 4k Storage", "minecraft:paper", 1, None, False),
    ("storage_cell_16k", "item", 1, "ME 16k Storage", "minecraft:paper", 1, None, False),
    ("storage_cell_64k", "item", 2, "ME 64k Storage", "minecraft:paper", 1, None, False),
    ("blank_pattern", "material", 16, "ME Blank Pattern", "minecraft:paper", 64, None, False),
    ("encoded_pattern", "item", 4, "ME Encoded Assembler Pattern", "minecraft:paper", 1, None, False),
    ("wireless_access_terminal", "item", 5, "ME Wireless Access Terminal", "minecraft:compass", 1, None, False),
    ("conversion_matrix", "material", 0, "Conversion Matrix", "minecraft:iron_ingot", 64, None, False),
    ("storage_cell", "material", 1, "Storage Cell", "minecraft:iron_ingot", 64, None, False),
    ("storage_block", "material", 2, "Storage Block", "minecraft:iron_ingot", 64, None, False),
    ("storage_cluster", "material", 3, "Storage Cluster", "minecraft:iron_ingot", 64, None, False),
    ("wireless_receiver", "material", 4, "Wireless Receiver", "minecraft:iron_ingot", 64, None, False),
    ("wireless_booster", "material", 5, "Wireless Booster", "minecraft:iron_ingot", 64, None, False),
    ("quartz_crystal", "material", 6, "Quartz Crystal", "minecraft:iron_ingot", 64, None, False),
    ("quartz_dust", "material", 7, "Quartz Dust", "minecraft:iron_ingot", 64, None, False),
    ("iron_dust", "material", 8, "Iron Dust", "minecraft:iron_ingot", 64, None, False),
    ("gold_dust", "material", 9, "Gold Dust", "minecraft:iron_ingot", 64, None, False),
    ("wooden_gear", "material", 10, "Wooden Gear", "minecraft:iron_ingot", 64, None, False),
    ("wooden_crank", "material", 11, "Wooden Crank", "minecraft:iron_ingot", 64, None, False),
    ("flour", "material", 12, "Flour", "minecraft:iron_ingot", 64, None, False),
    ("silicon", "material", 13, "Silicon", "minecraft:iron_ingot", 64, None, False),
    ("quartz_fiber", "material", 14, "Quartz Fiber", "minecraft:iron_ingot", 64, None, False),
    ("storage_cell_housing", "material", 15, "Storage Cell Housing", "minecraft:iron_ingot", 64, None, False),
    ("storage_segment", "material", 17, "Storage Segment", "minecraft:iron_ingot", 64, None, False),
    ("basic_processor", "material", 18, "ME Basic Processor", "minecraft:iron_ingot", 64, None, False),
    ("advanced_processor", "material", 19, "ME Advanced Processor", "minecraft:iron_ingot", 64, None, False),
    ("basic_processor_assembly", "material", 20, "Basic Processor Assembly", "minecraft:iron_ingot", 64, None,
     False),
    ("advanced_processor_assembly", "material", 21, "Advanced Processor Assembly", "minecraft:iron_ingot", 64,
     None, False),
    ("quartz_wrench", "item", 246, "Quartz Wrench", "minecraft:stick", 1, None, True),
    ("quartz_sword", "item", 247, "Quartz Sword", "minecraft:iron_sword", 1, 250, True),
    ("quartz_shovel", "item", 248, "Quartz Shovel", "minecraft:iron_shovel", 1, 250, True),
    ("quartz_pickaxe", "item", 249, "Quartz Pick Axe", "minecraft:iron_pickaxe", 1, 250, True),
    ("quartz_axe", "item", 250, "Quartz Axe", "minecraft:iron_axe", 1, 250, True),
    ("quartz_hoe", "item", 251, "Quartz Hoe", "minecraft:iron_hoe", 1, 250, True),
    ("quartz_cutting_knife", "item", 253, "Quartz Cutting Knife", "minecraft:iron_sword", 1, 200, True),
    ("entropy_accelerator", "item", 254, "Entropy Accelerator", "minecraft:stick", 1, None, True),
    ("vibration_catalyst", "item", 255, "Vibration Catalyst", "minecraft:stick", 1, None, True),
]
ITEM_IDS = [row[0] for row in ITEMS]
CELLS = ["storage_cell_1k", "storage_cell_4k", "storage_cell_16k", "storage_cell_64k"]

# Vanilla stand-ins for the original's obfuscated ids (registry 7), tags for the ore dictionary names.
REF = {
    "redstone": "minecraft:redstone", "iron": "minecraft:iron_ingot", "gold": "minecraft:gold_ingot",
    "stick": "minecraft:stick", "glass": "minecraft:glass", "stone": "minecraft:stone",
    "cobble": "minecraft:cobblestone", "diamond": "minecraft:diamond", "glowstone": "minecraft:glowstone_dust",
    "ender": "minecraft:ender_pearl", "lava_bucket": "minecraft:lava_bucket", "ice": "minecraft:ice",
    "lever": "minecraft:lever", "bars": "minecraft:iron_bars", "piston": "minecraft:piston",
    "sticky_piston": "minecraft:sticky_piston", "crafting_table": "minecraft:crafting_table",
    "chest": "minecraft:chest", "redstone_torch": "minecraft:redstone_torch",
    "ingotQuartz": "#c:gems/certus_quartz", "dustQuartz": "#c:dusts/certus_quartz",
}


def ref(name):
    """An ingredient: a tag, a vanilla id, or one of ours."""
    if name.startswith("#") or ":" in name:
        return name
    return REF.get(name, f"{NS}:{name}")


def out(name):
    return name if ":" in name else f"{NS}:{name}"


def shaped(result, rows, count=1, file=None, **key):
    return (file or result, {
        "type": "minecraft:crafting_shaped", "category": "misc", "pattern": rows.split("/"),
        "key": {k: ref(v) for k, v in key.items()},
        "result": {"id": out(result), "count": count},
    })


def shapeless(result, parts, count=1, file=None):
    return (file or result, {
        "type": "minecraft:crafting_shapeless", "category": "misc", "ingredients": [ref(p) for p in parts],
        "result": {"id": out(result), "count": count},
    })


def smelt(name, ingredient, result, xp):
    return (f"smelt_{name}", {
        "type": "minecraft:smelting", "category": "misc", "ingredient": ref(ingredient),
        "result": {"id": out(result), "count": 1}, "experience": xp, "cookingtime": 200,
    })


def recipes():
    r = [
        # 3.2 materials
        shaped("storage_cell", "RQR/QXQ/RQR", R="redstone", Q="ingotQuartz", X="basic_processor"),
        shaped("storage_segment", "RCR/XGX/RXR", R="redstone", C="basic_processor", G="glass", X="storage_cell"),
        shaped("storage_block", "RCR/XGX/RXR", R="glowstone", C="advanced_processor", G="glass", X="storage_segment"),
        shaped("storage_cluster", "RCR/XGX/RXR", R="glowstone", C="advanced_processor", G="glass", X="storage_block"),
        shaped("conversion_matrix", "IQI/RXR/IQI", I="iron", Q="ingotQuartz", R="redstone", X="basic_processor"),
        shaped("wireless_receiver", " E /IFI/ I ", E="ender", I="iron", F="quartz_fiber"),
        shaped("wireless_booster", "QR /II /   ", Q="ingotQuartz", R="redstone", I="iron"),
        shaped("quartz_fiber", "GGG/QQQ/GGG", 4, G="glass", Q="dustQuartz"),
        shaped("basic_processor_assembly", " K /RXR/ S ", K="quartz_cutting_knife", R="redstone", X="gold",
               S="silicon"),
        shaped("advanced_processor_assembly", " K /RXR/ S ", K="quartz_cutting_knife", R="redstone",
               X="diamond", S="silicon"),
        shaped("blank_pattern", "GRG/RXR/III", 1, G="glass", R="glowstone", I="iron", X="ingotQuartz"),
        shaped("wooden_crank", "SSS/  S/  S", S="stick"),
        shaped("wooden_gear", " S /S S/ S ", S="stick", file="wooden_gear"),
        # 3.3 cells and parts
        shaped("storage_cell_1k", "GRG/RXR/III", G="glass", R="redstone", I="iron", X="storage_cell"),
        shaped("storage_cell_4k", "GRG/RXR/III", G="glass", R="redstone", I="iron", X="storage_segment"),
        shaped("storage_cell_16k", "GRG/RXR/III", G="glass", R="redstone", I="iron", X="storage_block"),
        shaped("storage_cell_64k", "GRG/RXR/III", G="glass", R="redstone", I="iron", X="storage_cluster"),
        shapeless("storage_cell_1k", ["storage_cell_housing", "storage_cell"], file="storage_cell_1k_from_parts"),
        shapeless("storage_cell_4k", ["storage_cell_housing", "storage_segment"], file="storage_cell_4k_from_parts"),
        shapeless("storage_cell_16k", ["storage_cell_housing", "storage_block"], file="storage_cell_16k_from_parts"),
        shapeless("storage_cell_64k", ["storage_cell_housing", "storage_cluster"], file="storage_cell_64k_from_parts"),
        shaped("quartz_wrench", "Q Q/ Q /Q Q", Q="ingotQuartz"),
        shaped("quartz_cutting_knife", "  S/IS /QQ ", S="stick", I="iron", Q="ingotQuartz"),
        shaped("quartz_shovel", " Q / S / S ", Q="ingotQuartz", S="stick"),
        shaped("quartz_hoe", "QQ / S / S ", Q="ingotQuartz", S="stick"),
        shaped("quartz_pickaxe", "QQQ/ S / S ", Q="ingotQuartz", S="stick"),
        shaped("quartz_axe", "QQ /QS / S ", Q="ingotQuartz", S="stick"),
        shaped("quartz_sword", " Q / Q / S ", Q="ingotQuartz", S="stick"),
        shaped("entropy_accelerator", "TQ /QX /  I", T="ice", Q="ingotQuartz", X="conversion_matrix", I="iron"),
        shaped("vibration_catalyst", "TQ /QX /  I", T="lava_bucket", Q="ingotQuartz", X="conversion_matrix",
               I="iron"),
        # 3.4 machines and cables
        shaped("quartz_grindstone", "SGS/QSQ/CQC", S="stone", G="wooden_gear", Q="dustQuartz", C="cobble"),
        shaped("controller", "IQI/QXQ/IQI", I="iron", Q="ingotQuartz", X="advanced_processor"),
        shaped("drive", "IRI/GCG/IRI", I="iron", R="basic_processor", G="glass", C="chest"),
        shaped("interface", "IGI/CXG/IGI", I="iron", G="glass", C="cable", X="conversion_matrix"),
        shaped("wireless_access_point", "IGI/AWG/IGI", I="iron", G="glass", A="cable", W="wireless_receiver"),
        shaped("access_terminal", "IIG/AXG/IIG", I="iron", G="glass", A="cable", X="conversion_matrix"),
        shaped("crafting_terminal", "IIG/CSX/IIG", I="iron", G="glass", C="crafting_table", S="storage_cell",
               X="access_terminal"),
        shaped("wireless_access_terminal", " W / X /   ", W="wireless_receiver", X="access_terminal"),
        shaped("pattern_provider", "ITI/XDX/ISI", I="iron", T="crafting_table", D="advanced_processor",
               X="conversion_matrix", S="storage_cell"),
        shaped("pattern_encoder", "IXI/ITI/III", I="iron", X="conversion_matrix", T="crafting_table"),
        shaped("preformatter", "GXG/ITI/III", G="glass", X="conversion_matrix", I="iron", T="crafting_table"),
        shaped("export_bus", " C /IXI/ P ", I="iron", P="piston", C="cable", X="interface"),
        shaped("import_bus", " C /IXI/ P ", I="iron", P="sticky_piston", C="cable", X="interface"),
        shaped("level_emitter", " I /CXR/ I ", I="iron", C="cable", R="redstone_torch", X="basic_processor"),
        shaped("storage_monitor", "IIG/AXG/IIG", I="iron", G="glass", A="cable", X="level_emitter"),
        shaped("chest", "GMG/ICI/III", G="glass", M="conversion_matrix", I="iron", C="chest"),
        shaped("containment_wall", "IGI/GQG/IGI", I="iron", G="gold", Q="ingotQuartz"),
        shaped("heat_vent", "IGI/GCG/IGI", I="iron", G="bars", C="cable"),
        shaped("crafting_cpu", "IQI/GXG/IQI", I="iron", Q="ingotQuartz", G="glowstone", X="advanced_processor"),
        shaped("dark_cable", " R /CLC/ R ", R="redstone", C="cable", L="lever"),
        shaped("io_port", "GGG/DCD/IXI", G="glass", D="drive", C="cable", I="iron", X="basic_processor"),
        shaped("storage_bus", " C / X /III", I="iron", C="cable", X="interface"),
        shaped("crafting_monitor", "IIG/AXG/IIG", I="iron", G="glass", A="cable", X="basic_processor"),
    ]
    for c in COLOURS:
        r.append(shaped(f"{c}_cable", "CCC/CDC/CCC", 8, C="cable", D=f"#c:dyes/{c}"))
        r.append(shapeless("cable", [f"{c}_cable"], file=f"cable_from_{c}_cable"))
    r.append(shapeless("cable", ["quartz_fiber", "redstone", "redstone"], file="cable_from_quartz_fiber"))
    # 3.7 smelting
    r += [
        smelt("iron_dust", "iron_dust", "minecraft:iron_ingot", 0.7),
        smelt("gold_dust", "gold_dust", "minecraft:gold_ingot", 1.0),
        smelt("flour", "flour", "minecraft:bread", 0.1),
        smelt("quartz_dust", "quartz_dust", "silicon", 0.2),
        smelt("basic_processor_assembly", "basic_processor_assembly", "basic_processor", 0.2),
        smelt("advanced_processor_assembly", "advanced_processor_assembly", "advanced_processor", 0.2),
    ]
    return r


def write(path, data):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(data, indent=2) + "\n", encoding="utf-8")


def slice_textures():
    sheets = {"item": Image.open(GFX / "item.png").convert("RGBA"),
              "material": Image.open(GFX / "material.png").convert("RGBA")}
    for item_id, sheet, cell, *_ in ITEMS:
        im = sheets[sheet]
        col, row = cell % 16, cell // 16
        path = ASSETS / "textures/item" / f"{item_id}.png"
        path.parent.mkdir(parents=True, exist_ok=True)
        if not path.exists():  # our own art (gen_art.py): never overwrite it with the original
            im.crop((col * 16, row * 16, col * 16 + 16, row * 16 + 16)).save(path)


def write_items():
    for item_id, _, _, _, template, stack, durability, tool in ITEMS:
        data = {"template": template, "max_stack_size": stack, "rarity": "common"}
        if durability is not None:
            data["components"] = {"minecraft:max_damage": durability}
        write(DATA / NS / "horizon/item" / f"{item_id}.json", data)
        write(ASSETS / "items" / f"{item_id}.json", {
            "model": {"type": "minecraft:model", "model": f"{NS}:item/{item_id}"}})
        parent = "minecraft:item/handheld" if tool else "minecraft:item/generated"
        write(ASSETS / "models/item" / f"{item_id}.json", {
            "parent": parent, "textures": {"layer0": f"{NS}:item/{item_id}"}})


def write_lang():
    names = {f"block.{NS}.{b}": n for b, n in BLOCK_NAMES.items()}
    names |= {f"item.{NS}.{i[0]}": i[3] for i in ITEMS}
    names[f"itemGroup.{NS}.{NS}"] = "Applied Energistics"
    write(ASSETS / "lang/en_us.json", dict(sorted(names.items())))


def write_tab():
    blocks = [f"{NS}:{b}" for b in BLOCK_ORDER]
    cells = [f"{NS}:{c}" for c in CELLS]
    rest = [f"{NS}:{i}" for i in ITEM_IDS if i not in CELLS]
    write(DATA / NS / "horizon/creative_tab" / f"{NS}.json", {
        "title": f"itemGroup.{NS}.{NS}", "icon": f"{NS}:controller", "items": blocks + cells + rest})


def write_tags_and_worldgen():
    tags = {
        "c/tags/item/ores/certus_quartz": [f"{NS}:quartz_ore"],
        "c/tags/block/ores/certus_quartz": [f"{NS}:quartz_ore"],
        "c/tags/item/gems/certus_quartz": [f"{NS}:quartz_crystal"],
        "c/tags/item/dusts/certus_quartz": [f"{NS}:quartz_dust"],
        "c/tags/item/dusts/iron": [f"{NS}:iron_dust"],
        "c/tags/item/dusts/gold": [f"{NS}:gold_dust"],
        "c/tags/item/dusts/wheat": [f"{NS}:flour"],
        "minecraft/tags/block/mineable/pickaxe": [
            f"{NS}:{b}" for b in ["quartz_ore", "quartz_grindstone"]
            + [b for b in BLOCK_ORDER if b not in CABLES and b not in ("quartz_ore", "quartz_grindstone")]],
    }
    for name, values in tags.items():
        write(DATA / f"{name}.json", {"values": values})
    write(DATA / NS / "worldgen/feature/ore_quartz.json", {
        "type": "minecraft:ore", "size": 4, "discard_chance_on_air_exposure": 0.0,
        "targets": [{"target": {"predicate_type": "minecraft:tag_match", "tag": "minecraft:stone_ore_replaceables"},
                     "state": f"{NS}:quartz_ore"}],
    })
    write(DATA / NS / "worldgen/placed_feature/ore_quartz.json", {
        "feature": f"{NS}:ore_quartz",
        "placement": [
            {"type": "minecraft:count", "count": 8},
            {"type": "minecraft:in_square"},
            {"type": "minecraft:height_range", "height": {
                "type": "minecraft:trapezoid", "min_inclusive": {"absolute": 12},
                "max_inclusive": {"absolute": 72}}},
            {"type": "minecraft:biome"},
        ],
    })
    write(DATA / NS / "neoforge/biome_modifier/ores.json", {
        "type": "neoforge:add_features", "biomes": "#minecraft:is_overworld",
        "features": [f"{NS}:ore_quartz"], "step": "underground_ores",
    })


def write_manifests():
    (CONTENT / "horizon-mod.toml").write_text(
        "# Horizon Content Mod Manifest (API 0.2)\n\n"
        'id = "applied_energistics"\nname = "Applied Energistics"\nversion = "0.1.0"\n'
        'description = "Applied Energistics ME storage, cables, network and crafting, as in rv9-i for 1.4.7."\n'
        'authors = ["Rekkit Contributors"]\napi = "0.2"\nside = "both"\ncapabilities = ["registries"]\n',
        encoding="utf-8")
    (MOD / "horizon-registry.toml").write_text(
        "# Horizon Mod Registry Page Metadata (docs/api/mod-index.md)\n"
        "# Used by horizon-rust/horizon-mods CI when indexing GitHub releases.\n\n"
        'name = "Applied Energistics"\n'
        'summary = "ME storage, cables and an autocrafting network, as in Applied Energistics rv9-i for 1.4.7."\n'
        'description = """\n# Applied Energistics\n\n'
        'Based on [Applied Energistics](https://github.com/AppliedEnergistics/Applied-Energistics-2) by AlgorithmX2.\n"""\n'
        'authors = ["Rekkit Contributors"]\nlicense = "MIT"\n', encoding="utf-8")


def check(recipe_list):
    """Every id used in recipes, the tab and the tags must appear in design.md."""
    design = DESIGN.read_text(encoding="utf-8")
    used = set(BLOCK_ORDER) | set(ITEM_IDS) | {"crank_top"}
    for _, rec in recipe_list:
        for v in json.dumps(rec).split('"'):
            if v.startswith(f"{NS}:"):
                used.add(v[len(NS) + 1:])
    for name in sorted(used):
        if not re.search(rf"\b{re.escape(name)}\b", design):
            print("NOT IN design.md:", name)
    for item_id, *_ in ITEMS:
        for p in [DATA / NS / "horizon/item" / f"{item_id}.json", ASSETS / "items" / f"{item_id}.json",
                  ASSETS / "models/item" / f"{item_id}.json", ASSETS / "textures/item" / f"{item_id}.png"]:
            if not p.exists():
                print("MISSING", p)
    lang = json.loads((ASSETS / "lang/en_us.json").read_text(encoding="utf-8"))
    for b in BLOCK_ORDER + ["crank_top"]:
        if f"block.{NS}.{b}" not in lang:
            print("NO LANG block", b)
    for item_id, *_ in ITEMS:
        if f"item.{NS}.{item_id}" not in lang:
            print("NO LANG item", item_id)


def main():
    slice_textures()
    write_items()
    write_lang()
    write_tab()
    write_tags_and_worldgen()
    write_manifests()
    recipe_list = recipes()
    for name, rec in recipe_list:
        write(DATA / NS / "recipe" / f"{name}.json", rec)
    check(recipe_list)
    print("recipes", len(recipe_list), "items", len(ITEMS), "blocks", len(BLOCK_ORDER))


main()
