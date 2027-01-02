import os
import random
from PIL import Image

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "content", "assets", "mystcraft", "textures")
PAPER = (240, 230, 200, 255)
INK_EDGE = (90, 60, 30, 255)


def blank():
    return Image.new("RGBA", (16, 16), (0, 0, 0, 0))


def speckle(im, base, specks, seed, density=0.18):
    rng = random.Random(seed)
    px = im.load()
    for y in range(16):
        for x in range(16):
            px[x, y] = base
            if rng.random() < density:
                px[x, y] = specks[rng.randrange(len(specks))]
    return im


def border(im, col):
    px = im.load()
    for i in range(16):
        for p in ((i, 0), (i, 15), (0, i), (15, i)):
            px[p] = col
    return im


def page():
    im = blank()
    d = im.load()
    for y in range(1, 15):
        for x in range(3, 13):
            d[x, y] = PAPER
    for x in range(3, 13):
        d[x, 1] = INK_EDGE
        d[x, 14] = INK_EDGE
    for y in range(1, 15):
        d[3, y] = INK_EDGE
        d[12, y] = INK_EDGE
    sym = (70, 30, 100, 255)
    for (x, y) in [(6, 5), (7, 5), (8, 5), (5, 6), (9, 6), (5, 7), (9, 7), (6, 8), (8, 8), (7, 9), (7, 6), (7, 7), (7, 8)]:
        d[x, y] = sym
    for x in range(5, 11):
        d[x, 11] = (120, 110, 100, 255)
    for x in range(5, 10):
        d[x, 12] = (120, 110, 100, 255)
    return im


def vial():
    im = blank()
    d = im.load()
    cork = (150, 110, 60, 255)
    for x in range(6, 10):
        d[x, 0] = cork
        d[x, 1] = cork
    glass_edge = (150, 175, 190, 255)
    glass = (210, 225, 235, 110)
    ink = (30, 30, 40, 255)
    meniscus = (80, 80, 100, 255)
    for y in range(2, 5):
        d[7, y] = glass_edge
        d[8, y] = glass_edge
    for y in range(5, 15):
        for x in range(4, 12):
            d[x, y] = glass
    for x in range(5, 11):
        for y in range(9, 14):
            d[x, y] = ink
        d[x, 9] = meniscus
    for y in range(5, 15):
        d[4, y] = glass_edge
        d[11, y] = glass_edge
    for x in range(4, 12):
        d[x, 14] = glass_edge
    d[5, 4] = glass_edge
    d[10, 4] = glass_edge
    return im


def decay_item():
    im = speckle(blank(), (28, 14, 34, 255), [(110, 50, 150, 255), (70, 30, 100, 255), (150, 60, 60, 255)], 7, 0.22)
    return border(im, (60, 30, 80, 255))


def unstable_blue():
    return speckle(blank(), (12, 14, 40, 255), [(50, 70, 220, 255), (30, 45, 160, 255), (80, 110, 255, 255)], 11, 0.2)


def unstable_grey():
    return speckle(blank(), (58, 58, 64, 255), [(96, 96, 104, 255), (36, 36, 42, 255), (130, 130, 138, 255)], 13, 0.2)


def volcano():
    im = speckle(blank(), (60, 56, 58, 255), [(40, 36, 38, 255), (85, 80, 82, 255)], 3, 0.25)
    d = im.load()
    for y in range(5, 11):
        for x in range(5, 11):
            d[x, y] = (230, 110, 30, 255)
    for y in range(6, 10):
        for x in range(6, 10):
            d[x, y] = (255, 190, 60, 255)
    return border(im, (30, 28, 30, 255))


def desk_top():
    im = blank()
    d = im.load()
    wood = (150, 105, 60, 255)
    groove = (110, 75, 40, 255)
    for y in range(16):
        for x in range(16):
            d[x, y] = wood
    for y in (0, 5, 10, 15):
        for x in range(16):
            d[x, y] = groove
    for y in range(6, 9):
        for x in range(10, 14):
            d[x, y] = (30, 110, 60, 255)
    d[2, 7] = (30, 30, 40, 255)
    d[3, 7] = (30, 30, 40, 255)
    return im


def desk_bottom():
    im = blank()
    d = im.load()
    base = (110, 75, 45, 255)
    groove = (80, 52, 30, 255)
    for y in range(16):
        for x in range(16):
            d[x, y] = base
    for x in (0, 5, 10, 15):
        for y in range(16):
            d[x, y] = groove
    for x in range(16):
        d[x, 7] = (95, 62, 36, 255)
    return im


def linkmodder_face(kind):
    def fn():
        stone = (112, 112, 120, 255)
        im = speckle(blank(), stone, [(92, 92, 100, 255), (132, 132, 140, 255)], 11, 0.2)
        d = im.load()
        if kind == "front":
            for y in range(5, 11):
                for x in range(4, 12):
                    d[x, y] = (40, 30, 70, 255)
            for y in range(6, 10):
                for x in range(5, 11):
                    d[x, y] = (110, 80, 210, 255)
        elif kind == "top":
            for y in range(4, 12):
                for x in range(4, 12):
                    d[x, y] = (70, 60, 110, 255)
            for x in range(6, 10):
                d[x, 7] = (190, 150, 255, 255)
        elif kind == "bottom":
            for y in range(2, 14):
                for x in range(2, 14):
                    d[x, y] = (84, 84, 92, 255)
        else:
            for y in range(3, 13):
                d[7, y] = (80, 60, 130, 255)
                d[8, y] = (80, 60, 130, 255)
        return border(im, (60, 60, 68, 255))
    return fn


OUT = {
    "block/linkmodder_top.png": linkmodder_face("top"),
    "block/linkmodder_side.png": linkmodder_face("side"),
    "block/linkmodder_front.png": linkmodder_face("front"),
    "block/linkmodder_back.png": linkmodder_face("back"),
    "block/linkmodder_bottom.png": linkmodder_face("bottom"),
    "item/page.png": page,
    "item/vial.png": vial,
    "item/decay_block.png": decay_item,
    "block/unstable_blue.png": unstable_blue,
    "block/unstable_grey.png": unstable_grey,
    "block/volcanocontroller.png": volcano,
    "block/writing_desk_top.png": desk_top,
    "block/writing_desk_bottom.png": desk_bottom,
}

if __name__ == "__main__":
    for rel, fn in OUT.items():
        path = os.path.normpath(os.path.join(ROOT, rel))
        os.makedirs(os.path.dirname(path), exist_ok=True)
        fn().save(path)
        print(path)
    names = list(OUT)
    sheet = Image.new("RGBA", (len(names) * 96 + 8, 96), (128, 128, 128, 255))
    for i, rel in enumerate(names):
        im = Image.open(os.path.normpath(os.path.join(ROOT, rel))).convert("RGBA").resize((80, 80), Image.NEAREST)
        sheet.paste(im, (i * 96 + 8, 8), im)
    sheet.save(os.path.join(os.environ.get("TEMP", "."), "mystcraft_new_sheet.png"))
