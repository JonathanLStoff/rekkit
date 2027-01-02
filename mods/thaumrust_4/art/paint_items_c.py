import random
from pathlib import Path

from PIL import Image, ImageDraw

HERE = Path(__file__).resolve().parent
MOD = HERE.parent
ROOT = MOD.parents[1]
TEX = MOD / "content/assets/thaumrust_4/textures"
ITEM = TEX / "item"
EQ = TEX / "entity/equipment"
SHEET = ROOT / "tmp/qa/tc4_items_c.png"
OUTLINE = (18, 12, 24)


def col(c):
    if isinstance(c, str):
        c = c.lstrip("#")
        return tuple(int(c[i:i + 2], 16) for i in (0, 2, 4))
    return tuple(c[:3])


def mix(a, b, t):
    return tuple(round(p + (q - p) * t) for p, q in zip(col(a), col(b)))


def shade(c, f):
    return tuple(max(0, min(255, round(v * f))) for v in col(c))


def tone(c):
    return {"hi": mix(c, "ffffff", 0.5), "lt": mix(c, "ffffff", 0.2), "base": col(c),
            "sh": shade(c, 0.75), "dk": shade(c, 0.5)}


def mask(fn):
    im = Image.new("L", (16, 16), 0)
    fn(ImageDraw.Draw(im))
    return {(x, y) for y in range(16) for x in range(16) if im.getpixel((x, y))}


def ellipse(b):
    return mask(lambda d: d.ellipse(b, fill=255))


def poly(p):
    return mask(lambda d: d.polygon(p, fill=255))


def rect(b):
    return mask(lambda d: d.rectangle(b, fill=255))


def stroke(p, w):
    return mask(lambda d: d.line(p, fill=255, width=w))


def ring(outer, inner):
    return ellipse(outer) - ellipse(inner)


def ring_of(S):
    return {(x + dx, y + dy) for x, y in S for dx in (-1, 0, 1) for dy in (-1, 0, 1)
            if (x + dx, y + dy) not in S and 0 <= x + dx < 16 and 0 <= y + dy < 16}


def render(S, c, alpha=255, outline=True):
    t = tone(c)
    im = Image.new("RGBA", (16, 16), (0, 0, 0, 0))
    px = im.load()
    if outline:
        for x, y in ring_of(S):
            px[x, y] = (*OUTLINE, 255)
    for x, y in S:
        top = (x, y - 1) not in S
        left = (x - 1, y) not in S
        bot = (x, y + 1) not in S
        right = (x + 1, y) not in S
        if top and left:
            k = "hi"
        elif top or left:
            k = "lt"
        elif bot and right:
            k = "dk"
        elif bot or right:
            k = "sh"
        elif x + y < 10:
            k = "lt"
        elif x + y > 22:
            k = "sh"
        else:
            k = "base"
        px[x, y] = (*t[k], alpha)
    return im


def dots(im, cells):
    px = im.load()
    for (x, y), c in cells.items():
        px[x, y] = (*col(c), 255)
    return im


def sprite(S, c, cells=None, outline=True, alpha=255):
    return dots(render(S, c, alpha, outline), cells or {})


def stack(*layers):
    im = Image.new("RGBA", (16, 16), (0, 0, 0, 0))
    for layer in layers:
        im = Image.alpha_composite(im, layer)
    return im


def specks(S, ore, seed, p=0.3):
    rng = random.Random(seed)
    inner = [(x, y) for x, y in sorted(S)
             if all((x + dx, y + dy) in S for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)))]
    return {q: ore for q in inner if rng.random() < p}


def cells_in(S, cells):
    return {p: c for p, c in cells.items() if p in S}


def blank(w=16, h=16):
    return Image.new("RGBA", (w, h), (0, 0, 0, 0))


out = {}


def put(name, im):
    out[name] = im


EYES = {(6, 3): "101018", (9, 3): "101018"}
GB = rect((5, 1, 10, 6)) | rect((3, 7, 12, 13)) | rect((1, 8, 2, 12)) | rect((13, 8, 14, 12)) \
    | rect((5, 13, 7, 14)) | rect((8, 13, 10, 14))
