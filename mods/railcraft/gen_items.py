#!/usr/bin/env python3
"""Write railcraft's item content: item files, textures, models, lang, creative tab, recipes, tags,
world generation for the two ores, and src/machine_recipes.json (machine recipes, not vanilla).

Ids and names come from names.py. Icons: railcraft.png and containers.png cell index = row*16+column,
from the Java `c(n)` calls. Blocks, blockstates and track generation are written elsewhere.

    python gen_items.py
"""
import json
import sys
from pathlib import Path

from PIL import Image

MOD = Path(__file__).resolve().parent
ROOT = MOD.parents[1]
sys.path.insert(0, str(MOD))
from names import BLOCKS, ITEMS, KEY  # noqa: E402
from gen_fluids import FLUID_NAMES  # noqa: E402

NS = "railcraft"
CONTENT = MOD / "content"
DATA = CONTENT / "data"
ASSETS = CONTENT / "assets" / NS
TEX = ROOT / "assets/extracted/railcraft/railcraft/client/textures"
SHEETS = {"rc": Image.open(TEX / "railcraft.png").convert("RGBA"),
          "ct": Image.open(TEX / "containers.png").convert("RGBA")}

# Everything we define, for ref(): every block id, item id and machine id from names.py.
OURS = set(BLOCKS) | set(ITEMS) | set(KEY.values())
PROBLEMS = []

# Vanilla shorthand used in the recipe tables below. Tags are written as "#c:..." or "#minecraft:...".
V = {
    "sand": "minecraft:sand", "brick": "minecraft:brick", "furnace": "minecraft:furnace",
    "soul_sand": "minecraft:soul_sand", "nether_brick": "minecraft:nether_bricks",
    "magma_cream": "minecraft:magma_cream", "piston": "minecraft:piston", "iron_block": "minecraft:iron_block",
    "stone": "minecraft:stone", "obsidian": "minecraft:obsidian", "diamond": "minecraft:diamond",
    "gold_ingot": "minecraft:gold_ingot", "ender_pearl": "minecraft:ender_pearl", "emerald": "minecraft:emerald",
    "golden_carrot": "minecraft:golden_carrot", "glass": "minecraft:glass", "glass_pane": "minecraft:glass_pane",
    "lever": "minecraft:lever", "iron_bars": "minecraft:iron_bars", "gold_nugget": "minecraft:gold_nugget",
    "bucket": "minecraft:bucket", "fire_charge": "minecraft:fire_charge", "redstone": "minecraft:redstone",
    "dispenser": "minecraft:dispenser", "stone_pressure_plate": "minecraft:stone_pressure_plate",
    "diamond_block": "minecraft:diamond_block", "leather": "minecraft:leather", "compass": "minecraft:compass",
    "stone_button": "minecraft:stone_button", "redstone_torch": "minecraft:redstone_torch",
    "glowstone_dust": "minecraft:glowstone_dust", "tnt": "minecraft:tnt", "crafting_table": "minecraft:crafting_table",
    "pumpkin": "minecraft:pumpkin", "gunpowder": "minecraft:gunpowder", "repeater": "minecraft:repeater",
    "slime_ball": "minecraft:slime_ball", "redstone_lamp": "minecraft:redstone_lamp",
    "blaze_rod": "minecraft:blaze_rod", "blaze_powder": "minecraft:blaze_powder",
    "diamond_pickaxe": "minecraft:diamond_pickaxe", "diamond_shovel": "minecraft:diamond_shovel",
    "minecart": "minecraft:minecart", "chest_minecart": "minecraft:chest_minecart",
    "furnace_minecart": "minecraft:furnace_minecart", "stick": "minecraft:stick", "flint": "minecraft:flint",
    "flint_and_steel": "minecraft:flint_and_steel", "snow_block": "minecraft:snow_block", "ice": "minecraft:ice",
    "snowball": "minecraft:snowball", "cobblestone": "minecraft:cobblestone",
    "mossy_cobblestone": "minecraft:mossy_cobblestone", "gravel": "minecraft:gravel",
    "stone_bricks": "minecraft:stone_bricks", "stone_slab": "minecraft:stone_slab", "oak_log": "minecraft:oak_log",
    "spruce_log": "minecraft:spruce_log", "chest": "minecraft:chest", "coal": "minecraft:coal",
    "charcoal": "minecraft:charcoal", "oak_fence_gate": "minecraft:oak_fence_gate", "rail": "minecraft:rail",
    "powered_rail": "minecraft:powered_rail", "detector_rail": "minecraft:detector_rail",
    "iron_ingot": "minecraft:iron_ingot", "iron_helmet": "minecraft:iron_helmet", "iron_chestplate": "minecraft:iron_chestplate",
    "iron_leggings": "minecraft:iron_leggings", "iron_boots": "minecraft:iron_boots",
    "iron_sword": "minecraft:iron_sword", "iron_shovel": "minecraft:iron_shovel",
    "iron_pickaxe": "minecraft:iron_pickaxe", "iron_hoe": "minecraft:iron_hoe", "clay_ball": "minecraft:clay_ball",
    "bone_meal": "minecraft:bone_meal", "bone": "minecraft:bone", "vine": "minecraft:vine",
    "sandstone": "minecraft:sandstone", "nether_brick_fence": "minecraft:nether_brick_fence",
    "glowstone": "minecraft:glowstone", "bricks": "minecraft:bricks", "cobblestone_slab": "minecraft:cobblestone_slab",
    "snow": "minecraft:snow", "white_wool": "minecraft:white_wool", "light_blue_wool": "minecraft:light_blue_wool",
    "red_wool": "minecraft:red_wool", "green_wool": "minecraft:green_wool", "yellow_wool": "minecraft:yellow_wool",
    "mossy_stone_bricks": "minecraft:mossy_stone_bricks", "cracked_stone_bricks": "minecraft:cracked_stone_bricks",
    "chiseled_stone_bricks": "minecraft:chiseled_stone_bricks", "nether_bricks": "minecraft:nether_bricks",
    "chiseled_sandstone": "minecraft:chiseled_sandstone", "smooth_sandstone": "minecraft:smooth_sandstone",
    "nether_brick_stairs": "minecraft:nether_brick_stairs", "brick_stairs": "minecraft:brick_stairs",
    "cobblestone_stairs": "minecraft:cobblestone_stairs", "stone_brick_stairs": "minecraft:stone_brick_stairs",
    "minecart_out": "minecraft:minecart", "vanilla_rail": "minecraft:rail",
    "reinforced_railbed": "railcraft:stone_railbed",  # reinforcedRailbed, the non-old-recipes value (section 8)
    "brick_wall": "minecraft:brick_wall", "nether_brick_wall": "minecraft:nether_brick_wall",
    "iron_nugget": "minecraft:iron_nugget",
}


def ref(name):
    """A recipe ingredient or output: a vanilla shorthand, a tag, a full id, or one of ours."""
    if name.startswith("#") or ":" in name:
        return name
    if name in V:
        return V[name]
    if name in OURS:
        return f"{NS}:{name}"
    PROBLEMS.append(f"unknown id in recipe: {name}")
    return f"{NS}:{name}"


def out_id(name):
    return ref(name)


def S(result, rows, n=1, file=None, **keys):
    """Shaped crafting. `_` in a row is an empty slot."""
    return (file or result, {
        "type": "minecraft:crafting_shaped", "category": "misc",
        "pattern": [r.replace("_", " ") for r in rows.split("/")],
        "key": {k: ref(v) for k, v in keys.items()},
        "result": {"id": out_id(result), "count": n},
    })


