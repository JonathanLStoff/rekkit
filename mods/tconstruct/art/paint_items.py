from pathlib import Path

from PIL import Image

OUT = Path(__file__).resolve().parents[1] / "content/assets/tconstruct/textures/item"

KEY = {
    "O": (40, 40, 40, 255),
    "D": (104, 104, 104, 255),
    "M": (150, 150, 150, 255),
    "L": (196, 196, 196, 255),
    "H": (230, 230, 230, 255),
}

ROD = [
    ".............DML",
    "............DML.",
    "...........DML..",
    "..........DML...",
    ".........DML....",
    "........DML.....",
    ".......DML......",
    "......DML.......",
    ".....DML........",
    "....DML.........",
    "...DML..........",
    "..DML...........",
    ".DML............",
    "DML.............",
    "ML..............",
    "L...............",
]

LARGE_ROD = [
    "............DMML",
    "...........DMML.",
    "..........DMML..",
    ".........DMML...",
    "........DMML....",
    ".......DMML.....",
    "......DMML......",
    ".....DMML.......",
    "....DMML........",
    "...DMML.........",
    "..DMML..........",
    ".DMML...........",
    "DMML............",
    "MML.............",
    "ML..............",
    "L...............",
]

INGOT = [
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "",
    "..OOOOOOOOOOOO..",
    ".OLLLMMMMMMMMDO.",
    ".OLMMMMMMMMMMDO.",
    ".OMMMMMMMMMMDDO.",
    "..OOOOOOOOOOOO..",
]

PICKAXE_HEAD = [
    "......OOOOOO....",
    "....OOLLMMMMOO..",
    "...OLM......MDO.",
    "..OLM........MDO",
    ".OLM.........MDO",
    ".OD.............",
]

SHOVEL_HEAD = [
    "........OOO.....",
    ".......OLLMO....",
    "......OLMMMMO...",
    ".....OLMMMMMDO..",
    ".....OLMMMMMDO..",
    "....OLMMMMMDDO..",
    "....OMMMMMDDO...",
    "....OMMMMDDO....",
    ".....OMMDDO.....",
    ".....ODDDO......",
    "......OOO.......",
]

AXE_HEAD = [
    "....OOOOOO......",
    "...OLLLMMO......",
    "..OLMMMMMMOOO...",
    "..OLMMMMMMMMMO..",
    "..OMMMMMMMMMDO..",
    "...OMMMMMMMMDO..",
    "....OMMMMMMDO...",
    "....OOOOOOOO....",
]

BROAD_AXE_HEAD = [
    "OOO.......OOO...",
    "OLMO.....OLMMO..",
    "OLMMO...OLMMMMO.",
    "OLMMMOOLMMMMMDO.",
    "OLMMMMMMMMMMDDO.",
    "OLMMMMMMMMMMDDO.",
    ".OMMMMMMMMMMDDO.",
    "..OOMMMMMMDDOO..",
    "....OOOOOOO.....",
]

SWORD_BLADE = [
    ".............OLO",
    "............OLMO",
    "...........OLMMO",
    "..........OLMMDO",
    ".........OLMMDO.",
    "........OLMMDO..",
    ".......OLMMDO...",
    "......OLMMDO....",
]

KNIFE_BLADE = [
    "...........OLMDO",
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
    "..OOO",
    ".OMDO",
    "..OO",
]

LARGE_BLADE = [
    ".........OOOOOO..",
    "........OLLMMMDO.",
    ".......OLMMMMMDO.",
    "......OLMMMMMMDO.",
    ".....OLMMMMMMMDO.",
    "....OLMMMMMMMMDO.",
    "...OLMMMMMMMMMDO.",
    "...OOOOOOOOOOOO..",
]

CHISEL_HEAD = [
    "............OOO.",
    "...........OLLMO",
    "..........OLMMDO",
    ".........OLMMDO.",
    "........OLMMDO..",
    ".......OLMMDO...",
    "......OMMDO....",
    ".....OODO.......",
]

