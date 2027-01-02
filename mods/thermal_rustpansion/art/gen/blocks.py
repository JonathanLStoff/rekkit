"""Block textures: metal blocks, ores, machines, cells, frames, tanks, plates, tesseract, glass."""
from PIL import Image

from lib import METALS, finish, frames, grid, mix, plate, rect, rgba, save

B = "block/"
FR = "262829"
C = {"k": "1c1d1f", "d": "3a3d40", "s": "5c6064", "l": "a9adb0", "w": "e8ecee", "h": "d2d4d2",
     "r": "c01808", "R": "ff5a30", "m": "4a0c06", "g": "22b83c", "G": "8cf59a", "b": "1f55d8", "B": "6aa8ff",
     "o": "e06a10", "O": "ffc040", "y": "d8b818", "Y": "fff27a", "c": "7fb4cc", "C": "d6f4ff",
     "t": "6b4a26", "T": "a87c44"}


def put(img, x, y, c, a=255):
    img.putpixel((x, y), rgba(c, a))


def art(img, rows, extra=None):
    img.alpha_composite(grid(rows, {**C, **(extra or {})}))
    return img


def frame(img, x, y, w, h, c):
    for i in range(x, x + w):
        put(img, i, y, c), put(img, i, y + h - 1, c)
    for j in range(y, y + h):
        put(img, x, j, c), put(img, x + w - 1, j, c)


def casing(seed=3, tone="light"):
    img = plate(tone, seed=seed)
    for i in range(1, 15):
        put(img, i, 1, "d2d2ce" if tone == "light" else "a2a29a")
        put(img, i, 14, "77776f" if tone == "light" else "55564f")
    return img


# metal blocks: bevel plus soft diagonal sheen
def metal(name):
    o, sh, dk, md, lt, hi = METALS[name]
    img = Image.new("RGBA", (16, 16))
    for y in range(16):
        for x in range(16):
            d = x + y
            c = mix(lt, md, d / 14) if d < 14 else mix(md, dk, (d - 14) / 16)
            if d in (9, 10, 11): c = mix(c, hi, .55 if d == 10 else .3)
            if d in (20, 21): c = mix(c, hi, .25)
            if y == 0 or x == 0: c = hi if d < 14 else lt
            if y == 15 or x == 15: c = sh if d < 26 else o
            if (y == 1 or x == 1) and 0 < x < 15 and 0 < y < 15: c = mix(c, hi, .4)
            if (y == 14 or x == 14) and 0 < x < 15 and 0 < y < 15: c = mix(c, sh, .4)
            put(img, x, y, c)
    save(B + name + "_block", img)


for n in "bronze electrum enderium invar lead lumium mithril nickel platinum signalum silver tin".split():
    metal(n)

STONE = """
3332222333344333
3444333133333321
3333331123322211
2221113333221333
3333233344413444
3444313333313333
2332213222112322
1111321333333111
3344333344432333
3333332333331344
2223311222211333
3333133111133322
3443133344431111
3333213333321334
2222332332213333
3344332111332222
"""
STONEC = {"1": "6e6e70", "2": "7b7b7d", "3": "87878a", "4": "949496"}
GRAIN = [".45.|4332|.21.", "54.|332|.1.", ".4.|433|321", "453|.21"]
ORES = {"lead": [(2, 2, 0), (9, 3, 2), (5, 7, 1), (10, 10, 0), (3, 11, 3)],
        "mithril": [(3, 2, 2), (10, 2, 1), (6, 6, 0), (2, 9, 1), (9, 10, 2)],
        "nickel": [(2, 3, 3), (9, 1, 0), (7, 7, 2), (11, 9, 1), (3, 11, 0)],
        "platinum": [(5, 2, 1), (10, 5, 2), (2, 6, 0), (7, 10, 3), (12, 12, 1)],
        "silver": [(2, 2, 0), (8, 4, 2), (12, 8, 1), (3, 9, 2), (8, 11, 0)],
        "tin": [(9, 2, 0), (3, 4, 1), (8, 8, 3), (2, 10, 0), (10, 11, 2)]}
