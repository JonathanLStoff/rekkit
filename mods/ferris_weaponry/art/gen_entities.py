from pathlib import Path
from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parent.parent
OUT = ROOT / "content" / "assets" / "ferris_weaponry" / "textures" / "entity"
OUT.mkdir(parents=True, exist_ok=True)


PALETTE = {
    "w": (107, 76, 42), "W": (150, 107, 61), "d": (71, 50, 27),
    "s": (184, 192, 200), "S": (230, 237, 245), "D": (89, 97, 105),
    "r": (217, 82, 65), "c": (242, 232, 204), "R": (122, 28, 23), "p": (235, 94, 85),
    "g": (73, 196, 82), "G": (160, 242, 165), "k": (43, 43, 43),
    "y": (255, 219, 88), "f": (138, 117, 84),
}

# The renderer reads a strip at the top left (tail left, tip right) and a 5x5 cap under it.
SHEETS = {
    "crossbow_bolt": (
        ["rrrr............", ".rrrr......sS...", "WWWWWWWWWWWWsSSS", ".cccc......Ds...", "cccc............"],
        ["r...c", ".r.c.", "..w..", ".c.r.", "c...r"],
    ),
    "blowgun_dart": (
        ["rrr.............", "rrrr......gG....", "WWWWWWWWWWggGGGG", "rrrr......gg....", "rrr............."],
        [".rrr.", "rrcrr", "rcwcr", "rrcrr", ".rrr."],
    ),
    "spear": (
        ["." * 32, "." * 24 + "DsSS....", "W" * 24 + "DssSSSSS", "d" * 24 + "DDss....", "." * 32],
        [".....", ".www.", ".wWw.", ".www.", "....."],
    ),
    "knife": (
        ["......D.........", ".wwww.DSSSSSS...", "wWWWWWDssssssSSS", ".dddd.DDDDDDD...", "......D........."],
        [".....", ".www.", ".wWw.", ".www.", "....."],
    ),
    "dynamite": (
        [".RRkRRRRkRR.....", "RppkppppkppR..y.", "RrrkrrrrkrrRffyy", "RrrkrrrrkrrR..y.", ".RRkRRRRkRR....."],
        [".RRR.", "RrrrR", "RrfrR", "RrrrR", ".RRR."],
    ),
    "flail": (
        [".......SsSsS....", ".......sSSss....", "......SsSssDS...", ".......sssDD....", ".......SsDsS...."],
        ["SsSsS", "sSSss", "SSssD", "sssDD", "SsDsS"],
    ),
}


def draw_sheet(name):
    img = Image.new("RGBA", (32, 32), (0, 0, 0, 0))
    strip, cap = SHEETS[name]
    for y, row in enumerate(strip + cap):
        for x, key in enumerate(row):
            if key != ".":
                img.putpixel((x, y), (*PALETTE[key], 255))
    img.save(OUT / f"{name}.png")


def draw_dummy():
    img = Image.new("RGBA", (64, 32), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)
    burlap = (217, 184, 120, 255)
    burlap_dark = (184, 145, 74, 255)
    wood = (120, 86, 44, 255)
    wood_dark = (74, 52, 26, 255)
    seam = (92, 66, 36, 255)
    # Head
    d.rectangle([0, 0, 31, 15], fill=burlap, outline=seam)
    d.rectangle([8, 8, 15, 15], fill=burlap)
    d.line([(10, 11), (11, 11)], fill=wood_dark)
    d.line([(13, 11), (14, 11)], fill=wood_dark)
    d.line([(10, 13), (14, 13)], fill=seam)
    # Torso / straw sack
    d.rectangle([16, 16, 39, 31], fill=burlap_dark, outline=seam)
    d.rectangle([21, 21, 26, 26], outline=(184, 59, 50, 255))
    d.line([(23, 21), (23, 26)], fill=(184, 59, 50, 255))
    d.line([(21, 23), (26, 23)], fill=(184, 59, 50, 255))
    # Wood post / base / arms
    d.rectangle([0, 16, 15, 31], fill=wood, outline=wood_dark)
    d.rectangle([40, 16, 55, 31], fill=wood, outline=wood_dark)
    d.rectangle([32, 0, 63, 15], fill=burlap_dark, outline=seam)
    img.save(OUT / "dummy.png")


def draw_cannon():
    img = Image.new("RGBA", (128, 64), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)
    iron = (66, 72, 82, 255)
    iron_dark = (38, 41, 46, 255)
    iron_light = (125, 134, 148, 255)
    wood = (107, 76, 42, 255)
    wood_dark = (71, 50, 27, 255)
    brass = (184, 140, 59, 255)
    # Barrel section
    d.rectangle([0, 0, 95, 31], fill=iron, outline=iron_dark)
    for x in range(8, 96, 24):
        d.rectangle([x, 0, x + 3, 31], fill=iron_light, outline=iron_dark)
    d.rectangle([0, 0, 95, 3], fill=iron_light)
    d.rectangle([40, 12, 55, 20], fill=brass, outline=iron_dark)
    # Carriage & wheels section
    d.rectangle([0, 32, 127, 63], fill=wood, outline=wood_dark)
    for x in range(0, 128, 16):
        d.line([(x, 32), (x, 63)], fill=wood_dark)
    for x in (16, 48, 80, 112):
        d.ellipse([x - 10, 38, x + 10, 58], fill=iron_dark, outline=iron_light)
        d.ellipse([x - 4, 44, x + 4, 52], fill=brass)
    # Iron cap detail
    d.rectangle([96, 0, 127, 31], fill=iron_dark, outline=iron_light)
    d.ellipse([104, 8, 120, 24], fill=(20, 22, 26, 255), outline=iron_light)
    img.save(OUT / "cannon.png")


if __name__ == "__main__":
    for name in SHEETS:
        draw_sheet(name)
    draw_dummy()
    draw_cannon()
    print("Generated 8 entity textures in", OUT)
