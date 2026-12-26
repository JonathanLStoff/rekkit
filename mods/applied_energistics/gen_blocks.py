"""Writes the Applied Energistics block content (no Rust) under mods/applied_energistics/content/.

Run: python mods/applied_energistics/gen_blocks.py
Sprites are sliced from gfx/block.png (16 x 16 cells, index = row * 16 + column). Model coordinates are 16ths.
"""
import itertools
import json
import shutil
from pathlib import Path

from PIL import Image

HERE = Path(__file__).resolve().parent
CONTENT = HERE / "content"
GFX = HERE.parents[1] / "assets" / "extracted" / "applied_energistics" / "appeng" / "gfx"
NS = "applied_energistics"
COLOURS = ["blue", "black", "white", "brown", "red", "yellow", "green"]
CABLE_CELL = [20, 31, 47, 63, 79, 95, 111]
DARK_CELL = [127, 143, 159, 175, 191, 207, 223]
HORIZONTAL = ["north", "east", "south", "west"]
FACINGS = HORIZONTAL + ["up", "down"]
SIDES = ["down", "up", "north", "south", "west", "east"]
OPP = {"down": "up", "up": "down", "north": "south", "south": "north", "east": "west", "west": "east"}
FACE_ROT = {"north": {}, "east": {"y": 90}, "south": {"y": 180}, "west": {"y": 270},
            "up": {"x": 270}, "down": {"x": 90}}
AXIS_ROT = {"y": {}, "x": {"x": 90, "y": 90}, "z": {"x": 90}}
BOOL = {"type": "boolean"}
BOOL_VALUES = ["false", "true"]
BASE = {"hardness": 1.9, "explosion_resistance": 5.0, "sounds": "minecraft:stone", "requires_tool": False}
SPRITES = {}  # texture name -> sprite cell
MODELS = {}  # model name -> model JSON (assets/.../models/block)
BLOCKS = []  # (id, block data, blockstate, item model or None, loot table or None)
MENUS = {"terminal": 45, "crafting_terminal": 37, "chest": 64, "drive": 10, "controller": 2, "patterns": 54,
         "interface": 25, "crafting": 1, "monitor": 55, "encoder": 11, "preformatter": 55, "bus": 8,
         "storage_bus": 54, "io_port": 12, "emitter": 1, "wireless": 1, "grinder": 7, "chamber": 54, "priority": 0}
# The last slot of each menu carries its numbers (hooks/src/glue/windows.rs).
MENUS = {menu: slots + 1 for menu, slots in MENUS.items()}
FULL = [0, 0, 0, 1, 1, 1]
WALL, TOP, BOT = ("block_side", 5), ("block_top", 6), ("block_bottom", 0)
DEPTHS = [0.076, 0.152, 0.228, 0.304]
TIP_HALF = {"import_bus": [0.30, 0.25, 0.20, 0.15], "export_bus": [0.10, 0.15, 0.20, 0.25],
            "storage_bus": [0.50, 0.45, 0.30, 0.15]}
SIDE_STATES = {s: BOOL_VALUES for s in SIDES}


def write(path, obj):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(obj, indent=2) + "\n", encoding="utf-8")


def tx(name, cell):
    SPRITES[name] = cell
    return f"{NS}:block/{name}"


def ref(name):
    return f"{NS}:block/{name}"


SHEATH = tx("cable_sheath", 17)
RUN = tx("cable_run", 101)
TORCH = {"true": tx("torch_lit", 34), "false": tx("torch_unlit", 50)}
TORCH_BOX = [0.4375, 0.4375, 0, 0.5625, 0.5625, 0.5]
SHAFT = [0.46, 0, 0.46, 0.54, 0.5, 0.54]
HANDLE = [0.46, 0.5, 0.1, 0.54, 0.58, 0.54]


def U(var):
    return dict.fromkeys(SIDES, var)


