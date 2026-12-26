def write_bore(metal):
    return write_bore_block(f"cart_bore_{metal}", f"carts/tunnel_bore_{metal}.png", True)


def write_bare_bore():
    # cart_bore: the body with no head (RenderTunnelBore with setRenderBoreHead(false)), used while slot 0 is empty
    return write_bore_block("cart_bore", "carts/tunnel_bore_iron.png", False)


def write_bore_block(bid, source, head):
    ref, (tw, th) = copy_sprite(source, bid)
    textures = {"tex": ref}
    everything = [(*p, "tex") for p in BORE_PARTS] + [(*p, "tex") for p in FURNACE["true"] + FURNACE["false"]]
    fitted = fit([(p[0], p[1], p[2], p[3]) for p in everything] + [(*HEAD[:2], HEAD[2], HEAD[3])])
    models, variants = {}, {}
    for state in ("false", "true"):
        parts = [(*p, "tex") for p in BORE_PARTS + FURNACE[state] + ([HEAD] if head else [])]
        name = f"{bid}_{'active' if state == 'true' else 'idle'}"
        models[name] = model_of(parts, textures, tw, th, fitted)
        variants[f"active={state}"] = {"model": f"{NS}:block/{name}"}
    write_block(bid, {"active": ["false", "true"]}, variants, models)
    return fitted


#!/usr/bin/env python3
"""Write the cart display blocks and the chest loot list.

A Railcraft cart is the game's minecart with our block shown in it (minecart_set_custom_display_block). Each block
here has no item (`"item": false`) and no loot table:
  cart_anchor, cart_anchor_personal  the anchor blocks; sides from machines.png (EnumMachineAlpha WORLD_ANCHOR and
                                     PERSONAL_ANCHOR arrays), no ticket shows index 6 on top and bottom
  cart_bore_iron|steel|diamond       tunnel bore hull with its head (carts.md section 8), active and idle states
  cart_bore                          the same hull with no head, shown while the bore has none
  cart_locomotive                    steam locomotive (carts.md section 8), three texture passes, one model

  cart_tank, cart_gift               one cell of railcraft.png each (carts.md section 8)
  cart_energy                        the BatBox, MFE and MFSU carts when IC2 is not loaded

  cart_track_relayer, cart_undercutter  the maintenance carts: cube per face (FACE_CARTS), light lit=true/false (209/210),
                                     base 211; the boxes are approximated above the cube, not Java's offsets

Not written: the carts that show a vanilla block (chest, furnace, TNT, pumpkin, work).

The chest loot list (registry.md section 4.4) goes to mods/railcraft/chest_loot.json: no finished mod adds to
vanilla chests with data, so the list is for code.

    python gen_carts.py
"""
import json
import sys
from pathlib import Path

from PIL import Image

MOD = Path(__file__).resolve().parent
ROOT = MOD.parents[1]
sys.path.insert(0, str(MOD))
from names import BLOCKS, ITEMS  # noqa: E402

NS = "railcraft"
ASSETS = MOD / "content" / "assets" / NS
DATA = MOD / "content" / "data" / NS
TEX = ROOT / "assets/extracted/railcraft/railcraft/client/textures"
PROBLEMS = []


def write(path, obj):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(obj, indent=2) + "\n", encoding="utf-8")


def copy_sprite(src, name):
    """Copy a sheet as a block sprite; returns its reference and size."""
    dst = ASSETS / "textures/block" / f"{name}.png"
    dst.parent.mkdir(parents=True, exist_ok=True)
    img = Image.open(TEX / src).convert("RGBA")
    img.save(dst)
    return f"{NS}:block/{name}", img.size


def machine_sprite(cell):
    """Cell of machines.png, already written by gen_blocks.py as block/machines_<cell>."""
    return f"{NS}:block/machines_{cell}"


def box_faces(u, v, w, h, d, tex, tw, th):
    """The six faces of a box at texture offset (u, v) of a tw x th sheet, unwrapped the way ModelBox does.
    Block faces: west = ModelBox right, east = left, north = front, south = back, up = top, down = bottom."""
    def uv(x0, y0, x1, y1):
        return [round(x0 * 16 / tw, 4), round(y0 * 16 / th, 4), round(x1 * 16 / tw, 4), round(y1 * 16 / th, 4)]
    rects = {
        "west": (u, v + d, u + d, v + d + h),
        "north": (u + d, v + d, u + d + w, v + d + h),
        "east": (u + d + w, v + d, u + 2 * d + w, v + d + h),
        "south": (u + 2 * d + w, v + d, u + 2 * d + 2 * w, v + d + h),
        "up": (u + d, v, u + d + w, v + d),
        "down": (u + d + w, v, u + d + 2 * w, v + d),
    }
    return {face: {"uv": uv(*rect), "texture": f"#{tex}"} for face, rect in rects.items()}


