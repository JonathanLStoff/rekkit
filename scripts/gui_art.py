#!/usr/bin/env python3
"""Draw a mod's machine GUI sheets from mods/<id>/art/gui.json (Pillow only).

Usage: python scripts/gui_art.py [--mod id] [--check]   (default: equivalent_rust_2)

Each screen is a 256x256 transparent PNG: a Minecraft-style panel at the top left, slot frames
(18x18, one pixel out from the item's corner), empty bar wells on the panel, and the sprites at the
sheet rects the screen code reads. A sprite is a drawn kind, or a named character grid from
mods/<id>/art/icons.json. icons.json also lists the mod's own 16x16 icon PNGs (its "icons").
Exits 1 when the self-check fails.
"""
import json
import sys
from pathlib import Path

from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parent.parent
LIGHT, DARK = (255, 255, 255, 255), (85, 85, 85, 255)
GREY, SLOT, SLOT_EDGE = (198, 198, 198, 255), (139, 139, 139, 255), (55, 55, 55, 255)
BOARD, BOARD_EDGE = (90, 90, 90, 255), (30, 30, 30, 255)
COLOURS = {"bar": "#3fa34d", "flame": "#ff7a1a", "arrow": "#f2f2f2", "sun": "#f5d547",
           "plain": "#a0a0a0", "frame": "#353535", "arrow_left": "#f2f2f2",
           "ticks": "#8b2020"}


def rgba(hex_text):
    value = hex_text.lstrip("#")
    return tuple(int(value[i:i + 2], 16) for i in (0, 2, 4)) + (255,)


def bevel(draw, x, y, w, h, light, dark):
    draw.line([(x, y), (x + w - 1, y)], fill=light)
    draw.line([(x, y), (x, y + h - 1)], fill=light)
    draw.line([(x, y + h - 1), (x + w - 1, y + h - 1)], fill=dark)
    draw.line([(x + w - 1, y), (x + w - 1, y + h - 1)], fill=dark)


def inset(draw, x, y, w, h):
    """A sunken box: an empty bar well."""
    draw.rectangle([x, y, x + w - 1, y + h - 1], fill=SLOT)
    bevel(draw, x, y, w, h, SLOT_EDGE, LIGHT)


def slot(draw, x, y):
    """(x, y) is the item's corner (16x16); the 18x18 frame starts one pixel up and left."""
    inset(draw, x - 1, y - 1, 18, 18)


def raised(draw, x, y, w, h):
    draw.rectangle([x, y, x + w - 1, y + h - 1], fill=GREY)
    bevel(draw, x, y, w, h, LIGHT, DARK)


