"""Machine faces, detectors, signals, ores, walls and posts for gen_art.py (imported by it, not run alone)."""
import math

from gen_art import STEEL, YEL, art, shade
from pixel_art import bricks, cobble

DARK, HOLE = "#3a3b3d", "#17181a"
GREY = ("#8f9194", "#85878a", "#7a7c7f")
PALE = ("#eeeeec", "#e2e2e0", "#d5d5d3")
OBSIDIAN = ("#0e0b17", "#15101f", "#1d162c", "#2c2144")


def speckle(c, tones, box=(0, 0, 15, 15), weights=None):
    x0, y0, x1, y1 = box
    for y in range(y0, y1 + 1):
        for x in range(x0, x1 + 1):
            c.dot(x, y, c.rng.choices(tones, weights)[0])


def planks(c, base, height=4):
    for y in range(16):
        row = y // height
        for x in range(16):
            tone = shade(base, (1.05, .97, 1.01, .94)[row % 4])
            if (x * 3 + y * 7 + row) % 11 < 3:
                tone = shade(tone, .9)
            if y % height == height - 1:
                tone = shade(base, .66)
            elif x == (5, 13, 2, 10)[row % 4]:
                tone = shade(base, .74)
            c.dot(x, y, tone)


def bark(c, base):
    for x in range(16):
        tone = (1, .7, 1.15, .92, .66, 1.1, 1, .74, 1.12, .9, 1.05, .64, 1, 1.18, .78, .95)[x]
        for y in range(16):
            c.dot(x, y, shade(base, tone * (.86 if (y * 3 + x * 5) % 13 < 3 else 1)))


def log_end(c, wood, rim):
    for y in range(16):
        for x in range(16):
            r = max(abs(x - 7.5), abs(y - 7.5))
            c.dot(x, y, rim if r > 7 else shade(wood, 1.05 if int(r) % 2 else .88))


def sheet(c, tones, along_x=True, period=4):
    """Pressed metal: ribs along one axis."""
    for y in range(16):
        for x in range(16):
            t = (y if along_x else x) % period
            c.dot(x, y, tones[0] if t == 0 else tones[2] if t == period - 1 else tones[1])


def border(c, light="#4b4c4e", dark="#333436"):
    c.frame(0, 0, 15, 15, light, dark)


def plate(c, tones=GREY, rivet="#4a4b4d", edge=True):
    for y in range(16):
        for x in range(16):
            c.dot(x, y, tones[0] if x + y < 11 else tones[1] if x + y < 21 else tones[2])
    if edge:
        border(c)
    for k in (3, 6, 9, 12):
        for x, y in ((k, 3), (k, 12), (3, k), (12, k)):
            c.dot(x, y, rivet)


def opening(c, light="#b4b6b8", dark="#7e8083", hole="#2b2c2e"):
    c.rect(2, 2, 13, 13, dark)
    c.frame(2, 2, 13, 13, light, dark)
    c.frame(3, 3, 12, 12, light, dark)
    c.rect(4, 4, 11, 11, hole)
    c.rect(4, 4, 11, 4, HOLE)
    c.rect(4, 4, 4, 11, HOLE)


def chute(c, kind, tone="#a9abad"):
    """Which way a loader moves things: a peak feeds up, a dip lets down; boxes for the dispensers."""
    hi, lo = shade(tone, 1.16), shade(tone, .88)
    for x in range(1, 15):
        d = min(x, 15 - x)  # 1 at the sides, 7 in the middle
        top = {"up": 10 - max(0, d - 2), "down": 8 + max(0, min(d - 3, 4)), "box": 4 if 3 <= x <= 12 else 11,
               "pair": 4 if x in (3, 4, 5, 10, 11, 12) else 10, "flat": 9}[kind]
        for y in range(top, 15):
            c.dot(x, y, hi if y == top else lo if y == 14 else tone)


COBBLE = [f"machines_{k}" for k in (10, 106, 154, 231, 26)]


@art(*COBBLE)
def cobble_face(c, i):
    cobble(c)
    border(c)


@art("machines_12", "machines_108", "machines_124", "machines_140", "machines_156", "machines_233")
def open_face(c, i):
    plate(c, rivet=GREY[1]) if i in (2, 3) else cobble(c)
    border(c)
    opening(c)