def box_of(side, start, half):
    """Box (fractions) from `start` out from the centre to the edge at `side`, half-width `half`."""
    lo, hi, a, b = 0.5 - half, 0.5 + half, 0.5 + start, 0.5 - start
    return {"down": [lo, 0, lo, hi, b, hi], "up": [lo, a, lo, hi, 1, hi],
            "north": [lo, lo, 0, hi, hi, b], "south": [lo, lo, a, hi, hi, 1],
            "west": [0, lo, lo, b, hi, hi], "east": [a, lo, lo, 1, hi, hi]}[side]


def core(half):
    return [0.5 - half] * 3 + [0.5 + half] * 3


def prim(box, vars_):
    """Element from a fractional box; vars_ maps each side to a texture variable name."""
    return {"from": [round(v * 16, 4) for v in box[:3]], "to": [round(v * 16, 4) for v in box[3:]],
            "faces": {s: {"texture": f"#{v}"} for s, v in vars_.items()}}


def model(elements, textures, cut=False):
    out = {"textures": {"particle": next(iter(textures.values())), **textures}, "elements": elements}
    return {"render_type": "minecraft:cutout", **out} if cut else out


def faces(**kw):
    """Sprites per side: walls WALL, top TOP, bottom BOT unless given (side=(name, cell))."""
    base = {"north": WALL, "south": WALL, "east": WALL, "west": WALL, "up": TOP, "down": BOT}
    return base | kw


def allf(sprite):
    return dict.fromkeys(SIDES, sprite)


def cube(name, face_map):
    MODELS[name] = model([prim(FULL, U_SIDE)], {s: tx(n, c) for s, (n, c) in face_map.items()})
    return name


U_SIDE = {s: s for s in SIDES}


def part(model_name, when=None, rot=None):
    p = {"apply": {"model": ref(model_name)} | (rot or {})}
    if when:
        p["when"] = when
    return p


def variants(states, fn):
    out = {}
    for combo in itertools.product(*states.values()):
        c = dict(zip(states, combo))
        name, rot = fn(c)
        out[",".join(f"{k}={v}" for k, v in c.items())] = {"model": ref(name)} | rot
    return out


def fixed(name):
    return lambda c: (name, {})


def add_block(bid, props, states, variant_map=None, multipart=None, shapes=None, light=None,
              item=True, item_model=None, loot=None):
    p = BASE | props
    data = {"template": "minecraft:glass", "properties": p, "item": item,
            "state_properties": {k: BOOL if v == BOOL_VALUES else {"type": "enum", "values": v}
                                 for k, v in states.items()},
            "default_state": {k: v[0] for k, v in states.items()}}
    if light:
        p |= {"light": 0, "dynamic_light": True}
        data["state_light"] = {"property": light, "values": {"true": 7, "false": 0}}
    if shapes:
        data["shapes"] = shapes
    state = {"multipart": multipart} if multipart is not None else {"variants": variant_map}
    if item and item_model is None:
        default_key = ",".join(f"{k}={v[0]}" for k, v in states.items())
        item_model = state["variants"][default_key]["model"]
    BLOCKS.append((bid, data, state, item_model if item else None, loot))


def self_loot(bid):
    return {"type": "minecraft:block", "pools": [{"rolls": 1, "entries": [
        {"type": "minecraft:item", "name": f"{NS}:{bid}"}]}]}


QUARTZ_LOOT = {"type": "minecraft:block", "pools": [{"rolls": 1, "entries": [{"type": "minecraft:alternatives", "children": [
    {"type": "minecraft:item", "condition": "minecraft:tool/can_silk_touch", "name": f"{NS}:quartz_ore"},
    {"type": "minecraft:item", "name": f"{NS}:quartz_crystal", "modifier": [
        {"type": "minecraft:apply_bonus", "enchantment": "minecraft:fortune",
         "formula": "minecraft:uniform_bonus_count", "parameters": {"bonusMultiplier": 1}},
        {"type": "minecraft:explosion_decay"}]},
    {"type": "minecraft:item", "name": f"{NS}:quartz_dust", "modifier": [
        {"type": "minecraft:set_count", "count": {"type": "minecraft:uniform", "min": 0, "max": 2}},
        {"type": "minecraft:apply_bonus", "enchantment": "minecraft:fortune",
         "formula": "minecraft:uniform_bonus_count", "parameters": {"bonusMultiplier": 1}},
        {"type": "minecraft:explosion_decay"}]}]}]}]}


