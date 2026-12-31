"""Metal gear: tools, bows, rods, armour icons, dusts, gears, ingots, nuggets and the worn armour layers."""
from PIL import Image

from lib import METALS, finish, grid, ramp, rgba, save

# digits are the metal ramp (0 outline .. 5 highlight); w x y wood outline/mid/light; s string; r g b red, white, grey
EXTRA = dict(w="2e1c0a", x="6b4a1f", y="9a7032", s="34343c", r="c03020", g="f4f4f4", b="9a9aa2")

ART = {
    "sword": """
        .............000
        ............0550
        ...........05430
        ..........05430.
        .........05430..
        ........05430...
        .......05430....
        ..00..05430.....
        ..040.5430......
        ..0430430.......
        ...04430........
        ....0430........
        ...0yx0430......
        ..0yx0.0430.....
        00xw0...00......
        030.............""",
    "pickaxe": """
        ................ .....000000..... ....05544443000. .....00033344440
        .........0yx2430 ........0yxw0330 .......0yxw0.030 ......0yxw0..030
        .....0yxw0...020 ....0yxw0....020 ...0yxw0......0. ..0yxw0
        .0yxw0 0yxw0 0xw0 .00""",
    "axe": """
        ................ ........000..... .......05540.... ......0554430...
        .....05544330... .....0444wx3200. ......003yxw3210 ........0yxw0210
        .......0yxw0.00. ......0yxw0 .....0yxw0 ....0yxw0
        ...0yxw0 ..0yxw0 ..0xw0 ...00""",
    "shovel": """
        ................ ..........000... .........05540.. ........0554430.
        .......05544330. .......04443320. ........0w33210. .......0yxw220..
        ......0yxw000... .....0yxw0 ....0yxw0 ...0yxw0
        ..0yxw0 .0yxw0 .0xw0 ..00""",
    "hoe": """
        ................ ......0000...... .....0554430.... ......00044300..
        .........0yx430. ........0yxw320. .......0yxw0000. ......0yxw0
        .....0yxw0 ....0yxw0 ...0yxw0 ..0yxw0
        .0yxw0 0yxw0 0xw0 .00""",
    "sickle": """
        ................ ......00000..... ....005555400... ...00000444430..
        .........044330. ..........04320. ...........0320. ...........0320.
        ..........03210. .....00..03210.. .....030032100.. ......0222100...
        .....02100 ....0210 ...0210 ...000""",
    "shears": """
        ................
        .00..............
        .050.........00.
        .0540.......040.
        ..0540.....0430.
        ...0540...0430..
        ....0540.0430...
        .....0540430....
        ......05430.....
        ......0x1x0.....
        .....0yx0yx0....
        ..000yx0.0yx000.
        .0yyx0x0..0x0yx0
        .0x00x0....0x0x0
        .0xxxx0....0xxw0
        ..0000......000.""",
    "helmet": """
        ................ ................ ................ .....000000.....
        ...0055554300... ..055444443320.. ..054444333320.. ..043000000320..
        ..0430....0320.. ..0430....0320.. ..0320....0210.. ..0000....0000..""",
    "chestplate": """
        ................ ..000......000.. .05540....04320. 0554430000443320
        0544444444333320 0444544444333210 000045444333000. ...0444443320...
        ...0444433320... ...0443333220... ...0433333220... ...0333322210...
        ...0222221110... ...0000000000...""",
    "legs": """
        ................ ...0000000000... ...0554444430... ...0222222220...
        ...0544003320... ...0543..0320... ...0543..0320... ...0443..0320...
        ...0443..0320... ...0432..0310... ...0432..0310... ...0321..0210...
        ...0000..0000...""",
    "boots": """
        ................ ................ ................ ................
        ..0000....0000.. ..0540....0430.. ..0540....0430.. ..0430....0320..
        ..0430....0320.. .05430....04320. 054430....044320 044320....033210
        000000....000000""",
    "ingot": """
        ................
        ................
        ................
        .........000....
        .......00555000.
        .....0055444450.
        ...005544444430.
        .00554444444310.
        0555444444331110
        0223344433111110
        0222233111111100
        022222111111000.
        0222221111000...
        .00000000000....
        ................
        ................""",
    "nugget": """
        ................ ................ ................ ................
        ................ .......000...... ......05540..... .....0554430....
        .....05443320... ......0433210... ......0322100... .......0000.....""",
    "dust": """
        ................ ................ ................ ................
        .......00....... ......0550...... .....054430..... .....0443420....
        ....05445330.... ...0544433320... ..054434333220.. .05443443322320.
        .04333332332210. .02221222211110. ..000000000000..""",
    "gear": """
        ......0000...... ..00..0540..00.. .05500544300430. .05555444443320.
        ..055443333320.. ..054430000320.. 0054430....03200 0544320....03210
        0443320....02210 0033320....02100 ..043322222210.. ..043332222110..
        .04332222211110. .03200322100110. ..00..0210..00.. ......0000......""",
    "bow": """
        ................ ..........00000. .......00055540s ......05544000s.
        .....0540000.s.. ....0540....s... ...0540....s.... ..0yx0....s.....
        ..0yx0...s...... .0yx0...s....... .040...s........ 040...s.........
        040..s.......... 040.s........... 020s............ .0s.............""",
    "fishing_rod": """
        ................ .............00. ............054s ...........0540s
        ..........0540.s .........0540..s ........0430...s .......0430....s
        ......0yx0.....s .....0yx0......s ....0yx0.......s ...0yx0.......rr
        ..0yx0........gg .0yx0.........bb .0x0 ..0""",
}


