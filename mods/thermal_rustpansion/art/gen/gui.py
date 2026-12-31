#!/usr/bin/env python3
"""Draws the screens under textures/gui/. Every position is the one the hooks use (hooks/src/glue/: screens.rs,
dynamos.rs, cells.rs, names.rs, lights.rs, plates.rs, diagrams.rs); nothing is read from the original sheets.

Machine sheets keep the bars the hooks cut out at x 208: energy (y 100, 16x42), scale (y 142, 16x16),
progress (y 158, 24x16), tank lines (y 174, 16x60).

    python mods/thermal_rustpansion/art/gen/gui.py
"""
from PIL import Image

from lib import TEX, finish, grid, mix, ramp, rect, rgba, save

FACE, LIGHT, SHADE, LINE = "c6c6c6", "ffffff", "6a6a6a", "2f2f2f"
WELL, WELL_EDGE = "8b8b8b", "3a3a3a"

SCALES = {  # 16x16 icons, rows of character ramps 0 (dark) .. 5 (light)
    "Flame": ("5a1200 a82800 e05a08 ff8c1a ffc23c fff2a0", """
        .......1........ .......12....... ......122....1.. ...1..1232...1.. ...12.12331.12.. ..122112343122..
        ..1232234432221. .12343344443321. .12344345543321. .12334455544321. 1233445555443321 1233455555544321
        .12345555554321. .12334555543321. ..123344443321.. ...1122222211..."""),
    "Alchemy": ("2c3440 3a5a7a 3f8fc4 58b8e8 a8e4fa f2fdff", """
        .....000000..... .....055550..... ......0550...... ......0440...... ......0450...... ......0450......
        .....045540..... ....04433440.... ...0442332440... ..044233333440.. ..042333353340.. .04233533333340.
        .04233333333240. .04223333532240. ..042222222240.. ...0000000000..."""),
    "Flux": ("5a0000 8e0808 c41616 f03228 ff8a70 ffe0d0", """
        ........00000... .......0344420.. ......0344420... .....0344420.... ....0344420..... ...03444200000..
        ..034444444420.. ..003333444420.. ...00003444200.. .....0344420.... ....0344420..... ....034420......
        ...034420....... ...03420........ ..03420......... ..0000.........."""),
    "Sun": ("8a4a00 c47808 eca81a fccf38 ffe978 fffbd8", """
        .......22....... .2.....22.....2. ..2....33....2.. ...2.111111.2... ....13333331.... ...1334444331...
        ...1344554431... 2231345555431322 2231345555431322 ...1344554431... ...1334444331... ....13333331....
        ...2.111111.2... ..2....33....2.. .2.....22.....2. .......22......."""),
    "Snowflake": ("1c4a7a 2f7ab8 52a8e0 86d0f6 c2ecff ffffff", """
        .......44....... ....4..55..4.... .....4.55.4..... ..4...4554...4.. .33.4..55..4.33. ..344..55..443..
        ....344554433... 4455555555555544 4455555555555544 ...334455443.... ..344..55..443.. .33.4..55..4.33.
        ..4...4554...4.. .....4.55.4..... ....4..55..4.... .......44......."""),
    "Crush": ("26282c 45494f 6a7078 949ca4 c0c8ce f0f4f6", """
        .00000000000000. .05444444444430. .04333333333320. .04322222222210. .00000000000000. ....0.0..0.0....
        ....2.2..2.2.... .....2....2..... .......44....... ..3...4343..4... .343.433224.332. 0000000000000000
        0544444444444430 0433333333333320 0432222222222210 0000000000000000"""),
    "Saw": ("24282c 4a5258 78838a a6b0b6 d0d8dc ffffff", """
        ......0..0...... ...0.050040.0... ..040543340340.. ..034433334430.. .00343333334300. .04333322333340.
        003332200223300. .05332011023350. .05332011023350. .00332200223300. .04333322333340. .00343333334300.
        ..034433334430.. ..040343340340.. ...0.040030.0... ......0..0......"""),
    "Bubble": ("1c3a7a 2a5cb4 3f86de 6cb0f4 b0dafd ffffff", """
        ..........000... .........03330.. ...000...035430. ..03330..034330. .0355430..0330.. .0354330...00...
        .0343330........ ..03330...0000.. ...000...033330. ........03355430 ..00....03554330 .0330...03443330
        034330..03333330 035430...033330. .0330.....0000.. ..00............"""),
}
ARROW = """........................ ........................ .............00......... .............030........
    .............0430....... 00000000000000343330.... 0555555555555544333300.. 044444444444444433333300 
    033333333333333333222200 0222222222222222222200.. 00000000000000222220.... .............0220.......
    .............020........ .............00......... ........................ ........................"""