def build_cubes():
    cube("pattern_provider", faces(north=("pattern_provider_side", 19), south=("pattern_provider_side", 19),
                                   east=("pattern_provider_side", 19), west=("pattern_provider_side", 19)))
    add_block("pattern_provider", {}, {"complete": BOOL_VALUES},
              variants({"complete": BOOL_VALUES}, fixed("pattern_provider")))
    for lvl in range(6):
        cube(f"controller_level_{lvl}", faces(north=(f"controller_front_{lvl}", 8 + lvl)))
    ctl = {"facing": HORIZONTAL, "level": [str(i) for i in range(6)]}
    add_block("controller", {}, ctl, variants(ctl, lambda c: (f"controller_level_{c['level']}", FACE_ROT[c["facing"]])))
    cube("drive", faces(north=("drive_front", 7), west=("drive_side", 24)))
    add_block("drive", {}, {"facing": HORIZONTAL},
              variants({"facing": HORIZONTAL}, lambda c: ("drive", FACE_ROT[c["facing"]])))
    cube("pattern_encoder", faces(up=("pattern_encoder_top", 16)))
    add_block("pattern_encoder", {}, {}, variants({}, fixed("pattern_encoder")))
    cube("wireless_access_point", allf(("wireless_access_point", 21)))
    add_block("wireless_access_point", {}, {}, variants({}, fixed("wireless_access_point")))
    cube("chest", faces(north=("chest_front", 1), south=("chest_side", 2), east=("chest_side", 2),
                        west=("chest_side", 2), up=("chest_top", 3)))
    cube("chest_cell", faces(north=("chest_front", 1), south=("chest_side", 2), east=("chest_side", 2),
                             west=("chest_side", 2), up=("chest_top_cell", 4)))
    chest = {"facing": HORIZONTAL, "cell": BOOL_VALUES}
    add_block("chest", {}, chest, variants(chest, lambda c: ("chest_cell" if c["cell"] == "true" else "chest",
                                                              FACE_ROT[c["facing"]])))
    cube("interface", allf(("interface", 14)))
    add_block("interface", {}, {}, variants({}, fixed("interface")))
    cube("preformatter", faces(up=("preformatter_top", 22)))
    add_block("preformatter", {}, {}, variants({}, fixed("preformatter")))
    io = ("io_port_side", 52)
    cube("io_port", faces(north=io, south=io, east=io, west=io, up=("io_port_top", 53)))
    add_block("io_port", {}, {}, variants({}, fixed("io_port")))
    cube("crafting_cpu", allf(("crafting_cpu", 18)))
    add_block("crafting_cpu", {}, {"complete": BOOL_VALUES}, variants({"complete": BOOL_VALUES}, fixed("crafting_cpu")))
    cube("heat_vent", allf(("heat_vent", 35)))
    cube("heat_vent_complete", allf(("heat_vent_complete", 51)))
    cube("containment_wall", allf(("containment_wall", 37)))
    cube("containment_wall_complete", allf(("containment_wall_complete", 36)))
    for bid, plain, done in (("heat_vent", "heat_vent", "heat_vent_complete"),
                             ("containment_wall", "containment_wall", "containment_wall_complete")):
        axis = {"complete": BOOL_VALUES, "axis": ["y", "x", "z"]}
        add_block(bid, {}, axis, variants(axis, lambda c, p=plain, d=done: (
            d if c["complete"] == "true" else p, AXIS_ROT[c["axis"]])))
    cube("quartz_ore", allf(("quartz_ore", 32)))
    add_block("quartz_ore", {"hardness": 3.5}, {}, variants({}, fixed("quartz_ore")), loot=QUARTZ_LOOT)
    gs = ("grindstone_side", 48)
    cube("quartz_grindstone", faces(north=("grindstone_front", 64), south=gs, east=gs, west=gs,
                                    up=("grindstone_top", 49), down=("grindstone_bottom", 65)))
    add_block("quartz_grindstone", {"hardness": 3.5}, {"facing": HORIZONTAL},
              variants({"facing": HORIZONTAL}, lambda c: ("quartz_grindstone", FACE_ROT[c["facing"]])))


