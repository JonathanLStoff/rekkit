"""Every block but the engines and the pipes: sprites from each block's getBlockTextureFromSide, shape
from its bounds or renderer, recipes from BuildRustFactory, BuildRustBuilders and BuildRustSilicon."""

import json
import shutil

from gen_lib import (ASSETS, DATA, DISPLAY, MOD, SIDES, STAND, TURN, block, blockstate, contract, cube, held, recipe,
                     unfolded, write)
from gen_pipes import NORTH_TO, SHAPES, sprite_models

SHEET = "buildrust/blocks/blocks.png"
FULL = (0, 0, 0, 16, 16, 16)
WAYS = {"type": "enum", "values": sorted(TURN)}
ALL_WAYS = {"type": "enum", "values": sorted(SIDES)}
# Stands in for BlockContainer.onBlockPlacedBy: this template turns its north side to the player.
TURNS = "minecraft:white_glazed_terracotta"
ON_OFF = {"type": "boolean"}

IRON, GOLD, REDSTONE = "minecraft:iron_ingot", "minecraft:gold_ingot", "minecraft:redstone"
INK, YELLOW, LAPIS, GREEN = "minecraft:ink_sac", "minecraft:yellow_dye", "minecraft:lapis_lazuli", "minecraft:green_dye"
CHEST, TABLE, TORCH, GLASS = "minecraft:chest", "minecraft:crafting_table", "minecraft:redstone_torch", "minecraft:glass"
OBSIDIAN, DIAMOND = "minecraft:obsidian", "minecraft:diamond"
own = lambda name: f"{MOD}:{name}"
sprite = lambda n: f"blocks_{n:03d}"


def grid(columns, rows, x, y):
    return [[x + c * 18, y + r * 18] for r in range(rows) for c in range(columns)]


def gui(title, size, slots):
    return {"size": size, "title": title, "slots": slots}


def extend(name, **more):
    """What gen_lib.block has no argument for: shapes."""
    path = DATA / f"horizon/block/{name}.json"
    write(path, {**json.loads(path.read_text(encoding="utf-8")), **more})


def ticks(name):
    """Random ticks."""
    path = DATA / f"horizon/block/{name}.json"
    data = json.loads(path.read_text(encoding="utf-8"))
    data["properties"]["random_ticks"] = True
    write(path, data)


def box_shape(name, *boxes, collides=True):
    boxes = [[v / 16 for v in b] for b in boxes]
    extend(name, shapes={"default": boxes}, **({} if collides else {"collision_shapes": {"default": []}}))


def machine(name, title, hardness, faces, *, turns=False, box=FULL, screen=None, energy=None, seen=None, **data):
    """A box with a sprite number for each side. `turns`: its front (north) faces who places it."""
    sides = {side: sprite(n) for side, n in faces.items()}
    cube(name, sides, box=box, cutout=data.pop("cutout", False))
    held(name, f"block/{name}")
    if turns:
        blockstate(name, {f"facing={way}": (name, turn) for way, turn in TURN.items()})
        data.setdefault("template", TURNS)
    else:
        blockstate(name, {"": (name, {})})
    block(name, title, hardness, **data)
    if box != FULL:
        box_shape(name, box)
    contract(name, [], shape="full" if box == FULL else list(box), facing="horizontal" if turns else "none",
             faces=seen or {side: f"{SHEET}#{n}" for side, n in faces.items()}, gui=screen,
             **({"energy": {"role": energy}} if energy else {}))


