import random
import zlib
from pathlib import Path

from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parents[1] / "content/assets/tconstruct/textures"
SHEET = Path(__file__).resolve().parents[3] / "tmp/qa/tcon_machines.png"

STONE = (112, 110, 108)
SEARED = (98, 92, 90)
IRON = (124, 128, 136)
DARK_IRON = (78, 80, 88)
WOOD = (150, 104, 62)
WOOD_DARK = (116, 78, 44)
BRICK = (150, 84, 66)
MORTAR = (72, 66, 62)
NETHER = (96, 34, 36)
NETHER_MORTAR = (44, 18, 20)
FIRE = (255, 146, 30)
GLOW = (255, 214, 92)
HOLE = (34, 26, 26)
GLASS = (206, 232, 242)

PANEL = (66, 70, 80)
INNER = (96, 100, 112)
TITLE = (46, 48, 58)
SLOT = (44, 46, 54)
SLOT_EDGE = (24, 24, 30)
RESULT = (150, 118, 52)


def rng(name):
    return random.Random(zlib.crc32(name.encode()))


def rgba(color, alpha=255):
    return tuple(color)[:3] + (alpha,) if len(color) == 3 else tuple(color)


def noisy(base, spread, name, alpha=255):
    r = rng(name)
    img = Image.new("RGBA", (16, 16))
    px = img.load()
    for y in range(16):
        for x in range(16):
            k = r.randint(-spread, spread)
            px[x, y] = tuple(max(0, min(255, v + k)) for v in base[:3]) + (alpha,)
    return img


def paint(img, x0, y0, x1, y1, color):
    ImageDraw.Draw(img).rectangle([x0, y0, x1, y1], fill=rgba(color))


def line(img, a, b, color):
    ImageDraw.Draw(img).line([a, b], fill=rgba(color))


def brick(name, base, mortar, spread=8):
    img = noisy(base, spread, name)
    for row in range(4):
        y = row * 4
        line(img, (0, y), (15, y), mortar)
        offset = 0 if row % 2 == 0 else 4
        for x in (offset % 16, (offset + 8) % 16):
            line(img, (x, y), (x, y + 3), mortar)
    return img


def wood(name, base, spread=6):
    img = noisy(base, spread, name)
    for y in (3, 7, 11, 15):
        line(img, (0, y), (15, y), WOOD_DARK)
    return img


def glass(name, base, alpha):
    return noisy(base, 6, name, alpha)


def save(name, img):
    (ROOT / "block").mkdir(parents=True, exist_ok=True)
    img.save(ROOT / "block" / f"{name}.png")
    return img


