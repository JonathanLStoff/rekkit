"""The multiblock farm (1.7.10 BlockFarm), the 1.4.7 planters and harvesters and the farm mushroom.
Run with `python mods/forustry/gen_farms.py`."""

import json

from PIL import Image

from gen_core_blocks import attribute
from gen_lib import (ASSETS, DATA, DISPLAY, MOD, OLD, ROOT, SIDES, art, block, blockstate, contract, cube, held, mapped, old_art, replaced,
                     unfolded, write)
from gen_machines import lying, of, slots, tank, turned
from gen_steps import CHEST, POWER, became, holds, items, merge, put, saved, sees, shows, test, use, wait

PLANTERS = {  # name: (title, renderer sheets, soil, block laid, germling, depth of the soil, gui slots)
    "planter_saplings": ("Arboretum", "arboretum", "forustry:soil_humus", "forustry:soil_humus", "minecraft:oak_sapling", 0),
    "planter_seeds": ("Farm", "farm", "minecraft:dirt", "minecraft:farmland", "minecraft:wheat_seeds", 0),
    "planter_rubber": ("Rubber Farm", "plantation", "forustry:soil_humus", "forustry:soil_humus",
                       "inrustrialcraft_2:rubber_tree_sapling", 0),
    "planter_herbaceous": ("Pumpkin Farm", "pumpkinfarm", "minecraft:dirt", "minecraft:farmland", "minecraft:pumpkin_seeds", -1),
    "planter_bog": ("Peat Bog", "peatbog", "forustry:soil_bog_earth", "forustry:soil_bog_earth", None, 0),
    "planter_mushroom": ("Mushroom Farm", "mushroomfarm", "minecraft:mycelium", "minecraft:mycelium", "minecraft:red_mushroom", 0),
    "planter_netherwarts": ("Netherwart Farm", "netherfarm", "minecraft:soul_sand", "minecraft:soul_sand", "minecraft:nether_wart", 0),
}
HARVESTERS = {  # name: (title, first sprite of its six on blocks.png)
    "harvester_sapling": ("Logger", 48), "harvester_seeds": ("Combine", 32), "harvester_rubber": ("Rubber Tree Harvester", 64),
    "harvester_herbaceous": ("Pumpkin Harvester", 80), "harvester_peat": ("Turbary", 16),
    "harvester_cacti": ("Cacti Harvester", 112), "harvester_mushroom": ("Mushroom Picker", 128),
    "harvester_reeds": ("Sugar Cane Harvester", 144), "harvester_netherwart": ("Infernal Combine", 160),
}
FARMS = {"farm_basic": "Farm Block", "farm_band": "Farm Band", "farm_gearbox": "Farm Gearbox", "farm_hatch": "Farm Hatch",
         "farm_valve": "Farm Valve", "farm_control": "Farm Control"}
TEXTURES = ["stone_bricks", "mossy_stone_bricks", "cracked_stone_bricks", "bricks", "cut_sandstone", "chiseled_sandstone",
            "nether_bricks", "chiseled_stone_bricks", "quartz_block", "chiseled_quartz_block", "quartz_pillar"]
# The bricks whose top and foot look unlike their sides: (side, top, foot).
FACES = {"cut_sandstone": ("cut_sandstone", "sandstone_top", "sandstone_top"),
         "chiseled_sandstone": ("chiseled_sandstone", "sandstone_top", "sandstone_top"),
         "quartz_block": ("quartz_block_side", "quartz_block_top", "quartz_block_bottom"),
         "chiseled_quartz_block": ("chiseled_quartz_block", "chiseled_quartz_block_top", "chiseled_quartz_block_top"),
         "quartz_pillar": ("quartz_pillar", "quartz_pillar_top", "quartz_pillar_top")}
IC2 = "inrustrialcraft_2"
SCENARIOS = {}  # contract file: scenarios


def proves(name, title, level, pairs, *steps, area=None, gate=False):
    """One scenario, filed with `name`, for [(block, index of its attribute)] of one level."""
    texts = []
    for pair in pairs:
        found, text = attribute(*pair)
        assert found == level, (title, pair, found)
        texts += [] if text in texts else [text]
    made = {**test(title, level, texts, *steps, area=area), "for": sorted({n for n, _ in pairs})}
    SCENARIOS.setdefault(name, []).append({**made, "with": [IC2]} if gate else made)


def run(command, at=(0, 0, 0)):
    return {"ctl": ["command", f"execute positioned {{x}} {{y}} {{z}} run {command}"], "at": list(at)}


def emptied(at=(0, 0, 0)):
    return run("fill ~-1 ~ ~-1 ~1 ~1 ~1 minecraft:air", at)


def placed(name):
    return [put(0, 0, 0, "minecraft:stone"), use(of(name), 0, 0, 0), wait(5),
            {"expect_blocks": [-1, 0, -1, 1, 1, 1, of(name), "==1"]}, emptied()]


