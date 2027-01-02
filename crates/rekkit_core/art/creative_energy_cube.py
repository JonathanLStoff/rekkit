"""Draw the creative energy cube's face, 16x16: a dark casing, one light per energy, a bright core."""
from pathlib import Path

from PIL import Image

OUT = Path(__file__).resolve().parents[1] / "content/creative_energy_cube/assets/_mod_/textures/block/creative_energy_cube.png"
EDGE, CASE, SHADE = (36, 34, 48), (74, 70, 96), (52, 49, 70)
CORE = [(255, 255, 240), (255, 240, 170), (246, 196, 84), (196, 128, 48)]
LIGHTS = [(222, 66, 58), (240, 150, 50), (88, 200, 96), (70, 150, 236), (178, 92, 224), (150, 20, 36), (240, 220, 80), (90, 220, 214)]
SPOTS = [(2, 2), (7, 1), (12, 2), (13, 7), (12, 12), (7, 13), (2, 12), (1, 7)]


def main():
    img = Image.new("RGBA", (16, 16))
    px = img.load()
    for y in range(16):
        for x in range(16):
            ring = max(abs(x - 7.5), abs(y - 7.5))
            colour = EDGE if ring > 7 else CASE if ring > 4 else SHADE
            if ring < 4:
                colour = CORE[min(3, int((abs(x - 7.5) + abs(y - 7.5)) / 2))]
            px[x, y] = (*colour, 255)
    for (x, y), light in zip(SPOTS, LIGHTS):
        for dx in (0, 1):
            for dy in (0, 1):
                tone = light if (dx, dy) != (1, 1) else tuple(c * 2 // 3 for c in light)
                px[x + dx, y + dy] = (*tone, 255)
    OUT.parent.mkdir(parents=True, exist_ok=True)
    img.save(OUT)


if __name__ == "__main__":
    main()
