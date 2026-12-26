"""Writes the Railcraft block content (no Rust) under mods/railcraft/content/: every block that is not a track.

Run: python mods/railcraft/gen_blocks.py
Sprites are sliced from the Railcraft sheets (16 x 16 cells, index = row * 16 + column). Engine bodies are whole
128 x 128 sheets. Model coordinates are 16ths. UNSURE marks a face, cell or value the notes did not settle.
"""
import itertools
import json
import shutil
import sys
from pathlib import Path

from PIL import Image

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
from names import BLOCKS, KEY  # noqa: E402

CONTENT = HERE / "content"
TEXTURES = HERE.parents[1] / "assets" / "extracted" / "railcraft" / "railcraft" / "client" / "textures"
NS = "railcraft"
SHEETS = {"railcraft": "railcraft.png", "machines": "machines.png"}
SIDES = ["down", "up", "north", "south", "west", "east"]
HORIZONTAL = ["north", "east", "south", "west"]
FACINGS = HORIZONTAL + ["up", "down"]
ORDER = {"north": 0, "east": 1, "south": 2, "west": 3}
FACE_ROT = {"north": {}, "east": {"y": 90}, "south": {"y": 180}, "west": {"y": 270}, "up": {"x": 270}, "down": {"x": 90}}
TF = ["false", "true"]
BOOL = {"type": "boolean"}
ASPECTS = ["off", "green", "yellow", "red", "blink_yellow", "blink_red"]
# Texture offset per aspect (EnumSignal.getOffsetTexture). UNSURE: blinks reuse the steady colour's cell.
ASPECT_OFFSET = {"off": 3, "green": 0, "yellow": 1, "blink_yellow": 1, "red": 2, "blink_red": 2}
STAGES = ["blue", "green", "yellow", "orange", "red"]
STONE_TIER = dict(hard=2, res=2.7, tool="axe", tier="stone", sounds="minecraft:iron_block")
MACH = dict(hard=2, res=2.7, tool="pickaxe", tier="iron", sounds="minecraft:iron_block")
ANCHOR = dict(hard=20, res=60, tool="pickaxe", tier="diamond", sounds="minecraft:iron_block")
TANK = dict(hard=2, res=15, tool="pickaxe", tier="iron", sounds="minecraft:iron_block")
FULL = [0, 0, 0, 1, 1, 1]
HEAD = [0.25, 0.35, 0.0, 0.75, 1.0, 0.2]  # UNSURE: head size from the notes' 0.15 bound
POLE = [0.4375, 0.0, 0.0, 0.5625, 0.35, 0.2]  # UNSURE: pole size
CORE = [0.25, 0.0, 0.25, 0.75, 1.0, 0.75]
POST_BOUNDS = [0.15, 0.0, 0.15, 0.85, 1.0, 0.85]  # `BlockPost`: its box is wider than what it draws
ARM = [0.3125, 0.0, 0.0, 0.6875, 1.0, 0.3125]

SPRITES = {}  # texture name -> (sheet key, cell)
COPIES = {}  # texture name -> whole sheet file (engine bodies)
MODELS = {}  # model name -> json
_CUBES = {}  # face key -> model name
TAGS = {}  # block tag -> set of block refs
OUT = []  # (id, block data, blockstate, item model ref)


def write(path, obj):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(obj, indent=2) + "\n", encoding="utf-8")


def tex(cell, sheet="railcraft", name=None):
    name = name or f"{sheet}_{cell}"
    SPRITES[name] = (sheet, cell)
    return f"{NS}:block/{name}"


def M(cell):
    return tex(cell, "machines")


def ref(name):
    return f"{NS}:block/{name}"


def prim(box, vars_):
    return {"from": [round(v * 16, 4) for v in box[:3]], "to": [round(v * 16, 4) for v in box[3:]],
            "faces": {s: {"texture": f"#{v}"} for s, v in vars_.items()}}


def one(box, var):
    return prim(box, {s: var for s in SIDES})


def model(elements, textures):
    return {"textures": {"particle": next(iter(textures.values())), **textures}, "elements": elements}


def make_model(base, elements, textures):
    name, n = base, 1
    while name in MODELS:
        n += 1
        name = f"{base}_{n}"
    MODELS[name] = model(elements, textures)
    return name


def cube_model(bid, faces):
    key = tuple(faces[s] for s in SIDES)
    if key not in _CUBES:
        _CUBES[key] = make_model(bid, [prim(FULL, {s: s for s in SIDES})], {s: faces[s] for s in SIDES})
    return _CUBES[key]


