"""Block faces of the workshop, the post office and the mine, candles and the animated fluids."""
from math import pi, sin

from kit import Canvas, pick, ramp, strip

STONE, IRON, STEEL = ramp("#8b8b88"), ramp("#b0b2ae"), ramp("#6a7078")
OAK, DARK, BRASS, COPPER = ramp("#a87f4e"), ramp("#6b4630"), ramp("#c9a24a"), ramp("#c07444")
RED, BLUE, PAPER = ramp("#a83a30"), ramp("#3f6ea8"), ramp("#e6dcc0")


def casing(r=STEEL, screws=BRASS):
    c = Canvas()
    c.bevel(0, 0, 16, 16, r)
    c.frame(1, 1, 14, 14, r[1])
    for x, y in ((1, 1), (14, 1), (1, 14), (14, 14)):
        c.px(x, y, screws[3])
    return c


def boards(r):
    c = Canvas()
    for b in range(4):
        c.rect(0, b * 4, 16, 4, r[2]), c.rect(0, b * 4, 16, 1, r[3]), c.rect(0, b * 4 + 3, 16, 1, r[1])
        c.rect((b * 7 + 3) % 16, b * 4, 1, 3, r[1])
        c.rect((b * 5 + 6) % 12, b * 4 + 1 + b % 2, 4, 1, r[1] if b % 2 else r[3])
    return c


def fabricator():  # thermionic fabricator: a glass furnace with a moulding table
    glow, glass = ramp("#e8782c"), ramp("#8fc4cc")
    bottom = casing()
    for i in (4, 7, 10):
        bottom.rect(3, i, 10, 1, STEEL[0]), bottom.rect(3, i + 1, 10, 1, STEEL[3])
    top = casing()  # a crafting tray beside the smelting pot
    top.rect(2, 3, 7, 10, OAK[2]), top.frame(2, 3, 7, 10, OAK[1])
    for i in (4, 6):
        top.rect(i, 4, 1, 8, OAK[1])
    for j in (6, 9):
        top.rect(3, j, 5, 1, OAK[1])
    top.disc(12, 7.5, 2.6, STEEL[0]), top.disc(12, 7.5, 1.8, glow[2]), top.rect(11, 6, 2, 1, glow[4])
    front = casing()
    front.rect(3, 2, 10, 5, STEEL[0]), front.rect(4, 3, 8, 3, glow[2]), front.rect(4, 3, 8, 1, glow[3])
    front.px(6, 4, glow[4]), front.px(9, 5, glow[4]), front.px(10, 3, glow[4]), front.rect(4, 6, 8, 1, glow[1])
    front.rect(2, 8, 12, 1, STEEL[3])
    front.rect(3, 10, 6, 3, glass[1]), front.rect(3, 10, 6, 1, glass[3]), front.line(4, 12, 6, 10, glass[4])
    front.disc(12, 11, 1.5, BRASS[1]), front.px(12, 11, BRASS[4]), front.px(11, 10, BRASS[3])
    back = casing()
    for i in range(4):
        back.rect(3, 3 + i * 2, 10, 1, STEEL[0]), back.rect(3, 4 + i * 2, 10, 1, STEEL[3])
    back.rect(6, 11, 4, 3, COPPER[1]), back.rect(7, 12, 2, 1, STEEL[0]), back.rect(6, 11, 4, 1, COPPER[3])
    side = casing()
    side.rect(3, 3, 3, 10, COPPER[2]), side.rect(3, 3, 1, 10, COPPER[3]), side.rect(5, 3, 1, 10, COPPER[1])
    side.rect(2, 5, 5, 1, COPPER[0]), side.rect(2, 10, 5, 1, COPPER[0])
    side.disc(10.5, 6, 2.6, PAPER[2]), side.line(10, 6, 12, 5, RED[2]), side.px(10, 8, STEEL[1])
    side.rect(8, 11, 5, 2, STEEL[0]), side.rect(8, 11, 3, 1, glow[3])
    return [bottom, top, front, back, side]