def Sl(result, ings, n=1, file=None):
    """Shapeless crafting."""
    return (file or result, {
        "type": "minecraft:crafting_shapeless", "category": "misc",
        "ingredients": [ref(i) for i in ings],
        "result": {"id": out_id(result), "count": n},
    })


# Section 1 (shaped), 2 (shapeless), 8 (tracks). Every subblock and module is assumed on.
RECIPES = [
    # 1.1 machines and multiblocks
    S("coke_oven", "MBM/BMB/MBM", 1, M="sand", B="brick"),
    S("steam_oven", "SSS/SFS/SSS", 4, S="steel_plate", F="furnace"),
    S("blast_furnace", "MBM/BPB/MBM", 4, M="soul_sand", B="nether_brick", P="magma_cream"),
    S("rock_crusher", "PDP/DSD/PDP", 4, P="piston", D="diamond", S="#c:storage_blocks/steel"),
    S("infernal_brick", "MB/BM", 2, M="soul_sand", B="nether_brick"),
    S("sandy_brick", "BM/MB", 1, B="brick", M="sand"),
    S("concrete_block", "SIS/ISI/SIS", 8, I="rebar", S="stone"),
    S("concrete_block", "_S_/SIS/_S_", 4, file="concrete_block_iron", I="iron_ingot", S="stone"),
    S("steel_block", "III/III/III", 1, I="#c:ingots/steel"),
    S("world_anchor", "gog/dpd/gog", 1, g="gold_ingot", d="diamond", p="ender_pearl", o="obsidian"),
    S("personal_anchor", "gog/dpd/gog", 1, g="gold_ingot", d="emerald", p="ender_pearl", o="obsidian"),
    S("anchor_sentinel", "_p_/_o_/ogo", 1, g="gold_ingot", p="ender_pearl", o="obsidian"),
    S("feed_station", "PCP/CSC/PCP", 1, P="#minecraft:planks", C="golden_carrot", S="steel_plate"),
    S("tank_iron_wall", "PP/PP", 4, P="iron_plate"),
    S("tank_iron_gauge", "GPG/PGP/GPG", 4, P="iron_plate", G="glass_pane"),
    S("tank_iron_valve", "GPG/PLP/GPG", 4, P="iron_plate", L="lever", G="iron_bars"),
    S("tank_water", "WWW/ISI/WWW", 6, W="#minecraft:planks", I="iron_ingot", S="slime_ball"),
    S("engine_steam_hobby", "NNN/_C_/GPG", 1, N="gold_nugget", C="glass", P="piston", G="gold_plate_gear"),
    S("engine_steam_low", "III/_C_/GPG", 1, I="iron_plate", C="glass", P="piston", G="iron_gear"),
    S("engine_steam_high", "III/_C_/GPG", 1, I="steel_plate", C="glass", P="piston", G="steel_gear"),
    S("boiler_firebox_solid", "BBB/BCB/BFB", 1, B="brick", C="fire_charge", F="furnace"),
    S("boiler_firebox_liquid", "PBP/GCG/PFP", 1, P="steel_plate", B="bucket", G="iron_bars", C="fire_charge",
      F="furnace"),
    S("boiler_tank_pressure_low", "P/P", 1, P="iron_plate"),
    S("boiler_tank_pressure_high", "P/P", 1, P="steel_plate"),
    S("turbine", "BPB/P_P/BPB", 3, P="steel_plate", B="#c:storage_blocks/steel"),
    S("loader_item", "L/D", 1, L="dispenser", D="detector_item"),
    S("loader_item_advanced", "IRI/RLR/ISI", 1, I="#c:ingots/steel", R="redstone", S="steel_shovel",
      L="loader_item"),
    S("unloader_item", "D/L", 1, D="detector_item", L="dispenser"),
    S("unloader_item_advanced", "IRI/RLR/ISI", 1, I="#c:ingots/steel", R="redstone", S="steel_shovel",
      L="unloader_item"),
    S("loader_liquid", "GLG/G_G/GDG", 1, G="glass", L="dispenser", D="detector_tank"),
    S("unloader_liquid", "GDG/G_G/GLG", 1, G="glass", L="dispenser", D="detector_tank"),
    S("dispenser_cart", "ML", 1, M="minecart", L="dispenser"),
    S("dispenser_train", "rcr/cdc/rcr", 1, c="crowbar", d="dispenser_cart", r="redstone"),
    S("steam_locomotive", "TTF/TTF/BMM", 1, T="boiler_tank_pressure_high", F="boiler_firebox_solid",
      B="iron_bars", M="minecart"),
    S("track_relayer_cart", "YLY/RSR/DMD", 1, Y="#c:dyes/yellow", L="redstone_lamp", R="blaze_rod",
      D="diamond_pickaxe", S="#c:storage_blocks/steel", M="minecart"),
    S("undercutter_cart", "YLY/RSR/DMD", 1, Y="#c:dyes/yellow", L="redstone_lamp", R="piston",
      D="diamond_shovel", S="#c:storage_blocks/steel", M="minecart"),
    S("tunnel_bore", "ICI/FCF/_S_", 1, I="#c:storage_blocks/steel", C="minecart", F="furnace",
      S="chest_minecart"),
    S("steel_bore_head", "III/IDI/III", 1, I="#c:ingots/steel", D="#c:storage_blocks/steel"),
    S("iron_bore_head", "III/IDI/III", 1, I="#c:ingots/steel", D="iron_block"),
    S("diamond_bore_head", "III/IDI/III", 1, I="#c:ingots/steel", D="diamond_block"),
    S("anchor_cart", "A/M", 1, A="world_anchor", M="minecart"),
    S("personal_anchor_cart", "A/M", 1, A="personal_anchor", M="minecart"),
    S("tank_cart", "T/M", 1, T="tank_iron_gauge", M="minecart"),
    S("tank_cart", "GGG/GMG/GGG", 1, file="tank_cart_glass", G="glass", M="minecart"),
    S("work_cart", "B/M", 1, B="crafting_table", M="minecart"),
    # 1.2 detectors
    S("detector_item", "XXX/XPX/XXX", 1, X="#minecraft:planks", P="stone_pressure_plate"),
    S("detector_any", "XXX/XPX/XXX", 1, X="stone", P="stone_pressure_plate"),
    S("detector_empty", "XXX/XPX/XXX", 1, X="stone_bricks", P="stone_pressure_plate"),
    S("detector_mob", "XXX/XPX/XXX", 1, X="mossy_stone_bricks", P="stone_pressure_plate"),
    S("detector_mob", "XXX/XPX/XXX", 1, file="detector_mob_cobble", X="mossy_cobblestone",
      P="stone_pressure_plate"),
    S("detector_powered", "XXX/XPX/XXX", 1, X="cobblestone", P="stone_pressure_plate"),
    S("detector_player", "XXX/XPX/XXX", 1, X="stone_slab", P="stone_pressure_plate"),
    S("detector_explosive", "XXX/XPX/XXX", 1, X="#minecraft:wooden_slabs", P="stone_pressure_plate"),
    S("detector_animal", "XXX/XPX/XXX", 1, X="oak_log", P="stone_pressure_plate"),
    S("detector_age", "XXX/XPX/XXX", 1, X="spruce_log", P="stone_pressure_plate"),
    S("detector_advanced", "XXX/XPX/XXX", 1, X="#c:ingots/steel", P="stone_pressure_plate"),
    S("detector_tank", "XXX/XPX/XXX", 1, X="brick", P="stone_pressure_plate"),
    S("detector_sheep", "XXX/XPX/XXX", 1, X="white_wool", P="stone_pressure_plate"),
    S("detector_villager", "XXX/XPX/XXX", 1, X="leather", P="stone_pressure_plate"),
    S("detector_locomotive", "XXX/XPX/XXX", 1, X="infernal_brick", P="stone_pressure_plate"),
    S("detector_train", "XXX/XPX/XXX", 1, X="nether_brick", P="stone_pressure_plate"),
    # 1.3 signals
    S("block_signal", "LCI/_BI/___", 1, L="signal_lamp", C="signal_circuit", I="iron_ingot", B="#c:dyes/black"),
    S("block_signal_dual", "LCI/_BI/LRI", 1, L="signal_lamp", C="signal_circuit", R="receiver_circuit",
      I="iron_ingot", B="#c:dyes/black"),
    S("signal_distant", "LCI/_BI/___", 1, L="signal_lamp", C="receiver_circuit", I="iron_ingot",
      B="#c:dyes/black"),
    S("signal_distant_dual", "LRI/_BI/LRI", 1, L="signal_lamp", R="receiver_circuit", I="iron_ingot",
      B="#c:dyes/black"),
    S("switch_lever", "RBW/PLI", 1, R="#c:dyes/red", B="#c:dyes/black", W="#c:dyes/white", P="piston",
      L="lever", I="iron_ingot"),
    S("switch_lever", "RBW/ILP", 1, file="switch_lever_alt", R="#c:dyes/red", B="#c:dyes/black",
      W="#c:dyes/white", P="piston", L="lever", I="iron_ingot"),
    S("switch_motor", "RBW/PCI", 1, R="#c:dyes/red", B="#c:dyes/black", W="#c:dyes/white", P="piston",
      C="receiver_circuit", I="iron_ingot"),
    S("switch_motor", "RBW/ICP", 1, file="switch_motor_alt", R="#c:dyes/red", B="#c:dyes/black",
      W="#c:dyes/white", P="piston", C="receiver_circuit", I="iron_ingot"),
    S("signal_box_receiver", "ICI/IRI", 1, I="iron_ingot", R="redstone", C="receiver_circuit"),
    S("signal_box_controller", "ICI/IRI", 1, I="iron_ingot", R="redstone", C="controller_circuit"),
    S("signal_box_capacitor", "ICI/IRI", 1, I="iron_ingot", R="redstone", C="repeater"),
    S("signal_box_block_relay", "ICI/IRI", 1, I="iron_ingot", R="redstone", C="signal_circuit"),
    # 1.4 posts
    S("stone_post", "SIS/SIS/SIS", 8, I="rebar", S="stone"),
    # 1.5 walls
    S("infernal_wall", "SSS/SSS", 6, S="infernal_brick"),
    S("sandy_wall", "SSS/SSS", 6, S="sandy_brick"),
    S("concrete_wall", "SSS/SSS", 6, S="concrete_block"),
    S("snow_wall", "SSS/SSS", 6, S="snow_block"),
    S("ice_wall", "SSS/SSS", 6, S="ice"),
    S("stone_brick_mossy_wall", "SSS/SSS", 6, S="mossy_stone_bricks"),
    S("stone_brick_cracked_wall", "SSS/SSS", 6, S="cracked_stone_bricks"),
    S("stone_brick_chiseled_wall", "SSS/SSS", 6, S="chiseled_stone_bricks"),
    S("nether_brick_wall", "S_S/SSS", 5, S="nether_bricks"),
    S("sandstone_chiseled_wall", "SSS/SSS", 6, S="chiseled_sandstone"),
    S("sandstone_smooth_wall", "SSS/SSS", 6, S="smooth_sandstone"),
    S("obsidian_wall", "SSS/SSS", 6, S="obsidian"),
    # 1.6 circuits (wool colour: controller red, receiver green, signal yellow)
    S("controller_circuit", " #S/BGR/SRL", 1, **{"#": "repeater", "S": "red_wool", "B": "slime_ball",
                                                   "G": "gold_ingot", "R": "redstone", "L": "#c:dyes/blue"}),
    S("receiver_circuit", " #S/BGR/SRL", 1, **{"#": "repeater", "S": "green_wool", "B": "slime_ball",
                                                 "G": "gold_ingot", "R": "redstone", "L": "#c:dyes/blue"}),
    S("signal_circuit", " #S/BGR/SRL", 1, **{"#": "repeater", "S": "yellow_wool", "B": "slime_ball",
                                               "G": "gold_ingot", "R": "redstone", "L": "#c:dyes/blue"}),
    # 1.7 parts and tools
    S("signal_lamp", "PG_/PYT/PRS", 1, P="glass_pane", G="#c:dyes/lime", Y="#c:dyes/yellow", T="glowstone_dust",
      R="#c:dyes/red", S="redstone"),
    S("turbine_blade", "I/I/I", 1, I="#c:ingots/steel"),
    S("turbine_disk", "BBB/BAB/BBB", 1, A="#c:storage_blocks/steel", B="turbine_blade"),
    S("turbine_rotor", "DDD", 1, D="turbine_disk"),
    S("stone_tie", "_O_/###", 1, O="rebar", **{"#": "stone_slab"}),
    S("wooden_tie", "_O_/###", 1, file="wooden_tie_bucket", O="creosote_bucket", **{"#": "#minecraft:wooden_slabs"}),
    S("wooden_tie", "_O_/###", 1, file="wooden_tie_bottle", O="creosote_bottle", **{"#": "#minecraft:wooden_slabs"}),
    S("crowbar", "_RI/RIR/IR_", 1, R="#c:dyes/red", I="iron_ingot"),
    S("overalls", "III/I_I/I_I", 1, I="light_blue_wool"),
    S("steel_sword", "_I_/_I_/_S_", 1, I="#c:ingots/steel", S="stick"),
    S("steel_shovel", "_I_/_S_/_S_", 1, I="#c:ingots/steel", S="stick"),
    S("steel_pickaxe", "III/_S_/_S_", 1, I="#c:ingots/steel", S="stick"),
    S("steel_axe", "II_/IS_/_S_", 1, I="#c:ingots/steel", S="stick"),
    S("steel_hoe", "II_/_S_/_S_", 1, I="#c:ingots/steel", S="stick"),
    S("steel_helmet", "III/I_I", 1, I="#c:ingots/steel"),
    S("steel_chestplate", "I_I/III/III", 1, I="#c:ingots/steel"),
    S("steel_leggings", "III/I_I/I_I", 1, I="#c:ingots/steel"),
    S("steel_boots", "I_I/I_I", 1, I="#c:ingots/steel"),
    S("goggles", "GCG/I_I/LLL", 1, G="glass", C="receiver_circuit", I="#c:ingots/steel", L="leather"),
    S("magnifying_glass", "_G/S_", 1, G="glass", S="stick"),
    S("whistle_tuner", "N_N/NNN/_N_", 1, N="#c:nuggets/steel"),
    S("signal_tuner", "_T_/BRB/___", 1, T="redstone_torch", B="stone_button", R="receiver_circuit"),
    S("signal_surveyor", "_C_/BGB/_R_", 1, C="compass", G="glass_pane", B="stone_button", R="redstone"),
    # 1.8 nuggets and gears (BuildRust's stone gear is replaced by cobblestone: the notes have no
    # stone-gear-free recipe for these, so the gear shape uses cobblestone here)
    S("iron_gear", "_I_/ISI/_I_", 1, I="iron_ingot", S="cobblestone"),
    S("steel_gear", "_I_/ISI/_I_", 1, I="#c:ingots/steel", S="cobblestone"),
    S("gold_plate_gear", "_G_/GSG/_G_", 1, G="gold_nugget", S="cobblestone"),
    S("iron_ingot", "NNN/NNN/NNN", 1, file="iron_ingot_from_nuggets", N="#c:nuggets/iron"),
    S("steel_ingot", "NNN/NNN/NNN", 1, file="steel_ingot_from_nuggets", N="#c:nuggets/steel"),
    # 1.10 track blocks and vanilla-track recipes
    S("elevator_track", "IRI/ISI/IRI", 8, I="advanced_rail", S="standard_rail", R="redstone"),
    S("rail", "I_I/I#I/I_I", 32, I="standard_rail", **{"#": "wooden_railbed"}),
    S("powered_rail", "I_I/I#I/IrI", 16, I="advanced_rail", **{"#": "wooden_railbed", "r": "redstone"}),
    S("detector_rail", "IsI/I#I/IrI", 16, I="standard_rail", **{"#": "stone_pressure_plate", "r": "redstone",
                                                                "s": "wooden_railbed"}),
    # section 2, shapeless
    Sl("iron_nugget", ["iron_ingot"], 9),
    Sl("steel_nugget", ["#c:ingots/steel"], 9),
    Sl("standard_rail", ["rail"] * 8),
    Sl("minecart", ["chest_minecart"], 1, file="minecart_from_chest"),
    Sl("minecart", ["furnace_minecart"], 1, file="minecart_from_furnace"),
    Sl("minecart", ["anchor_cart"], 1, file="minecart_from_anchor_cart"),
    Sl("minecart", ["personal_anchor_cart"], 1, file="minecart_from_personal_anchor_cart"),
    Sl("minecart", ["work_cart"], 1, file="minecart_from_work_cart"),
    Sl("minecart", ["tank_cart"], 1, file="minecart_from_tank_cart"),
    Sl("wooden_post", ["wooden_tie"], 4),
    Sl("gunpowder", ["#c:dusts/saltpeter", "#c:dusts/saltpeter", "#c:dusts/sulfur", "#c:dusts/charcoal"], 2),
    Sl("steel_ingot", ["steel_block"], 9, file="steel_ingot_from_block"),
    Sl("steel_block", ["#c:ingots/steel"] * 9, 1, file="steel_block_from_ingots"),
    # section 8, tracks (count from the notes; 'd' is a wooden or stone railbed as named)
    S("boarding_track", "IrI/IbI/IsI", 16, I="advanced_rail", r="redstone", b="stone_pressure_plate",
      s="wooden_railbed"),
    S("boarding_train_track", "IrI/IbI/IsI", 16, I="advanced_rail", r="repeater", b="stone_pressure_plate",
      s="wooden_railbed"),
    S("oneway_track", "IbI/IsI/IpI", 16, I="standard_rail", b="stone_pressure_plate", s="wooden_railbed",
      p="piston"),
    S("control_track", "IrI/GsG/IrI", 32, I="standard_rail", G="advanced_rail", s="wooden_railbed",
      r="redstone"),
    S("holding_track", "IsI/IbI/IrI", 16, I="advanced_rail", s="wooden_railbed", b="stone_pressure_plate",
      r="redstone"),
    S("holding_train_track", "IsI/IbI/IrI", 16, I="advanced_rail", s="wooden_railbed",
      b="stone_pressure_plate", r="repeater"),
    S("lockdown_track", "IbI/IrI/IsI", 16, I="advanced_rail", b="stone_pressure_plate", r="redstone",
      s="wooden_railbed"),
    S("lockdown_train_track", "IbI/IrI/IsI", 16, I="advanced_rail", b="stone_pressure_plate", r="repeater",
      s="wooden_railbed"),
    S("speed_track", "I_I/IsI/I_I", 32, I="speed_rail", s="stone_railbed"),
    S("speed_boost_track", "IrI/IsI/IrI", 16, I="speed_rail", s="stone_railbed", r="redstone"),
    S("speed_transition_track", "IrI/IrI/IsI", 16, I="speed_rail", r="redstone", s="stone_railbed"),
    S("speed_transition_track", "IsI/IrI/IrI", 16, file="speed_transition_track_alt", I="speed_rail",
      r="redstone", s="stone_railbed"),
    S("speed_switch_track", "IsI/III/III", 16, I="speed_rail", s="stone_railbed"),
    S("launcher_track", "IsI/BPB/IsI", 2, I="reinforced_rail", s="stone_railbed", B="#c:storage_blocks/steel",
      P="piston"),
    S("priming_track", "IpI/IsI/IfI", 16, I="reinforced_rail", s="stone_railbed", p="stone_pressure_plate",
      f="flint_and_steel"),
    S("junction_track", "III/I#I/III", 16, I="standard_rail", **{"#": "wooden_railbed"}),
    S("slow_track", "I_I/I#I/I_I", 32, I="wooden_rail", **{"#": "wooden_railbed"}),
    S("slow_boost_track", "I_I/G#G/IrI", 16, I="wooden_rail", G="gold_ingot", **{"#": "wooden_railbed"},
      r="redstone"),
    S("slow_switch_track", "I#I/III/III", 16, I="wooden_rail", **{"#": "wooden_railbed"}),
    S("slow_junction_track", "III/I#I/III", 16, I="wooden_rail", **{"#": "wooden_railbed"}),
    S("switch_track", "I#I/III/III", 16, I="standard_rail", **{"#": "wooden_railbed"}),
    S("wye_track", "III/II#/III", 16, I="standard_rail", **{"#": "wooden_railbed"}),
    S("slow_wye_track", "III/II#/III", 16, I="wooden_rail", **{"#": "wooden_railbed"}),
    S("reinforced_wye_track", "III/II#/III", 16, I="reinforced_rail", **{"#": "stone_railbed"}),
    S("speed_wye_track", "III/II#/III", 16, I="speed_rail", **{"#": "stone_railbed"}),
    S("disembarking_track", "IpI/I#I/IrI", 16, I="advanced_rail", **{"#": "wooden_railbed"}, r="redstone",
      p="stone_pressure_plate"),
    S("embarking_track", "IpI/I#I/IpI", 16, I="advanced_rail", **{"#": "wooden_railbed"}, p="ender_pearl"),
    S("suspended_track", "ItI/ItI/ItI", 16, I="standard_rail", t="wooden_tie"),
    S("disposal_track", "ItI/IPI/ItI", 16, I="standard_rail", P="steel_plate", t="wooden_tie"),
    S("buffer_stop_track", "I_I/I#I/IbI", 16, I="standard_rail", **{"#": "wooden_railbed"}, b="iron_block"),
    S("detector_direction_track", "IrI/I#I/IsI", 16, I="standard_rail", **{"#": "wooden_railbed"},
      r="redstone", s="stone_pressure_plate"),
    S("gated_track", "IgI/I#I/IgI", 8, I="standard_rail", **{"#": "wooden_railbed"}, g="oak_fence_gate"),
    S("gated_oneway_track", "IgI/G#G/IgI", 8, I="standard_rail", G="advanced_rail", **{"#": "wooden_railbed"},
      g="oak_fence_gate"),
    S("coupler_track", "I_I/I#I/IcI", 16, I="advanced_rail", **{"#": "wooden_railbed"}, c="crowbar"),
    S("decoupler_track", "IcI/I#I/I_I", 16, I="advanced_rail", **{"#": "wooden_railbed"}, c="crowbar"),
    S("whistle_track", "IyI/I#I/IbI", 16, I="standard_rail", **{"#": "wooden_railbed"}, y="#c:dyes/yellow",
      b="#c:dyes/black"),
    S("locomotive_track", "IlI/I#I/IlI", 16, I="standard_rail", **{"#": "wooden_railbed"}, l="signal_lamp"),
    S("limiter_track", "IlI/I#I/IlI", 16, I="standard_rail", **{"#": "wooden_railbed"}, l="repeater"),
    S("reinforced_track", "I_I/I#I/I_I", 32, I="reinforced_rail", **{"#": "reinforced_railbed"}),
    S("reinforced_boost_track", "I_I/I#I/IrI", 16, I="reinforced_rail", **{"#": "reinforced_railbed"},
      r="redstone"),
    S("reinforced_junction_track", "III/I#I/III", 16, I="reinforced_rail", **{"#": "reinforced_railbed"}),
    S("reinforced_switch_track", "I#I/III/III", 16, I="reinforced_rail", **{"#": "reinforced_railbed"}),
]