LARGE_GUARD = [
    ".OMO............",
    "..OMO...........",
    "...OMO..........",
    "....OMO.........",
    ".....OMO........",
    "......OMO.......",
    ".......OMO......",
    "........OMO.....",
    ".........OMO....",
    "..........OMO...",
    "...........OMO..",
    "............OMO.",
]

MEDIUM_GUARD = [
    "...OOOOOOOOOOO..",
    "..OLLMMMMMMMMDO.",
    "..OLMMMMMMMMMDO.",
    "..ODDDDDDDDDDDO.",
    "...OOOOOOOOOOO..",
]

CROSSBAR = [
    "..OOOOOOOOOOOOO.",
    ".OLLMMMMMMMMMMDO",
    ".OLMMMMMMMMMMMDO",
    ".ODDDDDDDDDDDDDO",
    "..OOOOOOOOOOOOO.",
]

FULL_GUARD = [
    ".....OOOOOO.....",
    "....OLMMMMDO....",
    "...OLM....MDO...",
    "...OM......DO...",
    "...OM......DO...",
    "....OMM...DDO...",
    "....ODDDDDDO....",
    ".....OOOOOO.....",
]

BINDING = [
    "..OOOOOOOOOOOO..",
    ".OLLMMMMMMMMMDO.",
    ".OLMMMMMMMMMMDO.",
    "..ODDDDDDDDDDDO.",
    "...OOOOOOOOOO...",
]

TOUGH_BINDING = [
    "......OOOOO.....",
    ".....OLLMMMO....",
    "....OLMMMMDDO...",
    "....OLM...MDO...",
    "....OMM...DDO...",
    ".....OMMDDDO....",
    "......OODDO.....",
    "........OO......",
]

FRYING_PAN_HEAD = [
    "......OOOOOO....",
    "....OOLLLMMMOO..",
    "...OLLMMMMMMMDO.",
    "..OLMMMMMMMMMDO.",
    "..OLMMMMMMMMMDO.",
    "..OMMMMMMMMMDDO.",
    "...OMMMMMMMDDO..",
    "....OOODDDOOO...",
    ".......OOO......",
]

BATTLESIGN_HEAD = [
    "...OOOOOOOOOO...",
    "...OLLLLLLLMMDO.",
    "...OLMMMMMMMMDO.",
    "...OLMMMMMMMMDO.",
    "...OLMMMMMMMMDO.",
    "...OMMMMMMMMDDO.",
    "...OMMMMMMMMDDO.",
    "...OOOOOOOOOOOO.",
]

LARGE_PLATE = [
    "....OOOOOOOOOO..",
    "....OLLMMMMMMDO.",
    "....OLMMMMMMMDO.",
    "....OMMMMMMMDDO.",
    "....OMMMMMMDDDO.",
    "....OOOOOOOOOOO.",
]

SCYTHE_BLADE = [
    "............OOO..",
    "........OOLLLMMO.",
    "....OOLLMMMMMDO..",
    "..OLLMMMMMMDO....",
    ".OLMMMMMDO.......",
    ".OLMMMDO.........",
    "OLMMDO...........",
    "OMDO.............",
    "OO...............",
]

EXCAVATOR_HEAD = [
    "..OOOOOOOOOOOO..",
    "..OLLLLMMMMMMDO.",
    "..OLMMMMMMMMMDO.",
    "..OLMMMMMMMMMDO.",
    "..OMMMMMMMMMMDO.",
    "..OMMMMMMMMMDDO.",
    "...OMMMMMMMDDO..",
    "....OOOOOOOOO...",
]

HAMMER_HEAD = [
    ".....OOOOOOOOO..",
    ".....OLLLLLLMDO.",
    ".....OLMMMMMMDO.",
    ".....OLMMMMMMDO.",
    ".....OMMMMMMDDO.",
    ".....OMMMMMMDDO.",
    ".....OOOOOOOOOO.",
]

