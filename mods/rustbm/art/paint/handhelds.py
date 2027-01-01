"""Handheld items: each one drawn from what the thing is; light from the top left."""
import math

from lib import tex, shade


def diag(c, fn):
    """Paint on the bottom-left to top-right axis: fn(u, v) -> colour or None. u runs up the axis, v < 0 is the lit side."""
    for y in range(c.h):
        for x in range(c.w):
            dx, dy = x - (c.w - 1) / 2, y - (c.h - 1) / 2
            col = fn((dx - dy) * 0.7071, (dx + dy) * 0.7071)
            if col:
                c.px(x, y, col)


def cyl(col, v, hw):
    """Cylinder shading across half-width hw."""
    t = v / hw
    return shade(col, 1.45 if -0.65 < t < -0.2 else 0.6 if t > 0.55 else 0.8 if t > 0.15 or t < -0.8 else 1.0)


@tex("item/antidote")
def antidote(c):
    def f(u, v):
        a = abs(v)
        if -10 <= u < 7 and a <= 4.6:
            if u >= 4.5:
                return cyl("#b8d8e0", v, 4.6)      # empty glass above the fluid
            return cyl("#40c050", v, 4.6)
        if 7 <= u < 9 and a <= 5.6:
            return cyl("#8b929c", v, 5.6)          # collar
        if 9 <= u < 12 and a <= 2.2:
            return cyl("#b9c0c8", v, 2.2)
        if 12 <= u < 18 and a <= 0.8:
            return "#e8eef4" if v < 0 else "#8b929c"  # needle
        if -12 <= u < -10 and a <= 6:
            return cyl("#8b929c", v, 6)            # finger flange
        if -15 <= u < -12 and a <= 1.6:
            return cyl("#b9c0c8", v, 1.6)          # plunger rod
        if -17.5 <= u < -15 and a <= 4:
            return cyl("#c03028", v, 4)
    diag(c, f)
    c.rect(12, 16, 19, 19, "#ffffff"); c.rect(14, 14, 17, 21, "#ffffff")
    c.outline()


@tex("item/bullet")
def bullet(c):
    def f(u, v):
        a = abs(v)
        if -14 <= u < -11 and a <= 5:
            return cyl("#b08828", v, 5)            # rim
        if -11 <= u < -9.5 and a <= 3.8:
            return "#6c5018"                       # extractor groove
        if -9.5 <= u < 3 and a <= 4.8:
            return cyl("#d8ac38", v, 4.8)
        if 3 <= u < 4.5 and a <= 4.8:
            return cyl("#a07c20", v, 4.8)          # crimp
        if 4.5 <= u < 14:
            hw = 4.1 if u < 8 else 4.1 * (1 - ((u - 8) / 6.5) ** 2)
            if a <= hw:
                return cyl("#c06c38", v, max(hw, 1))
    diag(c, f)
    c.outline()


@tex("item/bullet_shell")
def bullet_shell(c):
    def f(u, v):
        a = abs(v)
        if -10 <= u < -7 and a <= 5.4:
            return cyl("#a88430", v, 5.4)
        if -7 <= u < -5.5 and a <= 3.8:
            return "#5c4414"
        if -5.5 <= u < 6 and a <= 5 and ((u - 6) / 4.4) ** 2 + (v / 5.6) ** 2 > 1:
            if 2 < u and v > 1:
                return cyl("#8c6c30", v, 5)        # scorched near the mouth
            return cyl("#c49c3c", v, 5)
        # open mouth seen at an angle
        e = ((u - 6) / 4.4) ** 2 + (v / 5.6) ** 2
        if e <= 1:
            inner = ((u - 6) / 3.1) ** 2 + (v / 4.1) ** 2
            if inner <= 1:
                return "#241a10" if v < 1.5 else "#4a3418"
            return "#f0d878" if v < 0 else "#b08c34"
    diag(c, f)
    c.outline()


