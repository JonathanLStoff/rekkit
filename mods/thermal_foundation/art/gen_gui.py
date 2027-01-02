from pathlib import Path

from PIL import Image, ImageDraw

OUT = Path(__file__).resolve().parents[1] / "content/assets/thermal_foundation/textures/gui"
W, H = 206, 204
COVER, COVER_LIGHT, COVER_DARK = (58, 74, 104, 255), (92, 116, 156, 255), (30, 38, 58, 255)
PAGE, PAGE_DARK, PAGE_LIGHT = (44, 50, 64, 255), (24, 28, 38, 255), (70, 80, 100, 255)
GOLD, GOLD_DARK = (222, 178, 74, 255), (138, 96, 30, 255)


def panel(d, x0, y0, x1, y1, fill, light, dark):
    d.rectangle([x0, y0, x1, y1], fill=fill)
    d.line([(x0, y1), (x0, y0), (x1, y0)], fill=light)
    d.line([(x1, y0), (x1, y1), (x0, y1)], fill=dark)


def slot(d, x, y, big=False):
    m = 5 if big else 1
    if big:
        panel(d, x - m, y - m, x + 15 + m, y + 15 + m, GOLD_DARK, GOLD, (90, 60, 18, 255))
    panel(d, x - 1, y - 1, x + 16, y + 16, PAGE_DARK, (12, 14, 20, 255), PAGE_LIGHT)


def base():
    im = Image.new("RGBA", (256, 256), (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    panel(d, 0, 0, W - 1, H - 1, COVER, COVER_LIGHT, COVER_DARK)
    panel(d, 2, 2, W - 3, H - 3, COVER, COVER_DARK, COVER_LIGHT)
    panel(d, 8, 8, W - 9, H - 9, PAGE, PAGE_DARK, PAGE_LIGHT)
    for cx, cy, sx, sy in ((4, 4, 1, 1), (W - 5, 4, -1, 1), (4, H - 5, 1, -1), (W - 5, H - 5, -1, -1)):
        for i in range(12):
            for j in range(12 - i):
                edge = i + j == 11 or i == 0 or j == 0
                im.putpixel((cx + sx * i, cy + sy * j), GOLD if edge else GOLD_DARK)
    d.line([(40, 26), (W - 41, 26)], fill=GOLD_DARK)
    d.point([(38, 26), (W - 39, 26)], fill=GOLD)
    return im, d


def study():
    im, d = base()
    slot(d, 95, 33, True)
    panel(d, 40, 85, 166, 98, PAGE_DARK, (12, 14, 20, 255), PAGE_LIGHT)
    panel(d, 20, 102, 193, 189, PAGE_DARK, (12, 14, 20, 255), PAGE_LIGHT)
    d.line([(183, 103), (183, 188)], fill=PAGE_LIGHT)
    return im


def transmute():
    im, d = base()
    slot(d, 95, 33, True)
    slot(d, 59, 61)
    slot(d, 131, 61, True)
    panel(d, 40, 85, 166, 98, PAGE_DARK, (12, 14, 20, 255), PAGE_LIGHT)
    for row in range(3):
        for col in range(9):
            slot(d, 23 + col * 18, 114 + row * 18)
    for col in range(9):
        slot(d, 23 + col * 18, 172)
    return im


OUT.mkdir(parents=True, exist_ok=True)
study().save(OUT / "lexicon_study.png")
transmute().save(OUT / "lexicon_transmute.png")
