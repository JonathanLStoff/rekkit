import json
import math
import sys
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parent.parent
TEX = ROOT / "content" / "assets" / "tubestuff" / "textures"
BLOCK = TEX / "block"
ITEM = TEX / "item"
MAP = ROOT / "asset-map.json"

STONE = (128, 128, 134)
STONE_LT = (166, 166, 172)
STONE_DK = (84, 84, 92)
STONE_DP = (56, 56, 64)
INK = (22, 22, 28)
GOLD = (184, 138, 52)
GOLD_LT = (234, 196, 100)
GOLD_DK = (106, 72, 22)
HATCH = (34, 34, 42)
HATCH_LT = (72, 72, 84)
COPPER = (198, 112, 46)
COPPER_LT = (236, 158, 88)
COPPER_DK = (120, 56, 22)
WHITE_END = (246, 230, 206)
PLANK = (120, 76, 38)
PLANK_DK = (72, 42, 20)
GEAR = (206, 206, 214)
BLACK = (14, 12, 20)
RIM = (66, 62, 80)
VIOLET = (128, 64, 206)
VIOLET_LT = (196, 150, 255)
GLOW = (255, 96, 30)
GLOW_LT = (255, 212, 110)
TEAL = (30, 150, 150)
TEAL_LT = (96, 214, 204)
TEAL_DK = (14, 88, 94)
BRICK = (176, 138, 96)
BRICK_LT = (206, 170, 124)
BRICK_DK = (118, 88, 56)
BRICK_SEAM = (92, 66, 40)
RIVET_LT = (206, 210, 218)
RIVET_DK = (70, 74, 82)
PLATE = (150, 154, 162)
PLATE_LT = (190, 194, 202)
PLATE_DK = (100, 104, 112)
HOLE = (24, 20, 26)
STEEL = (120, 124, 134)
STEEL_DK = (60, 62, 70)
LED = (255, 200, 60)


def put(p, x, y, c):
    if 0 <= x < 16 and 0 <= y < 16:
        p[x, y] = c if len(c) == 4 else c + (255,)


def fill(p, x0, y0, x1, y1, c):
    for y in range(y0, y1 + 1):
        for x in range(x0, x1 + 1):
            put(p, x, y, c)


def bevel(p, lt, dk, x0=0, y0=0, x1=15, y1=15):
    for i in range(x0, x1 + 1):
        put(p, i, y0, lt)
        put(p, i, y1, dk)
    for i in range(y0, y1 + 1):
        put(p, x0, i, lt)
        put(p, x1, i, dk)


def frame(p, x0, y0, x1, y1, c):
    for x in range(x0, x1 + 1):
        put(p, x, y0, c)
        put(p, x, y1, c)
    for y in range(y0, y1 + 1):
        put(p, x0, y, c)
        put(p, x1, y, c)


def new(size=16):
    return Image.new("RGBA", (size, size), (0, 0, 0, 255))


def stone(p, base=STONE, lt=STONE_LT, dk=STONE_DK):
    fill(p, 0, 0, 15, 15, base)
    for y in range(16):
        for x in range(16):
            h = (x * 7 + y * 13 + x * y) % 11
            if h == 0:
                put(p, x, y, dk)
            elif h == 5:
                put(p, x, y, lt)
    bevel(p, lt, STONE_DP)


def rivets(p, c_lt, c_dk):
    for x, y in ((2, 2), (13, 2), (2, 13), (13, 13)):
        put(p, x, y, c_lt)
        put(p, x + 1, y + 1, c_dk)


def gear(p, cx, cy, c):
    for y in range(cy - 3, cy + 4):
        for x in range(cx - 3, cx + 4):
            d = (x - cx) ** 2 + (y - cy) ** 2
            if d <= 6:
                put(p, x, y, c)
    for dx, dy in ((0, -4), (0, 4), (-4, 0), (4, 0)):
        put(p, cx + dx, cy + dy, c)
    put(p, cx, cy, STONE_DP)


def buffer():
    im = new()
    p = im.load()
    fill(p, 0, 0, 15, 15, GOLD)
    bevel(p, GOLD_LT, GOLD_DK)
    frame(p, 2, 2, 13, 13, GOLD_DK)
    fill(p, 3, 3, 12, 12, HATCH)
    for k in range(-10, 11, 3):
        for y in range(3, 13):
            x = y + k
            if 3 <= x <= 12:
                put(p, x, y, HATCH_LT)
    frame(p, 3, 3, 12, 12, GOLD)
    return im


