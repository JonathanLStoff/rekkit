import json
import math
import sys
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parent.parent
TEX = ROOT / "content" / "assets" / "power_converters" / "textures"
BLOCK = TEX / "block"
ITEM = TEX / "item"
MAP = ROOT / "asset-map.json"

FACES = ("bottom", "top", "side")
SUFFIXES = (("", False, False), ("_connected", False, True), ("_active", True, False), ("_connected_active", True, True))

STEEL = (122, 126, 134)
STEEL_LT = (170, 174, 182)
STEEL_DK = (80, 84, 94)
STEEL_DP = (46, 49, 58)
INK = (22, 24, 30)
PLATE = (158, 160, 168)
PLATE_LT = (200, 202, 210)
PLATE_DK = (108, 110, 120)
YELLOW = (255, 226, 70)
TIERS = {
    "lv": ((70, 190, 90), (150, 236, 160), (28, 104, 48)),
    "mv": ((236, 196, 52), (255, 240, 150), (150, 108, 22)),
    "hv": ((220, 60, 50), (255, 150, 130), (126, 28, 28)),
}
OIL = ((74, 84, 104), (118, 130, 156), (38, 44, 58), (22, 26, 34))
LAVA = ((104, 72, 60), (148, 108, 92), (62, 42, 36), (36, 24, 22))
ORANGE = ((236, 128, 34), (255, 188, 98), (168, 78, 18))
INDIGO = ((64, 78, 186), (132, 144, 230), (38, 46, 120))
VIOLET = ((132, 70, 192), (190, 140, 240), (78, 36, 124))
GEO_BANDS = [(200, 40, 30), (255, 120, 30), (255, 220, 80)]
STRAIN_BANDS = [(26, 120, 128), (54, 180, 170), (140, 240, 214)]
BOLT = ["..#", ".##", "###", "..#", ".#."]
DROP = ["..#..", ".###.", "#####", "#####", ".###."]


def put(p, x, y, c):
    if 0 <= x < 16 and 0 <= y < 16:
        p[x, y] = c if len(c) == 4 else c + (255,)


def fill(p, x0, y0, x1, y1, c):
    for y in range(y0, y1 + 1):
        for x in range(x0, x1 + 1):
            put(p, x, y, c)


def frame(p, x0, y0, x1, y1, c):
    for x in range(x0, x1 + 1):
        put(p, x, y0, c)
        put(p, x, y1, c)
    for y in range(y0, y1 + 1):
        put(p, x0, y, c)
        put(p, x1, y, c)


def bevel(p, lt, dk, x0=0, y0=0, x1=15, y1=15):
    for i in range(x0, x1 + 1):
        put(p, i, y0, lt)
        put(p, i, y1, dk)
    for i in range(y0, y1 + 1):
        put(p, x0, i, lt)
        put(p, x1, i, dk)


def disc(p, cx, cy, r, c):
    for y in range(16):
        for x in range(16):
            if (x - cx) ** 2 + (y - cy) ** 2 <= r * r:
                put(p, x, y, c)


def ring(p, cx, cy, r, c):
    for y in range(16):
        for x in range(16):
            d = (x - cx) ** 2 + (y - cy) ** 2
            if (r - 1) ** 2 < d <= r * r:
                put(p, x, y, c)


def glyph(p, x0, y0, rows, c):
    for dy, row in enumerate(rows):
        for dx, ch in enumerate(row):
            if ch == "#":
                put(p, x0 + dx, y0 + dy, c)


def new():
    return Image.new("RGBA", (16, 16), (0, 0, 0, 255))


def plate(p, base, lt, dk):
    fill(p, 0, 0, 15, 15, base)
    bevel(p, lt, dk)


def engine(tier, face):
    acc, lt, dk = TIERS[tier]
    im = new()
    p = im.load()
    plate(p, STEEL, STEEL_LT, STEEL_DK)
    if face == "top":
        for x, y in ((3, 3), (11, 3), (3, 11), (11, 11)):
            fill(p, x, y, x + 1, y + 1, acc)
        frame(p, 5, 5, 10, 10, dk)
        fill(p, 6, 6, 9, 9, STEEL_DP)
        fill(p, 7, 7, 8, 8, INK)
    elif face == "bottom":
        for y in (4, 7, 10):
            fill(p, 4, y, 11, y, STEEL_DP)
        fill(p, 3, 13, 12, 13, acc)
    else:
        fill(p, 3, 2, 4, 13, acc)
        fill(p, 3, 2, 3, 13, lt)
        frame(p, 6, 4, 11, 9, acc)
        fill(p, 7, 5, 10, 8, STEEL_DP)
        fill(p, 8, 6, 9, 7, INK)
        glyph(p, 7, 10, BOLT, YELLOW)
    return im