def fit(parts):
    """Scale (at most 1) and centre of the parts' boxes, so the model lies in -16..32 on each axis, centred on 8."""
    lo = [min(p[2][i] for p in parts) for i in range(3)]
    hi = [max(p[2][i] + p[3][i] for p in parts) for i in range(3)]
    span = max(hi[i] - lo[i] for i in range(3))
    return min(1.0, 48 / span), [(lo[i] + hi[i]) / 2 for i in range(3)]


def model_of(parts, textures, tw, th, fitted):
    """parts: (u, v, min corner, size, texture variable). Returns a block model dict."""
    scale, centre = fitted
    elements = []
    for u, v, mn, size, var in parts:
        frm = [round(scale * (mn[i] - centre[i]) + 8, 4) for i in range(3)]
        to = [round(scale * (mn[i] + size[i] - centre[i]) + 8, 4) for i in range(3)]
        elements.append({"from": frm, "to": to, "faces": box_faces(u, v, *size, var, tw, th)})
    return {"textures": {"particle": next(iter(textures.values())), **textures}, "elements": elements}


def write_block(bid, states, variants, models):
    props = {k: ({"type": "boolean"} if vals == ["false", "true"] else {"type": "enum", "values": vals})
             for k, vals in states.items()}
    data = {"template": "minecraft:glass",
            "properties": {"hardness": 2, "explosion_resistance": 9, "sounds": "minecraft:iron_block",
                           "requires_tool": False},
            "item": False}
    if states:
        data["state_properties"] = props
        data["default_state"] = {k: vals[0] for k, vals in states.items()}
    write(DATA / "horizon/block" / f"{bid}.json", data)
    write(ASSETS / "blockstates" / f"{bid}.json", {"variants": variants})
    for name, obj in models.items():
        write(ASSETS / "models/block" / f"{name}.json", obj)


# ---- tunnel bore (carts.md section 8): u, v, min corner, size; the furnace is idle or active --------------------
BORE_PARTS = [
    (0, 0, (-40, 3, -8), (80, 2, 16)),  # base
    (0, 18, (6, -21, -12), (42, 24, 24)),  # rear
    (96, 18, (-50, -40, -24), (32, 43, 48)),  # boreFrame
    (99, 112, (-18, -29, -16), (24, 32, 32)),  # furnaceBox
    (74, 66, (-8, -35, 13), (4, 16, 4)),  # stack
    (74, 66, (-8, -35, -17), (4, 16, 4)),
]
FURNACE = {
    "false": [(0, 66, (-14, -19, 16), (16, 16, 2)), (0, 66, (-14, -19, -18), (16, 16, 2))],
    "true": [(37, 66, (-14, -19, 16), (16, 16, 2)), (37, 66, (-14, -19, -18), (16, 16, 2))],
}
HEAD = (59, 78, (-52, -16, -16), (2, 32, 32))  # drawn with the head's own texture; its spin is not modelled

# ---- steam locomotive (carts.md section 8): three passes over loco_steam_1..3.png (128 x 64) -------------------
LOCO_PARTS = [
    (1, 23, (-20, -5, -16), (23, 2, 16)),  # wheels
    (1, 1, (-21, -7, -17), (25, 2, 18)),  # frame
    (67, 38, (-20, -18, -15), (16, 11, 14)),  # boiler
    (81, 8, (-4, -19, -16), (7, 12, 16)),  # cab
    (1, 43, (-22, -8, -14), (3, 5, 12)),  # cowcatcher
    (49, 43, (-17, -24, -10), (4, 6, 4)),  # stack
    (23, 43, (-11, -20, -11), (6, 2, 6)),  # dome
]


def write_bore(metal):
    ref, (tw, th) = copy_sprite(f"carts/tunnel_bore_{metal}.png", f"cart_bore_{metal}")
    textures = {"tex": ref}
    everything = [(*p, "tex") for p in BORE_PARTS] + [(*p, "tex") for p in FURNACE["true"] + FURNACE["false"]]
    fitted = fit([(p[0], p[1], p[2], p[3]) for p in everything] + [(*HEAD[:2], HEAD[2], HEAD[3])])
    models, variants = {}, {}
    for state in ("false", "true"):
        parts = [(*p, "tex") for p in BORE_PARTS + FURNACE[state] + [HEAD]]
        name = f"cart_bore_{metal}_{'active' if state == 'true' else 'idle'}"
        models[name] = model_of(parts, textures, tw, th, fitted)
        variants[f"active={state}"] = {"model": f"{NS}:block/{name}"}
    write_block(f"cart_bore_{metal}", {"active": ["false", "true"]}, variants, models)
    return fitted