# The empty container a creosote container leaves behind when a recipe uses it (the original's container remainder).
REMAINDER = {"creosote_bucket": "minecraft:bucket", "creosote_bottle": "minecraft:glass_bottle"}

# Coal coke burn time: common/items/FuelHandler#getBurnTime (registered in ModuleCore:201). Charcoal is vanilla 1600.
COKE_BURN = 6400

# Item spec: sheet, cell, template, stack, durability, handheld, equippable (slot, asset) or None.
SPEC = {
    "goggles": ("rc", 10, "minecraft:leather_helmet", 1, 220, False, ("head", "railcraft:goggles")),
    "overalls": ("rc", 11, "minecraft:leather_leggings", 1, 75, False, ("legs", "railcraft:overalls")),
    "steel_helmet": ("rc", 80, "minecraft:iron_helmet", 1, 275, False, ("head", "railcraft:steel")),
    "steel_chestplate": ("rc", 96, "minecraft:iron_chestplate", 1, 400, False, ("chest", "railcraft:steel")),
    "steel_leggings": ("rc", 112, "minecraft:iron_leggings", 1, 375, False, ("legs", "railcraft:steel")),
    "steel_boots": ("rc", 128, "minecraft:iron_boots", 1, 325, False, ("feet", "railcraft:steel")),
    "anchor_cart": ("rc", 197, "minecraft:minecart", 1, None, False, None),
    "personal_anchor_cart": ("rc", 203, "minecraft:minecart", 1, None, False, None),
    "batbox_cart": ("rc", 198, "minecraft:minecart", 1, None, False, None),
    "mfe_cart": ("rc", 199, "minecraft:minecart", 1, None, False, None),
    "mfsu_cart": ("rc", 200, "minecraft:minecart", 1, None, False, None),
    "gift_cart": ("rc", 202, "minecraft:minecart", 1, None, False, None),
    "pumpkin_cart": ("rc", 201, "minecraft:minecart", 1, None, False, None),
    "tank_cart": ("rc", 192, "minecraft:minecart", 1, None, False, None),
    "track_relayer_cart": ("rc", 195, "minecraft:minecart", 1, None, False, None),
    "undercutter_cart": ("rc", 194, "minecraft:minecart", 1, None, False, None),
    "work_cart": ("rc", 196, "minecraft:minecart", 1, None, False, None),
    # locomotive icon: EnumCart gives 0, which is the sword cell; flagged, needs checking
    "steam_locomotive": ("rc", 0, "minecraft:minecart", 1, None, False, None),
    "tunnel_bore": ("rc", 7, "minecraft:minecart", 1, None, False, None),
    "sulfur": ("rc", 2, "minecraft:iron_ingot", 64, None, False, None),
    "saltpeter": ("rc", 18, "minecraft:iron_ingot", 64, None, False, None),
    "obsidian_dust": ("rc", 182, "minecraft:iron_ingot", 64, None, False, None),
    "charcoal_dust": ("rc", 167, "minecraft:iron_ingot", 64, None, False, None),
    # coal coke icon not confirmed (169 is a brown block); flagged
    "coal_coke": ("rc", 70, "minecraft:iron_ingot", 64, None, False, None),
    "creosote_bottle": ("ct", 2, "minecraft:glass_bottle", 64, None, False, None),
    "creosote_bucket": ("ct", 1, "minecraft:bucket", 1, None, False, None),
    "steel_nugget": ("rc", 148, "minecraft:gold_nugget", 64, None, False, None),
    "iron_plate": ("rc", 35, "minecraft:iron_ingot", 64, None, False, None),
    "steel_plate": ("rc", 51, "minecraft:iron_ingot", 64, None, False, None),
    "tin_plate": ("rc", 67, "minecraft:iron_ingot", 64, None, False, None),
    "iron_gear": ("rc", 165, "minecraft:iron_ingot", 64, None, False, None),
    "steel_gear": ("rc", 149, "minecraft:iron_ingot", 64, None, False, None),
    "gold_plate_gear": ("rc", 9, "minecraft:iron_ingot", 64, None, False, None),
    "steel_ingot": ("rc", 181, "minecraft:iron_ingot", 64, None, False, None),
    "controller_circuit": ("rc", 150, "minecraft:redstone", 64, None, False, None),
    "receiver_circuit": ("rc", 166, "minecraft:redstone", 64, None, False, None),
    "signal_circuit": ("rc", 133, "minecraft:redstone", 64, None, False, None),
    "standard_rail": ("rc", 105, "minecraft:rail", 64, None, False, None),
    "advanced_rail": ("rc", 121, "minecraft:rail", 64, None, False, None),
    "wooden_rail": ("rc", 151, "minecraft:rail", 64, None, False, None),
    "speed_rail": ("rc", 137, "minecraft:rail", 64, None, False, None),
    "reinforced_rail": ("rc", 102, "minecraft:rail", 64, None, False, None),
    "wooden_railbed": ("rc", 6, "minecraft:iron_ingot", 64, None, False, None),
    "stone_railbed": ("rc", 38, "minecraft:iron_ingot", 64, None, False, None),
    "wooden_tie": ("rc", 22, "minecraft:iron_ingot", 64, None, False, None),
    "stone_tie": ("rc", 54, "minecraft:iron_ingot", 64, None, False, None),
    "rebar": ("rc", 153, "minecraft:iron_ingot", 64, None, False, None),
    "signal_lamp": ("rc", 134, "minecraft:iron_ingot", 64, None, False, None),
    "turbine_blade": ("rc", 39, "minecraft:iron_ingot", 64, None, False, None),
    "turbine_disk": ("rc", 40, "minecraft:iron_ingot", 64, None, False, None),
    "turbine_rotor": ("rc", 24, "minecraft:iron_ingot", 1, 30000, False, None),
    "diamond_bore_head": ("rc", 168, "minecraft:iron_ingot", 1, 6000, False, None),
    "iron_bore_head": ("rc", 152, "minecraft:iron_ingot", 1, 1500, False, None),
    "steel_bore_head": ("rc", 184, "minecraft:iron_ingot", 1, 3000, False, None),
    "crowbar": ("rc", 8, "minecraft:stick", 1, 250, True, None),  # iron material in 1.4.7
    "magnifying_glass": ("rc", 23, "minecraft:stick", 1, None, False, None),
    "whistle_tuner": ("rc", 25, "minecraft:stick", 1, 250, False, None),
    "signal_tuner": ("rc", 118, "minecraft:stick", 1, None, False, None),
    "signal_surveyor": ("rc", 86, "minecraft:stick", 1, None, False, None),
    "steel_sword": ("rc", 0, "minecraft:iron_sword", 1, 500, True, None),
    "steel_shovel": ("rc", 16, "minecraft:iron_shovel", 1, 500, True, None),
    "steel_pickaxe": ("rc", 32, "minecraft:iron_pickaxe", 1, 500, True, None),
    "steel_axe": ("rc", 48, "minecraft:iron_axe", 1, 500, True, None),
    "steel_hoe": ("rc", 64, "minecraft:iron_hoe", 1, 500, True, None),
}


