"""Thaumcraft 4 wand: item data, layered item model, 16x16 layers, lang and creative tab entries.
Run after gen_items.py (it rewrites the creative tab): python mods/thaumrust_4/gen_wand.py"""

import json
from pathlib import Path

from PIL import Image, ImageDraw

MOD = "thaumrust_4"
ROOT = Path(__file__).resolve().parents[2]
CONTENT = ROOT / "mods" / MOD / "content"
DATA, ASSETS = CONTENT / "data" / MOD, CONTENT / "assets" / MOD
TEXTURES = ASSETS / "textures" / "item"
PRIMALS = ("aer", "terra", "ignis", "aqua", "ordo", "perditio")
CAPS = {
    "iron": ((176, 178, 184), 1.1),
    "gold": ((242, 194, 48), 1.0),
    "copper": ((200, 117, 51), 1.1),
    "silver": ((221, 230, 238), 1.0),
    "thaumium": ((112, 72, 150), 0.9),
    "void": ((46, 46, 58), 0.8),
}
RODS = {
    "wood": ((139, 90, 43), 25, False),
    "greatwood": ((107, 68, 35), 50, False),
    "silverwood": ((200, 200, 196), 100, False),
    "obsidian": ((30, 27, 46), 75, False),
    "blaze": ((232, 160, 48), 75, False),
    "icy": ((168, 230, 245), 75, False),
    "quartz": ((239, 233, 221), 75, False),
    "reed": ((181, 176, 106), 75, False),
    "bone": ((230, 223, 200), 75, False),
    "greatwood_staff_core": ((107, 68, 35), 125, True),
    "silverwood_staff_core": ((200, 200, 196), 250, True),
    "obsidian_staff_core": ((30, 27, 46), 175, True),
    "blaze_staff_core": ((232, 160, 48), 175, True),
    "icy_staff_core": ((168, 230, 245), 175, True),
    "quartz_staff_core": ((239, 233, 221), 175, True),
    "reed_staff_core": ((181, 176, 106), 175, True),
    "bone_staff_core": ((230, 223, 200), 175, True),
    "primal_staff_core": ((150, 110, 200), 250, True),
}
FOCI = {
    "focus_fire": 15028484, "focus_frost": 5204428, "focus_shock": 10466239, "focus_hellbat": 14431746,
    "focus_trade": 0x9C8A4E, "focus_excavation": 409606, "focus_warding": 16771535, "focus_primal": 10854849,
    "focus_portable_hole": 594985, "focus_pech": 2267460,
}
GOLD = (255, 214, 90, 255)
TITLES = {"wood": "Wooden"}


def full(name):
    return f"{MOD}:{name}"


def write(path, data):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(data, indent=2, ensure_ascii=False) + "\n", encoding="utf-8", newline="\n")


def rgb(value):
    return ((value >> 16) & 255, (value >> 8) & 255, value & 255, 255)


def capitalise(word):
    return word[:1].upper() + word[1:]


def kind_of(sceptre, staff):
    return "staff" if staff else ("sceptre" if sceptre else "wand")


def label(cap, rod, sceptre, staff):
    rod_name = TITLES.get(rod) or capitalise(rod.split("_")[0])
    return f"{capitalise(cap)} Capped {rod_name} {capitalise(kind_of(sceptre, staff))}"


def layer(name, draw):
    image = Image.new("RGBA", (16, 16), (0, 0, 0, 0))
    draw(ImageDraw.Draw(image))
    image.save(TEXTURES / f"{name}.png")
    return name


def draw_rod(colour, long, staff):
    def paint(d):
        dark = tuple(max(c - 60, 0) for c in colour) + (255,)
        light = tuple(min(c + 50, 255) for c in colour) + (255,)
        top = (1, 14) if long else (3, 13)
        bottom = (14, 1) if long else (12, 3)
        d.line((top[0], top[1], bottom[0], bottom[1]), fill=dark, width=2)
        d.line((top[0] + 1, top[1], bottom[0] + 1, bottom[1]), fill=colour + (255,), width=1)
        d.line((top[0], top[1] - 1, bottom[0], bottom[1] - 1), fill=light, width=1)
        if staff:
            d.rectangle((bottom[0] - 1, bottom[1] - 1, bottom[0] + 1, bottom[1] + 1), fill=GOLD)
    return paint


def draw_cap(colour):
    def paint(d):
        shade = tuple(max(c - 50, 0) for c in colour) + (255,)
        lit = tuple(min(c + 40, 255) for c in colour) + (255,)
        d.rectangle((2, 12, 4, 14), fill=shade)
        d.rectangle((2, 12, 3, 13), fill=lit)
        d.rectangle((11, 2, 13, 4), fill=shade)
        d.rectangle((11, 2, 12, 3), fill=lit)
    return paint


