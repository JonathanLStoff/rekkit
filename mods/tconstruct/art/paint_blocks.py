import random
import zlib
from pathlib import Path

from PIL import Image

OUT = Path(__file__).resolve().parents[1] / "content/assets/tconstruct/textures/block"

STONE = (118, 116, 112)
METALS = {
    "copper": (184, 106, 60),
    "tin": (206, 212, 218),
    "aluminum": (196, 210, 214),
    "cobalt": (60, 86, 172),
    "bronze": (176, 128, 64),
    "alubrass": (196, 166, 88),
    "ardite": (150, 62, 34),
    "manyullyn": (96, 52, 150),
    "alumite": (168, 104, 150),
    "steel": (150, 156, 162),
    "ender": (38, 116, 98),
    "iron": (176, 152, 134),
    "gold": (222, 190, 64),
}
BRICKS = {
    "red": (150, 72, 56),
    "brown": (122, 86, 60),
    "grey": (126, 126, 126),
    "ash": (82, 80, 86),
}
DYES = {
    "white": (233, 236, 236),
    "orange": (240, 118, 19),
    "magenta": (189, 68, 179),
    "light_blue": (58, 175, 217),
    "yellow": (248, 198, 39),
    "lime": (112, 185, 25),
    "pink": (237, 141, 172),
    "gray": (62, 68, 71),
    "light_gray": (142, 142, 135),
    "cyan": (21, 137, 145),
    "purple": (121, 42, 172),
    "blue": (53, 57, 157),
    "brown": (114, 71, 40),
    "green": (84, 109, 27),
    "red": (161, 39, 34),
    "black": (20, 21, 25),
}


def rng(name):
    return random.Random(zlib.crc32(name.encode()))


def shade(c, k):
    return tuple(max(0, min(255, round(v + k))) for v in c)


def mix(a, b, t):
    return tuple(round(x + (y - x) * t) for x, y in zip(a, b))


def speckle(name, base, spread):
    r = rng(name)
    img = Image.new("RGBA", (16, 16))
    px = img.load()
    for y in range(16):
        for x in range(16):
            px[x, y] = shade(base, r.randint(-spread, spread)) + (255,)
    return img


def save(img, name):
    OUT.mkdir(parents=True, exist_ok=True)
    img.save(OUT / f"{name}.png")


def ore(metal):
    name = f"{metal}_ore"
    img = speckle(name, STONE, 14)
    px = img.load()
    r = rng(name + "_vein")
    col = METALS[metal]
    for _ in range(5):
        x, y = r.randrange(15), r.randrange(15)
        for dx, dy in ((0, 0), (1, 0), (0, 1), (1, 1)):
            if r.random() < 0.8:
                px[x + dx, y + dy] = shade(col, r.randint(-10, 10)) + (255,)
    save(img, name)


def gravel(metal):
    name = f"{metal}_gravel_ore"
    img = speckle(name, (128, 122, 116), 20)
    px = img.load()
    r = rng(name + "_chips")
    col = METALS[metal]
    for y in range(16):
        for x in range(16):
            if r.random() < 0.28:
                px[x, y] = shade(col, r.randint(-12, 12)) + (255,)
    save(img, name)


def metal_block(metal):
    name = f"{metal}_block"
    col = METALS[metal]
    img = speckle(name, col, 8)
    px = img.load()
    edge = shade(col, -48) + (255,)
    for i in range(16):
        px[i, 0] = px[i, 15] = px[0, i] = px[15, i] = edge
    for x, y in ((2, 2), (13, 2), (2, 13), (13, 13)):
        px[x, y] = shade(col, 40) + (255,)
    save(img, name)


