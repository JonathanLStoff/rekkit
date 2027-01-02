"""Alveary, apiary, bee house and wild beehives: 40 block faces."""
from kit import Canvas, pick, ramp

WOOD, BEAM = ramp("#b07c30"), ramp("#64401f")  # smoked golden timber and its frame
OAK, BRASS = ramp("#c29a5a"), ramp("#d0a638")
RED, STRAW = ramp("#8a4632"), ramp("#d2b252")
IRON, COPPER = ramp("#8b919b"), ramp("#b8673a")
HONEY, HOLE, BLACK = ramp("#eaa01c"), "#241508", "#1c1008"
BEE = {"y": "#ffd23a", "k": "#241508", "w": "#eaf6ff"}


def boards(r, h=4, seed="b", vertical=False):
    c = Canvas()
    for y in range(0, 16, h):
        c.rect(0, y, 16, h, r[2]), c.rect(0, y, 16, 1, r[3]), c.rect(0, y + h - 1, 16, 1, r[0])
        for i in range(3):
            x = pick(seed, i, y, 12)
            c.rect(x, y + 1 + i % max(1, h - 2), 3 + i, 1, r[1])
        j = pick(seed, 7, y, 14) + 1
        c.rect(j, y, 1, h - 1, r[0]), c.px(j + 1, y + 1, r[4])
    if vertical:
        c.p = [list(col) for col in zip(*c.p)]
    return c


def bees(c, *at):
    for x, y in at:
        c.grid([".ww.", "ykyk", ".yk."], BEE, x, y)


# ---- alveary ----
def beam(c, x):
    c.rect(x, 0, 3, 16, BEAM[2]), c.rect(x, 0, 1, 16, BEAM[3]), c.rect(x + 2, 0, 1, 16, BEAM[0])
    for y in (3, 12):
        c.px(x + 1, y, BRASS[3]), c.px(x + 1, y + 1, BEAM[0])


def panel(left=True, right=True):
    c = boards(WOOD, 4, "alv", vertical=True)
    c.rect(0, 0, 16, 2, BEAM[2]), c.rect(0, 0, 16, 1, BEAM[3]), c.rect(0, 2, 16, 1, WOOD[0])
    c.rect(0, 14, 16, 2, BEAM[2]), c.rect(0, 14, 16, 1, BEAM[3]), c.rect(0, 15, 16, 1, BEAM[0])
    if left:
        beam(c, 0)
    if right:
        beam(c, 13)
    return c


def side():
    """Beam on the left only; the arched trim runs off the right edge into the neighbour."""
    c = panel(right=False)
    for x, y in zip(range(3, 16), (11, 9, 7, 6, 5, 4, 4, 3, 3, 3, 3, 3, 3)):
        c.px(x, y, BEAM[3]), c.px(x, y + 1, BEAM[1]), c.px(x, y + 2, WOOD[0])
    return c


def entrance():
    c = panel()
    c.grid(["..FFFFFF..",
            ".FhhhhhhF.",
            "FhhkkkkhhF",
            "FhkkkkkkhF",
            "FhkkkkkkhF",
            "FhkkkkkkhF",
            "FhkkkkkkhF"], {"F": BEAM[3], "h": "#3a2310", "k": BLACK}, 3, 4)
    c.rect(2, 11, 12, 1, WOOD[4]), c.rect(2, 12, 12, 1, WOOD[2]), c.rect(3, 13, 10, 1, BEAM[0])
    bees(c, (4, 8), (9, 5))
    return c


def fan(on):
    c = panel()
    c.disc(7.5, 7.5, 6.3, IRON[0]), c.disc(7.5, 7.5, 5.8, IRON[3]), c.disc(7.8, 7.8, 5.2, IRON[1])
    c.disc(7.5, 7.5, 4.6, "#2e6f7c" if on else "#1d2026")
    q = [(0, -1), (0, -2), (0, -3), (1, -3), (1, -2)] if not on else [(0, -1), (1, -1), (1, -2), (2, -2), (2, -3), (3, -2)]
    for dx, dy in q:
        for turn in range(4):
            a, b = dx + .5, dy + .5
            for _ in range(turn):
                a, b = -b, a
            c.px(int(7.5 + a), int(7.5 + b), ("#b8fbff" if turn % 2 else "#e8ffff") if on else IRON[4 - turn % 2])
    c.rect(7, 7, 2, 2, BRASS[2]), c.px(7, 7, BRASS[4]), c.px(8, 8, BRASS[0])
    for x, y in ((3, 3), (12, 3), (3, 12), (12, 12)):
        c.px(x, y, IRON[4])
    return c


