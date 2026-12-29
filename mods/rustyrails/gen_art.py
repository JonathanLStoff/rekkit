#!/usr/bin/env python3
"""Draw rustyrails' own textures: writes art/textures/**/*.pixels, which `make art MOD=rustyrails` renders.

Everything is drawn from shapes and colours written here. No original texture is ever read, so the results
are our own art and not a recoloured copy.

    python gen_art.py [name-regex]
"""
import math
import sys
from pathlib import Path

MOD = Path(__file__).resolve().parent
sys.path.insert(0, str(MOD.parents[1] / "scripts"))
from pixel_art import DRAWINGS, Canvas, art, hx, shade, write  # noqa: E402,F401

# ---- tracks ---------------------------------------------------------------------------------------------------

STEEL, STEEL_D = "#a6a8aa", "#696b6e"
WOOD, STONE = ("#a07c49", "#7d5f35", "#574020"), ("#9b9b9b", "#828282", "#686868")
# family: (tie colours, light rail, dark rail, inner rail or None)
FAMILY = {
    "std": (WOOD, STEEL, STEEL_D, None),
    "slow": (WOOD, "#96703a", "#64481f", None),
    "speed": (STONE, STEEL, STEEL_D, "#cc901f"),
    "reinforced": (STONE, STEEL, STEEL_D, "#43306a"),
    "powered": (WOOD, STEEL, STEEL_D, "#e6b52c"),
}
RED, RED_D, DIM, DIM_D = "#d81410", "#9c0a08", "#5c0a0a", "#3c0505"
PLATE = ("#d2d2d2", "#acacac", "#868686")
YEL, YEL_D, INK = "#f7cd0c", "#c79a08", "#15130f"


def red(on):
    return (RED, RED_D) if on else (DIM, DIM_D)


def ties(c, fam, x0=1, x1=14):
    top, mid, low = FAMILY[fam][0]
    for y in (1, 5, 9, 13):
        for x in range(x0, x1 + 1):
            grain = (x * 5 + y * 3) % 7
            c.dot(x, y, top if grain < 4 else mid)
            c.dot(x, y + 1, low if grain in (1, 5) else shade(low, 1.15))


def rails(c, fam, gap=None):
    _, light, dark, inner = FAMILY[fam]
    for y in range(16):
        c.dot(2, y, light)
        c.dot(3, y, inner or dark)
        if gap and gap[0] <= y <= gap[1]:
            continue
        c.dot(12, y, inner or light)
        c.dot(13, y, dark)


def arc(c, fam, cy, radius, skip=lambda x, y: False):
    """A curved rail about the right-hand corner (16, cy): the turn from the south (16) or north (0) to the east."""
    _, light, dark, inner = FAMILY[fam]
    for y in range(16):
        for x in range(16):
            d = math.hypot(16 - (x + .5), cy - (y + .5))
            if radius - 1 <= d < radius + 1 and not skip(x, y):
                outer = d >= radius
                c.dot(x, y, light if outer else (inner or dark))


def straight(name, fam):
    @art(name)
    def draw(c, i):
        ties(c, fam)
        rails(c, fam)


def curve(name, fam):
    @art(name)
    def draw(c, i):
        top, mid, low = FAMILY[fam][0]
        for y in range(16):  # ties fan out from the corner the track turns about
            for x in range(16):
                dx, dy = 15.5 - x, 15.5 - y
                for k in range(4):
                    a = math.radians(11 + 22.5 * k)
                    off = dy * math.cos(a) - dx * math.sin(a)
                    if abs(off) < 1 and 2 <= math.hypot(dx, dy) < 14.6:
                        c.dot(x, y, (top if (x + y) % 5 else mid) if off > 0 else low)
        arc(c, fam, 16, 13)
        arc(c, fam, 16, 3)


