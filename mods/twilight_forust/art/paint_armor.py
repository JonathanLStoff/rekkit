"""Twilight Forust worn armour layers (64x32 humanoid and leggings), drawn from palettes in code. Run: python mods/twilight_forust/art/paint_armor.py"""
from pathlib import Path

from PIL import Image, ImageDraw

FILE = Path(__file__).resolve()
OUT = FILE.parents[1] / "content/assets/twilight_forust/textures/entity/equipment"
DARK = (24, 18, 28, 255)
BELT = (60, 40, 24, 255)
MATS = {
    "naga": (56, 150, 118, 255),
    "ironwood": (112, 152, 164, 255),
    "fiery": (236, 96, 36, 255),
    "steeleaf": (120, 190, 90, 255),
}


def sh(c, f):
    return tuple(max(0, min(255, round(v * f))) for v in c[:3]) + (255,)


def plate(d, box, c):
    x0, y0, x1, y1 = box
    d.rectangle(box, fill=c, outline=DARK)
    d.line([(x0 + 1, y0 + 1), (x1 - 1, y0 + 1)], fill=sh(c, 1.3))
    d.line([(x0 + 1, y1 - 1), (x1 - 1, y1 - 1)], fill=sh(c, 0.6))


def pattern(d, name, box, c):
    x0, y0, x1, y1 = box
    if name == "naga":
        for x in range(x0 + 2, x1, 4):
            for y in range(y0 + 2, y1, 4):
                d.point([(x, y), (x + 1, y + 1)], fill=sh(c, 1.35))
    elif name == "ironwood":
        for x in range(x0 + 2, x1, 3):
            d.line([(x, y0 + 1), (x, y1 - 1)], fill=sh(c, 0.75))
    elif name == "fiery":
        for x in range(x0 + 2, x1 - 2, 4):
            d.polygon([(x, y1 - 1), (x + 1, y1 - 4), (x + 2, y1 - 1)], fill=sh(c, 1.45))
    elif name == "steeleaf":
        for x in range(x0 + 1, x1, 4):
            d.line([(x, y1 - 1), (x + 3, y0 + 1)], fill=sh(c, 1.3))


def humanoid(name):
    c = MATS[name]
    img = Image.new("RGBA", (64, 32), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)
    plate(d, (0, 0, 31, 15), c)
    pattern(d, name, (0, 0, 31, 15), c)
    plate(d, (16, 16, 55, 31), c)
    pattern(d, name, (16, 16, 55, 31), c)
    d.line([(16, 24), (39, 24)], fill=BELT)
    plate(d, (0, 16, 15, 31), c)
    return img


def leggings(name):
    c = MATS[name]
    img = Image.new("RGBA", (64, 32), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)
    plate(d, (16, 16, 39, 31), c)
    pattern(d, name, (16, 16, 39, 31), c)
    d.line([(16, 20), (39, 20)], fill=BELT)
    plate(d, (0, 16, 15, 31), c)
    pattern(d, name, (0, 16, 15, 31), c)
    plate(d, (40, 16, 55, 31), c)
    pattern(d, name, (40, 16, 55, 31), c)
    return img


def main():
    for layer in ("humanoid", "humanoid_leggings"):
        (OUT / layer).mkdir(parents=True, exist_ok=True)
    for name in MATS:
        humanoid(name).save(OUT / "humanoid" / f"{name}.png")
        leggings(name).save(OUT / "humanoid_leggings" / f"{name}.png")
    print(f"armour layers {len(MATS) * 2}")


if __name__ == "__main__":
    main()
