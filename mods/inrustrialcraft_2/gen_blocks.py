"""InrustrialCraft 2's building, explosive and ore blocks, with their data, tags, contracts, blockstates and models.
Values and sprites are the original's (BlockMetal, BlockRubLeaves, BlockScaffold, BlockLuminator, BlockIC2Door,
BlockRubWood, BlockITNT, BlockDynamite, BlockMiningPipe, IC2.java:455-520; boxes from each class's setBlockBounds or
getBoundingBox). Sprites are textures/block/block_0_NNN.png, drawn from the sheet ic2/sprites/block_0.png.
Run: cd mods/inrustrialcraft_2 && python gen_blocks.py"""

from gen_cables import CABLES, DYES
import itertools

from gen_lib import ASSETS, CONTENT, DATA, DISPLAY, MOD, SIDES, block, blockstate, contract, cube, held, merge, write

CUBE = (0, 0, 0, 16, 16, 16)
FLAT = (0, 0, 0, 16, 2, 16)
COLUMN = (6, 0, 6, 10, 16, 10)
STICK = (6, 3, 6, 10, 13, 10)
FENCE_POST = [7, 0, 7, 9, 16, 9]
ON_OFF = {"type": "boolean"}
HORIZONTAL = ("north", "south", "west", "east")
HOLES = ["none", *(f"wet_{s}" for s in HORIZONTAL), *(f"dry_{s}" for s in HORIZONTAL)]
FACING = ["up", *HORIZONTAL]
# The fence's arms: x1, z1, x2, z2 of each bar, in pixels.
ARMS = {"north": (7, 0, 9, 7), "south": (7, 9, 9, 16), "west": (0, 7, 7, 9), "east": (9, 7, 16, 9)}
# BlockLuminator.getBoxOfLuminator with no full-cover neighbour, by facing (SIDES order = meta 0-5).
LUMINATOR = {"down": (4, 13, 4, 12, 16, 12), "up": (0, 0, 0, 16, 1, 16), "north": (6, 3, 14, 10, 13, 16),
             "south": (6, 3, 0, 10, 13, 2), "west": (14, 3, 6, 16, 13, 10), "east": (0, 3, 6, 2, 13, 10)}
# BlockDynamite.a(...), by the way the stick points: "up" stands on the floor, "east" hangs on the block west of it.
DYNAMITE = {"up": (6, 0, 6, 10, 10, 10), "east": (0, 3, 6, 5, 13, 10), "west": (11, 3, 6, 16, 13, 10),
            "south": (6, 3, 0, 10, 13, 5), "north": (6, 3, 11, 10, 13, 16)}


def sprite(n):
    """A tile of the original's block sheet, as the contracts name them (the file exists in assets/decompiled)."""
    return f"ic2/sprites/block_0.png#{n}"


def tile(n):
    """The same tile as the port's texture file."""
    return f"block_0_{n:03d}"


def tag(kind, name, values):
    """Adds to a minecraft tag, which other mods also add to (replace stays false)."""
    merge(CONTENT / f"data/minecraft/tags/{kind}/{name}.json",
          lambda t: t.update(replace=False, values=sorted({*t.get("values", []), *values})))


def place(name, title, hardness, shape, faces, *, facing="none", extra=None, **kw):
    """A block's data and contract; `kw` goes to block(), `extra` is more contract facts."""
    block(name, title, hardness, **kw)
    contract(name, [], shape=shape, facing=facing, faces=faces, gui=None, **(extra or {}))


def item_of(name, model):
    """The item shows a block model of this mod."""
    write(ASSETS / f"models/item/{name}.json", {"parent": f"{MOD}:block/{model}"})
    held(name, f"item/{name}")


def sprite_item(name, texture):
    """A flat item: the layer is a texture of this mod."""
    write(ASSETS / f"models/item/{name}.json", {"parent": "minecraft:item/generated",
                                                "textures": {"layer0": f"{MOD}:{texture}"}})
    held(name, f"item/{name}")


