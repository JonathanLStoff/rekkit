"""Item icons for gen_art.py (imported by it, not run alone)."""
import math

from gen_art import INK, YEL, art, shade
from gen_art_blocks import CRIMSON, OBSIDIAN, TEAL

IRON = ("#f2f2f2", "#c9cbcd", "#8f9194", "#4a4b4d")
STEEL = ("#d4d6d8", "#a2a4a7", "#6c6e71", "#343537")
GOLD = ("#ffe98a", "#e2b02c", "#a87614", "#5c3e08")
TIN = ("#ffffff", "#ececec", "#c8c8c8", "#8c8c8c")
HANDLE = ("#94703c", "#6b4e26", "#3b2911")


def item(name, *more):
    return art(*(f"item/{n}" for n in (name, *more)))


def rows(c, x, y, lines, tones, keys="hmlo"):
    c.glyph(x, y, lines, dict(zip(keys, tones)))


def stick(c, x0, y0, n, tones=HANDLE):
    """A two-pixel handle climbing to the right from (x0, y0)."""
    for k in range(n):
        c.dot(x0 + k, y0 - k, tones[1])
        c.dot(x0 + k, y0 - k - 1, tones[0])
        c.dot(x0 + k + 1, y0 - k, tones[2])


# ---- rails, ties, beds ---------------------------------------------------------------------------------------

@item("standard_rail", "speed_rail", "reinforced_rail", "wooden_rail", "advanced_rail")
def rail(c, i):
    left, right = (("#b4b6b8", "#7c7e81"), ("#b4b6b8", "#cc901f"), ("#8f9194", "#43306a"), ("#a57a40", "#6e4c1f"),
                   ("#b4b6b8", "#e6b52c"))[i]
    if i == 4:  # advanced: a second, golden rail alongside
        c.rect(5, 0, 5, 15, left)
        c.rect(6, 0, 6, 15, "#7c7e81")
        c.rect(9, 0, 9, 15, shade(right, 1.12))
        c.rect(10, 0, 10, 15, shade(right, .74))
        return
    c.rect(7, 0, 7, 15, left)
    c.rect(8, 0, 8, 15, right)


@item("wooden_tie", "stone_tie", "wooden_railbed", "stone_railbed")
def tie(c, i):
    hi, lo = (("#9a7544", "#5e4422"), ("#a0a0a0", "#6c6c6c"))[i % 2]
    for y in (7,) if i < 2 else (1, 5, 9, 13):
        for x in range(1, 15):
            c.dot(x, y, shade(hi, .88) if (x * 5 + y) % 7 < 2 else hi)
            c.dot(x, y + 1, shade(lo, 1.16) if (x * 3 + y) % 5 == 0 else lo)


@item("rebar")
def rebar(c, i):
    for k in range(12):
        c.dot(2 + k, 13 - k, "#a5602c" if k % 3 else "#c98048")
        c.dot(3 + k, 13 - k, "#5c3010")
        c.dot(2 + k, 14 - k, "#5c3010" if k % 3 else "#7c451c")


# ---- metal parts ---------------------------------------------------------------------------------------------

@item("iron_gear", "steel_gear", "gold_plate_gear")
def gear(c, i):
    outer = (IRON, STEEL, GOLD)[i]
    inner = (IRON, STEEL, IRON)[i]
    for y in range(16):
        for x in range(16):
            dx, dy = x - 7.5, y - 7.5
            r, a = math.hypot(dx, dy), math.atan2(dy, dx)
            tooth = math.cos(8 * a) > .1
            if r > (7.6 if tooth else 5.9) or r < 2.2:
                continue
            lit = -(dx + dy) / (r * 1.42)
            tones = inner if r < 3.9 else outer
            edge = r > (6.7 if tooth else 5.1) or r < 3.1
            c.dot(x, y, tones[3 if edge and lit < -.2 else 2 if edge or lit < -.5 else 0 if lit > .55 else 1])


@item("iron_plate", "steel_plate", "tin_plate")
def plate(c, i):
    hi, mid, lo, _ = (IRON, STEEL, TIN)[i]
    mid = shade(mid, 1.06)
    for y in range(1, 15):
        for x in range(1, 15):
            c.dot(x, y, shade(mid, 1.07) if (x + y) % 13 in (4, 5) else mid)
    c.frame(1, 1, 14, 14, hi, lo)
    for k in (4, 7, 11):
        for x, y in ((k, 3), (k, 12), (3, k), (12, k)):
            c.dot(x, y, shade(lo, .8))