BOWSTRING = [
    "................",
    ".............ML.",
    "............ML..",
    "...........ML...",
    "..........ML....",
    "..........ML....",
    ".........ML.....",
    "........ML......",
    ".......ML.......",
    "......ML........",
    ".....ML.........",
    ".....ML.........",
    "....ML..........",
    "...ML............",
    "................",
    "................",
]

FLETCHING = [
    "................",
    "................",
    "................",
    "...........LO...",
    "..........LO....",
    ".........LO.....",
    "........LO......",
    ".......LO.......",
    "......LO........",
    ".....LO.........",
    "....LO..........",
    "...LO...........",
    "..LO............",
    "................",
    "................",
    "................",
]

ARROWHEAD = [
    "..........OOOO..",
    "..........OLLMO.",
    "..........OLMMDO",
    "..........OLMDO.",
    "..........OMDO..",
    "..........OODO..",
]

EFFECT = [
    "..H.............",
    "..............H.",
    "............H...",
]

BROKEN_HEAD = [
    "........OOOO....",
    ".......OLLMO....",
    "......OLMMO.O...",
    ".....OLMMO..O...",
    ".....OLMO.O.O...",
    "....OLMMO..O....",
    "....OMMO........",
    "....OOO.........",
]

TOOL_MAPS = {
    "broadsword": [
        "................",
        "................",
        "..........OLMMDO",
        ".........OLMMDO",
        "........OLMMDO",
        ".......OLMMDO",
        "......OLMMDO",
        ".....OLMMDO",
        "....OLMMDO",
        "..b..LMO........",
        "...bLMO.........",
        "...ob...........",
        "..no.b..........",
        ".no...b.........",
        ".n..............",
        "................",
    ],
    "longsword": [
        "................",
        ".............LO.",
        "............LDO.",
        "...........LDO..",
        "..........LDO...",
        ".........LDO....",
        "........LDO.....",
        ".......LDO......",
        "......DDDD......",
        "..b..LO.........",
        "...bLO..........",
        "...ob...........",
        "..no.b..........",
        ".no...b.........",
        ".n..............",
        "................",
    ],
    "rapier": [
        "................",
        "..............L.",
        ".............L..",
        "............L...",
        "...........L....",
        "..........L.....",
        ".........L......",
        "........L.......",
        ".......L........",
        "......L.........",
        "....bL..........",
        "...bbb..........",
        "..nob...........",
        ".no.............",
        ".n..............",
        "................",
    ],
    "dagger": [
        "................",
        "................",
        "................",
        "................",
        "................",
        "................",
        "........LO......",
        ".......LO.......",
        "......LO........",
        "..b..LO.........",
        "...bLO..........",
        "...ob...........",
        "..no.b..........",
        ".no...b.........",
        ".n..............",
        "................",
    ],
    "cutlass": [
        "................",
        "............LO..",
        "...........LMO..",
        "..........LMO...",
        "..........LMO...",
        ".........LMO....",
        "........LMO.....",
        ".......LO.......",
        "......LO........",
        "..b..LO.........",
        "...bLO..........",
        "...ob...........",
        "..no.b..........",
        ".no...b.........",
        ".n..............",
        "................",
    ],
    "cleaver": [
        "................",
        "................",
        "........OOOOOOO.",
        "........OLMMMMO.",
        "........OLMMMMO.",
        "........OMMMMMO.",
        "........OMMMMMO.",
        "........ODDDDDO.",
        ".......D........",
        "..b...D.........",
        "...b.D..........",
        "...ob...........",
        "..no.b..........",
        ".no...b.........",
        ".n..............",
        "................",
    ],
    "battleaxe": [
        "................",
        "......OOO.......",
        "....OOLMMO......",
        "...OLMMDO.......",
        "..OLMMDO........",
        ".OLMDO..........",
        ".OOOOOO......O..",
        "......OOO...OMO.",
        "......nb...ODMO.",
        ".....no....DMLO.",
        "....no....OMMO..",
        "...no.....DMLO..",
        "..no.....OMLO...",
        ".no......OLO....",
        ".n.......OO.....",
        "................",
    ],
    "pickaxe": [
        "................",
        "................",
        "..........LMMO..",
        "........OM...MO.",
        "........O.no.DO.",
        ".........no.....",
        "........no......",
        ".......no.......",
        "......no........",
        ".....ab.........",
        "....no..........",
        "...no...........",
        "..no............",
        ".no.............",
        ".n..............",
        "................",
    ],
    "shovel": [
        "................",
        "...........OO...",
        "..........OLMO..",
        ".........OLMMMO.",
        ".........OLMMMO.",
        ".........OMMMMO.",
        ".........ODDDDO.",
        "........noODO...",
        "......no........",
        ".....no.........",
        "....ab..........",
        "...no...........",
        "..no............",
        ".no.............",
        ".n..............",
        "................",
    ],
    "hatchet": [
        "................",
        "............OO..",
        "..........OLMMO.",
        ".........OLMMMO.",
        ".........OLMMMO.",
        ".........OMMMO..",
        "........oODDO...",
        ".......no.......",
        "......no........",
        ".....no.........",
        "....ab..........",
        "...no...........",
        "..no............",
        ".no.............",
        ".n..............",
        "................",
    ],
    "mattock": [
        "................",
        "......OOO.......",
        "....OOLMMO......",
        "...OLMMDO.......",
        "..OLMMDO........",
        ".OLMDO..........",
        ".OOOOOO.........",
        "......OOO.......",
        "......nbOLMDO...",
        ".....no.OMMDO...",
        "....no..OMDDO..",
        "...no...ODDDO..",
        "..no....OOO....",
        ".no.............",
        ".n..............",
        "................",
    ],
    "scythe": [
        "................",
        "..........LO....",
        "............L...",
        "............L...",
        "...........L....",
        "..........L.....",
        ".........L......",
        ".......no.......",
        "......no........",
        ".....ab.........",
        "....no..........",
        "...no...........",
        "..no............",
        ".no.............",
        ".n..............",
        "................",
    ],
    "frypan": [
        "................",
        "..........OOO...",
        ".........OLMMO..",
        "........OLMMMMO.",
        "........OMMMMMO.",
        "........OMMMMMO.",
        ".........ODDDO..",
        ".......no.......",
        "......no........",
        ".....ab.........",
        "....no..........",
        "...no...........",
        "..no............",
        ".no.............",
        ".n..............",
        "................",
    ],
    "battlesign": [
        "................",
        "................",
        "........OOOOOOO.",
        "........OLMMMMO.",
        "........OMMMMMO.",
        "........OMMMMMO.",
        "........ODDDDDO.",
        ".......no.......",
        "......no........",
        ".....ab.........",
        "....no..........",
        "...no...........",
        "..no............",
        ".no.............",
        ".n..............",
        "................",
    ],
    "chisel": [
        "................",
        "................",
        ".............L..",
        "............LO..",
        "...........LO...",
        "..........LO....",
        ".........LO.....",
        "........LO......",
        ".......LO.......",
        ".....no.........",
        "....ab..........",
        "...no...........",
        "..no............",
        ".no.............",
        ".n..............",
        "................",
    ],
    "hammer": [
        "................",
        ".......OOOOOOOO.",
        ".......OLMMMMMO.",
        ".......OMMMMMMO.",
        ".......ODDDDDDO.",
        ".........no.....",
        "........no......",
        ".......no.......",
        "......no........",
        ".....ab.........",
        "....no..........",
        "...no...........",
        "..no............",
        ".no.............",
        ".n..............",
        "................",
    ],
    "excavator": [
        "................",
        ".......OOOOOOOO.",
        ".......OLMMMMMO.",
        ".......OMMMMMMO.",
        ".......OMMMMMMO.",
        ".......OMMMMMMO.",
        ".......ODDDDDDO.",
        ".......no.......",
        "......no........",
        ".....ab.........",
        "....no..........",
        "...no...........",
        "..no............",
        ".no.............",
        ".n..............",
        "................",
    ],
    "lumber_axe": [
        "................",
        "............OOO.",
        "..........OLMMO.",
        "........OLMMMMO",
        "......OLMMMMMDO",
        "......OMMMMMDDO",
        "........ODDDDO",
        ".......no.......",
        "......no........",
        ".....ab.........",
        "....no..........",
        "...no...........",
        "..no............",
        ".no.............",
        ".n..............",
        "................",
    ],
}

