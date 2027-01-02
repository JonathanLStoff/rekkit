#!/usr/bin/env python3
"""Draw computercraft's own textures and screens: writes art/ for `make art` and scripts/gui_art.py, and the sheets that
are not 16 x 16 straight to the content mod.

Everything is drawn from shapes and colours written here. No original texture is ever read, so the results
are our own art and not a recoloured copy.

    python gen_art.py [name-regex]
"""
import json
import random
import sys
from pathlib import Path

from PIL import Image, ImageDraw

MOD = Path(__file__).resolve().parent
sys.path.insert(0, str(MOD.parents[1] / "scripts"))
from pixel_art import Canvas, art, hx, record, shade, write  # noqa: E402

TEX = MOD / "content/assets/computercraft/textures"
RIM, RIM_D = "#38383a", "#2a2a2c"
GREY = ("#b4b4b6", "#7e7e80", "#8a8a8c")  # the light lower half, the dark upper half, its highlight
GOLD = ("#ece878", "#d2cc50", "#dcd860")
GLASS = "#1a1a1c"
KINDS = {"": GREY, "advanced_": GOLD}


def shell(c, tones, split=9, rim=(True, True, True, True)):
    """Moulded plastic: a dark upper half and a light lower one. rim: top, right, bottom, left."""
    light, dark, mid = tones
    for y in range(16):
        for x in range(16):
            tone = light if y >= split else dark
            c.dot(x, y, shade(tone, c.rng.choice((1, 1, 1, .975, 1.02))))
    if split < 16:
        c.rect(0, split, 15, split, shade(light, 1.06))
    top, right, bottom, left = rim
    if top:
        c.rect(0, 1, 15, 1, mid)
        c.rect(0, 0, 15, 0, RIM)
    if left:
        c.rect(1, 0, 1, 15, mid if split == 16 else shade(dark, 1.06))
        c.rect(1, split, 1, 15, shade(light, 1.05)) if split < 16 else None
        c.rect(0, 0, 0, 15, RIM)
    if right:
        c.rect(15, 0, 15, 15, RIM_D)
    if bottom:
        c.rect(0, 15, 15, 15, RIM_D)
    if top:
        c.rect(0, 0, 15, 0, RIM)


def screen_front(c, tones, text):
    shell(c, tones)
    c.rect(2, 2, 13, 11, GLASS)
    c.frame(2, 2, 13, 11, shade(tones[1], .55), shade(tones[0], .8))
    c.rect(3, 3, 12, 10, GLASS)
    c.rect(11, 13, 13, 13, RIM_D)
    c.dot(3, 13, shade(tones[0], .7))
    if text:
        for x, y in ((4, 4), (5, 5), (4, 6)):
            c.dot(x, y, "#f4f4f4")
    if text == "_":
        c.rect(7, 6, 8, 6, "#f4f4f4")


