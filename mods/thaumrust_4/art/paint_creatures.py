"""Paint the brainy zombie and giant brainy zombie skins (64 x 64, vanilla humanoid box UV), drawn in code.

Run from the repository root: python mods/thaumrust_4/art/paint_creatures.py
Writes content/assets/thaumrust_4/textures/entity/<name>.png.
"""
import os
import random

from PIL import Image

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.normpath(os.path.join(HERE, "..", "content", "assets", "thaumrust_4", "textures", "entity"))
SIZE = 64

PARTS = {
    "head": (0, 0, 8, 8, 8),
    "body": (16, 16, 8, 12, 4),
    "arm_r": (40, 16, 4, 12, 4),
    "arm_l": (32, 48, 4, 12, 4),
    "leg_r": (0, 16, 4, 12, 4),
    "leg_l": (16, 48, 4, 12, 4),
}


def faces(u, v, w, h, d):
    return {
        "top": (u + d, v, w, d),
        "bottom": (u + d + w, v, w, d),
        "right": (u, v + d, d, h),
        "front": (u + d, v + d, w, h),
        "left": (u + d + w, v + d, d, h),
        "back": (u + 2 * d + w, v + d, w, h),
    }


PALETTES = {
    "brainy_zombie": {
        "skin": [(92, 118, 90), (74, 98, 74), (110, 136, 104)],
        "cloth": [(58, 66, 84), (46, 52, 68), (72, 80, 98)],
        "brain": [(190, 120, 140), (168, 96, 122), (214, 150, 164)],
        "wound": [(120, 24, 30), (90, 16, 22)],
    },
    "giant_brainy_zombie": {
        "skin": [(78, 84, 110), (62, 68, 92), (96, 102, 128)],
        "cloth": [(48, 40, 62), (36, 30, 50), (62, 54, 80)],
        "brain": [(200, 104, 150), (176, 80, 128), (226, 138, 176)],
        "wound": [(150, 30, 40), (110, 18, 26)],
    },
}


def fill(px, box, palette, rng):
    x, y, w, h = box
    for dy in range(h):
        for dx in range(w):
            base = rng.choice(palette)
            shade = rng.randint(-8, 8)
            px[x + dx, y + dy] = tuple(max(0, min(255, c + shade)) for c in base) + (255,)


def paint(name, pal, seed):
    rng = random.Random(seed)
    img = Image.new("RGBA", (SIZE, SIZE), (0, 0, 0, 0))
    px = img.load()
    for part, (u, v, w, h, d) in PARTS.items():
        clothed = part in ("body", "arm_r", "arm_l", "leg_r", "leg_l")
        palette = pal["cloth"] if clothed else pal["skin"]
        for box in faces(u, v, w, h, d).values():
            fill(px, box, palette, rng)
    top_x, top_y, top_w, top_h = faces(*PARTS["head"])["top"]
    fill(px, (top_x + 1, top_y + 1, top_w - 2, top_h - 2), pal["brain"], rng)
    fill(px, (8 + 1, 8 + 3, 3, 2), pal["wound"], rng)
    fill(px, (8 + 5, 8 + 4, 2, 2), pal["wound"], rng)
    os.makedirs(OUT, exist_ok=True)
    img.save(os.path.join(OUT, f"{name}.png"))


def paint_fire_bat(seed):
    rng = random.Random(seed)
    img = Image.new("RGBA", (SIZE, SIZE), (0, 0, 0, 0))
    px = img.load()
    palette = [(58, 30, 24), (92, 44, 20), (140, 72, 24)]
    fill(px, (0, 0, SIZE, SIZE), palette, rng)
    fill(px, (0, 0, SIZE, 12), [(230, 150, 40), (250, 190, 70), (200, 110, 30)], rng)
    os.makedirs(OUT, exist_ok=True)
    img.save(os.path.join(OUT, "fire_bat.png"))


def paint_wisp(seed):
    rng = random.Random(seed)
    img = Image.new("RGBA", (16, 16), (0, 0, 0, 0))
    px = img.load()
    for y in range(16):
        for x in range(16):
            d = ((x - 7.5) ** 2 + (y - 7.5) ** 2) ** 0.5
            if d <= 7.5:
                v = max(0, min(255, int(255 - d * 18) + rng.randint(-6, 6)))
                px[x, y] = (v, v, v, 255)
    os.makedirs(OUT, exist_ok=True)
    img.save(os.path.join(OUT, "wisp.png"))


