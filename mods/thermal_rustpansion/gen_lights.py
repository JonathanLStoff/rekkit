#!/usr/bin/env python3
"""Writes Thermal Rustpansion's three lights (BlockLight) under mods/thermal_rustpansion/content/: block, loot, item,
blockstate, model, texture, menu and recipe files, lang and the creative tab. The boxes here match lights.rs.

    python mods/thermal_rustpansion/gen_lights.py
"""
import shutil
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import gen_blocks as gb  # noqa: E402  (runs gen_blocks' main(), which runs gen_items' main())

g = gb.g
NS, DATA, ASSETS, ours = g.NS, g.DATA, g.ASSETS, gb.ours

LIGHTS = {"illuminator": "Illuminator", "lamp_lumium_radiant": "Radiant Lumium Lamp", "lamp_lumium": "Lumium Lamp"}
STYLES = [str(i) for i in range(9)]
FACINGS = ["up", "down", "north", "south", "west", "east"]
LEVELS = [str(i) for i in range(22)]  # 0-15 the light given; 16-21 dimmed, showing shade 0-5
# Boxes by style, lying on the floor, in texels.
FLOOR = [(0, 0, 0, 16, 16, 16), (1, 0, 1, 15, 2, 15), (6, 0, 6, 10, 2, 10), (5, 0, 5, 11, 7, 11),
         (6, 0, 0, 10, 2, 16), (7, 0, 7, 9, 10, 9), (6, 0, 4, 10, 2, 12), (6, 0, 6, 10, 16, 10), (0, 0, 0, 16, 8, 16)]
NO_COLLISION = {"2", "5"}
TORCH = "5"
WALL_Y = {"north": 0, "east": 90, "south": 180, "west": 270}


def turn_y(p):
    return (16 - p[2], p[1], p[0])


