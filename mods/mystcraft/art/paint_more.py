import math
import os
import random
import sys

from PIL import Image, ImageDraw

sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from paint import ROOT, blank, speckle, border

P1 = (236, 222, 184, 255)
P2 = (222, 204, 160, 255)
INK = (92, 58, 34, 255)
GOLD = (212, 170, 60, 255)
SAPH = (40, 70, 150, 255)
SAPH_L = (78, 110, 200, 255)
WOOD = (120, 80, 44, 255)
WOOD_D = (84, 54, 30, 255)
STONE = (96, 88, 80, 255)
STONE_L = (124, 116, 106, 255)
LEATHER = (110, 64, 40, 255)
SLOT_BG = (170, 150, 118, 255)
RULE = (196, 176, 136, 255)


def canvas(w, h):
    return Image.new("RGBA", (w, h), (0, 0, 0, 0))


def fill(im, x0, y0, x1, y1, c):
    px = im.load()
    for y in range(y0, y1 + 1):
        for x in range(x0, x1 + 1):
            px[x, y] = c


def box(im, x0, y0, x1, y1, c):
    px = im.load()
    for x in range(x0, x1 + 1):
        px[x, y0] = c
        px[x, y1] = c
    for y in range(y0, y1 + 1):
        px[x0, y] = c
        px[x1, y] = c


def lerp(a, b, t):
    return tuple(int(a[i] + (b[i] - a[i]) * t) for i in range(3)) + (255,)


def gem_block(im, rect):
    return im


def bookbinder_top():
    im = blank()
    fill(im, 0, 0, 15, 15, P1)
    border(im, GOLD)
    fill(im, 3, 3, 12, 12, SAPH)
    box(im, 3, 3, 12, 12, GOLD)
    fill(im, 7, 7, 8, 8, GOLD)
    return im


def bookbinder_side():
    im = blank()
    fill(im, 0, 0, 15, 15, SAPH)
    fill(im, 1, 0, 2, 15, GOLD)
    fill(im, 13, 0, 14, 15, GOLD)
    for x in range(3, 13):
        im.putpixel((x, 3), INK)
        im.putpixel((x, 12), INK)
    fill(im, 7, 7, 8, 8, GOLD)
    return im


def bookbinder_bottom():
    im = blank()
    fill(im, 0, 0, 15, 15, WOOD_D)
    for y in (5, 10):
        fill(im, 0, y, 15, y, (60, 36, 20, 255))
    for p in ((2, 2), (13, 2), (2, 13), (13, 13)):
        im.putpixel(p, GOLD)
    return im


def crystal():
    im = blank()
    px = im.load()
    for y in range(16):
        for x in range(16):
            d = (abs(x - 7.5) + abs(y - 7.5)) / 15.0
            c = lerp((120, 160, 255), (24, 36, 96), d)
            if x == y or x + y == 15:
                c = lerp(c, (230, 240, 255), 0.35)
            px[x, y] = c
    for p in ((4, 4), (5, 4), (4, 5)):
        px[p] = (240, 248, 255, 255)
    return im


def linkportal():
    im = blank()
    px = im.load()
    rng = random.Random(21)
    for y in range(16):
        for x in range(16):
            dx, dy = x - 7.5, y - 7.5
            r = math.hypot(dx, dy)
            a = math.atan2(dy, dx)
            c = (20, 16, 50, 255)
            if math.sin(3 * a + r * 1.1) > 0.55 and 2.0 < r < 7.5:
                c = (120, 90, 220, 255)
            if abs(r - 5.0) < 0.7:
                c = SAPH_L
            if r < 1.8:
                c = GOLD
            if rng.random() < 0.04:
                c = (200, 190, 255, 255)
            px[x, y] = c
    return im


def receptacle():
    im = speckle(blank(), STONE, [STONE_L, (70, 64, 58, 255)], 31, 0.2)
    border(im, GOLD)
    return im


def receptacle_all():
    im = speckle(blank(), STONE, [STONE_L, (70, 64, 58, 255)], 33, 0.2)
    px = im.load()
    for y in range(16):
        for x in range(16):
            d = math.hypot(x - 7.5, y - 7.5)
            if d <= 4.5:
                px[x, y] = (30, 26, 34, 255)
            elif d <= 5.5:
                px[x, y] = GOLD
    return im


def starfissure():
    im = blank()
    fill(im, 0, 0, 15, 15, (20, 14, 30, 255))
    px = im.load()
    rng = random.Random(41)
    x, y = rng.randrange(16), rng.randrange(16)
    for _ in range(70):
        px[x, y] = (190, 160, 255, 255) if rng.random() < 0.8 else GOLD
        dx, dy = rng.choice([(1, 0), (-1, 0), (0, 1), (0, -1)])
        x = (x + dx) % 16
        y = (y + dy) % 16
    return im


