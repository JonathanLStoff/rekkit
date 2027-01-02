from pathlib import Path

from PIL import Image, ImageDraw

HERE = Path(__file__).resolve().parent
MOD = HERE.parent
ROOT = MOD.parents[1]
OUT = MOD / "content/assets/thaumrust_4/textures/item"
SHEET = ROOT / "tmp/qa/tc4_items_b.png"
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


def edge_key(S, x, y):
    top = (x, y - 1) not in S
    left = (x - 1, y) not in S
    bot = (x, y + 1) not in S
    right = (x + 1, y) not in S
    if top and left:
        return "hi"
    if top or left:
        return "lt"
    if bot and right:
        return "dk"
    if bot or right:
        return "sh"
    if x + y < 10:
        return "lt"
    if x + y > 22:
        return "sh"
    return "base"


def paint(parts, cells=None):
    S = set()
    owner = {}
    for m, c in parts:
        S |= m
        for p in m:
            owner[p] = c
    im = Image.new("RGBA", (16, 16), (0, 0, 0, 0))
    px = im.load()
    for p in ring_of(S):
        px[p] = (*OUTLINE, 255)
    for p in S:
        t = tone(owner[p])
        px[p] = (*t[edge_key(S, *p)], 255)
    for p, c in (cells or {}).items():
        if p in S:
            px[p] = (*col(c), 255)
    return im


def stack(*layers):
    im = Image.new("RGBA", (16, 16), (0, 0, 0, 0))
    for layer in layers:
        im = Image.alpha_composite(im, layer)
    return im


T = "6a3ea0"
V = "2a1a3a"
WOOD = "7a5a34"
VWOOD = "3a2a20"
GOLD = "d8a830"
out = {}


def put(name, im):
    out[name] = im


for mat, base, wood in (("thaumium", T, WOOD), ("void_metal", V, VWOOD)):
    h = stroke([(2, 14), (8, 8)], 2)
    put(f"{mat}_shovel", paint([(h, wood), (poly([(7, 1), (13, 2), (14, 6), (10, 9), (7, 7), (6, 3)]), base)]))
    put(f"{mat}_pickaxe", paint([(stroke([(7, 5), (3, 13)], 2), wood),
                                 (stroke([(2, 6), (6, 3), (10, 4), (14, 8)], 2), base)]))
    put(f"{mat}_axe", paint([(h, wood), (poly([(6, 2), (12, 1), (14, 5), (12, 9), (7, 8)]), base)]))
    put(f"{mat}_hoe", paint([(h, wood), (stroke([(6, 4), (13, 3)], 3), base)]))
    put(f"{mat}_sword", paint([(stroke([(7, 8), (2, 13)], 2), wood),
                               (stroke([(5, 6), (9, 10)], 2), GOLD),
                               (stroke([(7, 8), (14, 1)], 3), base)]))

put("shovel_of_the_earthmover", paint(
    [(stroke([(2, 14), (7, 9)], 2), WOOD), (poly([(4, 1), (14, 2), (13, 8), (9, 10), (4, 8)]), "6a7a2a")],
    {(x, 4): "9aa84a" for x in range(6, 12)} | {(x, 7): "4a5a1a" for x in range(6, 12)}))
put("pickaxe_of_the_core", paint(
    [(stroke([(7, 5), (3, 13)], 2), WOOD), (stroke([(1, 6), (5, 3), (10, 4), (15, 9)], 3), "b0302a"),
     (ellipse((6, 4, 10, 8)), "ffa040")],
    {(8, 6): "fff0a0"}))
put("axe_of_the_stream", paint(
    [(stroke([(2, 14), (8, 8)], 2), WOOD),
     (poly([(5, 1), (8, 3), (11, 1), (14, 4), (12, 7), (8, 9), (5, 8)]), "3c7ee0")],
    {(7, 4): "a8e0ff", (10, 4): "a8e0ff", (9, 6): "a8e0ff"}))
put("hoe_of_growth", paint(
    [(stroke([(2, 14), (8, 8)], 2), WOOD), (poly([(8, 2), (14, 3), (12, 8), (7, 8)]), "40b050")],
    {(9, 5): "1e6a2a", (10, 4): "1e6a2a", (11, 4): "1e6a2a"}))
put("sword_of_the_zephyr", paint(
    [(stroke([(6, 9), (14, 1)], 2), "d8f4ff"), (stroke([(2, 13), (6, 9)], 2), "8a8fa0"),
     (poly([(4, 8), (1, 4), (3, 4), (6, 6)]), "b8f0ff"), (poly([(8, 10), (12, 14), (14, 11), (10, 9)]), "b8f0ff")],
    {(13, 2): "ffffff"}))
put("crimson_blade", paint(
    [(stroke([(2, 13), (6, 9)], 2), "2a1414"), (stroke([(5, 8), (9, 4)], 2), GOLD),
     (stroke([(7, 8), (14, 1)], 3), "8a1a1a")],
    {(11, 4): "c02a2a", (12, 3): "c02a2a"}))