def write(path, data):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(data, indent=2) + "\n", encoding="utf-8")


# Stats from planning/mods/railcraft.parts/registry.md section 2. Armour: (armour points = damage reduction
# for the slot, enchantability, repair item). Steel tools: enchantability 9, repaired with steel ingots.
STEEL = "#c:ingots/steel"  # any mod's steel ingot; c:ingots/steel is written below with railcraft:steel_ingot
ARMOR = {
    "steel_helmet": (2, 8, STEEL), "steel_chestplate": (6, 8, STEEL),
    "steel_leggings": (5, 8, STEEL), "steel_boots": (2, 8, STEEL),
    "goggles": (1, 15, STEEL), "overalls": (2, 15, "minecraft:light_blue_wool"),  # notes say "blue wool", meta 3
}
STEEL_TOOLS = {"steel_sword", "steel_pickaxe", "steel_shovel", "steel_axe", "steel_hoe"}
TOOL_RULES = {
    "steel_pickaxe": [{"blocks": "#minecraft:incorrect_for_iron_tool", "correct_for_drops": False},
                      {"blocks": "#minecraft:mineable/pickaxe", "correct_for_drops": True, "speed": 7.0}],
    "steel_axe": [{"blocks": "#minecraft:incorrect_for_iron_tool", "correct_for_drops": False},
                  {"blocks": "#minecraft:mineable/axe", "correct_for_drops": True, "speed": 7.0}],
    "steel_shovel": [{"blocks": "#minecraft:incorrect_for_iron_tool", "correct_for_drops": False},
                     {"blocks": "#minecraft:mineable/shovel", "correct_for_drops": True, "speed": 7.0}],
    "steel_hoe": [{"blocks": "#minecraft:mineable/hoe", "correct_for_drops": True, "speed": 7.0}],
}
# Templates that already carry durability; any other template with durability gets "minecraft:damage": 0.
DAMAGEABLE = ("_pickaxe", "_sword", "_shovel", "_axe", "_hoe", "_helmet", "_chestplate", "_leggings", "_boots")

