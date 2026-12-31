from pathlib import Path
from PIL import Image

ROOT = Path(__file__).resolve().parent.parent
TEX = ROOT / "content" / "assets" / "compact_solrust" / "textures"
BLOCK = TEX / "block"
ITEM = TEX / "item"
HUMANOID = TEX / "entity" / "equipment" / "humanoid"

CLEAR = (0, 0, 0, 0)
BLUE = (24, 44, 96, 255)
CELL = (40, 84, 160, 255)
SHINE = (116, 164, 232, 255)
METAL = (176, 182, 192, 255)
METAL_DARK = (96, 102, 114, 255)
STEEL = (84, 90, 100, 255)
STEEL_LIGHT = (122, 128, 138, 255)
BLACK = (28, 28, 32, 255)

TIERS = {
    "low": {"prefix": "lv", "cells": 2, "accent": (196, 112, 58, 255), "accent_dark": (120, 64, 30, 255)},
    "medium": {"prefix": "mv", "cells": 3, "accent": (150, 222, 232, 255), "accent_dark": (70, 120, 130, 255)},
    "high": {"prefix": "hv", "cells": 4, "accent": (222, 186, 70, 255), "accent_dark": (120, 66, 150, 255)},
}


def blank():
    return Image.new("RGBA", (16, 16), CLEAR)


def top(cells):
    img = blank()
    px = img.load()
    period = 12 // cells
    for y in range(16):
        for x in range(16):
            if x in (0, 15) or y in (0, 15):
                px[x, y] = METAL_DARK
            elif x in (1, 14) or y in (1, 14):
                px[x, y] = METAL
            else:
                lx, ly = (x - 2) % period, (y - 2) % period
                if lx == period - 1 or ly == period - 1:
                    px[x, y] = METAL_DARK
                elif lx == 0 or ly == 0:
                    px[x, y] = SHINE
                else:
                    px[x, y] = CELL
    return img


def side(tier):
    img = blank()
    px = img.load()
    for y in range(16):
        for x in range(16):
            px[x, y] = STEEL
    for y in range(3):
        for x in range(1, 15):
            px[x, y] = BLUE if (x % 4) == 0 else CELL
    for x in range(16):
        px[x, 3] = METAL_DARK
    for x in range(1, 15):
        px[x, 7] = tier["accent"]
        px[x, 8] = tier["accent"]
        px[x, 9] = tier["accent_dark"]
    for x, y in ((1, 5), (14, 5), (1, 12), (14, 12)):
        px[x, y] = METAL
    return img


def bottom(tier):
    img = blank()
    px = img.load()
    for y in range(16):
        for x in range(16):
            px[x, y] = STEEL_LIGHT if x in (0, 15) or y in (0, 15) else STEEL
    for x, y in ((2, 2), (13, 2), (2, 13), (13, 13)):
        px[x, y] = METAL
    for y in range(4, 12):
        for x in range(4, 12):
            px[x, y] = METAL_DARK if x in (4, 11) or y in (4, 11) else BLACK
    for x in range(7, 9):
        for y in range(7, 9):
            px[x, y] = tier["accent"]
    return img


def hat(tier):
    img = blank()
    px = img.load()
    for y in range(1, 4):
        for x in range(4, 12):
            px[x, y] = SHINE if y == 1 else (CELL if (x + y) % 2 else BLUE)
    for x in range(7, 9):
        px[x, 4] = METAL_DARK
    rows = {
        5: (6, 9, STEEL_LIGHT),
        6: (5, 10, STEEL_LIGHT),
        7: (4, 11, STEEL),
        8: (4, 11, STEEL),
        9: (4, 11, tier["accent"]),
        10: (4, 11, tier["accent_dark"]),
        11: (3, 12, METAL_DARK),
        12: (2, 13, METAL_DARK),
        13: (2, 13, BLACK),
    }
    for y, (x0, x1, color) in rows.items():
        for x in range(x0, x1 + 1):
            px[x, y] = color
    return img


def paint(w, h, color_at):
    img = Image.new("RGBA", (w, h), CLEAR)
    for y in range(h):
        for x in range(w):
            img.putpixel((x, y), color_at(x, y))
    return img


def on_edge(i, cells):
    return i == 0 or i * cells // 8 != (i - 1) * cells // 8


def helmet_top(cells):
    return paint(8, 8, lambda x, y: METAL_DARK if on_edge(x, cells) or on_edge(y, cells) else CELL)


def helmet_side(tier):
    def color(x, y):
        if x in (0, 7) or y in (0, 7):
            return METAL_DARK
        if y in (3, 4):
            return tier["accent"]
        if y == 5:
            return tier["accent_dark"]
        return STEEL
    return paint(8, 8, color)


def helmet_front(tier):
    def color(x, y):
        if y == 0:
            return METAL_DARK
        if y == 1:
            return STEEL_LIGHT
        if y == 2:
            return tier["accent"]
        if y == 3:
            return tier["accent_dark"]
        if x in (0, 7):
            return STEEL
        return CLEAR
    return paint(8, 8, color)


def helmet_bottom():
    return paint(8, 8, lambda x, y: STEEL_LIGHT if x in (0, 7) or y in (0, 7) else STEEL)


def helmet(tier):
    img = Image.new("RGBA", (64, 32), CLEAR)
    faces = {
        (8, 0): helmet_top(tier["cells"]),
        (16, 0): helmet_bottom(),
        (0, 8): helmet_side(tier),
        (8, 8): helmet_front(tier),
        (16, 8): helmet_side(tier),
        (24, 8): helmet_side(tier),
    }
    for (x, y), face in faces.items():
        img.paste(face, (x, y))
    return img


def main():
    BLOCK.mkdir(parents=True, exist_ok=True)
    ITEM.mkdir(parents=True, exist_ok=True)
    HUMANOID.mkdir(parents=True, exist_ok=True)
    for name, tier in TIERS.items():
        top(tier["cells"]).save(BLOCK / f"{name}_voltage_solar_array_top.png")
        side(tier).save(BLOCK / f"{name}_voltage_solar_array_side.png")
        bottom(tier).save(BLOCK / f"{name}_voltage_solar_array_bottom.png")
        hat(tier).save(ITEM / f"{tier['prefix']}_solar_hat.png")
        helmet(tier).save(HUMANOID / f"{tier['prefix']}_solar_hat.png")


if __name__ == "__main__":
    main()