for n, spots in ORES.items():
    img = grid(STONE, STONEC)
    m = dict(zip("12345", METALS[n][1:]))
    for x, y, k in spots:
        rows = GRAIN[k].split("|")
        g = grid(rows, m)
        sh = Image.new("RGBA", g.size, rgba("4c4c50"))
        sh.putalpha(g.getchannel("A"))
        img.alpha_composite(sh, (x + 1 if x + 1 + g.width <= 16 else x, min(y + 1, 16 - g.height)))
        img.alpha_composite(g, (x, y))
    save(B + n + "_ore", img)

# plain machine casings
img = casing(11)
save(B + "machine_top", img)
img = casing(12)
rect(img, 1, 7, 14, 1, FR), rect(img, 1, 8, 14, 1, "d2d2ce")
for x in (2, 13):
    for y in (3, 12): put(img, x, y, "5c6064")
save(B + "machine_side", img)
for name, seed in (("machine_bottom", 13), ("plate_bottom", 14)):
    img = casing(seed, "dark")
    frame(img, 3, 3, 10, 10, "66665f") if name == "machine_bottom" else None
    for x in (2, 13):
        for y in (2, 13): put(img, x, y, "45474a")
    save(B + name, img)
for name, tone, split in (("top", "light", False), ("side", "light", True), ("bottom", "dark", False)):
    img = casing(15, tone)
    if split: rect(img, 1, 7, 14, 2, FR)
    frame(img, 4, 4, 8, 8, FR)
    for x in (2, 13):
        for y in (2, 13): put(img, x, y, "45474a")
    img.paste((0, 0, 0, 0), (5, 5, 11, 11))
    save(B + "machine_frame_" + name, img)