# Equipment assets: asset id -> humanoid layer sheets, from railcraft/textures/armor. Sheets are 64x32 except
# goggles (128x64): vanilla normalises UVs, so the larger sheet renders the same.
ARMOR_SRC = TEX / "armor"
EQUIPMENT = {
    "steel": {"humanoid": "steel_1.png", "humanoid_leggings": "steel_2.png"},
    "goggles": {"humanoid": "goggles.png"},
    "overalls": {"humanoid_leggings": "overalls.png"},
}


def write_equipment():
    for asset, layers in EQUIPMENT.items():
        write(ASSETS / "equipment" / f"{asset}.json",
              {"layers": {layer: [{"texture": f"{NS}:{asset}"}] for layer in layers}})
        for layer, src in layers.items():
            dst = ASSETS / "textures/entity/equipment" / layer / f"{asset}.png"
            dst.parent.mkdir(parents=True, exist_ok=True)
            Image.open(ARMOR_SRC / src).save(dst)


def write_items():
    if set(SPEC) != set(ITEMS):
        PROBLEMS.append(f"SPEC/ITEMS mismatch: {sorted(set(SPEC) ^ set(ITEMS))}")
    for item_id, (sheet, cell, template, stack, durability, handheld, equip) in SPEC.items():
        im = SHEETS[sheet]
        col, row = cell % 16, cell // 16
        tex = ASSETS / "textures/item" / f"{item_id}.png"
        tex.parent.mkdir(parents=True, exist_ok=True)
        im.crop((col * 16, row * 16, col * 16 + 16, row * 16 + 16)).save(tex)
        data = {"template": template, "max_stack_size": stack, "rarity": "common"}
        comps = {}
        if durability is not None:
            comps["minecraft:max_damage"] = durability
        if equip:
            comps["minecraft:equippable"] = {"slot": equip[0], "asset_id": equip[1],
                                             "equip_sound": "minecraft:item.armor.equip_generic"}
        if item_id in ARMOR:
            points, enchant, repair = ARMOR[item_id]
            comps["minecraft:attribute_modifiers"] = [{"type": "minecraft:armor", "id": f"{NS}:{item_id}",
                                                       "amount": points, "operation": "add_value", "slot": equip[0]}]
            comps["minecraft:enchantable"] = {"value": enchant}
            comps["minecraft:repairable"] = {"items": repair}
        if item_id in STEEL_TOOLS:
            comps["minecraft:enchantable"] = {"value": 9}
            comps["minecraft:repairable"] = {"items": STEEL}
        if item_id in TOOL_RULES:
            comps["minecraft:tool"] = {"rules": TOOL_RULES[item_id]}
        if item_id == "crowbar":
            comps["minecraft:attribute_modifiers"] = [{"type": "minecraft:attack_damage",
                                                       "id": "minecraft:base_attack_damage", "amount": 4.0,
                                                       "operation": "add_value", "slot": "mainhand"}]
        if item_id == "coal_coke":
            comps["minecraft:cooking_fuel"] = {"burn_time": COKE_BURN, "speed_multiplier": 1.0}
        if durability is not None and not template.endswith(DAMAGEABLE):
            comps["minecraft:damage"] = 0
        if comps:
            data["components"] = comps
        if item_id in REMAINDER:
            data["crafting_remainder"] = REMAINDER[item_id]
        write(DATA / NS / "horizon/item" / f"{item_id}.json", data)
        write(ASSETS / "items" / f"{item_id}.json", {
            "model": {"type": "minecraft:model", "model": f"{NS}:item/{item_id}"}})
        parent = "minecraft:item/handheld" if handheld else "minecraft:item/generated"
        write(ASSETS / "models/item" / f"{item_id}.json", {
            "parent": parent, "textures": {"layer0": f"{NS}:item/{item_id}"}})