put("primal_crusher", paint(
    [(stroke([(2, 14), (7, 9)], 2), WOOD), (poly([(5, 3), (11, 1), (14, 6), (9, 9), (5, 7)]), "d8c890")],
    {(8, 5): "fff4c0", (9, 4): "fff4c0"}))

BOW = stroke([(12, 1), (4, 4), (2, 8), (4, 12), (12, 15)], 2)


def bow(apex, arrow):
    S = [(BOW, "e6dfc8"), (stroke([(12, 1), (apex, 8), (12, 15)], 1), "d8d0c0")]
    if arrow:
        S += [(stroke([(apex, 8), (14, 8)], 1), "a08050"), (poly([(12, 6), (15, 8), (12, 10)]), "b8b8c0")]
    return paint(S)


put("bone_bow", bow(12, False))
put("bone_bow_pulling_0", bow(12, False))
put("bone_bow_pulling_1", bow(9, True))
put("bone_bow_pulling_2", bow(6, True))

ELEM = {"air": "f0e070", "fire": "e8602a", "water": "3c7ee0", "earth": "3fa34a", "order": "f2f2f6",
        "entropy": "3b3a46"}
for name, ec in ELEM.items():
    put(f"{name}_arrow", paint([
        (stroke([(2, 13), (11, 4)], 1), "a08050"),
        (poly([(9, 2), (14, 1), (14, 6)]), ec),
        (poly([(1, 10), (3, 14), (0, 13)]), "e8e8e8"),
    ]))


def helmet(c, trim=None, visor="1a1420"):
    S = ellipse((3, 1, 12, 10)) | rect((3, 6, 12, 9))
    cells = {(x, 6): visor for x in range(5, 11)}
    if trim:
        cells.update({(x, 9): trim for x in range(3, 13)})
    return paint([(S, c)], cells)


def chest(c, trim=None, sleeve=None):
    sl = sleeve or c
    S = [(rect((5, 3, 10, 13)), c), (rect((2, 3, 4, 9)), sl), (rect((11, 3, 13, 9)), sl)]
    cells = {(7, 3): "1a1420", (8, 3): "1a1420"}
    if trim:
        cells.update({(8, y): trim for y in range(5, 13)})
        cells.update({(x, 13): trim for x in range(5, 11)})
    return paint(S, cells)


def legs(c, trim=None):
    S = [(rect((4, 2, 11, 4)), c), (rect((4, 4, 7, 14)), c), (rect((9, 4, 11, 14)), c)]
    cells = {}
    if trim:
        cells.update({(x, 2): trim for x in range(4, 12)})
        cells.update({(x, 14): trim for x in (4, 5, 6, 7, 8, 9, 10, 11)})
    return paint(S, cells)


def boots(c, trim=None):
    S = [(rect((3, 6, 7, 11)), c), (rect((2, 11, 7, 14)), c), (rect((8, 6, 12, 11)), c),
         (rect((8, 11, 13, 14)), c)]
    cells = {}
    if trim:
        cells.update({(x, 14): trim for x in (2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13)})
    return paint(S, cells)


def hood(c, trim):
    S = [(ellipse((4, 1, 11, 9)), c), (rect((4, 5, 11, 9)), c)]
    cells = {(x, y): "1a0f22" for x in range(6, 10) for y in range(4, 7)}
    cells.update({(x, 9): trim for x in range(4, 12)})
    return paint(S, cells)


def robe_chest(c, trim):
    S = [(poly([(5, 3), (10, 3), (12, 14), (4, 14)]), c), (rect((2, 4, 4, 11)), c), (rect((11, 4, 13, 11)), c)]
    cells = {(x, 3): trim for x in range(6, 10)}
    cells.update({(x, 13): trim for x in range(4, 12)})
    return paint(S, cells)


def robe_legs(c, trim):
    S = [(rect((4, 2, 11, 4)), c), (rect((4, 4, 7, 14)), c), (rect((9, 4, 11, 14)), c)]
    return paint(S, {(x, 2): trim for x in range(4, 12)} | {(x, 14): trim for x in range(4, 12)})


def fortress_helmet():
    S = ellipse((3, 1, 12, 10)) | rect((3, 6, 12, 9))
    cells = {(x, 6): "1a1420" for x in range(5, 11)}
    cells.update({(4, 3): "9a9ab8", (11, 3): "9a9ab8", (7, 2): "9a9ab8", (8, 2): "9a9ab8"})
    return paint([(S, "5a5a7a")], cells)