# plate tops: cut-out signs with a shaded lip
SIGNS = {
    "circle": "......|..####..|.######.|.##..##.|.##..##.|.######.|..####..",
    "down": "........|........|........|########|########",
    "up": "...##...|...##...|...##...|########|########|...##...|...##...|...##...",
    "east": ".##...|..##..|...##.|....##|....##|...##.|..##..|.##...",
    "north": "...##...|..####..|.##..##.|##....##",
    "south": "##....##|.##..##.|..####..|...##...",
}
SIGNS["west"] = "|".join(r[::-1] for r in SIGNS["east"].split("|"))
for n, s in SIGNS.items():
    rows = s.split("|")
    w, h = max(map(len, rows)), len(rows)
    img = casing(20)
    pts = {(x + (16 - w) // 2, y + (16 - h) // 2) for y, r in enumerate(rows) for x, c in enumerate(r) if c == "#"}
    for x, y in pts:
        for dx, dy, c in ((-1, 0, "5c6064"), (0, -1, "5c6064"), (1, 0, "e4e6e4"), (0, 1, "e4e6e4")):
            if (x + dx, y + dy) not in pts: put(img, x + dx, y + dy, c)
    for p in pts: img.putpixel(p, (0, 0, 0, 0))
    save(B + "plate_top_" + n, img)


def machine(name, idle, active, n, seed):
    """idle(img) draws the face; active(img, t) draws frame t of n."""
    img = casing(seed)
    idle(img)
    save(B + name + "_face", img)
    out = []
    for t in range(n):
        im = casing(seed)
        active(im, t)
        out.append(im)
    save(B + name + "_face_active", frames(out) if n > 1 else out[0])


def sheight(name):
    from lib import TEX
    with Image.open(TEX / f"{B}{name}_face_active.png") as f:
        return f.height // 16


# furnace: arched mouth and vent
def furnace(img, t=None):
    frame(img, 3, 2, 10, 6, FR)
    rect(img, 4, 3, 8, 4, C["k"])
    for p in ((4, 3), (11, 3)): put(img, *p, "77776f")
    rect(img, 3, 9, 10, 5, C["d"])
    rect(img, 4, 10, 8, 1, C["k"]), rect(img, 4, 12, 8, 1, C["k"])
    if t is not None:
        flame = (1, 2, 3, 2)
        for x in range(4, 12):
            h = flame[(x * 3 + t) % 4]
            for j in range(h):
                put(img, x, 6 - j, "ffe860" if j == 0 else "ff9a20" if j == 1 else "d03808")
        rect(img, 4, 10, 8, 1, "d85010"), rect(img, 4, 12, 8, 1, "ff9a20")


machine("furnace", furnace, lambda i, t: furnace(i, t), sheight("furnace"), 30)


def pulverizer(img, t=None):
    frame(img, 3, 2, 10, 9, FR)
    rect(img, 4, 3, 8, 7, C["k"])
    for k, y in enumerate((3, 6, 9)):
        for x in range(4, 12):
            tooth = (x + (0 if t is None else t * (1 if k % 2 == 0 else -1))) % 4
            put(img, x, y, C["w" if t is not None and tooth == 0 else "l" if tooth < 2 else "s"])
            if tooth == 1: put(img, x, y + 1 if y < 9 else y - 1, C["s"])
    rect(img, 6, 12, 4, 2, C["d"])
    put(img, 7, 12, C["l" if t is None else "O"]), put(img, 8, 12, C["l" if t is None else "O"])


machine("pulverizer", pulverizer, pulverizer, sheight("pulverizer"), 31)


def sawmill(img, t=None):
    frame(img, 2, 2, 12, 11, FR)
    rect(img, 3, 3, 10, 9, "14181c")
    t_ = 0 if t is None else t
    disc = """
    ................
    ................
    ................
    ................
    ......llll......
    .....lssssl.....
    ....lsswwssl....
    ....lswkkwsl....
    ....lswkkwsl....
    ....lsswwssl....
    .....lssssl.....
    ......llll......
    """
    art(img, disc)
    teeth = [(6, 3), (9, 3), (12, 6), (12, 9), (9, 12), (6, 12), (3, 9), (3, 6)]
    for k, (x, y) in enumerate(teeth):
        if (k + t_) % 2 == 0 and y < 12: put(img, x, y, C["w"])
    if t is not None:
        spin = [(5, 6), (10, 6), (10, 10), (5, 10), (7, 5)]
        put(img, *spin[t % 5], C["w"])
        put(img, 3 + t % 3, 11 - t % 2, C["O"]), put(img, 11 - t % 3, 11, C["T"])
    for x in (4, 7, 8, 11): put(img, x, 13, C["d"])


machine("sawmill", sawmill, sawmill, sheight("sawmill"), 32)


def smelter(img, t=None):
    frame(img, 3, 2, 10, 5, FR)
    rect(img, 4, 3, 8, 3, C["c" if t is None else "C"])
    rect(img, 4, 5, 8, 1, C["s" if t is None else "c"])
    rect(img, 1, 7, 14, 1, FR)
    frame(img, 5, 9, 6, 6, FR)
    rect(img, 6, 10, 4, 5, C["k"])
    for y in (9, 10, 11):
        put(img, 3, y, C["m" if t is None else "R"]), put(img, 12, y, C["m" if t is None else "R"])
    if t is not None:
        rect(img, 6, 12, 4, 3, "e8600c"), rect(img, 6, 14, 4, 1, C["Y"])
        put(img, 6 + t % 4, 12, C["Y"]), put(img, 6 + (t + 2) % 4, 11, C["O"])
        put(img, 7 + t % 2, 10, C["o"])


machine("smelter", smelter, smelter, sheight("smelter"), 33)


def crucible(img, t=None):
    frame(img, 5, 2, 6, 12, FR)
    rect(img, 6, 3, 4, 10, "6c8694")
    rect(img, 6, 3, 1, 10, "a8c4d0")
    if t is not None:
        lv = 6 + (0, 1, 1, 0)[t % 4]
        rect(img, 6, lv, 4, 13 - lv, "d84808"), rect(img, 6, lv, 4, 1, C["O"])
        put(img, 7 + t % 2, 11 - t % 4, C["Y"])
    for k, y in enumerate((3, 5, 7, 9, 11)):
        for x in (3, 12):
            on = "d" if t is None else ("R" if (k + t) % 2 else "B")
            put(img, x, y, C[on]), put(img, x, y + 1, C["s" if t is None else ("r" if (k + t) % 2 else "b")])


machine("crucible", crucible, crucible, sheight("crucible"), 34)


def extruder(img, t=None):
    frame(img, 3, 3, 10, 10, FR)
    rect(img, 4, 4, 4, 8, "46585e" if t is None else "d85c10")
    rect(img, 8, 4, 4, 8, "7096a4" if t is None else "2c58d0")
    rect(img, 8, 4, 1, 8, C["d"])
    for y in range(4, 12):
        if t is None:
            continue
        if (y - t) % 8 < 2: put(img, 5 + (y % 2), y, C["O"])
        if (y + t) % 8 < 2: put(img, 10 + (y % 2), y, C["B"])
    rect(img, 6, 8, 4, 3, "6a6c6e"), rect(img, 6, 8, 4, 1, C["l"])
    for x in (5, 10): put(img, x, 14, C["s"])


machine("extruder", extruder, extruder, sheight("extruder"), 35)


def precipitator(img, t=None):
    frame(img, 3, 2, 10, 12, FR)
    for p in ((3, 2), (12, 2), (3, 13), (12, 13)): put(img, *p, "8a8c88")
    rect(img, 4, 3, 8, 10, "6f8692" if t is None else "bfe4f4")
    for y, x in ((3, 4), (4, 4), (3, 5), (12, 11), (11, 11), (12, 10)): put(img, x, y, C["c" if t is None else "w"])
    if t is not None:
        for x, p in ((5, 0), (7, 5), (9, 2), (10, 7)):
            put(img, x, 3 + (p + t) % 9, C["w"])
        rect(img, 4, 11, 8, 2, "eafaff"), put(img, 5 + t % 6, 10, C["w"])
    for y in (10, 12):
        put(img, 2, y, C["s" if t is None else "B"]), put(img, 13, y, C["s" if t is None else "B"])


machine("precipitator", precipitator, precipitator, sheight("precipitator"), 36)


def insolator(img, t=None):
    frame(img, 5, 2, 6, 8, FR)
    on = t is not None
    rect(img, 6, 3, 4, 6, "e8cc20" if on else "55585a")
    rect(img, 7, 4, 2, 3, C["Y"] if on and t % 4 < 2 else "fffbd0" if on else "73767a")
    rect(img, 6, 9, 4, 1, C["d"])
    frame(img, 2, 11, 12, 3, FR)
    rect(img, 3, 12, 10, 1, C["g" if on else "s"])
    for x in (4, 7, 11): put(img, x, 10, C["g"] if on else C["d"])
    if on:
        put(img, 3 + t % 10, 12, C["G"])
        for k in range(3):
            put(img, 3, 3 + 2 * k, C["G" if (t + k) % 3 == 0 else "g"])
            put(img, 12, 3 + 2 * k, C["G" if (t + k) % 3 == 0 else "g"])


machine("insolator", insolator, insolator, sheight("insolator"), 37)


def charger(img, t=None):
    for k, x in enumerate((3, 9)):
        frame(img, x, 2, 4, 9, FR)
        rect(img, x + 1, 3, 2, 7, "55585a")
        rect(img, x + 1, 3, 1, 7, "7c8084")
        lv = 2 if t is None else (t + 2 * k) % 5 + 2
        rect(img, x + 1, 10 - lv, 2, lv, C["m"] if t is None else C["r"])
        if t is not None: rect(img, x + 1, 10 - lv, 2, 1, C["R"])
    for i, x in enumerate((3, 5, 7, 9, 11)):
        put(img, x + (i > 2), 13, C["d"] if t is None else C["g" if (i + t) % 2 else "b"])


machine("charger", charger, charger, sheight("charger"), 38)


def assembler(img, t=None):
    frame(img, 2, 2, 12, 11, FR)
    rect(img, 3, 3, 10, 9, "4a4c4e")
    rect(img, 3, 9, 10, 1, C["T"]), rect(img, 3, 10, 10, 2, C["t"])
    x = 4 if t is None else (4, 6, 9, 6)[t % 4]
    rect(img, 3, 3, 10, 1, C["s"])
    rect(img, x + 1, 4, 1, 2, C["l"]), rect(img, x, 6, 3, 1, C["l"]), put(img, x, 7, C["w"]), put(img, x + 2, 7, C["w"])
    for i, c in enumerate("cTl" if t is None else "BOw"):
        rect(img, 4 + 3 * i, 8, 2, 1, C[c])
    if t is not None and t % 2: put(img, x + 1, 7, C["Y"])
    put(img, 4, 13, C["g" if t is not None else "d"]), put(img, 11, 13, C["r" if t is None else "d"])


machine("assembler", assembler, assembler, sheight("assembler"), 39)


def accumulator(img, t=None):
    rect(img, 3, 2, 10, 7, FR)
    for y in (3, 5, 7):
        rect(img, 4, y, 8, 1, C["s"])
    if t is not None:
        for y in (3, 5, 7): put(img, 4 + (t + y) % 8, y, C["C"])
    frame(img, 3, 10, 10, 4, FR)
    rect(img, 4, 11, 8, 2, "55585a" if t is None else "1f55d8")
    if t is not None:
        rect(img, 4 + t % 7, 11, 2, 1, C["B"]), rect(img, 10 - t % 7, 12, 2, 1, C["B"])
    for x in (1, 14): put(img, x, 11, C["m" if t is None else "B"])


machine("accumulator", accumulator, accumulator, sheight("accumulator"), 40)


def port(img, fill):
    rows = [(3, 6, 10), (4, 5, 11), (5, 4, 12), (6, 4, 12), (7, 4, 12), (8, 4, 12), (9, 5, 11), (10, 6, 10)]
    pts = {(x, y) for y, a, b in rows for x in range(a, b)}
    for x, y in pts:
        for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
            if (x + dx, y + dy) not in pts: put(img, x + dx, y + dy, FR)
    for p in pts:
        img.putpixel(p, (0, 0, 0, 0) if fill is None else rgba(fill))
    for x in (4, 11): put(img, x, 13, C["d"])


def transposer_idle(img):
    port(img, "3c444a")
    rect(img, 6, 5, 4, 4, "2a3036")
    put(img, 6, 4, C["l"]), put(img, 5, 5, C["l"])


def transposer_active(img, t):
    """The original shows its fluid through a hole; no hook draws one, so the port is filled here."""
    port(img, "2c62b4")
    rect(img, 6, 4, 4, 1, "6cb0f4"), rect(img, 5, 5, 3, 1, "4c8ee0")
    rect(img, 6, 8, 4, 2, "1c4688"), put(img, 9, 6, "a8d8ff"), put(img, 6, 7, "6cb0f4")


machine("transposer", transposer_idle, transposer_active, sheight("transposer"), 41)

# cells and cell frames
TIERS = {"basic": METALS["lead"], "hardened": METALS["iron"], "reinforced": METALS["electrum"],
         "resonant": METALS["enderium"], "creative": "2a0636 520e6c 7a1a9c a22cc4 c658e2 eeb0ff".split()}


def cell(tier, gold=True):
    o, sh, dk, md, lt, hi = TIERS[tier]
    img = Image.new("RGBA", (16, 16), rgba("2c2e30"))
    for a, b, c in ((1, 1, lt), (2, 1, md), (3, 1, dk)):
        rect(img, 4, a, 8, 1, c), rect(img, a, 4, 1, 8, c)
        rect(img, 4, 15 - a, 8, 1, {lt: dk, md: sh, dk: sh}[c]), rect(img, 15 - a, 4, 1, 8, {lt: dk, md: sh, dk: sh}[c])
    rect(img, 5, 1, 3, 1, hi), rect(img, 1, 5, 1, 3, hi)
    cap = METALS["electrum" if gold else "iron"]
    for x in (1, 12):
        for y in (1, 12):
            rect(img, x, y, 3, 3, cap[3]), rect(img, x, y, 2, 1, cap[5]), rect(img, x + 1, y + 2, 2, 1, cap[1])
    frame(img, 3, 3, 10, 10, "2c2e30")
    img.paste((0, 0, 0, 0), (4, 4, 12, 12))
    return img


for t in TIERS:
    save(B + "cell_" + t, cell(t))
    o, sh, dk, md, lt, hi = TIERS[t]
    img = Image.new("RGBA", (16, 16), rgba(md))
    frame(img, 0, 0, 16, 16, sh), frame(img, 1, 1, 14, 14, lt), frame(img, 2, 2, 12, 12, dk)
    rect(img, 1, 14, 14, 1, dk), rect(img, 14, 1, 1, 14, dk)
    rect(img, 3, 1, 4, 1, hi), rect(img, 1, 3, 1, 4, hi)
    img.paste((0, 0, 0, 0), (3, 3, 13, 13))
    save(B + f"cell_{t}_inner", img)
for n in ("cell_basic", "cell_hardened", "cell_reinforced_empty", "cell_reinforced_full", "cell_resonant_empty", "cell_resonant_full"):
    img = cell(n.split("_")[1])
    if n.endswith("full"):
        for p in ((3, 1), (12, 1), (3, 14), (12, 14)): put(img, *p, C["R"])
    save(B + "frame_" + n, img)

img = Image.new("RGBA", (16, 16), rgba("a81806"))
for y in range(16):
    for x in range(16):
        d = max(abs(x - 7.5), abs(y - 7.5))
        c = mix("ff7038", "8c1004", min(1, d / 7.5))
        if (abs(x - 7.5) + abs(y - 7.5)) in (5, 6): c = mix(c, "ffb060", .5)
        put(img, x, y, c)
save(B + "cell_center_solid", img)
for n, (lo, hi) in {"blue": ("1668c8", "58c0ff"), "orange": ("c05a08", "ffaa40")}.items():
    img = Image.new("RGBA", (16, 16))
    for x in (1, 13):
        for y in (1, 13):
            rect(img, x, y, 2, 2, lo), put(img, x, y, hi)
    save(B + "cell_config_" + n, img)


def meter(level, mark=False):
    img = Image.new("RGBA", (16, 16))
    for i in range(8):
        lit = i < level
        y = 11 - i
        rect(img, 4, y, 8, 1, ("e01408" if i % 2 else "c01006") if lit else ("2c0604" if i % 2 else "3a0a07"))
        put(img, 4, y, "ff6048" if lit else "4a100c"), put(img, 11, y, "8a0a04" if lit else "240403")
    if level: rect(img, 5, 12 - level, 6, 1, "ff7a50")
    if mark:
        art(img, "................ ................ ................ ................ ................ .......kkk...... ......k......... ......k......... ......k......... ......k......... .......kkk......")
    return img


for i in range(9):
    save(B + f"cell_meter_{i}", meter(i))
save(B + "cell_meter_creative", meter(8, True))

# tanks
TANK = {"basic": METALS["copper"], "hardened": METALS["iron"], "reinforced": METALS["lead"],
        "resonant": METALS["enderium"], "creative": TIERS["creative"]}
SIDE = {"blue": ("1668c8", "58c0ff"), "orange": ("c05a08", "ffaa40")}
CMARK = [(7, 5), (8, 5), (9, 5), (6, 6), (6, 7), (6, 8), (6, 9), (7, 10), (8, 10), (9, 10)]
from lib import TEX

for tier, (o, sh, dk, md, lt, hi) in TANK.items():
    for side, (lo, li) in SIDE.items():
        img = Image.new("RGBA", (16, 16))
        rect(img, 2, 0, 12, 16, "2c2e30")
        rect(img, 3, 1, 10, 1, lt), rect(img, 3, 14, 10, 1, lo)
        rect(img, 3, 2, 1, 12, md), rect(img, 12, 2, 1, 12, dk)
        img.paste((0, 0, 0, 0), (4, 2, 12, 14))
        for y in (3, 7, 11, 12):
            if y != 12: rect(img, 4, y, 1, 1, md), rect(img, 11, y, 1, 1, dk)
        put(img, 4, 2, "2c2e30"), put(img, 11, 2, "2c2e30"), put(img, 4, 13, "2c2e30"), put(img, 11, 13, "2c2e30")
        put(img, 3, 1, hi), put(img, 4, 1, hi), put(img, 3, 13, lo), put(img, 12, 13, lo), put(img, 3, 14, li)
        if tier == "creative":
            for p in CMARK: put(img, *p, "141018")
        else:
            for p in ((9, 3), (10, 4), (10, 5), (5, 10), (6, 11)): put(img, *p, "d8f0ff")
        save(B + f"tank_{tier}_side_{side}", img)
        for part in ("top", "bottom"):
            if not (TEX / f"{B}tank_{tier}_{part}_{side}.png").exists(): continue
            img = Image.new("RGBA", (16, 16))
            rect(img, 2, 2, 12, 12, "2c2e30")
            rect(img, 3, 3, 10, 10, md), rect(img, 3, 3, 10, 1, lt), rect(img, 3, 3, 1, 10, lt)
            rect(img, 3, 12, 10, 1, sh), rect(img, 12, 3, 1, 10, sh), put(img, 3, 3, hi)
            rect(img, 4, 4, 8, 8, lo), rect(img, 4, 4, 8, 1, li)
            rect(img, 5, 5, 6, 6, "1e2022"), rect(img, 6, 6, 4, 4, "2e3236"), put(img, 6, 6, "565c62")
            for p in ((4, 4), (11, 4), (4, 11), (11, 11)): put(img, *p, "2c2e30")
            if part == "bottom": rect(img, 7, 7, 2, 2, "14161a")
            save(B + f"tank_{tier}_{part}_{side}", img)

# tesseract
for name, edge, hi in (("frame_tesseract_empty", "2a2c2e", "55585c"), ("frame_tesseract_full", "26302f", "4c6a68")):
    img = Image.new("RGBA", (16, 16), rgba(edge))
    frame(img, 0, 0, 16, 16, "101112"), frame(img, 1, 1, 14, 14, hi), frame(img, 3, 3, 10, 10, "101112")
    for x in (1, 13):
        for y in (1, 13): rect(img, x, y, 2, 2, hi)
    img.paste((0, 0, 0, 0), (4, 4, 12, 12))
    save(B + name, img)


def tess(t=None, n=32):
    img = Image.new("RGBA", (16, 16), rgba("12201f"))
    frame(img, 0, 0, 16, 16, "070c0c"), frame(img, 1, 1, 14, 14, "22403e"), frame(img, 3, 3, 10, 10, "070c0c")
    for x in (1, 13):
        for y in (1, 13): rect(img, x, y, 2, 2, "3a605c"), put(img, x, y, "6c9a94")
    if t is not None:
        ring = [(x, 2) for x in range(2, 14)] + [(13, y) for y in range(3, 14)] + \
               [(x, 13) for x in range(12, 1, -1)] + [(2, y) for y in range(12, 2, -1)]
        for k in range(4):
            head = (t * len(ring) // n + k * len(ring) // 4) % len(ring)
            for j, c in enumerate(("8cf4e4", "2fb0a4", "1a6460")):
                put(img, *ring[(head - j) % len(ring)], c)
    img.paste((0, 0, 0, 0), (4, 4, 12, 12))
    return img


save(B + "tesseract", tess())
save(B + "tesseract_active", frames([tess(t) for t in range(32)]))

# illuminator and lamp
for name, c, hi in (("frame_illuminator", "55585c", "8c9094"), ("illuminator_frame", "4c5054", "9ca0a4")):
    img = Image.new("RGBA", (16, 16))
    frame(img, 0, 0, 16, 16, c)
    for i in range(1, 7):
        for x, y in ((7 - i, i), (8 + i, i), (7 - i, 15 - i), (8 + i, 15 - i)): put(img, x, y, hi if i % 3 == 0 else c)
    for x in (1, 13):
        for y in (1, 13): rect(img, x, y, 2, 2, c), put(img, x, y, hi)
    save(B + name, img)


def glow(t):
    from math import cos, pi, sin
    img = Image.new("RGBA", (16, 16))
    for y in range(16):
        for x in range(16):
            p = 2 * pi * t / 20
            v = sin(2 * pi * (x + y) / 16 + p) + sin(2 * pi * (x - 2 * y) / 16 - p) + cos(2 * pi * (2 * x + y) / 16 + p)
            put(img, x, y, ["c4c6c8", "d2d4d6", "e2e4e4", "f0f1f1", "ffffff"][max(0, min(4, int((v + 2.2) / .9)))])
    return img


save(B + "illuminator_effect", frames([glow(t) for t in range(20)]))
img = Image.new("RGBA", (16, 16), rgba("f4f4f0"))
frame(img, 0, 0, 16, 16, "c4c4bc"), frame(img, 1, 1, 14, 14, "dcdcd6"), rect(img, 4, 4, 8, 8, "fbfbf8"), rect(img, 6, 6, 4, 4, "ffffff")
save(B + "lamp_effect", img)

for name, a, b in (("hardened_glass", "a8c8f4", "eaf6ff"), ("hardened_glass_illuminated", "e0c060", "fff8c8")):
    img = Image.new("RGBA", (16, 16))
    frame(img, 0, 0, 16, 16, "303234")
    for x0, y0, n in ((2, 6, 5), (3, 9, 2), (8, 13, 5), (12, 12, 2)):
        for i in range(n): put(img, x0 + i, y0 - i, b if i == n // 2 else a)
    for p in ((1, 1), (14, 1), (1, 14), (14, 14)): put(img, *p, "5c6064")
    save(B + name, img)

finish(__file__)
