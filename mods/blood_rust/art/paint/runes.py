"""Runes, ritual stones, glyph blocks and bloodstone bricks."""
from lib import tex, shade

# rune glyphs, 10x10: '#' main, '+' light, '-' shadow
GLYPHS = {
    "speed": ("#e8403c", "#ffb0a0", [  # double chevron, rightward
        ".+#...+#..", "..+#...+#.", "...+#...+#", "....+#...+", "....##...#",
        "...##...##", "..##...##.", ".##...##..", "..........", ".........."]),
    "efficiency": ("#f0a030", "#ffe090", [  # gear
        "....++....", "..#.##.#..", ".########.", "..##--##..", "+##-..-##+",
        "+##-..-##+", "..##--##..", ".########.", "..#.##.#..", "....##...."]),
    "rune_of_acceleration": ("#f4dc80", "#ffffe0", [  # lightning arrow
        "......+##.", ".....+##..", "....+##...", "...+##....", "..+######.",
        "....+##...", "...+##....", "..+##.....", "..##......", ".#........"]),
    "rune_of_augmented_capacity": ("#70b0ff", "#d0e8ff", [  # chalice
        "+########+", "+#------#.", ".+######..", "..+####...", "...+##....",
        "....##....", "....##....", "...+##....", ".+######..", ".########."]),
    "rune_of_dislocation": ("#b070f0", "#e8c8ff", [  # displaced drop
        "......+...", ".....+#...", "....+###..", "+##.+####.", "...+#####.",
        "##..+####.", ".....###..", "+##.......", "..........", "##........"]),
    "rune_of_sacrifice": ("#d8d0c8", "#ffffff", [  # dagger, point down
        "....+#....", "....##....", ".+######-.", "....+#....", "...++##...",
        "...++##...", "...++##...", "...++##...", "....+#....", "....+....."]),
    "rune_of_self_sacrifice": ("#f0c0a0", "#ffe8d8", [  # open hand with blood
        "...+#.+#..", ".+#+#.+#..", ".+#+#.+#+#", ".+#+#.+#+#", ".########.",
        "+##rr####.", "+#rrrr###.", ".#rrrr##..", "..#rr##...", "..#####..."]),
    "rune_of_superior_capacity": ("#f4dc80", "#fff8c0", [  # twin chalices under a gem
        "....rr....", "...rrrr...", "....rr....", "..........", "+###..+###",
        "+##-..+##-", ".+#....+#.", "..#....#..", "..#....#..", ".###..###."]),
    "rune_of_the_orb": ("#e8403c", "#ffd0c0", [  # orb on a cradle
        "...####...", ".##++###..", ".#++#####.", ".#+######.", ".########.",
        "..######..", "...####...", "g........g", "gg......gg", ".gggggggg."]),
}


def slab(c, edge="#5a1016", body="#8c1a20", field="#2c2a30"):
    c.plate(0, 0, 16, 16, body)
    c.plate(2, 2, 14, 14, field, sunk=True)
    for x, y in ((0, 0), (15, 0), (0, 15), (15, 15)):
        c.px(x, y, edge)
    for x, y in ((7, 1), (8, 1), (1, 7), (1, 8)):
        c.px(x, y, edge)
    for x, y in ((7, 14), (8, 14), (14, 7), (14, 8)):
        c.px(x, y, "#c42a2e")


@tex("block/blood_rune_all")
def blank(c):
    slab(c)
    c.stamp([".##..##.", "#..##..#", "#......#", ".#....#.", ".#....#.", "#......#", "#..##..#", ".##..##."],
            4, 4, {"#": "#8c1a20"})


def _rune(key, main, light, rows):
    def draw(c):
        slab(c)
        c.stamp(rows, 3, 3, {"#": main, "+": light, "-": shade(main, 0.6), "r": "#c42a2e", "g": "#d0a040"})
    name = key if key.startswith("rune_of") else key + "_rune"
    tex(f"block/{name}_all")(draw)


for _k, _v in GLYPHS.items():
    _rune(_k, *_v)


# ritual stones: dark basalt with chiselled corners
def stone(c):
    c.plate(0, 0, 16, 16, "#423e48")
    c.plate(2, 2, 14, 14, "#2c2a30", sunk=True)
    for x, y in ((1, 1), (14, 1), (1, 14), (14, 14)):
        c.px(x, y, "#8c1a20")


@tex("block/ritual_stone_all")
def ritual_blank(c):
    stone(c)
    c.disc(7.5, 7.5, 4.3, "#5c5664", 3.2)
    c.rect(7, 7, 9, 9, "#8c1a20")