def pad(text):
    return grid([r.ljust(16, ".")[:16] for r in (text.split() + ["."] * 16)[:16]], colours)


def pulled(stage):
    """stage 0..2: the nock moves further down-right, the arrow with it."""
    img = pad(ART["bow"].replace("s", "."))  # the plain bow's own limbs
    nock = (9 + stage, 9 + stage)

    def line(a, b, c):
        n = max(abs(b[0] - a[0]), abs(b[1] - a[1]))
        for i in range(n + 1):
            img.putpixel((round(a[0] + (b[0] - a[0]) * i / n), round(a[1] + (b[1] - a[1]) * i / n)), rgba(colours[c]))

    line((13, 2), nock, "s")
    line((2, 13), nock, "s")
    tip = (1 + stage, 1 + stage)
    line((tip[0] + 1, tip[1] + 1), (nock[0] + 2, nock[1] + 2), "y")
    for dx, dy, c in ((0, 0, "s"), (1, 0, "b"), (0, 1, "b"), (1, 1, "g"), (2, 0, "s"), (0, 2, "s")):
        img.putpixel((tip[0] + dx, tip[1] + dy), rgba(colours[c]))
    end = (nock[0] + 2, nock[1] + 2)
    for dx, dy in ((0, -1), (1, 0), (-1, 0), (0, 1), (1, -1), (-1, 1)):
        img.putpixel((end[0] + dx, end[1] + dy), rgba(colours["r" if dx + dy > 0 else "g"]))
    return img


def plate(img, x, y, rows, rivets=()):
    """A bevelled armour plate on one UV face; rows is a mask ('#' = metal)."""
    h, w = len(rows), len(rows[0])

    def on(i, j):
        return 0 <= i < w and 0 <= j < h and rows[j][i] == "#"

    for j in range(h):
        for i in range(w):
            if not on(i, j):
                continue
            if j == h - 1 or (not on(i, j + 1)):
                t = 1
            elif not on(i, j - 1):
                t = 5 if i < w / 2 else 4
            elif not on(i - 1, j):
                t = 4
            elif not on(i + 1, j):
                t = 2
            else:
                t = 4 if i / w + j / h < 0.55 else 3 if i / w + j / h < 1.35 else 2
            img.putpixel((x + i, y + j), rgba(colours[str(t)]))
    for i, j in rivets:
        img.putpixel((x + i, y + j), rgba(colours["5"]))
        img.putpixel((x + i + 1, y + j + 1), rgba(colours["1"]))