def six(down, up, side):
    return {"down": M(down), "up": M(up), **{s: M(side) for s in HORIZONTAL}}


def facing_faces(front, tb, side):
    def faces(c):
        out = {s: M(side) for s in SIDES}
        out["up"] = out["down"] = M(tb)
        out[c["facing"]] = M(front)
        return out
    return faces


def key_of(c):
    return ",".join(f"{k}={v}" for k, v in c.items())


def turn(box, side):
    """The north-facing box turned to face `side` (y axis). Up and down are not turned."""
    k = ORDER.get(side, 0)
    x0, y0, z0, x1, y1, z1 = box
    for _ in range(k):  # north -> east -> south -> west: (x, z) -> (1 - z, x)
        pts = [(1 - z, x) for x, z in ((x0, z0), (x0, z1), (x1, z0), (x1, z1))]
        x0, x1 = min(p[0] for p in pts), max(p[0] for p in pts)
        z0, z1 = min(p[1] for p in pts), max(p[1] for p in pts)
    return [x0, y0, z0, x1, y1, z1]


def add_block(bid, states, *, hard, res, sounds, tool, tier, variant=None, parts=None, shape=None, item=None,
              light=None, template="minecraft:glass"):
    combos = [dict(zip(states, v)) for v in itertools.product(*states.values())]
    props = {"hardness": hard, "explosion_resistance": res, "sounds": sounds, "requires_tool": tier is not None}
    data = {"template": template, "properties": props, "item": True,
            "state_properties": {k: BOOL if v == TF else {"type": "enum", "values": v} for k, v in states.items()},
            "default_state": {k: v[0] for k, v in states.items()}}
    if light:
        prop, on = light
        props |= {"light": 0, "dynamic_light": True}
        data["state_light"] = {"property": prop, "values": {"true": on, "false": 0}}
    if shape:
        boxes = {",".join(c.values()): [[round(v, 4) for v in b] for b in shape(c)] for c in combos}
        data["shapes"] = {"properties": list(states), "values": boxes} if states else {"default": boxes[""]}
    if parts is not None:
        state = {"multipart": parts}
    else:
        state = {"variants": {key_of(c): variant(c) for c in combos}}
    if item is None:
        item = state["variants"][key_of(combos[0])]["model"]
    if tool:
        TAGS.setdefault(f"minecraft:mineable/{tool}", set()).add(f"{NS}:{bid}")
    if tier:
        TAGS.setdefault(f"minecraft:needs_{tier}_tool", set()).add(f"{NS}:{bid}")
    OUT.append((bid, data, state, item))


def add_machine(key, states, faces_fn, light=None, **kw):
    bid = KEY[key]

    def variant(c):
        if key != "machine.alpha.steam.oven":
            return {"model": ref(cube_model(bid, faces_fn(c)))}
        return {"model": ref(cube_model(bid, faces_fn({**c, "facing": "north"})))} | FACE_ROT[c["facing"]]
    add_block(bid, states, variant=variant, light=light, **kw)


# ---- cubes, ores, posts, walls ------------------------------------------------------------------------------

def build_cubes():
    # Cell of each cube's getTexture() in the Java (CubeClass subclasses); the steel and crushed obsidian cells are read.
    cubes = {"cube.concrete.block": (103, 3, 15), "cube.steel.block": (180, 5, 15),
             "cube.brick.infernal": (215, 3, 15), "cube.crushed.obsidian": (227, 2, 45),
             "cube.brick.sandy": (214, 2, 10)}
    for key, (cell, hard, res) in cubes.items():
        bid = KEY[key]
        faces = dict.fromkeys(SIDES, tex(cell))
        add_block(bid, {}, hard=hard, res=res, sounds="minecraft:stone", tool="pickaxe", tier="stone",
                  template="minecraft:stone", variant=lambda c, f=faces, b=bid: {"model": ref(cube_model(b, f))})
    for key, cell, hard in (("ore.saltpeter", 17, 3), ("ore.sulfur", 1, 3)):
        # UNSURE: ore hardness, resistance and drop are from BlockOre, not read; the ore drops itself.
        bid = KEY[key]
        faces = dict.fromkeys(SIDES, tex(cell))
        add_block(bid, {}, hard=hard, res=15, sounds="minecraft:stone", tool="pickaxe", tier="stone",
                  template="minecraft:stone", variant=lambda c, f=faces, b=bid: {"model": ref(cube_model(b, f))})