GOLEMS = {
    "straw": ("d8c060", {(x, y): "a08a30" for x, y in GB if (x + y) % 5 == 0}),
    "wood": ("8a5a30", {(x, y): "5a3a20" for x, y in GB if x in (4, 8, 11)}),
    "tallow": ("e8dc9a", {(x, y): "c8b070" for x, y in GB if x in (5, 10) and y > 8}),
    "clay": ("b07850", {p: "6a4028" for p in [(4, 4), (5, 5), (10, 10), (9, 11), (3, 9)]}),
    "flesh": ("c07080", {**{p: "f0a0b0" for p in [(4, 10), (10, 5), (11, 12)]},
                         **{(x, 9): "5a2a30" for x in range(5, 11)}}),
    "stone": ("8a8a8e", {p: "4a4a50" for p in [(6, 8), (7, 9), (8, 10), (9, 11), (7, 12)]}),
    "iron": ("a8b0b8", {p: "f0f4f8" for p in [(4, 8), (11, 8), (4, 12), (11, 12)]}),
    "thaumium": ("6a3ea0", {p: "9a6ad0" for p in [(4, 9), (11, 9), (7, 11), (8, 11)]}),
}
for gname, (gc, gcells) in GOLEMS.items():
    put(f"{gname}_golem", sprite(GB, gc, {**EYES, **cells_in(GB, gcells)}))

BELL = poly([(5, 3), (11, 3), (13, 10), (15, 13), (1, 13), (3, 10)]) | rect((7, 1, 8, 3))
put("golemancers_bell", sprite(BELL, "c8a040", {(x, 12): "8a6a20" for x in range(2, 14)}))

DISC = ellipse((1, 1, 14, 14))
CORE_SYM = {
    "blank": (set(), "000000"),
    "fill": (rect((7, 4, 8, 11)) | rect((4, 7, 11, 8)), "4ab0ff"),
    "empty": (ring((4, 4, 11, 11), (6, 6, 9, 9)), "e0e0e8"),
    "gather": (poly([(4, 7), (8, 11), (12, 7), (10, 7), (8, 9), (6, 7)]) | rect((7, 3, 8, 6)), "60d060"),
    "harvest": (stroke([(4, 12), (11, 5)], 2) | stroke([(9, 4), (12, 4), (12, 7)], 1), "e0c040"),
    "guard": (poly([(4, 4), (12, 4), (12, 9), (8, 13), (4, 9)]) - poly([(5, 5), (11, 5), (11, 8), (8, 11), (5, 8)]), "5080e0"),
    "decanting": (ellipse((5, 7, 10, 12)) | poly([(8, 3), (10, 8), (6, 8)]), "40d0d0"),
    "alchemy": (poly([(8, 3), (12, 12), (4, 12)]) - poly([(8, 6), (10, 10), (6, 10)]), "d060e0"),
    "chop": (stroke([(4, 4), (12, 12)], 2) | stroke([(12, 4), (4, 12)], 2), "c0c0c8"),
    "use": (stroke([(3, 8), (10, 8)], 2) | poly([(9, 4), (13, 8), (9, 12)]), "f0a040"),
    "butcher": (stroke([(4, 4), (8, 12), (12, 4)], 2), "d04040"),
    "sorting": (ellipse((3, 3, 5, 5)) | ellipse((10, 3, 12, 5)) | ellipse((6, 9, 9, 12)), "a0e060"),
    "fishing": (stroke([(4, 4), (8, 4), (10, 8), (10, 12)], 1) | ellipse((8, 11, 11, 13)), "60b0e0"),
}
for cname, (csym, scol) in CORE_SYM.items():
    base = "b0a898" if cname == "blank" else "9a8a78"
    im = render(DISC, base)
    if csym:
        im = stack(im, sprite(csym, scol, outline=False))
    put(f"golem_core_{cname}", im)

GEM = {
    "air": ("f0e070", stroke([(4, 6), (8, 4), (12, 6)], 1) | stroke([(4, 10), (8, 8), (12, 10)], 1), "3a3a20"),
    "earth": ("3fa34a", rect((5, 5, 10, 10)), "1a3a1a"),
    "fire": ("e8602a", poly([(8, 3), (11, 9), (8, 12), (5, 9)]), "5a1a08"),
    "water": ("3c7ee0", poly([(8, 4), (11, 9), (8, 12), (5, 9)]), "102a5a"),
    "order": ("f2f2f6", stroke([(8, 4), (8, 12)], 1) | stroke([(4, 8), (12, 8)], 1), "5a5a66"),
    "entropy": ("3b3a46", ring((4, 4, 11, 11), (6, 6, 9, 9)), "d8d8e8"),
}
for ename, (ec, glyph, gc) in GEM.items():
    put(f"golem_upgrade_{ename}", stack(
        sprite(ring((0, 0, 15, 15), (3, 3, 12, 12)), "c9a24a"),
        sprite(ellipse((4, 4, 11, 11)), ec),
        dots(blank(), {p: gc for p in glyph}),
    ))

