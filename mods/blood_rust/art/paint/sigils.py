"""Sigils, slates, blood orbs and the ritual tools."""
from lib import tex, shade, mix

BASALT, IRON, GOLD = "#423e48", "#a8acb4", "#d0a040"
RED, BRIGHT = "#8c1a20", "#e8403c"

# sigil outlines: width of each row from y=1 (0 = empty), plus extra pixels
SHAPES = {
    "round": [6, 10, 12, 12, 14, 14, 14, 14, 14, 14, 12, 12, 10, 6],
    "drop": [2, 4, 4, 6, 8, 10, 12, 14, 14, 14, 14, 12, 10, 6],
    "flame": [2, 2, 6, 8, 10, 12, 12, 14, 14, 14, 14, 12, 10, 8],
    "hex": [4, 6, 8, 10, 12, 14, 14, 14, 14, 12, 10, 8, 6, 4],
    "square": [10, 12, 14, 14, 14, 14, 14, 14, 14, 14, 14, 14, 12, 10],
    "shield": [14, 14, 14, 14, 14, 14, 14, 14, 12, 12, 10, 8, 6, 2],
    "eye": [0, 0, 6, 10, 12, 14, 14, 14, 14, 12, 10, 6, 0, 0],
    "arch": [6, 10, 12, 12, 12, 12, 12, 12, 12, 12, 12, 14, 14, 14],
    "oct": [8, 10, 12, 14, 14, 14, 14, 14, 14, 14, 14, 12, 10, 8],
    "invtri": [14, 14, 14, 14, 14, 12, 12, 12, 10, 10, 8, 6, 4, 2],
    "tri": [2, 4, 6, 8, 10, 10, 12, 12, 12, 14, 14, 14, 14, 14],
    "waist": [14, 14, 14, 12, 10, 10, 10, 10, 10, 10, 12, 14, 14, 14],
    "lantern": [4, 2, 6, 10, 12, 12, 12, 12, 12, 12, 12, 12, 10, 14],
    "diamond": [2, 4, 8, 10, 12, 14, 14, 14, 14, 12, 10, 8, 4, 2],
}


