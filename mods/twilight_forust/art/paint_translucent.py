from pathlib import Path

from PIL import Image

OUT = Path(__file__).resolve().parents[1] / "content/assets/twilight_forust/textures/block"
FRAME = (92, 74, 120, 230)
PANE = (150, 196, 214, 120)
HATCH = (120, 150, 170, 170)


def cell(x, y):
    if x in (0, 15) or y in (0, 15):
        return FRAME
    if x in (1, 14) or y in (1, 14):
        return HATCH if (x + y) % 2 == 0 else PANE
    if (x - y) % 6 == 0:
        return HATCH
    return PANE


def main():
    im = Image.new("RGBA", (16, 16))
    for y in range(16):
        for x in range(16):
            im.putpixel((x, y), cell(x, y))
    OUT.mkdir(parents=True, exist_ok=True)
    im.save(OUT / "tower_translucent_replaced.png")


if __name__ == "__main__":
    main()
