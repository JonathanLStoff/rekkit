import json
from pathlib import Path

MOD = "twilight_forust"
ROOT = Path(__file__).resolve().parents[2]
CONTENT = ROOT / "mods" / MOD / "content"
DATA, ASSETS = CONTENT / "data" / MOD, CONTENT / "assets" / MOD
TEXTURE_DIR = ASSETS / "textures" / "block"
SIDES = ("down", "up", "north", "south", "west", "east")
DISPLAY = {
    "gui": {"rotation": [30, 225, 0], "translation": [0, 0, 0], "scale": [0.625, 0.625, 0.625]},
    "ground": {"rotation": [0, 0, 0], "translation": [0, 3, 0], "scale": [0.25, 0.25, 0.25]},
    "fixed": {"rotation": [0, 0, 0], "translation": [0, 0, 0], "scale": [0.5, 0.5, 0.5]},
    "thirdperson_righthand": {"rotation": [75, 45, 0], "translation": [0, 2.5, 0], "scale": [0.375, 0.375, 0.375]},
    "firstperson_righthand": {"rotation": [0, 45, 0], "translation": [0, 0, 0], "scale": [0.4, 0.4, 0.4]},
    "firstperson_lefthand": {"rotation": [0, 225, 0], "translation": [0, 0, 0], "scale": [0.4, 0.4, 0.4]},
}
SHEARS = {"type": "minecraft:match_tool", "predicate": {"items": ["minecraft:shears"]}}
SILK = {"type": "minecraft:match_tool", "predicate": {"predicates": {
    "minecraft:enchantments": [{"enchantments": "minecraft:silk_touch", "levels": {"min": 1}}]}}}
WOOD, LEAF, STONE, GLASS, GRASS = "minecraft:oak_planks", "minecraft:oak_leaves", "minecraft:stone", "minecraft:glass", "minecraft:grass_block"
LANG = {}
TAGS = {}
TEXTURES = set()
USED = {}
DECLARED = {}


def full(name):
    return name if ":" in name else f"{MOD}:{name}"


def write(path, data):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(data, indent=2, ensure_ascii=False) + "\n", encoding="utf-8", newline="\n")


def tag(path, *ids):
    TAGS.setdefault(path, set()).update(full(i) for i in ids)


def write_tags():
    for path, ids in TAGS.items():
        file = CONTENT / "data" / f"{path}.json"
        data = json.loads(file.read_text(encoding="utf-8")) if file.exists() else {"replace": False}
        data["values"] = sorted({*data.get("values", []), *ids})
        write(file, data)


def tx(name):
    TEXTURES.add(name)
    return f"{MOD}:block/{name}"


def model(name, parent, *, render=None, **tex):
    data = {"parent": f"minecraft:block/{parent}", "textures": {k: tx(v) for k, v in tex.items()}}
    if render:
        data["render_type"] = render
    write(ASSETS / f"models/block/{name}.json", data)


def cube(name, side, *, top=None, bottom=None, render=None):
    if top is None:
        model(name, "cube_all", render=render, all=side)
    else:
        model(name, "cube_bottom_top", render=render, top=top, side=side, bottom=bottom or side)


def column(name, end, side):
    model(name, "cube_column", end=end, side=side)


def cross(name, texture, render="minecraft:cutout", tinted=False):
    model(name, "tinted_cross" if tinted else "cross", render=render, cross=texture)


def boxes(name, texture, *parts, render=None):
    elements = [{"from": [x1, y1, z1], "to": [x2, y2, z2], "faces": {s: {"texture": "#all"} for s in SIDES}}
                for x1, y1, z1, x2, y2, z2 in parts]
    data = {"textures": {"all": tx(texture), "particle": tx(texture)}, "display": DISPLAY, "elements": elements}
    if render:
        data["render_type"] = render
    write(ASSETS / f"models/block/{name}.json", data)


def hanging(name, texture, y0):
    cross_faces = {"texture": "#cross"}
    elements = [
        {"from": [0, y0, 8], "to": [16, 16, 8], "faces": {"north": cross_faces, "south": cross_faces}},
        {"from": [8, y0, 0], "to": [8, 16, 16], "faces": {"east": cross_faces, "west": cross_faces}},
    ]
    write(ASSETS / f"models/block/{name}.json", {
        "textures": {"cross": tx(texture), "particle": tx(texture)}, "display": DISPLAY,
        "render_type": "minecraft:cutout", "elements": elements})


def blockstate(name, variants):
    USED.setdefault(name, set()).update(p.split("=")[0] for k in variants if k for p in k.split(","))
    write(ASSETS / f"blockstates/{name}.json",
          {"variants": {k: {"model": f"{MOD}:block/{m}", **turn} for k, (m, turn) in variants.items()}})


def declare(name, props, default, outline=None, collision=None):
    DECLARED[name] = set(props)
    path = DATA / f"horizon/block/{name}.json"
    data = json.loads(path.read_text(encoding="utf-8"))
    data["state_properties"] = {k: ({"type": "boolean"} if v == ("false", "true") else {"type": "enum", "values": list(v)})
                                for k, v in props.items()}
    data["default_state"] = dict(default)
    if outline:
        data["shapes"] = outline
    if collision is not None:
        data["collision_shapes"] = collision
    write(path, data)


def check_states():
    for name, keys in USED.items():
        missing = keys - DECLARED.get(name, set())
        if missing:
            raise SystemExit(f"blockstate {name} names undeclared properties: {sorted(missing)}")


def held(name, target):
    write(ASSETS / f"items/{name}.json", {"model": {"type": "minecraft:model", "model": f"{MOD}:{target}"}})


def block(name, template, *, hardness, resistance, sound, tool=None, light=0, opacity=None, title=None, item=True):
    properties = {"hardness": hardness, "explosion_resistance": resistance, "sounds": sound,
                  "requires_tool": tool == "pickaxe", "light": light}
    if opacity == 0:
        properties["occludes"] = False
    write(DATA / f"horizon/block/{name}.json", {"template": f"minecraft:{template}", "properties": properties, "item": item})
    if tool:
        tag(f"minecraft/tags/block/mineable/{tool}", name)
    LANG[f"block.{MOD}.{name}"] = title or name.replace("_", " ").title()


def drop(name, count=None):
    entry = {"type": "minecraft:item", "name": full(name)}
    if count:
        entry["modifier"] = [{"type": "minecraft:set_count", "count": count}]
    return entry


def pool(*entries, condition=None):
    data = {"rolls": 1, "entries": list(entries)}
    if condition:
        data["condition"] = condition
    return data


def chance(p):
    return {"type": "minecraft:random_chance", "chance": p}


def neg(term):
    return {"type": "minecraft:inverted", "term": term}


def both(*terms):
    return {"type": "minecraft:all_of", "terms": list(terms)}


def loot(name, *pools):
    write(DATA / f"loot_table/blocks/{name}.json",
          {"type": "minecraft:block", "pools": list(pools), "random_sequence": f"{MOD}:blocks/{name}"})


def self_loot(name):
    loot(name, pool(drop(name)))


def naga_loot(name):
    body = {"type": "minecraft:any_of", "terms": [
        {"type": "minecraft:block_state_property", "block": full(name), "properties": {"shape": str(i)}}
        for i in range(4, 16)]}
    loot(name, pool(drop(f"{name}_body"), condition=body), pool(drop(name), condition=neg(body)))


def lang_part(name, text):
    LANG[f"block.{MOD}.{name}"] = text
