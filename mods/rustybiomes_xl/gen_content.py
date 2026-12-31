"""RustyBiomes XL content: 54 blocks, 3 items and the scarecrow entity, with models, states, loot, recipes, tags and lang.
Rerun after any change: python mods/rustybiomes_xl/gen_content.py"""

import json
from pathlib import Path

MOD = "rustybiomes_xl"
ROOT = Path(__file__).resolve().parents[2]
CONTENT = ROOT / "mods" / MOD / "content"
DATA, ASSETS = CONTENT / "data" / MOD, CONTENT / "assets" / MOD
SIDES = ("down", "up", "north", "south", "west", "east")
HORIZONTAL = ("north", "south", "west", "east")
STONE, GRASS_SOUND, SAND, WOOD = "minecraft:stone", "minecraft:grass_block", "minecraft:sand", "minecraft:oak_planks"
DISPLAY = {
    "gui": {"rotation": [30, 225, 0], "translation": [0, 0, 0], "scale": [0.625, 0.625, 0.625]},
    "ground": {"rotation": [0, 0, 0], "translation": [0, 3, 0], "scale": [0.25, 0.25, 0.25]},
    "fixed": {"rotation": [0, 0, 0], "translation": [0, 0, 0], "scale": [0.5, 0.5, 0.5]},
    "thirdperson_righthand": {"rotation": [75, 45, 0], "translation": [0, 2.5, 0], "scale": [0.375, 0.375, 0.375]},
    "firstperson_righthand": {"rotation": [0, 45, 0], "translation": [0, 0, 0], "scale": [0.4, 0.4, 0.4]},
    "firstperson_lefthand": {"rotation": [0, 225, 0], "translation": [0, 0, 0], "scale": [0.4, 0.4, 0.4]},
}

AUTUMN = ("brown", "orange", "purple", "yellow")
GREEN = ("fir", "redwood", "acacia")
LEAVES = [f"{c}_autumn_leaves" for c in AUTUMN] + [f"{w}_leaves" for w in GREEN]
SAPLINGS = [f"{c}_autumn_sapling" for c in AUTUMN] + [f"{w}_sapling" for w in GREEN]
LOGS = ["fir_log", "acacia_log"]
QUARTER_WOODS = ("redwood", "fir", "oak")
WOOD_SET = ("redwood", "fir", "acacia")
RED = ["red_rock", "red_cobblestone", "red_rock_bricks", "red_rock_slab", "red_cobblestone_slab", "red_rock_brick_slab",
       "red_cobblestone_stairs", "red_rock_brick_stairs", "red_cobblestone_wall"]
FLOWERS = ["autumn_shrub", "hydrangea", "buttercup", "purple_flower", "tiny_cactus", "root", "toadstool", "calla_lily"]
GRASS = ["brown_grass", "short_brown_grass", "dead_grass", "tall_dead_grass", "dead_yellow_grass"]
PLANTS = ["cat_tail", "leaf_pile"]
GROUND = ["cracked_sand", "quicksand"]
QUARTERS = [f"{w}_quarter_log" for w in QUARTER_WOODS]
WOOD_BLOCKS = [n for w in WOOD_SET for n in (f"{w}_planks", f"{w}_slab", f"{w}_stairs")]
BLOCKS = LEAVES + SAPLINGS + LOGS + QUARTERS + WOOD_BLOCKS + RED + FLOWERS + GRASS + PLANTS + GROUND
ITEMS = ["log_turner", "scarecrow", "cactus_paste"]
CORNERS = {"nw": (0, 8, 0, 8), "ne": (8, 16, 0, 8), "sw": (0, 8, 8, 16), "se": (8, 16, 8, 16)}

