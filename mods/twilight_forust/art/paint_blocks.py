"""Twilight Forust block art, drawn from noise, shapes and palettes chosen per subject. Run: python mods/twilight_forust/art/paint_blocks.py"""
import math
import random
import zlib
from pathlib import Path

from PIL import Image, ImageDraw

FILE = Path(__file__).resolve()
OUT = FILE.parents[1] / "content/assets/twilight_forust/textures/block"
SHEET = FILE.parents[3] / "tmp/qa/tf-art-blocks.png"
SAVED = []


def sh(c, f):
    return tuple(max(0, min(255, round(v * f))) for v in c)


def pal(cols, t):
    t = max(0.0, min(0.9999, t))
    return cols[int(t * len(cols))]


def G(fn):
    return [[fn(x, y) for x in range(16)] for y in range(16)]


def blank():
    return [[None] * 16 for _ in range(16)]


def seed_of(name):
    return zlib.crc32(name.encode())


def noise(seed, cell):
    r = random.Random(seed)
    gw = 16 // cell
    grid = [[r.random() for _ in range(gw)] for _ in range(gw)]
    out = [[0.0] * 16 for _ in range(16)]
    for y in range(16):
        gy = y / cell
        y0, fy = int(gy) % gw, gy - int(gy)
        y1, fy = (y0 + 1) % gw, fy * fy * (3 - 2 * fy)
        for x in range(16):
            gx = x / cell
            x0, fx = int(gx) % gw, gx - int(gx)
            x1, fx = (x0 + 1) % gw, fx * fx * (3 - 2 * fx)
            top = grid[y0][x0] + (grid[y0][x1] - grid[y0][x0]) * fx
            bot = grid[y1][x0] + (grid[y1][x1] - grid[y1][x0]) * fx
            out[y][x] = top + (bot - top) * fy
    return out


def bevel(g, k=0.1):
    def f(x, y):
        c = g[y][x]
        if c is None:
            return None
        if x == 0 or y == 0:
            return sh(c, 1 + k)
        if x == 15 or y == 15:
            return sh(c, 1 - k)
        return c
    return G(f)


def disc(g, cx, cy, r, c):
    for y in range(16):
        for x in range(16):
            if math.hypot(x + 0.5 - cx, y + 0.5 - cy) <= r:
                g[y][x] = c


def line(g, pts, c):
    for x, y in pts:
        if 0 <= x < 16 and 0 <= y < 16:
            g[y][x] = c


def save(name, g):
    im = Image.new("RGBA", (16, 16), (0, 0, 0, 0))
    for y in range(16):
        for x in range(16):
            c = g[y][x]
            if c is not None:
                im.putpixel((x, y), (*c[:3], 255))
    OUT.mkdir(parents=True, exist_ok=True)
    im.save(OUT / f"{name}.png")
    SAVED.append((name, im))


def bark(cols, seed):
    r = random.Random(seed)
    colv = [r.random() for _ in range(16)]
    n = noise(seed + 1, 4)

    def f(x, y):
        if colv[x] > 0.86 and y % 3 != 0:
            return cols[0]
        return pal(cols, 0.6 * colv[x] + 0.4 * n[y][x])
    return G(f)


def log_top(cols, seed):
    n = noise(seed, 2)

    def f(x, y):
        d = math.hypot(x + 0.5 - 8, y + 0.5 - 8) + 0.8 * (n[y][x] - 0.5)
        if d < 1.4 or d > 7.2:
            return cols[0]
        return cols[2] if int(d) % 2 == 0 else cols[1]
    return G(f)


def heart(cols, glow, seed, on):
    base = bark(cols, seed)
    inner = glow if on else (96, 96, 100)

    def f(x, y):
        d = math.hypot(x + 0.5 - 8, y + 0.5 - 8)
        if d > 4.2:
            return base[y][x]
        if d > 3.2:
            return (60, 60, 64)
        if d > 1.6:
            return sh(inner, 0.8)
        return inner if on else (150, 150, 150)
    return G(f)


