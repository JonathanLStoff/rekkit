"""Small blocks: spikes, ore, netting, clear glass, S-mine, detector, turret platform, shrapnel."""
from lib import tex


def both(name):
    """Register one painter for block/<name> and block/<name>_all."""
    def add(fn):
        tex(f"block/{name}")(fn)
        tex(f"block/{name}_all")(fn)
        return fn
    return add


def poly(c, pts, col):
    """Filled polygon, scanline at pixel centres."""
    for y in range(c.h):
        xs = sorted(x0 + (y + .5 - y0) * (x1 - x0) / (y1 - y0)
                    for (x0, y0), (x1, y1) in zip(pts, pts[1:] + pts[:1]) if (y0 <= y + .5) != (y1 <= y + .5))
        for a, b in zip(xs[::2], xs[1::2]):
            for x in range(round(a), round(b)):
                c.px(x, y, col)


def spike(c, cx, tip, base, half, lit, mid, dark, lean=0):
    """A tapering blade: lit left face, mid right face, dark right edge."""
    n = base - tip
    for i in range(n):
        t = i / max(n - 1, 1)
        w = round(t * half)
        x = round(cx + lean * (1 - t))
        for dx in range(-w, w + 1):
            c.px(x + dx, tip + i, lit if dx < 0 else (dark if dx == w and w else mid))


# ---------- spikes: only rows 16..31 show on the sides ----------
@both("spikes")
def spikes(c):
    for x, tip in ((3, 19), (12, 17), (20, 18), (28, 16)):
        spike(c, x, tip, 29, 3, "#d8dee4", "#8b929c", "#4a4f58")
        c.px(x, tip, "#ffffff")
    c.plate(0, 29, 32, 32, "#4a4f58")
    for x in (7, 16, 24):
        c.px(x, 30, "#b9c0c8")


@both("poison_spikes")
def poison(c):
    for x, tip, lean in ((3, 18, 1), (10, 16, -2), (17, 20, 1), (23, 17, 2), (29, 19, -1)):
        spike(c, x, tip, 28, 1, "#d0d8cc", "#6c7668", "#2c342a", lean)
        for y, s in ((tip + 4, -1), (tip + 7, 1)):   # barbs
            bx = x + round(lean * (1 - (y - tip) / 10))
            c.px(bx + 2 * s, y, "#9aa494"); c.px(bx + 3 * s, y - 1, "#c4ccc0")
        c.rect(x + lean, tip, x + lean + 1, tip + 3, "#70e040")   # venom on the tip
        c.px(x + lean + 1, tip + 4, "#3c9c28"); c.px(x + lean + 1, tip + 6, "#70e040")
    c.rect(0, 28, 32, 30, "#48b030")
    for x0, x1 in ((2, 7), (13, 16), (22, 27)):
        c.rect(x0, 28, x1, 29, "#90f050")
        c.px(x0 + 1, 27, "#48b030")
    c.plate(0, 30, 32, 32, "#38402e")
    c.rect(0, 30, 32, 31, "#2c6420")


@both("flammable_spikes")
def flammable(c):
    for x, tip, lean in ((4, 18, -2), (12, 16, 1), (20, 19, -1), (28, 17, 2)):
        spike(c, x, tip, 29, 2, "#6c625c", "#443c3a", "#1e1a1a", lean)
        spike(c, x + lean, tip, tip + 5, 1, "#ffc040", "#f07018", "#c03c10")   # heated tip
        c.px(x + lean, tip, "#fff0a0")
    for x in (8, 16, 24):   # small flames low between the spikes
        c.stamp(["..r.", ".ro.", ".oor", "royo", "oyyo"], x - 2, 24,
                {"r": "#c03028", "o": "#f07818", "y": "#ffd840"})
    c.plate(0, 29, 32, 32, "#2a2424")
    for x in (3, 11, 12, 19, 25):
        c.px(x, 30, "#e05818")