def switch(prefix, first, fam):
    """+0 set straight on, +1 set to the branch, +2/+3 the same with the branch to the north."""
    @art(*(f"{prefix}_{first + k}" for k in range(4)))
    def draw(c, i):
        thrown, cy = i % 2, 0 if i >= 2 else 16
        ties(c, fam)
        # Thrown: the straight rail opens where the branch passes, and the blade closes onto the left rail.
        rails(c, fam, ((2, 5) if cy else (10, 13)) if thrown else None)
        near = (lambda y: y) if cy else (lambda y: 15 - y)
        arc(c, fam, cy, 13, lambda x, y: x > 13 or near(y) > (13 if thrown else 9) or (not thrown and x < 5))
        if thrown:
            c.rect(2, 9 if cy else 5, 3, 10 if cy else 6, FAMILY[fam][1])
        else:
            c.dot(12, near(3), FAMILY[fam][1])
        for y in (2, 13):  # the branch leaves on the right
            c.rect(14, y, 15, y, FAMILY[fam][1])
            c.rect(14, y + 1, 15, y + 1, FAMILY[fam][3] or FAMILY[fam][2])


def wye(prefix, first, fam):
    """The branch splits both ways; +0 leads one way and +1 the other: the leading curve lies on top."""
    @art(f"{prefix}_{first}", f"{prefix}_{first + 1}")
    def draw(c, i):
        top, mid, low = FAMILY[fam][0]
        ties(c, fam, 1, 14)
        for x in (6, 10, 14):  # ties under the branch
            for y in range(4, 12):
                c.dot(x - 1, y, top if y % 3 else mid)
                c.dot(x, y, low)
        c.rect(2, 0, 2, 15, FAMILY[fam][1])
        c.rect(3, 0, 3, 15, FAMILY[fam][3] or FAMILY[fam][2])
        order = (0, 16) if i == 0 else (16, 0)
        for n, cy in enumerate(order):
            arc(c, fam, cy, 12, (lambda x, y: 6 <= y <= 9 and x < 7) if n == 0 else lambda x, y: False)
            arc(c, fam, cy, 3)


def junction(name, fam):
    @art(name)
    def draw(c, i):
        top, mid, low = FAMILY[fam][0]
        for a, b in ((1, 2), (5, 6), (9, 10), (13, 14)):
            c.rect(1, a, 14, a, mid)
            c.rect(1, b, 14, b, low)
            c.rect(a, 4, a, 11, top)
            c.rect(b, 4, b, 11, low)
        _, light, dark, inner = FAMILY[fam]
        for t in range(16):
            if t in (1, 4, 11, 14):  # flangeways cut the rails around each crossing
                continue
            for a, col in ((2, light), (3, inner or dark), (12, inner or light), (13, dark)):
                c.dot(a, t, col)
                c.dot(t, a, col)


for _f, _p, _s, _c in (("std", None, None, None), ("slow", "slow", 22, 6), ("speed", "speed", 23, 7),
                       ("reinforced", "reinforced", 24, 8)):
    if _p:
        straight(f"{_p}_track_{_s}", _f)
        curve(f"{_p}_track_{_c}", _f)
switch("switch_track", 48, "std")
switch("slow_switch_track", 64, "slow")
switch("speed_switch_track", 80, "speed")
switch("reinforced_switch_track", 128, "reinforced")
wye("wye_track", 160, "std")
wye("slow_wye_track", 162, "slow")
wye("speed_wye_track", 178, "speed")
wye("reinforced_wye_track", 176, "reinforced")
junction("junction_track_39", "std")
junction("slow_junction_track_38", "slow")
junction("reinforced_junction_track_40", "reinforced")
DRAWINGS["buffer_stop_track_83"] = DRAWINGS["speed_switch_track_83"]


def booster(prefix, first, fam, inner):
    @art(f"{prefix}_{first}", f"{prefix}_{first + 1}")
    def draw(c, i):
        r, d = red(i == 0)
        ties(c, fam)
        rails(c, fam)
        if inner:
            c.rect(3, 0, 3, 15, inner)
            c.rect(12, 0, 12, 15, inner)
        for y in (1, 5, 9, 13):
            for x in (4, 11):
                c.dot(x, y, r)
                c.dot(x, y + 1, d)
        for y in (3, 7, 11):
            c.rect(7, y, 8, y, r)
            c.rect(7, y + 1, 8, y + 1, d)


