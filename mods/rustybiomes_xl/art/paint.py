"""RustyBiomes XL art: every picture is drawn here from noise, shapes and palettes chosen for its subject. Run: python mods/rustybiomes_xl/art/paint.py"""
import math
import random
from pathlib import Path

from PIL import Image, ImageDraw

HERE = Path(__file__).resolve().parent
MOD = HERE.parent
ROOT = MOD.parents[1]
TEX = MOD / "content/assets/rustybiomes_xl/textures"
MASTERS = HERE / "masters"
SHEET = ROOT / "tmp/qa/ebxl-art.png"


def rgb(c):
    if isinstance(c, str):
        c = c.lstrip("#")
        return tuple(int(c[i:i + 2], 16) for i in (0, 2, 4))
    return tuple(c[:3])


def mix(a, b, t):
    t = max(0.0, min(1.0, t))
    return tuple(round(x + (y - x) * t) for x, y in zip(rgb(a), rgb(b)))


def scale(c, f):
    return tuple(max(0, min(255, round(v * f))) for v in rgb(c))


def vnoise(w, h, rng, cell):
    gw, gh = w // cell, h // cell
    grid = [[rng.random() for _ in range(gw)] for _ in range(gh)]
    out = []
    for y in range(h):
        gy = y / cell
        y0 = int(gy) % gh
        y1 = (y0 + 1) % gh
        fy = gy - int(gy)
        fy = fy * fy * (3 - 2 * fy)
        row = []
        for x in range(w):
            gx = x / cell
            x0 = int(gx) % gw
            x1 = (x0 + 1) % gw
            fx = gx - int(gx)
            fx = fx * fx * (3 - 2 * fx)
            top = grid[y0][x0] + (grid[y0][x1] - grid[y0][x0]) * fx
            bot = grid[y1][x0] + (grid[y1][x1] - grid[y1][x0]) * fx
            row.append(top + (bot - top) * fy)
        out.append(row)
    return out


class Cv:
    def __init__(self, w=16, h=16):
        self.w, self.h, self.d = w, h, {}

    def put(self, x, y, c):
        x, y = math.floor(x), math.floor(y)
        if 0 <= x < self.w and 0 <= y < self.h:
            self.d[x, y] = c

    def disc(self, cx, cy, r, c):
        for y in range(int(cy - r) - 1, int(cy + r) + 2):
            for x in range(int(cx - r) - 1, int(cx + r) + 2):
                if (x + 0.5 - cx) ** 2 + (y + 0.5 - cy) ** 2 <= r * r:
                    self.put(x, y, c)

    def line(self, x0, y0, x1, y1, c):
        n = int(max(abs(x1 - x0), abs(y1 - y0))) * 2 + 1
        for i in range(n + 1):
            t = i / n
            self.put(x0 + (x1 - x0) * t, y0 + (y1 - y0) * t, c)

    def img(self):
        im = Image.new("RGBA", (self.w, self.h), (0, 0, 0, 0))
        for (x, y), c in self.d.items():
            im.putpixel((x, y), (*rgb(c), 255))
        return im


def paint(fn, w=16, h=16):
    cv = Cv(w, h)
    for y in range(h):
        for x in range(w):
            c = fn(x, y)
            if c is not None:
                cv.put(x, y, c)
    return cv


def leaf(dark, mid, light, seed):
    rng = random.Random(seed)
    n, m, h = vnoise(16, 16, rng, 4), vnoise(16, 16, rng, 4), vnoise(16, 16, rng, 2)
    j = [[rng.random() for _ in range(16)] for _ in range(16)]

    def fn(x, y):
        if h[y][x] < 0.2:
            return None
        t = 0.75 * n[y][x] + 0.15 * m[y][x] + 0.1 * j[y][x]
        if t > 0.6 and (x + y) % 3 == 0:
            return light
        return dark if t < 0.44 else mid if t < 0.6 else light
    return paint(fn)


def plant(cols, stem, blobs, seed, stem_from=9):
    rng = random.Random(seed)
    n = vnoise(16, 16, rng, 2)

    def fn(x, y):
        if x in (7, 8) and y >= stem_from:
            return stem
        for cx, cy, r in blobs:
            if math.hypot(x + 0.5 - cx, y + 0.5 - cy) <= r * (0.8 + 0.4 * n[y][x]):
                return cols[min(len(cols) - 1, int(n[y][x] * len(cols)))]
        return None
    return paint(fn)