def heater(on):
    c = panel()
    c.bevel(2, 3, 12, 11, IRON)
    c.rect(3, 4, 10, 9, "#5a1c08" if on else "#191310")
    coil = ramp("#ff8a1c") if on else COPPER
    for i, y in enumerate((5, 8, 11)):
        c.rect(4, y, 8, 1, coil[3]), c.rect(4, y + 1, 8, 1, coil[1])
        if i < 2:
            x = 11 if i == 0 else 4
            c.rect(x, y, 1, 4, coil[3])
        if on:
            c.rect(5, y, 6, 1, "#ffe27a")
    for x in (5, 8, 11):
        c.rect(x, 4, 1, 9, IRON[2])
    return c


def sieve():
    c = panel()
    c.frame(2, 3, 12, 11, BEAM[3]), c.rect(3, 4, 10, 9, "#3b2b18")
    for y in range(4, 13):
        for x in range(3, 13):
            if x % 2 == 1 or y % 2 == 0:
                c.px(x, y, IRON[3] if x % 2 == 1 and y % 2 == 0 else IRON[2])
    for x, y in ((4, 11), (5, 11), (6, 12), (7, 11), (10, 12), (11, 11), (9, 7), (5, 5), (8, 10), (4, 12), (5, 12)):
        c.px(x, y, "#ffd92e"), c.px(x, y - 1, "#fff19a") if (x + y) % 2 else None
    return c


def stabiliser():
    c = panel()
    c.bevel(3, 3, 10, 11, BRASS)
    for x, y in ((4, 4), (11, 4), (4, 12), (11, 12)):
        c.px(x, y, BRASS[0])
    c.grid(["..oo..",
            ".oLmo.",
            "oLLmdo",
            "oLmmdo",
            "omdddo",
            ".oddo.",
            "..oo.."], {"o": "#16316b", "L": "#c4f1ff", "m": "#48b4f2", "d": "#2568c4"}, 5, 5)
    c.rect(4, 7, 2, 2, BRASS[0]), c.rect(10, 7, 2, 2, BRASS[0]), c.px(4, 7, BRASS[4]), c.px(10, 7, BRASS[4])
    return c


def swarmer(on):
    c = panel()
    c.bevel(3, 3, 10, 11, BEAM)
    pal = {"o": "#8a5208", "c": "#fff6b0", "m": "#ffd42a", "d": "#f09a10"} if on else {
        "o": HONEY[2], "c": "#3a2408", "m": "#7a5214", "d": "#5a3a0c"}
    c.grid(["...oo...",
            ".oommoo.",
            "ommccmmo",
            "omccccmo",
            "omccccmo",
            "odmccmdo",
            "oddmmddo",
            ".ooddoo.",
            "...oo..."], pal, 4, 4)
    if on:
        for x, y in ((3, 5), (12, 5), (3, 11), (12, 11), (7, 3), (8, 13)):
            c.px(x, y, "#ffe76a")
    return c


def valve():
    c = panel()
    c.disc(7.5, 8, 6, IRON[0]), c.disc(7.3, 7.8, 5.5, IRON[3]), c.disc(7.6, 8.1, 4.8, IRON[2])
    for x, y in ((7, 3), (7, 13), (2, 8), (13, 8)):
        c.px(x, y, IRON[4])
    red = ramp("#c8342a")
    c.grid(["..rrrr..",
            ".rRkkRr.",
            "rRkrrkRr",
            "rkrRRrkr",
            "rkrddrkr",
            "rdkrrkdr",
            ".rdkkdr.",
            "..rrrr.."], {"r": red[2], "R": red[4], "d": red[1], "k": IRON[0]}, 4, 4)
    c.rect(7, 7, 2, 2, BRASS[3]), c.px(8, 8, BRASS[1])
    return c


