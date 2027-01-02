import random
from pathlib import Path

from PIL import Image, ImageDraw

HERE = Path(__file__).resolve().parent
MOD = HERE.parent
ROOT = MOD.parents[1]
OUT = MOD / "content/assets/thaumrust_4/textures/item"
SHEET = ROOT / "tmp/qa/tc4_items_a.png"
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


CAPS = {"iron": "8a8f98", "gold": "d8a830", "copper": "b8642e", "silver": "cfd6de",
        "thaumium": "5a3a8a", "void": "241634"}
INERT = {"silver": "7f8790", "thaumium": "3b2a56", "void": "15101e"}
ROD = {"greatwood": "7a5230", "obsidian": "201a2e", "silverwood": "b9bfc6", "icy": "9fd6f0",
       "quartz": "e8e4f0", "reed": "c9c070", "blaze": "e0a020", "bone": "e6dfc8"}
FOCI = {"fire": ("e0502a", [(7, 6), (6, 7), (7, 7), (8, 7)]),
        "frost": ("8ad8f0", [(7, 6), (7, 7), (7, 8), (6, 7), (8, 7)]),
        "shock": ("f0e040", [(6, 6), (7, 6), (7, 7), (8, 7), (8, 8)]),
        "trade": ("40c060", [(5, 6), (6, 6), (7, 6), (8, 6), (9, 6)]),
        "excavation": ("a06a30", [(7, 5), (7, 6), (7, 7), (7, 8), (7, 9)]),
        "hellbat": ("a02020", [(6, 6), (8, 6), (7, 7), (6, 8), (8, 8)]),
        "warding": ("3a8ad0", [(6, 6), (7, 6), (8, 6), (6, 7), (8, 7), (6, 8), (7, 8), (8, 8)]),
        "primal": ("f8f0d0", [(7, 5), (6, 6), (8, 6), (7, 7), (6, 8), (8, 8)]),
        "portable_hole": ("5a3a7a", [(7, 6), (6, 7), (8, 7), (7, 8)]),
        "pech": ("6a8a30", [(6, 6), (7, 7), (8, 6)])}
SHARDS = {"air": "f0e070", "fire": "e8602a", "water": "3c7ee0", "earth": "3fa34a",
          "order": "f2f2f6", "entropy": "3b3a46", "balanced": "b070e0"}
NUGGETS = {"tin": "b8c4d0", "silver": "d0d8e0", "lead": "5a6070", "thaumium": "7a4ec0",
           "void_metal": "2a1a3a"}
CLUSTERS = {"iron": "c8c0b8", "copper": "d9783a", "tin": "dfe6ee", "silver": "e8f0ff",
            "lead": "4c5a8a", "gold": "f0c030", "cinnabar": "c02828"}
FOOD = {"chicken": "d9a050", "beef": "8a3a28", "pork": "e89aa0", "fish": "b8d0e0"}

out = {}


def put(name, im):
    out[name] = im


for cap, cc in CAPS.items():
    S = ellipse((3, 1, 12, 8)) | rect((5, 6, 10, 14))
    put(f"{cap}_wand_cap", sprite(S, cc, {(x, 9): shade(cc, 0.6) for x in range(5, 11)}))
for cap, cc in INERT.items():
    S = ellipse((3, 1, 12, 8)) | rect((5, 6, 10, 14))
    put(f"inert_{cap}_wand_cap", sprite(S, cc, {(x, 9): "2a2a30" for x in range(5, 11)}))


def rod_img(c, cells_fn=None):
    S = poly([(2, 11), (5, 14), (14, 5), (11, 2)])
    cells = {p: shade(c, 0.7) for p in S if (p[0] + p[1]) % 4 == 0}
    return sprite(S, c, cells)


def core_img(c, extra=None):
    S = rect((6, 1, 9, 14)) | ellipse((5, 0, 10, 3))
    cells = {(x, y): shade(c, 0.7) for x, y in S if x == 7}
    cells.update(extra or {})
    return sprite(S, c, cells)


for rod, rc in ROD.items():
    put(f"{rod}_wand_rod", rod_img(rc))
    put(f"{rod}_staff_core", core_img(rc))
put("primal_staff_core", core_img("e0b040", {(8, y): "fff4c0" for y in range(3, 12)}))

for foc, (gc, glyph) in FOCI.items():
    base = render(ring((0, 0, 15, 15), (3, 3, 12, 12)), "c9a24a")
    gem = render(ellipse((4, 4, 11, 11)), gc)
    im = Image.alpha_composite(base, gem)
    put(f"focus_{foc}", dots(im, {p: OUTLINE for p in glyph}))

pouch = sprite(ellipse((3, 5, 12, 14)), "8a5a30", {(x, 5): "c09060" for x in range(4, 12)})
put("focus_pouch", stack(pouch, sprite(rect((5, 3, 10, 6)), "c09060")))