def build_posts():
    # `EnumColor`: sprites 240 to 255 in this order.
    colours = ["black", "red", "green", "brown", "blue", "purple", "cyan", "light.gray", "gray", "pink", "lime",
               "yellow", "light.blue", "magenta", "orange", "white"]
    specs = {"post.wood": (87, 3, None, "axe"), "post.stone": (103, 3, "stone", "pickaxe"),
             "post.metal": (169, 3, "iron", "pickaxe")}
    for key in KEY:
        if key.startswith("post.metal."):
            specs[key] = (240 + colours.index(key.removeprefix("post.metal.")), 3, "iron", "pickaxe")
    for key, (cell, hard, tier, tool) in specs.items():
        t = tex(cell)
        parts = [{"apply": {"model": ref(make_model(f"{KEY[key]}_core", [one(CORE, "post")], {"post": t}))}}]
        for s in HORIZONTAL:
            m = make_model(f"{KEY[key]}_arm_{s}", [one(turn(ARM, s), "post")], {"post": t})
            parts.append({"when": {s: "true"}, "apply": {"model": ref(m)}})
        props = {"north": TF, "east": TF, "south": TF, "west": TF, "up": TF}  # UNSURE: 'up' has no model
        shape = _connect_shape(POST_BOUNDS, HORIZONTAL)
        add_block(KEY[key], props, hard=hard, res=5.0, sounds="minecraft:stone", tool=tool, tier=tier,
                  parts=parts, shape=shape, item=ref(f"{KEY[key]}_core"))


def _connect_shape(core, sides):
    def shape(c):
        return [core] + [turn(ARM, s) for s in sides if c.get(s) == "true"]
    return shape


WALLS = {  # key: (cell, hardness, resistance, tier). Snow and ice need no tool.
    "wall.infernal": (215, 3, 9, "stone"), "wall.sandy": (214, 2, 6, "stone"), "wall.concrete": (103, 3, 9, "stone"),
    "wall.snow": (66, 0.2, 1, None), "wall.ice": (67, 0.5, 2.5, None),     "wall.stone.brick.mossy": (100, 1.5, 6, "stone"), "wall.stone.brick.cracked": (101, 1.5, 6, "stone"),
    "wall.stone.brick.chiseled": (213, 1.5, 6, "stone"),         "wall.sandstone.chiseled": (229, 0.8, 4, "stone"), "wall.sandstone.smooth": (230, 0.8, 4, "stone"),
    "wall.obsidian": (37, 50, 2000, "diamond"),  # UNSURE: vanilla source-block values for the non-Railcraft walls
}


def build_walls():
    for key, (cell, hard, res, tier) in WALLS.items():
        bid = KEY[key]
        t = tex(cell)
        parts = [{"apply": {"model": ref(make_model(f"{bid}_core", [one(CORE, "wall")], {"wall": t}))}}]
        for s in HORIZONTAL:
            m = make_model(f"{bid}_arm_{s}", [one(turn(ARM, s), "wall")], {"wall": t})
            parts.append({"when": {s: "true"}, "apply": {"model": ref(m)}})
        sound = {"snow": "minecraft:snow", "ice": "minecraft:glass"}.get(key.split(".")[1], "minecraft:stone")
        props = {"north": TF, "east": TF, "south": TF, "west": TF, "up": TF}  # UNSURE: 'up' has no model
        add_block(bid, props, hard=hard, res=res, sounds=sound, tool="pickaxe" if tier else None, tier=tier,
                  parts=parts, shape=_connect_shape(CORE, HORIZONTAL), item=ref(f"{bid}_core"))
        TAGS.setdefault("minecraft:walls", set()).add(f"{NS}:{bid}")


# ---- signals, detectors ---------------------------------------------------------------------------------------

def u(box):
    """Pixels (16ths) to block units."""
    return [v / 16 for v in box]