# ---------- ore ----------
@both("sulfur_ore")
def sulfur(c):
    c.rect(0, 0, 32, 32, "#70727a")   # mortar tone
    stones = [(1, 1, 11, 6), (14, 0, 9, 8), (25, 3, 11, 6), (4, 9, 8, 7), (15, 11, 12, 6), (29, 12, 9, 7),
              (0, 18, 11, 6), (13, 19, 8, 7), (23, 20, 10, 6), (6, 26, 11, 5), (20, 28, 9, 5)]
    for x, y, w, h in stones:   # wrapped, so the block tiles
        for j in range(h):
            for i in range(w):
                corner = (i in (0, w - 1)) and (j in (0, h - 1))
                if corner:
                    continue
                col = "#a2a4aa" if j == 0 or i == 0 else "#80828a" if j == h - 1 or i == w - 1 else "#90929a"
                c.px((x + i) % 32, (y + j) % 32, col)
    cols = {"o": "#5c4c10", "l": "#fff27a", "y": "#e8c820", "d": "#a88c10"}
    big = ["...o....", "..olo...", "..olyo.o", ".ollyoolo", "oollydolyo", "olylydolydo", "olyydyylydo", ".oddddddoo"]
    small = ["..o..", ".olo.", "olyoo", "olydlo", "odddo"]
    c.stamp(big, 3, 3, cols); c.stamp(big, 18, 17, cols)
    c.stamp(small, 22, 4, cols); c.stamp(small, 5, 21, cols); c.stamp(small, 13, 14, cols)


# ---------- camouflage netting ----------
@both("camouflage")
def camo(c):
    c.rect(0, 0, 32, 32, "#56682e")
    patches = [
        ("#34452a", [(2, 3), (9, 1), (14, 5), (11, 9), (13, 13), (6, 12), (1, 8)]),
        ("#34452a", [(19, 17), (27, 15), (35, 20), (30, 24), (24, 23), (21, 27), (17, 22)]),
        ("#6e5530", [(18, 2), (25, 4), (29, 1), (31, 8), (26, 12), (22, 9), (17, 8)]),
        ("#6e5530", [(3, 19), (8, 17), (13, 21), (10, 25), (12, 30), (5, 29), (6, 24)]),
        ("#808c48", [(13, 14), (19, 11), (22, 15), (18, 17), (15, 20), (11, 17)]),
        ("#808c48", [(26, 27), (31, 25), (37, 30), (31, 35), (28, 31), (23, 31)]),
        ("#808c48", [(-3, 13), (3, 14), (5, 17), (0, 18), (-4, 16)]),
    ]
    for col, pts in patches:
        for dx in (-32, 0, 32):
            for dy in (-32, 0, 32):
                poly(c, [(x + dx, y + dy) for x, y in pts], col)
    for y in range(32):   # net cords: the colour under them, darkened
        for x in range(32):
            if (x + y) % 8 == 0 or (x - y) % 8 == 0:
                c.px(x, y, tuple(round(v * .72) for v in c.p[x, y]))
            if x % 8 == 4 and y % 8 == 0:
                c.px(x, y, "#a09868")


# ---------- clear glass ----------
PALE, BLUE, EDGE, WHITE = "#d4ecf8", "#9cc4dc", "#6890ac", "#ffffff"


@both("glass_button")
def glass_button(c):
    # top/bottom face: 10..22 x 12..20
    c.frame(10, 12, 22, 20, EDGE)
    c.frame(11, 13, 21, 19, PALE)
    c.rect(12, 18, 21, 19, BLUE); c.rect(20, 14, 21, 19, BLUE)
    c.line(13, 16, 15, 14, WHITE); c.px(16, 16, WHITE)
    # side faces: rows 28..32
    c.frame(10, 28, 22, 32, EDGE)
    c.rect(11, 29, 21, 30, PALE); c.rect(11, 30, 21, 31, BLUE)
    c.px(13, 29, WHITE); c.px(14, 29, WHITE)


@both("glass_pressure_plate")
def glass_plate(c):
    # top face: 2..30
    c.frame(2, 2, 30, 30, EDGE)
    c.frame(3, 3, 29, 29, PALE)
    c.frame(6, 6, 26, 26, BLUE)
    c.frame(7, 7, 25, 25, PALE)
    for x in (3, 26):
        for y in (3, 26):
            c.plate(x, y, x + 3, y + 3, BLUE); c.px(x + 1, y + 1, WHITE)
    c.line(9, 15, 15, 9, WHITE); c.line(10, 19, 19, 10, WHITE)
    c.line(19, 22, 22, 19, WHITE)
    # side strip
    c.rect(2, 30, 30, 31, PALE); c.rect(2, 31, 30, 32, EDGE)


# ---------- S-mine ----------
OLIVE, OL_HI, OL_LO = "#5d6644", "#7c8658", "#3c4230"