def cross(name, texture):
    """A plant: two crossed sprites, cut out."""
    write(ASSETS / f"models/block/{name}.json", {
        "parent": "minecraft:block/cross", "textures": {"cross": f"{MOD}:block/{texture}"},
        "render_type": "minecraft:cutout", "display": DISPLAY})


def plain(name, title, hardness, sprites, *, box=CUBE, cutout=False, item=True, **kw):
    """A block with one model: `sprites` maps each face (up, down, side, all) to a tile number."""
    place(name, title, hardness, list(box), {k: sprite(v) for k, v in sprites.items()}, **kw)
    cube(name, {k: tile(v) for k, v in sprites.items()}, box=box, cutout=cutout)
    blockstate(name, {"": (name, {})})
    if item:
        item_of(name, name)


def boxes(name, properties, values, **more):
    """The outline of each state of a block, in pixels; `more` is what else goes in its file."""
    shapes = {"properties": properties, "values": {
        key: [[c / 16 for c in box] for box in found] for key, found in values.items()}}
    merge(DATA / f"horizon/block/{name}.json", lambda data: data.update(shapes=shapes, **more))


def fence_model(part, boxes):
    elements = [{"from": box[:3], "to": box[3:], "faces": {s: {"texture": "#fence", "uv": [0, 0, 16, 16]}
                                                         for s in SIDES}} for box in boxes]
    write(ASSETS / f"models/block/iron_fence/{part}.json", {
        "textures": {"fence": f"{MOD}:block/block_0_001", "particle": "#fence"}, "display": DISPLAY,
        "elements": elements})


def iron_fence():
    """Post always, and a pair of bars towards each side that is connected."""
    fence_model("post", [FENCE_POST])
    for side, (x1, z1, x2, z2) in ARMS.items():
        fence_model(side, [[x1, 6, z1, x2, 9, z2], [x1, 12, z1, x2, 15, z2]])
    parts = [{"apply": {"model": f"{MOD}:block/iron_fence/post"}}]
    parts += [{"when": {side: "true"}, "apply": {"model": f"{MOD}:block/iron_fence/{side}"}} for side in ARMS]
    write(ASSETS / "blockstates/iron_fence.json", {"multipart": parts})
    item_of("iron_fence", "iron_fence/post")


def foamed_cable():
    """Soft foam (sprite 37) until it hardens into the wall of its colour (sprites 96-111)."""
    cube("foamed_cable/soft", {"all": tile(37)})
    variants = {}
    for n, dye in enumerate(DYES):
        cube(f"foamed_cable/{dye}", {"all": tile(96 + n)})
        variants[f"hard=false,color={dye}"] = ("foamed_cable/soft", {})
        variants[f"hard=true,color={dye}"] = (f"foamed_cable/{dye}", {})
    blockstate("foamed_cable", variants)


def rubber_leaves_loot():
    """BlockRubLeaves: on harvest 1 in 35 leaves drops the sapling; shears drop the leaves."""
    write(DATA / "loot_table/blocks/rubber_leaves.json", {
        "type": "minecraft:block",
        "pools": [{"condition": {"type": "minecraft:random_chance", "chance": 1 / 35},
                   "entries": [{"type": "minecraft:item", "name": f"{MOD}:rubber_tree_sapling"}], "rolls": 1},
                  {"condition": {"type": "minecraft:match_tool", "predicate": {"items": ["minecraft:shears"]}},
                   "entries": [{"type": "minecraft:item", "name": f"{MOD}:rubber_leaves"}], "rolls": 1}],
        "random_sequence": f"{MOD}:blocks/rubber_leaves"})


def rubber_wood():
    """BlockRubWood.d: ends 47, bark 44; the hole's side is 45 when full of resin (wet), 46 when empty (dry)."""
    variants = {}
    for hole in HOLES:
        sides = {"up": tile(47), "down": tile(47), "side": tile(44)}
        if hole != "none":
            kind, face = hole.split("_")
            sides[face] = tile(45 if kind == "wet" else 46)
        cube(f"rubber_wood/{hole}", sides)
        variants[f"hole={hole}"] = (f"rubber_wood/{hole}", {})
    blockstate("rubber_wood", variants)
    item_of("rubber_wood", "rubber_wood/none")


