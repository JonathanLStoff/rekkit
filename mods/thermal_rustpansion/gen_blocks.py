#!/usr/bin/env python3
"""Writes Thermal Rustpansion's simple blocks (machine frame, hardened glass, rockwool), the four machines (one block
each, with facing and active states) and the machine items (gold power coil, pneumatic servo) under
mods/thermal_rustpansion/content/: block and item JSON, blockstates, models, textures, loot tables, mining tags,
lang, creative tab and recipes. Ids and names come from names.py.

Importing gen_items runs it first (its main() writes every shared file), so this script only merges into lang,
the creative tab and the mining tags. Running gen_items.py first is still the expected order:

    python mods/thermal_rustpansion/gen_items.py && python mods/thermal_rustpansion/gen_blocks.py
"""
import json
import shutil
import sys
from pathlib import Path

MOD = Path(__file__).resolve().parent
sys.path.insert(0, str(MOD))
import gen_items as g  # noqa: E402  (runs gen_items' main(), which writes the shared files)
from names import MACHINE_ITEMS, MACHINES, SIMPLE_BLOCKS  # noqa: E402
MACHINES = {**MACHINES, "assembler": "Cyclic Assembler"}  # the assembler is written with the machines

NS = g.NS
DATA = g.DATA
ASSETS = g.ASSETS
TE = g.ROOT / "assets/extracted/thermalexpansion/textures"
FACINGS = ["north", "east", "south", "west"]
ROT = {"north": 0, "east": 90, "south": 180, "west": 270}  # blockstate y rotation of the north-facing model
LIGHT = {"furnace": 14, "smelter": 15}  # light while active; the other machines give none
TEMPLATE_ITEM = "minecraft:iron_ingot"

LANG = {}
TAB = []
HARVEST = []  # (block id, harvest tier) for the pickaxe tags
SIMPLE = {
    "machine_frame": dict(hard=5.0, res=15, sounds="minecraft:iron_block", template="minecraft:iron_block",
                          tier="stone"),
    "hardened_glass": dict(hard=3.0, res=200, sounds="minecraft:glass", template="minecraft:glass", tier=None),
    "hardened_glass_illuminated": dict(hard=3.0, res=200, sounds="minecraft:glass", template="minecraft:glass",
                                       tier=None, light=15),
    "machine_frame_hardened": dict(hard=15.0, res=90, sounds="minecraft:iron_block",
                                   template="minecraft:iron_block", tier="iron"),
    "machine_frame_reinforced": dict(hard=20.0, res=120, sounds="minecraft:iron_block",
                                     template="minecraft:iron_block", tier="iron"),
    "machine_frame_resonant": dict(hard=20.0, res=120, sounds="minecraft:iron_block",
                                   template="minecraft:iron_block", tier="iron"),
}
MACHINE_ITEM_TEX = {
    "power_coil_gold": "items/material/PowerCoilGold.png", "power_coil_silver": "items/material/PowerCoilSilver.png",
    "power_coil_electrum": "items/material/PowerCoilElectrum.png",
    "pneumatic_servo": "items/material/PneumaticServo.png", "lock": "items/material/Lock.png",
    "sawdust": "items/material/DustWood.png", "compressed_sawdust": "items/material/DustWoodCompressed.png",
    "slag": "items/material/Slag.png", "rich_slag": "items/material/SlagRich.png",
    "fertilizer": "items/material/Fertilizer.png", "rich_fertilizer": "items/material/FertilizerRich.png",
}
# The dusts the original names as dyes (TFItems: dyeBlack, dyeYellow).
ORE_DYES = {"black": [f"thermal_rustpansion:{d}_dust" for d in ("coal", "charcoal")], "yellow": ["thermal_rustpansion:sulfur_dust"]}
COLOURS = ["white", "orange", "magenta", "light_blue", "yellow", "lime", "pink", "gray", "light_gray", "cyan",
           "purple", "blue", "brown", "green", "red", "black"]  # wool meta 0-15 order (ItemBlockRockwool)