def bark(dark, base, light, seed):
    rng = random.Random(seed)
    col = [rng.random() for _ in range(16)]
    col = [(col[x - 1] + 2 * col[x] + col[(x + 1) % 16]) / 4 for x in range(16)]
    n = vnoise(16, 16, rng, 8)

    def fn(x, y):
        if col[x] > 0.72 and n[y][x] > 0.55:
            return dark
        v = 0.65 * col[x] + 0.2 * n[y][x] + 0.15 * rng.random()
        return dark if v < 0.36 else base if v < 0.7 else light
    return paint(fn)


def rings(size, pith, light, dark, edge, seed):
    rng = random.Random(seed)
    n = vnoise(size, size, rng, 4)
    c = size / 2

    def fn(x, y):
        r = math.hypot(x + 0.5 - c, y + 0.5 - c) + (n[y][x] - 0.5) * 1.6
        if r > c - 1.1:
            return scale(edge, 0.85 + 0.3 * n[y][x])
        if r < 1.1:
            return pith
        base = light if int(r / 1.5) % 2 == 0 else dark
        return scale(base, 0.9 + 0.2 * n[y][x])
    return paint(fn, size, size)


def grain(light, dark, seed):
    rng = random.Random(seed)
    n = vnoise(16, 16, rng, 4)

    def fn(x, y):
        g = 0.5 + 0.5 * math.sin(2 * math.pi * (2 * x / 16 + 0.6 * n[y][x] + 0.08 * math.sin(2 * math.pi * y / 16)))
        return mix(dark, light, 0.2 + 0.8 * g)
    return paint(fn)


def planks(base, seam, seed):
    rng = random.Random(seed)
    var = [rng.uniform(-0.08, 0.08) for _ in range(4)]
    joint = [rng.randrange(3, 13) for _ in range(4)]
    n = vnoise(16, 16, rng, 4)

    def fn(x, y):
        b, py = y // 4, y % 4
        if py == 0 or x == joint[b]:
            return seam
        g = 0.94 + 0.06 * math.sin(2 * math.pi * (x / 8 + 0.1 * n[y][x]))
        return scale(base, (1 + var[b] + 0.05 * (n[y][x] - 0.5)) * g)
    return paint(fn)


def sites(per, rng):
    s = 16 / per
    return [((i + 0.2 + 0.6 * rng.random()) * s, (j + 0.2 + 0.6 * rng.random()) * s, rng.random())
            for j in range(per) for i in range(per)]


def edges(pts, x, y):
    best = []
    for px_, py_, v in pts:
        dx = abs(x + 0.5 - px_)
        dx = min(dx, 16 - dx)
        dy = abs(y + 0.5 - py_)
        dy = min(dy, 16 - dy)
        best.append((math.hypot(dx, dy), v))
    best.sort()
    return best[0][0], best[1][0], best[0][1]


def cobble(dark, light, gap, per, seed):
    rng = random.Random(seed)
    pts = sites(per, rng)
    n = vnoise(16, 16, rng, 2)

    def fn(x, y):
        d1, d2, v = edges(pts, x, y)
        if d2 - d1 < 0.8:
            return gap
        return mix(dark, light, 0.55 * v + 0.45 * n[y][x])
    return paint(fn)


