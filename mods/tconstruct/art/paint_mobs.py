from pathlib import Path

from PIL import Image

OUT = Path(__file__).resolve().parents[1] / "content/assets/tconstruct/textures/item"

EGGS = {
    "blue_slime_spawn_egg": {
        "base": (60, 140, 230),
        "light": (120, 190, 255),
        "dark": (30, 90, 180),
        "spots": [(5, 6), (10, 10), (6, 12)],
        "spot": (20, 60, 140),
    },
    "king_blue_slime_spawn_egg": {
        "base": (30, 60, 150),
        "light": (70, 110, 210),
        "dark": (15, 30, 95),
        "spots": [(6, 5), (9, 8), (5, 11)],
        "spot": (230, 190, 50),
    },
}


def paint(name, spec):
    img = Image.new("RGBA", (16, 16), (0, 0, 0, 0))
    px = img.load()
    for y in range(16):
        for x in range(16):
            dx = (x + 0.5 - 8) / 6.0
            dy = (y + 0.5 - 9) / 7.0
            if dx * dx + dy * dy > 1.0:
                continue
            if x < 8 and y < 8:
                colour = spec["light"]
            elif x > 9 or y > 11:
                colour = spec["dark"]
            else:
                colour = spec["base"]
            px[x, y] = colour + (255,)
    for x, y in spec["spots"]:
        px[x, y] = spec["spot"] + (255,)
    img.save(OUT / f"{name}.png")


if __name__ == "__main__":
    OUT.mkdir(parents=True, exist_ok=True)
    for egg_name, egg_spec in EGGS.items():
        paint(egg_name, egg_spec)
