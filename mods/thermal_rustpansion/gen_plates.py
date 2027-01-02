#!/usr/bin/env python3
"""Writes the plates (and the two air blocks they make) under mods/thermal_rustpansion/content/: block JSON,
blockstates, models, textures, screens, menus, loot tables, mining tag, lang, creative tab and recipes.
The glue is hooks/src/glue/plates.rs.

    python mods/thermal_rustpansion/gen_plates.py
"""
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import gen_blocks as gb  # noqa: E402

g = gb.g
NS, DATA, ASSETS, TE = gb.NS, gb.DATA, gb.ASSETS, gb.TE
ours, block_ref = gb.ours, gb.block_ref

PLATES = {"plate_frame": "Plate Frame", "plate_signal": "Signalum Plate", "plate_impulse": "Impulse Plate",
          "plate_translocate": "Translocation Plate", "plate_charge": "Charge Plate",
          "plate_excursion": "Excursion Plate", "plate_teleport": "Teleportation Plate"}
FLUIDS = {"plate_signal": "redstone", "plate_impulse": "glowstone", "plate_translocate": "ender"}  # these are aimed
POWERED = ("plate_charge", "plate_excursion", "plate_teleport")  # keep their RF, so the glue drops them
MENUS = [p for p in PLATES if p != "plate_frame"]

# Directions in the engine's order; an opposite is the index ^ 1.
AIMS = ["down", "up", "north", "south", "west", "east"]
VEC = [(0, -1, 0), (0, 1, 0), (0, 0, -1), (0, 0, 1), (-1, 0, 0), (1, 0, 0)]
# The blockstate turn that lays the floor model (facing up) on each face.
TURNS = {"up": (0, 0), "down": (180, 0), "north": (90, 0), "south": (90, 180), "west": (90, 270), "east": (90, 90)}
T = 1 / 16
SHAPES = {"up": [0, 0, 0, 1, T, 1], "down": [0, 1 - T, 0, 1, 1, 1], "north": [0, 0, 1 - T, 1, 1, 1],
          "south": [0, 0, 0, 1, 1, T], "west": [1 - T, 0, 0, 1, 1, 1], "east": [0, 0, 0, T, 1, 1]}


def fix(alignment, v):
    """As thermal::plate::fix."""
    x, y, z = v
    return [(x, y, z), (x, -y, z), (x, z, y), (x, z, -y), (y, x, z), (-y, x, z)][alignment]


