import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

from gen_lib import *
from PIL import Image, ImageDraw

PLANK = (138, 96, 56, 255)
PLANK_DARK = (92, 60, 33, 255)
LEG = (70, 44, 24, 255)
ARCANE = (56, 34, 92, 255)
ARCANE_DARK = (30, 16, 52, 255)
RUNE = (170, 110, 255, 255)
SLOT = (60, 60, 64, 255)
SLOT_EDGE = (150, 150, 158, 255)
PANEL = (198, 190, 170, 255)
PANEL_DARK = (110, 100, 84, 255)
TITLE = (88, 58, 110, 255)

TOP = (0, 13, 0, 16, 16, 16)
LEGS = ((0, 0, 0, 2, 13, 2), (14, 0, 0, 16, 13, 2), (0, 0, 14, 2, 13, 16), (14, 0, 14, 16, 13, 16))
TABLE_TEX = {"all": "table_side", "top": "table_top", "side": "table_side"}
WORK_TEX = {"all": "arcane_worktable_side", "top": "arcane_worktable_top", "side": "arcane_worktable_side"}
VIS_TAGS = ((72, 21), (24, 43), (24, 102), (72, 124), (120, 102), (120, 43))


def paint(path, size, draw_fn):
    img = Image.new("RGBA", size, (0, 0, 0, 0))
    draw_fn(ImageDraw.Draw(img), size)
    path.parent.mkdir(parents=True, exist_ok=True)
    img.save(path)


def wood(d, size, base, line):
    d.rectangle((0, 0, 15, 15), fill=base)
    for y in range(3, 16, 4):
        d.line((0, y, 15, y), fill=line)
    d.line((5, 0, 5, 3), fill=line)
    d.line((11, 4, 11, 7), fill=line)


def arcane_top(d, size):
    d.rectangle((0, 0, 15, 15), fill=ARCANE, outline=ARCANE_DARK)
    d.ellipse((4, 4, 11, 11), outline=RUNE)
    d.point((7, 7), fill=RUNE)
    d.point((8, 8), fill=RUNE)


def arcane_side(d, size):
    d.rectangle((0, 0, 15, 15), fill=ARCANE, outline=ARCANE_DARK)
    d.line((0, 5, 15, 5), fill=ARCANE_DARK)
    d.line((0, 10, 15, 10), fill=ARCANE_DARK)
    d.point((4, 7), fill=RUNE)
    d.point((11, 7), fill=RUNE)


def gui(d, size):
    w, h = size
    d.rectangle((0, 0, w - 1, h - 1), fill=PANEL, outline=PANEL_DARK, width=3)
    d.rectangle((8, 8, w - 9, h - 9), outline=PANEL_DARK)
    d.rectangle((16, 8, w - 17, 18), fill=TITLE)

    def slot(x, y):
        d.rectangle((x - 1, y - 1, x + 17, y + 17), fill=SLOT_EDGE)
        d.rectangle((x, y, x + 16, y + 16), fill=SLOT)

    for row in range(3):
        for col in range(3):
            slot(40 + col * 24, 40 + row * 24)
    slot(160, 24)
    slot(160, 64)
    for row in range(3):
        for col in range(9):
            slot(16 + col * 18, 151 + row * 18)
    for col in range(9):
        slot(16 + col * 18, 209)
    d.polygon(((116, 68), (140, 68), (140, 60), (152, 72), (140, 84), (140, 76), (116, 76)), fill=PANEL_DARK)
    for x, y in VIS_TAGS:
        d.ellipse((x - 8, y - 8, x + 8, y + 8), fill=ARCANE, outline=RUNE)


def table_block(name, tex, title):
    block(name, "oak_planks", 2.0, 5.0, sounds=WOOD, tool="axe", title=title)
    boxes(name, tex, TOP, *LEGS)
    blockstate(name, {"": (name, {})})
    held(name, f"block/{name}")
    self_loot(name)


def main():
    tex = ASSETS / "textures"
    paint(tex / "block/table_top.png", (16, 16), lambda d, s: wood(d, s, PLANK, PLANK_DARK))
    paint(tex / "block/table_side.png", (16, 16), lambda d, s: wood(d, s, LEG, PLANK_DARK))
    paint(tex / "block/arcane_worktable_top.png", (16, 16), arcane_top)
    paint(tex / "block/arcane_worktable_side.png", (16, 16), arcane_side)
    paint(tex / "gui/arcane_worktable.png", (190, 234), gui)
    table_block("table", TABLE_TEX, "Table")
    table_block("arcane_worktable", WORK_TEX, "Arcane Worktable")
    write_tags()
    write(CONTENT.parent / "lang/tables.part.json", dict(sorted(LANG.items())))
    print("tables 2, textures 4 + gui")


if __name__ == "__main__":
    main()
