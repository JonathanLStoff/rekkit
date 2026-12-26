#!/usr/bin/env python3.13
"""Writes RedPower's covers, panels and slabs: a block per material and thickness, with the
recipes that cut and join them.

The original keeps material and thickness in one block's damage value (CoverLib, CoverRecipe). A
recipe here sees only an item's id, so each is a block of its own. One lies against one face of
its space; the engine's shapes allow no more than one a block."""
import json
from pathlib import Path

ROOT = Path(__file__).parent / "content"
DATA, ASSETS = ROOT / "data/rustpower_2", ROOT / "assets/rustpower_2"
WOOL = ["white", "orange", "magenta", "light_blue", "yellow", "lime", "pink", "gray",
        "light_gray", "cyan", "purple", "blue", "brown", "green", "red", "black"]
# Thickness in eighths, by kind.
KINDS = {"cover": 1, "panel": 2, "half": 4}
TITLES = {"cover": "Cover", "panel": "Panel", "half": "Slab"}
SIDES = ["down", "up", "north", "south", "west", "east"]

# name: (saw needed, block, title, sounds, textures: all, or side and end)
M = {}


def add(hard, name, title, sound, side=None, end=None, block=None):
    block = block or f"minecraft:{name}"
    ns = block.split(":")[0]
    side = f"{ns}:block/{side or name}"
    M[name] = (hard, block, title, f"minecraft:{sound}", side, f"{ns}:block/{end}" if end else side)


def materials():
    for name, title in (("cobblestone", "Cobblestone"), ("stone", "Stone"),
                        ("mossy_cobblestone", "Moss Stone"), ("bricks", "Brick"),
                        ("stone_bricks", "Stone Brick"), ("mossy_stone_bricks", "Mossy Stone Brick"),
                        ("cracked_stone_bricks", "Cracked Stone Brick"),
                        ("chiseled_stone_bricks", "Chiseled Stone Brick"),
                        ("nether_bricks", "Nether Brick"), ("smooth_stone", "Polished Stone")):
        add(1, name, title, "stone")
    add(1, "sandstone", "Sandstone", "stone", end="sandstone_top")
    add(1, "chiseled_sandstone", "Chiseled Sandstone", "stone", end="sandstone_top")
    add(1, "cut_sandstone", "Smooth Sandstone", "stone", end="sandstone_top")
    add(1, "glass", "Glass", "glass")
    add(1, "iron_block", "Iron", "iron_block")
    add(1, "gold_block", "Gold", "iron_block")
    add(1, "lapis_block", "Lapis Lazuli", "stone")
    add(2, "obsidian", "Obsidian", "stone")
    add(2, "diamond_block", "Diamond", "iron_block")
    for wood, title in (("oak", "Oak"), ("spruce", "Spruce"), ("birch", "Birch"), ("jungle", "Jungle")):
        add(0, f"{wood}_planks", f"{title} Plank", "oak_planks")
        add(0, f"{wood}_log", f"{title} Wood", "oak_planks", end=f"{wood}_log_top")
    add(0, "dirt", "Dirt", "dirt")
    add(0, "clay", "Clay", "dirt")
    add(0, "bookshelf", "Bookshelf", "oak_planks", end="oak_planks")
    add(0, "netherrack", "Netherrack", "stone")
    add(0, "soul_sand", "Soul Sand", "sand")
    add(0, "snow_block", "Snow", "white_wool", side="snow")
    add(0, "pumpkin", "Pumpkin", "oak_planks", side="pumpkin_side", end="pumpkin_top")
    for c in WOOL:
        add(0, f"{c}_wool", f"{c.replace('_', ' ').title()} Wool", "white_wool")
    own = lambda hard, name, title, sound, **k: add(hard, name, title, sound, block=f"rustpower_2:{name}", **k)
    own(0, "rubber_log", "Rubberwood", "oak_planks", end="rubber_log_top")
    for name, title in (("marble", "Marble"), ("basalt", "Basalt"), ("marble_brick", "Marble Brick"),
                        ("basalt_cobblestone", "Basalt Cobblestone"), ("basalt_brick", "Basalt Brick"),
                        ("basalt_chiseled", "Chiseled Basalt Brick"), ("basalt_paver", "Basalt Paver")):
        own(1, name, title, "stone")
    for gem, title in (("ruby", "Ruby"), ("green_sapphire", "Green Sapphire"), ("sapphire", "Sapphire"),
                       ("silver", "Silver"), ("tin", "Tin")):
        own(2, f"block_{gem}", f"{title} Block", "iron_block")
    add(2, "copper_block", "Copper Block", "iron_block")


def write(path, data):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(data, indent=2) + "\n")


def box(facing, high):
    """What lies against the block behind: `facing` looks away from it."""
    lo, hi = [0.0] * 3, [1.0] * 3
    axis = {"up": 1, "down": 1, "north": 2, "south": 2, "west": 0, "east": 0}[facing]
    if facing in ("up", "south", "east"):
        hi[axis] = high
    else:
        lo[axis] = 1.0 - high
    return lo + hi


def turn(x, y, z, scale, lift=0):
    return {"rotation": [x, y, z], "translation": [0, lift, 0], "scale": [scale] * 3}


