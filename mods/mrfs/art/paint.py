import sys
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parent.parent
REPO = ROOT.parent.parent
TEX = ROOT / "content" / "assets" / "mrfs" / "textures"
BLOCK = TEX / "block"
ITEM = TEX / "item"
CHECK = REPO / "target" / "fleet" / "scratch" / "mrfs-art-check.png"

CLEAR = (0, 0, 0, 0)
HULL = (58, 66, 80)
HULL_LIGHT = (92, 102, 118)
HULL_DARK = (34, 40, 50)
EDGE = (22, 26, 34)
BOLT = (150, 160, 176)
SCREEN = (20, 26, 34)
GLOW = (20, 84, 96)
CYAN = (40, 220, 240)
CYAN_DIM = (30, 128, 146)
CYAN_LIT = (180, 252, 255)
METAL = (150, 156, 168)
CHIP = (34, 52, 60)
CHIP_EDGE = (70, 96, 106)
PIN = (176, 184, 192)

FIELDS = {
    "force_field_default": (60, 230, 255),
    "force_field_zapper": (255, 60, 60),
    "force_field_area": (80, 255, 90),
    "force_field_containment": (255, 220, 60),
}

BLOCK_GLYPH = {
    "capacitor": ["###..###", "#......#", "#.####.#", "#.####.#", "#.####.#", "#.####.#", "#......#", "########"],
    "extractor": ["...##...", "...##...", "...##...", ".######.", "..####..", "...##...", "########", "........"],
    "converter": ["....###.", "...##...", "..##....", ".######.", "....##..", "...##...", "..##....", ".##....."],
    "projector": ["...##...", "..####..", ".######.", "########", ".######.", "..####..", "...##...", "........"],
    "security_station": [".######.", "########", "########", "########", ".######.", "..####..", "...##...", "........"],
    "security_storage": ["........", "########", "#......#", "########", "#......#", "#...##.#", "#......#", "########"],
    "defence_station": ["..####..", ".#....#.", "#..##..#", "#.#..#.#", "#.#..#.#", "#..##..#", ".#....#.", "..####.."],
    "reactor_cooler": ["..####..", ".#....#.", "#.####.#", "#.#..#.#", "#.#..#.#", "#.####.#", ".#....#.", "..####.."],
    "reactor_monitor": ["########", "#......#", "#.#..#.#", "#.####.#", "#.#..#.#", "#......#", "########", "........"],
    "reactor_monitor_client": ["########", "#......#", "#.####.#", "#.#..#.#", "#.####.#", "#......#", "########", "........"],
    "reactor_field": ["#.#..#.#", ".#.##.#.", "#.####.#", ".######.", "#.####.#", ".#.##.#.", "#.#..#.#", "........"],
    "reactor_connector": ["........", "..####..", ".######.", "########", "########", ".######.", "..####..", "........"],
    "control_system": ["........", ".##..##.", ".##..##.", "........", ".##..##.", ".##..##.", "........", "........"],
}

BOLT_G = ["...##.", "..##..", ".####.", "..##..", ".##...", "##...."]
LOCK = ["..##..", ".#..#.", "######", "##..##", "##..##", "######"]
PERSON = ["..##..", ".####.", "..##..", "######", "#.##.#", "#.##.#"]
KEY = ["......", "#####.", "#...#.", "#####.", "..#...", "..#..."]
LINK = ["#....#", "##..##", "..##..", "..##..", "##..##", "#....#"]
INF = ["......", ".##.##", "#.##.#", "#.##.#", ".##.##", "......"]
BATT = ["......", ".####.", "#.##.#", "#.##.#", "######", "......"]

CARDS = [
    ("blank_card", METAL, None),
    ("power_link_card", (230, 200, 60), BOLT_G),
    ("security_link_card", (220, 70, 70), LOCK),
    ("personal_id_card", (70, 120, 230), PERSON),
    ("access_card", (80, 210, 110), KEY),
    ("data_link_card", (60, 220, 230), LINK),
    ("infinite_power_card", (170, 90, 230), INF),
    ("power_card", (255, 170, 40), BATT),
]

