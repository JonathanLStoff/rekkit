"""Fluid strips: periodic waves on a torus, so tiles are seamless and the animation loops."""
from math import cos, pi, sin

from PIL import Image

from lib import TEX, finish, frames, rgba, save

# name: (five shades dark to light, style, alpha)
FLUIDS = {
    "aerotheum": ("8c8a70 98967a a4a286 b2b092 d0ceae", "wisp", 200),
    "coal": ("26262a 2c2c30 333337 3c3c41 4c4c52", "wave", 255),
    "cryotheum": ("109cd8 1cb4ee 2cc8fa 58dcff c8f8ff", "wave", 255),
    "ender": ("042626 083233 0c4243 12595a 2c9c94", "wave", 255),
    "glowstone": ("d88400 f0a400 ffc408 ffe020 fff890", "blob", 255),
    "mana": ("2a0058 370070 46008c 5c06b4 9c48f0", "wave", 255),
    "petrotheum": ("1c0e08 2a170d 3d2213 6a3a1c b0703c", "blob", 255),
    "pyrotheum": ("e86c10 f8881c ffa42c ffc430 ffec80", "blob", 255),
    "redstone": ("5c0000 720400 8c0600 b40c04 f03020", "wave", 255),
    "steam": ("a4a6a8 aeb0b2 b8babc c6c8ca e0e2e4", "wisp", 190),
}


def tile(style, size, t, n, flow):
    u = 2 * pi / size
    p = 2 * pi * t / n
    shift = size * t / n if flow else 0
    img = Image.new("RGBA", (size, size))
    for y in range(size):
        for x in range(size):
            yy = y - shift
            if flow:  # tall ripples running down
                v = sin(u * (2 * x + sin(u * yy) * 2)) + .8 * sin(u * (yy + 3 * sin(u * x * 2))) + .6 * cos(u * (3 * x - yy))
                if style == "blob":
                    v = 1.4 * sin(u * 2 * x + sin(u * 2 * yy)) * sin(u * 2 * yy + sin(u * 3 * x)) + .8 * cos(u * (3 * x + yy))
            elif style == "wave":  # horizontal swells
                v = sin(u * (2 * y + 1.5 * sin(u * x)) + p) + .8 * sin(u * (x + 2 * sin(u * y)) - p) + .5 * cos(u * (x + 3 * y) + p)
            elif style == "blob":
                v = 1.3 * sin(u * 2 * x + sin(u * y + p) * 1.5) * sin(u * 2 * y + cos(u * x - p) * 1.5) + .8 * sin(u * (x + y) + p)
            else:  # wisps
                v = sin(u * (x + y + 2 * sin(u * y + p))) + .9 * cos(u * (2 * x - y) - p) + .5 * sin(u * 3 * y + p)
            k = 0 if v < -.9 else 1 if v < -.1 else 2 if v < .7 else 3 if v < 1.5 else 4
            img.putpixel((x, y), rgba(COL[k], ALPHA))
    return img


for name, (shades, style, ALPHA) in FLUIDS.items():
    COL = shades.split()
    for kind in ("still", "flow"):
        with Image.open(TEX / f"block/{name}_{kind}.png") as f:
            size, n = f.width, f.height // f.width
        save(f"block/{name}_{kind}", frames([tile(style, size, t, n, kind == "flow") for t in range(n)]))

# tesseract centres: stars drifting in the void
STARS = [(1, 2, 0), (6, 1, 11), (12, 4, 23), (3, 8, 5), (9, 9, 17), (14, 12, 29), (5, 13, 8), (11, 15, 20)]
for name, size, n, lit in (("tesseract_centre", 16, 32, False), ("tesseract_centre_active", 32, 32, True)):
    out = []
    for t in range(n):
        p = 2 * pi * t / n
        u = 2 * pi / size
        img = Image.new("RGBA", (size, size))
        for y in range(size):
            for x in range(size):
                v = sin(u * (x + 2 * sin(u * y + p))) + sin(u * (y - x) - p)
                cols = "08080f 0b0b16 0f1020 141832".split() if lit else "062022 0a2c2e 0e3c3e 145254".split()
                img.putpixel((x, y), rgba(cols[max(0, min(3, int(v + 1.7)))]))
        for k in range(size // 16 * size // 16):
            for sx, sy, ph in STARS:
                x = (sx + k % 2 * 16 + k) % size
                y = (sy + k // 2 * 16 + t * size // n * (1 + ph % 2 * 0)) % size
                a = sin(p * 2 + ph)
                if a > 0:
                    img.putpixel((x, y), rgba(("3c6cb0" if a < .8 else "a8d8ff") if lit else ("1c8480" if a < .8 else "50e8d8")))
        out.append(img)
    save("block/" + name, frames(out))

finish(__file__)