BOTTLE = rect((5, 0, 10, 1)) | rect((6, 2, 9, 5)) | ellipse((2, 4, 13, 14))
CORK = rect((5, 0, 10, 2))
put("glass_phial", render(BOTTLE, "a8d8e8", alpha=190))
put("phial_of_essentia", stack(render(BOTTLE, "a8d8e8", alpha=110), sprite(CORK, "8a5a30")))
LIQUID = (ellipse((3, 5, 12, 13)) | rect((3, 8, 12, 13))) & ellipse((3, 4, 12, 14))
put("phial_of_essentia_overlay", render(LIQUID, "ffffff", outline=False))

put("ethereal_essence", stack(
    render(ellipse((0, 0, 15, 15)), "9fe0ff", alpha=90, outline=False),
    sprite(ellipse((3, 3, 12, 12)), "e4f8ff", {(7, 6): "ffffff", (8, 6): "ffffff", (6, 7): "ffffff"}),
))

put("crystallized_essence", sprite(
    poly([(8, 0), (11, 7), (9, 15), (6, 15), (5, 7)])
    | poly([(3, 6), (5, 4), (6, 10), (4, 13)])
    | poly([(12, 5), (14, 8), (12, 12), (10, 9)]),
    "c8b0f0", {(8, 5): "f4eeff", (8, 9): "f4eeff"}))

put("alumentum", sprite(poly([(3, 5), (7, 2), (12, 3), (13, 8), (10, 13), (5, 13), (2, 9)]), "c8c4d0",
                        {(7, 6): "9a96a8", (8, 7): "9a96a8"}))
put("nitor", sprite(poly([(8, 1), (13, 5), (11, 13), (5, 14), (2, 7)]), "f5e680",
                    {(6, 4): "ffffff", (7, 3): "ffffff"}))
put("thaumium_ingot", sprite(poly([(1, 8), (4, 4), (12, 4), (15, 8), (12, 12), (4, 12)]), "6a3ea0",
                             {(x, 6): "9a6ad0" for x in range(5, 12)}))
put("quicksilver", sprite(ellipse((3, 5, 12, 13)) | ellipse((6, 2, 10, 7)), "c9ced8", {(5, 7): "ffffff"}))
put("magic_tallow", sprite(ellipse((2, 4, 13, 12)), "e8dc9a", {(5, 6): "fff8d0"}))
put("amber", sprite(poly([(4, 2), (11, 2), (14, 7), (11, 14), (4, 13), (1, 7)]), "e08a20",
                    {(5, 5): "ffd080", (6, 5): "ffd080"}))
put("enchanted_fabric", sprite(rect((2, 2, 13, 13)), "8a4fb0",
                               {(x, y): "e8c060" for x in range(3, 13, 3) for y in range(3, 13, 3)}))
put("vis_filter", sprite(rect((2, 2, 13, 13)), "a0a8b0",
                         {(x, y): "202430" for x in (4, 7, 10) for y in (4, 7, 10)}))
MG = rect((2, 2, 13, 13))
put("mirrored_glass", sprite(MG, "bfe0e8", cells_in(MG, {(x, x - 2): "ffffff" for x in range(2, 16)})))
put("knowledge_fragment", sprite(poly([(2, 4), (8, 1), (14, 6), (10, 14), (4, 11)]), "d8c8f0",
                                 {(7, 6): "ffffff", (8, 7): "ffffff"}))
put("tainted_goo", sprite(ellipse((2, 5, 13, 13)) | ellipse((5, 2, 11, 7)), "4a1e5a",
                          {(5, 6): "9a5ac0", (6, 6): "9a5ac0"}))
put("taint_tendril", sprite(stroke([(2, 13), (5, 9), (8, 11), (11, 4), (14, 2)], 3), "3a1a4a",
                            {(5, 9): "7a3a8a"}))
put("jar_label", sprite(rect((2, 3, 13, 12)), "e8e0c8",
                        {(x, y): "5a5a5a" for y in (6, 8, 10) for x in range(4, 12)}))
put("salis_mundus", sprite(poly([(8, 1), (14, 7), (8, 14), (2, 7)]), "f0f4f8",
                           {(5, 5): "9ab0c8", (10, 9): "9ab0c8"}))
put("primal_charm", stack(sprite(ring((1, 1, 14, 14), (4, 4, 11, 11)), "d8b040"),
                          sprite(ellipse((6, 6, 9, 9)), "f8f0ff")))
put("void_metal_ingot", sprite(poly([(1, 8), (4, 4), (12, 4), (15, 8), (12, 12), (4, 12)]), "2a1a3a",
                               {(x, 6): "5a3a6a" for x in range(5, 8)}))