def scaffold(name, up_down, side, reinforced):
    """BlockScaffold.a/d: up and down are cl+1, the sides cl, a reinforced side cl+2. Walkable, a full box."""
    variants = {}
    for on, value in ((False, side), (True, reinforced)):
        cube(f"{name}/{'on' if on else 'off'}", {"up": tile(up_down), "down": tile(up_down), "side": tile(value)},
             cutout=True)
        variants[f"reinforced={str(on).lower()}"] = (f"{name}/{'on' if on else 'off'}", {})
    blockstate(name, variants)
    item_of(name, f"{name}/off")


def luminator():
    """BlockLuminator: 30 is the lit one, 31 the dark one; the lit one gives light 15 in this port."""
    variants = {}
    for facing, box in LUMINATOR.items():
        for active, value in ((False, 31), (True, 30)):
            key = f"{facing}_{str(active).lower()}"
            cube(f"luminator/{key}", {"all": tile(value)}, box=box, cutout=True)
            variants[f"facing={facing},active={str(active).lower()}"] = (f"luminator/{key}", {})
    blockstate("luminator", variants)
    item_of("luminator", "luminator/up_false")


def dynamite(name, sprite_n):
    """A stick stuck to the side it is named for: BlockDynamite.a's boxes."""
    variants = {}
    for facing, box in DYNAMITE.items():
        cube(f"{name}/{facing}", {"all": tile(sprite_n)}, box=box, cutout=True)
        variants[f"facing={facing}"] = (f"{name}/{facing}", {})
    return variants


def placed_dynamite():
    blockstate("placed_dynamite", dynamite("placed_dynamite", 57))


def remote_dynamite():
    """Linked or not, the same stick (56)."""
    variants = {}
    for facing, box in DYNAMITE.items():
        cube(f"remote_dynamite/{facing}", {"all": tile(56)}, box=box, cutout=True)
        for linked in ("false", "true"):
            variants[f"facing={facing},linked={linked}"] = (f"remote_dynamite/{facing}", {})
    blockstate("remote_dynamite", variants)


def foam_wall():
    """ItemWall colours: the wall's sprite is 96 + colour."""
    variants = {}
    for n, dye in enumerate(DYES):
        cube(f"construction_foam_wall/{dye}", {"all": tile(96 + n)})
        variants[f"color={dye}"] = (f"construction_foam_wall/{dye}", {})
    blockstate("construction_foam_wall", variants)
    item_of("construction_foam_wall", "construction_foam_wall/black")


def reinforced_door():
    """The vanilla door models with the top sprite 14 and the bottom 15 (BlockIC2Door(…, 14, 15, …))."""
    for half in ("bottom", "top"):
        for hinge in ("left", "right"):
            for open_ in ("", "_open"):
                write(ASSETS / f"models/block/reinforced_door/{half}_{hinge}{open_}.json", {
                    "parent": f"minecraft:block/door_{half}_{hinge}{open_}",
                    "textures": {"top": f"{MOD}:block/block_0_014", "bottom": f"{MOD}:block/block_0_015"}})
    turn = {"east": {}, "south": {"y": 90}, "west": {"y": 180}, "north": {"y": 270}}
    variants = {}
    for facing, rot in turn.items():
        for half in ("lower", "upper"):
            for hinge in ("left", "right"):
                for open_ in ("false", "true"):
                    for powered in ("false", "true"):
                        model = f"reinforced_door/{'bottom' if half == 'lower' else 'top'}_{hinge}"
                        model += "_open" if open_ == "true" else ""
                        key = f"facing={facing},half={half},hinge={hinge},open={open_},powered={powered}"
                        variants[key] = (model, rot)
    blockstate("reinforced_door", variants)
    sprite_item("reinforced_door", "block/block_0_014")


