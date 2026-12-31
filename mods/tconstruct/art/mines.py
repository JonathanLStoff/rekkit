import os

from PIL import Image, ImageDraw

ROOT = os.path.normpath(os.path.join(os.path.dirname(__file__), ".."))
BLOCKS = os.path.join(ROOT, "content", "assets", "tconstruct", "textures", "block")

RIM = (58, 52, 46, 255)
PLATE = (120, 112, 104, 255)
PLATE_LIGHT = (146, 138, 128, 255)
WARN = (176, 40, 34, 255)

SLIME = (96, 178, 92, 255)
SLIME_DARK = (58, 126, 62, 255)
SLIME_LIGHT = (150, 214, 130, 255)
FUSE = (214, 190, 120, 255)


def paint_landmine():
    img = Image.new("RGBA", (16, 16), (0, 0, 0, 0))
    draw = ImageDraw.Draw(img)
    draw.rectangle([0, 0, 15, 15], fill=RIM)
    draw.rectangle([1, 1, 14, 14], fill=PLATE)
    for x in range(1, 15, 3):
        draw.line([(x, 1), (x, 14)], fill=PLATE_LIGHT)
    draw.rectangle([6, 6, 9, 9], fill=WARN)
    draw.point([(7, 7)], fill=(230, 90, 70, 255))
    return img


def paint_slime_explosive():
    img = Image.new("RGBA", (16, 16), SLIME)
    draw = ImageDraw.Draw(img)
    draw.rectangle([0, 0, 15, 0], fill=SLIME_DARK)
    draw.rectangle([0, 15, 15, 15], fill=SLIME_DARK)
    draw.rectangle([0, 0, 0, 15], fill=SLIME_DARK)
    draw.rectangle([15, 0, 15, 15], fill=SLIME_DARK)
    draw.rectangle([3, 3, 5, 5], fill=SLIME_LIGHT)
    draw.rectangle([9, 9, 12, 12], fill=SLIME_DARK)
    draw.rectangle([7, 4, 8, 11], fill=FUSE)
    draw.point([(7, 3)], fill=(240, 120, 60, 255))
    return img


if __name__ == "__main__":
    os.makedirs(BLOCKS, exist_ok=True)
    for name, painter in (("landmine.png", paint_landmine), ("slime_explosive.png", paint_slime_explosive)):
        out = os.path.join(BLOCKS, name)
        painter().save(out)
        print(out)