def opened(x, y, z, *seen):
    return [{"interact": [x, y, z]}, wait(5), *[{"expect_slot": [300 + n, i, "==1"]} for n, i in seen], {"ctl": ["close"]}]


def recipe(name, pattern, key, result, components=None):
    used = {k: v for k, v in key.items() if any(k in row for row in pattern)}
    extra = {"components": components} if components else {}
    write(DATA / f"recipe/{name}.json", {"type": "minecraft:crafting_shaped", "pattern": pattern, "key": used,
                                        "result": {"id": of(result), "count": 1, **extra}})


def copied(source, out):
    """A whole 1.4.7 picture ("gui/farm"), kept as textures/<out>.png."""
    path = ASSETS / f"textures/{out}.png"
    if replaced(path):
        return f"gfx/forustry/{source}.png"
    path.parent.mkdir(parents=True, exist_ok=True)
    Image.open(OLD / f"{source}.png").convert("RGBA").save(path)
    mapped("copies", {"from": (OLD / f"{source}.png").relative_to(ROOT).as_posix(),
                      "out": path.relative_to(ROOT / "mods" / MOD).as_posix(), "origin": "original"})
    return f"gfx/forustry/{source}.png"


def menu(name, count):
    write(DATA / f"horizon/menu/{name}.json", {"slots": count, "data_slots": 24})


def machine(name, title, template="minecraft:stone"):
    block(name, title, 1.5, tool="pickaxe", sounds="minecraft:iron_block", template=template)
    # BlockForustry sets no harvest level: a pickaxe only mines it faster.
    path = DATA / f"horizon/block/{name}.json"
    data = json.loads(path.read_text(encoding="utf-8"))
    data["properties"]["requires_tool"] = False
    write(path, data)
    held(name, f"block/{name}")


# ---- blocks, models, menus ----

def farm_blocks():
    plain = {n: art(f"farm/{n}", f"farm_{n}_overlay") for n in
             ("plain", "band", "gears", "hatch", "valve", "control", "top", "reverse")}
    art("mfarm", "farm", kind="gui")
    for error in ("power", "space", "fertilizer", "farmland", "liquid"):
        art(f"errors/no{error.capitalize()}", f"error_{error}", kind="item")
    for habitat in ("snow", "taiga", "plains", "jungle", "desert", "nether", "ocean"):
        art(f"habitats/{habitat}", f"habitat_{habitat}", kind="item")
    xy = [[x, y] for y in (22, 40, 58) for x in (123, 141)] + [[x, y] for y in (22, 40, 58) for x in (164, 182)]
    xy += [[x, y] for x0 in (123, 164) for y in (86, 104) for x in (x0, x0 + 18)] + [[63, 95], [15, 95]]
    gui = {"size": [216, 220], "title": "Farm", "slots": xy, "gauges": [
        {"at": [15, 19], "from": [216, 18], "size": [16, 58], "grow": "up", "shows": "fluid", "full": 10000},
        {"at": [81, 95], "from": [216, 1], "size": [4, 16], "grow": "up", "shows": "fuel", "full": 1200}]}
    facts = {}
    for name, title in FARMS.items():
        band = name == "farm_band"
        block(name, title, 1.0, tool="pickaxe", item=not band, drops=of("farm_basic") if band else None,
              states={"texture": {"type": "enum", "values": TEXTURES}}, default={"texture": TEXTURES[0]})
        loot = DATA / f"loot_table/blocks/{name}.json"
        data = json.loads(loot.read_text(encoding="utf-8"))
        data["pools"][0]["entries"][0]["modifier"] = [{
            "type": "minecraft:copy_state", "block": of(name), "properties": ["texture"]}]
        write(loot, data)
        if name == "farm_basic":
            over = {s: "top" if s in ("up", "down") else "reverse" if s == "north" else "plain" for s in SIDES}
            faces = {"top": plain["top"], "bottom": plain["top"], "front": plain["reverse"], "side": plain["plain"]}
        else:
            sprite = {"farm_gearbox": "gears"}.get(name, name.split("_")[1])
            over, faces = {s: sprite for s in SIDES}, {"all": plain[sprite]}
        element = lambda textures: {"from": [0, 0, 0], "to": [16, 16, 16], "faces": {
            s: {"texture": f"#{textures(s)}", "cullface": s} for s in SIDES}}
        for texture in TEXTURES:
            side, top, foot = (f"minecraft:block/{t}" for t in FACES.get(texture, (texture,) * 3))
            write(ASSETS / f"models/block/{name}_{texture}.json", {
                "textures": {"side": side, "up": top, "down": foot, "particle": side,
                             **{v: f"{MOD}:block/farm_{v}_overlay" for v in over.values()}},
                "display": DISPLAY, "render_type": "minecraft:cutout",
                "elements": [element(lambda s: s if s in ("up", "down") else "side"), element(over.get)]})
        (ASSETS / f"models/block/{name}.json").unlink(missing_ok=True)
        if not band:
            model = lambda t: {"type": "minecraft:model", "model": f"{MOD}:block/{name}_{t}"}
            write(ASSETS / f"items/{name}.json", {"model": {
                "type": "minecraft:select", "property": "minecraft:block_state", "block_state_property": "texture",
                "cases": [{"when": t, "model": model(t)} for t in TEXTURES[1:]], "fallback": model(TEXTURES[0])}})
        blockstate(name, {f"texture={t}": (f"{name}_{t}", {}) for t in TEXTURES})
        menu(name, 22)
        facts[name] = dict(shape="full", facing="none", faces=faces, gui=gui,
                           energy={"role": "consumer", "in": ["all"]} if name == "farm_gearbox" else None)

    wood, tube = "#minecraft:wooden_slabs", of("electron_tube_tin")
    for n, base in enumerate(TEXTURES):
        recipe(f"farm_basic_{base}", ["I#I", "WCW"], {"I": "#c:ingots/copper", "#": f"minecraft:{base}", "W": wood, "C": tube},
               "farm_basic", {"minecraft:block_state": {"texture": base}} if n else None)
    # shortcut: a vanilla recipe cannot pass the basic block's texture on; the four roles give the default one.
    casing, gear = of("farm_basic"), of("gear_tin")
    for name, pattern, key in (("farm_gearbox", [" # ", "TTT"], {"T": gear}),
                               ("farm_hatch", [" # ", "TDT"], {"T": gear, "D": "#minecraft:wooden_trapdoors"}),
                               ("farm_valve", [" # ", "XTX"], {"T": gear, "X": "#c:glass_blocks"}),
                               ("farm_control", [" # ", "XTX"], {"X": of("electron_tube_gold"), "T": "minecraft:redstone"})):
        recipe(name, pattern, {"#": casing, **key}, name)
    return facts


