"""34 butterfly and moth skins (64x32), the apiarist's armour and the naturalist's spectacles.

Butterfly layout is ModelButterfly's (hooks/src/glue/butterflies.rs): wing_right box(0,0,7,1,13),
wing_left box(0,14,7,1,13), body box(40,0,1,1,6), eyes box(40,7,1,1,1) and box(40,9,1,1,1).
Wings are written as the left one seen from above: column 0 at the body, row 0 the front (the texture
has the front on its bottom row, so it is flipped when placed).
"""
from kit import Canvas, box, ramp, rgb

# r rim, b base, c/d/e marks, '.' clear
W = {
    "monarch": "....rrr ..rrwbr rrbbrwr bbrbbrr bbbrrw. brbbr.. rrrr... bbrbr.. brbbrr. bbrbbw. brrrr.. brwr... .rr....",
    "morpho": "....rrr ..rrrwr rrddbrr ddbbbcr bbbccr. bccbb.. ddbb... dbccb.. dbbccr. dbbbrw. ddbrr.. dbrw... .rr....",
    "white": "....rrr ..bbrrr bbbbbrr dbbbbbr dbbccb. dbbcc.. ddbb... dbbbb.. dbbbbb. dbbbbb. dbbbb.. dbbb... .bb....",
    "brimstone": "......r ....rrb ..bbbbr dbbbbbr dbbebb. dbbbb.. dbbb... dbbbb.. dbbebr. dbbbbr. dbbbr.. dbbr... .rr....",
    "aurora": "....rrr ..ddeer bbbdddr bbbcdde bbbbdd. bbbbb.. bbbb... bbccb.. bcbbcb. bbbccb. bcbbb.. bccb... .bb....",
    "peacock": "....rrr ..rrbbr rrbbccr bbbccer bbccbr. bccbb.. ccbb... cbbbb.. ccbbbr. bccbbr. bbccr.. bbbr.r. .rr..rr",
    "malachite": "....rrr ..rrbcr rrbbccr bbccbbr bccbcb. bcbcc.. bbbc... bccbb.. bcccbr. bbccbr. bbbbr.. bbrr.r. .rr....",
    "swallow": "....rrr ..rrbbr rcbbcrr ccbcbbr bbcbbc. bcbbc.. bbbc... bccbb.. bccccr. bcddcr. bdeer.. rrr.rr. .....rr",
    "zebra": "....bbb ..bbccb bbccbbc bccbbcc ccbbcc. cbbcc.. bbcc... cbbcb.. cbbccb. cbbbcc. bbeeb.. beb.bb. .....bc",
    "blueswallow": "....rrr ..rrbbr rrbbbbr bbbbbbr bbbbbd. bbbbd.. bbbb... bbccc.. bcccccr bccdcdr bccccr. rrr.rr. .....rr",
    "comma": "....rrr ..rbcbr rbbbbrr bbcbbr. bbbbc.. bcbbrr. bbbr... bbbbbr. bcbbr.. bbdbdr. brbbr.. rr.br.. .r.....",
    "glass": "....rrr ..rr.cr rr.r.cr r...r.r .r...c. ..r.cr. rrrr... r..r... r...rr. r..r.r. r.r..r. rr..r.. .rr....",
    "tiger": "....rrr ..rrccr rrccrcr ccrccrr cccrcr. ccrcr.. rrrr... ccrcr.. crccrr. ccrccr. cdrcr.. cdrr... .rr....",
    "postman": "....rrr ..rrrrr rrrrccr brrcccr bbcccr. bbccr.. bbrr... brrrr.. brrrrr. bbrrrr. brdrd.. rrrr... .rr....",
    "postillion": "....rrr ..rrbbr rrbbbbr dbbbccr dbbccb. dbccb.. dbbb... dbbbb.. dbbbbr. dbbbbr. dbbbr.. dbrr.r. .rr..r.",
    "sulphur": "....rrr ..bbrrr bbbbrwr bbbbbrr dbbcbr. dbbbb.. ddbb... dbbbb.. dbbebr. dbbbbr. dbbbr.. dbrr... .rr....",
    "reseda": "....rrr ..bbrwr bbbbwrr bbrrbwr bbrrbb. dbbbb.. ddbb... dbcbb.. dbbbcb. dbcbbb. dbbcb.. dbbb... .bb....",
    "wood": "....rrr ..rrbcr rrbbbbr bbbccbr bbbbdc. bbccc.. bbbb... bbbbb.. bbcbcr. bcdccr. bbcdc.. bbbc... .rr....",
    "azure": "....rrr ..bbbrr bbbbbbr cbbbbbr cbbbbb. cbbbb.. ccbb... cbbbb.. cbbbbb. cbbbbd. cbbbd.. cbbd... .dd....",
    "lacewing": "....rrr ..rrwwr rrbbwwr bbrbwwr bbbwwr. bbbrr.. bbbr... bbwbr.. bbbwwr. brbrwr. bbbwr.. rwrwr.. .r.r...",
    "blueduke": "....rrr ..rrrrr rrrrcrr rrrccrr rrccrr. rccrr.. ddrr... dbccr.. bbbccr. bbbbcr. bbbbr.. bbrr... .rr....",
    "bluewing": "....rrr ..rrrrr rrrccrr rrccrrr rccrrr. ccrrr.. rrrr... rrrrr.. bbrrrr. cbbrrr. bbbrr.. rbrr... .rr....",
    "atlas": "...rrrr .rrddde rrddcde bbdccdr bcwwcb. bcwcb.. bbbb... bcccb.. bcwwcd. bcwcbdr dbccdr. ddbdr.. .ddr...",
    "lattice": "....rrr ..rrbbr rrbrbbr bbbrbrr brrrrr. bbrbb.. bbrb... brrrr.. brbbrr. rrrrrr. bbrbr.. brrr... .rr....",
    "goldmoth": "....rrr ..rrbbr rrbbbbr cbbbcbr cbbccc. cbbbc.. ccbb... eeeee.. eeccee. eecccr. eeeee.. rere... .r.....",
}