DROP3 = "...0... ..030.. ..040.. .04330. 0543330 0543320 0433220 .02220. ..000.."


def cells(text, width):
    """Rows split on spaces; every row is made exactly `width` characters."""
    return [row.ljust(width, ".")[:width] for row in text.split()]


def arrow_kind(kind):
    if kind == "Arrow_Right":
        return grid(cells(ARROW, 24), ramp("1f4a22 2c7a32 3aa444 5cc862 a4eaa0 e4ffe0".split()))
    img = Image.new("RGBA", (24, 16))
    for i in range(3):
        img.alpha_composite(grid(DROP3, ramp("143a78 1f5cb0 3080dc 58a8f4 98d0ff e8f8ff".split())), (8 * i, 2 + 2 * (i % 2)))
    return img.transpose(Image.Transpose.FLIP_LEFT_RIGHT) if kind == "Fluid_Left" else img


def box(img, x, y, w, h, fill, light, dark):
    rect(img, x, y, w, h, fill)
    rect(img, x, y, w, 1, light)
    rect(img, x, y, 1, h, light)
    rect(img, x, y + h - 1, w, 1, dark)
    rect(img, x + w - 1, y, 1, h, dark)


def panel(img, w, h, x=0, y=0):
    """A raised plate: dark rim with cut corners, lit from the top left."""
    rect(img, x, y, w, h, LINE)
    box(img, x + 1, y + 1, w - 2, h - 2, FACE, LIGHT, SHADE)
    rect(img, x + 2, y + 2, w - 4, 1, "dedede")
    rect(img, x + 2, y + h - 3, w - 4, 1, "a4a4a4")
    for cx, cy in ((x, y), (x + w - 1, y), (x, y + h - 1), (x + w - 1, y + h - 1)):
        img.putpixel((cx, cy), (0, 0, 0, 0))


def slot(img, x, y):
    box(img, x - 1, y - 1, 18, 18, WELL, WELL_EDGE, LIGHT)
    rect(img, x, y, 16, 1, "7c7c7c")


def inventory(img, y):
    for row in range(3):
        for col in range(9):
            slot(img, 8 + 18 * col, y + 18 * row)
    for col in range(9):
        slot(img, 8 + 18 * col, y + 58)


