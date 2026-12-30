"""Machine sheets: cruise launcher, EMP tower, radar station, missile coordinator."""
from lib import tex, shade

GUN, STEEL, LIGHT, OLIVE, DARK = "#4a4f58", "#8b929c", "#b9c0c8", "#5d6644", "#26282e"
YEL, RED, GRN, CYAN, COP = "#e0b020", "#c03028", "#40d060", "#40c8e8", "#b8703c"


def box(c, faces, col, t=1):
    for r in faces.values():
        c.plate(*r, col, t)


# ---------------------------------------------------------------- cruise launcher
@tex("block/cruise_launcher", 128)
@tex("entity/cruise_launcher", 128)
def cruise(c):
    body = dict(e=(0, 14, 14, 28), w=(28, 14, 42, 28), u=(14, 0, 28, 14), d=(28, 0, 42, 14), n=(14, 14, 28, 28), s=(42, 14, 56, 28))
    box(c, body, OLIVE)
    for side, (x, y) in (("e", (0, 14)), ("w", (28, 14))):
        c.hazard(x + 1, y + 10, x + 13, y + 13, step=2)
        c.tube(x + 1, y + 3, x + 13, y + 6, STEEL, horizontal=True)  # cradle rail
        c.rect(x + 3, y + 2, x + 4, y + 7, DARK); c.rect(x + 10, y + 2, x + 11, y + 7, DARK)
    c.rect(5, 21, 9, 23, DARK); c.px(6, 21, RED); c.px(7, 21, "#ff8070")  # armed lamp
    c.vent(32, 21, 38, 23, OLIVE, 2)
    # top: trough holding the missile, nose toward the front
    c.plate(17, 1, 25, 13, GUN, sunk=True)
    c.tube(19, 3, 23, 12, LIGHT)
    c.rect(20, 1, 22, 3, RED); c.px(19, 2, RED); c.px(22, 2, shade(RED, .7))
    c.rect(19, 6, 23, 7, YEL)
    c.rect(18, 10, 19, 12, STEEL); c.rect(23, 10, 24, 12, STEEL)
    for y in (4, 8):
        c.rect(17, y, 19, y + 1, STEEL); c.rect(23, y, 25, y + 1, STEEL)
    c.px(15, 1, RED); c.px(26, 1, RED)
    c.rivets(28, 0, 42, 14, OLIVE); c.vent(31, 4, 39, 10, OLIVE, 2)
    # front: launch mouth
    c.disc(20.5, 20, 4.6, STEEL); c.disc(20.5, 20, 3.4, DARK); c.disc(20.5, 20, 1.5, LIGHT); c.px(20, 19, RED)
    c.hazard(15, 25, 27, 27, step=2); c.px(16, 16, RED); c.px(25, 16, RED)
    # back: blast deflector
    c.plate(44, 16, 54, 25, GUN, sunk=True); c.vent(45, 18, 53, 24, STEEL, 2); c.hazard(43, 25, 55, 27, step=2)
    # hydraulic legs (shared by all four)
    for x in (0, 2, 4, 6):
        c.rect(x, 62, x + 2, 68, GUN); c.rect(x, 62, x + 1, 65, LIGHT); c.rect(x + 1, 62, x + 2, 65, STEEL)
        c.rect(x, 65, x + 2, 66, YEL); c.rect(x, 67, x + 2, 68, DARK)
    c.plate(2, 60, 4, 62, STEEL); c.rect(4, 60, 6, 62, DARK)