# Vanilla's block/block, written out (contract_check reads no vanilla parent): how a block's item is held and shown.
AS_BLOCK = {"gui_light": "side", "display": {
    place: {"rotation": rotation, "translation": shift, "scale": [scale] * 3} for place, rotation, shift, scale in (
        ("gui", [30, 225, 0], [0, 0, 0], 0.625), ("ground", [0, 0, 0], [0, 3, 0], 0.25),
        ("fixed", [0, 0, 0], [0, 0, 0], 0.5), ("on_shelf", [0, 180, 0], [0, 0, 0], 1),
        ("thirdperson_righthand", [75, 45, 0], [0, 2.5, 0], 0.375),
        ("firstperson_righthand", [0, 45, 0], [0, 0, 0], 0.4), ("firstperson_lefthand", [0, 225, 0], [0, 0, 0], 0.4))}}


def ours(name):
    return f"{NS}:{name}"


def block_ref(name):
    return f"{NS}:block/{name}"


def cube(faces):
    """One full-size element; `faces` maps each side to a texture variable name."""
    return [{"from": [0, 0, 0], "to": [16, 16, 16], "faces": {s: {"texture": f"#{v}"} for s, v in faces.items()}}]


def copy_block_tex(src_rel, name):
    src = TE / "blocks" / src_rel
    g.copy_texture(src, ASSETS / "textures/block" / f"{name}.png")
    anim = src.with_name(src.name + ".mcmeta")  # animated sprites keep their frame metadata
    if anim.exists():
        shutil.copyfile(anim, ASSETS / "textures/block" / f"{name}.png.mcmeta")


def write_no_loot(b):
    # The block's glue drops its item itself (pre_remove_side_effects), so its loot table is empty or it drops twice.
    g.write(DATA / NS / "loot_table/blocks" / f"{b}.json", {"type": "minecraft:block", "pools": []})


def write_block_data(b, spec, states=None, default=None, light=None):
    data = {"template": spec["template"], "properties": {
        "hardness": spec["hard"], "explosion_resistance": spec["res"], "sounds": spec["sounds"],
        "requires_tool": spec["tier"] is not None}, "item": True,
        "state_properties": states or {}, "default_state": default or {}}
    if light:
        data["properties"] |= {"light": 0, "dynamic_light": True}  # as applied_energistics' lit blocks
        data["state_light"] = light
    if spec.get("light"):
        data["properties"]["light"] = spec["light"]
    g.write(DATA / NS / "horizon/block" / f"{b}.json", data)
    g.write(DATA / NS / "loot_table/blocks" / f"{b}.json", {"type": "minecraft:block", "pools": [
        {"rolls": 1, "entries": [{"type": "minecraft:item", "name": ours(b)}]}]})
    g.write(ASSETS / "items" / f"{b}.json", {"model": {"type": "minecraft:model", "model": block_ref(b)}})
    if spec["tier"]:
        HARVEST.append((b, spec["tier"]))
    LANG[f"block.{NS}.{b}"] = SIMPLE_BLOCKS.get(b) or MACHINES[b]
    TAB.append(ours(b))


