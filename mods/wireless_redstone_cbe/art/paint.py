import json
import math
import sys
from pathlib import Path

from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parent.parent
TEX = ROOT / "content" / "assets" / "wireless_redstone_cbe" / "textures"
BLOCK = TEX / "block"
ITEM = TEX / "item"
ENTITY = TEX / "entity"
GUI = TEX / "gui"
MAP = ROOT / "asset-map.json"
GUI_MAP = ROOT / "art" / "gui.json"
MOD = "wireless_redstone_cbe"
N4 = ((1, 0), (-1, 0), (0, 1), (0, -1))
CLEAR = (0, 0, 0, 0)


def rgb(c):
    return (c[0], c[1], c[2], 255)


def ramp(*cs):
    return [rgb(c) for c in cs]


OUT = rgb((26, 18, 36))
DARK = rgb((40, 40, 40))
HI = rgb((255, 255, 255))
LO = rgb((85, 85, 85))
PANEL = rgb((198, 198, 198))
SLOT = rgb((139, 139, 139))
FIELD = rgb((255, 255, 255))
WELL = rgb((30, 34, 32))
RED = rgb((226, 44, 44))
BLUE = rgb((52, 96, 226))
HUB = rgb((64, 64, 72))
YELLOW = rgb((255, 226, 60))
ORANGE = rgb((255, 150, 40))
ORANGE_HI = rgb((255, 226, 130))
AERIAL = rgb((70, 70, 80))
BUTTON = rgb((214, 214, 222))
BUTTON_ON = rgb((120, 255, 140))
BUTTON_GLOW = rgb((190, 255, 200))
INK = rgb((120, 86, 52))
GLOW_HI = (255, 255, 255)

OBS = ramp((118, 68, 168), (80, 40, 122), (50, 22, 82), (28, 10, 46))
BLAZE = ramp((255, 240, 128), (244, 196, 56), (196, 126, 26), (124, 66, 18))
RV = ramp((236, 110, 150), (190, 60, 110), (130, 28, 80), (78, 14, 52))
STONE = ramp((184, 184, 190), (142, 142, 150), (106, 106, 114), (72, 72, 80))
STONE_DK = ramp((130, 130, 138), (104, 104, 112), (78, 78, 86), (56, 56, 64))
STONE_DP = rgb((52, 52, 60))
IRON = ramp((226, 226, 232), (180, 180, 188), (130, 130, 140), (88, 88, 98))
PARCH = ramp((252, 240, 204), (234, 212, 160), (200, 170, 112), (152, 120, 76))
WHITE = ramp((255, 255, 255), (228, 228, 236), (186, 186, 198), (132, 132, 146))
RING = ramp((250, 250, 252), (216, 216, 224), (172, 172, 182), (122, 122, 134))
TRACE_RED = (rgb((214, 60, 50)), rgb((122, 26, 22)))
TRACE_VIO = (rgb((164, 86, 230)), rgb((84, 34, 134)))
LIT_RED = ramp((255, 80, 70), (190, 30, 30))
LIT_GREEN = ramp((110, 255, 130), (40, 170, 70))


def put(img, x, y, c):
    if 0 <= x < img.width and 0 <= y < img.height:
        img.putpixel((x, y), c)


def new(size=16):
    return Image.new("RGBA", (size, size), CLEAR)


def tone(cs, x, y, box):
    x0, y0, x1, y1 = box
    t = 0.5 * (x - x0) / max(1.0, x1 - x0) + 0.5 * (y - y0) / max(1.0, y1 - y0)
    return cs[min(len(cs) - 1, max(0, int(t * len(cs))))]


def bbox(cells):
    xs = [c[0] for c in cells]
    ys = [c[1] for c in cells]
    return (min(xs), min(ys), max(xs), max(ys))


def paint(img, cells, cs, outline=None):
    s = set(cells)
    box = bbox(list(s))
    for x, y in s:
        edge = outline is not None and any((x + dx, y + dy) not in s for dx, dy in N4)
        put(img, x, y, outline if edge else tone(cs, x, y, box))