def planters():
    a = [[19, 35], [19, 53], [37, 35], [37, 53], [71, 35], [71, 53], [89, 35], [89, 53],
         [123, 35], [123, 53], [141, 35], [141, 53]]
    b = [[34, 35], [34, 53], [52, 35], [52, 53]]
    right = [[107, 35], [107, 53], [125, 35], [125, 53]]
    gui_of = {"planter_saplings": "arboretum", "planter_seeds": "farm", "planter_rubber": "plantation",
              "planter_herbaceous": "pumpkinfarm", "planter_bog": "peatbog", "planter_mushroom": "mushroomfarm",
              "planter_netherwarts": "netherfarm"}
    facts = {}
    for name, (title, sheet, *_) in PLANTERS.items():
        machine(name, title, "minecraft:glass")
        parts = ("base", "ceiling", "terrarium", "showcase")
        refs = {p: copied(f"blocks/{sheet}_{p}", f"block/{sheet}_{p}") for p in parts}
        # RenderPlanter's boxes; a planter always stands in its WEST turn (half a turn about z), so the base is below.
        boxes = [((0, 12, 0), (16, 4, 16)), ((0, 0, 0), (16, 4, 16)), ((2, 1, 2), (12, 12, 12)), ((4, 4, 4), (8, 8, 8))]
        elements = [unfolded(at, size, (0, 0), p) for p, (at, size) in zip(parts, boxes)]
        for model, some in ((name, elements), (f"{name}_item", [turned(turned(lying(lying(e)))) for e in elements])):
            write(ASSETS / f"models/block/{model}.json", {
                "textures": {**{p: f"{MOD}:block/{sheet}_{p}" for p in parts}, "particle": f"{MOD}:block/{sheet}_base"},
                "display": DISPLAY, "render_type": "minecraft:cutout", "elements": some})
        held(name, f"block/{name}_item")
        blockstate(name, {"": (name, {"x": 180, "y": 180})})
        copied(f"gui/{gui_of[name]}", f"gui/{name}")
        places = b + right if name in ("planter_seeds", "planter_netherwarts", "planter_bog") else a
        menu(name, 12 if name == "planter_bog" else len(places))  # its waste stays in slots 8 to 11
        facts[name] = dict(shape="full", facing="none", faces={"all": refs["base"]},
                           gui={"size": [176, 166], "title": title, "slots": places, "gauges": []},
                           energy={"role": "consumer", "in": ["all"]})

    glass, casing, board = "#c:glass_blocks", of("sturdy_casing"), of("circuit_board_basic")
    pumpkins = {"X": "minecraft:pumpkin", "Z": "minecraft:melon", "#": glass}
    mushrooms = {"X": "minecraft:brown_mushroom", "Z": "minecraft:red_mushroom", "#": glass}
    ring = ["#X#", "XYX", "#Z#"]
    for kind, tubes in (("planter", {"saplings": "gold", "seeds": "bronze", "bog": "copper"}),
                        ("harvester", {"sapling": "diamond", "seeds": "iron", "peat": "tin"})):
        for plant, metal in tubes.items():
            recipe(f"{kind}_{plant}", ring, {"#": glass, "X": of(f"electron_tube_{metal}"), "Y": casing, "Z": board},
                   f"{kind}_{plant}")
        base = of("planter_saplings" if kind == "planter" else "harvester_sapling")
        wart = "planter_netherwarts" if kind == "planter" else "harvester_netherwart"
        recipe(f"{kind}_herbaceous", ["Z#X", "#Y#", "X#Z"], {**pumpkins, "Y": base}, f"{kind}_herbaceous")
        recipe(f"{kind}_mushroom", ["X#Z", "#Y#", "Z#X"], {**mushrooms, "Y": base}, f"{kind}_mushroom")
        recipe(wart, ["X#X", "#Y#", "X#X"], {"#": glass, "X": "minecraft:nether_wart", "Y": base}, wart)
    for name, crop in (("harvester_cacti", "minecraft:cactus"), ("harvester_reeds", "minecraft:sugar_cane")):
        recipe(name, ["X#X", "#Y#", "X#X"], {"#": glass, "X": crop, "Y": of("harvester_sapling")}, name)
    return facts


