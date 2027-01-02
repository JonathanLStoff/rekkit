import random
import sys
from pathlib import Path

from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "content/assets/thaumrust_4/textures/gui"

PLANKS = [(138, 102, 58), (122, 88, 48), (150, 116, 70)]
SEAM = (66, 46, 26)
BRASS = (196, 150, 64)
BRASS_HI = (240, 206, 128)
BRASS_LO = (100, 66, 24)
WELL = (30, 22, 18)
WELL_EDGE = (12, 8, 6)
VIOLET = (120, 70, 190)
VIOLET_DIM = (64, 36, 104)

MANIPULATOR = {
    "name": "focal_manipulator",
    "size": (190, 234),
    "slots": [(80, 40)],
    "wells": [(40, 6, 110, 24), (40, 54, 112, 86), (46, 86, 100, 12)],
}
BORE = {
    "name": "arcane_bore",
    "size": (176, 141),
    "slots": [(26, 18), (74, 18)],
    "inventory": None,
    "wells": [(104, 6, 66, 52), (6, 56, 164, 82)],
}
DECONSTRUCTION = {
    "name": "deconstruction_table",
    "size": (176, 166),
    "slots": [(64, 16)],
    "inventory": None,
    "wells": [(91, 13, 13, 50), (62, 46, 20, 20)],
}
ARCANE_SPA = {
    "name": "arcane_spa",
    "size": (176, 166),
    "slots": [(80, 40)],
    "inventory": None,
    "wells": [(39, 15, 18, 50), (98, 18, 60, 20)],
}
INVENTORY = [(8 + 18 * i, 59 + 18 * j) for j in range(3) for i in range(9)] + [
    (8 + 18 * i, 117) for i in range(9)
]
LOW_INVENTORY = [(8 + 18 * i, 84 + 18 * j) for j in range(3) for i in range(9)] + [
    (8 + 18 * i, 142) for i in range(9)
]
BORE["inventory"] = INVENTORY
DECONSTRUCTION["inventory"] = LOW_INVENTORY
ARCANE_SPA["inventory"] = LOW_INVENTORY


def planks(img, seed):
    rng = random.Random(seed)
    w, h = img.size
    px = img.load()
    board = 16
    for top in range(0, h, board):
        tone = PLANKS[rng.randrange(len(PLANKS))]
        for y in range(top, min(top + board, h)):
            for x in range(w):
                f = 0.9 + 0.2 * rng.random() if (x + y * 3) % 17 else 0.8
                px[x, y] = tuple(max(0, min(255, round(c * f))) for c in tone) + (255,)
        for x in range(w):
            if top + board - 1 < h:
                px[x, top + board - 1] = SEAM + (255,)


def brass_frame(d, box):
    x0, y0, x1, y1 = box
    d.rectangle([x0, y0, x1, y1], outline=BRASS_LO, width=1)
    d.rectangle([x0 + 1, y0 + 1, x1 - 1, y1 - 1], outline=BRASS, width=1)
    d.line([(x0 + 2, y0 + 2), (x1 - 2, y0 + 2)], fill=BRASS_HI)
    d.line([(x0 + 2, y0 + 2), (x0 + 2, y1 - 2)], fill=BRASS_HI)
    d.line([(x0 + 2, y1 - 2), (x1 - 2, y1 - 2)], fill=BRASS_LO)
    d.line([(x1 - 2, y0 + 2), (x1 - 2, y1 - 2)], fill=BRASS_LO)
    for cx, cy in ((x0 + 3, y0 + 3), (x1 - 3, y0 + 3), (x0 + 3, y1 - 3), (x1 - 3, y1 - 3)):
        d.point([(cx, cy)], fill=BRASS_HI)
        d.point([(cx + 1, cy + 1)], fill=BRASS_LO)


def well(d, box):
    x, y, w, h = box
    d.rectangle([x, y, x + w - 1, y + h - 1], fill=WELL, outline=WELL_EDGE)
    d.line([(x + 1, y + 1), (x + w - 2, y + 1)], fill=(0, 0, 0))
    d.line([(x + 1, y + 1), (x + 1, y + h - 2)], fill=(0, 0, 0))
    runes(d, x + w - 6, y + 4)


def runes(d, x, y):
    d.line([(x, y), (x + 2, y - 2), (x + 4, y)], fill=VIOLET_DIM)
    d.line([(x, y), (x + 2, y + 2), (x + 4, y)], fill=VIOLET_DIM)


def slot(d, x, y):
    fx, fy = x - 1, y - 1
    d.rectangle([fx, fy, fx + 17, fy + 17], fill=WELL, outline=WELL_EDGE)
    d.line([(fx + 1, fy + 16), (fx + 16, fy + 16)], fill=BRASS_HI)
    d.line([(fx + 16, fy + 1), (fx + 16, fy + 16)], fill=BRASS_HI)
    d.line([(fx + 1, fy + 1), (fx + 16, fy + 1)], fill=BRASS_LO)
    d.line([(fx + 1, fy + 1), (fx + 1, fy + 16)], fill=BRASS_LO)


def arcane_corners(d, w, h):
    for cx, cy in ((4, 4), (w - 5, 4), (4, h - 5), (w - 5, h - 5)):
        d.line([(cx, cy - 2), (cx + 2, cy), (cx, cy + 2), (cx - 2, cy), (cx, cy - 2)], fill=VIOLET)


def paint(spec, seed):
    w, h = spec["size"]
    img = Image.new("RGBA", (w, h), (0, 0, 0, 0))
    planks(img, seed)
    d = ImageDraw.Draw(img)
    brass_frame(d, (1, 1, w - 2, h - 2))
    arcane_corners(d, w, h)
    for box in spec["wells"]:
        well(d, box)
    for x, y in spec["slots"] + (spec.get("inventory") or []):
        slot(d, x, y)
    return img


def check(spec, img):
    px = img.load()
    for x, y in spec["slots"] + (spec.get("inventory") or []):
        assert px[x, y][:3] == BRASS_LO, (spec["name"], x, y, "frame edge")
        assert px[x + 15, y + 15][:3] == BRASS_HI or px[x + 15, y + 15][:3] == WELL_EDGE, (spec["name"], x, y, "frame far edge")
        assert px[x + 8, y + 8][:3] == WELL, (spec["name"], x, y, "slot well")
    return True


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    for seed, spec in enumerate((MANIPULATOR, BORE, DECONSTRUCTION, ARCANE_SPA), start=11):
        img = paint(spec, seed)
        check(spec, img)
        img.save(OUT / f"gui_{spec['name']}.png")
        print(OUT / f"gui_{spec['name']}.png", img.size)
    return 0


if __name__ == "__main__":
    sys.exit(main())