def disk(cx, cy, r, inner=0.0):
    out = []
    for y in range(16):
        for x in range(16):
            d = (x + 0.5 - cx) ** 2 + (y + 0.5 - cy) ** 2
            if inner * inner <= d <= r * r:
                out.append((x, y))
    return out


def rows(spec):
    return [(x, y) for y, (a, b) in spec.items() for x in range(a, b + 1)]


def bevel(img, x, y, w, h, tl, br, fill):
    for j in range(y, y + h):
        for i in range(x, x + w):
            put(img, i, j, fill)
    for i in range(x, x + w):
        put(img, i, y, tl)
        put(img, i, y + h - 1, br)
    for j in range(y, y + h):
        put(img, x, j, tl)
        put(img, x + w - 1, j, br)


def pearl(img, cx, cy, r, cs=RV, glint=True, outline=OUT):
    cells = disk(cx, cy, r)
    paint(img, cells, cs, outline)
    if glint:
        put(img, int(cx) - 2, int(cy) - 3, ORANGE)
        put(img, int(cx) - 3, int(cy) - 2, ORANGE)
        put(img, int(cx) - 2, int(cy) - 2, ORANGE_HI)


def obsidian_stick():
    img = new()
    for x in range(2, 14):
        for y in range(1, 14):
            s = x + y
            if 14 <= s <= 17:
                put(img, x, y, OBS[s - 14])
    return img


def stone_bowl():
    img = new()
    spec = {5: (2, 13), 6: (3, 12), 7: (2, 13), 8: (3, 12), 9: (3, 12), 10: (4, 11), 11: (5, 10), 12: (6, 9), 13: (6, 9)}
    paint(img, rows(spec), STONE)
    for y in (5, 6):
        for x in range(4, 12):
            put(img, x, y, STONE_DP)
    return img


def rether_pearl():
    img = new()
    pearl(img, 8, 8, 5.5)
    return img


def transceiver(cs):
    img = new()
    for y in range(8, 15):
        put(img, 7, y, cs[0])
        put(img, 8, y, cs[2])
    pearl(img, 8, 4, 3)
    return img


def dish(cs):
    img = new()
    spec = {8: (2, 13), 9: (3, 12), 10: (4, 11), 11: (5, 10), 12: (6, 9), 13: (7, 8)}
    paint(img, rows(spec), cs)
    for x in range(4, 12):
        put(img, x, 9, cs[3])
    for y in range(2, 8):
        put(img, 7, y, cs[1])
        put(img, 8, y, cs[2])
    return img


def ring(cs):
    img = new()
    paint(img, disk(8, 8, 7.2, 5.0), cs)
    return img


def needle(i):
    big = Image.new("RGBA", (64, 64), CLEAR)
    d = ImageDraw.Draw(big)
    a = math.radians(i * 360.0 / 32)
    dx, dy = math.sin(a), -math.cos(a)
    px, py = -dy, dx
    c = 32.0
    d.polygon([(c + px * 4, c + py * 4), (c + dx * 28, c + dy * 28), (c - px * 4, c - py * 4)], fill=RED)
    d.polygon([(c + px * 4, c + py * 4), (c - dx * 28, c - dy * 28), (c - px * 4, c - py * 4)], fill=BLUE)
    d.ellipse((c - 5, c - 5, c + 5, c + 5), fill=HUB)
    return big.resize((16, 16), Image.NEAREST)


def triangulator():
    img = ring(IRON)
    img.alpha_composite(needle(0))
    return img


def remote(button, glow=False):
    img = new()
    paint(img, [(x, y) for y in range(7, 14) for x in range(4, 12)], STONE, OUT)
    put(img, 6, 8, button)
    put(img, 7, 8, button)
    if glow:
        put(img, 5, 8, BUTTON_GLOW)
        put(img, 8, 8, BUTTON_GLOW)
    for x, y in ((11, 6), (12, 5), (12, 4), (13, 3), (13, 2), (14, 1)):
        put(img, x, y, AERIAL)
    return img


def remote_tint():
    img = new()
    for y in (11, 12):
        for x in range(4, 12):
            put(img, x, y, HI)
    return img