def signal_head(bid, cell, dual, top, bottom):
    # `RenderSignal` and `RenderDualHeadSignal`: the housing on every side with the sheet's cell; the facing side
    # shows the aspect (single: cell+2+offset; dual: top cell+1+offset, bottom cell+17+offset); the visors; and the
    # two cubes of the default arm, on alt cell 240. The pole below a post is not drawn: it depends on a neighbour.
    every = {s: "side" for s in SIDES}
    tex_map = {"side": tex(cell), "post": tex(240)}
    elems = []
    if not dual:
        tex_map["front"] = tex(cell + 2 + ASPECT_OFFSET[top])
        elems.append(prim(u([3, 6, 3, 13, 16, 13]), {**every, "north": "front"}))
        visors = [[6, 13, 1, 10, 14, 3], [5, 10, 1, 6, 14, 3], [10, 10, 1, 11, 14, 3]]
    else:
        tex_map["top_front"] = tex(cell + 1 + ASPECT_OFFSET[top])
        tex_map["bottom_front"] = tex(cell + 17 + ASPECT_OFFSET[bottom])
        elems.append(prim(u([3, 8, 3, 13, 16, 13]), {**every, "north": "top_front"}))
        elems.append(prim(u([3, 0, 3, 13, 8, 13]), {**every, "north": "bottom_front"}))
        visors = [[6, 7, 1, 10, 8, 3], [5, 4, 1, 6, 8, 3], [10, 4, 1, 11, 8, 3],
                  [6, 13, 1, 10, 14, 3], [5, 10, 1, 6, 14, 3], [10, 10, 1, 11, 14, 3]]
    for v in visors:
        elems.append(prim(u(v), every))
    for cube in ([7, 11, 7, 9, 14, 9], [7, 5, 7, 9, 8, 9]):
        elems.append(prim(u(cube), {s: "post" for s in SIDES}))
    return make_model(bid, elems, tex_map)