def crafting_top():
    im = new()
    p = im.load()
    fill(p, 0, 0, 15, 15, COPPER)
    bevel(p, COPPER_LT, COPPER_DK)
    for i in range(2, 14, 4):
        fill(p, i, 1, i, 14, COPPER_DK)
        fill(p, 1, i, 14, i, COPPER_DK)
    for y in range(2, 14, 4):
        for x in range(2, 14, 4):
            put(p, x, y, WHITE_END)
            put(p, x + 1, y, COPPER_LT)
    return im


def crafting_bottom():
    im = new()
    p = im.load()
    stone(p)
    return im


def crafting_side():
    im = new()
    p = im.load()
    stone(p)
    fill(p, 0, 0, 15, 4, PLANK)
    fill(p, 0, 4, 15, 4, PLANK_DK)
    for x in (4, 11):
        fill(p, x, 0, x, 3, PLANK_DK)
    bevel(p, PLANK, PLANK_DK, 0, 0, 15, 4)
    gear(p, 8, 10, GEAR)
    return im


def black_hole_chest():
    im = new()
    p = im.load()
    fill(p, 0, 0, 15, 15, BLACK)
    frame(p, 0, 0, 15, 15, RIM)
    for y in range(1, 15):
        for x in range(1, 15):
            if (x * 5 + y * 3) % 17 == 0:
                put(p, x, y, VIOLET)
            elif (x * 3 + y * 7) % 23 == 0:
                put(p, x, y, VIOLET_LT)
    return im


def incinerator_top():
    im = new()
    p = im.load()
    stone(p)
    for y in range(2, 14, 3):
        for x in range(2, 14, 3):
            put(p, x, y, STONE_DP)
            put(p, x + 1, y + 1, STONE_LT)
    return im


def incinerator_side():
    im = new()
    p = im.load()
    stone(p)
    fill(p, 3, 4, 12, 11, STONE_DP)
    for y in range(5, 11, 2):
        fill(p, 4, y, 11, y, (40, 40, 46))
        fill(p, 4, y + 1, 11, y + 1, GLOW)
    fill(p, 5, 5, 10, 5, GLOW_LT)
    return im


def duplicator():
    im = new()
    p = im.load()
    fill(p, 0, 0, 15, 15, TEAL)
    bevel(p, TEAL_LT, TEAL_DK)
    for cx, col in ((5.5, TEAL_DK), (10.5, TEAL_LT)):
        for y in range(16):
            for x in range(16):
                if abs(x - cx) + abs(y - 7.5) <= 4.5:
                    put(p, x, y, col)
    for cx, col in ((5.5, TEAL_LT), (10.5, TEAL_DK)):
        for y in range(16):
            for x in range(16):
                if abs(abs(x - cx) + abs(y - 7.5) - 4.5) < 0.5 and abs(x - 8) > 0 and (abs(x - cx) + abs(y - 7.5)) <= 4.5:
                    put(p, x, y, col)
    return im