def sniffer(lit):
    img = new()
    paint(img, [(x, y) for y in range(8, 14) for x in range(3, 13)], STONE, OUT)
    paint(img, rows({4: (4, 11), 5: (5, 10), 6: (6, 9)}), IRON, OUT)
    put(img, 7, 7, IRON[2])
    put(img, 8, 7, IRON[2])
    for y in range(9, 12):
        for x in range(5, 11):
            put(img, x, y, WELL)
    for x, y in ((5, 9), (7, 9), (9, 9), (6, 10), (8, 10), (10, 10), (5, 11), (9, 11)):
        put(img, x, y, lit[(x + y) % 2])
    return img


def wireless_map():
    img = new()
    corners = {(2, 2), (13, 2), (2, 13), (13, 13)}
    cells = [(x, y) for x in range(2, 14) for y in range(2, 14) if (x, y) not in corners]
    paint(img, cells, PARCH, INK)
    for x, y in ((7, 4), (8, 4), (7, 5), (8, 5)):
        put(img, x, y, RED)
    for x in range(4, 12):
        put(img, x, 10 + (1 if (x // 2) % 2 else 0), INK)
    return img


def tracker():
    img = new()
    cross = [(x, y) for x in (7, 8) for y in range(3, 13)] + [(x, y) for y in (7, 8) for x in range(3, 13)]
    paint(img, cross, OBS)
    pearl(img, 8, 8, 2.6, WHITE, glint=False, outline=STONE[3])
    return img


def rep():
    img = new()
    pearl(img, 8, 8, 5, RV, glint=False)
    for x, y in ((1, 2), (14, 3), (2, 13), (13, 12), (7, 0), (15, 8)):
        put(img, x, y, YELLOW)
    return img


def plate_top(trace):
    img = new()
    for y in range(16):
        for x in range(16):
            put(img, x, y, tone(STONE, x, y, (0, 0, 15, 15)))
    path = [(x, 4) for x in range(2, 8)] + [(7, y) for y in range(4, 12)] + [(x, 11) for x in range(7, 14)]
    for x, y in path:
        put(img, x, y, trace[0])
    for x, y in path:
        if (x, y + 1) not in path:
            put(img, x, y + 1, trace[1])
    for x, y in ((2, 4), (13, 11)):
        put(img, x, y, trace[0])
        put(img, x + 1, y, trace[1])
    return img


def plate_side():
    img = new()
    for y in range(16):
        for x in range(16):
            put(img, x, y, tone(STONE, x, y, (0, 0, 15, 15)))
    for x in range(16):
        put(img, x, 8, TRACE_RED[1])
    return img


def plate_bottom():
    img = new()
    for y in range(16):
        for x in range(16):
            put(img, x, y, tone(STONE_DK, x, y, (0, 0, 15, 15)))
    for i in range(16):
        put(img, 7, i, rgb((40, 40, 46)))
        put(img, i, 7, rgb((40, 40, 46)))
    return img


def post():
    img = new()
    for y in range(16):
        for x in range(16):
            put(img, x, y, IRON[min(3, x // 4)])
    return img


def block_dish():
    img = new()
    paint(img, disk(8, 8, 7.6), IRON, OUT)
    paint(img, disk(8, 8, 4.5), STONE_DK)
    return img


def pearl_entity():
    img = new()
    pearl(img, 8, 8, 6.5, WHITE, glint=False, outline=STONE[1])
    return img


def bolt():
    img = new()
    for y in range(16):
        for x in range(16):
            d = math.hypot(x + 0.5 - 8, y + 0.5 - 8)
            a = max(0.0, 1.0 - d / 8.0)
            img.putpixel((x, y), (255, 255, 255, int(255 * a * a)))
    return img


SMALL = (176, 166, (88, 83), [
    ("close", "raised", 69, -77, 14, 15),
    ("inc1", "raised", 13, -50, 20, 20),
    ("dec1", "raised", -33, -50, 20, 20),
    ("inc10", "raised", 35, -50, 20, 20),
    ("dec10", "raised", -55, -50, 20, 20),
    ("inc100", "raised", 57, -50, 26, 20),
    ("dec100", "raised", -83, -50, 26, 20),
    ("inc1000", "raised", 39, -28, 32, 20),
    ("dec1000", "raised", -70, -28, 32, 20),
    ("advanced", "raised", -27, -15, 54, 16),
])

LARGE = (237, 190, (118, 106), [
    ("close", "raised", 100, -101, 14, 15),
    ("inc1", "raised", 17, -85, 20, 20),
    ("dec1", "raised", -37, -85, 20, 20),
    ("inc10", "raised", 40, -85, 20, 20),
    ("dec10", "raised", -60, -85, 20, 20),
    ("inc100", "raised", 62, -85, 26, 20),
    ("dec100", "raised", -89, -85, 26, 20),
    ("inc1000", "raised", 56, -63, 32, 20),
    ("dec1000", "raised", -89, -63, 32, 20),
    ("simple", "raised", 63, 62, 50, 16),
    ("set", "raised", 25, -60, 26, 20),
    ("set_name", "raised", 53, -22, 50, 20),
    ("phase_shift", "raised", 53, 35, 61, 20),
    ("prev_colour", "raised", 64, 17, 12, 12),
    ("next_colour", "raised", 90, 17, 12, 12),
    ("freq_field", "field", -20, -59, 40, 18),
    ("name_field", "field", -100, -20, 150, 16),
    ("name_list", "list", -100, -1, 150, 54),
    ("dye_slot", "slot", 75, 15, 18, 18),
])

SNIFFER = (256, 200, (0, 0), [
    ("grid", "well", 8, 24, 240, 150),
    ("prev", "raised", 38, 175, 50, 20),
    ("next", "raised", 168, 175, 50, 20),
])


def draw_control(img, kind, x, y, w, h):
    if kind in ("raised", "close"):
        bevel(img, x, y, w, h, DARK, DARK, PANEL)
        bevel(img, x + 1, y + 1, w - 2, h - 2, HI, LO, PANEL)
    elif kind in ("field", "list"):
        bevel(img, x, y, w, h, DARK, HI, FIELD)
    elif kind == "slot":
        bevel(img, x, y, w, h, LO, HI, SLOT)
    elif kind == "well":
        bevel(img, x, y, w, h, LO, HI, WELL)


def screen(w, h, centre, controls, rounded=True):
    img = Image.new("RGBA", (256, 256), CLEAR)
    bevel(img, 0, 0, w, h, DARK, DARK, PANEL)
    bevel(img, 1, 1, w - 2, h - 2, HI, LO, PANEL)
    if rounded:
        for x, y in ((0, 0), (w - 1, 0), (0, h - 1), (w - 1, h - 1)):
            put(img, x, y, CLEAR)
    cx, cy = centre
    for name, kind, ox, oy, cw, ch in controls:
        draw_control(img, kind, cx + ox, cy + oy, cw, ch)
    return img


def build():
    pics = [
        (BLOCK, "wireless_plate", plate_top(TRACE_RED)),
        (BLOCK, "jammer_plate", plate_top(TRACE_VIO)),
        (BLOCK, "plate_side", plate_side()),
        (BLOCK, "plate_bottom", plate_bottom()),
        (BLOCK, "post", post()),
        (BLOCK, "dish", block_dish()),
        (ENTITY, "pearl", pearl_entity()),
        (ENTITY, "bolt", bolt()),
        (ITEM, "obsidian_stick", obsidian_stick()),
        (ITEM, "stone_bowl", stone_bowl()),
        (ITEM, "rether_pearl", rether_pearl()),
        (ITEM, "wireless_transceiver", transceiver(OBS)),
        (ITEM, "blaze_transceiver", transceiver(BLAZE)),
        (ITEM, "receiver_dish", dish(IRON)),
        (ITEM, "blaze_receiver_dish", dish(BLAZE)),
        (ITEM, "triangulator", triangulator()),
        (ITEM, "triangulator_ring", ring(RING)),
    ]
    pics += [(ITEM, f"triangulator_needle_{i:02d}", needle(i)) for i in range(32)]
    pics += [
        (ITEM, "remote", remote(BUTTON)),
        (ITEM, "remote_on", remote(BUTTON_ON, glow=True)),
        (ITEM, "remote_tint", remote_tint()),
        (ITEM, "sniffer", sniffer(LIT_RED)),
        (ITEM, "private_sniffer", sniffer(LIT_GREEN)),
        (ITEM, "wireless_map", wireless_map()),
        (ITEM, "tracker", tracker()),
        (ITEM, "rep", rep()),
        (GUI, "frequency_small", screen(SMALL[0], SMALL[1], SMALL[2], SMALL[3])),
        (GUI, "frequency_large", screen(LARGE[0], LARGE[1], LARGE[2], LARGE[3])),
        (GUI, "sniffer", screen(SNIFFER[0], SNIFFER[1], SNIFFER[2], SNIFFER[3], rounded=False)),
    ]
    return pics


def gui_entries():
    out = []
    for name, (w, h, centre, controls) in (("frequency_small", SMALL), ("frequency_large", LARGE)):
        out.append({
            "out": f"content/assets/{MOD}/textures/gui/{name}.png",
            "panel": [w, h],
            "centre": list(centre),
            "controls": [{"name": n, "kind": k, "x": centre[0] + ox, "y": centre[1] + oy, "w": cw, "h": ch}
                         for n, k, ox, oy, cw, ch in controls],
        })
    out.append({
        "out": f"content/assets/{MOD}/textures/gui/sniffer.png",
        "panel": [SNIFFER[0], SNIFFER[1]],
        "centre": [0, 0],
        "controls": [{"name": n, "kind": k, "x": ox, "y": oy, "w": cw, "h": ch}
                     for n, k, ox, oy, cw, ch in SNIFFER[3]],
    })
    return out


def sheet(pics, out):
    small = [(f, n, t) for f, n, t in pics if t.size[0] == 16]
    big = [(f, n, t) for f, n, t in pics if t.size[0] != 16]
    cols = 10
    cell = 136
    gui_cell = 520
    grid_rows = math.ceil(len(small) / cols)
    width = max(cols * cell, len(big) * gui_cell) + 8
    base_y = grid_rows * cell + 16
    img = Image.new("RGBA", (width, base_y + gui_cell + 8), (48, 48, 52, 255))
    for i, (_, _, t) in enumerate(small):
        s = t.resize((128, 128), Image.NEAREST)
        img.alpha_composite(s, (8 + (i % cols) * cell, 8 + (i // cols) * cell))
    for i, (_, _, t) in enumerate(big):
        s = t.resize((512, 512), Image.NEAREST)
        img.alpha_composite(s, (8 + i * gui_cell, base_y))
    out.parent.mkdir(parents=True, exist_ok=True)
    img.save(out)


def main(argv):
    pics = build()
    for folder in (BLOCK, ITEM, ENTITY, GUI):
        folder.mkdir(parents=True, exist_ok=True)
    generated = []
    for folder, name, img in pics:
        img.save(folder / f"{name}.png")
        generated.append({
            "out": (folder / f"{name}.png").relative_to(ROOT).as_posix(),
            "for": f"{MOD}:{'' if folder in (BLOCK, ITEM) else folder.name + '/'}{name}",
            "origin": "generated",
            "src": "art/paint.py",
        })
    asset_map = {
        "mod": MOD,
        "credits": "Original from-scratch art for Rekkit Wireless Redstone CBE",
        "resolution": 16,
        "source_archives": [],
        "vanilla_ok": [],
        "slices": [],
        "copies": [],
        "generated": generated,
    }
    MAP.write_text(json.dumps(asset_map, indent=2) + "\n", encoding="utf-8")
    GUI_MAP.write_text(json.dumps({"screens": gui_entries()}, indent=2) + "\n", encoding="utf-8")
    if len(argv) == 2 and argv[0] == "--sheet":
        sheet(pics, Path(argv[1]))
    print(len(pics))


if __name__ == "__main__":
    main(sys.argv[1:])