def alveary_bottom():
    c = boards(WOOD, 4, "albot")
    c.frame(0, 0, 16, 16, BEAM[2]), c.frame(1, 1, 14, 14, BEAM[1])
    for x, y in ((0, 0), (14, 0), (0, 14), (14, 14)):
        c.bevel(x, y, 2, 2, BEAM)
    for x in (4, 11):  # battens with nails
        c.rect(x, 2, 2, 12, BEAM[2]), c.rect(x, 2, 1, 12, BEAM[3])
        for y in (3, 7, 11):
            c.px(x, y, IRON[3])
    return c


# ---- apiary and bee house ----
def hive_box(r, fit, seed):
    c = boards(r, 5, seed)
    c.rect(0, 15, 16, 1, r[0]), c.rect(0, 0, 1, 16, r[3]), c.rect(15, 0, 1, 16, r[0]), c.rect(0, 0, 16, 1, r[4])
    if fit:
        for x, dx in ((0, 1), (15, -1)):
            for y, dy in ((0, 1), (15, -1)):
                c.px(x, y, fit[3]), c.px(x + dx, y, fit[2]), c.px(x, y + dy, fit[2]), c.px(x + dx, y + dy, fit[0])
    return c


def floor(r, seed, fit):
    c = boards(r, 4, seed, vertical=True)
    c.rect(0, 2, 16, 3, r[1]), c.rect(0, 2, 16, 1, r[3]), c.rect(0, 11, 16, 3, r[1]), c.rect(0, 11, 16, 1, r[3])
    for x in (2, 6, 10, 13):
        c.px(x, 3, fit), c.px(x, 12, fit)
    return c


def apiary():
    front = hive_box(OAK, BRASS, "ap1")
    front.rect(3, 11, 10, 1, OAK[0]), front.rect(3, 12, 10, 1, BLACK), front.rect(3, 13, 10, 1, OAK[4])
    front.bevel(6, 4, 4, 3, BRASS)
    side_ = hive_box(OAK, BRASS, "ap2")
    for x in (3, 7, 11):  # frame ends resting in the rebate
        side_.rect(x, 1, 2, 2, OAK[4]), side_.rect(x, 3, 2, 1, OAK[0])
    side_.bevel(4, 6, 8, 4, ramp("#8f6a38")), side_.rect(5, 7, 6, 2, HOLE), side_.rect(5, 9, 6, 1, OAK[4])
    door = hive_box(OAK, BRASS, "ap4")
    door.disc(7.5, 7, 3.4, BRASS[1]), door.disc(7.3, 6.8, 2.9, BRASS[3]), door.disc(7.5, 7, 2.1, BLACK)
    door.rect(3, 11, 10, 1, OAK[4]), door.rect(3, 12, 10, 1, OAK[2]), door.rect(4, 13, 8, 1, OAK[0])
    bees(door, (10, 3))
    lid = boards(OAK, 4, "ap7")
    lid.frame(0, 0, 16, 16, IRON[2]), lid.rect(0, 0, 16, 1, IRON[4]), lid.rect(0, 0, 1, 16, IRON[3])
    lid.rect(0, 15, 16, 1, IRON[0]), lid.frame(1, 1, 14, 14, OAK[1])
    for x, y in ((0, 0), (15, 0), (0, 15), (15, 15), (7, 0), (7, 15), (0, 7), (15, 7)):
        lid.px(x, y, BRASS[3])
    return {0: floor(OAK, "ap0", BRASS[2]), 1: front, 2: side_, 4: door, 7: lid}


def thatch_eave(c):
    for x in range(16):
        n = 3 + (1, 0, 1, 2)[x % 4]
        c.rect(x, 0, 1, n, STRAW[(3, 2, 4, 1)[x % 4]]), c.px(x, n, RED[0])
    c.rect(0, 1, 16, 1, STRAW[1])
    return c