def unstable(base, specks, seed):
    return lambda: speckle(blank(), base, specks, seed, 0.2)


def writing_desk_side():
    im = blank()
    fill(im, 0, 0, 15, 15, WOOD)
    for y in range(0, 16, 5):
        fill(im, 0, y, 15, y, WOOD_D)
    box(im, 2, 3, 13, 6, INK)
    box(im, 2, 9, 13, 12, INK)
    fill(im, 7, 4, 8, 4, GOLD)
    fill(im, 7, 10, 8, 10, GOLD)
    return im


def agebook_item():
    im = blank()
    fill(im, 2, 1, 13, 14, SAPH)
    fill(im, 12, 2, 13, 13, P1)
    fill(im, 2, 1, 2, 14, GOLD)
    for p in ((7, 6), (6, 7), (7, 7), (8, 7), (7, 8)):
        im.putpixel(p, GOLD)
    return im


def linkbook_item():
    im = blank()
    fill(im, 2, 1, 13, 14, WOOD_D)
    fill(im, 12, 2, 13, 13, P2)
    fill(im, 2, 1, 2, 14, SAPH)
    for x in range(5, 10):
        for y in range(5, 10):
            if abs(math.hypot(x - 7, y - 7) - 2.5) < 0.6:
                im.putpixel((x, y), SAPH_L)
    im.putpixel((7, 7), GOLD)
    return im


def notebook_item():
    im = blank()
    fill(im, 2, 1, 13, 14, WOOD)
    fill(im, 3, 2, 12, 13, P1)
    for y in (4, 7, 10, 13):
        fill(im, 4, y, 11, y, INK)
    return im


def writing_desk_item():
    im = blank()
    fill(im, 1, 4, 14, 6, WOOD)
    fill(im, 1, 4, 14, 4, WOOD_D)
    fill(im, 2, 7, 3, 14, WOOD_D)
    fill(im, 12, 7, 13, 14, WOOD_D)
    fill(im, 10, 2, 12, 3, SAPH)
    im.putpixel((11, 1), GOLD)
    for x in range(4, 9):
        im.putpixel((x, 2), INK)
    return im


def liquid_item():
    im = blank()
    px = im.load()
    for y in range(1, 15):
        w = 4.5 * max(0.0, math.sin(math.pi * (y - 1) / 13.0)) ** 0.8
        for x in range(16):
            if abs(x - 7.5) <= w:
                px[x, y] = lerp(SAPH_L, SAPH, (y - 1) / 13.0)
    px[5, 8] = (200, 220, 255, 255)
    px[5, 9] = (200, 220, 255, 255)
    return im


def book_skin(cover, page):
    def fn():
        im = canvas(64, 32)
        fill(im, 0, 0, 31, 15, cover)
        fill(im, 0, 16, 31, 31, page)
        fill(im, 32, 0, 63, 15, cover)
        fill(im, 32, 16, 63, 31, page)
        box(im, 0, 0, 31, 15, GOLD)
        box(im, 0, 16, 31, 31, INK)
        fill(im, 32, 16, 63, 31, P2)
        for y in range(18, 31, 3):
            fill(im, 34, y, 61, y, INK)
        return im
    return fn


def lectern_skin(base, groove):
    def fn():
        im = canvas(64, 32)
        fill(im, 0, 0, 63, 31, base)
        for x in (16, 32, 48):
            fill(im, x, 0, x, 31, groove)
        fill(im, 0, 16, 63, 16, groove)
        for p in ((1, 1), (14, 1), (1, 14), (14, 14)):
            im.putpixel(p, GOLD)
        return im
    return fn


def archivist_skin():
    im = canvas(64, 64)
    fill(im, 8, 8, 15, 15, (226, 180, 140, 255))
    fill(im, 8, 0, 15, 7, (70, 45, 30, 255))
    fill(im, 0, 16, 15, 31, (40, 34, 30, 255))
    fill(im, 16, 16, 39, 31, (30, 50, 110, 255))
    fill(im, 40, 16, 55, 31, (30, 50, 110, 255))
    fill(im, 16, 16, 39, 16, GOLD)
    fill(im, 16, 20, 39, 20, GOLD)
    return im