def build_screens():
    def screen(bid, role, cell_of, upgraded=False):
        states = {"facing": FACINGS, "color": COLOURS, "powered": BOOL_VALUES}
        if upgraded:
            states["upgraded"] = BOOL_VALUES
        for ci, col in enumerate(COLOURS):
            for up in (BOOL_VALUES if upgraded else ["false"]):
                suffix = "_upgraded" if up == "true" else ""
                cube(f"{bid}_{col}{suffix}", faces(north=(f"{col}_{role}{suffix}", cell_of(ci, up == "true"))))

        def fn(c):
            suffix = "_upgraded" if c.get("upgraded") == "true" else ""
            return f"{bid}_{c['color']}{suffix}", FACE_ROT[c["facing"]]
        add_block(bid, {}, states, variants(states, fn), light="powered")

    screen("access_terminal", "terminal", lambda ci, u: 15 if ci == 0 else ci * 16 + 14)
    screen("crafting_terminal", "crafting_terminal", lambda ci, u: ci * 16 + 23)
    screen("crafting_monitor", "crafting_monitor", lambda ci, u: ci * 16 + 70)
    screen("storage_monitor", "storage_monitor", lambda ci, u: ci * 16 + (125 if u else 126), upgraded=True)


def arm_terms(side):
    """Joined `side` while the cable is not a straight run through it."""
    return [{side: "true", OPP[side]: "false"}] + [
        {side: "true", p: "true"} for p in SIDES if p not in (side, OPP[side])]


NOT_STRAIGHT = ([{s: "true", OPP[s]: "false"} for s in SIDES] + [dict.fromkeys(SIDES, "false")]
                + [{a: "true", OPP[a]: "true", b: "true", OPP[b]: "true"} for a, b in
                   (("down", "north"), ("down", "east"), ("north", "east"))]
                + [dict.fromkeys(SIDES, "true")])


def side_shapes(facing=False):
    props = SIDES + (["facing"] if facing else [])
    kinds = [BOOL_VALUES] * 6 + ([FACINGS] if facing else [])
    values = {}
    for combo in itertools.product(*kinds):
        boxes = [core(0.18)] + [box_of(s, 0, 0.18) for s, v in zip(SIDES, combo) if v == "true"]
        if facing:
            boxes.append(box_of(combo[6], 0, 0.18))
        values[",".join(combo)] = [[round(v, 4) for v in b] for b in boxes]
    return {"properties": props, "values": values}


def colour_parts(prefix, main, base):
    """Core and, per joined side, a colour arm (half 0.11) and a sheath arm (sprite 17, half 0.18)."""
    MODELS[f"{prefix}_core"] = model([prim(core(0.11), U("main")), prim(core(0.18), U("sheath"))],
                                     {"main": main, "sheath": SHEATH}, True)
    parts = [part(f"{prefix}_core", base or None)]
    for s in SIDES:
        MODELS[f"{prefix}_arm_{s}"] = model([prim(box_of(s, 0, 0.11), U("main"))], {"main": main}, True)
        MODELS[f"{prefix}_sheath_{s}"] = model([prim(box_of(s, 0.06, 0.18), U("sheath"))], {"sheath": SHEATH}, True)
        parts += [part(f"{prefix}_arm_{s}", base | {s: "true"}), part(f"{prefix}_sheath_{s}", base | {s: "true"})]
    return parts