def fabricator(colors, drop_fill, drop_hi, pool, face):
    body, lt, dk, deep = colors
    im = new()
    p = im.load()
    plate(p, body, lt, dk)
    if face == "top":
        if pool:
            disc(p, 7.5, 7.5, 4.2, pool[0])
            disc(p, 7.5, 7.5, 3.0, pool[1])
            disc(p, 7.5, 7.5, 1.4, pool[2])
        else:
            disc(p, 7.5, 7.5, 3.4, deep)
            ring(p, 7.5, 7.5, 3.4, lt)
            put(p, 7, 6, drop_hi)
    elif face == "bottom":
        if pool:
            for x in (3, 6, 9, 12):
                fill(p, x, 3, x, 12, deep)
        else:
            for x, y in ((2, 2), (11, 2), (2, 11), (11, 11)):
                fill(p, x, y, x + 1, y + 1, deep)
            for x in (6, 9):
                fill(p, x, 5, x, 10, deep)
    else:
        frame(p, 4, 3, 11, 12, pool[0] if pool else deep)
        fill(p, 5, 4, 10, 11, (28, 30, 40) if not pool else deep)
        glyph(p, 6, 5, DROP, drop_fill)
        put(p, 7, 6, drop_hi)
        if pool:
            put(p, 8, 7, pool[2])
    return im


def oil(face):
    return fabricator(OIL, (14, 12, 18), (96, 92, 116), None, face)


def lava(face):
    return fabricator(LAVA, (255, 130, 30), (255, 230, 110), ((200, 60, 20), (255, 130, 30), (255, 230, 110)), face)


def link(connected):
    im = new()
    p = im.load()
    fill(p, 0, 0, 15, 15, ORANGE[0])
    bevel(p, ORANGE[1], ORANGE[2])
    fill(p, 2, 2, 13, 13, STEEL)
    bevel(p, STEEL_LT, STEEL_DK, 2, 2, 13, 13)
    if connected:
        disc(p, 7.5, 7.5, 3.2, INK)
        ring(p, 7.5, 7.5, 3.2, STEEL_LT)
        fill(p, 7, 7, 8, 8, (70, 170, 240))
    else:
        disc(p, 7.5, 7.5, 3.2, (104, 106, 116))
        ring(p, 7.5, 7.5, 3.2, (60, 62, 70))
        put(p, 6, 6, (176, 180, 188))
    return im


def port(p, cx, cy):
    disc(p, cx, cy, 3.0, STEEL_LT)
    ring(p, cx, cy, 3.0, STEEL_DK)
    disc(p, cx, cy, 1.8, INK)