def sigil(c, shape, rim, glow, sym, extra=(), lit=False):
    widths = SHAPES[shape]
    pts = {(x, y) for y, w in enumerate(widths, 1) for x in range(8 - w // 2, 8 + w // 2)}
    pts |= set(extra)
    for x, y in pts:
        edge_tl = (x - 1, y) not in pts or (x, y - 1) not in pts
        edge_br = (x + 1, y) not in pts or (x, y + 1) not in pts
        col = shade(rim, 1.35) if edge_tl else shade(rim, 0.65) if edge_br else mix(BASALT, rim, 0.12)
        if lit:
            col = mix(glow, "#ffffff", 0.35) if edge_tl else glow if edge_br else mix("#201c26", glow, 0.3)
        c.px(x, y, col)
    # symbol: '#' main, '+' highlight, '-' shade
    main = mix(glow, "#ffffff", 0.45) if lit else glow
    cols = {"#": main, "+": "#ffffff" if lit else shade(glow, 1.55), "-": main if lit else shade(glow, 0.65)}
    c.stamp(sym, 4, 4, cols)
    c.outline(shade(glow, 0.45) if lit else "#141218")


# name: (shape, rim, symbol colour, symbol, extra pixels)
SIGILS = {
    "air_sigil": ("round", "#5c8c90", "#c8e8f0", ".####.../.....#../..++.#../######../......../#######./......#./....##..", ()),
    "water_sigil": ("drop", "#2858a8", "#70b8f8", "...++.../...##.../..####../..+###../.++####./.+#####./.##--##./..####..", ()),
    "lava_sigil": ("flame", "#a83c10", "#f8a028", "...#..../...##.../.#.##.../.####.#./.##+###./###++##./##+++##./.##++##.", ()),
    "void_sigil": ("hex", "#50307c", "#b880f0", "..####../.#....#./#..++..#/#.+..#.#/#.#..+.#/#..##..#/.#....#./..####..", ()),
    "fluid_sigil": ("square", "#3c6c78", "#60d8c8", "########/.#....#./.#....#./.#++++#./.######./..####../...##.../..####..", ()),
    "divination_sigil": ("diamond", RED, "#f4dc80", "...++.../...##.../..####../###--###/###--###/..####../...##.../...##...", ()),
    "harvest_goddess_sigil": ("arch", "#8a6420", "#f4dc80", "...++.../.#.##.#./.##..##./..#++#../#.####.#/##.##.##/.######./...##...", ()),
    "sigil_of_compression": ("oct", IRON, "#f0a860", "#..##..#/##.##.##/###..###/...++.../...++.../###..###/##.##.##/#..##..#", ()),
    "sigil_of_elemental_affinity": ("round", GOLD, "#f4dc80", "...rr.../...rr.../aa....ww/aaa++www/aa.++.ww/......../...ee.../..eeee..", ((0, 7), (0, 8), (15, 7), (15, 8))),
    "sigil_of_ender_severance": ("invtri", "#1c6054", "#50e0b0", ".......+/..###.+./.#...+../#..#+.#./#..+#..#/..+...#./.+.###../+.......", ((0, 1), (15, 1))),
    "sigil_of_haste": ("tri", "#a07820", "#fff0a0", "....##../...##.../..##..../.#####../...##+../..##..../.##...../.#......", ()),
    "sigil_of_holding": ("shield", "#6c4424", "#e0b878", "..####../.#....#./########/#+####+#/###--###/###--###/########/.######.", ()),
    "sigil_of_magnetism": ("square", "#4c505c", "#e8403c", ".####.../######../##..##../##..##../##..##../##..##../++..++../++..++..", ()),
    "sigil_of_sight": ("eye", "#8a6420", "#a0d8f0", "......../..####../.#+##.#./##+--###/.##--##./..####../......../........", ((7, 1), (8, 1), (7, 14), (8, 14), (2, 2), (13, 2), (2, 13), (13, 13))),
    "sigil_of_supression": ("waist", "#1c5898", "#a0d8f0", "########/.++++++./..####../......../#..##..#/.#....#./..#..#../...##...", ()),
    "sigil_of_the_assassin": ("diamond", "#30204a", "#c8ccd8", "...+..../...+#.../...+#.../...+#.../.######./...--.../...--.../..####..", ((1, 1), (14, 1), (2, 2), (13, 2))),
    "sigil_of_the_blood_lamp": ("lantern", "#8a6420", "#ff6048", "#..##..#/.#....#./...##.../..#++#../#.#++#.#/..####../.#....#./#..##..#", ()),
    "sigil_of_the_fast_miner": ("hex", "#6a6e78", "#f4dc80", ".#####../#+++####/....##.#/...##..#/..##..../.##...../##....../#.......", ((0, 7), (0, 8), (15, 7), (15, 8))),
    "sigil_of_the_green_grove": ("drop", "#3c6830", "#80d850", "......##/..####+#/.###+##./.##+###./.#+####./.+###.../.#....../#.......", ((3, 3), (12, 3), (2, 4), (13, 4))),
    "sigil_of_the_phantom_bridge": ("arch", "#607088", "#e0f0ff", "......../..####../.#++++#./#......#/########/#.#..#.#/#.#..#.#/#.#..#.#", ((1, 14), (14, 14), (0, 14), (15, 14), (0, 13), (15, 13))),
    "sigil_of_the_whirlwind": ("oct", "#3c7870", "#c8f8e8", "########/.+++++#./......../..####../..++#.../...###../....#.../...#....", ((0, 2), (1, 2), (15, 13), (14, 13))),
}
ACTIVE = {"harvest_goddess_sigil", "sigil_of_compression", "sigil_of_elemental_affinity", "sigil_of_ender_severance",
          "sigil_of_haste", "sigil_of_magnetism", "sigil_of_supression", "sigil_of_the_fast_miner",
          "sigil_of_the_green_grove", "sigil_of_the_phantom_bridge", "sigil_of_the_whirlwind"}


def _sigil(name, lit):
    shape, rim, glow, sym, extra = SIGILS[name]

    def draw(c):
        if name == "sigil_of_elemental_affinity":  # four element gems
            sigil(c, shape, rim, glow, sym.translate(str.maketrans("rawe", "....")), extra, lit)
            for ch, col in zip("rawe", ("#f08020", "#c8e8f0", "#3070d8", "#58c03a")):
                c.stamp([r.replace(ch, "#") if ch in r else "" for r in
                         ["".join(k if k == ch else "." for k in row) for row in sym.split("/")]], 4, 4,
                        {"#": mix(col, "#ffffff", 0.3) if lit else col})
        else:
            sigil(c, shape, rim, glow, sym, extra, lit)
    tex(f"item/{name}" + ("_active" if lit else ""))(draw)


for n in SIGILS:
    _sigil(n, False)
    if n in ACTIVE:
        _sigil(n, True)

# ---- slates: stone tablets, more ornament with the tier
TABLET = [
    "................",
    "...llllllllll...",
    "..llmmmmmmmmmd..",
    *["..lmmmmmmmmmmd.."] * 10,
    "..lmmmmmmmmmdd..",
    "...dddddddddd...",
]


def tablet(c, stone):
    c.stamp(TABLET, 0, 0, {"l": shade(stone, 1.35), "m": stone, "d": shade(stone, 0.55)})


@tex("item/blank_slate")
def blank_slate(c):
    tablet(c, "#706c78")
    for x, y in ((3, 1), (12, 14), (13, 13)):
        c.px(x, y, None)
    c.line(10, 3, 11, 5, "#56525e")
    c.outline()


@tex("item/reinforced_slate")
def reinforced_slate(c):
    tablet(c, "#5c5664")
    corner = ["iiii", "ih..", "i...", "i..."]
    for x, y, rows in ((2, 1, corner), (10, 1, [r[::-1] for r in corner]), (2, 11, corner[::-1]),
                       (10, 11, [r[::-1] for r in corner[::-1]])):
        c.stamp(rows, x, y, {"i": IRON, "h": "#e0e4ec"})
    c.stamp(".##./#+##/####/.##.", 6, 6, {"#": RED, "+": BRIGHT})
    c.outline()


@tex("item/imbued_slate")
def imbued_slate(c):
    tablet(c, "#423e48")
    c.frame(4, 3, 12, 13, "#8c1a20")
    c.stamp("..##../.#++#./#.##.#/..##../.#..#./#....#", 5, 5, {"#": BRIGHT, "+": "#ffb0a0"})
    for x, y in ((3, 2), (12, 2), (3, 13), (12, 13)):
        c.px(x, y, GOLD)
    c.outline()


@tex("item/demonic_slate")
def demonic_slate(c):
    tablet(c, "#4c2026")
    for y in range(1, 4):
        for x in range(5, 11):
            c.px(x, y, None)
    c.stamp("h....h/hh..hh/.hhhh.", 5, 1, {"h": "#4c2026"})
    c.stamp("g/gg/.gg", 1, 0, {"g": "#e8d8b0"}); c.stamp(".g/gg/g", 13, 0, {"g": "#b09870"})
    c.stamp("...#/..#./.##./#..#/...#./..#../.#.#./#...#", 5, 5, {"#": BRIGHT})
    c.px(7, 8, "#f8a028"); c.px(8, 7, "#f8a028")
    c.outline()


@tex("item/ethereal_slate")
def ethereal_slate(c):
    tablet(c, "#80c8c0")
    c.rect(4, 3, 12, 13, "#c8f0f0")
    c.stamp("...##.../..#++#../.#+..+#./#+.##.+#/#+.##.+#/.#+..+#./..#++#../...##...", 4, 4, {"#": "#6a3aa8", "+": "#ffffff"})
    c.outline("#305868")
    for x, y in ((0, 2), (15, 4), (0, 12), (15, 13)):
        c.px(x, y, "#e0ffff")


# ---- blood orbs: a shaded sphere, each tier in a different setting
def orb(c, cx, cy, r, col=RED):
    c.disc(cx, cy, r, shade(col, 0.6))
    c.disc(cx - 0.5, cy - 0.5, r - 0.8, col)
    c.disc(cx - 1, cy - 1, r * 0.5, shade(col, 1.45))
    x, y = round(cx - r * 0.45), round(cy - r * 0.45)
    c.px(x, y, "#ffe0d8")


@tex("item/weak_blood_orb")
def weak_orb(c):
    orb(c, 7.5, 7.5, 5.3, "#801820")
    c.outline()


@tex("item/apprentice_blood_orb")
def apprentice_orb(c):
    orb(c, 7.5, 7.5, 5.3, "#a01c24")
    c.stamp("l............l/llllllllllllll/.dddddddddddd.", 1, 8, {"l": IRON, "d": "#6a6e78"})
    c.outline()


@tex("item/magicians_blood_orb")
def magician_orb(c):
    orb(c, 7.5, 6.5, 5.3)
    c.stamp("g..........g/gg........gg/.g...gg...g./.gg..gg..gg./..gggggggg../.....dd...../...dddddd...",
            2, 8, {"g": GOLD, "d": "#8a6420"})
    c.outline()


@tex("item/master_blood_orb")
def master_orb(c):
    orb(c, 7.5, 9, 5.3)
    c.stamp("g....gg....g/gg..gggg..gg/gggggrrggggg/dddddddddddd", 2, 1, {"g": "#f4dc80", "d": "#8a6420", "r": "#3070d8"})
    c.rect(5, 14, 11, 15, GOLD)
    c.outline()


@tex("item/archmages_blood_orb")
def archmage_orb(c):
    wing = ["w....", "ww...", "www..", "wwww.", ".wwww", "..www", "...ww"]
    c.stamp(wing, 0, 2, {"w": "#e0d8f0"}); c.stamp([r[::-1] for r in wing], 11, 2, {"w": "#a898c8"})
    orb(c, 7.5, 8, 4.6, "#b02038")
    c.stamp(".gggg./..gg..", 5, 13, {"g": GOLD})
    c.stamp(".gg./gvvg", 6, 1, {"g": GOLD, "v": "#b880f0"})
    c.outline()


@tex("item/transcendent_blood_orb")
def transcendent_orb(c):
    c.disc(7.5, 7.5, 7.2, "#f4dc80", 6.2)
    for x, y in ((7, 0), (8, 0), (7, 15), (8, 15), (0, 7), (0, 8), (15, 7), (15, 8), (2, 2), (13, 2), (2, 13), (13, 13)):
        c.px(x, y, "#fff0a0")
    orb(c, 7.5, 7.5, 4.4, "#d8303c")
    c.rect(7, 7, 9, 9, "#fff0a0")
    c.outline("#4a1020")


@tex("item/orb_of_testing")
def testing_orb(c):
    orb(c, 7.5, 6.5, 5.3, "#8040b0")
    c.stamp("..##../.#..#./....#./...#../...#../....../...#..", 4, 3, {"#": "#ffffff"})
    c.stamp("wwwwwwwwww/.wwwwwwww./..dddddd..", 3, 12, {"w": "#a06830", "d": "#704418"})
    c.outline()


@tex("item/ritual_diviner")
def diviner(c):
    c.line(1, 13, 9, 5, "#6c4424", 2)
    c.line(1, 13, 9, 5, "#a87440")
    c.stamp("..gg../.gwwg./gwwwwg/gwwwwg/.gwwg./..gg..", 8, 2, {"g": GOLD, "w": "#fff8e0"})
    for x, y, col in ((10, 0, "#c8e8f0"), (14, 4, "#3070d8"), (10, 8, "#f08020"), (6, 3, "#58c03a")):
        c.rect(x, y, x + 2, y + 2, col)
    c.outline()


@tex("item/ritual_dismantler")
def dismantler(c):
    c.line(1, 13, 6, 8, "#4c505c", 2)
    c.line(1, 13, 6, 8, IRON)
    c.line(8, 6, 9, 5, IRON, 2)  # the snapped-off upper shaft
    c.stamp("gg..../g...../g...gg/....gg", 9, 2, {"g": GOLD})
    c.stamp("r./rr", 10, 0, {"r": BRIGHT}); c.stamp("bb/.b", 14, 3, {"b": "#3070d8"})
    c.stamp("ee/e.", 13, 9, {"e": "#58c03a"}); c.stamp("aa", 4, 3, {"a": "#c8e8f0"})
    c.outline()


@tex("item/key_of_binding")
def key(c):
    c.disc(4.5, 4.5, 3.8, GOLD, 1.6)
    c.disc(4.5, 4.5, 1.2, BRIGHT)
    c.line(7, 7, 12, 12, "#8a6420", 2)
    c.line(7, 7, 12, 12, "#f4dc80")
    c.line(10, 13, 9, 14, GOLD); c.line(12, 14, 11, 15, GOLD); c.line(13, 10, 14, 9, GOLD)
    c.px(2, 2, "#fff0a0"); c.px(1, 1, "#d0a040"); c.px(8, 1, "#d0a040")
    c.outline()


@tex("item/blood_letters_pack")
def pack(c):
    leather = "#7a4a28"
    c.stamp("..ss....ss../..s......s..", 2, 1, {"s": "#4c2c18"})
    c.plate(3, 3, 13, 15, leather)
    c.plate(3, 3, 13, 7, "#5c341c")
    c.rect(7, 6, 9, 8, GOLD)
    c.plate(5, 9, 11, 14, "#a8d0d8")
    c.rect(6, 11, 10, 13, "#c42a2e"); c.px(6, 11, "#e8403c")
    c.stamp("rr./..r/..r/..r/..r/..r/..r/.rr/r..", 12, 5, {"r": BRIGHT})
    c.outline()