def build_signals():
    sig = dict(hard=8, res=5.0, sounds="minecraft:iron_block", tool="pickaxe", tier="stone")  # UNSURE: resistance
    box = dict(hard=3, res=5.0, sounds="minecraft:iron_block", tool="pickaxe", tier="stone")
    heads = [("signal.block.signal", 55, False), ("signal.distant", 55, False),
             ("signal.block.signal.dual", 56, True), ("signal.distant.dual", 56, True)]
    for key, cell, dual in heads:
        bid = KEY[key]
        props = ["aspect", "aspect2"] if dual else ["aspect"]
        states = {"facing": HORIZONTAL} | {p: ASPECTS for p in props}
        combos = list(itertools.product(ASPECTS, ASPECTS)) if dual else [(a, None) for a in ASPECTS]
        parts, first = [], None
        for top, bottom in combos:
            m = signal_head(bid, cell, dual, top, bottom)
            first = first or m
            for f in HORIZONTAL:
                when = {"aspect": top, "facing": f} | ({"aspect2": bottom} if dual else {})
                parts.append({"when": when, "apply": {"model": ref(m)} | FACE_ROT[f]})
        shape = [[0.15, 0.0, 0.15, 0.85, 1.0, 0.85]] if dual else [[0.15, 0.35, 0.15, 0.85, 1.0, 0.85]]
        add_block(bid, states, parts=parts, shape=lambda c, s=shape: s, item=ref(first), **sig)
    # `RenderTrack`-free switch: TileSwitchBase's block bounds are 0.2..0.8 wide and 0.8 high (the collision is 0.4).
    for key in ("signal.switch.lever", "signal.switch.motor"):
        bid = KEY[key]
        t = tex(42)
        if key.endswith("lever"):
            base, arm = [0.3, 0.0, 0.3, 0.7, 0.2, 0.7], [0.45, 0.2, 0.0, 0.55, 0.8, 0.45]
            parts = [{"when": {"facing": f}, "apply": {"model": ref(make_model(
                f"{bid}_north", [one(base, "lever"), one(arm, "lever")], {"lever": t}))} | FACE_ROT[f]}
                for f in HORIZONTAL]
            add_block(bid, {"facing": HORIZONTAL}, parts=parts, shape=lambda c: [[0.2, 0.0, 0.2, 0.8, 0.8, 0.8]],
                      item=ref(f"{bid}_north"), **sig)
        else:
            m = make_model(bid, [one([0.2, 0.0, 0.2, 0.8, 0.8, 0.8], "motor")], {"motor": t})
            add_block(bid, {"facing": HORIZONTAL}, hard=8, res=5.0, sounds="minecraft:iron_block", tool="pickaxe", tier="stone",
                      variant=lambda c, m=m: {"model": ref(m)} | FACE_ROT[c["facing"]], shape=lambda c: [[0.2, 0.0, 0.2, 0.8, 0.8, 0.8]])
    # `RenderSignalBox`: a body 2..14 wide and 15 high, its top the secondary cell. A side linked to a neighbour
    # (`up`/`north`/... from `signals.rs`) shows cell 104, any other side the aspect's cell (primary + 1 + offset).
    # Arms join the linked sides: east-west when west or east links, or when neither north nor south does; north-south
    # when north or south links. A cap 5..11 on cell 135 shows with nothing above. Blinking shows its on phase only.
    box_cells = {"signal.box.controller": 119, "signal.box.receiver": 120, "signal.box.capacitor": 101,
                 "signal.box.block.relay": 117}
    body_box = u([2, 0, 2, 14, 15, 14])
    cap_box = u([5, 15, 5, 11, 16, 11])
    arm_tex = tex(88 + 48)

    def side_model(part, box, side, cell):
        # One face of a body or cap on one cell; the same for every box, so shared.
        name = f"signal_box_{part}_{side}_{cell}"
        if name not in MODELS:
            MODELS[name] = model([prim(box, {side: "face"})], {"face": tex(cell)})
        return name

    def arm(lo, hi, east_west):
        # Two layers (y 10..12 and 5..7, in 16ths) of an arm 7..9 across its axis, from lo to hi along it.
        out = []
        for y0, y1 in ((10, 12), (5, 7)):
            box = [lo, y0 / 16, 7 / 16, hi, y1 / 16, 9 / 16] if east_west else [7 / 16, y0 / 16, lo, 9 / 16, y1 / 16, hi]
            out.append(prim(box, {**{s: "arm" for s in HORIZONTAL}, "up": "top", "down": "top"}))
        return out

    cap_top = make_model("signal_box_cap_top", [prim(cap_box, {"up": "cap"})], {"cap": tex(135)})
    # (when, east-west?, lo, hi) as the arm's ends: 0 when that side links, else 7/16 (or 1 / 9/16 at the far end).
    arms = [({"west": "true", "east": "true"}, True, 0.0, 1.0),
            ({"west": "true", "east": "false"}, True, 0.0, 9 / 16),
            ({"west": "false", "east": "true"}, True, 7 / 16, 1.0),
            ({"west": "false", "east": "false", "north": "false", "south": "false"}, True, 7 / 16, 9 / 16),
            ({"north": "true", "south": "true"}, False, 0.0, 1.0),
            ({"north": "true", "south": "false"}, False, 0.0, 9 / 16),
            ({"north": "false", "south": "true"}, False, 7 / 16, 1.0)]
    for key in ("signal.box.controller", "signal.box.receiver", "signal.box.capacitor", "signal.box.block.relay"):
        bid = KEY[key]
        cell = box_cells[key]
        top = make_model(f"{bid}_top", [prim(body_box, {"up": "top", "down": "top"})], {"top": tex(cell)})
        parts = [{"apply": {"model": ref(top)}}]
        for s in HORIZONTAL:
            for a in ASPECTS:
                parts.append({"when": {s: "false", "aspect": a},
                              "apply": {"model": ref(side_model("body", body_box, s, 89 + ASPECT_OFFSET[a]))}})
            parts.append({"when": {s: "true"}, "apply": {"model": ref(side_model("body", body_box, s, 104))}})
        parts.append({"when": {"up": "false"}, "apply": {"model": ref(cap_top)}})
        for s in HORIZONTAL:
            parts.append({"when": {"up": "false", s: "false"},
                          "apply": {"model": ref(side_model("cap", cap_box, s, 88))}})
            parts.append({"when": {"up": "false", s: "true"},
                          "apply": {"model": ref(side_model("cap", cap_box, s, 104))}})
        for i, (when, east_west, lo, hi) in enumerate(arms):
            m = make_model(f"{bid}_arm_{i}", arm(lo, hi, east_west), {"arm": arm_tex, "top": tex(cell)})
            parts.append({"when": when, "apply": {"model": ref(m)}})
        item = make_model(f"{bid}_item",
                          [prim(body_box, {**{s: "body" for s in SIDES}, "up": "top", "down": "top"}),
                           prim(cap_box, {**{s: "body" for s in SIDES}, "up": "cap"})],
                          {"body": tex(92), "top": tex(cell), "cap": tex(135)})
        add_block(bid, {"north": TF, "east": TF, "south": TF, "west": TF, "up": TF, "aspect": ASPECTS},
                  parts=parts, shape=lambda c: [[0.1, 0.0, 0.1, 0.9, 0.95, 0.9]], item=ref(item), **box)  # setBlockBounds


