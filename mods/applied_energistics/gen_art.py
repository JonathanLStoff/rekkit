#!/usr/bin/env python3
"""Draw applied_energistics' own textures and screens: writes art/, which `make art` and scripts/gui_art.py render.

Everything is drawn from shapes and colours written here. No original texture is ever read, so the results
are our own art and not a recoloured copy.

    python gen_art.py [name-regex]
"""
import json
import math
import sys
from pathlib import Path

MOD = Path(__file__).resolve().parent
sys.path.insert(0, str(MOD.parents[1] / "scripts"))
from pixel_art import art, cobble, record, shade, write  # noqa: E402

# colour: (main, light, screen glass, unlit core, unlit sheath)
COLOURS = {
    "blue": ("#4a44f0", "#5cc0f4", "#cdeafc", "#1612b0", "#2470a0"),
    "black": ("#3a3a3c", "#8c8c8e", "#e6e6e8", "#121214", "#2c2c30"),
    "white": ("#d6d6d6", "#f6f6f6", "#ffffff", "#5e5e60", "#8a8a8c"),
    "brown": ("#74482e", "#c09a80", "#d8ae92", "#2c1408", "#5a3a24"),
    "red": ("#ee0a40", "#ff8cc4", "#ffeef0", "#4c0214", "#84143c"),
    "yellow": ("#f09a48", "#fbe34a", "#fff2c4", "#a04c1c", "#8f8a06"),
    "green": ("#7cf23c", "#e8ff8a", "#dcffd2", "#268006", "#7c8c08"),
}
RIM, RIM_D = "#403a30", "#2c2822"
CASE = ("#aeaeae", "#9c9c9c", "#868686")
QUARTZ = ("#f2f8ff", "#c0d6f4", "#8aa8d8", "#3c4a66")
HANDLE = ("#8c683a", "#644626", "#36260f")


def case(c, tones=CASE):
    c.rect(1, 1, 14, 14, tones[1])
    c.frame(1, 1, 14, 14, tones[0], tones[2])
    c.frame(0, 0, 15, 15, RIM, RIM_D)


def dark_side(c):
    """The machine casing seen from the side: a lit lid over a shaded body."""
    for y in range(1, 15):
        c.rect(1, y, 14, y, shade("#8a8a8a", 1.0 - .045 * y))
    c.rect(1, 1, 14, 1, "#9c9c9c")
    c.frame(0, 0, 15, 15, RIM, RIM_D)


# ---- cables: the model shows the middle cross only -----------------------------------------------------------------

def cable(c, core, sheath, spark=None):
    for t in range(16):
        for a, col in ((6, sheath), (7, core), (8, core), (9, sheath)):
            c.dot(t, a, shade(col, .86) if a == 9 else col)
            c.dot(a, t, shade(col, .86) if a == 9 else col)
    c.rect(7, 7, 8, 8, core)
    if spark:
        for t in (1, 5, 10, 14):
            c.dot(t, 7, spark)
            c.dot(7, t, spark)


@art(*(f"{n}_cable" for n in COLOURS))
def lit_cable(c, i):
    main, light, glass, *_ = list(COLOURS.values())[i]
    cable(c, main, light, glass)


@art(*(f"dark_cable_{n}" for n in COLOURS))
def dark_cable(c, i):
    *_, core, sheath = list(COLOURS.values())[i]
    cable(c, core, sheath)


@art("cable_run", "cable_sheath")
def covered_cable(c, i):
    c.rect(0, 0, 15, 15, "#55565a")
    if i == 0:  # a straight run: bright conduits either side of the covered core
        for x, tone in ((1, "#e8e8e8"), (2, "#ffffff"), (5, "#77787c"), (6, "#96979b"), (7, "#aeafb3"), (8, "#aeafb3"),
                        (9, "#96979b"), (10, "#77787c"), (13, "#ffffff"), (14, "#e8e8e8")):
            c.rect(x, 0, x, 15, tone)
        return
    for t in range(16):
        for a, tone in ((5, "#77787c"), (6, "#96979b"), (7, "#aeafb3"), (8, "#aeafb3"), (9, "#96979b"), (10, "#77787c")):
            c.dot(a, t, tone)
            if not 5 <= t <= 10:
                c.dot(t, a, tone)
    c.frame(5, 5, 10, 10, "#c4c5c9", "#77787c")
    c.rect(6, 6, 9, 9, "#3a3b3e")
    for x in (2, 12):
        for y in (2, 12):
            c.rect(x, y, x + 1, y + 1, "#f4f4f4")


# ---- screens in seven colours ----------------------------------------------------------------------------------------

def bezel(c, main, light, corners=True):
    c.frame(0, 0, 15, 15, RIM, RIM_D)
    c.rect(1, 1, 14, 14, shade(main, .8))
    c.frame(1, 1, 14, 14, main, shade(main, .72))
    if corners:
        for x in (1, 13):
            for y in (1, 13):
                c.rect(x, y, x + 1, y + 1, light)


