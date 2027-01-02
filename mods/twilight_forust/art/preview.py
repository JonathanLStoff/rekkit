"""Contact sheets of the creature skins wrapped on their boxes, read from hooks/src/creature/render.rs.
Run from the repository root: python mods/twilight_forust/art/preview.py
Per creature: the 64 px skin enlarged, then the front and the side view of its boxes with the skin
wrapped on them (uv as render.rs faces()). Writes target/fleet/scratch/tf-preview/sheet_<n>.png and prints the last path."""
import re
from pathlib import Path

from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parents[3]
RS = ROOT / "mods" / "twilight_forust" / "hooks" / "src" / "creature" / "render.rs"
SKINS = ROOT / "mods" / "twilight_forust" / "content" / "assets" / "twilight_forust" / "textures" / "entity"
OUT = ROOT / "target" / "fleet" / "scratch" / "tf-preview"
TEX = 64
PART = re.compile(r"part\(\s*\[([^\]]+)\],\s*\[([^\]]+)\],\s*\[([^\]]+)\],\s*\[([^\]]+)\]")
CALL = re.compile(r"(\w+)\(((?:[^()]|\([^()]*\))*)\)")
REG = re.compile(r'\(\s*"(\w+)",\s*(\w+)\(((?:[^()]|\((?:[^()]|\([^()]*\))*\))*)\)\s*\)', re.S)
PER_SHEET = 8
SCALE_FRONT = 7
SCALE_PIC = 2
CELL = 200


def ev(expr, env):
    return float(eval(expr, {"__builtins__": {}}, env))


def vec(text, env):
    return [ev(v.strip(), env) for v in text.split(",")]


def builder_parts(src, fn):
    body = re.search(r"fn " + fn + r"\((.*?)\n\}", src, re.S)
    return [] if body is None else body.group(1)


def model(src, builder, args):
    env = {}
    body = re.search(r"\[([^\]]+)\]", args)
    if builder in ("quadruped", "bird") and body:
        w, h, d = vec(body.group(1), {})
        env.update(w=w, h=h, d=d)
    boxes = fn_boxes(src, "head", {}) if builder != "spider8" else fn_boxes(src, "spider", {})
    boxes += fn_boxes(src, builder, env)
    for name, arg in CALL.findall(args):
        if name in ("antler", "horn", "tusk", "beak", "ear", "proboscis"):
            x = ev(arg.strip() or "0", {})
            boxes += fn_boxes(src, name, {"x": x, "z": x})
        elif name in ("tail", "staff"):
            boxes += fn_boxes(src, name, {})
    return boxes


def fn_boxes(src, fn, env):
    m = re.search(r"fn " + fn + r"\(([^)]*)\)[^{]*\{(.*?)\n\}", src, re.S)
    if m is None:
        return []
    body = m.group(2)
    sub = {"x": 0.0, "z": 0.0, **env}
    out = []
    for pm in PART.finditer(body):
        pivot_t, origin_t, size_t, tex_t = pm.groups()
        pivot = vec(pivot_t, sub)
        origin = vec(origin_t, sub)
        size = vec(size_t, sub)
        tex = vec(tex_t, sub)
        out.append((pivot, origin, size, tex))
    return out


def faces(tex, size):
    tx, ty = tex
    w, h, d = size
    return {
        "top": (tx + d, ty, tx + d + w, ty + d),
        "bottom": (tx + d + w, ty, tx + d + 2 * w, ty + d),
        "right": (tx, ty + d, tx + d, ty + d + h),
        "front": (tx + d, ty + d, tx + d + w, ty + d + h),
        "left": (tx + d + w, ty + d, tx + 2 * d + w, ty + d + h),
        "back": (tx + 2 * d + w, ty + d, tx + 2 * d + 2 * w, ty + d + h),
    }


def draw_view(skin, boxes, axis):
    width = 0
    height = 0
    placed = []
    far_first = sorted(boxes, key=lambda b: -(b[0][2] + b[1][2]) if axis == "front" else b[0][0] + b[1][0])
    for pivot, origin, size, tex in far_first:
        px = pivot[0] + origin[0] if axis == "front" else pivot[2] + origin[2]
        py = pivot[1] + origin[1]
        sw = size[0] if axis == "front" else size[2]
        sh = size[1]
        placed.append((px, py, sw, sh, tex, size, "front" if axis == "front" else "left"))
        width = max(width, px + sw)
        height = max(height, py + sh)
    lo_x = min([p[0] for p in placed] + [0])
    lo_y = min([p[1] for p in placed] + [0])
    canvas = Image.new("RGBA", (CELL, CELL), (40, 44, 52, 255))
    if not placed:
        return canvas
    span = max(max(p[0] + p[2] for p in placed) - lo_x, max(p[1] + p[3] for p in placed) - lo_y, 1)
    scale = SCALE_FRONT * 24 / max(span, 24)
    ox = (CELL - span * scale) / 2
    oy = (CELL - span * scale) / 2
    for px, py, sw, sh, tex, size, face_name in placed:
        face = faces(tex, size)[face_name]
        crop = skin.crop(face)
        if crop.size[0] <= 0 or crop.size[1] <= 0:
            continue
        cw, ch = max(1, round(sw * scale)), max(1, round(sh * scale))
        tile = crop.resize((cw, ch), Image.NEAREST)
        canvas.alpha_composite(tile, (round(ox + (px - lo_x) * scale), round(oy + (py - lo_y) * scale)))
    return canvas


BOSS_RS = ROOT / "mods" / "twilight_forust" / "hooks" / "src" / "creature" / "boss_models.rs"
BOSS_REG = re.compile(r'\(\s*"(\w+)",\s*(\w+)\(\)\s*\)')


def creatures():
    src = RS.read_text(encoding="utf-8")
    reg = src[src.index("pub fn register") :]
    for name, builder, args in REG.findall(reg):
        yield name, model(src, builder, args)
    boss = BOSS_RS.read_text(encoding="utf-8")
    for name, builder in BOSS_REG.findall(boss):
        yield name, fn_boxes(boss, builder, {})


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    items = list(creatures())
    last = None
    for sheet_index in range(0, len(items), PER_SHEET):
        chunk = items[sheet_index : sheet_index + PER_SHEET]
        sheet = Image.new("RGBA", (3 * CELL + 3 * 8, len(chunk) * (CELL + 24)), (20, 22, 26, 255))
        draw = ImageDraw.Draw(sheet)
        for row, (name, boxes) in enumerate(chunk):
            y0 = row * (CELL + 24)
            path = SKINS / f"{name}.png"
            draw.text((6, y0 + 4), name, fill=(240, 240, 240, 255))
            if not path.exists():
                continue
            skin = Image.open(path).convert("RGBA")
            pic = skin.resize((64 * SCALE_PIC, 64 * SCALE_PIC), Image.NEAREST)
            sheet.paste(pic.resize((CELL, CELL)), (0, y0 + 24), pic.resize((CELL, CELL)))
            front = draw_view(skin, boxes, "front")
            side = draw_view(skin, boxes, "side")
            sheet.alpha_composite(front, (CELL + 8, y0 + 24))
            sheet.alpha_composite(side, (2 * CELL + 16, y0 + 24))
        last = OUT / f"sheet_{sheet_index // PER_SHEET + 1}.png"
        sheet.save(last)
    print(last)


if __name__ == "__main__":
    main()