booster("slow_boost_track", 52, "slow", "#e6b52c")
booster("speed_boost_track", 20, "speed", None)
booster("reinforced_boost_track", 164, "reinforced", None)


@art(*(f"speed_transition_track_{k}" for k in range(32, 36)))
def transition(c, i):
    r, d = red(i % 2 == 0)
    ties(c, "speed")
    rails(c, "speed")
    for y in (1, 5, 9, 13):
        c.rect(4, y, 4, y + 1, d)
        c.rect(11, y, 11, y + 1, d)
    for y in (3, 7, 11):  # arrowheads, towards the marked end
        wide, tip = (y + 1, y) if i < 2 else (y, y + 1)
        c.rect(6, wide, 9, wide, d)
        c.rect(7, tip, 8, tip, r)


def button(c, x, y, core=None):
    """A 4x4 pressure stud with its light at the top left."""
    c.glyph(x, y, ("hhmm", "hmml", "mmml", "mlll"), dict(zip("hml", PLATE)))
    if core:
        c.rect(x + 1, y + 1, x + 2, y + 2, core)


def lock_track(prefix, codes, style, train):
    @art(*(f"{prefix}_{k}" for k in codes))
    def draw(c, i):
        r, d = red(i % 2 == 0)
        ties(c, "powered")
        rails(c, "powered")
        c.rect(7, 1, 8, 14, d)
        c.frame(5, 5, 10, 10, r, d)
        button(c, 6, 6, r if train else None)
        up = ("..rr..", ".rrrr.", "rr..rr")
        down = up[::-1]
        bar = ("rrrrrr", "dddddd")
        if style == "directed":
            back = i >= 2
            c.glyph(5, 1, bar if back else up, {"r": r, "d": d})
            c.glyph(5, 12 if back else 13, down if back else bar, {"r": r, "d": d})
        elif style == "both":
            c.glyph(5, 1, up, {"r": r})
            c.glyph(5, 12, down, {"r": r})
        else:  # lockdown: clamps, no way out
            c.glyph(5, 2, bar, {"r": r, "d": d})
            c.glyph(5, 12, bar, {"r": r, "d": d})


lock_track("boarding_track", range(4), "directed", False)
lock_track("boarding_train_track", range(96, 100), "directed", True)
lock_track("holding_track", (4, 5), "both", False)
lock_track("holding_train_track", (148, 149), "both", True)
lock_track("lockdown_track", (228, 229), "lock", False)
lock_track("lockdown_train_track", (244, 245), "lock", True)


@art("control_track_100", "control_track_101", "gated_oneway_track_132", "gated_oneway_track_133")
def arrows(c, i):
    ties(c, "std")
    rails(c, "std")
    c.rect(4, 4, 11, 11, WOOD[1])
    c.rect(4, 4, 4, 11, "#e6b52c")
    c.rect(11, 4, 11, 11, "#e6b52c")
    rows = ("...rr...", "..rrrr..", ".rd..dr.") if i < 2 else ("...rr...", "..rrrr..", ".rrrrrr.")
    for y in (4, 8):
        c.glyph(4, y if i % 2 == 0 else y + 1, rows if i % 2 == 0 else rows[::-1], {"r": RED, "d": RED_D})


@art("coupler_track_112", "coupler_track_113", "decoupler_track_114", "decoupler_track_115")
def couplers(c, i):
    r, d = red(i % 2 == 0)
    ties(c, "powered")
    rails(c, "powered")
    if i < 2:  # one bar through a joined knuckle
        c.rect(7, 0, 8, 15, r)
        c.rect(8, 0, 8, 15, d)
        c.glyph(5, 5, (".rrrr.", "rrddrr", "rdrrdr", "rdrrdr", "rrddrr", ".rrrr."), {"r": r, "d": d})
    else:  # the bar broken in two, its hooks apart
        c.glyph(6, 0, (".rd.", ".rd.", ".rd.", ".rd.", "rrd.", "rd..", "rd.."), {"r": r, "d": d})
        c.glyph(6, 9, ("..rd", "..rd", ".rrd", ".rd.", ".rd.", ".rd.", ".rd."), {"r": r, "d": d})