def turned(facing, v):
    """A model vector after the blockstate's x then y turn (vanilla's sense: x 90 takes up to north)."""
    x_turn, y_turn = TURNS[facing]
    x, y, z = v
    for _ in range(x_turn // 90):
        y, z = z, -y
    for _ in range(y_turn // 90):
        x, z = -z, x
    return (x, y, z)


def sprite_for(facing, aim):
    """The arrow sprite that, on the turned model, points where the plate's `aim` points."""
    want = fix(AIMS.index(facing) ^ 1, VEC[AIMS.index(aim)])
    return next(s for s, v in zip(AIMS, VEC) if turned(facing, v) == want)


def variant(facing, model):
    x, y = TURNS[facing]
    return {"model": block_ref(model)} | ({"x": x} if x else {}) | ({"y": y} if y else {})


def model(name, under, top):
    side = {"uv": [0, 15, 16, 16], "texture": "#bottom"}
    g.write(ASSETS / "models/block" / f"{name}.json", {
        **gb.AS_BLOCK,
        "textures": {"particle": block_ref("plate_bottom"), "bottom": block_ref("plate_bottom"),
                     "under": under, "top": block_ref(f"plate_top_{top}")},
        "elements": [
            {"from": [0, 0, 0], "to": [16, 1, 16], "faces": {
                "down": {"texture": "#bottom"}, "up": {"texture": "#under"},
                **{s: side for s in ("north", "south", "west", "east")}}},
            {"from": [0, 1.01, 0], "to": [16, 1.01, 16], "faces": {"up": {"texture": "#top"}}}]})


def block(b, spec):
    g.write(DATA / NS / "horizon/block" / f"{b}.json", spec)


def plate(b):
    aimed = b in FLUIDS
    spec = {"template": "minecraft:end_rod", "properties": {
        "hardness": 15.0, "explosion_resistance": 25.0, "sounds": "minecraft:iron_block",
        "requires_tool": False, "light": 0}, "item": True,
        "shapes": {"property": "facing", "values": {f: [box] for f, box in SHAPES.items()}},
        "collision_shapes": {"default": []},
        "default_state": {"facing": "up"}}
    if aimed:
        spec["state_properties"] = {"aim": {"type": "enum", "values": AIMS}}
        spec["default_state"]["aim"] = "up"
    block(b, spec)
    if aimed:
        under = f"{NS}:block/{FLUIDS[b]}_still"
        for aim in AIMS:
            model(f"{b}_{aim}", under, aim)
        model(b, under, "up")
        variants = {f"aim={aim},facing={f}": variant(f, f"{b}_{sprite_for(f, aim)}") for aim in sorted(AIMS, key="up".__ne__) for f in TURNS}
    else:
        model(b, block_ref("plate_bottom"), "circle")
        variants = {f"facing={f}": variant(f, b) for f in TURNS}
    g.write(ASSETS / "blockstates" / f"{b}.json", {"variants": variants})
    g.write(ASSETS / "items" / f"{b}.json", {"model": {"type": "minecraft:model", "model": block_ref(b)}})
    if b in POWERED:
        gb.write_no_loot(b)
    else:
        g.write(DATA / NS / "loot_table/blocks" / f"{b}.json", {"type": "minecraft:block", "pools": [
            {"rolls": 1, "entries": [{"type": "minecraft:item", "name": ours(b)}]}]})
    gb.LANG[f"block.{NS}.{b}"] = PLATES[b]
    gb.TAB.append(ours(b))
    gb.HARVEST.append((b, None))


def air(b, prop, values, default):
    block(b, {"template": "minecraft:structure_void", "properties": {
        "hardness": 0.0, "explosion_resistance": 0.0, "sounds": "minecraft:stone", "requires_tool": False},
        "item": False, "state_properties": {prop: {"type": "enum", "values": values}},
        "default_state": {prop: default}})
    g.write(ASSETS / "blockstates" / f"{b}.json", {"variants": {"": {"model": block_ref("plate_air")}}})
    gb.write_no_loot(b)
    gb.LANG[f"block.{NS}.{b}"] = "Plate Field"


def main():
    for src in ("Bottom", "Top_Circle", *(f"Top_{a.title()}" for a in AIMS)):
        gb.copy_block_tex(f"plate/Plate_{src}.png", f"plate_{src.lower()}")
    g.copy_texture(TE / "gui/plate/Plate.png", ASSETS / "textures/gui/plate.png")
    g.copy_texture(TE / "gui/plate/Teleport.png", ASSETS / "textures/gui/plate_teleport.png")
    for b in PLATES:
        plate(b)
    g.write(ASSETS / "models/block/plate_air.json", {"textures": {"particle": block_ref("plate_bottom")}})
    air("air_signal", "power", [str(i) for i in range(16)], "0")
    air("air_force", "facing", AIMS, "up")
    for b in MENUS:
        g.write(DATA / NS / "horizon/menu" / f"{b}.json", {"slots": 1, "data_slots": 11})
    gb.shaped("plate_frame", ["SGS", "I I", "SIS"],
              {"S": "#c:ingots/signalum", "G": "#c:glass_blocks/hardened", "I": "#c:ingots/invar"}, ours("plate_frame"))
    gb.shaped("plate_charge", ["EGE", "IPI", "ECE"],
              {"E": "#c:ingots/electrum", "G": "minecraft:diamond", "I": ours("power_coil_silver"),
               "P": ours("plate_signal"), "C": ours("power_coil_gold")}, ours("plate_charge"))
    gb.shaped("plate_excursion", ["EGE", "GPG", "ECE"],
              {"E": "#c:ingots/signalum", "G": "minecraft:quartz_block", "P": ours("plate_impulse"),
               "C": ours("power_coil_gold")}, ours("plate_excursion"))
    gb.shaped("plate_teleport", ["EIE", "IPI", "ECE"],
              {"E": "#c:ingots/enderium", "I": "#c:ingots/bronze", "P": ours("plate_translocate"),
               "C": ours("cell_hardened")}, ours("plate_teleport"))
    gb.merge_lang()
    gb.merge_tab()
    gb.merge_mining()
    print(f"plates {len(PLATES)}, problems {len(g.PROBLEMS)}")
    for p in g.PROBLEMS:
        print("  " + p)


if __name__ == "__main__":
    main()
