"""Missile launcher sheets: one sheet per tier (platform, control panel, t1 frame), plus the t2/t3 frame sheets."""
from lib import tex, shade

IRON, OLIVE, STEEL, LSTEEL, TI = "#4a4f58", "#5d6644", "#8b929c", "#b9c0c8", "#373b47"
DARK, HOLE, YEL, RED, GREEN, CYAN, COP = "#26282e", "#1a1c20", "#e0b020", "#c03028", "#40d060", "#40c8e8", "#b8703c"

# support frame faces (model uv * 8): 16x6 long sides, 8x6 ends, 16x8 top and bottom
SIDES = [(65, 73, 81, 79), (89, 73, 105, 79)]
ENDS = [(57, 73, 65, 79), (81, 73, 89, 79)]
TOP, BOTTOM = (65, 65, 81, 73), (81, 65, 97, 73)


def frame(c, metal, lamp=None, gusset=None):
    for x0, y0, x1, y1 in SIDES + ENDS + [TOP, BOTTOM]:
        c.rect(x0, y0, x1, y1, HOLE)
        for a in range(x0, x1 - 4, 8):  # one X brace per 8px bay
            c.line(a + 1, y0 + 1, a + 6, y1 - 2, shade(metal, 1.15))
            c.line(a + 1, y1 - 2, a + 6, y0 + 1, shade(metal, 1.45))
        c.rect(x0, y0, x1, y0 + 1, shade(metal, 1.4))
        c.rect(x0, y1 - 1, x1, y1, shade(metal, 0.6))
        for a in range(x0, x1, 8):
            c.rect(a, y0, a + 1, y1, shade(metal, 1.2))
            c.rect(a + 7, y0, a + 8, y1, shade(metal, 0.7))
            if gusset:
                c.px(a + 1, y0 + 1, gusset); c.px(a + 6, y1 - 2, gusset)
            if lamp:
                c.px(a + 3, y0, lamp); c.px(a + 4, y0, lamp)


def slab(c, metal, edge):
    """Platform t1/t2 side faces (16x1) and underside; `edge(x0, x1)` paints a 1px side."""
    for x0 in (0, 16, 32, 48):
        edge(x0, x0 + 16)
    c.plate(32, 111, 48, 127, shade(metal, 0.7))
    c.line(34, 113, 45, 124, shade(metal, 0.5)); c.line(45, 113, 34, 124, shade(metal, 0.5))
    c.rivets(32, 111, 48, 127, metal, 1)


def t1(c):
    # pad: riveted iron, painted olive ring, two scorch slots
    c.plate(16, 111, 32, 127, IRON)
    c.disc(23.5, 118.5, 6, OLIVE); c.disc(23.5, 118.5, 6, shade(OLIVE, 1.35), 5)
    c.disc(23.5, 118.5, 2.6, DARK)
    for x in (19, 27):
        c.rect(x, 116, x + 2, 122, HOLE); c.px(x, 122, COP); c.px(x + 1, 115, COP)
    for x, y in ((17, 112), (29, 112), (17, 124), (29, 124), (23, 112), (23, 124)):
        c.px(x, y, LSTEEL); c.px(x + 1, y + 1, DARK)

    def edge(a, b):
        c.rect(a, 127, b, 128, OLIVE)
        for x in range(a + 1, b, 4):
            c.px(x, 127, LSTEEL)
    slab(c, IRON, edge)
    # posts: e n w s are 2x12, caps 2x2
    for x in (0, 2, 4, 6):
        c.rect(x, 22, x + 1, 34, shade(IRON, 1.25)); c.rect(x + 1, 22, x + 2, 34, shade(IRON, 0.7))
        for y in (23, 28, 32):
            c.px(x, y, LSTEEL); c.px(x + 1, y, DARK)
        c.rect(x, 25, x + 2, 27, OLIVE)
    c.rect(2, 20, 4, 22, STEEL); c.rect(4, 20, 6, 22, DARK)
    # panel stem (1x8 faces) with a copper cable on the front
    for x in (0, 1, 3, 4, 5):
        c.rect(x, 36, x + 1, 44, shade(OLIVE, 1.2 if x in (1, 3) else 0.75))
        c.px(x, 37, LSTEEL); c.px(x, 42, DARK)
    c.rect(1, 39, 3, 44, OLIVE); c.line(2, 36, 2, 43, COP); c.px(1, 37, LSTEEL)
    c.rect(1, 35, 3, 36, STEEL); c.rect(3, 35, 5, 36, DARK)
    # desk top 10x5: two cream gauges and a red button
    c.rect(20, 30, 30, 35, OLIVE)
    for x in (20, 24):
        c.rect(x, 31, x + 3, 34, "#e8e0c0"); c.px(x + 1, 30, DARK); c.px(x + 1, 34, DARK)
    c.line(21, 32, 20, 31, DARK); c.line(25, 32, 26, 31, RED)
    c.rect(28, 31, 30, 33, RED); c.px(28, 31, "#f07060"); c.rect(28, 33, 30, 34, DARK)
    c.rect(30, 30, 40, 35, shade(OLIVE, 0.6)); c.rivets(30, 30, 40, 35, OLIVE, 0)
    for x0, x1 in ((15, 20), (20, 30), (30, 35), (35, 45)):
        c.rect(x0, 35, x1, 36, shade(OLIVE, 0.85)); c.px(x0 + 1, 35, LSTEEL); c.px(x1 - 2, 35, LSTEEL)
    frame(c, IRON, gusset=COP)


