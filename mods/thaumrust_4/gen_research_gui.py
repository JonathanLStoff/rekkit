import os
import random

from PIL import Image, ImageDraw

OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "content", "assets", "thaumrust_4", "textures", "gui", "research_table.png")
SIZE = 255
WOOD = (96, 62, 34)
WOOD_DARK = (58, 36, 19)
PARCH = (222, 201, 150)
PARCH_EDGE = (120, 92, 52)
SLOT = (44, 28, 15)
SLOT_LIGHT = (140, 104, 62)
INK = (30, 20, 12)


def planks(draw, rng):
    for y in range(0, SIZE, 14):
        shade = tuple(max(0, c + rng.randint(-8, 8)) for c in WOOD)
        draw.rectangle([0, y, SIZE - 1, y + 13], fill=shade)
        draw.line([0, y + 13, SIZE - 1, y + 13], fill=WOOD_DARK)
        for _ in range(3):
            x = rng.randint(0, SIZE - 1)
            draw.line([x, y + 3, x + rng.randint(10, 40), y + 3], fill=WOOD_DARK)


def parchment(img, rng):
    box = (94, 8, 243, 157)
    layer = Image.new("RGB", (box[2] - box[0] + 1, box[3] - box[1] + 1), PARCH)
    px = layer.load()
    for x in range(layer.width):
        for y in range(layer.height):
            n = rng.randint(-10, 10)
            r, g, b = px[x, y]
            edge = min(x, y, layer.width - 1 - x, layer.height - 1 - y)
            fade = -18 if edge < 6 else 0
            px[x, y] = (max(0, r + n + fade), max(0, g + n + fade), max(0, b + n + fade))
    img.paste(layer, (box[0], box[1]))
    ImageDraw.Draw(img).rectangle(box, outline=PARCH_EDGE)


def slot(draw, x, y):
    draw.rectangle([x, y, x + 17, y + 17], fill=SLOT)
    draw.line([x, y + 17, x + 17, y + 17], fill=SLOT_LIGHT)
    draw.line([x + 17, y, x + 17, y + 17], fill=SLOT_LIGHT)


def panel(draw, box):
    draw.rectangle(box, fill=(70, 46, 25), outline=WOOD_DARK)


def atlas(img):
    base = 158
    cells = [
        ((70, 58, 40), (30, 20, 12), 0),
        ((210, 170, 80), (110, 70, 20), 16),
        ((240, 240, 235), (80, 80, 80), 32),
        ((250, 250, 250), (120, 120, 120), 48),
    ]
    draw = ImageDraw.Draw(img)
    for fill, rim, x in cells:
        draw.ellipse([x + 1, base + 1, x + 14, base + 14], fill=fill, outline=rim)


def main():
    rng = random.Random(7)
    img = Image.new("RGB", (SIZE, SIZE), WOOD)
    draw = ImageDraw.Draw(img)
    planks(draw, rng)
    parchment(img, rng)
    draw = ImageDraw.Draw(img)
    panel(draw, [8, 36, 92, 124])
    panel(draw, [0, 116, 255, 157])
    slot(draw, 13, 9)
    slot(draw, 69, 9)
    panel(draw, [40, 166, 215, 255])
    for row in range(3):
        for col in range(9):
            slot(draw, 47 + col * 18, 174 + row * 18)
    for col in range(9):
        slot(draw, 47 + col * 18, 232)
    draw.polygon([(34, 121), (27, 125), (34, 129)], fill=PARCH_EDGE)
    draw.polygon([(68, 121), (75, 125), (68, 129)], fill=PARCH_EDGE)
    draw.rounded_rectangle([34, 138, 66, 155], radius=4, fill=(150, 108, 48), outline=INK)
    atlas(img)
    os.makedirs(os.path.dirname(OUT), exist_ok=True)
    img.save(OUT)
    print(OUT)


if __name__ == "__main__":
    main()
