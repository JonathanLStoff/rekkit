import json
import random
from pathlib import Path

from PIL import Image, ImageDraw

ROOT = Path(__file__).resolve().parents[1]
TEX = ROOT / "content/assets/tconstruct/textures/item"
ENTITY = ROOT / "content/assets/tconstruct/textures/entity/equipment/humanoid"
DATA = ROOT / "content/data/tconstruct"
ASSET_ITEMS = ROOT / "content/assets/tconstruct/items"
ASSET_MODELS = ROOT / "content/assets/tconstruct/models/item"
ASSET_EQUIP = ROOT / "content/assets/tconstruct/equipment"
LANG = ROOT / "lang/items3.part.json"

LEATHER = (139, 94, 58, 255)
DARK = (70, 44, 26, 255)
GOLD = (222, 184, 64, 255)
LENS = (80, 170, 230, 255)
FEATHER = (236, 236, 226, 255)
FEATHER_EDGE = (150, 150, 140, 255)
IRON = (120, 120, 126, 255)

TRAVEL = [
    ("travel_helmet", "head", 0, "Travel Goggles", ["LLL", "G G"], "goggles"),
    ("travel_chestplate", "chest", 4, "Travel Vest", ["L L", "LLL", "LLL"], "vest"),
    ("travel_wings", "chest", 4, "Travel Wings", ["F F", "FLF", "FFF"], "wings"),
    ("travel_leggings", "legs", 2, "Travel Leggings", ["LLL", "L L", "L L"], "leggings"),
    ("travel_boots", "feet", 2, "Travel Boots", ["L L", "L L"], "boots"),
    ("travel_glove", None, 0, "Travel Glove", ["L L", "LLL"], "glove"),
    ("travel_belt", None, 0, "Travel Belt", ["LLL", "I I"], "belt"),
]

KEYS = {"L": "minecraft:leather", "F": "minecraft:feather", "G": "minecraft:glass_pane", "I": "minecraft:iron_nugget"}

JERKY = [
    ("jerky_beef", "Beef Jerky", 8, 1.0, (150, 60, 40, 255)),
    ("jerky_chicken", "Chicken Jerky", 6, 0.8, (196, 150, 100, 255)),
    ("jerky_pork", "Pork Jerky", 8, 1.0, (220, 130, 130, 255)),
    ("jerky_mutton", "Mutton Jerky", 6, 0.8, (120, 90, 70, 255)),
    ("jerky_fish", "Fish Jerky", 5, 0.8, (120, 150, 170, 255)),
    ("jerky_monster", "Monster Jerky", 4, 0.4, (110, 130, 90, 255)),
    ("jerky_blueslime", "Blueslime Jerky", 6, 1.0, (70, 130, 230, 255)),
    ("jerky_blood", "Blood Jerky", 4, 0.4, (130, 20, 30, 255)),
]

JERKY_RECIPES = {
    "jerky_beef": "minecraft:beef",
    "jerky_chicken": "minecraft:chicken",
    "jerky_pork": "minecraft:porkchop",
    "jerky_mutton": "minecraft:mutton",
    "jerky_fish": "minecraft:cod",
    "jerky_monster": "minecraft:rotten_flesh",
    "jerky_blueslime": "minecraft:slime_ball",
    "jerky_blood": "tconstruct:strange_food_blood",
}


def canvas():
    return Image.new("RGBA", (16, 16), (0, 0, 0, 0))


def box(draw, x0, y0, x1, y1, colour):
    draw.rectangle([x0, y0, x1, y1], fill=colour)


def draw_travel(kind):
    img = canvas()
    d = ImageDraw.Draw(img)
    if kind == "goggles":
        box(d, 3, 6, 12, 8, DARK)
        box(d, 4, 5, 6, 8, LENS)
        box(d, 9, 5, 11, 8, LENS)
        d.rectangle([4, 5, 11, 8], outline=GOLD)
    elif kind == "vest":
        box(d, 4, 3, 11, 13, LEATHER)
        box(d, 5, 6, 6, 9, DARK)
        box(d, 9, 6, 10, 9, DARK)
        box(d, 7, 3, 8, 13, DARK)
    elif kind == "wings":
        for pts in ([(7, 4), (1, 6), (0, 12), (4, 13), (7, 9)],):
            d.polygon(pts, fill=FEATHER, outline=FEATHER_EDGE)
            d.polygon([(15 - x, y) for x, y in pts], fill=FEATHER, outline=FEATHER_EDGE)
        box(d, 7, 4, 8, 9, DARK)
    elif kind == "leggings":
        box(d, 4, 3, 11, 6, LEATHER)
        box(d, 4, 7, 7, 13, LEATHER)
        box(d, 8, 7, 11, 13, LEATHER)
        box(d, 4, 7, 11, 7, DARK)
    elif kind == "boots":
        box(d, 3, 9, 7, 13, LEATHER)
        box(d, 9, 9, 12, 13, LEATHER)
        box(d, 3, 13, 7, 14, DARK)
        box(d, 9, 13, 12, 14, DARK)
    elif kind == "glove":
        box(d, 5, 4, 10, 8, LEATHER)
        box(d, 3, 6, 5, 9, LEATHER)
        box(d, 5, 9, 10, 12, DARK)
    elif kind == "belt":
        box(d, 1, 7, 14, 9, DARK)
        box(d, 6, 6, 9, 10, GOLD)
        box(d, 7, 7, 8, 9, DARK)
    return img