def draw_focus(colour):
    def paint(d):
        c = rgb(colour)
        d.point((8, 7), fill=c)
        d.rectangle((7, 7, 9, 8), fill=c)
        d.point((8, 9), fill=c)
        d.point((7, 8), fill=(255, 255, 255, 180))
    return paint


def draw_sceptre(d):
    d.rectangle((9, 9, 12, 12), outline=GOLD, width=1)
    d.point((10, 10), fill=GOLD)
    d.point((11, 11), fill=GOLD)


def select(index, cases):
    return {
        "type": "minecraft:select",
        "property": "minecraft:custom_model_data",
        "index": index,
        "cases": [{"when": key, "model": {"type": "minecraft:model", "model": model}} for key, model in cases],
        "fallback": {"type": "minecraft:empty"},
    }


def art_and_models():
    TEXTURES.mkdir(parents=True, exist_ok=True)
    models = ASSETS / "models" / "item"
    cap_cases, rod_cases, focus_cases = [], [], []
    for cap, (colour, _) in CAPS.items():
        name = layer(f"wand_cap_{cap}", draw_cap(colour))
        write(models / f"wand_cap_{cap}.json", {"parent": "minecraft:item/generated", "textures": {"layer0": f"{MOD}:item/{name}"}})
        cap_cases.append((cap, f"{MOD}:item/wand_cap_{cap}"))
    for rod, (colour, _, staff) in RODS.items():
        name = layer(f"wand_rod_{rod}", draw_rod(colour, staff, staff))
        write(models / f"wand_rod_{rod}.json", {"parent": "minecraft:item/generated", "textures": {"layer0": f"{MOD}:item/{name}"}})
        rod_cases.append((rod, f"{MOD}:item/wand_rod_{rod}"))
    for focus, colour in FOCI.items():
        name = layer(f"wand_{focus}", draw_focus(colour))
        write(models / f"wand_{focus}.json", {"parent": "minecraft:item/generated", "textures": {"layer0": f"{MOD}:item/{name}"}})
        focus_cases.append((focus, f"{MOD}:item/wand_{focus}"))
    name = layer("wand_sceptre", draw_sceptre)
    write(models / "wand_sceptre.json", {"parent": "minecraft:item/generated", "textures": {"layer0": f"{MOD}:item/{name}"}})
    kind_cases = [("sceptre", f"{MOD}:item/wand_sceptre")]
    return [select(0, cap_cases), select(1, rod_cases), select(2, focus_cases), select(3, kind_cases)]


def wand_item_model(layers):
    return {"model": {"type": "minecraft:composite", "models": layers}}


def wand_entry(cap, rod, sceptre, focus, vis_full):
    staff = RODS[rod][2]
    capacity = RODS[rod][1] * (150 if sceptre else 100)
    vis = [capacity if vis_full else 0] * 6
    text = json.dumps({"wand": {"cap": cap, "rod": rod, "sceptre": sceptre, "vis": vis,
                                "focus": None if focus is None else {"kind": focus, "upgrades": {}}}},
                      separators=(",", ":"))
    focus_id = "none" if focus is None else f"focus_{focus}"
    return {
        "id": full("wand"),
        "components": {
            "minecraft:custom_data": {MOD: text},
            "minecraft:custom_model_data": {"strings": [cap, rod, focus_id, kind_of(sceptre, staff)]},
            "minecraft:custom_name": label(cap, rod, sceptre, staff),
        },
    }


def main():
    write(DATA / "horizon/item/wand.json", {"template": "minecraft:stick", "max_stack_size": 1, "rarity": "uncommon"})
    write(ASSETS / "items/wand.json", wand_item_model(art_and_models()))
    lang = CONTENT.parent / "lang/items.part.json"
    data = json.loads(lang.read_text(encoding="utf-8"))
    data[f"item.{MOD}.wand"] = "Wand"
    write(lang, dict(sorted(data.items())))
    tab = DATA / "horizon/creative_tab/thaumrust_4.json"
    tab_data = json.loads(tab.read_text(encoding="utf-8"))
    entries = [
        wand_entry("iron", "wood", False, None, False),
        wand_entry("iron", "wood", False, None, True),
        wand_entry("gold", "greatwood", False, None, True),
        wand_entry("thaumium", "silverwood", False, None, True),
        wand_entry("void", "primal_staff_core", False, None, True),
    ]
    kept = [e for e in tab_data["items"] if e != full("wand")]
    tab_data["items"] = kept + entries
    write(tab, tab_data)
    print(f"wand entries {len(entries)}, layers {len(CAPS) + len(RODS) + len(FOCI) + 1}")


if __name__ == "__main__":
    main()
