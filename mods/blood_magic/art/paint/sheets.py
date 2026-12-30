"""UV sheets: the alchemy devices, the relay and transmutation circle, and the worn armour."""
from __future__ import annotations

import math

from lib import Canvas, mix, shade, tex

BASALT, BASALT_L, BASALT_D = "#423e48", "#5c5664", "#2c2a30"
BLOOD_D, BLOOD_M, BLOOD, BLOOD_B = "#5a1016", "#8c1a20", "#c42a2e", "#e8403c"
GOLD_D, GOLD, GOLD_L = "#8a6420", "#d0a040", "#f4dc80"
PARCH, IRON, IRON_L = "#d8c49a", "#6a6e78", "#a8acb4"
WOOD_D, WOOD, WOOD_L = "#3a2418", "#5e3c24", "#825634"
GLASS, GLASS_L = "#a8d0dc", "#eaf8fc"


def faces(c, u, v, w, h, d):
    return {k: Canvas.norm(*r) for k, r in c.box(u, v, w, h, d).items() if r[2] != r[0] and r[3] != r[1]}


def gem(c, cx, cy, r, mid=BLOOD, lit=BLOOD_B, dark=BLOOD_D):
    for y in range(-r, r + 1):
        for x in range(-r, r + 1):
            if abs(x) + abs(y) <= r:
                c.px(cx + x, cy + y, dark if abs(x) + abs(y) == r else lit if x + y < 0 else mid)
    c.px(cx - r // 3, cy - r // 3, "#ffd0c0")


# ---------------------------------------------------------------- devices

def masonry(c, r, base=BASALT):
    x0, y0, x1, y1 = r
    c.rect(*r, base)
    for y in range(y0, y1):
        row = (y - y0) // 4
        for x in range(x0, x1):
            if (y - y0) % 4 == 3 or (x - x0 + row * 4) % 8 == 7:
                c.px(x, y, shade(base, 0.65))
            elif (y - y0) % 4 == 0:
                c.px(x, y, shade(base, 1.18))


@tex("block/alchemic_calcinator", 128, 128)
def calcinator(c):
    for u, v, w, h, d in ((0, 34, 4, 3, 16), (41, 34, 4, 3, 16), (25, 55, 8, 3, 4), (0, 55, 8, 3, 4)):
        for k, r in faces(c, u, v, w, h, d).items():
            c.plate(*r, BASALT_L)
            if k == "top":
                c.rect(r[0] + 1, r[1] + 1, r[2] - 1, r[1] + 2, GOLD)
            else:
                c.rect(r[0], r[1] + 1, r[2], r[1] + 2, GOLD_D)
    for k, r in faces(c, 0, 0, 16, 4, 16).items():
        x0, y0, x1, y1 = r
        if k in ("top", "bottom"):
            masonry(c, r)
            c.frame(*r, BASALT_D)
            if k == "top":
                c.disc(x0 + 7.5, y0 + 7.5, 6.2, GOLD, 5.2)
                c.disc(x0 + 7.5, y0 + 7.5, 4.4, BLOOD_D)
                gem(c, x0 + 7, y0 + 7, 4)
        else:
            c.plate(*r, BASALT)
            c.rect(x0, y0, x1, y0 + 1, GOLD)
            for x in range(x0 + 2, x1 - 1, 4):
                c.px(x, y0 + 2, BLOOD_B)
    for k, r in faces(c, 0, 21, 8, 4, 8).items():  # crystal plinth
        x0, y0, x1, y1 = r
        c.plate(*r, BLOOD_M)
        if k == "top":
            gem(c, x0 + 3, y0 + 3, 3)
        else:
            c.line(x0 + 2, y1 - 2, x0 + 4, y0 + 1, BLOOD_B)
    for k, r in faces(c, 0, 63, 16, 5, 16).items():
        x0, y0, x1, y1 = r
        masonry(c, r)
        if k == "front":  # furnace mouth
            c.rect(x0 + 3, y0, x1 - 3, y1, BASALT_D)
            c.frame(x0 + 3, y0, x1 - 3, y1, IRON)
            for i, hh in enumerate((1, 2, 3, 2, 3, 3, 2, 1)):
                c.rect(x0 + 4 + i, y1 - 1 - hh, x0 + 5 + i, y1 - 1, "#c04018")
                c.rect(x0 + 4 + i, y1 - 1 - hh // 2, x0 + 5 + i, y1 - 1, "#f8a030")
        elif k in ("left", "right", "back"):
            c.plate(x0 + 5, y0 + 1, x1 - 5, y1 - 1, BASALT_D, sunk=True)
            c.rect(x0 + 7, y0 + 2, x1 - 7, y0 + 3, "#f08020")
        elif k == "top":
            c.frame(*r, BASALT_L)
    for k, r in faces(c, 0, 94, 4, 4, 4).items():
        c.plate(*r, BASALT_D)
        c.rect(r[0] + 1, r[1] + 1, r[2] - 1, r[1] + 2, GOLD_D)
    for k, r in faces(c, 0, 103, 8, 1, 8).items():
        if k in ("top", "bottom"):
            c.plate(*r, IRON)
            c.disc(r[0] + 3.5, r[1] + 3.5, 2.6, "#f08020")
            c.disc(r[0] + 3.5, r[1] + 3.5, 1.3, "#ffd060")
        else:
            c.rect(*r, IRON_L)


def planks(c, r):
    x0, y0, x1, y1 = r
    c.rect(*r, WOOD)
    for y in range(y0, y1):
        for x in range(x0, x1):
            if (x - x0) % 4 == 3:
                c.px(x, y, WOOD_D)
            elif (x - x0) % 4 == 0:
                c.px(x, y, WOOD_L)


@tex("block/alchemic_chemistry_set", 64, 64)
def chemistry(c):
    for k, r in faces(c, 0, 0, 16, 2, 16).items():
        x0, y0, x1, y1 = r
        if k == "top":
            planks(c, r)
            c.frame(*r, WOOD_D)
            # open book, lower left
            c.rect(x0 + 1, y0 + 8, x0 + 9, y0 + 15, BLOOD_D)
            c.rect(x0 + 2, y0 + 9, x0 + 8, y0 + 14, PARCH)
            c.rect(x0 + 5, y0 + 9, x0 + 6, y0 + 14, "#8a7450")
            for y in (10, 12):
                c.rect(x0 + 2, y0 + y, x0 + 4, y0 + y + 1, "#6a5438")
                c.rect(x0 + 6, y0 + y, x0 + 8, y0 + y + 1, BLOOD_M)
            for cx, cy, col in ((3, 3, "#3070d8"), (12, 4, BLOOD), (12, 12, "#58903a")):
                c.disc(x0 + cx, y0 + cy, 2.3, GLASS)
                c.disc(x0 + cx, y0 + cy, 1.2, col)
                c.px(x0 + cx - 1, y0 + cy - 1, GLASS_L)
        elif k == "bottom":
            planks(c, r)
        else:
            c.rect(*r, WOOD)
            c.rect(x0, y0, x1, y0 + 1, WOOD_L)
            for x in (x0 + 1, x1 - 2):
                c.px(x, y0 + 1, GOLD)
    for k, r in faces(c, 0, 0, 2, 12, 2).items():  # stand rod
        c.tube(*r, IRON)
        for y in range(r[1] + 1, r[3], 4):
            c.rect(r[0], y, r[2], y + 1, GOLD)
    for k, r in faces(c, 48, 0, 7, 11, 0).items():  # hanging flask on an arm
        x0, y0 = r[0], r[1]
        c.rect(x0, y0, x0 + 7, y0 + 1, IRON_L)
        c.stamp(["..i..", "..g..", ".gwg.", ".g.g.", "gw..g", "grrrg", "gRrrg", "grrrg", ".ggg."], x0 + 1, y0 + 1,
                {"i": IRON, "g": GLASS, "w": GLASS_L, "r": BLOOD, "R": BLOOD_B})
    for k, r in faces(c, 0, 20, 4, 1, 4).items():
        c.plate(*r, GOLD)
        if k == "top":
            c.rect(r[0] + 1, r[1] + 1, r[0] + 3, r[1] + 3, BLOOD_B)


@tex("block/crystal_belljar", 128, 64)
def belljar(c):
    for u, v, w, h, d in ((0, 17, 4, 1, 4), (0, 23, 2, 1, 2), (0, 27, 8, 1, 8)):
        for k, r in faces(c, u, v, w, h, d).items():
            c.rect(*r, GOLD if k in ("top", "front", "left") else GOLD_D)
            if k == "top":
                c.frame(*r, GOLD_D)
                c.px(r[0], r[1], GOLD_L)
    for k, r in faces(c, 0, 0, 14, 2, 14).items():
        x0, y0, x1, y1 = r
        planks(c, r)
        c.frame(*r, WOOD_D)
        if k == "top":
            c.frame(x0 + 2, y0 + 2, x1 - 2, y1 - 2, GOLD_D)
            c.disc(x0 + 6.5, y0 + 6.5, 3.5, BLOOD_M, 2.4)
        elif k != "bottom":
            c.rect(x0, y0, x1, y0 + 1, WOOD_L)
            c.rect(x0 + 6, y0, x0 + 8, y1, GOLD)
    for u, v, w, h, d in ((0, 38, 10, 10, 1), (46, 38, 1, 10, 8), (23, 38, 10, 10, 1), (65, 38, 1, 10, 8)):
        for k, r in faces(c, u, v, w, h, d).items():
            x0, y0, x1, y1 = r
            if x1 - x0 < 3 or y1 - y0 < 3:
                c.rect(*r, GLASS)
                continue
            c.frame(*r, GLASS)
            c.rect(x0, y0, x1, y0 + 1, GLASS_L)
            c.line(x0 + 2, y0 + 4, x0 + 2, y0 + 2, GLASS_L)
            c.line(x0 + 2, y0 + 2, x0 + 3, y0 + 2, GLASS_L)
            c.px(x1 - 3, y1 - 3, GLASS)


@tex("block/alchemy_relay_all", 64, 64)
def relay(c):
    masonry(c, (0, 0, 64, 64), BASALT_D)
    c.frame(0, 0, 64, 64, GOLD_D, 3)
    c.frame(1, 1, 63, 63, GOLD)
    for x, y in ((9, 9), (54, 9), (9, 54), (54, 54)):
        c.line(x, y, 32, 32, GOLD_D, 2)
        gem(c, x, y, 5)
    c.disc(31.5, 31.5, 21, GOLD_D)
    c.disc(31.5, 31.5, 19, BASALT)
    for y in range(-17, 18):  # faceted central crystal
        half = (17 - abs(y)) * 12 // 17
        for x in range(-half, half + 1):
            col = (BLOOD_B if y < 0 else BLOOD) if x < -half // 3 else (BLOOD if y < 0 else BLOOD_M) if x <= half // 3 else (BLOOD_M if y < 0 else BLOOD_D)
            c.px(32 + x, 32 + y, col)
    c.line(32, 16, 28, 32, "#ff9080")
    c.line(28, 32, 32, 48, BLOOD_B)


@tex("block/simple_trans_circle", 64, 64)
def circle(c):
    m = 31.5

    def pt(a, r):
        return round(m + r * math.sin(a)), round(m - r * math.cos(a))

    c.disc(m, m, 31, GOLD, 29.6)
    c.disc(m, m, 29.6, GOLD_D, 29)
    c.disc(m, m, 23, BLOOD, 21.4)
    for start in (0, math.pi / 3):
        p = [pt(start + i * 2 * math.pi / 3, 21.5) for i in range(3)]
        for i in range(3):
            c.line(*p[i], *p[(i + 1) % 3], GOLD if start == 0 else BLOOD_B)
    for i in range(12):  # runes, mirrored left/right
        x, y = pt(i * math.pi / 6, 26)
        rows = ("#.#/.#./.#.", ".#./###/#.#", "###/.#./#.#", ".#./#.#/.#.")[min(i, 12 - i) % 4]
        c.stamp(rows, x - 1, y - 1, {"#": GOLD_L if i % 2 == 0 else BLOOD_B})
    c.disc(m, m, 8.5, GOLD, 7.2)
    for y in range(-5, 6):
        for x in range(64):
            d = abs(x - m) + abs(y - 0.5)
            if d <= 5:
                c.px(x, round(m - 0.5) + y, BLOOD_D if d > 4 else BLOOD_B if y < 0 else BLOOD)
    # force left/right symmetry
    for (x, y), v in list(c.p.items()):
        if x < 32:
            c.p[63 - x, y] = v


# ---------------------------------------------------------------- bound armour

def crystal(c, r):
    """Blood crystal plate: facets split by a glowing seam, gold trim top and bottom."""
    x0, y0, x1, y1 = r
    w, h = x1 - x0, y1 - y0
    for y in range(h):
        for x in range(w):
            k = x * h + y * w
            col = BLOOD if k < w * h * 0.7 else BLOOD_M if k < w * h * 1.4 else BLOOD_D
            c.px(x0 + x, y0 + y, col)
    for y in range(h):
        x = (w // 2 - 1) + (1 if (y // 2) % 2 else 0)
        c.px(x0 + x, y0 + y, BLOOD_B)
    c.rect(x0, y0, x1, y0 + 1, GOLD)
    c.rect(x0, y1 - 1, x1, y1, GOLD_D)


@tex("armor/bound_1", 64, 32)
def bound_1(c):
    for k, r in faces(c, 0, 0, 8, 8, 8).items():
        crystal(c, r)
        if k == "front":
            c.stamp(["GGGGGGGG", "rrrggrrr", "rrrGGrrr", "kkkrrkkk", "kYyrryYk", "rrrkkrrr", "rrkkkkrr", "drkkkkrd"], r[0], r[1],
                    {"G": GOLD, "g": GOLD_L, "r": BLOOD_M, "k": "#1a0608", "Y": "#ffd070", "y": BLOOD_B, "d": BLOOD_D})
        if k == "top":
            c.rect(r[0] + 3, r[1], r[0] + 5, r[3], GOLD)
            gem(c, r[0] + 3, r[1] + 3, 2)
    f = faces(c, 16, 16, 8, 12, 4)
    for k, r in f.items():
        crystal(c, r)
    x, y = f["front"][:2]
    c.line(x, y, x + 3, y + 4, GOLD)
    c.line(x + 7, y, x + 4, y + 4, GOLD)
    gem(c, x + 3, y + 5, 2)
    c.px(x + 4, y + 5, BLOOD_B)
    for yy in (8, 10):
        c.rect(x + 1, y + yy, x + 7, y + yy + 1, BLOOD_D)
    x, y = f["back"][:2]
    for yy in range(2, 11, 2):
        c.rect(x + 3, y + yy, x + 5, y + yy + 1, GOLD)
    for k, r in faces(c, 40, 16, 4, 12, 4).items():
        crystal(c, r)
        if k not in ("top", "bottom"):
            c.rect(r[0], r[1] + 3, r[2], r[1] + 4, GOLD)
            c.rect(r[0], r[1] + 8, r[2], r[1] + 9, GOLD_D)
            c.px(r[0] + 1, r[1] + 1, "#ffd0c0")
    for k, r in faces(c, 0, 16, 4, 12, 4).items():  # boots: lower rows only
        x0, y0, x1, y1 = r
        if k == "top":
            continue
        if k != "bottom":
            y0 = y1 - 4
        crystal(c, (x0, y0, x1, y1))
        if k == "front":
            c.rect(x0 + 1, y0 + 1, x0 + 3, y0 + 2, GOLD_L)


@tex("armor/bound_2", 64, 32)
def bound_2(c):
    for k, r in faces(c, 0, 16, 4, 12, 4).items():
        x0, y0, x1, y1 = r
        if k == "bottom":
            continue
        crystal(c, r)
        if k != "top":
            c.rect(x0, y0 + 5, x1, y0 + 6, GOLD)
            c.rect(x0, y0 + 6, x1, y0 + 7, GOLD_D)
            if k == "front":
                gem(c, x0 + 1, y0 + 5, 1, GOLD, GOLD_L, GOLD_D)
    for k, r in faces(c, 16, 16, 8, 12, 4).items():
        if k in ("top",):
            continue
        x0, y0, x1, y1 = r
        if k != "bottom":
            y0 = y1 - 4
        c.plate(x0, y0, x1, y1, BLOOD_D)
        c.rect(x0, y0, x1, y0 + 1, GOLD)
        if k == "front":
            gem(c, x0 + 3, y0 + 2, 2, GOLD, GOLD_L, GOLD_D)
            c.px(x0 + 3, y0 + 2, BLOOD_B)


# ---------------------------------------------------------------- omega suits
# Boxes from the models: "kind u v w h d" (model units; every PNG is 2x the model's texture size).

OMEGA = {
    "fire": "chest 0 33 9 13 5|limb 29 49 5 9 5|limb 0 70 5 10 5|shoulder 29 37 6 5 6|gauntlet 29 73 3 4 7|boot 0 99 5 3 8|trim 0 111 5 1 6|"
            "horn 0 119 1 2 7|belt 29 64 10 2 6|plate 29 33 5 2 1|jewel 24 89 2 2 1|face 24 85 8 2 1|face 24 93 5 3 1|face 24 98 5 4 1|"
            "horn 27 104 1 8 9|horn 16 54 1 3 4|horn 16 62 1 3 4|spacer 11 54 1 4 1|jewel 0 54 4 4 1|top 37 89 8 1 8|plate 0 86 5 3 1|plate 0 91 5 3 1|"
            "spacer 13 86 1 8 4|back 48 99 8 8 1",
    "wind": "chest 0 33 9 12 5|limb 0 51 5 9 5|limb 0 94 5 10 5|shoulder 0 66 5 5 6|boot 0 110 5 3 8|trim 27 110 5 2 6|plate 21 94 1 3 7|belt 0 85 10 2 6|"
            "plate 29 33 5 2 1|jewel 29 37 4 4 1|face 23 64 8 2 1|jewel 23 68 2 2 1|face 42 63 4 3 1|top 59 92 9 1 8|top 34 68 9 3 1|face 23 77 8 3 1|"
            "back 59 102 9 8 1|wing 42 77 1 3 11|wing 33 82 1 2 3|wing 38 92 1 5 9|wing 21 51 1 4 8|floater 0 78 1 3 3",
    "earth": "chest 0 33 9 13 5|limb 29 45 5 9 5|limb 0 70 5 10 5|shoulder 29 33 6 5 6|boot 44 61 5 3 8|trim 22 73 5 1 6|boot 45 73 1 3 7|belt 0 61 10 2 6|"
             "plate 0 52 5 2 1|plate 0 56 6 3 1|plate 0 86 5 3 1|plate 0 91 1 3 5|plate 13 86 3 2 1|plate 13 90 1 2 1|jewel 50 45 1 4 4|slab 13 110 1 7 4|"
             "face 0 100 5 4 1|face 0 106 8 2 1|face 0 110 5 3 1|jewel 19 106 2 2 1|back 22 94 8 8 1|back 33 61 4 6 1|top 22 84 8 1 8",
    "water": "chest 0 42 9 13 5|limb 0 87 5 9 5|limb 29 51 5 10 5|shoulder 21 82 6 5 6|boot 21 103 5 3 8|trim 21 94 5 2 6|plate 21 115 4 3 1|belt 29 42 10 2 6|"
             "plate 0 60 8 3 2|plate 0 66 3 3 1|jewel 0 71 3 5 1|tank 9 66 2 8 1|plate 0 78 8 2 1|plate 0 82 6 3 1|spacer 38 67 3 1 6|spacer 29 67 1 4 3|"
             "top 58 19 8 1 9|face 58 0 8 4 1|jewel 58 6 2 2 1|face 58 15 8 2 1|face 58 10 4 3 1|wing 77 0 1 3 9|back 98 0 8 4 1|wing 98 6 1 2 9|"
             "body 16 16 8 12 4|arm 40 16 4 12 4|leg 0 16 4 12 4",
}
# element -> (base, lit, dark, trim, accent)
PAL = {"fire": ("#3a2426", "#6a3428", "#1e1014", "#f08020", "#ffd050"),
       "wind": ("#c8e8f0", "#f4fcff", "#6c98a8", "#80c8c0", "#d0a040"),
       "earth": ("#7a5a30", "#a08050", "#46321c", "#58903a", "#80c050"),
       "water": ("#2458a8", "#3c84d8", "#142c60", "#80d8e0", "#f0e8d0")}


def fire_fill(c, x, y, w, h, p):
    base, lit, dark, trim, acc = p
    for j in range(h):
        for i in range(w):
            col = lit if j < h // 3 else base
            vein = (i + round(2.5 * math.sin(j * 0.7)) + (j // 6) * 3) % 11
            if vein == 0 and j > h // 4:
                col = acc if j > h * 3 // 4 else trim
            elif vein == 1 and j > h // 4:
                col = dark
            c.px(x + i, y + j, col)


def wind_fill(c, x, y, w, h, p):
    base, lit, dark, trim, acc = p
    for j in range(h):
        for i in range(w):
            t = (j + abs(i % 8 - 4) // 1) % 6  # overlapping feather scallops
            c.px(x + i, y + j, dark if t == 5 else lit if t in (0, 1) else base if t < 4 else trim)


def earth_fill(c, x, y, w, h, p):
    base, lit, dark, trim, acc = p
    for j in range(h):
        row = j // 7
        for i in range(w):
            sx = (i + row * 5 + (1 if j % 7 > 3 else 0)) % 11
            col = dark if j % 7 == 6 or sx == 10 else lit if j % 7 == 0 or sx == 0 else base
            if j < 2 + (1 if (i // 3) % 2 else 0) + (2 if i % 13 < 3 else 0):
                col = acc if j == 0 else trim
            c.px(x + i, y + j, col)


def water_fill(c, x, y, w, h, p):
    base, lit, dark, trim, acc = p
    for j in range(h):
        for i in range(w):
            t = (j + round(2 * math.sin(i * math.pi / 5))) % 8
            c.px(x + i, y + j, trim if t == 0 else lit if t < 3 else base if t < 6 else dark)


FILL = {"fire": fire_fill, "wind": wind_fill, "earth": earth_fill, "water": water_fill}


def ornament(c, elem, kind, face, r, p):
    base, lit, dark, trim, acc = p
    x0, y0, x1, y1 = r
    w, h = x1 - x0, y1 - y0
    cx, cy = (x0 + x1) // 2, (y0 + y1) // 2
    gold = trim if elem != "wind" else acc
    jewel = {"fire": ("#f08020", "#ffd050", "#a03008"), "wind": ("#80c8c0", "#f4fcff", "#3a7880"),
             "earth": ("#58903a", "#a8e070", "#2c5020"), "water": ("#3070d8", "#a0e8ff", "#102c70")}[elem]
    if kind == "jewel" and face in ("front", "back"):
        c.plate(*r, dark)
        gem(c, cx - 1, cy - 1, max(1, min(w, h) // 2 - 1), *jewel)
    elif kind == "horn":  # flame tongues rising along the blade
        for i in range(w):
            top = y1 - 1 - int(h * (0.35 + 0.5 * abs(math.sin(i * 0.8))))
            c.rect(x0 + i, max(y0, top), x0 + i + 1, y1, trim)
            c.rect(x0 + i, max(y0, (top + y1) // 2), x0 + i + 1, y1, acc)
    elif kind == "wing":  # long flight feathers (fins for water)
        for i in range(0, w, 3 if elem == "wind" else 4):
            c.line(x0 + i, y0, min(x1 - 1, x0 + i + h // 2), y1 - 1, dark if elem == "wind" else trim)
        c.rect(x0, y0, x1, y0 + 1, lit if elem == "wind" else acc)
        c.rect(x0, y1 - 1, x1, y1, dark)
    elif kind == "floater":
        c.frame(*r, gold)
    elif kind == "tank":
        c.tube(*r, "#3070d8")
        c.rect(x0, y0, x1, y0 + 2, IRON_L)
        c.rect(x0, y1 - 2, x1, y1, IRON)
    elif kind == "belt":
        c.plate(*r, dark)
        c.rect(x0, cy - 1, x1, cy + 1, gold)
        if face == "front":
            gem(c, cx, cy - 1, 2, *jewel)


def helm_face(c, elem, r, p):
    """Eye slit and crest on the big face plates."""
    base, lit, dark, trim, acc = p
    x0, y0, x1, y1 = r
    w, h = x1 - x0, y1 - y0
    cx = (x0 + x1) // 2
    eye = {"fire": "#ffe060", "wind": "#2090a0", "earth": "#b0f060", "water": "#c0ffff"}[elem]
    ey = y0 + max(1, h // 2 - 1)
    for side in (-1, 1):
        a, b = sorted((cx + side * 2, cx + side * max(3, w // 2 - 1)))
        c.rect(a, ey - 1, b, ey + 2, "#14080a" if elem != "wind" else dark)
        c.rect(a, ey, b, ey + 1, eye)
    c.line(cx, y0, cx, y1 - 1, acc if elem != "earth" else trim)


def chest_front(c, elem, r, p):
    base, lit, dark, trim, acc = p
    x0, y0, x1, y1 = r
    cx = (x0 + x1) // 2
    gold = acc if elem == "wind" else trim
    for side in (-1, 1):
        c.line(cx + side * ((x1 - x0) // 2 - 1), y0 + 1, cx, y0 + 10, gold, 2)
    c.disc(cx - 0.5, y0 + 11, 4, gold)
    c.disc(cx - 0.5, y0 + 11, 2.8, dark)
    if elem == "fire":
        c.stamp(["..a..", ".aa..", ".aba.", "abbba", ".aaa."], cx - 3, y0 + 9, {"a": "#f08020", "b": "#ffd050"})
    elif elem == "wind":
        c.stamp([".aaa.", "a...a", "..a.a", ".a..a", "..aa."], cx - 3, y0 + 9, {"a": "#f4fcff"})
    elif elem == "earth":
        c.stamp(["..a..", ".aba.", "abbba", ".aba.", "..a.."], cx - 3, y0 + 9, {"a": "#58903a", "b": "#a8e070"})
    else:
        c.stamp(["..a..", ".aaa.", "aabaa", "abaaa", ".aaa."], cx - 3, y0 + 9, {"a": "#3c84d8", "b": "#e0ffff"})


def omega(c, elem):
    p = PAL[elem]
    base, lit, dark, trim, acc = p
    for item in OMEGA[elem].split("|"):
        kind, *n = item.split()
        u, v, w, h, d = map(int, n)
        if not w:
            continue
        for face, r in faces(c, u, v, w, h, d).items():
            r = tuple(2 * q for q in r)
            x0, y0, x1, y1 = r
            FILL[elem](c, x0, y0, x1 - x0, y1 - y0, p)
            if x1 - x0 > 3 and y1 - y0 > 3:
                c.rect(x0, y0, x1, y0 + 1, lit)
                c.rect(x0, y0, x0 + 1, y1, lit)
                c.rect(x0, y1 - 1, x1, y1, dark)
                c.rect(x1 - 1, y0, x1, y1, dark)
            side = face not in ("top", "bottom")
            if kind in ("limb", "arm", "leg") and side:
                c.rect(x0, y1 - 4, x1, y1 - 2, acc if elem == "wind" else trim)
            if kind in ("shoulder", "boot", "top", "back", "plate", "slab") and x1 - x0 >= 6 and y1 - y0 >= 4:
                c.frame(x0 + 1, y0 + 1, x1 - 1, y1 - 1, acc if elem == "wind" else trim if kind != "plate" else dark)
            if kind in ("shoulder", "back") and face in ("front", "back", "top") and y1 - y0 >= 8:
                gem(c, (x0 + x1) // 2, (y0 + y1) // 2, 3, trim, acc, dark)
            if kind == "face" and face == "front" and x1 - x0 >= 8:
                helm_face(c, elem, r, p)
            if kind in ("chest", "body") and face == "front":
                chest_front(c, elem, r, p)
            ornament(c, elem, kind, face, r, p)


for _e, _w in (("fire", 256), ("wind", 256), ("earth", 512), ("water", 512)):
    tex(f"armor/omega_{_e}", _w, 256)(lambda c, e=_e: omega(c, e))
