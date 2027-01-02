import json
from pathlib import Path

from PIL import Image, ImageDraw

from paint_gui import RESULT, RESULT_EDGE, arrow, inventory, panel, slot

ROOT = Path(__file__).resolve().parents[1]
TEX = ROOT / "content/assets/tconstruct/textures/item"
DATA = ROOT / "content/data/tconstruct"
ASSET_ITEMS = ROOT / "content/assets/tconstruct/items"
ASSET_MODELS = ROOT / "content/assets/tconstruct/models/item"
LANG = ROOT / "lang/items4.part.json"

GOLD = (236, 190, 58, 255)
GOLD_DARK = (168, 118, 30, 255)
GOLD_LIGHT = (255, 232, 120, 255)
MEAT = (206, 98, 92, 255)
MEAT_DARK = (140, 52, 52, 255)
FAT = (244, 214, 186, 255)
BONE = (236, 230, 214, 255)
BONE_DARK = (168, 160, 140, 255)


def canvas():
    return Image.new("RGBA", (16, 16), (0, 0, 0, 0))


def draw_golden_head():
    img = canvas()
    d = ImageDraw.Draw(img)
    d.ellipse((3, 2, 12, 12), fill=GOLD, outline=GOLD_DARK)
    d.rectangle((3, 8, 12, 13), fill=GOLD)
    d.rectangle((4, 13, 11, 14), fill=GOLD_DARK)
    d.rectangle((5, 5, 6, 6), fill=GOLD_DARK)
    d.rectangle((9, 5, 10, 6), fill=GOLD_DARK)
    d.rectangle((6, 9, 9, 9), fill=GOLD_DARK)
    d.point((5, 3), fill=GOLD_LIGHT)
    d.point((4, 4), fill=GOLD_LIGHT)
    return img


def draw_hambone():
    img = canvas()
    d = ImageDraw.Draw(img)
    d.ellipse((1, 4, 11, 12), fill=MEAT, outline=MEAT_DARK)
    d.ellipse((3, 6, 7, 9), fill=FAT)
    d.rectangle((10, 7, 14, 9), fill=BONE, outline=BONE_DARK)
    d.ellipse((13, 4, 15, 6), fill=BONE, outline=BONE_DARK)
    d.ellipse((13, 10, 15, 12), fill=BONE, outline=BONE_DARK)
    return img


def write_json(path, data):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(data, indent=2) + "\n", encoding="utf-8")


def write_item(item_id, img):
    TEX.mkdir(parents=True, exist_ok=True)
    img.save(TEX / f"{item_id}.png")
    write_json(ASSET_ITEMS / f"{item_id}.json", {"model": {"type": "minecraft:model", "model": f"tconstruct:item/{item_id}"}})
    write_json(ASSET_MODELS / f"{item_id}.json", {"parent": "minecraft:item/generated", "textures": {"layer0": f"tconstruct:item/{item_id}"}})


WOOD = (156, 110, 64, 255)
WOOD_DARK = (112, 76, 42, 255)
WOOD_LIGHT = (184, 136, 86, 255)
STONE = (124, 124, 128, 255)
STONE_DARK = (88, 88, 92, 255)
STONE_LIGHT = (160, 160, 164, 255)
FIREBOX = (34, 30, 30, 255)
EMBER = (240, 120, 30, 255)
EMBER_LIGHT = (255, 200, 60, 255)
BLOCK_TEX = ROOT / "content/assets/tconstruct/textures/block"
BLOCK_MODELS = ROOT / "content/assets/tconstruct/models/block"
BLOCK_STATES = ROOT / "content/assets/tconstruct/blockstates"
ASSET_MAP = ROOT / "asset-map.json"


def planks(vertical):
    img = Image.new("RGBA", (16, 16), WOOD)
    d = ImageDraw.Draw(img)
    for i in range(0, 16, 4):
        line = [(i, 0), (i, 15)] if vertical else [(0, i), (15, i)]
        d.line(line, fill=WOOD_DARK)
    return img, d