# species: (wing pattern, {letter: colour})
BLACK, CREAM, WHITE = "#1c1716", "#ead9a8", "#f2f0e6"


def pal(r, b, c=None, d=None, e=None, w=WHITE):
    return {"r": r, "b": b, "c": c or b, "d": d or b, "e": e or c or b, "w": w}


SPECIES = {
    "lepiaurora": ("aurora", pal("#4a4440", "#eeecdc", "#8fa05a", "#f08a1c", "#d9660f")),
    "lepibatesia": ("blueduke", pal("#17131c", "#2746a8", "#d8312c", "#5a2a6a")),
    "lepiblackswallow": ("swallow", pal("#121014", "#2a2528", "#ecd45a", "#3f66c4", "#e0661f")),
    "lepiblueduke": ("blueduke", pal("#1d1510", "#6a4630", "#3f8ee0", "#3a2a22")),
    "lepibluewing": ("bluewing", pal("#141218", "#3a2c24", "#39b4d8")),
    "lepibrimstone": ("brimstone", pal("#c9b830", "#eee455", None, "#b8c25a", "#e8801a")),
    "lepicabbagewhite": ("white", pal("#3e3a38", "#f1efe0", "#2e2a28", "#b9bca4")),
    "lepicitrusswallow": ("swallow", pal("#191410", "#2e241c", "#f2e48a", "#4a78b8", "#d8452a")),
    "lepicomma": ("comma", pal("#4a2614", "#e0761c", "#2c1a10", "#f4f0e0")),
    "lepicspeckledwood": ("wood", pal("#3a2618", "#7a5230", "#f0dca0", "#2a1a10")),
    "lepidianafrit": ("goldmoth", pal("#181210", "#3a241a", "#e8861c", None, "#f09a28")),
    "lepiemeraldpeacock": ("peacock", pal("#0e1210", "#1c2a22", "#2fd688")),
    "lepiglasswing": ("glass", pal("#6a3c28", "#8a5a40", "#e8ece8")),
    "lepiglassytiger": ("tiger", pal("#1b1a1e", "#1b1a1e", "#bfe0e4", "#d89a30")),
    "lepigozoraazure": ("azure", pal("#5a62a0", "#8fa8ee", "#6a74c8", "#e8ecf8")),
    "lepillacewing": ("lacewing", pal("#1a100c", "#d8381c", w="#f4ead0")),
    "lepimalachite": ("malachite", pal("#22160e", "#3c2a18", "#8fdc6a")),
    "lepimbluemorpho": ("morpho", pal("#10142a", "#1c62e0", "#56b0ff", "#173a80")),
    "lepimonarch": ("monarch", pal(BLACK, "#ee7a14")),
    "lepimspeckledwood": ("wood", pal("#2e2014", "#5c3e26", "#e8cf8c", "#170e08")),
    "lepipalaenosulphur": ("sulphur", pal("#2a2220", "#d8e878", "#5a4a40", "#9aa86a", "#e88a70")),
    "lepipbluemorpho": ("morpho", pal("#1a1420", "#62b8ee", "#c8ecff", "#4a3a5c")),
    "lepipostillion": ("postillion", pal("#2c2018", "#f0a21c", "#c8641a", "#b07c20")),
    "lepipostman": ("postman", pal("#151014", "#2a2024", "#e02c28", "#eae0b0")),
    "lepirbluemorpho": ("morpho", pal("#101c24", "#14a0c8", "#8af0ee", "#0e4a66")),
    "lepireseda": ("reseda", pal("#3c4434", "#e6eadc", "#8c9c40", "#aab494")),
    "lepispeckledwood": ("wood", pal("#4a3420", "#96703c", "#f6e8b4", "#382212")),
    "lepispicebush": ("blueswallow", pal("#0e0e12", "#20202a", "#5ac8c0", "#e87a22")),
    "lepispringazure": ("azure", pal("#3a3a58", "#b4c4f4", "#8c98cc", "#50507a")),
    "lepithoasswallow": ("swallow", pal("#2a1c10", "#3c2a18", "#e8b830", "#e8b830", "#c85020")),
    "lepizebraswallow": ("zebra", pal(BLACK, BLACK, "#e8f2dc", None, "#d8342a")),
    "mothatlas": ("atlas", pal("#4c1e14", "#9a3e20", "#d07a3a", "#d8a878", "#e0b040", w="#f0e8d0")),
    "mothbrimstone": ("brimstone", pal("#a8681c", "#f4d21c", None, "#d8a018", "#8a4a20")),
    "mothlatticedheath": ("lattice", pal("#5a4026", CREAM)),
}