put("golem_top_hat", stack(
    sprite(rect((3, 11, 12, 13)), "1a1a22"),
    sprite(rect((5, 3, 10, 10)), "2a2a36", {(x, 9): "8a1a1a" for x in range(5, 11)}),
))
put("golem_spectacles", stack(
    sprite(ring((0, 5, 7, 11), (2, 7, 5, 9)) | ring((8, 5, 15, 11), (10, 7, 13, 9)) | rect((7, 7, 8, 8)), "c8a040"),
    dots(blank(), {(3, 8): "a8e0f0", (4, 8): "a8e0f0", (11, 8): "a8e0f0", (12, 8): "a8e0f0"}),
))
put("golem_bowtie", sprite(poly([(1, 6), (7, 8), (1, 10)]) | poly([(15, 6), (9, 8), (15, 10)]) | rect((7, 7, 8, 9)),
                           "c02030", {(2, 8): "f0a0a8", (14, 8): "f0a0a8"}))
put("golem_fez", stack(
    sprite(ellipse((3, 3, 12, 13)), "b02020", {(x, 5): "d04040" for x in range(5, 10)}),
    dots(blank(), {(12, 5): "f0d040", (13, 6): "f0d040", (13, 7): "f0d040"}),
))
put("golem_dart_launcher", stack(
    sprite(rect((1, 6, 11, 9)), "5a5a66", {(x, 7): "8a8a96" for x in range(2, 10)}),
    sprite(rect((11, 7, 14, 8)), "3a3a44"),
    dots(blank(), {(12, 2): "f0f0f0", (13, 3): "f0f0f0", (14, 4): "f0f0f0"}),
))
put("golem_visor", stack(
    sprite(poly([(1, 6), (14, 4), (15, 9), (2, 11)]), "3a3a44"),
    sprite(rect((4, 6, 11, 8)), "40c8ff", {(5, 6): "ffffff"}),
))
put("golem_iron_plating", sprite(poly([(2, 3), (13, 2), (14, 13), (3, 14)]), "9aa2aa",
                                 {p: "e0e4ea" for p in [(4, 5), (12, 4), (13, 12), (4, 12)]}))
put("golem_mace_arm", stack(
    sprite(stroke([(3, 13), (11, 5)], 3), "7a5a30"),
    sprite(ellipse((8, 1, 15, 8)), "8a8f98", {p: "c0c4cc" for p in [(11, 2), (13, 4), (9, 6)]}),
))

TRUNK = rect((1, 5, 14, 13))
put("traveling_trunk", sprite(TRUNK | rect((1, 3, 14, 5)), "7a4a2a",
                              {**{(x, y): "8a5a34" for x, y in TRUNK if (x + y) % 6 == 0},
                               **{(4, y): "b0a070" for y in range(3, 14)},
                               **{(11, y): "b0a070" for y in range(3, 14)},
                               (7, 8): "d8c040", (8, 8): "d8c040"}))

IRON_KEY = ring((1, 2, 8, 9), (3, 4, 6, 7)) | rect((7, 5, 13, 6)) | rect((10, 6, 11, 8)) | rect((12, 6, 13, 9))
put("iron_arcane_key", sprite(IRON_KEY, "8a8f98", {(x, 5): "c8ccd4" for x in range(8, 13)}))
put("gold_arcane_key", sprite(IRON_KEY, "d8a830", {(x, 5): "fff0a0" for x in range(8, 13)} | {(4, 5): "40c0ff"}))

put("magic_hand_mirror", stack(
    sprite(rect((7, 9, 8, 14)), "6a4a2a", {(7, y): "8a6a40" for y in range(10, 14)}),
    sprite(ellipse((2, 1, 13, 10)), "c8e8f0", {(5, 3): "ffffff", (6, 3): "ffffff", (5, 4): "ffffff"}),
))
put("essentia_resonator", stack(
    sprite(ring((1, 1, 14, 14), (3, 3, 12, 12)), "8a8f98", {(8, 1): "b0b6be", (8, 14): "b0b6be"}),
    sprite(poly([(8, 4), (11, 7), (8, 11), (5, 7)]), "b080ff", {(7, 6): "ffffff"}),
))
put("purifying_bath_salts", stack(
    sprite(ellipse((1, 6, 14, 14)), "f0f4f8"),
    dots(blank(), {(4, 10): "9ad0e8", (8, 9): "9ad0e8", (11, 12): "9ad0e8", (6, 12): "9ad0e8"}),
))
put("sanitizing_soap", sprite(ellipse((2, 5, 13, 12)) | rect((3, 6, 12, 10)), "9ae0b0",
                              {(5, 7): "e8fff0", (6, 7): "e8fff0", (4, 8): "e8fff0"}))
