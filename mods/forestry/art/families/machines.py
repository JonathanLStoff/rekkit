"""Machines drawn as unwrapped boxes: factory machines, planters, engines, analyzer, rainmaker, desk, chests.

Every texture is one or more boxes laid out by kit.box(); each face is drawn as its own small picture.
"""
from kit import Canvas, box, pick, ramp, rgb

IRON, STEEL, BRASS, COPPER = ramp("#a9aaa4"), ramp("#6d747c"), ramp("#c9a24a"), ramp("#c07444")
GLASS, OAK, DARK = ramp("#9fc6cc"), ramp("#a87f4e"), ramp("#6b4630")

# 8x8 signs, '#' the ink, 'o' the accent, '-' the light
SIGNS = {
    "bottler": ("...##...", "...##...", "..#--#..", ".#----#.", ".#oooo#.", ".#oooo#.", ".#oooo#.", ".######."),
    "carpenter": (".######.", ".#o--o#.", ".######.", "...oo...", "...oo...", "...oo...", "...oo...", "...##..."),
    "centrifuge": ("..####..", ".#-..o#.", "#-.oo..#", "#.o##o.#", "#.o##o.#", "#..oo.-#", ".#o..-#.", "..####.."),
    "generator": ("....###.", "...#o#..", "..#o#...", ".#oo###.", ".###oo#.", "...#o#..", "..#o#...", ".###...."),
    "fermenter": ("..#..#..", ".#o#..#.", ".###.#o#", "......#.", "########", "#o-oo-o#", "#oooooo#", ".######."),
    "moistener": ("...#....", "..#o#...", "..#o#.#.", ".#-oo#o#", ".#-oo#o#", ".#ooo###", "..###...", "........"),
    "squeezer": ("########", "...##...", ".######.", "..o..o..", ".o.oo.o.", ".######.", "#oooooo#", "########"),
    "still": ("..###...", ".#...##.", ".##....#", "#--#...#", "#oo#...#", "#oo#..##", "####..#o", "o.o...##"),
    "farm": ("..o..o..", ".oo..oo.", "..#oo#..", ".oo##oo.", "..#oo#..", ".oo##oo.", "...##...", "...##..."),
    "arboretum": ("...oo...", "..o--o..", ".o-ooo#.", ".oooo##.", "..o##...", "...##...", "...##...", "..####.."),
    "plantation": ("........", ".oo..oo.", "o-oooooo", "ooo##oo#", ".#.##.#.", "...##...", "...##...", "..####.."),
    "pumpkinfarm": ("....#...", "...#....", ".o-oo-o.", "oo-oo-oo", "o#ooo#oo", "oooooooo", "o#-#-##o", ".o####o."),
    "peatbog": ("########", "#oooooo#", "#o-oo-o#", "########", "#oo##oo#", "#oo##-o#", "########", "........"),
    "mushroomfarm": ("..oooo..", ".o-ooo-.", "ooooo-oo", "o-oooooo", "########", "...--...", "...--...", "..----.."),
    "netherfarm": (".oo.....", "o-oo.oo.", ".oo.o-oo", "..#..oo.", "..#.#...", ".oo##...", "o-oo#...", ".oo.#..."),
}
MACHINES = {  # emblem ink, accent, light; the band colour
    "bottler": ("#2c3a44", "#4d8fc4", "#d8ecf2"), "carpenter": ("#3b2a1c", "#c08a4a", "#f0d9ac"),
    "centrifuge": ("#3a3230", "#d0a03c", "#f4e3a8"), "generator": ("#4a2c10", "#f0a830", "#fff0a8"),
    "fermenter": ("#26361c", "#6f9c3a", "#c4e08c"), "moistener": ("#1f3650", "#4a86c8", "#c4e4f8"),
    "squeezer": ("#3c2434", "#b04a86", "#f0b0d4"), "still": ("#4c2614", "#cc7434", "#f8d0a0"),
}
FARMS = {  # soil colour, plus the sign's ink, accent, light
    "farm": ("#7a5433", "#5a4a1c", "#d8b83c", "#f8eca8"), "arboretum": ("#6b4a2c", "#5a3a20", "#4a8c38", "#9ccc6c"),
    "plantation": ("#8a5a38", "#6a4a28", "#6ea044", "#c0dc80"), "pumpkinfarm": ("#6e5228", "#6a3410", "#dc8424", "#fcc868"),
    "peatbog": ("#3f2d20", "#2a1c14", "#6c4a30", "#a07850"), "mushroomfarm": ("#6c5f6e", "#5c2820", "#c43c30", "#f4e4d4"),
    "netherfarm": ("#4f3a30", "#40201c", "#a82430", "#ec7070"),
}
METALS = {"bronze": "#b8803a", "clock": "#8a6a48", "tin": "#a8b4bc", "copper": "#cc7446"}