def bricks(face, gap, seed):
    rng = random.Random(seed)
    var = [[rng.uniform(-0.1, 0.1) for _ in range(2)] for _ in range(4)]
    n = vnoise(16, 16, rng, 2)

    def fn(x, y):
        row = y // 4
        xo = (x + (4 if row % 2 else 0)) % 16
        if y % 4 == 3 or xo % 8 == 7:
            return gap
        return scale(face, (1 + var[row][xo // 8]) * (0.92 + 0.16 * n[y][x]))
    return paint(fn)


def stone(dark, light, seed):
    rng = random.Random(seed)
    n, m = vnoise(16, 16, rng, 4), vnoise(16, 16, rng, 2)
    return paint(lambda x, y: mix(dark, light, 0.65 * n[y][x] + 0.35 * m[y][x]))


def quicksand(seed):
    rng = random.Random(seed)
    n = vnoise(16, 16, rng, 4)

    def fn(x, y):
        dx = abs(x + 0.5 - 8)
        dx = min(dx, 16 - dx)
        dy = abs(y + 0.5 - 8)
        dy = min(dy, 16 - dy)
        r = math.hypot(dx, dy) + 1.4 * (n[y][x] - 0.5)
        band = 0.5 + 0.5 * math.sin(2 * math.pi * r / 3.0)
        return mix("#a88244", "#dcc078", 0.7 * band + 0.3 * n[y][x])
    return paint(fn)


def grass(cols, height, count, lean, seed):
    rng = random.Random(seed)
    cv = Cv()
    for _ in range(count):
        bx = rng.uniform(1, 14.5)
        h = height * rng.uniform(0.6, 1.0)
        dx = rng.uniform(-lean, lean)
        c = rng.choice(cols)
        steps = int(h) + 1
        for i in range(steps + 1):
            t = i / steps
            cv.put(bx + dx * t * t, 15.5 - h * t, c)
    return cv


def flower(cv, cx, cy, petal, centre, r=2.0, n=5):
    for k in range(n):
        a = 2 * math.pi * k / n - math.pi / 2
        cv.disc(cx + math.cos(a) * r, cy + math.sin(a) * r, 1.0, petal)
    cv.put(cx, cy, centre)


def shrub():
    return plant(("#8a4a1c", "#b8682a", "#d8903e"), "#4e3418", [(8, 6, 4.2), (4.5, 10, 3.2), (11.5, 10, 3.2)], 930, stem_from=11)


def hydrangea():
    cv = plant(("#3f7a2a", "#4f8a34", "#66a044"), "#3c6a26", [(8, 9, 4.2), (4, 12, 2.6), (12, 12, 2.6)], 920, stem_from=10)
    flower(cv, 5.5, 4.5, "#6f82e0", "#e8e0f0", r=2.4)
    flower(cv, 11.0, 4.5, "#9a7ae8", "#e8e0f0", r=2.4)
    flower(cv, 8.0, 8.0, "#6f82e0", "#e8e0f0", r=2.4)
    return cv


def buttercup():
    cv = Cv()
    cv.line(8.5, 15.5, 8.5, 7.5, "#4f8a2c")
    cv.disc(6.0, 13.0, 2.0, "#4f9a30")
    cv.disc(11.0, 12.0, 2.0, "#3f7f26")
    flower(cv, 8.5, 6.5, "#f6d82c", "#c8780e", r=2.2)
    return cv


def purple_flower():
    cv = plant(("#3f7a2a", "#4f8a34", "#66a044"), "#3c6a26", [(8, 12, 2.4), (5, 11, 2.0), (11, 11, 2.0)], 910, stem_from=8)
    flower(cv, 5.5, 4.5, "#9a3ab8", "#f0d860", r=2.2)
    flower(cv, 11.0, 6.0, "#c070e0", "#f0d860", r=2.2)
    flower(cv, 8.0, 2.5, "#8a2ca8", "#f0d860", r=1.8)
    return cv


def tiny_cactus():
    def fn(x, y):
        dome = (x + 0.5 - 8) ** 2 + (y + 0.5 - 7.0) ** 2 <= 9.5 and y <= 7
        if (y >= 7 and 5 <= x <= 10) or dome:
            if (x, y) in ((6, 9), (9, 12), (7, 14), (9, 7), (6, 4), (10, 5)):
                return "#e8e4c0"
            if x in (5, 10):
                return "#2e6a2a"
            return "#3f8a3a" if x % 2 else "#56a84a"
        return None
    return paint(fn)


def root():
    rng = random.Random(900)
    cv = Cv()
    for _ in range(7):
        x0 = rng.uniform(0.5, 15)
        length = rng.randint(6, 15)
        ph = rng.uniform(0, 6)
        col = rng.choice(("#6b4a2c", "#8a6a40", "#55391f"))
        for i in range(length):
            cv.put(x0 + 0.8 * math.sin(i * 0.6 + ph), i, col)
    return cv


def toadstool():
    spots = [(5.5, 4.5, 1.1), (10.5, 5.5, 1.1), (8.0, 2.5, 0.9)]

    def fn(x, y):
        cx, cy = x + 0.5, y + 0.5
        for sx, sy, sr in spots:
            if (cx - sx) ** 2 + (cy - sy) ** 2 <= sr * sr:
                return "#f4f0e6"
        if y <= 8 and (cx - 8) ** 2 + (cy - 8.5) ** 2 <= 6.4 ** 2:
            return "#c8321e" if cy < 6 else "#8f2214"
        if 6 <= x <= 9 and y >= 8:
            return "#ece4cc" if x > 6 else "#c8bd9a"
        return None
    return paint(fn)


def calla_lily():
    def fn(x, y):
        cx = x + 0.5 - 8
        ax = abs(cx)
        if 4 <= y <= 8 and ax <= 0.9:
            return "#ecc42a"
        if 2 <= y <= 10:
            half = 0.7 + (y - 2) * 0.42
            if ax <= half:
                if ax > half - 0.9:
                    return "#c9c4ae"
                return "#f4f2ea" if cx < 0 else "#e6e2d2"
        if 10 <= y <= 15 and ax <= 0.7:
            return "#4f8a2a"
        if 11 <= y <= 14 and 0.9 <= ax <= (y - 10) * 0.7 + 0.9:
            return "#3f7e26"
        return None
    return paint(fn)


def cattail():
    cv = Cv()
    cv.line(8.5, 15.5, 8.5, 6.0, "#4f7d2e")
    cv.line(8.5, 14.5, 5.5, 8.5, "#3e6b24")
    cv.line(8.5, 13.5, 11.5, 7.5, "#3e6b24")
    cv.line(8.5, 15.5, 6.0, 12.0, "#5a8a36")
    for y in range(1, 7):
        for x in (7, 8, 9):
            cv.put(x, y, "#8a5424" if x == 8 else "#5a3014")
    cv.put(8, 1, "#b08040")
    return cv


def leafpile(seed):
    rng = random.Random(seed)
    cols = ["#b5541c", "#d98a2a", "#a8861e", "#6b7a2a", "#7a3d18", "#c9a33a"]
    cv = Cv()
    for _ in range(48):
        x, y = rng.randrange(16), rng.randrange(16)
        c = rng.choice(cols)
        cv.put(x, y, c)
        cv.put(x + 1, y, scale(c, 0.8))
        if rng.random() < 0.4:
            cv.put(x, y + 1, scale(c, 0.7))
    return cv


def log_turner():
    def fn(x, y):
        cx, cy = x + 0.5, y + 0.5
        d = math.hypot(cx - 10.5, cy - 5.5)
        a = math.atan2(cy - 5.5, cx - 10.5)
        if 2.4 <= d <= 3.9 and not (-0.9 < a < 0.4):
            return "#a8b0b8" if d < 3.1 else "#6a727a"
        if 3 <= x <= 11 and abs(cx + cy - 17) <= 1.0:
            return "#8a5a2c" if int(cx) % 2 else "#6a4220"
        return None
    return paint(fn)


def paste():
    def fn(x, y):
        if 5 <= y <= 6 and 3 <= x <= 12:
            return "#8a5a30" if y == 5 else "#6a4220"
        if 7 <= y <= 14 and 3 <= x <= 12:
            if x in (3, 12) or y == 14:
                return "#b8c8c8"
            return mix("#4f8a34", "#7ab84a", ((x * 7 + y * 3) % 5) / 4)
        return None
    return paint(fn)


def scarecrow_item():
    cv = Cv()
    cv.line(8.5, 7.0, 8.5, 15.5, "#6a4a2a")
    cv.line(2.5, 9.5, 13.5, 9.5, "#c8a040")
    for y in range(9, 13):
        for x in range(6, 11):
            cv.put(x, y, "#4f5f80" if (x + y) % 2 else "#6a7a9c")
    cv.disc(8.5, 4.5, 3.0, "#e0802a")
    cv.put(7, 4, "#1e140c")
    cv.put(9, 4, "#1e140c")
    cv.line(7.0, 6.0, 9.0, 6.0, "#1e140c")
    return cv


def mat(kind, face, u, v, n):
    if kind == "wood":
        return mix("#5a3e22", "#7a5532", n)
    if kind == "straw":
        return "#7a5a20" if (u + 3 * v) % 7 == 0 else mix("#9a7428", "#dcb458", n)
    if kind == "shirt":
        if face == "front":
            return "#4f5f80" if (u // 2 + v // 2) % 2 else "#6a7a9c"
        return mix("#b8952e", "#d6b050", n)
    if face == "front":
        if v in (1, 2) and u in (1, 2, 4):
            return "#1e140c"
        if v == 4 and 1 <= u <= 4:
            return "#1e140c"
        return mix("#c8701e", "#e8902e", n)
    if face == "top":
        return "#4a6a2a"
    return mix("#a85a1a", "#c87424", n)


def scarecrow_entity():
    cv = Cv(128, 64)
    rng = random.Random(1000)
    parts = [
        (0, 0, 2, 30, 2, "wood"),
        (8, 0, 8, 8, 8, "shirt"),
        (40, 0, 6, 6, 6, "pumpkin"),
        (0, 32, 31, 2, 2, "straw"),
    ]
    for u, v, w, h, d, kind in parts:
        faces = {
            "top": (u + d, v, u + d + w, v + d),
            "bottom": (u + d + w, v, u + d + 2 * w, v + d),
            "right": (u, v + d, u + d, v + d + h),
            "front": (u + d, v + d, u + d + w, v + d + h),
            "left": (u + d + w, v + d, u + 2 * d + w, v + d + h),
            "back": (u + 2 * d + w, v + d, u + 2 * (d + w), v + d + h),
        }
        for face, (x0, y0, x1, y1) in faces.items():
            for y in range(y0, y1):
                for x in range(x0, x1):
                    cv.put(x, y, mat(kind, face, x - x0, y - y0, rng.random()))
    return cv


def sheet(pics, k=6, width=1400):
    placed = []
    pad, lab = 14, 14
    x = y = pad
    row_h = 0
    for name, im in pics:
        big = im.resize((im.width * k, im.height * k), Image.NEAREST)
        cw = max(big.width, 6 * len(name)) + pad
        if x + cw > width:
            x = pad
            y += row_h + lab + pad
            row_h = 0
        placed.append((x, y, name, big))
        x += cw
        row_h = max(row_h, big.height)
    canvas = Image.new("RGB", (width, y + row_h + lab + pad), (34, 34, 38))
    d = ImageDraw.Draw(canvas)
    for px, py, name, big in placed:
        d.text((px, py), name, fill=(235, 235, 235))
        canvas.paste(big, (px, py + lab), big)
    SHEET.parent.mkdir(parents=True, exist_ok=True)
    canvas.save(SHEET)


def main():
    for folder in (TEX / "block", TEX / "item", TEX / "entity", MASTERS, SHEET.parent):
        folder.mkdir(parents=True, exist_ok=True)
    pics = []

    def keep(kind, name, pic):
        im = pic.img() if isinstance(pic, Cv) else pic
        im.save(TEX / kind / f"{name}.png")
        pics.append((name, im))
        return im

    leaves = {
        "brown_autumn_leaves": ("#4b3314", "#74501f", "#a07432"),
        "orange_autumn_leaves": ("#8a3410", "#cc5a1a", "#f08a30"),
        "purple_autumn_leaves": ("#46204e", "#6e3478", "#9c54a6"),
        "yellow_autumn_leaves": ("#8f7a10", "#d2b41c", "#f2dc46"),
        "fir_leaves": ("#1f4527", "#2f6236", "#47804a"),
        "redwood_leaves": ("#6a6a6a", "#969696", "#c8c8c8"),
        "acacia_leaves": ("#5f6322", "#80832e", "#a3a344"),
    }
    for i, (name, cols) in enumerate(leaves.items()):
        keep("block", name, leaf(*cols, seed=100 + i))

    blobs_wide = [(8, 5.5, 3.6), (5.5, 8, 2.4), (10.5, 8, 2.4)]
    saplings = [
        ("brown_autumn_sapling", leaves["brown_autumn_leaves"], blobs_wide),
        ("orange_autumn_sapling", leaves["orange_autumn_leaves"], blobs_wide),
        ("purple_autumn_sapling", leaves["purple_autumn_leaves"], blobs_wide),
        ("yellow_autumn_sapling", leaves["yellow_autumn_leaves"], blobs_wide),
        ("fir_sapling", leaves["fir_leaves"], [(8, 5.0, 2.8), (8, 9.0, 3.6)]),
        ("redwood_sapling", ("#23591f", "#36782c", "#529a40"), [(8, 4.5, 2.6), (8, 8.5, 3.4), (8, 12.0, 2.2)]),
        ("acacia_sapling", leaves["acacia_leaves"], [(5, 5, 2.6), (11, 4.5, 2.6), (8, 9, 2.3)]),
    ]
    for i, (name, cols, blobs) in enumerate(saplings):
        keep("block", name, plant(cols, "#5a3a1e", blobs, 200 + i))

    keep("block", "fir_log", bark("#2e2a22", "#4a4236", "#6a604e", 300))
    keep("block", "fir_log_top", rings(16, "#6a5a40", "#d2b884", "#a8905e", "#4a4236", 301))
    keep("block", "acacia_log", bark("#4e4840", "#8a8074", "#b0a598", 302))
    keep("block", "acacia_log_top", rings(16, "#6a5e50", "#d8c8a8", "#a89878", "#8a8074", 303))

    woods = {
        "redwood": dict(bark=("#4a2014", "#7a3a22", "#9a5234"), inner=("#9a5a34", "#c98a58"),
                        rings=("#5a2a16", "#c0683a", "#8e4424", "#4a2014")),
        "fir": dict(bark=("#2e2a22", "#4a4236", "#6a604e"), inner=("#a08860", "#c8b088"),
                    rings=("#6a5a40", "#d2b884", "#a8905e", "#2e2a22")),
        "oak": dict(bark=("#3e2c1a", "#6a5030", "#8c6e46"), inner=("#9a7040", "#c49a5a"),
                    rings=("#5a3e22", "#c8a064", "#9a7444", "#3e2c1a")),
    }
    for i, (wood, p) in enumerate(woods.items()):
        seed = 400 + 10 * i
        keep("block", f"{wood}_quarter_log", bark(*p["bark"], seed))
        keep("block", f"{wood}_quarter_log_inner", grain(*p["inner"], seed + 1))
        master = rings(32, *p["rings"], seed + 2).img()
        master.save(MASTERS / f"{wood}_quarter_top.png")
        for corner, box in (("nw", (0, 0, 16, 16)), ("ne", (16, 0, 32, 16)),
                            ("sw", (0, 16, 16, 32)), ("se", (16, 16, 32, 32))):
            keep("block", f"{wood}_quarter_top_{corner}", master.crop(box))

    keep("block", "redwood_planks", planks("#9a5a36", "#5a2e18", 500))
    keep("block", "fir_planks", planks("#b8955e", "#6e5630", 501))
    keep("block", "acacia_planks", planks("#c07a44", "#6e4020", 502))

    keep("block", "red_rock", stone("#6e2c1e", "#b65a3c", 600))
    keep("block", "red_cobblestone", cobble("#6a2a1c", "#a84e36", "#4a1c12", 4, 601))
    keep("block", "red_rock_bricks", bricks("#a64a32", "#d8b8a0", 602))
    keep("block", "cracked_sand", cobble("#d4b07a", "#eccf9c", "#8e6a3c", 2, 603))
    keep("block", "quicksand", quicksand(604))

    plants = {
        "autumn_shrub": shrub(),
        "hydrangea": hydrangea(),
        "buttercup": buttercup(),
        "purple_flower": purple_flower(),
        "tiny_cactus": tiny_cactus(),
        "root": root(),
        "toadstool": toadstool(),
        "calla_lily": calla_lily(),
        "brown_grass": grass(("#8a6a30", "#6a5020", "#a88a48"), 13, 9, 2.0, 800),
        "short_brown_grass": grass(("#8a6a30", "#a88a48"), 7, 9, 1.5, 801),
        "dead_grass": grass(("#8a7a52", "#6e6242", "#a39468"), 9, 9, 2.5, 802),
        "tall_dead_grass": grass(("#7a6a44", "#5e5034"), 15, 8, 2.0, 803),
        "dead_yellow_grass": grass(("#b8a040", "#9a8630", "#d0b858"), 9, 9, 2.0, 804),
        "cat_tail": cattail(),
        "leaf_pile": leafpile(805),
    }
    for name, cv in plants.items():
        keep("block", name, cv)

    keep("item", "log_turner", log_turner())
    keep("item", "scarecrow", scarecrow_item())
    keep("item", "cactus_paste", paste())
    keep("item", "cat_tail", cattail())
    keep("entity", "scarecrow", scarecrow_entity())

    sheet(pics)
    print(len(pics), "pictures")


if __name__ == "__main__":
    main()