def seam(img, x, y, w, h=1):
    for j in range(h):
        for i in range(w):
            img.putpixel((x + i, y + j), rgba(colours["1"]))


def full(w, h):
    return ["#" * w] * h


def worn():
    img = Image.new("RGBA", (64, 32))
    # helmet: top, right, front (open face), left, back
    plate(img, 8, 0, full(8, 8), ((1, 1), (5, 1), (1, 5), (5, 5)))
    seam(img, 11, 1, 2, 6)
    side = ["########"] * 5 + ["###..###", "##....##"]
    plate(img, 0, 8, side, ((1, 3),))
    plate(img, 8, 8, ["########", "########", "########", "##.##.##", "#......#", "#......#", "#......#"])
    plate(img, 16, 8, side, ((5, 3),))
    plate(img, 24, 8, full(8, 7), ((1, 4), (5, 4)))
    # chestplate body
    plate(img, 20, 16, full(8, 4))
    plate(img, 20, 20, ["##....##", "###..###"] + full(8, 10), ((1, 3), (5, 3)))
    seam(img, 23, 23, 2, 6)
    seam(img, 21, 28, 6)
    plate(img, 32, 20, full(8, 12), ((1, 2), (5, 2)))
    seam(img, 33, 25, 6)
    for x in (16, 28):
        plate(img, x, 20, ["....", "...."] + full(4, 10))
    # shoulders and sleeves
    plate(img, 44, 16, full(4, 4), ((1, 1),))
    for x in (40, 44, 48, 52):
        plate(img, x, 20, full(4, 6), ((1, 1),))
        seam(img, x, 24, 4)
    # boots and soles
    plate(img, 8, 16, full(4, 4))
    for x in (0, 4, 8, 12):
        plate(img, x, 27, full(4, 5), ((1, 2),))
        seam(img, x, 29, 4)
    return img


def leggings():
    img = Image.new("RGBA", (64, 32))
    plate(img, 4, 16, full(4, 4))
    for x in (0, 4, 8, 12):
        plate(img, x, 20, full(4, 12), ((1, 1),))
        seam(img, x, 25, 4)
        seam(img, x, 27, 4)
    for x, w in ((16, 4), (20, 8), (28, 4), (32, 8)):
        plate(img, x, 27, full(w, 5), ((0, 2), (w - 2, 2)))
        seam(img, x, 28, w)
    plate(img, 23, 28, full(2, 3))
    return img


def item(metal, part):
    if part.startswith("bow_pulling"):
        img = pulled(int(part[-1]))
    elif part.startswith("fishing_rod"):
        art = ART["fishing_rod"]
        img = pad(art)
        if part.endswith("cast"):
            for y in range(11, 14):
                for x in (14, 15):
                    img.putpixel((x, y), (0, 0, 0, 0))
    else:
        img = pad(ART[part])
    save(f"item/{metal}_{part}", img)


BASE = "bronze electrum invar lead nickel platinum silver tin".split()
PARTS = ("axe boots bow bow_pulling_0 bow_pulling_1 bow_pulling_2 chestplate dust fishing_rod fishing_rod_cast gear "
         "helmet hoe ingot legs nugget pickaxe shears shovel sickle sword").split()
COPPER = "bow bow_pulling_0 bow_pulling_1 bow_pulling_2 dust fishing_rod fishing_rod_cast gear shears sickle".split()
TODO = {m: PARTS for m in BASE}
TODO["copper"] = COPPER
TODO.update({m: "dust gear ingot nugget".split() for m in "enderium lumium signalum mithril".split()})
TODO.update({m: ["dust", "gear"] for m in ("iron", "gold")})

for metal, parts in TODO.items():
    colours = {**ramp(METALS[metal]), **EXTRA}
    for part in parts:
        item(metal, part)
    if metal in BASE:
        save(f"entity/equipment/humanoid/{metal}", worn())
        save(f"entity/equipment/humanoid_leggings/{metal}", leggings())
finish(__file__)