def bee_house():
    front = thatch_eave(hive_box(RED, None, "bh1"))
    front.rect(6, 8, 4, 7, RED[1]), front.frame(5, 7, 6, 9, RED[0]), front.px(8, 11, STRAW[3])
    side_ = thatch_eave(hive_box(RED, None, "bh2"))
    side_.line(2, 14, 13, 6, RED[1]), side_.line(2, 13, 13, 5, RED[3])
    nest = thatch_eave(hive_box(RED, None, "bh4"))
    for x, y in ((2, 7), (7, 7), (12, 7), (4, 11), (10, 11)):
        nest.grid([".oo.", "hkko", ".ll."], {"o": STRAW[2], "h": STRAW[1], "k": BLACK, "l": STRAW[3]}, x - 1, y - 1)
    roof = Canvas(fill=STRAW[2])
    for y in range(16):
        for x in range(16):
            roof.px(x, y, STRAW[(3, 2, 4, 1, 3, 2)[(x * 5 + pick("roof", x, 0, 3)) % 6]])
            m = (y + (0, 1, 1, 0)[x % 4]) % 5
            if m == 4:
                roof.px(x, y, STRAW[0])
            elif m == 0:
                roof.px(x, y, STRAW[4] if x % 3 else STRAW[3])
    roof.rect(0, 7, 16, 2, RED[2]), roof.rect(0, 7, 16, 1, RED[3])
    for x in range(1, 16, 4):
        roof.px(x, 8, STRAW[4])
    return {0: floor(RED, "bh0", IRON[1]), 1: front, 2: side_, 4: nest, 7: roof}


# ---- wild hives ----
HIVES = {"forest": "#c49a52", "meadows": "#e6bc3c", "desert": "#d8b478", "jungle": "#8d9a3e",
         "end": "#cfc2d8", "snow": "#c4dcec", "swamp": "#6e6a3c", "swarm": "#a8661a"}


def nest_side(name, r):
    c = Canvas()
    for y in range(16):
        for x in range(16):
            m = (y + (0, 0, 1, 1, 1, 0, 0, -1)[(x + pick(name, 0, 0, 8)) % 8]) % 4
            c.px(x, y, r[(4, 3, 2, 0)[m]] if y < 11 else r[1])
    c.disc(7.5, 6.5, 3.4, r[1]), c.disc(7.8, 6.8, 2.8, r[0]), c.disc(7.8, 7, 2, BLACK)
    c.rect(6, 10, 4, 1, r[4])
    for i, x in enumerate((0, 4, 8, 12)):  # hanging comb cells
        y = 11 + i % 2
        c.grid([".ll.", "lkkm", "mkkm", ".mm."], {"l": r[4], "m": r[2], "k": r[0]}, x, y)
    return c


def nest_top(name, r):
    c = Canvas()
    for y in range(16):
        for x in range(16):
            dx, dy = x - 7.5, y - 7.5
            d = (dx * dx + dy * dy) ** .5
            turn = 0 if not d else __import__("math").atan2(dy, dx) / 6.2832
            t = (d + turn * 3.5) % 3.5
            c.px(x, y, r[0] if t < .8 else r[4] if t < 1.7 and dx + dy < 2 else r[3] if t < 2.3 else r[2] if dx + dy < 5 else r[1])
    c.grid([".oo.", "olmo", "omdo", ".oo."], {"o": r[0], "l": BEAM[4], "m": BEAM[2], "d": BEAM[1]}, 6, 6)
    return c