TITLES = {
    "brown_autumn_leaves": "Brown Autumn Leaves", "orange_autumn_leaves": "Orange Autumn Leaves",
    "purple_autumn_leaves": "Purple Autumn Leaves", "yellow_autumn_leaves": "Yellow Autumn Leaves",
    "fir_leaves": "Fir Leaves", "redwood_leaves": "Redwood Leaves", "acacia_leaves": "Acacia Leaves",
    "brown_autumn_sapling": "Brown Autumn Sapling", "orange_autumn_sapling": "Orange Autumn Sapling",
    "purple_autumn_sapling": "Purple Autumn Sapling", "yellow_autumn_sapling": "Yellow Autumn Sapling",
    "fir_sapling": "Fir Sapling", "redwood_sapling": "Redwood Sapling", "acacia_sapling": "Acacia Sapling",
    "fir_log": "Fir Log", "acacia_log": "Acacia Log",
    "redwood_quarter_log": "Redwood Log", "fir_quarter_log": "Fir Log", "oak_quarter_log": "Oak Log",
    "redwood_planks": "Redwood Planks", "fir_planks": "Fir Wood Planks", "acacia_planks": "Acacia Wood Planks",
    "redwood_slab": "Redwood Slab", "fir_slab": "Fir Wood Slab", "acacia_slab": "Acacia Wood Slab",
    "redwood_stairs": "Redwood Stairs", "fir_stairs": "Fir Wood Stairs", "acacia_stairs": "Acacia Wood Stairs",
    "red_rock": "Red Rock", "red_cobblestone": "Red Cobblestone", "red_rock_bricks": "Red Rock Brick",
    "red_rock_slab": "Red Rock Slab", "red_cobblestone_slab": "Red Cobblestone Slab",
    "red_rock_brick_slab": "Red Rock Brick Slab", "red_cobblestone_stairs": "Red Cobblestone Stairs",
    "red_rock_brick_stairs": "Red Rock Brick Stairs", "red_cobblestone_wall": "Red Cobblestone Wall",
    "autumn_shrub": "Autumn Shrub", "hydrangea": "Hydrangea", "buttercup": "Buttercups",
    "purple_flower": "Purple Flower", "tiny_cactus": "Tiny Cactus", "root": "Root", "toadstool": "Toad Stool",
    "calla_lily": "Cala Lilies", "brown_grass": "Brown Grass", "short_brown_grass": "Short Brown Grass",
    "dead_grass": "Dead Grass", "tall_dead_grass": "Tall Dead Grass", "dead_yellow_grass": "Dead Yellow Grass",
    "cat_tail": "Cattail", "leaf_pile": "Leaf Pile", "cracked_sand": "Cracked Sand", "quicksand": "Quicksand",
    "log_turner": "Log Turner", "scarecrow": "Scarecrow", "cactus_paste": "Cactus Paste",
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


def quarter_model(wood, corner):
    bark = {"north" if "n" in corner else "south", "west" if "w" in corner else "east"}
    faces = {s: {"texture": "#end" if s in ("up", "down") else "#side" if s in bark else "#inner", "cullface": s} for s in SIDES}
    side = tx(f"{wood}_quarter_log")
    textures = {"end": tx(f"{wood}_quarter_top_{corner}"), "side": side, "inner": f"{side}_inner", "particle": side}
    return {"textures": textures, "display": DISPLAY, "elements": [{"from": [0, 0, 0], "to": [16, 16, 16], "faces": faces}]}


def blockstate(name, variants):
    write(ASSETS / f"blockstates/{name}.json",
          {"variants": {k: {"model": f"{MOD}:block/{m}", **turn} for k, (m, turn) in variants.items()}})


HELD_TINTS = {
    "redwood_leaves": {"type": "minecraft:constant", "value": -12012264},
    "leaf_pile": {"type": "minecraft:grass", "downfall": 1.0, "temperature": 0.5},
}


def held(name, target):
    tints = {"tints": [HELD_TINTS[name]]} if name in HELD_TINTS else {}
    write(ASSETS / f"items/{name}.json", {"model": {"type": "minecraft:model", "model": f"{MOD}:{target}", **tints}})


def block(name, template, hardness, resistance=0.0, *, sounds, tool=None, light=None, fuel=None, states=None):
    blast = max(resistance * 3, hardness * 5) / 5
    properties = {"hardness": hardness, "explosion_resistance": blast, "sounds": sounds,
                  "requires_tool": tool == "pickaxe"}
    if light is not None:
        properties["light_opacity"] = light
    data = {"template": f"minecraft:{template}", "properties": properties, "item": True}
    if states:
        data["state_properties"] = {k: {"type": "enum", "values": v} for k, v in states.items()}
        data["default_state"] = {k: v[0] for k, v in states.items()}
    if fuel:
        data["components"] = {"minecraft:cooking_fuel": {"burn_time": fuel, "speed_multiplier": 1.0}}
    write(DATA / f"horizon/block/{name}.json", data)
    if tool:
        tag(f"minecraft/tags/block/mineable/{tool}", name)
    LANG[f"block.{MOD}.{name}"] = TITLES[name]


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


def wall_model(name, tex):
    boxes(f"{name}_post", tex, (4, 0, 4, 12, 16, 12))
    boxes(f"{name}_side", tex, (5, 0, 0, 11, 14, 8))
    boxes(f"{name}_side_tall", tex, (5, 0, 0, 11, 16, 8))
    parts = [{"apply": {"model": f"{MOD}:block/{name}_post"}}]
    for way, turn in (("north", 0), ("east", 90), ("south", 180), ("west", 270)):
        for height, model_name in (("low", "side"), ("tall", "side_tall")):
            apply = {"model": f"{MOD}:block/{name}_{model_name}", "uvlock": True}
            if turn:
                apply["y"] = turn
            parts.append({"when": {way: height}, "apply": apply})
    write(ASSETS / f"blockstates/{name}.json", {"multipart": parts})
    held(name, f"block/{name}_post")
    self_loot(name)


def leaves(name):
    sapling = name.replace("_leaves", "_sapling")
    block(name, "oak_leaves", 0.2, sounds=GRASS_SOUND, tool="hoe")
    boxes(name, {"all": name}, (0, 0, 0, 16, 16, 16), render="minecraft:cutout", tint=name == "redwood_leaves")
    blockstate(name, {"": (name, {})})
    held(name, f"block/{name}")
    pools = [pool(drop(name), condition=either(SHEARS, SILK)),
             pool(drop(sapling), condition=both(neg(either(SHEARS, SILK)), chance(0.05)))]
    if "autumn" in name:
        pools.append(pool(drop("minecraft:apple"), condition=both(neg(either(SHEARS, SILK)), chance(0.005))))
    loot(name, *pools)


def sapling(name):
    block(name, "oak_sapling", 0.0, sounds=GRASS_SOUND, fuel=100)
    cross(name)
    blockstate(name, {"": (name, {})})
    held(name, f"block/{name}")
    self_loot(name)


def log(name):
    wood = name.split("_")[0]
    block(name, "oak_log", 2.0, 10.0, sounds=WOOD, tool="axe")
    model(name, "cube_column", end=f"{wood}_log_top", side=f"{wood}_log")
    model(f"{name}_horizontal", "cube_column_horizontal", end=f"{wood}_log_top", side=f"{wood}_log")
    blockstate(name, {"axis=x": (f"{name}_horizontal", {"x": 90, "y": 90}), "axis=y": (name, {}),
                      "axis=z": (f"{name}_horizontal", {"x": 90})})
    held(name, f"block/{name}")
    self_loot(name)


def quarter(wood):
    name = f"{wood}_quarter_log"
    block(name, "oak_log", 2.0, 10.0, sounds=WOOD, tool="axe", states={"corner": list(CORNERS)})
    for corner in CORNERS:
        put_model(f"{wood}_quarter_{corner}", quarter_model(wood, corner))
    variants = {}
    for corner in CORNERS:
        for axis, turn in (("y", {}), ("x", {"x": 90, "y": 90}), ("z", {"x": 90})):
            variants[f"axis={axis},corner={corner}"] = (f"{wood}_quarter_{corner}", turn)
    blockstate(name, variants)
    held(name, f"block/{wood}_quarter_nw")
    self_loot(name)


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


def grass(name):
    block(name, "short_grass", 0.0, sounds=GRASS_SOUND)
    cross(name)
    blockstate(name, {"": (name, {})})
    held(name, f"block/{name}")
    seed = 1 / 8 if name.startswith(("brown", "short_brown")) else 1 / 16
    loot(name, pool(drop(name), condition=SHEARS),
         pool(drop("minecraft:wheat_seeds"), condition=both(neg(SHEARS), chance(seed))))


def cube(name, template, hardness, resistance, sounds, tool=None, texture=None):
    block(name, template, hardness, resistance, sounds=sounds, tool=tool)
    model(name, "cube_all", all=texture or name)
    blockstate(name, {"": (name, {})})
    held(name, f"block/{name}")
    self_loot(name)


def item(name, template, stack=64):
    write(DATA / f"horizon/item/{name}.json", {"template": f"minecraft:{template}", "max_stack_size": stack, "rarity": "common"})
    write(ASSETS / f"models/item/{name}.json",
          {"parent": "minecraft:item/generated", "textures": {"layer0": f"{MOD}:item/{name}"}})
    ITEM_TEXTURES.add(name)
    held(name, f"item/{name}")


def scarecrow_entity():
    write(DATA / "horizon/entity_type/scarecrow.json", {
        "template": "minecraft:giant", "width": 0.6, "height": 1.8, "allowed_in_peaceful": True,
        "attributes": {"minecraft:max_health": 10.0}})
    write(DATA / "loot_table/entities/scarecrow.json", {
        "type": "minecraft:entity", "random_sequence": f"{MOD}:entities/scarecrow", "pools": [
            pool({"type": "minecraft:item", "name": "minecraft:stick",
                  "modifier": [{"type": "minecraft:set_count", "count": 3}]}),
            pool(drop("minecraft:melon")), pool(drop("minecraft:pumpkin"))]})
    LANG[f"entity.{MOD}.scarecrow"] = TITLES["scarecrow"]


def crafting(name, pattern, key, result, count):
    write(DATA / f"recipe/{name}.json", {"type": "minecraft:crafting_shaped", "pattern": pattern,
                                         "key": {k: full(v) for k, v in key.items()},
                                         "result": {"id": full(result), "count": count}})


def shapeless(name, ingredients, result, count=1):
    write(DATA / f"recipe/{name}.json", {"type": "minecraft:crafting_shapeless",
                                         "ingredients": [full(i) for i in ingredients],
                                         "result": {"id": full(result), "count": count}})


def smelt(name, ingredient, result, xp):
    write(DATA / f"recipe/{name}.json", {"type": "minecraft:smelting", "ingredient": full(ingredient),
                                         "result": {"id": full(result)}, "experience": xp, "cookingtime": 200})


def recipes():
    for wood in ("acacia", "fir"):
        shapeless(f"{wood}_planks_from_log", [f"{wood}_log"], f"{wood}_planks", 4)
    shapeless("fir_planks_from_quarter", ["fir_quarter_log"], "fir_planks", 4)
    shapeless("redwood_planks_from_quarter", ["redwood_quarter_log"], "redwood_planks", 4)
    shapeless("oak_planks_from_quarter", ["oak_quarter_log"], "minecraft:oak_planks", 4)
    for source in ("acacia_log", "fir_log", "fir_quarter_log", "redwood_quarter_log", "oak_quarter_log"):
        smelt(f"charcoal_from_{source}", source, "minecraft:charcoal", 0.15)
    for wood in WOOD_SET:
        crafting(f"{wood}_slab", ["###"], {"#": f"{wood}_planks"}, f"{wood}_slab", 6)
        crafting(f"{wood}_stairs", ["#  ", "## ", "###"], {"#": f"{wood}_planks"}, f"{wood}_stairs", 4)
    crafting("red_rock_slab", ["rrr"], {"r": "red_rock"}, "red_rock_slab", 6)
    crafting("red_cobblestone_slab", ["rrr"], {"r": "red_cobblestone"}, "red_cobblestone_slab", 6)
    crafting("red_rock_brick_slab", ["rrr"], {"r": "red_rock_bricks"}, "red_rock_brick_slab", 6)
    crafting("red_cobblestone_stairs", ["#  ", "## ", "###"], {"#": "red_cobblestone"}, "red_cobblestone_stairs", 4)
    crafting("red_rock_brick_stairs", ["#  ", "## ", "###"], {"#": "red_rock_bricks"}, "red_rock_brick_stairs", 4)
    crafting("red_rock_bricks", ["rr", "rr"], {"r": "red_rock"}, "red_rock_bricks", 4)
    shapeless("clay_from_red_cobblestone", ["red_cobblestone", "minecraft:water_bucket", "minecraft:water_bucket",
                                            "minecraft:water_bucket"], "minecraft:clay_ball", 4)
    smelt("red_rock_from_red_cobblestone", "red_cobblestone", "red_rock", 0.1)
    crafting("red_cobblestone_wall", ["ppp", "ppp"], {"p": "red_cobblestone"}, "red_cobblestone_wall", 6)
    shapeless("cracked_sand", ["minecraft:sand", "minecraft:water_bucket"], "cracked_sand")
    for flower_name, dye in (("hydrangea", "minecraft:light_blue_dye"), ("buttercup", "minecraft:orange_dye"),
                             ("purple_flower", "minecraft:purple_dye"), ("calla_lily", "minecraft:light_gray_dye")):
        shapeless(f"{flower_name}_dye", [flower_name], dye)
    for mushroom in ("minecraft:brown_mushroom", "minecraft:red_mushroom"):
        shapeless(f"toadstool_soup_{mushroom.split(':')[1]}", [mushroom, "toadstool", "toadstool", "minecraft:bowl"],
                  "minecraft:mushroom_stew")
    crafting("oak_leaves_from_leaf_piles", ["###", "###", "###"], {"#": "leaf_pile"}, "minecraft:oak_leaves", 1)
    crafting("log_turner", ["ss", " s", "ss"], {"s": "minecraft:stick"}, "log_turner", 1)
    crafting("scarecrow", [" p ", "sms", " s "],
             {"p": "minecraft:pumpkin", "m": "minecraft:melon", "s": "minecraft:stick"}, "scarecrow", 1)
    shapeless("cactus_paste_from_cactus", ["minecraft:cactus"], "cactus_paste")
    shapeless("cactus_paste_from_tiny_cactus", ["tiny_cactus"] * 4, "cactus_paste")
    smelt("green_dye_from_cactus_paste", "cactus_paste", "minecraft:green_dye", 0.2)


def tags():
    for reg in ("block", "item"):
        tag(f"minecraft/tags/{reg}/leaves", *LEAVES)
        tag(f"minecraft/tags/{reg}/logs", *LOGS, *QUARTERS)
        tag(f"minecraft/tags/{reg}/logs_that_burn", *LOGS, *QUARTERS)
        tag(f"minecraft/tags/{reg}/planks", *[f"{w}_planks" for w in WOOD_SET])
        tag(f"minecraft/tags/{reg}/saplings", *SAPLINGS)
        tag(f"minecraft/tags/{reg}/flowers", *[f for f in FLOWERS if f != "tiny_cactus"])
        tag(f"minecraft/tags/{reg}/wooden_slabs", *[f"{w}_slab" for w in WOOD_SET])
        tag(f"minecraft/tags/{reg}/wooden_stairs", *[f"{w}_stairs" for w in WOOD_SET])
        tag(f"minecraft/tags/{reg}/walls", "red_cobblestone_wall")
    tag("c/tags/item/dyes", "hydrangea", "buttercup", "purple_flower", "calla_lily")
    tag("c/tags/item/reeds", "cat_tail")
    tag("c/tags/item/cobblestones", "red_cobblestone")
    tag("c/tags/item/stones", "red_rock", "red_rock_bricks")
    tag("c/tags/block/stones", "red_rock", "red_rock_bricks")


def main():
    assert len(BLOCKS) == 54 and set(BLOCKS) == set(TITLES) - set(ITEMS), "block list drifted from the registry"
    for name in LEAVES:
        leaves(name)
    for name in SAPLINGS:
        sapling(name)
    for name in LOGS:
        log(name)
    for wood in QUARTER_WOODS:
        quarter(wood)
    for wood in WOOD_SET:
        planks(wood)
        slab_model(f"{wood}_slab", {"all": f"{wood}_planks"})
        block(f"{wood}_slab", "oak_slab", 2.0, 5.0, sounds=WOOD, tool="axe", fuel=150)
        block(f"{wood}_stairs", "oak_stairs", 2.0, 5.0, sounds=WOOD, tool="axe")
        stairs_model(f"{wood}_stairs", {"all": f"{wood}_planks"})
    block("red_rock", "stone", 1.5, 2.0, sounds=STONE, tool="pickaxe")
    model("red_rock", "cube_bottom_top", top="red_rock", side="red_rock", bottom="red_rock")
    blockstate("red_rock", {"": ("red_rock", {})})
    held("red_rock", "block/red_rock")
    loot("red_rock", pool(drop("red_cobblestone")))
    cube("red_cobblestone", "stone", 1.5, 2.0, STONE, tool="pickaxe")
    cube("red_rock_bricks", "stone", 1.5, 2.0, STONE, tool="pickaxe")
    block("red_rock_slab", "stone_slab", 2.0, 10.0, sounds=STONE, tool="pickaxe")
    slab_model("red_rock_slab", {"top": "red_rock", "bottom": "red_rock", "side": "red_rock"})
    block("red_cobblestone_slab", "stone_slab", 2.0, 10.0, sounds=STONE, tool="pickaxe")
    slab_model("red_cobblestone_slab", {"all": "red_cobblestone"})
    block("red_rock_brick_slab", "stone_slab", 2.0, 10.0, sounds=STONE, tool="pickaxe")
    slab_model("red_rock_brick_slab", {"all": "red_rock_bricks"})
    block("red_cobblestone_stairs", "stone_stairs", 1.5, 2.0, sounds=STONE, tool="pickaxe")
    stairs_model("red_cobblestone_stairs", {"all": "red_cobblestone"})
    block("red_rock_brick_stairs", "stone_stairs", 1.5, 2.0, sounds=STONE, tool="pickaxe")
    stairs_model("red_rock_brick_stairs", {"all": "red_rock_bricks"})
    block("red_cobblestone_wall", "cobblestone_wall", 1.5, 2.0, sounds=STONE, tool="pickaxe")
    wall_model("red_cobblestone_wall", {"all": "red_cobblestone"})
    flower("autumn_shrub", "dandelion")
    flower("hydrangea", "dandelion")
    flower("buttercup", "dandelion")
    flower("purple_flower", "dandelion")
    flower("tiny_cactus", "dandelion")
    flower("root", "dandelion")
    flower("toadstool", "dandelion")
    flower("calla_lily", "dandelion")
    for name in GRASS:
        grass(name)
    block("cat_tail", "sugar_cane", 0.0, sounds=GRASS_SOUND)
    model("cat_tail", "crop", render="minecraft:cutout", crop="cat_tail", particle="cat_tail")
    blockstate("cat_tail", {"": ("cat_tail", {})})
    held("cat_tail", "block/cat_tail")
    self_loot("cat_tail")
    block("leaf_pile", "snow", 0.0, sounds=GRASS_SOUND)
    boxes("leaf_pile", {"all": "leaf_pile"}, (0, 0, 0, 16, 0.25, 16), render="minecraft:cutout", tint=True)
    blockstate("leaf_pile", {"": ("leaf_pile", {})})
    held("leaf_pile", "block/leaf_pile")
    self_loot("leaf_pile")
    cube("cracked_sand", "sand", 1.2, 0.0, SAND, tool="pickaxe")
    cube("quicksand", "sand", 4.0, 0.0, SAND, tool="shovel")
    for name in ITEMS:
        item(name, "armor_stand" if name == "scarecrow" else "stick" if name == "log_turner" else "clay_ball", 1 if name == "log_turner" else 64)
    scarecrow_entity()
    recipes()
    tags()
    write(DATA / "horizon/creative_tab/rustybiomes_xl.json", {
        "title": f"itemGroup.{MOD}.{MOD}", "icon": f"{MOD}:scarecrow", "items": [full(n) for n in BLOCKS + ITEMS]})
    LANG[f"itemGroup.{MOD}.{MOD}"] = "RustyBiomes XL"
    for name in ITEMS:
        LANG[f"item.{MOD}.{name}"] = TITLES[name]
    part = ASSETS / "lang/biomes.part.json"
    if part.exists():
        LANG.update(json.loads(part.read_text(encoding="utf-8")))
    write(ASSETS / "lang/en_us.json", dict(sorted(LANG.items())))
    write_tags()
    missing = sorted(t for t in TEXTURES if not (ASSETS / f"textures/block/{t}.png").exists())
    missing += sorted(f"item/{t}" for t in ITEM_TEXTURES if not (ASSETS / f"textures/item/{t}.png").exists())
    print(f"blocks {len(BLOCKS)}, items {len(ITEMS)}, recipes {len(list((DATA / 'recipe').glob('*.json')))}")
    print("missing textures:", ", ".join(missing) or "none")


if __name__ == "__main__":
    main()
