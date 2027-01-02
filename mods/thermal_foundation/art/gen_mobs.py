import json
import math
import random
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parent.parent
ASSETS = ROOT / "content" / "assets" / "thermal_foundation"
ENTITY = ASSETS / "textures" / "entity"
ITEM = ASSETS / "textures" / "item"
MODELS = ASSETS / "models" / "item"
ITEMS = ASSETS / "items"

CLEAR = (0, 0, 0, 0)

MOBS = {
    "blizz": {"base": (236, 246, 255), "light": (255, 255, 255), "dark": (120, 170, 215), "accent": (150, 205, 245)},
    "blitz": {"base": (250, 244, 176), "light": (255, 255, 240), "dark": (196, 184, 96), "accent": (255, 255, 255)},
    "basalz": {"base": (58, 56, 62), "light": (104, 100, 108), "dark": (26, 24, 28), "accent": (236, 102, 28)},
}


def shade(c, k):
    return tuple(max(0, min(255, int(v * k))) for v in c)


def mob_sheet(spec, seed):
    rnd = random.Random(seed)
    img = Image.new("RGBA", (64, 32), CLEAR)
    px = img.load()
    for y in range(16):
        for x in range(32):
            edge = x in (0, 7, 8, 15, 16, 23, 24, 31) or y in (0, 7, 8, 15)
            c = spec["dark"] if edge else spec["base"]
            if not edge and rnd.random() < 0.14:
                c = spec["accent"]
            px[x, y] = (*c, 255)
    for y in range(16, 32):
        for x in range(32):
            ring = (x // 2) % 2
            c = spec["light"] if ring == 0 else spec["base"]
            if y in (16, 31) or x % 2 == 1 and (y - 16) % 8 == 7:
                c = spec["dark"]
            elif rnd.random() < 0.08:
                c = spec["accent"]
            px[x, y] = (*c, 255)
    return img


def bolt_sheet(spec, seed):
    rnd = random.Random(seed)
    img = Image.new("RGBA", (16, 16), CLEAR)
    px = img.load()
    for y in range(16):
        for x in range(16):
            d = math.hypot(x - 7.5, y - 7.5)
            if d > 7.2:
                continue
            if d > 5.6:
                c = spec["dark"]
            elif d > 3.2:
                c = spec["base"]
            else:
                c = spec["light"]
            if rnd.random() < 0.1:
                c = spec["accent"]
            px[x, y] = (*c, 255)
    return img


def egg_icon(spec):
    img = Image.new("RGBA", (16, 16), CLEAR)
    px = img.load()
    for y in range(16):
        for x in range(16):
            d = ((x - 7.5) / 6.0) ** 2 + ((y - 8.5) / 7.5) ** 2
            if d > 1.0:
                continue
            c = spec["accent"] if (x + y) % 5 == 0 else spec["base"]
            if d > 0.7:
                c = spec["dark"]
            px[x, y] = (*c, 255)
    return img


def item_model(name):
    return {"parent": "minecraft:item/generated", "textures": {"layer0": f"thermal_foundation:item/{name}"}}


def item_def(name):
    return {"model": {"type": "minecraft:model", "model": f"thermal_foundation:item/{name}"}}


def save_json(path, data):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(data, indent=2) + "\n")


def main():
    ENTITY.mkdir(parents=True, exist_ok=True)
    ITEM.mkdir(parents=True, exist_ok=True)
    for seed, (name, spec) in enumerate(MOBS.items()):
        mob_sheet(spec, seed).save(ENTITY / f"{name}.png")
        bolt_sheet(spec, seed + 10).save(ENTITY / f"{name}_bolt.png")
        egg = f"{name}_spawn_egg"
        egg_icon(spec).save(ITEM / f"{egg}.png")
        save_json(MODELS / f"{egg}.json", item_model(egg))
        save_json(ITEMS / f"{egg}.json", item_def(egg))
    print("mob, bolt and egg textures written")


if __name__ == "__main__":
    main()
