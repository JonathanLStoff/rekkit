import json
import re
from pathlib import Path

from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parents[1]
TEX = ROOT / "content/assets/tconstruct/textures/item"
DATA = ROOT / "content/data/tconstruct"
ASSET_ITEMS = ROOT / "content/assets/tconstruct/items"
ASSET_MODELS = ROOT / "content/assets/tconstruct/models/item"
LANG = ROOT / "lang/items2.part.json"

PARTS = re.findall(r'id: "([a-z_]+)",\s*cost: \d+', (ROOT / "src/parts.rs").read_text(encoding="utf-8"))

METALS = {
    "iron": (216, 216, 216),
    "gold": (250, 220, 80),
    "copper": (210, 120, 60),
    "tin": (200, 210, 215),
    "aluminum": (200, 210, 220),
    "cobalt": (60, 110, 200),
    "ardite": (200, 90, 40),
    "manyullyn": (150, 90, 200),
    "bronze": (190, 140, 60),
    "alubrass": (220, 190, 120),
    "alumite": (180, 150, 210),
    "steel": (150, 160, 170),
    "pig_iron": (180, 160, 160),
    "obsidian": (40, 30, 50),
}
DARK = (0, 0, 0)
MOLTEN = [
    "alubrass", "aluminum", "alumite", "ardite", "blood", "bronze", "cobalt", "copper",
    "emerald", "ender", "glass", "glue", "gold", "iron", "manyullyn", "obsidian",
    "pig_iron", "steel", "stone", "tin",
]
NUGGET_METALS = ["alumite", "ardite", "bronze", "cobalt", "manyullyn", "obsidian", "pig_iron", "steel"]
SHARD_METALS = ["alumite", "ardite", "bronze", "cobalt", "copper", "iron", "manyullyn", "obsidian", "steel", "stone"]
INGOT_METALS = ["iron", "gold", "copper", "tin", "aluminum", "cobalt", "ardite", "manyullyn", "bronze",
                "alubrass", "alumite", "steel", "pig_iron", "obsidian"]
PLAIN_TEXTURE = {"bucket_molten_" + m for m in MOLTEN}


def new():
    return Image.new("RGBA", (16, 16), (0, 0, 0, 0))


def rgba(c, a=255):
    return (c[0], c[1], c[2], a)


def poly(points, fill, outline=DARK):
    img = new()
    ImageDraw.Draw(img).polygon(points, fill=rgba(fill), outline=rgba(outline))
    return img


def ellipse(box, fill, outline=DARK):
    img = new()
    ImageDraw.Draw(img).ellipse(box, fill=rgba(fill), outline=rgba(outline))
    return img


def rect(box, fill, outline=DARK):
    img = new()
    ImageDraw.Draw(img).rectangle(box, fill=rgba(fill), outline=rgba(outline))
    return img


def plate(mask, base, edge):
    img = Image.new("RGBA", (16, 16), rgba(base))
    px = img.load()
    m = mask.load()
    for y in range(16):
        for x in range(16):
            if m[x, y] > 0:
                px[x, y] = (0, 0, 0, 0)
    for y in range(16):
        for x in range(16):
            if px[x, y][3] == 0:
                continue
            for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
                nx, ny = x + dx, y + dy
                if 0 <= nx < 16 and 0 <= ny < 16 and m[nx, ny] > 0:
                    px[x, y] = rgba(edge)
                    break
    return img


def mask_of(shape):
    mask = Image.new("L", (16, 16), 0)
    draw = ImageDraw.Draw(mask)
    kind, box = shape
    if kind == "poly":
        draw.polygon(box, fill=255)
    elif kind == "ellipse":
        draw.ellipse(box, fill=255)
    else:
        draw.rectangle(box, fill=255)
    return mask


def part_mask(part):
    return Image.open(TEX / f"{part}.png").convert("RGBA").getchannel("A").point(lambda a: 255 if a > 0 else 0)


SHARD_PTS = [(8, 1), (12, 5), (11, 12), (8, 15), (4, 11), (5, 4)]
GEM_PTS = [(8, 1), (13, 6), (8, 15), (3, 6)]


def sparkle(img, pts, color):
    px = img.load()
    for x, y in pts:
        px[x, y] = rgba(color)
    return img


