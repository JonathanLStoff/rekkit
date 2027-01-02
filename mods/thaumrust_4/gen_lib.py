import json
from pathlib import Path

MOD = "thaumrust_4"
ROOT = Path(__file__).resolve().parents[2]
CONTENT = ROOT / "mods" / MOD / "content"
DATA, ASSETS = CONTENT / "data" / MOD, CONTENT / "assets" / MOD
SIDES = ("down", "up", "north", "south", "west", "east")
HORIZONTAL = ("north", "south", "west", "east")
STONE, GRASS_SOUND, WOOD = "minecraft:stone", "minecraft:grass_block", "minecraft:oak_planks"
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

LANG = {}
TAGS = {}
TEXTURES, ITEM_TEXTURES = set(), set()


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


def put_model(name, data):
    write(ASSETS / f"models/block/{name}.json", data)


def model(name, parent, *, render=None, **tex):
    data = {"parent": f"minecraft:block/{parent}", "textures": {k: tx(v) for k, v in tex.items()}}
    if render:
        data["render_type"] = render
    put_model(name, data)


def face_key(side, tex):
    if side == "up" and "top" in tex:
        return "top"
    if side == "down" and "bottom" in tex:
        return "bottom"
    if side in HORIZONTAL and "side" in tex:
        return "side"
    return "all"


def boxes(name, tex, *parts, render=None, tint=False):
    elements = []
    for x1, y1, z1, x2, y2, z2 in parts:
        at = {"down": y1 == 0, "up": y2 == 16, "north": z1 == 0, "south": z2 == 16, "west": x1 == 0, "east": x2 == 16}
        faces = {s: {"texture": f"#{face_key(s, tex)}", **({"cullface": s} if at[s] else {}), **({"tintindex": 0} if tint else {})} for s in SIDES}
        elements.append({"from": [x1, y1, z1], "to": [x2, y2, z2], "faces": faces})
    textures = {k: tx(v) for k, v in tex.items()}
    textures["particle"] = next(iter(textures.values()))
    data = {"textures": textures, "display": DISPLAY, "elements": elements}
    if render:
        data["render_type"] = render
    put_model(name, data)


def cross(name, tinted=False):
    model(name, "tinted_cross" if tinted else "cross", render="minecraft:cutout", cross=name, particle=name)


def blockstate(name, variants):
    write(ASSETS / f"blockstates/{name}.json",
          {"variants": {k: {"model": f"{MOD}:block/{m}", **turn} for k, (m, turn) in variants.items()}})


def blockstate_random(name, variants):
    write(ASSETS / f"blockstates/{name}.json",
          {"variants": {k: [{"model": f"{MOD}:block/{m}"} for m in models] for k, models in variants.items()}})


HELD_TINTS = {
    "greatwood_leaves": {"type": "minecraft:constant", "value": -12012264},
    "silverwood_leaves": {"type": "minecraft:constant", "value": 8952234},
}


def held(name, target):
    tints = {"tints": [HELD_TINTS[name]]} if name in HELD_TINTS else {}
    write(ASSETS / f"items/{name}.json", {"model": {"type": "minecraft:model", "model": f"{MOD}:{target}", **tints}})


def block(name, template, hardness, resistance=0.0, *, sounds, tool=None, light=None, opacity=None, fuel=None, title=None,
          item=True):
    blast = max(resistance * 3, hardness * 5) / 5
    properties = {"hardness": hardness, "explosion_resistance": blast, "sounds": sounds,
                  "requires_tool": tool == "pickaxe"}
    if light is not None:
        properties["light"] = light
    if opacity is not None:
        properties["light_opacity"] = opacity
    data = {"template": f"minecraft:{template}", "properties": properties, "item": item}
    if fuel:
        data["components"] = {"minecraft:cooking_fuel": {"burn_time": fuel, "speed_multiplier": 1.0}}
    write(DATA / f"horizon/block/{name}.json", data)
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


def both(*terms):
    return {"type": "minecraft:all_of", "terms": list(terms)}


def either(*terms):
    return {"type": "minecraft:any_of", "terms": list(terms)}


def neg(term):
    return {"type": "minecraft:inverted", "term": term}


def loot(name, *pools):
    write(DATA / f"loot_table/blocks/{name}.json",
          {"type": "minecraft:block", "pools": list(pools), "random_sequence": f"{MOD}:blocks/{name}"})


def self_loot(name):
    loot(name, pool(drop(name)))


