"""Carried things: habitat locator, habitat signs, error icons, letters, stamps, backpacks, crates, apiary carts."""
import math

from kit import Canvas, ramp

BRASS, IRON, OAK = ramp("#c79a3a", 6), ramp("#8d929c", 6), ramp("#b8894c", 6)
BROWN, PAPER, RED = ramp("#8a5a34", 6), ramp("#e4d8bc", 6), ramp("#c83028", 5)
GREY = ["#707070", "#9a9a9a", "#c4c4c4", "#e2e2e2", "#ffffff"]


def art(rows, pal, c=None, x=0, y=0):
    return (c or Canvas()).grid(rows.split(), pal, x, y)


def shades(letters, r):
    return dict(zip(letters, r))


# ---- locator ----

def locator(k, rest=False):
    c, dial = Canvas(), ramp("#24583c", 5)
    c.disc(7.5, 8.5, 6.9, BRASS[0]), c.disc(7.5, 8.5, 6.2, BRASS[2]), c.disc(7, 8, 5.7, BRASS[4])
    c.disc(7.5, 8.5, 5.3, BRASS[1]), c.disc(7.5, 8.5, 4.7, dial[1])
    art("0440 0150 .00.", shades("012345", BRASS), c, 6, 0)
    for x, y in ((7, 5), (8, 5), (5, 7), (10, 7), (5, 10), (10, 10), (7, 12), (8, 12)):  # hexagon hint
        c.px(x, y, dial[2])
    a = k * math.pi / 16
    dx, dy = math.sin(a), -math.cos(a)
    for sign, col in ((-1, "#8a8f94" if rest else "#f4f4f0"), (1, "#b4b8bc" if rest else "#ff3a2a")):
        c.line(round(7.5 + sign * dx * .5), round(8.5 + sign * dy * .5),
               round(7.5 + sign * dx * 4.4), round(8.5 + sign * dy * 4.4), col)
    if not rest:
        c.px(round(7.5 + dx * 5.7), round(8.5 + dy * 5.7), "#fff6a0")
    c.px(3, 5, BRASS[5]), c.px(4, 4, "#ffffff")
    return c


# ---- habitat signs: a 12x12 view in a rounded wooden frame ----

def sign(scene, pal):
    c = Canvas()
    c.rect(2, 1, 12, 14, OAK[2]), c.rect(1, 2, 14, 12, OAK[2])
    c.rect(2, 1, 12, 1, OAK[4]), c.rect(1, 2, 1, 12, OAK[4])
    c.rect(2, 14, 12, 1, OAK[0]), c.rect(14, 2, 1, 12, OAK[0])
    return art(scene, pal, c, 2, 2)


SIGNS = {
    "desert": ("""ssssssssssss sssssssssyys sssGssssssyy sssGsssssssy sGsGsGssssss sGsGsGssssss
                  sGGGGGssssss sssGsssssddd sssGssdddDDD ddddddDDDDDD dddddddDDDDD ddddddddddDD""",
               {"s": "#8cc8ec", "y": "#ffe468", "G": "#3c7a34", "d": "#e8cc7c", "D": "#c8a458"}),
    "jungle": ("""LLlsLLLLsLLL LlllLlllLlll llvlllllllll svsbblsssbbs svsbbssvsbbs ssvbbssvsbbs
                  svsbbssvsbbs svsbbsssvbbs ssvbbsssvbbs sfsbbsfssbbf fffbbffffbbf ffFffffFffff""",
               {"s": "#7ab8a0", "L": "#4a9a30", "l": "#2c6e24", "v": "#a0d040", "b": "#6a4426", "f": "#3c8028", "F": "#24561c"}),
    "nether": ("""nnnNNnnNNNnn nnNNnnnnNNnn knNnkknnNNkn kkNkkkknnNkk kknkkkkkNkkk kkkkkkkkkkkk
                  kkkkkkkkknkk nnkkkkkkknnk yollooyllloo olllloollool lrllyllrllll rrrrrrrrrrrr""",
               {"k": "#38141a", "n": "#7c2c2c", "N": "#a84438", "y": "#ffe050", "o": "#ffa020", "l": "#e85810", "r": "#b02c08"}),
    "ocean": ("""ssssssssssss ssccssssssss scccccsssyys ssssssssssys wwssssssswws bbwssswwwbbw
                 bbbwwwbbbbbb bbbbbbbbwwbb wwbbbbwwbbww bbwwwwbbbbbb BBBBBBwwBBBB BBBBBBBBBBBB""",
              {"s": "#98d0f4", "c": "#ffffff", "y": "#ffe468", "w": "#c8ecfc", "b": "#2c78c8", "B": "#1a4c94"}),
    "plains": ("""ssssssssssss ssccsssssyys scccccssyyyy ssssssssssyy ssssssssssss ssssssssssss
                  ggggssssgggg gggggggggggg ggrggggGgggg grYrgggggGgg ggGggGgggggg GGGGGGGGGGGG""",
               {"s": "#8cc8f4", "c": "#ffffff", "y": "#ffe060", "g": "#7cbc3c", "G": "#4c8428", "r": "#e04838", "Y": "#ffe860"}),
    "snow": ("""sfsssssfssss sssfsssssssf sssssswsssss fssswwwwsfss sssswwwwwsss sfswwwwwwwss
                ssswwwwwwwws swwwwwwwvwww wwwwwwvvvwww wwwwvvvwwwww vvvwwwwwwwvv wwwwwwwwvvvv""",
             {"s": "#5c7ca8", "f": "#ffffff", "w": "#eef4fc", "v": "#b4c8e4"}),
    "taiga": ("""sssssssssssss sssGssssssss sssGssssssss ssGGGssssGss sssGGsssGGGs ssGGGGsssGGs
                 sGGGGGssGGGG ssGGGssGGGGG sGGGGGssGGGs GGGGGGGsGGGG gggtgggggtgg GgggggGggggg""",
              {"s": "#a8c4d8", "G": "#24503c", "g": "#5c7c48", "t": "#5a3c24"}),
}
SIGNS["taiga"] = (SIGNS["taiga"][0].replace("sssssssssssss", "ssssssssssss", 1), SIGNS["taiga"][1])