def make_pictures():
    pics = {}
    for m in NUGGET_METALS:
        pics[f"{m}_nugget"] = ellipse((3, 5, 12, 12), METALS[m], dark_of(METALS[m]))
    for m in SHARD_METALS:
        col = METALS.get(m, (130, 130, 130))
        pics[f"{m}_shard"] = poly(SHARD_PTS, col, dark_of(col))
    pics["tool_shard"] = poly(SHARD_PTS, (140, 130, 120), (80, 72, 65))
    for p in PARTS:
        mask = part_mask(p)
        pics[f"{p}_pattern"] = plate(mask, (176, 128, 72), (120, 84, 44))
        pics[f"{p}_cast"] = plate(mask, (232, 192, 64), (170, 130, 30))
    pics["ingot_cast"] = plate(mask_of(("rect", (3, 6, 12, 9))), (232, 192, 64), (170, 130, 30))
    pics["nugget_cast"] = plate(mask_of(("ellipse", (5, 5, 10, 10))), (232, 192, 64), (170, 130, 30))
    pics["gem_cast"] = plate(mask_of(("poly", GEM_PTS)), (232, 192, 64), (170, 130, 30))
    pics["clear_glass"] = rect((2, 2, 13, 13), (190, 225, 235, 140), (120, 170, 190))
    pics["clear_glass_pane"] = rect((6, 1, 9, 14), (190, 225, 235, 160), (120, 170, 190))
    pics["ender_block"] = sparkle(rect((2, 2, 13, 13), (40, 70, 60), (20, 40, 35)), [(4, 4), (10, 6), (6, 11), (11, 12)], (150, 240, 200))
    pics["glue"] = ellipse((3, 4, 12, 13), (200, 160, 70), (120, 90, 30))
    pics["holy_soil"] = sparkle(rect((2, 3, 13, 12), (110, 75, 45), (70, 45, 25)), [(4, 5), (9, 8), (6, 11), (11, 4)], (230, 200, 80))
    pics["grout"] = ellipse((3, 5, 12, 11), (205, 200, 185), (140, 135, 120))
    pics["silky_jewel"] = poly(GEM_PTS, (120, 220, 210), (50, 120, 110))
    pics["jerky"] = poly([(2, 6), (13, 4), (14, 9), (3, 11)], (130, 60, 40), (80, 30, 20))
    pics["strange_food"] = ellipse((3, 3, 12, 12), (170, 70, 160), (90, 30, 80))
    book = rect((3, 2, 12, 13), (120, 70, 40), (70, 40, 20))
    ImageDraw.Draw(book).rectangle((5, 4, 11, 12), fill=rgba((240, 232, 205)))
    pics["manual_book"] = book
    can = rect((4, 3, 11, 13), (200, 40, 50), (110, 20, 25))
    ImageDraw.Draw(can).rectangle((5, 1, 10, 3), fill=rgba((170, 170, 180)), outline=rgba((90, 90, 100)))
    pics["heart_canister"] = can
    pics["diamond_apple"] = sparkle(ellipse((2, 3, 13, 14), (210, 40, 40), (110, 20, 20)), [(11, 4), (10, 5), (11, 5), (12, 5), (11, 6)], (150, 240, 250))
    ring = new()
    ImageDraw.Draw(ring).ellipse((2, 2, 13, 13), outline=rgba((240, 200, 60)), width=3)
    pics["gold_ring"] = ring
    return pics


def dark_of(c):
    return (max(c[0] - 70, 0), max(c[1] - 70, 0), max(c[2] - 70, 0))


ITEMS = []
for m in NUGGET_METALS:
    ITEMS.append((f"{m}_nugget", "minecraft:gold_nugget", 64))
for m in SHARD_METALS:
    ITEMS.append((f"{m}_shard", "minecraft:flint", 64))
ITEMS.append(("tool_shard", "minecraft:flint", 64))
for p in PARTS:
    ITEMS.append((f"{p}_pattern", "minecraft:paper", 1))
for p in PARTS:
    ITEMS.append((f"{p}_cast", "minecraft:brick", 1))
for name, template, stack in [
    ("ingot_cast", "minecraft:brick", 1),
    ("nugget_cast", "minecraft:brick", 1),
    ("gem_cast", "minecraft:brick", 1),
    ("clear_glass", "minecraft:glass", 64),
    ("clear_glass_pane", "minecraft:glass_pane", 64),
    ("ender_block", "minecraft:ender_pearl", 64),
    ("glue", "minecraft:slime_ball", 64),
    ("holy_soil", "minecraft:dirt", 64),
    ("grout", "minecraft:clay_ball", 64),
    ("silky_jewel", "minecraft:emerald", 64),
    ("jerky", "minecraft:cooked_beef", 64),
    ("strange_food", "minecraft:rotten_flesh", 64),
    ("manual_book", "minecraft:book", 1),
    ("heart_canister", "minecraft:ghast_tear", 1),
    ("diamond_apple", "minecraft:golden_apple", 64),
    ("gold_ring", "minecraft:gold_nugget", 64),
]:
    ITEMS.append((name, template, stack))


def write_json(path, data):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(data, indent=2) + "\n", encoding="utf-8")


def title(item_id):
    return " ".join(w.capitalize() for w in item_id.split("_"))


