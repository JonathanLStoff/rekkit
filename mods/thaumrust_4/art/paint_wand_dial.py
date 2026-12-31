import math
from pathlib import Path

from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "content/assets/thaumrust_4/textures/gui/wand_dial.png"
SIZE = 64
CENTRE = SIZE / 2
SOCKET_RADIUS = 24
COLOURS = [
    (224, 224, 255),
    (139, 90, 43),
    (255, 106, 26),
    (60, 156, 255),
    (255, 255, 128),
    (155, 60, 200),
]


def main():
    img = Image.new("RGBA", (SIZE, SIZE), (0, 0, 0, 0))
    draw = ImageDraw.Draw(img)
    draw.ellipse([0, 0, SIZE - 1, SIZE - 1], fill=(190, 160, 110, 255))
    draw.ellipse([3, 3, SIZE - 4, SIZE - 4], fill=(36, 28, 22, 255))
    draw.ellipse([8, 8, SIZE - 9, SIZE - 9], outline=(96, 74, 44, 255), width=2)
    for index, colour in enumerate(COLOURS):
        theta = math.radians(-15 + 24 * index + 90)
        x = CENTRE + SOCKET_RADIUS * math.sin(theta)
        y = CENTRE - SOCKET_RADIUS * math.cos(theta)
        draw.ellipse([x - 4, y - 4, x + 4, y + 4], fill=(18, 14, 12, 255), outline=tuple(v // 2 for v in colour) + (255,), width=1)
        draw.ellipse([x - 2, y - 2, x + 2, y + 2], fill=colour + (255,))
    draw.ellipse([CENTRE - 5, CENTRE - 5, CENTRE + 5, CENTRE + 5], fill=(120, 96, 60, 255))
    img.save(OUT)


if __name__ == "__main__":
    main()