def harvesters():
    facts = {}
    for name, (title, first) in HARVESTERS.items():
        machine(name, title)
        # bottom, top, then the texture's "left, right, front, back": north, south, west, east, whatever it faces.
        ways = ("down", "up", "north", "south", "west", "east")
        refs = {way: old_art("blocks/blocks", first + i, f"{name}_{way}") for i, way in enumerate(ways)}
        cube(name, {way: f"{name}_{way}" for way in ways})
        blockstate(name, {"": (name, {})})
        facts[name] = dict(shape="full", facing="none", gui=None, energy={"role": "consumer", "in": ["all"]},
                           faces={"bottom": refs["down"], "top": refs["up"], "front": refs["north"],
                                  "back": refs["south"], "left": refs["west"], "right": refs["east"]})
    return facts


def mushroom():
    kinds = ["brown", "red"]
    block("mushroom", "Mushroom", 0.0, template="minecraft:brown_mushroom", sounds="minecraft:short_grass", item=False, drops=False,
          states={"kind": {"type": "enum", "values": kinds}}, default={"kind": "brown"})
    write(DATA / "loot_table/blocks/mushroom.json", {"type": "minecraft:block", "pools": [{"rolls": 1, "entries": [{
        "type": "minecraft:item", "name": f"minecraft:{k}_mushroom", "condition": {
            "type": "minecraft:block_state_property", "block": of("mushroom"), "properties": {"kind": k}}}]}
        for k in kinds]})
    for k in kinds:
        write(ASSETS / f"models/block/mushroom_{k}.json", {
            "parent": "minecraft:block/cross", "render_type": "minecraft:cutout",
            "textures": {"cross": f"minecraft:block/{k}_mushroom"}})
    blockstate("mushroom", {f"kind={k}": (f"mushroom_{k}", {}) for k in kinds})
    return {"mushroom": dict(shape="cross", facing="none", faces={}, gui=None,
                             energy=None)}


# ---- the multiblock ----

def build(gearbox=((2, 1, 1),), hatch=(1, 0, 0), valve=(0, 1, 1), control=(1, 1, 2)):
    """A 3 x 4 x 3 farm at the origin."""
    at = {**{g: "G" for g in gearbox}, hatch: "H", valve: "V", control: "C"}
    layers = [["".join(at.get((x, y, z), "P") for x in range(3)) for z in range(3)] for y in range(4)]
    names = {"P": "basic", "G": "gearbox", "H": "hatch", "V": "valve", "C": "control"}
    key = {k: of(f"farm_{v}") for k, v in names.items() if any(k in row for layer in layers for row in layer)}
    return [{"build": {"layers": layers, "key": key, "at": [0, 0, 0], "player": "last"}}, wait(40)]


def band(count):
    return {"expect_blocks": [0, 2, 0, 2, 2, 2, of("farm_band"), f"=={count}"]}


FEED = put(1, 0, -1, "minecraft:hopper[facing=south]",
           Items=items((of("fertilizer_compound"), 4), of("can_water")))  # into the hatch: slot 20 and the can slot
EAST = [3, 1, 0, 3, 1, 2, "minecraft:oak_log"]
SOUTH = [0, 1, 3, 2, 1, 3, "minecraft:oak_log"]
CORNER = [0, 1, 3, 0, 3, 3, "minecraft:oak_log"]
STAND = {(0, 0, 0): [0, 0, -2], (2, 1, 1): [5, 0, 1], (1, 0, 0): [1, 0, -2], (0, 1, 1): [-2, 0, 1], (1, 1, 2): [1, 0, 5]}


def field(*control_power, south="~ ~1 ~3 ~2 ~1 ~3", **parts):
    """A farm on brick ground with a chest under its hatch, logs to the east and south, fertilizer and water."""
    return [run("fill ~-8 ~-1 ~-8 ~10 ~-1 ~10 minecraft:stone_bricks"), put(1, -1, 0, CHEST), *build(**parts),
            *control_power, run("fill ~3 ~1 ~ ~3 ~1 ~2 minecraft:oak_log"), run(f"fill {south} minecraft:oak_log"),
            FEED, wait(60), merge(2, 1, 1, energy=10000), wait(600)]