ELEMENTS = {
    "air": ("#80c8c0", "#e8ffff", [  # swirl
        "...++++...", ".++....++.", ".+..###..+", "+..#...#.+", "...#.#.#..",
        "...#..##..", "....#.....", ".....####.", "..........", "++++......"]),
    "water": ("#3070d8", "#a0d8f0", [  # waves
        "..........", ".++....++.", "+##+..+##+", "#..##+#..#", "..........",
        ".++....++.", "+##+..+##+", "#..##+#..#", "..........", ".........."]),
    "fire": ("#f08020", "#fff0a0", [  # flame
        "....#.....", "....##....", "...###..#.", ".#.####.#.", ".########.",
        "###+#####.", "##++++###.", "##++++###.", ".##++###..", "..#####..."]),
    "earth": ("#58903a", "#b0d878", [  # mountains
        "..........", "...++.....", "...++.....", "..+##+....", "..####.+..",
        ".#####+#+.", ".########.", "##########", "gggggggggg", ".gggggggg."]),
    "dusk": ("#8858c8", "#d8b8ff", [  # crescent
        "...+++....", ".++##.....", ".+##......", "+##.....+.", "+##.......",
        "+##.......", "+###....#.", ".+###..##.", ".+######..", "...####..."]),
    "dawn": ("#f0b840", "#fff4c0", [  # sun
        "....##....", ".#..##..#.", "..#....#..", "...++++...", "##.++++.##",
        "##.++++.##", "...++++...", "..#....#..", ".#..##..#.", "....##...."]),
}


def _element(key, main, light, rows):
    def draw(c):
        stone(c)
        c.stamp(rows, 3, 3, {"#": main, "+": light, "g": "#7a5a30"})
        for x, y in ((1, 1), (14, 1), (1, 14), (14, 14)):
            c.px(x, y, main)
    tex(f"block/ritual_stone_{key}_all")(draw)


for _k, _v in ELEMENTS.items():
    _element(_k, *_v)


@tex("block/master_ritual_stone_all")
def master(c):
    c.plate(0, 0, 16, 16, "#423e48")
    c.frame(1, 1, 15, 15, "#8a6420")
    c.rect(2, 2, 14, 14, "#2c2a30")
    c.disc(7.5, 7.5, 5.8, "#d0a040", 4.5)
    for x, y in ((4, 3), (3, 4), (5, 3), (3, 5)):
        c.px(x, y, "#f4dc80")
    c.stamp(["...##...", "..#..#..", ".#.rr.#.", "#.rRRr.#", "#.rrrr.#", ".#.rr.#.", "..#..#..", "...##..."],
            4, 4, {"#": "#d0a040", "r": "#c42a2e", "R": "#e8403c"})
    for x, y in ((0, 0), (13, 0), (0, 13), (13, 13)):
        c.plate(x, y, x + 3, y + 3, "#d0a040")
        c.px(x + 1, y + 1, "#c42a2e")


@tex("block/imperfect_ritual_stone_all")
def imperfect(c):
    c.plate(0, 0, 16, 16, "#5c5664")
    # crude, wobbly, broken circle
    c.stamp(["...####...", ".##....#..", ".#........", "#.......#.", "#........#",
             "#........#", "#........#", ".#......#.", "..##..##..", "....##...."], 3, 3, {"#": "#8c1a20"})
    for pts in (((15, 1), (11, 4), (12, 6), (9, 8), (10, 10)), ((0, 11), (3, 11), (5, 13), (5, 15))):
        for a, b in zip(pts, pts[1:]):
            c.line(a[0], a[1] + 1, b[0], b[1] + 1, "#8a8494")
            c.line(*a, *b, "#1c1a20")


# glyph blocks: violet-black slate with magic diagrams
def glyph(c, rim):
    c.plate(0, 0, 16, 16, rim)
    c.rect(1, 1, 15, 15, "#1e1a2c")


@tex("block/stability_glyph_all")
def stability(c):  # square in square, anchored by four posts
    glyph(c, "#6a6e78")
    c.frame(3, 3, 13, 13, "#80c8c0")
    c.line(7, 4, 11, 8, "#c8e8f0"); c.line(11, 8, 7, 12, "#c8e8f0")
    c.line(8, 12, 4, 8, "#c8e8f0"); c.line(4, 7, 8, 3, "#c8e8f0")
    c.rect(7, 7, 9, 9, "#ffffff")
    for x, y in ((2, 2), (12, 2), (2, 12), (12, 12)):
        c.plate(x, y, x + 2, y + 2, "#a8acb4")
        c.rect(x, y, x + 2, y + 2, "#a8acb4")