@item("steel_ingot")
def ingot(c, i):
    rows(c, 0, 3, (".....oooooooo...",
                   "...oohhhhhhhoo..",
                   ".oohhhhhhhhmmmo.",
                   "ohhhhhhhhmmmmllo",
                   "ommmmmmmmmmllllo",
                   "ommmmmmmmmllllko",
                   "olmmmmmmmmlllko.",
                   ".olllllllllkoo..",
                   "..ooooooooooo..."), (*STEEL[:3], STEEL[3], "#4c4e50"), "hmlok")


@item("steel_nugget")
def nugget(c, i):
    rows(c, 5, 5, (".ooo..", "ohhmo.", "ohmmlo", "ommllo", ".olko.", "..oo.."), (*STEEL, "#4c4e50"), "hmlok")


@item("turbine_blade")
def blade(c, i):
    for k in range(12):
        w = 2 if k < 3 else 3 if k < 9 else 4 - (k - 8)
        x, y = 2 + k, 13 - k
        for n in range(-1, max(1, w)):
            c.dot(x + n, y + max(0, n), STEEL[(0, 1, 1, 2)[n + 1]])
        c.dot(x + max(1, w), y + max(1, w) - 1, STEEL[3])
    c.rect(1, 13, 3, 14, STEEL[2])
    c.rect(1, 14, 3, 14, STEEL[3])


def disk(c, cx, cy, radius):
    for y in range(16):
        for x in range(16):
            dx, dy = x - cx, y - cy
            r = math.hypot(dx, dy)
            if r > radius:
                continue
            spoke = math.cos(12 * math.atan2(dy, dx) + r) > 0
            c.dot(x, y, STEEL[3] if r > radius - .9 else STEEL[1] if r < 1.6 else STEEL[3] if r < 2.6 else
                  STEEL[1 if spoke else 2] if dx + dy < radius * .5 else STEEL[2] if spoke else "#55575a")


@item("turbine_disk")
def turbine_disk(c, i):
    disk(c, 7.5, 7.5, 7.9)


@item("turbine_rotor")
def turbine_rotor(c, i):  # three disks on one shaft
    for cx, cy in ((10.5, 5), (8, 7.5), (5, 10.5)):
        disk(c, cx, cy, 4.9)
    c.dot(14, 1, STEEL[0])
    c.dot(15, 0, STEEL[1])


@item("iron_bore_head", "steel_bore_head", "diamond_bore_head")
def bore_head(c, i):
    tooth = ("#e8e8e8", "#8f9194", "#5cf0e0")[i]
    for y in range(16):
        for x in range(16):
            r = math.hypot(x - 7.5, y - 7.5)
            if r <= 7.9:
                c.dot(x, y, "#0a3a70" if r > 7 else "#0f569c" if x + y < 15 else "#0c4a88")
    for k in range(8):  # cutters along eight spokes
        a = math.radians(45 * k + 11)
        for r in (2.6, 4.6, 6.4):
            c.dot(round(7.5 + r * math.cos(a)), round(7.5 + r * math.sin(a)), tooth)
    c.rect(7, 7, 8, 8, "#c9cbcd")


# ---- dusts and fuels ------------------------------------------------------------------------------------------

@item("charcoal_dust", "obsidian_dust", "saltpeter", "sulfur")
def dust(c, i):
    hi, mid, lo, edge = (("#4c4c4a", "#2f2f2e", "#1f1f1f", "#121212"), ("#4d3f70", "#2c2242", "#1b152b", "#0f0b1a"),
                         ("#ffffff", "#e6e6e8", "#c6c7cc", "#9b9ca4"), ("#fff48a", "#f4d63c", "#d0a81e", "#987610"))[i]
    for y, (a, b) in enumerate(((7, 8), (6, 9), (5, 10), (5, 11), (4, 11), (3, 12), (2, 13), (2, 13), (2, 13), (4, 11)), 3):
        for x in range(a, b + 1):
            k = (x * 7 + y * 5 + x * y) % 9
            c.dot(x, y, edge if x in (a, b) and y > 4 or y == 12 else hi if k < 3 and x < 9 else lo if k > 6 or x > 10 else mid)


@item("coal_coke")
def coke(c, i):
    rows(c, 2, 2, ("....ooooo...", "..oohhhmmo..", ".ohhmmmhmlo.", ".ohmmlmmmlo.", "ohmmmmmhmmlo", "ohmhmmmmllmo",
                   "ommmmlmmmmlo", "omlmmmmhmllo", ".ommhmmmmlo.", ".olmmmlmllo.", "..oollmlloo.", "....ooooo..."),
         ("#84868f", "#5f616a", "#474952", "#2a2b31"))


