from pathlib import Path
from PIL import Image

ROOT = Path(__file__).resolve().parent.parent
TEX = ROOT / "content" / "assets" / "dimensional_anchors" / "textures"
BLOCK = TEX / "block"
GUI = TEX / "gui"

CLEAR = (0, 0, 0, 0)
FRAME_DARK = (38, 40, 48, 255)
FRAME_MID = (72, 76, 88, 255)
FRAME_LIGHT = (126, 132, 146, 255)
RIVET = (176, 182, 196, 255)
SPACE = (14, 12, 34, 255)
STAR = (120, 110, 190, 255)
PLANET = (58, 196, 206, 255)
PLANET_LIGHT = (168, 242, 246, 255)
PLANET_SHADE = (44, 104, 176, 255)
RING = (236, 194, 84, 255)
GREY = (198, 198, 198, 255)
LIGHT = (255, 255, 255, 255)
DARK = (85, 85, 85, 255)
WELL = (139, 139, 139, 255)
WELL_EDGE = (55, 55, 55, 255)
FACE = (176, 178, 188, 255)
FACE_LIGHT = (236, 238, 244, 255)
FACE_DARK = (70, 72, 82, 255)
HOVER = (206, 214, 236, 255)
OFF = (150, 150, 152, 255)
OFF_DARK = (112, 112, 114, 255)
GLYPH = (28, 28, 32, 255)
GLYPH_OFF = (100, 100, 104, 255)


def inside_planet(x, y):
    return (x - 7.5) ** 2 + (y - 7.5) ** 2 <= 12.25


def block():
    img = Image.new("RGBA", (16, 16), SPACE)
    px = img.load()
    for y in range(16):
        for x in range(16):
            edge = min(x, y, 15 - x, 15 - y)
            if edge == 0:
                px[x, y] = FRAME_DARK
            elif edge == 1:
                px[x, y] = FRAME_MID
            elif edge == 2:
                px[x, y] = FRAME_LIGHT if (x + y) % 2 == 0 else FRAME_MID
    for x, y in ((2, 2), (13, 2), (2, 13), (13, 13)):
        px[x, y] = RIVET
    for x, y in ((5, 4), (10, 11), (4, 11), (11, 5)):
        px[x, y] = STAR
    for y in range(16):
        for x in range(16):
            if inside_planet(x, y):
                if x + y <= 9:
                    px[x, y] = PLANET_LIGHT
                elif x + y >= 16:
                    px[x, y] = PLANET_SHADE
                else:
                    px[x, y] = PLANET
    for x in range(3, 13):
        y = round(7.5 + 0.35 * (x - 7.5))
        if not inside_planet(x, y) or y >= 8:
            px[x, y] = RING
    return img


def fill_box(px, x, y, w, h, colour):
    for yy in range(y, y + h):
        for xx in range(x, x + w):
            px[xx, yy] = colour


def bevel(px, x, y, w, h, light, dark):
    fill_box(px, x, y, w, 1, light)
    fill_box(px, x, y, 1, h, light)
    fill_box(px, x, y + h - 1, w, 1, dark)
    fill_box(px, x + w - 1, y, 1, h, dark)


def panel(img):
    px = img.load()
    fill_box(px, 0, 0, 186, 116, GREY)
    bevel(px, 0, 0, 186, 116, LIGHT, DARK)
    fill_box(px, 6, 6, 174, 74, WELL)
    bevel(px, 6, 6, 174, 74, WELL_EDGE, LIGHT)


def button(img, u, v, w, h, state, glyph):
    px = img.load()
    if state == "off":
        face, light, dark, ink = OFF, OFF, OFF_DARK, GLYPH_OFF
    elif state == "hover":
        face, light, dark, ink = HOVER, FACE_LIGHT, FACE_DARK, GLYPH
    else:
        face, light, dark, ink = FACE, FACE_LIGHT, FACE_DARK, GLYPH
    fill_box(px, u, v, w, h, face)
    bevel(px, u, v, w, h, light, dark)
    if glyph in ("-", "+"):
        fill_box(px, u + 6, v + h // 2 - 1, w - 12, 2, ink)
    if glyph == "+":
        fill_box(px, u + w // 2 - 1, v + 6, 2, h - 12, ink)


def gui():
    img = Image.new("RGBA", (256, 256), CLEAR)
    panel(img)
    for state, offset in (("normal", 0), ("hover", 24), ("off", 48)):
        button(img, offset, 120, 24, 24, state, "-")
        button(img, 72 + offset, 120, 24, 24, state, "+")
    for state, row in (("normal", 146), ("hover", 166), ("off", 186)):
        button(img, 0, row, 113, 20, state, None)
    return img


def main():
    BLOCK.mkdir(parents=True, exist_ok=True)
    GUI.mkdir(parents=True, exist_ok=True)
    block().save(BLOCK / "dimensional_anchor.png")
    gui().save(GUI / "dimensional_anchor.png")


if __name__ == "__main__":
    main()