@art("machines_28")
def fluid_port(c, i):
    cobble(c)
    border(c)
    c.frame(4, 4, 11, 11, "#b4b6b8", "#7e8083")
    c.rect(5, 5, 10, 10, "#2b2c2e")
    c.rect(5, 5, 10, 5, HOLE)


@art("machines_11", "machines_155", "machines_107", "machines_232")
def cobble_side(c, i):
    cobble(c)
    chute(c, ("up", "down", "box", "pair")[i])
    border(c)


@art("machines_24")
def fluid_side(c, i):  # a sight glass over the sump
    cobble(c)
    chute(c, "flat")
    border(c)
    c.frame(5, 2, 10, 13, "#bfc1c3", "#8a8c8f")
    c.rect(6, 3, 9, 12, "#a4a6a8")
    c.rect(7, 4, 8, 11, None)


@art("machines_3", "machines_115", "machines_122", "machines_138", "machines_186")
def steel_plate(c, i):
    plate(c)


@art("machines_123", "machines_139")
def steel_side(c, i):
    plate(c)
    chute(c, ("up", "down")[i], "#b2b4b6")
    border(c)


@art("machines_202", "machines_218")
def tin_plate(c, i):
    plate(c, PALE, "#9b9b99")


@art("machines_203", "machines_219")
def tin_side(c, i):
    plate(c, PALE, "#9b9b99")
    chute(c, ("up", "down")[i], "#b0b2b4")
    border(c)


@art("machines_204", "machines_220")
def tin_socket(c, i):
    plate(c, PALE, "#9b9b99")
    c.frame(5, 5, 10, 10, "#c4c4c2", "#bcbcba")
    for x in (6, 9):
        c.rect(x, 6, x, 7, "#3c3d3f")
    c.rect(7, 9, 8, 9, "#3c3d3f")


@art("machines_4")
def crusher(c, i):
    plate(c)
    c.glyph(5, 6, (".jjjj.", "jkkkkj", "kkkkkk", "jjjjjj"), {"j": DARK, "k": HOLE})
    for x in (6, 8, 10):  # jaw teeth
        c.dot(x, 7, "#a0a2a4")


@art("machines_5")
def crusher_mouth(c, i):
    c.rect(0, 0, 15, 15, "#121314")


@art("machines_187")
def rolling(c, i):
    plate(c)
    c.frame(5, 5, 10, 10, "#55575a", "#55575a")
    c.rect(6, 6, 9, 9, HOLE)
    c.rect(6, 7, 9, 7, "#a5a7aa")
    c.rect(6, 8, 9, 8, "#6c6e71")


@art("machines_188")
def rolling_top(c, i):  # the three by three crafting bed
    plate(c, rivet=GREY[1])
    c.rect(2, 2, 13, 13, "#4c4d50")
    for x in (3, 7, 11):
        for y in (3, 7, 11):
            c.frame(x, y, x + 2, y + 2, "#a2a4a6", "#898b8e")
            c.dot(x + 1, y + 1, "#959799")


# ---- turbine, boilers, tank ------------------------------------------------------------------------------------

TURBINE = ("#7d7f81", "#727476", "#66686a")


@art("machines_2", "machines_18")
def turbine_panel(c, i):
    sheet(c, TURBINE, i == 1)


