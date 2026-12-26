#!/usr/bin/env python3.13
"""Write the rustpower_2 content that comes in families: the four pneumatic tubes, the paints, the lamps
and the sides the logic gates put out on.

    gen_content.py    rewrite the tubes', paints' and gates' JSON and sprites under content/

The sprites are cut from the original's sheets (assets/decompiled/, `make decompile`). Shapes and
sprite numbers are RenderTube's and RenderRedstoneTube's; the paints' are ItemPaintCan's and
ItemPaintBrush's.
"""
import json
from pathlib import Path

from PIL import Image

MOD = Path(__file__).resolve().parent
ROOT = MOD.parent.parent
DATA = MOD / "content/data/rustpower_2"
ASSETS = MOD / "content/assets/rustpower_2"
JARS = ROOT / "assets/decompiled"
MACHINE = JARS / "redpowermechanical/eloraam/machine/machine1.png"
ITEMS = JARS / "redpowercore/eloraam/base/items1.png"

# CoreLib.rawColorNames and paintColors, in the original's order.
COLORS = {
    "white": 16777215, "orange": 16744448, "magenta": 16711935, "light_blue": 7110911,
    "yellow": 16776960, "lime": 65280, "pink": 16737408, "gray": 5460819,
    "light_gray": 9671571, "cyan": 65535, "purple": 8388863, "blue": 255,
    "brown": 5187328, "green": 32768, "red": 16711680, "black": 2039583,
}
# side, end and paint-end sprites; the paint's side is the next one.
TUBES = {
    "pneumatic_tube": (64, 65, 66),
    "redstone_tube": (68, 72, 66),
    "restrictor_tube": (76, 77, 78),
    "magtube": (21, 22, 66),
}
# The frames with a tube through them.
FRAMED = {"frame_tube": "pneumatic_tube", "frame_redstone_tube": "redstone_tube"}
# The redstone tube's side and end at full power.
LIT = (71, 75)
SIDES = ("down", "up", "north", "south", "west", "east")
AWAY = dict(zip(SIDES, ("up", "down", "south", "north", "east", "west")))
# How a part drawn for `down` turns to each side, and one drawn along y to each axis.
TURN = {"down": {}, "up": {"x": 180}, "north": {"x": 270}, "south": {"x": 90},
        "west": {"x": 90, "y": 90}, "east": {"x": 90, "y": 270}}
AXES = (("down", "up"), ("north", "south"), ("west", "east"))
# The vanilla things each colour is mixed from, as the 1.4.7 dyes were.
DYES = {"white": ["minecraft:bone_meal"], "blue": ["minecraft:lapis_lazuli", "rustpower_2:indigo_dye"],
        "brown": ["minecraft:cocoa_beans"], "black": ["minecraft:ink_sac"]}


def write(path, data):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(data, indent=2) + "\n")


def cut(sheet, n):
    x, y = n % 16 * 16, n // 16 * 16
    return sheet.crop((x, y, x + 16, y + 16))