# ---- status icons ----

CROSS = "w...w rw.wr .rwr. rw.wr r...r"


def crossed(c, x=10, y=10):
    mark = art("rr..rr rRr.Rr .rRRr. .rRRr. rRr.Rr rr..rr".replace("R", "R"), {"r": RED[0], "R": "#ff5040"})
    return c.stamp(mark.crop(0, 0, 6, 6), x, y)


def errors():
    soil = shades("01234", ramp("#7c5230", 5))
    farm = art("""................ ................ ................ ................ ................ ................
        ..33..333..33... .3443344433443.. 0000000000000000 0322232223222320 0100010001000100 0322232223222320
        0100010001000100 0222222222222220 0111111111111110 .00000000000000.""", soil)
    sack = art("""................ ....00..00...... .....0440....... ......00........ ....004400...... ...03443320.....
        ..0344333220.... ..0433GG3220.... .043GGGG33210... .04333GG33210... .043333333210... .033333322210...
        ..0222222110.... ...00000000.....""", {**shades("01234", ramp("#c8a468", 5)), "G": "#3c8c30"})
    drop = art("""................ .......0........ ......040....... ......040....... .....04.30...... ....04...30.....
        ....0....30..... ...04.....30.... ...04.....30.... ...04.....30.... ...043...320.... ....0443320.....
        .....00000......""", shades("01234", ramp("#4c8cd8", 5)))
    bolt = art("""................ ........000000.. .......044430... ......044430.... .....044430..... ....044430......
        ...044433000.... ..0443333320.... ..00000332...... .....0320....... ....0320........ ....020.........
        ...020.......... ...00...........""", shades("01234", ramp("#8c8c94", 5)))
    chest = art("""................ ................ .00000000000000. .04444444444430. .03333333333320. .03222222222210.
        .00000055000000. .03332055023320. .03333300333320. .03222222222210. .03222222222210. .03111111111110.
        .00000000000000.""", {**shades("01234", ramp("#a8702c", 5)), "5": "#d8d8e0"})
    out = {"error_farmland": crossed(farm, 5, 0), "error_fertilizer": crossed(sack), "error_liquid": crossed(drop),
           "error_power": crossed(bolt), "error_space": crossed(chest)}
    out["ledger_energy"] = art("""......0440...... ...00.0430.00... ..04400330.0430. ..04444444443300 ...044000RrR320. ..044000Rrr0320.
        0444000Rrr000320 043300Rrrrr00320 033300000rr00320 000300000rr00320 ..03300rrr00320. ...033rr000320..
        ..0322r222222210 ..02100220.0110. ...00.0220.00... ......0000......""",
        {**shades("01234", IRON), "r": RED[2], "R": "#ff8060"})
    out["locked"] = padlock(Canvas(), 3, 1)
    return out


