"""Misc items: buckets, dusts, augment plaques, tools, parts and satchels, all drawn from code."""
import math

from PIL import Image

from lib import METALS, finish, frames, ramp, rgba, save
from lib import grid as _grid

M = METALS
R = lambda s: s.split()
# six steps each: outline .. highlight
RED = R("2a0404 5c0a08 94120e c81e18 ee4a38 ff9c88")
BLUE = R("06163c 0c2e74 124cac 1c74d8 48a8f4 b0e4ff")
CYAN = R("04404e 087890 10a8c8 2cd4ee 80f0fc e8ffff")
YEL = R("5a3c00 987000 d0a400 f4d018 fcec50 ffffc0")
ORG = R("481800 8c3400 c85800 ee8010 fcaa30 ffe090")
PUR = R("200434 46086c 6c10a4 9828d4 c464f0 f0c0ff")
TEAL = M["enderium"]
BLACK = R("08080a 141416 202024 303036 46464e 6c6c74")
BROWN = R("241204 40240c 5c3814 7c5024 a07038 c89c64")
TAN = R("5c3c1c 8c6438 b48c58 d0ac78 e8cc9c fcecc8")
WHITE = R("5c5c64 98989e c4c4c8 dcdce0 f0f0f2 ffffff")
STONE = R("241c14 3c3024 544434 6c5c48 867460 a89880")
GREEN = R("143000 285804 3c8408 58ac10 84d428 ccfc80")


def grid(rows, colours):
    """lib.grid with ragged rows allowed: spaces dropped, short rows padded."""
    rows = [r.replace(" ", "") for r in (rows.strip().split("\n") if isinstance(rows, str) else rows)]
    w = max(map(len, rows))
    return _grid([r.ljust(w, ".") for r in rows], colours)


def new():
    return Image.new("RGBA", (16, 16))


def put(im, x, y, c):
    if 0 <= x < im.width and 0 <= y < im.height:
        im.putpixel((x, y), rgba(c))


def outline(im, c):
    a = im.getchannel("A").load()
    for y in range(16):
        for x in range(16):
            if not a[x, y] and any(0 <= x + i < 16 and 0 <= y + j < 16 and a[x + i, y + j]
                                   for i, j in ((1, 0), (-1, 0), (0, 1), (0, -1))):
                put(im, x, y, c)
    return im


def art(rows, **pal):
    """grid() with palettes keyed by upper-case letter: a digit uses `m`, a letter+digit is not needed."""
    return grid(rows, pal)


def pal(m, extra=None, letters="012345"):
    d = ramp(m, letters)
    d.update(extra or {})
    return d


# ---- heaps ----
HEAP = """
................
................
................
................
................
................
................
................
.......00.......
......0540......
.....045430.....
....04433320....
...0443323220...
..043323222110..
..022221211110..
...0000000000...
"""


def heap(m):
    return grid(HEAP, pal(m))


# sparks: (x, start y, phase, big)
SPARKS = ((3, 9, 0, 0), (8, 7, 4, 1), (12, 10, 7, 0), (5, 8, 8, 1), (11, 8, 2, 0))


def sparkdust(m, n=11):
    out = []
    for f in range(n):
        im = heap(m)
        # curl of the heap's crest
        for x, y in ((9, 8), (10, 8), (10, 9)):
            put(im, x, y, m[0] if y == 9 else m[4])
        for x, y, ph, big in SPARKS:
            t = (f + ph) % n
            yy = y - t * y // n
            if t >= n - 2:
                put(im, x, yy, m[2])
                continue
            twinkle = big and t % 4 < 2
            put(im, x, yy, m[5] if t % 2 else m[4])
            if twinkle:
                for i, j in ((1, 0), (-1, 0), (0, 1), (0, -1)):
                    put(im, x + i, yy + j, m[3])
        out.append(im)
    return frames(out)


# ---- buckets ----
BUCKET = """
................
................
................
................
....00000000....
..004555444300..
..04........20..
..03........10..
..004555432100..
...0454432210...
...0454432210...
...0354432110...
....03433210....
....03432110....
.....000000.....
................
"""