@item("creosote_bottle")
def bottle(c, i):
    rows(c, 3, 0, ("...ccc....", "...dcd....", "..ggggg...", "...gwg....", "...gwg....", "..gw.wg...", ".gw...wg..",
                   ".g.....g..", "gwooooowg.", "gooOooOog.", "goOooooog.", "gooooOodg.", ".goooddg..", "..ggggg..."),
         ("#b5764a", "#7c4c2c", "#c9d4d6", "#f4fafa", "#8a7a10", "#b3a11c", "#6a5c0a"), "cdgwoOe")
    c.rect(8, 11, 9, 11, "#6a5c0a")
    c.dot(8, 12, "#6a5c0a")


@item("creosote_bucket")
def bucket(c, i):
    c.glyph(2, 1, ("...llllll...", ".llyyyyyyll.", "lyyYYyyyyyyl", "llyyyyyyyyll", "hmllllllllmo", "hmyhmmmmmmlo", "hmyhmmmmllo.",
                   ".hmyhmmmlo..", ".hmyhmmmlo..", ".hmhmmmllo..", "..hmmmmlo...", "..hmmmllo...", "...ooooo...."),
            {"h": "#f2f2f2", "m": "#c4c6c8", "l": "#8f9194", "o": "#4a4b4d", "y": "#7c7010", "Y": "#a5961c"})


# ---- circuits and signal tools -----------------------------------------------------------------------------------

@item("controller_circuit", "receiver_circuit", "signal_circuit")
def circuit(c, i):
    board, trace = (("#b01410", "#f2c02c"), ("#127a1c", "#f2c02c"), ("#e0b01e", "#5c3a06"))[i]
    c.rect(3, 2, 12, 13, board)
    c.frame(3, 2, 12, 13, shade(board, 1.25), shade(board, .62))
    c.glyph(4, 3, (("ttt..t..", "..t..ttt", "..tkkt..", ".ttkkt.t", "...kk..t", ".t.kktt.", ".tttt...", ".....ttt", ".tt..t..", "........"),
                   (".t..ttt.", ".ttt..t.", "...tkkt.", ".ttkkkt.", ".t.kk...", ".ttkkttt", "...tt..t", ".tt.t...", "..t.ttt.", "........"),
                   ("t..tt..t", "tt..t.tt", ".tkkkk..", "..kkkktt", "ttkkkk..", "..kkkktt", ".t.tt.t.", "tt..t.tt", "...tt...", "........"))[i],
            {"t": trace, "k": INK})
    c.dot(4, 12, "#e8e8e8")
    c.dot(6, 12, "#e8e8e8")


def casing(c, x0, y0, x1, y1, depth):
    """A grey box seen from the front left, its top and right side showing."""
    front, top, side, edge = "#5c5d60", "#77797c", "#434447", "#2a2b2d"
    for k in range(depth):
        c.rect(x0 + k, y0 - k, x1 + k, y0 - k, top)
        c.rect(x1 + k, y0 - k, x1 + k, y1 - k, side)
    c.rect(x0, y0, x1, y1, front)
    c.frame(x0, y0, x1, y1, "#6c6e71", edge)


@item("signal_lamp")
def signal_lamp(c, i):
    casing(c, 2, 5, 10, 13, 4)
    c.rect(4, 7, 8, 11, "#e01a14")
    c.rect(4, 7, 5, 8, "#ff6a5a")
    c.rect(4, 11, 8, 11, "#9c0c0a")


@item("signal_surveyor")
def surveyor(c, i):
    casing(c, 2, 5, 10, 13, 4)
    for x, y in ((6, 7), (4, 9), (8, 9), (6, 11), (6, 9)):
        c.dot(x, y, "#18a8a4")
    c.frame(5, 8, 7, 10, "#0f7470")
    c.dot(6, 9, "#7af0ea")


@item("signal_tuner")
def tuner(c, i):
    for k in range(9):
        c.rect(2 + k, 12 - k, 5 + k, 12 - k, "#5c5d60")
        c.dot(2 + k, 12 - k, "#7e8083")
        c.dot(6 + k, 12 - k, "#38393b")
    c.rect(3, 13, 5, 13, "#38393b")
    for k in range(3):
        c.dot(12 + k, 3 - k, "#a2a4a7")
    c.glyph(5, 7, (".c.", "cCc", ".c."), {"c": "#0f8a86", "C": "#7af0ea"})


