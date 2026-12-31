import random
from pathlib import Path

from PIL import Image

OUT = Path(__file__).resolve().parents[1] / "content/assets/tconstruct/textures/block"

SLIME = (110, 200, 96)
SLIME_DARK = (74, 152, 66)
ARROW = (214, 246, 190)
WOOD = {
    "oak": (162, 130, 78),
    "spruce": (114, 84, 48),
    "birch": (192, 175, 121),
    "jungle": (160, 115, 80),
}


def jitter(rng, base, spread):
    return tuple(max(0, min(255, c + rng.randint(-spread, spread))) for c in base) + (255,)


def slime_pad(px, rng):
    for y in range(16):
        for x in range(16):
            edge = x in (0, 15) or y in (0, 15)
            px[x, y] = jitter(rng, SLIME_DARK if edge else SLIME, 6)


def slime_channel(px, rng):
    for y in range(16):
        for x in range(16):
            px[x, y] = jitter(rng, SLIME_DARK if x in (0, 15) else SLIME, 6)
    for k in range(4):
        for x in range(7 - k, 9 + k):
            px[x, 3 + k] = ARROW + (255,)
    for y in range(7, 13):
        px[7, y] = ARROW + (255,)
        px[8, y] = ARROW + (255,)


def barricade(wood):
    base = WOOD[wood]
    dark = tuple(int(c * 0.6) for c in base)

    def paint(px, rng):
        for y in range(16):
            for x in range(16):
                seam = x % 4 == 0 or y in (0, 15)
                px[x, y] = jitter(rng, dark if seam else base, 5)

    return paint


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    painters = [
        ("slime_pad", slime_pad, 31),
        ("slime_channel", slime_channel, 37),
    ]
    painters += [(f"barricade_{wood}", barricade(wood), 41 + i) for i, wood in enumerate(WOOD)]
    for name, painter, seed in painters:
        img = Image.new("RGBA", (16, 16))
        painter(img.load(), random.Random(seed))
        img.save(OUT / f"{name}.png")


if __name__ == "__main__":
    main()
