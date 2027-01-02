"""Twilight Forust creature skins (64 x 64), drawn from palettes in code.
Run from the repository root: python mods/twilight_forust/art/paint_creatures.py
Writes content/assets/twilight_forust/textures/entity/<name>.png.
Atlas layout follows hooks/src/creature/render.rs: rows y 0-39 hold the head (0,0), body (16,16) and limbs,
rows y 40-47 hold the accessories (antlers, horns, tusks, beaks, ears, tail, staff), rows y 48-63 hold the legs."""
import random
from pathlib import Path

from PIL import Image

import preview

FILE = Path(__file__).resolve()
OUT = FILE.parents[1] / "content" / "assets" / "twilight_forust" / "textures" / "entity"
SIZE = 64
EYE = (20, 20, 24)
HEAD_TOP = (8, 0, 16, 8)
BELLY = (20, 20, 28, 32)

PALETTES = {
    "bighorn": ((150, 130, 110), (96, 80, 66), (210, 196, 170), (236, 226, 200)),
    "boar": ((120, 84, 66), (74, 50, 40), (236, 220, 210), (240, 236, 220)),
    "mobile_firefly": ((70, 80, 40), (36, 42, 20), (190, 250, 100), (190, 250, 100)),
    "death_tome": ((120, 40, 40), (70, 20, 20), (230, 200, 120), (230, 200, 120)),
    "deer": ((164, 116, 74), (110, 74, 44), (240, 232, 214), (120, 90, 60)),
    "tiny_bird": ((120, 180, 210), (70, 120, 160), (240, 210, 80), (240, 160, 40)),
    "raven": ((30, 30, 38), (14, 14, 20), (80, 80, 96), (220, 180, 60)),
    "penguin": ((40, 40, 48), (235, 235, 240), (240, 160, 40), (240, 160, 40)),
    "squirrel": ((150, 96, 60), (100, 60, 36), (220, 190, 150), (100, 60, 36)),
    "bunny": ((200, 180, 160), (150, 128, 110), (240, 214, 200), (240, 214, 200)),
    "redcap": ((120, 150, 92), (70, 90, 56), (180, 40, 40), (60, 50, 40)),
    "redcap_sapper": ((110, 140, 84), (66, 84, 52), (200, 60, 30), (60, 50, 40)),
    "kobold": ((96, 120, 110), (54, 72, 66), (230, 190, 60), (230, 190, 60)),
    "hostile_wolf": ((110, 110, 118), (66, 66, 74), (210, 60, 60), (210, 60, 60)),
    "mist_wolf": ((170, 190, 200), (110, 128, 140), (120, 220, 240), (120, 220, 240)),
    "hedge_spider": ((80, 110, 60), (44, 64, 36), (200, 230, 90), (200, 230, 90)),
    "swarm_spider": ((90, 70, 60), (50, 38, 34), (200, 90, 60), (200, 90, 60)),
    "king_spider": ((70, 56, 86), (40, 30, 52), (230, 160, 240), (230, 160, 240)),
    "mosquito_swarm": ((150, 150, 140), (90, 90, 84), (200, 60, 60), (200, 60, 60)),
    "skeleton_druid": ((214, 208, 190), (150, 144, 128), (80, 200, 110), (80, 200, 110)),
    "wraith": ((180, 200, 220), (100, 116, 140), (120, 180, 255), (120, 180, 255)),
    "minotaur": ((110, 84, 62), (66, 48, 36), (230, 214, 186), (150, 120, 96)),
    "naga": ((76, 118, 84), (44, 70, 52), (222, 200, 96), (150, 128, 66)),
    "naga_segment": ((76, 118, 84), (44, 70, 52), (222, 200, 96), (150, 128, 66)),
    "maze_slime": ((120, 150, 130), (70, 96, 84), (150, 190, 170), (150, 190, 170)),
    "slime_beetle": ((90, 200, 120), (40, 120, 70), (120, 230, 150), (120, 230, 150)),
    "fire_beetle": ((60, 40, 36), (30, 20, 20), (240, 120, 30), (240, 120, 30)),
    "pinch_beetle": ((70, 70, 50), (40, 40, 30), (200, 170, 70), (200, 170, 70)),
    "tower_golem": ((150, 140, 120), (90, 84, 70), (200, 190, 150), (200, 190, 150)),
    "towerwood_borer": ((110, 90, 60), (60, 48, 30), (230, 200, 120), (230, 200, 120)),
    "tower_broodling": ((140, 120, 90), (80, 66, 46), (220, 80, 60), (220, 80, 60)),
    "boggard": ((100, 140, 80), (60, 84, 44), (190, 220, 120), (190, 220, 120)),
    "loyal_zombie": ((70, 110, 90), (40, 64, 52), (200, 40, 40), (60, 50, 40)),
}

CAP = {"redcap", "redcap_sapper"}
SPIDERS = {"hedge_spider", "swarm_spider", "king_spider", "slime_beetle", "fire_beetle", "pinch_beetle", "towerwood_borer", "tower_broodling"}
BIRDS = {"raven", "tiny_bird", "penguin", "mobile_firefly"}