put("void_seed", sprite(ellipse((4, 3, 11, 13)), "2a1838", {(7, 7): "9a4ad0", (8, 9): "9a4ad0"}))
put("gold_coin", sprite(ellipse((2, 2, 13, 13)), "e8b830",
                        {p: "a07820" for p in ring((5, 5, 10, 10), (6, 6, 9, 9))}))

for name, sc in SHARDS.items():
    S = poly([(6, 1), (11, 3), (13, 8), (9, 14), (4, 12), (2, 6)])
    put(f"{name}_shard", sprite(S, sc, {(x, x): shade(sc, 0.6) for x in range(6, 11)}))

for name, nc in NUGGETS.items():
    S = ellipse((4, 6, 11, 12)) | ellipse((6, 4, 10, 9))
    put(f"{name}_nugget", sprite(S, nc, {(6, 7): "ffffff"}))
put("quicksilver_drop", sprite(ellipse((4, 6, 11, 12)) | poly([(8, 1), (11, 7), (5, 7)]), "c9ced8",
                               {(6, 8): "ffffff"}))

ROCK = poly([(2, 4), (6, 2), (11, 2), (14, 6), (13, 12), (9, 14), (4, 13), (2, 9)])
for name, oc in CLUSTERS.items():
    im = sprite(ROCK, "6f6a60")
    dots(im, specks(ROCK, oc, seed=sum(map(ord, name)), p=0.3))
    put(f"native_{name}_cluster", im)

put("chicken_nugget", sprite(ellipse((2, 3, 13, 12)) | poly([(4, 4), (8, 1), (12, 4)]), FOOD["chicken"],
                             {(5, 6): "f4d080"}))
put("beef_nugget", sprite(ellipse((2, 3, 13, 12)), FOOD["beef"], {(5, 6): "b0503a"}))
put("pork_nugget", sprite(ellipse((2, 3, 13, 12)), FOOD["pork"], {(5, 6): "ffd0d4"}))
put("fish_nugget", sprite(ellipse((2, 3, 13, 12)), FOOD["fish"], {(5, 6): "ffffff"}))
put("triple_meat_treat", stack(
    sprite(ellipse((0, 1, 7, 8)), FOOD["chicken"]),
    sprite(ellipse((8, 1, 15, 8)), FOOD["beef"]),
    sprite(ellipse((4, 8, 11, 15)), FOOD["pork"])))
put("mana_bean", sprite(ellipse((3, 4, 12, 12)), "3aa0d8",
                        {p: "1a3a5a" for p in [(5, 6), (6, 7), (7, 8), (8, 9), (9, 10)]}))
put("zombie_brain", sprite(ellipse((2, 4, 8, 11)) | ellipse((7, 4, 13, 11)) | ellipse((4, 8, 11, 13)),
                           "9cb08a", {(5, 7): "5a6a50", (9, 7): "5a6a50", (7, 10): "5a6a50"}))

BOOK = rect((2, 2, 13, 13))
put("thaumonomicon", sprite(BOOK, "5a2a8a", {
    **{(x, 3): "d8b040" for x in range(3, 13)},
    **{(x, 12): "d8b040" for x in range(3, 13)},
    **{(7, 7): "d8b040", (8, 7): "d8b040", (7, 8): "d8b040", (8, 8): "d8b040"},
    **{(13, y): "e8e0d0" for y in range(3, 12)},
}))
put("thaumometer", stack(
    sprite(ring((1, 1, 14, 14), (3, 3, 12, 12)), "c8a040"),
    sprite(ellipse((3, 3, 12, 12)), "eeeee6"),
    dots(Image.new("RGBA", (16, 16), (0, 0, 0, 0)), {(8, 8): "b02020", (9, 7): "b02020", (10, 6): "b02020"}),
))
put("scribing_tools", stack(
    sprite(rect((4, 8, 11, 14)), "2a2a58"),
    sprite(rect((6, 5, 9, 7)), "9ab0c8"),
    sprite(poly([(9, 6), (13, 0), (15, 2), (11, 7)]), "f0ece0"),
))
PAPER = rect((2, 2, 13, 13))
put("research_notes", sprite(PAPER, "efe9d4", {(x, y): "6a6a6a" for y in (5, 7, 9, 11) for x in range(4, 12)}))
put("research_notes_solved", stack(
    sprite(PAPER, "efe9d4", {(x, y): "6a6a6a" for y in (5, 7) for x in range(4, 12)}),
    dots(Image.new("RGBA", (16, 16), (0, 0, 0, 0)),
         {(4, 10): "2a8a3a", (5, 11): "2a8a3a", (6, 12): "2a8a3a", (7, 11): "2a8a3a", (8, 10): "2a8a3a", (9, 9): "2a8a3a", (10, 8): "2a8a3a"}),
    sprite(ellipse((10, 10, 14, 14)), "d8b040"),
))

SHEET.parent.mkdir(parents=True, exist_ok=True)
OUT.mkdir(parents=True, exist_ok=True)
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