def block_pictures():
    out = []
    out.append(save("smeltery_brick_smeltery", brick("smb", BRICK, MORTAR)))
    out.append(save("smeltery_brick_nether", brick("smn", NETHER, NETHER_MORTAR)))

    side = brick("sc_side", BRICK, MORTAR)
    paint(side, 0, 0, 15, 0, IRON)
    paint(side, 0, 15, 15, 15, IRON)
    out.append(save("smeltery_controller_side", side))

    lit = brick("sc_front", BRICK, MORTAR)
    paint(lit, 4, 6, 11, 12, (60, 30, 20))
    paint(lit, 6, 8, 9, 10, GLOW)
    out.append(save("smeltery_controller_front_active", lit))

    unlit = brick("sc_front", BRICK, MORTAR)
    paint(unlit, 4, 6, 11, 12, HOLE)
    paint(unlit, 6, 8, 9, 10, (150, 60, 20))
    out.append(save("smeltery_controller_front", unlit))

    drain_front = brick("sd_front", BRICK, MORTAR)
    paint(drain_front, 6, 6, 9, 9, IRON)
    paint(drain_front, 7, 7, 8, 8, HOLE)
    out.append(save("smeltery_drain_front", drain_front))
    drain_side = brick("sd_side", BRICK, MORTAR)
    paint(drain_side, 0, 7, 15, 8, IRON)
    out.append(save("smeltery_drain_side", drain_side))

    frame = noisy(DARK_IRON, 6, "lt_frame")
    for x, y in ((1, 1), (14, 1), (1, 14), (14, 14)):
        paint(frame, x, y, x, y, (150, 154, 162))
    out.append(save("lavatank_frame", frame))
    out.append(save("lavatank_top", noisy(DARK_IRON, 6, "lt_top")))

    lava = glass("lt_glass", (232, 128, 60), 110)
    paint(lava, 0, 11, 15, 15, (255, 120, 30, 220))
    out.append(save("lavatank_glass", lava))

    gauge = glass("gt_glass", GLASS, 100)
    paint(gauge, 0, 11, 15, 15, (255, 120, 30, 220))
    for y in (3, 6, 9):
        paint(gauge, 2, y, 4, y, (255, 255, 255, 255))
    out.append(save("gauge_glass", gauge))

    window = glass("wt_glass", (176, 200, 216), 84)
    paint(window, 7, 0, 8, 15, (70, 72, 78, 255))
    paint(window, 0, 7, 15, 8, (70, 72, 78, 255))
    out.append(save("window_glass", window))

    faucet = noisy(IRON, 8, "faucet")
    paint(faucet, 6, 11, 9, 14, HOLE)
    out.append(save("faucet", faucet))

    out.append(save("casting_table_top", noisy(STONE, 8, "ct_top")))
    dish = noisy(STONE, 8, "ct_dish")
    paint(dish, 3, 3, 12, 12, (84, 80, 80))
    out.append(save("casting_table_dish", dish))
    out.append(save("casting_table_side", noisy(SEARED, 8, "ct_side")))

    out.append(save("casting_basin_side", noisy(SEARED, 8, "cb_side")))
    inner = noisy(SEARED, 6, "cb_inner")
    paint(inner, 2, 2, 13, 13, (60, 46, 44))
    out.append(save("casting_basin_inner", inner))

    chan_top = noisy(SEARED, 6, "cc_top")
    paint(chan_top, 0, 5, 15, 10, (70, 60, 58))
    out.append(save("casting_channel_top", chan_top))
    out.append(save("casting_channel_side", noisy(SEARED, 8, "cc_side")))

    stencil_front = wood("st_front", WOOD)
    for x in (3, 7, 11):
        for y in (3, 7, 11):
            paint(stencil_front, x, y, x + 1, y + 1, (210, 190, 150))
    out.append(save("stencil_table_front", stencil_front))
    out.append(save("stencil_table_top", wood("st_top", WOOD)))
    out.append(save("stencil_table_side", wood("st_side", WOOD_DARK)))

    pb_top = noisy(IRON, 6, "pb_top")
    paint(pb_top, 5, 6, 10, 9, DARK_IRON)
    out.append(save("part_builder_top", pb_top))
    pb_front = wood("pb_front", WOOD)
    paint(pb_front, 4, 4, 11, 11, IRON)
    out.append(save("part_builder_front", pb_front))
    out.append(save("part_builder_side", wood("pb_side", WOOD_DARK)))

    ts_top = wood("ts_top", WOOD)
    paint(ts_top, 2, 2, 13, 13, WOOD_DARK)
    out.append(save("tool_station_top", ts_top))
    ts_front = wood("ts_front", WOOD)
    for x in (4, 8, 12):
        line(ts_front, (x, 3), (x, 12), IRON)
    out.append(save("tool_station_front", ts_front))
    out.append(save("tool_station_side", wood("ts_side", WOOD_DARK)))

    tf_top = noisy(DARK_IRON, 6, "tf_top")
    for x, y in ((3, 4), (9, 3), (6, 10), (12, 11)):
        paint(tf_top, x, y, x + 1, y + 1, FIRE)
    out.append(save("tool_forge_top", tf_top))
    tf_front = noisy(DARK_IRON, 6, "tf_front")
    paint(tf_front, 4, 6, 11, 11, HOLE)
    paint(tf_front, 6, 8, 9, 9, FIRE)
    out.append(save("tool_forge_front", tf_front))
    out.append(save("tool_forge_side", noisy(DARK_IRON, 6, "tf_side")))

    pc_front = wood("pc_front", WOOD)
    paint(pc_front, 7, 6, 8, 9, IRON)
    out.append(save("pattern_chest_front", pc_front))
    out.append(save("pattern_chest_top", wood("pc_top", WOOD)))
    out.append(save("pattern_chest_side", wood("pc_side", WOOD_DARK)))

    rack = noisy((176, 178, 186), 6, "dryer_rack")
    out.append(save("dryer_rack", rack))
    return out


def slot(d, x, y, fill=SLOT):
    d.rectangle([x - 1, y - 1, x + 16, y + 16], fill=SLOT_EDGE + (255,))
    d.rectangle([x, y, x + 15, y + 15], fill=fill + (255,))


def gui(name, w, h, slots, results=(), inventory=(8, 84)):
    img = Image.new("RGBA", (w, h), PANEL + (255,))
    d = ImageDraw.Draw(img)
    d.rectangle([3, 3, w - 4, h - 4], fill=INNER + (255,))
    d.rectangle([3, 3, w - 4, 14], fill=TITLE + (255,))
    for x, y in slots:
        slot(d, x, y)
    for x, y in results:
        slot(d, x, y, RESULT)
    ix, iy = inventory
    for row in range(3):
        for col in range(9):
            slot(d, ix + 18 * col, iy + 18 * row)
    for col in range(9):
        slot(d, ix + 18 * col, iy + 58)
    (ROOT / "gui").mkdir(parents=True, exist_ok=True)
    img.save(ROOT / "gui" / f"{name}.png")
    return img


def grid(x0, y0, cols, rows):
    return [(x0 + 18 * c, y0 + 18 * r) for r in range(rows) for c in range(cols)]


def gui_pictures():
    out = []
    out.append(gui("smeltery", 176, 222, grid(8, 18, 5, 5), inventory=(8, 140)))
    return out


def sheet(blocks, guis):
    cell = 96
    per_row = 10
    rows = (len(blocks) + per_row - 1) // per_row
    width = max(per_row * cell, sum(g.width for g in guis) + 8 * len(guis))
    height = rows * cell + max(g.height for g in guis) + 8
    canvas = Image.new("RGBA", (width, height), (24, 24, 28, 255))
    for i, img in enumerate(blocks):
        big = img.resize((96, 96), Image.NEAREST)
        canvas.alpha_composite(big, ((i % per_row) * cell, (i // per_row) * cell))
    x = 0
    for g in guis:
        canvas.alpha_composite(g, (x, rows * cell + 8))
        x += g.width + 8
    SHEET.parent.mkdir(parents=True, exist_ok=True)
    canvas.save(SHEET)


def main():
    blocks = block_pictures()
    guis = gui_pictures()
    sheet(blocks, guis)


if __name__ == "__main__":
    main()