def sign(c, name, x, y, colours):
    ink, accent, light = colours
    c.grid(SIGNS[name], {"#": rgb(ink), "o": rgb(accent), "-": rgb(light)}, x, y)


def plate(c, x, y, r, screws=BRASS):
    """A 16x16 cast plate with a stepped rim and corner screws."""
    c.bevel(x, y, 16, 16, r)
    c.rect(x + 2, y + 2, 12, 12, r[1])
    c.rect(x + 3, y + 3, 11, 11, r[3])
    c.rect(x + 3, y + 3, 10, 10, r[2])
    for i, j in ((1, 1), (14, 1), (1, 14), (14, 14)):
        c.px(x + i, y + j, screws[3])


def rim(c, rect, r, band):
    """The 4 px high side of a plate: lit edge, coloured band with rivets, shaded edge."""
    x, y, w, h = rect
    c.bevel(x, y, w, h, r)
    c.rect(x + 2, y + 1, w - 4, 2, band[1])
    c.rect(x + 2, y + 1, w - 4, 1, band[3])
    for i in range(3, w - 3, 3):
        c.px(x + i, y + 2, band[2])
    c.px(x + 1, y + 1, r[4]), c.px(x + w - 2, y + 1, r[4])


def machine_base(name):
    c, b, band = Canvas(64, 32), box(0, 0, 16, 4, 16), ramp(MACHINES[name][1])
    for side in ("top", "bottom"):
        x, y = b[side][:2]
        plate(c, x, y, IRON)
        c.rect(x + 3, y + 3, 10, 10, ramp("#d6d2c2")[2]), c.frame(x + 3, y + 3, 10, 10, STEEL[1])
        sign(c, name, x + 4, y + 4, MACHINES[name])
    for side in ("left", "front", "right", "back"):
        rim(c, b[side], IRON, band)
    return c