def stone():
    img = Image.new("RGBA", (16, 16), STONE)
    d = ImageDraw.Draw(img)
    for y in range(16):
        for x in range(16):
            if (x * 5 + y * 3) % 7 == 0:
                d.point((x, y), fill=STONE_LIGHT)
            elif (x * 3 + y * 7) % 11 == 0:
                d.point((x, y), fill=STONE_DARK)
    return img, d


def draw_station_top():
    img, d = planks(False)
    d.rectangle([0, 0, 15, 0], fill=WOOD_LIGHT)
    for r in range(3):
        for c in range(3):
            d.rectangle([2 + 5 * c, 2 + 5 * r, 4 + 5 * c, 4 + 5 * r], fill=WOOD_DARK)
    return img


def draw_station_side():
    img, d = planks(True)
    d.rectangle([0, 0, 15, 0], fill=WOOD_LIGHT)
    return img


def draw_station_front():
    img, d = planks(True)
    d.rectangle([2, 5, 13, 10], fill=WOOD_LIGHT, outline=WOOD_DARK)
    return img


def draw_slab_top():
    img, d = planks(False)
    return img


def draw_slab_side():
    img, d = planks(False)
    d.rectangle([0, 0, 15, 0], fill=WOOD_LIGHT)
    return img


def draw_furnace_top():
    img, d = stone()
    return img


def draw_furnace_side():
    img, d = stone()
    return img


def draw_furnace_front(lit):
    img, d = stone()
    d.rectangle([4, 4, 11, 11], fill=FIREBOX)
    if lit:
        d.rectangle([4, 8, 11, 11], fill=EMBER)
        d.rectangle([5, 6, 10, 7], fill=EMBER_LIGHT)
    return img


def draw_station_gui():
    img, d = panel(176, 166)
    for r in range(3):
        for c in range(3):
            slot(d, 30 + 18 * c, 17 + 18 * r)
    slot(d, 124, 35, fill=RESULT, edge=RESULT_EDGE)
    arrow(d, 88, 118, 44)
    inventory(d, 8, 84)
    return img


def draw_furnace_gui():
    img, d = panel(200, 166)
    slot(d, 56, 17)
    slot(d, 56, 53)
    slot(d, 116, 35, fill=RESULT, edge=RESULT_EDGE)
    d.rectangle([178, 0, 187, 13], fill=EMBER)
    d.rectangle([181, 3, 184, 10], fill=EMBER_LIGHT)
    d.rectangle([176, 20, 193, 25], fill=STONE_LIGHT)
    d.polygon([(193, 16), (199, 22), (193, 28)], fill=STONE_LIGHT)
    inventory(d, 8, 84)
    return img


def cube(faces, top=8):
    return {
        "from": [0, 0, 0],
        "to": [16, top, 16],
        "faces": {name: {"texture": f"#{tex}"} for name, tex in faces.items()},
    }


def half_model(front):
    faces = {"up": "top", "down": "side", "north": front, "south": "side", "west": "side", "east": "side"}
    return {"textures": {"top": "tconstruct:block/furnace_slab_top", "side": "tconstruct:block/furnace_slab_side", "front": f"tconstruct:block/{front}"}, "elements": [cube(faces)]}


def facing_states(model_for):
    variants = {}
    turns = {"north": 0, "east": 90, "south": 180, "west": 270}
    for facing, turn in turns.items():
        for lit, model in model_for.items():
            entry = {"model": model}
            if turn:
                entry["y"] = turn
            variants[f"facing={facing},lit={lit}"] = entry
    return {"variants": variants}


