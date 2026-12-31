import json
import os
import random

from PIL import Image

ROOT = os.path.normpath(os.path.join(os.path.dirname(__file__), ".."))
ASSETS = os.path.join(ROOT, "content", "assets", "tconstruct")
TEX = os.path.join(ASSETS, "textures", "block")
MODELS = os.path.join(ASSETS, "models", "block")
BLOCKSTATES = os.path.join(ASSETS, "blockstates")
ITEMS = os.path.join(ASSETS, "items")

BASE = (132, 110, 86)
DARK = (92, 74, 58)
LIGHT = (164, 142, 112)
LINE = (70, 56, 44)
ACCENT = (196, 176, 96)
VARIANTS = 7


def pixel_grid(rng, kind):
    grid = [[BASE for _ in range(16)] for _ in range(16)]
    for y in range(16):
        for x in range(16):
            if kind in (0, 1):
                roll = rng.random()
                grid[y][x] = DARK if roll < 0.18 else LIGHT if roll > 0.9 else BASE
            elif kind == 2:
                grid[y][x] = LIGHT if (x + y) % 16 == 0 else BASE
            elif kind == 3:
                edge = y % 8 == 0 or (x + (8 if (y // 8) % 2 else 0)) % 16 == 0
                grid[y][x] = LINE if edge else BASE
            elif kind == 4:
                grid[y][x] = ACCENT if 6 <= x <= 9 else BASE
            elif kind == 5:
                grid[y][x] = LINE if (x - y) % 8 == 0 else BASE
            else:
                inner = 3 <= x <= 12 and 3 <= y <= 12
                edge = inner and (x in (3, 12) or y in (3, 12))
                grid[y][x] = LINE if edge else (DARK if inner and rng.random() < 0.1 else BASE)
    if kind in (1, 4):
        for x in range(16):
            grid[0][x] = ACCENT if kind == 4 else DARK
            grid[15][x] = ACCENT if kind == 4 else DARK
    return grid


def write_textures():
    os.makedirs(TEX, exist_ok=True)
    for index in range(VARIANTS):
        rng = random.Random(9000 + index)
        grid = pixel_grid(rng, index)
        img = Image.new("RGBA", (16, 16))
        for y in range(16):
            for x in range(16):
                img.putpixel((x, y), grid[y][x] + (255,))
        img.save(os.path.join(TEX, f"speed_block_{index}.png"))


def dump(path, data):
    with open(path, "w", newline="\n") as handle:
        json.dump(data, handle, indent=2)
        handle.write("\n")


def write_models_and_states():
    block_states = {"variants": {}}
    slab_states = {"variants": {}}
    for index in range(VARIANTS):
        texture = f"tconstruct:block/speed_block_{index}"
        dump(os.path.join(MODELS, f"speed_block_{index}.json"), {
            "parent": "minecraft:block/cube_all",
            "textures": {"all": texture},
        })
        for kind, parent in (("bottom", "minecraft:block/slab"), ("top", "minecraft:block/slab_top"), ("double", "minecraft:block/cube_all")):
            body = {"parent": parent, "textures": {"bottom": texture, "top": texture, "side": texture, "all": texture}}
            dump(os.path.join(MODELS, f"speed_slab_{kind}_{index}.json"), body)
        block_states["variants"][f"variant={index}"] = {"model": f"tconstruct:block/speed_block_{index}"}
        for kind in ("bottom", "top", "double"):
            slab_states["variants"][f"type={kind},variant={index}"] = {"model": f"tconstruct:block/speed_slab_{kind}_{index}"}
    dump(os.path.join(BLOCKSTATES, "speed_block.json"), block_states)
    dump(os.path.join(BLOCKSTATES, "speed_slab.json"), slab_states)
    dump(os.path.join(ITEMS, "speed_block.json"), {"model": {"type": "minecraft:model", "model": "tconstruct:block/speed_block_0"}})
    dump(os.path.join(ITEMS, "speed_slab.json"), {"model": {"type": "minecraft:model", "model": "tconstruct:block/speed_slab_bottom_0"}})


def main():
    write_textures()
    write_models_and_states()


if __name__ == "__main__":
    main()