def brick(kind, variant, col):
    name = f"{kind}_{variant}"
    r = rng(name)
    img = Image.new("RGBA", (16, 16))
    px = img.load()
    mortar = shade(col, -40)
    for y in range(16):
        row = y // 4
        for x in range(16):
            off = 4 if row % 2 else 0
            if y % 4 == 0 or (x + off) % 8 == 0:
                px[x, y] = mortar + (255,)
            else:
                px[x, y] = shade(col, r.randint(-10, 10)) + (255,)
    if kind == "multi_brick_fancy":
        for y in range(16):
            for x in range(16):
                if y % 4 == 0 or (x + (4 if (y // 4) % 2 else 0)) % 8 == 0:
                    continue
                cx, cy = x % 8, y % 4
                if (cx, cy) in ((2, 1), (3, 1), (2, 2), (3, 2)):
                    px[x, y] = shade(col, 30) + (255,)
                elif cx in (0, 7) or cy in (0,):
                    px[x, y] = shade(col, -18) + (255,)
    save(img, name)


def brick_metal(variant):
    name = f"multi_brick_metal_{variant}"
    col = METALS[variant]
    img = Image.new("RGBA", (16, 16))
    px = img.load()
    r = rng(name)
    for y in range(16):
        for x in range(16):
            px[x, y] = shade(col, r.randint(-8, 8)) + (255,)
            if x in (0, 15) or y in (0, 15):
                px[x, y] = shade(col, -50) + (255,)
    for x, y in ((3, 3), (12, 3), (3, 12), (12, 12)):
        px[x, y] = shade(col, 45) + (255,)
    save(img, name)


def crafted_soil():
    img = speckle("crafted_soil", (110, 80, 52), 12)
    px = img.load()
    r = rng("crafted_soil_pebbles")
    for y in range(16):
        for x in range(16):
            roll = r.random()
            if roll < 0.08:
                px[x, y] = shade((100, 96, 92), r.randint(-8, 8)) + (255,)
            elif roll > 0.92:
                px[x, y] = shade((78, 56, 36), r.randint(-6, 6)) + (255,)
    save(img, "crafted_soil")


def glass(name, dye):
    body = mix(dye, (255, 255, 255), 0.55)
    frame = shade(dye, -60)
    img = Image.new("RGBA", (16, 16))
    px = img.load()
    for y in range(16):
        for x in range(16):
            if x in (0, 15) or y in (0, 15):
                px[x, y] = frame + (255,)
            else:
                px[x, y] = body + (110,)
    save(img, name)


def glue():
    img = speckle("glue", (150, 110, 60), 14)
    px = img.load()
    r = rng("glue_bubbles")
    for _ in range(6):
        x, y = r.randrange(14), r.randrange(14)
        px[x, y] = px[x + 1, y + 1] = (196, 156, 92, 255)
    save(img, "glue")


def meat_skin():
    img = speckle("meat_skin", (190, 86, 86), 12)
    px = img.load()
    r = rng("meat_fat")
    for y in range(16):
        for x in range(16):
            if r.random() < 0.07:
                px[x, y] = (226, 170, 160, 255)
    save(img, "meat_skin")


def meat_bone():
    img = Image.new("RGBA", (16, 16), (232, 224, 200, 255))
    px = img.load()
    r = rng("meat_bone")
    for y in range(16):
        for x in range(16):
            px[x, y] = shade((232, 224, 200), r.randint(-6, 6)) + (255,)
    for y in range(6, 10):
        for x in range(6, 10):
            px[x, y] = (206, 186, 160, 255)
    save(img, "meat_bone")


def main():
    for metal in ("copper", "tin", "aluminum", "cobalt", "ardite"):
        ore(metal)
    for metal in ("iron", "gold", "copper", "tin", "aluminum", "cobalt"):
        gravel(metal)
    for metal in ("copper", "tin", "aluminum", "cobalt", "bronze", "alubrass", "ardite", "manyullyn", "alumite", "steel", "ender"):
        metal_block(metal)
    for variant, col in BRICKS.items():
        for kind in ("multi_brick", "multi_brick_fancy"):
            brick(kind, variant, col)
    for metal in ("copper", "tin", "aluminum", "bronze"):
        brick_metal(metal)
    crafted_soil()
    glass("glass", (190, 224, 228))
    for color, dye in DYES.items():
        glass(f"{color}_stained_clear_glass", dye)
    glue()
    meat_skin()
    meat_bone()


if __name__ == "__main__":
    main()