def worktable():
    top = boards(OAK)  # a 3x3 crafting grid cut into the top, a steel ruler at its edge
    top.rect(2, 2, 12, 12, DARK[2])
    for j in range(3):
        for i in range(3):
            top.rect(3 + i * 4, 3 + j * 4, 3, 3, OAK[3])
            top.rect(3 + i * 4, 5 + j * 4, 3, 1, OAK[2])
    top.rect(0, 0, 16, 1, IRON[3])
    for i in range(1, 16, 2):
        top.px(i, 0, IRON[0])
    def cabinet():
        c = boards(OAK)
        c.rect(0, 0, 16, 2, DARK[3]), c.rect(0, 2, 16, 1, DARK[1]), c.rect(0, 14, 16, 2, DARK[2])
        c.rect(0, 2, 2, 14, DARK[2]), c.rect(14, 2, 2, 14, DARK[1])
        return c
    drawers = cabinet()
    for y in (4, 9):
        drawers.bevel(3, y, 10, 4, OAK), drawers.frame(2, y - 1, 12, 6, DARK[0]), drawers.rect(7, y + 1, 2, 1, BRASS[3]), drawers.px(8, y + 2, BRASS[1])
    tools = cabinet()  # a hammer and a saw hang on the front
    tools.rect(4, 6, 1, 7, DARK[1]), tools.rect(3, 4, 4, 2, IRON[2]), tools.rect(3, 4, 4, 1, IRON[4])
    tools.grid(("DD....", "DdSSs.", "DDSsSs", "...s.s"), {"D": DARK[1], "d": DARK[3], "S": IRON[4], "s": IRON[1]}, 7, 6)
    book = cabinet()  # the side keeps the recipe book in a niche
    book.rect(3, 4, 10, 9, DARK[0]), book.rect(4, 5, 2, 7, RED[2]), book.rect(6, 6, 2, 6, BLUE[2]), book.rect(8, 5, 1, 7, PAPER[3])
    book.line(10, 11, 11, 6, BRASS[2]), book.rect(4, 5, 1, 7, RED[3]), book.rect(6, 6, 1, 6, BLUE[3]), book.rect(3, 12, 10, 1, OAK[3])
    return [boards(DARK), top, tools, drawers, book]


