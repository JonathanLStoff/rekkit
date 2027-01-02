from pathlib import Path

from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parents[1] / "content/assets/tconstruct/textures"
SHEET = Path(__file__).resolve().parents[3] / "tmp/qa/tcon_gui1.png"

STONE_LIGHT = (176, 176, 178, 255)
STONE_MID = (156, 156, 158, 255)
STONE_DARK = (120, 120, 124, 255)
SLOT = (92, 92, 98, 255)
SLOT_EDGE = (44, 44, 50, 255)
WELL = (104, 104, 110, 255)
WELL_EDGE = (66, 66, 72, 255)
ARROW = (84, 84, 90, 255)
RESULT = (190, 190, 170, 255)
RESULT_EDGE = (100, 100, 84, 255)


def slot(d, x, y, fill=SLOT, edge=SLOT_EDGE):
    d.rectangle([x - 1, y - 1, x + 16, y + 16], fill=edge)
    d.rectangle([x, y, x + 15, y + 15], fill=fill)


def well(d, box):
    d.rectangle(box, fill=WELL_EDGE)
    d.rectangle([box[0] + 1, box[1] + 1, box[2] - 1, box[3] - 1], fill=WELL)


def arrow(d, x0, x1, y):
    d.rectangle([x0, y - 1, x1 - 6, y + 1], fill=ARROW)
    d.polygon([(x1 - 6, y - 5), (x1, y), (x1 - 6, y + 5)], fill=ARROW)


def panel(w, h):
    img = Image.new("RGBA", (w, h), STONE_MID)
    d = ImageDraw.Draw(img)
    for y in range(h):
        for x in range(0, w, 4):
            shade = STONE_LIGHT if (x * 7 + y * 13) % 11 == 0 else STONE_MID
            d.line([(x, y), (x + 3, y)], fill=shade)
    d.rectangle([0, 0, w - 1, 1], fill=STONE_LIGHT)
    d.rectangle([0, 0, 1, h - 1], fill=STONE_LIGHT)
    d.rectangle([w - 2, 0, w - 1, h - 1], fill=STONE_DARK)
    d.rectangle([0, h - 2, w - 1, h - 1], fill=STONE_DARK)
    return img, d


def inventory(d, x0, y0):
    for row in range(3):
        for col in range(9):
            slot(d, x0 + 18 * col, y0 + 18 * row)
    for col in range(9):
        slot(d, x0 + 18 * col, y0 + 58)


def save(name, img):
    (ROOT / "gui").mkdir(parents=True, exist_ok=True)
    img.save(ROOT / "gui" / f"{name}.png")
    return img


def stencil_table():
    img, d = panel(176, 166)
    well(d, [8, 16, 40, 80])
    slot(d, 47, 34)
    slot(d, 125, 34, RESULT, RESULT_EDGE)
    arrow(d, 74, 114, 42)
    inventory(d, 8, 84)
    return save("stencil_table", img)


def part_builder():
    img, d = panel(176, 166)
    for x, y in [(40, 27), (40, 45), (58, 27), (58, 45), (102, 27), (120, 27), (102, 45), (120, 45)]:
        slot(d, x, y)
    slot(d, 102, 27, RESULT, RESULT_EDGE)
    slot(d, 102, 45, RESULT, RESULT_EDGE)
    arrow(d, 80, 98, 35)
    arrow(d, 80, 98, 53)
    inventory(d, 8, 84)
    return save("part_builder", img)


def station_slots(d, extra=None):
    slot(d, 24, 34)
    slot(d, 60, 16)
    slot(d, 60, 52)
    slot(d, 96, 34)
    slot(d, 124, 34, RESULT, RESULT_EDGE)
    if extra:
        slot(d, *extra)


def tool_station():
    img, d = panel(176, 166)
    well(d, [8, 4, 168, 16])
    station_slots(d)
    arrow(d, 112, 122, 42)
    inventory(d, 8, 84)
    return save("tool_station", img)


def tool_forge():
    img, d = panel(176, 166)
    well(d, [8, 4, 168, 16])
    station_slots(d, (96, 70))
    arrow(d, 112, 122, 42)
    inventory(d, 8, 84)
    return save("tool_forge", img)


def pattern_chest():
    img, d = panel(176, 222)
    for row in range(4):
        for col in range(9):
            slot(d, 8 + 18 * col, 18 + 18 * row)
    inventory(d, 8, 140)
    return save("pattern_chest", img)


def sheet(guis):
    scale = 2
    gap = 8
    width = sum(g.width * scale for g in guis) + gap * (len(guis) + 1)
    height = max(g.height for g in guis) * scale + gap * 2
    canvas = Image.new("RGBA", (width, height), (24, 24, 28, 255))
    x = gap
    for g in guis:
        canvas.alpha_composite(g.resize((g.width * scale, g.height * scale), Image.NEAREST), (x, gap))
        x += g.width * scale + gap
    SHEET.parent.mkdir(parents=True, exist_ok=True)
    canvas.save(SHEET)


def main():
    guis = [stencil_table(), part_builder(), tool_station(), tool_forge(), pattern_chest()]
    sheet(guis)


if __name__ == "__main__":
    main()
