#!/usr/bin/env python3
"""Write rustpower_2's crafting recipes from the original's registrations (RedPowerBase, Machine, Wiring,
Control, World and Compat). The colour families are gen_content.py's.

    gen_recipes.py           write them
    gen_recipes.py --check   list what differs from the files

Where the original takes a cover or strip of a block, which the port does not have, the recipe takes the
block's own ingredient: an iron strip or post is an iron ingot, a diamond panel a diamond, eight wooden
covers one plank. An ingredient cannot ask for a colour of wire, so any does, and a coloured
cable takes paper again when it is dyed another."""
import json
import sys
from pathlib import Path

OUT = Path(__file__).resolve().parent / "content/data/rustpower_2/recipe"
COLORS = ("white", "orange", "magenta", "light_blue", "yellow", "lime", "pink", "gray", "light_gray", "cyan", "purple",
          "blue", "brown", "green", "red", "black")
PLANK, WOOL = "#minecraft:planks", "#minecraft:wool"
V = {
    "stick": "minecraft:stick", "cobble": "minecraft:cobblestone", "chest": "minecraft:chest",
    "piston": "minecraft:piston", "dust": "minecraft:redstone", "iron": "minecraft:iron_ingot",
    "gold": "minecraft:gold_ingot", "diamond": "minecraft:diamond", "copper": "minecraft:copper_ingot",
    "bars": "minecraft:iron_bars", "glass": "minecraft:glass", "obsidian": "minecraft:obsidian",
    "string": "minecraft:string", "paper": "minecraft:paper", "clay": "minecraft:clay",
    "bricks": "minecraft:bricks", "planks": PLANK, "wool": WOOL,
}


def item(name):
    if ":" in name:
        return name
    return V.get(name, f"rustpower_2:{name}")


#: What the original took by its ore name (`registerOre`), from any mod.
SHARED = {"copper": "c:ingots/copper", "tin_ingot": "c:ingots/tin", "silver_ingot": "c:ingots/silver",
          "brass_ingot": "c:ingots/brass"}


def part(name):
    """An ingredient."""
    return f"#{SHARED[name]}" if name in SHARED else item(name)


def shaped(result, rows, count=1, components=None, file=None, **key):
    """`rows` as "ABC/D E", a letter's ingredient as a keyword."""
    out = {"id": item(result), "count": count}
    if components:
        out["components"] = components
    yield file or result, {
        "type": "minecraft:crafting_shaped", "category": "misc", "pattern": rows.split("/"),
        "key": {k: part(v) for k, v in key.items()}, "result": out,
    }


def shapeless(result, *parts, count=1, file=None, components=None):
    out = {"id": item(result), "count": count} | ({"components": components} if components else {})
    yield file or result, {
        "type": "minecraft:crafting_shapeless", "category": "misc",
        "ingredients": [p if isinstance(p, list) else part(p) for p in parts], "result": out,
    }


def dyed(color):
    return {"minecraft:block_state": {"color": color}}