@tex("item/antimatter_bullet")
def antimatter_bullet(c):
    def f(u, v):
        a = abs(v)
        if ((u - 8) ** 2 + v * v) <= 17:           # contained antimatter orb
            d = (u - 9) ** 2 + (v + 1) ** 2
            return "#ffe8ff" if d < 3 else "#ff70e8" if d < 11 else "#b020a0"
        if 3 <= u < 14 and 4.8 <= a <= 7:          # two containment prongs
            if u < 12 or a <= 5.8:
                return cyl("#8b929c", v, 7)
        if -13 <= u < -10 and a <= 6:
            return cyl("#70767f", v, 6)
        if -10 <= u < 4 and a <= 5:
            if -5 <= u < -3 or 0 <= u < 2:
                return "#e040d0" if v < 1 else "#90208c"
            return cyl("#4a4f58", v, 5)
        if 3 <= u < 5 and a <= 7:
            return cyl("#8b929c", v, 7)
    diag(c, f)
    c.outline()


@tex("item/railgun_bullet")
def railgun_bullet(c):
    def f(u, v):
        a = abs(v)
        if -13 <= u < 10 and a <= 1.8:
            return cyl("#aab4c0", v, 1.8)
        if 10 <= u < 18 and a <= 2.8 * (18 - u) / 8 + 0.5:
            return "#eef4fa" if v < 0 else "#6c7682"
        if -16 <= u < -7:                          # swept fins
            if a <= min(6.5, (-7 - u) * 1.1 + 1):
                return "#707a88" if v > 0 else "#c8d0da"
    diag(c, f)
    diag(c, lambda u, v: (("#a0f0ff" if v < 0 else "#2890b8")
                          if abs(v) <= 3.4 and (-4 <= u < -2 or 1 <= u < 3 or 6 <= u < 8) else None))
    c.outline()


@tex("item/defuser")
def defuser(c):
    # jaws
    c.stamp(["ss......", "sls.....", ".sls....", "..slss..", "...slss.", "....ssss", ".....sss"], 8, 4,
            {"s": "#8b929c", "l": "#d0d8e0"})
    c.stamp(["......ss", ".....sls", "....sls.", "..sssd..", ".sssd...", "ssss....", "sss....."], 16, 4,
            {"s": "#70767f", "l": "#b9c0c8", "d": "#4a4f58"})
    # red handles, crossing at the pivot
    for pts in (((14, 14), (9, 19), (6, 27)), ((17, 14), (22, 19), (25, 27))):
        (ax, ay), (bx, by), (ex, ey) = pts
        c.line(ax, ay, bx, by, "#70767f", 2)
        c.line(bx, by, ex, ey, "#c03028", 3)
        c.line(bx, by, ex, ey, "#ee6050", 1)
    c.disc(15.5, 12.5, 2.6, "#b9c0c8"); c.disc(15.5, 12.5, 1, "#26282e")
    # the cut wire: one red lead sagging in from each side, bare copper strands at the cut
    for pts, tip in ((((1, 14), (4, 13), (7, 10), (9, 9)), (11, 8)), (((30, 14), (27, 13), (24, 10), (22, 9)), (20, 8))):
        for p0, p1 in zip(pts, pts[1:]):
            c.line(*p0, *p1, "#c03028")
        c.line(*pts[-1], *tip, "#f0a860")
    c.outline()


@tex("item/laser_designator")
def laser_designator(c):
    # binocular body: two barrels, seen side on, objective to the right
    c.tube(5, 8, 24, 15, "#50564c", horizontal=True)
    c.tube(5, 16, 24, 24, "#5d6644", horizontal=True)
    c.plate(9, 13, 19, 19, "#3a3e44")
    c.plate(2, 9, 5, 14, "#26282e"); c.plate(2, 17, 5, 23, "#26282e")   # eyecups
    c.plate(23, 7, 27, 16, "#4a4f58"); c.plate(23, 15, 27, 25, "#4a4f58")
    c.rect(27, 9, 29, 14, "#281418"); c.rect(27, 17, 29, 23, "#c03028")
    c.rect(27, 18, 28, 20, "#ff9080")
    c.rect(12, 5, 17, 8, "#8b929c"); c.rect(13, 5, 15, 6, "#c03028")   # trigger button
    c.rect(11, 15, 13, 17, "#40d060"); c.rect(15, 15, 17, 17, "#e0b020")
    c.outline()
    c.rect(29, 27, 32, 30, "#ff3828"); c.px(30, 28, "#ffd0c0")          # beam dot, unoutlined glow
    c.px(29, 24, "#ff3828"); c.px(30, 25, "#ff3828")