def slab_model(name, tex):
    boxes(name, tex, (0, 0, 0, 16, 8, 16))
    boxes(f"{name}_top", tex, (0, 8, 0, 16, 16, 16))
    boxes(f"{name}_double", tex, (0, 0, 0, 16, 16, 16))
    blockstate(name, {"type=bottom": (name, {}), "type=top": (f"{name}_top", {}), "type=double": (f"{name}_double", {})})
    held(name, f"block/{name}")
    entry = {"type": "minecraft:item", "name": full(name), "modifier": [
        {"type": "minecraft:set_count", "count": 2, "condition": {
            "type": "minecraft:block_state_property", "block": full(name), "properties": {"type": "double"}}},
        {"type": "minecraft:explosion_decay"}]}
    loot(name, pool(entry))


def stairs_model(name, tex):
    base = (0, 0, 0, 16, 8, 16)
    boxes(name, tex, base, (8, 8, 0, 16, 16, 16))
    boxes(f"{name}_inner", tex, base, (8, 8, 0, 16, 16, 16), (0, 8, 8, 8, 16, 16))
    boxes(f"{name}_outer", tex, base, (8, 8, 8, 16, 16, 16))
    variants = {}
    for facing, turn in (("east", 0), ("south", 90), ("west", 180), ("north", 270)):
        for half in ("bottom", "top"):
            for shape in ("straight", "outer_right", "outer_left", "inner_right", "inner_left"):
                y = turn
                if half == "bottom" and shape.endswith("left"):
                    y -= 90
                if half == "top" and shape.endswith("right"):
                    y += 90
                rot = {**({"x": 180} if half == "top" else {}), **({"y": y % 360} if y % 360 else {})}
                suffix = "" if shape == "straight" else "_" + shape.split("_")[0]
                variants[f"facing={facing},half={half},shape={shape}"] = (
                    name + suffix, {**rot, **({"uvlock": True} if rot else {})})
    blockstate(name, variants)
    held(name, f"block/{name}")
    self_loot(name)


def leaves(name):
    sapling = name.replace("_leaves", "_sapling")
    block(name, "oak_leaves", 0.2, sounds=GRASS_SOUND, tool="hoe")
    boxes(name, {"all": name}, (0, 0, 0, 16, 16, 16), render="minecraft:cutout", tint=name in HELD_TINTS)
    blockstate(name, {"": (name, {})})
    held(name, f"block/{name}")
    loot(name, pool(drop(name), condition=either(SHEARS, SILK)),
         pool(drop(sapling), condition=both(neg(either(SHEARS, SILK)), chance(0.05))))


def sapling(name):
    block(name, "oak_sapling", 0.0, sounds=GRASS_SOUND, fuel=100)
    cross(name)
    blockstate(name, {"": (name, {})})
    held(name, f"block/{name}")
    self_loot(name)


def log(name, hardness=2.0, resistance=10.0, side=None, item=True, end=None):
    side = side or f"{name.split('_')[0]}_log"
    end = end or f"{side}_top"
    block(name, "oak_log", hardness, resistance, sounds=WOOD, tool="axe", item=item)
    model(name, "cube_column", end=end, side=side)
    model(f"{name}_horizontal", "cube_column_horizontal", end=end, side=side)
    blockstate(name, {"axis=x": (f"{name}_horizontal", {"x": 90, "y": 90}), "axis=y": (name, {}),
                      "axis=z": (f"{name}_horizontal", {"x": 90})})
    if item:
        held(name, f"block/{name}")


def planks(wood):
    name = f"{wood}_planks"
    block(name, "oak_planks", 2.0, 5.0, sounds=WOOD, tool="axe")
    model(name, "cube_all", all=name)
    blockstate(name, {"": (name, {})})
    held(name, f"block/{name}")
    self_loot(name)


def flower(name, template, sounds=GRASS_SOUND):
    block(name, template, 0.0, sounds=sounds)
    cross(name)
    blockstate(name, {"": (name, {})})
    held(name, f"block/{name}")
    self_loot(name)


def cube(name, template, hardness, resistance, sounds, tool=None, texture=None, light=None, opacity=None,
         render=None, title=None):
    block(name, template, hardness, resistance, sounds=sounds, tool=tool, light=light, opacity=opacity, title=title)
    model(name, "cube_all", render=render, all=texture or name)
    blockstate(name, {"": (name, {})})
    held(name, f"block/{name}")
    self_loot(name)


def item(name, template, stack=64):
    write(DATA / f"horizon/item/{name}.json", {"template": f"minecraft:{template}", "max_stack_size": stack, "rarity": "common"})
    write(ASSETS / f"models/item/{name}.json",
          {"parent": "minecraft:item/generated", "textures": {"layer0": f"{MOD}:item/{name}"}})
    ITEM_TEXTURES.add(name)
    held(name, f"item/{name}")