def factory():
    machine("quarry", "Quarry", 1.5, {"north": 39, "up": 40, "side": 41, "down": 41}, turns=True, resistance=10,
            tool="pickaxe", energy="consumer", seen={"front": f"{SHEET}#39", "top": f"{SHEET}#40", "all": f"{SHEET}#41"})
    recipe("quarry", ["ipi", "gig", "dDd"], {
        "i": own("iron_gear"), "p": REDSTONE, "g": own("gold_gear"), "d": own("diamond_gear"), "D": "minecraft:diamond_pickaxe"})

    # The top and the front: a mining well is ground (agi.c), so any tool will do.
    machine("mining_well", "Mining Well", 1.5, {"north": 35, "up": 36, "down": 38, "south": 38, "side": 37}, turns=True,
            resistance=10, tool="shovel", energy="consumer",
            seen={"front": f"{SHEET}#35", "top": f"{SHEET}#36", "bottom": f"{SHEET}#38", "back": f"{SHEET}#38", "side": f"{SHEET}#37"})
    recipe("mining_well", ["ipi", "igi", "iPi"], {"i": IRON, "p": REDSTONE, "g": own("iron_gear"), "P": "minecraft:iron_pickaxe"})

    machine("mining_pipe", "Mining Pipe", 0, {"all": 32}, box=(4, 0, 4, 12, 16, 12), drops=False,
            template="minecraft:glass", sounds="minecraft:glass")

    machine("auto_workbench", "Autocrafting Table", 1, {"up": 43, "down": 43, "side": 44}, tool="axe",
            sounds="minecraft:oak_planks", screen=gui("Autocrafting Table", [176, 166], [*grid(3, 3, 30, 17), [124, 35]]))
    recipe("auto_workbench", [" g ", "gwg", " g "], {"g": own("wooden_gear"), "w": TABLE})

    machine("pump", "Pump", 5, {"up": 101, "down": 100, "side": 99}, tool="pickaxe", energy="consumer")
    recipe("pump", ["T", "W"], {"T": own("tank"), "W": own("mining_well")})

    # BlockTank.getBlockTexture: another side sprite when it stands on a tank.
    walls = (2, 0, 2, 14, 16, 14)
    for name, side in (("tank", 96), ("tank_joined", 97)):
        cube(name, {"up": sprite(98), "down": sprite(98), "side": sprite(side)}, box=walls, cutout=True)
    held("tank", "block/tank")
    blockstate("tank", {"joined=false": ("tank", {}), "joined=true": ("tank_joined", {})})
    block("tank", "Tank", 0.5, template="minecraft:glass", sounds="minecraft:glass",
          states={"joined": ON_OFF}, default={"joined": False})
    box_shape("tank", walls)
    contract("tank", [], shape=list(walls), facing="none", gui=None,
             faces={"top": f"{SHEET}#98", "bottom": f"{SHEET}#98", "side": f"{SHEET}#96"})
    recipe("tank", ["ggg", "g g", "ggg"], {"g": GLASS})
    frame()
    refinery()
    hopper()


def frame():
    """Drawn and shaped as a pipe is (legacyPipeModel); `decaying` is meta 1."""
    sprite_models(34)
    part = lambda name, turn={}: {"model": f"{MOD}:block/pipes/034_{name}", **turn}
    write(ASSETS / "blockstates/frame.json", {"multipart": [{"apply": part("middle")}, *(
        {"when": {side: "true"}, "apply": part("arm", {**NORTH_TO[side], "uvlock": True} if NORTH_TO[side] else {})}
        for side in SIDES)]})
    write(ASSETS / "models/item/frame.json", {"parent": f"{MOD}:block/pipe_held", "textures": {"pipe": f"{MOD}:block/blocks_034"}})
    held("frame", "item/frame")
    block("frame", "Frame", 0.5, template="minecraft:glass", sounds="minecraft:stone", drops=False,
          states={**{side: ON_OFF for side in SIDES}, "decaying": ON_OFF},
          default={**{side: False for side in SIDES}, "decaying": False})
    extend("frame", shapes=SHAPES)
    ticks("frame")
    contract("frame", [], shape=[4, 4, 4, 12, 12, 12], facing="none", faces={"all": f"{SHEET}#34"}, gui=None)


def refinery():
    """RenderRefinery: three tanks. The mod draws the two magnets, which move along the front one."""
    tank = lambda x, z: unfolded((x, 0, z), (8, 16, 8), (0, 0), "refinery")
    magnet = lambda z: unfolded((8, 0, z), (8, 4, 4), (32, 0), "refinery")
    for name, more in (("refinery", []), ("refinery_item", [magnet(0), magnet(12)])):
        write(ASSETS / f"models/block/{name}.json", {
            "textures": {"refinery": f"{MOD}:block/refinery", "particle": "#refinery"}, "display": DISPLAY,
            "elements": [tank(0, 0), tank(0, 8), tank(8, 4), *more]})
    held("refinery", "block/refinery_item")
    # Drawn facing east (meta 5).
    from_east = {"east": {}, "south": {"y": 90}, "west": {"y": 180}, "north": {"y": 270}}
    blockstate("refinery", {f"facing={way}": ("refinery", turn) for way, turn in from_east.items()})
    block("refinery", "Refinery", 0.5, template=TURNS, tool="pickaxe")
    contract("refinery", [], shape="full", facing="horizontal", faces={"all": "buildrust/blocks/refinery.png"},
             gui=gui("Refinery", [175, 207], []), energy={"role": "consumer"})
    recipe("refinery", ["RTR", "TGT"], {"T": own("tank"), "G": own("diamond_gear"), "R": TORCH})


