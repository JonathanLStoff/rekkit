import json
import random
import re
import sys
from pathlib import Path

from PIL import Image

MOD = Path(__file__).resolve().parents[1]
REPO = Path(__file__).resolve().parents[3]
CONTENT = MOD / "content"
CONTRACT = REPO / "planning" / "mods" / "tconstruct.contract"
REPLAY = REPO / "target" / "fleet" / "scratch" / "tcon_replay_variants.txt"

BRICKS = [
    ("Obsidian Brick", "minecraft:obsidian", (30, 20, 40), (15, 10, 20)),
    ("Sandstone Brick", "minecraft:sandstone", (220, 200, 140), (170, 150, 100)),
    ("Netherrack Brick", "minecraft:netherrack", (110, 40, 40), (60, 20, 20)),
    ("Polished Stone Brick", "minecraft:stone_bricks", (150, 150, 150), (100, 100, 100)),
    ("Iron Brick", "minecraft:iron_ingot", (220, 220, 220), (150, 150, 150)),
    ("Gold Brick", "minecraft:gold_ingot", (240, 200, 60), (170, 130, 30)),
    ("Lapis Brick", "minecraft:lapis_lazuli", (40, 60, 170), (20, 30, 100)),
    ("Diamond Brick", "minecraft:diamond", (90, 220, 220), (40, 130, 130)),
    ("Redstone Brick", "minecraft:redstone", (170, 30, 30), (100, 10, 10)),
    ("Bone Brick", "minecraft:bone", (230, 225, 205), (160, 155, 140)),
    ("Slime Brick", "minecraft:slime_ball", (110, 190, 100), (60, 120, 50)),
    ("Slime Brick", "tconstruct:strange_food", (80, 130, 230), (40, 70, 160)),
    ("Endstone Brick", "minecraft:end_stone", (230, 230, 160), (160, 160, 100)),
    ("Obsidian Brick", "tconstruct:obsidian_ingot", (60, 40, 80), (25, 15, 35)),
    ("Stone Road", "minecraft:stone", (120, 120, 120), (80, 80, 80)),
    ("Refined Stone Road", "minecraft:stone_bricks", (110, 110, 130), (70, 70, 90)),
]

FANCY_NAMES = [
    "Fancy Obsidian Brick", "Fancy Sandstone Brick", "Fancy Netherrack Brick", "Fancy Polished Stone Brick",
    "Fancy Iron Brick", "Fancy Gold Brick", "Fancy Lapis Brick", "Fancy Diamond Brick",
    "Fancy Redstone Brick", "Fancy Bone Brick", "Fancy Slime Brick", "Fancy Slime Brick",
    "Fancy Endstone Brick", "Fancy Obsidian Brick", "Fancy Stone Brick", "Stone Road",
]
FANCY_BASE = [
    "tconstruct:multi_brick",
    *[f"tconstruct:multi_brick_{i}" for i in range(1, 14)],
    "minecraft:stone_bricks", "tconstruct:multi_brick_14",
]
FANCY_SOURCE = list(range(14)) + [3, 14]
FANCY = [
    (name, base, BRICKS[src][2], BRICKS[src][3])
    for name, base, src in zip(FANCY_NAMES, FANCY_BASE, FANCY_SOURCE)
]

METALS = [
    ("Alumite Brick", "tconstruct:alumite_ingot", (120, 90, 150), (70, 50, 100)),
    ("Ardite Brick", "tconstruct:ardite_ingot", (200, 80, 30), (120, 40, 10)),
    ("Cobalt Brick", "tconstruct:cobalt_ingot", (60, 100, 200), (30, 50, 130)),
    ("Manyullyn Brick", "tconstruct:manyullyn_ingot", (90, 40, 130), (50, 20, 80)),
    ("Fancy Alumite Brick", "tconstruct:multi_brick_metal", (120, 90, 150), (70, 50, 100)),
    ("Fancy Ardite Brick", "tconstruct:multi_brick_metal_1", (200, 80, 30), (120, 40, 10)),
    ("Fancy Cobalt Brick", "tconstruct:multi_brick_metal_2", (60, 100, 200), (30, 50, 130)),
    ("Fancy Manyullyn Brick", "tconstruct:multi_brick_metal_3", (90, 40, 130), (50, 20, 80)),
]