def main():
    place("barrel", "Barrel", 1.0, list(CUBE), {"up": sprite(28), "down": sprite(28), "side": sprite(44)},
          tool="axe", sounds="minecraft:oak_planks", template="minecraft:stone", default={"tapped": "none"},
          states={"tapped": {"type": "enum", "values": ["none", *HORIZONTAL]}})
    cube("barrel", {"up": tile(28), "down": tile(28), "side": tile(44)})
    looks = {"none": ("barrel", {})}
    for side in HORIZONTAL:
        cube(f"barrel/{side}", {"up": tile(28), "down": tile(28), "side": tile(44), side: tile(29)})
        looks[side] = (f"barrel/{side}", {})
    blockstate("barrel", {f"tapped={side}": look for side, look in looks.items()})
    item_of("barrel", "barrel")
    plain("bronze_block", "Bronze Block", 4, {"all": 78}, tool="pickaxe", sounds="minecraft:iron_block")
    plain("uranium_block", "Uranium Block", 4, {"up": 79, "down": 79, "side": 95}, tool="pickaxe",
          sounds="minecraft:iron_block")
    plain("tin_block", "Tin Block", 4, {"all": 94}, tool="pickaxe", sounds="minecraft:iron_block")
    plain("construction_foam", "Construction Foam", 0.01, {"all": 37}, cutout=True, item=False, drops=False,
          resistance=10, template="minecraft:glass", sounds="minecraft:white_wool",
          states={"reinforced": ON_OFF}, default={"reinforced": False})
    blockstate("construction_foam", {"reinforced=false": ("construction_foam", {}),
                                     "reinforced=true": ("construction_foam", {})})
    place("construction_foam_wall", "Construction Foam Wall", 3, list(CUBE),
          {"all": sprite(96)}, resistance=30, tool="pickaxe", sounds="minecraft:stone",
          states={"color": {"type": "enum", "values": list(DYES)}}, default={"color": "black"},
          extra={"color_sprites": {dye: sprite(96 + n) for n, dye in enumerate(DYES)}})
    foam_wall()
    place("foamed_cable", "Foamed Cable", 0.01, list(CUBE), {"all": sprite(37)}, resistance=10,
          template="minecraft:glass", sounds="minecraft:white_wool", item=False, drops=False,
          states={"hard": ON_OFF, "color": {"type": "enum", "values": list(DYES)},
                  "cable": {"type": "enum", "values": list(CABLES)}},
          default={"hard": False, "color": "black", "cable": "insulated_copper_cable"}, extra={"hard_sprites": "96 + colour"})
    foamed_cable()
    # What a foamed cable drops is the cable in it.
    write(DATA / "loot_table/blocks/foamed_cable.json", {"type": "minecraft:block", "pools": [
        {"rolls": 1, "entries": [{"type": "minecraft:item", "name": f"{MOD}:{cable}"}], "condition": {
            "type": "minecraft:block_state_property", "block": f"{MOD}:foamed_cable",
            "properties": {"cable": cable}}} for cable in CABLES]})
    plain("industrial_tnt", "Industrial TNT", 0, {"up": 59, "down": 58, "side": 60}, sounds="minecraft:grass_block")
    plain("nuke", "Nuke", 0, {"up": 62, "down": 61, "side": 63}, sounds="minecraft:grass_block")
    stick = {"type": "enum", "values": FACING}
    place("placed_dynamite", "Dynamite", 0, list(DYNAMITE["north"]), {"all": sprite(57)}, facing="facing",
          template="minecraft:poppy", sounds="minecraft:grass_block", item=False, drops="dynamite",
          states={"facing": stick}, default={"facing": "north"})
    placed_dynamite()
    boxes("placed_dynamite", ["facing"], {side: [box] for side, box in DYNAMITE.items()})
    place("remote_dynamite", "Dynamite", 0, list(DYNAMITE["north"]), {"all": sprite(56)}, facing="facing",
          template="minecraft:poppy", sounds="minecraft:grass_block", item=False, drops="dynamite",
          states={"facing": stick, "linked": ON_OFF}, default={"facing": "north", "linked": False})
    remote_dynamite()
    boxes("remote_dynamite", ["facing"], {side: [box] for side, box in DYNAMITE.items()})
    plain("mining_pipe", "Mining Pipe", 6, {"all": 35}, box=COLUMN, resistance=10, tool="pickaxe",
          sounds="minecraft:iron_block", template="minecraft:glass",
          states={"lowest": ON_OFF}, default={"lowest": False})
    # shapes go by a state property, and the pipe has none of its own.
    boxes("mining_pipe", ["lowest"], {on: [list(COLUMN)] for on in ("false", "true")})
    plain("mining_pipe_tip", "Mining Pipe", 6, {"all": 36}, resistance=10, tool="pickaxe",
          sounds="minecraft:iron_block", template="minecraft:glass")
    plain("reinforced_glass", "Reinforced Glass", 5, {"all": 13}, cutout=True, resistance=150,
          template="minecraft:glass", sounds="minecraft:glass")
    plain("reinforced_stone", "Reinforced Stone", 80, {"all": 12}, resistance=150, tool="pickaxe",
          sounds="minecraft:stone")
    place("scaffold", "Scaffold", 0.5, list(CUBE), {"up": sprite(117), "down": sprite(117), "side": sprite(116),
                                                   "reinforced": sprite(118)},
          resistance=0.2, tool="axe", sounds="minecraft:oak_planks", template="minecraft:glass",
          states={"reinforced": ON_OFF}, default={"reinforced": False})
    scaffold("scaffold", 117, 116, 118)
    place("iron_scaffold", "Iron Scaffold", 0.8, list(CUBE), {"up": sprite(133), "down": sprite(133),
                                                             "side": sprite(132), "reinforced": sprite(134)},
          resistance=10, tool="pickaxe", sounds="minecraft:iron_block", template="minecraft:glass",
          states={"reinforced": ON_OFF}, default={"reinforced": False})
    scaffold("iron_scaffold", 133, 132, 134)
    # Who pushes against one climbs it (hooks/src/glue/scaffold.rs), so it is a little thinner than a block.
    for name in ("scaffold", "iron_scaffold"):
        boxes(name, ["reinforced"], {on: [[0.5, 0, 0.5, 15.5, 16, 15.5]] for on in ("false", "true")})
    place("iron_fence", "Iron Fence", 1.5, FENCE_POST, {"all": sprite(1)}, resistance=5, tool="pickaxe",
          sounds="minecraft:iron_block", template="minecraft:iron_bars", states={"state": {"type": "enum", "values": [str(n) for n in range(16)]}},
          default={"state": "0"})
    iron_fence()
    arms = {}
    for on in itertools.product((False, True), repeat=4):
        sides = [ARMS[side] for side, there in zip(HORIZONTAL, on) if there]
        arms[",".join(str(there).lower() for there in on)] = [
            FENCE_POST, *([x1, 6, z1, x2, 15, z2] for x1, z1, x2, z2 in sides)]
    boxes("iron_fence", list(HORIZONTAL), arms)
    place("reinforced_door", "Reinforced Door", 50, "door", {"all": sprite(15)}, extra={"upper_half": sprite(14)},
          resistance=150, tool="pickaxe", sounds="minecraft:iron_block", template="minecraft:iron_door")
    reinforced_door()
    place("luminator", "Luminator", 0.3, list(LUMINATOR["north"]), {"all": sprite(31)}, facing="facing", resistance=0.5,
          template="minecraft:glass", sounds="minecraft:glass",
          states={"facing": {"type": "enum", "values": list(SIDES)}, "active": ON_OFF},
          default={"facing": "north", "active": False},
          extra={"active_sprite": sprite(30), "light": {"active": 15, "dark": 0}})
    luminator()
    boxes("luminator", ["facing"], {side: [box] for side, box in LUMINATOR.items()},
          state_light={"property": "active", "values": {"true": 15, "false": 0}})
    plain("tin_ore", "Tin Ore", 3, {"all": 33}, resistance=5, tool="pickaxe", sounds="minecraft:stone")
    plain("uranium_ore", "Uranium Ore", 4, {"all": 34}, resistance=6, tool="pickaxe", sounds="minecraft:stone")
    tag("block", "needs_stone_tool", [f"{MOD}:tin_ore"])
    tag("block", "needs_iron_tool", [f"{MOD}:uranium_ore"])
    place("rubber_wood", "Rubber Wood", 1.0, list(CUBE), {"up": sprite(47), "down": sprite(47), "side": sprite(44),
                                                         "dry_hole": sprite(46), "wet_hole": sprite(45)},
          tool="axe", sounds="minecraft:oak_planks", template="minecraft:stone",
          states={"hole": {"type": "enum", "values": HOLES}}, default={"hole": "none"})
    rubber_wood()
    tag("block", "logs", [f"{MOD}:rubber_wood"])
    tag("item", "logs", [f"{MOD}:rubber_wood"])
    place("rubber_leaves", "Rubber Leaves", 0.2, list(CUBE), {"all": "minecraft:block/oak_leaves"},
          template="minecraft:oak_leaves", sounds="minecraft:grass_block", drops=False)
    write(ASSETS / "models/block/rubber_leaves.json", {
        "parent": "minecraft:block/leaves", "textures": {"all": "minecraft:block/oak_leaves"}})
    blockstate("rubber_leaves", {"": ("rubber_leaves", {})})
    item_of("rubber_leaves", "rubber_leaves")
    rubber_leaves_loot()
    tag("block", "leaves", [f"{MOD}:rubber_leaves"])
    tag("item", "leaves", [f"{MOD}:rubber_leaves"])
    place("rubber_tree_sapling", "Rubber Tree Sapling", 0, "cross", {},
          template="minecraft:poppy", sounds="minecraft:grass_block")
    cross("rubber_tree_sapling", tile(38))
    blockstate("rubber_tree_sapling", {"": ("rubber_tree_sapling", {})})
    sprite_item("rubber_tree_sapling", f"block/{tile(38)}")
    tag("block", "saplings", [f"{MOD}:rubber_tree_sapling"])
    tag("item", "saplings", [f"{MOD}:rubber_tree_sapling"])
    plain("rubber_sheet", "Rubber Sheet", 0.8, {"all": 40}, box=FLAT, cutout=True, resistance=2,
          template="minecraft:white_carpet", sounds="minecraft:white_wool")
    plain("resin_sheet", "Resin Sheet", 1.6, {"all": 43}, box=FLAT, cutout=True, resistance=0.5,
          template="minecraft:white_carpet", sounds="minecraft:white_wool")
    # Who steps on resin sinks in; broken, it gives its resin 4 times in 5 (BlockResin).
    merge(DATA / "horizon/block/resin_sheet.json", lambda data: data.update(collision_shapes={"default": []}))
    merge(DATA / "loot_table/blocks/resin_sheet.json", lambda table: table["pools"][0].update(
        entries=[{"type": "minecraft:item", "name": f"{MOD}:sticky_resin",
                  "condition": {"type": "minecraft:random_chance", "chance": 0.8}}]))
    # Soft foam hardens by random ticks, a dry hole fills and a sapling grows.
    for name, random in (("construction_foam", True), ("foamed_cable", {"property": "hard", "values": ["false"]}),
                         ("rubber_tree_sapling", True),
                         ("rubber_wood", {"property": "hole", "values": [f"dry_{side}" for side in ("north", "south", "west", "east")]})):
        merge(DATA / f"horizon/block/{name}.json", lambda data: data["properties"].update(random_ticks=random))


if __name__ == "__main__":
    main()
