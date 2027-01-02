import math
from pathlib import Path

from PIL import Image, ImageDraw

from gen_textures import PAL, TEX, blank, rgba

REPO = Path(__file__).resolve().parents[3]
DATA = Path(__file__).resolve().parents[1] / "content" / "data" / "thermal_foundation" / "horizon" / "item"
SHEET = REPO / "tmp" / "qa" / "tf_tools_sheet.png"
KINDS = ("fishing_rod", "axe", "hoe", "pickaxe", "shovel", "sword", "sickle", "shears", "bow")
OUT = (30, 22, 16, 255)
STRING = (236, 232, 220, 255)
RED = (214, 58, 46, 255)
WOOD = ((160, 108, 60), (198, 148, 90), (112, 74, 40))
EXTRA = {
    "diamond": ((120, 236, 236), (214, 255, 255), (40, 150, 166)),
    "stone": ((150, 150, 154), (190, 190, 194), (96, 96, 100)),
    "wood": ((206, 160, 100), (236, 198, 140), (160, 116, 64)),
}


def seg(a, b, t):
    (ax, ay), (bx, by) = a, b
    dx, dy = bx - ax, by - ay
    length = dx * dx + dy * dy

    def inside(x, y):
        u = max(0.0, min(1.0, ((x - ax) * dx + (y - ay) * dy) / length))
        return math.hypot(ax + u * dx - x, ay + u * dy - y) <= t

    return inside


def ring(cx, cy, r0, r1):
    return lambda x, y: r0 <= math.hypot(x - cx, y - cy) <= r1


def ellipse(cx, cy, rx, ry):
    return lambda x, y: ((x - cx) / rx) ** 2 + ((y - cy) / ry) ** 2 <= 1


GRIP = seg((2, 14), (9, 7), 1.0)
BOW_ARC = lambda x, y: abs(math.hypot(x - 15, y - 8) - 10) <= 0.8 and x <= 9

LAYOUTS = {
    "sword": [("m", seg((9, 7), (14, 2), 1.3)), ("m", seg((6, 6), (10, 10), 0.8)), ("w", GRIP)],
    "axe": [("w", GRIP), ("m", lambda x, y: 10 <= x <= 14 and 1 <= y <= 6), ("m", seg((9, 6), (10, 5), 1.0))],
    "shovel": [("w", GRIP), ("m", ellipse(10.5, 4.5, 3.0, 2.9))],
    "hoe": [("m", seg((9, 4), (14, 4), 0.6)), ("m", seg((9, 4), (9, 8), 0.6)), ("w", GRIP)],
    "pickaxe": [
        ("w", GRIP),
        ("m", seg((9, 7), (9, 3), 0.9)),
        ("m", seg((3, 5), (7, 3), 0.9)),
        ("m", seg((7, 3), (12, 3), 0.9)),
        ("m", seg((12, 3), (13, 5), 0.9)),
    ],
    "sickle": [("w", GRIP), ("m", lambda x, y: 4.6 <= math.hypot(x - 12, y - 10) <= 6.0 and x <= 12 and y <= 7)],
    "shears": [
        ("w", ring(3, 12, 1.2, 2.5)),
        ("w", seg((9, 7), (4, 11), 0.8)),
        ("m", seg((9, 7), (14, 2), 0.8)),
        ("m", seg((9, 7), (14, 12), 0.8)),
    ],
    "fishing_rod": [("m", ring(6, 11, 0, 1.7)), ("w", seg((2, 14), (13, 3), 0.8))],
    "fishing_rod_cast": [
        ("m", ring(6, 11, 0, 1.7)),
        ("w", seg((2, 14), (13, 3), 0.8)),
        ("s", seg((13, 3), (13, 12), 0.4)),
        ("r", ring(13, 13, 0, 1.1)),
    ],
}


def bow(pull):
    out = [("w", seg((5, 7), (5, 9), 0.9))]
    if pull is None:
        out.append(("s", seg((8, 1), (8, 15), 0.5)))
    else:
        out.append(("s", seg((8, 1), (pull, 8), 0.5)))
        out.append(("s", seg((pull, 8), (8, 15), 0.5)))
        if pull < 8:
            out.append(("w", seg((pull, 8), (12, 8), 0.5)))
            out.append(("m", seg((13, 8), (15, 8), 0.5)))
    out.append(("m", BOW_ARC))
    return out


def colour(role, x, y, grid, pal):
    if role == "s":
        return STRING
    if role == "r":
        return RED
    base, light, dark = pal if role == "m" else WOOD
    same = lambda dx, dy: grid.get((x + dx, y + dy)) == role
    if not same(-1, 0) or not same(0, -1):
        c = light
    elif not same(1, 0) or not same(0, 1):
        c = dark
    elif (x + y) % 5 == 0:
        c = tuple((b + d) // 2 for b, d in zip(base, dark))
    else:
        c = base
    return rgba(c)


def render(layout, pal):
    grid = {}
    for x in range(16):
        for y in range(16):
            for role, inside in layout:
                if inside(x, y):
                    grid[(x, y)] = role
                    break
    img = blank()
    px = img.load()
    for (x, y), role in grid.items():
        px[x, y] = colour(role, x, y, grid, pal)
    for x in range(16):
        for y in range(16):
            if (x, y) in grid:
                continue
            if any(grid.get((x + dx, y + dy)) for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1))):
                px[x, y] = OUT
    return img


def write_sheet(made):
    cell, pad, cols, label = 96, 6, 12, 12
    rows = math.ceil(len(made) / cols)
    sheet = Image.new("RGBA", (cols * (cell + pad) + pad, rows * (cell + pad + label) + pad), (60, 60, 64, 255))
    draw = ImageDraw.Draw(sheet)
    for i, (name, img) in enumerate(made):
        x0 = pad + (i % cols) * (cell + pad)
        y0 = pad + (i // cols) * (cell + pad + label)
        sheet.alpha_composite(img.resize((cell, cell), Image.NEAREST), (x0, y0))
        draw.text((x0, y0 + cell + 1), name[:16], fill=(230, 230, 230, 255))
    SHEET.parent.mkdir(parents=True, exist_ok=True)
    sheet.save(SHEET)


def main():
    bases = []
    for f in sorted(DATA.glob("*.json")):
        for kind in KINDS:
            if f.stem.endswith("_" + kind):
                bases.append((f.stem, kind, f.stem[: -len(kind) - 1]))
                break
    made = []
    for name, kind, metal in bases:
        pal = EXTRA[metal] if metal in EXTRA else PAL[metal]
        if kind == "bow":
            variants = [(name, bow(None))]
            variants += [(f"{name}_pulling_{i}", bow(p)) for i, p in ((0, 8), (1, 7), (2, 6))]
        elif kind == "fishing_rod":
            variants = [(name, LAYOUTS["fishing_rod"]), (f"{name}_cast", LAYOUTS["fishing_rod_cast"])]
        else:
            variants = [(name, LAYOUTS[kind])]
        for out_name, layout in variants:
            img = render(layout, pal)
            img.save(TEX / "item" / f"{out_name}.png")
            made.append((out_name, img))
    write_sheet(made)
    print(f"tools {len(bases)} pngs {len(made)}")


if __name__ == "__main__":
    main()