def mail():
    env = {"p": PAPER[3], "P": PAPER[4], "l": PAPER[1], "r": RED[3], "k": DARK[0]}
    letter = ("llllllll", "lplppplp", "lpplllpl", "lppprppl", "lppppppl", "llllllll")
    out = {}
    feet = casing(BLUE, BRASS)
    feet.rect(4, 4, 8, 8, BLUE[1]), feet.rect(5, 5, 6, 6, BLUE[0])
    lid = casing(BLUE, BRASS)
    lid.rect(3, 3, 10, 10, BLUE[3]), lid.rect(3, 12, 10, 1, BLUE[1]), lid.rect(4, 7, 8, 2, BLUE[0]), lid.rect(4, 6, 8, 1, BRASS[3])
    front = casing(BLUE, BRASS)
    front.rect(3, 3, 10, 2, BLUE[0]), front.rect(3, 2, 10, 1, BRASS[3]), front.rect(3, 5, 10, 1, BRASS[1])
    front.grid(letter, env, 4, 7), front.rect(12, 7, 2, 4, BLUE[0]), front.px(12, 8, BRASS[4])
    out["mailbox"] = [feet, lid, front]
    green = ramp("#4a7a4c")
    def shell(r):
        c = casing(r, BRASS)
        c.rect(2, 2, 12, 12, r[2])
        return c
    bottom = shell(STEEL)
    bottom.rect(3, 3, 3, 3, STEEL[0]), bottom.rect(10, 3, 3, 3, STEEL[0]), bottom.rect(3, 10, 3, 3, STEEL[0]), bottom.rect(10, 10, 3, 3, STEEL[0])
    top = shell(green)  # parcel hatch with an in arrow
    top.rect(3, 3, 10, 10, green[0]), top.rect(4, 4, 8, 8, green[1])
    top.grid(("...w...", "...w...", "...w...", ".wwwww.", "..www..", "...w..."), {"w": PAPER[4]}, 4, 5)
    front = shell(green)  # a shop window: goods against payment
    front.rect(2, 2, 12, 3, RED[2])
    for i in range(2, 14, 4):
        front.rect(i, 2, 2, 3, PAPER[3])
    front.rect(2, 5, 12, 1, green[0]), front.rect(3, 6, 10, 5, STEEL[0])
    front.rect(4, 8, 3, 3, OAK[2]), front.rect(4, 9, 3, 1, OAK[4]), front.disc(10.5, 9, 1.3, BRASS[3]), front.px(10, 8, BRASS[4])
    front.rect(2, 11, 12, 1, OAK[3]), front.rect(5, 13, 6, 1, green[0])
    back = shell(green)
    back.grid(letter, env, 4, 4), back.rect(3, 12, 10, 1, green[0]), back.rect(3, 13, 10, 1, green[3])
    side = shell(green)
    side.rect(4, 4, 8, 8, green[1])
    side.grid(("BBBBBB..", "....BBB.", "BBBBBB..", "........", "..bbbbbb", ".bbb....", "..bbbbbb"), {"B": BRASS[3], "b": BRASS[1]}, 4, 5)
    out["trade_station"] = [bottom, top, front, back, side]
    violet = ramp("#7a5a8c")
    bottom = shell(violet)
    bottom.rect(4, 4, 8, 8, violet[0]), bottom.rect(5, 5, 6, 6, violet[1])
    def stamp(c, x, y, r):
        c.rect(x, y, 5, 6, PAPER[4]), c.rect(x + 1, y + 1, 3, 4, r[2]), c.px(x + 2, y + 2, r[4]), c.px(x + 1, y + 4, r[1])
        for i in (0, 2, 4):
            c.px(x + i, y, PAPER[1]), c.px(x + i, y + 5, PAPER[1])
    top = shell(violet)  # an open album page
    top.rect(2, 3, 12, 10, PAPER[3]), top.rect(7, 3, 2, 10, PAPER[1])
    for i, r in enumerate((RED, BLUE, green, BRASS)):
        top.rect(3 + i % 2 * 6 + i % 2, 4 + i // 2 * 4, 3, 3, r[2]), top.px(3 + i % 2 * 7, 4 + i // 2 * 4, r[4])
    side = shell(violet)
    stamp(side, 2, 5, RED), stamp(side, 9, 5, BLUE), side.rect(3, 12, 10, 1, violet[0]), side.rect(2, 3, 12, 1, violet[3])
    front = shell(violet)
    front.rect(3, 3, 10, 2, violet[0]), front.rect(3, 5, 10, 1, BRASS[2]), stamp(front, 5, 7, green)
    front.px(12, 12, BRASS[4])
    out["stamp_collector"] = [bottom, top, side, front]
    return {f"block/mail_{k}_{i}": c for k, v in out.items() for i, c in enumerate(v)}


def raintank():
    side, water = Canvas(), ramp("#4a80c0")
    for x in range(16):  # staves with two iron hoops and a sight glass
        side.rect(x, 0, 1, 16, (OAK[3], OAK[2], OAK[2], OAK[1])[x % 4])
    for y in (2, 12):
        side.rect(0, y, 16, 2, STEEL[2]), side.rect(0, y, 16, 1, STEEL[3])
        for x in (1, 6, 9, 14):
            side.px(x, y + 1, STEEL[4])
    side.frame(6, 5, 4, 6, STEEL[0]), side.rect(7, 6, 2, 4, water[1]), side.rect(7, 8, 2, 2, water[3]), side.px(7, 6, water[4])
    top = Canvas()
    top.rect(0, 0, 16, 16, OAK[2]), top.frame(0, 0, 16, 16, STEEL[2]), top.rect(0, 0, 16, 1, STEEL[3])
    top.frame(1, 1, 14, 14, OAK[3]), top.rect(2, 2, 12, 12, water[1]), top.rect(3, 3, 11, 11, water[2])
    for x, y in ((4, 5), (9, 4), (6, 10), (10, 11)):  # rain rings
        top.rect(x, y, 3, 1, water[4]), top.px(x + 3, y + 1, water[3]), top.px(x - 1, y + 1, water[3])
    return [side, top]


def ore(colour, lumps):
    c = Canvas(fill=STONE[2])
    for x, y, w in ((0, 2, 4), (9, 0, 5), (5, 5, 3), (12, 7, 4), (0, 9, 3), (6, 14, 5), (11, 12, 3)):  # stone cracks
        c.rect(x, y, w, 1, STONE[1]), c.rect(x, y + 1, w - 1, 1, STONE[3])
    r = ramp(colour)
    for x, y, shape in lumps:
        rows = (("..#..", ".#32#", "#3422", ".#21#"), (".##.", "#32#", "#21#", ".##."), ("###.", "#432", ".#21"))[shape]
        c.grid(rows, {"#": r[0], "1": r[1], "2": r[2], "3": r[3], "4": r[4]}, x, y)
    return c


def storage(colour, mark):
    c, r = Canvas(), ramp(colour)
    c.bevel(0, 0, 16, 16, r), c.frame(2, 2, 12, 12, r[1]), c.rect(3, 3, 10, 10, r[3]), c.rect(4, 4, 9, 9, r[2])
    if mark == "ingots":
        for j in range(3):
            c.rect(4, 4 + j * 3, 8, 2, r[3]), c.rect(4, 4 + j * 3, 8, 1, r[4]), c.rect(4, 6 + j * 3, 8, 1, r[1]), c.rect(6 + j % 2 * 3, 4 + j * 3, 1, 2, r[1])
    elif mark == "plates":
        c.line(4, 11, 11, 4, r[4]), c.line(5, 12, 12, 5, r[3]), c.rect(7, 3, 1, 1, r[1])
        for x, y in ((4, 4), (11, 4), (4, 11), (11, 11)):
            c.px(x, y, r[0])
    else:  # crystals: facets
        for x, y in ((3, 3), (8, 3), (3, 8), (8, 8)):
            c.rect(x, y, 5, 5, r[2]), c.line(x, y, x + 4, y, r[4]), c.line(x, y, x, y + 4, r[3]), c.line(x, y + 4, x + 4, y + 4, r[1])
            c.line(x + 1, y + 3, x + 3, y + 1, r[3]), c.px(x + 4, y + 2, r[1]), c.px(x + 4, y + 3, r[0])
    return c


def soil(colour, bits, layout):
    c, r = Canvas(), ramp(colour, 7)
    c.rect(0, 0, 16, 16, r[3])
    for j in range(8):  # clods laid like loose bricks
        for i in range(4):
            x, y = (i * 4 + j * 3) % 16, j * 2
            tone = (2, 3, 4, 3)[pick(layout, i, j, 4)]
            for k in range(3):
                c.px((x + k) % 16, y, r[tone]), c.px((x + k) % 16, y + 1, r[tone - 1])
            c.px((x + 3) % 16, y + 1, r[1]), c.px(x, y, r[tone + 1])
    for n, (x, y) in enumerate(((2, 3), (10, 1), (6, 7), (13, 9), (1, 11), (8, 13))):
        colour = bits[n % len(bits)]
        if layout == "peat":  # fibres and a cut edge
            c.rect(x, y, 3, 1, colour), c.px((x + 3) % 16, y + 1, colour)
        elif layout == "bog":  # puddles
            c.rect(x, y, 3, 2, colour), c.px(x, y, ramp(colour)[4])
        else:  # leaf scraps
            c.px(x, y, colour), c.px(x + 1, y, colour), c.px(x + 1, y + 1, ramp(colour)[1])
    return c


def candle(part, lit):
    """2x2x8 stick at u 7..9, v 8..16, and its wick or flame at v 6..8; the caps read v 14..16 and 8..10."""
    c = Canvas()
    if part == "stump":
        rows = (("b0b0b0", "e4e4e4"), ("c8c8c8", "fafafa"), ("fafafa", "dadada"), ("bebebe", "f4f4f4"), ("b2b2b2", "fcfcfc"), ("f2f2f2", "c4c4c4"), ("c2c2c2", "eeeeee"), ("dadada", "fafafa"))
        if lit:
            rows = (("f0f0f0", "fcfcfc"), ("d6d6d6", "fcfcfc")) + rows[2:]
        for y, (left, right) in enumerate(rows, 8):
            c.px(7, y, "#" + left), c.px(8, y, "#" + right)
    else:
        c.px(7, 7, "#3a2c20" if not lit else "#f08020"), c.px(8, 7, "#5a4836" if not lit else "#ffd040")
        c.px(7, 14, "#3a2c20"), c.px(8, 14, "#3a2c20"), c.px(7, 15, "#3a2c20"), c.px(8, 15, "#3a2c20")
        if lit:
            c.px(7, 6, "#ffd040"), c.px(8, 6, "#fff4b0")
    return c


def stump():
    """A plain wax candle, 2x10 at u 7..9, v 6..16: charred wick end on top, a drip, a wider foot."""
    c, w = Canvas(), ramp("#e8dcb4")
    c.rect(7, 6, 1, 10, w[4]), c.rect(8, 6, 1, 10, w[2])
    c.px(7, 6, w[3]), c.px(8, 6, "#3a2c20"), c.px(8, 7, w[1]), c.px(7, 9, w[3]), c.px(8, 9, w[3]), c.px(8, 10, w[3]), c.px(8, 11, w[1])
    c.px(7, 15, w[2]), c.px(8, 15, w[1])
    return c


FLUIDS = {  # colour, contrast, what drifts in it: (kind, colour)
    "biomass": ("#5f8a2c", 0.55, ("bubble", "#a8cc5c")), "ethanol": ("#dc8a3c", 0.4, ("glint", "#fce0a8")),
    "glass": ("#e06a24", 0.75, ("glint", "#fff0a0")), "honey": ("#e8a020", 0.45, ("bubble", "#fce078")),
    "ice": ("#a4dcec", 0.4, ("chunk", "#f0fcff")), "juice": ("#c8542c", 0.45, ("pulp", "#f4a45c")),
    "mead": ("#d09030", 0.4, ("bubble", "#fcf0b8")), "milk": ("#eeeade", 0.3, ("none", "#ffffff")),
    "seed_oil": ("#d8cc6c", 0.35, ("drop", "#a89838")), "short_mead": ("#c8a448", 0.45, ("foam", "#fcf4d4")),
}


def fluid(name, frames):
    base, spread, (kind, bit) = FLUIDS[name]
    r, out, b = ramp(base, 5, spread), [], ramp(bit)
    k = sum(map(ord, name)) % 7
    for f in range(frames):
        t, c = f / frames * 2 * pi, Canvas()
        for y in range(16):
            for x in range(16):  # three crossing swells that repeat over the tile and over the loop
                u, v = x * pi / 8, y * pi / 8
                s = sin(u + v + t + k) + sin(2 * v - u - t) + 0.8 * sin(2 * u + v + 2 * t + k)
                c.px(x, y, r[0 if s < -1.9 else 1 if s < -0.9 else 2 if s < 0.8 else 3 if s < 1.9 else 4])
        for n in range(4):
            x, y = (n * 5 + k) % 16, (n * 7 + k * 3) % 16
            phase = (f + n * frames // 4) % frames / frames
            def at(i, j, col):
                c.px((x + i) % 16, (y + j) % 16, col)
            if kind == "bubble" and phase < 0.5:  # swells, then bursts
                ring = ((0, 0),) if phase < 0.2 else ((1, 0), (0, 1), (2, 1), (1, 2))
                for i, j in ring:
                    at(i, j, b[3])
            elif kind == "glint" and phase < 0.3:
                at(0, 0, b[4]), at(1, 0, b[3])
            elif kind in ("chunk", "pulp", "drop", "foam"):
                y = (y + round(phase * 16)) % 16 if kind != "foam" else y
                x = (x + (1 if 0.25 < phase < 0.75 else 0)) % 16
                if kind == "chunk":
                    for i in range(3):
                        at(i, 0, b[4]), at(i, 1, b[2]), at(i, 2, r[0])
                elif kind == "pulp":
                    at(0, 0, b[3]), at(1, 0, b[2]), at(1, 1, b[2])
                elif kind == "drop":
                    at(0, 0, b[2]), at(1, 0, b[1]), at(0, 1, b[1])
                else:
                    at(0, 0, b[3]), at(1, 0, b[4]), at(2, 0, b[3]), at(1, 1, b[2])
        out.append(c)
    return strip(out)


def pics():
    out = mail()
    out.update({f"block/fabricator.{i}": c for i, c in enumerate(fabricator())})
    out.update({f"block/worktable.{i}": c for i, c in enumerate(worktable())})
    out.update({f"block/raintank.{i}": c for i, c in enumerate(raintank())})
    out["block/ore_apatite"] = ore("#4a8ccc", ((1, 1, 0), (9, 2, 2), (4, 7, 1), (10, 9, 0), (1, 12, 2)))
    out["block/ore_tin"] = ore("#d8dcd4", ((2, 2, 1), (9, 1, 1), (11, 7, 2), (3, 8, 2), (8, 11, 1)))
    out["block/block_apatite"] = storage("#4a8ccc", "crystals")
    out["block/block_bronze"] = storage("#c08a3c", "plates")
    out["block/block_tin"] = storage("#b8c0c4", "ingots")
    out["block/soil_humus"] = soil("#5a3c24", ("#7a8a34", "#a8702c", "#8a5a2c"), "humus")
    out["block/soil_bog_earth"] = soil("#4a3a28", ("#4a5a5c", "#566a4a"), "bog")
    out["block/soil_peat"] = soil("#3a281c", ("#7a5a34", "#5a3e28"), "peat")
    out["block/candle_stump"] = stump()
    for lit in ("lit", "unlit"):
        out[f"block/candle_stump_{lit}"], out[f"block/candle_tip_{lit}"] = candle("stump", lit == "lit"), candle("tip", lit == "lit")
    for name in FLUIDS:
        out[f"block/fluid_{name}_still"] = fluid(name, 1 if name == "milk" else 32)
    return out
