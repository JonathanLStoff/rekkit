import json
import random
import zlib
from pathlib import Path

from PIL import Image

OUT = Path(__file__).resolve().parents[1] / "content/assets/tconstruct/textures"

FLUIDS = {
    "molten_iron": (217, 210, 196),
    "molten_gold": (242, 199, 68),
    "molten_copper": (208, 112, 58),
    "molten_tin": (215, 220, 224),
    "molten_aluminum": (196, 208, 214),
    "molten_cobalt": (60, 86, 172),
    "molten_ardite": (192, 106, 42),
    "molten_manyullyn": (122, 63, 160),
    "molten_bronze": (176, 128, 63),
    "molten_alubrass": (217, 178, 91),
    "molten_alumite": (142, 111, 181),
    "molten_steel": (140, 146, 152),
    "molten_pig_iron": (185, 161, 143),
    "molten_obsidian": (43, 27, 71),
    "molten_glass": (207, 232, 236),
    "molten_stone": (138, 134, 128),
    "molten_emerald": (39, 194, 122),
    "molten_glue": (217, 179, 107),
    "molten_blood": (138, 15, 18),
    "molten_ender": (30, 107, 92),
    "liquid_slime": (95, 168, 232),
}

GREY = (150, 150, 150)


def clamp(value):
    return max(0, min(255, value))


def varied(rgb, rng, spread):
    shift = rng.randint(-spread, spread)
    return tuple(clamp(channel + shift) for channel in rgb)


def still(name, rgb):
    rng = random.Random(zlib.crc32(name.encode()))
    image = Image.new("RGBA", (16, 16))
    for y in range(16):
        for x in range(16):
            image.putpixel((x, y), varied(rgb, rng, 10) + (255,))
    image.save(OUT / "block" / f"{name}_still.png")


def flow(name, rgb):
    rng = random.Random(zlib.crc32((name + "_flow").encode()))
    column = [[rng.randint(-12, 12) for _ in range(16)] for _ in range(16)]
    image = Image.new("RGBA", (16, 32))
    for frame in range(2):
        for y in range(16):
            for x in range(16):
                shift = column[x][(y + frame * 8) % 16]
                shaded = tuple(clamp(channel + shift) for channel in rgb)
                image.putpixel((x, frame * 16 + y), shaded + (255,))
    image.save(OUT / "block" / f"{name}_flow.png")
    meta = {"animation": {"frametime": 2, "frames": [0, 1]}}
    (OUT / "block" / f"{name}_flow.png.mcmeta").write_text(json.dumps(meta, indent=2) + "\n")


def bucket(name, rgb):
    image = Image.new("RGBA", (16, 16), (0, 0, 0, 0))
    for y in range(3, 14):
        inset = (y - 3) // 4
        left, right = 3 + inset, 12 - inset
        for x in range(left, right + 1):
            colour = GREY if x in (left, right) or y == 3 or y == 13 else rgb
            image.putpixel((x, y), colour + (255,))
    image.save(OUT / "item" / f"bucket_{name}.png")


def main():
    for name, rgb in FLUIDS.items():
        still(name, rgb)
        flow(name, rgb)
        bucket(name, rgb)


if __name__ == "__main__":
    main()
