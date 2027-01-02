from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "content" / "assets" / "mystcraft" / "textures" / "particle" / "link.png"
SIZE = 8
RGB = (140, 64, 242)


def paint() -> Image.Image:
    img = Image.new("RGBA", (SIZE, SIZE), (0, 0, 0, 0))
    c = (SIZE - 1) / 2
    for y in range(SIZE):
        for x in range(SIZE):
            d = (((x - c) ** 2 + (y - c) ** 2) ** 0.5) / c
            a = max(0.0, 1.0 - d)
            img.putpixel((x, y), (*RGB, int(255 * a * a)))
    return img


def main() -> None:
    OUT.parent.mkdir(parents=True, exist_ok=True)
    paint().save(OUT)
    print(OUT)


if __name__ == "__main__":
    main()