@tex("item/radar_gun")
def radar_gun(c):
    # dish / antenna cone facing right
    c.stamp(["....ll", "..llmm", "llmmmm", "lmmmmm", "lmmmmm", "mmmmmm", "ddmmmm", "..ddmm", "....dd"], 18, 5,
            {"l": "#c8d0d8", "m": "#8b929c", "d": "#5a606a"})
    c.tube(24, 4, 29, 15, "#9aa2ac"); c.rect(26, 6, 28, 13, "#4a4f58"); c.rect(26, 8, 27, 11, "#c8d0d8")
    c.tube(7, 6, 19, 14, "#4a4f58", horizontal=True)
    c.plate(3, 5, 9, 15, "#3a3e46")                                     # rear readout
    c.rect(4, 7, 8, 12, "#103818")
    c.stamp(["##.#", ".#.#", ".#.#"], 4, 8, {"#": "#60ff80"})
    # pistol grip and trigger
    for y in range(14, 28):
        x = 12 - (y - 14) // 3
        c.rect(x, y, x + 6, y + 1, "#2c2e36"); c.px(x, y, "#5a606a"); c.px(x + 1, y, "#484c56")
    c.line(18, 15, 20, 19, "#8b929c"); c.line(17, 20, 20, 19, "#8b929c"); c.rect(17, 14, 18, 17, "#c03028")
    c.outline()


@tex("item/remote_detonator")
def remote_detonator(c):
    c.tube(20, 3, 22, 13, "#b9c0c8"); c.disc(20.5, 3, 1.6, "#c03028")
    c.plate(6, 11, 26, 30, "#5d6644")
    c.plate(8, 13, 24, 24, "#3a3e30", sunk=True)
    c.disc(15.5, 19, 5, "#80201c"); c.disc(15.5, 18, 4.3, "#c03028"); c.disc(14, 16.5, 1.5, "#ff8070")
    # raised guard bar over the button
    c.rect(8, 9, 10, 20, "#e0b020"); c.rect(21, 9, 23, 20, "#a88010"); c.rect(8, 9, 23, 11, "#f0c838")
    c.hazard(8, 25, 24, 28, step=2)
    c.rivets(6, 11, 26, 30, "#8b929c", inset=1)
    c.outline()


@tex("item/signal_disrupter")
def signal_disrupter(c):
    for x in (8, 22):
        c.tube(x, 3, x + 2, 12, "#8b929c"); c.rect(x - 1, 2, x + 3, 4, "#9040c0")
    c.plate(5, 10, 27, 29, "#4a4f58")
    c.rect(8, 13, 24, 22, "#1c0c2c")
    c.stamp(["..p......p......", ".p.p....p.p.....", "p...p..p...p..p.", ".....pp.....pp..",
             "................", "..q.q....q...q..", ".q.q.q..q.q.q.q.", "q.....qq...q...q"], 8, 14,
            {"p": "#e080ff", "q": "#9040c0"})
    c.disc(10.5, 25.5, 2, "#26282e"); c.px(10, 25, "#b9c0c8")
    c.rect(15, 24, 18, 27, "#9040c0"); c.rect(20, 24, 23, 27, "#c03028")
    c.outline()