for n in ("block/launcher_platform_t1", "block/launcher_control_panel_t1", "block/launcher_support_frame_t1", "entity/launcher0"):
    tex(n, 128)(t1)


def t2(c):
    # pad: clean steel, hazard border, target ring with crosshair, side scorch slots
    c.hazard(16, 111, 32, 127, step=2)
    c.plate(18, 113, 30, 125, STEEL)
    c.disc(23.5, 118.5, 4.6, DARK, 3.4)
    c.line(23, 114, 23, 123, LSTEEL); c.line(19, 118, 28, 118, LSTEEL)
    c.rect(23, 118, 25, 120, RED)
    for x in (19, 28):
        c.rect(x, 115, x + 1, 123, HOLE)
    slab(c, STEEL, lambda a, b: c.hazard(a, 127, b, 128, step=2))
    # short clamp blocks: 2x4 sides, 2x2 caps
    for x in (63, 65, 67, 69):
        c.rect(x, 2, x + 2, 6, STEEL); c.rect(x, 2, x + 2, 3, LSTEEL); c.rect(x, 4, x + 2, 5, YEL)
        c.px(x + 1, 5, IRON)
    c.rect(65, 0, 67, 2, LSTEEL); c.px(65, 0, DARK); c.px(66, 1, DARK)
    c.rect(67, 0, 69, 2, IRON)
    # stem
    for x in (0, 1, 3, 4, 5):
        c.rect(x, 36, x + 1, 44, LSTEEL if x in (1, 3) else IRON); c.rect(x, 41, x + 1, 43, YEL)
    c.rect(1, 36, 3, 44, STEEL); c.rect(1, 36, 2, 44, LSTEEL); c.rect(1, 41, 2, 42, YEL); c.rect(2, 42, 3, 43, YEL)
    c.px(2, 37, GREEN)
    c.rect(1, 35, 3, 36, LSTEEL); c.rect(3, 35, 5, 36, IRON)
    # desk top: radar screen (6x5) beside a keypad
    c.rect(20, 30, 26, 35, "#0c3018")
    c.disc(22.5, 32, 2.3, "#1c7034", 1.4); c.line(22, 32, 24, 30, GREEN); c.px(22, 32, GREEN); c.px(21, 33, "#c0ffc8")
    c.rect(26, 30, 30, 35, DARK)
    for y in (31, 33):
        c.px(27, y, LSTEEL); c.px(29, y, LSTEEL)
    c.px(29, 33, RED)
    c.plate(30, 30, 40, 35, IRON); c.rect(32, 32, 38, 33, HOLE)
    for x0, x1 in ((15, 20), (20, 30), (30, 35), (35, 45)):
        c.hazard(x0, 35, x1, 36, step=2)


for n in ("block/launcher_platform_t2", "block/launcher_control_panel_t2", "entity/launcher1"):
    tex(n, 128)(t2)