# Texts the hooks show (the original's words, `en_US.lang`).
UI_TEXTS = {
    "gui.railcraft.goggles.mode": "Current Aura: %s",
    "gui.railcraft.goggles.tip": "Use from hotbar to change Auras",
    "gui.railcraft.goggles.aura.none": "None",
    "gui.railcraft.goggles.aura.anchor": "Anchor",
    "gui.railcraft.goggles.aura.tuning": "Tuning",
    "gui.railcraft.mag.glass.placedby": "%1$s was placed by %2$s",
    "gui.railcraft.anchor.pair.start": "%s pairing was initiated",
    "gui.railcraft.anchor.pair.fail.alignment": "%1$s is not axis aligned with that %2$s",
    "gui.railcraft.anchor.pair.fail.distance": "%1$s is too far to pair with that %2$s",
}


def write_lang():
    names = {f"block.{NS}.{b}": n for b, n in BLOCKS.items()}
    names |= {f"item.{NS}.{i}": n for i, n in ITEMS.items()}
    names |= FLUID_NAMES
    names[f"itemGroup.{NS}.{NS}"] = "Railcraft"
    names |= UI_TEXTS
    write(ASSETS / "lang/en_us.json", dict(sorted(names.items())))


def write_tab():
    items = [f"{NS}:{b}" for b in BLOCKS] + [f"{NS}:{i}" for i in ITEMS]
    write(DATA / NS / "horizon/creative_tab" / f"{NS}.json", {
        "title": f"itemGroup.{NS}.{NS}", "icon": f"{NS}:crowbar", "items": items})