@art(*(f"detector_direction_track_{k}" for k in range(144, 148)))
def detector_direction(c, i):
    r, d = red(i % 2 == 1)  # +1 is the lit one here
    ties(c, "std")
    rails(c, "std")
    rows = ("..rr..", ".rrrr.", "rrrrrr", "rrrrrr", "rrrrrr", "rrrrrr", "dddddd")
    c.glyph(5, 4, rows if i < 2 else rows[::-1], {"r": r, "d": d})
    button(c, 6, 6)


@art(*(f"oneway_track_{k}" for k in range(16, 20)))
def oneway(c, i):
    r, d = red(i % 2 == 0)
    ties(c, "std")
    rails(c, "std")
    flip = (lambda y, h: y) if i < 2 else (lambda y, h: 16 - y - h)
    ramp = ("wwllww", "wslsww", "wslsww", "wslsww", "wslsww", "wwwwww")
    c.glyph(5, flip(9, 6), ramp if i < 2 else ramp[::-1], {"w": WOOD[1], "l": WOOD[0], "s": STEEL})
    c.rect(5, flip(8, 1), 10, flip(8, 1), STEEL_D)
    head = ("...rr...", "..rrrr..", ".rrrrrr.", ".rrrrrr.", ".rrrrrr.", ".rrrrrr.", ".dddddd.")
    c.glyph(4, flip(0, 7), head if i < 2 else head[::-1], {"r": r, "d": d})
    button(c, 6, flip(2, 4))


@art("disembarking_track_116", "disembarking_track_117", "embarking_track_196", "embarking_track_197")
def embark(c, i):
    r, d = red(i % 2 == 0)
    ties(c, "powered")
    rails(c, "powered")
    for y in (1, 13):
        for x in (4, 11):
            c.rect(x, y, x, y + 1, r)
    if i < 2:
        c.glyph(5, 5, (".rrrr.", "rrrrrr", "rrrrrr", "rrrrrr", "rrrrrr", ".dddd."), {"r": r, "d": d})
        button(c, 6, 6)
    else:  # an ender pearl set between the rails
        lit = i == 2
        c.glyph(5, 5, (".oooo.", "ohggmo", "ogmmgo", "ommhmo", "omgmdo", ".oooo."),
                {"o": "#0a2a25", "h": "#7be0c4" if lit else "#3f8f7c", "g": "#36a386" if lit else "#1f6a57",
                 "m": "#1f7a66" if lit else "#134a3e", "d": "#0f4d40"})