def bricked(x, y, z, name, n):
    return shows(x, y, z, of(name), rf".*texture[^a-z]+{TEXTURES[n]}\b")


def textured(x, name, n):
    return [use(f"{of(name)}[block_state={{texture:{TEXTURES[n]}}}]", x, -1, 0), wait(5), bricked(x, 0, 0, name, n),
            {"remove": [x, 0, 0]}]


def drop_keeps(name, n):
    """Breaking it drops a farm block with the texture."""
    return [put(0, 0, 1, f"{name}[texture={TEXTURES[n]}]"), wait(5), run("setblock ~ ~ ~ minecraft:air destroy", (0, 0, 1)), wait(5),
            {"ctl": ["command", "execute positioned {x} {y} {z} run data get entity @e[type=item,limit=1,sort=nearest] Item"],
             "at": [0, 0, 1], "expect": rf"(farm_basic[\s\S]*{TEXTURES[n]}\b|{TEXTURES[n]}\b[\s\S]*farm_basic)"},
            run("kill @e[type=item,distance=..4]", (0, 0, 1))]


def farm_scenarios():
    five = [n for n in FARMS if n != "farm_band"]
    proves("farm_basic", "farm blocks are placed by their items", 1, [(n, 0) for n in five],
           *[placed(n) for n in five])
    proves("farm_basic", "farm items keep their texture when placed", 2, [(n, 1) for n in five],
           *[textured(0, n, i + 2) for i, n in enumerate(five)])
    proves("farm_band", "a formed farm has a band and needs a gearbox", 1,
           [("farm_band", 0), ("farm_band", 4), ("farm_gearbox", 0), ("farm_hatch", 0), ("farm_valve", 0), ("farm_control", 0)],
           *build(), band(9), put(2, 1, 1, "farm_basic"), wait(40), band(0), put(2, 1, 1, "farm_gearbox"), wait(40), band(9),
           put(0, 2, 0, "farm_hatch"), wait(40), band(0))
    proves("farm_band", "a band layer must be plain", 3, [("farm_band", 2), ("farm_basic", 2)],
           *build(), band(9), put(0, 2, 0, "farm_gearbox"), wait(40), band(0))
    proves("farm_band", "a band block drops a farm block", 2, [("farm_band", 1)], drop_keeps("farm_band", 6))
    kept = ["farm_basic", "farm_band", "farm_hatch", "farm_valve", "farm_control"]
    proves("farm_basic", "farm blocks keep their texture", 5,
           [(n, 3 if n == "farm_band" else 4) for n in kept],
           *[put(i, 0, 1, f"{n}[texture={TEXTURES[i + 3]}]") for i, n in enumerate(kept)], wait(5), {"reload_chunk": True}, wait(5),
           *[bricked(i, 0, 1, n, i + 3) for i, n in enumerate(kept)], run("fill ~ ~ ~1 ~4 ~ ~1 minecraft:air"),
           drop_keeps("farm_basic", 3), *build(), band(9), put(2, 1, 1, "minecraft:stone"), wait(40), band(0))
    proves("farm_gearbox", "each gearbox spends its energy on farm steps", 3, [("farm_gearbox", 2), ("farm_gearbox", 6)],
           *build(gearbox=((2, 1, 1), (0, 1, 0))), merge(2, 1, 1, energy=6000), merge(0, 1, 0, energy=6000), wait(100),
           *[sees(*at, r"energy\W+5800\b") for at in ((2, 1, 1), (0, 1, 0))])
    heat = saved({"heat": 5000, "burn": 0, "burn_total": 0, "fuel": "", "ash": 0, "tension": 0.0, "active": False,
                  "stroke": 0.0, "cooldown": False, "shutdown": False})
    proves("farm_gearbox", "a gearbox takes RF and no items", 6, [("farm_gearbox", 5)],
           put(0, 0, 0, "farm_gearbox"),
           put(1, 0, 0, "engine_biogas[facing=west]", fluids=f'[{{Fluid:"{of("fluid_biomass")}",Amount:4000}}]', state=heat),
           put(1, 1, 0, POWER), put(0, 1, 0, "minecraft:hopper", Items=items("minecraft:stick")), wait(200),
           sees(0, 0, 0, r"energy\W+[1-9]\d\d"), holds(0, 1, 0, "minecraft:stick", "==1"))
    proves("farm_gearbox", "a gearbox keeps its energy", 5, [("farm_gearbox", 4)],
           put(0, 0, 0, "farm_gearbox", energy=6000), wait(40), {"data": [0, 0, 0, "energy"], "save": "before"},
           {"reload_chunk": True}, wait(5), {"data": [0, 0, 0, "energy"], "save": "after"},
           sees(0, 0, 0, r"energy\W+[45]\d\d\d\b"), {"expect_value": "$after == $before"})
    fertilizer = (20, of("fertilizer_compound"))
    proves("farm_basic", "every part of a farm opens its GUI", 4,
           [("farm_basic", 3), ("farm_gearbox", 3), ("farm_hatch", 3), ("farm_valve", 3), ("farm_control", 3)],
           run("fill ~-3 ~-1 ~-3 ~6 ~-1 ~6 minecraft:stone_bricks"),
           *build(), put(1, 0, -1, "minecraft:hopper[facing=south]", Items=items(of("fertilizer_compound"))), wait(40),
           {"remove": [1, 0, -1]},
           *[[{"tp": spot}, opened(*at, fertilizer)] for at, spot in STAND.items()], area=[20, 20])
    proves("farm_hatch", "only the hatch takes items and only the can and valve hold water", 6,
           [("farm_hatch", 5), ("farm_basic", 5), ("farm_valve", 5), ("farm_valve", 6)],
           *build(), put(1, 0, -1, "minecraft:hopper[facing=south]",
                         Items=items("minecraft:stick", of("fertilizer_compound"), of("can_water"))),
           put(2, 1, -1, "minecraft:hopper[facing=south]", Items=items(of("fertilizer_compound"))),
           put(-1, 1, 1, "minecraft:hopper[facing=east]", Items=items(of("can_water"))), wait(80),
           holds(1, 0, -1, "minecraft:stick", "==1"), holds(1, 0, -1, of("fertilizer_compound"), "==0"),
           holds(2, 1, -1, of("fertilizer_compound"), "==1"), holds(-1, 1, 1, of("can_water"), "==1"),
           sees(1, 1, 1, tank("minecraft:water", 1000)), opened(0, 0, 0, fertilizer))
    harvest = [*field(), holds(1, -1, 0, "minecraft:oak_log"), sees(1, 1, 1, tank("minecraft:water", r"\d+"))]
    proves("farm_hatch", "a farm harvests and its hatch puts the logs in the chest below", 3,
           [("farm_hatch", 2), ("farm_valve", 2)], *harvest, area=[20, 20])
    proves("farm_hatch", "only the hatch moves products out", 6, [("farm_hatch", 6)], *harvest, area=[20, 20])
    top = (1, 3, 2)
    proves("farm_control", "redstone on top of a control block stops the farm", 3, [("farm_control", 2), ("farm_control", 6)],
           *field(put(1, 4, 2, POWER), control=top), {"expect_blocks": [*EAST, "==3"]}, {"expect_blocks": [*SOUTH, "==3"]},
           {"remove": [1, 4, 2]}, merge(2, 1, 1, energy=10000), wait(600), {"expect_blocks": [*EAST, "<=2"]}, area=[20, 20])
    proves("farm_control", "redstone beside a control block stops that side only", 6, [("farm_control", 5)],
           *field(put(1, 1, 3, POWER), south="~ ~1 ~3 ~ ~3 ~3"), {"expect_blocks": [*EAST, "<=2"]}, {"expect_blocks": [*CORNER, "==3"]}, area=[20, 20])

    copper, slab, tube = "minecraft:copper_ingot", "minecraft:oak_slab", of("electron_tube_tin")
    grid = [copper, "minecraft:mossy_stone_bricks", copper, slab, tube, slab, None, None, None]
    proves("farm_basic", "a mossy farm block is crafted with its texture", 4, [("farm_basic", 6)],
           crafted("farm_basic", grid), sees(0, 0, 0, r"mossy_stone_bricks"))
    gold = of("electron_tube_gold")
    proves("farm_control", "a control block is crafted from gold tubes", 2, [("farm_control", 1)],
           crafted("farm_control", [None, of("farm_basic"), None, gold, "minecraft:redstone", gold, None, None, None]))


