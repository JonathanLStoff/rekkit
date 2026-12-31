import math
import random
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

HERE = Path(__file__).resolve().parent
MOD = HERE.parent
ROOT = MOD.parents[1]
TEX = MOD / "content/assets/thaumrust_4/textures/block"
SHEET = ROOT / "tmp/qa/tc4_blocks.png"

STONE = ["5f5f5f", "737373", "8a8a8a", "4f4f4f", "7e7e7e"]
ANC = ["5e5a52", "6f6a5e", "4f4b44", "7d7866"]
ROCK = ["3a3530", "4b453d", "2c2824", "5a5249"]
CRUST = ["3b2448", "52306a", "2a1a34", "6a3f80"]
OBS = ["2a2238", "3a3050", "4a4064", "1e1828"]
AMBER = ["c97a12", "e0961e", "f0b040", "a8600c"]
FLESH = ["7a1f2a", "9a2c38", "5c1420", "b04450"]
METAL = ["4f4a66", "6a6488", "3d3852", "8580a6"]
ELEM = {
    "air": "e6d24a",
    "fire": "e8602a",
    "water": "3c7ee0",
    "earth": "3fa34a",
    "order": "f2f2f6",
    "entropy": "3b3a46",
    "strange": "8a4fd0",
}
ORE_ELEM = {
    "air_infused_stone": "air",
    "fire_infused_stone": "fire",
    "water_infused_stone": "water",
    "earth_infused_stone": "earth",
    "order_infused_stone": "order",
    "entropy_infused_stone": "entropy",
}
WAX = {
    "white": "f0f0ec", "orange": "e08030", "magenta": "b050c0", "light_blue": "70b8e0",
    "yellow": "e8d040", "lime": "70c040", "pink": "e89ab0", "gray": "585858",
    "light_gray": "a0a0a0", "cyan": "308090", "purple": "7040a0", "blue": "3040a0",
    "brown": "6b4428", "green": "406b2a", "red": "a02828", "black": "202020",
}


def col(c):
    if isinstance(c, str):
        c = c.lstrip("#")
        return tuple(int(c[i:i + 2], 16) for i in (0, 2, 4))
    return tuple(c[:3])


def mix(a, b, t):
    return tuple(round(x + (y - x) * t) for x, y in zip(col(a), col(b)))


def shade(c, f):
    return tuple(max(0, min(255, round(v * f))) for v in col(c))


def ramp(c):
    return [shade(c, 0.6), shade(c, 0.85), col(c), mix(c, "ffffff", 0.45)]


def pick(cols, t):
    t = max(0.0, min(0.9999, t))
    return col(cols[int(t * len(cols))])


def vnoise(rng, cell):
    gw = 16 // cell
    grid = [[rng.random() for _ in range(gw)] for _ in range(gw)]
    out = [[0.0] * 16 for _ in range(16)]
    for y in range(16):
        gy = y / cell
        y0, fy = int(gy) % gw, gy - int(gy)
        fy = fy * fy * (3 - 2 * fy)
        y1 = (y0 + 1) % gw
        for x in range(16):
            gx = x / cell
            x0, fx = int(gx) % gw, gx - int(gx)
            fx = fx * fx * (3 - 2 * fx)
            x1 = (x0 + 1) % gw
            top = grid[y0][x0] + (grid[y0][x1] - grid[y0][x0]) * fx
            bot = grid[y1][x0] + (grid[y1][x1] - grid[y1][x0]) * fx
            out[y][x] = top + (bot - top) * fy
    return out


def jitter(rng):
    return [[rng.random() for _ in range(16)] for _ in range(16)]


def paint(fn):
    im = Image.new("RGBA", (16, 16), (0, 0, 0, 0))
    px = im.load()
    for y in range(16):
        for x in range(16):
            c = fn(x, y)
            if c is not None:
                px[x, y] = tuple(c) if len(c) == 4 else (*c, 255)
    return im


def stone_fn(seed, cols=STONE, cell=4):
    rng = random.Random(seed)
    n = vnoise(rng, cell)
    j = jitter(rng)

    def fn(x, y):
        return pick(cols, 0.7 * n[y][x] + 0.3 * j[y][x])
    return fn


