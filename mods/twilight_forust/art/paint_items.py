"""Twilight Forust item art, drawn from shapes and palettes in code. Run: python mods/twilight_forust/art/paint_items.py"""
from functools import partial
from pathlib import Path

from PIL import Image, ImageDraw

FILE = Path(__file__).resolve()
OUT = FILE.parents[1] / "content/assets/twilight_forust/textures/item"
SHEET = FILE.parents[3] / "tmp/qa/tf-art-items.png"
OUTLINE = (24, 18, 28, 255)
WOOD = (134, 92, 50, 255)
WOOD_D = (84, 54, 28, 255)
GOLD = (236, 196, 64, 255)
IRON = (206, 210, 216, 255)
IRON_D = (122, 128, 136, 255)
BLACK = (28, 26, 32, 255)
WHITE = (250, 250, 250, 255)
PAPER = (232, 216, 170, 255)
PAPER_D = (150, 118, 70, 255)
IRONWOOD = (112, 152, 164, 255)
FIERY = (236, 96, 36, 255)
STEELEAF = (120, 190, 90, 255)
NAGA = (56, 150, 118, 255)
DIAMOND = (96, 222, 236, 255)
PURPLE = (146, 72, 196, 255)
RED = (206, 44, 44, 255)
BLUE = (60, 110, 220, 255)
BONE = (236, 226, 200, 255)
MEAT = (196, 70, 74, 255)
COOKED = (150, 84, 40, 255)
GREEN = (66, 140, 60, 255)
STONE = (126, 126, 134, 255)


def sh(c, f):
    return tuple(max(0, min(255, round(v * f))) for v in c[:3]) + (255,)


def new():
    img = Image.new("RGBA", (16, 16), (0, 0, 0, 0))
    return img, ImageDraw.Draw(img)


def handle(d):
    d.line([(2, 14), (8, 8)], fill=WOOD_D, width=2)
    d.line([(3, 13), (7, 9)], fill=WOOD, width=1)


def tool(kind, c):
    img, d = new()
    handle(d)
    h, hd = c, sh(c, 0.55)
    if kind == "sword":
        d.polygon([(7, 9), (9, 7), (15, 1), (14, 0)], fill=h, outline=hd)
        d.line([(5, 7), (9, 11)], fill=GOLD, width=2)
    elif kind == "pick":
        d.polygon([(1, 7), (3, 3), (7, 1), (11, 1), (14, 4), (15, 6), (12, 6), (10, 4), (7, 4), (4, 7)], fill=h, outline=hd)
        d.line([(7, 6), (8, 8)], fill=WOOD, width=2)
    elif kind == "axe":
        d.polygon([(8, 8), (8, 2), (13, 1), (15, 4), (12, 8)], fill=h, outline=hd)
    elif kind == "shovel":
        d.ellipse([(8, 0), (15, 7)], fill=h, outline=hd)
        d.line([(9, 5), (13, 2)], fill=sh(c, 1.3), width=1)
    elif kind == "hoe":
        d.line([(8, 3), (15, 3)], fill=hd, width=2)
        d.line([(14, 3), (14, 8)], fill=h, width=2)
        d.line([(9, 3), (9, 7)], fill=h, width=2)
    return img


def armour(part, c):
    img, d = new()
    h, hd = c, sh(c, 0.55)
    if part == "helm":
        d.pieslice([(2, 1), (13, 12)], 180, 360, fill=h, outline=hd)
        d.rectangle([(2, 6), (13, 12)], fill=h, outline=hd)
        d.rectangle([(4, 7), (11, 9)], fill=BLACK)
    elif part == "chest":
        d.polygon([(1, 3), (5, 1), (10, 1), (14, 3), (14, 15), (1, 15)], fill=h, outline=hd)
        d.polygon([(5, 1), (7, 4), (9, 4), (10, 1)], fill=BLACK)
        d.line([(7, 4), (7, 15)], fill=hd)
    elif part == "legs":
        d.rectangle([(2, 1), (13, 4)], fill=h, outline=hd)
        d.rectangle([(2, 4), (7, 15)], fill=h, outline=hd)
        d.rectangle([(9, 4), (13, 15)], fill=h, outline=hd)
    elif part == "boots":
        d.rectangle([(2, 5), (7, 11)], fill=h, outline=hd)
        d.rectangle([(2, 11), (8, 14)], fill=hd)
        d.rectangle([(9, 5), (13, 11)], fill=h, outline=hd)
        d.rectangle([(9, 11), (14, 14)], fill=hd)
    return img