def write_locomotive():
    passes = [("loco_steam_1.png", "cart_loco_steam_1"), ("loco_steam_2.png", "cart_loco_steam_2"),
              ("loco_steam_3.png", "cart_loco_steam_3")]
    textures, (tw, th) = {}, (128, 64)
    for i, (src, name) in enumerate(passes, 1):
        textures[f"p{i}"], (tw, th) = copy_sprite(f"carts/{src}", name)
    parts = [(*p, f"p{i}") for i in range(1, 4) for p in LOCO_PARTS]
    fitted = fit(LOCO_PARTS)
    model = model_of(parts, textures, tw, th, fitted)
    write_block("cart_locomotive", {}, {"": {"model": f"{NS}:block/cart_locomotive"}}, {"cart_locomotive": model})
    return fitted


# ---- anchors: a full cube, top and bottom from the ticket state -----------------------------------------------
ANCHORS = {
    # id: (ticket cell top/bottom, no-ticket cell top/bottom (index 6), side cell)
    "cart_anchor": (185, 169, 201),
    "cart_anchor_personal": (183, 167, 199),
}


def write_anchor(bid, ticket_cell, idle_cell, side_cell):
    models, variants = {}, {}
    for ticket, cell in (("true", ticket_cell), ("false", idle_cell)):
        name = f"{bid}_{'ticket' if ticket == 'true' else 'idle'}"
        textures = {"top": machine_sprite(cell), "side": machine_sprite(side_cell)}
        faces = {s: {"texture": "#side"} for s in ("north", "south", "east", "west")}
        faces |= {"up": {"texture": "#top"}, "down": {"texture": "#top"}}
        models[name] = {"textures": {"particle": textures["side"], **textures},
                        "elements": [{"from": [0, 0, 0], "to": [16, 16, 16], "faces": faces}]}
        variants[f"ticket={ticket}"] = {"model": f"{NS}:block/{name}"}
    write_block(bid, {"ticket": ["false", "true"]}, variants, models)


# ---- tank, gift, energy: one cell of railcraft.png for the top and the sides (carts.md section 8) ---------------
CELL_CARTS = {
    "cart_tank": (230, 229),  # TANK_TEXTURE: top and bottom 230, sides 229
    "cart_gift": (186, 186),  # giftBlock.texture = {186}
    "cart_energy": (31, 31),  # iron machine face with a red lamp (checked in tmp/qa/energy_cells.png); fallback when IC2 is not loaded
}
# Maintenance carts (carts.md section 8): the cell per face, DOWN, UP, NORTH, SOUTH, WEST, EAST
FACE_CARTS = {
    "cart_track_relayer": (224, 224, 225, 225, 226, 226),
    "cart_undercutter": (208, 208, 208, 208, 208, 208),
}