def build_detectors():
    # `EnumDetector`'s order: the sprite row of each.
    order = ["item", "any", "empty", "mob", "powered", "player", "explosive", "animal", "tank", "advanced", "energy",
             "age", "train", "sheep", "villager", "locomotive"]
    assert {f"detector.{name}" for name in order} == {k for k in KEY if k.startswith("detector.")}
    dets = [KEY[f"detector.{name}"] for name in order]
    for i, bid in enumerate(dets):
        if i < 15:  # BlockDetector: texture[i] = 13 + i * 16 + j (j: 0 sides, 1 facing off, 2 facing powered)
            side, off, on = 13 + i * 16, 14 + i * 16, 15 + i * 16
        else:
            side, off, on = 234, 235, 236
        m_off = make_model(f"{bid}_off", [prim(FULL, {**{s: "side" for s in SIDES}, "north": "front"})],
                           {"side": tex(side), "front": tex(off)})
        m_on = make_model(f"{bid}_on", [prim(FULL, {**{s: "side" for s in SIDES}, "north": "front"})],
                          {"side": tex(side), "front": tex(on)})

        def variant(c, a=m_off, b=m_on):
            return {"model": ref(b if c["powered"] == "true" else a)} | FACE_ROT[c["facing"]]
        add_block(bid, {"facing": FACINGS, "powered": TF}, hard=2, res=4.5, sounds="minecraft:iron_block",
                  tool="pickaxe", tier="iron", variant=variant)


# ---- machines, tanks, boilers, engines, loaders -------------------------------------------------------------

def turbine_faces(c):
    part = c["part"]
    front = {"front_a": 0, "front_b": 1, "front_c": 16, "front_d": 17}.get(part)
    base = {"gauge_low": 32, "gauge_mid": 33, "gauge_high": 34}.get(part, 2)
    faces = {s: M(base) for s in SIDES}
    if part == "top_map":
        faces["up"] = faces["down"] = M(18)
    if front is not None:
        faces[c["facing"]] = M(front)
    return faces


def steam_oven_faces(c):
    front = {"none": 243, "front_a": 224, "front_b": 225, "front_c": 240, "front_d": 241}[c["part"]]
    faces = {s: M(243) for s in SIDES}
    faces["up"] = faces["down"] = M(226)
    faces[c["facing"]] = M(front)
    return faces


def oven_faces(off, idle, burn):
    def faces(c):
        cell = off if c["part"] == "none" else (burn if c["lit"] == "true" else idle)
        return {s: M(cell) for s in SIDES}
    return faces


def gauge_faces(c):
    part = c["part"]
    if part == "none":
        return {s: M(36) for s in SIDES}
    if part == "edge":
        return {s: M(52) for s in SIDES}
    cell = {"gauge_both": 37, "gauge_above": 53, "gauge_below": 21}[part]  # UNSURE: horizontal-only rule
    return {**{s: M(36) for s in SIDES}, **{s: M(cell) for s in HORIZONTAL}}


def valve_faces(c):
    return six(19, 19, 20) if c["part"] == "inner" else six(35, 35, 51)


def firebox_faces(tb, side, lit_side):
    def faces(c):
        return six(tb, tb, lit_side if c["lit"] == "true" else side)
    return faces