# ---------------------------------------------------------------- EMP tower
@tex("block/emp_tower", 128)
@tex("entity/emp_tower", 128)
def emp(c):
    base = dict(e=(0, 16, 16, 22), w=(32, 16, 48, 22), u=(16, 0, 32, 16), d=(32, 0, 48, 16), n=(16, 16, 32, 22), s=(48, 16, 64, 22))
    box(c, base, GUN)
    for k in "ews":
        x0, y0, x1, y1 = base[k]
        c.vent(x0 + 3, y0 + 2, x0 + 13, y0 + 5, GUN, 2)
    c.rect(20, 16, 28, 22, YEL); c.stamp("...##./..##../.####./...##./..##../.#....", 21, 16, {"#": DARK})
    c.px(18, 19, CYAN); c.px(29, 19, CYAN)
    c.disc(23.5, 7.5, 6.2, COP, 4.2); c.disc(23.5, 7.5, 4.2, DARK); c.disc(23.5, 7.5, 2.4, CYAN, 1.2)
    c.rivets(16, 0, 32, 16, GUN, 1); c.rivets(32, 0, 48, 16, GUN)
    # core: copper coils round a dark centre
    for x in (0, 10, 20, 30):
        c.rect(x, 34, x + 10, 42, DARK)
        for y in (35, 37, 39):
            c.tube(x + 1, y, x + 9, y + 1, COP)
        c.rect(x + 4, 34, x + 6, 42, DARK); c.rect(x + 4, 37, x + 6, 39, CYAN)
        c.rect(x, 34, x + 10, 35, STEEL); c.rect(x, 41, x + 10, 42, GUN)
    for x in (10, 20):
        c.plate(x, 24, x + 10, 34, GUN)
    c.disc(14.5, 28.5, 4, COP, 2.5); c.disc(14.5, 28.5, 1.6, DARK); c.disc(24.5, 28.5, 3, GUN, 2)
    # upper post: ceramic insulator stack under the cap
    for x in (66, 70, 74, 78):
        c.tube(x, 4, x + 4, 15, DARK)
        for y in (4, 7, 10):
            c.tube(x, y, x + 4, y + 2, "#d8d4c4")
        c.rect(x, 13, x + 4, 14, CYAN)
    c.plate(70, 0, 74, 4, LIGHT); c.rect(71, 1, 73, 3, CYAN); c.rect(74, 0, 78, 4, DARK)
    # side struts: two thin columns with copper bands and glow tips
    for r in ((66, 18, 68, 36), (68, 18, 69, 36), (69, 18, 71, 36), (71, 18, 72, 36),
              (73, 17, 74, 35), (74, 17, 76, 35), (76, 17, 77, 35), (77, 17, 79, 35)):
        x0, y0, x1, y1 = r
        c.rect(*r, STEEL); c.rect(x0, y0, x0 + 1, y1, LIGHT)
        c.rect(x0, y0, x1, y0 + 2, CYAN)
        for y in range(y0 + 5, y1 - 3, 5):
            c.rect(x0, y, x1, y + 2, COP)
        c.rect(x0, y1 - 2, x1, y1, DARK)
    c.rect(68, 16, 70, 18, CYAN); c.rect(74, 16, 76, 17, CYAN); c.rect(69, 16, 70, 18, GUN); c.rect(76, 16, 78, 17, GUN)
    # glowing rings (the thin cross bars)
    for r in ((85, 16, 101, 17), (103, 16, 119, 17), (101, 16, 103, 17), (119, 16, 121, 17),
              (85, 21, 87, 22), (103, 21, 105, 22), (87, 21, 103, 22), (105, 21, 121, 22)):
        c.rect(*r, CYAN)
    for r in ((101, 0, 103, 16), (103, 0, 105, 16)):
        c.rect(*r, CYAN)
        for y in (3, 8, 12):
            c.rect(r[0], y, r[2], y + 1, "#d0f8ff")
    for r in ((87, 19, 103, 21), (103, 19, 119, 21)):
        c.rect(*r, CYAN); c.rect(r[0], 20, r[2], 21, shade(CYAN, .75))
        for x in range(r[0] + 3, r[2], 5):
            c.rect(x, 19, x + 1, 21, "#d0f8ff")