def run_item(bid, main, half):
    """Item model: a straight piece along x."""
    name = f"{bid}_item"
    MODELS[name] = model([prim(box_of("east", -0.5, half), U("main")),
                          prim(box_of("east", -0.5, 0.18), U("sheath"))], {"main": main, "sheath": SHEATH}, True)
    return ref(name)


def plain_parts():
    parts = []
    for name, side in (("y", "up"), ("z", "south"), ("x", "east")):
        MODELS[f"cable_run_{name}"] = model([prim(box_of(side, -0.5, 0.18), U("main"))], {"main": RUN}, True)
    MODELS["cable_core"] = model([prim(core(0.18), U("sheath"))], {"sheath": SHEATH}, True)
    parts.append(part("cable_core", {"OR": NOT_STRAIGHT}))
    for a, b, name in (("down", "up", "y"), ("north", "south", "z"), ("east", "west", "x")):
        when = {a: "true", b: "true"} | {s: "false" for s in SIDES if s not in (a, b)}
        parts.append(part(f"cable_run_{name}", when))
    for s in SIDES:
        MODELS[f"cable_arm_{s}"] = model([prim(box_of(s, 0, 0.14), U("sheath"))], {"sheath": SHEATH}, True)
        MODELS[f"cable_wide_{s}"] = model([prim(box_of(s, 0.2, 0.18), U("sheath"))], {"sheath": SHEATH}, True)
        parts += [part(f"cable_arm_{s}", {"OR": arm_terms(s)}), part(f"cable_wide_{s}", {"OR": arm_terms(s)})]
    return parts


def build_cables():
    cable_shapes = side_shapes()
    parts = []
    for ci, col in enumerate(COLOURS):
        bid = f"{col}_cable"
        main = tx(bid, CABLE_CELL[ci])
        add_block(bid, {}, SIDE_STATES, multipart=colour_parts(bid, main, {}), shapes=cable_shapes,
                  item_model=run_item(bid, main, 0.11))
    dark = []
    for ci, col in enumerate(COLOURS):
        for lit in BOOL_VALUES:
            main = tx(f"{col}_cable", CABLE_CELL[ci]) if lit == "true" else tx(f"dark_cable_{col}", DARK_CELL[ci])
            dark += colour_parts(f"dark_cable_{col}_{lit}", main, {"color": col, "lit": lit})
    add_block("dark_cable", {}, {"color": COLOURS, "lit": BOOL_VALUES} | SIDE_STATES, multipart=dark,
              shapes=cable_shapes, item_model=run_item("dark_cable", tx("dark_cable_blue", DARK_CELL[0]), 0.11))
    add_block("cable", {}, SIDE_STATES, multipart=plain_parts(), shapes=cable_shapes,
              item_model=ref("cable_run_x"))
    bus_shapes = side_shapes(facing=True)
    for bid, halves in TIP_HALF.items():
        boxes = [prim([0.5 - h, 0.5 - h, d - 0.076, 0.5 + h, 0.5 + h, d + 0.076], U("tip")) for d, h in zip(DEPTHS, halves)]
        MODELS[f"{bid}_tip"] = model(boxes, {"tip": tx("interface", 14)}, True)
        tips = [part(f"{bid}_tip", {"facing": f}, FACE_ROT[f]) for f in FACINGS]
        parts = []
        for ci, col in enumerate(COLOURS):
            parts += colour_parts(f"{bid}_{col}", tx(f"{col}_cable", CABLE_CELL[ci]), {"color": col})
        parts = [tips[0]] + parts + tips[1:]  # the first part is the one the north-facing default shows
        add_block(bid, {}, {"facing": FACINGS, "color": COLOURS} | SIDE_STATES, multipart=parts,
                  shapes=bus_shapes, item_model=run_item(bid, tx("blue_cable", CABLE_CELL[0]), 0.11))
    bid = "level_emitter"
    parts = [part(f"{bid}_core")]
    MODELS[f"{bid}_core"] = model([prim(core(0.18), U("sheath"))],
                                  {"sheath": SHEATH}, True)
    for s in SIDES:
        MODELS[f"{bid}_arm_{s}"] = model([prim(box_of(s, 0, 0.18), U("sheath"))], {"sheath": SHEATH}, True)
        parts.append(part(f"{bid}_arm_{s}", {s: "true"}))
    for lit in BOOL_VALUES:
        MODELS[f"{bid}_torch_{lit}"] = model([prim(TORCH_BOX, U("main"))], {"main": TORCH[lit]}, True)
        parts += [part(f"{bid}_torch_{lit}", {"facing": f, "lit": lit}, FACE_ROT[f]) for f in FACINGS]
    add_block(bid, {}, {"facing": FACINGS, "color": COLOURS, "lit": BOOL_VALUES} | SIDE_STATES, multipart=parts,
              shapes=bus_shapes, item_model=run_item(bid, SHEATH, 0.18))