def write_tags_and_worldgen():
    item_tags = {
        "c/tags/item/ingots/steel": ["steel_ingot"],
        "c/tags/item/nuggets/iron": ["minecraft:iron_nugget"],
        "c/tags/item/nuggets/steel": ["steel_nugget"],
        "c/tags/item/plates/iron": ["iron_plate"],
        "c/tags/item/plates/steel": ["steel_plate"],
        "c/tags/item/plates/tin": ["tin_plate"],
        "c/tags/item/gears/iron": ["iron_gear"],
        "c/tags/item/gears/steel": ["steel_gear"],
        "c/tags/item/gears/gold": ["gold_plate_gear"],
        "c/tags/item/dusts/sulfur": ["sulfur"],
        "c/tags/item/dusts/saltpeter": ["saltpeter"],
        "c/tags/item/dusts/charcoal": ["charcoal_dust"],
        "c/tags/item/dusts/obsidian": ["obsidian_dust"],
        "c/tags/item/storage_blocks/steel": ["steel_block"],
        "c/tags/item/ores/sulfur": ["sulfur_ore"],
        "c/tags/item/ores/saltpeter": ["saltpeter_ore"],
        "c/tags/item/fuels/coke": ["coal_coke"],
    }
    block_tags = {
        "c/tags/block/storage_blocks/steel": ["steel_block"],
        "c/tags/block/ores/sulfur": ["sulfur_ore"],
        "c/tags/block/ores/saltpeter": ["saltpeter_ore"],
    }
    for name, values in item_tags.items():
        write(DATA / f"{name}.json", {"values": [v if ":" in v else f"{NS}:{v}" for v in values]})
    for name, values in block_tags.items():
        write(DATA / f"{name}.json", {"values": [f"{NS}:{v}" for v in values]})
    # shared file: merge with what is there
    pick = DATA / "minecraft/tags/block/mineable/pickaxe.json"
    have = json.loads(pick.read_text(encoding="utf-8"))["values"] if pick.exists() else []
    ours = [f"{NS}:{b}" for b in BLOCKS]
    write(pick, {"values": sorted(set(have) | set(ours))})

    for ore in ("sulfur", "saltpeter"):
        write(DATA / NS / f"worldgen/feature/ore_{ore}.json", {
            "type": "minecraft:ore", "size": 8, "discard_chance_on_air_exposure": 0.0,
            "targets": [{"target": {"predicate_type": "minecraft:tag_match",
                                    "tag": "minecraft:stone_ore_replaceables"},
                         "state": f"{NS}:{ore}_ore"}],
        })
        write(DATA / NS / f"worldgen/placed_feature/ore_{ore}.json", {
            "feature": f"{NS}:ore_{ore}",
            "placement": [
                {"type": "minecraft:count", "count": 8},
                {"type": "minecraft:in_square"},
                {"type": "minecraft:height_range", "height": {
                    "type": "minecraft:uniform", "min_inclusive": {"absolute": 0},
                    "max_inclusive": {"absolute": 64}}},
                {"type": "minecraft:biome"},
            ],
        })
    write(DATA / NS / "neoforge/biome_modifier/ore_sulfur_saltpeter.json", {
        "type": "neoforge:add_features", "biomes": "#minecraft:is_overworld",
        "features": [f"{NS}:ore_sulfur", f"{NS}:ore_saltpeter"], "step": "underground_ores",
    })


def write_recipes():
    seen = set()
    for name, rec in RECIPES:
        if name in seen:
            PROBLEMS.append(f"duplicate recipe file: {name}")
        seen.add(name)
        write(DATA / NS / "recipe" / f"{name}.json", rec)
    return len(RECIPES)