def crafted(name, grid):
    return [put(0, 0, 0, CHEST), put(0, 1, 0, "minecraft:crafter[orientation=down_north]", Items=items(*grid)), wait(4),
            put(1, 1, 0, POWER), wait(12), holds(0, 0, 0, of(name), "==1")]


# ---- planters ----

def site(i):
    """Where planter `i` of a row stands, clear of its neighbours' plots."""
    return (8 + 18 * i, 0, 8)


def row(names):
    return [18 * len(names) + 2, 18]


def powered(x, y, z, name, stacks):
    return put(x, y, z, name, IsCleared="1b", energy=5000, Items=slots(stacks))


def planter_scenarios():
    names = list(PLANTERS)
    others = [n for n in names if n != "planter_rubber"]
    proves("planter_seeds", "planters are placed by their items", 1, [(n, 0) for n in names], *[placed(n) for n in names])

    def shifted(name):
        soil, germ = PLANTERS[name][2], PLANTERS[name][4]
        give = lambda item, slot: [{"give": item, "count": 1}, {"interact": [0, 0, 0], "keep": True}, wait(5),
                                   {"click_slot": 0, "shift": True}, wait(5), {"expect_slot": [slot, item, "==1"]},
                                   {"ctl": ["close"]}]
        return [{"command": "clear @p"}, emptied(), put(0, 0, 0, name), give(soil, 300),
                give(germ, 304) if germ else []]

    for group, gate in ((others, False), (["planter_rubber"], True)):
        label = " (IC2)" if gate else ""
        proves(group[0], f"planters take soil and germlings by hand{label}", 2, [(n, 1) for n in group],
               *[shifted(n) for n in group], gate=gate)

        lay, plant, dump = [], [], []
        for i, name in enumerate(group):
            _, _, soil, laid, germ, depth = PLANTERS[name]
            x, y, z = site(i)
            lay.append((powered(x, y, z, name, {0: (soil, 64)}),
                        {"expect_blocks": [x - 7, -1, z - 7, x + 7, 0, z + 7, laid, ">=1"]}))
            if germ:
                ground = f"{laid}[moisture=7]" if laid == "minecraft:farmland" else laid
                plant.append(([run(f"fill ~-7 ~ ~-7 ~7 ~ ~7 {ground}", (x, depth, z)), powered(x, y, z, name, {4: germ})],
                              holds(x, y, z, germ, "==0")))
            stacks = [put(x + 1, y, z, CHEST), powered(x, y, z, name, {8: "minecraft:dirt"})]
            checks = [holds(x + 1, y, z, "minecraft:dirt")]
            if germ:
                stacks.append(put(x, y + 1, z, "minecraft:hopper", Items=items("minecraft:stick", germ)))
                checks += [holds(x, y, z, germ, "==1"), holds(x, y + 1, z, "minecraft:stick", "==1")]
            dump.append((stacks, checks))
        for scenarios, title, level, index in ((lay, "planters lay their soil", 3, 2), (plant, "planters plant their germlings", 3, 2),
                                               (dump, "planters send disposal out and take germlings from above", 6, 5)):
            who = [n for n in group if scenarios is not plant or PLANTERS[n][4]]
            proves(group[0], title + label, level, [(n, index) for n in who],
                   [s[0] for s in scenarios], wait(600), [s[1] for s in scenarios], area=row(group), gate=gate)

    def shown(name):
        germ = PLANTERS[name][4]
        eight = name in ("planter_seeds", "planter_netherwarts", "planter_bog")
        stacks, seen = {0: PLANTERS[name][2]}, [(0, PLANTERS[name][2])]
        if germ and name != "planter_rubber":
            stacks[4] = germ
            seen.append((4, germ))
        if name == "planter_bog" or not eight:
            stacks[8] = "minecraft:dirt"
            seen.append((8, "minecraft:dirt"))
        return [emptied(), put(0, 0, 0, name, Items=slots(stacks)), opened(0, 0, 0, *seen)]

    proves("planter_seeds", "planters show their slots", 4, [(n, 3) for n in names], *[shown(n) for n in names])