def sprite(draw, rect, kind, colour):
    u, v, w, h = rect
    if kind in ("bar", "plain"):
        draw.rectangle([u, v, u + w - 1, v + h - 1], fill=colour)
    elif kind == "frame":
        draw.rectangle([u, v, u + w - 1, v + h - 1], outline=colour)
    elif kind == "flame":
        for row in range(h):
            span = max(1, round(w * (row + 1) / h))
            left = u + (w - span) // 2
            draw.line([(left, v + row), (left + span - 1, v + row)], fill=colour)
    elif kind == "ticks":  # a tank's level marks, drawn over its fluid
        for row, y in enumerate(range(v + 5, v + h - 2, 6)):
            draw.line([(u, y), (u + (w // 2 if row % 2 else w // 4) - 1, y)], fill=colour)
    elif kind == "sun":
        draw.ellipse([u, v, u + w - 1, v + h - 1], fill=colour)
    elif kind in ("arrow", "arrow_left"):
        mid = (h - 1) / 2
        for col in range(w):
            half = h * 0.18 if col < w / 2 else (h / 2) * (1 - (col - w / 2) / (w / 2))
            top, bottom = round(mid - max(half, 0)), round(mid + max(half, 0))
            x = u + (w - 1 - col if kind == "arrow_left" else col)
            draw.line([(x, v + top), (x, v + bottom)], fill=colour)
    else:
        raise ValueError(f"unknown sprite kind {kind!r}")


def draw_grid(draw, u, v, rows, palette):
    """A character grid: each character is one pixel from the palette, '.' is transparent."""
    for y, row in enumerate(rows):
        for x, ch in enumerate(row):
            if ch != ".":
                draw.point((u + x, v + y), fill=palette[ch])


FONT_CELL = 8


def font_cell(font, code):
    """The 8x8 mask of character `code`: the 5x7 glyph at (1, 0); 127 is a block; 128-255 invert 0-127."""
    if code >= 128:
        return [[not on for on in row] for row in font_cell(font, code - 128)]
    mask = [[False] * FONT_CELL for _ in range(FONT_CELL)]
    if code == 127:
        return [[True] * FONT_CELL for _ in range(FONT_CELL)]
    rows = font["glyphs"].get(chr(code)) if code >= 32 else None
    for gy, row in enumerate(rows or []):
        for gx, ch in enumerate(row):
            mask[gy][gx + 1] = ch == "#"
    return mask


def draw_font(img, font, origin):
    """Puts the 256-character font into `img` at `origin`: 16 cells a row, white, 8x8 each."""
    ox, oy = origin
    for code in range(256):
        cx, cy = ox + FONT_CELL * (code & 15), oy + FONT_CELL * (code >> 4)
        for y, row in enumerate(font_cell(font, code)):
            for x, on in enumerate(row):
                img.putpixel((cx + x, cy + y), (255, 255, 255, 255) if on else (0, 0, 0, 0))


def draw_screen(spec, art):
    size = spec.get("sheet", 256)
    size = (size, size) if isinstance(size, int) else tuple(size)
    img = Image.new("RGBA", size, (0, 0, 0, 0))
    draw = ImageDraw.Draw(img)
    pw, ph = spec["panel"]
    if spec.get("style") == "board":
        draw.ellipse([0, 0, pw - 1, ph - 1], fill=BOARD, outline=BOARD_EDGE)
    elif pw and ph:  # [0, 0]: a sheet of icons only
        raised(draw, 0, 0, pw, ph)
    for x, y, w, h in spec.get("panels", []):
        raised(draw, x, y, w, h)
    frames = [list(p) for p in spec.get("slots", [])]
    if spec.get("inventory"):
        ix, iy = spec["inventory"]
        frames += [[ix + 18 * c, iy + 18 * r] for r in range(3) for c in range(9)]
        frames += [[ix + 18 * c, iy + 58] for c in range(9)]
    for x, y in frames:
        slot(draw, x, y)
    for well in spec.get("wells", []):
        inset(draw, *well)
    for s in spec.get("sprites", []):
        for well in s.get("wells", []):
            inset(draw, *well)
        if "grid" in s:
            u, v, _, _ = s["rect"]
            draw_grid(draw, u, v, art["grids"][s["grid"]], art["palette"])
        else:
            sprite(draw, s["rect"], s["kind"], rgba(s.get("colour", COLOURS[s["kind"]])))
    if "font" in spec:
        draw_font(img, art["font"], spec["font"])
    return img, frames


def draw_icon(icon, art):
    img = Image.new("RGBA", (16, 16), (0, 0, 0, 0))
    draw_grid(ImageDraw.Draw(img), 0, 0, art["grids"][icon["grid"]], art["palette"])
    return img


def check(spec, img, frames):
    errors = []
    pw, ph = spec["panel"]
    for x, y in frames:
        if x - 1 < 0 or y - 1 < 0 or x + 17 > pw or y + 17 > ph:
            errors.append(f"slot frame at {x},{y} outside panel {pw}x{ph}")
    if "font" in spec:
        ox, oy = spec["font"]
        if ox < 0 or oy < 0 or ox + 16 * FONT_CELL > img.width or oy + 16 * FONT_CELL > img.height:
            errors.append(f"font at {ox},{oy} outside the sheet")
    for s in spec.get("sprites", []):
        u, v, w, h = s["rect"]
        if w <= 0 or h <= 0 or u < 0 or v < 0 or u + w > img.width or v + h > img.height:
            errors.append(f"sprite {s['rect']} outside the sheet")
        elif img.crop((u, v, u + w, v + h)).getextrema()[3][1] == 0:
            errors.append(f"sprite {s['rect']} is empty")
    return errors


def same_pixels(img, path):
    """True when the PNG on disk already holds exactly these pixels."""
    if not path.exists():
        return False
    with Image.open(path) as on_disk:
        return on_disk.convert("RGBA").tobytes() == img.tobytes()


def main():
    args = sys.argv[1:]
    if "-h" in args or "--help" in args:
        print("usage: gui_art.py [--mod <id>] [--check]  (no --mod: equivalent_rust_2)")
        return 0
    check_only = "--check" in args
    args = [a for a in args if a != "--check"]
    mod = "equivalent_rust_2"
    if "--mod" in args:
        mod = args[args.index("--mod") + 1]
    mod_dir = ROOT / "mods" / mod
    data = json.loads((mod_dir / "art" / "gui.json").read_text(encoding="utf-8"))
    icons_path = mod_dir / "art" / "icons.json"
    art = {"grids": {}, "palette": {}, "icons": []}
    if icons_path.exists():
        icons = json.loads(icons_path.read_text(encoding="utf-8"))
        art = {"grids": icons["grids"],
               "palette": {k: rgba(v) for k, v in icons["palette"].items()},
               "icons": icons["icons"]}
    font_path = mod_dir / "art" / "font.json"
    if font_path.exists():
        art["font"] = json.loads(font_path.read_text(encoding="utf-8"))
    failed = False

    def emit(out, img, errors):
        nonlocal failed
        if check_only:
            if not same_pixels(img, out):
                errors.append("PNG differs from gui.json")
        else:
            img.save(out)
        status = "FAIL: " + "; ".join(errors) if errors else "ok"
        failed = failed or bool(errors)
        return status

    for spec in data["screens"]:
        img, frames = draw_screen(spec, art)
        out = mod_dir / spec["out"]
        status = emit(out, img, check(spec, img, frames))
        print(f"{out.name}: {status} (panel {spec['panel'][0]}x{spec['panel'][1]}, "
              f"{len(frames)} frames, {len(spec.get('sprites', []))} sprites)")
    for icon in art["icons"]:
        out = mod_dir / icon["out"]
        img = draw_icon(icon, art)
        rows = art["grids"][icon["grid"]]
        errors = [] if len(rows) == 16 and all(len(r) == 16 for r in rows) else ["grid is not 16x16"]
        print(f"{out.name}: {emit(out, img, errors)}")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main())