def write_simple(b):
    if b.startswith("rockwool_"):
        # Vanilla wool per dye colour; TE's rockwool uses the vanilla wool icon (colour source UNSURE).
        colour = b[len("rockwool_"):]
        spec = dict(hard=0.8, res=10.0, sounds="minecraft:white_wool", template="minecraft:white_wool", tier=None)
        write_block_data(b, spec)
        g.write(ASSETS / "blockstates" / f"{b}.json", {"variants": {"": {"model": block_ref(b)}}})
        g.write(ASSETS / "models/block" / f"{b}.json", {"parent": "minecraft:block/cube_all",
                                                       "textures": {"all": f"minecraft:block/{colour}_wool"}})
        return
    spec = SIMPLE[b]
    write_block_data(b, spec)
    g.write(ASSETS / "blockstates" / f"{b}.json", {"variants": {"": {"model": block_ref(b)}}})
    if b.startswith("machine_frame"):
        # Every machine frame tier draws the same bottom, top and side sprites (Machine_Frame_*).
        for part in ("Bottom", "Top", "Side"):
            copy_block_tex(f"machine/Machine_Frame_{part}.png", f"machine_frame_{part.lower()}")
        tex = {"bottom": block_ref("machine_frame_bottom"), "top": block_ref("machine_frame_top"),
               "side": block_ref("machine_frame_side")}
        faces = {"down": "bottom", "up": "top", "north": "side", "south": "side", "east": "side", "west": "side"}
        g.write(ASSETS / "models/block" / f"{b}.json", {"textures": {"particle": tex["side"], **tex},
                                                       "elements": cube(faces)})
    else:
        copy_block_tex("glass/Glass_Hardened_Lumium.png" if b == "hardened_glass_illuminated"
                       else "glass/Glass_Hardened.png", b)
        g.write(ASSETS / "models/block" / f"{b}.json", {"parent": "minecraft:block/cube_all",
                                                       "textures": {"all": block_ref(b)}})


def machine_model(front):
    tex = {"bottom": block_ref("machine_bottom"), "top": block_ref("machine_top"),
           "front": block_ref(front), "side": block_ref("machine_side")}
    faces = {"down": "bottom", "up": "top", "north": "front", "south": "side", "east": "side", "west": "side"}
    return {"textures": {"particle": tex["side"], **tex}, "elements": cube(faces)}


def write_machine(m):
    title = m.title()
    copy_block_tex(f"machine/Machine_Face_{title}.png", f"{m}_face")
    copy_block_tex(f"machine/Machine_Active_{title}.png", f"{m}_face_active")
    g.write(ASSETS / "models/block" / f"{m}.json", machine_model(f"{m}_face"))
    g.write(ASSETS / "models/block" / f"{m}_active.json", machine_model(f"{m}_face_active"))
    variants = {}
    for active in ("false", "true"):
        for f in FACINGS:
            v = {"model": block_ref(m + ("_active" if active == "true" else ""))}
            if ROT[f]:
                v["y"] = ROT[f]
            variants[f"facing={f},active={active}"] = v
    g.write(ASSETS / "blockstates" / f"{m}.json", {"variants": variants})
    states = {"facing": {"type": "enum", "values": FACINGS}, "active": {"type": "boolean"}}
    light = {"property": "active", "values": {"true": LIGHT.get(m, 0), "false": 0}}
    write_block_data(m, dict(hard=5.0, res=15, sounds="minecraft:iron_block", template="minecraft:iron_block",
                             tier="iron"), states, {"facing": "north", "active": "false"}, light)
    write_no_loot(m)


def write_machine_item(i):
    g.write(DATA / NS / "horizon/item" / f"{i}.json", {"template": TEMPLATE_ITEM, "max_stack_size": 64,
                                                        "rarity": "common"})
    g.write(ASSETS / "items" / f"{i}.json", {"model": {"type": "minecraft:model", "model": f"{NS}:item/{i}"}})
    g.write(ASSETS / "models/item" / f"{i}.json", {"parent": "minecraft:item/generated",
                                                  "textures": {"layer0": f"{NS}:item/{i}"}})
    g.copy_texture(TE / MACHINE_ITEM_TEX[i], ASSETS / "textures/item" / f"{i}.png")
    LANG[f"item.{NS}.{i}"] = MACHINE_ITEMS[i]
    TAB.append(ours(i))


def shaped(name, pattern, key, result):
    g.recipe(name, {"type": "minecraft:crafting_shaped", "category": "misc", "pattern": pattern, "key": key,
                    "result": {"id": result, "count": 1}})


