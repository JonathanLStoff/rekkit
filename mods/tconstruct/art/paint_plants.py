import os
import random

from PIL import Image

HERE = os.path.dirname(os.path.abspath(__file__))
TEX = os.path.join(HERE, "..", "content", "assets", "tconstruct", "textures", "block")
os.makedirs(TEX, exist_ok=True)
SEED = 20261231


def noise(rng, base, spread):
    r, g, b = base
    j = rng.randint(-spread, spread)
    return (max(0, min(255, r + j)), max(0, min(255, g + rng.randint(-spread, spread))), max(0, min(255, b + rng.randint(-spread, spread))), 255)


def solid(name, base, spread, seed_offset):
    rng = random.Random(SEED + seed_offset)
    img = Image.new("RGBA", (16, 16))
    for y in range(16):
        for x in range(16):
            img.putpixel((x, y), noise(rng, base, spread))
    img.save(os.path.join(TEX, name + ".png"))


def grass_top():
    rng = random.Random(SEED + 1)
    img = Image.new("RGBA", (16, 16))
    for y in range(16):
        for x in range(16):
            base = (96, 190, 230) if rng.random() < 0.8 else (150, 226, 250)
            img.putpixel((x, y), noise(rng, base, 10))
    img.save(os.path.join(TEX, "slime_grass_top.png"))


def grass_side():
    rng = random.Random(SEED + 2)
    img = Image.new("RGBA", (16, 16))
    for y in range(16):
        for x in range(16):
            if y < 4 + rng.randint(0, 2) or (x % 5 == 0 and y < 7 + rng.randint(0, 2)):
                base = (96, 190, 230)
            else:
                base = (134, 96, 64)
            img.putpixel((x, y), noise(rng, base, 9))
    img.save(os.path.join(TEX, "slime_grass_side.png"))


def congealed():
    rng = random.Random(SEED + 3)
    img = Image.new("RGBA", (16, 16))
    for y in range(16):
        for x in range(16):
            hi = rng.random() < 0.12
            base = (170, 230, 255) if hi else (74, 150, 214)
            r, g, b, _ = noise(rng, base, 8)
            img.putpixel((x, y), (r, g, b, 190 if hi else 220))
    img.save(os.path.join(TEX, "congealed_slime.png"))


def leaves():
    rng = random.Random(SEED + 4)
    img = Image.new("RGBA", (16, 16))
    for y in range(16):
        for x in range(16):
            if rng.random() < 0.18:
                img.putpixel((x, y), (0, 0, 0, 0))
            else:
                r, g, b, _ = noise(rng, (92, 176, 214), 14)
                img.putpixel((x, y), (r, g, b, 255))
    img.save(os.path.join(TEX, "slime_leaves.png"))


def cross(name, rows, colours):
    img = Image.new("RGBA", (16, 16), (0, 0, 0, 0))
    for y, line in enumerate(rows):
        for x, ch in enumerate(line):
            if ch in colours:
                img.putpixel((x, y), colours[ch])
    img.save(os.path.join(TEX, name + ".png"))


SAPLING = [
    "................",
    "................",
    "......aa........",
    ".....abba.......",
    "....abbbba......",
    "......cc........",
    "......cc........",
    "......cc........",
    "......cc........",
    "......cc........",
    "......cc........",
    "......cc........",
    "....cc..........",
    "................",
    "................",
    "................",
]

TALL = [
    "................",
    "..b....b...b....",
    "..b.b..b..bbb...",
    "..bbb..bb.bbb...",
    "..bbb.bbbbbbb...",
    ".bbbbbbbbbbbb...",
    ".bbbbbbbbbbbb.b.",
    "bbbbbbbbbbbbbbb.",
    "bbbbbbbbbbbbbbb.",
    ".cccccccccccc...",
    "..cccccccccc....",
    "................",
    "................",
    "................",
    "................",
    "................",
]

BERRY = [
    "................",
    "................",
    "....gggggg......",
    "...gggggggg.....",
    "..gggrgggggg....",
    "..gggggggbgg....",
    ".gggggrgggggg...",
    ".gggggggggggg...",
    ".gbggggggggrg...",
    ".gggggrgggggg...",
    ".gggggggggggg...",
    "..gggggggggg....",
    "...ggggggggg....",
    "....ccccccc.....",
    "................",
    "................",
]