def recipes():
    red, blue, brass = "red_doped_wafer", "blue_alloy_ingot", "brass_ingot"
    # RedPowerMachine
    yield from shaped("voltmeter", "WWW/WNW/CCC", W="planks", N="nikolite", C="copper")
    yield from shaped("battery_empty", "NCN/NTN/NCN", N="nikolite", C="copper", T="tin_ingot")
    # It comes flat, as the original's.
    yield from shaped("sonic_screwdriver", "E  / R /  B", components={"minecraft:damage": 400},
                      R=brass, E="green_sapphire", B="battery_empty")
    yield from shaped("wood_sail", "CCS/CCW/CCS", C="canvas", W="planks", S="stick")
    yield from shaped("wood_turbine", "SAS/SAS/SAS", S="wood_sail", A="iron")
    yield from shaped("wood_windmill", " S /SAS/ S ", S="wood_sail", A="iron")
    yield from shaped("deployer", "SCS/SPS/SRS", S="cobble", C="chest", R="dust", P="piston")
    yield from shaped("block_breaker", "SAS/SPS/SRS", S="cobble", A="minecraft:iron_pickaxe", R="dust", P="piston")
    yield from shaped("transposer", "SSS/WPW/SRS", S="cobble", R="dust", P="piston", W="planks")
    yield from shaped("filter", "SSS/GPG/SRS", S="cobble", R=red, P="piston", G="gold")
    yield from shaped("item_detector", "BTB/RPR/WTW", B=brass, T="pneumatic_tube", R=red, W="planks",
                      P="#minecraft:wooden_pressure_plates")
    yield from shaped("sorting_machine", "III/RFR/IBI", B=blue, R=red, F="filter", I="iron")
    yield from shaped("retriever", "BLB/EFE/INI", N=blue, B=brass, E="minecraft:ender_pearl",
                      L="minecraft:leather", F="filter", I="iron")
    yield from shaped("wind_turbine", "IBI/IMI/IUI", I="iron", B=brass, M="bl_motor", U=blue)
    yield from shaped("buffer", "BWB/W W/BWB", B="bars", W="planks")
    yield from shaped("regulator", "BCB/RDR/WCW", R=red, B=brass, D="item_detector", W="planks", C="buffer")
    yield from shaped("thermopile", "CIC/WBW/CIC", I="iron", B=blue, W="blue_doped_wafer", C="copper")
    yield from shaped("pneumatic_tube", "BGB", 8, G="glass", B=brass)
    yield from shapeless("redstone_tube", "dust", "pneumatic_tube")
    yield from shapeless("restrictor_tube", "iron", "pneumatic_tube")
    yield from shaped("magtube", "CCC/OGO/CCC", 8, G="glass", O="obsidian", C="fine_copper_wire")
    yield from shaped("blulectric_furnace", "CCC/C C/IBI", C="clay", B=blue, I="iron")
    yield from shaped("blulectric_alloy_furnace", "CCC/C C/IBI", C="bricks", B=blue, I="iron")
    yield from shaped("solar_panel", "WWW/WBW/WWW", W="blue_doped_wafer", B=blue)
    yield from shaped("accelerator", "BOB/O O/BOB", O="obsidian", B=blue)
    yield from shaped("battery_box", "BWB/BIB/IAI", I="iron", W="planks", A=blue, B="battery_empty")
    yield from shaped("transformer", "III/CIC/BIB", I="iron", C="copper_coil", B=blue)
    yield from shaped("sortron", "IDI/RSR/IWI", D="diamond", I="iron", R=red, W="ribbon_cable", S="sorting_machine")
    yield from shaped("manager", "IMI/RSR/WBW", I="iron", R=red, S="sorting_machine", M="regulator", W="planks", B=blue)
    yield from shaped("charging_bench", "OQO/BCB/WUW", O="obsidian", W="planks", U=blue, C="chest",
                      Q="copper_coil", B="battery_empty")
    yield from shaped("igniter", "NFN/SDS/SRS", N="minecraft:netherrack", F="minecraft:flint_and_steel",
                      D="deployer", S="cobble", R="dust")
    yield from shaped("assembler", "BIB/CDC/IRI", I="iron", D="deployer", C="wire_bundled", R=red, B=brass)
    yield from shaped("ejector", "WBW/WTW/SRS", R="dust", T="transposer", W="planks", B="buffer", S="cobble")
    yield from shaped("relay", "WBW/WTW/SRS", R=red, T="transposer", W="planks", B="buffer", S="cobble")
    yield from shaped("copper_coil", "FBF/BIB/FBF", F="fine_copper_wire", B="bars", I="iron")
    yield from shaped("bl_motor", "ICI/ICI/IBI", C="copper_coil", B=blue, I="iron")
    yield from shaped("frame", "SSS/SBS/SSS", S="stick", B=brass)
    yield from shapeless("frame_tube", "frame", "pneumatic_tube")
    yield from shapeless("frame_redstone_tube", "frame", "redstone_tube")
    yield from shapeless("frame_redstone_tube", "frame_tube", "dust", file="frame_redstone_tube_from_tube")
    yield from shaped("frame_motor", "III/BMB/IAI", I="iron", A=blue, B=brass, M="bl_motor")
    yield from shaped("pipe", "B B/BGB/B B", 16, G="glass", B=brass)
    yield from shaped("grate", "III/I I/IPI", P="pipe", I="bars")
    yield from shaped("pump", "III/PMP/IAI", I="iron", A=blue, P="pipe", M="bl_motor")
    # RedPowerCompat
    yield from shaped("brass_gear", " B /BIB/ B ", B=brass, I="iron")
    yield from shaped("blulectric_engine", "BBB/ G /ZMZ", B=brass, G="glass", Z="brass_gear", M="bl_motor")
    # RedPowerWiring
    yield from shaped("wire_red_alloy", "R/R/R", 12, R="red_alloy_ingot")
    for color in COLORS:
        dye = f"minecraft:{color}_dye" if color != "blue" else ["minecraft:blue_dye", "rustpower_2:indigo_dye"]
        name = "wire_insulated" if color == "white" else f"{color}_wire_insulated"
        yield from shaped("wire_insulated", "WRW/WRW/WRW", 12, dyed(color), name, R="red_alloy_ingot", W=f"minecraft:{color}_wool")
        yield from shapeless("wire_insulated", "wire_insulated", dye, file=f"{color}_wire_insulated_dyed", components=dyed(color))
        yield from shapeless("wire_bundled", "wire_bundled", dye, "paper", file=f"{color}_wire_bundled", components=dyed(color))
    yield from shaped("wire_bundled", "SWS/WWW/SWS", 2, dyed("none"), W="wire_insulated", S="string")
    yield from shaped("wire_blutricity", "WBW/WBW/WBW", 12, B=blue, W="wool")
    yield from shapeless("wire_blutricity_insulated", "wire_blutricity", "wool")
    yield from shapeless("wire_jacketed", "planks", "red_alloy_ingot", count=4)
    yield from shapeless("cable_jacketed", "planks", "wire_bundled")
    yield from shapeless("wire_jacketed_blutricity", "planks", blue, count=4)
    # RedPowerControl
    yield from shaped("blank_disk", "WWW/W W/WIW", I="iron", W="planks", file="blank_disk")
    yield from shapeless("forth_boot_disk", "blank_disk", "dust")
    yield from shapeless("forth_extra_disk", "forth_boot_disk", "dust")
    yield from shaped("backplane", "ICI/IGI/ICI", C="fine_copper_wire", I="bars", G="gold")
    yield from shaped("ram_module", "IRI/RDR/IRI", I="bars", R=red, D="diamond")
    yield from shaped("monitor", "GWW/GPR/GBW", P="lime_lumar", G="glass", W="planks", R=red, B="ribbon_cable")
    yield from shaped("cpu", "WWW/RDR/WBW", W="planks", D="minecraft:diamond_block", R=red, B="ribbon_cable")
    yield from shaped("disk_drive", "WWW/WMR/WBW", W="planks", M="bl_motor", R=red, B="ribbon_cable")
    yield from shaped("io_expander", "WCW/WRW/WBW", W="planks", R=red, C="wire_bundled", B="ribbon_cable")
    yield from shaped("ribbon_cable", "C/C/C", 8, C="fine_copper_wire")
    # RedPowerBase and RedPowerWorld
    yield from shaped("project_table", "SSS/WTW/WCW", S="minecraft:stone", W="planks",
                      T="minecraft:crafting_table", C="chest")
    yield from shapeless("blank_plan", "paper", "indigo_dye")
    yield from shapeless("indigo_dye", "indigo_flower", count=2)
    yield from shaped("screwdriver", "I / W", I="iron", W="stick")
    for name, blade in (("iron", "iron"), ("diamond", "diamond"), ("ruby", "ruby"),
                        ("green_sapphire", "green_sapphire"), ("sapphire", "sapphire")):
        rows = "WWW/ II/ II" if name == "iron" else "WWW/ II/ GG"
        key = {"W": "stick", "I": "iron"} | ({} if name == "iron" else {"G": blade})
        yield from shaped(f"{name}_handsaw", rows, **key)
    yield from shaped("diamond_drawplate", " I /IDI/ I ", I="iron", D="diamond")
    yield from shaped("wool_card", "W/P/S", W="fine_iron_wire", P="planks", S="stick")
    # The card and the drawplate stay in the grid (crafting_remainder); they cannot wear there yet.
    yield from shapeless("minecraft:string", "wool_card", "wool", count=4, file="string_from_wool")
    yield from shapeless("fine_copper_wire", "copper", "diamond_drawplate")
    yield from shapeless("fine_iron_wire", "iron", "diamond_drawplate")
    yield from shaped("wood_sickle", " I /  I/WI ", I="planks", W="stick")
    yield from shaped("seed_bag", " S /C C/CCC", S="string", C="canvas")
    yield from shaped("basalt_chiseled", "SS/SS", 4, S="basalt_brick")
    yield from shaped("basalt_paver", "S", S="basalt")
    yield from shaped("minecraft:stick", "W", 8, W="rubber_log", file="stick_from_rubber_log")
    yield from shapeless("minecraft:brick", "bricks", count=4, file="brick_from_bricks")
    yield from shaped("minecraft:chiseled_stone_bricks", "BB/BB", 4, B="minecraft:stone_bricks",
                      file="chiseled_stone_bricks")
    # Indigo is the original's blue dye.
    for name, parts, count in (
        ("blue_wool", ["minecraft:white_wool"], 1),
        ("light_blue_dye", ["minecraft:white_dye"], 2),
        ("cyan_dye", ["minecraft:green_dye"], 2),
        ("purple_dye", ["minecraft:red_dye"], 2),
        ("magenta_dye", ["minecraft:red_dye", "minecraft:pink_dye"], 3),
    ):
        yield from shapeless(f"minecraft:{name}", "indigo_dye", *parts, count=count, file=f"{name}_from_indigo")
    yield from shapeless("minecraft:magenta_dye", "indigo_dye", "minecraft:red_dye", "minecraft:red_dye",
                         "minecraft:white_dye", count=4, file="magenta_dye_from_indigo_and_white")
    yield from shapeless("blue_lumar", "dust", "indigo_dye", "indigo_dye", "minecraft:glowstone_dust",
                         count=2, file="blue_lumar_from_indigo")
    yield from shapeless("blue_paint_can", "empty_paint_can", "indigo_dye", "flax_seeds", "flax_seeds",
                         file="blue_paint_can_from_indigo")