def shade(color, rng, spread=10):
    return tuple(max(0, min(255, c + rng.randint(-spread, spread))) for c in color)


def fill(px, box, color, rng):
    x0, y0, x1, y1 = box
    for x in range(x0, x1):
        for y in range(y0, y1):
            px[x, y] = shade(color, rng, 4) + (255,)


def paint(name, base, dark, accent, trim):
    rng = random.Random(name)
    image = Image.new("RGBA", (SIZE, SIZE), (0, 0, 0, 0))
    px = image.load()
    light = tuple(min(255, c + 26) for c in base)
    shadow = tuple(int(c * 0.62) for c in dark)
    for x in range(SIZE):
        for y in range(SIZE):
            color = dark if y >= 48 else accent if y >= 40 else base
            px[x, y] = shade(color, rng, 4) + (255,)
    head_tone = {"top": accent if name in CAP else dark, "bottom": shadow, "front": base, "left": shadow, "right": shadow, "back": shadow}
    for face, box in faces(0, 0, 8, 8, 8).items():
        fill(px, box, head_tone[face], rng)
    body_tone = {"top": light, "bottom": shadow, "front": base, "left": shadow, "right": shadow, "back": shadow}
    for face, box in faces(16, 16, 8, 12, 4).items():
        fill(px, box, body_tone[face], rng)
    fill(px, (BELLY[0], BELLY[1] + 8, BELLY[2], BELLY[3]), trim, rng)
    for ex in (9, 13):
        for x in (ex, ex + 1):
            for y in (10, 11):
                px[x, y] = EYE + (255,)
        px[ex, 10] = (235, 235, 230, 255)
    for x in range(10, 14):
        px[x, 14] = EYE + (255,)
    px[11, 12] = shadow + (255,)
    px[12, 12] = shadow + (255,)
    if name in CAP:
        for y in range(HEAD_TOP[1], HEAD_TOP[3]):
            for x in range(HEAD_TOP[0], HEAD_TOP[2]):
                px[x, y] = shade(accent, rng) + (255,)
    if name in SPIDERS:
        for x in (9, 11, 13, 15):
            px[x, 10] = trim + (255,)
            px[x, 11] = EYE + (255,)
        for x in range(10, 14):
            px[x, 14] = EYE + (255,)
    if name in BIRDS:
        px[11, 12] = trim + (255,)
        px[12, 12] = trim + (255,)
    if name == "boar":
        fill(px, (10, 12, 14, 14), (232, 200, 186), rng)
        px[11, 13] = EYE + (255,)
        px[12, 13] = EYE + (255,)
        px[10, 14] = (240, 236, 220, 255)
        px[13, 14] = (240, 236, 220, 255)
    image.save(OUT / f"{name}.png")


NAGA = {"naga": 12, "naga_segment": 8}
GREEN = (70, 120, 80)
DARK = (36, 64, 44)
PALE = (214, 200, 140)
GOLD = (240, 200, 40)
TONGUE = (200, 40, 60)


def faces(tx, ty, w, h, d):
    return {
        "top": (tx + d, ty, tx + d + w, ty + d),
        "bottom": (tx + d + w, ty, tx + d + 2 * w, ty + d),
        "right": (tx, ty + d, tx + d, ty + d + h),
        "front": (tx + d, ty + d, tx + d + w, ty + d + h),
        "left": (tx + d + w, ty + d, tx + 2 * d + w, ty + d + h),
        "back": (tx + 2 * d + w, ty + d, tx + 2 * d + 2 * w, ty + d + h),
    }