def build_machines():
    specs = [
        ("machine.alpha.world.anchor", {"active": TF},
         lambda c: {"down": M(185 if c["active"] == "true" else 169), "up": M(185 if c["active"] == "true" else 169),
                    **{s: M(201) for s in HORIZONTAL}}, None, ANCHOR),
        ("machine.alpha.personal.anchor", {"active": TF},
         lambda c: {"down": M(183 if c["active"] == "true" else 167), "up": M(183 if c["active"] == "true" else 167),
                    **{s: M(199) for s in HORIZONTAL}}, None, ANCHOR),
        ("machine.alpha.turbine", {"facing": HORIZONTAL, "part": ["none", "front_a", "front_b", "front_c", "front_d",
                                                              "gauge_low", "gauge_mid", "gauge_high", "top_map"]},
         turbine_faces, None, MACH),
        ("machine.alpha.steam.oven", {"facing": HORIZONTAL, "part": ["none", "front_a", "front_b", "front_c", "front_d"]},
         steam_oven_faces, None, MACH),
        ("machine.alpha.coke.oven", {"part": ["none", "wall"], "lit": TF}, oven_faces(170, 171, 172), ("lit", 13), MACH),
        ("machine.alpha.blast.furnace", {"part": ["none", "wall"], "lit": TF}, oven_faces(215, 216, 217), ("lit", 13), MACH),
        ("machine.alpha.rolling.machine", {}, lambda c: six(186, 188, 187), None, MACH),
        ("machine.alpha.feed.station", {}, lambda c: six(234, 236, 235), None, STONE_TIER),
        ("machine.alpha.tank.water", {}, lambda c: six(214, 214, 213), None, STONE_TIER),  # UNSURE: no part sprites in notes
        ("machine.alpha.rock.crusher", {}, lambda c: six(3, 5, 4), None, MACH),
        ("machine.beta.anchor.sentinel", {}, lambda c: six(200, 200, 184), None, ANCHOR),
        ("machine.beta.boiler.firebox.solid", {"lit": TF}, firebox_faces(99, 100, 101), ("lit", 13), MACH),
        ("machine.beta.boiler.firebox.liquid", {"lit": TF}, firebox_faces(115, 116, 117), ("lit", 13), MACH),
        ("machine.beta.boiler.tank.pressure.low", {}, lambda c: six(97, 97, 98), None, MACH),
        ("machine.beta.boiler.tank.pressure.high", {}, lambda c: six(113, 113, 114), None, MACH),
        ("machine.beta.tank.iron.wall", {}, lambda c: six(19, 19, 20), None, TANK),
        ("machine.beta.tank.iron.valve", {"part": ["none", "inner"]}, valve_faces, None, TANK),
        ("machine.beta.tank.iron.gauge", {"part": ["none", "edge", "gauge_both", "gauge_above", "gauge_below"]},
         gauge_faces, None, TANK),
        ("machine.gamma.loader.item", {"powered": TF}, lambda c: six(12, 10, 11), None, MACH),
        ("machine.gamma.unloader.item", {"powered": TF}, lambda c: six(154, 156, 155), None, MACH),
        ("machine.gamma.loader.item.advanced", {"facing": FACINGS, "powered": TF}, facing_faces(124, 122, 123), None, MACH),
        ("machine.gamma.unloader.item.advanced", {"facing": FACINGS, "powered": TF}, facing_faces(140, 138, 139), None, MACH),
        ("machine.gamma.loader.liquid", {"powered": TF}, lambda c: six(28, 26, 24), None, MACH),
        ("machine.gamma.unloader.liquid", {"powered": TF}, lambda c: six(26, 28, 24), None, MACH),
        ("machine.gamma.loader.energy", {"facing": FACINGS, "powered": TF}, facing_faces(204, 202, 203), None, MACH),
        ("machine.gamma.unloader.energy", {"facing": FACINGS, "powered": TF}, facing_faces(220, 218, 219), None, MACH),
        ("machine.gamma.dispenser.cart", {"facing": FACINGS}, facing_faces(108, 106, 107), None, MACH),
        ("machine.gamma.dispenser.train", {"facing": FACINGS}, facing_faces(233, 231, 232), None, MACH),
    ]
    for key, states, faces_fn, light, kw in specs:
        add_machine(key, states, faces_fn, light=light, template="minecraft:glass", **kw)


# The engine's up model, from `RenderPneumaticEngine`: the base (`ModelEngineBase`, 16 x 4 x 16 at the
# bottom) and the trunk (`ModelEngineTrunk`, 8 x 12 x 8 on it, in its stage's colour cell of the 128 sheet).
# The frame and the piston move with the stroke, so the hook draws them. Other facings turn the up model.
ENGINE_TRUNK_UV = {"blue": (1, 57), "green": (35, 57), "yellow": (69, 57), "orange": (1, 79), "red": (35, 79)}
ENGINE_ROT = {"up": {}, "down": {"x": 180}, "north": {"x": 270}, "south": {"x": 90},
              "east": {"x": 90, "y": 270}, "west": {"x": 90, "y": 90}}  # up, then x, then y (blockstates only turn x and y)
ENGINE_SHEET = 128


def box_uv(size, u, v):
    """The face uv of a box `size` in pixels at texture offset (u, v), laid out as `ModelBox` does."""
    dx, dy, dz = size
    return {"west": [u, v + dz, u + dz, v + dz + dy], "north": [u + dz, v + dz, u + dz + dx, v + dz + dy],
            "east": [u + dz + dx, v + dz, u + 2 * dz + dx, v + dz + dy],
            "south": [u + 2 * dz + dx, v + dz, u + 2 * dz + 2 * dx, v + dz + dy],
            "up": [u + dz, v, u + dz + dx, v + dz], "down": [u + dz + dx, v, u + dz + 2 * dx, v + dz]}


def engine_box(lo, hi, u, v):
    """An element of the engine model: `lo` and `hi` in pixels of a 16-pixel block."""
    size = [h - l for l, h in zip(lo, hi)]
    faces = {s: {"texture": "#body", "uv": uv} for s, uv in box_uv(size, u, v).items()}
    return {"from": lo, "to": hi, "faces": faces}