ORES = ("ruby", "green_sapphire", "sapphire", "silver", "tin", "tungsten", "nikolite")


def tags():
    """The common tags that stand for the original's `registerOre` names."""
    for n in ORES:
        yield f"item/ores/{n}", [f"rustpower_2:ore_{n}"]
        yield f"block/ores/{n}", [f"rustpower_2:ore_{n}"]
    for kind in ("item", "block"):
        yield f"{kind}/ores", [f"#c:ores/{n}" for n in ORES]
    yield "item/ingots/copper", ["minecraft:copper_ingot"]
    for n in ("tin", "silver", "brass"):
        yield f"item/ingots/{n}", [f"rustpower_2:{n}_ingot"]
    for n in ("tin", "silver"):
        yield f"item/nuggets/{n}", [f"rustpower_2:{n}_nugget"]
    for n in ("ruby", "sapphire", "green_sapphire"):
        yield f"item/gems/{n}", [f"rustpower_2:{n}"]
    yield "item/dusts/nikolite", ["rustpower_2:nikolite"]
    yield "item/dyes/blue", ["rustpower_2:indigo_dye"]


def main():
    check = "--check" in sys.argv
    for name, values in () if check else tags():
        path = OUT.parents[1] / f"c/tags/{name}.json"
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(json.dumps({"values": values}, indent=2) + "\n")
    for name, recipe in recipes():
        path = OUT / f"{name}.json"
        text = json.dumps(recipe, indent=2) + "\n"
        old = json.loads(path.read_text()) if path.exists() else None
        if check:
            if old != recipe:
                print("differs" if old else "missing", name)
        else:
            path.write_text(text)


main()