QUAD_PARTS = {
    "head": (0, 0, 8, 8, 8),
    "body": (0, 32, 8, 8, 16),
    "leg_fl": (32, 0, 4, 12, 4),
    "leg_fr": (32, 16, 4, 12, 4),
    "leg_bl": (48, 0, 4, 12, 4),
    "leg_br": (48, 16, 4, 12, 4),
}

BAT_PARTS = {
    "body": (0, 0, 4, 6, 4),
    "wing_l": (24, 0, 6, 8, 1),
    "wing_r": (24, 16, 6, 8, 1),
}


def shades(rgb):
    r, g, b = rgb
    return [rgb, (int(r * 0.8), int(g * 0.8), int(b * 0.8)), (min(255, int(r * 1.15)), min(255, int(g * 1.15)), min(255, int(b * 1.15)))]


def human(skin, cloth):
    return {"head": shades(skin), "body": shades(cloth), "arm_r": shades(cloth), "arm_l": shades(cloth),
            "leg_r": shades(cloth), "leg_l": shades(cloth)}


def quad(body, head, legs):
    return {"head": shades(head), "body": shades(body), "leg_fl": shades(legs), "leg_fr": shades(legs),
            "leg_bl": shades(legs), "leg_br": shades(legs)}


TENTACLE_PARTS = {
    "base": (0, 0, 8, 16, 8),
    "mid": (32, 24, 6, 16, 6),
    "tip": (32, 0, 4, 16, 4),
}


CREATURE_SKINS = {
    "taintacle": (TENTACLE_PARTS, {"base": shades((70, 22, 64)), "mid": shades((88, 30, 80)),
                                   "tip": shades((120, 54, 104))}),
    "pech": (PARTS, human((176, 136, 98), (96, 70, 46))),
    "eldritch_guardian": (PARTS, human((64, 84, 100), (30, 44, 60))),
    "cultist_knight": (PARTS, human((120, 110, 104), (58, 22, 26))),
    "cultist_cleric": (PARTS, human((150, 128, 110), (84, 36, 60))),
    "taint_chicken": (QUAD_PARTS, quad((92, 40, 110), (110, 60, 130), (150, 110, 60))),
    "taint_cow": (QUAD_PARTS, quad((70, 36, 96), (84, 44, 112), (40, 24, 52))),
    "taint_pig": (QUAD_PARTS, quad((120, 60, 110), (136, 74, 124), (90, 44, 84))),
    "taint_sheep": (QUAD_PARTS, quad((200, 196, 210), (120, 84, 130), (96, 60, 110))),
    "taint_spider": (QUAD_PARTS, quad((36, 20, 44), (56, 30, 64), (24, 12, 30))),
    "mind_spider": (QUAD_PARTS, quad((150, 120, 190), (170, 140, 210), (110, 84, 150))),
    "taint_swarm": (BAT_PARTS, {"body": shades((60, 24, 80)), "wing_l": shades((100, 40, 130)),
                                "wing_r": shades((100, 40, 130))}),
}


def paint_layout(name, layout, pal, seed):
    rng = random.Random(seed)
    img = Image.new("RGBA", (SIZE, SIZE), (0, 0, 0, 0))
    px = img.load()
    for part, (u, v, w, h, d) in layout.items():
        for box in faces(u, v, w, h, d).values():
            fill(px, box, pal[part], rng)
    os.makedirs(OUT, exist_ok=True)
    img.save(os.path.join(OUT, f"{name}.png"))


def paint_slime(seed):
    rng = random.Random(seed)
    img = Image.new("RGBA", (16, 16), (0, 0, 0, 0))
    for y in range(16):
        for x in range(16):
            d = ((x - 7.5) ** 2 + (y - 7.5) ** 2) ** 0.5
            if d <= 7.5:
                g = max(0, min(255, int(210 - d * 14) + rng.randint(-8, 8)))
                img.putpixel((x, y), (g // 3 + 60, g, 90 + g // 4, 200))
    os.makedirs(OUT, exist_ok=True)
    img.save(os.path.join(OUT, "thaumic_slime.png"))


def main():
    for seed, (name, pal) in enumerate(PALETTES.items()):
        paint(name, pal, seed + 7)
    paint_fire_bat(11)
    paint_wisp(13)
    for seed, (name, (layout, pal)) in enumerate(CREATURE_SKINS.items()):
        paint_layout(name, layout, pal, 40 + seed)
    paint_slime(59)


if __name__ == "__main__":
    main()
