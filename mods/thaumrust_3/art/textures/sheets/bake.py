"""Makes ThaumRust 3's textures that are not 16 by 16: model sheets, skins,
worn armour, container screens, the altar's top and the animated strips.

    py -3 mods/thaumrust_3/art/textures/sheets/bake.py

Each <folder>/<name>.sheet here is written like a .pixels file, a palette and a grid, of any
size, and makes textures/<folder>/<name>.png.
"""
from pathlib import Path

from PIL import Image

HERE = Path(__file__).resolve().parent
OUT = HERE.parents[2] / "content/assets/thaumrust_3/textures"


def bake(path):
    palette, grid, section = {".": (0, 0, 0, 0)}, [], None
    for line in path.read_text(encoding="utf-8").split("\n"):
        line = line.strip()
        if line in ("palette:", "grid:"):
            section = line
        elif line and section == "palette:":
            char, colour = line.split()
            palette[char] = tuple(bytes.fromhex(colour[1:].ljust(8, "f")))
        elif line:
            grid.append(line)
    if len({len(row) for row in grid}) != 1:
        raise ValueError(f"{path}: the rows differ in length")
    image = Image.new("RGBA", (len(grid[0]), len(grid)))
    image.putdata([palette[char] for row in grid for char in row])
    image.save(OUT / path.relative_to(HERE).with_suffix(".png"), optimize=True)


if __name__ == "__main__":
    for source in sorted(HERE.rglob("*.sheet")):
        bake(source)