TOOL_CELLS = {
    "O": ("head", (40, 40, 40, 255)),
    "D": ("head", (104, 104, 104, 255)),
    "M": ("head", (150, 150, 150, 255)),
    "L": ("head", (196, 196, 196, 255)),
    "n": ("handle", (70, 70, 70, 255)),
    "o": ("handle", (125, 125, 125, 255)),
    "a": ("accessory", (45, 45, 45, 255)),
    "b": ("accessory", (150, 150, 150, 255)),
}

GREY_MAPS = {
    "rod": ROD,
    "large_rod": LARGE_ROD,
    "tough_rod": LARGE_ROD,
    "ingot": INGOT,
    "pickaxe_head": PICKAXE_HEAD,
    "shovel_head": SHOVEL_HEAD,
    "axe_head": AXE_HEAD,
    "broad_axe_head": BROAD_AXE_HEAD,
    "sword_blade": SWORD_BLADE,
    "knife_blade": KNIFE_BLADE,
    "large_blade": LARGE_BLADE,
    "chisel_head": CHISEL_HEAD,
    "large_guard": LARGE_GUARD,
    "medium_guard": MEDIUM_GUARD,
    "crossbar": CROSSBAR,
    "full_guard": FULL_GUARD,
    "binding": BINDING,
    "tough_binding": TOUGH_BINDING,
    "frying_pan_head": FRYING_PAN_HEAD,
    "battlesign_head": BATTLESIGN_HEAD,
    "large_plate": LARGE_PLATE,
    "scythe_blade": SCYTHE_BLADE,
    "excavator_head": EXCAVATOR_HEAD,
    "hammer_head": HAMMER_HEAD,
    "bowstring": BOWSTRING,
    "fletching": FLETCHING,
    "arrowhead": ARROWHEAD,
    "tool_effect": EFFECT,
    "tool_head_broken": BROKEN_HEAD,
}