# As a vanilla block's item is held and shown.
DISPLAY = {"gui": turn(30, 225, 0, 0.625), "ground": turn(0, 0, 0, 0.25, 3), "fixed": turn(0, 0, 0, 0.5),
           "thirdperson_righthand": turn(75, 45, 0, 0.375, 2.5),
           "firstperson_righthand": turn(0, 45, 0, 0.4), "firstperson_lefthand": turn(0, 225, 0, 0.4)}


def models():
    for kind, n in KINDS.items():
        lo, hi, h = [0, 0, 0], [16, 2 * n, 16], 2 * n
        side = {"uv": [0, 16 - h, 16, 16], "texture": "#side"}
        faces = {f: {**side, "cullface": f} for f in ("north", "south", "west", "east")}
        faces["down"] = {"texture": "#end", "cullface": "down"}
        faces["up"] = {"texture": "#end"}
        write(ASSETS / f"models/block/{kind}.json", {
            "display": DISPLAY, "textures": {"particle": "#side"},
            "elements": [{"from": lo, "to": hi, "faces": faces}]})


TURN = {"up": {}, "down": {"x": 180}, "north": {"x": 90}, "south": {"x": 90, "y": 180},
        "east": {"x": 90, "y": 90}, "west": {"x": 90, "y": 270}}


def blocks(lang):
    ids = []
    for kind, n in KINDS.items():
        for name, (hard, _, title, sound, side, end) in M.items():
            i = f"{kind}_{name}"
            ids.append(i)
            lang[f"block.rustpower_2.{i}"] = f"{title} {TITLES[kind]}"
            write(DATA / f"horizon/block/{i}.json", {
                "template": "minecraft:end_rod",
                "properties": {"hardness": [0.5, 1.5, 3.0][hard], "explosion_resistance": 10.0 if hard else 1.0,
                               "sounds": sound, "light": 0},
                "item": True,
                "shapes": {"property": "facing", "values": {f: [box(f, n / 8)] for f in SIDES}}})
            write(ASSETS / f"models/block/{i}.json", {
                "parent": f"rustpower_2:block/{kind}", "textures": {"side": side, "end": end}})
            write(ASSETS / f"blockstates/{i}.json", {"variants": {
                f"facing={f}": {"model": f"rustpower_2:block/{i}", **TURN[f]} for f in SIDES}})
            write(ASSETS / f"items/{i}.json", {
                "model": {"type": "minecraft:model", "model": f"rustpower_2:block/{i}"}})
            write(DATA / f"loot_table/blocks/{i}.json", {
                "type": "minecraft:block",
                "pools": [{"rolls": 1, "entries": [{"type": "minecraft:item", "name": f"rustpower_2:{i}"}]}]})
    return ids


def recipes():
    for sharp, saws in enumerate((["handsaw", "iron", "ruby", "green_sapphire", "sapphire", "diamond"],
                                  ["ruby", "green_sapphire", "sapphire", "diamond"], ["diamond"])):
        write(DATA / f"tags/item/handsaws/{sharp}.json", {
            "values": [f"rustpower_2:{s if s == 'handsaw' else s + '_handsaw'}" for s in saws]})

    def shaped(file, pattern, key, result, count):
        write(DATA / f"recipe/covers/{file}.json", {
            "type": "minecraft:crafting_shaped", "category": "building", "pattern": pattern,
            "key": key, "result": {"id": result, "count": count}})

    for name, (hard, block, *_) in M.items():
        own = {k: f"rustpower_2:{k}_{name}" for k in KINDS}
        for whole, part in ((block, "half"), (own["half"], "panel"), (own["panel"], "cover")):
            key = {"S": f"#rustpower_2:handsaws/{hard}", "M": whole}
            for way, pattern in (("above", ["S", "M"]), ("below", ["M", "S"])):
                shaped(f"{part}_{name}_{way}", pattern, key, own[part], 2)
        # Joining: a block is sixteen of its covers' halves, eight covers' worth.
        for part, n, whole in (("cover", 2, own["panel"]), ("cover", 4, own["half"]),
                               ("panel", 2, own["half"]), ("panel", 4, block), ("half", 2, block)):
            write(DATA / f"recipe/covers/{name}_from_{n}_{part}s.json", {
                "type": "minecraft:crafting_shapeless", "category": "building",
                "ingredients": [own[part]] * n, "result": {"id": whole, "count": 1}})


def main():
    materials()
    path = ASSETS / "lang/en_us.json"
    lang = json.loads(path.read_text())
    models()
    ids = blocks(lang)
    recipes()
    path.write_text(json.dumps(lang, indent=2, ensure_ascii=False) + "\n")
    for saw in ("handsaw", "ruby_handsaw", "green_sapphire_handsaw", "sapphire_handsaw",
                "diamond_handsaw"):
        f = DATA / f"horizon/item/{saw}.json"
        write(f, json.loads(f.read_text()) | {"crafting_remainder": f"rustpower_2:{saw}"})
    write(DATA / "horizon/creative_tab/covers.json", {
        "title": "RustPower 2 Covers", "icon": "rustpower_2:cover_cobblestone",
        "items": [f"rustpower_2:{i}" for i in ids]})
    print(len(M), "materials,", len(ids), "blocks")


if __name__ == "__main__":
    main()