# ---------------------------------------------------------------- radar station
def dish(c, x, y, n):
    """Top of a dish layer: round light-steel bowl, ring and cross ribs, dark feed; gunmetal corners."""
    c.rect(x, y, x + n, y + n, GUN)
    m = n / 2 - .5
    c.disc(x + m, y + m, n / 2, "#e4e8ec")
    c.disc(x + m, y + m, n / 2 - 1.2, shade(LIGHT, .95))
    if n > 8:
        c.disc(x + m, y + m, n / 2 - 2.6, STEEL, n / 2 - 3.6)
    c.line(x + n // 2, y + 1, x + n // 2, y + n - 2, STEEL); c.line(x + 1, y + n // 2, x + n - 2, y + n // 2, STEEL)
    c.disc(x + m, y + m, 1.6, DARK)


@tex("block/radar_station", 128)
@tex("entity/radar", 128)
def radar(c):
    base = dict(e=(0, 43, 14, 53), w=(28, 43, 42, 53), u=(14, 29, 28, 43), d=(28, 29, 42, 43), n=(14, 43, 28, 53), s=(42, 43, 56, 53))
    box(c, base, GUN)
    # front: round green sweep screen
    c.disc(20.5, 47.5, 4.6, LIGHT); c.disc(20.5, 47.5, 3.8, "#0c2814")
    c.disc(20.5, 47.5, 2.2, "#1c6030", 1.6); c.line(20, 47, 23, 45, GRN); c.line(20, 47, 20, 44, "#288840")
    c.px(18, 49, GRN); c.px(22, 49, "#a0ffb0")
    c.px(26, 45, RED); c.px(26, 48, YEL); c.px(15, 45, GRN)
    c.vent(3, 46, 11, 51, GUN, 2)
    c.plate(30, 45, 40, 51, STEEL); c.px(38, 48, DARK); c.rivets(30, 45, 40, 51, STEEL, 1)
    c.vent(45, 45, 49, 50, GUN, 2); c.line(52, 45, 52, 52, DARK); c.rect(51, 47, 54, 49, YEL)
    c.plate(17, 32, 25, 40, STEEL); c.disc(20.5, 35.5, 2.5, DARK, 1); c.rivets(14, 29, 28, 43, GUN, 1)
    # foot plate
    foot = dict(e=(0, 16, 16, 20), w=(32, 16, 48, 20), u=(16, 0, 32, 16), d=(32, 0, 48, 16), n=(16, 16, 32, 20), s=(48, 16, 64, 20))
    box(c, foot, STEEL)
    for k in "ewns":
        x0, y0, x1, y1 = foot[k]
        c.hazard(x0 + 1, y0 + 1, x1 - 1, y1 - 1, step=2)
    c.rivets(16, 0, 32, 16, STEEL, 1); c.rivets(32, 0, 48, 16, STEEL)
    # dish layers
    for r in ((0, 75, 12, 76), (24, 75, 36, 76), (12, 75, 24, 76), (36, 75, 48, 76),
              (87, 73, 97, 74), (107, 73, 117, 74), (97, 73, 107, 74), (117, 73, 127, 74)):
        c.rect(*r, STEEL)
    for r in ((0, 86, 8, 88), (16, 86, 24, 88), (8, 86, 16, 88), (24, 86, 32, 88)):
        c.rect(*r, GUN); c.rect(r[0], 86, r[2], 87, LIGHT)
    dish(c, 12, 63, 12); dish(c, 97, 63, 10); dish(c, 8, 78, 8)
    c.disc(11.5, 81.5, 2.2, DARK); c.px(11, 81, RED)
    for x, y, n in ((24, 63, 12), (16, 78, 8), (107, 63, 10)):
        c.plate(x, y, x + n, y + n, GUN); c.line(x + 1, y + 1, x + n - 2, y + n - 2, STEEL); c.line(x + 1, y + n - 2, x + n - 2, y + 1, STEEL)


# ---------------------------------------------------------------- missile coordinator
def screen(c, x, on, kind):
    """A 24x20 monitor face at (x, 108)."""
    c.plate(x, 108, x + 24, 128, GUN)
    c.rect(x + 2, 110, x + 22, 125, "#0c2416" if on else "#232c3c")
    c.px(x + 21, 126, GRN if on else YEL)
    if not on:
        c.line(x + 4, 115, x + 8, 111, "#34405a"); c.rect(x + 11, 117, x + 13, 119, "#5878a0")
        return
    if kind == "map":
        c.stamp(["..###.......##....", ".#####....#####...", "..###....######...", "...##.....###.....",
                 "...#.......#...##.", "...............###"], x + 3, 113, {"#": "#1c7034"})
        for i in range(15):
            if i % 2 == 0:
                c.px(x + 5 + i, 121 - round(9 * (1 - ((i - 7) / 7) ** 2)), GRN)
        c.rect(x + 4, 120, x + 7, 123, CYAN); c.stamp("#.#/.#./#.#", x + 18, 120, {"#": RED})
    else:  # targeting: coordinates and reticle
        for y, w in ((112, 7), (115, 5), (118, 8), (121, 4)):
            c.rect(x + 3, y, x + 3 + w, y + 1, GRN)
        c.disc(x + 16, 117, 4.4, GRN, 3.4); c.line(x + 16, 111, x + 16, 123, "#288840"); c.line(x + 11, 117, x + 21, 117, "#288840")
        c.rect(x + 16, 117, x + 17, 118, RED)


def coordinator(c, on, fill):
    if fill:
        c.rect(0, 0, 256, 128, "#30343c")
    # crossed legs, long beams
    for r in ((0, 104, 68, 108), (76, 104, 144, 108), (68, 104, 76, 108), (144, 104, 152, 108)):
        c.tube(*r, GUN, horizontal=True)
    for x in (68, 76):
        c.tube(x, 36, x + 8, 104, GUN)
        for y in (40, 70, 98):
            c.rect(x, y, x + 8, y + 2, STEEL)
    # centre column
    for x in (224, 232, 240, 248):
        c.tube(x, 68, x + 8, 92, STEEL); c.rect(x, 72, x + 8, 74, DARK); c.rect(x, 86, x + 8, 88, DARK)
    c.plate(232, 60, 240, 68, GUN); c.plate(240, 60, 248, 68, DARK)
    # monitors: screen on the front, casing on the back
    screen(c, 0, on, "map")
    c.plate(24, 108, 48, 128, GUN); c.vent(28, 112, 44, 118, GUN, 2); c.rect(33, 119, 39, 128, DARK); c.px(29, 122, RED)
    # pedestals
    for x in (200, 212, 228, 240):
        w = 16 if x == 240 else 12 if x in (200, 228) else 16
        c.plate(x, 104, x + w, 128, OLIVE); c.hazard(x + 1, 122, x + w - 1, 126, step=2); c.vent(x + 3, 109, x + w - 3, 116, OLIVE, 2)
    c.plate(212, 92, 228, 104, OLIVE); c.plate(228, 92, 244, 104, DARK)
    # posts
    for x in (184, 188, 192, 196):
        c.tube(x, 112, x + 4, 128, STEEL); c.rect(x, 112, x + 4, 114, GRN if on else DARK)
    c.plate(188, 108, 192, 112, GUN); c.plate(192, 108, 196, 112, DARK)
    # shelf under the screens
    for r in ((84, 100, 92, 104), (124, 100, 132, 104), (92, 100, 124, 104), (132, 100, 164, 104), (92, 92, 124, 100), (124, 92, 156, 100)):
        c.plate(*r, STEEL)
    c.rect(96, 101, 120, 103, DARK)
    for x in range(98, 119, 5):
        c.px(x, 101, GRN if on else "#38485c")
    # push buttons
    for r in ((48, 124, 52, 128), (56, 124, 60, 128), (52, 124, 56, 128), (60, 124, 64, 128), (60, 120, 64, 124)):
        c.plate(*r, RED if on else shade(RED, .55))
    c.plate(52, 120, 56, 124, RED if on else shade(RED, .55)); c.px(53, 121, "#ffa090" if on else "#a05048")
    # feet
    for r in ((0, 96, 12, 104), (24, 96, 36, 104), (12, 96, 24, 104), (36, 96, 48, 104)):
        c.plate(*r, GUN); c.rect(r[0] + 1, 101, r[2] - 1, 103, DARK)
    c.plate(12, 84, 24, 96, STEEL); c.disc(17.5, 89.5, 3, DARK, 1.5); c.plate(24, 84, 36, 96, DARK)
    # keyboard
    for r in ((64, 124, 76, 128), (100, 124, 112, 128), (76, 124, 100, 128), (112, 124, 136, 128)):
        c.plate(*r, GUN)
    c.plate(76, 112, 100, 124, GUN); c.plate(100, 112, 124, 124, DARK)
    key = "#c8ffd0" if on else STEEL
    for y in (114, 117):
        for x in range(78, 97, 3):
            c.rect(x, y, x + 2, y + 2, key)
    c.rect(82, 120, 92, 122, key); c.rect(95, 120, 98, 122, RED)
    c.rect(78, 126, 98, 127, GRN if on else DARK)


@tex("block/missile_coordinator", 256, 128)
def coord_block(c):
    coordinator(c, False, False)


@tex("entity/missile_coordinator_off", 256, 128)
def coord_off(c):
    coordinator(c, False, False)


@tex("entity/missile_coordinator_on", 256, 128)
def coord_on(c):
    coordinator(c, True, True)