@item("whistle_tuner")
def fork(c, i):
    hi, mid, lo, _ = STEEL
    for k in range(6):
        c.dot(2 + k, 13 - k, mid)
        c.dot(3 + k, 13 - k, lo)
    for k in range(5):  # two tines
        c.dot(7 + k, 7 - k, hi)
        c.dot(8 + k, 7 - k, lo)
        c.dot(9 + k, 9 - k, hi)
        c.dot(10 + k, 9 - k, lo)
    c.rect(7, 8, 9, 8, mid)
    c.dot(8, 9, lo)


@item("magnifying_glass")
def magnifier(c, i):
    for k in range(5):
        c.rect(1 + k, 14 - k, 2 + k, 14 - k, "#4a4b4d" if k % 2 else "#5f6164")
        c.dot(3 + k, 14 - k, "#2f3032")
    for y in range(16):
        for x in range(16):
            r = math.hypot(x - 10, y - 5)
            if 4 <= r < 5.1:
                c.dot(x, y, "#8f9194" if x + y < 15 else "#55575a")
    for x, y in ((8, 4), (9, 3), (10, 3), (12, 7)):
        c.dot(x, y, "#ffffff")


@item("crowbar")
def crowbar(c, i):
    for k in range(9):
        c.dot(3 + k, 12 - k, "#d02a24" if k % 4 else "#ee6a60")
        c.dot(4 + k, 12 - k, "#8f1210")
        c.dot(3 + k, 13 - k, "#560807")
    c.glyph(10, 1, (".mmo", "mmho", "m.mm", "...m"), {"m": "#3e3f42", "h": "#6c6e71", "o": "#232426"})
    c.glyph(1, 12, ("mmh", "omm", ".o."), {"m": "#3e3f42", "h": "#6c6e71", "o": "#232426"})


# ---- wearables ------------------------------------------------------------------------------------------------

@item("goggles")
def goggles(c, i):
    for x in (1, 9):
        c.glyph(x, 3, (".bbbb.", "bhggdb", "bggddb", "bgddDb", "bdddDb", ".bbbb."),
                {"b": "#4a4b4d", "h": "#f4faff", "g": "#a8c4dc", "d": "#6487ac", "D": "#3f5f86"})
    c.rect(7, 5, 8, 6, "#8f9194")
    c.glyph(1, 9, ("s............s", "ss..........ss", ".sSssssssssSs.", "..SSSSSSSSSS.."), {"s": "#7a5a32", "S": "#553c1e"})


def legs(c, tones):
    c.glyph(3, 2, ("oooooooooo", "ohmmmmmmlo", "ohmmmmmmlo", "ohmmllmmlo", "ohmloomllo", "ohmo..omlo", "ohmo..omlo", "ohmo..omlo",
                   "ohmo..omlo", "ohmo..omlo", "ohmo..omlo", "ohmo..omlo", "oooo..oooo"), dict(zip("hmlo", tones)))


@item("steel_leggings", "overalls")
def leggings(c, i):
    legs(c, STEEL if i == 0 else ("#7ea8dc", "#5580ba", "#3f6597", "#243f63"))
    if i:
        c.rect(3, 3, 12, 3, "#3f6597")
        for x in (5, 10):
            c.dot(x, 3, "#e2b02c")
        c.rect(5, 6, 5, 7, "#3f6597")


@item("steel_helmet")
def helmet(c, i):
    rows(c, 3, 3, ("..oooooo..", ".ohhhmmmo.", "ohhmmmmmlo", "ohmmmmmmlo", "ohmoooolmo", "ohmo..olmo", "ohmo..ollo", "ooo....ooo"), STEEL)
    c.rect(7, 8, 8, 9, "#241a16")


@item("steel_chestplate")
def chestplate(c, i):
    rows(c, 1, 2, ("oooo......oooo", "ohhmo....omllo", "ohhmmooooommlo", "ohmmmmmmmmmllo", "ooommmmmmmmooo", "..ohhmmmmmlo..",
                   "..ohmmmmmmlo..", "..ohmmmllmlo..", "..ohmmmmmmlo..", "..olmmmmmllo..", "..ollmmlllo...", "...oooooooo..."), STEEL)


@item("steel_boots")
def boots(c, i):
    rows(c, 1, 4, (".oooo....oooo.", ".ohmo....ohmo.", ".ohmo....ohmo.", ".ohmo....ohlo.", ".ohmo....omlo.", "oohmo....omloo",
                   "ohhmo....ommlo", "olmlo....olllo", "ooooo....ooooo"), STEEL)


