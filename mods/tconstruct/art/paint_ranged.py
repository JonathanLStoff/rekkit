from pathlib import Path

from PIL import Image

OUT = Path(__file__).resolve().parents[1] / "content/assets/tconstruct/textures/item"

BLANK = "." * 16

KEY = {
    "O": (40, 40, 40, 255),
    "D": (104, 104, 104, 255),
    "M": (150, 150, 150, 255),
    "L": (196, 196, 196, 255),
    "H": (230, 230, 230, 255),
}

PATTERN_KEY = {
    "O": (120, 112, 98, 255),
    "D": (200, 194, 180, 255),
    "M": (225, 220, 205, 255),
    "L": (238, 233, 220, 255),
    "H": (248, 245, 235, 255),
}

CAST_KEY = {
    "O": (60, 58, 55, 255),
    "D": (100, 98, 94, 255),
    "M": (118, 116, 112, 255),
    "L": (140, 138, 134, 255),
    "H": (160, 158, 154, 255),
}

BOW_LIMB = [
    "",
    "..........OLMD",
    "........OLMDO",
    ".......OLMDO",
    ".....OLMDO",
    ".....OLMDO",
    "...OLMDO",
    "..OLMDO",
    ".OLMDO",
    "OLMDO",
    "OLMDO",
    "OLMDO",
    "OLMDO",
    "LMDO",
]

ARROW_SHAFT = [
    "",
    "..............MD",
    ".............MD.",
    "............MD..",
    "...........MD...",
    "..........MD....",
    ".........MD.....",
    "........MD......",
    ".......MD.......",
    "......MD........",
    "...L.MD.........",
    ".LL.MD..........",
    "L..MD...........",
    "..MDL...........",
    "...L",
]

JAVELIN_HEAD = [
    "..............M",
    "............LMD",
    "..........OLMDO",
    ".........OLMDO",
    "........OLMDO",
    ".......OLMDO",
    "......OLMDO",
    ".....OLMDO",
    "....OLMDO",
    "...OLMDO",
    "..OLMDO",
    ".OLMDO",
    "OLMDO",
]

SHURIKEN_BLADE = [
    "O..............O",
    ".L............L.",
    "..LM........ML..",
    "...LM.......ML..",
    "....LM....ML....",
    ".....LM..ML.....",
    "......LMML......",
    "......LHML......",
    "......MLLM......",
    ".....ML..LM.....",
    "....ML....LM....",
    "...ML......LM...",
    "..ML........LM..",
    ".ML..........LM.",
    "ML............LM",
    "O..............O",
]

CROSSBOW_LIMB = [
    ".....OLMDO",
    "......OLMDO",
    "......HOLMDO",
    ".......HOLMDO",
    "........HOLMDO",
    ".........HOLMDO",
    "..........HOLMDO",
    "...........HOLMD",
    ".............OLM",
]

CROSSBOW_BODY = [
    ".......OLMDO",
    "......OLMDO",
    ".....OLMDO",
    "....OLMDO",
    "...OLMDO",
    "..OLMDO",
    ".OLMDO",
    "OLMDO",
    "LMDO",
    "MDO",
]

BOLT_HEAD = [
    "............OHO",
    "...........OLMDO",
    "..........OLMDO",
    ".........OLMDO",
    "........OLMDO",
    ".......OLMDO",
    "......OLMDO",
    ".....OLMDO",
    "....OLMDO",
    "...OLMDO",
    "..OOOOO",
]

BOWSTRING_PULLING_1 = [
    "..............L.",
    ".............L..",
    "............L...",
    "...........L....",
    "..........L.....",
    ".........L......",
    "........DMMMH...",
    ".......L........",
    ".......L........",
    "......L.........",
    ".....L..........",
    ".....L..........",
    "....L...........",
]

BOWSTRING_PULLING_2 = [
    "..............L.",
    ".............L..",
    ".............L..",
    "............L...",
    "...........L....",
    "...........L....",
    "..........DMMMH.",
    ".........L......",
    "........L.......",
    ".......L........",
    "......L.........",
    ".....L..........",
    "....L...........",
]

GREY_MAPS = {
    "bow_limb": BOW_LIMB,
    "arrow_shaft": ARROW_SHAFT,
    "bolt_head": BOLT_HEAD,
    "crossbow_limb": CROSSBOW_LIMB,
    "crossbow_body": CROSSBOW_BODY,
    "shuriken_blade": SHURIKEN_BLADE,
    "javelin_head": JAVELIN_HEAD,
}

PULL_MAPS = {
    "bowstring_pulling_1": BOWSTRING_PULLING_1,
    "bowstring_pulling_2": BOWSTRING_PULLING_2,
}


def draw_map(rows, key):
    for row in rows:
        assert len(row) <= 16, row
    img = Image.new("RGBA", (16, 16), (0, 0, 0, 0))
    padded = list(rows) + [BLANK] * (16 - len(rows))
    for y, row in enumerate(padded[:16]):
        row = row.ljust(16, ".")
        for x, ch in enumerate(row):
            if ch in key:
                img.putpixel((x, y), key[ch])
    return img


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    for name, rows in GREY_MAPS.items():
        draw_map(rows, KEY).save(OUT / f"{name}.png")
        draw_map(rows, PATTERN_KEY).save(OUT / f"{name}_pattern.png")
        draw_map(rows, CAST_KEY).save(OUT / f"{name}_cast.png")
    for name, rows in PULL_MAPS.items():
        draw_map(rows, KEY).save(OUT / f"{name}.png")


if __name__ == "__main__":
    main()
