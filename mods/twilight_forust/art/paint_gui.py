import sys
from PIL import Image, ImageDraw

W, H = 236, 166
OUT = sys.argv[1]
BG = (58, 44, 78, 255)
PANEL = (34, 24, 50, 255)
EDGE = (16, 10, 26, 255)
SLOT = (139, 118, 170, 255)
SLOT_HI = (196, 178, 226, 255)
GHOST = (92, 76, 120, 255)
BAR = (120, 60, 160, 255)


def slot(draw, x, y, fill=SLOT):
    draw.rectangle([x - 1, y - 1, x + 16, y + 16], fill=SLOT_HI)
    draw.rectangle([x, y, x + 15, y + 15], fill=fill)


img = Image.new("RGBA", (W, H), BG)
draw = ImageDraw.Draw(img)
draw.rectangle([0, 0, W - 1, H - 1], outline=EDGE, width=2)
draw.rectangle([4, 4, W - 5, 78], fill=PANEL)
draw.rectangle([4, 80, W - 5, 80], fill=EDGE)
slot(draw, 13, 35)
slot(draw, 147, 35)
for row in range(3):
    for col in range(3):
        slot(draw, 170 + col * 18, 17 + row * 18, GHOST)
        slot(draw, 62 + col * 18, 17 + row * 18)
for left in (36, 122):
    draw.rectangle([left, 50, left + 12, 52], fill=BAR)
    draw.polygon([(left + 13, 47), (left + 17, 51), (left + 13, 55)], fill=BAR)
for row in range(3):
    for col in range(9):
        slot(draw, 8 + col * 18, 84 + row * 18)
for col in range(9):
    slot(draw, 8 + col * 18, 142)
img.save(OUT)