WALL = ["......", "......", "######", "######", "......", "......"]
DIAG = ["#.....", "##....", ".##...", "..##..", "...##.", "....##"]
DEFL = ["...###", "..##.#", ".##..#", "##...#", "#....#", "#####."]
TUBE = ["......", "######", "......", "......", "######", "......"]
CUBE = ["######", "#....#", "#.##.#", "#.##.#", "#....#", "######"]
SPHERE = [".####.", "##..##", "#....#", "#....#", "##..##", ".####."]
CONT = ["######", "##..##", "#.##.#", "#.##.#", "##..##", "######"]
ADV = ["######", "#...##", "#..#.#", "#.#..#", "##...#", "######"]
ZAP = ["...##.", "..##..", ".##...", "######", "...##.", "..##.."]
SPONGE = ["#.#.#.", ".#.#.#", "#.#.#.", ".#.#.#", "#.#.#.", ".#.#.#"]
DOME = [".####.", "#....#", "#....#", "######", "######", "######"]
BREAK = ["##....", "##....", "..##..", "..##..", "....##", "....##"]
TARGET = [".####.", "#....#", "#.##.#", "#.##.#", "#....#", ".####."]
FACE = ["######", "#.##.#", "######", "#....#", "#.##.#", "######"]
JAM = ["#....#", ".#..#.", "..##..", "..##..", ".#..#.", "#....#"]
CAMO = ["##..##", "##..##", "..##..", "..##..", "##..##", "##..##"]
FUSE = ["#....#", ".#..#.", "..##..", "..##..", "..##..", "..##.."]
DIST = ["......", "#....#", "######", "#....#", "......", "......"]
STR = ["....##", "....##", "..####", "..####", "######", "######"]
FOCUS = ["#.##.#", "......", "##..##", "......", "#.##.#", "......"]
BATT = ["..##..", "######", "#....#", "#.##.#", "#....#", "######"]
RANGE = ["..####", ".#....", "#.....", "#.....", ".#....", "..####"]
BOOST = ["..##..", ".####.", "######", "..##..", "..##..", "..##.."]

CHIPS = [
    ("module_wall", WALL), ("module_diagonal_wall", DIAG), ("module_deflector", DEFL),
    ("module_tube", TUBE), ("module_cube", CUBE), ("module_sphere", SPHERE),
    ("module_containment", CONT), ("module_advanced_cube", ADV),
    ("option_zapper", ZAP), ("option_sponge", SPONGE), ("option_dome", DOME),
    ("option_breaker", BREAK), ("option_defence_station", TARGET), ("option_mob_defence", FACE),
    ("option_jammer", JAM), ("option_camouflage", CAMO), ("option_fusion", FUSE),
    ("modulator_distance", DIST), ("modulator_strength", STR), ("focus_matrix", FOCUS),
    ("capacitor_upgrade_capacity", BATT), ("capacitor_upgrade_range", RANGE),
    ("extractor_upgrade_booster", BOOST),
]

HALF = [1, 2, 3, 4, 4, 4, 4, 4, 4, 4, 4, 3, 2, 1]


def rnd(x, y, s):
    v = ((x * 73856093) ^ (y * 19349663) ^ (s * 83492791)) & 0xFFFFFFFF
    v = ((v ^ (v >> 13)) * 1274126177) & 0xFFFFFFFF
    return (v >> 16) & 255


def rgba(c, a=255):
    return (c[0], c[1], c[2], a)


def shade(c, n):
    return tuple(max(0, min(255, k + n)) for k in c)


def new(fill=CLEAR):
    return Image.new("RGBA", (16, 16), fill)


def stamp(img, glyph, x0, y0, col):
    px = img.load()
    for j, row in enumerate(glyph):
        for i, ch in enumerate(row):
            if ch == "#":
                px[x0 + i, y0 + j] = rgba(col)


def disc(img, cx, cy, r, col, a=255):
    px = img.load()
    for y in range(16):
        for x in range(16):
            if (x - cx) ** 2 + (y - cy) ** 2 <= r * r:
                px[x, y] = rgba(col, a)


def brush(img, x0, y0, x1, y1, w, col):
    px = img.load()
    steps = max(abs(x1 - x0), abs(y1 - y0)) * 2 + 1
    for s in range(steps + 1):
        t = s / steps
        x = round(x0 + (x1 - x0) * t)
        y = round(y0 + (y1 - y0) * t)
        for dy in range(w):
            for dx in range(w):
                xx, yy = x + dx - w // 2, y + dy - w // 2
                if 0 <= xx < 16 and 0 <= yy < 16:
                    px[xx, yy] = rgba(col)


def hull(seed):
    img = new(rgba(HULL))
    px = img.load()
    for y in range(16):
        for x in range(16):
            c = shade(HULL, rnd(x, y, seed) % 7 - 3)
            if x in (0, 15) or y in (0, 15):
                c = EDGE
            elif x in (1, 14) or y in (1, 14):
                c = HULL_LIGHT
            elif x in (2, 13) or y in (2, 13):
                c = HULL_DARK
            px[x, y] = rgba(c)
    for x, y in ((4, 4), (11, 4), (4, 11), (11, 11)):
        px[x, y] = rgba(BOLT)
    return img