def t3(c):
    # pad halves (11x6 top): dark titanium, half target arcs around a slot, hazard outer edge
    c.plate(6, 80, 17, 86, TI)
    c.disc(11, 86, 4.8, CYAN, 3.8); c.disc(11, 86, 2, "#1d6a80")
    c.rect(7, 81, 8, 85, HOLE); c.rect(15, 81, 16, 85, HOLE)
    c.hazard(6, 80, 17, 81, step=2)
    c.plate(17, 80, 28, 86, shade(TI, 0.7)); c.rect(19, 83, 26, 84, "#1d6a80")
    for x0, x1 in ((0, 6), (6, 17), (17, 23), (23, 34)):
        c.plate(x0, 86, x1, 92, TI)
        c.rect(x0 + 1, 88, x1 - 1, 89, CYAN); c.px((x0 + x1) // 2, 88, "#d0f8ff")
        c.rect(x0 + 1, 90, x1 - 1, 91, HOLE)
    # body 8x9x3
    for x0, x1 in ((0, 3), (11, 14)):
        c.plate(x0, 33, x1, 42, TI); c.rect(x0 + 1, 34, x0 + 2, 41, CYAN)
    c.plate(3, 33, 11, 42, TI)
    for x, col in zip((4, 6, 8), (GREEN, YEL, RED)):
        c.px(x, 35, col); c.px(x + 1, 35, shade(col, 0.6))
    c.vent(4, 37, 10, 41, TI, 2)
    c.plate(14, 33, 22, 42, shade(TI, 0.85)); c.line(17, 34, 17, 40, CYAN); c.line(17, 37, 20, 37, CYAN)
    c.plate(3, 30, 11, 33, STEEL); c.rect(11, 30, 19, 33, DARK)
    # desk: many small lamps on top
    c.rect(8, 19, 18, 27, DARK); c.frame(8, 19, 18, 27, TI)
    lamps = (GREEN, CYAN, YEL, CYAN, RED, GREEN)
    for j, y in enumerate((20, 22)):
        for i, x in enumerate((9, 11, 13, 15)):
            c.px(x, y, lamps[(i + 2 * j) % 6])
    for x in (9, 11, 13):
        c.px(x, 24, LSTEEL)
    c.rect(15, 24, 17, 26, RED); c.rect(9, 25, 14, 26, CYAN)
    c.plate(18, 19, 28, 27, TI)
    for x0, x1 in ((0, 8), (8, 18), (18, 26), (26, 36)):
        c.rect(x0, 27, x1, 28, TI); c.rect(x0 + 2, 27, x1 - 2, 28, CYAN)
    # wide target map (10x8): grid, coastline, red reticle
    c.rect(1, 1, 11, 9, "#0a2838")
    c.line(1, 5, 10, 5, "#14506a"); c.line(4, 1, 4, 8, "#14506a")
    c.stamp("##..../###.../.##.../..##../...#..", 1, 2, {"#": "#2c9060"})
    c.stamp(".#./#.#/.#.", 6, 3, {"#": RED}); c.px(7, 4, "#ffffff")
    c.px(9, 2, CYAN); c.px(8, 7, CYAN); c.px(9, 7, CYAN)
    c.plate(12, 1, 22, 9, TI); c.vent(14, 3, 20, 7, TI, 2)
    c.rect(1, 0, 11, 1, STEEL); c.rect(11, 0, 21, 1, DARK)
    for x in (0, 11):
        c.rect(x, 1, x + 1, 9, STEEL); c.px(x, 4, CYAN)
    # rear mast 2x10x1
    for x0, x1 in ((25, 26), (26, 28), (28, 29), (29, 31)):
        c.rect(x0, 1, x1, 11, TI)
        for y in (2, 5, 8):
            c.rect(x0, y, x1, y + 1, CYAN)
        c.rect(x0, 10, x1, 11, STEEL)
    c.rect(26, 0, 28, 1, RED); c.rect(28, 0, 30, 1, DARK)


for n in ("block/launcher_platform_t3", "block/launcher_control_panel_t3", "entity/launcher2"):
    tex(n, 256)(t3)


@tex("block/launcher_support_frame_t2", 128)
def frame_t2(c):
    frame(c, STEEL, gusset=YEL)


@tex("block/launcher_support_frame_t3", 128)
def frame_t3(c):
    frame(c, "#565c70", lamp=CYAN)
