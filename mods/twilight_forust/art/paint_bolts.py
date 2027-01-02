"""Twilight Forust thrown-bolt item sprites (16 x 16), drawn from palettes in code.
Run from the repository root: python mods/twilight_forust/art/paint_bolts.py
Writes content/assets/twilight_forust/textures/item/<name>.png for nature_bolt and tome_bolt."""
from pathlib import Path

from PIL import Image

OUT = Path(__file__).resolve().parents[1] / "content" / "assets" / "twilight_forust" / "textures" / "item"

WOOD = (120, 78, 40, 255)
WOOD_DARK = (84, 52, 26, 255)
LEAF = (88, 170, 70, 255)
LEAF_DARK = (44, 108, 44, 255)
LEAF_LIGHT = (150, 214, 110, 255)
COVER = (116, 36, 44, 255)
COVER_DARK = (72, 20, 28, 255)
PAGE = (236, 208, 142, 255)
PAGE_DARK = (176, 146, 92, 255)
GLYPH = (150, 96, 200, 255)


def nature_bolt():
    image = Image.new("RGBA", (16, 16), (0, 0, 0, 0))
    px = image.load()
    for t in range(9):
        x, y = 2 + t, 13 - t
        px[x, y] = WOOD
        px[x + 1, y] = WOOD_DARK
    for x, y in ((1, 14), (2, 14), (1, 15), (2, 15)):
        px[x, y] = WOOD_DARK
    for x, y in ((11, 2), (12, 2), (13, 3), (11, 3), (12, 3), (12, 4), (13, 4), (10, 3), (14, 2)):
        px[x, y] = LEAF
    for x, y in ((12, 2), (14, 2), (13, 2)):
        px[x, y] = LEAF_LIGHT
    for x, y in ((10, 4), (11, 4), (13, 5), (12, 5)):
        px[x, y] = LEAF_DARK
    return image


def tome_bolt():
    image = Image.new("RGBA", (16, 16), (0, 0, 0, 0))
    px = image.load()
    for x in range(3, 13):
        for y in range(4, 12):
            px[x, y] = COVER
    for x in range(3, 13):
        px[x, 4] = COVER_DARK
        px[x, 11] = COVER_DARK
    for y in range(5, 11):
        px[3, y] = COVER_DARK
        px[12, y] = COVER_DARK
        px[4, y] = PAGE
        px[11, y] = PAGE_DARK
    for x in range(5, 11):
        for y in range(5, 11):
            px[x, y] = PAGE
    for x, y in ((7, 6), (8, 6), (7, 7), (8, 7), (7, 8), (8, 8), (7, 9), (8, 9), (6, 7), (9, 7)):
        px[x, y] = GLYPH
    for y in range(5, 11):
        px[10, y] = PAGE_DARK
    return image


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    nature_bolt().save(OUT / "nature_bolt.png")
    tome_bolt().save(OUT / "tome_bolt.png")


if __name__ == "__main__":
    main()