def brick_base(p):
    fill(p, 0, 0, 15, 15, BRICK)
    for y in range(0, 16, 4):
        fill(p, 0, y, 15, y, BRICK_SEAM)
    for y in range(0, 16, 4):
        off = 0 if (y // 4) % 2 == 0 else 4
        for x in range(off, 16, 8):
            fill(p, x, y + 1, x, y + 3, BRICK_SEAM)
    bevel(p, BRICK_LT, BRICK_DK)


def retrievulator_output():
    im = new()
    p = im.load()
    brick_base(p)
    for y in range(16):
        for x in range(16):
            d = (x - 7.5) ** 2 + (y - 7.5) ** 2
            if d <= 16:
                put(p, x, y, HOLE)
            elif d <= 22:
                put(p, x, y, BRICK_DK)
    fill(p, 7, 5, 8, 10, LED)
    put(p, 6, 9, LED)
    put(p, 9, 9, LED)
    put(p, 5, 9, LED)
    put(p, 10, 9, LED)
    return im


def retrievulator_input():
    im = new()
    p = im.load()
    brick_base(p)
    for y in range(3, 13):
        half = 6 - (y - 3) // 2
        for x in range(8 - half, 8 + half):
            put(p, x, y, STEEL)
    for y in range(3, 13):
        half = 6 - (y - 3) // 2
        put(p, 8 - half, y, STEEL_DK)
    fill(p, 6, 11, 9, 13, STEEL_DK)
    fill(p, 7, 13, 8, 14, STEEL)
    return im


def retrievulator_side():
    im = new()
    p = im.load()
    fill(p, 0, 0, 15, 15, PLATE)
    bevel(p, PLATE_LT, PLATE_DK)
    frame(p, 2, 2, 13, 13, PLATE_DK)
    rivets(p, RIVET_LT, RIVET_DK)
    fill(p, 2, 7, 13, 8, PLATE_DK)
    put(p, 7, 7, RIVET_LT)
    put(p, 8, 8, RIVET_LT)
    return im


def black_hole():
    size = 32
    im = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    p = im.load()
    c = (size - 1) / 2
    for y in range(size):
        for x in range(size):
            dx, dy = x - c, y - c
            r = math.hypot(dx, dy)
            if r > 15.5:
                continue
            ang = math.atan2(dy, dx)
            v = (math.sin(ang * 3 + r * 0.55) + 1) / 2
            if v < 0.5:
                col = tuple(int(BLACK[i] + (VIOLET[i] - BLACK[i]) * v * 1.4) for i in range(3))
            else:
                t = (v - 0.5) * 2
                col = tuple(int(VIOLET[i] + (VIOLET_LT[i] - VIOLET[i]) * t) for i in range(3))
            if r > 13.5:
                col = tuple(int(col[i] * 0.5) for i in range(3))
            if r < 3:
                col = BLACK
            p[x, y] = col + (255,)
    return im


def retriever_jammer():
    im = Image.new("RGBA", (16, 16), (0, 0, 0, 0))
    p = im.load()
    fill(p, 4, 6, 11, 13, STEEL)
    bevel(p, PLATE_LT, STEEL_DK, 4, 6, 11, 13)
    fill(p, 6, 8, 9, 10, INK)
    put(p, 7, 9, LED)
    fill(p, 5, 13, 10, 14, STEEL_DK)
    for i in range(6):
        put(p, 8 + i // 2, 5 - i, PLATE_LT)
    put(p, 13, 0, RIVET_LT)
    return im


def build():
    pics = [
        (BLOCK, "buffer", buffer()),
        (BLOCK, "automatic_crafting_table_top", crafting_top()),
        (BLOCK, "automatic_crafting_table_bottom", crafting_bottom()),
        (BLOCK, "automatic_crafting_table_side", crafting_side()),
        (BLOCK, "black_hole_chest", black_hole_chest()),
        (BLOCK, "black_hole", black_hole()),
        (BLOCK, "incinerator_top", incinerator_top()),
        (BLOCK, "incinerator_bottom", crafting_bottom()),
        (BLOCK, "incinerator_side", incinerator_side()),
        (BLOCK, "duplicator", duplicator()),
        (BLOCK, "retrievulator_output", retrievulator_output()),
        (BLOCK, "retrievulator_input", retrievulator_input()),
        (BLOCK, "retrievulator_side", retrievulator_side()),
        (ITEM, "retriever_jammer", retriever_jammer()),
    ]
    return pics


def main(argv):
    pics = build()
    BLOCK.mkdir(parents=True, exist_ok=True)
    ITEM.mkdir(parents=True, exist_ok=True)
    generated = []
    for folder, name, img in pics:
        path = folder / f"{name}.png"
        img.save(path)
        generated.append({
            "out": path.relative_to(ROOT).as_posix(),
            "for": f"tubestuff:{name}",
            "origin": "generated",
            "src": "art/paint.py",
        })
    asset_map = {
        "mod": "tubestuff",
        "credits": "Original from-scratch art for Rekkit TubeStuff",
        "resolution": 16,
        "source_archives": ["assets/tekkit/client/mods/tubestuff_49.1.2_for_1.2.5-client.jar"],
        "vanilla_ok": [],
        "slices": [],
        "copies": [],
        "generated": generated,
    }
    MAP.write_text(json.dumps(asset_map, indent=2) + "\n", encoding="utf-8")
    if len(argv) == 2 and argv[0] == "--sheet":
        sheet(pics, Path(argv[1]))
    print(len(pics))


def sheet(pics, out):
    cols = 7
    rows = math.ceil(len(pics) / cols)
    cell = 16 * 8 + 8
    img = Image.new("RGBA", (cols * cell + 8, rows * cell + 8), (40, 40, 44, 255))
    for i, (folder, _, tile) in enumerate(pics):
        scale = 4 if tile.size[0] == 32 else 8
        scaled = tile.resize((tile.size[0] * scale, tile.size[1] * scale), Image.NEAREST)
        img.paste(scaled, (8 + (i % cols) * cell, 8 + (i // cols) * cell), scaled)
    out.parent.mkdir(parents=True, exist_ok=True)
    img.save(out)


if __name__ == "__main__":
    main(sys.argv[1:])