put("sanity_checker", stack(
    sprite(ring((1, 2, 14, 14), (3, 4, 12, 12)), "c8a040"),
    sprite(ellipse((3, 4, 12, 12)), "f0ecd8"),
    dots(blank(), {(8, 8): "b02020", (9, 7): "b02020", (10, 6): "b02020", (8, 9): "2a2a30"}),
))
put("bottled_taint", stack(
    sprite(rect((6, 0, 9, 2)), "8a5a30"),
    sprite(ellipse((3, 4, 12, 14)), "b8a0c8", alpha=170, outline=False),
    sprite(ellipse((4, 8, 11, 13)), "3a1a4a", {(5, 9): "9a5ac0", (6, 9): "9a5ac0"}, outline=False),
))

BUCKET = poly([(2, 3), (14, 3), (12, 14), (4, 14)])
for bname, fluid in (("purifying_fluid", "8ff0e0"), ("liquid_death", "4a1a5a")):
    put(f"{bname}_bucket", stack(
        sprite(BUCKET, "8a8f98", {(x, y): "5a5f68" for x, y in BUCKET if x > 9}),
        sprite(rect((1, 2, 14, 3)), "b0b6be"),
        sprite(rect((3, 4, 13, 5)), fluid, {(5, 4): "ffffff"} if bname[0] == "p" else {(5, 4): "8a4aa0"}),
    ))

put("eldritch_eye", stack(
    sprite(poly([(1, 8), (8, 3), (15, 8), (8, 13)]), "e8e0d0"),
    sprite(ellipse((5, 5, 10, 10)), "b02030"),
    dots(blank(), {(7, 7): "0a0408", (8, 7): "0a0408", (7, 8): "0a0408", (8, 8): "0a0408"}),
))
CHAL = poly([(3, 2), (13, 2), (11, 8), (5, 8)]) | rect((7, 8, 8, 12)) | rect((4, 12, 11, 14))
put("crimson_rites", sprite(CHAL, "a01820", {(x, 2): "d8a830" for x in range(4, 13)}))
put("runed_tablet", sprite(poly([(3, 2), (12, 2), (14, 4), (14, 13), (2, 13), (2, 4)]), "7a7a86",
                           {p: "3ad0ff" for p in [(5, 5), (5, 7), (6, 6), (9, 5), (10, 7), (9, 10), (6, 10)]}))
put("primordial_pearl", sprite(ellipse((3, 3, 12, 12)), "e8d8f0", {(5, 5): "ffffff", (6, 4): "ffffff"}))

BAG = ellipse((2, 4, 13, 15)) | poly([(5, 1), (10, 1), (9, 5), (6, 5)])
for bagname, bc, tie in (("common", "9a7a50", "d8c8a0"), ("uncommon", "6a8a5a", "d8c8a0"),
                         ("rare", "5a3a7a", "d8b040")):
    put(f"{bagname}_treasure_bag", sprite(BAG, bc,
                                          {**{(x, 4): tie for x in range(6, 10)},
                                           **{(x, 9): tie for x in range(4, 12, 3)}}))

put("amulet_of_runic_shielding", stack(
    sprite(ring((4, 0, 11, 8), (6, 2, 9, 6)) - rect((0, 6, 15, 15)), "c8c8d0"),
    sprite(ellipse((4, 7, 11, 14)), "5aa0d0", {(6, 10): "e0f0ff", (9, 10): "e0f0ff", (7, 12): "e0f0ff", (8, 12): "e0f0ff"}),
))
put("amulet_of_emergency_shielding", stack(
    sprite(ring((4, 0, 11, 8), (6, 2, 9, 6)) - rect((0, 6, 15, 15)), "c8c8d0"),
    sprite(poly([(8, 7), (12, 10), (10, 15), (6, 15), (4, 10)]), "c02030", {(7, 9): "f08090"}),
))
put("amulet_of_vis_storage", stack(
    sprite(ring((4, 0, 11, 8), (6, 2, 9, 6)) - rect((0, 6, 15, 15)), "c8c8d0"),
    sprite(poly([(5, 7), (10, 7), (13, 10), (13, 13), (10, 15), (5, 15), (2, 13), (2, 10)]), "8a4ac0",
           {(7, 10): "d8a830", (8, 10): "d8a830"}),
))