def tracker(c, turn=None):
    mx, my = 15.5, 16.5
    c.rect(13, 0, 19, 4, "#b08818"); c.rect(14, 1, 18, 2, "#f0d060")
    c.disc(mx, my, 13.6, "#5a606a"); c.disc(mx - 0.5, my - 0.5, 12.9, "#b9c0c8"); c.disc(mx, my, 11.8, "#8b929c")
    c.disc(mx, my, 10.6, "#145028"); c.disc(mx, my, 10.6, "#208038", r_in=9.4)
    for x, y in ((15, 7), (15, 25), (6, 16), (24, 16)):
        c.rect(x, y, x + 2, y + 2, "#58c070")
    if turn is not None:  # one needle, rotated: `turn` 32nds clockwise from straight ahead
        s, a = math.sin(turn * math.pi / 16), math.cos(turn * math.pi / 16)
        for y in range(c.h):
            for x in range(c.w):
                dx, dy = x - mx, y - my
                along, across = dx * s - dy * a, dx * a + dy * s
                if abs(across) <= 2.9 * (1 - abs(along) / 10.5):
                    lit = across < 0
                    c.px(x, y, ("#ff5a40" if lit else "#b81c18") if along > 0 else ("#f4f8fc" if lit else "#a4acb8"))
        c.rect(15, 16, 17, 18, "#2a2e34")
    c.outline()


tex("item/tracker")(tracker)
for _turn in range(32):
    tex(f"item/tracker_{_turn:02}")(lambda c, turn=_turn: tracker(c, turn))


@tex("item/poison_powder")
def poison_powder(c):
    c.stamp([
        "..........ll............",
        ".........llgm...........",
        ".......lllgggm..........",
        "......llgpggmm.ll.......",
        ".....llgggggmmlggm......",
        "....lggggggpmmggpmm.....",
        "...llggpgggmmgggmmmm....",
        "..lgggggggmmpgggggmmd...",
        ".lgggpgggggggggpmmmmdd..",
        "lgggggggmmgggggmmpmmmdd.",
        "mmmpmmmmmmmmmmmmmmmmdddd",
        "..dddddddddpdddddddddd..",
    ], 4, 14, {"l": "#b0d860", "g": "#80a838", "m": "#587430", "d": "#3c4a2c", "p": "#8838a0"})
    for x, y, col in ((4, 19, "#80a838"), (8, 13, "#8838a0"), (25, 17, "#b0d860"), (28, 22, "#8838a0"), (2, 27, "#80a838")):
        c.rect(x, y, x + 2, y + 2, col)
    c.outline()


@tex("item/sulfur")
def sulfur(c):
    # three pointed crystals with flat facets, on a rocky base
    def shard(tx, ty, hw, shoulder, base):
        for y in range(ty, base):
            w = min(hw, (y - ty) * hw // shoulder + 1)
            for x in range(tx - w, tx + w):
                c.px(x, y, "#fff488" if x < tx - w // 2 else "#f0d020" if x < tx + w // 3 else "#b88c10")
        c.line(tx - hw, ty + shoulder, tx - 1, ty + shoulder + 2, "#fffcc8")
        c.line(tx, ty + shoulder + 2, tx + hw - 1, ty + shoulder, "#8c6408")
        c.line(tx - 1, ty + shoulder + 2, tx - 1, base - 1, "#fffcc8")

    shard(8, 11, 5, 5, 26)
    shard(24, 14, 4, 4, 27)
    shard(16, 3, 6, 7, 27)
    c.stamp(["..yyoo....yyyo....yo..", "yyooooddyyooooddyyoodd", ".ddddddddddddddddddd.."], 5, 25,
            {"y": "#e8c828", "o": "#b08818", "d": "#705008"})
    c.outline()


@tex("item/missile_module")
def missile_module(c):
    def f(u, v):
        a = abs(v)
        if -15 <= u < -12 and a <= 2.6 + (-12 - u) * 0.4:
            return cyl("#4a4f58", v, 4)            # nozzle
        if -12 <= u < 9 and a <= 4.6:
            if -3 <= u < -2 or 6 <= u < 7:
                return cyl("#8b929c", v, 4.6)      # panel seams
            return cyl("#c0c6ce", v, 4.6)
        if -13 <= u < -4 and a <= min(9, 4.6 + (-4 - u) * 0.8):
            return "#a8b0b8" if v < 0 else "#646a74"  # fins
        if 9 <= u < 13 and a <= 4.6:
            if u >= 10.5 and a <= 3:
                return "#22242a"                   # empty warhead socket
            return cyl("#8b929c", v, 4.6)
    diag(c, f)
    c.outline()