def hopper():
    """RenderHopper: the bin, the spout, and between them a funnel that the mod draws; the item's is in steps."""
    bin_, spout = unfolded((0, 9, 0), (16, 7, 16), (0, 0), "hopper"), unfolded((5, 0, 5), (6, 3, 6), (0, 23), "hopper")
    steps = []
    for y in range(3, 10):
        inset = round(4 - (y - 3) * 4 / 7, 2)
        steps.append({"from": [inset, y, inset], "to": [16 - inset, y + 1, 16 - inset], "shade": False, "faces": {
            side: {"texture": "#middle", "uv": [8, 8, 12, 11.5]} for side in SIDES}})
    for name, more in (("hopper", []), ("hopper_item", steps)):
        write(ASSETS / f"models/block/{name}.json", {
            "textures": {"hopper": f"{MOD}:block/hopper", "middle": f"{MOD}:block/hopper_middle", "particle": "#hopper"},
            "display": DISPLAY, "elements": [bin_, spout, *more]})
    held("hopper", "block/hopper_item")
    blockstate("hopper", {"": ("hopper", {})})
    block("hopper", "Hopper", 5, template="minecraft:glass", tool="pickaxe")
    contract("hopper", [], shape="full", facing="none", faces={"all": "buildrust/blocks/hopper.png"},
             gui=gui("Hopper", [176, 153], [[62, 18], [80, 18], [98, 18], [80, 36]]))
    recipe("hopper", ["ICI", "IGI", " I "], {"I": IRON, "C": CHEST, "G": own("stone_gear")})


def marker(name, title, side, top, dye, lit=None):
    """RenderingMarkers: two crossed sheets (cut to what the sprite fills) and a cap, standing out from the side it was put on."""
    def model(file, sheet):
        thin = lambda a, b, ways: {"from": a, "to": b, "shade": False, "faces": {w: {"texture": "#side", "uv": [6, 6, 10, 16]} for w in ways}}
        write(ASSETS / f"models/block/{file}.json", {
            "ambientocclusion": False,
            "textures": {"side": f"{MOD}:block/{sprite(sheet)}", "top": f"{MOD}:block/{sprite(top)}", "particle": "#side"},
            "elements": [thin([7, 0, 6], [9, 10, 10], ("west", "east")), thin([6, 0, 7], [10, 10, 9], ("north", "south")),
                         {"from": [7, 0, 7], "to": [9, 9, 9], "shade": False, "faces": {"up": {"texture": "#top", "uv": [7, 6, 8, 7]}}}]})
    model(name, side)
    states, default = {"facing": ALL_WAYS}, {"facing": "up"}
    looks = {f"facing={way}": (name, turn) for way, turn in STAND.items()}
    if lit:
        # BlockPathMarker.getBlockTexture: while it looks for the next one.
        model(f"{name}_linking", lit)
        states["linking"], default["linking"] = ON_OFF, False
        looks = {f"facing={way},linking={str(on).lower()}": (f"{name}_linking" if on else name, turn)
                 for way, turn in STAND.items() for on in (False, True)}
    blockstate(name, looks)
    write(ASSETS / f"models/item/{name}.json", {"parent": "minecraft:item/generated", "textures": {"layer0": f"{MOD}:block/{sprite(side)}"}})
    held(name, f"item/{name}")
    block(name, title, 0, template="minecraft:glass", sounds="minecraft:oak_planks", light=7, states=states, default=default)
    # BlockMarker.getSelectedBoundingBox: 0.3 wide, 0.65 long.
    low, high, far = 0.35, 0.65, 0.65
    boxes = {"up": [low, 0, low, high, far, high], "down": [low, 1 - far, low, high, 1, high],
             "east": [0, low, low, far, high, high], "west": [1 - far, low, low, 1, high, high],
             "south": [low, low, 0, high, high, far], "north": [low, low, 1 - far, high, high, 1]}
    extend(name, shapes={"properties": ["facing"], "values": {way: [b] for way, b in boxes.items()}},
           collision_shapes={"default": []})
    contract(name, [], shape=[6, 0, 6, 10, 10, 10], facing="none", faces={"side": f"{SHEET}#{side}"}, gui=None)
    recipe(name, ["l", "r"], {"l": dye, "r": TORCH})