def tank(name, product):
    """A glass tank in a steel cage; the liquid level mark and the seal carry the machine's colour."""
    c, b, band = Canvas(64, 32), box(0, 0, 6, 16, 12), ramp(MACHINES[name][1])
    inner = ramp("#33454c") if product else ramp("#2b3a48")
    for side in ("left", "front", "right", "back"):
        x, y, w, h = b[side]
        c.rect(x, y, w, h, STEEL[2]), c.rect(x, y, 1, h, STEEL[3]), c.rect(x + w - 1, y, 1, h, STEEL[1])
        c.rect(x + 1, y + 5, w - 2, 6, inner[2])
        c.rect(x + 1, y + 5, w - 2, 1, inner[1]), c.rect(x + 1, y + 10, w - 2, 1, inner[3])
        c.rect(x + 1, y + 4, w - 2, 1, band[3]), c.rect(x + 1, y + 11, w - 2, 1, band[1])
        if w == 12:
            c.line(x + 3, y + 8, x + 5, y + 6, GLASS[3]), c.line(x + 4, y + 9, x + 6, y + 7, GLASS[2])
            c.rect(x + 8, y + 5, 1, 6, STEEL[3]), c.rect(x + 9, y + 5, 1, 6, STEEL[1])
            if product:  # sight-glass marks on the product tank, a feed pipe on the other
                for j in (6, 8, 10):
                    c.px(x + 10, y + j, band[3])
            else:
                c.rect(x + 10, y + 7, 1, 2, COPPER[3])
        else:
            c.px(x + 2, y + 6, GLASS[3]), c.px(x + 2, y + 7, GLASS[2])
            c.px(x + 3, y + 9, band[3])
    for side in ("top", "bottom"):
        x, y, w, h = b[side]
        c.bevel(x, y, w, h, STEEL)
        c.disc(x + w / 2 - .5, y + h / 2 - .5, 2, band[1]), c.px(x + w // 2 - 1, y + h // 2 - 1, band[3])
    return c


def farm(kind):
    soil, *colours = FARMS[kind]
    r, s, green = ramp("#8f8f86"), ramp(soil, 7), ramp(colours[1])
    out = {}
    for part in ("base", "ceiling"):
        c, b = Canvas(64, 32), box(0, 0, 16, 4, 16)
        for side in ("top", "bottom"):
            x, y = b[side][:2]
            plate(c, x, y, r, COPPER)
            if part == "base":  # the roof: sign on a dark glass
                c.rect(x + 3, y + 3, 10, 10, STEEL[0]), c.frame(x + 3, y + 3, 10, 10, COPPER[2])
                sign(c, kind, x + 4, y + 4, ({"peatbog": "#d8b88c", "pumpkinfarm": "#8a4416"}.get(kind) or ramp(colours[0])[4], colours[1], colours[2]))
            else:  # the floor: a soil tray
                c.rect(x + 2, y + 2, 12, 12, s[3]), c.frame(x + 2, y + 2, 12, 12, COPPER[1])
                for i in range(3, 13):
                    for j in range(3, 13):
                        if j % 3 == 0:
                            c.px(x + i, y + j, s[2])
                        if pick(kind, i, j, 9) == 0:
                            c.px(x + i, y + j, s[5])
        for side in ("left", "front", "right", "back"):
            rim(c, b[side], r, green if part == "base" else ramp(soil))
        out[part] = c
    c, b = Canvas(64, 32), box(0, 0, 12, 12, 12)  # the glass case
    for side, (x, y, w, h) in b.items():
        c.frame(x, y, w, h, COPPER[2])
        c.rect(x, y, w, 1, COPPER[3]), c.rect(x, y + h - 1, w, 1, COPPER[1])
        for i, j in ((1, 1), (w - 2, 1), (1, h - 2), (w - 2, h - 2)):
            c.px(x + i, y + j, COPPER[2])
        c.line(x + 3, y + 5, x + 5, y + 3, GLASS[4]), c.line(x + 7, y + 9, x + 9, y + 7, GLASS[3])
    out["terrarium"] = c
    c, b = Canvas(64, 32), box(0, 0, 8, 8, 8)  # the plot inside: soil with the sign's crop on every side
    for side, (x, y, w, h) in b.items():
        c.rect(x, y, w, h, s[2])
        for i in range(8):
            c.px(x + i, y + 7, s[1 + i % 2]), c.px(x + (i * 3) % 8, y + i, s[4])
        if side in ("top", "bottom"):
            for i, j in ((1, 1), (5, 2), (2, 5), (6, 6)):
                c.rect(x + i, y + j, 2, 1, green[2]), c.px(x + i, y + j, green[3])
        else:
            c.rect(x, y, w, 6, ramp(colours[1], 7, 0.9)[0] if kind != "peatbog" else s[0])
            c.stamp(sign_canvas(kind, colours).crop(0, 0, 8, 8), x, y)
    out["showcase"] = c
    return {f"block/{kind}_{k}": v for k, v in out.items()}


def sign_canvas(kind, colours):
    c = Canvas(8, 8)
    sign(c, kind, 0, 0, colours)
    return c


def engine(metal):
    r, out = ramp(METALS[metal]), {}
    c, b = Canvas(64, 32), box(0, 0, 16, 6, 16)
    for side in ("top", "bottom"):
        x, y = b[side][:2]
        plate(c, x, y, r, IRON)
        c.disc(x + 7.5, y + 7.5, 4.6, r[1]), c.disc(x + 7.5, y + 7.5, 3.6, STEEL[1]), c.disc(x + 7.5, y + 7.5, 1.6, STEEL[0])
    for side in ("left", "front", "right", "back"):
        x, y, w, h = b[side]
        c.bevel(x, y, w, h, r), c.rect(x + 2, y + 2, 12, 2, r[1])
        for i in range(2, 14, 2):  # cooling fins
            c.rect(x + i, y + 2, 1, 2, r[3])
        c.px(x + 1, y + 1, IRON[4]), c.px(x + 14, y + 1, IRON[4]), c.px(x + 1, y + 4, IRON[1]), c.px(x + 14, y + 4, IRON[1])
        if metal == "tin":  # electric: a coil window
            c.rect(x + 5, y + 1, 6, 4, STEEL[0])
            for i in range(6):
                c.rect(x + 5 + i, y + 2, 1, 2, COPPER[3 if i % 2 else 1])
        elif metal == "copper":  # peat: a fire door
            c.rect(x + 5, y + 1, 6, 4, STEEL[0]), c.rect(x + 6, y + 3, 4, 1, "#e07820"), c.px(x + 7, y + 2, "#f8c040"), c.px(x + 9, y + 2, "#f8a030")
        elif metal == "bronze":  # biogas: a fuel gauge
            c.disc(x + 7.5, y + 2.5, 2.2, STEEL[0]), c.rect(x + 7, y + 2, 2, 2, "#8cc050"), c.px(x + 8, y + 1, "#e8f4b0")
        else:  # clockwork: a winding key
            c.grid(("#..#", "####", "####", "#..#"), {"#": BRASS[3]}, x + 6, y + 1), c.rect(x + 7, y + 2, 2, 2, BRASS[1])
    out["base"] = c
    c, b = Canvas(64, 32), box(0, 0, 12, 4, 12)
    for side, (x, y, w, h) in b.items():
        c.bevel(x, y, w, h, r)
        if h == 12:
            c.frame(x + 2, y + 2, 8, 8, r[1]), c.disc(x + 5.5, y + 5.5, 2.3, IRON[2]), c.rect(x + 4, y + 5, 4, 1, IRON[0]), c.px(x + 4, y + 4, IRON[4])
        else:
            c.rect(x + 1, y + 1, 10, 1, r[4]), c.rect(x + 1, y + 2, 10, 1, r[1])
            c.px(x + 2, y + 2, IRON[4]), c.px(x + 9, y + 2, IRON[4])
    out["piston"] = c
    c, b = Canvas(64, 32), box(0, 0, 10, 2, 10)
    for side, (x, y, w, h) in b.items():  # leather bellows ring
        c.rect(x, y, w, h, DARK[2]), c.rect(x, y, w, 1, DARK[3])
        if h == 10:
            for k, shade in ((0, 1), (1, 3), (2, 2), (3, 1)):
                c.frame(x + k, y + k, 10 - 2 * k, 10 - 2 * k, DARK[shade])
        else:
            for i in range(0, w, 2):
                c.px(x + i, y + 1, DARK[1])
    out["extension"] = c
    return {f"block/engine_{metal}_{k}": v for k, v in out.items()}


def trunk(level, heat):
    """The engine's heat column: five lamps up a glass tube, `level` of them lit."""
    c, h = Canvas(64, 32), ramp(heat)
    for side, (x, y, w, t) in box(0, 0, 8, 12, 8).items():
        c.bevel(x, y, w, t, STEEL)
        if t == 8:
            c.frame(x + 2, y + 2, 4, 4, h[1]), c.rect(x + 3, y + 3, 2, 2, h[3])
            continue
        c.rect(x + 2, y + 1, 4, 10, STEEL[0])
        for i in range(5):
            lit = i < level
            c.rect(x + 3, y + 9 - 2 * i, 2, 1, h[3] if lit else STEEL[1])
            c.px(x + 3, y + 9 - 2 * i, h[4] if lit else STEEL[2])
            c.px(x + 2, y + 9 - 2 * i, h[1] if lit else STEEL[0]), c.px(x + 5, y + 9 - 2 * i, h[1] if lit else STEEL[0])
            c.px(x + 1, y + 9 - 2 * i, IRON[3]), c.px(x + 6, y + 9 - 2 * i, IRON[1])
    return c


def analyzer():
    ped, screen = Canvas(64, 32), ramp("#3f8f78")
    for side, (x, y, w, h) in box(0, 0, 16, 1, 16).items():
        if h == 1:
            c = [IRON[1 + i % 2] for i in range(16)]
            for i in range(16):
                ped.px(x + i, y, c[i])
            continue
        plate(ped, x, y, IRON)
        ped.rect(x + 4, y + 4, 8, 8, screen[0]), ped.frame(x + 3, y + 3, 10, 10, BRASS[1])
        ped.frame(x + 5, y + 5, 6, 6, screen[1]), ped.disc(x + 7.5, y + 7.5, 1.6, screen[3])
    towers = []
    for right in (False, True):
        c = Canvas(64, 32)
        for side, (x, y, w, h) in box(0, 0, 2, 14, 14).items():
            c.bevel(x, y, w, h, IRON)
            if w == 14 and h == 14:
                c.rect(x + 2, y + 2, 10, 7, screen[0]), c.frame(x + 1, y + 1, 12, 9, BRASS[2])
                if right:  # a double helix read-out
                    for i in range(8):
                        up = (0, 1, 3, 4, 4, 3, 1, 0)[i]
                        c.px(x + 3 + i, y + 3 + up, screen[4]), c.px(x + 3 + i, y + 7 - up, screen[3])
                else:  # a bar chart
                    for i, n in enumerate((2, 4, 3, 5, 1)):
                        c.rect(x + 3 + 2 * i, y + 8 - n, 1, n, screen[4 if i == 3 else 3])
                c.px(x + 2, y + 11, "#c43c30"), c.px(x + 4, y + 11, "#e0b030"), c.rect(x + 7, y + 11, 5, 1, STEEL[1])
        towers.append(c)
    return {"block/analyzer_pedestal": ped, "block/analyzer_tower1": towers[0], "block/analyzer_tower2": towers[1]}


def rainmaker():
    parts = {k: Canvas(64, 32) for k in ("pedestal", "column_0", "extension", "blade1", "blade2")}
    c = parts["pedestal"]
    for side, (x, y, w, h) in box(0, 0, 16, 1, 16).items():
        if h == 1:
            for i in range(16):
                c.px(x + i, y, STEEL[1 + i % 2])
            continue
        plate(c, x, y, STEEL)
        c.disc(x + 7.5, y + 7.5, 4.6, COPPER[1]), c.disc(x + 7.5, y + 7.5, 3.6, COPPER[2]), c.disc(x + 7.5, y + 7.5, 2.2, STEEL[0])
    c = parts["column_0"]
    for side, (x, y, w, h) in box(0, 0, 4, 15, 4).items():
        c.bevel(x, y, w, h, IRON)
        if h == 15:
            for j in range(2, 13, 4):  # copper rings round the mast
                c.rect(x, y + j, w, 1, COPPER[3]), c.rect(x, y + j + 1, w, 1, COPPER[1])
            c.rect(x + 1, y + 13, 2, 1, "#5aa0d8")
    c = parts["extension"]
    for side, (x, y, w, h) in box(0, 0, 14, 2, 2).items():
        c.rect(x, y, w, h, STEEL[2]), c.rect(x, y, w, 1, STEEL[3])
        if w == 14:
            for i in range(1, 14, 4):
                c.px(x + i, y + 1, COPPER[3])
    for n, key in enumerate(("blade1", "blade2")):
        c = parts[key]
        for side, (x, y, w, h) in box(0, 0, 1, 12, 8).items():
            c.rect(x, y, w, h, IRON[2]), c.rect(x, y, w, 1, IRON[3]), c.rect(x, y + h - 1, w, 1, IRON[1])
            if w == 8 and h == 12:
                for k in range(3):  # a swept fan vane
                    a, d = (x + 1, x + 6) if n == 0 else (x + 6, x + 1)
                    c.line(a, y + 3 + 3 * k, d, y + 1 + 3 * k, IRON[4]), c.line(a, y + 4 + 3 * k, d, y + 2 + 3 * k, IRON[1])
                c.rect(x + 3, y + 5, 2, 2, COPPER[2]), c.px(x + 3, y + 5, COPPER[4])
    return {f"block/rainmaker_{k}": v for k, v in parts.items()}


def escritoire():
    c, green = Canvas(64, 32), ramp("#3f6e4c")
    for side, (x, y, w, h) in box(0, 0, 16, 2, 15).items():  # the desk top with a green leather writing pad
        c.bevel(x, y, w, h, DARK)
        if h == 15:
            c.rect(x + 2, y + 4, 12, 9, green[2]), c.frame(x + 2, y + 4, 12, 9, BRASS[2])
            c.rect(x + 5, y + 6, 5, 5, "#efe4c4"), c.rect(x + 6, y + 7, 3, 1, "#8a7860"), c.rect(x + 6, y + 9, 2, 1, "#8a7860")
            c.line(x + 11, y + 9, x + 12, y + 6, "#e8e8f0"), c.px(x + 11, y + 10, STEEL[0])
    for side, (x, y, w, h) in box(0, 18, 15, 5, 3).items():  # the drawer rack
        c.bevel(x, y, w, h, DARK)
        if w == 15 and h == 5:
            for i in range(3):
                c.rect(x + 1 + i * 5, y + 1, 3, 3, DARK[1]), c.rect(x + 1 + i * 5, y + 1, 3, 1, DARK[3]), c.px(x + 2 + i * 5, y + 2, BRASS[4])
    for side, (x, y, w, h) in box(38, 18, 2, 6, 2).items():
        c.rect(x, y, w, h, DARK[2]), c.rect(x, y, 1, h, DARK[3]), c.rect(x, y + h - 1, w, 1, DARK[1])
    for side, (x, y, w, h) in box(0, 26, 1, 4, 1).items():
        c.rect(x, y, w, h, BRASS[2]), c.px(x, y + h - 1, BRASS[1])
    return c


CRESTS = {  # what the chest holds, 10x8
    "apiarist": ("..oo..oo..", ".o--oo--o.", "..o-##-o..", "...yyyy#..", "..#######.", "..yyyyyy..", "...#####..", "....yy...."),
    "arboriculture": ("....gg....", "..gGGggg..", ".gGgggggg.", ".ggggGggg.", "..ggbbgg..", "....bb....", "....bb....", "...bbbb..."),
    "lepidopterist": (".vv....vv.", "vVVv..vVVv", "vVpvv#vpVv", ".vvvv#vvv.", "...vv#v...", "..vVv#vVv.", "..vpv.vpv.", "...v...v.."),
}


def chest(kind, wood, trim):
    c, w, t = Canvas(64, 64), ramp(wood), ramp(trim)
    pal = {"o": "#a8c4cc", "-": "#e4f4f8", "y": "#f0b820", "#": "#3a2814", "g": "#4a8c38", "G": "#8cc860",
           "b": "#6a4a28", "v": "#6a50b0", "V": "#a08ce0", "p": "#f0c040"}
    def boards(x, y, bw, h):
        c.bevel(x, y, bw, h, w)
        for j in range(3, h - 1, 4):
            c.rect(x + 1, y + j, bw - 2, 1, w[1])
        c.rect(x, y, 1, h, t[2]), c.rect(x + bw - 1, y, 1, h, t[1])
    for v, dy in ((0, 5), (19, 10)):  # the lid, then the body
        for side, (x, y, bw, h) in box(0, v, 14, dy, 14).items():
            boards(x, y, bw, h)
            if side in ("top", "bottom"):
                c.frame(x, y, bw, h, t[2])
                if v == 0:
                    c.rect(x + 1, y + 3, 12, 9, w[2]), c.grid(CRESTS[kind], pal, x + 2, y + 3)
            else:
                c.rect(x, y + (h - 1 if v == 0 else 0), bw, 1, t[1 if v == 0 else 3])
    for side, (x, y, bw, h) in box(0, 0, 2, 4, 1).items():
        c.rect(x, y, bw, h, BRASS[3]), c.rect(x, y + h - 1, bw, 1, BRASS[1])
        if bw == 2 and h == 4:
            c.px(x, y + 2, BRASS[0]), c.px(x + 1, y + 2, BRASS[0])
    return c


def pics():
    out = {}
    for m in MACHINES:
        out[f"block/{m}_base"] = machine_base(m)
        out[f"block/{m}_tank_resource_empty"], out[f"block/{m}_tank_product_empty"] = tank(m, False), tank(m, True)
    for k in FARMS:
        out.update(farm(k))
    for m in METALS:
        out.update(engine(m))
    for i, (k, heat) in enumerate({"low": "#3f7cc4", "medium": "#4fae4a", "high": "#d8b030", "higher": "#dc7424", "highest": "#cc2c24"}.items()):
        out[f"block/engine_trunk_{k}"] = trunk(i + 1, heat)
    out.update(analyzer()), out.update(rainmaker())
    out["block/escritoire"] = escritoire()
    out["block/apiarist_chest"] = chest("apiarist", "#c49a4c", "#7a5a2c")
    out["block/arboriculture_chest"] = chest("arboriculture", "#8a6a44", "#4c7a3c")
    out["block/lepidopterist_chest"] = chest("lepidopterist", "#a8744c", "#5a4a8c")
    return out