def padlock(c, x, y):
    art("""...0000... ..044430.. .040..030. .040..030. .040..030. 0000000000 0544444320 0433003320
        0433003320 0432002210 0322222210 0111111110 0000000000""", shades("012345", BRASS), c, x, y)
    return c


# ---- letters ----

ENVELOPE = {0: (1, 5, 14, 8), 1: (1, 4, 14, 10), 2: (1, 2, 14, 13)}


def letter(size, state):
    x, y, w, h = ENVELOPE[size]
    p = ramp(["#e8dcc0", "#dcc494", "#c89c64"][size], 6)
    c, ink = Canvas(), "#6c6458"
    top = y
    if state in ("fresh", "opened"):  # paper standing out of the mouth
        up = 3 if state == "fresh" else 4
        top = max(y, up)
        h -= top - y
        c.rect(x + 3, top - up + 1, w - 6, up, "#f8f8f0"), c.frame(x + 2, top - up, w - 4, up + 1, "#8c887c")
        for j in range(top - up + 1, top, 2):
            c.rect(x + 4, j, w - 9, 1, "#9ca4b4")
    y = top
    c.rect(x, y, w, h, p[3]), c.rect(x + 1, y + h - 2, w - 2, 1, p[2]), c.rect(x + w - 2, y + 1, 1, h - 2, p[2])
    c.rect(x + 1, y + 1, w - 2, 1, p[4]), c.frame(x, y, w, h, p[0])
    if size:  # thickness
        c.rect(x + 1, y + h - 1 - size, w - 2, size, p[1]), c.frame(x, y, w, h, p[0])
    if size == 2:  # two parcels bulging under the padding
        for bx, col in ((x + 2, p[4]), (x + 8, p[4])):
            c.rect(bx, y + h - 6, 4, 3, col), c.rect(bx, y + h - 3, 5, 1, p[1]), c.rect(bx + 4, y + h - 5, 1, 2, p[1])
    if state == "fresh":
        c.line(x + 1, y + 1, x + 4, y + 2, p[1]), c.line(x + w - 2, y + 1, x + w - 5, y + 2, p[1])
        c.rect(x + 3, y + 3, 7, 1, ink), c.rect(x + 3, y + 5, 5, 1, ink) if h > 7 else None
    elif state == "stamped":
        c.line(x + 1, y + 1, 7, y + h // 2 - 1, p[1]), c.line(x + w - 2, y + 1, 8, y + h // 2 - 1, p[1])
        sx = x + w - 5
        c.rect(sx, y + 1, 4, 4, "#ffffff"), c.rect(sx + 1, y + 2, 2, 2, ["#c02828", "#2c6cc0", "#3c9438"][size])
        for i in range(3):
            c.line(sx - 4, y + 2 + i, sx - 1, y + 1 + i, "#4c4c5c") if i != 1 else c.px(sx - 2, y + 3, "#4c4c5c")
        c.rect(x + 2, y + h - 3, 6, 1, ink)
    else:  # torn flap: ragged mouth
        for i in range(1, w - 1):
            d = (0, 2, 1, 1, 2, 0)[i % 6]
            c.px(x + i, y, "#f8f8f0" if state == "opened" else p[0])
            c.rect(x + i, y + 1, 1, d, p[0] if state == "emptied" else p[1])
        if state == "emptied":
            c.rect(x + 2, y + 1, w - 4, 2, "#4a3c2c")
            c.px(x, y, (0, 0, 0, 0)), c.px(x + w - 1, y + h - 1, (0, 0, 0, 0)), c.px(x + 7, y, (0, 0, 0, 0))
            c.line(x + 2, y + h - 3, x + 6, y + 4, p[1]), c.line(x + 7, y + 4, x + 11, y + h - 2, p[1])
            c.line(x + 3, y + h - 3, x + 7, y + 4, p[5])
    if size == 1:  # parcel string
        s = "#8c3c24"
        c.rect(x + 3, y + (3 if state == "emptied" else 0), 1, h - (3 if state == "emptied" else 0), s)
        if state != "emptied":
            c.rect(x, y + h - 4, w, 1, s), c.px(x + 2, y + h - 5, s), c.px(x + 4, y + h - 5, s)
    return c


# ---- backpacks ----

def backpacks():
    cloth = {1: """................ ................ ................ .....444444..... ....43333333.... ...4333333332...
        ...4444444442... ...2222222221... ...3433333321... ...3433333321... ...3333333221... ...3333322221...
        ....22222211....""",
             2: """................ ................ ...4444444444... ..434343434343.. ..343434343432.. ..434343434323..
        ..111111111111.. .43434343434342. .34343434343431. .42222342222341. .32332432332431. .42323342323321.
        .32222232222221. ..212121212121.."""}
    outline = {1: """................ ......oooo...... .....o....o..... ....oooooooo.... ...o........o... ..o..........o..
        ..o..lb..bl..o.. ..obbbbbbbbbbo.. ..o..lb..bl..o.. ..o..gg..gg..o.. ..o..........o.. ..o..........o..
        ..ol........lo.. ...oooooooooo...""",
               2: """.....oooooo..... ..ooooooooooo... ..o..........o.. .o............o. .o............o. .o..lb....bl..o.
        .oggggggggggggo. o..............o o.bbbb....bbbb.o o.lggl....lggl.o o..............o o..............o
        o..............o .o............o. ..oooooooooooo.."""}
    pal = {"o": "#2c1a10", "l": "#a4703c", "b": "#6c4224"}
    out = {}
    for t in (1, 2):
        out[f"backpack_t{t}_cloth"] = art(cloth[t], {str(i): GREY[i] for i in range(5)})
        out[f"backpack_t{t}_outline"] = art(outline[t], {**pal, "g": "#d8c060" if t == 1 else "#ffd83c"})
    badge = {"neutral": "..000.. .04430. 0455320 0443320 0332210 .02110. ..000..",
             "receive": "..000.. ..0G0.. 00.G.00 .0GGG0. 0.0G0.0 0y000y0 0yyyyy0",
             "resupply": "...0... ..0U0.. .0UUU0. 0UUUUU0 00UUU00 .0UUU0. .00000."}
    bp = {**shades("012345", BRASS), "G": "#48d038", "y": "#d8c090", "U": "#48a0ff"}
    for name, rows in badge.items():
        rows = rows if name == "neutral" else rows.replace("0", "k")
        out[f"backpack_{name}"] = art(rows, {**bp, "k": "#101418"}, x=9, y=9)
    out["backpack_locked"] = art("..000.. .0...0. .0...0. 0000000 0443320 0430320 0000000", bp, x=9, y=9)
    return out


# ---- crates ----

def crate(filled=False):
    r, c = OAK, Canvas()
    c.rect(1, 1, 14, 14, r[0])
    c.rect(2, 2, 12, 12, "#3a2414")
    for x in (4, 8, 12) if not filled else ():
        c.rect(x, 3, 1, 10, "#553820")
    for y in (1, 13):  # rails
        c.rect(1, y, 14, 1, r[4]), c.rect(1, y + 1, 14, 1, r[2])
    for x in (1, 13):  # posts
        c.rect(x, 1, 1, 14, r[4]), c.rect(x + 1, 3, 1, 10, r[2])
    for x, y in ((2, 2), (13, 2), (2, 13), (13, 13)):
        c.px(x, y, IRON[0])
    if filled:
        c.rect(3, 3, 10, 10, "#d8bc78"), c.frame(3, 3, 10, 10, r[1])
        c.rect(4, 4, 8, 1, "#ead498")
    else:
        for i in range(9):
            c.px(3 + i, 11 - i, r[3]), c.px(4 + i, 11 - i, r[1])
    return c


def crates():
    heap = """................ ................ ......000....... .....04330...... ....0433a20..... ...043b33320....
        ...0333333a200.. ..043a33222340.. .04333322b33320. .0433b332332a210 0433332a32222210 043a33222223b210
        0322222b22222110 .00000000000000."""
    out = {"crate": crate(), "crate_filled": crate(True)}
    out["crate_bog_earth"] = art(heap, {**shades("01234", ramp("#4c4438", 5)), "a": "#a87c3c", "b": "#8ca8b8"})
    out["crate_humus"] = art(heap, {**shades("01234", ramp("#5c3a22", 5)), "a": "#78a834", "b": "#c89038"})
    out["crate_honeydew"] = art("""................ .......00....... ......0430...... ......0430...... .....044320..... ....04543320....
        ....05433320....  ....04333210.... .....033210..00. ..00..0000..0430 .0430......04432 044320.....05322
        054320.....03210 033210......000. .0000...........""".replace("  ", " "), shades("012345", ramp("#e89818", 6)))
    out["crate_royal_jelly"] = art("""................ ....00000000.... ...0ccccccccd0.. ..0cd000000dd0.. .0cd04444430dd0. 0cd0455444330dd0
        0c0444544443320d 0c0444444443320d 0cd044444433 0dd0 .0d0344443320d0. ..0d033333 20d0.. ...0d000000d0...
        ....0dddddd0....""".replace("33 0dd0", "330dd0").replace("33 20d0", "3320d0"),
        {**shades("012345", ramp("#efe4c0", 6)), "c": "#e8a828", "d": "#b47410"})
    ingot = """................ ................ ................ ................ .....000000000.. ....0555555540..
        ...05444444320.. ..0544444443210. .00000000000210. .04333333333010. .0433333333201.. 0433333333320...
        0222222222210... 0000000000000..."""
    out["crate_ingot_bronze"] = art(ingot, shades("012345", ramp("#c87c34", 6)))
    out["crate_ingot_tin"] = art(ingot, shades("012345", ramp("#b4c4cc", 6)))
    return out


# ---- carts ----

def cart(house):
    c = Canvas()
    art("""00000000000000 04444444444430 .033333333320. .022222222210. ..0111111110.. ..0000000000..""",
        shades("01234", IRON), c, 1, 9)
    for x in (3, 9):
        art(".00. 0430 0320 .00.", shades("01234", ramp("#50545c", 5)), c, x, 12)
    if house:
        art("""......00...... ....004500.... ..0045445400.. .045445445440. 04544544544540 00000000000000""",
            shades("012345", ramp("#d8b448", 6)), c, 1, 0)
        art("""000000000000 044443344430 033330033320 022200002210""", shades("01234", ramp("#8c3c28", 5)), c, 2, 6)
        c.rect(7, 8, 2, 1, "#1c0c08")
    else:
        art("""000000000000 055555555550 000000000000 044443344440 033330033330 022200002220 044400004440 033330033330""",
            shades("012345", ramp("#d0a460", 6)), c, 2, 1)
        c.rect(6, 5, 4, 4, ramp("#d0a460", 6)[3])
        art(".00. 0000 0000 .00.", {"0": "#1c0c08"}, c, 6, 5)
    return c


def pics():
    out = {"habitat_locator": locator(0, rest=True)}
    out.update({f"habitat_locator_{k:02d}": locator(k) for k in range(1, 32)})
    out.update({f"habitat_{n}": sign(*v) for n, v in SIGNS.items()})
    out.update(errors())
    out.update({f"letter_{s}_{st}": letter(s, st) for s in range(3) for st in ("fresh", "opened", "stamped", "emptied")})
    out["carton"] = art("""................ ................ ....0000000000.. ...04444tt4440.. ..04444tt44410.. .00000000000210.
        .0333ttt333 0110. .03333tt333301 10 .0332222223320.. .033333333320... .03ss33333320... .03333333332 0...
        .022222222220... .000000000000...""".replace("333 0110", "3330110").replace("301 10", "30110").replace("332 0", "3320"),
        {**shades("01234", ramp("#b4844c", 5)), "t": "#e0c890", "s": "#7c2c20"})
    out["stamps_0"] = art("""................ ..3.3.3.3.3.3... .33333333333333. ..333333333333.. .33333333333333. ..333333333333..
        .33333333333333. ..333333333333.. .33333333333333. ..333333333333.. .33333333333333. ..333333333333..
        .33333333333333. ..2.2.2.2.2.2...""", {"2": GREY[1], "3": GREY[2]})
    out["stamps_1"] = art("""................ ................ ................ ...4444444444... ...4........4... ...4.44..44.4...
        ...4.434434.4... ...4..4444..4... ...4.333333.4... ...4.444444.4... ...4..3333..4... ...4...44...4...
        ...4444444444... ................ ................ ................""".replace("443 34", "44334"), {"3": GREY[2], "4": GREY[4]})
    out.update(backpacks())
    out.update(crates())
    out["minecart_apiary"], out["minecart_beehouse"] = cart(False), cart(True)
    return {f"item/{k}": v for k, v in out.items()}


def previews():
    out = {}
    for t, col in ((1, "#347427"), (2, "#7fb8c2")):
        for b in ("neutral", "locked", "receive", "resupply"):
            out[f"t{t} {b}"] = [(f"item/backpack_t{t}_cloth", col), (f"item/backpack_t{t}_outline", "#ffffff"),
                                (f"item/backpack_{b}", "#ffffff")]
    out["stamp"] = [("item/stamps_0", "#9c0707"), ("item/stamps_1", "#fff7dd")]
    return out