def draw_jerky(index, colour):
    img = canvas()
    d = ImageDraw.Draw(img)
    d.polygon([(3, 5), (12, 4), (13, 10), (4, 12)], fill=colour)
    rng = random.Random(index)
    dark = (max(colour[0] - 60, 0), max(colour[1] - 60, 0), max(colour[2] - 60, 0), 255)
    for _ in range(6):
        x = rng.randint(4, 11)
        y = rng.randint(5, 10)
        img.putpixel((x, y), dark)
    return img


def draw_equipment():
    img = Image.new("RGBA", (64, 32), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)
    box(d, 16, 16, 23, 27, LEATHER)
    box(d, 40, 16, 47, 27, LEATHER)
    box(d, 0, 16, 15, 27, LEATHER)
    box(d, 0, 0, 7, 7, LEATHER)
    box(d, 1, 3, 3, 4, LENS)
    box(d, 4, 3, 6, 4, LENS)
    return img


def item_json(item_id, template, components):
    data = {"template": template, "max_stack_size": 1 if components.get("minecraft:max_damage") else 64, "rarity": "common"}
    if components:
        data["components"] = components
    return data


def write_json(path, data):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(data, indent=2) + "\n", encoding="utf-8")


def write_item_assets(item_id, texture_img):
    TEX.mkdir(parents=True, exist_ok=True)
    texture_img.save(TEX / f"{item_id}.png")
    write_json(ASSET_ITEMS / f"{item_id}.json", {"model": {"type": "minecraft:model", "model": f"tconstruct:item/{item_id}"}})
    write_json(ASSET_MODELS / f"{item_id}.json", {"parent": "minecraft:item/generated", "textures": {"layer0": f"tconstruct:item/{item_id}"}})


def recipe(item_id, pattern):
    used = "".join(pattern)
    key = {ch: KEYS[ch] for ch in sorted(set(used)) if ch != " "}
    return {"type": "minecraft:crafting_shaped", "category": "misc", "pattern": pattern, "key": key, "result": {"id": f"tconstruct:{item_id}", "count": 1}}


def main():
    lang = {}
    for item_id, slot, armour, name, pattern, kind in TRAVEL:
        components = {"minecraft:max_damage": 1035, "minecraft:repairable": {"items": "minecraft:leather"}}
        if slot:
            components["minecraft:equippable"] = {"slot": {"head": "head", "chest": "chest", "legs": "legs", "feet": "feet"}[slot], "asset_id": "tconstruct:travel"}
            components["minecraft:attribute_modifiers"] = [{"type": "minecraft:armor", "id": f"tconstruct:{item_id}", "amount": armour, "operation": "add_value", "slot": slot}]
        write_json(DATA / "horizon/item" / f"{item_id}.json", item_json(item_id, "minecraft:leather", components))
        write_item_assets(item_id, draw_travel(kind))
        write_json(DATA / "recipe" / f"{item_id}.json", recipe(item_id, pattern))
        lang[f"item.tconstruct.{item_id}"] = name

    for index, (item_id, name, nutrition, saturation, colour) in enumerate(JERKY):
        components = {
            "minecraft:food": {"nutrition": nutrition, "saturation": saturation, "can_always_eat": True},
            "minecraft:consumable": {"consume_seconds": 1.6, "animation": "eat", "has_consume_particles": True},
        }
        write_json(DATA / "horizon/item" / f"{item_id}.json", item_json(item_id, "minecraft:cooked_beef", components))
        write_item_assets(item_id, draw_jerky(index, colour))
        lang[f"item.tconstruct.{item_id}"] = name

    ENTITY.mkdir(parents=True, exist_ok=True)
    draw_equipment().save(ENTITY / "travel.png")
    write_json(ASSET_EQUIP / "travel.json", {"layers": {"humanoid": [{"texture": "tconstruct:travel"}], "humanoid_leggings": [{"texture": "tconstruct:travel"}]}})

    write_json(LANG, dict(sorted(lang.items())))
    print(f"items {len(TRAVEL) + len(JERKY)} lang {len(lang)} jerky recipes {JERKY_RECIPES}")


if __name__ == "__main__":
    main()