BERRY_SMALL = [
    "................",
    "................",
    "................",
    "................",
    "................",
    "................",
    "......gggg......",
    ".....ggggggg....",
    "....gggrgggg....",
    "....ggggggbg....",
    "....ggggggggg...",
    ".....ccccccc....",
    "................",
    "................",
    "................",
    "................",
]

ITEM_TEX = os.path.join(HERE, "..", "content", "assets", "tconstruct", "textures", "item")
os.makedirs(ITEM_TEX, exist_ok=True)
LEAF = [(58, 128, 60), (74, 150, 70), (44, 104, 50)]
BUSH_BLOCKS = {
    "one": [("iron", (200, 196, 190)), ("gold", (240, 196, 60)), ("copper", (196, 110, 60)), ("tin", (160, 172, 186))],
    "two": [("aluminum", (206, 220, 232)), ("silver", (120, 220, 255))],
}


def bush_mask(x, y):
    return ((x - 7.5) / 7.5) ** 2 + ((y - 9.0) / 7.0) ** 2 <= 1.0 and y >= 1


def bush_picture(name, berry, seed, ripe):
    rng = random.Random(SEED + seed)
    img = Image.new("RGBA", (16, 16), (0, 0, 0, 0))
    for y in range(16):
        for x in range(16):
            if x in (7, 8) and y >= 13:
                img.putpixel((x, y), (96, 70, 40, 255))
            elif bush_mask(x, y):
                r, g, b = rng.choice(LEAF)
                img.putpixel((x, y), (r, g, b, 255))
    if ripe:
        spots = []
        while len(spots) < 6:
            x, y = rng.randint(2, 13), rng.randint(2, 12)
            if bush_mask(x, y) and all(abs(x - a) > 2 or abs(y - b) > 2 for a, b in spots):
                spots.append((x, y))
        highlight = tuple(min(255, c + 45) for c in berry)
        for x, y in spots:
            for dx, dy in ((0, 0), (1, 0), (0, 1), (1, 1)):
                img.putpixel((x + dx, y + dy), berry + (255,))
            img.putpixel((x, y), highlight + (255,))
    img.save(os.path.join(TEX, name + ".png"))


def berry_item(name, colour):
    img = Image.new("RGBA", (16, 16), (0, 0, 0, 0))
    highlight = tuple(min(255, c + 60) for c in colour)
    for cx, cy in ((5, 6), (10, 6), (7, 10)):
        for y in range(16):
            for x in range(16):
                if (x - cx) ** 2 + (y - cy) ** 2 <= 5:
                    img.putpixel((x, y), colour + (255,))
        img.putpixel((cx - 1, cy - 1), highlight + (255,))
    img.save(os.path.join(ITEM_TEX, name + ".png"))


def bushes():
    seed = 40
    for block, metals in BUSH_BLOCKS.items():
        for metal, colour in metals:
            bush_picture("ore_berries_%s_%s_unripe" % (block, metal), colour, seed, False)
            bush_picture("ore_berries_%s_%s_ripe" % (block, metal), colour, seed + 1, True)
            seed += 2


def berries():
    for block, metals in BUSH_BLOCKS.items():
        for metal, colour in metals:
            item = metal + "_berry"
            berry_item(item, colour)


def main():
    bushes()
    berries()
    berry_item("ore_berries_one", (150, 120, 70))
    berry_item("ore_berries_two", (120, 150, 170))
    berry_item("essence_berry", (200, 80, 230))
    solid("slime_dirt", (84, 70, 90), 10, 5)
    grass_top()
    grass_side()
    congealed()
    leaves()
    cross("slime_sapling", SAPLING, {"a": (120, 210, 240, 255), "b": (96, 190, 230, 255), "c": (70, 140, 80, 255)})
    cross("slime_grass_tall", TALL, {"b": (96, 190, 230, 255), "c": (62, 120, 160, 255)})


main()