@tex("block/s_mine_top")
def mine_top(c):
    c.plate(0, 0, 32, 32, OLIVE, 2)
    c.rivets(1, 1, 31, 31, OLIVE)
    c.disc(15.5, 15.5, 11.5, OL_LO); c.disc(15.5, 15.5, 10.5, "#8b929c"); c.disc(15.5, 15.5, 8.5, "#4a4f58")
    c.disc(15.5, 15.5, 7.5, OL_HI, 6)
    for x, y in ((15, 5), (15, 25), (5, 15), (25, 15)):   # screw ring
        c.rect(x, y, x + 2, y + 2, "#26282e"); c.px(x, y, "#b9c0c8")
    for x, y in ((15, 9), (9, 20), (22, 20)):   # three prongs
        c.line(15, 15, x, y, "#26282e", 3)
        c.line(15, 15, x, y, "#b9c0c8", 2)
        c.rect(x, y, x + 2, y + 2, "#e0b020")
    c.disc(15.5, 15.5, 2.5, "#c03028"); c.px(14, 14, "#ff8070")


@tex("block/s_mine_side")
def mine_side(c):
    c.plate(0, 25, 32, 32, OLIVE)
    c.rect(0, 28, 32, 29, OL_LO)
    for x in (4, 15, 26):
        c.rect(x, 26, x + 2, 28, "#e0b020")
    for x in (9, 21):
        c.rect(x, 30, x + 2, 31, "#b9c0c8")


@tex("block/s_mine_bottom")
def mine_bottom(c):
    c.plate(0, 0, 32, 32, OL_LO, 2)
    c.plate(5, 5, 27, 27, "#4a4f58", 2)
    for x, y in ((2, 2), (27, 2), (2, 27), (27, 27), (8, 8), (21, 8), (8, 21), (21, 21)):
        c.disc(x + 1, y + 1, 1.5, "#8b929c"); c.line(x, y + 2, x + 2, y, "#26282e")
    c.disc(15.5, 15.5, 4, "#26282e"); c.disc(15.5, 15.5, 4, "#8b929c", 2.8)
    c.rect(13, 15, 19, 17, "#b9c0c8")


@tex("entity/s_mine", 45, 26)
def mine_entity(c):
    # plate top
    c.plate(10, 0, 20, 10, OLIVE)
    c.disc(14.5, 4.5, 3.5, "#8b929c"); c.disc(14.5, 4.5, 2, "#4a4f58")
    for x, y in ((14, 2), (12, 6), (17, 6)):
        c.line(14, 4, x, y, "#b9c0c8")
    c.rect(14, 4, 16, 6, "#c03028")
    # plate bottom
    c.plate(20, 0, 30, 10, OL_LO)
    c.frame(22, 2, 28, 8, "#4a4f58")
    c.rivets(20, 0, 30, 10, "#8b929c", 1)
    # plate sides
    c.rect(0, 10, 40, 11, OL_HI); c.rect(0, 11, 40, 12, OL_LO)
    for x in range(4, 40, 10):
        c.rect(x, 10, x + 2, 11, "#e0b020")
    # trigger piece
    c.tube(4, 14, 36, 18, "#8b929c")
    for x in range(4, 36, 8):
        c.rect(x, 14, x + 8, 18, "#8b929c")
        c.rect(x + 1, 14, x + 3, 18, "#b9c0c8"); c.rect(x + 6, 14, x + 8, 18, "#4a4f58")
        c.rect(x, 14, x + 8, 15, "#e0b020")
    c.rect(0, 18, 40, 19, "#4a4f58")


@tex("entity/fragment")
def fragment(c):
    cols = {"l": "#c8d0d8", "m": "#6c737e", "d": "#34383f", "h": "#e87828"}
    c.stamp([".....ll......", "...llmml..l..", "llmmmmmmmlmll", ".dmmmdmmmmmd.", "..dmmmdmmmd..",
             "...ddmmdmd...", ".....dmmd....", "......hd.....", ".......h....."], 0, 0, cols)
    c.stamp(["..l..........", "..lml...ll...", "llmmmlllmmll.", "lmmmdmmmmmmml", ".dmmmddmmmdd.",
             "..ddmmmmdd...", "....dmmd.....", ".....dh......", "......h......"], 0, 10, cols)
    c.stamp(["......l......", ".....lml.....", "..lllmmml....", ".lmmmmdmmll..", "lmmdmmmmmmmll",
             ".ddmmmdmmdd..", "...dmmmdd....", "....ddh......", "......h......"], 0, 20, cols)


# ---------- proximity detector ----------
CASE = "#383c46"