def build_engines():
    for key, sheet in (("machine.beta.engine.steam.hobby", "steam_hobby"), ("machine.beta.engine.steam.low", "steam_low"),
                       ("machine.beta.engine.steam.high", "steam_high")):
        bid = KEY[key]
        name = f"engine_{sheet}"
        COPIES[name] = TEXTURES / "engines" / f"{sheet}.png"
        stage_models = {}
        for stage in STAGES:
            mname = f"{bid}_{stage}"
            tu, tv = ENGINE_TRUNK_UV[stage]
            elements = [engine_box([0, 0, 0], [16, 4, 16], 1, 1), engine_box([4, 4, 4], [12, 16, 12], tu, tv)]
            MODELS[mname] = {"textures": {"body": ref(name), "particle": ref(name)}, "texture_size": [ENGINE_SHEET, ENGINE_SHEET],
                             "elements": elements}
            stage_models[stage] = mname
        add_block(bid, {"facing": FACINGS, "stage": STAGES}, hard=2, res=2.7, sounds="minecraft:iron_block",
                  tool="pickaxe", tier="iron", template="minecraft:glass",
                  variant=lambda c, ms=stage_models: {"model": ref(ms[c["stage"]])} | ENGINE_ROT[c["facing"]],
                  item=ref(stage_models["blue"]))


def build_all():
    build_cubes()
    build_posts()
    build_walls()
    build_signals()
    build_detectors()
    build_machines()
    build_engines()


# ---- output and checks ---------------------------------------------------------------------------------------

def self_loot(bid):
    return {"type": "minecraft:block", "pools": [{"rolls": 1, "entries": [
        {"type": "minecraft:item", "name": f"{NS}:{bid}"}]}]}


def write_all():
    data_dir, asset_dir = CONTENT / "data" / NS, CONTENT / "assets" / NS
    for bid, data, state, item in OUT:
        write(data_dir / "horizon" / "block" / f"{bid}.json", data)
        write(asset_dir / "blockstates" / f"{bid}.json", state)
        write(asset_dir / "items" / f"{bid}.json", {"model": {"type": "minecraft:model", "model": item}})
        write(data_dir / "loot_table" / "blocks" / f"{bid}.json", self_loot(bid))
    for name, obj in MODELS.items():
        write(asset_dir / "models" / "block" / f"{name}.json", obj)
    out = asset_dir / "textures" / "block"
    out.mkdir(parents=True, exist_ok=True)
    sheets = {k: Image.open(TEXTURES / f).convert("RGBA") for k, f in SHEETS.items()}
    for name, (sheet, cell) in SPRITES.items():
        x, y = cell % 16 * 16, cell // 16 * 16
        sheets[sheet].crop((x, y, x + 16, y + 16)).save(out / f"{name}.png")
    for name, src in COPIES.items():
        shutil.copy(src, out / f"{name}.png")
    for tag, ids in TAGS.items():
        ns, rel = tag.split(":")
        path = CONTENT / "data" / ns / "tags" / "block" / f"{rel}.json"
        old = json.loads(path.read_text(encoding="utf-8")) if path.exists() else {}
        write(path, {"replace": old.get("replace", False), "values": sorted(set(old.get("values", [])) | ids)})


def check(ids):
    problems = []
    asset_dir = CONTENT / "assets" / NS
    for bid in ids:
        bs_path = asset_dir / "blockstates" / f"{bid}.json"
        if not bs_path.exists() or not (CONTENT / "data" / NS / "horizon" / "block" / f"{bid}.json").exists():
            problems.append(f"{bid}: missing block or blockstate")
            continue
        bs = json.loads(bs_path.read_text(encoding="utf-8"))
        names = []
        if "variants" in bs:
            names = [v["model"] for v in bs["variants"].values()]
        else:
            names = [p["apply"]["model"] for p in bs["multipart"]]
        for r in names:
            mname = r.split("/", 1)[1]
            mp = asset_dir / "models" / "block" / f"{mname}.json"
            if not mp.exists():
                problems.append(f"{bid}: missing model {mname}")
                continue
            for t in json.loads(mp.read_text(encoding="utf-8"))["textures"].values():
                if t.startswith("#"):
                    continue
                if not (asset_dir / "textures" / f"{t.split(':', 1)[1]}.png").exists():
                    problems.append(f"{bid}: missing texture {t}")
    return problems


def main():
    build_all()
    write_all()
    ids = [b for b in BLOCKS if not b.endswith("_track")]
    done = {o[0] for o in OUT}
    missing = [b for b in ids if b not in done]
    problems = check(ids)
    print(f"blocks={len(OUT)} models={len(MODELS)} sprites={len(SPRITES)} copies={len(COPIES)}")
    print(f"missing={missing} extra={sorted(done - set(ids))}")
    print(f"problems={len(problems)}", *problems[:20], sep="\n  ")


if __name__ == "__main__":
    main()