def front(name, active):
    img = hull(sum(map(ord, name)))
    px = img.load()
    for y in range(3, 13):
        for x in range(3, 13):
            ring = x in (3, 12) or y in (3, 12)
            if ring:
                px[x, y] = rgba(CYAN if active else EDGE)
            else:
                px[x, y] = rgba(GLOW if active else SCREEN)
    stamp(img, BLOCK_GLYPH[name], 4, 4, CYAN_LIT if active else CYAN_DIM)
    return img


def side(seed, active):
    img = hull(seed)
    px = img.load()
    for y in (5, 7, 9, 11):
        for x in range(4, 12):
            px[x, y] = rgba(CYAN if active else HULL_DARK)
    return img


def top(seed, active):
    img = hull(seed)
    px = img.load()
    for y in range(5, 11):
        for x in range(5, 11):
            if (x + y) % 2 == 0:
                px[x, y] = rgba(HULL_DARK)
    for x, y in ((7, 7), (8, 7), (7, 8), (8, 8)):
        px[x, y] = rgba(CYAN if active else (84, 92, 104))
    return img


def bottom(seed):
    img = hull(seed)
    px = img.load()
    for y in (6, 10):
        for x in range(3, 13):
            px[x, y] = rgba(HULL_DARK)
    return img


def ore():
    img = new()
    px = img.load()
    for y in range(16):
        for x in range(16):
            c = shade((112, 114, 120), rnd(x, y, 40) % 25 - 12)
            if rnd(x, y, 41) < 36:
                c = shade((70, 74, 82), rnd(x, y, 42) % 9 - 4)
            px[x, y] = rgba(c)
    for cx, cy, h in ((4, 10, 4), (11, 5, 3), (10, 12, 2)):
        for dy in range(-h, h + 1):
            half = (h - abs(dy)) // 2
            for dx in range(-half, half + 1):
                x, y = cx + dx, cy + dy
                if 0 <= x < 16 and 0 <= y < 16:
                    px[x, y] = rgba(CYAN_LIT if dy < 0 and dx == 0 else CYAN)
    return img


