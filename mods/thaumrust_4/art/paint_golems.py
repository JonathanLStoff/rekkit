"""Paint the eight golem skins (64 x 64, one skin per material), drawn in code.

Run from the repository root: python mods/thaumrust_4/art/paint_golems.py
Writes content/assets/thaumrust_4/textures/entity/<material>_golem.png, in the box layout of hooks/src/golem/render.rs.
"""
import os
import random

from PIL import Image

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.normpath(os.path.join(HERE, "..", "content", "assets", "thaumrust_4", "textures", "entity"))
SIZE = 64

PARTS = {
    "head": (0, 0, 8, 8, 8),
    "body": (16, 16, 10, 12, 6),
    "arm_r": (40, 16, 4, 12, 4),
    "arm_l": (40, 32, 4, 12, 4),
    "leg_r": (0, 16, 4, 12, 4),
    "leg_l": (16, 48, 4, 12, 4),
}

BASE = {
    "straw": (206, 182, 92),
    "wood": (138, 94, 50),
    "tallow": (224, 212, 170),
    "clay": (166, 116, 94),
    "flesh": (150, 172, 128),
    "stone": (124, 124, 128),
    "iron": (194, 194, 198),
    "thaumium": (92, 80, 138),
}


def faces(u, v, w, h, d):
    return [
        (u + d, v, w, d),
        (u + d + w, v, w, d),
        (u, v + d, d, h),
        (u + d, v + d, w, h),
        (u + d + w, v + d, d, h),
        (u + 2 * d + w, v + d, w, h),
    ]


def clamp(value):
    return max(0, min(255, value))


def paint(material, seed):
    rng = random.Random(seed)
    base = BASE[material]
    img = Image.new("RGBA", (SIZE, SIZE), (0, 0, 0, 0))
    px = img.load()
    for u, v, w, h, d in PARTS.values():
        for x0, y0, bw, bh in faces(u, v, w, h, d):
            for y in range(y0, y0 + bh):
                for x in range(x0, x0 + bw):
                    edge = x in (x0, x0 + bw - 1) or y in (y0, y0 + bh - 1)
                    shade = rng.randint(-12, 12) - (18 if edge else 0)
                    px[x, y] = (*(clamp(c + shade) for c in base), 255)
    os.makedirs(OUT, exist_ok=True)
    img.save(os.path.join(OUT, f"{material}_golem.png"))


def main():
    for seed, material in enumerate(BASE):
        paint(material, seed)


if __name__ == "__main__":
    main()