@art("machines_0", "machines_1", "machines_16", "machines_17")
def turbine_corner(c, i):  # a quarter of the housing's round cover; the four meet at one corner
    sheet(c, TURBINE, False)
    cx, cy = (16, 0)[i % 2], (16, 0)[i // 2]
    for y in range(16):
        for x in range(16):
            r = math.hypot(x + .5 - cx, y + .5 - cy)
            if 9 <= r < 11 or 4.5 <= r < 6 or r < 2:
                c.dot(x, y, "#47494b" if r < 10 else "#55575a")
    for y in range(16):  # the outer casing's edge
        c.dot(0 if cx else 15, y, "#55575a")
        c.dot(y, 0 if cy else 15, "#55575a")


@art("machines_32", "machines_33", "machines_34")
def gauge(c, i):
    sheet(c, TURBINE, False)
    ink, face, hand = "#38393b", "#ecece8", "#a01212"
    for y in range(1, 9):  # the big dial: a half disc
        for x in range(2, 14):
            r = math.hypot(x - 7.5, (y - 7.5) * .95)
            if y <= 7 and r < 5.7:
                c.dot(x, y, face if r < 4.7 and y < 7 else ink)
    for k in range(5):
        c.dot((7 - k, 7 + k // 3, 8 + k)[i], 6 - (k if i == 1 else round(k * .8)), hand)
    for n, x in enumerate((3, 9)):
        c.frame(x, 10, x + 4, 14, ink, ink)
        c.rect(x + 1, 11, x + 3, 13, face)
        flip = n if i != 1 else 0
        c.dot(x + 2, 12, hand)
        c.dot(x + (3 if flip else 1), 11 if i else 13, hand)


@art("machines_97", "machines_98", "machines_113", "machines_114")
def boiler_tank(c, i):
    low = i < 2
    sheet(c, ("#c2c4c5", "#b4b6b7", "#a2a4a6") if low else ("#9a9c9e", "#8d8f91", "#7c7e80"), True, 4 if i % 2 else 8)


@art("machines_99", "machines_100", "machines_101")
def firebox(c, i):
    bricks(c, ("#565759", "#505153", "#5d5e60"), "#3b3c3e")
    if i:
        c.glyph(2, 4, ("...######...", "..#oooooo#..", ".#oooooooo#.", ".#oooooooo#.", ".#oooooooo#.", ".#oooooooo#.",
                       ".#oooooooo#.", "############"), {"#": "#2c2d2f", "o": "#0f0f10"})
        if i == 2:
            flames(c, 4, 6, 11, 10)


FIRE = ("#7a1206", "#c8330a", "#f0780e", "#ffc52a")


def flames(c, x0, y0, x1, y1):
    for x in range(x0, x1 + 1):
        lift = (3, 1, 4, 2, 0, 3, 1, 2)[(x - x0) % 8]
        for y in range(y0, y1 + 1):
            heat = (y - y0 + lift) * 4 // (y1 - y0 + 4)
            if y - y0 + lift >= 2:
                c.dot(x, y, FIRE[min(3, heat)])


@art("machines_116", "machines_117")
def grate(c, i):
    plate(c, ("#77797b", "#6e7072", "#66686a"), "#6e7072")
    c.frame(3, 3, 12, 12, "#4a4b4d", "#8b8d8f")
    c.rect(4, 4, 11, 11, "#0f0f10")
    if i:
        flames(c, 4, 4, 11, 11)
    for x in (5, 8, 11):
        c.rect(x, 3, x, 12, "#55575a")


@art("machines_19", "machines_20")
def tank_wall(c, i):
    sheet(c, PALE, True, 4 if i else 8)


@art("machines_35", "machines_51")
def tank_valve(c, i):  # a hand wheel on a flange
    sheet(c, PALE, True, 4 if i else 8)
    c.rect(3, 3, 12, 12, "#a9abad")
    c.frame(3, 3, 12, 12, "#bfc1c3", "#8f9194")
    c.glyph(4, 4, ("..####..", ".#.##.#.", "#..##..#", "########", "########", "#..##..#", ".#.##.#.", "..####.."),
            {"#": "#55575a"})
    c.rect(7, 7, 8, 8, "#8f9194")


@art("machines_36", "machines_21", "machines_37", "machines_53", "machines_52")
def tank_glass(c, i):
    """All four edges, the top end, the middle, the bottom end, and no edge at all."""
    top, bottom, sides = i in (0, 1), i in (0, 3), i < 4
    if sides:
        c.rect(0, 0, 0, 15, "#c4c6c8")
        c.rect(15, 0, 15, 15, "#a4a6a8")
    if top:
        c.rect(0, 0, 15, 0, "#c4c6c8")
        c.glyph(1, 1, ("##..........##", "#............#"), {"#": "#b4b6b8"})
    if bottom:
        c.rect(0, 15, 15, 15, "#a4a6a8")
        c.glyph(1, 13, ("#............#", "##..........##"), {"#": "#b4b6b8"})
    if sides:  # glints on the pane
        for x, y in ((4, 6), (5, 5), (6, 4), (9, 11), (10, 10)):
            c.dot(x, y, "#f4f8f8")


OVEN = ("#96a5a0", "#8a9994", "#7d8c87")


def oven_metal(c):
    for y in range(16):
        for x in range(16):
            c.dot(x, y, OVEN[(0, 0, 1, 1, 2, 1)[(x + 2 * y) // 8 % 6]])


@art("machines_226", "machines_243")
def oven_panel(c, i):
    oven_metal(c)
    if i:
        for x in (2, 12):
            for y in (2, 4, 6):
                c.rect(x, y, x + 1, y, "#3d4643")


@art("machines_224", "machines_225", "machines_240", "machines_241")
def oven_door(c, i):  # quarters of one double-size door: top left, top right, bottom left, bottom right
    oven_metal(c)
    left, top = i % 2 == 0, i < 2
    x, y = (2 if left else 13), (2 if top else 13)
    line = "#5e6c67"
    c.rect(min(x, 15 if left else 0), y, max(x, 15 if left else 0), y, line)
    c.rect(x, min(y, 15 if top else 0), x, max(y, 15 if top else 0), line)
    c.rect(0 if left else 14, 5 if top else 9, 1 if left else 15, 6 if top else 10, line)  # hinge
    if left:
        c.rect(12, 14 if top else 0, 13, 15 if top else 1, line)  # handle


# ---- ovens, wood, anchors --------------------------------------------------------------------------------------

SANDY = (("#bd9263", "#b08656", "#a67c4e"), "#7f5c36")
INFERNAL = (("#4b4043", "#43393c", "#53474a"), "#2b2426")


@art("machines_170", "machines_171", "machines_172", "machines_215", "machines_216", "machines_217")
def furnace(c, i):
    tones, joint = SANDY if i < 3 else INFERNAL
    bricks(c, tones, joint)
    if i % 3:
        c.frame(2, 4, 13, 10, shade(joint, .8), shade(tones[0], 1.2))
        c.rect(3, 5, 12, 9, "#3a342c" if i < 3 else "#1c1a1b")
        if i % 3 == 2:
            c.rect(3, 5, 12, 9, FIRE[1])
            for x in range(3, 13):
                for y in range(5, 10):
                    c.dot(x, y, FIRE[(3, 2, 1, 2, 3, 1, 2)[(x * 3 + y * 5 + x * y) % 7]])


@art("machines_213", "machines_214")
def water_tank(c, i):
    if i:
        planks(c, "#6b4824")
        return
    for x in range(16):
        for y in range(16):
            c.dot(x, y, "#3e2812" if x % 4 == 3 else shade("#74502a", (1.06, .95, 1)[(x + y // 3) % 3]))
    c.rect(0, 5, 15, 10, "#7d4637")  # iron hoop, rust red
    c.rect(0, 5, 15, 5, "#97594a")
    c.rect(0, 10, 15, 10, "#5c3226")
    for x in (2, 13):
        c.rect(x, 7, x, 8, "#4c281f")


@art("machines_234", "machines_236", "machines_235")
def feed_station(c, i):
    planks(c, "#b08d57")
    border(c, "#7e6238", "#644c29")
    if i == 2:
        c.frame(2, 2, 13, 9, "#4a3c26", "#5c4a2e")
        c.rect(3, 3, 12, 8, "#14110b")
        for x in range(3, 13):
            for y in range(5 + (x * 5 % 7 < 2), 9):
                c.dot(x, y, ("#d8cf4a", "#b7ab2f", "#948620")[(x * 2 + y * 3) % 5 % 3])


def obsidian(c):
    speckle(c, OBSIDIAN, weights=(5, 5, 3, 1))


def gems(c, lit):
    hi, mid, low = ("#b8f7ec", "#4fd8c4", "#1f8f84") if lit else ("#a4f29a", "#1fae24", "#0b6612")
    for x in (0, 13):
        for y in (0, 13):
            c.glyph(x, y, ("hmm", "mml", "mll"), {"h": hi, "m": mid, "l": low})


def pearl(c, x, y, tones, size=8):
    hi, mid, low, rim = tones
    mid_ = (size - 1) / 2
    for j in range(size):
        for i in range(size):
            r = math.hypot(i - mid_, j - mid_) / (size / 2)
            if r <= 1:
                lit = math.hypot(i - mid_ * .6, j - mid_ * .6) / size
                c.dot(x + i, y + j, rim if r > .82 else hi if lit < .16 else mid if lit < .4 else low)


TEAL, CRIMSON = ("#8fe8cf", "#2f927c", "#1a5e50", "#0b2f2a"), ("#ee9aa0", "#a82236", "#6c1020", "#32060e")


@art("machines_167", "machines_169", "machines_183", "machines_185")
def anchor_top(c, i):
    obsidian(c)
    gems(c, i % 2 == 1)
    pearl(c, 4, 4, CRIMSON if i < 2 else TEAL)


@art("machines_199", "machines_201")
def anchor_side(c, i):
    obsidian(c)
    gems(c, i == 1)
    c.glyph(3, 2, ("...yYYy...", "...Y..Y...", "...yYYo...", "....Yo....", "..yYYYYo..", "....Yo....", "....Yo....",
                   "y...Yo...y", "Yo..Yo..Yo", ".Yo.Yo.Yo.", "..yYYYYo..", "....oo...."),
            {"y": "#ffe45a", "Y": "#f2c414", "o": "#b8860b"})
    gem = ("#4fd8c4", "#1f8f84") if i else ("#1fae24", "#0b6612")
    c.rect(7, 3, 7, 3, gem[0])
    c.rect(8, 3, 8, 3, gem[1])


@art("machines_184", "machines_200")
def sentinel(c, i):
    if i:
        obsidian(c)
        for x, y in ((7, 1), (7, 13), (1, 7), (13, 7)):
            c.rect(x, y, x + 1, y + 1, "#f2c414")
            c.dot(x + 1, y + 1, "#b8860b")
        c.frame(4, 4, 11, 11, OBSIDIAN[3], OBSIDIAN[0])
        return
    speckle(c, OBSIDIAN, (4, 0, 11, 10), (5, 5, 3, 1))
    speckle(c, OBSIDIAN, (0, 11, 15, 15), (5, 5, 3, 1))
    c.rect(0, 11, 15, 11, OBSIDIAN[3])
    pearl(c, 5, 1, TEAL, 6)


# ---- detectors: a material, and on its sensing face a lamp -------------------------------------------------------

def tiles(c):
    for y in range(16):
        for x in range(16):
            c.dot(x, y, "#6c6e70" if y in (7, 15) or x == (10 if y < 7 else 5) else
                  "#a4a6a8" if y in (0, 8) else "#909294")


def slab(c):
    for y in range(16):
        c.rect(0, y, 15, y, ("#c0c2c3", "#b2b4b5", "#b2b4b5", "#b2b4b5", "#b2b4b5", "#a8aaab", "#989a9b", "#808283")[y % 8])


def mossy(c, edge=True):
    bricks(c, ("#8b8d8c", "#7f8180", "#868887"), "#5b5d5c", 8, 8)
    for _ in range(9):
        x, y = c.rng.randrange(16), c.rng.randrange(16)
        for _ in range(7):
            c.dot(x % 16, y % 16, c.rng.choice(("#5f7a3a", "#6d8a45", "#4f6a30")))
            x, y = x + c.rng.choice((-1, 0, 1)), y + c.rng.choice((0, 0, 1))


def tnt(c):
    planks(c, "#b08d57")
    c.rect(1, 5, 14, 10, "#cfae78")
    c.glyph(2, 5, ("###.#.#.###", ".#..###..#.", ".#..###..#.", ".#..#.#..#.", ".#..#.#..#."), {"#": "#a8231a"})


def wool(c):
    for y in range(16):
        for x in range(16):
            c.dot(x, y, ("#f0f0ee", "#e2e2e0", "#d2d2d0", "#e8e8e6")[((x + (y // 2) * 3) // 2 + y) % 4])


def clay_face(c):
    c.rect(0, 0, 15, 15, "#94512f")
    for y in range(16):
        for x in range(16):
            r = math.hypot((x - 7.5) / 5, (y - 7.5) / 5.5)
            if r < 1:
                c.dot(x, y, "#b5683f" if r > .7 else "#bf744a")
            elif (x * 5 + y * 3) % 9 == 0:
                c.dot(x, y, "#874728")


def reds(c):
    bricks(c, ("#9c5a48", "#915040", "#a56250"), "#b3a79f", 8, 4, False)


DETECTORS = {  # side cell: (side, sensing face or None for the same material)
    13: (lambda c: planks(c, "#6e4a1c", 8), None), 29: (lambda c: bricks(c, ("#838586", "#777979", "#7d7f80"), "#5f6162", 8, 3), None),
    45: (tiles, None), 61: (mossy, None), 77: (cobble, None), 93: (slab, None), 109: (tnt, lambda c: planks(c, "#b08d57")),
    125: (lambda c: bark(c, "#6b5232"), lambda c: log_end(c, "#b08d57", "#6b5232")), 141: (reds, None),
    157: (plate, None), 173: (lambda c: plate(c, PALE, "#9b9b99"), None),
    189: (lambda c: bark(c, "#33220f"), lambda c: log_end(c, "#b39458", "#33220f")),
    205: (lambda c: bricks(c, ("#3c1a1f", "#33151a", "#45202a"), "#1c0b0e"), None), 221: (wool, None),
    234: (lambda c: bricks(c, *INFERNAL), None), 237: (clay_face, None),
}


def detector(cell, side, face):
    @art(*(f"railcraft_{cell + k}" for k in range(3)))
    def draw(c, i):
        (side if i == 0 or face is None else face)(c)
        border(c, "#47433e", "#2f2c29")
        if i:
            c.frame(5, 5, 10, 10, "#c2c4c5", "#8d8f91")
            c.rect(6, 6, 9, 9, "#2b2c2e" if i == 1 else "#e41a12")
            c.dot(6, 6, "#45474a" if i == 1 else "#ff7a6a")


for _cell, (_side, _face) in DETECTORS.items():
    detector(_cell, _side, _face)


# ---- signals ---------------------------------------------------------------------------------------------------

@art("railcraft_42", "railcraft_55", "railcraft_56")
def housing(c, i):
    for y in range(16):
        for x in range(16):
            c.dot(x, y, "#2a2b2c" if (x + 2 * y) % 7 else "#313233")
    if i == 0:
        return
    c.rect(0, 0, 15, 0, "#3a3b3c")


@art(*(f"railcraft_{k}" for k in (57, 58, 59, 60, 73, 74, 75, 76)))
def lamp(c, i):
    colour = ("#46f01c", "#ffdc10", "#f51616", "#454647")[i % 4]
    y = 3 if i < 4 else 9
    c.rect(6, y, 9, y + 3, colour)
    c.rect(6, y, 7, y, shade(colour, 1.25))
    c.rect(6, y + 3, 9, y + 3, shade(colour, .82))


@art(*(f"railcraft_{k}" for k in range(89, 93)))
def box_led(c, i):
    c.dot(7, 6, ("#46f01c", "#ffdc10", "#f51616", "#454647")[i])


BOX, BOX_D, BOX_L = "#a3a4ab", "#74767c", "#b2b3ba"


def box_metal(c, x0, y0, x1, y1):
    for y in range(y0, y1 + 1):
        for x in range(x0, x1 + 1):
            c.dot(x, y, c.rng.choice((BOX, BOX, BOX, BOX_L, "#9b9ca3")))


@art("railcraft_88", "railcraft_104")
def box_side(c, i):
    c.rect(5, 0, 10, 0, BOX_D)
    box_metal(c, 2, 1, 13, 15)
    c.frame(2, 1, 13, 15, BOX_D)
    if i == 0:  # a door with its lamp and latch
        c.frame(4, 3, 11, 13, BOX_D)
        c.glyph(6, 5, (".#.", "###", ".#."), {"#": BOX_D})
        c.rect(9, 9, 9, 11, BOX_D)
    else:  # two cable sockets
        for y in (3, 9):
            c.frame(6, y, 9, y + 3, BOX_D)


@art("railcraft_101", "railcraft_117", "railcraft_119", "railcraft_120")
def box_top(c, i):
    box_metal(c, 2, 2, 13, 13)
    c.frame(2, 2, 13, 13, BOX_D)
    rows = (("...##...", "...##...", ".######.", "........", "........", ".######.", "...##...", "...##..."),  # capacitor plates
            ("........", ".######.", ".######.", ".##..##.", ".##..##.", ".######.", ".######.", "........"),  # relay block
            ("###..###", "##....##", "#.#..#.#", "........", "........", "#.#..#.#", "##....##", "###..###"),  # arrows out
            ("#.#..#.#", ".##..##.", "###..###", "........", "........", "###..###", ".##..##.", "#.#..#.#"))[i]  # arrows in
    c.glyph(4, 4, rows, {"#": BOX_D})


@art("railcraft_135")
def box_cap(c, i):
    c.rect(5, 5, 10, 10, "#75777a")
    c.frame(5, 5, 10, 10, "#7e8083", "#6b6d70")


@art("railcraft_103", "railcraft_136")
def concrete(c, i):
    if i:
        box_metal(c, 0, 0, 15, 15)
    else:
        speckle(c, ("#96989a", "#8f9193", "#888a8c"), weights=(2, 5, 1))


# ---- ores, walls, bricks, metal ----------------------------------------------------------------------------------

@art("railcraft_1", "railcraft_17")
def ore(c, i):  # shards over the host stone, which the model draws beneath
    hi, mid, low = (("#fff08a", "#f2d23c", "#c9a21e"), ("#ffffff", "#e6e8ec", "#b9bdc6"))[i]
    for x, y in ((2, 3), (8, 2), (11, 5), (4, 7), (8, 8), (1, 11), (12, 10), (6, 12), (10, 13)):
        shape = c.rng.choice((("hm.", "mml"), ("hmm", ".ml"), (".hm", "mml"), ("hm", "ml", ".l")))
        c.glyph(x, y, shape[:15 - y], {"h": hi, "m": mid, "l": low})
        if x > 12:
            c.rect(15, 0, 15, 15, None)


@art("railcraft_37")
def obsidian_wall(c, i):
    obsidian(c)


@art("railcraft_66")
def snow_wall(c, i):
    speckle(c, ("#ffffff", "#f4f9fa", "#e6f0f3"), weights=(3, 5, 2))


@art("railcraft_67")
def ice_wall(c, i):
    for y in range(16):
        for x in range(16):
            k = (x + y) % 16
            c.dot(x, y, "#c4dafc" if k in (4, 5) or (k == 11 and x > 6) else "#93b6f4" if (x * 3 + y) % 9 else "#86aaec")


@art("railcraft_100")
def mossy_wall(c, i):
    mossy(c)


@art("railcraft_213")
def chiseled_wall(c, i):  # nested square rings cut in one block
    speckle(c, ("#7e8080", "#777979", "#737575"))
    c.frame(0, 0, 15, 15, "#949696", "#565858")
    c.frame(3, 3, 12, 12, "#565858", "#949696")
    c.frame(5, 5, 10, 10, "#949696", "#565858")


@art("railcraft_229", "railcraft_230")
def sandstone_wall(c, i):
    speckle(c, ("#dcd1a0", "#d8cb98", "#d2c490"))
    c.rect(0, 0, 15, 1, "#e6dcb0")
    c.rect(0, 14, 15, 15, "#c0b07a")
    if i == 0:  # chiseled: a sun between two bands
        c.rect(0, 3, 15, 3, "#b3a26c")
        c.rect(0, 12, 15, 12, "#b3a26c")
        c.glyph(4, 4, ("...##...", ".#....#.", "...##...", "#.####.#", "#.####.#", "...##...", ".#....#.", "...##..."),
                {"#": "#a8965e"})


@art("railcraft_214", "railcraft_215")
def brick_block(c, i):
    bricks(c, *(SANDY, INFERNAL)[i])


@art("railcraft_180")
def steel_block(c, i):
    sheet(c, ("#b4b6b8", "#a2a4a6", "#85878a"), True, 4)
    c.frame(0, 0, 15, 15, "#bfc1c3", "#7a7c7f")


@art("railcraft_227")
def crushed_obsidian(c, i):
    for y in range(16):
        for x in range(16):
            c.dot(x, y, OBSIDIAN[(0, 2, 1, 3, 0, 1, 2)[(x * 3 + y * 5 + (x * y) % 5) % 7]])


@art("railcraft_87")
def wood_post(c, i):
    bark(c, "#2e1d0c")


POSTS = {169: "#8a4418", 240: "#222324", 241: "#6d0804", 242: "#1f5204", 243: "#6b2c04", 244: "#0c1f58", 245: "#551058",
         246: "#045054", 247: "#a2a4a6", 248: "#58595a", 249: "#97346f", 250: "#6b9238", 251: "#a09404", 252: "#0c5488",
         253: "#860860", 254: "#bb5404", 255: "#e0e0e0"}


@art(*(f"railcraft_{k}" for k in POSTS))
def metal_post(c, i):  # painted steel, chipped
    base = list(POSTS.values())[i]
    for y in range(16):
        for x in range(16):
            run = (x // 3 + y * 5 + (y // 2) * 3) % 7
            c.dot(x, y, shade(base, 1.12 if run == 0 else .9 if run == 4 else 1))


# ---- cart parts ------------------------------------------------------------------------------------------------

@art("cart_energy_side", "cart_energy_top")
def energy_cart(c, i):
    bricks(c, ("#838586", "#777979", "#7d7f80"), "#5f6162", 8, 3) if i == 0 else plate(c, rivet=GREY[1])
    border(c)
    c.frame(5, 5, 10, 10, "#c2c4c5", "#8d8f91")
    c.rect(6, 6, 9, 9, "#e41a12")
    c.dot(6, 6, "#ff7a6a")


@art("cart_gift_side", "cart_gift_top")
def gift(c, i):  # red paper with a green ribbon and, on top, its bow
    for y in range(16):
        for x in range(16):
            c.dot(x, y, "#b82a3c" if (x + y) % 6 else "#cc4a58")
    for a, tone in ((6, "#3fa858"), (7, "#2f8f48"), (8, "#2f8f48"), (9, "#1f6e36")):
        c.rect(a, 0, a, 15, tone)
        if i:
            c.rect(0, a, 15, a, tone)
    if i:
        c.glyph(3, 4, (".gg....gg.", "gddg..gddg", "gdddggdddg", ".gggddggg.", ".gggddggg.", "gdddggdddg", "gddg..gddg", ".gg....gg."),
                {"g": "#5cc474", "d": "#237a3c"})
    c.frame(0, 0, 15, 15, "#cc4a58", "#8c1c2c")


@art("cart_tank_side", "cart_tank_top")
def tank_cart(c, i):
    frame = ("#8f1512", "#5f0c0a")
    c.frame(0, 0, 15, 15, *frame)
    if i == 0:  # a level scale on each side of the glass
        for y in range(2, 14, 2):
            wide = 3 if y % 4 == 2 else 1
            c.rect(1, y, wide, y, frame[0])
            c.rect(15 - wide, y, 14, y, frame[1])
        for x, y in ((6, 11), (7, 10), (8, 9), (9, 5), (10, 4)):
            c.dot(x, y, "#f4f8f8")
        return
    c.frame(3, 3, 12, 12, *frame)
    c.rect(4, 4, 11, 11, "#a2a4a6")
    c.glyph(5, 5, (".####.", "#.##.#", "######", "######", "#.##.#", ".####."), {"#": "#5f6164"})


def bogey_plate(c):
    c.rect(0, 0, 15, 15, YEL)
    c.frame(0, 0, 15, 15, "#ffe04a", "#b98d06")
    c.frame(1, 1, 14, 14, YEL, "#d6aa08")


CORNERS = ((3, 3), (10, 3), (3, 10), (10, 10))


@art("cart_track_relayer_224", "cart_track_relayer_225", "cart_track_relayer_226", "cart_undercutter_208")
def work_cart(c, i):
    bogey_plate(c)
    for x, y in CORNERS:
        if i == 3:  # undercutter: bolted feet
            c.rect(x, y, x + 2, y + 2, "#8f9194")
            c.rect(x, y, x + 1, y + 1, "#b4b6b8")
            continue
        c.rect(x, y, x + 2, y + 2, "#c4c6c8")  # relayer: rail clamps, turning
        c.rect(x + (0, 1, 2)[i], y, x + (0, 1, 2)[i], y + 2, HOLE)


@art("cart_track_relayer_base", "cart_undercutter_base")
def light_base(c, i):
    speckle(c, ("#e6e6e4", "#dededc", "#d4d4d2"), weights=(2, 5, 1))


@art("cart_track_relayer_light_off", "cart_track_relayer_light_on", "cart_undercutter_light_off", "cart_undercutter_light_on")
def beacon(c, i):
    on = i % 2
    c.rect(6, 6, 9, 9, "#f02010" if on else "#5c0f0c")
    c.rect(7, 7, 8, 8, "#ffd23a" if on else "#4a0a08")
    c.dot(7, 7, "#fff6c0" if on else "#7a1a16")


@art("creosote_still", "steam_still")
def fluid(c, i):
    base = ("#6d6a02", "#909294")[i]
    for y in range(16):
        for x in range(16):
            w = math.sin((x + 3 * math.sin(y * math.pi / 8)) * math.pi / 8) + math.cos(y * math.pi / 4)
            c.dot(x, y, shade(base, 1.07 if w > 1 else .95 if w < -1 else 1))
