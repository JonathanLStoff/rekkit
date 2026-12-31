"""Missile sheets (each box of the item's own 3D model painted as the part it is) and the 32x32 icons that carry an
explosive: missiles, grenades, minecarts. Paint and sign come from emblems.KINDS."""
import json
from pathlib import Path

from emblems import KINDS, SMALL
from lib import mix, shade, tex

MODELS = Path(__file__).resolve().parents[2] / "content/assets/rustbm/models/item"
STEEL, GUN, DARK = "#9aa2ac", "#4a4f58", "#26282e"
GLOW = {"antimatter": "#e070ff", "red_matter": "#ff2c38", "emp": "#6ce4ff", "ender": "#5ce0b0", "endothermic": "#c8f0ff"}


def badge(c, k, x, y, plate=None):
    """The 7x7 sign; plate=True puts it on an 11x11 bordered plaque whose corner is x, y."""
    _, casing, accent, ink = KINDS[k]
    if k in ("antimatter", "red_matter"):
        back, ink = "#160c1c", "#ffffff" if k == "antimatter" else accent
    else:
        back = accent
    if plate:
        c.rect(x, y, x + 11, y + 11, DARK); c.plate(x + 1, y + 1, x + 10, y + 10, back)
        x, y = x + 2, y + 2
    second = {"attractive": "#ffffff", "chemical": "#5cae2c", "antimatter": "#e070ff", "red_matter": "#ffd0c8"}
    light = {"incendiary": "#ff9c2c", "exothermic": "#fff0b0", "thermobaric": "#fff0b0", "rejuvenation": "#a8f0bc", "ender": "#d8fff0"}
    c.stamp(SMALL[k], x, y, {"#": ink, "x": second.get(k, ink), "o": light.get(k, casing)})