def detail(c, name, side_):
    r = ramp(HIVES[name])
    if name == "forest":
        leaf, pal = [".ll.", "lmmd", ".dd."], {"l": "#9ed04a", "m": "#5a9a2c", "d": "#2e5c1c"}
        for x, y in ((0, 0), (11, 2), (1, 8)) if side_ else ((1, 1), (11, 10), (10, 0)):
            c.grid(leaf, pal, x, y)
    elif name == "meadows":
        for i, (x, y) in enumerate(((1, 1), (12, 3), (2, 8)) if side_ else ((1, 2), (11, 1), (12, 11), (2, 11))):
            petal = ("#ffffff", "#ff7fae", "#b98cff", "#ff6a4a")[i]
            c.grid([".p.", "pyp", ".p."], {"p": petal, "y": "#ffe640"}, x, y)
    elif name == "desert":
        for x0, y0, x1, y1 in ((2, 0, 4, 4), (4, 4, 2, 8), (13, 2, 11, 6), (11, 6, 13, 10), (4, 4, 6, 3)):
            c.line(x0, y0, x1, y1, "#7a4a24")
    elif name == "jungle":
        for x in (2, 13) if side_ else (3, 12):
            for y in range(16):
                xx = x + (0, 1, 1, 0, 0, -1, -1, 0)[y % 8]
                c.px(xx, y, "#1f5a1a")
                if y % 4 == 1:
                    c.px(xx + 1, y, "#54c030"), c.px(xx + 2, y, "#3a9a24"), c.px(xx - 1, y + 1, "#54c030")
    elif name == "end":
        for i in range(14):
            x, y = pick(name, i, 1, 16), pick(name, i, 2, 16)
            if not (5 <= x <= 10 and 4 <= y <= 9):
                c.px(x, y, "#4a1c6a")
                if i % 3 == 0:
                    c.px(x + 1, y, "#8a46b4"), c.px(x, y + 1, "#8a46b4")
    elif name == "snow":
        if side_:
            for x, n in enumerate((3, 5, 2, 2, 4, 2, 1, 2, 1, 3, 2, 6, 3, 2, 4, 2)):
                c.rect(x, 0, 1, n, "#ffffff" if x % 3 else "#e2f6ff"), c.px(x, n, "#7ab4e0")
        else:
            for x, y in ((2, 2), (12, 1), (13, 12), (2, 12)):
                c.grid([".w.", "wbw", ".w."], {"w": "#ffffff", "b": "#8cc8f0"}, x - 1, y - 1)
    elif name == "swamp":
        if side_:
            for x, n in enumerate((2, 4, 7, 3, 2, 3, 2, 1, 2, 2, 3, 5, 9, 4, 2, 3)):
                c.rect(x, 0, 1, n, "#4f7a28" if x % 3 else "#3b5e1e"), c.px(x, 0, "#7ea63a"), c.px(x, n, "#2a3f16")
        else:
            for x, y, rad in ((3, 3, 2.3), (12, 11, 2.6), (12, 2, 1.4)):
                c.disc(x, y, rad, "#3b5e1e"), c.disc(x - .5, y - .5, rad - 1, "#6a9430")
    elif name == "swarm":
        if side_:
            for x, y, n in ((1, 0, 5), (12, 0, 4), (14, 6, 4), (3, 7, 3)):
                c.rect(x, y, 1, n, "#ffc22e"), c.rect(x, y + n, 2, 2, "#ffb018"), c.px(x, y + n, "#fff08a")
            bees(c, (8, 1), (11, 8))
        else:
            for x, y in ((2, 3), (12, 11)):
                c.disc(x, y, 1.6, "#ffb018"), c.px(x - 1, y - 1, "#fff08a")
            bees(c, (10, 1), (1, 11))
    return c


def pics():
    out = {f"alveary_{k}": v for k, v in {
        "plain": panel(), "bottom": alveary_bottom(), "left": side(), "right": side().mirror(),
        "entrance": entrance(), "fan_off": fan(False), "fan_on": fan(True), "heater_off": heater(False),
        "heater_on": heater(True), "sieve": sieve(), "stabiliser": stabiliser(), "swarmer_off": swarmer(False),
        "swarmer_on": swarmer(True), "valve": valve()}.items()}
    out.update({f"apiary_{k}": v for k, v in apiary().items()})
    out.update({f"bee_house_{k}": v for k, v in bee_house().items()})
    for name, colour in HIVES.items():
        r = ramp(colour)
        out[f"beehive_{name}_side"] = detail(nest_side(name, r), name, True)
        out[f"beehive_{name}_top"] = detail(nest_top(name, r), name, False)
    return {f"block/{k}": v for k, v in out.items()}