PLAIN = {
    "seared_brick": ((150, 72, 56), "brick"),
    "slime_crystal": ((120, 200, 90), "gem"),
    "blue_slime_crystal": ((60, 120, 220), "gem"),
    "lava_crystal": ((240, 100, 20), "gem"),
    "essence_crystal": ((80, 220, 160), "gem"),
    "mossball": ((90, 120, 60), "nugget"),
    "necrotic_bone": ((220, 215, 195), "rod"),
    "paper_stack": ((235, 230, 215), "sheet"),
    "blank_pattern": ((235, 230, 215), "sheet"),
    "gold_cast": ((222, 190, 64), "cast"),
    "stone_cast": ((118, 116, 112), "cast"),
    "cobalt_ingot": ((35, 86, 173), "ingot"),
    "ardite_ingot": ((165, 60, 20), "ingot"),
    "manyullyn_ingot": ((115, 40, 165), "ingot"),
    "tin_ingot": ((206, 212, 218), "ingot"),
    "aluminum_ingot": ((196, 210, 214), "ingot"),
    "bronze_ingot": ((202, 146, 66), "ingot"),
    "alubrass_ingot": ((200, 160, 90), "ingot"),
    "alumite_ingot": ((255, 180, 90), "ingot"),
    "steel_ingot": ((160, 160, 170), "ingot"),
    "obsidian_ingot": ((70, 40, 96), "ingot"),
    "pig_iron_ingot": ((240, 200, 190), "ingot"),
    "tin_nugget": ((206, 212, 218), "nugget"),
    "aluminum_nugget": ((196, 210, 214), "nugget"),
    "alubrass_nugget": ((200, 160, 90), "nugget"),
}


