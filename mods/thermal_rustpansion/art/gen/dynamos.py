"""Dynamo (64x64) and conduit (128x64) UV sheets; only the alpha layout follows the models."""
from PIL import Image

from lib import METALS, finish, frames, grid, mix, rect, rgba, save

B = "block/"


def put(img, x, y, c):
    img.putpixel((x, y), rgba(c))


def face(img, x, y, m, on):
    """16x16 end face: metal corners round a dark vented hub."""
    o, sh, dk, md, lt, hi = m
    rect(img, x, y, 16, 16, "2a2c2e")
    rect(img, x + 1, y + 1, 14, 14, "54585a")
    for cx in (1, 11):
        for cy in (1, 11):
            rect(img, x + cx, y + cy, 4, 4, md), rect(img, x + cx, y + cy, 3, 1, hi)
            rect(img, x + cx, y + cy, 1, 3, lt), rect(img, x + cx + 1, y + cy + 3, 3, 1, sh)
    rect(img, x + 4, y + 3, 8, 10, "26281f"), rect(img, x + 3, y + 4, 10, 8, "26281f")
    for i in range(5, 11, 2):
        rect(img, x + 5, y + i, 6, 1, "8a2008" if on else "3c3e34")
    rect(img, x + 7, y + 7, 2, 2, "ff7030" if on else "66685c")


def side(img, x, y, h, m, on, cut):
    """16xh side: metal ribs with the red coil behind; cut leaves the two see-through slits."""
    o, sh, dk, md, lt, hi = m
    rect(img, x, y, 16, h, "2a2c2e")
    for cx in (1, 12):
        rect(img, x + cx, y + 1, 3, h - 2, md), rect(img, x + cx, y + 1, 1, h - 2, lt)
        rect(img, x + cx + 2, y + 1, 1, h - 2, sh), rect(img, x + cx, y + 1, 3, 1, hi)
    rect(img, x + 5, y + 1, 6, h - 2, "3a0806")
    for j in range(2, h - 1, 2):
        rect(img, x + 5, y + j, 6, 1, "d81408" if on else "5a100a")
        put(img, x + 6, y + j, "ff6a48" if on else "741a10")
    if cut:
        for cx in (4, 11):
            img.paste((0, 0, 0, 0), (x + cx, y + 1, x + cx + 1, y + 9))


for name, metal in (("compression", "tin"), ("enervation", "electrum"), ("magmatic", "invar"),
                    ("reactant", "bronze"), ("steam", "copper")):
    img = Image.new("RGBA", (64, 64))
    for y0, on in ((0, True), (32, False)):
        face(img, 16, y0, METALS[metal], on)
        face(img, 32, y0, METALS[metal], False)
        for k in range(4):
            side(img, 16 * k, y0 + 16, 10, METALS[metal], on, on)
    save(B + "dynamo_" + name, img)

img = Image.new("RGBA", (32, 32))
for y0, on in ((0, True), (16, False)):
    for x, y in ((8, y0), (16, y0), (0, y0 + 8), (8, y0 + 8), (16, y0 + 8), (24, y0 + 8)):
        rect(img, x, y, 8, 8, "120202")
        rect(img, x + 1, y + 1, 6, 6, "c01006" if on else "3c0604")
        for j in (2, 4):
            rect(img, x + 1, y + j, 6, 1, "7a0804" if on else "240302")
        rect(img, x + 2, y + 1, 3, 1, "ff5038" if on else "5a0e0a")
save(B + "dynamo_coil_redstone", img)

# conduits: rows of the right-hand (x 64..128) block, # = opaque
SOLID = "........################................################........"
BARRED = "........#......#########................#......#########........"
ENERGY = [SOLID, BARRED] + \
         ["........#......###....##................#......###....##........"] * 4 + \
         [BARRED, SOLID,
          "#" * 64,
          "###..######..######..######..#####....####....####....####....##",
          "##....####....####....####....#####..######..######..######..###",
          "#" * 64]
LIQUID = ["........################................################........"] + \
         ["........#......##......#................#......##......#........"] * 6 + \
         ["........################................################........",
          "#" * 64,
          "##################################....####....####....####....##",
          "###################################..######..######..######..###",
          "#" * 64]

for name, m, right, body, lo, hi in (
        ("energy", METALS["electrum"], ENERGY, "##..##", "1668c8", "c05a08"),
        ("liquid", METALS["iron"], LIQUID, "#....#", "d8a400", "d8a400")):
    o, sh, dk, md, lt, top = m
    img = Image.new("RGBA", (128, 64))

    def band(x, y, w, h, gap):
        for j in range(h):
            for i in range(w):
                if gap[i % 6] != "#": continue
                c = (lt, md, sh, dk, lt, sh)[i % 6]
                if j == 0: c = mix(c, top, .5)
                if j == h - 1: c = mix(c, o, .5)
                put(img, x + i, y + j, c)

    def ring(x, y):
        rect(img, x, y, 6, 6, "34363a")
        rect(img, x + 1, y + 1, 4, 4, "8c9094")
        put(img, x + 1, y + 1, "c8ccd0"), put(img, x + 4, y + 4, "5c6064")
        if body == "##..##": rect(img, x + 2, y + 2, 2, 2, md)
        else: img.paste((0, 0, 0, 0), (x + 1, y + 1, x + 5, y + 5))

    def hollow(x, y):
        rect(img, x, y, 6, 6, "34363a")
        img.paste((0, 0, 0, 0), (x + 1, y + 1, x + 5, y + 5))

    hollow(6, 0)
    for x in (0, 32):
        band(x, 6, 24, 5, body)
    for x in (6, 12):
        ring(x, 16)
    band(0, 22, 24, 6, body)
    for i in range(4):  # the closed ends of the joint
        for y, h in ((22, 2), (26, 2)) if name == "energy" else ((22, 1), (27, 1)):
            rect(img, 6 * i + 1, y, 4, h, mix(dk, o, .3))
    for y, row in enumerate(right):
        for i, c in enumerate(row):
            if c != "#": continue
            x = 64 + i
            if y < 8:
                col = "34363a" if (i % 32) in (8, 15, 16, 23) or y in (0, 7) else "7c8084"
            else:
                base = lo if i < 32 else hi
                col = mix(base, "ffffff", .45) if (i % 8) in (1, 2) else mix(base, "000000", .4) if (i % 8) == 7 else base
                if y == 8: col = mix(col, "ffffff", .25)
                if y == len(right) - 1: col = mix(col, "000000", .35)
            put(img, x, y, col)
    save(B + "conduit_" + name, img)

finish(__file__)
