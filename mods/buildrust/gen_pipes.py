"""Every pipe (BlockGenericPipe, ItemPipe, the pipes' getTextureIndex): in the port each kind is a
block of its own. Wires, gates and facades sit on a pipe and are drawn by the mod."""

from itertools import product

from gen_lib import (ASSETS, DATA, DISPLAY, MOD, SIDES, block, contract, held, recipe, scenario, shapeless, write)

GLASS = "minecraft:glass"
# Material: English name, first and last ingredient of its transport pipe.
MATERIALS = {
    "wood": ("Wooden", "#minecraft:planks", "#minecraft:planks"),
    "cobblestone": ("Cobblestone", "minecraft:cobblestone", "minecraft:cobblestone"),
    "stone": ("Stone", "minecraft:stone", "minecraft:stone"),
    "iron": ("Iron", "minecraft:iron_ingot", "minecraft:iron_ingot"),
    "gold": ("Golden", "minecraft:gold_ingot", "minecraft:gold_ingot"),
    "diamond": ("Diamond", "minecraft:diamond", "minecraft:diamond"),
    "obsidian": ("Obsidian", "minecraft:obsidian", "minecraft:obsidian"),
    "emerald": ("Emerald", "minecraft:emerald", "minecraft:emerald"),
    "void": ("Void", "minecraft:ink_sac", "minecraft:redstone"),
    "sandstone": ("Sandstone", "minecraft:sandstone", "minecraft:sandstone"),
}
# Sprites of blocks.png: the pipe, and for one that points somewhere the arm that way.
SPRITES = {
    "items": {"wood": (16, 31), "cobblestone": 17, "stone": 29, "iron": (19, 18), "gold": 30, "diamond": 21,
              "obsidian": 28, "emerald": (109, 110), "void": 142, "sandstone": 143},
    "liquids": {"wood": (112, 31), "cobblestone": 113, "stone": 114, "iron": (19, 115), "gold": 116,
                "emerald": (111, 110), "void": 158, "sandstone": 159},
    "power": {"wood": 118, "stone": 120, "gold": 122},
    "structure": {"cobblestone": 125},
}
# The middle of an iron pipe is not what its other arms are.
MIDDLE = {("items", "iron"): 18, ("liquids", "iron"): 115}
KIND = {"items": "Transport", "liquids": "Waterproof", "power": "Conductive", "structure": "Structure"}
NORTH_TO = {"north": {}, "east": {"y": 90}, "south": {"y": 180}, "west": {"y": 270}, "up": {"x": 270}, "down": {"x": 90}}
CENTRE = [0.25, 0.25, 0.25, 0.75, 0.75, 0.75]


def arm(side):
    box = CENTRE[:]
    axis = {"west": 0, "east": 0, "down": 1, "up": 1, "north": 2, "south": 2}[side]
    if side in ("down", "north", "west"):
        box[axis], box[axis + 3] = 0, 0.25
    else:
        box[axis], box[axis + 3] = 0.75, 1
    return box


SHAPES = {"properties": list(SIDES), "values": {
    ",".join("true" if on else "false" for on in joined): [CENTRE, *(arm(s) for s, on in zip(SIDES, joined) if on)]
    for joined in product((False, True), repeat=6)}}


def templates():
    uv = lambda a, b, c, d: [a, b, c, d]
    every = lambda uvs: {s: {"texture": "#pipe", "uv": u} for s, u in uvs.items()}
    middle, ends = uv(4, 4, 12, 12), uv(4, 0, 12, 4)
    write(ASSETS / "models/block/pipe_middle.json", {
        "textures": {"particle": "#pipe"},
        "elements": [{"from": [4, 4, 4], "to": [12, 12, 12], "faces": every({s: middle for s in SIDES})}]})
    north = {"north": middle, "up": ends, "down": uv(4, 12, 12, 16), "west": uv(0, 4, 4, 12), "east": uv(12, 4, 16, 12)}
    faces = every(north)
    faces["north"]["cullface"] = "north"
    write(ASSETS / "models/block/pipe_arm.json", {
        "textures": {"particle": "#pipe"},
        "elements": [{"from": [4, 4, 0], "to": [12, 12, 4], "faces": faces}]})
    side = uv(4, 0, 12, 16)
    write(ASSETS / "models/block/pipe_held.json", {
        "textures": {"particle": "#pipe"}, "display": DISPLAY,
        "elements": [{"from": [4, 0, 4], "to": [12, 16, 12],
                      "faces": every({s: middle if s in ("up", "down") else side for s in SIDES})}]})


