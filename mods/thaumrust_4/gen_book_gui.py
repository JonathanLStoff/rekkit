import os
import random

from PIL import Image, ImageDraw

HERE = os.path.dirname(os.path.abspath(__file__))
GUI = os.path.join(HERE, "content", "assets", "thaumrust_4", "textures", "gui")

NIGHT = (14, 12, 34)
NIGHT_EDGE = (44, 36, 84)
BRASS = (176, 138, 62)
BRASS_DARK = (92, 66, 28)
PARCH = (226, 205, 152)
PARCH_DARK = (168, 136, 88)
PARCH_LINE = (118, 88, 50)
INK = (46, 30, 16)
STAR = (235, 235, 255)
MARK_LINE = (240, 240, 250)
CLEAR = (0, 0, 0, 0)


def starry(rng):
    img = Image.new("RGBA", (256, 230), NIGHT + (255,))
    draw = ImageDraw.Draw(img)
    for _ in range(140):
        x, y = rng.randint(2, 253), rng.randint(2, 227)
        v = rng.randint(90, 255)
        draw.point((x, y), fill=(v, v, min(255, v + 20), 255))
    for _ in range(12):
        x, y = rng.randint(6, 249), rng.randint(6, 223)
        draw.line([x - 2, y, x + 2, y], fill=STAR + (255,))
        draw.line([x, y - 2, x, y + 2], fill=STAR + (255,))
    draw.rectangle([0, 0, 255, 229], outline=BRASS_DARK + (255,), width=3)
    draw.rectangle([3, 3, 252, 226], outline=BRASS + (255,), width=2)
    draw.rectangle([6, 6, 249, 223], outline=NIGHT_EDGE + (255,), width=1)
    return img


def book(rng):
    img = Image.new("RGBA", (256, 181), CLEAR)
    draw = ImageDraw.Draw(img)
    draw.rectangle([0, 0, 255, 180], fill=BRASS_DARK + (255,))
    for side in ((4, 4, 124, 176), (132, 4, 252, 176)):
        draw.rectangle(side, fill=PARCH + (255,))
        x0, y0, x1, y1 = side
        for _ in range(60):
            x, y = rng.randint(x0 + 2, x1 - 2), rng.randint(y0 + 2, y1 - 2)
            draw.point((x, y), fill=PARCH_DARK + (255,))
        draw.line([x0 + 6, y0 + 8, x1 - 6, y0 + 8], fill=PARCH_LINE + (255,))
        for row in range(y0 + 20, y1 - 10, 12):
            draw.line([x0 + 8, row, x1 - 8, row], fill=INK + (90,))
    draw.line([128, 4, 128, 176], fill=PARCH_DARK + (255,), width=2)
    return img


def marks():
    img = Image.new("RGBA", (128, 64), CLEAR)
    draw = ImageDraw.Draw(img)
    ring = {"outline": MARK_LINE + (255,), "width": 2}
    draw.ellipse([1, 1, 24, 24], fill=NIGHT_EDGE + (255,), **ring)
    draw.rectangle([27, 1, 52, 26], fill=NIGHT_EDGE + (255,), outline=MARK_LINE + (255,), width=2)
    draw.rectangle([53, 1, 78, 26], fill=(40, 40, 40, 255), outline=(120, 120, 130, 255), width=2)
    draw.line([56, 8, 75, 19], fill=(120, 120, 130, 255), width=2)
    draw.rectangle([1, 27, 22, 48], fill=BRASS + (255,), outline=BRASS_DARK + (255,), width=2)
    draw.rectangle([25, 27, 46, 48], fill=PARCH_DARK + (255,), outline=BRASS_DARK + (255,), width=2)
    draw.polygon([(55, 46), (58, 36), (61, 46)], fill=STAR + (255,))
    draw.polygon([(75, 36), (78, 46), (81, 36)], fill=STAR + (255,))
    draw.polygon([(92, 40), (100, 34), (100, 46)], fill=STAR + (255,))
    draw.polygon([(124, 40), (116, 34), (116, 46)], fill=STAR + (255,))
    return img


def main():
    rng = random.Random(4)
    os.makedirs(GUI, exist_ok=True)
    starry(rng).save(os.path.join(GUI, "book_browser.png"))
    book(rng).save(os.path.join(GUI, "book_pages.png"))
    marks().save(os.path.join(GUI, "book_marks.png"))


if __name__ == "__main__":
    main()