def cell_sprite(cell, name):
    dst = ASSETS / "textures/block" / f"{name}.png"
    dst.parent.mkdir(parents=True, exist_ok=True)
    x, y = (cell % 16) * 16, (cell // 16) * 16
    Image.open(TEX / "railcraft.png").convert("RGBA").crop((x, y, x + 16, y + 16)).save(dst)
    return f"{NS}:block/{name}"


def write_cell_cube(bid, top_cell, side_cell):
    textures = {"top": cell_sprite(top_cell, f"{bid}_top"), "side": cell_sprite(side_cell, f"{bid}_side")}
    faces = {s: {"texture": "#side"} for s in ("north", "south", "east", "west")}
    faces |= {"up": {"texture": "#top"}, "down": {"texture": "#top"}}
    model = {"textures": {"particle": textures["side"], **textures},
             "elements": [{"from": [0, 0, 0], "to": [16, 16, 16], "faces": faces}]}
    write_block(bid, {}, {"": {"model": f"{NS}:block/{bid}"}}, {bid: model})


def write_face_cube(bid, cells):
    # cells: the cube's sprite per face in DOWN, UP, NORTH, SOUTH, WEST, EAST order (carts.md section 8, 9).
    # The light (lit=true blinks, sprite 209; lit=false sprite 210) and the base (211) are two more boxes on top.
    names = ("down", "up", "north", "south", "west", "east")
    cube = {f"c{cell}": cell_sprite(cell, f"{bid}_{cell}") for cell in sorted(set(cells))}
    base = cell_sprite(211, f"{bid}_base")
    variants, models = {}, {}
    for lit, cell in ((False, 210), (True, 209)):
        tag = "on" if lit else "off"
        light = cell_sprite(cell, f"{bid}_light_{tag}")
        textures = {**cube, "base": base, "light": light, "particle": cube[f"c{cells[2]}"]}
        faces = {name: {"texture": f"#c{cell_id}"} for name, cell_id in zip(names, cells)}
        boxes = [
            {"from": [0, 0, 0], "to": [16, 16, 16], "faces": faces},
            {"from": [5, 16, 5], "to": [11, 17, 11], "faces": {n: {"texture": "#base"} for n in names}},
            {"from": [6, 17, 6], "to": [10, 18, 10], "faces": {n: {"texture": "#light"} for n in names}},
        ]
        models[f"{bid}_{tag}"] = {"textures": textures, "elements": boxes}
        variants[f"lit={'true' if lit else 'false'}"] = {"model": f"{NS}:block/{bid}_{tag}"}
    write_block(bid, {"lit": ["false", "true"]}, variants, models)


# ---- chest loot (registry.md section 4.4): entry, item, function, count, weight ------------------------------
LOOT = [
    ("tie.wood", "wooden_tie", "mineshaft", [4, 16], 20),
    ("steel.ingot", "steel_ingot", "tool", [5, 9], 10),
    ("tool.crowbar", "crowbar", "tool", [1, 1], 10),
    ("tool.steel.sword", "steel_sword", "warrior", [1, 1], 5),
    ("tool.steel.shovel", "steel_shovel", "tool", [1, 1], 5),
    ("tool.steel.pickaxe", "steel_pickaxe", "tool", [1, 1], 5),
    ("tool.steel.axe", "steel_axe", "tool", [1, 1], 5),
    ("armor.steel.helmet", "steel_helmet", "warrior", [1, 1], 5),
    ("armor.steel.plate", "steel_chestplate", "warrior", [1, 1], 5),
    ("armor.steel.legs", "steel_leggings", "warrior", [1, 1], 5),
    ("armor.steel.boots", "steel_boots", "warrior", [1, 1], 5),
    ("fuel.coke", "coal_coke", "UNSURE chance per config", None, 20),
    ("creosote.bottle", "creosote_bottle", "mineshaft", [4, 16], 20),
    ("cart.basic", "minecraft:minecart", "mineshaft", [1, 1], 10),
    ("cart.chest", "minecraft:chest_minecart", "mineshaft", [1, 1], 10),
    ("track.basic", "standard_rail", "mineshaft", [8, 32], 30),
    ("cart.tnt", "minecraft:tnt_minecart", "mineshaft", [1, 3], 5),
    ("cart.work", "work_cart", "mineshaft", [1, 1], 8),
    ("steel.block", "steel_block", "tool", [1, 1], 5),
]


def write_loot():
    entries = []
    for key, item, function, count, weight in LOOT:
        if not item.startswith("minecraft:") and item not in ITEMS and item not in BLOCKS:
            PROBLEMS.append(f"loot {key}: {item} is not one of our items or blocks")
        entries.append({"entry": key, "item": item if ":" in item else f"{NS}:{item}", "function": function,
                        "count": count, "weight": weight})
    write(MOD / "chest_loot.json", entries)
    return len(entries)


def check_textures():
    """Every texture a block model names must exist as a PNG under textures/block."""
    named = 0
    for path in sorted((ASSETS / "models/block").glob("cart_*.json")):
        for value in json.loads(path.read_text(encoding="utf-8"))["textures"].values():
            if value.startswith(f"{NS}:"):
                named += 1
                if not (ASSETS / "textures" / (value.split(":")[1] + ".png")).exists():
                    PROBLEMS.append(f"{path.name}: missing texture {value}")
    return named


def main():
    bore = {m: write_bore(m) for m in ("iron", "steel", "diamond")}
    write_bare_bore()
    loco = write_locomotive()
    for bid, (top, side) in CELL_CARTS.items():
        write_cell_cube(bid, top, side)
    for bid, cells in FACE_CARTS.items():
        write_face_cube(bid, cells)
    for bid, cells in ANCHORS.items():
        write_anchor(bid, *cells)
    loot = write_loot()
    named = check_textures()
    bore_scale = round(bore["iron"][0], 3)
    print(f"cart blocks {len(ANCHORS) + 4 + len(CELL_CARTS) + len(FACE_CARTS)}, bore scale {bore_scale}, locomotive scale {round(loco[0], 3)}")
    print(f"textures named {named}, loot entries {loot}")
    print(f"problems {len(PROBLEMS)}")
    for p in PROBLEMS:
        print("  " + p)


if __name__ == "__main__":
    main()