def fortress_cuirass():
    cells = {(x, 13): "9a9ab8" for x in range(5, 11)}
    cells.update({(6, 5): "9a9ab8", (9, 5): "9a9ab8", (6, 9): "9a9ab8", (9, 9): "9a9ab8"})
    S = [(rect((5, 3, 10, 13)), "5a5a7a"), (rect((2, 3, 4, 9)), "4a4a6a"), (rect((11, 3, 13, 9)), "4a4a6a")]
    return paint(S, cells | {(7, 3): "1a1420", (8, 3): "1a1420"})


def fortress_thighs():
    S = [(rect((4, 2, 11, 4)), "5a5a7a"), (rect((4, 4, 7, 14)), "5a5a7a"), (rect((9, 4, 11, 14)), "5a5a7a")]
    return paint(S, {(5, 7): "9a9ab8", (10, 7): "9a9ab8", (5, 11): "9a9ab8", (10, 11): "9a9ab8"})


put("thaumium_helmet", helmet(T, "9a6ad0"))
put("thaumium_chestplate", chest(T, "9a6ad0"))
put("thaumium_leggings", legs(T, "9a6ad0"))
put("thaumium_boots", boots(T, "9a6ad0"))
put("void_metal_helmet", helmet(V, "5a3a6a"))
put("void_metal_chestplate", chest(V, "5a3a6a"))
put("void_metal_leggings", legs(V, "5a3a6a"))
put("void_metal_boots", boots(V, "5a3a6a"))

put("fortress_helmet", fortress_helmet())
put("fortress_cuirass", fortress_cuirass())
put("fortress_thigh_guards", fortress_thighs())

R = "6a3a9a"
put("robe_chestplate", robe_chest(R, GOLD))
put("robe_leggings", robe_legs(R, GOLD))
put("robe_boots", boots("4a2a6a", GOLD))
put("void_robe_hood", hood("2a1838", "9a4ad0"))
put("void_robe_robe", robe_chest("2a1838", "9a4ad0"))
put("void_robe_leggings", robe_legs("2a1838", "9a4ad0"))
CR = "5a1218"
put("crimson_robe_hood", hood(CR, "141014"))
put("crimson_robe_robe", robe_chest(CR, "141014"))
put("crimson_robe_leggings", robe_legs(CR, "141014"))
put("crimson_boots", boots("6a1414", "141014"))
put("crimson_plate_helmet", helmet("6a1414", "141014"))
put("crimson_plate_chestplate", chest("6a1414", "141014"))
put("crimson_plate_leggings", legs("6a1414", "141014"))
put("crimson_praetor_helmet", helmet("7a1a1a", GOLD))
put("crimson_praetor_chestplate", chest("7a1a1a", GOLD))
put("crimson_praetor_leggings", legs("7a1a1a", GOLD))

LENS = "8ad8f0"
put("goggles_of_revealing", paint([
    (ring((1, 4, 7, 10), (3, 6, 5, 8)), "b08a40"),
    (ring((8, 4, 14, 10), (10, 6, 12, 8)), "b08a40"),
    (rect((7, 6, 8, 7)), "b08a40"),
    (ellipse((3, 6, 5, 8)), LENS),
    (ellipse((10, 6, 12, 8)), LENS),
]))

LEATHER = "6a4a2a"
put("boots_of_the_traveler", paint([
    (rect((3, 6, 7, 11)), LEATHER), (rect((2, 11, 7, 14)), LEATHER),
    (rect((8, 6, 12, 11)), LEATHER), (rect((8, 11, 13, 14)), LEATHER),
    (poly([(0, 4), (3, 0), (5, 3), (2, 6)]), "e8e8f0"),
    (poly([(11, 3), (13, 0), (15, 4), (12, 6)]), "e8e8f0"),
]))
put("thaumostatic_harness", paint([
    (stroke([(3, 3), (12, 13)], 2), LEATHER),
    (stroke([(12, 3), (3, 13)], 2), LEATHER),
    (ellipse((6, 6, 9, 9)), "c8a040"),
], {(7, 7): "f0d080", (8, 8): "f0d080"}))

OUT.mkdir(parents=True, exist_ok=True)
SHEET.parent.mkdir(parents=True, exist_ok=True)
for name, im in out.items():
    im.save(OUT / f"{name}.png")

tile, pad, label, cols = 64, 8, 24, 12
rows = -(-len(out) // cols)
sheet = Image.new("RGBA", (cols * (tile + pad) + pad, rows * (tile + label + pad) + pad), (40, 40, 46, 255))
draw = ImageDraw.Draw(sheet)
for i, (name, im) in enumerate(out.items()):
    x = pad + (i % cols) * (tile + pad)
    y = pad + (i // cols) * (tile + label + pad)
    big = im.resize((tile, tile), Image.NEAREST)
    sheet.paste(big, (x, y), big)
    draw.text((x, y + tile + 2), name[:13], fill=(230, 230, 230, 255))
    draw.text((x, y + tile + 13), name[13:26], fill=(230, 230, 230, 255))
sheet.save(SHEET)
print(len(out))