@art(*(f"{n}_storage_monitor{u}" for n in COLOURS for u in ("", "_upgraded")))
def storage_monitor(c, i):
    main, light, glass, *_ = list(COLOURS.values())[i // 2]
    bezel(c, main, light, i % 2 == 0)
    c.frame(2, 2, 13, 13, light, shade(light, .8))
    c.rect(3, 3, 12, 12, glass)
    c.rect(3, 12, 12, 12, shade(glass, .93))
    if i % 2:  # the upgrade that hands items out: a slim frame with notches half way
        for k in (7, 8):
            for x, y in ((k, 1), (k, 14), (1, k), (14, k)):
                c.dot(x, y, light)


@art(*(f"{n}_crafting_monitor" for n in COLOURS))
def crafting_monitor(c, i):
    main, light, glass, *_ = list(COLOURS.values())[i]
    bezel(c, main, light)
    c.rect(2, 2, 13, 13, main)
    c.frame(3, 3, 8, 6, glass)  # the item being made, then its list of parts
    c.rect(4, 4, 7, 5, light)
    c.rect(10, 3, 12, 3, glass)
    c.rect(10, 5, 12, 5, glass)
    for y, x1 in ((8, 12), (10, 11), (12, 12)):
        c.rect(3, y, x1, y, glass)


def keys(c, x0, y0, step, colour, size=2):
    for x in range(3):
        for y in range(3):
            c.rect(x0 + step * x, y0 + step * y, x0 + step * x + size - 1, y0 + step * y + size - 1, colour)


@art(*(f"{n}_crafting_terminal" for n in COLOURS))
def crafting_terminal(c, i):
    main, light, glass, *_ = list(COLOURS.values())[i]
    bezel(c, main, light)
    c.frame(2, 2, 13, 13, glass)
    c.rect(3, 3, 12, 12, shade(main, .9))
    keys(c, 4, 4, 3, light)


@art(*(f"{n}_terminal" for n in COLOURS))
def terminal(c, i):
    main, light, glass, *_ = list(COLOURS.values())[i]
    bezel(c, main, light, False)
    c.rect(1, 1, 11, 14, main)
    keys(c, 2, 3, 3, glass)
    for x in range(3):
        c.rect(2 + 3 * x, 12, 3 + 3 * x, 13, glass)
    c.rect(12, 1, 13, 14, light)  # the scroll bar and its grip
    c.rect(12, 3, 13, 5, glass)


# ---- casings --------------------------------------------------------------------------------------------------------

@art("block_top", "block_bottom", "block_side")
def block(c, i):
    if i == 2:
        return dark_side(c)
    case(c)
    if i == 1:
        c.rect(2, 2, 13, 13, "#303032")
        c.frame(2, 2, 13, 13, "#262628", "#3e3e40")


@art("chest_front", "chest_side", "chest_top", "chest_top_cell")
def chest(c, i):
    if i < 2:
        c.rect(0, 0, 15, 15, "#4a4a4b")
        for y in range(5, 15):
            c.rect(1, y, 14, y, shade("#4e4e4f", 1.0 - .015 * y))
        c.rect(1, 1, 14, 3, "#7c7c7d")
        c.rect(1, 1, 14, 1, "#8e8e8f")
        c.rect(1, 4, 14, 4, "#29292a")
        c.frame(0, 0, 15, 15, RIM, RIM_D)
        if i == 0:
            c.rect(7, 3, 8, 5, "#1c1c1d")
            c.dot(7, 3, "#56c4f4")
        return
    case(c)
    c.rect(3, 3, 8, 6, "#1c1c1d")  # the cell bay and its light
    c.rect(4, 4, 7, 5, "#c01020" if i == 2 else "#28d418")
    c.dot(4, 4, "#f07078" if i == 2 else "#a8ff90")
    c.glyph(10, 3, (".w.", "wkw", ".w."), {"w": "#f2f2f2", "k": "#2a2a2b"})


@art(*(f"controller_front_{k}" for k in range(6)))
def controller(c, i):
    dark_side(c)
    c.rect(2, 2, 5, 12, "#0e0e0f")
    c.frame(2, 2, 5, 12, "#1e1e1f", "#5e5e5f")
    for n, tone in enumerate(("#f0280c", "#f07a10", "#f6d21c", "#a4e81c", "#22d42c")[:i]):
        c.rect(3, 10 - 2 * n, 4, 11 - 2 * n, tone)
        c.rect(3, 11 - 2 * n, 4, 11 - 2 * n, shade(tone, .8))


@art("drive_front", "drive_side")
def drive(c, i):
    case(c, ("#8c8c8d", "#747475", "#606061"))
    if i:
        for x in (3, 9):
            c.rect(x, 2, x + 3, 12, "#0f0f10")
            c.rect(x + 3, 2, x + 3, 12, "#3a3a3b")
        return
    for y in (2, 5, 8, 11):
        for x in (2, 8):
            c.rect(x, y, x + 5, y + 1, "#b8b8b9")
            c.rect(x, y + 1, x + 5, y + 1, "#8f8f90")
            c.dot(x + 4, y, "#28e018")
    c.rect(2, 13, 13, 13, "#4a4a4b")


@art("containment_wall", "containment_wall_complete", "heat_vent", "heat_vent_complete", "crafting_cpu")
def chamber(c, i):
    if i == 0:
        case(c)
        for y in range(16):
            for x in range(16):
                r = math.hypot(x - 7.5, y - 7.5)
                if r < 4.2:
                    c.dot(x, y, "#34465c" if r > 3.4 else "#bfe6ff" if x + y < 12 else "#5aa8ec" if x + y < 17 else "#2f74c4")
    elif i == 1:
        tones = ("#6a6a6b", "#8c8c8d", "#a6a6a7", "#b8d8f0", "#8cc8f4", "#58b0f0", "#58b0f0", "#58b0f0")
        for y in range(16):
            c.rect(0, y, 15, y, tones[min(y, 15 - y)])
        c.rect(0, 7, 15, 7, "#c8ecff")
    elif i < 4:
        c.rect(0, 0, 15, 15, "#6e6e6f")
        for y in range(0, 16, 2):
            c.rect(0, y, 15, y, "#a8a8a9")
        c.rect(7, 0, 8, 15, "#2c2c2d")
        for y in range(1, 16, 4):
            c.rect(7, y, 8, y + 1, "#c4c4c5")
        if i == 2:
            c.frame(0, 0, 15, 15, RIM, RIM_D)
    else:
        case(c, ("#d2d2d3", "#c0c0c1", "#a4a4a5"))
        c.rect(1, 6, 14, 9, "#78787a")
        c.rect(6, 1, 9, 14, "#78787a")
        c.rect(1, 7, 14, 8, "#909092")
        c.rect(7, 1, 8, 14, "#909092")
        c.frame(5, 5, 10, 10, "#a8a8aa", "#5a5a5c")
        c.rect(6, 6, 9, 9, "#58b0f0")
        c.rect(6, 6, 7, 7, "#c8ecff")


@art("interface", "io_port_side", "io_port_top", "pattern_encoder_top", "pattern_provider_side", "preformatter_top", "wireless_access_point")
def machine(c, i):
    if i == 1:
        dark_side(c)
        for y in (3, 9):
            c.frame(3, y, 12, y + 3, "#8e8e8f", "#4c4c4d")
            c.rect(4, y + 1, 11, y + 2, "#161617")
            c.dot(11, y + 1, "#58b0f0")
        return
    case(c)
    if i == 0:
        for k, tone in ((3, "#4c4c4d"), (4, "#5c5c5d"), (5, "#3c3c3d"), (6, "#8a8a8b")):
            c.rect(k, k, 15 - k, 15 - k, tone)
        c.rect(7, 7, 8, 8, "#c4c4c5")
    elif i == 2:
        c.rect(2, 2, 13, 13, "#8a8a8b")
        for x in range(3, 13, 3):
            for y in (3, 7, 11):
                c.rect(x, y, x, y + 1, "#1c1c1d")
                c.dot(x + 1, y, "#58b0f0")
    elif i in (3, 4):
        c.rect(2, 2, 13, 13, "#626263")
        if i == 4:
            for k in range(2, 14, 2):
                for x, y in ((k, 2), (2, k), (k + 1, 13), (13, k + 1)):
                    c.dot(x, y, "#38383a")
        c.frame(3, 3, 12, 12, "#48484a", "#7c7c7e")
        keys(c, 4, 4, 3, "#e2e2e3")
    elif i == 5:
        for k in range(2, 14):  # four tensioned arms hold the cell
            for x in (k, 15 - k):
                c.dot(x, k, "#3e3e40")
        c.frame(5, 4, 10, 11, "#5e5e60", "#3a3a3c")
        c.rect(6, 5, 9, 10, "#1b6cc4")
        c.rect(7, 6, 8, 9, "#58b0f0")
        c.dot(7, 6, "#c8ecff")
    else:
        c.rect(2, 2, 13, 13, "#6c6c6e")
        c.rect(4, 4, 11, 11, "#4e4e50")
        c.frame(5, 5, 10, 10, "#8cd0f8", "#2f84cc")
        c.rect(6, 6, 9, 9, "#48a4ec")
        c.rect(7, 7, 8, 8, "#d8f4ff")


def stone(c, tones=("#8a8a8a", "#7c7c7c", "#707070")):
    """Weathered stone: short flat flecks in rows."""
    for y in range(16):
        x = 0
        while x < 16:
            n, tone = c.rng.choice((1, 2, 3, 4)), c.rng.choice(tones)
            c.rect(x, y, min(15, x + n - 1), y, tone)
            x += n


@art("grindstone_bottom", "grindstone_side", "grindstone_front", "grindstone_top")
def grindstone(c, i):
    if i < 3:
        cobble(c, ("#7e7e7e", "#707070", "#646464"), "#4a4a4a")
        c.frame(0, 0, 15, 15, "#5c5c5c", "#3e3e3e")
        if i == 2:  # where the dust falls out
            c.rect(4, 9, 11, 12, "#0c0c0c")
            c.rect(4, 13, 11, 13, "#8c8c8c")
        return
    stone(c, ("#a6a6a6", "#9a9a9a", "#8e8e8e"))
    c.frame(0, 0, 15, 15, "#5c5c5c", "#3e3e3e")
    for y in range(1, 15):
        for x in range(1, 15):
            r = math.hypot(x - 7.5, y - 7.5)
            if 5.4 < r < 6.3:
                c.dot(x, y, "#7c7c7c")
            elif r < 2.6:
                c.dot(x, y, "#101010" if r < 1.7 else "#5a5a5a")


@art("quartz_ore")
def quartz_ore(c, i):
    stone(c)
    for x, y in ((2, 2), (9, 4), (4, 9), (11, 11)):
        c.glyph(x, y, ("..hm", ".hml", "hmml", "mll."), dict(zip("hml", QUARTZ)))


@art("crank")
def crank(c, i):
    for y in range(16):
        for x in range(16):
            c.dot(x, y, "#a07c46" if x % 5 == 4 else ("#b8925a", "#b08a52", "#bc9860")[(x // 5 + y // 6) % 3])


@art("torch_lit", "torch_unlit")
def torch(c, i):  # the model reads columns 6-9, rows 6-12
    on = i % 2 == 0
    c.rect(7, 9, 8, 12, "#8f9296")
    c.rect(8, 9, 8, 12, "#6c6f73")
    c.rect(7, 7, 8, 8, "#ffd23a" if on else "#5c1612")
    if on:
        c.dot(7, 7, "#fff2b0")
        for x, y in ((7, 6), (8, 6), (6, 7), (9, 7), (6, 8), (9, 8)):
            c.dot(x, y, "#f0380c")
    else:
        c.dot(8, 8, "#3a0c0a")


# ---- items ------------------------------------------------------------------------------------------------------------

def item(*names):
    return art(*(f"item/{n}" for n in names))


@item("basic_processor", "advanced_processor", "basic_processor_assembly", "advanced_processor_assembly")
def processor(c, i):
    gem = (("#fff0a0", "#f0b81c", "#a87008"), ("#d8fff4", "#4cc8ac", "#1a7c68"))[i % 2]
    legs = ("#f0c040", "#a8e4d8")[i % 2]
    if i < 2:
        for k in range(4, 12, 2):
            for x, y, dx, dy in ((k, 2, 0, 1), (k, 12, 0, 1), (2, k, 1, 0), (12, k, 1, 0)):
                c.dot(x, y, legs)
                c.dot(x + dx, y + dy, shade(legs, .75))
        c.rect(4, 4, 11, 11, "#4c1412" if i == 0 else "#2f3a3c")
        c.frame(4, 4, 11, 11, "#6c2420" if i == 0 else "#4a5a5c", "#2c0a08" if i == 0 else "#1c2426")
    else:  # not yet cut: the die on its round wafer
        for y in range(16):
            for x in range(16):
                r = math.hypot(x - 7.5, y - 7.5)
                if r < 6.8:
                    c.dot(x, y, "#2a2422" if r > 5.9 else legs if (x + y) % 3 == 0 and r > 3.5 else "#4c4442")
    c.rect(5, 5, 10, 10, gem[2])
    c.rect(6, 6, 9, 9, gem[1])
    c.rect(6, 6, 7, 7, gem[0])


def diamond(c, body, lid=None):
    """The outline of a storage cell or pattern: a tall lozenge plate."""
    hi, mid, lo = body
    for y in range(1, 15):
        w = min(y, 7) if y < 9 else 15 - y
        for x in range(8 - w, 8 + w):
            c.dot(x, y, "#2e2c2a" if x in (8 - w, 7 + w) else hi if x + y < 12 else mid if x + y < 19 else lo)


CELL = ("#b2b2b2", "#949494", "#747474")


@item("storage_cell_1k", "storage_cell_4k", "storage_cell_16k", "storage_cell_64k", "storage_cell_housing")
def storage_cell(c, i):
    diamond(c, CELL if i < 4 else ("#8e8e8e", "#767676", "#5e5e5e"))
    c.frame(5, 4, 10, 9, "#4e4c4a", "#3a3836")
    c.rect(6, 5, 9, 8, "#1c1b1a")
    tone = ("#e0602c", "#ecd81c", "#28dc20", "#38dcf0", None)[i]
    if tone:
        c.rect(7, 6, 8, 7, tone)
        c.dot(7, 6, shade(tone, 1.3))
        for k in range(i + 1):  # one bar a size
            c.dot(6 + k, 10, "#e8e8e8")
    c.dot(9, 12, "#28dc20" if tone else "#e02018")


@item("blank_pattern", "encoded_pattern")
def pattern(c, i):
    diamond(c, CELL)
    ink = "#58b0f0" if i else "#5a5856"
    for y, xs in ((4, (7, 8)), (6, (5, 7, 8, 10)), (8, (4, 6, 9, 11)), (10, (6, 7, 8, 9))):
        for x in xs:
            c.dot(x, y, ink)
    if i:
        c.rect(7, 7, 8, 8, "#d8f4ff")


@item("storage_segment", "storage_cell", "storage_block", "storage_cluster")
def component(c, i):
    # 1k cell part up to 64k: more memory tiles on a bigger ring
    lo, hi = ((3, 12), (4, 11), (1, 14), (1, 14))[i]
    mid = 7.5
    for y in range(lo, hi + 1):
        for x in range(lo, hi + 1):
            if math.hypot(x - mid, y - mid) < (hi - lo + 2) / 2 + .5:
                c.dot(x, y, "#9a9a9a" if x + y < 15 else "#7e7e7e")
    for k in range(lo, hi + 1):
        if math.hypot(k - mid, 0) > (hi - lo) / 2 - 2:
            for a in (7, 8):
                c.dot(k, a, "#343230")
                c.dot(a, k, "#343230")
    tiles = ([(6, 6)], [(7, 7)], [(4, 4), (10, 4), (4, 10), (10, 10)],
             [(x, y) for x in (4, 7, 10) for y in (4, 7, 10)])[i]
    for x, y in tiles:
        n = 3 if i == 0 else 1
        c.rect(x, y, x + n, y + n, "#38a8e8")
        c.dot(x, y, "#c8f0ff")


@item("conversion_matrix")
def matrix(c, i):
    for y in range(4, 12):
        for x in range(1, 15):
            if abs(y - 7.5) < 4.2 - max(0, abs(x - 7.5) - 3) * .6:
                c.dot(x, y, "#8a8a8a" if y < 8 else "#6a6a6a")
    c.rect(1, 7, 14, 8, "#3a3836")
    for x0, tone in ((2, "#f0a838"), (5, "#c8f060"), (7, "#c8f060"), (9, "#a8e8b0"), (12, "#68b8f0")):
        c.rect(x0, 7, x0 + 1, 8, tone)
    c.rect(5, 6, 10, 6, "#b8b8b8")


@item("entropy_accelerator", "vibration_catalyst")
def wand(c, i):
    hi, mid, lo = (("#c8f4ff", "#38b4ec", "#1868a8"), ("#fff070", "#f0a018", "#d83010"))[i]
    for y in range(16):
        for x in range(16):
            u, v = (x + y) / 2 - 6.5, (y - x) / 1.5
            r = math.hypot(u / 5, v / 3.4)
            if r < 1:
                c.dot(x, y, "#2c2a28" if r > .8 else lo if (r > .5) == (i == 0) else hi if r < .3 and i == 0 else mid)
    for k in range(4):
        c.dot(11 + k, 11 + k, "#8a8a8a")
        c.dot(12 + k, 11 + k, "#4a4846")


def heap(c, tones):
    hi, mid, lo, edge = tones
    for y, (a, b) in enumerate(((6, 9), (5, 11), (4, 12), (3, 12), (3, 13), (2, 13), (2, 13), (3, 12)), 5):
        for x in range(a, b + 1):
            k = (x * 5 + y * 7 + x * y) % 8
            c.dot(x, y, edge if x in (a, b) or y in (5, 12) else hi if k < 3 and x + y < 17 else lo if k > 5 or x + y > 19 else mid)


@item("flour", "gold_dust", "iron_dust", "quartz_dust")
def dust(c, i):
    heap(c, (("#ffffff", "#ececea", "#d2d2ce", "#b0b0aa"), ("#fff890", "#ecd424", "#b89c0c", "#6e5c04"),
             ("#f0eeec", "#c4c0bc", "#94908c", "#4e4a46"), QUARTZ)[i])


@item("silicon")
def silicon(c, i):
    for y in range(16):
        for x in range(16):
            r = math.hypot(x - 7.5, (y - 7.5) * .92)
            if r < 5.6:
                facet = (x // 3 * 3 + y // 3 * 5) % 4
                c.dot(x, y, "#26222a" if r > 4.8 else ("#847c8a", "#665e6c", "#746c7c", "#504a56")[facet])


@item("quartz_crystal")
def crystal(c, i):
    for y in range(16):
        for x in range(16):
            u, v = (x - 7.5) + (y - 7.5), (y - 7.5) - (x - 7.5)
            if abs(v) <= 6 and abs(u) + max(0, abs(v) - 3) <= 12 and abs(u) < 12:
                edge = abs(v) > 5 or abs(u) + max(0, abs(v) - 3) > 10.5
                c.dot(x, y, QUARTZ[3] if edge else QUARTZ[0] if v < -2 or abs(v - 1) < 1 else QUARTZ[1] if v < 2 else QUARTZ[2])


@item("quartz_fiber")
def fiber(c, i):
    c.rect(3, 6, 12, 9, "#dcebfa")
    c.frame(3, 6, 12, 9, "#f4faff", "#a4c0e4")
    for x in (4, 6, 8, 10):
        c.dot(x, 7 + x // 2 % 2, "#6c94cc")


def stick(c, x0, y0, n):
    for k in range(n):
        c.dot(x0 + k, y0 - k - 1, HANDLE[0])
        c.dot(x0 + k, y0 - k, HANDLE[1])
        c.dot(x0 + k + 1, y0 - k, HANDLE[2])


@item("quartz_pickaxe", "quartz_axe", "quartz_shovel", "quartz_hoe")
def tool(c, i):
    stick(c, 2, 13, (10, 10, 8, 10)[i])
    head = (("...oooooo.", "..ohhhhmmo", "...oooommo", ".......omo", "........ml", "........ml", "........ml", ".........o"),
            ("...oo....", "..ohho...", ".ohhmmo..", "ohhmmmmo.", ".ommmmmmo", "..oo.oml.", "......o.."),
            ("..ooo.", ".ohhmo", "ohhmmo", "ohmmlo", ".mllo.", "..oo.."),
            ("..oooooo.", ".ohhhmmmo", "..ooooomo", ".......lo", "........o"))[i]
    x, y = ((5, 0), (4, 1), (9, 1), (5, 1))[i]
    c.glyph(x, y, head, dict(zip("hmlo", QUARTZ)))


@item("quartz_sword")
def sword(c, i):
    for k in range(9):
        for dx, dy, t in ((5, 9, 0), (6, 9, 1), (6, 10, 2), (4, 9, 3), (7, 10, 3)):
            c.dot(dx + k, dy - k, QUARTZ[t])
    c.dot(15, 1, None)
    c.dot(15, 2, QUARTZ[3])
    c.glyph(2, 8, ("ml....", "oml...", ".oml..", "..oml.", "...oml", "....oo"), dict(zip("hmlo", QUARTZ)))
    c.glyph(1, 11, ("...h", "..hd", ".hd.", "hd.."), {"h": HANDLE[0], "d": HANDLE[2]})


@item("quartz_wrench")
def wrench(c, i):
    for k in range(6):
        for dx, t in ((0, 0), (1, 1), (2, 3)):
            c.dot(5 + k + dx, 11 - k, QUARTZ[t])
    c.glyph(10, 1, (".ho.", "hm..", "mm.h", ".mmm", "..lo"), dict(zip("hmlo", QUARTZ)))
    c.glyph(2, 10, ("oh..", "mmm.", "h.mm", "..ml", ".ol."), dict(zip("hmlo", QUARTZ)))


@item("quartz_cutting_knife")
def knife(c, i):
    for k in range(7):
        c.dot(7 + k, 8 - k, "#a8643c")
        c.dot(8 + k, 8 - k, "#7c4424")
        c.dot(8 + k, 9 - k, "#4a2610")
    c.glyph(2, 8, ("..ohhm", ".ohhmo", "ohhmo.", "ohmo..", "omo...", ".o...."), dict(zip("hmlo", QUARTZ)))


@item("wireless_access_terminal")
def handheld(c, i):
    c.glyph(5, 0, ("..b..", ".b.b.", "..B..", ".bBb.", "..g.."), {"b": "#58b0f0", "B": "#d8f4ff", "g": "#6a6a6a"})
    c.rect(3, 5, 12, 15, "#8e8e90")
    c.frame(3, 5, 12, 15, "#b4b4b6", "#4e4e50")
    c.rect(4, 6, 11, 14, "#6a6a6c")
    keys(c, 4, 6, 3, "#f0f0f0")


@item("wireless_booster", "wireless_receiver")
def antenna(c, i):
    if i:
        c.glyph(5, 1, ("..b...", ".bBb..", "bBBBb.", ".bBb..", "..b..."), {"b": "#38a8e8", "B": "#d8f4ff"})
        c.rect(7, 6, 7, 12, "#6e6c6a")
        c.glyph(2, 8, ("g.........g", "gg.......gg", ".gg.....gg.", "..ggggggg..", "...ddddd..."), {"g": "#8a8886", "d": "#4e4c4a"})
        return
    c.rect(3, 2, 12, 13, "#3a1212")
    c.frame(3, 2, 12, 13, "#5a5654", "#282624")
    for x in (4, 11):
        c.rect(x, 3, x, 12, "#7c1c18")
    for y in range(3, 13):
        w = 3 - abs(y - 7.5) * .6
        for x in range(5, 11):
            if abs(x - 7.5) < w + .6:
                c.dot(x, y, "#e4f6ff" if abs(x - 7.5) + abs(y - 7.5) < 2.2 else "#6cbcf0")


@item("wooden_gear", "wooden_crank")
def woodwork(c, i):
    if i:
        c.rect(4, 4, 11, 5, HANDLE[1])
        c.rect(4, 4, 11, 4, HANDLE[0])
        c.rect(10, 4, 11, 11, HANDLE[1])
        c.rect(10, 4, 10, 11, HANDLE[0])
        c.rect(11, 6, 11, 11, HANDLE[2])
        return
    for y in range(16):
        for x in range(16):
            dx, dy = x - 7.5, y - 7.5
            r = math.hypot(dx, dy)
            spoke = min(abs(dx), abs(dy), abs(dx - dy) / 1.4, abs(dx + dy) / 1.4) < .9
            if r < 7.8 and (spoke or 2 < r < 3.8) and r > 1.1:
                c.dot(x, y, HANDLE[0] if dx + dy < -2 else HANDLE[1] if dx + dy < 5 else HANDLE[2])


# ---- screens: numbers from hooks/src/glue/layout.rs --------------------------------------------------------------------

ICONS = {  # sheet cell: 16 x 16 icon (pages.rs `icon`)
    0: ["", "", "", "", "", ".......dd", ".......dd", ".......ww", ".......wW", ".......wW", ".......wW", ".......wW", ".......wW"],
    1: ["", "", "", "", ".......rr", "......rYYr", "......rYYr", ".......ww", ".......wW", ".......wW", ".......wW", ".......wW", ".......wW"],
    2: ["", "", "....y..y..y", ".....y.y.y", ".......rr", "...yy.rYYr.yy", "......rYYr", ".....y.ww.y", "....y..wW..y", ".......wW", ".......wW", ".......wW", ".......wW"],
    3: ["", ".....rrrrrr", "...rrr....rrr", "..rrrr......rr", "..rr.rr.....rr", ".rr...rrww...rr", ".rr....rrW...rr", ".rr....wrr...rr", ".rr....wWrr..rr",
        ".rr....wW.rr.rr", "..rr...wW..rrrr", "..rr...wW...rr", "...rrr.wW.rrr", ".....rrrrrr"],
    16: ["", "", "", "", "", ".......bb", ".....bbBBbb", "...bbBBBBBBbb", "...ccbbBBbbdd", "...ccccbbdddd", ".....ccccdd", ".......cd"],
    17: ["", "", ".......bb", ".....bbBBbb", "...bbBBBBBBbb", "...ccbbBBbbdd", "...ccccbbdddd", "...bbccccddbb", "...ccbbccbbdd", "...ccccbbdddd", "...bbccccddbb",
         "...ccbbccbbdd", "...ccccbbdddd", ".....ccccdd", ".......cd"],
    18: ["", "", "", "...bbbb", ".bbBBBBbb", ".ccbbbbdd..w", ".ccccdddd..w", ".ccccdddd.www", "...ccdd..w.w.w", "...........w", "........gggggg", "........gwggwg", "........gggggg", "........gwggwg"],
    19: ["", "", "", "....gggggggg", "....g..gg..g", "....g..gg..g", "....gggggggg", "....gggggggg", "....g..gg..g", "....g..gg..g", "....gggggggg", "......wwww", ".......ww"],
    32: ["", "", ".......bb", ".....bbccbb", "...bbccddccbb", "...bccddddccb", "...bbccddccbb", "...ccbbccbbdd", "...ccccbbdddd", "...ccccccdddd", "...ccccccdddd", ".....ccccdd", ".......cd"],
    33: ["", "", ".......gg", ".....ggGGgg", "...ggGGGGGGgg", "...hhggGGgghh", "...hhhhgghhhh", "...hhhhhhhhhh", "...hhhhhhhhhh", ".....hhhhhh", ".......hh"],
    34: ["", "", "", "......gggg", ".....gGGGGg", "....gGGGGGGg", "....gGGGGGGg", "....gGGGGGGg", "....hGGGGGGh", ".....hGGGGh", "......hhhh"],
    48: ["", "", ".......kk", "......kkkk", ".....kkkkkk", "....kkkkkkkk", ".......kk", ".......kk", ".......kk", ".......kk", ".......kk", ".......kk"],
    64: ["", "", "", "", "...kk..kkkkk", "..k..k....kk", "..k..k...kk", "..kkkk..kk", "..k..k.kk", "..k..k.kkkkk"],
    65: ["", "", "", "...........kk", "..........bkk", ".......kk.bkk", ".......kk.bkk", "...kk..kk..kk", "...kk..kk..kk", "...kk..kk..kk", "...kk..kk..kk", "..kkkkkkkkkkkk"],
    66: ["", "", "..........qq", ".........qq", ".........qq..q", ".........qqqqq", "........qqqqq", ".......qqq", "......qqq", "...qqqqq", "...qqqqq", "...q..qq", "......qq", ".....qq"],
    80: ["", "", "", "...kkkkkkkkkk", "...k........k", "...k........k", "...k........k", "...k........k", "...k........k", "...k........k", "...k........k", "...k........k", "...kkkkkkkkkk"],
}
ICONS[49] = ICONS[48][:2] + ICONS[48][2:][::-1]
ICONS[51] = ["", "", "", "", "......k", ".....kk", "....kkk", "...kkkkkkkkkk", "...kkkkkkkkkk", "....kkk", ".....kk", "......k"]
ICONS[50] = [r.ljust(16, ".")[::-1] for r in ICONS[51]]
ICONS[81] = ICONS[80][:8] + ["...k" + "q" * 8 + "k"] * 4 + ICONS[80][12:]
ICONS[82] = ICONS[80][:4] + ["...k" + "q" * 8 + "k"] * 8 + ICONS[80][12:]
ICONS[255] = ["l" * 15 + "d"] + ["l" + "s" * 14 + "d"] * 14 + ["d" * 16]
PALETTE = {"r": "#e02818", "Y": "#ffe060", "y": "#f0b020", "w": "#d8d8d8", "W": "#9a9a9a", "d": "#4e3418", "b": "#a07c46", "B": "#bc9860",
           "c": "#7c5c30", "g": "#5cb41c", "G": "#a4f040", "h": "#3c8010", "k": "#1c1c1c", "q": "#4a90d0", "l": "#c8c8c8", "s": "#8e8e8e"}


def icon_rows(rows):
    rows = [(r + "." * 16)[:16] for r in rows]
    return rows + ["." * 16] * (16 - len(rows))


def rows(x, y, across, down):
    return [[x + 18 * a, y + 18 * b] for b in range(down) for a in range(across)]


def arrow(x, y, w=22, h=15):
    return {"rect": [x, y, w, h], "kind": "arrow", "colour": "#8b8b8b"}


def screen(name, size, inventory, slots=(), sprites=(), **more):
    return {"out": f"content/assets/applied_energistics/textures/gui/{name}.png", "panel": list(size),
            **({"inventory": [8, inventory]} if inventory else {}), "slots": [list(s) for s in slots], **more, "sprites": list(sprites)}


def field(x, y, w=61):
    return [x - 1, y - 2, w, 12]


SCREENS = [
    screen("me_term", (194, 204), 122, rows(9, 18, 9, 5), wells=[field(82, 6, 91), [174, 17, 14, 92]]),
    screen("me_craftingterm", (194, 231), 149, rows(9, 18, 9, 3) + rows(31, 81, 3, 3) + [[125, 99]], [arrow(94, 99)],
           wells=[field(82, 6, 91), [174, 17, 14, 56]]),
    screen("me_chest", (176, 246), 166, [(152, 8)] + rows(8, 26, 9, 7)),
    screen("me_drive", (176, 199), 117, rows(71, 14, 2, 5)),
    screen("me_controller", (222, 196), 115, [(192, 10), (192, 68)], [{"rect": [196, 36, 9, 22], "kind": "bar", "colour": "#8b8b8b"}],
           panels=[[178, 0, 44, 97]]),
    screen("mcontainer", (223, 222), 140, rows(8, 18, 9, 6)),
    screen("me_interface", (176, 196), 115, rows(98, 35, 4, 2) + rows(8, 84, 9, 1) + rows(8, 35, 4, 2)),
    screen("crafting", (176, 107), None, [(79, 53)], wells=[field(12, 56)]),
    screen("me_craftingmon", (176, 210), None, [(152, 8)] + rows(8, 32, 9, 3) + rows(8, 100, 9, 3)),
    screen("me_pattern_encoder", (176, 166), 84, [(151, 35), (124, 35)] + rows(30, 17, 3, 3), [arrow(90, 35)]),
    screen("me_preformatter", (176, 246), 166, [(152, 8)] + rows(8, 44, 9, 6), wells=[field(82, 30, 91)]),
    screen("me_bus", (176, 166), 84, rows(53, 26, 4, 2)),
    screen("cellload", (176, 166), 84, rows(19, 17, 2, 3) + rows(122, 17, 2, 3), [arrow(70, 35, 36)]),
    screen("me_emitter", (176, 166), 84, [(80, 37)], wells=[field(12, 41)]),
    screen("me_upgrade", (176, 166), 84, [(80, 37)]),
    screen("grinder", (176, 166), 84, rows(12, 17, 3, 1) + rows(112, 53, 3, 1) + [[79, 35]], [arrow(40, 36, 32), arrow(102, 36, 32)]),
    screen("priority", (176, 107), None, wells=[field(61, 56)]),
    {"out": "content/assets/applied_energistics/textures/gui/states.png", "panel": [0, 0], "sprites": [
        {"rect": [n % 16 * 16, n // 16 * 16, 16, 16], "grid": f"icon{n}"} for n in sorted(ICONS)]},
]

if __name__ == "__main__":
    write(MOD / "art")
    (MOD / "art/gui.json").write_text(json.dumps({"screens": SCREENS}, indent=1) + "\n", encoding="utf-8")
    (MOD / "art/icons.json").write_text(json.dumps(
        {"palette": PALETTE, "grids": {f"icon{n}": icon_rows(r) for n, r in ICONS.items()}, "icons": []}, indent=1) + "\n", encoding="utf-8")
    record(MOD)