def window(p, x0, y0, x1, y1, bands, shimmer):
    frame(p, x0 - 1, y0 - 1, x1 + 1, y1 + 1, STEEL_DP)
    n = len(bands)
    h = y1 - y0 + 1
    for y in range(y0, y1 + 1):
        idx = min(n - 1, (y - y0) * n // h)
        for x in range(x0, x1 + 1):
            c = bands[idx]
            if shimmer and idx > 0 and (x + y) % 4 == 0:
                c = (214, 255, 240)
            put(p, x, y, c)


def machine(colors, kind, face, active, connected):
    fc, flt, fdk = colors
    bands = GEO_BANDS if kind == "geo" else STRAIN_BANDS
    im = new()
    p = im.load()
    fill(p, 0, 0, 15, 15, fc)
    bevel(p, flt, fdk)
    if face == "top":
        fill(p, 2, 2, 13, 13, (36, 40, 50))
        bevel(p, (70, 76, 92), (22, 24, 32), 2, 2, 13, 13)
        if kind == "geo":
            spoke = (255, 90, 40) if active else (110, 116, 132)
            fill(p, 7, 3, 8, 12, spoke)
            fill(p, 3, 7, 12, 8, spoke)
            disc(p, 7.5, 7.5, 1.8, (255, 220, 80) if active else INK)
        else:
            mesh = (60, 200, 190) if active else (96, 104, 122)
            for y in range(2, 14):
                for x in range(2, 14):
                    if (x + y) % 3 == 0:
                        put(p, x, y, mesh)
        if connected:
            port(p, 7.5, 7.5)
    else:
        fill(p, 2, 2, 13, 13, PLATE)
        bevel(p, PLATE_LT, PLATE_DK, 2, 2, 13, 13)
        if face == "bottom":
            for y in (5, 8, 11):
                fill(p, 4, y, 11, y, PLATE_DK)
        shimmer = kind != "geo"
        if connected and active:
            window(p, 4, 3, 11, 6, bands, shimmer)
            port(p, 7.5, 11.0)
        elif connected:
            port(p, 7.5, 7.5)
        elif active:
            window(p, 4, 4, 11, 11, bands, shimmer)
    return im


def seg(x, y, ax, ay, bx, by):
    dx, dy = bx - ax, by - ay
    length = math.hypot(dx, dy)
    t = max(0.0, min(1.0, ((x - ax) * dx + (y - ay) * dy) / length ** 2))
    d = math.hypot(x - (ax + t * dx), y - (ay + t * dy))
    side = ((x - ax) * dy - (y - ay) * dx) / length
    return d, t * length, side, length


def jetpack():
    im = Image.new("RGBA", (16, 16), (0, 0, 0, 0))
    p = im.load()
    hose = (120, 78, 38)
    for i in range(80):
        t = i / 79
        x = (1 - t) ** 2 * 3.5 + 2 * (1 - t) * t * 0.5 + t * t * 2.5
        y = (1 - t) ** 2 * 8.0 + 2 * (1 - t) * t * 10.0 + t * t * 15.5
        put(p, int(x), int(y), hose)
    for y in range(16):
        for x in range(16):
            px, py = x + 0.5, y + 0.5
            d, along, _, length = seg(px, py, 8.5, 8.5, 14.5, 14.5)
            if d <= 0.9:
                put(p, x, y, INK if along >= length - 2.0 else (176, 180, 188))
            elif d <= 1.5:
                put(p, x, y, (96, 58, 24))
            d2, _, s2, _ = seg(px, py, 3.5, 3.5, 9.5, 9.5)
            if d2 <= 2.0:
                c = (255, 228, 128) if s2 < -0.9 else (170, 124, 34) if s2 > 0.9 else (232, 188, 52)
                put(p, x, y, c)
            elif d2 <= 2.9:
                put(p, x, y, (96, 58, 24))
    return im


def build():
    pics = []
    for tier in TIERS:
        for face in FACES:
            pics.append((BLOCK, f"engine_generator_{tier}_{face}", engine(tier, face)))
    for face in FACES:
        pics.append((BLOCK, f"oil_fabricator_{face}", oil(face)))
        pics.append((BLOCK, f"lava_fabricator_{face}", lava(face)))
    pics.append((BLOCK, "energy_link", link(False)))
    pics.append((BLOCK, "energy_link_connected", link(True)))
    for suffix, active, connected in SUFFIXES:
        for face in FACES:
            pics.append((BLOCK, f"geothermal_mk2_{face}{suffix}", machine(INDIGO, "geo", face, active, connected)))
            pics.append((BLOCK, f"water_strainer_{face}{suffix}", machine(VIOLET, "strainer", face, active, connected)))
    pics.append((ITEM, "jetpack_fueller", jetpack()))
    return pics


def sheet(pics, out):
    cols = 8
    rows = math.ceil(len(pics) / cols)
    cell = 16 * 8 + 8
    img = Image.new("RGBA", (cols * cell + 8, rows * cell + 8), (40, 40, 44, 255))
    for i, (_, _, tile) in enumerate(pics):
        scaled = tile.resize((128, 128), Image.NEAREST)
        img.paste(scaled, (8 + (i % cols) * cell, 8 + (i // cols) * cell), scaled)
    out.parent.mkdir(parents=True, exist_ok=True)
    img.save(out)


def main(argv):
    pics = build()
    BLOCK.mkdir(parents=True, exist_ok=True)
    ITEM.mkdir(parents=True, exist_ok=True)
    generated = []
    for folder, name, img in pics:
        path = folder / f"{name}.png"
        img.save(path)
        generated.append({
            "out": path.relative_to(ROOT).as_posix(),
            "for": f"power_converters:{name}",
            "origin": "generated",
            "src": "art/paint.py",
        })
    asset_map = {
        "mod": "power_converters",
        "credits": "Original from-scratch art for Rekkit Power Conrustors",
        "resolution": 16,
        "source_archives": ["assets/tekkit/client/mods/PowerConverters_Client_1.3.4.zip"],
        "vanilla_ok": [],
        "slices": [],
        "copies": [],
        "generated": generated,
    }
    MAP.write_text(json.dumps(asset_map, indent=2) + "\n", encoding="utf-8")
    if len(argv) == 2 and argv[0] == "--sheet":
        sheet(pics, Path(argv[1]))
    print(len(pics))


if __name__ == "__main__":
    main(sys.argv[1:])