def energy_bar(full):
    """16x42: a cell of stacked red charge plates; dark when empty."""
    img = Image.new("RGBA", (16, 42), rgba("26181a"))
    tones = "ff6a52 e02a20 b01410 7c0808".split() if full else "4a2426 3c1a1c 321416 280e10".split()
    for y in range(1, 41):
        step = (y - 1) % 5
        for x in range(1, 15):
            t = 3 if step == 4 else min(3, step // 2 + (x > 10))
            img.putpixel((x, y), rgba(tones[t]))
    rect(img, 7, 1, 2, 40, mix(tones[0], "ffffff", 0.25 if full else 0.05))
    return img


def tank_lines():
    """16x60: glass shine and the scale's marks, clear between them."""
    img = Image.new("RGBA", (16, 60))
    for i in range(1, 10):
        y, w = 6 * i - 1, 9 if i == 5 else 5
        rect(img, 0, y, w, 1, "6e0f0f")
        rect(img, 0, y + 1, w, 1, "c85a5a60")
    rect(img, 13, 3, 1, 54, "ffffff50")
    return img


def ghost(img):
    """A sprite's empty place on the panel: its shape pressed into the plate."""
    out = Image.new("RGBA", img.size)
    for y in range(img.height):
        for x in range(img.width):
            if img.getpixel((x, y))[3]:
                clear = x == 0 or y == 0 or not img.getpixel((x - 1, y))[3] or not img.getpixel((x, y - 1))[3]
                out.putpixel((x, y), rgba("6c6c6c" if clear else "9a9a9a"))
    return out


def machine(name, scale, progress, slots=(), energy=None, scale_at=None, arrows=(), gauges=(), height=166, inv=84):
    img = Image.new("RGBA", (256, 256))
    panel(img, 176, height)
    inventory(img, inv)
    for x, y in slots:
        slot(img, x, y)
    icon = grid(cells(SCALES[scale][1], 16), ramp(SCALES[scale][0].split()))
    lines = tank_lines()
    if energy:
        x, y = energy
        box(img, x - 1, y - 1, 18, 44, WELL, WELL_EDGE, LIGHT)
        img.paste(energy_bar(False), energy)
    if scale_at:
        img.alpha_composite(ghost(icon), scale_at)
    for at, kind in arrows:
        img.alpha_composite(ghost(arrow_kind(kind)), at)
    for x, y in gauges:
        box(img, x - 1, y - 1, 18, 62, "787c80", WELL_EDGE, LIGHT)
    img.paste(energy_bar(True), (208, 100))
    img.paste(icon, (208, 142))
    img.paste(arrow_kind(progress), (208, 158))
    img.paste(lines, (208, 174))
    for box_ in ((208, 100, 224, 142), (208, 142, 224, 158), (208, 158, 232, 174), (208, 174, 224, 234)):
        assert img.crop(box_).getbbox(), f"{name}: empty bar at {box_}"
    save(f"gui/{name}", img)


E_, S_, TANK, LEFT, CHARGE = (8, 8), (80, 18), (152, 9), (8, 9), (8, 53)
RIGHT = "Arrow_Right"


def machines():
    out3 = ((56, 26), (116, 26), (134, 26), (116, 53), CHARGE)
    arrow = (((79, 34), RIGHT),)
    machine("furnace", "Flame", RIGHT, ((56, 26), (116, 35), CHARGE), E_, (56, 44), arrow)
    machine("pulverizer", "Crush", RIGHT, out3, E_, (56, 44), arrow)
    machine("sawmill", "Saw", RIGHT, out3, E_, (56, 44), arrow)
    machine("smelter", "Flame", RIGHT, ((32, 26),) + out3, E_, (44, 44), arrow)
    machine("insolator", "Sun", RIGHT, ((32, 26), (56, 26), (116, 26), (116, 53), CHARGE), E_, (44, 44), arrow, (TANK,))
    machine("crucible", "Flame", "Fluid_Right", ((56, 26), CHARGE), E_, None, (((103, 34), "Fluid_Right"),), (TANK,))
    machine("transposer", "Bubble", "Fluid_Right", ((44, 19), (80, 19), (80, 49), CHARGE), E_, None,
            (((112, 19), "Fluid_Right"),), (TANK,))
    machine("precipitator", "Snowflake", "Fluid_Left", ((80, 49), CHARGE), E_, None,
            (((112, 49), "Fluid_Left"),), (TANK,))
    # One progress picture serves both of the extruder's arrows.
    machine("extruder", "Alchemy", "Fluid_Right", ((80, 49),), None, None,
            (((40, 49), "Fluid_Right"), ((112, 49), "Fluid_Right")), (LEFT, TANK))
    machine("charger", "Flux", RIGHT, ((44, 35), (80, 35), (125, 35), CHARGE), E_)
    machine("accumulator", "Alchemy", RIGHT, gauges=(TANK,))
    buffer = tuple((8 + 18 * c, y) for y in (74, 92) for c in range(9))
    machine("assembler", "Alchemy", RIGHT, ((56, 34), (116, 35), CHARGE) + buffer, E_, gauges=(TANK,), height=205, inv=123)
    fuel, flame = ((44, 35),), (98, 35)
    machine("dynamo_steam", "Flame", RIGHT, fuel, S_, flame, gauges=(LEFT, TANK))
    machine("dynamo_magmatic", "Flame", RIGHT, (), S_, gauges=(TANK,))
    machine("dynamo_compression", "Alchemy", RIGHT, (), S_, gauges=(LEFT, TANK))
    machine("dynamo_reactant", "Alchemy", RIGHT, fuel, S_, flame, gauges=(TANK,))
    machine("dynamo_enervation", "Flux", RIGHT, fuel, S_, flame)
    machine("energy_cell", "Alchemy", RIGHT, (), S_)


CHECK = "............ ..........33 .........332 33......332. 332....332.. .332..332... ..332332.... ...3332..... ....32......"
CROSS = "33.....33 332...332 .332.332. ..33332.. ...333... ..33332.. .332.332. 332...332 32.....32"
PLUS = "..33.. ..32.. 333333 322222 ..32.. ..32.."
MINUS = "333333 222222"
TURN = "...3333... .333223333 .32....333 33....3333 32........ 32........ 33......33 .33....33. .33333332. ...3322..."
BULB = "..3333.. .344443. 34444443 34455443 34455443 .344443. ..3443.. ..2222.. ..1111.. ..2222.. ...11..."
DROP = "...33... ...33... ...33... .333333. ..3333.. ...33... ........ 44444444 42222224 42222224 44444444"  # an item falling on the plate


def button(img, x, y, size, art, tones, state=0):
    """A button picture at a sheet corner; state 0 rest, 1 pointed at, 2 cannot be pressed."""
    fill = ("9c9c9c", "a6b4dc", "5c5c5c")[state]
    rect(img, x, y, size, size, LINE)
    box(img, x + 1, y + 1, size - 2, size - 2, fill, mix(fill, "ffffff", 0.55), mix(fill, "000000", 0.4))
    icon = grid(cells(art, len(art.split()[-1])), ramp(tones if state < 2 else "3a3a3a 444444 4c4c4c 7c7c7c 868686 909090".split()))
    img.alpha_composite(icon, (x + (size - icon.width) // 2, y + (size - icon.height) // 2))


GREEN = "0c2a0c 164a18 1f6a22 3cc040 7ae87a c8ffc8".split()
RED = "2a0808 4a1010 701616 e03a30 ff8070 ffd0c8".split()
GOLD = "3a2806 6a4a10 9a7420 f0c840 fff0a0 ffffff".split()
WHITE = "1c1c1c 303030 484848 f4f4f4 ffffff ffffff".split()


def field(img, x, y, w, h):
    """A dark text box or list, drawn one pixel out."""
    box(img, x - 1, y - 1, w + 2, h + 2, "18181a", WELL_EDGE, LIGHT)


def names(name, boxes, set_at, add_at):
    """A screen of names.rs: text boxes, list, slider and three rows of button pictures."""
    img = Image.new("RGBA", (256, 256))
    panel(img, 176, 166)
    for b in boxes:
        field(img, *b)
    for state in range(3):
        for i, (art, tones) in enumerate(((CHECK, GREEN), (CROSS, RED))):
            button(img, set_at[0] + 20 * i, set_at[1] + 20 * state, 20, art, tones, state)
        for i, (art, tones) in enumerate(((PLUS, GREEN), (MINUS, RED))):
            button(img, add_at[0] + 16 * i, add_at[1] + 16 * state, 16, art, tones, state)
    return img


def panels():
    img = names("tesseract", ((102, 27, 26, 11), (8, 43, 128, 11), (7, 58, 130, 104), (140, 58, 14, 102)),
                (208, 192), (208, 128))
    save("gui/tesseract", img)

    img = names("plate_teleport", ((28, 27, 100, 11), (28, 57, 108, 11), (7, 73, 130, 87), (140, 73, 14, 87)),
                (176, 0), (176, 60))
    box(img, 9, 8, 12, 32, "26181a", WELL_EDGE, LIGHT)  # the RF bar: plates.rs fills 8 wide from (10, 8)
    save("gui/plate_teleport", img)

    img = Image.new("RGBA", (256, 256))
    panel(img, 176, 100)
    for state in range(3):
        button(img, 176, 14 * state, 14, MINUS, RED, state)
        button(img, 190, 14 * state, 14, PLUS, GREEN, state)
    button(img, 176, 42, 20, DROP, GOLD)      # takes dropped items too
    button(img, 176, 62, 20, DROP, GOLD, 2)   # does not
    save("gui/plate", img)

    img = Image.new("RGBA", (256, 256))
    panel(img, 176, 100)
    box(img, 52, 25, 72, 14, "373737", WELL_EDGE, LIGHT)
    box(img, 134, 23, 18, 18, "18181a", WELL_EDGE, LIGHT)
    for x in (8, 63, 118):
        box(img, x - 1, 57, 52, 14, "404040", WELL_EDGE, LIGHT)
    for state in range(3):
        button(img, 176, 20 * state, 20, BULB, "3a3a30 50503c 6a6450 a49a70 c0b480 d0c490".split(), state)
        button(img, 196, 20 * state, 20, BULB, GOLD, state)
        button(img, 216, 20 * state, 20, TURN, WHITE, state)
    save("gui/light", img)

    img = Image.new("RGBA", (16, 16))
    rect(img, 0, 0, 2, 12, "f0f2f4")
    save("gui/slider_light", img)


def schematic():
    """The schematic's screen has no file of the original's in the mod, so there is no size to keep."""
    img = Image.new("RGBA", (256, 256))
    panel(img, 176, 166)
    inventory(img, 84)
    for i in range(9):
        slot(img, 30 + 18 * (i % 3), 17 + 18 * (i // 3))
    path = TEX / "gui/schematic.png"
    if not path.exists():
        img.save(path)
    save("gui/schematic", img)


machines()
panels()
schematic()
finish(__file__)