def write_recipes():
    shaped("machine_frame", ["IGI", "GXG", "IGI"],
           {"I": "#c:ingots/iron", "G": "minecraft:glass", "X": "#c:gears/tin"}, ours("machine_frame"))
    shaped("power_coil_gold", ["  R", " G ", "R  "],
           {"R": "minecraft:redstone", "G": "#c:ingots/gold"}, ours("power_coil_gold"))
    shaped("pneumatic_servo", [" I ", "GRG", " I "],
           {"I": "#c:ingots/iron", "G": "minecraft:glass", "R": "minecraft:redstone"}, ours("pneumatic_servo"))


def write_extra():
    shaped("machine_frame_hardened", ["IGI", " X ", "I I"],
           {"I": "#c:ingots/invar", "G": "#c:gears/electrum", "X": ours("machine_frame")}, ours("machine_frame_hardened"))
    shaped("machine_frame_reinforced", ["IGI", " X ", "I I"],
           {"I": "#c:glass_blocks/hardened", "G": "#c:gears/signalum", "X": ours("machine_frame_hardened")},
           ours("machine_frame_reinforced"))
    shaped("machine_frame_resonant", ["IGI", " X ", "I I"],
           {"I": "#c:ingots/silver", "G": "#c:gears/enderium", "X": ours("machine_frame_reinforced")},
           ours("machine_frame_resonant"))
    shaped("power_coil_silver", ["  R", " G ", "R  "],
           {"R": "minecraft:redstone", "G": "#c:ingots/silver"}, ours("power_coil_silver"))
    shaped("power_coil_electrum", ["R  ", " G ", "  R"],
           {"R": "minecraft:redstone", "G": "#c:ingots/electrum"}, ours("power_coil_electrum"))
    shaped("lock", [" S ", "SBS", "SSS"], {"S": "#c:nuggets/signalum", "B": "#c:ingots/bronze"}, ours("lock"))
    shaped("compressed_sawdust", ["###", "# #", "###"], {"#": "#c:dusts/wood"}, ours("compressed_sawdust"))
    g.smelt("compressed_sawdust_to_charcoal", ours("compressed_sawdust"), "minecraft:charcoal", 0.15)
    g.shapeless("fertilizer_8", ["#c:dusts/wood", "#c:dusts/wood", "#c:dusts/saltpeter", ours("slag")],
                ours("fertilizer"), 8)
    g.shapeless("fertilizer_32", ["#c:dusts/charcoal", "#c:dusts/saltpeter", ours("slag")], ours("fertilizer"), 32)
    g.shapeless("rich_fertilizer_8", ["#c:dusts/wood", "#c:dusts/wood", "#c:dusts/saltpeter", ours("rich_slag")],
                ours("rich_fertilizer"), 8)
    g.shapeless("rich_fertilizer_32", ["#c:dusts/charcoal", "#c:dusts/saltpeter", ours("rich_slag")],
                ours("rich_fertilizer"), 32)
    g.shapeless("gunpowder", ["#c:dusts/saltpeter", "#c:dusts/saltpeter", "#c:dusts/sulfur", "#c:dusts/coal"],
                "minecraft:gunpowder", 2)
    g.shapeless("gunpowder_charcoal", ["#c:dusts/saltpeter", "#c:dusts/saltpeter", "#c:dusts/sulfur",
                                       "#c:dusts/charcoal"], "minecraft:gunpowder", 2)
    g.smelt("slag_to_rockwool", ours("slag"), ours("rockwool_light_gray"), 0.0)  # wool meta 8
    for c in COLOURS:  # 8 rockwool of any colour around 1 dye
        g.recipe(f"rockwool_recolour_{c}", {"type": "minecraft:crafting_shaped", "category": "misc",
                                            "pattern": ["###", "#D#", "###"],
                                            "key": {"#": f"#{NS}:rockwool", "D": f"#c:dyes/{c}"},
                                            "result": {"id": ours(f"rockwool_{c}"), "count": 8}})
    # Machine recipes: the casing is "gear" + metal (ThermalExpansion#registerMachineOreDict, UseIngots default false).
    # The frame ore name "thermalexpansion:machineFrame" covers all four frames (BlockFrame#postInit).
    g.write(DATA / NS / "tags/item/machine_frame.json", {"values": [ours(f) for f in (
        "machine_frame", "machine_frame_hardened", "machine_frame_reinforced", "machine_frame_resonant")]})
    machines = [
        ("furnace", "minecraft:redstone", "minecraft:bricks", "#c:gears/copper"),
        ("pulverizer", "minecraft:piston", "minecraft:flint", "#c:gears/copper"),
        ("sawmill", "minecraft:iron_axe", "#minecraft:planks", "#c:gears/copper"),
        ("smelter", "minecraft:bucket", "#c:ingots/invar", "#c:gears/invar"),
        ("assembler", "minecraft:chest", "#c:gears/tin", "#c:gears/copper"),
    ]
    for m, x, y, casing in machines:
        shaped(m, [" X ", "YCY", "IPI"],
               {"X": x, "Y": y, "C": f"#{NS}:machine_frame", "I": casing, "P": ours("power_coil_gold")}, ours(m))
    g.shapeless("clay", [ours("slag"), ours("slag"), "minecraft:dirt", "minecraft:water_bucket"], "minecraft:clay_ball", 4)
    g.write(DATA / "c/tags/item/dusts/wood.json", {"values": [ours("sawdust")]})
    for kind in ("item", "block"):
        g.write(DATA / "c/tags" / kind / "glass_blocks/hardened.json",
                {"values": [ours("hardened_glass"), ours("hardened_glass_illuminated")]})
    for c in COLOURS:
        g.write(DATA / "c/tags/item/dyes" / f"{c}.json", {"values": [f"minecraft:{c}_dye", *ORE_DYES.get(c, [])]})
    g.write(DATA / NS / "tags/item/rockwool.json", {"values": [ours(f"rockwool_{c}") for c in COLOURS]})