def ore_fn(seed, speck):
    rng = random.Random(seed)
    base = stone_fn(seed)
    n = vnoise(rng, 2)
    r = jitter(rng)

    def fn(x, y):
        if n[y][x] > 0.55 and r[y][x] < 0.8:
            return pick(speck, r[y][x] * 1.25)
        return base(x, y)
    return fn


def crystal_img(el):
    im = Image.new("RGBA", (16, 16), (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    base = ELEM[el]
    dark = (*shade(base, 0.6), 255)
    mid = (*mix(base, "ffffff", 0.3), 255)
    light = (*mix(base, "ffffff", 0.6), 255)
    spikes = [(4, 15, 2, 7), (12, 15, 2, 8), (8, 15, 3, 12), (2, 15, 1, 4), (14, 15, 1, 5)]
    for cx, base_y, w, h in spikes:
        tip = base_y - h
        d.polygon([(cx - w, base_y), (cx - w, base_y - h * 0.45), (cx, tip), (cx, base_y)], fill=dark)
        d.polygon([(cx, tip), (cx + w, base_y - h * 0.45), (cx + w, base_y), (cx, base_y)], fill=light)
        d.line([(cx, tip), (cx, base_y)], fill=mid)
    return im


def bark_fn(seed, cols):
    rng = random.Random(seed)
    colv = [rng.random() for _ in range(16)]
    colv = [(colv[x - 1] + 2 * colv[x] + colv[(x + 1) % 16]) / 4 for x in range(16)]
    n = vnoise(rng, 8)

    def fn(x, y):
        v = 0.65 * colv[x] + 0.2 * n[y][x] + 0.15 * rng.random()
        return pick(cols, v)
    return fn


def rings_fn(seed, pith, light, dark, edge):
    rng = random.Random(seed)
    n = vnoise(rng, 4)

    def fn(x, y):
        r = math.hypot(x + 0.5 - 8, y + 0.5 - 8) + (n[y][x] - 0.5) * 1.6
        if r > 7.0:
            return shade(edge, 0.85 + 0.3 * n[y][x])
        if r < 1.1:
            return col(pith)
        return shade(light if int(r / 1.5) % 2 == 0 else dark, 0.9 + 0.2 * n[y][x])
    return fn


def knot_fn(base):
    def fn(x, y):
        d = math.hypot(x + 0.5 - 8, y + 0.5 - 8)
        if d < 1.5:
            return col("2a2a22")
        if d < 3.0:
            return col("4a4a40")
        if d < 3.8:
            return col("6f6c60")
        return base(x, y)
    return fn


def leaf_fn(seed, cols):
    rng = random.Random(seed)
    n, m = vnoise(rng, 4), vnoise(rng, 4)
    hole = vnoise(rng, 2)

    def fn(x, y):
        if hole[y][x] < 0.22:
            return None
        t = 0.75 * n[y][x] + 0.25 * m[y][x]
        if t > 0.66 and (x + y) % 3 == 0:
            return col(cols[3])
        return pick(cols, t)
    return fn


def planks_fn(seed, cols):
    rng = random.Random(seed)
    n = vnoise(rng, 8)

    def fn(x, y):
        if y % 4 == 3:
            return shade(cols[0], 0.55)
        board = y // 4
        if (x + board * 7) % 16 == 0:
            return shade(cols[0], 0.7)
        return pick(cols, 0.8 * n[y][x] + 0.2 * (board % 2) * 0.5 + 0.1 * math.sin(x * 0.9 + board))
    return fn


def plant_fn(seed, cols, stem, blobs, stem_from=9):
    rng = random.Random(seed)
    n = vnoise(rng, 2)

    def fn(x, y):
        if x in (7, 8) and y >= stem_from:
            return col(stem)
        for cx, cy, r in blobs:
            if math.hypot(x + 0.5 - cx, y + 0.5 - cy) <= r * (0.8 + 0.4 * n[y][x]):
                return pick(cols, n[y][x])
        return None
    return fn


def carve(k, x, y):
    if k == 0:
        return ((x in (4, 5, 10, 11) and 4 <= y <= 7)
                or (5 <= x <= 10 and y == 11)
                or (x in (7, 8) and 9 <= y <= 10))
    if k == 1:
        return ((x - y) % 6 == 0 and 3 <= y <= 12) or (y == 7 and 3 <= x <= 12)
    if k == 2:
        return 4 <= math.hypot(x + 0.5 - 8, y + 0.5 - 8) <= 5.5
    return (x in (4, 8, 12) and 3 <= y <= 12) or (y in (3, 12) and 4 <= x <= 12)


def obs_fn(seed, k, charged):
    rng = random.Random(seed)
    n = vnoise(rng, 4)
    spark = [[rng.random() < 0.04 for _ in range(16)] for _ in range(16)]
    glow = ["bff4ff", "7fe6ff", "4fc2e8", "9ff0ff"]

    def fn(x, y):
        if carve(k, x, y):
            if not charged:
                return col("0a0610")
            return pick(glow, n[y][x])
        if charged and any(carve(k, x + dx, y + dy) for dx in (-1, 0, 1) for dy in (-1, 0, 1)):
            return col("2a4f66")
        if spark[y][x]:
            return col("4a3f66")
        return pick(OBS, n[y][x])
    return fn


def obs_top_fn(seed):
    rng = random.Random(seed)
    n = vnoise(rng, 4)

    def fn(x, y):
        m = abs(x + 0.5 - 8) + abs(y + 0.5 - 8)
        if 3 <= m <= 4.2:
            return col("0b0812")
        return pick(OBS, n[y][x])
    return fn


def obs_tile_fn(seed):
    n = vnoise(random.Random(seed), 4)

    def fn(x, y):
        if x % 8 == 0 or y % 8 == 0:
            return col("0d0914")
        if x % 8 == 1 or y % 8 == 1:
            return col("3a3052")
        return pick(OBS, n[y][x])
    return fn


def overlay(base, pts, c):
    def fn(x, y):
        if (x, y) in pts:
            return col(c)
        return base(x, y)
    return fn


def arrow_pts():
    pts = {(8, y) for y in range(4, 12)}
    return pts | {(7, 5), (9, 5), (6, 6), (10, 6)}


def ring_pts(r0, r1):
    return {(x, y) for x in range(16) for y in range(16)
            if r0 <= math.hypot(x + 0.5 - 8, y + 0.5 - 8) <= r1}


def bricks_fn(seed, cols, mortar):
    n = vnoise(random.Random(seed), 4)

    def fn(x, y):
        row = y // 4
        xo = (x + row * 4) % 16
        if y % 4 == 3 or xo % 8 == 7:
            return col(mortar)
        index = (xo // 8 + row) % 2
        return pick(cols, n[y][x] * 0.85 + 0.15 * index)
    return fn


def ancient_fn(seed, cols):
    base = stone_fn(seed, cols)
    n = vnoise(random.Random(seed + 5), 4)

    def fn(x, y):
        if abs(n[y][x] - 0.5) < 0.025:
            return col("2a2722")
        return base(x, y)
    return fn


def crust_fn(seed):
    base = stone_fn(seed)
    n = vnoise(random.Random(seed + 9), 4)
    j = jitter(random.Random(seed + 3))

    def fn(x, y):
        if n[y][x] > 0.6:
            return pick(CRUST, j[y][x])
        return base(x, y)
    return fn


def pedestal_fn(seed):
    base = stone_fn(seed, ["8a8270", "9a9280", "7a7260", "aaa290"])

    def fn(x, y):
        if x in (1, 14) or y in (1, 14):
            return shade(base(x, y), 0.75)
        return base(x, y)
    return fn


def pedestal_top_fn(seed):
    base = stone_fn(seed, ["8a8270", "9a9280", "7a7260", "aaa290"])
    hole = ring_pts(0, 4.2)

    def fn(x, y):
        if (x, y) in hole:
            return shade(base(x, y), 0.7)
        return base(x, y)
    return fn


def amber_fn(seed):
    rng = random.Random(seed)
    n = vnoise(rng, 4)

    def fn(x, y):
        if n[y][x] > 0.9:
            return col("fff0b0")
        return pick(AMBER, n[y][x])
    return fn


def glass_fn(x, y):
    if x in (0, 15) or y in (0, 15):
        return (143, 208, 216, 255)
    if (x + y) % 7 == 0:
        return (220, 250, 255, 200)
    return (150, 210, 225, 90)


def flesh_fn(seed):
    rng = random.Random(seed)
    n = vnoise(rng, 2)
    j = jitter(rng)

    def fn(x, y):
        if abs(n[y][x] - 0.5) < 0.04:
            return col("3a0a12")
        if j[y][x] > 0.92:
            return col("c0606a")
        return pick(FLESH, n[y][x])
    return fn


def candle_fn(wax):
    body = [shade(wax, 0.7), col(wax), mix(wax, "ffffff", 0.35), shade(wax, 0.85)]

    def fn(x, y):
        if x == 7 and y == 3:
            return (38, 26, 16, 255)
        if 6 <= x <= 9 and 4 <= y <= 15:
            if y == 4:
                return body[2]
            return body[x - 6]
        return None
    return fn


def wick_fn(x, y):
    if x == 7 and y <= 3:
        return (38, 26, 16, 255)
    if x == 7 and y == 0:
        return (255, 154, 48, 255)
    return None


def tiles():
    out = []

    def add(name, fn):
        out.append((name, paint(fn)))

    for name, el in ORE_ELEM.items():
        add(name, ore_fn(len(name) * 7 + 1, ramp(ELEM[el])))
    add("cinnabar_ore", ore_fn(101, ramp("b0202a")))
    add("amber_bearing_stone", ore_fn(102, ramp("d68a1e")))

    for el in ("air", "fire", "water", "earth", "order", "entropy", "strange"):
        out.append((f"crystal_{el}", crystal_img(el)))

    for wood, cols, pith, light, dark, edge in (
        ("greatwood", ["3b2716", "5a3d22", "6e4c2c", "86603a"], "8a6138", "6e4c2c", "3b2716", "2c1d10"),
        ("silverwood", ["8f8c7e", "b3af9e", "cfccbd", "a19d8c"], "e6e2d2", "cfccbd", "9a9785", "7d7a6c"),
    ):
        bark = bark_fn(len(wood) * 3, cols)
        add(f"{wood}_log", bark)
        add(f"{wood}_log_top", rings_fn(len(wood) * 5, pith, light, dark, edge))
        add(f"{wood}_leaves", leaf_fn(len(wood) * 11, ramp("2f6b2a") if wood == "greatwood" else ramp("a8c8a0")))
        add(f"{wood}_planks", planks_fn(len(wood) * 13, cols))
    add("silverwood_knot", knot_fn(bark_fn(77, ["8f8c7e", "b3af9e", "cfccbd", "a19d8c"])))
    add("greatwood_sapling", plant_fn(21, ["2f6b2a", "3f8a36", "5aa04a", "24501f"], "5a3d22", [(8, 6, 4), (5, 5, 2), (11, 5, 2)]))
    add("silverwood_sapling", plant_fn(22, ["a8c8a0", "c4dcb8", "8aa882", "dfeed8"], "c8c4b0", [(8, 6, 4), (5, 5, 2), (11, 5, 2)]))

    add("shimmerleaf", plant_fn(31, ["8fd6a0", "b8f0c8", "5fb07c", "e6fff0"], "4f8a5a", [(5, 6, 3), (10, 5, 3), (8, 10, 2.5)], 10))
    add("cinderpearl", plant_fn(32, ["c4511a", "ff8a3a", "ffc27a", "7a2a10"], "3a2a20", [(8, 7, 4)], 10))
    add("ethereal_bloom", plant_fn(33, ["4a5fd8", "7f9cff", "b8c8ff", "2a2f80"], "2f7a5a", [(5, 6, 2.5), (11, 6, 2.5), (8, 10, 2.5)]))
    add("vishroom", plant_fn(34, ["6b2f8a", "8f4fb4", "b888d8", "3e1a52"], "e8e0f0", [(8, 6, 4.5)]))

    for k in range(4):
        add(f"obsidian_totem_face_{k}", obs_fn(40 + k, k, False))
        add(f"obsidian_totem_charged_face_{k}", obs_fn(40 + k, k, True))
    add("obsidian_totem_top", obs_top_fn(45))
    add("obsidian_tile", obs_tile_fn(46))
    add("paving_stone_of_travel", overlay(stone_fn(47, ["4d6a80", "5a7a92", "3f5a70", "6c8aa0"]), arrow_pts(), "c8e8ff"))
    add("paving_stone_of_warding", overlay(stone_fn(48, ["5a4a6e", "6b5a80", "4a3d5e", "7a6a92"]), ring_pts(3, 4) | {(8, 8), (7, 8)}, "e0c8ff"))
    add("thaumium_block", overlay(stone_fn(49, METAL, cell=2), {(2, 2), (13, 2), (2, 13), (13, 13)}, "b8b4d8"))
    tallow = ["e6d8a0", "d8c68a", "f2e8c0", "c4b47a"]
    add("tallow_block", stone_fn(50, tallow, cell=2))
    add("tallow_block_top", overlay(stone_fn(51, tallow, cell=2), {(4, 4), (11, 9), (6, 12)}, "b8a86a"))
    add("arcane_stone_block", stone_fn(52, ["4a525e", "5a6470", "3c434e", "68717e"]))
    add("arcane_stone_bricks", bricks_fn(53, ["4a525e", "5a6470", "3c434e", "68717e"], "2e343c"))
    golem = ["3e4048", "555a64", "30323a", "6a7080"]
    ring = ring_pts(5, 6)
    add("golem_fetter", overlay(stone_fn(54, golem, cell=2), ring | {(x, 8) for x in range(3, 13)}, "d8b04a"))
    add("golem_fetter_top", overlay(stone_fn(55, golem, cell=2), ring | {(8, 8)}, "d8b04a"))
    add("golem_fetter_active", overlay(stone_fn(56, golem, cell=2), ring | {(x, 8) for x in range(3, 13)}, "7fe6ff"))
    add("ancient_stone_1", ancient_fn(57, ANC))
    add("ancient_stone_2", ancient_fn(58, ANC))
    add("ancient_stone_3", ancient_fn(59, ANC))
    add("ancient_rock", stone_fn(60, ROCK, cell=2))
    add("crusted_stone", crust_fn(61))
    add("ancient_stone_pedestal", pedestal_fn(62))
    add("ancient_stone_pedestal_top", pedestal_top_fn(63))
    add("amber_block", amber_fn(64))
    add("amber_bricks", bricks_fn(65, AMBER, "7a4a0c"))
    out.append(("warded_glass", paint(glass_fn)))
    add("block_of_flesh", flesh_fn(66))

    for dye, hexv in WAX.items():
        add(f"candle_{dye}", candle_fn(hexv))
    out.append(("candle_wick", paint(wick_fn)))
    return out


def sheet(items):
    cols = 10
    tile = 64
    cw, ch = 124, 86
    rows = math.ceil(len(items) / cols)
    out = Image.new("RGBA", (cols * cw, rows * ch), (30, 30, 34, 255))
    draw = ImageDraw.Draw(out)
    font = ImageFont.load_default()
    for i, (name, im) in enumerate(items):
        x0, y0 = (i % cols) * cw + 6, (i // cols) * ch + 4
        bg = Image.new("RGBA", (tile, tile), (90, 90, 96, 255))
        bg.alpha_composite(im.resize((tile, tile), Image.NEAREST))
        out.paste(bg, (x0, y0))
        draw.text((x0, y0 + tile + 4), name, fill=(230, 230, 230, 255), font=font)
    SHEET.parent.mkdir(parents=True, exist_ok=True)
    out.save(SHEET)


def main():
    items = tiles()
    TEX.mkdir(parents=True, exist_ok=True)
    for name, im in items:
        im.save(TEX / f"{name}.png")
    sheet(items)
    print(len(items), "tiles")


if __name__ == "__main__":
    main()