@tex("block/proximity_detector_side")
def prox_side(c):
    c.plate(0, 0, 32, 32, CASE, 2)
    c.rivets(1, 1, 31, 31, CASE)
    c.rect(2, 26, 30, 27, "#26282e")
    for r in (13, 10):   # detection arcs either side of the lens
        for y in range(3, 27):
            for x in range(2, 30):
                if (r - 1) ** 2 <= (x - 15.5) ** 2 + (y - 14.5) ** 2 <= r * r and abs(y - 14.5) < abs(x - 15.5) * .8:
                    c.px(x, y, "#a83830" if r == 10 else "#702c2c")
    c.disc(15.5, 14.5, 6.5, "#8b929c"); c.disc(15.5, 14.5, 5.2, "#26282e")
    c.disc(15.5, 14.5, 4.2, "#901818"); c.disc(14.8, 13.8, 2.6, "#e03830")
    c.rect(13, 12, 15, 14, "#ffc0b0")
    c.rect(14, 28, 18, 30, "#40d060")


@tex("block/proximity_detector_top")
def prox_top(c):
    c.plate(0, 0, 32, 32, CASE, 2)
    c.disc(14.5, 17.5, 12, "#8b929c"); c.disc(14.5, 17.5, 11, "#10301c")
    c.disc(14.5, 17.5, 8, "#2c7840", 7); c.disc(14.5, 17.5, 4, "#2c7840", 3)
    c.rect(4, 17, 26, 18, "#40d060"); c.rect(14, 7, 15, 29, "#40d060")
    c.line(14, 17, 20, 11, "#a0ffb0")
    c.rect(8, 21, 10, 23, "#e03830")
    c.plate(23, 2, 30, 9, "#b8703c")   # antenna socket
    c.disc(26, 5, 2, "#26282e"); c.px(26, 5, "#e0b020")


@tex("block/proximity_detector_bottom")
def prox_bottom(c):
    c.plate(0, 0, 32, 32, CASE, 2)
    c.plate(3, 3, 29, 29, "#4a4f58")
    c.rivets(3, 3, 29, 29, "#8b929c")
    c.disc(15.5, 15.5, 6.5, "#8b929c"); c.disc(15.5, 15.5, 4.8, "#1c1e22")
    for x, y in ((13, 14), (17, 14), (15, 17)):
        c.rect(x, y, x + 2, y + 2, "#b8703c")
    c.rect(14, 9, 18, 11, "#26282e")


# ---------- turret platform ----------
HEAVY = "#5a606a"


@tex("block/turret_platform_top")
def plat_top(c):
    c.plate(0, 0, 32, 32, HEAVY, 2)
    c.rivets(1, 1, 31, 31, HEAVY)
    c.disc(15.5, 15.5, 13.5, "#26282e"); c.disc(15.5, 15.5, 12.5, "#b9c0c8"); c.disc(15.5, 15.5, 9, "#8b929c")
    c.disc(15.5, 15.5, 8, "#26282e"); c.disc(15.5, 15.5, 7, "#444952")
    for x, y in ((15, 4), (15, 26), (4, 15), (26, 15), (7, 7), (23, 7), (7, 23), (23, 23)):
        c.rect(x, y, x + 2, y + 2, "#383c46"); c.px(x, y, "#ffffff")
    c.plate(12, 12, 20, 20, "#b8703c", sunk=True)   # power socket
    c.rect(14, 14, 15, 18, "#26282e"); c.rect(17, 14, 18, 18, "#26282e")


@tex("block/turret_platform_side")
def plat_side(c):
    c.plate(0, 0, 32, 32, HEAVY, 2)
    c.plate(0, 0, 32, 5, "#8b929c")
    c.hazard(1, 6, 31, 11)
    c.rect(0, 11, 32, 12, "#26282e")
    c.plate(8, 14, 24, 28, "#5d6644")   # ammo hatch
    c.frame(7, 13, 25, 29, "#26282e")
    c.rect(13, 16, 19, 18, "#b9c0c8")
    for x in (11, 15, 19):   # shell symbol
        c.stamp([".c.", "ccc", "bbb", "bbb", "yyy"], x, 20, {"c": "#d88850", "b": "#b8703c", "y": "#e0b020"})
    for x in (2, 27):
        c.plate(x, 14, x + 3, 29, "#4a4f58")
        c.px(x + 1, 16, "#b9c0c8"); c.px(x + 1, 26, "#b9c0c8")


@tex("block/turret_platform_bottom")
def plat_bottom(c):
    c.plate(0, 0, 32, 32, "#4a4f58", 2)
    for y in (4, 10, 20, 26):
        c.plate(3, y, 29, y + 3, "#6c727c")
    c.plate(9, 9, 23, 23, HEAVY, 2)
    c.disc(15.5, 15.5, 5, "#26282e"); c.disc(15.5, 15.5, 4, "#40c8e8"); c.disc(15.5, 15.5, 2.2, "#1c3c48")
    c.rect(15, 15, 17, 17, "#c0f4ff")
    c.rivets(9, 9, 23, 23, "#b9c0c8", 1)
