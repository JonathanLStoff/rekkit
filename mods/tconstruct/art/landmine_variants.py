import os

from PIL import Image

ROOT = os.path.normpath(os.path.join(os.path.dirname(__file__), ".."))
SRC = os.path.join(ROOT, "content", "assets", "tconstruct", "textures", "block", "landmine.png")
OUT = os.path.join(ROOT, "content", "assets", "tconstruct", "textures", "item")
MARKS = {
    "landmine_mobs": (64, 170, 64, 255),
    "landmine_players": (58, 112, 214, 255),
    "landmine_redstone": (206, 32, 28, 255),
}


def main():
    os.makedirs(OUT, exist_ok=True)
    base = Image.open(SRC).convert("RGBA")
    for name, colour in MARKS.items():
        img = base.copy()
        for x in range(6, 10):
            for y in range(6, 10):
                img.putpixel((x, y), colour)
        img.save(os.path.join(OUT, name + ".png"))


if __name__ == "__main__":
    main()
