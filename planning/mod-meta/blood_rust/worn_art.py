#!/usr/bin/env python3
"""worn_art.py: draws Blood Rust's worn armour sheets (64x32), demon chest and schematic saver, and writes the files that show them."""
import json
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parents[3]
ASSETS = ROOT / "mods/blood_rust/content/assets/blood_rust"
ITEMS = ROOT / "mods/blood_rust/content/data/blood_rust/horizon/item"
WORN = ASSETS / "textures/entity/equipment"
SLOTS = {"helmet": "head", "plate": "chest", "leggings": "legs", "boots": "feet"}
# darkest to lightest plate colours, the trim's two, the glow
SETS = {
    "fire_omega": (["#1a0d0b", "#3a1510", "#5f2314", "#8a3517"], ["#a8430f", "#f08a1c"], "#ffe27a", lambda x, y: (x * 3 + y * 5) % 11 < 2 and y % 3 != 0),
    "water_omega": (["#0c1a36", "#15356a", "#1f569a", "#2f7cc4"], ["#6f93ad", "#c9e4ee"], "#9ff6ff", lambda x, y: (y + (x // 2) % 2) % 4 == 0),
    "earth_omega": (["#1d1a10", "#3a3420", "#574c2c", "#73683c"], ["#3f5a22", "#7fa03a"], "#d8ef7c", lambda x, y: (x * 7 + y * 3) % 13 < 3),
    "wind_omega": (["#59646b", "#8896a0", "#b4c2ca", "#dde8ec"], ["#8f8a5a", "#d9cf8e"], "#ffffff", lambda x, y: (x + y * 2) % 7 == 0),
}


def rgb(text):
    return tuple(int(text[i:i + 2], 16) for i in (1, 3, 5))


def worn(sheet, plates, trim, glow, marked):
    out = sheet.copy()
    for y in range(sheet.height):
        for x in range(sheet.width):
            r, g, b, a = sheet.getpixel((x, y))
            if not a:
                continue
            light = (r * 3 + g * 6 + b) / 10
            if r > 180 and g > 180:
                colour = rgb(glow)
            elif g > r * 0.5 and r > 100:
                colour = rgb(trim[1 if r > 170 else 0])
            else:
                step = min(3, int(light / 34))
                if marked(x, y):
                    colour = rgb(trim[1]) if step == 3 else rgb(trim[0]) if step == 2 else rgb(plates[min(3, step + 1)])
                else:
                    colour = rgb(plates[step])
            out.putpixel((x, y), (*colour, 255))
    return out


CHEST = {
    "k": "#140609", "d": "#2b0c12", "m": "#45131b", "r": "#651c25", "h": "#8a2a30",
    "g": "#7a5a1e", "G": "#c9992f", "b": "#d8cdb0", "e": "#ffb03a", "E": "#ffe9a0",
}
FRONT = [
    "................",
    "................",
    ".GgGGGGGGGGGGgG.",
    ".gbdhrdrrdrhdbg.",
    ".GbbdrmdmrmdbbG.",
    ".gdbbdkkkkdbbdg.",
    ".gkkkkkkkkkkkkg.",
    ".GmrdeEkkEedrmG.",
    ".grhmdekkedmhrg.",
    ".Gmrrdmddmdrrmg.",
    ".ghrkbkbbkbkrhG.",
    ".gmrdkbkkbkdrmg.",
    ".GrhmdkkkkdmhrG.",
    ".gmrrmddddmrrmg.",
    ".GgGgGgGGgGgGgG.",
    ".gkkkkkkkkkkkkg.",
]
SIDE = [
    "................",
    "................",
    ".GgGGGGGGGGGGgG.",
    ".gmhrmdrhrdmrhg.",
    ".GrrmdrrmrrdmrG.",
    ".gdmmdmddmmdddg.",
    ".gkkkkkkkkkkkkg.",
    ".GmrhdmrrhdmrhG.",
    ".grhrdrhrmdrhrg.",
    ".GrrmdrrhrdrmrG.",
    ".gmrrdmrrmdmrrg.",
    ".grhmdrmrhdrhmg.",
    ".GrrrdrhrrdrrmG.",
    ".gmrmdmrmrdmrrg.",
    ".GgGgGgGGgGgGgG.",
    ".gkkkkkkkkkkkkg.",
]
TOP = [
    "................",
    ".GgGGGgGGgGGGgG.",
    ".gmrhrdrhdrhrmg.",
    ".Grhrrdrrdrrhrg.",
    ".ghrmdmkkmdmrhG.",
    ".GrrdkGeeGkdrrG.",
    ".gddmGdkkdGmddg.",
    ".GrrkedGGdekrrg.",
    ".grhkedGGdekhrG.",
    ".gddmGdkkdGmddg.",
    ".GrrdkGeeGkdrrG.",
    ".ghrmdmkkmdmrhg.",
    ".Grhrrdrrdrrhrg.",
    ".gmrhrdrhdrhrmg.",
    ".GgGGGgGGgGGGgG.",
    "................",
]

SAVER = [
    "kkkkkkkkkkkkkkkk",
    "kGgddddddddddgGk",
    "kgmrrmrrmrrmrmgk",
    "kdrbbbbbbbbbbrdk",
    "kdmbhbbbbbbhbmdk",
    "kdrbbhhhhhhbbrdk",
    "kdrbbhbbbbhbbrdk",
    "kdmbbhbeebhbbmdk",
    "kdrbbhbeebhbbrdk",
    "kdrbbhbbbbhbbrdk",
    "kdmbbhhhhhhbbmdk",
    "kdrbhbbbbbbhbrdk",
    "kdrbbbbbbbbbbrdk",
    "kgmrrmrrmrrmrmgk",
    "kGgddddddddddgGk",
    "kkkkkkkkkkkkkkkk",
]

# the worn pack, by place on the 64x32 sheet: straps in front, the bag and its glass vial on the back
PACK_COLOURS = {"1": "#37201a", "2": "#5a351f", "3": "#7a4a28", "4": "#9c7048", "y": "#d0a040", "w": "#c2dee4", "s": "#657d8f", "x": "#c42a2e", "X": "#e8403c"}
PACK = {
    (20, 20): ["23....32", "23....32", "23....32", "23....32", "2y2222y2", "13....31", "13....31", "23....32", "23....32", "X2....32", "X.....2.", "XX......"],
    (32, 20): ["12333321", "24444432", "23333332", "111yy111", "23333332", "2swwwws2", "2swwwws2", "2swXwws2", "2sxxXxs2", "2sxxxxs2", "23333332", "12222221"],
    (16, 20): ["2233", "2344", "2333", "1111", "2...", "3...", "3...", "3...", "2...", "2...", "2222", "1111"],
    (28, 20): ["3322", "4432", "3332", "1111", "...X", "...X", "...X", "...X", "...X", "..XX", "2222", "1111"],
    (20, 16): ["23333332", "23....32", "23....32", "23....32"],
}


def worn_pack():
    im = Image.new("RGBA", (64, 32))
    for (left, top), rows in PACK.items():
        for y, row in enumerate(rows):
            for x, c in enumerate(row):
                if c != ".":
                    im.putpixel((left + x, top + y), (*rgb(PACK_COLOURS[c]), 255))
    return im


def equip(path, name, slot):
    item = json.loads(path.read_text(encoding="utf-8"))
    item.setdefault("components", {})["minecraft:equippable"] = {
        "slot": slot, "asset_id": f"blood_rust:{name}", "equip_sound": "minecraft:item.armor.equip_" + ("leather" if name == "blood_letters_pack" else "iron")}
    write(path, item)


def picture(rows):
    im = Image.new("RGBA", (16, 16))
    for y, row in enumerate(rows):
        assert len(row) == 16, (y, row)
        for x, c in enumerate(row):
            if c != ".":
                im.putpixel((x, y), (*rgb(CHEST[c]), 255))
    return im


def write(path, data):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(data, indent=2) + "\n", encoding="utf-8", newline="\n")


def chest_model():
    def sides(low, high, x0=1, x1=15):
        uv = [x0, 16 - high, x1, 16 - low]
        return {"north": {"uv": uv, "texture": "#front"}, **{f: {"uv": uv, "texture": "#side"} for f in ("east", "south", "west")}}
    flat = {"up": {"uv": [1, 1, 15, 15], "texture": "#top"}, "down": {"uv": [1, 1, 15, 15], "texture": "#top"}}
    fang = {f: {"uv": [7, 10, 9, 14], "texture": "#front"} for f in ("north", "east", "west", "up", "down")}
    return {
        "parent": "minecraft:block/block",
        "textures": {"particle": "blood_rust:block/demon_chest_side", **{k: f"blood_rust:block/demon_chest_{k}" for k in ("front", "side", "top")}},
        "elements": [
            {"from": [1, 0, 1], "to": [15, 10, 15], "faces": {**sides(0, 10), **flat}},
            {"from": [0.75, 9.75, 0.75], "to": [15.25, 14, 15.25], "faces": {**sides(10, 14), **flat}},
            {"from": [7, 7, 0], "to": [9, 11, 1], "faces": fang},
        ],
    }


def main():
    bound = {"humanoid": "bound_1", "humanoid_leggings": "bound_2"}
    for name in ("bound", *SETS):
        for layer, sheet in bound.items():
            art = Image.open(ASSETS / f"textures/armor/{sheet}.png").convert("RGBA")
            (WORN / layer).mkdir(parents=True, exist_ok=True)
            (art if name == "bound" else worn(art, *SETS[name])).save(WORN / layer / f"{name}.png")
        write(ASSETS / f"equipment/{name}.json", {"layers": {layer: [{"texture": f"blood_rust:{name}"}] for layer in bound}})
        for piece, slot in SLOTS.items():
            equip(ITEMS / f"{name}_{piece}.json", name, slot)
    worn_pack().save(WORN / "humanoid/blood_letters_pack.png")
    write(ASSETS / "equipment/blood_letters_pack.json", {"layers": {"humanoid": [{"texture": "blood_rust:blood_letters_pack"}]}})
    equip(ITEMS / "blood_letters_pack.json", "blood_letters_pack", "chest")
    for face, rows in (("front", FRONT), ("side", SIDE), ("top", TOP)):
        picture(rows).save(ASSETS / f"textures/block/demon_chest_{face}.png")
    write(ASSETS / "models/block/demon_chest.json", chest_model())
    picture(SAVER).save(ASSETS / "textures/block/schematic_saver_all.png")
    write(ASSETS / "models/block/schematic_saver.json",
          {"parent": "minecraft:block/cube_all", "textures": {"all": "blood_rust:block/schematic_saver_all"}})


if __name__ == "__main__":
    main()