RING_BAND = ring((1, 2, 14, 14), (3, 4, 12, 12))
put("ring_of_protection", stack(sprite(RING_BAND, "d8a830"), sprite(ellipse((6, 0, 10, 4)), "3a7ad0")))
put("ring_of_runic_shielding", stack(sprite(RING_BAND, "d8a830"), sprite(rect((6, 0, 10, 4)), "e0d0ff")))
put("charged_ring_of_shielding", stack(
    sprite(RING_BAND, "d8a830"),
    sprite(poly([(8, 0), (11, 2), (8, 4), (5, 2)]), "f0e040", {(8, 2): "ffffff"})))
put("revitalizing_ring_of_shielding", stack(sprite(RING_BAND, "d8a830"), sprite(ellipse((4, 0, 12, 4)), "40c060")))
put("apprentices_ring", sprite(ring((1, 2, 14, 14), (3, 4, 12, 12)), "b8642e", {(5, 6): "e09060"}))

BELT = rect((0, 6, 15, 10))
BUCKLE = rect((6, 4, 9, 12))
put("girdle_of_runic_shielding", stack(
    sprite(BELT, "5a3a2a", {(x, 8): "3ad0ff" for x in (2, 5, 11, 13)}),
    sprite(BUCKLE, "d8a830"),
))
put("kinetic_girdle_of_shielding", stack(
    sprite(BELT, "3a3a44"),
    sprite(ring((4, 4, 11, 11), (6, 6, 9, 9)), "c8c8d0"),
    sprite(BUCKLE, "d8a830"),
))
put("hover_girdle", stack(
    sprite(poly([(0, 6), (3, 0), (5, 6)]) | poly([(15, 6), (12, 0), (10, 6)]), "e8f4ff"),
    sprite(BELT, "8a8f98"),
    sprite(BUCKLE, "d8a830"),
))

VS = poly([(3, 4), (8, 1), (13, 4), (14, 10), (9, 14), (3, 12), (1, 8)])
put("vis_stone", sprite(VS, "6a5a7a", cells=specks(VS, "a060e0", seed=7, p=0.4)))

OVER = {
    "ethereal_essence_overlay": ellipse((2, 2, 13, 13)),
    "crystallized_essence_overlay": poly([(8, 0), (11, 7), (9, 15), (6, 15), (5, 7)])
    | poly([(3, 6), (5, 4), (6, 10), (4, 13)]) | poly([(12, 5), (14, 8), (12, 12), (10, 9)]),
    "mana_bean_overlay": ellipse((3, 4, 12, 12)),
}
for oname, oS in OVER.items():
    put(oname, render(oS, "ffffff", outline=False))


def face(im, x, y, w, h, c, kind, trim=None):
    px = im.load()
    base = {"top": mix(c, "ffffff", 0.25), "front": col(c), "side": shade(c, 0.8),
            "back": shade(c, 0.7), "bottom": shade(c, 0.55)}[kind]
    for dy in range(h):
        for dx in range(w):
            k = base
            if kind in ("front", "back") and dx % 4 == 2 and 0 < dx < w - 1:
                k = shade(base, 0.88)
            if dy == 0 and kind != "top":
                k = mix(base, "ffffff", 0.2)
            if dx in (0, w - 1) or dy == h - 1:
                k = shade(base, 0.7)
            if trim and kind == "front" and (dx in (0, w - 1) or dy == h - 1):
                k = col(trim)
            px[x + dx, y + dy] = (*k, 255)


def box(im, u, v, w, h, d, c, trim=None, y0=0, y1=None, top=True):
    y1 = h if y1 is None else y1
    if top and y0 == 0:
        face(im, u + d, v, w, d, c, "top")
        face(im, u + d + w, v, w, d, c, "bottom")
    for x, fw, kind, tr in ((u, d, "side", None), (u + d, w, "front", trim),
                            (u + d + w, d, "side", None), (u + 2 * d + w, w, "back", None)):
        face(im, x, v + d + y0, fw, y1 - y0, c, kind, tr)