def machine_recipes():
    rolling = []

    def roll(out, rows, keys, n):
        rolling.append({"rows": rows, "keys": {k: ref(v) for k, v in keys.items()},
                        "out": ref(out), "count": n})

    plate = ["II", "II"]
    roll("iron_plate", plate, {"I": "minecraft:iron_ingot"}, 4)
    roll("steel_plate", plate, {"I": "#c:ingots/steel"}, 4)
    roll("tin_plate", ["IT", "TI"], {"I": "minecraft:iron_ingot", "T": "#c:ingots/tin"}, 4)
    rail = ["I I", "I I", "I I"]
    roll("standard_rail", rail, {"I": "minecraft:iron_ingot"}, 8)
    roll("standard_rail", rail, {"I": "#c:ingots/bronze"}, 6)
    roll("standard_rail", rail, {"I": "#c:ingots/refined_iron"}, 10)  # only if ic2.refinedIron.useSteel is off
    roll("standard_rail", rail, {"I": "#c:ingots/steel"}, 16)
    roll("advanced_rail", ["IRG", "IRG", "IRG"], {"I": "standard_rail", "R": "minecraft:redstone",
                                                 "G": "minecraft:gold_ingot"}, 8)
    roll("wooden_rail", ["W I", "W I", "W I"], {"I": "standard_rail", "W": "wooden_tie"}, 8)
    roll("speed_rail", ["IBG", "IBG", "IBG"], {"I": "#c:ingots/steel", "B": "minecraft:blaze_powder",
                                              "G": "minecraft:gold_ingot"}, 6)
    roll("reinforced_rail", ["IDI", "IDI", "IDI"], {"I": "#c:ingots/steel", "D": "#c:dusts/obsidian"}, 6)
    rebar = [" I", " I ", "I "]
    roll("rebar", rebar, {"I": "minecraft:iron_ingot"}, 4)
    roll("rebar", rebar, {"I": "#c:ingots/bronze"}, 4)
    roll("rebar", rebar, {"I": "#c:ingots/refined_iron"}, 6)
    roll("rebar", rebar, {"I": "#c:ingots/steel"}, 8)
    for ingot, counts in (("minecraft:iron_ingot", (16, 16)), ("#c:ingots/steel", (32, 32)),
                          ("#c:ingots/bronze", (12, 12)), ("#c:ingots/refined_iron", (20, 20))):
        roll("metal_post", ["III", " I ", "III"], {"I": ingot}, counts[0])
        roll("metal_post", ["I I", "III", "I I"], {"I": ingot}, counts[1])

    coke = [
        {"in": ref("minecraft:coal"), "out": ref("coal_coke"), "count": 1, "creosote": 500, "ticks": 3000},
        {"in": "#minecraft:logs", "out": ref("minecraft:charcoal"), "count": 1, "creosote": 250, "ticks": 3000},
    ]
    blast = []

    def bl(inp, out, n, ticks):
        blast.append({"in": ref(inp), "out": ref(out), "count": n, "ticks": ticks})

    bl("minecraft:iron_ingot", "steel_ingot", 1, 1200)
    bl("minecraft:iron_helmet", "steel_ingot", 5, 6000)
    bl("minecraft:iron_chestplate", "steel_ingot", 8, 9600)
    bl("minecraft:iron_leggings", "steel_ingot", 7, 8400)
    bl("minecraft:iron_boots", "steel_ingot", 4, 4800)
    bl("minecraft:iron_sword", "steel_ingot", 2, 2400)
    bl("minecraft:iron_shovel", "steel_ingot", 1, 1200)
    bl("minecraft:iron_pickaxe", "steel_ingot", 3, 3600)
    bl("minecraft:iron_hoe", "steel_ingot", 2, 2400)
    bl("crowbar", "steel_ingot", 3, 3600)
    bl("crowbar", "steel_ingot", 3, 3840)
    bl("steel_helmet", "steel_ingot", 4, 2400)
    bl("steel_chestplate", "steel_ingot", 6, 3600)
    bl("steel_leggings", "steel_ingot", 5, 3000)
    bl("steel_boots", "steel_ingot", 3, 1800)
    bl("steel_sword", "steel_ingot", 1, 600)
    bl("steel_pickaxe", "steel_ingot", 2, 1200)
    bl("steel_hoe", "steel_ingot", 1, 600)
    bl("iron_plate", "steel_ingot", 1, 1280)
    bl("tank_iron_wall", "steel_ingot", 1, 1280)
    bl("tank_iron_gauge", "steel_ingot", 1, 1280)
    bl("tank_iron_valve", "steel_ingot", 1, 1280)
    bl("engine_steam_low", "steel_ingot", 12, 15360)
    bl("boiler_tank_pressure_low", "steel_ingot", 2, 2560)
    bl("minecraft:iron_block", "steel_block", 1, 11520)

    def cr(inp, outs):
        return {"in": ref(inp), "out": [{"item": ref(i), "count": c, "chance": ch} for i, c, ch in outs]}

    crusher = [
        cr("minecraft:obsidian", [("crushed_obsidian", 1, 1.0), ("obsidian_dust", 1, 0.25)]),
        cr("crushed_obsidian", [("obsidian_dust", 1, 1.0), ("obsidian_dust", 1, 0.25)]),
        cr("coke_oven", [("minecraft:bricks", 3, 1.0), ("minecraft:brick", 1, 0.5), ("minecraft:sand", 1, 0.25)]),
        cr("blast_furnace", [("minecraft:nether_brick", 1, 0.75), ("minecraft:soul_sand", 1, 0.75),
                             ("minecraft:blaze_powder", 1, 0.05)]),
        cr("world_anchor", [("crushed_obsidian", 1, 1.0), ("crushed_obsidian", 1, 0.5),
                            ("minecraft:diamond", 1, 0.5), ("minecraft:obsidian", 1, 0.25),
                            ("obsidian_dust", 1, 0.25), ("minecraft:gold_nugget", 16, 1.0),
                            ("minecraft:gold_nugget", 8, 0.5), ("minecraft:gold_nugget", 8, 0.5),
                            ("minecraft:gold_nugget", 4, 0.5)]),
        cr("personal_anchor", [("crushed_obsidian", 1, 1.0), ("crushed_obsidian", 1, 0.5),
                               ("minecraft:emerald", 1, 0.5), ("minecraft:obsidian", 1, 0.25),
                               ("obsidian_dust", 1, 0.25), ("minecraft:gold_nugget", 16, 1.0),
                               ("minecraft:gold_nugget", 8, 0.5), ("minecraft:gold_nugget", 8, 0.5),
                               ("minecraft:gold_nugget", 4, 0.5)]),
        cr("minecraft:cobblestone", [("minecraft:gravel", 1, 1.0), ("minecraft:flint", 1, 0.1)]),
        cr("minecraft:mossy_cobblestone", [("minecraft:gravel", 1, 1.0), ("minecraft:vine", 1, 0.1)]),
        cr("minecraft:gravel", [("minecraft:sand", 1, 1.0), ("minecraft:gold_nugget", 1, 0.001),
                                ("minecraft:diamond", 1, 0.00005)]),
        cr("minecraft:stone", [("minecraft:cobblestone", 1, 1.0)]),
        cr("minecraft:sandstone", [("minecraft:sand", 1, 1.0)]),
        cr("minecraft:bricks", [("minecraft:brick", 3, 1.0), ("minecraft:brick", 1, 0.5)]),
        cr("minecraft:clay", [("minecraft:clay_ball", 4, 1.0)]),
        cr("minecraft:stone_bricks", [("minecraft:cobblestone", 1, 1.0)]),
        cr("minecraft:cobblestone_stairs", [("minecraft:gravel", 1, 1.0)]),
        cr("minecraft:stone_brick_stairs", [("minecraft:cobblestone", 1, 1.0)]),
        cr("minecraft:nether_brick_stairs", [("minecraft:nether_bricks", 1, 1.0)]),
        cr("minecraft:brick_stairs", [("minecraft:brick", 4, 1.0), ("minecraft:brick", 1, 0.5),
                                      ("minecraft:brick", 1, 0.5)]),
        cr("minecraft:glowstone", [("minecraft:glowstone_dust", 3, 1.0), ("minecraft:glowstone_dust", 1, 0.75)]),
        cr("minecraft:redstone_lamp", [("minecraft:glowstone_dust", 3, 1.0), ("minecraft:glowstone_dust", 1, 0.75),
                                       ("minecraft:redstone", 3, 1.0), ("minecraft:redstone", 1, 0.75)]),
        cr("minecraft:ice", [("minecraft:snow_block", 1, 0.85), ("minecraft:snowball", 1, 0.25)]),
        cr("minecraft:nether_brick_fence", [("minecraft:nether_bricks", 1, 1.0)]),
        cr("minecraft:bone", [("minecraft:bone_meal", 4, 1.0)]),
        cr("minecraft:blaze_rod", [("minecraft:blaze_powder", 2, 1.0), ("minecraft:blaze_powder", 1, 0.25),
                                   ("minecraft:blaze_powder", 1, 0.25), ("minecraft:blaze_powder", 1, 0.25)]),
        cr("minecraft:charcoal", [("charcoal_dust", 1, 1.0)]),
    ]
    # Slab outputs depend on the slab's meta, which the item id cannot express: each entry carries "meta".
    for meta, outs in ((0, [("minecraft:cobblestone", 1, 0.45)]), (1, [("minecraft:sand", 1, 0.45)]),
                       (3, [("minecraft:gravel", 1, 0.45)]),
                       (4, [("minecraft:brick", 1, 1.0), ("minecraft:brick", 1, 0.75)]),
                       (5, [("minecraft:cobblestone", 1, 0.45)])):
        entry = cr("minecraft:stone_slab", outs)
        entry["meta"] = meta
        crusher.append(entry)

    blast_fuel = [{"in": ref("minecraft:charcoal"), "ticks": 1600}, {"in": ref("coal_coke"), "ticks": COKE_BURN}]
    write(MOD / "src" / "machine_recipes.json", {
        "rolling": rolling, "coke": coke, "blast": blast, "crusher": crusher, "blast_fuel": blast_fuel,
    })
    return len(rolling), len(coke), len(blast), len(crusher)


def check(recipe_count):
    for item_id, spec in SPEC.items():
        if not spec[6]:
            continue
        asset = spec[6][1].split(":")[1]
        path = ASSETS / "equipment" / f"{asset}.json"
        if not path.exists():
            PROBLEMS.append(f"no equipment asset {spec[6][1]} for {item_id}")
            continue
        for layer, entries in json.loads(path.read_text(encoding="utf-8"))["layers"].items():
            for entry in entries:
                tex = ASSETS / "textures/entity/equipment" / layer / (entry["texture"].split(":")[1] + ".png")
                if not tex.exists():
                    PROBLEMS.append(f"no equipment texture {tex.relative_to(ASSETS).as_posix()}")
    for item_id in ITEMS:
        for p in [DATA / NS / "horizon/item" / f"{item_id}.json", ASSETS / "items" / f"{item_id}.json",
                  ASSETS / "models/item" / f"{item_id}.json", ASSETS / "textures/item" / f"{item_id}.png"]:
            if not p.exists():
                PROBLEMS.append(f"missing {p}")
    lang = json.loads((ASSETS / "lang/en_us.json").read_text(encoding="utf-8"))
    for i in ITEMS:
        if f"item.{NS}.{i}" not in lang:
            PROBLEMS.append(f"no lang for item {i}")
    for b in BLOCKS:
        if f"block.{NS}.{b}" not in lang:
            PROBLEMS.append(f"no lang for block {b}")


def main():
    write_items()
    write_equipment()
    write_lang()
    write_tab()
    write_tags_and_worldgen()
    recipe_count = write_recipes()
    counts = machine_recipes()
    check(recipe_count)
    print(f"recipes {recipe_count}, machine rolling {counts[0]} coke {counts[1]} blast {counts[2]} "
          f"crusher {counts[3]}, items {len(ITEMS)}, blocks {len(BLOCKS)}")
    print(f"problems {len(PROBLEMS)}")
    for p in PROBLEMS:
        print("  " + p)


main()