def builders():
    marker("marker", "Land Mark", 57, 57, LAPIS)
    marker("path_marker", "Path Marker", 58, 59, GREEN, lit=59)

    # BlockFiller.getBlockTexture: the sides show the pattern it is set to, the top whether it works.
    patterns = {"none": 66, "fill": 67, "clear": 68, "flatten": 69, "walls": 70, "pyramid": 71, "stairs": 72}
    looks = {}
    for pattern, side in patterns.items():
        for on in (False, True):
            top = sprite(64 if on else 65)
            name = f"filler_{pattern}{'_on' if on else ''}"
            cube(name, {"up": top, "down": top, "side": sprite(side)})
            looks[f"active={str(on).lower()},pattern={pattern}"] = (name, {})
    held("filler", "block/filler_none_on")
    blockstate("filler", looks)
    block("filler", "Filler", 0.5, tool="pickaxe", states={"pattern": {"type": "enum", "values": list(patterns)}, "active": ON_OFF},
          default={"pattern": "none", "active": False})
    contract("filler", [], shape="full", facing="none", faces={"top": f"{SHEET}#65", "bottom": f"{SHEET}#65", "side": f"{SHEET}#66"},
             gui=gui("Filler", [175, 240], [*grid(3, 3, 31, 16), *grid(9, 3, 8, 85)]), energy={"role": "consumer"})
    pens = lambda gear, bottom: {"b": INK, "t": own("marker"), "y": YELLOW, "c": TABLE, "g": own(gear), "C": bottom}
    recipe("filler", ["btb", "ycy", "gCg"], pens("gold_gear", CHEST))

    machine("builder", "Builder", 0.7, {"north": 55, "up": 54, "down": 53, "side": 53}, turns=True, tool="pickaxe",
            energy="consumer", seen={"front": f"{SHEET}#55", "top": f"{SHEET}#54", "all": f"{SHEET}#53"},
            screen=gui("Builder", [176, 225], [[80, 27], *grid(9, 3, 8, 72)]))
    recipe("builder", ["btb", "ycy", "gCg"], pens("diamond_gear", CHEST))

    machine("architect_table", "Architect Table", 0.5, {"north": 52, "up": 51, "down": 48, "side": 48}, turns=True,
            tool="pickaxe", seen={"front": f"{SHEET}#52", "top": f"{SHEET}#51", "all": f"{SHEET}#48"},
            screen=gui("Architect Table", [175, 225], [[55, 35], [114, 35]]))
    recipe("architect_table", ["btb", "ycy", "gCg"], pens("diamond_gear", own("template")))

    machine("blueprint_library", "Blueprint Library", 0.7, {"up": 53, "down": 53, "side": 56}, tool="axe", sounds="minecraft:oak_planks",
            screen=gui("Blueprint Library", [176, 225], [[153, 61], [109, 61], [109, 79], [153, 79]]))
    recipe("blueprint_library", ["bbb", "bBb", "bbb"], {"b": own("blueprint"), "B": "minecraft:bookshelf"})


def silicon():
    # BlockLaser: its front is the side it was put against, turned away; any of the six.
    cube("laser", {"up": sprite(46), "down": sprite(47), "side": sprite(45)})
    held("laser", "block/laser")
    for n in range(1, 5):  # The beam is drawn from the block atlas.
        shutil.copyfile(ASSETS / f"textures/entity/laser_{n}.png", ASSETS / f"textures/block/laser_{n}.png")
    blockstate("laser", {f"facing={way}": ("laser", turn) for way, turn in STAND.items()})
    block("laser", "Laser", 0.5, tool="pickaxe", states={"facing": ALL_WAYS}, default={"facing": "up"})
    contract("laser", [], shape="full", facing="all", energy={"role": "consumer"}, gui=None,
             faces={"top": f"{SHEET}#46", "bottom": f"{SHEET}#47", "side": f"{SHEET}#45"})
    recipe("laser", ["ORR", "DDR", "ORR"], {"O": OBSIDIAN, "R": REDSTONE, "D": DIAMOND})

    low = (0, 0, 0, 16, 9, 16)
    machine("assembly_table", "Assembly Table", 0.5, {"up": 108, "down": 47, "side": 107}, box=low, tool="pickaxe",
            energy="consumer", template="minecraft:glass", screen=gui("Assembly Table", [175, 207], grid(3, 4, 8, 36)))
    recipe("assembly_table", ["ORO", "ODO", "OGO"], {"O": OBSIDIAN, "R": REDSTONE, "D": DIAMOND, "G": own("diamond_gear")})
    machine("advanced_crafting_table", "Assembly Workbench", 0.5, {"up": 63, "down": 47, "side": 62}, box=low, tool="pickaxe",
            energy="consumer", template="minecraft:glass", screen=gui("Assembly Workbench", [175, 240], grid(9, 3, 8, 85)))
    recipe("advanced_crafting_table", ["OWO", "OCO", "ORO"], {"O": OBSIDIAN, "W": TABLE, "C": CHEST, "R": own("redstone_chipset")})


def spring():
    """BlockSpring: bedrock to look at (terrain.png 17), and as hard."""
    held("eternal_spring", "block/eternal_spring")
    write(ASSETS / "models/block/eternal_spring.json", {"parent": "minecraft:block/cube_all", "textures": {"all": "minecraft:block/bedrock"}})
    blockstate("eternal_spring", {"": ("eternal_spring", {})})
    block("eternal_spring", "Eternal Spring", -1, resistance=6_000_000, drops=False)
    ticks("eternal_spring")
    contract("eternal_spring", [], shape="full", facing="none", faces={"all": "minecraft:block/bedrock"}, gui=None)


def main():
    factory()
    builders()
    silicon()
    spring()


if __name__ == "__main__":
    main()
