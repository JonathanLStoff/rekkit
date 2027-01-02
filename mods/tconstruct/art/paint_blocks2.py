import random
from pathlib import Path

from PIL import Image

OUT = Path(__file__).resolve().parents[1] / "content/assets/tconstruct/textures/block"

SEARED = (150, 84, 60)
SEARED_MORTAR = (104, 56, 40)
TIN = (206, 212, 218)
TIN_SHADE = (150, 156, 164)
SPEED = (248, 198, 39)


def seared(px, rng):
    for y in range(16):
        row = y // 4
        for x in range(16):
            shift = 0 if row % 2 == 0 else 4
            mortar = y % 4 == 3 or (x + shift) % 8 == 7
            base = SEARED_MORTAR if mortar else SEARED
            jitter = rng.randint(-7, 7)
            px[x, y] = tuple(max(0, min(255, c + jitter)) for c in base) + (255,)


def speed(px, rng):
    for y in range(16):
        for x in range(16):
            jitter = rng.randint(-5, 5)
            base = TIN_SHADE if (x + y) % 8 == 0 else TIN
            px[x, y] = tuple(max(0, min(255, c + jitter)) for c in base) + (255,)
    for depth in range(3):
        for x in range(3, 13):
            y = 4 + depth + (x - 3) // 2
            if y < 16:
                px[x, y] = SPEED + (255,)
                px[x, 15 - y] = SPEED + (255,)


def ladder(px, rng):
    for y in range(16):
        for x in range(16):
            px[x, y] = (0, 0, 0, 0)
    for y in range(16):
        for x in (2, 3, 12, 13):
            shade = (92, 90, 88) if x in (2, 13) else (138, 136, 132)
            px[x, y] = tuple(max(0, min(255, c + rng.randint(-5, 5))) for c in shade) + (255,)
        if y % 4 in (1, 2):
            for x in range(4, 12):
                px[x, y] = tuple(max(0, min(255, c + rng.randint(-5, 5))) for c in (118, 116, 112)) + (255,)


def torch(px, rng):
    for y in range(16):
        for x in range(16):
            px[x, y] = (0, 0, 0, 0)
    for y in range(6, 16):
        for x in (7, 8):
            px[x, y] = tuple(max(0, min(255, c + rng.randint(-6, 6))) for c in (110, 78, 45)) + (255,)
    for y in range(3, 6):
        for x in range(6, 10):
            px[x, y] = tuple(max(0, min(255, c + rng.randint(-6, 6))) for c in (120, 120, 126)) + (255,)
    for x in (7, 8):
        px[x, 2] = (255, 140, 30, 255)
        px[x, 1] = (255, 200, 60, 255)


def rail(px, rng, curved):
    for y in range(16):
        for x in range(16):
            px[x, y] = (0, 0, 0, 0)
    for y in (2, 6, 10, 14):
        for x in range(3, 13):
            px[x, y] = tuple(max(0, min(255, c + rng.randint(-5, 5))) for c in (120, 80, 45)) + (255,)
    for x in (4, 11):
        for y in range(16):
            if curved and y < 8 and x == 11 or curved and x == 4 and y >= 8:
                continue
            px[x, y] = (150, 150, 152, 255)


def punji(px, rng):
    for y in range(16):
        for x in range(16):
            px[x, y] = (0, 0, 0, 0)
    for x in range(5, 11):
        for y in range(4, 16):
            if (x + y) % 3 == 0 and y < 15:
                continue
            tone = (168, 128, 78) if y < 10 else (120, 88, 52)
            px[x, y] = tuple(max(0, min(255, c + rng.randint(-6, 6))) for c in tone) + (255,)
    for x in (6, 9):
        px[x, 3] = (96, 66, 38, 255)


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    for name, painter, seed in (
        ("seared_slab", seared, 7),
        ("speed_block", speed, 11),
        ("stone_ladder", ladder, 13),
        ("stone_torch", torch, 17),
        ("wood_rail", lambda px, rng: rail(px, rng, False), 19),
        ("wood_rail_turn", lambda px, rng: rail(px, rng, True), 23),
        ("punji", punji, 29),
    ):
        img = Image.new("RGBA", (16, 16))
        painter(img.load(), random.Random(seed))
        img.save(OUT / f"{name}.png")


if __name__ == "__main__":
    main()
