"""Explosive blocks, 32x32 per face. The casing tells the tier (paper-wrapped sticks, steel drum, armoured crate,
containment cell); paint, label and hand-drawn sign tell which explosive it is."""
from emblems import BIG, KINDS
from lib import mix, shade, tex


def sign(c, kind, x, y, scale=1):
    _, casing, accent, ink = KINDS[kind]
    second = {"attractive": "#ffffff", "chemical": "#7cc83c", "ender": "#0a2420", "antimatter": accent, "red_matter": accent}
    light = {"incendiary": "#ffb02c", "thermobaric": "#ffe89c", "exothermic": "#fff0b0", "ender": accent, "rejuvenation": "#8cf0a8",
             "anti_gravitational": "#9c84e0", "condensed": casing, "shrapnel": casing}
    c.stamp(BIG[kind].strip().split("\n"), x, y, {"#": ink, "x": second.get(kind, accent), "o": light.get(kind, shade(accent, 1.4))}, scale)


# --- tier 1: a bundle of four sticks in a paper label ---------------------------------------------------------------
def side1(c, k):
    _, casing, accent, ink = KINDS[k]
    for i in range(4):
        c.tube(i * 8, 0, i * 8 + 8, 32, casing)
        c.rect(i * 8 + 1, 0, i * 8 + 7, 2, shade(casing, 0.6)); c.rect(i * 8 + 1, 30, i * 8 + 7, 32, shade(casing, 0.5))
    for y in (5, 25):  # twine
        c.rect(0, y, 32, y + 2, "#c8a870"); c.rect(0, y + 1, 32, y + 2, "#8a6c40")
        for x in range(1, 32, 4):
            c.px(x, y, "#8a6c40")
    c.rect(0, 9, 32, 23, accent); c.rect(0, 9, 32, 10, shade(accent, 1.4)); c.rect(0, 22, 32, 23, shade(accent, 0.65))
    c.rect(0, 11, 32, 12, casing) if k in ("anvil", "shrapnel") else None
    c.rect(2, 10, 3, 22, shade(accent, 0.8)); c.rect(29, 10, 30, 22, shade(accent, 0.8))
    sign(c, k, 10, 10)
    for x in (4, 25):
        c.rect(x, 14, x + 3, 15, ink); c.rect(x, 16, x + 3, 17, ink); c.rect(x, 18, x + 2, 19, ink)


def ends1(c, k, top):
    _, casing, accent, ink = KINDS[k]
    c.rect(0, 0, 32, 32, shade(casing, 0.35))
    for i in range(2):
        for j in range(2):
            x, y = 7.5 + i * 16, 7.5 + j * 16
            c.disc(x, y, 8, shade(casing, 0.6)); c.disc(x - 0.5, y - 0.5, 7, casing)
            c.disc(x, y, 5.6, shade(accent, 0.75)); c.disc(x - 0.3, y - 0.3, 4.6, accent)
            if top:
                c.disc(x, y, 1.6, ink)
                c.line(round(x), round(y), 15, 15, "#e8e0c8", 2)
            else:
                c.line(x - 2.5, y - 2.5, x + 2.5, y + 2.5, shade(accent, 0.6)); c.line(x + 2.5, y - 2.5, x - 2.5, y + 2.5, shade(accent, 0.6))
    if top:
        c.disc(15.5, 15.5, 3.6, "#26282e"); c.disc(15.5, 15.5, 2.4, casing); c.rect(15, 14, 17, 16, "#ffd060")
    else:
        c.rect(14, 0, 18, 32, "#c8a870"); c.rect(17, 0, 18, 32, "#8a6c40"); c.rect(0, 14, 32, 18, "#c8a870"); c.rect(0, 17, 32, 18, "#8a6c40")