@tex("block/glyph_of_arcane_potential_all")
def potential(c):  # pentagram in a ring
    glyph(c, "#6a3aa8")
    c.disc(7.5, 7.5, 6.4, "#6a3aa8", 5.4)
    pts = ((7, 2), (11, 12), (2, 6), (13, 6), (4, 12), (7, 2))
    for a, b in zip(pts, pts[1:]):
        c.line(*a, *b, "#c890ff")
    for x, y in pts:
        c.px(x, y, "#ffffff")


@tex("block/glyph_of_the_adept_enchanter_all")
def enchanter(c):  # open book under three rising sigils
    glyph(c, "#8a6420")
    c.stamp([".gg....gg.", "gppg..gppg", "gpiippiipg", "gppppppppg", "gpiippiipg", "gppppppppg", ".ggggpggg."[:10]],
            3, 8, {"g": "#d0a040", "p": "#d8c49a", "i": "#6a3aa8"})
    for x, y in ((3, 4), (7, 2), (11, 4)):
        c.stamp([".#", "##", "#."] if x == 3 else ["##", "##", ".."] if x == 7 else ["#.", "##", ".#"], x, y,
                {"#": "#80f0c0"})
    c.px(5, 6, "#f4dc80"); c.px(10, 6, "#f4dc80"); c.px(7, 5, "#f4dc80"); c.px(8, 6, "#f4dc80")


# bricks: courses with lit top/left edges, mortar in the gaps
def bricks(c, mortar, body, rects):
    c.rect(0, 0, 16, 16, mortar)
    for r in rects:
        c.plate(*r, body)


@tex("block/bloodstone_brick_all")
def brick(c):
    bricks(c, "#2c1014", "#8c1a20", [(0, 0, 7, 3), (8, 0, 15, 3), (0, 4, 3, 7), (4, 4, 11, 7), (12, 4, 16, 7),
                                     (0, 8, 7, 11), (8, 8, 15, 11), (0, 12, 3, 15), (4, 12, 11, 15), (12, 12, 16, 15)])


@tex("block/large_bloodstone_brick_all")
def large_brick(c):
    bricks(c, "#2c1014", "#8c1a20", [(0, 0, 15, 7), (0, 8, 7, 15), (8, 8, 16, 15)])
    for x, y in ((3, 4), (10, 2), (3, 12), (11, 11)):  # veins in the big stones
        c.line(x, y, x + 2, y - 1, "#5a1016")
        c.px(x + 1, y + 1, "#c42a2e")


@tex("block/crystal_cluster_all")
def cluster(c):
    c.rect(0, 0, 16, 16, "#3a0a14")
    K = {"d": "#5a1016", "m": "#c42a2e", "l": "#e8403c", "w": "#ffc8c0"}

    def shard(x, y, w, h):
        # pointed prism: outline, lit left facet, mid right facet
        half = w // 2
        for i in range(-1, w + 1):
            top = y + abs(i - (w - 1) / 2) * 1.2
            for yy in range(int(top), y + h):
                edge = i in (-1, w) or yy == int(top) or yy == y + h - 1
                c.px(x + i, yy, "#24040c" if edge else K["l"] if i < half else K["m"])
            if 0 <= i < w:
                c.px(x + i, int(top) + 1, K["w"])
        c.rect(x + half - 1, y + 2, x + half, y + h - 2, K["w"])

    shard(1, 3, 4, 13); shard(11, 2, 4, 14); shard(6, 0, 4, 12)
    shard(4, 8, 3, 8); shard(9, 7, 3, 9)


@tex("block/crystal_cluster_brick_all")
def cluster_brick(c):
    c.rect(0, 0, 16, 16, "#3a0a14")
    for r in ((0, 0, 7, 7), (8, 0, 15, 7), (-4, 8, 3, 15), (4, 8, 11, 15), (12, 8, 19, 15)):
        x0, y0, x1, y1 = r
        c.plate(x0, y0, x1, y1, "#c42a2e")
        for i in range(1, 5):  # facet: lit upper-left triangle, dark lower-right
            c.rect(x0 + 1, y0 + i, x0 + 6 - i, y0 + i + 1, "#e8403c")
            c.rect(x1 - 1 - i, y0 + 6 - i, x1 - 1, y0 + 7 - i, "#8c1a20")
        c.px(x0 + 1, y0 + 1, "#ffc8c0"); c.px(x0 + 2, y0 + 1, "#ffc8c0"); c.px(x0 + 1, y0 + 2, "#ffc8c0")