def merge_lang():
    path = ASSETS / "lang/en_us.json"
    lang = json.loads(path.read_text(encoding="utf-8")) if path.exists() else {}
    lang.update(LANG)
    g.write(path, dict(sorted(lang.items())))


def merge_tab():
    path = DATA / NS / "horizon/creative_tab" / f"{NS}.json"
    tab = json.loads(path.read_text(encoding="utf-8"))
    tab["items"] = list(dict.fromkeys(tab["items"] + TAB))
    g.write(path, tab)


def merge_tag(path, values):
    cur = json.loads(path.read_text(encoding="utf-8"))["values"] if path.exists() else []
    g.write(path, {"values": list(dict.fromkeys(cur + values))})


def merge_mining():
    merge_tag(DATA / "minecraft/tags/block/mineable/pickaxe.json", [ours(b) for b, _ in HARVEST])
    for tier in ("stone", "iron", "diamond"):
        merge_tag(DATA / f"minecraft/tags/block/needs_{tier}_tool.json",
                  [ours(b) for b, t in HARVEST if t == tier])


def main():
    for src, name in (("Machine_Bottom", "machine_bottom"), ("Machine_Top", "machine_top"),
                      ("Machine_Side", "machine_side")):
        copy_block_tex(f"machine/{src}.png", name)
    for b in SIMPLE_BLOCKS:
        write_simple(b)
    for m in MACHINES:
        write_machine(m)
    g.copy_texture(TE / "gui/machine/Assembler.png", ASSETS / "textures/gui/assembler.png")
    g.write(DATA / NS / "horizon/menu/slots_21.json", {"slots": 21, "data_slots": 3})
    for i in MACHINE_ITEMS:
        write_machine_item(i)
    write_recipes()
    write_extra()
    merge_lang()
    merge_tab()
    merge_mining()
    recipes = len(list((DATA / NS / "recipe").glob("*.json")))
    print(f"blocks {len(SIMPLE_BLOCKS) + len(MACHINES)}, items {len(MACHINE_ITEMS)}, recipes {recipes}")
    print(f"problems {len(g.PROBLEMS)}")
    for p in g.PROBLEMS:
        print("  " + p)


if __name__ == "__main__":
    main()