# ---- harvesters ----

CROPS = {  # harvester: (what stands there, bottom first; the block taken; what it leaves; what it stores)
    "harvester_seeds": ([(-1, "minecraft:farmland[moisture=7]"), (0, "minecraft:wheat[age=7]")], 0, "minecraft:air",
                        "minecraft:wheat"),
    "harvester_sapling": ([(0, "minecraft:oak_leaves[persistent=true]")], 0, "minecraft:air", None),
    "harvester_netherwart": ([(-1, "minecraft:soul_sand"), (0, "minecraft:nether_wart[age=3]")], 0, "minecraft:air",
                             "minecraft:nether_wart"),
    "harvester_herbaceous": ([(0, "minecraft:pumpkin")], 0, "minecraft:air", "minecraft:pumpkin"),
    "harvester_mushroom": ([(0, "minecraft:red_mushroom_block")], 0, "minecraft:air", None),
    "harvester_peat": ([(0, "forustry:soil_bog_earth[maturity=3]")], 0, "minecraft:dirt", "forustry:peat"),
    "harvester_cacti": ([(-1, "minecraft:sand"), (0, "minecraft:cactus"), (1, "minecraft:cactus"), (2, "minecraft:cactus")],
                        2, "minecraft:air", "minecraft:cactus"),
    "harvester_reeds": ([(-1, "minecraft:dirt"), (0, "minecraft:sugar_cane"), (1, "minecraft:sugar_cane"),
                         (2, "minecraft:sugar_cane")], 2, "minecraft:air", "minecraft:sugar_cane"),
    "harvester_rubber": ([(0, f"{IC2}:rubber_wood[hole=wet_west]")], 0, f"{IC2}:rubber_wood[hole=dry_west]",
                         f"{IC2}:sticky_resin"),
}


def harvest(name, x=0, z=0):
    """The crop at x, z and the harvester 3 east and 2 above the block it takes: among the first 200 cells it scans."""
    blocks, top, left, product = CROPS[name]
    water = [put(x + 1, -1, z, "minecraft:water")] if name == "harvester_reeds" else []
    setup = [*water, *[put(x, y, z, b) for y, b in blocks], put(x + 3, top + 2, z, name, energy=5000)]
    after = (shows(x, top, z, f"{IC2}:rubber_wood", ".*hole\\W+dry_west") if name == "harvester_rubber"
             else became(x, top, z, left))
    return setup, [after, *([holds(x + 3, top + 2, z, product)] if product else [])]