def tinted(sprite, rgb):
    out = sprite.copy()
    for x in range(16):
        for y in range(16):
            r, g, b, a = sprite.getpixel((x, y))
            tint = (rgb >> 16, rgb >> 8 & 255, rgb & 255)
            out.putpixel((x, y), tuple(c * t // 255 for c, t in zip((r, g, b), tint)) + (a,))
    return out


def wall(side, lo, hi, texture, uv):
    """The `side` face of a box as a flat panel, seen from inside and out."""
    lo, hi = list(lo), list(hi)
    axis = {"down": 1, "up": 1, "north": 2, "south": 2, "west": 0, "east": 0}[side]
    at = lo[axis] if side in ("down", "north", "west") else hi[axis]
    lo[axis] = hi[axis] = at
    face = {"texture": texture, "uv": uv}
    return {"from": lo, "to": hi, "faces": {side: face, AWAY[side]: dict(face)}}


ALL = [4, 4, 12, 12]


def ring(y0, y1):
    """The four walls of a tube along y from y0 to y1."""
    lo, hi = (4, y0, 4), (12, y1, 12)
    return [wall(s, lo, hi, "#side", [4, 16 - y1, 12, 16 - y0]) for s in SIDES[2:]]


def shapes():
    core = [wall(s, (4, 4, 4), (12, 12, 12), "#end", ALL) for s in SIDES]
    ends = [wall(s, (4, 0, 4), (12, 16, 12), "#end", ALL) for s in SIDES[:2]]
    return {"core": core, "cap": core[:1], "arm": ring(0, 4), "straight": ring(0, 16), "item": ring(0, 16) + ends}


def fins():
    """The magtube's two copper rings around a straight run."""
    out = []
    for y in (2, 10):
        side = {"texture": "#fin", "uv": [2, 14 - y - 2, 14, 16 - y]}
        end = {"texture": "#fin_end", "uv": [2, 2, 14, 14]}
        faces = {s: dict(end if s in SIDES[:2] else side) for s in SIDES}
        out.append({"from": [2, y, 2], "to": [14, y + 4, 14], "faces": faces})
    return out


def ref(n):
    return f"rustpower_2:block/machine1_{n:03}"


def when_cap(d):
    """Side `d` is closed and the tube neither runs straight nor stands alone."""
    axes = [a for a in AXES if d not in a]
    terms = [{d: "false", AWAY[d]: "true"}]
    for a, b in axes:
        terms += [{d: "false", a: "true", b: "false"}, {d: "false", a: "false", b: "true"}]
    terms.append({d: "false", **{s: "true" for axis in axes for s in axis}})
    return {"OR": terms}


def when_arm(d):
    others = [s for s in SIDES if s not in (d, AWAY[d])]
    return {"OR": [{d: "true", AWAY[d]: "false"}] + [{d: "true", s: "true"} for s in others]}


def when_straight(axis):
    return {s: "true" if s in axis else "false" for s in SIDES}


def also(when, **state):
    """`when`, and `state` too."""
    if "OR" in when:
        return {"OR": [{**term, **state} for term in when["OR"]]}
    return {**when, **state}


def tube(name, side, end, paint, sheet):
    models = ASSETS / "models/block"
    particle = {"particle": ref(end)}
    for shape, elements in shapes().items():
        textures = {"side": ref(side), "end": ref(end), **particle}
        if name == "magtube" and shape in ("straight", "item"):
            elements = elements + fins()
            textures |= {"side": ref(23 if shape == "straight" else side), "fin": ref(24), "fin_end": ref(25)}
        path = name if shape == "core" else f"{name}_{shape}"
        model = {"textures": textures, "elements": elements}
        if shape == "item":
            model = {"parent": "minecraft:block/block", **model}
        write(models / f"{path}.json", model)
        if name == "redstone_tube" and shape != "item":
            lit = {"side": ref(LIT[0]), "end": ref(LIT[1]), "particle": ref(LIT[1])}
            write(models / f"{name}_on{'' if shape == 'core' else '_' + shape}.json", {"textures": lit, "elements": elements})
    band = "restrictor" if paint == 78 else "tube"
    for color in COLORS:
        textures = {"end": f"rustpower_2:block/{band}_paint_{color}_end", "side": f"rustpower_2:block/{band}_paint_{color}"}
        for shape in ("cap", "arm", "straight"):
            model = {"textures": {**textures, "particle": textures["end"]}, "elements": shapes()[shape]}
            write(models / f"{band}_paint_{color}_{shape}.json", model)

    def apply(path, turn):
        return {"model": f"rustpower_2:block/{path}", **turn}

    parts = [{"when": {s: "false" for s in SIDES}, "apply": apply(name, {})}]
    where = [(when_cap(d), "cap", TURN[d]) for d in SIDES]
    where += [(when_arm(d), "arm", TURN[d]) for d in SIDES]
    where += [(when_straight(a), "straight", TURN[a[0]]) for a in AXES]
    parts += [{"when": w, "apply": apply(f"{name}_{shape}", turn)} for w, shape, turn in where]
    if name == "redstone_tube":
        lit = [{"when": also(p["when"], powered="true"),
                "apply": {**p["apply"], "model": p["apply"]["model"].replace(name, f"{name}_on")}} for p in parts]
        parts = [{**p, "when": also(p["when"], powered="false")} for p in parts] + lit
    for color in COLORS:
        for w, shape, turn in where:
            parts.append({"when": also(w, paint=color), "apply": apply(f"{band}_paint_{color}_{shape}", turn)})
    write(ASSETS / f"blockstates/{name}.json", {"multipart": parts})
    write(ASSETS / f"items/{name}.json",
          {"model": {"type": "minecraft:model", "model": f"rustpower_2:block/{name}_item"}})
    for n in (side, end, *(LIT if name == "redstone_tube" else ())):
        cut(sheet, n).save(ASSETS / f"textures/block/machine1_{n:03}.png")
    for color, rgb in COLORS.items():
        tinted(cut(sheet, paint), rgb).save(ASSETS / f"textures/block/{band}_paint_{color}_end.png")
        tinted(cut(sheet, paint + 1), rgb).save(ASSETS / f"textures/block/{band}_paint_{color}.png")

    path = DATA / f"horizon/block/{name}.json"
    old = json.loads(path.read_text())
    power = {"powered": {"type": "boolean"}} if name == "redstone_tube" else {}
    tag = "magtube_connects" if name == "magtube" else "tube_connects"
    write(path, {
        "template": "minecraft:chorus_plant",
        "properties": old["properties"],
        "item": True,
        "connects_to": f"#rustpower_2:{tag}",
        "thickness": 8,
        "state_properties": {"paint": {"type": "enum", "values": ["none", *COLORS]}, **power},
        "default_state": {"paint": "none", **({"powered": "false"} if power else {})},
    })


def girders(sheet):
    """The frame, and the frames with a tube through them: crossed girders on each closed side."""
    models = ASSETS / "models/block"
    lo, hi, whole = (0, 0, 0), (16, 16, 16), [0, 0, 16, 16]
    for n in (1, 2, 4):
        cut(sheet, n).save(ASSETS / f"textures/block/machine1_{n:03}.png")

    def box(texture):
        return [wall(d, lo, hi, texture(d), whole) for d in SIDES]

    def item(name, model):
        write(models / f"{name}_item.json", {"parent": "minecraft:block/block", **model})
        write(ASSETS / f"items/{name}.json",
              {"model": {"type": "minecraft:model", "model": f"rustpower_2:block/{name}_item"}})

    whole_frame = {"textures": {"side": ref(1), "particle": ref(1)}, "elements": box(lambda d: "#side")}
    write(models / "frame.json", whole_frame)
    item("frame", whole_frame)
    write(ASSETS / "blockstates/frame.json", {"variants": {"": {"model": "rustpower_2:block/frame"}}})
    path = DATA / "horizon/block/frame.json"
    old = json.loads(path.read_text())
    write(path, {"template": "minecraft:glass", "properties": old["properties"], "item": True})
    for shape, sprite in (("closed", 1), ("open", 4)):
        write(models / f"frame_{shape}.json", {"textures": {"side": ref(sprite), "particle": ref(1)},
                                               "elements": [wall("down", lo, hi, "#side", whole)]})
    for name, inner in FRAMED.items():
        side, end, _ = TUBES[inner]
        elements = box(lambda d: "#cap" if d in SIDES[:2] else "#frame") + shapes()["item"]
        item(name, {"textures": {"cap": ref(2), "frame": ref(1), "side": ref(side), "end": ref(end),
                                 "particle": ref(1)}, "elements": elements})
        parts = json.loads((ASSETS / f"blockstates/{inner}.json").read_text())["multipart"]
        frame = [{"when": {d: "false" for d in SIDES}, "apply": {"model": "rustpower_2:block/frame"}}]
        for d in SIDES:
            some = {"OR": [{d: "false", other: "true"} for other in SIDES if other != d]}
            for when, shape in ((some, "closed"), ({d: "true"}, "open")):
                frame.append({"when": when, "apply": {"model": f"rustpower_2:block/frame_{shape}", **TURN[d]}})
        parts = frame + parts
        write(ASSETS / f"blockstates/{name}.json", {"multipart": parts})
        tube_like = json.loads((DATA / f"horizon/block/{inner}.json").read_text())
        path = DATA / f"horizon/block/{name}.json"
        old = json.loads(path.read_text())
        # As thick as a joining block can be: the original's is a whole block.
        write(path, {**tube_like, "properties": old["properties"], "thickness": 14})


def paint_id(color, kind):
    return f"paint_{kind}" if color == "white" else f"{color}_paint_{kind}"


def paints(sheet):
    lang_path = ASSETS / "lang/en_us.json"
    lang = json.loads(lang_path.read_text())
    tab_path = DATA / "horizon/creative_tab/rustpower_2.json"
    tab = json.loads(tab_path.read_text())
    cut(sheet, 22).save(ASSETS / "textures/item/dry_paint_brush.png")
    cut(sheet, 23).save(ASSETS / "textures/item/empty_paint_can.png")
    for i, color in enumerate(COLORS):
        title = color.replace("_", " ").title()
        for kind, first, name in (("can", 96, f"{title} Paint"), ("brush", 112, f"{title} Paint Brush")):
            item = paint_id(color, kind)
            cut(sheet, first + i).save(ASSETS / f"textures/item/{item}.png")
            write(ASSETS / f"models/item/{item}.json",
                  {"parent": "minecraft:item/generated", "textures": {"layer0": f"rustpower_2:item/{item}"}})
            write(ASSETS / f"items/{item}.json",
                  {"model": {"type": "minecraft:model", "model": f"rustpower_2:item/{item}"}})
            template = "minecraft:bucket" if kind == "can" else "minecraft:iron_ingot"
            write(DATA / f"horizon/item/{item}.json",
                  {"template": template, "max_stack_size": 1, "rarity": "common",
                   "components": {"minecraft:max_damage": 15, "minecraft:damage": 0}})
            lang[f"item.rustpower_2.{item}"] = name
            if f"rustpower_2:{item}" not in tab["items"]:
                after = tab["items"].index(f"rustpower_2:{paint_id('white', kind)}")
                tab["items"].insert(after + i, f"rustpower_2:{item}")
        dyes = [f"minecraft:{color}_dye", *DYES.get(color, [])]
        seeds = "rustpower_2:flax_seeds"
        write(DATA / f"recipe/{paint_id(color, 'can')}.json", {
            "type": "minecraft:crafting_shapeless", "category": "misc",
            "ingredients": ["rustpower_2:empty_paint_can", dyes if len(dyes) > 1 else dyes[0], seeds, seeds],
            "result": {"id": f"rustpower_2:{paint_id(color, 'can')}", "count": 1}})
        write(DATA / f"recipe/{paint_id(color, 'brush')}.json", {
            "type": "minecraft:crafting_shapeless", "category": "misc",
            "ingredients": [f"rustpower_2:{paint_id(color, 'can')}", "rustpower_2:dry_paint_brush"],
            "result": {"id": f"rustpower_2:{paint_id(color, 'brush')}", "count": 1}})
    lang_path.write_text(json.dumps(lang, indent=2, ensure_ascii=False) + "\n")
    write(tab_path, tab)


LOGIC = JARS / "redpowerdigital/eloraam/logic"
SHEETS = ("logic1", "logic2", "sensor1")
# What each gate shows in the hand (getInvTorchState, renderInvPart): its sprite, then the torches lit.
IN_HAND = {
    "rs_latch": (25, 1), "nor_gate": (280, 1), "or_gate": (384, 1), "nand_gate": (344, 7), "and_gate": (400, 7),
    "logic_gate": (400, 7), "xnor_gate": (128, 12), "xor_gate": (132, 4), "pulse_former": (5, 1),
    "toggle_latch": (140, 1), "not_gate": (440, 1), "buffer_gate": (496, 2), "multiplexer": (144, 12),
    "repeater": (493, 1), "synchronizer": (160, 0), "randomizer": (192, 0), "transparent_latch": (208, 5),
    "light_sensor": (513, 0), "timer": (16, 1), "sequencer": (3, 5), "state_cell": (48, 0), "counter": (224, 5)}
# The array cells keep `sides`: the run across them.
CELLS = ("null_cell", "invert_cell", "non_invert_cell")


def logic_tile(n):
    """The texture of sprite `n`: 256 to a sheet."""
    name = f"{SHEETS[n >> 8]}_{n & 255:03}"
    file = ASSETS / f"textures/block/{name}.png"
    if not file.exists():
        cut(Image.open(LOGIC / f"{SHEETS[n >> 8]}.png").convert("RGBA"), n & 255).save(file)
    return f"rustpower_2:block/{name}"


# Every face as bright as a top one: this engine's word for vanilla's `"shade": false`.
UNSHADED = {"shade_direction_override": "up"}


def px4(v):
    return round(v, 4)


def wafer_model(tile):
    """A gate's plate, its front to the north: the sprites have it at the top."""
    side = {"texture": "#side", "uv": [0, 14, 16, 16]}
    ends = {"up": {"texture": "#top", "uv": [0, 0, 16, 16]}, "down": {"texture": "#side", "uv": [0, 0, 16, 16]}}
    return {"textures": {"top": logic_tile(tile), "side": logic_tile(0), "particle": logic_tile(tile)},
            "elements": [{"from": [0, 0, 0], "to": [16, 2, 16],
                          "faces": ends | {f: side for f in ("north", "south", "west", "east")}}]}


def look_model(look, in_hand=False):
    """What stands on a gate that puts out to the north. The original's x runs to the front and its z to the right."""
    textures, elements = {"particle": logic_tile(0)}, []
    for t in look["torches"]:
        front, up, right = t["at"]
        x, z, h = 8 + 16 * right, 8 - 16 * front, t["height"]
        key = "lit" if t["lit"] else "unlit"
        textures[key] = "minecraft:block/redstone_torch" + ("" if t["lit"] else "_off")
        faces = {f: {"texture": f"#{key}", "uv": [7, 6, 9, px4(16 * h)]} for f in ("north", "south", "west", "east")}
        faces["up"] = {"texture": f"#{key}", "uv": [7, 6, 9, 8]}
        elements.append({"from": [px4(x - 1), px4(16 * (1 - h + up)), px4(z - 1)],
                         "to": [px4(x + 1), px4(10 + 16 * up), px4(z + 1)], **UNSHADED, "faces": faces})
    for front, right, tile in look["chips"]:
        x, z = 8 + 16 * right, 8 - 16 * front
        textures[f"chip{tile}"] = logic_tile(tile)
        faces = {f: {"texture": f"#chip{tile}", "uv": [6, 13, 10, 15]} for f in ("north", "south", "west", "east")}
        faces["up"] = {"texture": f"#chip{tile}", "uv": [6, 6, 10, 10]}
        elements.append({"from": [x - 2, 1, z - 2], "to": [x + 2, 3, z + 2], "faces": faces})
    if look["lever"] is not None:
        textures |= {"base": "minecraft:block/cobblestone", "lever": "minecraft:block/lever"}
        faces = {f: {"texture": "#base"} for f in ("north", "south", "west", "east", "up")}
        elements.append({"from": [8.88, 0, 4], "to": [12.88, 4.8, 12], "faces": faces})
        faces = {f: {"texture": "#lever", "uv": [7, 6, 9, 12]} for f in ("north", "south", "west", "east")}
        faces["up"] = {"texture": "#lever", "uv": [7, 6, 9, 8]}
        elements.append({"from": [9.88, 3.2, 7], "to": [11.88, 9.2, 9], "faces": faces, "rotation": {
            "origin": [10.88, 3.2, 8], "axis": "x", "angle": 49.5 if look["lever"] else -49.5}})
    if look["panel"] is not None:
        textures |= {"panel": logic_tile(512 + 16 + look["panel"]), "rim": logic_tile(512 + 20)}
        faces = {"up": {"texture": "#panel", "uv": [3, 6, 13, 14]}}
        faces |= {f: {"texture": "#panel", "uv": [3, 13, 13, 14]} for f in ("north", "south")}
        faces |= {f: {"texture": "#rim", "uv": [2, 13, 10, 14]} for f in ("west", "east")}
        elements.append({"from": [3, 2, 6], "to": [13, 3, 14], "faces": faces})
    if in_hand and look["pointer"]:
        # The kite of RenderLib.renderPointer, in squares: a world's is drawn by the mod (it turns).
        front, right = look["pointer"]
        textures["pointer"] = "minecraft:block/smooth_stone"
        for ahead, half in ((0, 3.2), (2.4, 2.4), (4.2, 1.5)):
            x, z, r = 8 + 16 * right, 8 - 16 * front - ahead, half / 2 ** 0.5
            faces = {f: {"texture": "#pointer", "uv": [4, 4, 8, 5]} for f in ("north", "south", "west", "east")}
            faces["up"] = {"texture": "#pointer", "uv": [4, 4, 8, 8]}
            elements.append({"from": [px4(x - r), 6.4, px4(z - r)], "to": [px4(x + r), 8, px4(z + r)],
                             "rotation": {"origin": [px4(x), 6.4, px4(z)], "axis": "y", "angle": 45}, "faces": faces})
    return {"ambientocclusion": False, "textures": textures, "elements": elements}


def gates():
    for name in CELLS:
        path = DATA / f"horizon/block/{name}.json"
        states = {"sides": {"type": "enum", "values": ["0", "5"]}}
        default = {"sides": "0"}
        # The ends of its high wire that stand on a post: 1 to its left, 2 to its right.
        states["posts"] = {"type": "enum", "values": ["0", "1", "2", "3"]}
        default["posts"] = "3"
        if name != "null_cell":
            states["lit"] = {"type": "boolean"}
            default["lit"] = "false"
        block = json.loads(path.read_text())
        # TileLogicArray.setPartBounds.
        block["shapes"]["values"] = {f: [[0.0, 0.0, 0.0, 1.0, 0.75, 1.0]] for f in block["shapes"]["values"]}
        write(path, {**block, "state_properties": states, "default_state": default})
    # Every look src/looks.rs can name (REGEN=1 cargo test the_models_know).
    made, on_top = {}, []
    for name, gate in json.loads((MOD / "gate_looks.json").read_text()).items():
        path = DATA / f"horizon/block/{name}.json"
        block = json.loads(path.read_text())
        block["properties"]["light"] = 0 if name == "light_sensor" else 9
        write(path, {**block, "state_properties": {"look": {"type": "enum", "values": list(gate["looks"])}},
                     "default_state": {"look": gate["default"]}})
        wafer, lit = IN_HAND[name]
        drawn = {}
        for look, parts in gate["looks"].items():
            plate = f"gate_{parts['wafer']}"
            made[plate] = wafer_model(parts["wafer"])
            drawn.setdefault(plate, []).append(look)
            stands = look_model(parts)
            if stands["elements"]:
                if stands not in on_top:
                    on_top.append(stands)
                model = f"gate_top_{on_top.index(stands)}"
                made[model] = stands
                drawn.setdefault(model, []).append(look)
        # Its plate at rest first (a not gate's own is lit). A repeater's `facing` is its back.
        order = sorted(drawn, key=lambda m: m != f"gate_{445 if name == 'not_gate' else wafer}")
        write(ASSETS / f"blockstates/{name}.json", {"multipart": [
            {"when": {"facing": facing, "look": "|".join(drawn[model])},
             "apply": {"model": f"rustpower_2:block/{model}", **({"y": y} if y else {})}}
            for model in order for facing, y in (("south", 0), ("west", 90), ("north", 180), ("east", 270))]})
        first = gate["looks"][gate["default"]]
        hand = {**first, "wafer": wafer,
                "torches": [{**t, "lit": bool(lit >> i & 1)} for i, t in enumerate(first["torches"])]}
        if name in ("synchronizer", "randomizer", "state_cell"):
            tile = {"synchronizer": 2, "randomizer": 8, "state_cell": 1}[name]
            hand["chips"] = [[a, b, tile] for a, b, _ in first["chips"]]
        plate, stands = wafer_model(wafer), look_model(hand, in_hand=True)
        write(ASSETS / f"models/block/{name}.json", {
            "display": DISPLAY, "ambientocclusion": False, "textures": stands["textures"] | plate["textures"],
            "elements": plate["elements"] + stands["elements"]})
    for old in (ASSETS / "models/block").glob("gate_*.json"):
        if old.stem not in made:
            old.unlink()
    for model, data in made.items():
        write(ASSETS / f"models/block/{model}.json", data)


def obj_groups(path):
    """An .obj of the original by group: its faces, each four corners (x, y, z) and (u, v), in pixels."""
    points, texels, groups, group = [], [], {}, None
    for line in path.read_text().splitlines():
        word, *rest = line.split() or [""]
        if word == "v":
            points.append([16 * float(v) for v in rest[:3]])
        elif word in ("vt", "vtc"):
            texels.append((256 * float(rest[0]), 256 * (1 - float(rest[1]))))
        elif word == "g":
            group = groups.setdefault(rest[0], [])
        elif word == "f":
            pairs = [[int(n) - 1 for n in corner.split("/")] for corner in rest]
            group.append([(points[a], texels[b]) for a, b in pairs])
    return groups


# A face's corners from its top left, against the clock (FaceInfo): which end of the box each is at.
CORNERS = {"up": ("nnn", "nnx", "xnx", "xnn"), "down": ("nnx", "nnn", "xnn", "xnx"),
           "north": ("xxn", "xnn", "nnn", "nxn"), "south": ("nxn", "nnn", "xnn", "xxn"),
           "west": ("nxn", "nnn", "nnx", "nxx"), "east": ("xxx", "xnx", "xnn", "xxn")}


def planes(faces, tint=None, tile_of=None):
    """Flat elements for faces of an .obj of the original's, its front to the north as `look_model` turns a gate.
    `tile_of` names the texture of a sprite; without it, it is one of array1.png."""
    textures, elements = {}, []
    for face in faces:
        corners = [((z, y, 16 - x), uv) for (x, y, z), uv in face]
        lo, hi = ([f(p[i] for p, _ in corners) for i in range(3)] for f in (min, max))
        (a, b, c) = (p for p, _ in corners[:3])
        e, f = [q - p for p, q in zip(a, b)], [q - p for p, q in zip(b, c)]
        normal = (e[1] * f[2] - e[2] * f[1], e[2] * f[0] - e[0] * f[2], e[0] * f[1] - e[1] * f[0])
        axis = next(i for i in range(3) if abs(normal[i]) > 1e-6)
        side = (("west", "east"), ("down", "up"), ("north", "south"))[axis][normal[axis] > 0]
        at = {tuple(p): uv for p, uv in corners}
        ends = [tuple((hi if (which == "x") else lo)[i] for i, which in enumerate(corner)) for corner in CORNERS[side]]
        uvs = [at[p] for p in ends]
        us, vs = (sorted({round(c[i], 2) for c in uvs}) for i in (0, 1))
        tile = int(us[0] // 16 + vs[0] // 16 * 16)
        # The turn that puts (u, v) on each corner, mirrored where the original's is.
        for turn, flip_u, flip_v in ((r, i, j) for r in range(4) for i in (0, 1) for j in (0, 1)):
            u, v = us[::-1] if flip_u else us, vs[::-1] if flip_v else vs
            order = [(u[0], v[0]), (u[0], v[1]), (u[1], v[1]), (u[1], v[0])]
            if all(abs(order[(i + turn) % 4][k] - uvs[i][k]) < 0.01 for i in range(4) for k in (0, 1)):
                break
        else:
            raise ValueError(f"no turn for {face}")
        key = f"t{tile}"
        textures[key] = tile_of(tile) if tile_of else array_tile(tile, tint)
        x, y = tile % 16 * 16, tile // 16 * 16
        drawn = {"texture": f"#{key}", "uv": [px4(u[0] - x), px4(v[0] - y), px4(u[1] - x), px4(v[1] - y)]}
        if turn:
            drawn["rotation"] = 90 * turn
        elements.append({"from": [px4(c) for c in lo], "to": [px4(c) for c in hi], "faces": {side: drawn}})
    return {"ambientocclusion": False, "textures": textures, "elements": elements}


def array_tile(n, tint=None):
    """Sprite `n` of array1.png, its wires in the red of a run that is `on` or `off`."""
    name = f"array1_{n:03}" + (f"_{tint}" if tint else "")
    file = ASSETS / f"textures/block/{name}.png"
    if not file.exists():
        sprite = cut(Image.open(LOGIC / "array1.png").convert("RGBA"), n)
        (tinted(sprite, {"on": 0xFF0000, "off": 0x4C0000}[tint]) if tint else sprite).save(file)
    return f"rustpower_2:block/{name}"


def together(*models, particle=None):
    """One model of several."""
    textures = {k: v for m in models for k, v in m["textures"].items() if k != "particle"}
    renamed = []
    for i, m in enumerate(models):
        clash = {k for k, v in m["textures"].items() if textures.get(k) != v}
        for k in clash:
            textures[f"{k}_{i}"] = m["textures"][k]
        for e in m["elements"]:
            faces = {f: {**d, "texture": f"{d['texture']}_{i}" if d["texture"][1:] in clash else d["texture"]}
                     for f, d in e["faces"].items()}
            renamed.append({**e, "faces": faces})
    return {"ambientocclusion": False, "textures": {"particle": particle or array_tile(0), **textures}, "elements": renamed}


# A block's `facing` is its back.
FACINGS = (("south", 0), ("west", 90), ("north", 180), ("east", 270))


def array_cells():
    """The array cells (RenderLogicArray): a run along the plate, one over it and the gate between."""
    parts = obj_groups(LOGIC / "arraycells.obj")
    torch = {"height": 0.7, "chips": [], "lever": None, "panel": None, "pointer": None}
    torches = {"null_cell": [], "invert_cell": [(0.0, -0.25, 0.0)],
               "non_invert_cell": [(0.0, -0.25, 0.0), (-0.188, -0.25, 0.219)]}

    def base(name, run, lit):
        """The plate, the frame and the torches: only the first of two is out while the gate is off."""
        plate = {"null_cell": 1, "invert_cell": 2 + run, "non_invert_cell": 4 + run + (0 if lit else 2)}[name]
        faces = parts["0"] + parts[f"1_{plate}"] + ([] if name == "null_cell" else parts["5"])
        stands = [{"at": at, "height": 0.7, "lit": lit == (i == 0)} for i, at in enumerate(torches[name])]
        return together(planes(faces), look_model({**torch, "torches": stands}))

    for posts in (1, 2, 3):
        write(ASSETS / f"models/block/cell_posts_{posts}.json", together(planes(parts[f"4_{posts}"])))
    for kind, group in (("null", 1), ("gate", 2)):
        for wire, first in (("low", 2), ("high", 3)):
            for state in ("off", "on"):
                write(ASSETS / f"models/block/cell_{wire}_{kind}_{state}.json",
                      together(planes(parts[f"{first}_{group}"], state)))
    for name in CELLS:
        kind, group = ("null", 1) if name == "null_cell" else ("gate", 2)
        when = [({}, f"{name}_base")]
        if name == "null_cell":
            write(ASSETS / f"models/block/{name}_base.json", base(name, 0, False))
        else:
            when = []
            for run, lit in ((r, l) for r in (0, 1) for l in (False, True)):
                model = f"{name}_base_{run}{int(lit)}"
                write(ASSETS / f"models/block/{model}.json", base(name, run, lit))
                when.append(({"powered": str(bool(run)).lower(), "lit": str(lit).lower()}, model))
        for state, on in (("off", "false"), ("on", "true")):
            when.append(({"powered": on}, f"cell_low_{kind}_{state}"))
        for state, on in (("off", "0"), ("on", "5")):
            when.append(({"sides": on}, f"cell_high_{kind}_{state}"))
        when += [({"posts": str(n)}, f"cell_posts_{n}") for n in (1, 2, 3)]
        write(ASSETS / f"blockstates/{name}.json", {"multipart": [
            {"when": {"facing": facing, **state},
             "apply": {"model": f"rustpower_2:block/{model}", **({"y": y} if y else {})}}
            for state, model in when for facing, y in FACINGS]})
        hand = together(base(name, 0, False), planes(parts[f"2_{group}"] + parts[f"3_{group}"], "off"),
                        planes(parts["4_3"]))
        write(ASSETS / f"models/block/{name}.json", {"display": DISPLAY, **hand})


def transceiver():
    """The bus transceiver (RenderLogicAdv.renderWorldPart). Its lights are drawn by the mod while lit."""
    name = "bus_transceiver"
    parts = obj_groups(LOGIC / "busxcvr.obj")
    path = DATA / f"horizon/block/{name}.json"
    write(path, {**json.loads(path.read_text()),
                 "state_properties": {"swapped": {"type": "boolean"},
                                      "inputs": {"type": "enum", "values": ["0", "1", "2", "3"]}},
                 "default_state": {"swapped": "false", "inputs": "0"}})
    dark = [face for i in range(3, 11) for face in parts[f"{i}_1"]]
    when = []
    for n in (1, 2, 3, 4):
        write(ASSETS / f"models/block/{name}_top_{n}.json", together(planes(parts[f"1_{n}"] + dark)))
        write(ASSETS / f"models/block/{name}_plate_{n}.json", together(planes(parts[f"2_{n}"])))
    for facing, y in FACINGS:
        turn = {"y": y} if y else {}
        for swapped in ("false", "true"):
            n = 1 + (facing in ("south", "east")) + (0 if swapped == "true" else 2)
            when.append({"when": {"facing": facing, "swapped": swapped},
                         "apply": {"model": f"rustpower_2:block/{name}_top_{n}", **turn}})
        for n in (1, 2, 3, 4):
            when.append({"when": {"facing": facing, "inputs": str(n - 1)},
                         "apply": {"model": f"rustpower_2:block/{name}_plate_{n}", **turn}})
    write(ASSETS / f"blockstates/{name}.json", {"multipart": when})
    write(ASSETS / f"models/block/{name}.json",
          {"display": DISPLAY, **together(planes(parts["1_1"] + parts["2_1"] + dark))})


# What a leaf is tinted with where no biome says otherwise (ColorizerFoliage.getFoliageColorBasic).
FOLIAGE = 0x48B518


def sprite(sheet, n, rgb=None):
    """The texture of sprite `n` of a sheet of the original's, tinted if a colour is given."""
    name = f"rustpower_2:block/{sheet.stem}_{n:03}" + ("_leaves" if rgb else "")
    image = cut(Image.open(sheet).convert("RGBA"), n)
    (tinted(image, rgb) if rgb else image).save(ASSETS / f"textures/block/{name.split('/')[1]}.png")
    return name


def shown(name, model):
    """A block of one look and its item."""
    write(ASSETS / f"models/block/{name}.json", model)


def world_blocks():
    """The ores, the rubber tree and the indigo flower (BlockCustomOre, BlockCustomLeaves, BlockCustomFlower)."""
    blocks, items = WORLD, WORLD.parent / "worlditems1.png"
    for i, ore in enumerate(("ruby", "green_sapphire", "sapphire", "silver", "tin", None, "tungsten", "nikolite")):
        if ore:
            shown(f"ore_{ore}", {"parent": "minecraft:block/cube_all", "textures": {"all": sprite(blocks, 32 + i)}})
    shown("rubber_leaves", {"parent": "minecraft:block/cube_all", "textures": {"all": sprite(blocks, 48, FOLIAGE)}})
    for name, n in (("indigo_flower", 1), ("rubber_sapling", 2)):
        shown(name, {"parent": "minecraft:block/cross", "textures": {"cross": sprite(items, n)}})
        cut(Image.open(items).convert("RGBA"), n).save(ASSETS / f"textures/item/{name}.png")
        flat = {"parent": "minecraft:item/generated", "textures": {"layer0": f"rustpower_2:item/{name}"}}
        write(ASSETS / f"models/item/{name}.json", flat)
        write(ASSETS / f"items/{name}.json", {"model": {"type": "minecraft:model", "model": f"rustpower_2:item/{name}"}})
    # Icons whose number was read wrong.
    base = Image.open(ITEMS).convert("RGBA")
    for name, sheet, n in (("diamond_drawplate", base, 27), ("wool_card", base, 28), ("indigo_dye", base, 80),
                           ("flax_seeds", Image.open(items).convert("RGBA"), 3)):
        cut(sheet, n).save(ASSETS / f"textures/item/{name}.png")


def turns(name, when, model, straight=TURN):
    """The parts of a multipart that show `model` for each way a block faces, given its turn for each."""
    return [{"when": {"facing": d, **when}, "apply": {"model": f"rustpower_2:block/{model}", **turn}}
            for d, turn in straight.items()]


# A model with its front to the north, for a block whose `facing` is its back.
BACKED = {"south": {}, "west": {"y": 90}, "north": {"y": 180}, "east": {"y": 270}, "up": {"x": 90}, "down": {"x": 270}}


def blades(folder):
    """The wind turbine's rotors (TileWindTurbineRenderer) as a table the mod draws them from."""
    rows = []
    for name, obj in (("TURBINE", "vawt"), ("WINDMILL", "windmill")):
        quads = []
        for group, faces in obj_groups(folder / f"{obj}.obj").items():
            red = group[-1] in "246"
            for face in faces:
                # Down the sprite first, as the engine takes a quad.
                if abs(face[0][1][0] - face[1][1][0]) > abs(face[0][1][1] - face[1][1][1]):
                    face = face[1:] + face[:1]
                corners = ", ".join(f"[{', '.join(str(round(c)) for c in p)}]" for p, _ in face)
                (u0, v0), (u1, v1) = face[0][1], face[2][1]
                # obj_groups counts in sprites of a sheet; this texture is one whole sheet.
                uv = ", ".join(str(round(c)) for c in (u0, v0, u1, v1))
                quads.append(f"    ([{corners}], [{uv}], {str(red).lower()}),\n")
        rows.append(f"#[rustfmt::skip]\npub const {name}: [Blade; {len(quads)}] = [\n{''.join(quads)}];\n")
    head = """//! Written by gen_content.py from the original's vawt.obj and windmill.obj: the rotors of the wind
//! turbine with their axis upright.

/// A face: its corners in 256ths of a block, its part of the sheet in pixels of 256, and whether
/// it is dyed red.
pub type Blade = ([[i16; 3]; 4], [i16; 4], bool);

"""
    (Path(__file__).parent / "src/render/blades.rs").write_text(head + "\n".join(rows))


def engine():
    """The blulectric engine (RenderBlueEngine), and as a table its plate and gear, which the mod
    draws moving (TileBlueEngineRenderer)."""
    folder, name = JARS / "redpowercompat/eloraam/compat", "blulectric_engine"
    # Its .obj files count in pixels, not in blocks.
    base, plate, gear = ({g: [[(tuple(round(c / 16, 3) for c in p), uv) for p, uv in face] for face in faces]
                          for g, faces in obj_groups(folder / f"btengine{n}.obj").items()} for n in (1, 2, 3))
    compat = lambda n: sprite(folder / "compat1.png", n)
    when = []
    for state, charged, active in ((1, "false", None), (2, "true", "false"), (3, "true", "true")):
        model = together(planes(base["0"] + base[f"1_{state}"], tile_of=compat), particle=compat(0))
        write(ASSETS / f"models/block/{name}_{state}.json", model)
        when += turns(name, {"charged": charged, **({"active": active} if active else {})}, f"{name}_{state}", STAND)
    write(ASSETS / f"blockstates/{name}.json", {"multipart": when})
    held = planes(base["0"] + base["1_1"] + plate["0"], tile_of=compat)
    shown(name, {"display": DISPLAY, **together(held, particle=compat(0))})
    path = DATA / f"horizon/block/{name}.json"
    block = json.loads(path.read_text())
    block["template"] = "minecraft:glass"
    block["properties"]["requires_tool"] = True
    block["state_properties"] = {"facing": {"type": "enum", "values": sorted(STAND)},
                                 "charged": {"type": "boolean"}, "active": {"type": "boolean"}}
    block["default_state"] = {"facing": "north", "charged": "false", "active": "false"}
    write(path, block)

    rows = []
    for title, faces in (("PLATE", plate["0"]), ("GEAR", gear["0"])):
        quads = []
        for face in faces:
            # Down the sprite first, as the engine takes a quad.
            if abs(face[0][1][0] - face[1][1][0]) > abs(face[0][1][1] - face[1][1][1]):
                face = face[1:] + face[:1]
            tile = int(min(u for _, (u, _) in face) // 16 + min(v for _, (_, v) in face) // 16 * 16)
            corners = ", ".join(f"[{', '.join(str(round(c * 16)) for c in p)}]" for p, _ in face)
            (u0, v0), (u1, v1) = face[0][1], face[2][1]
            x, y = tile % 16 * 16, tile // 16 * 16
            uv = ", ".join(str(round(c)) for c in (u0 - x, v0 - y, u1 - x, v1 - y))
            compat(tile)
            quads.append(f"    ([{corners}], [{uv}], {tile}),\n")
        rows.append(f"#[rustfmt::skip]\npub const {title}: [Part; {len(quads)}] = [\n{''.join(quads)}];\n")
    head = """//! Written by gen_content.py from the original's btengine2.obj and btengine3.obj: what moves on the
//! blulectric engine, standing upright.

/// A face: its corners in 256ths of a block, its part of its sprite in pixels, and which sprite of
/// compat1.png that is.
pub type Part = ([[i16; 3]; 4], [i16; 4], u8);

"""
    (Path(__file__).parent / "src/render/engine_parts.rs").write_text(head + "\n".join(rows))


def machine_models():
    """The machines the original draws from an .obj, and the panels that are a box."""
    folder, models = MACHINE.parent, ASSETS / "models/block"
    machine1, machine2 = (lambda n: sprite(MACHINE, n)), (lambda n: sprite(folder / "machine2.png", n))
    control = JARS / "RedPowerControl-2.0pr5b2/eloraam/control/control1.png"

    def states(name, more, default):
        path = DATA / f"horizon/block/{name}.json"
        block = json.loads(path.read_text())
        block["state_properties"] = {"facing": block["state_properties"]["facing"], **more}
        # One can see past them, so what is beside them is drawn and they let light in.
        if name != "wind_turbine":
            block["template"] = "minecraft:glass"
            block["properties"]["requires_tool"] = True
        write(path, {**block, "default_state": {"facing": "north", **default}})

    def lit(model):
        return {**model, "elements": [{**e, "light_emission": 15} for e in model["elements"]]}

    # The accelerator (RenderAccel): its foot points where it faces, with an arm to each tube.
    parts = obj_groups(folder / "accel.obj")
    when = []
    for charged in (0, 1):
        body = together(planes(parts["0"] + parts[f"1_{1 + charged}"], tile_of=machine1), particle=ref(150))
        write(models / f"accelerator_{'on' if charged else 'off'}.json", lit(body) if charged else body)
        when += turns("accelerator", {"charged": str(bool(charged)).lower()}, f"accelerator_{'on' if charged else 'off'}")
    for end, group in (("front", 2), ("back", 3)):
        for joined, n in (("magtube", 1), ("tube", 2)):
            write(models / f"accelerator_{end}_{joined}.json",
                  together(planes(parts[f"{group}_{n}"], tile_of=machine1), particle=ref(150)))
            when += turns("accelerator", {end: joined}, f"accelerator_{end}_{joined}")
    write(ASSETS / "blockstates/accelerator.json", {"multipart": when})
    shown("accelerator", {"display": DISPLAY, **together(planes(parts["0"] + parts["1_1"], tile_of=machine1), particle=ref(150))})
    joins = {"type": "enum", "values": ["none", "tube", "magtube"]}
    states("accelerator", {"charged": {"type": "boolean"}, "front": joins, "back": joins},
           {"charged": "false", "front": "none", "back": "none"})

    # The pump (RenderPump), its slide at rest unless the mod draws it moving (TilePumpRenderer).
    parts, slide = obj_groups(folder / "pump1.obj"), obj_groups(folder / "pump2.obj")["0"]
    slide = [[((x + 6, y, z), uv) for (x, y, z), uv in face] for face in slide]
    when = []
    for state, charged, active in ((1, "false", None), (2, "true", "false"), (3, "true", "true")):
        write(models / f"pump_{state}.json", together(planes(parts["0"] + parts[f"1_{state}"], tile_of=machine1), particle=ref(150)))
        when += turns("pump", {"charged": charged, **({"active": active} if active else {})}, f"pump_{state}", BACKED)
    write(models / "pump_slide.json", together(planes(slide, tile_of=machine1), particle=ref(150)))
    when += turns("pump", {"active": "false"}, "pump_slide", BACKED)
    write(ASSETS / "blockstates/pump.json", {"multipart": when})
    shown("pump", {"display": DISPLAY, **together(planes(parts["0"] + parts["1_1"] + slide, tile_of=machine1), particle=ref(150))})
    states("pump", {"charged": {"type": "boolean"}, "active": {"type": "boolean"}}, {"charged": "false", "active": "false"})

    # The transformer (RenderTransformer): the 100 V side is the one it faces.
    faces = [[(tuple(c / 16 for c in p), uv) for p, uv in face] for face in obj_groups(folder / "transform.obj")["0"]]
    shown("transformer", {"display": DISPLAY, **together(planes(faces, tile_of=machine2), particle=machine2(16))})
    states("transformer", {}, {})
    write(ASSETS / "blockstates/transformer.json", {"variants": {
        f"facing={d}": {"model": "rustpower_2:block/transformer", **turn} for d, turn in BACKED.items()}})

    # The wind turbine (RenderWindTurbine): its blades' side is the one it faces. The mod draws them.
    cube = {"down": 150, "up": 158, "north": 157, "south": 157, "west": 156, "east": 156}
    Image.open(folder / "vawt.png").convert("RGBA").save(ASSETS / "textures/block/vawt.png")
    shown("wind_turbine", {"parent": "minecraft:block/cube", "textures": {
        "particle": machine1(156), "blades": "rustpower_2:block/vawt", **{s: machine1(n) for s, n in cube.items()}}})
    write(ASSETS / "blockstates/wind_turbine.json", {"variants": {
        f"facing={AWAY[d]}": {"model": "rustpower_2:block/wind_turbine", **turn} for d, turn in TURN.items()}})
    states("wind_turbine", {}, {})
    path = DATA / "horizon/block/wind_turbine.json"
    block = json.loads(path.read_text())
    block["state_properties"]["facing"]["values"] = ["down", "east", "north", "south", "up", "west"]
    write(path, block)
    blades(folder)

    # The grate (RenderGrate): its pipe's plate where it faces, seen from inside too.
    side, top, plate, inner = (machine1(n) for n in (44, 43, 45, 46))
    whole = [0, 0, 16, 16]
    for d in ("north", "up", "down"):
        faces = {s: {"texture": "#plate" if s == d else "#top" if s in ("up", "down") else "#side", "uv": whole} for s in SIDES}
        elements = [{"from": [0, 0, 0], "to": [16, 16, 16], "faces": faces}]
        for axis, pair in enumerate((("west", "east"), ("down", "up"), ("north", "south"))):
            for i, s in enumerate(pair):
                lo, hi = [0.16] * 3, [15.84] * 3
                lo[axis] = hi[axis] = (0.16, 15.84)[i]
                elements.append({"from": lo, "to": hi, "faces": {
                    AWAY[s]: {"texture": "#inner" if s == d else "#top", "uv": whole}}})
        write(models / f"grate{'' if d == 'up' else '_' + d}.json", {"display": DISPLAY, "textures": {
            "plate": plate, "top": top, "side": side, "inner": inner, "particle": top}, "elements": elements})
    write(ASSETS / "blockstates/grate.json", {"variants": {
        "facing=up": {"model": "rustpower_2:block/grate"}, "facing=down": {"model": "rustpower_2:block/grate_down"},
        **{f"facing={d}": {"model": "rustpower_2:block/grate_north", **({"y": y} if y else {})}
           for d, y in (("north", 0), ("east", 90), ("south", 180), ("west", 270))}}})

    # The solar panel and the backplane with and without its RAM: the original leaves out the
    # faces it stands on.
    def slab(name, high, top, north, east, bottom=None):
        uv = [0, 16 - high, 16, 16]
        faces = {"up": {"texture": "#up", "uv": whole}, **{s: {"texture": "#north", "uv": uv} for s in ("north", "south")},
                 **{s: {"texture": "#east", "uv": uv} for s in ("west", "east")}}
        textures = {"up": top, "north": north, "east": east, "particle": top}
        if bottom:
            faces["down"] = {"texture": "#down", "uv": whole}
            textures["down"] = bottom
        shown(name, {"display": DISPLAY, "textures": textures,
                     "elements": [{"from": [0, 0, 0], "to": [16, high, 16], "faces": faces}]})

    slab("solar_panel", 4, machine1(85), machine1(86), machine1(86), machine1(85))
    slab("backplane", 2, *(sprite(control, n) for n in (18, 17, 16)))
    slab("ram_module", 16, *(sprite(control, n) for n in (34, 33, 32)))


PIPE = [6, 6, 10, 10]


def pipes():
    """The pipe (RenderPipe): a square run with a window, whose flanges and liquid the mod draws."""
    models = ASSETS / "models/block"

    def ring(y0, y1):
        return [wall(s, (6, y0, 6), (10, y1, 10), "#side", [6, 16 - y1, 10, 16 - y0]) for s in SIDES[2:]]

    core = [wall(s, (6, 6, 6), (10, 10, 10), "#end", PIPE) for s in SIDES]
    textures = {"side": sprite(MACHINE, 26), "end": sprite(MACHINE, 28), "particle": sprite(MACHINE, 28)}
    flange = {"flange": sprite(MACHINE, 27)}
    collars = [box([4, y, 4], [12, y + 2, 12], "#flange", "#flange", [4, 4, 12, 12], [4, 14, 12, 16]) for y in (0, 14)]
    ends = [wall(s, (6, 0, 6), (10, 16, 10), "#end", PIPE) for s in SIDES[:2]]
    write(models / "pipe.json", {"textures": textures, "elements": core})
    write(models / "pipe_cap.json", {"textures": textures, "elements": core[:1]})
    write(models / "pipe_arm.json", {"textures": textures, "elements": ring(0, 6)})
    write(models / "pipe_straight.json", {"textures": textures, "elements": ring(0, 16)})
    write(models / "pipe_item.json", {"parent": "minecraft:block/block", "textures": {**textures, **flange},
                                      "elements": ring(0, 16) + ends + collars})

    def apply(path, turn):
        return {"model": f"rustpower_2:block/{path}", **turn}

    parts = [{"when": {s: "false" for s in SIDES}, "apply": apply("pipe", {})}]
    parts += [{"when": when_cap(d), "apply": apply("pipe_cap", TURN[d])} for d in SIDES]
    parts += [{"when": when_arm(d), "apply": apply("pipe_arm", TURN[d])} for d in SIDES]
    parts += [{"when": when_straight(a), "apply": apply("pipe_straight", TURN[a[0]])} for a in AXES]
    write(ASSETS / "blockstates/pipe.json", {"multipart": parts})
    write(ASSETS / "items/pipe.json", {"model": {"type": "minecraft:model", "model": "rustpower_2:block/pipe_item"}})
    path = DATA / "horizon/block/pipe.json"
    write(path, {"template": "minecraft:chorus_plant", "properties": json.loads(path.read_text())["properties"],
                 "item": True, "connects_to": "#rustpower_2:pipe_connects", "thickness": 8})
    write(DATA / "tags/block/pipe_connects.json", {"values": [f"rustpower_2:{n}" for n in ("pipe", "grate", "pump")]})


LIGHTS = JARS / "redpowerdigital/eloraam/lighting/lighting1.png"
# RenderShapedLamp.lightColors, in the original's order.
LIGHT_COLORS = dict(zip(COLORS, (
    16777215, 12608256, 11868853, 7308529, 12566272, 7074048, 15812213, 5460819, 9671571, 34695, 6160576,
    1250240, 5187328, 558848, 10620678, 2039583)))
# How a model standing on the floor turns to point each way.
STAND = {"up": {}, "down": {"x": 180}, "north": {"x": 90}, "south": {"x": 90, "y": 180},
         "east": {"x": 90, "y": 90}, "west": {"x": 90, "y": 270}}


# minecraft:block/block's.
DISPLAY = {
    "gui": {"rotation": [30, 225, 0], "translation": [0, 0, 0], "scale": [0.625, 0.625, 0.625]},
    "ground": {"rotation": [0, 0, 0], "translation": [0, 3, 0], "scale": [0.25, 0.25, 0.25]},
    "fixed": {"rotation": [0, 0, 0], "translation": [0, 0, 0], "scale": [0.5, 0.5, 0.5]},
    "thirdperson_righthand": {"rotation": [75, 45, 0], "translation": [0, 2.5, 0], "scale": [0.375, 0.375, 0.375]},
    "firstperson_righthand": {"rotation": [0, 45, 0], "translation": [0, 0, 0], "scale": [0.4, 0.4, 0.4]},
    "firstperson_lefthand": {"rotation": [0, 225, 0], "translation": [0, 0, 0], "scale": [0.4, 0.4, 0.4]}}


def faded(rgb):
    parts = [rgb >> 16, rgb >> 8 & 255, rgb & 255]
    mean = sum(parts) // 3
    r, g, b = ((p + 2 * mean) // 5 for p in parts)
    return r << 16 | g << 8 | b


def box(lo, hi, top, side, tops, sides):
    faces = {f: {"texture": side, "uv": sides} for f in ("north", "south", "west", "east")}
    faces |= {f: {"texture": top, "uv": tops} for f in ("up", "down")}
    return {"from": lo, "to": hi, "faces": faces}


def halo(rgb, strength):
    """A sprite of flat colour that adds `strength` of `rgb` to what is behind it. The original blends by
    adding (LightingProxyClient), which a block's sprite cannot: the colour is raised to its brightest
    and the rest is left to the alpha, so a dark lamp darkens nothing."""
    parts = [rgb >> 16, rgb >> 8 & 255, rgb & 255]
    top = max(parts)
    return Image.new("RGBA", (16, 16), (*(p * 255 // top for p in parts), round(strength * top)))


def shine(lo, hi, sides=SIDES):
    """The glow round a lit lamp."""
    return {"from": lo, "to": hi, **UNSHADED, "light_emission": 15,
            "faces": {s: {"texture": "#halo", "uv": [0, 0, 16, 16]} for s in sides}}


def turned(b, d):
    """The box of a lamp on the floor, for one that points to `d`."""
    x0, y0, z0, x1, y1, z1 = b
    return {"up": b, "down": [x0, 1 - y1, z0, x1, 1 - y0, z1], "south": [x0, z0, y0, x1, z1, y1],
            "north": [x0, z0, 1 - y1, x1, z1, 1 - y0], "east": [y0, x0, z0, y1, x1, z1],
            "west": [1 - y1, x0, z0, 1 - y0, x1, z1]}[d]


def lamps():
    """BlockLamp and BlockShapedLamp. The full lamp lights as vanilla's does; the others are a dark
    and a lit block each, which src/lighting swaps."""
    sheet = Image.open(LIGHTS).convert("RGBA")
    textures, models = ASSETS / "textures/block", ASSETS / "models/block"
    for n in (48, 51, 54, 55):
        cut(sheet, n).save(textures / f"lighting1_{n:03}.png")
    for i, color in enumerate(COLORS):
        for state, n, rgb in (("off", 16 + i, faded(LIGHT_COLORS[color])), ("on", 32 + i, LIGHT_COLORS[color])):
            cut(sheet, n).save(textures / f"lighting1_{n:03}.png")
            tex = f"rustpower_2:block/lighting1_{n:03}"
            write(models / f"lamp_{color}_{state}.json", {"parent": "minecraft:block/cube_all", "textures": {"all": tex}})
            for tile, part in ((49, "fixture_end"), (50, "fixture_side"), (52, "cage_lamp_end"), (53, "cage_lamp_side")):
                tinted(cut(sheet, tile), rgb).save(textures / f"{part}_{color}_{state}.png")
            glow = {f"{p}_{e}": f"rustpower_2:block/{p}_{e}_{color}_{state}" for p in ("fixture", "cage_lamp") for e in ("end", "side")}
            write(models / f"fixture_{color}_{state}.json", {
                "display": DISPLAY,
                "textures": {"base": "rustpower_2:block/lighting1_048", "particle": "rustpower_2:block/lighting1_048",
                             "end": glow["fixture_end"], "side": glow["fixture_side"]},
                "elements": [box([2, 0, 2], [14, 2, 14], "#base", "#base", [2, 2, 14, 14], [2, 14, 14, 16]),
                             box([3, 2, 3], [13, 8, 13], "#end", "#side", [3, 3, 13, 13], [3, 8, 13, 14])]})
            cage = [wall(d, (4, 2, 4), (12, 12, 12), "#cage", [4, 4, 12, 14]) for d in SIDES[2:]]
            cage.append(wall("up", (4, 2, 4), (12, 12, 12), "#cage_end", [4, 4, 12, 12]))
            write(models / f"cage_lamp_{color}_{state}.json", {
                "display": DISPLAY,
                "textures": {"base": "rustpower_2:block/lighting1_051", "particle": "rustpower_2:block/lighting1_051",
                             "end": glow["cage_lamp_end"], "side": glow["cage_lamp_side"],
                             "cage": "rustpower_2:block/lighting1_055", "cage_end": "rustpower_2:block/lighting1_054"},
                "elements": [box([3, 0, 3], [13, 2, 13], "#base", "#base", [3, 3, 13, 13], [3, 14, 13, 16]),
                             box([5, 2, 5], [11, 11, 11], "#end", "#side", [5, 5, 11, 11], [5, 5, 11, 14]), *cage]})
        # Lit in the world, each is as bright as can be and has a glow; in the hand it has none.
        lit = {**UNSHADED, "light_emission": 15}
        for kind, strength, lo, hi, sides in (
                ("lamp", 0.5, [-0.8] * 3, [16.8] * 3, SIDES),
                ("fixture", 0.3, [2.2, 2, 2.2], [13.8, 8.8, 13.8], SIDES[1:]),
                ("cage_lamp", 0.3, [4.5, 2, 4.5], [11.5, 11.5, 11.5], SIDES[1:])):
            halo(LIGHT_COLORS[color], strength).save(textures / f"{kind}_halo_{color}.png")
            made = json.loads((models / f"{kind}_{color}_on.json").read_text())
            if kind == "lamp":
                made = {"textures": {"all": made["textures"]["all"], "particle": made["textures"]["all"]},
                        "elements": [{"from": [0, 0, 0], "to": [16, 16, 16], **lit, "faces": {
                            s: {"texture": "#all", "cullface": s} for s in SIDES}}]}
            else:
                made["elements"][1] |= lit
                made.pop("display")
            made["textures"]["halo"] = f"rustpower_2:block/{kind}_halo_{color}"
            made["elements"].append(shine(lo, hi, sides))
            write(models / f"{kind}_{color}_lit.json", {"ambientocclusion": False, **made})
    paint = {"color": {"type": "enum", "values": [*COLORS]}}

    def model(kind, color, on, turn=None):
        return {"model": f"rustpower_2:block/{kind}_{color}_{'on' if on else 'off'}", **(turn or {})}

    def placed(kind, color, on, turn=None):
        return {**model(kind, color, on, turn), **({"model": f"rustpower_2:block/{kind}_{color}_lit"} if on else {})}

    def finish(name, kind, on, variants, item):
        write(ASSETS / f"blockstates/{name}.json", {"variants": variants})
        cases = [{"when": c, "model": {"type": "minecraft:model", **model(kind, c, on)}} for c in COLORS]
        write(ASSETS / f"items/{name}.json", {"model": {
            "type": "minecraft:select", "property": "minecraft:block_state", "block_state_property": "color",
            "cases": cases, "fallback": cases[0]["model"]}})
        write(DATA / f"loot_table/blocks/{name}.json", {"type": "minecraft:block", "pools": [{
            "rolls": 1, "condition": {"type": "minecraft:survives_explosion"},
            "entries": [{"type": "minecraft:item", "name": f"rustpower_2:{item}", "modifier": {
                "type": "minecraft:copy_state", "block": f"rustpower_2:{name}", "properties": ["color"]}}]}],
            "random_sequence": f"rustpower_2:blocks/{name}"})

    full = {"hardness": 0.5, "explosion_resistance": 1.5, "sounds": "minecraft:glass"}
    for name, light, item in (("lamp", None, "lamp"), ("lamp_lit", 15, "lamp"), ("lamp_inverted", 0, "lamp_inverted_lit"),
                              ("lamp_inverted_lit", 15, "lamp_inverted_lit")):
        template = "minecraft:redstone_lamp" if light is None else "minecraft:glowstone"
        props = full if light is None else {**full, "light": light}
        write(DATA / f"horizon/block/{name}.json", {"template": template, "properties": props, "item": True,
                                                    "state_properties": paint, "default_state": {"color": "white"}})
        if light is None:
            variants = {f"color={c},lit={v}": placed("lamp", c, v == "true") for c in COLORS for v in ("false", "true")}
        else:
            variants = {f"color={c}": placed("lamp", c, light) for c in COLORS}
        finish(name, "lamp", bool(light), variants, item)
    for base, kind, b in (("lumar_fixture", "fixture", [.125, 0, .125, .875, .5, .875]),
                          ("cage_lamp", "cage_lamp", [.1875, 0, .1875, .8125, .75, .8125])):
        old = json.loads((DATA / f"horizon/block/{base}.json").read_text())["properties"]
        old.pop("light", None)
        for inverted in ("", "_inverted"):
            for light, end in ((0, ""), (15, "_lit")):
                name = base + inverted + end
                write(DATA / f"horizon/block/{name}.json", {
                    "template": "minecraft:end_rod", "properties": {**old, "light": light}, "item": not end,
                    "shapes": {"property": "facing", "values": {d: [turned(b, d)] for d in STAND}},
                    "state_properties": paint, "default_state": {"color": "white"}})
                variants = {f"color={c},facing={d}": placed(kind, c, light, t) for c in COLORS for d, t in STAND.items()}
                # The original's inverted ones show lit in the hand.
                finish(name, kind, bool(inverted), variants, base + inverted)
                if end:
                    (ASSETS / f"items/{name}.json").unlink()
    lang_path = ASSETS / "lang/en_us.json"
    lang = json.loads(lang_path.read_text())
    tab_path = DATA / "horizon/creative_tab/rustpower_2.json"
    tab = json.loads(tab_path.read_text())
    items = Image.open(ITEMS).convert("RGBA")
    glass, torch, dust = "minecraft:glass", "minecraft:redstone_torch", "minecraft:redstone"
    recipes = (("lamp", "lamp", ["GLG", "GLG", "GRG"], dust), ("lamp_inverted", "lamp_inverted_lit", ["GLG", "GLG", "GRG"], torch),
               ("lumar_fixture", "lumar_fixture", ["GLG", "GLG", "SRS"], dust),
               ("lumar_fixture_inverted", "lumar_fixture_inverted", ["GLG", "GLG", "SRS"], torch),
               ("cage_lamp", "cage_lamp", ["ILI", "GLG", "SRS"], dust),
               ("cage_lamp_inverted", "cage_lamp_inverted", ["ILI", "GLG", "SRS"], torch))
    keys = {"G": glass, "S": "minecraft:smooth_stone_slab", "I": "minecraft:iron_bars"}
    for i, color in enumerate(COLORS):
        lumar = "lumar" if color == "white" else f"{color}_lumar"
        lang[f"item.rustpower_2.{lumar}"] = f"{color.replace('_', ' ').title()} Lumar"
        cut(items, 32 + i).save(ASSETS / f"textures/item/{lumar}.png")
        write(ASSETS / f"models/item/{lumar}.json",
              {"parent": "minecraft:item/generated", "textures": {"layer0": f"rustpower_2:item/{lumar}"}})
        write(ASSETS / f"items/{lumar}.json", {"model": {"type": "minecraft:model", "model": f"rustpower_2:item/{lumar}"}})
        write(DATA / f"horizon/item/{lumar}.json",
              {"template": "minecraft:glowstone_dust", "max_stack_size": 64, "rarity": "common"})
        if f"rustpower_2:{lumar}" not in tab["items"]:
            tab["items"].insert(tab["items"].index("rustpower_2:lumar") + i, f"rustpower_2:{lumar}")
        dyes = [f"minecraft:{color}_dye", *DYES.get(color, [])]
        dye = dyes if len(dyes) > 1 else dyes[0]
        write(DATA / f"recipe/{lumar}.json", {
            "type": "minecraft:crafting_shapeless", "category": "misc", "ingredients": [dust, dye, dye, "minecraft:glowstone_dust"],
            "result": {"id": f"rustpower_2:{lumar}", "count": 2}})
        for file, result, pattern, r in recipes:
            used = {k: v for k, v in {**keys, "L": f"rustpower_2:{lumar}", "R": r}.items() if any(k in p for p in pattern)}
            write(DATA / f"recipe/{file if color == 'white' else f'{color}_{file}'}.json", {
                "type": "minecraft:crafting_shaped", "category": "building", "key": used, "pattern": pattern,
                "result": {"id": f"rustpower_2:{result}", "count": 1, "components": {"minecraft:block_state": {"color": color}}}})
    for inverted, title in (("", ""), ("_inverted", "Inverted ")):
        lang[f"block.rustpower_2.lumar_fixture{inverted}_lit"] = f"{title}Lumar Fixture"
        lang[f"block.rustpower_2.cage_lamp{inverted}_lit"] = f"{title}Cage Lamp"
    lang["block.rustpower_2.lamp_lit"] = "Lamp"
    lang["block.rustpower_2.lamp_inverted_lit"] = "Inverted Lamp"
    lang_path.write_text(json.dumps(lang, indent=2, ensure_ascii=False) + "\n")
    write(tab_path, tab)


WIRES = JARS / "redpowerdigital/eloraam/wiring/redpower1.png"
# Name: half width and height in pixels, strand and end sprites (RenderRedwire). Colours add to the sprite.
STRANDS = {
    "wire_red_alloy": (1, 2, 1, 2), "wire": (1, 2, 1, 2), "wire_insulated": (2, 3, 16, 32), "wire_bundled": (3, 4, 3, 4),
    "wire_blutricity": (2, 3, 8, 9), "wire_blutricity_insulated": (3, 4, 11, 12),
}
# Jacketed ones: the sprite in the middle of an open end, off and on.
JACKETS = {"wire_jacketed": (5, 6), "cable_jacketed": (7, 7), "wire_jacketed_blutricity": (10, 10)}
# What each kind joins besides itself. The solver undoes a join of two colours.
RED = ["wire", "wire_red_alloy", "wire_insulated", "wire_jacketed", "redstone_tube", "frame_redstone_tube"]
CABLES = ["wire_bundled", "cable_jacketed"]
BLUE = ["wire_blutricity", "wire_jacketed_blutricity"]
# The 10 kV wire joins only itself and the back of a transformer.
HIGH = "wire_blutricity_insulated"
GATES = ["not_gate", "and_gate", "or_gate", "nand_gate", "nor_gate", "xor_gate", "xnor_gate", "buffer_gate",
         "multiplexer", "repeater", "timer", "counter", "sequencer", "pulse_former", "toggle_latch", "rs_latch",
         "transparent_latch", "state_cell", "synchronizer", "light_sensor", "randomizer", "null_cell", "invert_cell",
         "non_invert_cell"]
LAMPS = [f"{b}{i}{on}" for b in ("lamp", "lumar_fixture", "cage_lamp") for i in ("", "_inverted") for on in ("", "_lit")]
TAKES = ["deployer", "block_breaker", "transposer", "filter", "item_detector", "igniter", "assembler", "ejector",
         "relay", "frame_motor", "manager", "regulator", "retriever", "sorting_machine", "accelerator", "grate"]
VOLTS = ["blulectric_furnace", "blulectric_alloy_furnace", "charging_bench", "battery_box", "frame_motor", "retriever",
         "sorting_machine", "wind_turbine", "thermopile", "sortron", "manager", "solar_panel", "pump", "accelerator",
         "transformer", "blulectric_engine"]
VANILLA_RED = ["#minecraft:buttons", "#minecraft:pressure_plates", "#minecraft:doors", "#minecraft:trapdoors",
               "#minecraft:fence_gates", *(f"minecraft:{n}" for n in (
                   "lever", "redstone_torch", "redstone_wall_torch", "redstone_block", "redstone_wire", "redstone_lamp",
                   "repeater", "comparator", "observer", "piston", "sticky_piston", "dispenser", "dropper", "crafter",
                   "note_block", "tnt", "target", "daylight_detector", "powered_rail", "activator_rail",
                   "detector_rail", "tripwire_hook", "hopper"))]


def strand(half, high, z0, z1, ends=("north", "south"), up=True):
    """A length of wire along z on the floor. The sprite's middle is its top, its edges the sides."""
    lo, hi = 8 - half, 8 + half
    faces = {"up": {"texture": "#top", "uv": [lo, z0, hi, z1]}, "down": {"texture": "#top", "uv": [lo, z0, hi, z1]},
             "west": {"texture": "#top", "uv": [0, z0, high, z1], "rotation": 90},
             "east": {"texture": "#top", "uv": [0, z0, high, z1], "rotation": 90}}
    if not up:
        del faces["up"]
    for d in ends:
        faces[d] = {"texture": "#end", "uv": [lo, 16 - high, hi, 16]}
    return {"from": [lo, 0, z0], "to": [hi, high, z1], "faces": faces}


def strands(half, high):
    lo, hi = 8 - half, 8 + half
    node = {"texture": "#end", "uv": [lo, lo, hi, hi]}
    side = {"texture": "#top", "uv": [lo, 0, hi, high]}
    post = {d: {"texture": "#top", "uv": [lo, 0, hi, 16 - high]} for d in SIDES[2:]}
    return {
        "alone": [strand(half, high, 4, 12)],
        "end": [strand(half, high, 0, 12)],
        "straight": [strand(half, high, 0, 16)],
        "node": [{"from": [lo, 0, lo], "to": [hi, high, hi],
                  "faces": {"up": node, "down": node, **{d: side for d in SIDES[2:]}}}],
        "arm": [strand(half, high, 0, lo, ("north",))],
        # Ours join up and down too, which the original's do on a wall.
        "post": [{"from": [lo, high, lo], "to": [hi, 16, hi], "faces": post}],
    }


def flat_parts():
    """Where each part of a wire on the floor shows: (when, part, turn)."""
    turns = {"north": {}, "south": {"y": 180}, "west": {"y": 270}, "east": {"y": 90}}
    ns, we = ("north", "south"), ("west", "east")
    none = {d: "false" for d in (*ns, *we)}
    out = [(none, "alone", {}), ({**none, "north": "true", "south": "true"}, "straight", {}),
           ({**none, "west": "true", "east": "true"}, "straight", {"y": 90})]
    out += [({**none, d: "true"}, "end", turns[d]) for d in (*ns, *we)]
    out.append(({"OR": [{a: "true", b: "true"} for a in ns for b in we]}, "node", {}))
    for d in (*ns, *we):
        across = we if d in ns else ns
        out.append(({"OR": [{d: "true", o: "true"} for o in across]}, "arm", turns[d]))
    return [*out, ({"up": "true"}, "post", {})]


def wires():
    sheet = Image.open(WIRES).convert("RGBA")
    textures, models = ASSETS / "textures/block", ASSETS / "models/block"

    def sprite(n, tint=None, name=None):
        name = name or f"redpower1_{n:03}"
        cut(sheet, n).save(textures / f"{name}.png") if tint is None else tinted(cut(sheet, n), tint).save(textures / f"{name}.png")
        return f"rustpower_2:block/{name}"

    def block(name, tag, parts, powered, colors, default, item, shape=None):
        path = DATA / f"horizon/block/{name}.json"
        old = json.loads(path.read_text())["properties"]
        props = {**({"color": {"type": "enum", "values": colors}} if colors else {}),
                 **({"powered": {"type": "boolean"}} if powered else {})}
        data = {"template": "minecraft:chorus_plant", "properties": old, "item": True,
                "connects_to": f"#rustpower_2:{tag}"}
        if shape:
            data["shapes"] = {"property": "up", "values": {v: [shape] for v in ("true", "false")}}
        else:
            data["thickness"] = 8
        if props:
            data["state_properties"] = props
            data["default_state"] = {**({"color": default} if colors else {}), **({"powered": "false"} if powered else {})}
        write(path, data)
        write(ASSETS / f"blockstates/{name}.json", {"multipart": parts})
        write(ASSETS / f"items/{name}.json", {"model": item})
        if colors:
            write(DATA / f"loot_table/blocks/{name}.json", {"type": "minecraft:block", "pools": [{
                "rolls": 1, "condition": {"type": "minecraft:survives_explosion"},
                "entries": [{"type": "minecraft:item", "name": f"rustpower_2:{name}", "modifier": {
                    "type": "minecraft:copy_state", "block": f"rustpower_2:{name}", "properties": ["color"]}}]}],
                "random_sequence": f"rustpower_2:blocks/{name}"})

    def ref_model(path):
        return {"type": "minecraft:model", "model": f"rustpower_2:block/{path}"}

    for name, (half, high, top, end) in STRANDS.items():
        powered = name in RED
        colors = {"wire_insulated": [*COLORS], "wire_bundled": ["none", *COLORS]}.get(name)
        for part, elements in strands(half, high).items():
            write(models / f"{name}_{part}.json", {"elements": elements, "textures": {"particle": "#top"}})
        looks = {}
        for color in colors or [None]:
            for on in ((False, True) if powered else (False,)):
                i = [*COLORS].index(color) if color in COLORS else 0
                if name in ("wire", "wire_red_alloy"):
                    # 0.3 of full red without power.
                    kind, rgb = ("on", 0xFF0000) if on else ("off", 0x4D0000)
                    look = (sprite(1, rgb, f"red_alloy_{kind}"), sprite(2, rgb, f"red_alloy_end_{kind}"))
                elif name == "wire_insulated":
                    look = (sprite(16 + i), sprite((48 if on else 32) + i))
                elif color in COLORS:
                    look = (sprite(64 + i), sprite(80 + i))
                else:
                    look = (sprite(top), sprite(end))
                looks[color, on] = look
        parts, items = [], {}
        for (color, on), (t, e) in looks.items():
            suffix = "".join((f"_{color}" if color and color != "none" else "", "_on" if on else ""))
            state = {**({"color": color} if color else {}), **({"powered": str(on).lower()} if powered else {})}
            for when, part, turn in flat_parts():
                path = f"{name}{suffix}_{part}"
                if suffix:
                    write(models / f"{path}.json", {"parent": f"rustpower_2:block/{name}_{part}",
                                                    "textures": {"top": t, "end": e, "particle": t}})
                else:
                    own = {"elements": strands(half, high)[part], "textures": {"top": t, "end": e, "particle": t}}
                    write(models / f"{path}.json", own)
                parts.append({"when": also(when, **state), "apply": {"model": f"rustpower_2:block/{path}", **turn}})
            if not on:
                write(models / f"{name}{suffix}_item.json", {"parent": "minecraft:block/block",
                      "elements": strands(half, high)["straight"], "textures": {"top": t, "end": e, "particle": t}})
                items[color] = ref_model(f"{name}{suffix}_item")
        first = next(iter(items.values()))
        item = first if not colors else {
            "type": "minecraft:select", "property": "minecraft:block_state", "block_state_property": "color",
            "cases": [{"when": c, "model": m} for c, m in items.items()], "fallback": first}
        block(name, f"{name}_connects", parts, powered, colors, (colors or [None])[0], item, [0, 0, 0, 1, high / 16, 1])

    for name, (off, on) in JACKETS.items():
        powered = name in RED
        parts = []
        for lit in ((False, True) if powered else (False,)):
            look = {"side": "minecraft:block/oak_planks", "end": sprite(on if lit else off), "particle": "minecraft:block/oak_planks"}
            for shape, elements in shapes().items():
                path = f"{name}{'_on' if lit else ''}_{shape}"
                model = {"textures": look, "elements": [jacket(e, shape) for e in elements]}
                write(models / f"{path}.json", {"parent": "minecraft:block/block", **model} if shape == "item" else model)
            where = [({s: "false" for s in SIDES}, "core", {})]
            where += [(when_cap(d), "cap", TURN[d]) for d in SIDES] + [(when_arm(d), "arm", TURN[d]) for d in SIDES]
            where += [(when_straight(a), "straight", TURN[a[0]]) for a in AXES]
            for when, shape, turn in where:
                state = {"powered": str(lit).lower()} if powered else {}
                parts.append({"when": also(when, **state) if state else when,
                              "apply": {"model": f"rustpower_2:block/{name}{'_on' if lit else ''}_{shape}", **turn}})
        block(name, f"{name}_connects", parts, powered, None, None, ref_model(f"{name}_item"))

    ours = lambda names: [f"rustpower_2:{n}" for n in names]
    signal = ours(GATES + LAMPS + TAKES) + VANILLA_RED
    joins = {"wire": RED, "wire_red_alloy": RED, "wire_jacketed": RED, "wire_insulated": [*RED, *CABLES, "io_expander", "bus_transceiver"],
             **{c: [*CABLES, "wire_insulated", "io_expander", "bus_transceiver", "assembler"] for c in CABLES}, **{b: BLUE + VOLTS for b in BLUE},
             HIGH: [HIGH, "transformer"]}
    for name, names in joins.items():
        write(DATA / f"tags/block/{name}_connects.json", {"values": ours(names) + (signal if name in RED else [])})


def jacket(element, shape):
    """A tube's box as a jacket's: the cover, and the wire showing in the ends of one on its own."""
    low, high = element["from"], element["to"]
    open_end = low[1] == high[1] and shape in ("core", "item")
    face = {"texture": "#end", "uv": ALL} if open_end else {"texture": "#side"}
    return {**element, "faces": {d: dict(face) for d in element["faces"]}}


WORLD = JARS / "redpowermechanical/eloraam/world/world1.png"


def flax():
    """BlockCustomCrops: stages 0 to 4 on wheat's ages, and the top half of the ripe plant (its meta 5)."""
    sheet = Image.open(WORLD).convert("RGBA")
    models = ASSETS / "models/block"
    metas = [0, 0, 1, 1, 2, 2, 3, 4]
    for meta in range(6):
        cut(sheet, 64 + meta).save(ASSETS / f"textures/block/flax_crop_{meta}.png")

    for meta in range(6):
        write(models / f"flax_crop_{meta}.json",
              {"parent": "minecraft:block/crop", "textures": {"crop": f"rustpower_2:block/flax_crop_{meta}"}})
    write(ASSETS / "blockstates/flax_crop.json", {"variants": {
        f"age={age},half={half}": {"model": f"rustpower_2:block/flax_crop_{meta if half == 'lower' else 5}"}
        for age, meta in enumerate(metas) for half in ("lower", "upper")}})
    path = DATA / "horizon/block/flax_crop.json"
    old = json.loads(path.read_text())
    old["state_properties"] = {"half": {"type": "enum", "values": ["lower", "upper"]}}
    old["default_state"] = {"half": "lower"}
    write(path, old)

    def grown(age):
        return {"type": "minecraft:match_block", "blocks": "rustpower_2:flax_crop", "state": {"age": str(age)}}

    pools = [{"rolls": 1, "condition": grown(7), "entries": [{
        "type": "minecraft:item", "name": "minecraft:string", "modifier": [
            {"type": "minecraft:set_count", "count": {"type": "minecraft:uniform", "min": 1, "max": 3}},
            {"type": "minecraft:apply_bonus", "enchantment": "minecraft:fortune",
             "formula": "minecraft:uniform_bonus_count", "parameters": {"bonusMultiplier": 1}}]}]}]
    seeds = {"type": "minecraft:item", "name": "rustpower_2:flax_seeds"}
    for age, meta in enumerate(metas):
        chance = (meta + 1) / 8
        pools.append({"rolls": 3, "condition": grown(age),
                      "entries": [{**seeds, "condition": {"type": "minecraft:random_chance", "chance": chance}}]})
        # One more try for each level of fortune.
        for level in (1, 2, 3):
            chances = [chance if have >= level else 0.0 for have in range(4)]
            pools.append({"rolls": 1, "condition": grown(age), "entries": [{**seeds, "condition": {
                "type": "minecraft:table_bonus", "enchantment": "minecraft:fortune", "chances": chances}}]})
    write(DATA / "loot_table/blocks/flax_crop.json", {"type": "minecraft:block", "pools": pools,
                                                      "random_sequence": "rustpower_2:blocks/flax_crop"})


def facings():
    """Up and down for the blocks that turn all six ways; the rest only ever face the player."""
    level = ("charging_bench", "cpu", "disk_drive", "display", "monitor", "project_table", "ram_module",
             "solar_panel", "light_sensor", "backplane", "io_expander", "keyboard")
    for path in (DATA / "horizon/block").glob("*.json"):
        block = json.loads(path.read_text())
        file = ASSETS / f"blockstates/{path.stem}.json"
        own = block.get("state_properties", {}).get("facing")
        if path.stem in level and own:
            own["values"] = [v for v in own["values"] if v not in ("up", "down")]
            write(path, block)
            continue
        states = json.loads(file.read_text()) if file.exists() else {}
        north = states.get("variants", {}).get("facing=north")
        if north and block["template"] != "minecraft:repeater" and "facing=up" not in states["variants"]:
            states["variants"] |= {"facing=up": {**north, "x": 270}, "facing=down": {**north, "x": 90}}
            write(file, states)


def main():
    # The engine passes a screen's buttons only for menus of the mod's own.
    for name, slots in {"3x3": 9, **{f"9x{rows}": 9 * rows for rows in range(1, 6)}}.items():
        write(DATA / f"horizon/menu/generic_{name}.json", {"slots": slots, "data_slots": 64})
    gates()
    array_cells()
    transceiver()
    world_blocks()
    lamps()
    wires()
    flax()
    facings()
    machine_models()
    engine()
    pipes()
    machine = Image.open(MACHINE).convert("RGBA")
    for name, sprites in TUBES.items():
        tube(name, *sprites, machine)
    girders(machine)
    ours = [f"rustpower_2:{n}" for n in (*TUBES, *FRAMED) if n != "magtube"]
    machines = [f"rustpower_2:{n}" for n in (
        "accelerator", "block_breaker", "deployer", "ejector", "relay", "filter", "transposer", "item_detector",
        "manager", "regulator", "retriever", "sorting_machine", "sortron", "alloy_furnace", "blulectric_furnace",
        "blulectric_alloy_furnace", "buffer", "buffer_chest", "project_table", "charging_bench", "battery_box",
        "assembler")]
    vanilla = [f"minecraft:{n}" for n in (
        "chest", "trapped_chest", "barrel", "furnace", "blast_furnace", "smoker", "hopper", "dispenser", "dropper",
        "brewing_stand", "crafter")]
    vanilla += ["minecraft:shulker_box"] + [f"minecraft:{c}_shulker_box" for c in COLORS]
    ages = ("", "exposed_", "weathered_", "oxidized_")
    vanilla += [f"minecraft:{wax}{age}copper_chest" for wax in ("", "waxed_") for age in ages]
    # Left out, not refused, where this version has no such block.
    vanilla = [{"id": n, "required": False} for n in vanilla]
    write(DATA / "tags/block/tube_connects.json", {"values": ours + machines + vanilla})
    write(DATA / "tags/block/magtube_connects.json", {"values": ["rustpower_2:accelerator"]})
    paints(Image.open(ITEMS).convert("RGBA"))


main()