# ---- tools ----------------------------------------------------------------------------------------------------

@item("steel_sword")
def sword(c, i):
    for k in range(9):
        c.dot(5 + k, 9 - k, STEEL[0])
        c.dot(6 + k, 9 - k, STEEL[1])
        c.dot(6 + k, 10 - k, STEEL[2])
        c.dot(4 + k, 9 - k, STEEL[3])
        c.dot(7 + k, 10 - k, STEEL[3])
    c.rect(14, 1, 15, 1, None)
    c.dot(14, 1, STEEL[1])
    c.glyph(2, 8, ("om....", "olm...", ".olm..", "..olm.", "...olm", "....oo"), {"m": STEEL[1], "l": STEEL[2], "o": STEEL[3]})
    c.glyph(1, 11, ("...h", "..hd", ".hd.", "od.."), {"h": HANDLE[0], "d": HANDLE[2], "o": STEEL[2]})


@item("steel_pickaxe", "steel_axe", "steel_shovel", "steel_hoe")
def tool(c, i):
    stick(c, 2, 13, 10 if i != 2 else 8)
    head = (("..ooooooo.", ".ohhhhmmmo", "..ooooommm", "......omml", ".......oml", "........ml", "........ml", "........ml", ".........o"),
            ("...ooo....", "..ohhmo...", ".ohmmmmo..", ".ohmmmmmo.", ".olmmommlo", "..ooo.oll.", ".......oo."),
            ("..oooo", ".ohhmo", "ohmmlo", "ohmmlo", "ommlo.", ".ooo.."),
            (".oooooo..", "ohhhmmmo.", ".ooooomlo", "......omo", ".......o."))[i]
    x, y = ((5, 1), (5, 1), (9, 1), (5, 1))[i]
    rows(c, x, y, head, STEEL)


# ---- carts ----------------------------------------------------------------------------------------------------

def cart(c):
    """The minecart itself: an iron tub in two-to-one view, its open top left for the load."""
    c.glyph(1, 7, ("oh..........lo", "ohhh......lllo", "ommhhh..llllko", "ommmmhhlllllko", "olmmmmmlllkkko", ".oommmmllkkoo.",
                   ".kkoommlkookk.", "..k..oooo..k.."),
            {"h": "#c9cbcd", "m": "#a2a4a7", "l": "#7c7e81", "k": "#55575a", "o": "#2f3032"})


def load(c, top, left, right, edge="#1c1a18"):
    """A block standing in the cart. top(x, y) may return a colour for the lid's pixels."""
    spans = ((6, 9), (4, 11), (2, 13), (2, 13), (4, 11), (6, 9))
    for y, (a, b) in enumerate(spans):
        for x in range(a, b + 1):
            c.dot(x, y, edge if x in (a, b) and y < 2 else top(x, y + 1))
    for x in range(2, 14):
        t = 4 + (min(x - 2, 13 - x) + 1) // 2
        for y in range(t, t + 5):
            c.dot(x, y, left if x < 8 else right)


def flat(colour, spots=None):
    spots = spots or {}
    return lambda x, y: spots.get((x, y), shade(colour, .93) if (x + 2 * y) % 5 == 0 else colour)


def crate(top, left, right, spots=None):
    def draw(c):
        load(c, flat(top, spots), left, right)
        cart(c)
    return draw