def face_to(p, facing):
    """A floor point turned as the blockstate turns the model."""
    x, y, z = p
    if facing == "up":
        return p
    if facing == "down":
        return (x, 16 - y, 16 - z)
    p = (x, z, 16 - y)
    for _ in range(WALL_Y[facing] // 90):
        p = turn_y(p)
    return p


def box(style, facing, turned):
    """The block units box of one state."""
    if style == TORCH and facing in WALL_Y:  # vanilla's wall torch box
        a, b = (5.5, 3, 11), (10.5, 13, 16)
        for _ in range(WALL_Y[facing] // 90):
            a, b = turn_y(a), turn_y(b)
    else:
        f = FLOOR[int(style)]
        a, b = f[:3], f[3:]
        if turned:
            a, b = turn_y(a), turn_y(b)
        a, b = face_to(a, facing), face_to(b, facing)
    return [min(a[i], b[i]) / 16 for i in range(3)] + [max(a[i], b[i]) / 16 for i in range(3)]


def element(f, texture, cull=False, rotation=None):
    faces = {}
    for side in gb_sides:
        faces[side] = {"texture": texture, "tintindex": 0} if texture == "#effect" else {"texture": texture}
        if cull:
            faces[side]["cullface"] = side
    e = {"from": list(f[:3]), "to": list(f[3:]), "faces": faces}
    if rotation:
        e["rotation"] = rotation
    return e


gb_sides = ["down", "up", "north", "south", "west", "east"]


def write_model(b, name, f, rotation=None, cull=False):
    lamp = b != "illuminator"
    textures = {"effect": f"{NS}:block/{'lamp_effect' if lamp else 'illuminator_effect'}"}
    textures["particle"] = textures["effect"]
    elements = [element(f, "#effect", cull, rotation)]
    if not lamp:
        textures["frame"] = f"{NS}:block/illuminator_frame"
        elements.append(element(f, "#frame", cull, rotation))
    g.write(ASSETS / "models/block" / f"{name}.json",
            {**gb.AS_BLOCK, "textures": textures, "elements": elements})


def write_models(b):
    for s in STYLES:
        f = FLOOR[int(s)]
        write_model(b, f"{b}_{s}", f, cull=s == "0")
    for s in ("4", "6"):
        a, z = turn_y(FLOOR[int(s)][:3]), turn_y(FLOOR[int(s)][3:])
        write_model(b, f"{b}_{s}_turned", [min(a[i], z[i]) for i in range(3)] + [max(a[i], z[i]) for i in range(3)])
    # The torch leaning on a north-facing wall, as vanilla's wall torch.
    write_model(b, f"{b}_5_wall", (7, 3.5, 15, 9, 13.5, 17),
                {"origin": [8, 3.5, 16], "axis": "x", "angle": -22.5})


def variant(b, style, facing, turned):
    if style == TORCH and facing in WALL_Y:
        v = {"model": f"{NS}:block/{b}_5_wall"}
        y = WALL_Y[facing]
    else:
        suffix = "_turned" if turned and style in ("4", "6") else ""
        v = {"model": f"{NS}:block/{b}_{style}{suffix}"}
        if facing == "down":
            v["x"] = 180
        elif facing in WALL_Y:
            v["x"] = 90
        y = WALL_Y.get(facing, 0)
    if y:
        v["y"] = y
    return v


def write_light(b):
    states = [(s, f, t) for s in STYLES for f in FACINGS for t in (False, True)]
    key = {(s, f, t): f"{s},{f},{str(t).lower()}" for s, f, t in states}
    props = ["style", "facing", "turned"]
    g.write(DATA / NS / "horizon/block" / f"{b}.json", {
        "template": "minecraft:glass", "item": True,
        "properties": {"hardness": 3.0, "explosion_resistance": 150, "sounds": "minecraft:glass",
                       "requires_tool": False, "light": 0, "dynamic_light": True},
        "state_properties": {"style": {"type": "enum", "values": STYLES},
                             "facing": {"type": "enum", "values": FACINGS},
                             "turned": {"type": "boolean"},
                             "level": {"type": "enum", "values": LEVELS}},
        "default_state": {"style": "0", "facing": "up", "turned": "false", "level": "0"},
        "state_light": {"properties": ["level"], "values": {n: int(n) if int(n) < 16 else 0 for n in LEVELS}},
        "shapes": {"properties": props, "values": {key[k]: [box(*k)] for k in states}},
        "collision_shapes": {"properties": props,
                             "values": {key[k]: [] if k[0] in NO_COLLISION else [box(*k)] for k in states}}})
    gb.write_no_loot(b)
    g.write(ASSETS / "blockstates" / f"{b}.json", {"variants": {
        f"style={s},facing={f},turned={str(t).lower()}": variant(b, s, f, t) for s, f, t in states}})
    write_models(b)
    g.write(ASSETS / "items" / f"{b}.json", {"model": {
        "type": "minecraft:select", "property": "minecraft:block_state", "block_state_property": "style",
        "cases": [{"when": s, "model": {"type": "minecraft:model", "model": f"{NS}:block/{b}_{s}"}}
                  for s in STYLES[1:]],
        "fallback": {"type": "minecraft:model", "model": f"{NS}:block/{b}_0"}}})
    gb.LANG[f"block.{NS}.{b}"] = LIGHTS[b]
    gb.TAB.append(ours(b))


def styled(b, style):
    """An ingredient that is the light in this style; the full block carries no block_state."""
    components = {"!minecraft:block_state": {}} if style == 0 else {"minecraft:block_state": {"style": str(style)}}
    return {"neoforge:ingredient_type": "neoforge:components", "items": ours(b), "components": components}


def write_recipes(b):
    # RecipeStyle(width, height, input style, output count, output style).
    for width, height, source, count, style in ((2, 1, 0, 2, 1), (1, 1, 0, 2, 2), (1, 2, 2, 2, 3), (3, 1, 7, 3, 4),
                                                (1, 2, 0, 4, 5), (2, 1, 2, 2, 6), (1, 3, 0, 3, 7), (3, 1, 0, 6, 8)):
        g.recipe(f"{b}_style_{style}", {
            "type": "minecraft:crafting_shaped", "category": "misc", "pattern": ["#" * width] * height,
            "key": {"#": styled(b, source)},
            "result": {"id": ours(b), "count": count,
                       "components": {"minecraft:block_state": {"style": str(style)}}}})


def main():
    tex = gb.TE / "blocks/light"
    for src, name in (("Illuminator_Effect", "illuminator_effect"), ("Illuminator_Frame", "illuminator_frame"),
                      ("Lamp_Effect", "lamp_effect")):
        out = ASSETS / "textures/block" / f"{name}.png"
        g.copy_texture(tex / f"{src}.png", out)
        if (tex / f"{src}.png.mcmeta").exists():
            shutil.copyfile(tex / f"{src}.png.mcmeta", out.with_name(out.name + ".mcmeta"))
    g.copy_texture(gb.TE / "gui/Light.png", ASSETS / "textures/gui/light.png")
    g.copy_texture(gb.TE / "gui/elements/Slider_Light.png", ASSETS / "textures/gui/slider_light.png")
    g.write(DATA / NS / "horizon/menu/light.json", {"slots": 1, "data_slots": 6})
    for b in LIGHTS:
        write_light(b)
        write_recipes(b)
    for b, material in (("lamp_lumium_radiant", "#c:ingots/lumium"), ("lamp_lumium", "#c:dusts/lumium")):
        g.recipe(b, {"type": "minecraft:crafting_shaped", "category": "misc", "pattern": [" L ", "GLG", " S "],
                     "key": {"L": material, "G": "#c:glass_blocks/hardened", "S": "#c:ingots/signalum"},
                     "result": {"id": ours(b), "count": 4}})
    gb.merge_lang()
    gb.merge_tab()
    print(f"lights {len(LIGHTS)}, problems {len(g.PROBLEMS)}")
    for p in g.PROBLEMS:
        print("  " + p)


if __name__ == "__main__":
    main()