SETS = {
    "thaumium": dict(helm="5a3a8a", chest="5a3a8a", legs="5a3a8a", boots="5a3a8a", trim="d8b040", slits=True),
    "void": dict(helm="241634", chest="241634", legs="241634", boots="241634", trim="6a4a9a", slits=True),
    "fortress": dict(helm="6a4a90", chest="6a4a90", legs="6a4a90", trim="c0c8d8", slits=True),
    "crimson_plate": dict(helm="a01820", chest="a01820", legs="a01820", trim="d8a830", slits=True),
    "crimson_praetor": dict(helm="a01820", chest="a01820", legs="a01820", trim="1a1018", slits=True, crest=True),
    "crimson_robe": dict(helm="8a1a24", chest="8a1a24", legs="8a1a24", boots="8a1a24", trim="d8a830"),
    "robe": dict(chest="6a3a9a", legs="6a3a9a", boots="6a3a9a", trim="d8a830"),
    "void_robe": dict(helm="2a1838", chest="2a1838", legs="2a1838", trim="d8a830"),
    "harness": dict(chest="5a4030", trim="c8a040", straps=True),
    "special": dict(helm="5a4a3a", boots="6a4a2a", trim="c8a040", goggles=True),
}
eq = {}
for sname, s in SETS.items():
    im = blank(64, 32)
    if s.get("helm"):
        box(im, 0, 0, 8, 8, 8, s["helm"], s.get("trim"))
        if s.get("slits"):
            dots(im, {(10, 12): "0a0608", (13, 12): "0a0608"})
        if s.get("goggles"):
            dots(im, {(x, 11): "7ad0ff" for x in range(9, 15)} | {(x, 12): "7ad0ff" for x in range(9, 15)})
        if s.get("crest"):
            dots(im, {(x, y): "1a1018" for x in (11, 12) for y in range(0, 8)})
    if s.get("chest"):
        box(im, 16, 16, 8, 12, 4, s["chest"], s.get("trim"))
        box(im, 40, 16, 4, 12, 4, s["chest"], s.get("trim"))
    if s.get("straps"):
        dots(im, {(x, y): s["trim"] for x in range(20, 28) for y in (23, 28)})
    if s.get("boots"):
        box(im, 0, 16, 4, 12, 4, s["boots"], s.get("trim"), y0=6, top=False)
    eq[f"humanoid/{sname}.png"] = im

    lg = blank(64, 32)
    if s.get("legs"):
        box(lg, 0, 16, 4, 12, 4, s["legs"], s.get("trim"), y0=0, y1=6)
        box(lg, 16, 16, 8, 12, 4, s["legs"], s.get("trim"), y0=0, y1=4, top=False)
    eq[f"humanoid_leggings/{sname}.png"] = lg

ITEM.mkdir(parents=True, exist_ok=True)
for name, im in out.items():
    im.save(ITEM / f"{name}.png")
for rel, im in eq.items():
    path = EQ / rel
    path.parent.mkdir(parents=True, exist_ok=True)
    im.save(path)

SHEET.parent.mkdir(parents=True, exist_ok=True)
cell, tile, pad, label, cols = 100, 64, 12, 40, 12
rows = -(-len(out) // cols)
ecols = 4
erows = -(-len(eq) // ecols)
W = max(cols * cell + pad, ecols * (256 + pad) + pad)
H = pad + rows * (tile + label + pad) + erows * (128 + label + pad) + pad
sheet = Image.new("RGBA", (W, H), (40, 40, 46, 255))
draw = ImageDraw.Draw(sheet)


def lines(name):
    return [name[i:i + 16] for i in range(0, len(name), 16)]


for i, (name, im) in enumerate(out.items()):
    x = pad + (i % cols) * cell
    y = pad + (i // cols) * (tile + label + pad)
    big = im.resize((tile, tile), Image.NEAREST)
    sheet.paste(big, (x, y), big)
    for j, ln in enumerate(lines(name)):
        draw.text((x, y + tile + 2 + 11 * j), ln, fill=(230, 230, 230, 255))
base_y = pad + rows * (tile + label + pad)
for i, (name, im) in enumerate(eq.items()):
    x = pad + (i % ecols) * (256 + pad)
    y = base_y + (i // ecols) * (128 + label + pad)
    big = im.resize((256, 128), Image.NEAREST)
    sheet.paste(big, (x, y), big)
    draw.text((x, y + 130), name, fill=(230, 230, 230, 255))
sheet.save(SHEET)
print(len(out), len(eq))