def write_blocks():
    for name, img in [
        ("crafting_station_top", draw_station_top()),
        ("crafting_station_side", draw_station_side()),
        ("crafting_station_front", draw_station_front()),
        ("crafting_slab_top", draw_slab_top()),
        ("crafting_slab_side", draw_slab_side()),
        ("furnace_slab_top", draw_furnace_top()),
        ("furnace_slab_side", draw_furnace_side()),
        ("furnace_slab_front", draw_furnace_front(False)),
        ("furnace_slab_front_on", draw_furnace_front(True)),
    ]:
        BLOCK_TEX.mkdir(parents=True, exist_ok=True)
        img.save(BLOCK_TEX / f"{name}.png")
    station = (BLOCK_MODELS / "tool_station.json").read_text(encoding="utf-8")
    station = station.replace("tool_station", "crafting_station")
    (BLOCK_MODELS / "crafting_station.json").write_text(station, encoding="utf-8")
    write_json(BLOCK_STATES / "crafting_station.json", {"variants": {f"facing={f}": ({"model": "tconstruct:block/crafting_station", **({"y": t} if t else {})}) for f, t in {"north": 0, "east": 90, "south": 180, "west": 270}.items()}})
    write_json(BLOCK_MODELS / "crafting_slab.json", {"textures": {"top": "tconstruct:block/crafting_slab_top", "side": "tconstruct:block/crafting_slab_side"}, "elements": [cube({"up": "top", "down": "side", "north": "side", "south": "side", "west": "side", "east": "side"})]})
    write_json(BLOCK_STATES / "crafting_slab.json", {"variants": {"": {"model": "tconstruct:block/crafting_slab"}}})
    write_json(BLOCK_MODELS / "furnace_slab.json", half_model("furnace_slab_front"))
    write_json(BLOCK_MODELS / "furnace_slab_on.json", half_model("furnace_slab_front_on"))
    write_json(BLOCK_STATES / "furnace_slab.json", facing_states({"false": "tconstruct:block/furnace_slab", "true": "tconstruct:block/furnace_slab_on"}))


def write_guis():
    (ROOT / "content/assets/tconstruct/textures/gui").mkdir(parents=True, exist_ok=True)
    draw_station_gui().save(ROOT / "content/assets/tconstruct/textures/gui/crafting_station.png")
    draw_furnace_gui().save(ROOT / "content/assets/tconstruct/textures/gui/furnace_slab.png")


def record_maps():
    data = json.loads(ASSET_MAP.read_text(encoding="utf-8"))
    rows = [
        ("content/assets/tconstruct/textures/block/%s.png" % n, "tconstruct:%s" % n)
        for n in ["crafting_station_top", "crafting_station_side", "crafting_station_front", "crafting_slab_top", "crafting_slab_side", "furnace_slab_top", "furnace_slab_side", "furnace_slab_front", "furnace_slab_front_on"]
    ]
    rows += [
        ("content/assets/tconstruct/textures/gui/crafting_station.png", "tconstruct:gui/crafting_station"),
        ("content/assets/tconstruct/textures/gui/furnace_slab.png", "tconstruct:gui/furnace_slab"),
    ]
    known = {entry["out"] for entry in data["generated"]}
    for out, name in rows:
        if out not in known:
            data["generated"].append({"out": out, "for": name, "face": "all", "origin": "generated"})
    ASSET_MAP.write_text(json.dumps(data, indent=2) + "\n", encoding="utf-8")


def main():
    write_item("golden_head", draw_golden_head())
    write_item("hambone", draw_hambone())
    write_blocks()
    write_guis()
    record_maps()
    lang = {
        "block.tconstruct.crafting_station": "Crafting Station",
        "block.tconstruct.crafting_slab": "Crafting Slab",
        "block.tconstruct.furnace_slab": "Furnace Slab",
        "item.tconstruct.golden_head": "Golden Head",
        "item.tconstruct.hambone": "Hambone",
    }
    LANG.parent.mkdir(parents=True, exist_ok=True)
    write_json(LANG, dict(sorted(lang.items())))


if __name__ == "__main__":
    main()