def lang_name(item_id):
    if item_id.endswith("_pattern") or item_id.endswith("_cast"):
        base, kind = item_id.rsplit("_", 1)
        return f"{title(base)} {kind.capitalize()}"
    if item_id.startswith("bucket_molten_"):
        return f"Molten {title(item_id[len('bucket_molten_'):])} Bucket"
    return title(item_id)


RECIPES = {
    "grout": {"type": "minecraft:crafting_shapeless", "category": "misc", "ingredients": ["minecraft:clay_ball", "minecraft:gravel"], "result": {"id": "tconstruct:grout", "count": 2}},
    "manual_book": {"type": "minecraft:crafting_shapeless", "category": "misc", "ingredients": ["minecraft:book", "tconstruct:glue"], "result": {"id": "tconstruct:manual_book", "count": 1}},
    "heart_canister": {"type": "minecraft:crafting_shaped", "category": "misc", "pattern": ["iri", "rgr", "iri"], "key": {"i": "minecraft:iron_ingot", "r": "minecraft:redstone", "g": "minecraft:ghast_tear"}, "result": {"id": "tconstruct:heart_canister", "count": 1}},
    "diamond_apple": {"type": "minecraft:crafting_shaped", "category": "misc", "pattern": ["ddd", "dad", "ddd"], "key": {"d": "minecraft:diamond", "a": "minecraft:apple"}, "result": {"id": "tconstruct:diamond_apple", "count": 1}},
    "gold_ring": {"type": "minecraft:crafting_shaped", "category": "misc", "pattern": [" n ", "n n", " n "], "key": {"n": "minecraft:gold_nugget"}, "result": {"id": "tconstruct:gold_ring", "count": 1}},
    "gold_cast": {"type": "minecraft:crafting_shaped", "category": "misc", "pattern": ["gg", "gg"], "key": {"g": "minecraft:gold_ingot"}, "result": {"id": "tconstruct:gold_cast", "count": 1}},
    "ingot_cast": {"type": "minecraft:crafting_shaped", "category": "misc", "pattern": ["ss", "ss"], "key": {"s": "minecraft:stone"}, "result": {"id": "tconstruct:ingot_cast", "count": 1}},
    "nugget_cast": {"type": "minecraft:crafting_shaped", "category": "misc", "pattern": ["s s", " s "], "key": {"s": "minecraft:stone"}, "result": {"id": "tconstruct:nugget_cast", "count": 1}},
    "gem_cast": {"type": "minecraft:crafting_shaped", "category": "misc", "pattern": [" s ", "sgs", " s "], "key": {"s": "minecraft:stone", "g": "minecraft:gold_ingot"}, "result": {"id": "tconstruct:gem_cast", "count": 1}},
    "holy_soil": {"type": "minecraft:crafting_shapeless", "category": "misc", "ingredients": ["minecraft:dirt", "minecraft:gold_nugget"], "result": {"id": "tconstruct:holy_soil", "count": 1}},
    "silky_jewel": {"type": "minecraft:crafting_shapeless", "category": "misc", "ingredients": ["minecraft:diamond", "minecraft:string", "minecraft:string"], "result": {"id": "tconstruct:silky_jewel", "count": 1}},
}


def main():
    pics = make_pictures()
    names = {}
    for item_id, template, stack in ITEMS:
        if item_id not in PLAIN_TEXTURE:
            pics[item_id].save(TEX / f"{item_id}.png")
        assert (TEX / f"{item_id}.png").exists(), item_id
        write_json(DATA / "horizon/item" / f"{item_id}.json", {"template": template, "max_stack_size": stack, "rarity": "common"})
        write_json(ASSET_ITEMS / f"{item_id}.json", {"model": {"type": "minecraft:model", "model": f"tconstruct:item/{item_id}"}})
        write_json(ASSET_MODELS / f"{item_id}.json", {"parent": "minecraft:item/generated", "textures": {"layer0": f"tconstruct:item/{item_id}"}})
        if not item_id.startswith("bucket_molten_"):
            names[f"item.tconstruct.{item_id}"] = lang_name(item_id)
    for name, recipe in RECIPES.items():
        write_json(DATA / "recipe" / f"{name}.json", recipe)
    LANG.write_text(json.dumps(names, indent=2) + "\n", encoding="utf-8")
    tabs = {"parts": [f"tconstruct:{i}" for i, _, _ in ITEMS if i.endswith("_pattern") or i.endswith("_cast")],
            "materials": [f"tconstruct:{i}" for i, _, _ in ITEMS if not (i.endswith("_pattern") or i.endswith("_cast"))]}
    for tab, add in tabs.items():
        path = DATA / "horizon/creative_tab" / f"{tab}.json"
        data = json.loads(path.read_text(encoding="utf-8"))
        data["items"] = sorted(set(data["items"]) | set(add))
        write_json(path, data)


if __name__ == "__main__":
    main()