@art("limiter_track_211", "limiter_track_224", "limiter_track_225", "limiter_track_226", "limiter_track_227")
def limiter(c, i):
    ties(c, "std")
    rails(c, "std")
    c.rect(5, 2, 10, 13, YEL)
    c.rect(5, 13, 10, 13, YEL_D)
    c.rect(6, 3, 9, 12, INK)
    c.rect(7, 4, 8, 11, DIM)
    lit = (0, 8, 6, 4, 2)[i]  # a bar per speed step
    if lit:
        c.rect(7, 8 - lit // 2, 8, 7 + lit // 2, "#ee1c0c")
        c.dot(7, 8 - lit // 2, "#ff6a50")


@art(*(f"locomotive_track_{k}" for k in (192, 193, 194, 208, 209, 210)))
def locomotive(c, i):
    on = i < 3
    colour = ("#2fd81a", "#f0a010", "#ee1c0c")[i % 3]
    ties(c, "std")
    rails(c, "std")
    c.rect(6, 0, 9, 15, YEL)
    c.rect(5, 4, 10, 11, YEL)
    c.rect(9, 0, 9, 3, YEL_D)
    c.rect(9, 12, 9, 15, YEL_D)
    c.rect(6, 5, 9, 10, INK)
    c.rect(7, 6, 8, 9, colour if on else shade(colour, .5))
    if on:
        c.dot(7, 6, shade(colour, 1.4))
    for y in (1, 13):
        c.rect(7, y, 8, y + 1, RED if on else DIM)


@art("whistle_track_54", "whistle_track_55")
def whistle(c, i):
    ties(c, "std")
    rails(c, "std")
    c.rect(6, 0, 9, 15, YEL)
    for y in range(3, 13):
        for x in range(6, 10):
            if (x + y) % 5 < 2:
                c.dot(x, y, INK)
    for y in (1, 13):
        c.rect(7, y, 8, y + 1, RED if i == 0 else DIM)


@art("launcher_track_36", "launcher_track_37")
def launcher(c, i):
    r, d = red(i == 0)
    ties(c, "reinforced")
    rails(c, "reinforced")
    for x in (5, 9):
        c.rect(x, 0, x, 15, STEEL)
        c.rect(x + 1, 0, x + 1, 15, STEEL_D)
    c.frame(5, 5, 10, 10, r, d)
    for x in (5, 10):
        for y in (5, 10):
            c.dot(x, y, "#f0f0f0")
    c.rect(6, 6, 9, 9, PLATE[1])
    c.rect(6, 6, 9, 6, PLATE[0])


@art("elevator_track_84", "elevator_track_85", "buffer_stop_track_84", "buffer_stop_track_85")
def elevator(c, i):
    lit = i % 2 == 0
    for y in (1, 5, 9, 13):
        c.rect(2, y, 13, y, STONE[0])
        c.rect(2, y + 1, 13, y + 1, STONE[2])
    rails(c, "std")
    for n, y in enumerate((3, 7, 11, 15)):
        for x, inner in ((4, 5), (11, 10)):
            c.rect(x, y, x, y + 1, ("#ffd84a", "#ffa21a")[n % 2] if lit else DIM_D)
            c.rect(inner, y, inner, y + 1, "#ee1c0c" if lit else DIM)


@art("priming_track_68", "priming_track_69", "buffer_stop_track_69")
def priming(c, i):
    lit = i == 0
    ties(c, "reinforced")
    rails(c, "reinforced")
    c.rect(5, 5, 10, 10, PLATE[1])
    c.frame(5, 5, 10, 10, PLATE[0], PLATE[2])
    for k in range(6):  # crossed igniter wires and the spark gap between them
        c.dot(5 + k, 5 + k, "#ee1c0c" if lit else DIM)
        c.dot(10 - k, 5 + k, "#ee1c0c" if lit else DIM)
    c.rect(7, 7, 8, 8, "#ffc040" if lit else "#200202")


@art("buffer_stop_track_180", "buffer_stop_track_181")
def buffer(c, i):
    ties(c, "std")
    rails(c, "std")
    c.rect(4, 4, 11, 11, WOOD[1])
    y = 6 if i == 0 else 8
    c.rect(4, 4, 11, 4, WOOD[0])
    c.rect(4, 11, 11, 11, WOOD[2])
    c.rect(4, y, 11, y + 1, "#c01410")
    c.rect(7, y, 8, y + 1, "#ececec")


@art("disposal_track_252")
def disposal(c, i):
    ties(c, "std")
    rails(c, "std")
    c.rect(4, 3, 11, 12, "#3c3c3e")
    for x in (5, 9):
        c.rect(x, 4, x + 1, 11, "#626468")
        c.rect(x, 4, x, 11, "#737579")


@art("gated_track_254")
def gated(c, i):
    ties(c, "std")
    rails(c, "std")
    for y in range(4, 12):
        for x in range(4, 12):
            c.dot(x, y, WOOD[(0, 1, 1, 2)[(y + (x == 11)) % 4]])


@art("suspended_track_253")
def suspended(c, i):
    ties(c, "std")
    for y, x0, x1 in ((5, 5, 6), (6, 8, 9), (13, 6, 8), (14, 5, 6), (2, 9, 10)):  # rotted ties
        c.rect(x0, y, x1, y, None)
    rails(c, "std")


if __name__ == "__main__":
    sys.modules["gen_art"] = sys.modules["__main__"]  # the part files register into this module's DRAWINGS
    import gen_art_blocks  # noqa: F401
    import gen_art_items  # noqa: F401
    import gen_art_gui
    write(MOD / "art")
    print(f"{gen_art_gui.write()} screens in art/gui.json")