# ---- the 3D models' sheets ---------------------------------------------------------------------------------------------
def body(c, k, r, face):
    tier, casing, accent, ink = KINDS[k]
    x0, y0, x1, y1 = c.norm(*r)
    w, h = x1 - x0, y1 - y0
    if face in ("up", "down"):
        c.plate(x0, y0, x1, y1, GUN)
        return
    c.tube(x0, y0, x1, y1, casing)
    c.rect(x0, y0, x1, y0 + 1, shade(accent, 0.8)); c.rect(x0, y1 - 2, x1, y1, GUN)
    ring = lambda y, n, col: c.tube(x0, y, x1, min(y + n, y1), col)
    t = lambda f: y0 + round(h * f)
    if tier == 1:  # painted bands: one wide, two narrow
        ring(t(.14), max(3, h // 9), accent); ring(t(.30), 1, accent); ring(t(.62), 1, accent); ring(t(.66), 1, accent)
    elif tier == 2:  # riveted sections with a coloured spiral mark
        for f in (.2, .45, .7):
            ring(t(f), 1, shade(casing, 0.5))
            for x in range(x0 + 1, x1, 3):
                c.px(x, t(f) - 1, shade(casing, 1.5))
        for i in range(h // 5):
            for x in range(x0, x1):
                if (x - x0 + i) % 8 in (0, 1, 2) and i < 7:
                    c.px(x, t(.47) + i, accent)
        ring(t(.1), 2, accent)
    elif tier == 3:  # warning-striped waist, maintenance hatch, long seam
        n = max(4, h // 10)
        c.hazard(x0, t(.36), x1, t(.36) + n, accent, ink, 2 if w < 8 else 3)
        ring(t(.36) - 1, 1, STEEL); ring(t(.36) + n, 1, STEEL); ring(t(.08), 2, accent); ring(t(.82), 2, accent)
        if w >= 6:
            c.plate(x0 + 1, t(.58), x0 + 5, t(.58) + 5, shade(casing, 0.85)); c.px(x0 + 3, t(.58) + 2, accent)
    else:  # the glowing core shows through slits
        for f in (.15, .4, .65):
            a, b = t(f), t(f + .17)
            c.rect(x0 + w // 2 - 2, a, x0 + w // 2 + 2, b, "#0c0a12"); c.rect(x0 + w // 2 - 1, a + 1, x0 + w // 2 + 1, b - 1, accent)
            c.px(x0 + w // 2 - 1, a + 2, "#ffffff")
            ring(b + 1, 1, STEEL)
    if w >= 8 and h >= 24:
        y = t(.2)
        c.rect(x0, y - 1, x0 + w, y + 8, mix(casing, accent, .85) if tier < 4 else "#160c1c"); badge(c, k, x0 + (w - 7) // 2, y)


def engine(c, k, r, face):
    tier, casing, accent, ink = KINDS[k]
    x0, y0, x1, y1 = c.norm(*r)
    w, h = x1 - x0, y1 - y0
    cx, cy = (x0 + x1 - 1) / 2, (y0 + y1 - 1) / 2
    if face == "down":  # the exhaust bell
        c.rect(x0, y0, x1, y1, GUN); hot = GLOW.get(k, "#ff9020")
        c.disc(cx, cy, w / 2, DARK); c.disc(cx, cy, w / 3.2, shade(hot, .7)); c.disc(cx, cy, w / 5.5, shade(hot, 1.5))
        return
    if face == "up":
        c.plate(x0, y0, x1, y1, shade(casing, .7)); c.rivets(x0, y0, x1, y1, STEEL, 1) if w > 5 else None
        return
    c.tube(x0, y0, x1, y1, GUN if h < 5 else mix(casing, GUN, .45))
    if h >= 5:
        c.tube(x0, y0, x1, y0 + 1, accent); c.tube(x0, y1 - 2, x1, y1, DARK); c.rect(x0, y1 - 3, x1, y1 - 2, shade(STEEL, .8))
    if w >= 8 and h >= 12:
        badge(c, k, x0 + (w - 7) // 2, y0 + 2)


def nose(c, k, r, face):
    _, casing, accent, ink = KINDS[k]
    x0, y0, x1, y1 = c.norm(*r)
    if face == "up":
        c.plate(x0, y0, x1, y1, accent); c.disc((x0 + x1 - 1) / 2, (y0 + y1 - 1) / 2, max(1, (x1 - x0) / 5), GLOW.get(k, ink))
    elif face == "down":
        c.plate(x0, y0, x1, y1, GUN)
    else:
        c.tube(x0, y0, x1, y1, accent)
        if y1 - y0 >= 4:
            c.tube(x0, y1 - 1, x1, y1, STEEL)
        if x1 - x0 >= 4 and y1 - y0 >= 5:
            c.rect(x0 + 1, y0 + 2, x0 + 3, y0 + 3, GLOW.get(k, ink))


def fin(c, k, r, face):
    _, casing, accent, ink = KINDS[k]
    x0, y0, x1, y1 = c.norm(*r)
    w, h = x1 - x0, y1 - y0
    base = mix(casing, "#30333a", .35)
    c.rect(x0, y0, x1, y1, base)
    if w >= 5 and h >= 4:  # flat of the blade: lit edge, accent tip, root ribs
        c.rect(x0, y0, x1, y0 + 1, shade(accent, 1.1)); c.rect(x0, y1 - 1, x1, y1, shade(base, .5))
        c.rect(x0, y0, x0 + 1, y1, accent); c.rect(x1 - 1, y0, x1, y1, accent)
        if h >= 7:
            c.rect(x0 + 2, y0 + 3, x1 - 2, y0 + 4, shade(base, 1.3)); c.rect(x0 + 2, y1 - 3, x1 - 2, y1 - 2, shade(base, .7))
    elif w < 3 or h < 3:
        c.rect(x0, y0, x1, y1, shade(accent, .8))


def collar(c, k, r, face):
    x0, y0, x1, y1 = c.norm(*r)
    if face in ("up", "down"):
        c.plate(x0, y0, x1, y1, STEEL)
    else:
        c.tube(x0, y0, x1, y1, STEEL); c.rect(x0, y1 - 1, x1, y1, GUN)
        if y1 - y0 >= 4:
            c.tube(x0, (y0 + y1) // 2, x1, (y0 + y1) // 2 + 1, KINDS[k][2])


def role(e, main):
    d = [abs(a - b) for a, b in zip(e["from"], e["to"])]
    mid, thin = (e["from"][1] + e["to"][1]) / 2, min(d[0], d[2])
    if e is main:
        return body
    if thin < 2.0 and max(d) > 2 * thin:
        return fin
    if mid > 19:
        return nose
    return engine if mid < 0 else collar


def missile_sheet(c, k, model):
    es = json.loads((MODELS / f"{model}.json").read_text(encoding="utf-8"))["elements"]
    wide = [e for e in es if min(e["to"][0] - e["from"][0], e["to"][2] - e["from"][2]) > 2.4]
    main = max(wide, key=lambda e: e["to"][1] - e["from"][1])
    todo = [(role(e, main), f, tuple(u * 8 for u in v["uv"])) for e in es for f, v in e["faces"].items()]
    for part in (fin, collar, nose, engine, body):  # boxes that share pixels: the bigger part wins
        for fn, f, r in todo:
            if fn is part:
                fn(c, k, r, f)


# ---- icons -------------------------------------------------------------------------------------------------------------
def missile_icon(c, k):
    """Nose up-right. a runs along the axis from the exhaust, s across it."""
    tier, casing, accent, ink = KINDS[k]
    R = {1: 3.3, 2: 3.7, 3: 3.7, 4: 4.2}[tier]
    head = {"cluster": 5.0, "nuclear_cluster": 5.0, "nuclear": 4.8, "thermobaric": 5.0, "ender": 4.6, "antimatter": 5.0, "anvil": 4.4}.get(k, R)
    long_nose = k in ("hypersonic", "homing", "anti_ballistic", "breaching", "sonic", "exothermic")
    L = 36.0 if tier < 3 else 38.0
    tip = 13 if long_nose else 7 if head == R else 9
    for y in range(32):
        for x in range(32):
            a, s = (x + 31 - y) / 1.414 - 3.0, (x - 31 + y) / 1.414
            if a < 0 or a > L:
                continue
            h = head if a > L - 14 else R
            if a > L - tip:
                q = (L - a) / tip
                h *= q ** (.8 if long_nose else .5)
            lit = 1.3 if s < -h * .25 else 1.0 if s < h * .35 else .65
            if abs(s) <= h:
                col = casing
                if a > L - tip:
                    col = accent
                elif a < 3:
                    col = GUN
                elif tier == 1 and 13 < a < 17 or tier == 2 and int(a) in (9, 13, 17) or L - 16 < a < L - 14:
                    col = accent if tier != 2 or a > 15 else GUN
                elif tier == 3 and 15 < a < 20:
                    col = accent if int(a + s) % 4 < 2 else ink
                elif tier == 4 and abs(s) < 1.4 and 9 < a < 25:
                    col, lit = (accent, 1.25)
                c.px(x, y, shade(col, lit))
            else:
                tail = 9 if tier < 3 else 12
                reach = R + (tail - a) * .55 + 1.2 if a < tail else 0
                mid = R + 3.2 - abs(a - 20) if tier in (2, 3) and head == R else 0
                if abs(s) <= max(reach, mid):
                    c.px(x, y, shade(mix(casing, GUN, .3), 1.15 if s < 0 else .7) if abs(s) < max(reach, mid) - 1.2 else accent)
    if "cluster" in k:  # bomblets round the head
        for x, y in ((17, 5), (25, 13)):
            c.disc(x + .5, y + .5, 2.3, accent); c.disc(x, y, 1, shade(accent, 1.4)); c.disc(x + .5, y + .5, 2.4, GUN, 1.9)
    c.outline()
    badge(c, k, 21, 21, True)


def grenade_icon(c, k):
    _, casing, accent, ink = KINDS[k]
    if k in ("chemical", "incendiary"):  # canister
        c.tube(8, 9, 24, 30, casing); c.tube(9, 8, 23, 9, casing); c.tube(8, 11, 24, 12, STEEL); c.tube(8, 27, 24, 28, STEEL)
    elif k == "anvil":  # heavy block with feet
        c.plate(6, 10, 26, 29, casing, 2); c.rect(6, 29, 11, 31, shade(casing, .6)); c.rect(21, 29, 26, 31, shade(casing, .6))
    else:
        c.disc(15.5, 19.5, 11, shade(casing, .6)); c.disc(14.8, 18.8, 10, casing); c.disc(12.5, 15.5, 5.5, shade(casing, 1.25))
        if k == "shrapnel":  # cut into fragments
            for i in (10, 15, 20):
                for j in range(9, 31):
                    for p in ((i, j), (i - 5 + (j - 9), i + 4)):
                        if p in c.p:
                            c.px(*p, shade(casing, .45))
        elif k in ("repulsive", "attractive"):  # field poles left and right
            for x in (3, 25):
                c.plate(x, 15, x + 4, 24, accent); c.rect(x + 1, 18, x + 3, 21, ink)
        else:
            c.rect(5, 19, 27, 20, shade(casing, .5))
    c.rect(12, 5, 20, 9, GUN); c.plate(13, 3, 19, 6, STEEL)  # fuse head
    c.line(19, 3, 25, 8, STEEL, 2); c.line(25, 9, 26, 14, shade(STEEL, .7), 2)  # lever
    c.disc(9, 5, 3.2, "#e0c050", 1.9)  # pin
    c.outline()
    badge(c, k, 10, 14, True)


def cart_icon(c, k):
    tier, casing, accent, ink = KINDS[k]
    if tier == 1:  # sticks of it standing in the cart
        for i in range(4):
            c.tube(6 + i * 5, 4 + i % 2, 11 + i * 5, 15, casing); c.rect(7 + i * 5, 4 + i % 2, 10 + i * 5, 6 + i % 2, accent)
            c.line(8 + i * 5, 2 + i % 2, 9 + i * 5, 3 + i % 2, "#e8e0c8")
    else:  # a drum
        c.tube(7, 4, 25, 15, casing); c.tube(7, 4, 25, 6, mix(casing, STEEL, .6)); c.tube(7, 9, 25, 10, accent); c.rect(12, 2, 15, 4, STEEL)
    for y in range(13, 26):  # the tub narrows downwards
        d = (y - 13) // 4
        c.rect(2 + d, y, 30 - d, y + 1, "#6a717c"); c.rect(2 + d, y, 4 + d, y + 1, "#98a0aa"); c.rect(28 - d, y, 30 - d, y + 1, "#3c4048")
    c.rect(1, 13, 31, 15, "#a8b0ba"); c.rect(1, 15, 31, 16, "#3c4048"); c.rect(5, 24, 27, 26, "#3c4048")
    for x in (9, 22):
        c.disc(x + .5, 27.5, 3.1, DARK); c.disc(x + .5, 27.5, 1.6, STEEL)
    c.outline()
    badge(c, k, 10, 14, True)


ITEM = {k: f"{k}_missile" for k in KINDS}
ENTITY = {"condensed": "conventional", "exothermic": "conflagration", "anti_gravitational": "anti_gravity"}
for _k in KINDS:
    _m = ITEM[_k]
    tex(f"item/{_m}")(lambda c, k=_k: missile_icon(c, k))
    tex(f"item/{_m}_model", 128)(lambda c, k=_k, m=_m: missile_sheet(c, k, m))
    if _k not in ("thermobaric", "nuclear_cluster"):
        tex(f"entity/missile_{ENTITY.get(_k, _k)}", 128)(lambda c, k=_k, m=_m: missile_sheet(c, k, m))
tex("entity/missile_ion", 128)(lambda c: missile_sheet(c, "thermobaric", "thermobaric_missile"))
for _k in "anvil attractive chemical condensed incendiary repulsive shrapnel".split():
    tex(f"item/{_k}_grenade")(lambda c, k=_k: grenade_icon(c, k))
for _k in "anvil attractive breaching chemical condensed contagious fragmentation incendiary rejuvenation repulsive shrapnel sonic thermobaric".split():
    tex(f"item/{_k}_minecart")(lambda c, k=_k: cart_icon(c, k))