def build_crank():
    MODELS["crank_even"] = model([prim(SHAFT, U("main")), prim(HANDLE, U("main"))], {"main": tx("crank", 80)})
    odd = dict(prim(HANDLE, U("main")), rotation={"origin": [8, 8, 8], "axis": "y", "angle": 45})
    MODELS["crank_odd"] = model([prim(SHAFT, U("main")), odd], {"main": tx("crank", 80)})
    turn = {"turn": [str(i) for i in range(8)]}
    variant_map = {}
    for n in range(8):
        name, y = ("crank_even", (n // 2) * 90) if n % 2 == 0 else ("crank_odd", ((n - 1) // 2) * 90)
        variant_map[f"turn={n}"] = {"model": ref(name)} | ({"y": y} if y else {})
    loot = {"type": "minecraft:block", "pools": [{"rolls": 1, "entries": [
        {"type": "minecraft:item", "name": f"{NS}:wooden_crank"}]}]}
    add_block("crank_top", {}, turn, variant_map, shapes={"default": [[0.18, 0, 0.18, 0.82, 0.6, 0.82]]},
              item=False, loot=loot)


def write_all():
    data_dir, asset_dir = CONTENT / "data" / NS, CONTENT / "assets" / NS
    for bid, data, state, item_model, loot in BLOCKS:
        write(data_dir / "horizon" / "block" / f"{bid}.json", data)
        write(asset_dir / "blockstates" / f"{bid}.json", state)
        if item_model:
            write(asset_dir / "items" / f"{bid}.json", {"model": {"type": "minecraft:model", "model": item_model}})
        write(data_dir / "loot_table" / "blocks" / f"{bid}.json", loot or self_loot(bid))
    for name, obj in MODELS.items():
        write(asset_dir / "models" / "block" / f"{name}.json", obj)
    for name, slots in MENUS.items():
        write(data_dir / "horizon" / "menu" / f"{name}.json", {"slots": slots, "data_slots": 8})
    sheet = Image.open(GFX / "block.png").convert("RGBA")
    (asset_dir / "textures" / "block").mkdir(parents=True, exist_ok=True)
    for name, cell in SPRITES.items():
        x, y = cell % 16 * 16, cell // 16 * 16
        sheet.crop((x, y, x + 16, y + 16)).save(asset_dir / "textures" / "block" / f"{name}.png")
    (asset_dir / "textures" / "gui").mkdir(parents=True, exist_ok=True)
    for src in (GFX / "gui").glob("*.png"):
        shutil.copy(src, asset_dir / "textures" / "gui" / src.name.lower())


def main():
    build_cubes()
    build_screens()
    build_cables()
    build_crank()
    write_all()
    print(f"blocks={len(BLOCKS)} models={len(MODELS)} sprites={len(SPRITES)}")


if __name__ == "__main__":
    main()