# body colour (default near black)
BODY = {"lepibrimstone": "#6a6a48", "lepicabbagewhite": "#55524a", "lepipalaenosulphur": "#6a5a40",
        "mothatlas": "#a8481e", "mothbrimstone": "#d8a820", "mothlatticedheath": "#8a7452",
        "lepimonarch": "#241a16", "lepispringazure": "#56608a", "lepigozoraazure": "#4a4e78"}


def duller(c):
    r, g, b, a = rgb(c)
    return tuple((v * 11 + t * 9) // 20 for v, t in zip((r, g, b), (128, 108, 84))) + (a,)


def butterfly(name):
    pattern, colours = SPECIES[name]
    rows = W[pattern].split()
    assert len(rows) == 13 and all(len(r) == 7 for r in rows), pattern
    top = Canvas(7, 13).grid(rows, colours)
    under = Canvas(7, 13).grid(rows, {k: duller(v) for k, v in colours.items()})
    c = Canvas(64, 32)
    for v, right in ((0, True), (14, False)):
        faces = box(0, v, 7, 1, 13)
        for side, art in (("top", top), ("bottom", under)):
            wing = Canvas(7, 13)
            wing.p = (art.mirror() if right else art).p[::-1]
            c.stamp(wing, *faces[side][:2])
        skin = wing  # underside as placed: the edge faces follow its border
        for i in range(13):
            for face, col in (("left", 0), ("right", 6)):
                x, y = faces[face][:2]
                # side faces run along z: the left one rear to front reversed against the top face
                row = i if face == "left" else 12 - i
                if skin.get(col, row)[3]:
                    c.px(x + i, y, colours["r"])
        for i in range(7):
            for face, row in (("front", 12), ("back", 0)):
                x, y = faces[face][:2]
                if skin.get(i, row)[3]:
                    c.px(x + i, y, colours["r"])
    body = ramp(BODY.get(name, "#342a28"))
    for face, (x, y, w, h) in box(40, 0, 1, 1, 6).items():
        for j in range(h):
            for i in range(w):
                along = i if face in ("left", "right") else j
                c.px(x + i, y + j, body[3 if face == "top" and along % 2 else 1 if along % 2 else 2])
    for v in (7, 9):
        for x, y, w, h in box(40, v, 1, 1, 1).values():
            c.rect(x, y, w, h, "#0c0a0c")
        c.px(41, v, "#8a8690")
    return c


CANVAS, LEATHER, JACKET_TRIM = ramp("#d8cfae"), ramp("#7a4a28"), ramp("#e8b820")
MESH = ramp("#3a3c40")


def cloth(c, x, y, w, h):
    """A canvas panel: lit left edge and top, shaded right edge and hem."""
    c.bevel(x, y, w, h, CANVAS)


def veil(c, x, y, w, h):
    for j in range(h):
        for i in range(w):
            if (i + j) % 2 == 0 or j == h - 1:
                c.px(x + i, y + j, MESH[0 if j == h - 1 else 1 + (i < w // 2)])


def apiarist():
    c = Canvas(64, 32)
    head, hat, body = box(0, 0, 8, 8, 8), box(32, 0, 8, 8, 8), box(16, 16, 8, 12, 4)
    arm, leg = box(40, 16, 4, 12, 4), box(0, 16, 4, 12, 4)
    cloth(c, *hat["top"])
    c.frame(42, 2, 4, 4, CANVAS[1])
    for side in ("left", "front", "right", "back"):
        x, y, w, _ = hat[side]
        cloth(c, x, y, w, 2)
        c.rect(x, y + 2, w, 1, LEATHER[2])  # brim band
        if side == "back":
            cloth(c, x, y + 3, w, 5)
        else:
            veil(c, x, y + 3, w, 5)
    cloth(c, *head["top"])
    cloth(c, *head["back"])
    for part in (body, arm):
        for x, y, w, h in part.values():
            cloth(c, x, y, w, h)
    x, y, w, h = body["front"]
    c.rect(x + 3, y, 2, h, CANVAS[1])
    for j in range(h):
        c.px(x + 3 + j % 2, y + j, MESH[3])  # zip teeth
    c.rect(x, y, 3, 1, JACKET_TRIM[2]), c.rect(x + 5, y, 3, 1, JACKET_TRIM[2])
    for x0 in (x + 1, x + 5):
        c.rect(x0, y + 7, 2, 1, JACKET_TRIM[2]), c.rect(x0, y + 8, 2, 1, CANVAS[1])
    for side in ("left", "front", "right", "back"):
        x, y, w, h = body[side]
        c.rect(x, y + h - 1, w, 1, JACKET_TRIM[1])
        x, y, w, h = arm[side]
        c.rect(x, y + 8, w, 1, JACKET_TRIM[2])
        c.bevel(x, y + 9, w, 3, LEATHER)  # gloves
        x, y, w, h = leg[side]
        c.bevel(x, y + 7, w, 5, LEATHER)
        c.rect(x, y + 7, w, 1, LEATHER[4])
        c.rect(x, y + 11, w, 1, LEATHER[0])
    c.rect(*arm["bottom"], LEATHER[1])
    c.rect(*leg["bottom"], LEATHER[0])
    return c


def leggings():
    c = Canvas(64, 32)
    leg, body = box(0, 16, 4, 12, 4), box(16, 16, 8, 12, 4)
    for x, y, w, h in leg.values():
        cloth(c, x, y, w, h)
    for side in ("left", "front", "right", "back"):
        x, y, w, h = leg[side]
        c.rect(x + 1, y + 6, 2, 2, CANVAS[1]), c.rect(x + 1, y + 6, 2, 1, CANVAS[4])  # knee patch
        c.rect(x, y + 11, w, 1, JACKET_TRIM[1])
        x, y, w, h = body[side]
        c.bevel(x, y + 8, w, 4, CANVAS)
        c.rect(x, y + 8, w, 2, LEATHER[2]), c.rect(x, y + 9, w, 1, LEATHER[1])
    x, y = body["front"][:2]
    c.rect(x + 3, y + 8, 2, 2, JACKET_TRIM[3]), c.px(x + 4, y + 9, JACKET_TRIM[1])
    return c


def spectacles():
    c = Canvas(128, 64)
    head = box(0, 0, 16, 16, 16)
    brass, lens = ramp("#c89a3c"), ramp("#3aa868")
    pal_ = {"o": brass[0], "B": brass[2], "H": brass[4], "g": lens[2], "G": lens[4], "d": lens[1]}
    x, y = head["front"][:2]
    c.grid([".oHBBo....oHBBo.",
            "oHGggBo..oHGggBo",
            "BGgggdBHBBGgggdB",
            "BgggddBooBgggddB",
            "oBdddBo..oBdddBo",
            ".oBBBo....oBBBo."], pal_, x, y + 6)
    for side in ("left", "right", "back"):
        x, y, w, _ = head[side]
        c.rect(x, y + 8, w, 1, brass[2]), c.rect(x, y + 9, w, 1, brass[0])
    c.rect(head["back"][0] + 7, head["back"][1] + 7, 2, 4, brass[3])  # clasp
    return c


def pics():
    out = {f"entity/butterflies/{n}": butterfly(n) for n in SPECIES}
    out["entity/equipment/humanoid/apiarist"] = apiarist()
    out["entity/equipment/humanoid_leggings/apiarist"] = leggings()
    out["entity/equipment/humanoid/naturalist"] = spectacles()
    return out