def scales(c):
    img, d = new()
    d.rectangle([(1, 1), (14, 14)], fill=c, outline=sh(c, 0.5))
    for y in range(1, 14, 4):
        for x in range(1 + (y // 4) % 2 * 2, 14, 4):
            d.polygon([(x + 1, y), (x + 2, y + 1), (x + 1, y + 2), (x, y + 1)], fill=sh(c, 1.35), outline=sh(c, 0.6))
    return img


def ingot(c):
    img, d = new()
    d.rectangle([(2, 6), (13, 12)], fill=c, outline=sh(c, 0.5))
    d.polygon([(2, 6), (5, 3), (15, 3), (13, 6)], fill=sh(c, 1.3), outline=sh(c, 0.5))
    d.line([(4, 10), (11, 10)], fill=sh(c, 0.7))
    return img


def leaf_ingot(c):
    img = ingot(c)
    d = ImageDraw.Draw(img)
    d.line([(6, 9), (10, 8)], fill=sh(c, 1.4), width=1)
    d.point((8, 9), fill=sh(c, 0.6))
    return img


def raw_ore(c):
    img, d = new()
    d.polygon([(3, 5), (7, 2), (12, 3), (14, 7), (12, 13), (5, 14), (2, 10)], fill=STONE, outline=(70, 70, 78, 255))
    for x, y in ((5, 6), (9, 5), (10, 10), (6, 11), (12, 8)):
        d.rectangle([(x, y), (x + 1, y + 1)], fill=c)
    return img


def gem(c):
    img, d = new()
    d.polygon([(8, 1), (14, 6), (8, 15), (2, 6)], fill=c, outline=sh(c, 0.5))
    d.line([(2, 6), (14, 6)], fill=sh(c, 0.6))
    d.line([(8, 1), (5, 6), (8, 15)], fill=sh(c, 1.3))
    return img


def feather(c):
    img, d = new()
    d.polygon([(4, 13), (5, 6), (11, 2), (13, 3), (10, 9), (6, 13)], fill=c, outline=sh(c, 0.5))
    d.line([(4, 13), (11, 4)], fill=sh(c, 1.5))
    return img


def meat(c, cooked=False):
    img, d = new()
    d.ellipse([(2, 4), (13, 12)], fill=c, outline=sh(c, 0.5))
    if cooked:
        for x in (5, 8, 11):
            d.line([(x, 6), (x - 2, 10)], fill=sh(c, 0.5))
    else:
        d.ellipse([(5, 6), (9, 9)], fill=sh(c, 1.4))
        d.line([(12, 5), (15, 1)], fill=BONE, width=2)
    return img


def berries():
    img, d = new()
    d.polygon([(7, 1), (11, 2), (9, 4)], fill=GREEN)
    for x, y in ((5, 9), (10, 10), (8, 6)):
        d.ellipse([(x - 2, y - 2), (x + 2, y + 2)], fill=(232, 110, 40, 255), outline=(150, 50, 20, 255))
    return img


def bread():
    img, d = new()
    d.rectangle([(2, 5), (13, 13)], fill=(206, 152, 84, 255), outline=(120, 76, 36, 255))
    d.ellipse([(2, 3), (13, 8)], fill=(226, 176, 104, 255), outline=(120, 76, 36, 255))
    d.line([(5, 8), (10, 6)], fill=(120, 76, 36, 255))
    return img


def stew():
    img, d = new()
    d.pieslice([(1, 6), (14, 15)], 0, 180, fill=(150, 104, 66, 255), outline=(90, 60, 36, 255))
    d.ellipse([(2, 6), (13, 9)], fill=(196, 92, 52, 255))
    d.point([(5, 7), (9, 8), (11, 7)], fill=(240, 200, 120, 255))
    return img


def liveroot():
    img, d = new()
    d.line([(3, 14), (6, 10), (4, 7), (8, 4), (11, 2)], fill=(214, 196, 164, 255), width=2)
    d.line([(6, 10), (10, 12)], fill=(180, 160, 120, 255))
    d.line([(4, 7), (1, 6)], fill=(180, 160, 120, 255))
    return img


def fiery_blood():
    img, d = new()
    d.polygon([(8, 1), (12, 8), (5, 8)], fill=FIERY, outline=(130, 36, 10, 255))
    d.ellipse([(3, 6), (13, 14)], fill=FIERY, outline=(130, 36, 10, 255))
    d.ellipse([(5, 9), (7, 11)], fill=(255, 210, 120, 255))
    return img


def orb(c):
    img, d = new()
    d.ellipse([(2, 2), (13, 13)], fill=c, outline=sh(c, 0.5))
    d.ellipse([(4, 4), (7, 7)], fill=sh(c, 1.6))
    d.point([(11, 4), (12, 10), (4, 11)], fill=WHITE)
    return img


def pouch():
    img, d = new()
    d.polygon([(6, 4), (10, 4), (9, 7), (13, 13), (3, 13), (7, 7)], fill=PURPLE, outline=sh(PURPLE, 0.5))
    d.line([(6, 4), (10, 4)], fill=GOLD)
    d.point([(2, 3), (14, 2), (13, 7), (1, 9)], fill=(214, 170, 250, 255))
    return img


def parchment(overlay=None, pip=None):
    img, d = new()
    d.rectangle([(2, 2), (13, 13)], fill=PAPER, outline=PAPER_D)
    if overlay == "magic":
        d.arc([(4, 4), (11, 11)], 0, 300, fill=PURPLE)
        d.point((7, 7), fill=PURPLE)
    if overlay == "blank":
        for x in range(3, 13, 2):
            d.point([(x, 3), (x, 12)], fill=PAPER_D)
        d.rectangle([(11, 11), (12, 12)], fill=pip)
    if overlay == "maze":
        for y in (5, 8, 11):
            d.line([(3, y), (12, y)], fill=PAPER_D)
        for x in (5, 9):
            d.line([(x, 3), (x, 12)], fill=PAPER_D)
    if overlay == "ore":
        d.line([(3, 5), (12, 5)], fill=PAPER_D)
        d.rectangle([(4, 7), (5, 8)], fill=GOLD)
        d.rectangle([(9, 9), (10, 10)], fill=DIAMOND)
        d.rectangle([(7, 11), (8, 12)], fill=IRON_D)
    return img


def focus(c):
    img, d = new()
    d.ellipse([(2, 4), (13, 11)], fill=c, outline=sh(c, 0.5))
    d.ellipse([(6, 5), (9, 8)], fill=BLACK)
    return img


def compass():
    img, d = new()
    d.ellipse([(1, 1), (14, 14)], fill=IRON, outline=IRON_D)
    d.line([(7, 8), (7, 3)], fill=RED, width=2)
    d.line([(7, 8), (11, 9)], fill=WHITE, width=1)
    return img


def magnet():
    img, d = new()
    d.arc([(2, 2), (13, 13)], 0, 180, fill=IRON, width=3)
    d.rectangle([(1, 7), (3, 9)], fill=RED)
    d.rectangle([(12, 7), (14, 9)], fill=BLUE)
    return img


def horn():
    img, d = new()
    d.line([(2, 13), (6, 8), (11, 4), (14, 3)], fill=(236, 220, 176, 255), width=3)
    d.line([(3, 13), (6, 9)], fill=(170, 140, 90, 255))
    d.point((14, 3), fill=(120, 90, 50, 255))
    return img


def fan():
    img, d = new()
    d.pieslice([(1, 1), (15, 15)], 200, 340, fill=(40, 150, 170, 255), outline=(20, 80, 100, 255))
    for x in (4, 8, 12):
        d.line([(8, 14), (x, 3)], fill=(20, 80, 100, 255))
    d.ellipse([(6, 5), (10, 9)], fill=GOLD)
    d.point((8, 7), fill=BLACK)
    return img


def moonworm():
    img, d = new()
    d.ellipse([(2, 2), (13, 13)], fill=(170, 220, 250, 255), outline=(60, 110, 160, 255))
    for x, y in ((5, 5), (9, 5), (5, 9), (9, 9)):
        d.point((x, y), fill=WHITE)
    d.arc([(4, 4), (11, 11)], 0, 300, fill=(60, 110, 160, 255))
    return img


def charm(c, tier):
    img, d = new()
    d.arc([(2, 0), (13, 9)], 0, 180, fill=IRON, width=1)
    d.ellipse([(4, 6), (11, 13)], fill=c, outline=sh(c, 0.5))
    for i in range(tier):
        d.point((6 + i * 2, 9), fill=WHITE)
    return img


def tower_key():
    img, d = new()
    d.ellipse([(0, 4), (6, 10)], fill=GOLD, outline=sh(GOLD, 0.5))
    d.ellipse([(2, 6), (4, 8)], fill=PURPLE)
    d.line([(6, 7), (14, 7)], fill=GOLD, width=2)
    d.rectangle([(11, 7), (12, 10)], fill=GOLD)
    d.rectangle([(14, 7), (15, 9)], fill=GOLD)
    return img


def staff(c):
    img, d = new()
    d.line([(2, 14), (9, 7)], fill=WOOD, width=2)
    d.ellipse([(7, 1), (14, 8)], fill=c, outline=sh(c, 0.5))
    d.point((10, 3), fill=WHITE)
    return img


ART = {
    "naga_scale": partial(scales, NAGA),
    "ravens_feather": partial(feather, BLACK),
    "torchberries": berries,
    "liveroot": liveroot,
    "fiery_blood": fiery_blood,
    "borer_essence": partial(orb, (150, 200, 60, 255)),
    "carminite": partial(gem, RED),
    "transformation_powder": pouch,
    "ironwood_raw": partial(raw_ore, IRONWOOD),
    "ironwood_ingot": partial(ingot, IRONWOOD),
    "fiery_ingot": partial(ingot, FIERY),
    "steeleaf": partial(leaf_ingot, STEELEAF),
    "venison_raw": partial(meat, MEAT),
    "venison_steak": partial(meat, COOKED, True),
    "hydra_chop": partial(meat, (176, 60, 110, 255), True),
    "meef_raw": partial(meat, (226, 128, 138, 255)),
    "meef_steak": partial(meat, COOKED, True),
    "meef_stroganoff": stew,
    "maze_wafer": bread,
    "magic_map": partial(parchment, "magic"),
    "maze_map": partial(parchment, "maze"),
    "maze_ore_map": partial(parchment, "ore"),
    "blank_magic_map": partial(parchment, "blank", PURPLE),
    "blank_maze_map": partial(parchment, "blank", DIAMOND),
    "blank_maze_ore_map": partial(parchment, "blank", GOLD),
    "magic_map_focus": partial(focus, PURPLE),
    "maze_map_focus": partial(focus, DIAMOND),
    "ore_meter": compass,
    "ore_magnet": magnet,
    "crumble_horn": horn,
    "peacock_feather_fan": fan,
    "moonworm_queen": moonworm,
    "scepter_twilight": partial(staff, PURPLE),
    "scepter_life_draining": partial(staff, (60, 180, 80, 255)),
    "zombie_scepter": partial(staff, (120, 160, 90, 255)),
    "charm_of_life_1": partial(charm, RED, 1),
    "charm_of_life_2": partial(charm, RED, 2),
    "charm_of_keeping_1": partial(charm, BLUE, 1),
    "charm_of_keeping_2": partial(charm, BLUE, 2),
    "charm_of_keeping_3": partial(charm, BLUE, 3),
    "tower_key": tower_key,
    "naga_scale_tunic": partial(armour, "chest", NAGA),
    "naga_scale_leggings": partial(armour, "legs", NAGA),
    "minotaur_axe": partial(tool, "axe", (160, 110, 60, 255)),
    "mazebreaker_pick": partial(tool, "pick", DIAMOND),
}
for mat, col in (("ironwood", IRONWOOD), ("fiery", FIERY), ("steeleaf", STEELEAF)):
    for part, pic in (("helm", "helm"), ("plate", "chest"), ("legs", "legs"), ("boots", "boots")):
        ART[f"{mat}_{part}"] = partial(armour, pic, col)
    for kind in ("sword", "pick", "axe", "shovel", "hoe"):
        if f"{mat}_{kind}" not in ART:
            ART[f"{mat}_{kind}"] = partial(tool, kind, col)
ART.pop("fiery_axe", None)
ART.pop("fiery_shovel", None)
ART.pop("fiery_hoe", None)


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    SHEET.parent.mkdir(parents=True, exist_ok=True)
    sheet = Image.new("RGBA", (10 * 40, ((len(ART) + 9) // 10) * 40), (60, 60, 64, 255))
    for i, (name, draw) in enumerate(sorted(ART.items())):
        img = draw()
        img.save(OUT / f"{name}.png")
        big = img.resize((32, 32), Image.NEAREST)
        sheet.paste(big, ((i % 10) * 40 + 4, (i // 10) * 40 + 4), big)
    sheet.save(SHEET)
    print(f"pictures {len(ART)}")


if __name__ == "__main__":
    main()