def field(col):
    img = new()
    px = img.load()
    line = tuple(min(255, k + 90) for k in col)
    for y in range(16):
        for x in range(16):
            horizontal = y % 8 == 0
            vertical = y % 8 != 0 and (x - 4 * (y // 8)) % 8 == 0
            if horizontal or vertical:
                px[x, y] = rgba(line, 140)
            elif (x + y) % 8 == 4:
                px[x, y] = rgba(col, 120)
            else:
                px[x, y] = rgba(col, 90)
    return img


def crystal(level, col):
    img = new()
    px = img.load()
    threshold = 14 - round(13 * level / 5)
    for i, h in enumerate(HALF):
        y = i + 1
        for x in range(8 - h, 9 + h):
            if x in (8 - h, 8 + h) or y in (1, 14):
                px[x, y] = rgba((40, 96, 100))
            elif y >= threshold:
                px[x, y] = rgba(col)
            else:
                px[x, y] = rgba((30, 50, 56))
    return img


def cell():
    img = new()
    px = img.load()
    for y in range(2, 14):
        for x in range(2, 14):
            px[x, y] = rgba(METAL if x in (2, 13) or y in (2, 13) else (112, 118, 128))
    disc(img, 8, 8, 3, (110, 255, 170))
    px[7, 6] = rgba((230, 255, 240))
    return img


def card(stripe, glyph):
    img = new()
    px = img.load()
    for y in range(1, 15):
        for x in range(3, 13):
            edge = x in (3, 12) or y in (1, 14)
            px[x, y] = rgba((50, 56, 66) if edge else (222, 226, 234))
    for x in range(4, 12):
        px[x, 2] = rgba(stripe)
    if glyph:
        stamp(img, glyph, 5, 6, (30, 150, 178))
    return img


def chip(glyph):
    img = new()
    px = img.load()
    for y in range(2, 14):
        for x in range(2, 14):
            px[x, y] = rgba(CHIP_EDGE if x in (2, 13) or y in (2, 13) else CHIP)
    for y in (4, 7, 10):
        for x in (0, 1, 14, 15):
            px[x, y] = rgba(PIN)
    stamp(img, glyph, 5, 5, CYAN)
    return img


def crystal_item():
    return crystal(5, (120, 255, 160))


def wrench():
    img = new()
    brush(img, 4, 12, 10, 6, 2, METAL)
    disc(img, 11, 4, 3, METAL)
    disc(img, 12, 2, 1, (0, 0, 0), 0)
    brush(img, 4, 12, 3, 13, 2, CYAN)
    return img


def multitool():
    img = new()
    brush(img, 3, 13, 13, 3, 2, METAL)
    brush(img, 3, 3, 13, 13, 2, METAL)
    disc(img, 8, 8, 3, HULL)
    disc(img, 8, 8, 1, CYAN)
    return img


def switch():
    img = new()
    px = img.load()
    for y in range(10, 14):
        for x in range(3, 13):
            px[x, y] = rgba((120, 126, 138))
    brush(img, 8, 10, 5, 3, 1, (170, 176, 186))
    disc(img, 5, 3, 2, CYAN)
    return img


def id_writer():
    img = new()
    px = img.load()
    for y in range(2, 14):
        for x in range(2, 11):
            px[x, y] = rgba((70, 78, 90) if x in (2, 10) or y in (2, 13) else (50, 58, 68))
    for y in range(4, 10):
        for x in range(4, 9):
            px[x, y] = rgba(CYAN_DIM)
    brush(img, 14, 1, 9, 9, 2, (200, 206, 216))
    return img


def transporter():
    img = new()
    px = img.load()
    for y in range(8, 14):
        for x in range(3, 13):
            px[x, y] = rgba(HULL_LIGHT if x in (3, 12) or y in (8, 13) else HULL)
    stamp(img, BOOST, 5, 1, CYAN)
    return img


def debugger():
    img = new()
    brush(img, 10, 10, 14, 14, 2, METAL)
    disc(img, 7, 7, 5, METAL)
    disc(img, 7, 7, 3, (120, 230, 240))
    return img


def manual():
    img = new()
    px = img.load()
    for y in range(2, 14):
        for x in range(3, 13):
            px[x, y] = rgba((46, 70, 96))
    for y in range(3, 13):
        for x in range(5, 12):
            px[x, y] = rgba((230, 226, 210))
        px[4, y] = rgba(CYAN)
    return img


def items():
    out = [("forcicium", crystal_item()), ("forcicium_cell", cell())]
    for level in range(6):
        out.append((f"force_power_crystal_{level}", crystal(level, (60, 230, 255))))
    for name, stripe, glyph in CARDS:
        out.append((name, card(stripe, glyph)))
    for name, glyph in CHIPS:
        out.append((name, chip(glyph)))
    out += [
        ("tool_wrench", wrench()),
        ("tool_multitool", multitool()),
        ("tool_switch", switch()),
        ("tool_id_writer", id_writer()),
        ("tool_field_transporter", transporter()),
        ("tool_debugger", debugger()),
        ("manual", manual()),
    ]
    return out


def blocks():
    out = []
    for name in BLOCK_GLYPH:
        seed = sum(map(ord, name))
        out += [
            (f"{name}_front", front(name, False)),
            (f"{name}_front_active", front(name, True)),
            (f"{name}_side", side(seed, False)),
            (f"{name}_side_active", side(seed, True)),
            (f"{name}_top", top(seed, False)),
            (f"{name}_bottom", bottom(seed)),
        ]
    out.append(("monazite_ore", ore()))
    return out


def sheet(cells, fields):
    cols, size = 8, 96
    rows = (len(cells) + cols - 1) // cols
    width = max(cols * size, 4 * 288)
    out = Image.new("RGBA", (width, rows * size + 288), (24, 24, 28, 255))
    for i, img in enumerate(cells):
        big = img.resize((size, size), Image.NEAREST)
        out.alpha_composite(big, ((i % cols) * size, (i // cols) * size))
    for i, img in enumerate(fields):
        tile = Image.new("RGBA", (48, 48), CLEAR)
        for j in range(3):
            for k in range(3):
                tile.alpha_composite(img, (16 * k, 16 * j))
        out.alpha_composite(tile.resize((288, 288), Image.NEAREST), (i * 288, rows * size))
    CHECK.parent.mkdir(parents=True, exist_ok=True)
    out.save(CHECK)


def main():
    BLOCK.mkdir(parents=True, exist_ok=True)
    ITEM.mkdir(parents=True, exist_ok=True)
    block_list = blocks()
    field_list = [(name, field(col)) for name, col in FIELDS.items()]
    item_list = items()
    for name, img in block_list + field_list:
        img.save(BLOCK / f"{name}.png")
    for name, img in item_list:
        img.save(ITEM / f"{name}.png")
    sheet([img for _, img in block_list + item_list], [img for _, img in field_list])
    print(len(block_list) + len(field_list), "block textures,", len(item_list), "item textures")
    return 0


if __name__ == "__main__":
    sys.exit(main())