@art(*(f"{k}computer_{part}" for k in KINDS for part in ("front_off", "front_on", "side", "top")))
def computer(c, i):
    tones, part = list(KINDS.values())[i // 4], i % 4
    if part < 2:
        screen_front(c, tones, ">" if part else "")
    else:
        shell(c, tones, 9 if part == 2 else 16)


@art("disk_drive_side", "printer_side", "disk_drive_top", "printer_top")
def casing(c, i):
    shell(c, GREY, 9 if i < 2 else 16)


def slot(c, y, paper=False):
    c.frame(3, y, 12, y + 3, "#3c3c3e", "#4a4a4c")
    c.rect(4, y + 1, 11, y + 2, "#747476")
    c.rect(4, y + 1, 11, y + 1, "#5c5c5e")
    if paper:
        c.rect(5, y + 1, 10, y + 2, "#f2f2f0")
        c.rect(5, y + 2, 10, y + 2, "#d4d4d2")


@art("disk_drive_front_empty", "disk_drive_front_item", "disk_drive_front_media")
def drive(c, i):
    shell(c, GREY)
    c.frame(2, 2, 13, 5, "#3c3c3e", "#4a4a4c")
    c.rect(3, 3, 12, 4, "#8c8c8e")
    c.rect(4, 3, 11, 4, "#262628")
    c.rect(4, 4, 11, 4, "#38383a")
    c.rect(12, 11, 13, 11, ("#303032", "#a01c18", "#18a02c")[i])
    c.rect(12, 13, 13, 13, "#303032")


@art(*(f"printer_front_{k}" for k in range(4)))
def printer(c, i):  # +1 paper in the tray, +2 a page waiting below
    shell(c, GREY)
    slot(c, 2, i & 1)
    slot(c, 7, i & 2)
    c.rect(12, 13, 13, 13, "#303032")


# ---- monitors: 16 pieces, by which sides touch another block of the same screen ------------------------------------------
# in src/monitors.rs `piece` order; gen_content.py's MIRROR picks the back as seen from behind
SPANS = ((0, 0), (0, 1), (1, 1), (1, 0))  # (joined on the left, joined on the right) for the four across
ROWS = ((0, 0), (1, 0), (1, 1), (0, 1))  # (joined above, joined below)


def piece(k):
    """(left, right, above, below): which sides of piece k have no edge."""
    if k < 4:
        left, right = SPANS[k]
        return left, right, 0, 0
    row = {4: 3, 5: 2, 6: 1}.get(k)
    if row:
        return (0, 0, *ROWS[row])
    k -= 7
    left, right = SPANS[1 + k % 3]
    return left, right, *ROWS[1 + k // 3]


@art(*(f"{k}monitor_{side}_{n}" for k in KINDS for side in ("front", "back") for n in range(16)))
def monitor(c, i):
    tones, front, k = list(KINDS.values())[i // 32], i // 16 % 2 == 0, i % 16
    left, right, above, below = piece(k)
    shell(c, tones, 16 if below else 9, (not above, not right, not below, not left))
    if front:  # the screen itself is drawn behind this, so its place stays open
        c.rect(0 if left else 2, 0 if above else 2, 15 if right else 13, 15 if below else 13, None)


@art(*(f"{k}monitor_{side}_{n}" for k in KINDS for side in ("side", "top") for n in range(4)))
def monitor_edge(c, i):
    tones, top, n = list(KINDS.values())[i // 8], i // 4 % 2 == 1, i % 4
    if top:
        left, right = SPANS[n]
        shell(c, tones, 16, (1, not right, 1, not left))
    else:
        above, below = ((0, 0), (1, 0), (1, 1), (0, 1))[n]
        shell(c, tones, 16 if below else 9, (not above, 1, not below, 1))


@art("monitor_item", "advanced_monitor_item")
def monitor_item(c, i):
    shell(c, list(KINDS.values())[i])
    c.rect(2, 2, 13, 13, GLASS)


@art("white")
def white(c, i):
    c.rect(0, 0, 15, 15, "#ffffff")


def waves(c, ink):
    c.rect(7, 7, 8, 8, ink)
    for x, y0, y1 in ((5, 6, 9), (3, 5, 10), (10, 6, 9), (12, 5, 10)):
        c.rect(x, y0, x, y1, ink)
    for x, y in ((4, 4), (4, 11), (11, 4), (11, 11)):
        c.dot(x, y, ink)


@art("turtle_modem", "wireless_modem_off", "wireless_modem_on", "turtle_workbench")
def modem(c, i):
    shell(c, GREY, 16)
    if i == 2:
        c.frame(0, 0, 15, 15, "#b01410", "#840c0a")
    if i == 3:
        for a in (3, 6, 9, 12):
            c.rect(3, a, 12, a, "#2e2e30")
            c.rect(a, 3, a, 12, "#2e2e30")
    else:
        waves(c, "#2e2e30")


@art("wireless_modem_off_side", "wireless_modem_on_side")
def modem_side(c, i):
    for y in range(16):
        for x in range(16):
            c.dot(x, y, shade("#7e7e80", c.rng.choice((1, .97, 1.02))))
    c.frame(2, 2, 13, 13, "#b01410" if i else "#6c6c6e", "#840c0a" if i else "#5c5c5e")
    c.rect(3, 3, 12, 12, "#232325")


# ---- items --------------------------------------------------------------------------------------------------------------

@art("item/floppy_disk", "item/floppy_disk_tint")
def floppy(c, i):
    if i:  # the dyed part: the case edge around the label
        c.rect(1, 1, 1, 14, "#ffffff")
        c.rect(13, 3, 13, 14, "#ffffff")
        c.rect(12, 1, 12, 3, "#ffffff")
        c.rect(2, 7, 12, 7, "#ffffff")
        return
    c.rect(1, 1, 12, 14, "#2a1c1c")
    c.rect(13, 3, 13, 14, "#2a1c1c")
    c.dot(13, 2, "#120a0a")
    c.rect(4, 1, 10, 5, "#8c8a88")  # shutter and its window
    c.rect(4, 1, 10, 1, "#a8a6a4")
    c.rect(8, 2, 9, 4, "#1c1010")
    c.rect(3, 8, 11, 14, "#f0f0ee")
    for y in (10, 12):
        c.rect(4, y, 10, y, "#b4b4b2")
    c.frame(0, 0, 14, 15, "#120a0a")
    c.dot(14, 0, None)
    c.dot(14, 1, None)
    c.dot(13, 0, None)


def page(c, dx, dy, ink=True):
    """A sheet lying at an angle: rows step two across for one down."""
    for v in range(8):
        for u in range(11):
            x, y = dx + u + v // 2, dy + 7 - u // 2 + v
            edge = v == 7 or u == 10
            c.dot(x, y, "#a8a8a6" if edge else "#eeeeec")
            c.dot(x, y + 1, "#c8c8c6" if not edge else "#8c8c8a")
    if ink:
        for v in (1, 3, 5):
            for u in range(2, 9):
                if (u + v) % 4 != 3:
                    c.dot(dx + u + v // 2, dy + 7 - u // 2 + v, "#2c2c2e")


@art("item/printed_page", "item/printed_pages", "item/printed_book")
def printed(c, i):
    if i == 0:
        page(c, 1, 1)
    elif i == 1:
        page(c, 1, 2, False)
        page(c, 1, 0)
    else:  # bound in leather
        page(c, 1, 2, False)
        for v in range(8):
            for u in range(12):
                x, y = 1 + u + v // 2, 7 - u // 2 + v
                c.dot(x, y, "#4e3210" if u in (0, 11) or v in (0, 7) else "#d8b868" if v in (3, 4) and 3 <= u <= 8 else "#7a5420")
        for v in range(8):
            c.dot(2 + v // 2, 7 + v, "#d8d8d6")


# ---- the sheets that are not 16 x 16 ----------------------------------------------------------------------------------------

def paste(img, at, canvas):
    for (x, y), colour in canvas.px.items():
        img.putpixel((at[0] + x, at[1] + y), (*colour, 255))


def blink(name, tones):  # two frames: the cursor on, then off
    img = Image.new("RGBA", (16, 32), (0, 0, 0, 0))
    for n, text in enumerate("_>"):
        c = Canvas(name)
        screen_front(c, tones, text)
        paste(img, (0, 16 * n), c)
    return img


def turtle_skin():
    """turtle.rs BODY: a 12 x 12 x 11 body at (0, 0) and the 10 x 7 x 2 pack on its back at (35, 0)."""
    img, rng = Image.new("RGBA", (128, 64), (0, 0, 0, 0)), random.Random("turtle")

    def face(x0, y0, w, h, paint):
        for y in range(h):
            for x in range(w):
                edge = x in (0, w - 1) or y in (0, h - 1)
                c = paint(x, y) or (RIM if edge else None)
                tone = c or (GREY[0] if y >= h * 2 // 3 else GREY[1])
                img.putpixel((x0 + x, y0 + y), (*shade(tone, 1 if c else rng.choice((1, 1, .97, 1.02))), 255))

    def top(x, y):  # four round feet, or fans, underneath
        for cx in (3, 8):
            for cy in (2.5, 7.5):
                r = max(abs(x - cx), abs(y - cy))
                if r < 2:
                    return "#5a5a5c" if r < 1 else "#38383a"
        return "#8a8a8c" if 0 < x < 11 and 0 < y < 10 else None

    def plain(x, y):
        return shade(GREY[1], 1.04) if 0 < x < 11 and 0 < y < 10 else None

    def side(flip):
        def paint(x, y):
            u = 10 - x if flip else x
            if 0 < x < 10 and 0 < y < 11:
                return GREY[0] if y < 3 or u + y < 9 else None
        return paint

    def front(x, y):
        if 0 < x < 11 and 0 < y < 11:
            return "#262628" if y == 8 and 2 <= x <= 9 else GREY[0] if y < 6 or y == 10 else GREY[1]

    def back(x, y):
        if 0 < x < 11 and 0 < y < 11:
            return "#262628" if y == 1 and x < 3 else GREY[0] if y < 3 else GREY[1]

    face(11, 0, 12, 11, top)
    face(23, 0, 12, 11, plain)
    face(0, 11, 11, 12, side(True))
    face(11, 11, 12, 12, back)
    face(23, 11, 11, 12, side(False))
    face(34, 11, 12, 12, front)

    def pack(x, y):  # the clasp
        if 3 <= x <= 6 and 2 <= y <= 5:
            return "#38383a" if x in (3, 6) or y in (2, 5) else "#a4a4a6"
        return GREY[2]
    face(37, 0, 10, 2, lambda x, y: RIM)
    face(47, 0, 10, 2, lambda x, y: GREY[0])
    face(35, 2, 2, 7, lambda x, y: GREY[1])
    face(37, 2, 10, 7, pack)
    face(47, 2, 2, 7, lambda x, y: GREY[1])
    face(49, 2, 10, 7, pack)
    return img


def corners(tones):
    """screen.rs `frame`: a 12-pixel case around the screen, its foot 16; edges are strips, one colour to a line."""
    img = Image.new("RGBA", (256, 256), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)
    ink, hi, mid, lo = "#0c0c0c", tones[0], tones[1], shade(tones[1], .62)
    # Distance from the outside (0) to the glass: outline, light, body, shade, the glass's own dark lip.
    def run(n, near):
        body = [ink, hi if near else lo, hi if near else lo] + [mid] * (n - 6) + [lo if near else hi, lo if near else hi, ink]
        return [hx(b) + (255,) for b in body]
    top, foot, left, right = run(12, True), run(12, False)[::-1], run(12, True), run(12, False)[::-1]
    foot += [(0, 0, 0, 0)] * 4
    for k in range(12):
        d.line([(0, k), (255, k)], fill=top[k])
        d.line([(k, 28), (k, 247)], fill=left[k])
        d.line([(36 + k, 28), (36 + k, 247)], fill=right[k])
    for k in range(16):
        d.line([(0, 12 + k), (255, 12 + k)], fill=foot[k])
    for y in range(12):  # mitred corners, the outermost pixel off
        for x in range(12):
            off = (x + y == 0)
            img.putpixel((12 + x, 28 + y), (0, 0, 0, 0) if off else top[y] if y < x else left[x])
            img.putpixel((24 + x, 28 + y), (0, 0, 0, 0) if x == 11 and y == 0 else top[y] if y < 11 - x else right[x])
            img.putpixel((12 + x, 40 + y), (0, 0, 0, 0) if x == 0 and y == 11 else foot[y] if 11 - y < x else left[x])
            img.putpixel((24 + x, 40 + y), (0, 0, 0, 0) if x == 11 and y == 11 else foot[y] if 11 - y < 11 - x else right[x])
    for x0 in (12, 24):  # nothing below the foot's outline
        d.rectangle([x0, 52, x0 + 11, 55], fill=(0, 0, 0, 0))
    return img


def printout():
    """printout.rs: the sheet in two halves (24-109, 110-195), the edges of the sheets under it, the leather cover."""
    img, rng = Image.new("RGBA", (256, 256), (0, 0, 0, 0)), random.Random("printout")
    d = ImageDraw.Draw(img)
    paper, line, tear = (238, 238, 234, 255), (176, 176, 170, 255), (90, 90, 86, 255)
    tall = 209

    def edge(x0, w, outer):
        """A strip of paper whose outer side is torn."""
        d.rectangle([x0, 0, x0 + w - 1, tall - 1], fill=paper)
        nick = 0
        for y in range(tall):
            if y % 5 == 0:
                nick = rng.choice((0, 0, 1, 1, 2))
            for n in range(nick + 1):
                img.putpixel((x0 + n if outer == "left" else x0 + w - 1 - n, y), tear if n == nick else (0, 0, 0, 0))
    edge(0, 12, "left")
    edge(12, 12, "left")
    d.rectangle([24, 0, 195, tall - 1], fill=paper)
    edge(196, 12, "right")
    edge(208, 12, "right")
    for x in (11, 23, 196, 208):
        for y in range(2, tall - 2, 3):
            img.putpixel((x, y), line)
    for x in range(24, 196):  # top and foot of the sheet
        img.putpixel((x, 0), tear if x % 7 else (0, 0, 0, 0))
        img.putpixel((x, tall - 1), tear if x % 9 else (0, 0, 0, 0))
    leather, dark, light = (110, 74, 28, 255), (66, 42, 12, 255), (134, 94, 42, 255)
    for x0 in (220, 232):  # cover edges, left and right
        d.rectangle([x0, 0, x0 + 11, 232], fill=leather)
        d.line([(x0, 0), (x0, 232)], fill=dark if x0 == 220 else light)
        d.line([(x0 + 11, 0), (x0 + 11, 232)], fill=light if x0 == 220 else dark)
        for y in range(6, 228, 6):
            img.putpixel((x0 + 5, y), light)  # stitching
        d.line([(x0, 0), (x0 + 11, 0)], fill=dark)
        d.line([(x0, 232), (x0 + 11, 232)], fill=dark)
    for y0 in (209, 221):  # and the top and foot strips
        d.rectangle([0, y0, 171, y0 + 11], fill=leather)
        d.line([(0, y0 + (0 if y0 == 209 else 11)), (171, y0 + (0 if y0 == 209 else 11))], fill=dark)
        d.line([(0, y0 + (11 if y0 == 209 else 0)), (171, y0 + (11 if y0 == 209 else 0))], fill=light)
    return img


def turtle_gui():
    """turtle.rs `screen`: the terminal's window (open, the characters are drawn there), two inventories, the marker."""
    import gui_art as g
    img = Image.new("RGBA", (256, 256), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)
    g.raised(d, 0, 0, 254, 217)
    g.bevel(d, 7, 7, 240, 119, g.SLOT_EDGE, g.LIGHT)
    d.rectangle([8, 8, 245, 124], fill=(12, 12, 12, 255))
    for y in range(3):
        for x in range(9):
            g.slot(d, 8 + 18 * x, 135 + 18 * y)
    for x in range(9):
        g.slot(d, 8 + 18 * x, 193)
    for i in range(16):
        g.slot(d, 176 + i % 4 * 18, 135 + i // 4 * 18)
    # The chosen slot's marker, 24 x 24 around an 18 x 18 frame.
    d.rectangle([1, 218, 22, 239], outline=(12, 12, 12, 255))
    d.rectangle([2, 219, 21, 238], outline=(255, 255, 255, 255))
    d.rectangle([3, 220, 20, 237], outline=(200, 200, 200, 255))
    return img


SHEETS = {
    "block/computer_front_blink": lambda: blink("blink", GREY), "block/advanced_computer_front_blink": lambda: blink("blink2", GOLD),
    "block/turtle": turtle_skin, "gui/corners": lambda: corners(("#e8e8e8", "#c2c2c4")),
    "gui/corners_advanced": lambda: corners(("#ece878", "#c4be4c")), "gui/printout": printout, "gui/turtle": turtle_gui,
}


def rows(x, y, across, down):
    return [[x + 18 * a, y + 18 * b] for b in range(down) for a in range(across)]


# The fork from the ink slot to the paper above and the pages below, 25 x 45.
FORK = [
    "".join("#" if (y in (6, 7) and 9 <= x <= 19) or (y in (34, 35) and 9 <= x <= 20) or (6 <= y <= 35 and x in (9, 10)) or (y in (20, 21) and 1 <= x <= 9)
            or (17 <= x <= 22 and abs(y - 34.5) < 22.5 - x) else "." for x in range(25)) for y in range(45)]
GUI = [
    {"out": "content/assets/computercraft/textures/gui/diskdrive.png", "panel": [176, 166], "inventory": [8, 84], "slots": [[80, 35]], "sprites": []},
    {"out": "content/assets/computercraft/textures/gui/printer.png", "panel": [176, 166], "inventory": [8, 84],
     "slots": [[13, 35]] + rows(61, 22, 6, 1) + rows(61, 49, 6, 1),
     "sprites": [{"rect": [34, 21, 25, 45], "grid": "fork_out"}, {"rect": [176, 0, 25, 45], "grid": "fork"}]},
]

if __name__ == "__main__":
    write(MOD / "art")
    (MOD / "art/gui.json").write_text(json.dumps({"screens": GUI}, indent=1) + "\n", encoding="utf-8")
    (MOD / "art/icons.json").write_text(json.dumps({
        "palette": {"#": "#ffffff", "g": "#8b8b8b"},
        "grids": {"fork": FORK, "fork_out": [r.replace("#", "g") for r in FORK]}, "icons": []}, indent=1) + "\n", encoding="utf-8")
    for name, draw in SHEETS.items():
        draw().save(TEX / f"{name}.png")
    record(MOD, SHEETS)