def leaves(cols, seed, holes=True):
    n, m, h = noise(seed, 4), noise(seed + 1, 4), noise(seed + 2, 2)
    j = noise(seed + 3, 1)

    def f(x, y):
        if holes and h[y][x] < 0.22:
            return None
        t = 0.7 * n[y][x] + 0.2 * m[y][x] + 0.1 * j[y][x] + 0.12 * (1 - (x + y) / 30)
        if t > 0.72 and (x + y) % 3 == 0:
            return cols[-1]
        return pal(cols, t)
    return G(f)


def plant(stem, cols, seed, blobs, stem_top=8):
    n = noise(seed, 2)

    def f(x, y):
        if x in (7, 8) and y >= stem_top:
            return stem
        for cx, cy, r in blobs:
            if math.hypot(x + 0.5 - cx, y + 0.5 - cy) <= r * (0.85 + 0.3 * n[y][x]):
                return pal(cols, n[y][x] + 0.15 * (1 - (x + y) / 30))
        return None
    return G(f)


def brick(cols, mortar, seed, tint=0.12):
    n = noise(seed, 2)
    r = random.Random(seed)
    picks = {}

    def f(x, y):
        row = y // 4
        off = 4 if row % 2 else 0
        xx = (x + off) % 16
        if y % 4 == 0 or xx % 8 == 0:
            return mortar
        key = (row, xx // 8)
        if key not in picks:
            picks[key] = r.randrange(len(cols))
        return sh(cols[picks[key]], 1 + tint * (n[y][x] - 0.5) * 2)
    return G(f)


def stone(cols, seed):
    n, m = noise(seed, 4), noise(seed + 1, 2)
    return G(lambda x, y: pal(cols, 0.7 * n[y][x] + 0.3 * m[y][x]))


def planks(cols, seed, gap=(100, 80, 56)):
    n = noise(seed, 8)

    def f(x, y):
        if y % 4 == 0:
            return gap
        return sh(cols[(y // 4) % len(cols)], 0.92 + 0.16 * n[y][x])
    return G(f)


def moss_over(g, seed, thresh=0.6):
    n, m = noise(seed, 4), noise(seed + 1, 2)
    out = [row[:] for row in g]
    for y in range(16):
        for x in range(16):
            if n[y][x] > thresh and m[y][x] > 0.45:
                out[y][x] = pal([(60, 90, 40), (84, 124, 56), (100, 140, 66)], m[y][x])
    return out


def crack_over(g, pts):
    out = [row[:] for row in g]
    line(out, pts, (40, 36, 34))
    return out


CRACK = [(3, 0), (4, 1), (4, 2), (5, 3), (6, 4), (6, 5), (7, 6), (9, 7), (10, 8), (10, 9), (11, 10), (12, 11), (13, 12), (13, 13), (14, 14)]
MAZE = [(96, 112, 104), (118, 134, 124), (142, 156, 146), (164, 176, 168)]
TW = [(176, 152, 112), (192, 168, 124), (164, 140, 102), (184, 160, 118)]
MOSS_CUT = [(70, 110, 50)]


def encased(cols, seed):
    base = planks(cols, seed)

    def f(x, y):
        if x <= 1 or x >= 14 or y <= 1 or y >= 14:
            return sh(base[y][x], 0.72)
        return base[y][x]
    g = G(f)
    for cx, cy in ((2, 2), (13, 2), (2, 13), (13, 13)):
        g[cy][cx] = (60, 56, 50)
    return g


def tower_base(kind):
    g = encased(TW, seed_of(kind))
    for y in range(3, 13):
        for x in range(3, 13):
            if kind == "reappearing":
                g[y][x] = (190, 230, 240) if (x + y) % 3 == 0 else (120, 160, 180)
            elif kind == "vanishing":
                g[y][x] = (90, 70, 110) if x == y or x + y == 15 else sh(g[y][x], 0.8)
            elif kind == "builder":
                g[y][x] = (110, 110, 120) if x in (3, 12) or y in (3, 12) else (150, 150, 160)
            elif kind == "anti_builder":
                g[y][x] = (40, 40, 50) if (x + y) % 4 == 0 else (120, 120, 130)
            elif kind == "anti_built":
                g[y][x] = (30, 30, 36) if (x + y) % 4 == 0 else (58, 58, 66)
    if kind == "anti_built":
        for y in range(16):
            for x in range(16):
                if not (x <= 1 or x >= 14 or y <= 1 or y >= 14):
                    g[y][x] = (30, 30, 36) if (x + y) % 4 == 0 else (58, 58, 66)
    return g


def red_lines(g):
    out = [row[:] for row in g]
    for i in range(2, 14):
        out[3][i] = (255, 50, 50)
        out[12][i] = (255, 50, 50)
        out[i][3] = (255, 50, 50)
        out[i][12] = (255, 50, 50)
    for i in range(4, 12):
        out[7][i] = (255, 120, 120) if (i + 7) % 2 else out[7][i]
    return out


def scales(cols, seed, dark=(40, 46, 40)):
    n = noise(seed, 4)

    def f(x, y):
        row = y // 4
        off = 4 if row % 2 else 0
        lx, ly = (x + off) % 8, y % 4
        d = math.hypot(lx + 0.5 - 4, ly + 0.5 + 1.0)
        if abs(d - 3.4) < 0.6:
            return dark
        return pal(cols, 0.6 * n[y][x] + 0.4 * (ly / 4))
    return G(f)


def cage(core, seed):
    n = noise(seed, 2)

    def f(x, y):
        if x in (0, 15) or y in (0, 15) or x in (5, 10):
            return (50, 50, 56) if x not in (0, 15) else (80, 80, 88)
        return pal(core, n[y][x])
    return G(f)


def hydra_head(seed):
    g = scales([(120, 40, 40), (160, 60, 50), (190, 80, 60)], seed, dark=(60, 20, 20))
    for x in range(0, 16, 3):
        g[0][x] = (120, 40, 30)
        g[1][x] = (236, 130, 60)
    for x, y in ((3, 6), (4, 6), (3, 7), (4, 7), (11, 6), (12, 6), (11, 7), (12, 7)):
        g[y][x] = (250, 220, 60)
    for x, y in ((4, 6), (4, 7), (12, 6), (12, 7)):
        g[y][x] = (20, 10, 10)
    line(g, [(x, 5) for x in range(2, 14)], (50, 15, 15))
    g[9][6] = (20, 10, 10)
    g[9][9] = (20, 10, 10)
    line(g, [(x, 11) for x in range(2, 14)], (30, 10, 10))
    for x in range(3, 14, 2):
        g[10][x] = (240, 236, 220)
        g[12][x] = (240, 236, 220)
    return g


def portal_frames():
    cols = [(30, 8, 60), (86, 36, 134), (150, 90, 206), (222, 186, 255)]
    im = Image.new("RGBA", (16, 256), (0, 0, 0, 0))
    frames = []
    for fr in range(16):
        ph = 2 * math.pi * fr / 16
        for y in range(16):
            for x in range(16):
                t = 0.5 + 0.5 * math.sin(ph + 0.8 * math.sin(x * 0.9 + y * 0.4) + 0.6 * math.cos(y * 0.7))
                im.putpixel((x, fr * 16 + y), (*pal(cols, t), 255))
        frames.append(im.crop((0, fr * 16, 16, fr * 16 + 16)))
    SAVED.append(("twilight_portal", frames[0]))
    return im


def sprite_firefly():
    g = blank()
    disc(g, 7.5, 7.5, 2.6, (46, 40, 22))
    disc(g, 8.5, 11, 2.0, (240, 230, 80))
    disc(g, 8.5, 11.2, 1.0, (255, 255, 190))
    disc(g, 5, 4.5, 1.8, (200, 210, 220))
    disc(g, 10.5, 4.5, 1.8, (200, 210, 220))
    return g


def sprite_cicada():
    g = blank()
    disc(g, 7.5, 8, 3, (90, 110, 50))
    disc(g, 7.5, 4, 1.6, (40, 40, 30))
    for x in range(3, 7):
        for y in range(6, 10):
            g[y][x] = (190, 200, 170)
    for x in range(9, 13):
        for y in range(6, 10):
            g[y][x] = (190, 200, 170)
    return g


def sprite_moonworm():
    g = blank()
    for i in range(6):
        cx = 3 + i * 2
        cy = 8 + (1.2 if i % 2 else -1.2)
        disc(g, cx, cy, 2.2, (210, 220, 235) if i % 2 == 0 else (180, 192, 214))
    disc(g, 2.2, 8, 1.4, (120, 130, 150))
    return g


def paint_all():
    logs = {
        "twilight_oak": (58, 40, 30), "canopy": (74, 58, 40), "mangrove": (60, 48, 40),
        "darkwood": (30, 22, 20), "timewood": (110, 80, 40), "transwood": (60, 80, 100),
        "minewood": (100, 84, 40), "sortingwood": (60, 64, 30),
    }
    bark_sets = {
        "twilight_oak": [(58, 40, 30), (92, 66, 46), (124, 94, 66)],
        "canopy": [(74, 58, 40), (108, 88, 60), (142, 118, 86)],
        "mangrove": [(60, 48, 40), (96, 80, 64), (128, 108, 88)],
        "darkwood": [(30, 22, 20), (50, 38, 30), (72, 58, 46)],
        "timewood": [(110, 80, 40), (150, 112, 58), (192, 150, 84)],
        "transwood": [(60, 80, 100), (90, 110, 130), (130, 150, 170)],
        "minewood": [(100, 84, 40), (140, 116, 50), (180, 150, 70)],
        "sortingwood": [(60, 64, 30), (90, 100, 40), (120, 130, 56)],
    }
    for name, cols in bark_sets.items():
        s = seed_of(name)
        save(f"{name}_log", bark(cols, s))
        save(f"{name}_log_top", log_top(cols, s + 7))

    hearts = [
        ("timewood_clock", "timewood", (250, 200, 60)),
        ("heart_of_transformation", "transwood", (108, 204, 234)),
        ("minewood_core", "minewood", (252, 241, 68)),
        ("sortingwood_engine", "sortingwood", (168, 199, 43)),
    ]
    for hname, wood, glow in hearts:
        save(hname, heart(bark_sets[wood], glow, seed_of(hname), False))
        save(f"{hname}_on", heart(bark_sets[wood], glow, seed_of(hname), True))

    grey = [(64, 64, 64), (96, 96, 96), (128, 128, 128), (160, 160, 160)]
    leaf_sets = {
        "twilight_oak_leaves": grey,
        "canopy_leaves": [(60, 60, 60), (92, 92, 92), (124, 124, 124), (156, 156, 156)],
        "mangrove_leaves": [(70, 70, 70), (100, 100, 100), (132, 132, 132), (164, 164, 164)],
        "darkwood_leaves": [(50, 50, 50), (80, 80, 80), (110, 110, 110), (140, 140, 140)],
        "rainbow_oak_leaves": [(200, 60, 80), (230, 160, 40), (90, 200, 90), (60, 140, 230), (170, 90, 220)],
        "timewood_leaves": [(80, 130, 30), (106, 156, 23), (170, 150, 40), (220, 120, 30)],
        "transwood_leaves": [(60, 90, 120), (96, 107, 121), (108, 204, 234), (150, 220, 240)],
        "minewood_leaves": [(180, 120, 20), (237, 172, 9), (252, 241, 68), (255, 250, 160)],
        "sortingwood_leaves": [(54, 76, 3), (90, 120, 10), (130, 160, 25), (168, 199, 43)],
    }
    for name, cols in leaf_sets.items():
        save(name, leaves(cols, seed_of(name)))
    save("hedge", leaves([(40, 80, 30), (60, 110, 40), (84, 140, 52), (110, 165, 66)], seed_of("hedge"), holes=False))

    greens = [(60, 130, 50), (90, 160, 60), (120, 185, 80)]
    sap = {
        "twilight_oak_sapling": ((92, 66, 46), greens, [(7.5, 6, 4.5)]),
        "canopy_sapling": ((92, 70, 50), [(70, 120, 90), (96, 150, 116), (124, 176, 140)], [(7.5, 6, 4.5)]),
        "mangrove_sapling": ((90, 70, 50), [(80, 120, 40), (110, 150, 60), (140, 176, 84)], [(7.5, 6, 4.5)]),
        "darkwood_sapling": ((50, 38, 30), [(40, 60, 40), (60, 84, 56), (84, 110, 70)], [(7.5, 6, 4.5)]),
        "robust_twilight_oak_sapling": ((92, 66, 46), greens, [(5, 6, 3), (11, 6, 3), (8, 4, 3.5)]),
        "timewood_sapling": ((140, 100, 50), [(106, 156, 23), (251, 108, 27), (170, 150, 40)], [(7.5, 6, 4.5)]),
        "transwood_sapling": ((90, 110, 130), [(108, 204, 234), (96, 107, 121), (150, 220, 240)], [(7.5, 6, 4.5)]),
        "minewood_sapling": ((120, 100, 40), [(252, 241, 68), (237, 172, 9), (255, 250, 160)], [(7.5, 6, 4.5)]),
        "sortingwood_sapling": ((70, 80, 30), [(54, 76, 3), (168, 199, 43), (130, 160, 25)], [(7.5, 6, 4.5)]),
        "rainbow_oak_sapling": ((92, 66, 46), [(200, 60, 80), (230, 160, 40), (90, 200, 90), (60, 140, 230)], [(7.5, 6, 4.5)]),
    }
    for name, (stem, cols, blobs) in sap.items():
        save(name, plant(stem, cols, seed_of(name), blobs))

    save("torchberry_plant", plant((70, 100, 40), [(60, 120, 50), (80, 150, 60), (110, 180, 70)], seed_of("tb"), [(5, 8, 3.5), (11, 8, 3.5), (8, 5, 3)]))
    tb_glow = blank()
    for x, y in ((4, 7), (7, 5), (11, 8), (6, 11), (10, 4)):
        tb_glow[y][x] = (255, 210, 80)
        tb_glow[y][x + 1] = (240, 180, 60)
    save("torchberry_plant_glow", tb_glow)

    fid = blank()
    for i in range(0, 60):
        t = i / 60 * 5.5 * math.pi
        rr = 0.35 * t + 0.6
        fid[int(round(10 + rr * math.sin(t) * 0.8))][int(round(8 + rr * math.cos(t)))] = (90, 160, 60)
    line(fid, [(8, y) for y in range(10, 16)], (60, 110, 40))
    save("fiddlehead", fid)

    cap = blank()
    for y in range(3, 9):
        for x in range(2, 14):
            if math.hypot(x + 0.5 - 8, (y + 0.5 - 8) * 1.3) <= 5.6 and y <= 8:
                cap[y][x] = (70, 90, 110) if y < 6 else (100, 120, 140)
    line(cap, [(7, 9), (8, 9), (7, 10), (8, 10), (7, 11), (8, 11), (7, 12), (8, 12), (7, 13), (8, 13), (7, 14), (8, 14), (7, 15), (8, 15)], (200, 200, 190))
    spots = [(4, 6), (9, 5), (6, 4), (11, 7), (3, 8)]
    mush = [row[:] for row in cap]
    glow = blank()
    for x, y in spots:
        mush[y][x] = (60, 130, 130)
        glow[y][x] = (120, 255, 230)
    save("mushgloom", mush)
    save("mushgloom_glow", glow)

    moss = blank()
    mn = noise(seed_of("moss"), 2)
    for y in range(16):
        for x in range(16):
            if ((x - 8) / 7) ** 2 + ((y - 14) / 3) ** 2 <= 1:
                moss[y][x] = pal([(60, 100, 50), (84, 126, 60), (110, 150, 72)], mn[y][x])
    save("moss_patch", moss)

    may = blank()
    line(may, [(7, y) for y in range(6, 16)] + [(8, y) for y in range(6, 16)], (70, 100, 40))
    disc(may, 5, 5, 3.2, (84, 140, 60))
    disc(may, 11, 5, 3.2, (96, 156, 66))
    disc(may, 8, 9, 1.4, (240, 240, 230))
    save("mayapple", may)

    clo = blank()
    for cx, cy in ((5, 10), (10, 10), (8, 7)):
        disc(clo, cx, cy, 2.6, (60, 140, 70))
        clo[cy][cx] = (200, 240, 190)
    line(clo, [(8, y) for y in range(10, 16)], (60, 110, 40))
    save("clover_patch", clo)

    gr = blank()
    for x, hgt, col in ((2, 6, (70, 130, 50)), (5, 9, (90, 150, 60)), (9, 7, (70, 130, 50)), (12, 5, (90, 150, 60)), (14, 8, (70, 130, 50))):
        line(gr, [(x, 15 - i) for i in range(hgt)], col)
        line(gr, [(x + 1, 15 - i) for i in range(hgt - 2)], sh(col, 0.85))
    save("forest_grass", gr)

    dead = blank()
    line(dead, [(8, 15), (8, 12), (8, 9), (8, 6)], (110, 85, 55))
    line(dead, [(8, 12), (5, 9), (3, 7)], (80, 60, 40))
    line(dead, [(8, 10), (11, 7), (13, 5)], (80, 60, 40))
    line(dead, [(8, 7), (6, 4)], (110, 85, 55))
    line(dead, [(8, 7), (10, 3)], (110, 85, 55))
    save("forest_dead_bush", dead)

    rs = blank()
    rr = random.Random(seed_of("roots"))
    for x in (2, 5, 8, 11, 14):
        ln = rr.randrange(6, 16)
        line(rs, [(x, y) for y in range(ln)], (120, 90, 60) if x % 2 else (90, 65, 45))
    save("root_strands", rs)

    rootn = noise(seed_of("roots_b"), 2)
    save("roots", bevel(G(lambda x, y: pal([(70, 50, 35), (95, 70, 48), (120, 90, 60)], rootn[y][x] * 0.9 + 0.1 * ((x * y) % 5) / 5))))
    save("liveroot_block", bevel(G(lambda x, y: (120, 160, 70) if (x + y) % 5 == 0 else pal([(170, 200, 120), (200, 220, 150), (140, 170, 90)], noise(seed_of("lr"), 2)[y][x]))))

    maze_brick = [(118, 134, 124), (130, 146, 136), (106, 122, 112)]
    mazebrick = brick(maze_brick, (72, 84, 78), seed_of("mb"))
    save("mazestone", stone(MAZE, seed_of("mazestone")))
    save("mazestone_brick", bevel(mazebrick))

    def chiseled(name, top):
        base = stone(MAZE, seed_of(name))
        g = blank()
        for y in range(16):
            for x in range(16):
                if top:
                    d = math.hypot(x + 0.5 - 8, y + 0.5 - 8)
                    if d < 2 or d > 6.5:
                        g[y][x] = (72, 84, 78) if d > 6.5 else (190, 200, 190)
                    else:
                        g[y][x] = base[y][x] if int(d) % 2 else sh(base[y][x], 1.1)
                else:
                    lx, ly = x % 8, y % 8
                    if lx in (0, 7) or ly in (0, 7):
                        g[y][x] = (72, 84, 78)
                    elif lx in (1, 6) or ly in (1, 6):
                        g[y][x] = sh(base[y][x], 1.15)
                    else:
                        g[y][x] = base[y][x]
        return g
    save("chiseled_mazestone", chiseled("chiseled_mazestone", False))
    save("chiseled_mazestone_top", chiseled("chiseled_mazestone_top", True))

    dec = [row[:] for row in mazebrick]
    for y in range(16):
        for x in range(16):
            d = abs(x - 7.5) + abs(y - 7.5)
            if 4.5 <= d <= 5.5:
                dec[y][x] = (190, 200, 190)
    save("decorative_mazestone_brick", bevel(dec))
    save("cracked_mazestone_brick", bevel(crack_over(mazebrick, CRACK)))
    save("mossy_mazestone_brick", bevel(moss_over(mazebrick, seed_of("mossy_mz"))))

    mos = blank()
    mr = random.Random(seed_of("mosaic"))
    tile_cols = [(118, 134, 124), (142, 156, 146), (96, 112, 104), (164, 176, 168)]
    for ty in range(4):
        for tx in range(4):
            c = tile_cols[mr.randrange(4)]
            for y in range(ty * 4, ty * 4 + 4):
                for x in range(tx * 4, tx * 4 + 4):
                    mos[y][x] = (60, 72, 66) if x % 4 == 0 or y % 4 == 0 else c
    save("mazestone_mosaic", mos)

    bord = stone(MAZE, seed_of("border"))
    for y in range(16):
        for x in range(16):
            if x in (0, 15) or y in (0, 15):
                bord[y][x] = (72, 84, 78)
            elif x in (1, 14) or y in (1, 14):
                bord[y][x] = (190, 200, 190)
    save("mazestone_border", bord)

    save("towerwood_planks", planks(TW, seed_of("tp")))
    save("encased_towerwood", encased(TW, seed_of("et")))
    save("cracked_towerwood", crack_over(planks(TW, seed_of("ct")), CRACK))
    save("mossy_towerwood", moss_over(planks(TW, seed_of("mt")), seed_of("mt2")))
    inf = planks(TW, seed_of("it"))
    for cx, cy in ((4, 6), (10, 4), (12, 11), (6, 12)):
        inf[cy][cx] = (40, 30, 20)
        inf[cy][cx + 1] = (120, 110, 100)
    save("infested_towerwood", inf)

    for kind, name in (("reappearing", "reappearing_block"), ("vanishing", "vanishing_block"), ("builder", "tower_builder"), ("anti_builder", "anti_builder"), ("built", "built_tower_block"), ("anti_built", "anti_built_block")):
        g = tower_base(kind)
        save(name, g)
        if kind != "built":
            save(f"{name}_on", red_lines(g))
    g = tower_base("vanishing")
    disc(g, 8, 6, 1.6, (40, 30, 20))
    line(g, [(7, 7), (8, 7), (7, 8), (8, 8), (7, 9), (8, 9), (7, 10), (8, 10), (7, 11), (8, 11)], (40, 30, 20))
    save("locked_vanishing_block", g)
    gu = tower_base("vanishing")
    disc(gu, 8, 6, 1.6, (230, 190, 60))
    line(gu, [(7, 7), (8, 7), (7, 8), (8, 8), (7, 9), (8, 9), (7, 10), (8, 10), (7, 11), (8, 11)], (230, 190, 60))
    save("locked_vanishing_block_unlocked", gu)

    fjt = blank()
    for y in range(16):
        for x in range(16):
            fjt[y][x] = (40, 40, 44) if x % 4 == 0 or y % 4 == 0 else (70, 70, 76)
    disc(fjt, 8, 8, 3, (255, 140, 40))
    disc(fjt, 8, 8, 1.4, (255, 220, 90))
    save("fire_jet_top", fjt)

    fn = noise(seed_of("fj"), 2)

    def fire_side(popping=False, flame=False):
        def f(x, y):
            if flame:
                t = 0.7 * (15 - y) / 15 + 0.3 * fn[y][x]
                return pal([(200, 40, 10), (255, 120, 20), (255, 200, 50), (255, 250, 180)], t)
            if y >= 12:
                return pal([(255, 120, 40), (255, 160, 50)], fn[y][x])
            if popping and y in range(4, 9) and fn[y][x] > 0.8:
                return (255, 180, 60)
            return (40, 40, 44) if x % 3 == 0 else (80, 80, 86)
        return G(f)
    save("fire_jet_side", fire_side())
    save("fire_jet_side_popping", fire_side(popping=True))
    save("fire_jet_side_flame", fire_side(flame=True))

    smn = noise(seed_of("smoke"), 8)
    save("smoking_block", G(lambda x, y: (170, 170, 180) if smn[y][x] > 0.55 else (200, 200, 210) if smn[y][x] > 0.8 else pal([(56, 56, 62), (72, 72, 80)], smn[y][x] * 2)))

    body_cols = [(40, 60, 40), (58, 84, 56), (80, 110, 70), (100, 130, 84)]
    save("nagastone_body_side", scales(body_cols, seed_of("nb")))
    ne = blank()
    for y in range(16):
        for x in range(16):
            d = math.hypot(x + 0.5 - 8, y + 0.5 - 8)
            ne[y][x] = (30, 40, 30) if int(d) % 3 == 0 else pal(body_cols, d / 11)
    save("nagastone_body_end", ne)
    save("nagastone_top", scales([(60, 84, 60), (84, 110, 76), (104, 130, 90)], seed_of("nt"), dark=(30, 36, 30)))
    save("nagastone_corner_outer", bevel(scales(body_cols, seed_of("nco"))))
    save("nagastone_corner_inner", bevel(scales([(90, 120, 80), (110, 140, 94), (130, 160, 110)], seed_of("nci"))))

    hf = scales(body_cols, seed_of("nhf"))
    for x, y in ((4, 5), (11, 5)):
        hf[y][x] = (230, 40, 30)
        hf[y - 1][x] = (255, 200, 80)
    line(hf, [(x, 11) for x in range(4, 12)], (30, 20, 20))
    hf[12][5] = (240, 240, 230)
    hf[12][10] = (240, 240, 230)
    save("nagastone_head_front", hf)
    hs = scales(body_cols, seed_of("nhs"))
    line(hs, [(x, 7) for x in range(16)], (30, 36, 30))
    save("nagastone_head_side", hs)
    ht = scales(body_cols, seed_of("nht"))
    line(ht, [(7, y) for y in range(16)] + [(8, y) for y in range(16)], (30, 36, 30))
    save("nagastone_head_top", ht)

    save("naga_spawner", cage([(60, 140, 70), (90, 190, 100)], seed_of("naga")))
    save("lich_spawner", cage([(110, 60, 150), (150, 90, 190)], seed_of("lich")))
    save("hydra_spawner", cage([(160, 40, 40), (200, 80, 60)], seed_of("hydra")))
    save("hydra_trophy", hydra_head(seed_of("hydra_trophy")))

    ut = planks(TW, seed_of("ut"))
    for x in (2, 5, 10):
        line(ut, [(x, y) for y in range(2, 14)], (50, 35, 20))
    for y in (2, 5, 10):
        line(ut, [(x, y) for x in range(2, 14)], (50, 35, 20))
    for cx, cy in ((3, 3), (8, 3), (12, 3), (3, 8), (8, 8), (12, 8)):
        ut[cy][cx] = (210, 190, 160)
    save("uncrafting_table_top", ut)

    us = planks(TW, seed_of("us"))
    for y in range(4, 12):
        for x in range(5, 11):
            us[y][x] = (120, 120, 128)
    us[8][8] = (200, 30, 30)
    line(us, [(x, 4) for x in range(5, 11)] + [(x, 11) for x in range(5, 11)], (80, 80, 86))
    save("uncrafting_table_side", us)

    jar = G(lambda x, y: pal([(110, 130, 140), (150, 170, 175)], (x + y) / 30))
    jrand = noise(seed_of("jar"), 1)
    for y in range(16):
        for x in range(16):
            if x in (0, 15) or y in (0, 15):
                jar[y][x] = (70, 84, 92)
            if jrand[y][x] > 0.93 and 2 <= x <= 13 and 2 <= y <= 13:
                jar[y][x] = (255, 240, 120)
    save("firefly_jar_side", jar)
    lid = G(lambda x, y: (80, 80, 86) if math.hypot(x + 0.5 - 8, y + 0.5 - 8) < 4 else (130, 130, 136))
    save("firefly_jar_top", bevel(lid))

    save("firefly_body", sprite_firefly())
    save("cicada_body", sprite_cicada())
    save("moonworm_body", sprite_moonworm())

    portal = portal_frames()
    OUT.mkdir(parents=True, exist_ok=True)
    portal.save(OUT / "twilight_portal.png")
    (OUT / "twilight_portal.png.mcmeta").write_text('{\n  "animation": {\n    "frametime": 2\n  }\n}\n', encoding="utf-8")


def sheet():
    scale, cell, cols = 4, 84, 8
    rows = (len(SAVED) + cols - 1) // cols
    im = Image.new("RGB", (cols * 100, rows * (cell + 40)), (40, 40, 44))
    dr = ImageDraw.Draw(im)
    for i, (name, pic) in enumerate(SAVED):
        cx, cy = (i % cols) * 100, (i // cols) * (cell + 40)
        big = pic.resize((16 * scale, 16 * scale), Image.NEAREST)
        im.paste(big, (cx + 6, cy + 2), big)
        for k in range(0, len(name), 16):
            dr.text((cx + 2, cy + cell + 2 + (k // 16) * 11), name[k:k + 16], fill=(230, 230, 230))
    SHEET.parent.mkdir(parents=True, exist_ok=True)
    im.save(SHEET)


if __name__ == "__main__":
    paint_all()
    sheet()
    print(len(SAVED), "pictures")
