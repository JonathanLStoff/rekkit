"""Monster and elemental skins (Box UV). Box tables: hooks/src/glue/demon_render.rs; the rest: the tables below."""
from lib import tex, shade

B = lambda c, u, v, w, h, d: c.box(u, v, w, h, d)
LIGHT = {"top": 1.22, "front": 1.0, "right": 0.9, "left": 0.8, "back": 0.74, "bottom": 0.6}


def skin(c, r, col, f=1.0):
    """One face: flat fill, lit top/left edge, dark bottom/right edge."""
    x0, y0, x1, y1 = r
    base = shade(col, f)
    c.rect(*r, base)
    if x1 - x0 > 2 and y1 - y0 > 2:
        c.rect(x0, y0, x1, y0 + 1, shade(base, 1.18)); c.rect(x0, y0, x0 + 1, y1, shade(base, 1.1))
        c.rect(x0, y1 - 1, x1, y1, shade(base, 0.66)); c.rect(x1 - 1, y0 + 1, x1, y1, shade(base, 0.78))


def box(c, spec, col, deco=None):
    for face, r in B(c, *spec).items():
        skin(c, r, col, LIGHT[face])
        if deco:
            deco(c, face, r)


def clip(c, r, pts, col):
    x0, y0, x1, y1 = r
    for x, y in pts:
        if 0 <= x < x1 - x0 and 0 <= y < y1 - y0:
            c.px(x0 + x, y0 + y, col)


# ---- element motifs: each draws on any face, clipped to it ----
def magma(c, face, r):
    w, h = r[2] - r[0], r[3] - r[1]
    for k in range(0, w, 5):
        pts = [(k + 1 + (0, 1, 1, 0, -1, 0)[y % 6], y) for y in range(1 + k % 3, h - 1)]
        clip(c, r, pts, "#f08020")
        clip(c, r, pts[1::4], "#f8d860")
        clip(c, r, [(x + 1, y) for x, y in pts[2::3]], "#8a2408")


def icicles(c, face, r):
    w, h = r[2] - r[0], r[3] - r[1]
    for k in range(1, w, 3):
        n = 2 + (k % 5 > 2) + (h > 8)
        ys = range(n) if face != "bottom" else range(0)
        clip(c, r, [(k, y) for y in ys], "#d8f4ff")
        clip(c, r, [(k + 1, y) for y in range(n - 1)], "#70b8e0")
    clip(c, r, [(x, h - 2) for x in range(2, w - 1, 4)], "#ffffff")


def rocks(c, face, r):
    w, h = r[2] - r[0], r[3] - r[1]
    for y in range(3, h - 1, 4):
        clip(c, r, [(x, y) for x in range(w)], "#3c2c1c")
        clip(c, r, [((y * 2 + k) % max(w, 1), y - d) for k in (1, 7, 13) for d in (1, 2) if k < w], "#3c2c1c")
    clip(c, r, [(x, 0) for x in range(w)] + [(x, 1) for x in range(w) if x % 5 < 3], "#58903a")
    clip(c, r, [(x, 0) for x in range(1, w, 4)], "#88c058")


def swirls(c, face, r):
    w, h = r[2] - r[0], r[3] - r[1]
    curl = [(0, 2), (0, 1), (1, 0), (2, 0), (3, 1), (3, 2), (2, 3), (1, 2)]
    for j, y in enumerate(range(2, h - 3, 7)):
        for x in range(j % 2 * 4, w - 3, 9):
            clip(c, r, [(x + a, y + b) for a, b in curl], "#e8fcff")
    clip(c, r, [(x, h - 2 - (x % 8 > 3)) for x in range(w)], "#3c8c88")