CARTS = {
    "work_cart": crate("#86643a", "#6b4e2a", "#553c1e", {(x, y): "#4a3318" for x, y in ((6, 2), (9, 2), (4, 3), (11, 3), (7, 4), (8, 3), (6, 5))}),
    "batbox_cart": crate("#7a5426", "#5f3f1a", "#4a3012", {(7, 3): "#c07a30", (8, 3): "#c07a30"}),
    "mfe_cart": crate("#e2e4e4", "#c4c6c8", "#9fa1a4", {(7, 3): "#a9abad", (8, 4): "#a9abad"}),
    "mfsu_cart": crate("#e2e4e4", "#c4c6c8", "#9fa1a4", {(6, 3): "#cc1c18", (7, 2): "#cc1c18", (9, 4): "#cc1c18", (8, 5): "#cc1c18"}),
    "anchor_cart": crate(OBSIDIAN[2], OBSIDIAN[1], OBSIDIAN[0], {(7, 3): TEAL[0], (8, 3): TEAL[1], (7, 4): TEAL[1], (8, 4): TEAL[2],
                         (6, 1): "#4fd8c4", (2, 3): "#4fd8c4", (13, 3): "#1f8f84", (4, 6): "#f2c414", (11, 6): "#f2c414"}),
    "personal_anchor_cart": crate(OBSIDIAN[2], OBSIDIAN[1], OBSIDIAN[0], {(7, 3): TEAL[0], (8, 3): TEAL[1], (7, 4): TEAL[1], (8, 4): TEAL[2],
                                  (6, 1): "#1fae24", (2, 3): "#1fae24", (13, 3): "#0b6612", (4, 6): "#f2c414", (11, 6): "#f2c414"}),
    "gift_cart": crate("#b82a3c", "#96202f", "#741824", {(x, y): "#2f8f48" for x, y in ((4, 2), (6, 3), (7, 3), (8, 4), (9, 4), (11, 5), (11, 2), (9, 3), (6, 4), (4, 5))}),
    "pumpkin_cart": crate("#e08a1e", "#c06c10", "#96500a", {(7, 3): "#5c7a2a", (8, 3): "#3f5a1a", (5, 3): "#c06c10", (10, 4): "#c06c10", (7, 5): "#c06c10"}),
    "track_relayer_cart": crate(YEL, "#d6aa08", "#a88206", {(7, 3): "#e41a12", (8, 3): "#e41a12", (7, 4): "#e41a12", (8, 4): "#8f0f0c"}),
    "undercutter_cart": crate(YEL, "#d6aa08", "#a88206", {(7, 3): "#e41a12", (8, 3): "#8f0f0c", (4, 3): "#8f9194", (11, 3): "#8f9194", (7, 1): "#8f9194", (7, 6): "#8f9194"}),
}


@item(*CARTS)
def carts(c, i):
    list(CARTS.values())[i](c)
    if list(CARTS)[i] == "pumpkin_cart":  # a carved grin on the near side
        for x, y in ((3, 6), (5, 7), (4, 8), (5, 8)):
            c.dot(x, y, "#3a1c04")


@item("tank_cart")
def tank(c, i):
    red, dim, glass = "#96201a", "#5f0f0c", "#5c5450"
    load(c, lambda x, y: red if (x, y) in ((6, 1), (9, 1), (4, 2), (11, 2), (2, 3), (13, 3), (7, 6), (8, 6), (5, 5), (10, 5)) else glass,
         dim, "#430a08")
    c.rect(7, 2, 8, 3, "#a2a4a7")
    cart(c)


@item("tunnel_bore")
def bore(c, i):
    c.rect(4, 5, 9, 10, "#d8d8d6")
    c.frame(4, 5, 9, 10, "#f0f0ee", "#a9abad")
    c.rect(10, 6, 14, 10, "#c9cbcd")
    c.frame(10, 6, 14, 10, "#f0f0ee", "#8f9194")
    c.rect(6, 7, 7, 8, "#0f569c")
    c.rect(11, 8, 13, 8, "#0f569c")
    c.rect(1, 3, 3, 12, "#0f569c")  # cutting head, side on
    c.frame(1, 3, 3, 12, "#2a74bc", "#0a3a70")
    for y in (4, 7, 10):
        c.dot(0, y, "#e8e8e8")
    for x in (5, 8, 11, 13):
        c.dot(x, 11, "#2f3032")


@item("steam_locomotive")
def locomotive(c, i):
    c.rect(1, 3, 5, 11, "#7c7e81")  # cab
    c.frame(1, 3, 5, 11, "#a9abad", "#4a4b4d")
    c.rect(2, 5, 4, 7, "#1f2a30")
    c.rect(0, 2, 6, 2, "#4a4b4d")
    c.rect(6, 6, 13, 10, "#8f9194")  # boiler
    c.rect(6, 6, 13, 6, "#c4c6c8")
    c.rect(6, 10, 13, 10, "#5c5e61")
    c.rect(8, 6, 8, 10, "#e2b02c")
    c.rect(11, 2, 12, 5, "#4a4b4d")  # chimney
    c.rect(10, 2, 13, 2, "#2f3032")
    c.rect(1, 11, 14, 11, "#8f1512")
    for x in (2, 6, 10):
        c.glyph(x, 11, (".kk.", "kmmk", ".kk."), {"k": "#232426", "m": "#a2a4a7"})
    c.dot(14, 7, "#ffd23a")
    c.dot(14, 12, "#5f0c0a")