def shade(c, k):
    return tuple(max(0, min(255, v + k)) for v in c) + (255,)


def plain(name, col, shape):
    from PIL import ImageDraw

    img = Image.new("RGBA", (16, 16), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)
    dark = shade(col, -60)
    light = shade(col, 50)
    mid = shade(col, 0)
    if shape == "ingot":
        d.polygon([(1, 9), (4, 6), (14, 6), (15, 9), (12, 13), (2, 13)], fill=mid, outline=dark)
        d.line((4, 7, 13, 7), fill=light)
    elif shape == "nugget":
        d.ellipse((4, 5, 12, 12), fill=mid, outline=dark)
        d.point((6, 7), fill=light)
    elif shape == "gem":
        d.polygon([(8, 1), (14, 7), (8, 15), (2, 7)], fill=mid, outline=dark)
        d.line([(8, 1), (5, 7), (8, 15)], fill=light)
    elif shape == "brick":
        d.rectangle((1, 4, 14, 11), fill=mid, outline=dark)
        d.line((7, 4, 7, 7), fill=dark)
        d.line((1, 7, 14, 7), fill=dark)
    elif shape == "sheet":
        d.rectangle((3, 1, 12, 14), fill=mid, outline=dark)
        d.line((5, 5, 10, 5), fill=dark)
        d.line((5, 8, 10, 8), fill=dark)
    elif shape == "cast":
        d.rounded_rectangle((2, 4, 13, 12), 3, fill=mid, outline=dark)
        d.line((4, 6, 11, 6), fill=light)
    elif shape == "rod":
        d.line((2, 14, 13, 3), fill=mid, width=3)
        d.line((3, 13, 12, 4), fill=light)
    img.save(OUT / f"{name}.png")


def draw_map(rows):
    img = Image.new("RGBA", (16, 16), (0, 0, 0, 0))
    padded = list(rows) + [""] * (16 - len(rows))
    for y, row in enumerate(padded[:16]):
        row = row.ljust(16, ".")[:16]
        for x, ch in enumerate(row):
            if ch in KEY:
                img.putpixel((x, y), KEY[ch])
    return img


def centred(rows):
    cells = [(x, y, ch) for y, row in enumerate(rows) for x, ch in enumerate(row) if ch != "."]
    if not cells:
        return rows
    x0 = min(c[0] for c in cells)
    x1 = max(c[0] for c in cells)
    y0 = min(c[1] for c in cells)
    y1 = max(c[1] for c in cells)
    dx = (16 - (x1 - x0 + 1)) // 2 - x0
    dy = (16 - (y1 - y0 + 1)) // 2 - y0
    out = [["."] * 16 for _ in range(16)]
    for x, y, ch in cells:
        out[y + dy][x + dx] = ch
    return ["".join(r) for r in out]


def layer_image(rows, layer, keep_x=None):
    img = Image.new("RGBA", (16, 16), (0, 0, 0, 0))
    for y, row in enumerate(rows[:16]):
        for x, ch in enumerate(row[:16]):
            cell = TOOL_CELLS.get(ch)
            if cell and cell[0] == layer and (keep_x is None or x <= keep_x):
                img.putpixel((x, y), cell[1])
    return img


def head_centre_x(rows):
    xs = [x for row in rows for x, ch in enumerate(row) if TOOL_CELLS.get(ch, ("",))[0] == "head"]
    return (min(xs) + max(xs)) / 2


def main():
    OUT.mkdir(parents=True, exist_ok=True)
    for name, rows in GREY_MAPS.items():
        draw_map(centred(rows)).save(OUT / f"{name}.png")
    for name, (col, shape) in PLAIN.items():
        plain(name, col, shape)
    for tool, rows in TOOL_MAPS.items():
        for layer in ("head", "handle", "accessory"):
            layer_image(rows, layer).save(OUT / f"tool_{tool}_{layer}.png")
        layer_image(rows, "head", head_centre_x(rows)).save(OUT / f"{tool}_head_broken.png")


if __name__ == "__main__":
    main()