DRIVEN = {"multi_brick_4", "multi_brick_fancy_4", "multi_brick_metal_1"}

FAMILIES = [
    ("multi_brick", "Multi Brick", BRICKS, 1000),
    ("multi_brick_fancy", "Fancy Multi Brick", FANCY, 3000),
    ("multi_brick_metal", "Metal Multi Brick", METALS, 5000),
]

ATTR_PLACE = "the variant's item places that variant and uses one up"
ATTR_BREAK = "breaking a variant returns the same variant's item"
ATTR_STONE = "stonecutting the base block gives this variant"


def dump(path, data):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(data, indent=2) + "\n", encoding="utf-8")


def load_checked(path):
    text = path.read_text(encoding="utf-8")
    data = json.loads(text)
    for ea in (False, True):
        if json.dumps(data, indent=2, ensure_ascii=ea) + "\n" == text:
            return data, ea
    sys.exit(f"round-trip mismatch, not writing {path}")


def save_checked(path, data, ea):
    path.write_text(json.dumps(data, indent=2, ensure_ascii=ea) + "\n", encoding="utf-8")


def texture(base, mortar, seed):
    rnd = random.Random(seed)
    jitter = {}
    img = Image.new("RGB", (16, 16))
    for y in range(16):
        row = y // 4
        off = 0 if row % 2 == 0 else 4
        for x in range(16):
            if y % 4 == 0 or (x + off) % 8 == 0:
                colour = mortar
            else:
                key = ((x + off) // 8, row)
                if key not in jitter:
                    jitter[key] = rnd.randint(-12, 12)
                colour = tuple(max(0, min(255, c + jitter[key])) for c in base)
            img.putpixel((x, y), colour)
    return img


def place_steps(item, block):
    return [
        {"command": "gamemode survival @s"},
        {"command": "clear @s"},
        {"setblock": [0, 0, 0, "minecraft:stone"]},
        {"tp": [0, 2, 2]},
        {"look": [180, 45]},
        {"give": f"tconstruct:{item}"},
        {"hold": f"tconstruct:{item}"},
        {"ctl": ["mouse", "right", "click"]},
        {"wait": 5},
        {"expect_block": [0, 1, 0, f"{block}\\[variant={item.rsplit('_', 1)[1]}\\].*"]},
        {"expect_item": [f"tconstruct:{item}", "==0"]},
    ]


def break_steps(item, block):
    return [
        {"command": "gamemode survival"},
        {"tp": [0, 2, 2]},
        {"setblock": [0, 1, 0, f"{block}[variant={item.rsplit('_', 1)[1]}]"]},
        {"command": "clear @s"},
        {"hold": "minecraft:iron_pickaxe"},
        {"look": [180, 45]},
        {"wait": 5},
        {"ctl": ["mouse", "left", "down"]},
        {"wait": 30},
        {"ctl": ["mouse", "left", "up"]},
        {"wait": 5},
        {"expect_block": [0, 1, 0, "minecraft:air(\\[.*\\])?"]},
        {"tp": [0, 1, 0]},
        {"wait": 20},
        {"expect_item": [f"tconstruct:{item}", "==1"]},
    ]


def stone_steps(item, block, base):
    return [
        {"command": "gamemode survival @s"},
        {"command": "clear @s"},
        {"setblock": [0, 0, 0, "minecraft:stone"]},
        {"setblock": [0, 1, 0, "minecraft:stonecutter"]},
        {"tp": [0, 2, 2]},
        {"look": [180, 3.4]},
        {"command": f"give @s {base}"},
        {"command": f"recipe give @s tconstruct:{item}"},
        {"wait": 5},
        {"interact": [0, 1, 0]},
        {"wait": 10},
        {"click_slot": 29, "shift": True},
        {"wait": 5},
        {"click_at": [52, 15], "size": [16, 18]},
        {"wait": 5},
        {"click_slot": 1, "shift": True},
        {"wait": 5},
        {"expect_item": [f"tconstruct:{item}", "==1"]},
    ]


def item_contract(key, display, name, n, base, driven):
    item = f"{key}_{n}"
    block = f"tconstruct:{key}"
    attrs = [f"L1: {ATTR_PLACE}", f"L1: {ATTR_BREAK}"]
    scenarios = [
        {"name": f"tconstruct:{item}: {ATTR_PLACE}", "level": 1, "covers": [ATTR_PLACE], "steps": place_steps(item, block)},
        {"name": f"tconstruct:{item}: {ATTR_BREAK}", "level": 1, "covers": [ATTR_BREAK], "steps": break_steps(item, block)},
    ]
    if driven:
        attrs.append(f"L2: {ATTR_STONE}")
        scenarios.append({"name": f"tconstruct:{item}: {ATTR_STONE}", "level": 2, "covers": [ATTR_STONE], "steps": stone_steps(item, block, base)})
    return {
        "id": item,
        "name": name,
        "type": "item",
        "java": f"block item of the {display.lower()} block, variant {n}",
        "sprite": f"block/{item} (the variant's block picture, used as the item model)",
        "max_stack": 64,
        "attributes": attrs,
        "decisions": [
            f"Variant {n} item places variant {n} and uses one up; breaking the block drops the same item through block_state_property loot.",
            f"Stonecutting recipe from {base}. Only one variant per block kind drives the stonecutter screen; the rest are checked by placing and breaking.",
        ],
        "scenarios": scenarios,
    }


def add_after(node, anchor, items):
    if isinstance(node, list):
        if anchor in node:
            i = node.index(anchor)
            node[i + 1:i + 1] = [x for x in items if x not in node]
            return True
        return any(add_after(x, anchor, items) for x in node)
    if isinstance(node, dict):
        return any(add_after(v, anchor, items) for v in node.values())
    return False


def main():
    block_dir = CONTENT / "assets/tconstruct/textures/block"
    model_dir = CONTENT / "assets/tconstruct/models/block"
    new_pngs = []
    lang_extra = {}
    tab_extra = {}
    contract_names = []

    for key, display, palette, seed in FAMILIES:
        count = len(palette)
        for n, (name, _, base, mortar) in enumerate(palette):
            texture(base, mortar, seed + n).save(block_dir / f"{key}_{n}.png")
            new_pngs.append(f"content/assets/tconstruct/textures/block/{key}_{n}.png")
            dump(model_dir / f"{key}_{n}.json", {
                "parent": "minecraft:block/cube_all",
                "textures": {"all": f"tconstruct:block/{key}_{n}"},
            })

        dump(CONTENT / f"assets/tconstruct/blockstates/{key}.json", {
            "variants": {f"variant={n}": {"model": f"tconstruct:block/{key}_{n}"} for n in range(count)}
        })

        block_path = CONTENT / f"data/tconstruct/horizon/block/{key}.json"
        block = json.loads(block_path.read_text(encoding="utf-8"))
        block["state_properties"] = {"variant": {"type": "enum", "values": [str(n) for n in range(count)]}}
        block["default_state"] = {"variant": "0"}
        dump(block_path, block)

        dump(CONTENT / f"assets/tconstruct/items/{key}.json", {
            "model": {"type": "minecraft:model", "model": f"tconstruct:block/{key}_0"}
        })
        dump(CONTENT / f"data/tconstruct/recipe/{key}_0.json", {
            "type": "minecraft:stonecutting",
            "ingredient": palette[0][1],
            "result": {"id": f"tconstruct:{key}", "count": 1},
        })

        pools = []
        for n in range(count):
            item = f"tconstruct:{key}" if n == 0 else f"tconstruct:{key}_{n}"
            pools.append({
                "rolls": 1,
                "condition": {
                    "type": "minecraft:block_state_property",
                    "block": f"tconstruct:{key}",
                    "properties": {"variant": str(n)},
                },
                "entries": [{"type": "minecraft:item", "name": item}],
            })
        dump(CONTENT / f"data/tconstruct/loot_table/blocks/{key}.json", {
            "type": "minecraft:block", "pools": pools, "random_sequence": f"tconstruct:blocks/{key}"
        })

        tab_extra[f"tconstruct:{key}"] = [f"tconstruct:{key}_{n}" for n in range(1, count)]
        for n in range(1, count):
            item = f"{key}_{n}"
            lang_extra[f"item.tconstruct.{item}"] = palette[n][0]
            dump(CONTENT / f"data/tconstruct/horizon/item/{item}.json", {
                "template": "minecraft:iron_ingot", "max_stack_size": 64, "rarity": "common"
            })
            dump(CONTENT / f"assets/tconstruct/items/{item}.json", {
                "model": {"type": "minecraft:model", "model": f"tconstruct:block/{item}"}
            })
            dump(CONTENT / f"data/tconstruct/recipe/{item}.json", {
                "type": "minecraft:stonecutting",
                "ingredient": palette[n][1],
                "result": {"id": f"tconstruct:{item}", "count": 1},
            })
            driven = item in DRIVEN
            dump(CONTRACT / f"{item}.json", item_contract(key, display, palette[n][0], n, palette[n][1], driven))
            contract_names += [f"tconstruct:{item}: {ATTR_PLACE}", f"tconstruct:{item}: {ATTR_BREAK}"]
            if driven:
                contract_names.append(f"tconstruct:{item}: {ATTR_STONE}")

    lang_path = CONTENT / "assets/tconstruct/lang/en_us.json"
    lang, ea = load_checked(lang_path)
    new_lang = {}
    for key, value in lang.items():
        new_lang[key] = value
        if key == "block.tconstruct.multi_brick_metal":
            for k, v in lang_extra.items():
                new_lang[k] = v
    save_checked(lang_path, new_lang, ea)

    tab_path = CONTENT / "data/tconstruct/horizon/creative_tab/blocks.json"
    tab, ea = load_checked(tab_path)
    for anchor, items in tab_extra.items():
        if not add_after(tab, anchor, items):
            sys.exit(f"creative tab anchor not found: {anchor}")
    save_checked(tab_path, tab, ea)

    map_path = MOD / "asset-map.json"
    amap, ea = load_checked(map_path)
    have = {e.get("for") for e in amap["generated"]}
    for key, _, palette, _ in FAMILIES:
        for n in range(len(palette)):
            if f"tconstruct:{key}_{n}" not in have:
                amap["generated"].append({
                    "out": f"content/assets/tconstruct/textures/block/{key}_{n}.png",
                    "for": f"tconstruct:{key}_{n}",
                    "script": "art/multi_brick_variants.py",
                    "origin": "generated",
                })
    save_checked(map_path, amap, ea)

    rust = MOD / "hooks/src/blocks/variant_item.rs"
    src = rust.read_text(encoding="utf-8")
    match = re.search(r"const ITEMS: \[&str; \d+\] = \[\n(.*?)\n\];", src, re.S)
    if not match:
        sys.exit("ITEMS block not found")
    kept = [line.strip() for line in match.group(1).split("\n") if line.strip() and "tconstruct:multi_brick" not in line]
    items = [f'"tconstruct:{key}_{n}",' for key, _, palette, _ in FAMILIES for n in range(1, len(palette))]
    body = "".join(f"    {line}\n" for line in kept + items)
    block_text = f"const ITEMS: [&str; {len(kept) + len(items)}] = [\n{body}];"
    rust.write_text(src[:match.start()] + block_text + src[match.end():], encoding="utf-8")

    replaced = REPO / "planning" / "replaced-assets.json"
    raw = replaced.read_bytes().decode("utf-8").replace("\r\n", "\n")
    data = json.loads(raw)
    if json.dumps(data, indent=2) + "\n" != raw:
        sys.exit("replaced-assets round-trip mismatch, not writing")
    entry = data["mods"]["tconstruct"]
    fresh = [p for p in new_pngs if p not in entry["replaced_files"]]
    entry["replaced_files"] += fresh
    entry["total"] += len(fresh)
    entry["replaced"] += len(fresh)
    replaced.write_bytes((json.dumps(data, indent=2) + "\n").replace("\n", "\r\n").encode("utf-8"))

    old = REPLAY.read_text(encoding="utf-8").split("\n") if REPLAY.exists() else []
    REPLAY.write_text("\n".join([x for x in old if x] + [n for n in contract_names if n not in old]) + "\n", encoding="utf-8")
    print("ok", sum(len(p) for _, _, p, _ in FAMILIES), "pngs", len(fresh), "replaced-added")


if __name__ == "__main__":
    main()