# --- tier 2: a ribbed steel drum with a diamond placard ---------------------------------------------------------------
def side2(c, k):
    _, casing, accent, ink = KINDS[k]
    c.tube(0, 0, 32, 32, casing)
    for y in (0, 6, 25, 29):
        c.tube(0, y, 32, y + 3, mix(casing, "#8b929c", 0.55)); c.rect(0, y, 32, y + 1, shade(mix(casing, "#8b929c", 0.5), 1.35))
        c.rect(0, y + 2, 32, y + 3, shade(casing, 0.4))
    for dy in range(-11, 12):  # placard
        w = 11 - abs(dy)
        c.rect(15.5 - w, 16 + dy, 16.5 + w, 17 + dy, ink)
        if w > 1:
            c.rect(17 - w, 16 + dy, 15 + w, 17 + dy, accent)
    c.rect(9, 10, 23, 22, accent); c.frame(8, 9, 24, 23, ink)
    sign(c, k, 10, 10)


def ends2(c, k, top):
    _, casing, accent, ink = KINDS[k]
    c.rect(0, 0, 32, 32, "#26282e"); c.rivets(0, 0, 32, 32, "#5a606a", 1)
    c.disc(15.5, 15.5, 15.6, shade(casing, 0.55)); c.disc(15, 15, 14.6, shade(casing, 1.3)); c.disc(15.5, 15.5, 13.6, shade(casing, 0.7))
    c.disc(15.5, 15.5, 12.4, casing)
    if top:
        c.disc(15.5, 15.5, 10.5, accent, 9.2)
        sign(c, k, 10, 10) if k != "breaching" else c.stamp(BIG[k].strip().split("\n"), 10, 10, {"#": accent})
        for x, y in ((22, 4), (6, 23)):
            c.disc(x + 1, y + 1, 2.3, "#33363c"); c.rect(x, y, x + 2, y + 2, "#b9c0c8")
    else:
        for a in range(5, 27, 5):
            c.rect(a, 5 + abs(15 - a) // 3, a + 1, 27 - abs(15 - a) // 3, shade(casing, 0.75))
        c.disc(15.5, 15.5, 4.4, shade(casing, 0.5)); c.disc(15.5, 15.5, 3.2, accent)


# --- tier 3: an armoured crate with a round window --------------------------------------------------------------------
def side3(c, k):
    _, casing, accent, ink = KINDS[k]
    c.plate(0, 0, 32, 32, casing, 2)
    c.hazard(2, 2, 30, 5, accent, ink if k != "hypersonic" else "#2c3440", 3); c.hazard(2, 27, 30, 30, accent, ink, 3)
    steel = "#767e88"
    for x in (0, 26):
        for y in (0, 26):
            c.plate(x, y, x + 6, y + 6, steel); c.px(x + 2, y + 2, "#e0e4e8"); c.px(x + 3, y + 3, "#2c3038")
    c.disc(15.5, 15.5, 10.4, shade(casing, 0.4)); c.disc(15.5, 15.5, 9.6, steel); c.disc(15, 15, 8.8, shade(steel, 1.35)); c.disc(15.5, 15.5, 8.8, accent)
    for x, y in ((15, 5), (15, 25), (5, 15), (25, 15)):
        c.rect(x, y, x + 2, y + 2, "#33363c")
    sign(c, k, 10, 10)
    for y in (9, 13, 17, 21):  # pipes either side
        c.rect(2, y, 4, y + 2, shade(casing, 0.6)); c.rect(28, y, 30, y + 2, shade(casing, 0.6))


def ends3(c, k, top):
    _, casing, accent, ink = KINDS[k]
    c.plate(0, 0, 32, 32, casing, 2)
    steel = "#767e88"
    for x in (0, 26):
        for y in (0, 26):
            c.plate(x, y, x + 6, y + 6, steel); c.px(x + 2, y + 2, "#e0e4e8"); c.px(x + 3, y + 3, "#2c3038")
    if top:
        c.hazard(6, 2, 26, 5, accent, ink, 3); c.hazard(6, 27, 26, 30, accent, ink, 3)
        c.plate(6, 6, 26, 26, shade(casing, 0.8)); c.plate(8, 8, 24, 24, accent, 1, True)
        sign(c, k, 10, 10)
        for x, y in ((2, 14), (28, 14)):
            c.rect(x, y, x + 2, y + 5, "#26282e"); c.rect(x, y + 1, x + 2, y + 3, accent)
    else:
        for a in (8, 14, 20):
            c.plate(a, 5, a + 4, 27, shade(casing, 0.75))
        c.plate(5, 13, 27, 19, steel)
        for x in (8, 15, 22):
            c.rect(x, 15, x + 2, 17, "#33363c")


# --- tier 4: a containment cell; the matter glows inside ---------------------------------------------------------------
def cell(c, k, x0, y0, x1, y1):
    _, casing, accent, ink = KINDS[k]
    c.rect(x0, y0, x1, y1, "#0c0a12")
    cx, cy = (x0 + x1 - 1) / 2, (y0 + y1 - 1) / 2
    r = (x1 - x0) / 2
    for i, f in enumerate((0.25, 0.4)):
        c.disc(cx, cy, r - i * 2, shade(accent, f))
    c.disc(cx, cy, r - 3.4, "#140c1c" if k == "antimatter" else "#1c0408")


def side4(c, k):
    _, casing, accent, ink = KINDS[k]
    c.plate(0, 0, 32, 32, casing, 1)
    c.rect(3, 3, 29, 29, "#0c0a12"); cell(c, k, 5, 5, 27, 27); sign(c, k, 10, 10)
    metal = shade(casing, 1.35)
    if k == "antimatter":  # magnetic clamps top and bottom
        for y, h in ((2, 5), (25, 5)):
            c.plate(8, y, 24, y + h, metal)
            for x in (11, 15, 19):
                c.rect(x, y + 1, x + 2, y + h - 1, accent)
        for x in (1, 29):
            c.rect(x, 6, x + 2, 26, metal); c.rect(x, 12, x + 1, 20, accent)
    else:  # four claws gripping the core
        for a in range(7):
            for x, y in ((2 + a, 2 + a), (29 - a, 2 + a), (2 + a, 29 - a), (29 - a, 29 - a)):
                c.rect(x - 1, y - 1, x + 2, y + 2, metal if a < 6 else accent)
        for x, y in ((14, 0), (14, 29), (0, 14), (29, 14)):
            c.rect(x, y, x + 3, y + 3, accent)


def ends4(c, k, top):
    _, casing, accent, ink = KINDS[k]
    c.plate(0, 0, 32, 32, casing, 2); c.rivets(0, 0, 32, 32, "#8b929c", 3)
    metal = shade(casing, 1.35)
    if top:
        c.disc(15.5, 15.5, 12.4, metal); c.disc(15.5, 15.5, 11, "#0c0a12"); cell(c, k, 7, 7, 25, 25); sign(c, k, 10, 10)
        for x, y in ((14, 1), (14, 28), (1, 14), (28, 14)):
            c.rect(x, y, x + 4 if x == 14 else x + 3, y + 3 if x == 14 else y + 4, accent)
    else:
        c.plate(5, 5, 27, 27, shade(casing, 0.8), 1, True)
        for a in range(3):
            c.frame(8 + a * 3, 8 + a * 3, 24 - a * 3, 24 - a * 3, accent if a == 1 else metal)


SIDES, ENDS = {1: side1, 2: side2, 3: side3, 4: side4}, {1: ends1, 2: ends2, 3: ends3, 4: ends4}
for _k, (_tier, *_rest) in KINDS.items():
    if _k in BIG:
        tex(f"block/{_k}_explosives_side")(lambda c, k=_k, t=_tier: SIDES[t](c, k))
        tex(f"block/{_k}_explosives_top")(lambda c, k=_k, t=_tier: ENDS[t](c, k, True))
        tex(f"block/{_k}_explosives_bottom")(lambda c, k=_k, t=_tier: ENDS[t](c, k, False))