def symbols():
    im = canvas(512, 512)
    for i in range(64):
        rng = random.Random(1000 + i)
        cell = canvas(64, 64)
        cd = ImageDraw.Draw(cell)
        a = rng.randint(0, 359)
        x0, y0 = rng.randint(4, 10), rng.randint(4, 10)
        s = rng.randint(44, 52)
        cd.arc([x0, y0, x0 + s, y0 + s], a, a + rng.randint(150, 260), fill=INK, width=5)
        for _ in range(rng.randint(2, 4)):
            kind = rng.randrange(4)
            if kind == 0:
                x0, y0 = rng.randint(6, 26), rng.randint(6, 26)
                s = rng.randint(22, 36)
                a = rng.randint(0, 359)
                cd.arc([x0, y0, x0 + s, y0 + s], a, a + rng.randint(120, 240), fill=INK, width=5)
            elif kind == 1:
                p = (rng.randint(6, 24), rng.randint(6, 58))
                q = (rng.randint(40, 58), rng.randint(6, 58))
                cd.line([p, q], fill=INK, width=5)
            elif kind == 2:
                cx, cy, r = rng.randint(10, 54), rng.randint(10, 54), rng.randint(4, 7)
                cd.ellipse([cx - r, cy - r, cx + r, cy + r], fill=INK)
            else:
                cx, cy, r = rng.randint(14, 50), rng.randint(14, 50), rng.randint(8, 14)
                cd.ellipse([cx - r, cy - r, cx + r, cy + r], outline=INK, width=5)
        im.paste(cell, ((i % 8) * 64, (i // 8) * 64), cell)
    return im


def writing_desk_window():
    im = canvas(404, 166)
    fill(im, 0, 0, 403, 165, LEATHER)
    fill(im, 3, 3, 400, 162, P1)
    box(im, 2, 2, 401, 163, GOLD)
    fill(im, 6, 19, 397, 19, INK)
    fill(im, 6, 21, 397, 21, RULE)
    fill(im, 131, 6, 148, 78, INK)
    fill(im, 132, 7, 147, 77, (110, 96, 76, 255))
    for y in (14, 51, 88, 125):
        gui_slot(im, 37, y)
    for (x, y) in ((241, 8), (241, 60), (385, 8), (385, 60)):
        gui_slot(im, x, y)
    for r in range(2):
        for c in range(4):
            x, y = 288 + 20 * c, 40 + 20 * r
            fill(im, x, y, x + 15, y + 15, P2)
            box(im, x, y, x + 15, y + 15, INK)
    box(im, 61, 113, 162, 120, INK)
    fill(im, 62, 114, 161, 119, (40, 36, 32, 255))
    arrow(im, 178, 124, "up")
    arrow(im, 200, 124, "down")
    for r in range(3):
        for c in range(9):
            gui_slot(im, 241 + 18 * c, 84 + 18 * r)
    for c in range(9):
        gui_slot(im, 241 + 18 * c, 142)
    return im


def writing_desk_left():
    out = canvas(256, 256)
    out.paste(writing_desk_window().crop((0, 0, 228, 166)), (0, 0))
    return out


def writing_desk_right():
    out = canvas(256, 256)
    out.paste(writing_desk_window().crop((228, 0, 404, 166)), (0, 0))
    return out


def gui_base(w, h):
    im = canvas(256, 256)
    fill(im, 0, 0, w - 1, h - 1, LEATHER)
    fill(im, 3, 3, w - 4, h - 4, P1)
    box(im, 2, 2, w - 3, h - 3, GOLD)
    return im


def gui_slot(im, x, y):
    fill(im, x - 1, y - 1, x + 16, y + 16, SLOT_BG)
    fill(im, x - 1, y - 1, x + 16, y - 1, INK)
    fill(im, x - 1, y - 1, x - 1, y + 16, INK)
    fill(im, x - 1, y + 16, x + 16, y + 16, P1)
    fill(im, x + 16, y - 1, x + 16, y + 16, P1)


def arrow(im, x, y, pointing):
    fill(im, x, y, x + 15, y + 8, RULE)
    box(im, x, y, x + 15, y + 8, INK)
    px = im.load()
    for k in range(4):
        if pointing == "up":
            fill(im, x + 7 - k, y + 2 + k, x + 8 + k, y + 2 + k, INK)
        else:
            fill(im, x + 7 - k, y + 6 - k, x + 8 + k, y + 6 - k, INK)
    return px


def screen(w, h, slots):
    def fn():
        im = gui_base(w, h)
        for (x, y) in slots:
            gui_slot(im, x, y)
        return im
    return fn


def single_slot():
    return screen(176, 166, [(80, 35)])()


def pagebinder():
    return screen(176, 166, [(8, 27), (152, 27), (8, 60)])()


def notebook():
    im = gui_base(176, 166)
    fill(im, 8, 14, 167, 138, P2)
    for y in range(22, 138, 9):
        fill(im, 10, y, 165, y, RULE)
    arrow(im, 8, 146, "up")
    arrow(im, 30, 146, "down")
    return im


def scrollable():
    im = gui_base(176, 166)
    fill(im, 150, 14, 165, 134, P2)
    box(im, 150, 14, 165, 134, INK)
    fill(im, 151, 30, 164, 46, RULE)
    box(im, 151, 30, 164, 46, INK)
    arrow(im, 8, 146, "up")
    arrow(im, 30, 146, "down")
    return im


def book_page(mirror):
    def fn():
        im = canvas(256, 256)
        fill(im, 0, 0, 255, 255, P1)
        shade = range(232, 256) if not mirror else range(0, 24)
        for x in shade:
            t = (x - 232) / 23.0 if not mirror else (23 - x) / 23.0
            fill(im, x, 0, x, 255, lerp(P1, P2, t))
        fill(im, 20, 12, 220, 12, INK)
        for y in range(28, 236, 14):
            fill(im, 20, y, 220, y, RULE)
        return im
    return fn


def book_cover():
    im = canvas(256, 256)
    fill(im, 0, 0, 255, 255, (28, 46, 104, 255))
    box(im, 4, 4, 251, 251, GOLD)
    box(im, 10, 10, 245, 245, GOLD)
    cd = ImageDraw.Draw(im)
    cd.ellipse([88, 88, 168, 168], outline=GOLD, width=3)
    cd.polygon([(128, 98), (136, 120), (158, 122), (140, 136), (146, 158), (128, 146), (110, 158), (116, 136), (98, 122), (120, 120)], outline=GOLD)
    for p in ((24, 24), (231, 24), (24, 231), (231, 231)):
        fill(im, p[0] - 2, p[1] - 2, p[0] + 2, p[1] + 2, GOLD)
    return im


def book_spread():
    im = canvas(256, 256)
    fill(im, 0, 0, 255, 255, P1)
    for x in range(118, 138):
        t = 1 - abs(x - 127.5) / 9.5
        fill(im, x, 0, x, 255, lerp(P1, P2, max(0.0, t)))
    fill(im, 20, 12, 108, 12, INK)
    fill(im, 148, 12, 236, 12, INK)
    for y in range(28, 236, 14):
        fill(im, 20, y, 108, y, RULE)
        fill(im, 148, y, 236, y, RULE)
    return im


OUT_MORE = {
    "block/bookbinder_top.png": bookbinder_top,
    "block/bookbinder_side.png": bookbinder_side,
    "block/bookbinder_bottom.png": bookbinder_bottom,
    "block/crystal.png": crystal,
    "block/linkportal.png": linkportal,
    "block/receptacle.png": receptacle,
    "block/receptacle_all.png": receptacle_all,
    "block/starfissure.png": starfissure,
    "block/unstable_black.png": unstable((14, 14, 16, 255), [(60, 60, 70, 255), (40, 40, 48, 255), (90, 90, 100, 255)], 51),
    "block/unstable_purple.png": unstable((40, 16, 60, 255), [(140, 70, 200, 255), (100, 40, 160, 255), (190, 120, 255, 255)], 52),
    "block/unstable_red.png": unstable((70, 14, 14, 255), [(220, 60, 50, 255), (150, 30, 30, 255), (250, 110, 80, 255)], 53),
    "block/unstable_white.png": unstable((220, 220, 226, 255), [(250, 250, 255, 255), (180, 180, 190, 255), (150, 150, 165, 255)], 54),
    "block/writing_desk.png": writing_desk_side,
    "item/agebook.png": agebook_item,
    "item/linkbook.png": linkbook_item,
    "item/notebook.png": notebook_item,
    "item/writing_desk_item.png": writing_desk_item,
    "item/liquid.png": liquid_item,
    "entity/agebook.png": book_skin(SAPH, P1),
    "entity/linkbook.png": book_skin(WOOD_D, P2),
    "entity/bookstand.png": lectern_skin(WOOD, WOOD_D),
    "entity/lectern.png": lectern_skin((150, 105, 60, 255), (110, 75, 40, 255)),
    "entity/archivist.png": archivist_skin,
    "gui/symbolcomponents.png": symbols,
    "gui/single_slot.png": single_slot,
    "gui/pagebinder.png": pagebinder,
    "gui/notebook.png": notebook,
    "gui/scrollable.png": scrollable,
    "gui/bookui_page_l.png": book_page(False),
    "gui/bookui_page_r.png": book_page(True),
    "gui/bookui_cover.png": book_cover,
    "gui/bookui_rpage_full.png": book_spread,
    "gui/writingdesk_left.png": writing_desk_left,
    "gui/writingdesk.png": writing_desk_right,
}

if __name__ == "__main__":
    for rel, fn in OUT_MORE.items():
        path = os.path.normpath(os.path.join(ROOT, rel))
        os.makedirs(os.path.dirname(path), exist_ok=True)
        fn().save(path)
        print(path)
