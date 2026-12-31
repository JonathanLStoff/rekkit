import os

from PIL import Image, ImageDraw

HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.join(HERE, "content", "assets", "thaumrust_4", "textures", "gui", "baubles.png")

W, H = 176, 166
PANEL = (58, 52, 70, 255)
PANEL_LIGHT = (92, 84, 108, 255)
PANEL_DARK = (28, 24, 38, 255)
SLOT = (139, 130, 150, 255)
SLOT_DARK = (46, 42, 58, 255)
SLOT_LIGHT = (196, 188, 208, 255)
MARK = (150, 214, 255, 255)
MARK_DIM = (84, 120, 150, 255)
TITLE = (230, 222, 240, 255)
CLEAR = (0, 0, 0, 0)

BAUBLE_SLOTS = [
    ("amulet", 80, 8),
    ("ring", 62, 30),
    ("ring", 98, 30),
    ("belt", 80, 52),
]


def slot(draw, x, y):
    draw.rectangle([x, y, x + 17, y + 17], fill=SLOT_DARK)
    draw.line([x, y, x + 17, y], fill=PANEL_DARK)
    draw.line([x, y, x, y + 17], fill=PANEL_DARK)
    draw.rectangle([x + 1, y + 1, x + 16, y + 16], fill=SLOT)
    draw.line([x + 1, y + 16, x + 16, y + 16], fill=SLOT_LIGHT)
    draw.line([x + 16, y + 1, x + 16, y + 16], fill=SLOT_LIGHT)


def mark(draw, kind, x, y):
    cx, cy = x + 8, y + 8
    if kind == "amulet":
        draw.arc([cx - 5, cy - 6, cx + 5, cy + 4], 0, 180, fill=MARK, width=1)
        draw.ellipse([cx - 1, cy + 2, cx + 1, cy + 4], fill=MARK)
    elif kind == "ring":
        draw.ellipse([cx - 4, cy - 4, cx + 4, cy + 4], outline=MARK, width=2)
    else:
        draw.line([cx - 6, cy - 1, cx + 6, cy - 1], fill=MARK, width=2)
        draw.rectangle([cx - 2, cy - 3, cx + 2, cy + 2], outline=MARK_DIM)


def build():
    img = Image.new("RGBA", (W, H), CLEAR)
    draw = ImageDraw.Draw(img)
    draw.rectangle([0, 0, W - 1, H - 1], fill=PANEL)
    draw.rectangle([0, 0, W - 1, 1], fill=PANEL_LIGHT)
    draw.rectangle([0, 0, 1, H - 1], fill=PANEL_LIGHT)
    draw.rectangle([W - 2, 0, W - 1, H - 1], fill=PANEL_DARK)
    draw.rectangle([0, H - 2, W - 1, H - 1], fill=PANEL_DARK)
    draw.rectangle([3, 3, W - 4, 3], fill=PANEL_DARK)
    draw.text((8, 6), "Baubles", fill=TITLE)
    for kind, x, y in BAUBLE_SLOTS:
        slot(draw, x, y)
        mark(draw, kind, x, y)
    for row in range(3):
        for col in range(9):
            slot(draw, 8 + col * 18, 84 + row * 18)
    for col in range(9):
        slot(draw, 8 + col * 18, 142)
    return img


def main():
    os.makedirs(os.path.dirname(OUT), exist_ok=True)
    build().save(OUT)
    print(OUT)


if __name__ == "__main__":
    main()
