import random
from pathlib import Path

from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parents[1]
ITEM = ROOT / "content/assets/tconstruct/textures/item"
EQUIP = ROOT / "content/assets/tconstruct/textures/entity/equipment/humanoid"

PLANK = (168, 124, 74, 255)
PLANK_DARK = (120, 84, 48, 255)
PLANK_LIGHT = (196, 152, 98, 255)
NAIL = (92, 92, 96, 255)
CLEAR = (0, 0, 0, 0)

SHAPES = {
    "helmet": [(3, 4, 12, 6), (2, 6, 3, 11), (12, 6, 13, 11), (4, 6, 11, 7)],
    "chestplate": [(2, 2, 5, 14), (10, 2, 13, 14), (5, 2, 10, 5), (5, 9, 10, 11)],
    "leggings": [(3, 2, 12, 5), (3, 5, 7, 14), (9, 5, 12, 14), (7, 9, 9, 10)],
    "boots": [(2, 9, 7, 14), (9, 9, 14, 14), (2, 5, 7, 9), (9, 5, 14, 9)],
}


def item_icon(name, rects):
    img = Image.new("RGBA", (16, 16), CLEAR)
    draw = ImageDraw.Draw(img)
    for x0, y0, x1, y1 in rects:
        draw.rectangle([x0, y0, x1 - 1, y1 - 1], fill=PLANK)
        for y in range(y0, y1, 3):
            draw.line([(x0, y), (x1 - 1, y)], fill=PLANK_DARK)
        draw.point((x0, y0), fill=PLANK_LIGHT)
        draw.point((x1 - 1, y1 - 1), fill=NAIL)
    img.save(ITEM / "armor" / f"wood_{name}.png")


def equipment_texture():
    rng = random.Random(1)
    img = Image.new("RGBA", (64, 32), PLANK)
    px = img.load()
    for x in range(64):
        for y in range(32):
            shade = rng.choice((0, 0, 0, 1))
            if shade:
                px[x, y] = PLANK_DARK if (x + y) % 7 else PLANK_LIGHT
    ImageDraw.Draw(img).line([(0, 16), (63, 16)], fill=PLANK_DARK)
    img.save(EQUIP / "wood.png")


def main():
    (ITEM / "armor").mkdir(parents=True, exist_ok=True)
    EQUIP.mkdir(parents=True, exist_ok=True)
    for name, rects in SHAPES.items():
        item_icon(name, rects)
    equipment_texture()


if __name__ == "__main__":
    main()