def sprite_models(index):
    name = f"blocks_{index:03d}"
    for part in ("middle", "arm"):
        write(ASSETS / f"models/block/pipes/{index:03d}_{part}.json",
              {"parent": f"{MOD}:block/pipe_{part}", "textures": {"pipe": f"{MOD}:block/{name}"}})


def pipe(family, material):
    name, sprites = f"pipe_{family}_{material}", SPRITES[family][material]
    points = isinstance(sprites, tuple) or material == "wood"
    base, toward = sprites if isinstance(sprites, tuple) else (sprites, sprites)
    middle = MIDDLE.get((family, material), base)
    if name == "pipe_power_wood":
        points = False
    for index in {base, toward, middle}:
        sprite_models(index)
    model = lambda index, part, turn={}: {"model": f"{MOD}:block/pipes/{index:03d}_{part}", **turn}
    parts = [{"apply": model(middle, "middle")}]
    for i, side in enumerate(SIDES):
        turn = {**NORTH_TO[side], "uvlock": True} if NORTH_TO[side] else {}
        if material == "diamond":
            # BuildRustTransport.diamondTextures: a colour for each side.
            sprite_models(22 + i)
            parts.append({"when": {side: "true"}, "apply": model(22 + i, "arm", turn)})
        elif points:
            others = "|".join(s for s in (*SIDES, "none") if s != side)
            parts.append({"when": {side: "true", "facing": side}, "apply": model(toward, "arm", turn)})
            parts.append({"when": {side: "true", "facing": others}, "apply": model(base, "arm", turn)})
        else:
            parts.append({"when": {side: "true"}, "apply": model(base, "arm", turn)})
    write(ASSETS / f"blockstates/{name}.json", {"multipart": parts})
    write(ASSETS / f"models/item/{name}.json",
          {"parent": f"{MOD}:block/pipe_held", "textures": {"pipe": f"{MOD}:block/blocks_{middle:03d}"}})
    held(name, f"item/{name}")

    states = {side: {"type": "boolean"} for side in SIDES}
    default = {side: False for side in SIDES}
    if points:
        states["facing"] = {"type": "enum", "values": [*SIDES, "none"]}
        default["facing"] = "none"
    block(name, f"{MATERIALS[material][0]} {KIND[family]} Pipe", 0.25, sounds="minecraft:glass",
          template="minecraft:glass", states=states, default=default)
    path = DATA / f"horizon/block/{name}.json"
    import json
    write(path, {**json.loads(path.read_text(encoding="utf-8")), "shapes": SHAPES,
                 # a facade is solid: pipe_kit::shape
                 "shapes_from_block_entity": True})

    first, last = MATERIALS[material][1:]
    if family == "items":
        key = {"A": first, "B": GLASS} if first == last else {"A": first, "B": GLASS, "C": last}
        recipe(name, ["ABA" if first == last else "ABC"], key, count=8)
    else:
        extra = {"liquids": f"{MOD}:pipe_waterproof", "power": "minecraft:redstone", "structure": "minecraft:gravel"}[family]
        shapeless(name, [extra, f"{MOD}:pipe_items_{material}"])

    me = f"{MOD}:{name}"
    other = f"{MOD}:pipe_{'liquids' if family == 'items' else 'items'}_cobblestone"
    joins = [scenario("joins only its own kind", 3, "joins a pipe of its own kind and no other", [
        {"setblock": [0, 0, 0, me]}, {"setblock": [1, 0, 0, f"{MOD}:pipe_{family}_{'cobblestone' if family == 'structure' else 'gold'}"]},
        {"setblock": [-1, 0, 0, other]}, {"wait": 45},
        {"expect_block": [0, 0, 0, f"{me}.*east[^a-z]+true.*"]}, {"expect_block": [0, 0, 0, f"{me}.*west[^a-z]+false.*"]}])]
    contract(name, joins, shape=[4, 4, 4, 12, 12, 12], facing="none",
             faces={"all": f"buildrust/blocks/blocks.png#{middle}"}, gui=None)


def main():
    templates()
    for family, materials in SPRITES.items():
        for material in materials:
            pipe(family, material)


if __name__ == "__main__":
    main()
