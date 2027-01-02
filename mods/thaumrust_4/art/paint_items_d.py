from pathlib import Path

from PIL import Image, ImageDraw

HERE = Path(__file__).resolve().parent
MOD = HERE.parent
ITEM = MOD / "content/assets/thaumrust_4/textures/item"
OUTLINE = (18, 12, 24)
CHAIN = (176, 180, 188)
CHAIN_SH = (110, 114, 124)
GOLD = (214, 178, 72)
GOLD_SH = (140, 106, 40)
GOLD_HI = (248, 226, 128)
LEATHER = (132, 84, 48)
LEATHER_SH = (84, 50, 30)
LEATHER_HI = (168, 116, 70)
STONE = (70, 64, 80)
STONE_HI = (106, 100, 118)
STONE_DARK = (36, 32, 42)
NEEDLE = (196, 36, 40)
NEEDLE_HI = (240, 98, 84)


def canvas():
    return Image.new("RGBA", (16, 16), (0, 0, 0, 0)), None


def paint(im, cells):
    for xy, c in cells.items():
        im.putpixel(xy, (*c, 255))


def amulet():
    im, _ = canvas()
    d = ImageDraw.Draw(im)
    d.arc((2, 1, 13, 9), 200, 340, fill=(*CHAIN, 255), width=1)
    d.arc((2, 1, 13, 9), 200, 340, fill=None)
    paint(im, {(7, 9): CHAIN, (8, 9): CHAIN_SH, (5, 8): CHAIN_SH, (10, 8): CHAIN})
    d.polygon([(6, 10), (9, 10), (10, 13), (8, 15), (5, 13)], fill=(*GOLD, 255), outline=(*OUTLINE, 255))
    paint(im, {(7, 11): GOLD_HI, (8, 13): GOLD_SH, (6, 13): GOLD_SH})
    return im


def ring():
    im, _ = canvas()
    d = ImageDraw.Draw(im)
    d.ellipse((3, 4, 12, 13), outline=(*OUTLINE, 255), fill=None)
    d.ellipse((4, 5, 11, 12), outline=(*GOLD, 255), fill=None, width=2)
    paint(im, {(7, 3): GOLD_HI, (8, 3): GOLD_HI, (6, 3): GOLD, (9, 3): GOLD, (7, 2): GOLD_SH, (8, 2): GOLD_SH,
               (11, 12): GOLD_SH, (12, 11): GOLD_SH, (4, 7): GOLD_HI, (4, 8): GOLD_HI})
    return im


def belt():
    im, _ = canvas()
    d = ImageDraw.Draw(im)
    d.rectangle((0, 6, 15, 9), fill=(*LEATHER, 255), outline=(*OUTLINE, 255))
    d.line((1, 7, 14, 7), fill=(*LEATHER_HI, 255))
    d.line((1, 9, 14, 9), fill=(*LEATHER_SH, 255))
    d.rectangle((6, 5, 9, 10), fill=(*GOLD, 255), outline=(*OUTLINE, 255))
    d.rectangle((7, 6, 8, 9), fill=(*LEATHER_SH, 255))
    paint(im, {(6, 5): GOLD_HI, (9, 10): GOLD_SH, (7, 6): OUTLINE, (8, 9): OUTLINE})
    return im


def lodestone():
    im, _ = canvas()
    d = ImageDraw.Draw(im)
    d.ellipse((2, 3, 13, 14), fill=(*STONE, 255), outline=(*OUTLINE, 255))
    d.ellipse((4, 4, 9, 8), fill=(*STONE_HI, 255))
    d.line((4, 11, 12, 5), fill=(*NEEDLE, 255), width=1)
    paint(im, {(11, 5): NEEDLE_HI, (12, 5): NEEDLE_HI, (4, 11): NEEDLE_HI, (9, 9): STONE_DARK,
               (10, 10): STONE_DARK, (6, 12): STONE_DARK, (3, 9): STONE_DARK})
    return im


def main():
    ITEM.mkdir(parents=True, exist_ok=True)
    for name, fn in (("mundane_amulet", amulet), ("mundane_ring", ring), ("mundane_belt", belt),
                     ("sinister_lodestone", lodestone)):
        fn().save(ITEM / f"{name}.png")
    print("art written: 4")


if __name__ == "__main__":
    main()