def bucket(m, f, up=False, flame=False):
    im = grid(BUCKET, pal(M["iron"]))
    for y in (6, 7):
        for x in range(4, 12):
            wave = math.sin((x * 2 + (y - 6) * 3 + f) * math.pi / 8)
            put(im, x, y, m[4] if wave > 0.6 else m[2] if wave < -0.5 else m[3])
    # spill over the rim and a falling drop
    for x, y in ((4, 8), (5, 8), (6, 8), (5, 9)):
        put(im, x, y, m[3])
    put(im, 4, 8, m[4])
    d = f % 16
    if d < 8:
        for k in range(d // 2 + 1):
            put(im, 5, 9 + k, m[3])
    else:
        put(im, 5, 10, m[3])
        y = 11 + (d - 8) // 2
        put(im, 5, y, m[4])
        put(im, 5, y - 1, m[2])
    if flame:
        for x in range(4, 12):
            h = int(2.6 + 1.6 * math.sin(x * 1.7 + f * math.pi / 4) - abs(x - 7.5) * 0.3)
            for k in range(max(h, 1)):
                put(im, x, 5 - k, ORG[5] if k == 0 else ORG[4] if k < 2 else ORG[3] if k < 3 else RED[3])
    if up:
        im = im.transpose(Image.FLIP_TOP_BOTTOM)
    return im


def strip(rel, m, **kw):
    save(rel, frames([bucket(m, f, **kw) for f in range(16)]))


# ---- augment plaques ----
PLATE = {1: R("26262a 6c6c72 9c9ca2 bcbcc0 d8d8dc f4f4f6"), 2: R("2a2208 8a6c14 c0991c dcb830 f2d858 fff6b0"),
         3: R("04201c 0c6a5c 12a088 22c4a4 62e4c4 c8fff0"), 0: R("262a2e 728088 a4b4bc c4d2d8 e0eaee ffffff")}


def plaque(tier):
    p = PLATE[tier]
    im = new()
    for y in range(16):
        for x in range(16):
            edge = min(x, y, 15 - x, 15 - y)
            if edge == 0:
                c = p[0]
            elif edge == 1:
                c = p[5] if (x == 1 or y == 1) and x < 14 and y < 14 else p[1]
            else:
                c = p[4] if x + y < 11 else p[3] if x + y < 23 else p[2]
            put(im, x, y, c)
    for c in ((0, 0), (15, 0), (0, 15), (15, 15)):
        im.putpixel(c, (0, 0, 0, 0))
    return im


def stamp(tier, rows, colours):
    im = plaque(tier)
    s = grid(rows, colours)
    im.alpha_composite(s, ((16 - s.width) // 2, (16 - s.height) // 2))
    return im


def coil(m):
    """Diagonal wound coil, lower left to upper right, with iron end caps."""
    im = new()
    for y in range(16):
        for x in range(16):
            u, v = x - y, x + y - 15  # along, across
            if abs(u) <= 8 and abs(v) <= 3:
                if abs(u) >= 7:
                    c = M["iron"][4 if v < 0 else 2]
                else:
                    band = (u + 8) % 4 < 2
                    c = (m if band else BLACK)[(4 if v < -1 else 3 if v < 2 else 1) if band else (4 if v < -1 else 2)]
                put(im, x, y, c)
    return outline(im, BLACK[0])


FUNNEL = """
000000000
045555320
004444200
.0433210.
..04320..
...030...
...030...
...000...
"""
THROTTLE = """
...0000...
..055430..
.04000020.
040abba020
050bccb020
030bccb010
030abba010
.02000010.
..021110..
...0000...
"""
SPOOL = """
00000000
05544320
00000000
.0abba0.
.0baab0.
.0abba0.
00000000
05443210
00000000
"""
SIDES = """
.000000.
00555400
05400420
054ee320
053ee320
04200310
00333100
.000000.
"""
PILE = """
....00....
...0430...
..043520..
.04232220.
0432342110
0211121110
.00000000.
"""
EXTRUDE = """
0000000000
0333330dd0
0355530cd0
0344430000
0333330bb0
000000bbb0
0aaa0bbbb0
0aba0bbbb0
0000000000
"""
FOOD = """
..0000....
.054430...
05443320..
04433320..
04332210..
.0322210..
..001100..
.....0ee0.
......0ee0
.....0ee00
......00..
"""
BURST = """
....00....
.00.04.00.
.040440430
..0455430.
044555444.
034555432.
..0344320.
.030333020
.00.03.00.
....00....
"""
ARROW = """
....00....
...0540...
..054430..
.05443320.
0544333210
0004332000
..043320..
..043320..
..032210..
..000000..
"""
GAUGE = """
0000000000
0555555550
0555555540
0555005540
0555055540
0550000440
0500550040
0444444440
0000000000
"""


def augments():
    k = "1a1a1e"
    save("item/augment_dynamo_coil_duct", stamp(1, FUNNEL, pal([k] + RED[1:])))
    for t in (1, 2, 3):
        for name, m in (("efficiency", BLUE), ("output", RED)):
            im = plaque(t)
            im.alpha_composite(coil(m).resize((12, 12), 0), (2, 2))
            save(f"item/augment_dynamo_{name}_{t}", im)
        save(f"item/augment_machine_extruder_boost_{t}",
             stamp(t, EXTRUDE, {"0": "2a2a32", "3": "a8a8b0", "4": "8c8c94", "5": "d0d0d8", "a": "50505c",
                                "b": "3a3a48", "c": "3a50c0", "d": "6482f0"}))
        save(f"item/augment_machine_secondary_{t}", stamp(t, ARROW, pal([k] + ORG[1:])))
        save(f"item/augment_machine_speed_{t}", stamp(t, GAUGE, {"0": k, "4": "c8ccd0", "5": "ffffff"}))
    save("item/augment_dynamo_throttle",
         stamp(0, THROTTLE, pal([k] + M["iron"][1:], {"a": RED[2], "b": RED[3], "c": RED[4]})))
    save("item/augment_general_auto_input", stamp(1, FUNNEL, pal([k, "3a3a40", "55555c", "707078", "8c8c94", "b0b0b8"])))
    save("item/augment_general_auto_output", stamp(1, SPOOL, pal([k] + YEL[1:], {"a": YEL[3], "b": YEL[1]})))
    save("item/augment_general_reconfig_sides", stamp(1, SIDES, pal([k] + M["iron"][1:], {"e": YEL[4]})))
    save("item/augment_general_redstone_control", stamp(1, PILE, pal([k] + RED[1:])))
    save("item/augment_machine_furnace_food", stamp(0, FOOD, pal([k] + RED[1:], {"e": "f4f0e0"})))
    save("item/augment_machine_null", stamp(0, BURST, pal(["7a2800"] + ORG[1:4] + YEL[3:5])))


# ---- tools, rods, coils ----
def rod(m, tip=True):
    im = new()
    for i in range(12):
        x, y = 2 + i, 13 - i
        put(im, x, y, m[4] if i % 5 else m[5])
        put(im, x + 1, y, m[2])
    if tip:
        put(im, 13, 2, m[5])
    return outline(im, m[0])


def wrench(battle):
    im = new()
    for i in range(8):
        put(im, 2 + i, 13 - i, BLUE[4])
        put(im, 3 + i, 13 - i, BLUE[2])
    s = M["iron"]
    if battle:
        head = """
.....554..
....55443.
...455433.
..4433...2
..343.....
...3332...
....22221.
......21..
"""
    else:
        head = """
.....54...
....54....
...554..3.
...5443332
....43332.
.....332..
"""
    im.alpha_composite(grid(head, pal(s)), (6, 1))
    return outline(im, "14141c")


def probe(tip):
    """Chiller / igniter: black-red grip, steel shaft, coloured tip."""
    im = new()
    for i in range(6):
        x, y = 2 + i, 13 - i
        put(im, x, y, RED[3] if i in (1, 4) else BLACK[4])
        put(im, x + 1, y, RED[1] if i in (1, 4) else BLACK[2])
    for i in range(6):
        put(im, 8 + i, 7 - i, M["iron"][3 if i % 2 else 2])
    for x, y, c in ((13, 2, tip[3]), (14, 1, tip[4]), (13, 1, tip[5]), (14, 2, tip[2])):
        put(im, x, y, c)
    return outline(im, "101014")


SERVO = """
................
................
................
................
.000000..000000.
.055430..055430.
.040030000400320
.040.0455430.320
.040.0322210.320
.040030000400320
.033320..033220.
.000000..000000.
................
................
................
................
"""
PUMP = """
................
..000...........
.0ab40..........
.0b4430.........
..043320........
...04320.0......
....043200a0....
.....04330b0....
....0b04320.....
...0a004432.....
....00.04320....
........04ab0...
........03bb0...
.........000....
................
................
"""
GUN = """
................
..00............
.0cd0...........
.0dc30..........
..034400........
...0444300......
....0433ab0.....
.....03abbb0....
.....0abb0320...
....0a0b00320...
....000..0210...
..........0ee0..
..........0ef0..
...........00...
................
................
"""
METER = """
................
....00000000....
...0444444440...
...0455555540...
...0455505540...
...0455055540...
...0450005540...
...0444444440...
...0333333330...
...03ab33cd30...
...03bb33dd30...
...0333333330...
...03cd33ab30...
...0222222220...
....00000000....
................
"""
LOCK = """
................
.....000000.....
....05444430....
...050000020....
...040....020...
...040....020...
..000000000000..
..055555554430..
..054443333320..
..044430033320..
..044300003220..
..043330033220..
..043330033210..
..022222221110..
..000000000000..
................
"""
QUESTION = """
................
.....00000......
....0555430.....
...054444320....
...0430004320...
...000..04320...
.......054320...
......054320....
.....05430......
.....0430.......
.....0000.......
.....0000.......
.....0540.......
.....0320.......
.....0000.......
................
"""
BOOK = """
................
................
....0000000000..
...04555555430..
...04344444320..
...043eeeee320..
...04344444320..
...043444e4320..
...04344444320..
...04333333320..
...04222222210..
...00000000000..
...0eeeeeeeee0..
...02222222220..
....000000000...
................
"""
CLOTH = """
................
................
................
.......00.......
.....004400.....
...0044554400...
.00445455445400.
0444554445545430
0334445545544320
.00334455443200.
...0033443200...
.....003300.....
.......00.......
................
................
................
"""
PACK = """
................
.....000000.....
....05544430....
...0544444320...
..054444443320..
..000000000000..
.00544444433210.
0405444ab4332210
040544bb33332210
040444333333 2210
040433000000 2210
040430544432 0210
040430433332 0210
.00433333322210.
...00000000000..
................
"""
CAP = """
................
................
................
................
.....000000.....
...0055544300...
..054444333320..
..043333222210..
..00222aa11100..
..0bcc0aa0cc b0.
..0bcc0000ccb0..
..0dddddddddd0..
...00dddddd00...
.....000000.....
................
................
"""


def capacitor(top):
    return grid(CAP, pal(top, {"a": RED[3], "b": ORG[2], "c": ORG[3], "d": BLACK[3]}))


POTATO = """
................
................
................
................
......000.......
....005540000...
...05544404430..
..054444444430..
..0444aa344320..
..043abba33320..
..0333aa333210..
...03333332210..
....00322100....
......0000......
................
................
"""
FLORB = """
................
................
......0000......
....00555400....
...0455544440...
...0555444430...
..045544444320..
..044444443320..
..044444433320..
..034444333210..
...0344333210...
...0233332210...
....00222100....
......0000......
................
................
"""
CRYSTAL = """
................
................
.......00.......
......0540......
......05420.....
.....054320.....
.....054321 0....
...00543321 0....
..054043321 00...
..054043221 0430.
.0543204321 04320
.0443204221 03220
.04332032210 3210
..00000000000000
................
................
"""


def satchel(m):
    return grid(PACK, pal(m, {"a": YEL[4], "b": YEL[2]}))


def compressed():
    im = grid("""
................
................
................
................
....000000000...
...0555555540...
..05555555420...
.0000000000320..
.04444434440320.
.04344444340320.
.04444344440310.
.03333333330210.
.00000000000 00.
................
................
................
""", pal(TAN))
    return im


def main():
    for name, m in (("aerotheum", R("6c5000 a88c30 ccbc64 e4da90 f8f0b8 ffffe8")), ("coal", BLACK), ("cryotheum", CYAN), ("ender", TEAL),
                    ("glowstone", YEL), ("mana", PUR), ("petrotheum", BROWN), ("pyrotheum", ORG), ("redstone", RED)):
        strip(f"item/{name}_bucket", m, up=name in ("aerotheum", "glowstone"), flame=name == "pyrotheum")
    pink = R("2a0c4c 5a24a0 8c40d0 bc6cec e4a8fc fff0ff")
    save("item/mana_dust", sparkdust(pink, 16))
    for name, m in (("aerotheum", R("6c5000 a88c30 ccbc64 e4da90 f8f0b8 ffffe8")),
                    ("basalz", R("2a2020 4a3c3a 645450 806e68 a08c84 c4b4ac")), ("blitz", YEL), ("blizz", CYAN),
                    ("cryotheum", BLUE), ("petrotheum", R("221a1c 382c30 4c3e42 625256 7c6a6c a09092")),
                    ("pyrotheum", ORG)):
        save(f"item/{name}_dust", sparkdust(m))
    for name, m in (("charcoal", R("0c0806 1c1610 2c241c 3c3228 504438 6c6050")), ("coal", BLACK), ("niter", WHITE),
                    ("obsidian", R("14041c 2c0c38 441850 5c246c 7c3c8c a868b4")), ("sulfur", YEL)):
        save(f"item/{name}_dust", heap(m))
    save("item/sawdust", heap(TAN))
    save("item/slag", heap(STONE))
    save("item/rich_slag", heap(BROWN))
    save("item/fertilizer", heap(R("1c2c00 344c04 50700c 6c9414 90b828 c4e060")))
    save("item/rich_fertilizer", heap(GREEN))
    save("item/compressed_sawdust", compressed())
    augments()
    save("item/basalz_rod", rod(R("1c1410 342820 4a3a30 625046 7c685c 9c887c"), tip=False))
    save("item/blitz_rod", rod(R("4c4400 7c7410 a8a01c ccc830 e8e860 ffffc0")))
    save("item/blizz_rod", rod(CYAN))
    save("item/wrench", wrench(False))
    save("item/battle_wrench", wrench(True))
    save("item/chiller", probe(CYAN))
    save("item/igniter", probe(RED))
    for name, m in (("gold", M["gold"]), ("electrum", M["electrum"]), ("silver", M["silver"])):
        im = coil(RED)
        for y in range(16):
            for x in range(16):
                if abs(x - y) >= 7 and abs(x + y - 15) <= 3:
                    put(im, x, y, m[4 if x + y < 15 else 2])
        save(f"item/power_coil_{name}", im.transpose(Image.FLIP_LEFT_RIGHT) if name == "electrum" else im)
    for name, m in (("basic", M["lead"]), ("hardened", M["iron"]), ("reinforced", M["electrum"]),
                    ("resonant", TEAL), ("creative", PUR)):
        save(f"item/capacitor_{name}", capacitor(m))
    save("item/capacitor_potato", grid(POTATO, pal(TAN[:1] + ORG[1:3] + YEL[2:3] + TAN[4:], {"a": RED[3], "b": RED[4]})))
    for name, m in (("basic", R("06080c 1c2430 2c3848 3c4c60 546880 7c90a8")),
                    ("creative", PUR[:5] + PUR[4:5]), ("hardened", R("0c0c0a 2c2c28 44443e 5c5c54 787870 a0a098")),
                    ("reinforced", R("080a14 1c2038 2a3052 3a426c 545e88 8088ac")),
                    ("resonant", R("020c0c 082420 0c342e 12463e 1e6054 3c8c7c"))):
        save(f"item/satchel_{name}", satchel([m[0]] + m[1:]))
    save("item/florb", grid(FLORB, pal(M["silver"])))
    save("item/florb_magmatic", grid(FLORB, pal(R("4a2c18 9c6c44 c89c70 e4c49c f4e0c4 fffaf0"))))
    save("item/crystal_cinnabar", grid(CRYSTAL, pal(R("3c0c0c 781c18 a42c24 c44438 dc6c5c f4a898"))))
    save("item/debugger", grid(QUESTION, pal(M["gold"])))
    save("item/lexicon", grid(BOOK, pal(BLUE, {"e": "ece8dc"})))
    save("item/diagram_redprint", grid(CLOTH, pal(R("5c0c10 9c2428 c83c40 e45c5c f48884 ffd0c8"))))
    save("item/diagram_schematic", grid(CLOTH, pal(R("1c3060 46689c 7090c4 90b0dc b4ccec e8f4ff"))))
    save("item/lock", grid(LOCK, pal(["14100c"] + ORG[1:])))
    save("item/multimeter", grid(METER, pal(BLACK[:1] + BLACK[2:4] + BLACK[4:5] + WHITE[2:3] + WHITE[4:5],
                                            {"a": BLUE[4], "b": BLUE[2], "c": RED[4], "d": RED[2]})))
    save("item/pneumatic_servo", grid(SERVO, pal(M["gold"])))
    save("item/pump", grid(PUMP, pal(BLACK[:1] + BLACK[2:], {"a": BLUE[4], "b": BLUE[3]})))
    save("item/transfuser", grid(GUN, pal(BLACK[:1] + BLACK[2:], {"a": RED[4], "b": RED[2], "c": BLUE[4],
                                                                   "d": BLUE[3], "e": YEL[4], "f": YEL[2]})))


main()
finish(__file__)