def scales(c, face, r):
    w, h = r[2] - r[0], r[3] - r[1]
    for y in range(2, h - 1, 3):
        clip(c, r, [(x, y) for x in range(1, w - 1) if (x + y // 3 * 2) % 4 < 2], "#5a1016")


# ---- grunts ----
GRUNT_BOXES = {"head": (0, 0, 8, 8, 8), "chest": (16, 16, 10, 7, 7), "hips": (16, 33, 8, 5, 4),
               "arm": (50, 16, 4, 12, 4), "leg": (0, 16, 4, 12, 4), "plate": (16, 43, 4, 3, 1)}
ARMOUR = {"helm": (67, 0, 9, 9, 9), "claw": (67, 23, 2, 6, 5), "pad": (67, 35, 5, 4, 5), "bar": (67, 20, 14, 1, 1)}
# skin, motif, horn, belly, eye, metal, trim
KINDS = {"": ("#9c2420", scales, "#d8c49a", "#d08050", "#f8e040", "#4a4650", "#d0a040"),
         "_fire": ("#4a2420", magma, "#f08020", "#8a3010", "#fff080", "#2c2a30", "#f08020"),
         "_ice": ("#5890b8", icicles, "#e8fcff", "#a0d8f0", "#ffffff", "#8898b0", "#d8f4ff"),
         "_earth": ("#7a5a30", rocks, "#a8a090", "#9a8460", "#a0f060", "#5c5664", "#58903a"),
         "_wind": ("#78b8b0", swirls, "#f4fcff", "#c8e8f0", "#203860", "#a8acb4", "#f4dc80")}


def horned_face(c, r, kind, horn, eye):
    x, y = r[0], r[1]
    c.stamp(["h......h", "hh....hh", ".h.dd.h.", "ddd..ddd", ".ee..ee.", "...nn...", "mwmmmmwm", ".mwmmwm."],
            x, y, {"h": horn, "d": "#24080c", "e": eye, "n": "#300c10", "m": "#1c0408", "w": "#f4ecd8"})
    if kind == "_ice":
        c.stamp("i.i..i.i", x, y + 7, {"i": "#e8fcff"})
    if kind == "_wind":
        c.stamp("f.f..f.f/.f....f.", x, y, {"f": "#f4fcff"})


def grunt(c, kind, guard):
    col, motif, horn, belly, eye, metal, trim = KINDS[kind]
    for name, spec in GRUNT_BOXES.items():
        box(c, spec, belly if name == "plate" else col, motif if name != "plate" else None)
    for name in ("chest", "hips"):
        x0, y0, x1, y1 = B(c, *GRUNT_BOXES[name])["front"]
        for y in range(y0 + 1, y1 - 1, 2):
            c.rect(x0 + 2, y, x1 - 2, y + 1, shade(belly, 1.15)); c.rect(x0 + 2, y + 1, x1 - 2, y + 2, shade(belly, 0.7))
            c.rect((x0 + x1) // 2, y, (x0 + x1) // 2 + 1, y + 2, shade(belly, 0.55))
    for name in ("arm", "leg"):  # claws and hooves
        for face, r in B(c, *GRUNT_BOXES[name]).items():
            if face not in ("top", "bottom"):
                c.rect(r[0], r[3] - 2, r[2], r[3], "#2a1414" if name == "leg" else shade(horn, 0.6))
                if name == "arm":
                    c.px(r[0] + 1, r[3] - 1, horn); c.px(r[0] + 3, r[3] - 1, horn)
    top = B(c, *GRUNT_BOXES["head"])["top"]
    for dx in (1, 6):
        c.rect(top[0] + dx, top[1] + 3, top[0] + dx + 1, top[1] + 7, horn)
    horned_face(c, B(c, *GRUNT_BOXES["head"])["front"], kind, horn, eye)
    if not guard:
        return
    for name, spec in ARMOUR.items():
        for face, r in B(c, *spec).items():
            c.plate(*r, shade(metal, LIGHT[face]))
            if name in ("helm", "pad") and face not in ("top", "bottom"):
                c.rect(r[0], r[3] - 1, r[2], r[3], trim)
            if name == "pad" and face == "top":
                c.rect(r[0] + 2, r[1] + 2, r[0] + 3, r[1] + 3, horn)
            if name == "claw":  # the weapon: blades
                for x in range(r[0], r[2], 2):
                    c.rect(x, r[1] + (r[3] - r[1]) // 2, x + 1, r[3], horn)
            if name == "bar":
                c.rect(r[0], r[1], r[2], r[3], trim)
    f = B(c, *ARMOUR["helm"])["front"]
    x, y = f[0], f[1]
    c.rect(x + 1, y + 4, x + 8, y + 6, "#14080c")
    c.stamp("ee...ee", x + 1, y + 4, {"e": eye})
    c.rect(x + 4, y + 2, x + 5, y + 8, trim)
    c.stamp("t.....t/tt...tt/.t...t.", x + 1, y, {"t": trim})
    for i in (2, 3, 5, 6):
        c.rect(x + i, y + 7, x + i + 1, y + 8, "#14080c")
    t = B(c, *ARMOUR["helm"])["top"]
    c.rect(t[0] + 4, t[1], t[0] + 5, t[3], trim)


for _k in KINDS:
    tex("entity/minor_demon_grunt" + _k, 128, 64)(lambda c, k=_k: grunt(c, k, False))
    tex("entity/minor_demon_grunt_guardian" + _k, 128, 64)(lambda c, k=_k: grunt(c, k, True))


# ---- elementals: core cube 8 at (0,0), core 6 at (33,0) ----
def elemental(c, col, motif, face_rows, colours):
    for spec in ((0, 0, 8, 8, 8), (33, 0, 6, 6, 6)):
        box(c, spec, col, motif)
    r = c.box(0, 0, 8, 8, 8)["front"]
    skin(c, r, col, 1.05)
    c.stamp(face_rows, r[0], r[1], colours)
    r = c.box(33, 0, 6, 6, 6)["front"]
    skin(c, r, col, 1.2)
    c.stamp(["......", "ee..ee", "ee..ee", "......", ".mmmm.", "......"], r[0], r[1], colours)


def water(c, face, r):
    w, h = r[2] - r[0], r[3] - r[1]
    for y in range(1, h - 1, 3):
        clip(c, r, [(x, y + ((x + y) % 4 > 1)) for x in range(w)], "#70b0f8")
    clip(c, r, [(2, 2), (2, 3), (w - 3, h - 3)], "#e0f4ff")


def shadow(c, face, r):
    w, h = r[2] - r[0], r[3] - r[1]
    for x in range(1, w, 3):
        clip(c, r, [(x + (y % 4 == 2), y) for y in range(x % 4, h - 1)], "#181024")
        clip(c, r, [(x, x % 4)], "#8a60c0")


def halo(c, face, r):
    w, h = r[2] - r[0], r[3] - r[1]
    mx, my = w // 2, h // 2
    clip(c, r, [(mx, y) for y in range(h)] + [(x, my) for x in range(w)], "#d0a040")
    clip(c, r, [(x, y) for x in (1, w - 2) for y in (1, h - 2)], "#ffffff")


tex("entity/air_elemental", 64, 32)(lambda c: elemental(c, "#80c8c0", swirls,
    ["........", "........", "ee....ee", ".ee..ee.", "........", "..mmmm..", "..m..m..", "..mmmm.."], {"e": "#ffffff", "m": "#205060"}))
tex("entity/water_elemental", 64, 32)(lambda c: elemental(c, "#3070d8", water,
    ["........", "........", ".ee..ee.", ".ep..pe.", "........", "...mm...", "..m..m..", "...mm..."], {"e": "#e0f4ff", "p": "#081850", "m": "#081850"}))
tex("entity/earth_elemental", 64, 32)(lambda c: elemental(c, "#7a5a30", rocks,
    ["........", "kkk..kkk", ".ee..ee.", "........", "...kk...", ".mmmmmm.", ".mtmtmm.", "........"], {"e": "#a0f060", "k": "#2c1c10", "m": "#1c1008", "t": "#a8a090"}))
tex("entity/fire_elemental", 64, 32)(lambda c: elemental(c, "#b83810", magma,
    ["........", "e......e", "eee..eee", ".ee..ee.", "........", "m.mmmm.m", "mmymmymm", ".mmmmmm."], {"e": "#fff080", "m": "#380800", "y": "#f8d860"}))
tex("entity/shade_elemental", 64, 32)(lambda c: elemental(c, "#30204a", shadow,
    ["........", "........", "ee....ee", "eee..eee", "........", "........", ".m.mm.m.", "..m..m.."], {"e": "#c890ff", "m": "#08040c"}))
tex("entity/holy_elemental", 64, 32)(lambda c: elemental(c, "#f8e0a0", halo,
    ["...yy...", "........", ".kk..kk.", "k..kk..k", "........", ".m....m.", "..mmmm..", "........"], {"y": "#ffffff", "k": "#8a6420", "m": "#8a6420", "e": "#8a6420"}))


# ---- the other demons: boxes as the Java models build them ----
# part: (name, texture u v, size w h d, origin x y z, pivot x y z); "l"/"r" twins share a texture.
def pair(name, uv, size, origin, pivot):
    """A right-side part and its left twin, from the left one's numbers."""
    (x, y, z), (px, py, pz), w = origin, pivot, size[0]
    return [(name, uv, size, origin, pivot), (name, uv, size, (-x - w, y, z), (-px, py, pz))]


MODELS = {
    "boulder_fist": [("body", (0, 40), (10, 18, 6), (-5, -2, -3), (0, 6, -6)),
        *pair("arm", (48, 33), (4, 14, 4), (0, -2, -2), (5, 6, -6)), *pair("fist", (33, 52), (6, 6, 6), (-1, 12, -3), (5, 6, -6)),
        *pair("thigh", (0, 25), (4, 6, 2), (0, -1, -1), (5, 11, 7)), *pair("shin", (1, 25), (4, 2, 12), (0, 5, -1), (5, 11, 7)),
        *pair("foot", (22, 25), (4, 2, 5), (0, 11, -1), (5, 11, 7)), ("head", (0, 0), (6, 6, 6), (-3, -5, -5), (0, 5, -7))],
    "ice_demon": [("tail", (0, 12), (1, 10, 1), (-.5, 0, -.5), (0, 8, 1.5)), ("body", (40, 15), (8, 13, 4), (-4, 0, -2), (0, -3, 0)),
        *pair("leg", (16, 46), (4, 14, 4), (-2, 0, -2), (2, 10, 0)), *pair("arm", (0, 48), (4, 12, 4), (0, -2, -2), (4, -1, 0)),
        *pair("wrist", (32, 57), (5, 2, 5), (0, 6, -2.5), (4, -1, 0)), *pair("spike", (0, 0), (1, 6, 1), (4.9, 0, -.5), (4, -1, 0)),
        *pair("horn", (0, 0), (1, 1, 10), (3, -7, 2), (0, -3, 0)), ("head", (40, 0), (6, 8, 6), (-3, -8, -3), (0, -3, 0))],
    "lower_guardian": [("body", (0, 0), (16, 14, 8), (-8, -7, -4), (0, -3, 0)), ("torso", (0, 25), (8, 4, 6), (-4, 0, -3), (0, 4, 0)),
        *pair("arm", (17, 42), (4, 18, 4), (0, -2, -2), (8, -8, 0)), *pair("leg", (0, 42), (4, 17, 4), (0, -2, -2), (4, 6, 0)),
        *pair("foot", (34, 42), (4, 3, 8), (0, 15, -6), (4, 6, 0)), ("head", (29, 25), (8, 8, 8), (-4, -8, -4), (0, -10, 0)),
        *pair("horn", (0, 0), (1, 6, 1), (4, -11, 0), (0, -10, 0)), *pair("horn", (0, 0), (1, 1, 1), (4, -7, -1), (0, -10, 0)),
        *pair("horn", (0, 0), (1, 1, 1), (4, -6, 1), (0, -10, 0))],
    "shade": [("body", (0, 45), (12, 12, 6), (-6, 0, -3), (0, -4, 0)), ("tail", (37, 43), (4, 6, 4), (-2, 1, -2), (0, 8, 0)),
        ("tail", (37, 54), (3, 6, 3), (-1.5, 6, -3), (0, 8, 0)), *pair("arm", (0, 0), (4, 20, 4), (0, -4, -2), (6, -2, 0)),
        ("head", (17, 0), (8, 8, 8), (-4, -8, -4), (0, -4, -1))],
    "winged_fire_demon": [*pair("wing", (0, 0), (16, 12, 0), (0, -2, 0), (0, -11, 3)), ("body", (0, 44), (10, 14, 6), (-5, -14, -3), (0, 1, 0)),
        *pair("leg", (48, 16), (4, 16, 4), (1, 3, -2), (2, 5, 0)), *pair("plate", (40, 36), (6, 6, 6), (0, -3, -3), (2, 5, 0)),
        ("loin", (48, 0), (4, 6, 4), (-2, 0, -2), (0, 1, 0)), *pair("arm", (32, 0), (4, 12, 4), (3, 2, -2), (5, -10, 0)),
        *pair("shoulder", (0, 29), (8, 7, 8), (0, -5, -4), (5, -10, 0)), *pair("horn", (0, 12), (1, 5, 1), (4, -9, -1), (0, -14, -1)),
        *pair("horn", (4, 12), (1, 5, 1), (4, -10, 0), (0, -14, -1)), ("head", (32, 48), (8, 8, 8), (-4, -7, -4), (0, -14, -1))],
    "fallen_angel": [*pair("wing", (33, 8), (10, 7, 0), (0, 0, 0), (0, 1, 2)), ("body", (16, 16), (8, 12, 4), (-4, 0, -2), (0, 0, 0)),
        *pair("arm", (40, 16), (4, 12, 4), (-1, -2, -2), (5, 2, 0)), *pair("leg", (0, 16), (4, 12, 4), (-2, 0, -2), (2, 12, 0)),
        ("head", (0, 0), (8, 8, 8), (-4, -8, -4), (0, 0, 0))],
    "small_earth_golem": [*pair("leg", (13, 0), (2, 5, 2), (-1, 0, -1), (1, 19, 0)), ("body", (0, 7), (4, 5, 2), (-2, 0, -1), (0, 14, 0)),
        *pair("arm", (13, 7), (2, 5, 2), (0, -1, -1), (2, 15, 0)), ("back", (22, 8), (3, 1, 1), (-1.5, 1.5, 1), (0, 14, 0)),
        ("chest", (22, 0), (2, 3, 1), (-1, .5, -2), (0, 14, 0)), *pair("pebble", (22, 5), (1, 1, 1), (1, 1.5, -2), (0, 14, 0)),
        ("head", (0, 0), (3, 3, 3), (-1.5, -3, -2), (0, 14, 0))],
    "bile_demon": [("belly", (0, 31), (16, 15, 18), (-8, -1, -10), (0, 10, 0)), ("chest", (70, 46), (14, 4, 14), (-7, -4, -6), (0, 10, 0)),
        *pair("spacer", (80, 1), (1, 4, 4), (0, -2, -2), (7, 8, 3)), *pair("arm", (62, 1), (4, 18, 4), (1, -2, -2), (7, 8, 3)),
        *pair("horn", (93, 1), (16, 1, 1), (4, -7, 0), (0, 6, 3)), *pair("chain", (95, 5), (1, 6, 1), (17, -6, 0), (0, 6, 3)),
        *pair("ball", (107, 4), (5, 5, 5), (15, 0, -2), (0, 6, 3)), ("head", (0, 0), (8, 8, 8), (-4, -8, -4), (0, 6, 3)),
        ("nose", (0, 0), (2, 1, 1), (-1, -4, -5), (0, 6, 3))],
}


def model(c, name, colours):
    """Every face of every box in its part's colour; returns part -> faces for the detail painting."""
    out = {}
    for part, uv, size, _, _ in MODELS[name]:
        f = {k: r for k, r in c.box(*uv, *size).items() if r[0] != r[2] and r[1] != r[3]}
        for k, r in f.items():
            skin(c, r, colours[part], LIGHT[k])
        out[part] = f
    return out


def sides(f):
    return [f[k] for k in ("right", "front", "left", "back") if k in f]


def band(c, f, y0, y1, col):
    """A ring round a box, y0..y1 from its top (negative: from its bottom)."""
    for r in sides(f):
        a = r[1] + y0 if y0 >= 0 else r[3] + y0
        c.rect(r[0], a, r[2], a + y1 - y0, col)


def crack(c, r, x, col, core):
    """One zigzag fissure down a face."""
    for i, y in enumerate(range(r[1] + 1, r[3] - 1)):
        dx = x + (0, 0, 1, 1, 0, -1, -1)[i % 7]
        c.px(r[0] + dx, y, core if i % 4 == 2 else col)


def on(c, r, rows, colours, x=0, y=0):
    c.stamp(rows, r[0] + x, r[1] + y, colours)


def boulder(c):
    m = model(c, "boulder_fist", {"body": "#6c6660", "arm": "#5c5650", "fist": "#7c766e", "thigh": "#5c5650", "shin": "#514c48",
                                  "foot": "#6c6660", "head": "#7c766e"})
    k = {"k": "#24201c", "o": "#f8a030", "y": "#fff080", "h": "#a8a298", "g": "#58903a"}
    on(c, m["body"]["front"], ["..........", ".hhh..hhh.", "hkkkhhkkkh", "k...kk...k", "....ok....", "...koyk...", "..kooyok..", "...koyk...",
                               "....ok....", "....k.....", ".kkk.kkkk.", ".hhhk.hhh.", ".....k....", ".kkkk.kkk.", ".hhh..hhh.", "....k....."], k)
    on(c, m["body"]["top"], ["..........", ".gg....g..", ".ggg..ggg.", "..g....g.."], k)
    for r in sides(m["arm"]):
        crack(c, r, 1, "#24201c", "#f8a030")
    band(c, m["arm"], 6, 7, "#24201c")
    band(c, m["fist"], 2, 3, "#34302c")
    for x in (1, 3):
        on(c, m["fist"]["front"], ["k", "k", "k"], k, x + x // 3, 3)
    on(c, m["foot"]["top"], ["gg..", "g..."], k)
    on(c, m["head"]["front"], ["hhhhhh", "kkkkkk", "oy..yo", "..hh..", "kkkkkk", "khkkhk"], k)


def ice(c):
    m = model(c, "ice_demon", {"body": "#4878a8", "head": "#5890b8", "horn": "#d8f4ff", "arm": "#5890b8", "wrist": "#284870",
                               "spike": "#c0e8f8", "leg": "#4878a8", "tail": "#284870"})
    k = {"w": "#ffffff", "i": "#a0d8f0", "d": "#102848", "m": "#70b8e0"}
    on(c, m["body"]["front"], ["iiiddiii", "mmmwwmmm", "..wiim..", ".wwiimm.", "..wiim..", "...im...", "iii..iii", "dddiiddd",
                               ".ii..ii.", ".dd..dd.", "..i..i..", "mmmmmmmm", "d.m.m..d"], k)
    on(c, m["head"]["front"], ["iwiiwi", "i.ii.i", "dd..dd", "ww..ww", "..ii..", "dddddd", "dwddwd", ".dddd."], k)
    for part in ("arm", "leg"):
        for r in sides(m[part]):
            on(c, r, ["w", "w", "i", "i", "m"], k, 1, 1)
    band(c, m["wrist"], 0, 1, "#d8f4ff")
    band(c, m["leg"], -4, -3, "#d8f4ff")
    band(c, m["leg"], -3, -1, "#284870")
    for r in sides(m["spike"]):
        c.rect(r[0], r[3] - 2, r[2], r[3], "#ffffff")


def guardian(c):
    m = model(c, "lower_guardian", {"body": "#5c5664", "torso": "#423e48", "head": "#6a6e78", "arm": "#5c5664", "leg": "#4c4854",
                                    "foot": "#423e48", "horn": "#d0a040"})
    k = {"g": "#d0a040", "l": "#f4dc80", "r": "#c42a2e", "w": "#e8403c", "k": "#18161c", "s": "#8c8694"}
    f = m["body"]["front"]
    on(c, f, ["gggggggggggggggg", "gssssssggssssssg", "g......gg......g", ".......gg.......", ".....gggggg.....", "....ggrrrrgg....", "....grrwwrrg....",
              "....grwwwwrg....", "....ggrwwrgg....", ".....ggrrgg.....", ".kkkk..gg..kkkk.", ".......gg.......", "kkkkkkkggkkkkkkk", "gggggggggggggggg"], k)
    band(c, m["torso"], 0, 2, "#d0a040")
    on(c, m["torso"]["front"], ["...ll...", "..lrrl..", "...rr...", "...rr..."], k)
    on(c, m["head"]["front"], ["gggllggg", "...gg...", "kkkkkkkk", "kww..wwk", "...gg...", ".k.gg.k.", ".k.kk.k.", "gk.kk.kg"], k)
    band(c, m["arm"], 0, 4, "#8c8694"); band(c, m["arm"], 4, 5, "#d0a040")
    band(c, m["arm"], -6, -5, "#d0a040"); band(c, m["arm"], -5, -1, "#8c8694")
    band(c, m["leg"], 7, 9, "#8c8694"); band(c, m["leg"], 9, 10, "#d0a040"); band(c, m["leg"], -3, -1, "#d0a040")
    on(c, m["foot"]["front"], ["....", "s..s", "k..k"], k)


def ghost(c):
    m = model(c, "shade", {"body": "#30204a", "head": "#382858", "arm": "#2a1c40", "tail": "#241838"})
    k = {"k": "#08040c", "e": "#d0a0ff", "v": "#6a3aa8", "w": "#f0e0ff", "p": "#b0a0c0", "h": "#4c3870"}
    for part in ("body", "arm", "tail"):  # robe folds
        for r in sides(m[part]):
            for x in range(r[0] + 1, r[2] - 1, 4):
                c.rect(x, r[1] + 2 + x % 3, x + 1, r[3] - 1, "#160e24"); c.rect(x + 1, r[1] + 3 + x % 3, x + 2, r[3] - 1, "#4c3870")
    on(c, m["body"]["front"], ["hh.kkkkkk.hh", ".hhkkkkkkhh.", "...kppppk...", "..kkkppkkk..", "..kppvvppk..", "..kkvewevk..",
                               "..kppvvppk..", "..kkkppkkk..", "...kppppk...", "....kkkk....", ".....kk.....", "............"], k)
    on(c, m["head"]["front"], ["hhhhhhhh", "hkkkkkkh", "kkkkkkkk", "keekkeek", "kkekkekk", "kkkkkkkk", "kkpkpkkk", "hkkkkkkh"], k)
    for r in sides(m["arm"]):
        on(c, r, ["pppp", "p.pp", "p..p", "k..k"], k, 0, r[3] - r[1] - 4)


def winged(c):
    m = model(c, "winged_fire_demon", {"body": "#8c1a20", "head": "#a42820", "arm": "#8c1a20", "leg": "#7a161c", "plate": "#4a4650",
                                       "shoulder": "#423e48", "loin": "#3c2418", "horn": "#d8c49a", "wing": "#5a1016"})
    k = {"d": "#4c080c", "l": "#c42a2e", "o": "#f08020", "y": "#f8d860", "k": "#1c0408", "g": "#d0a040", "b": "#d8c49a", "w": "#f4ecd8", "e": "#fff080"}
    on(c, m["body"]["front"], ["..........", ".lll..lll.", "lllld.llll", "llld.ollll", ".ddd.yoddd", "....oy....", "..ll.o.ll.", "..dd.o.dd.",
                               "..ll.y.ll.", "..dd.o.dd.", "..ll.d.ll.", "..dd...dd.", "ggggyygggg", "kkkkggkkkk"], k)
    for part in ("arm", "leg"):
        for r in sides(m[part]):
            crack(c, r, 1, "#f08020", "#f8d860")
        band(c, m[part], -2, -0, "#2a0c10")
    for part in ("plate", "shoulder"):
        band(c, m[part], -2, -1, "#d0a040")
        on(c, m[part]["front"], ["b..b", "b..b"], k, 1, 1)
    on(c, m["loin"]["front"], [".gg.", ".gg.", "....", "k..k", "k..k", "kk.k"], k)
    for r in m["wing"].values():  # membrane on three bone struts
        x0, y0, x1, y1 = r
        c.rect(x0, y0, x1, y0 + 2, "#2a0c10")
        for x in (x0 + 1, x0 + 7, x0 + 13):
            c.line(x0 + 7, y0 + 1, x, y1 - 1, "#2a0c10")
        for x in (x0 + 4, x0 + 10):
            c.rect(x, y1 - 3, x + 2, y1 - 1, "#8c1a20")
    on(c, m["head"]["front"], ["dddddddd", "kk....kk", "kkk..kkk", ".ee..ee.", "...dd...", "kkkkkkkk", "kwkwwkwk", ".kkkkkk."], k)


def angel(c):
    m = model(c, "fallen_angel", {"wing": "#7c7488", "body": "#c8c0d0", "head": "#d8ccc8", "arm": "#d8ccc8", "leg": "#a8a0b4"})
    k = {"h": "#f4ecd8", "k": "#6c5c68", "w": "#ffffff", "p": "#6a3aa8", "r": "#8c1a20", "m": "#8c5060", "g": "#d0a040", "d": "#4c445c"}
    for r in m["wing"].values():  # long flight feathers hanging under a pale leading edge
        for x in range(r[0] + 2, r[2] - 1, 3):
            c.rect(x, r[1] + 2, x + 1, r[3] - 1, "#4c445c")
        c.rect(r[0], r[1], r[2], r[1] + 2, "#c8c0d0")
    for name, r in m["head"].items():
        if name != "bottom":
            c.rect(r[0], r[1], r[2], r[1] + (8 if name == "top" else 2), "#f4ecd8")
    on(c, m["head"]["front"], ["hhhhhhhh", "h.hhh..h", "........", ".kk..kk.", ".wp..pw.", ".r......", ".r.mm...", "........"], k)
    on(c, m["body"]["front"], ["g..kk..g", ".g....g.", "..g..g..", "...rr...", "..drrd..", "...rr...", "........", "gggggggg", "...gg...",
                               ".d.hh.d.", ".d.hh.d.", ".d.hh.d."], k)
    band(c, m["arm"], 0, 4, "#c8c0d0"); band(c, m["arm"], 4, 5, "#d0a040")
    band(c, m["leg"], -3, -1, "#4c445c")


def golem(c):
    m = model(c, "small_earth_golem", {"body": "#7a5a30", "head": "#8a6a3c", "arm": "#6a4c28", "leg": "#5c4020", "back": "#58903a",
                                       "chest": "#8c8694", "pebble": "#a8a298"})
    k = {"e": "#a0f060", "k": "#24180c", "g": "#58903a", "l": "#88c058"}
    c.rect(*m["head"]["top"], "#58903a")
    on(c, m["head"]["front"], ["glg", "e.e", "kkk"], k)
    on(c, m["body"]["front"], ["g..g", "k..k", "....", "....", "kkkk"], k)
    band(c, m["arm"], -2, -1, "#a8a298")
    band(c, m["leg"], -1, -0, "#34240f")


def boils(c, r, x, y):
    """A cluster of three boils."""
    on(c, r, [".dd...", "dyld..", "dlld..", ".dddd.", "..dyld", "...dd."], {"d": "#48581c", "l": "#a0b440", "y": "#e0f070"}, x, y)


def bile(c):
    m = model(c, "bile_demon", {"belly": "#7c9038", "chest": "#6c8030", "head": "#8ca040", "nose": "#a0b440", "arm": "#7c9038",
                                "spacer": "#48581c", "horn": "#d8c49a", "chain": "#6a6e78", "ball": "#4a4e58"})
    f = m["belly"]["front"]  # a second mouth across the gut, under a stitched seam
    k = {"d": "#38480c", "l": "#a0b440", "h": "#b8cc58", "m": "#201808", "t": "#e8e4b0", "s": "#b8d840"}
    on(c, f, ["....llllllll....", "..llhhhhhhhhll..", ".lh....d.....hl.", "..dddddddddddd..", ".......d........", ".dd..........dd.",
              "dmmdddddddddmmmd", "mtmmtmmtmmtmmtmm", "mmmmmmsmmmmmmmmm", "mmtmmtsmtmmtsmtm", ".dddddsdddddsdd.", "......s.....s...",
              ".dd...s......dd.", "...dddddddddd...", "................"], k)
    boils(c, m["belly"]["right"], 3, 2); boils(c, m["belly"]["left"], 9, 6); boils(c, m["belly"]["back"], 5, 3)
    boils(c, m["belly"]["top"], 2, 3); boils(c, m["chest"]["top"], 6, 6)
    on(c, m["chest"]["front"], ["..dddd..dddd..", ".......d......"], k, 0, 1)
    for r in sides(m["arm"]):
        on(c, r, ["sd.", "dd.", "...", ".sd", ".dd"], k, 0, 3)
    band(c, m["arm"], 11, 13, "#4a4e58"); band(c, m["arm"], -3, -1, "#38480c")
    for r in m["horn"].values():  # ridged bone
        for x in range(r[0] + 2, r[2] - 1, 3):
            c.rect(x, r[1], x + 1, r[3], "#8a7450")
    for r in m["chain"].values():
        for y in range(r[1] + 1, r[3], 2):
            c.rect(r[0], y, r[2], y + 1, "#2c2e36")
    for r in m["ball"].values():
        on(c, r, ["w...w", ".....", "..w..", ".....", "w...w"], {"w": "#c8ccd4"})
    on(c, m["head"]["front"], ["kk....kk", ".ee..ee.", ".ek..ke.", "........", "mmmmmmmm", "mtmmmtmm", "mmmssmmm", ".m.ss.m."],
       {"k": "#28340c", "e": "#f8e040", "m": "#201808", "t": "#e8e4b0", "s": "#b8d840"})


for _n, _f, _w, _h in (("boulder_fist", boulder, 64, 64), ("ice_demon", ice, 64, 64), ("lower_guardian", guardian, 64, 64),
                       ("shade", ghost, 64, 64), ("winged_fire_demon", winged, 64, 64), ("fallen_angel", angel, 64, 32),
                       ("small_earth_golem", golem, 32, 32), ("bile_demon", bile, 128, 64)):
    tex("entity/" + _n, _w, _h)(_f)


@tex("item/meteor")
def meteor(c):
    """Charred rock: dark slabs with lit upper edges, split by black cracks, a few embers in the cracks."""
    c.stamp(["ccddcbabccdccbab", "bccccbabbccccbaa", "bbccbbaebbccbbab", "abbbbaaaabbbbabc", "aaeaaabbaaaeabcc", "bbaabbccbbaabccd",
             "cbabbccddcbabbcc", "cbabccccccbaabbb", "bbaebbccbbaeaaab", "baabbbbbbaabbbaa", "aabbaaeaaabbccba", "abccbbaabbccdcba",
             "bccdccbabccddcba", "bccccbbabbccccbb", "abccbbaeabbccbba", "aabbbaaaaabbbaae"], 0, 0,
            {"a": "#141416", "b": "#26262a", "c": "#36363c", "d": "#4a4a52", "e": "#7a2c14"})