def harvester_scenarios():
    names = list(HARVESTERS)
    proves("harvester_seeds", "harvesters are placed by their items", 1, [(n, 0) for n in names], *[placed(n) for n in names])
    for name in names:
        setup, checks = harvest(name)
        proves(name, f"{HARVESTERS[name][0]} takes its crop", 3, [(name, 2)], setup, wait(600), checks,
               gate=name == "harvester_rubber")

    accept = []
    for name in names:
        accept += [emptied(), put(0, 0, 0, name, Items=slots({0: "minecraft:dirt"})),
                   put(0, 1, 0, "minecraft:hopper", Items=items("minecraft:stick")), wait(20),
                   holds(0, 1, 0, "minecraft:stick", "==1"), sees(0, 0, 0, "minecraft:dirt")]
    proves("harvester_seeds", "harvesters accept nothing", 2, [(n, 1) for n in names], accept)

    sensitive = ("harvester_sapling", "harvester_rubber")
    sides, checks = [], []
    for i, name in enumerate(names):
        x = 2 * i
        stacks = {0: "minecraft:oak_log", 4: "minecraft:apple"} if name in sensitive else {0: "minecraft:oak_log"}
        sides += [put(x, 1, 0, name, Items=slots(stacks)), put(x, 0, 0, "minecraft:hopper")]
        checks += ([holds(x, 0, 0, "minecraft:apple"), holds(x, 0, 0, "minecraft:oak_log", "==0")] if name in sensitive
                   else [holds(x, 0, 0, "minecraft:oak_log")])
    proves("harvester_seeds", "harvesters give their stacks by side", 6, [(n, 5) for n in names], sides, wait(40), checks,
           area=[2 * len(names) + 2, 4])

    pairs = {"harvester_sapling": "planter_saplings", "harvester_seeds": "planter_seeds",
             "harvester_rubber": "planter_rubber", "harvester_herbaceous": "planter_herbaceous",
             "harvester_peat": "planter_bog", "harvester_mushroom": "planter_mushroom",
             "harvester_netherwart": "planter_netherwarts", "harvester_cacti": None, "harvester_reeds": None}
    for gate in (False, True):
        group = [n for n in names if (n == "harvester_rubber") == gate]
        setups, seen = [], []
        for i, name in enumerate(group):
            x, _, z = site(i)
            setup, found = harvest(name, x, z)
            top, planter = CROPS[name][1], pairs[name]
            product = CROPS[name][3]
            if planter:  # right under the harvester, which must not dump into it
                extra = {8: "minecraft:dirt"} if planter == "planter_saplings" else {}
                setup.append(powered(x + 3, top + 1, z, planter, extra))
                if extra:
                    setup.append(put(x + 4, top + 1, z, CHEST))
                    found.append(holds(x + 4, top + 1, z, "minecraft:dirt"))
                if product:
                    found.append(holds(x + 3, top + 1, z, product, "==0"))
            setups.append([setup, {"interact": [x + 3, top + 2, z]}])
            seen.append(found)
        who = [(n, i) for n in group for i in (3, 6)] + [(pairs[n], 6) for n in group if pairs[n]]
        proves(group[0], "harvesters work beside their planters and open no screen" + (" (IC2)" if gate else ""), 4, who,
               setups, wait(600), seen, area=row(group), gate=gate)


def keeping():
    """Every planter and harvester, one at a time on the same spot."""
    steps = {"planter": [], "harvester": []}
    for name in [*PLANTERS, *HARVESTERS]:
        planter = name in PLANTERS
        germ = PLANTERS[name][4] if planter else None
        nbt = {"IsCleared": "1b"} if planter else {"IsFinished": "1b"}
        stacks = {0: PLANTERS[name][2], 4: germ or "minecraft:dirt"} if planter else {0: "minecraft:wheat", 4: "minecraft:apple"}
        seen = [sees(0, 0, 0, rf"{next(iter(nbt))}\W+1"), *[sees(0, 0, 0, s) for s in stacks.values()]]
        steps["planter" if planter else "harvester"] += [
            emptied(), put(0, 0, 0, name, Items=slots(stacks), **nbt), wait(5), {"reload_chunk": True}, wait(5), seen]
    proves("planter_seeds", "planters keep their slots and clearing", 5, [(n, 4) for n in PLANTERS], steps["planter"])
    proves("harvester_seeds", "harvesters keep their stacks", 5, [(n, 4) for n in HARVESTERS], steps["harvester"])


def main():
    facts = {**farm_blocks(), **planters(), **harvesters(), **mushroom()}
    farm_scenarios()
    planter_scenarios()
    harvester_scenarios()
    keeping()
    for name, known in facts.items():
        contract(name, SCENARIOS.get(name, []), **known)
    assert set(SCENARIOS) <= set(facts), set(SCENARIOS) - set(facts)
    print(len(facts), "blocks,", sum(map(len, SCENARIOS.values())), "scenarios")


if __name__ == "__main__":
    main()