def scale_at(x, y, rng):
    if (x + (y // 2) * 2) % 4 == 0:
        return shade(DARK, rng, 4)
    return shade(GREEN, rng, 6)


def naga(name, depth):
    rng = random.Random(name)
    image = Image.new("RGBA", (SIZE, SIZE), (0, 0, 0, 0))
    px = image.load()
    for x in range(SIZE):
        for y in range(SIZE):
            px[x, y] = scale_at(x, y, rng) + (255,)
    for face, (x0, y0, x1, y1) in faces(16, 16, 8, 8, depth).items():
        for x in range(x0, x1):
            for y in range(y0, y1):
                px[x, y] = (shade(PALE, rng, 8) if face == "bottom" else scale_at(x, y, rng)) + (255,)
    for face, (x0, y0, x1, y1) in faces(0, 0, 8, 8, 8).items():
        for x in range(x0, x1):
            for y in range(y0, y1):
                px[x, y] = (shade(DARK, rng, 4) if face == "top" else scale_at(x, y, rng)) + (255,)
    for x in (9, 13):
        for y in (9,):
            px[x, y] = DARK + (255,)
    for x in (9, 13):
        px[x, 10] = GOLD + (255,)
        px[x, 11] = GOLD + (255,)
    for x in (10, 14):
        px[x, 10] = EYE + (255,)
        px[x, 11] = EYE + (255,)
    for x in (10, 13):
        px[x, 13] = EYE + (255,)
    for x in range(9, 15):
        px[x, 12] = DARK + (255,)
    for x, y in ((11, 14), (12, 14), (11, 15), (13, 15)):
        px[x, y] = TONGUE + (255,)
    image.save(OUT / f"{name}.png")


WOOL = (232, 228, 218)
RAM_HEAD = (120, 96, 80)
HORN = (176, 152, 116)
HOOF = (80, 64, 52)
SCALE = (72, 104, 62)
SCALE_DARK = (48, 72, 42)
JAW = (214, 200, 160)
TEETH = (240, 236, 220)
FRILL = (200, 84, 44)
GOLD_EYE = (240, 200, 40)
RED = (170, 40, 36)
LEG_BROWN = (90, 58, 40)
BULL = (130, 96, 70)
SPOT = (240, 240, 236)
BONE = (214, 208, 190)
ROBE = (70, 40, 90)
CAPE = (30, 20, 40)
GOLD = (196, 160, 50)
STAFF = (100, 70, 40)
GLOW = (120, 255, 160)
FLESH = (60, 40, 70)
TENT = (90, 60, 110)
GHAST = (236, 236, 236)
GHAST_TENT = (210, 210, 210)
PALE_GHAST = (238, 232, 244)
PALE_TENT = (206, 198, 218)
BOMB = (60, 50, 60)
TEETH_DARK = (40, 30, 30)

BOSS_PAINT = {
    "quest_ram": ([WOOL, RAM_HEAD] + [HORN] * 6 + [HOOF] * 4, [(1, 1, 2, EYE), (1, 4, 2, EYE), (1, 2, 5, EYE), (1, 3, 5, EYE)]),
    "hydra": ([SCALE, SCALE_DARK, SCALE_DARK, SCALE], []),
    "hydra_head": (
        [SCALE, SCALE, JAW, FRILL],
        [(1, 2, 2, GOLD_EYE), (1, 7, 2, GOLD_EYE), (2, 1, 0, TEETH), (2, 3, 0, TEETH), (2, 5, 0, TEETH), (2, 7, 0, TEETH)],
    ),
    "minoshroom": (
        [RED, LEG_BROWN, LEG_BROWN, LEG_BROWN, LEG_BROWN, BULL, HORN, HORN, JAW, SPOT, SPOT, SPOT],
        [(0, 2, 2, SPOT), (0, 6, 4, SPOT), (0, 3, 7, SPOT), (5, 2, 3, EYE), (5, 5, 3, EYE), (5, 3, 6, EYE), (5, 4, 6, EYE), (8, 1, 1, EYE), (8, 2, 1, EYE)],
    ),
    "lich": (
        [BONE, GOLD, ROBE, CAPE, ROBE, ROBE, STAFF],
        [(0, 2, 3, GLOW), (0, 5, 3, GLOW)],
    ),
    "tower_boss": (
        [FLESH] + [TENT] * 8,
        [(0, u, v, EYE) for u in (3, 4, 11, 12) for v in (4, 5)] + [(0, u, 10, EYE) for u in range(5, 11)],
    ),
    "tower_ghast": (
        [PALE_GHAST] + [PALE_TENT] * 8,
        [(0, u, v, EYE) for u in (3, 4, 11, 12) for v in (4, 5)] + [(0, u, 10, EYE) for u in range(5, 11)],
    ),
    "mini_ghast": ([GHAST] + [GHAST_TENT] * 4, [(0, 2, 2, EYE), (0, 5, 2, EYE), (0, 2, 5, EYE), (0, 5, 5, EYE)]),
    "lich_minion": ([BONE, ROBE, ROBE, ROBE], [(0, 1, 2, GLOW), (0, 4, 2, GLOW)]),
    "lich_bolt": ([GLOW], []),
    "lich_bomb": ([BOMB], []),
    "hydra_mortar": ([FRILL], []),
}


def net(tex, size):
    return {face: tuple(int(v) for v in box) for face, box in preview.faces([int(t) for t in tex], [int(s) for s in size]).items()}


def boss(name, boxes, colors, marks):
    assert len(colors) == len(boxes), (name, len(colors), len(boxes))
    rng = random.Random(name)
    image = Image.new("RGBA", (SIZE, SIZE), (0, 0, 0, 0))
    px = image.load()
    for (_, _, size, tex), base in zip(boxes, colors):
        dark = tuple(int(c * 0.62) for c in base)
        light = tuple(min(255, c + 26) for c in base)
        tone = {"top": light, "bottom": dark, "front": base, "left": dark, "right": dark, "back": dark}
        for face, box in net(tex, size).items():
            fill(px, box, tone[face], rng)
    for index, u, v, color in marks:
        x0, y0, _, _ = net(boxes[index][3], boxes[index][2])["front"]
        px[x0 + u, y0 + v] = color + (255,)
    image.save(OUT / f"{name}.png")


def paint_bosses():
    boxes = dict(preview.creatures())
    for name, (colors, marks) in BOSS_PAINT.items():
        boss(name, boxes[name], colors, marks)


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    paint_bosses()
    for name, (base, dark, accent, trim) in PALETTES.items():
        if name in NAGA:
            naga(name, NAGA[name])
        else:
            paint(name, base, dark, accent, trim)


if __name__ == "__main__":
    main()
