"""Writes Extra RustPipes' content/, asset-map.json and horizon-registry.toml:
`python mods/extra_rustpipes/gen_all.py`. The pipes' shapes are BuildRust's (mods/buildrust/gen_pipes.py)."""

import json
import shutil
from itertools import product
from pathlib import Path

from PIL import Image

MOD, TITLE = "extra_rustpipes", "Extra RustPipes"
ROOT = Path(__file__).resolve().parents[2]
HERE = ROOT / "mods" / MOD
CONTENT = HERE / "content"
DATA, ASSETS = CONTENT / "data" / MOD, CONTENT / "assets" / MOD
ARCHIVE = "buildcraft-client-DA-additionalpipes-2.1.3"
IN_ARCHIVE = "net/minecraft/src/buildcraft/additionalpipes/gui"
ART = ROOT / "assets/decompiled" / ARCHIVE / IN_ARCHIVE

SIDES = ("down", "up", "north", "south", "west", "east")
NORTH_TO = {"north": {}, "east": {"y": 90}, "south": {"y": 180}, "west": {"y": 270}, "up": {"x": 270}, "down": {"x": 90}}
CENTRE = [0.25, 0.25, 0.25, 0.75, 0.75, 0.75]
# minecraft:block/block's.
DISPLAY = {
    "gui": {"rotation": [30, 225, 0], "translation": [0, 0, 0], "scale": [0.625, 0.625, 0.625]},
    "ground": {"rotation": [0, 0, 0], "translation": [0, 3, 0], "scale": [0.25, 0.25, 0.25]},
    "fixed": {"rotation": [0, 0, 0], "translation": [0, 0, 0], "scale": [0.5, 0.5, 0.5]},
    "thirdperson_righthand": {"rotation": [75, 45, 0], "translation": [0, 2.5, 0], "scale": [0.375, 0.375, 0.375]},
    "firstperson_righthand": {"rotation": [0, 45, 0], "translation": [0, 0, 0], "scale": [0.4, 0.4, 0.4]},
    "firstperson_lefthand": {"rotation": [0, 225, 0], "translation": [0, 0, 0], "scale": [0.4, 0.4, 0.4]}}

# The 16x16 sprites: original file, texture name.
SPRITES = {"BlueItem": "blue_item", "BlueLiquid": "blue_liquid", "BluePower": "blue_power",
           "AdvInsert": "adv_insert", "AdvancedWood": "advanced_wood", "AdvancedWoodClosed": "advanced_wood_closed",
           **{f"Dist{i}": f"dist_{i}" for i in range(6)}, "RS": "rs", "RSP": "rsp", "RSL": "rsl", "RSLP": "rslp"}
GUIS = {"gui": "teleport", "DistGUI": "distributor", "advancedwoodgui": "advanced_wood"}

# name: (English name, sprite of the middle and the held item)
PIPES = {
    "pipe_liquids_redstone": ("Waterproof Redstone Pipe", "rsl"),
    "pipe_items_redstone": ("Redstone Transport Pipe", "rs"),
    "pipe_items_advanced_insertion": ("Advanced Insertion Pipe", "adv_insert"),
    "pipe_items_advanced_wood": ("Advanced Wooden Transport Pipe", "advanced_wood"),
    "pipe_items_distributor": ("Distribution Transport Pipe", "dist_0"),
    "pipe_items_teleport": ("Item Teleport Pipe", "blue_item"),
    "pipe_liquids_teleport": ("Waterproof Teleport Pipe", "blue_liquid"),
    "pipe_power_teleport": ("Power Teleport Pipe", "blue_power"),
}
POWERED = {"pipe_items_redstone": "rsp", "pipe_liquids_redstone": "rslp"}
TETHER = "teleport_tether"


def write(path, data):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(data, indent=2, ensure_ascii=False) + "\n", encoding="utf-8", newline="\n")


def text(path, body):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(body, encoding="utf-8", newline="\n")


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


def textures():
    block, gui = ASSETS / "textures/block", ASSETS / "textures/gui"
    block.mkdir(parents=True, exist_ok=True)
    gui.mkdir(parents=True, exist_ok=True)
    out = lambda folder, name: f"content/assets/{MOD}/textures/{folder}/{name}.png"
    copies = []
    for folder, table in (("block", SPRITES), ("gui", GUIS)):
        for original, name in table.items():
            shutil.copyfile(ART / f"{original}.png", HERE / out(folder, name))
            copies.append({"from": f"{IN_ARCHIVE}/{original}.png", "out": out(folder, name), "origin": "original"})
    Image.open(ART / "chunkloader.png").crop((0, 0, 16, 16)).save(block / f"{TETHER}.png")
    write(HERE / "asset-map.json", {
        "mod": MOD, "credits": "Extra RustPipes for BuildRust (the archive names no author)", "resolution": 16,
        "source_archives": [f"assets/tekkit/client/mods/{ARCHIVE}.zip"], "vanilla_ok": [],
        "slices": [{"sheet": f"{IN_ARCHIVE}/chunkloader.png", "index": 0, "size": 16, "out": out("block", TETHER),
                    "for": f"{MOD}:{TETHER}", "face": "all", "origin": "original"}],
        "copies": copies})


def templates():
    every = lambda uvs: {s: {"texture": "#pipe", "uv": u} for s, u in uvs.items()}
    middle, ends = [4, 4, 12, 12], [4, 0, 12, 4]
    write(ASSETS / "models/block/pipe_middle.json", {
        "textures": {"particle": "#pipe"},
        "elements": [{"from": [4, 4, 4], "to": [12, 12, 12], "faces": every({s: middle for s in SIDES})}]})
    faces = every({"north": middle, "up": ends, "down": [4, 12, 12, 16], "west": [0, 4, 4, 12], "east": [12, 4, 16, 12]})
    faces["north"]["cullface"] = "north"
    write(ASSETS / "models/block/pipe_arm.json", {
        "textures": {"particle": "#pipe"},
        "elements": [{"from": [4, 4, 0], "to": [12, 12, 4], "faces": faces}]})
    side = [4, 0, 12, 16]
    write(ASSETS / "models/block/pipe_held.json", {
        "textures": {"particle": "#pipe"}, "display": DISPLAY,
        "elements": [{"from": [4, 0, 4], "to": [12, 16, 12],
                      "faces": every({s: middle if s in ("up", "down") else side for s in SIDES})}]})


def part(sprite, kind):
    write(ASSETS / f"models/block/pipes/{sprite}_{kind}.json",
          {"parent": f"{MOD}:block/pipe_{kind}", "textures": {"pipe": f"{MOD}:block/{sprite}"}})
    return {"model": f"{MOD}:block/pipes/{sprite}_{kind}"}


def held(name, model):
    write(ASSETS / f"items/{name}.json", {"model": {"type": "minecraft:model", "model": f"{MOD}:{model}"}})


def block(name, hardness, resistance, sounds, template, states=None, default=None, **extra):
    data = {"template": template,
            "properties": {"hardness": hardness, "explosion_resistance": resistance, "sounds": sounds,
                           "requires_tool": False}, "item": True}
    if states:
        # The launcher takes strings only.
        data.update(state_properties=states, default_state=default, **extra)
    write(DATA / f"horizon/block/{name}.json", data)
    write(DATA / f"loot_table/blocks/{name}.json", {
        "type": "minecraft:block",
        "pools": [{"condition": {"type": "minecraft:survives_explosion"},
                   "entries": [{"type": "minecraft:item", "name": f"{MOD}:{name}"}], "rolls": 1}],
        "random_sequence": f"{MOD}:blocks/{name}"})


def pipe(name, sprite):
    states = {side: {"type": "boolean"} for side in SIDES}
    default = {side: "false" for side in SIDES}
    if name in POWERED:
        states["powered"] = {"type": "boolean"}
        default["powered"] = "false"
        parts = [{"when": {"powered": p}, "apply": part(s, "middle")}
                 for p, s in (("false", sprite), ("true", POWERED[name]))]
    else:
        parts = [{"apply": part(sprite, "middle")}]
    if name == "pipe_items_distributor":
        states["facing"] = {"type": "enum", "values": list(SIDES)}
        default["facing"] = "down"
    if name == "pipe_items_advanced_wood":
        states["facing"] = {"type": "enum", "values": [*SIDES, "none"]}
        default["facing"] = "none"

    for i, side in enumerate(SIDES):
        turn = {**NORTH_TO[side], "uvlock": True} if NORTH_TO[side] else {}
        add = lambda s, **when: parts.append({"when": {side: "true", **when}, "apply": {**part(s, "arm"), **turn}})
        if name in POWERED:
            add(sprite, powered="false")
            add(POWERED[name], powered="true")
        elif name == "pipe_items_distributor":
            add(f"dist_{i}")
        elif name == "pipe_items_advanced_wood":
            add("advanced_wood_closed", facing=side)
            add(sprite, facing="|".join(s for s in (*SIDES, "none") if s != side))
        else:
            add(sprite)

    write(ASSETS / f"blockstates/{name}.json", {"multipart": parts})
    write(ASSETS / f"models/item/{name}.json",
          {"parent": f"{MOD}:block/pipe_held", "textures": {"pipe": f"{MOD}:block/{sprite}"}})
    held(name, f"item/{name}")
    block(name, 0.25, 0.25, "minecraft:glass", "minecraft:glass", states, default, shapes=SHAPES)


def tether():
    write(ASSETS / f"models/block/{TETHER}.json",
          {"parent": "minecraft:block/cube_all", "textures": {"all": f"{MOD}:block/{TETHER}"}})
    write(ASSETS / f"blockstates/{TETHER}.json", {"variants": {"": {"model": f"{MOD}:block/{TETHER}"}}})
    held(TETHER, f"block/{TETHER}")
    block(TETHER, 0, 0, "minecraft:white_wool", "minecraft:white_wool")


def recipes():
    def put(file, kind, result, count, **body):
        needs = {"neoforge:conditions": [{"type": "neoforge:mod_loaded", "modid": "buildrust"}]}
        needs = needs if "buildrust:" in str(body) else {}
        write(DATA / f"recipe/{file}.json", {**needs, "type": f"minecraft:crafting_{kind}", **body,
                                             "result": {"id": f"{MOD}:{result}", "count": count}})

    def shaped(result, pattern, key, count=1):
        put(result, "shaped", result, count, pattern=pattern, key=key)

    glass, redstone, waterproof = "minecraft:glass", "minecraft:redstone", "buildrust:pipe_waterproof"
    shaped("pipe_items_teleport", ["dgd"], {"d": "buildrust:diamond_gear", "g": glass}, 8)
    put("pipe_items_teleport_from_power", "shapeless", "pipe_items_teleport", 1,
        ingredients=[f"{MOD}:pipe_power_teleport"])
    for result, top, bottom in (("pipe_liquids_teleport", waterproof, "pipe_items_teleport"),
                                ("pipe_power_teleport", redstone, "pipe_items_teleport"),
                                ("pipe_liquids_redstone", waterproof, "pipe_items_redstone")):
        shaped(result, ["w", "P"], {"w": top, "P": f"{MOD}:{bottom}"})
    for result, outer, item in (("pipe_items_distributor", "I", "minecraft:iron_ingot"),
                                ("pipe_items_advanced_wood", "W", "#minecraft:planks"),
                                ("pipe_items_advanced_insertion", "S", "minecraft:stone")):
        shaped(result, [" r ", f"{outer}g{outer}"], {"r": redstone, outer: item, "g": glass}, 8)
    shaped("pipe_items_redstone", ["RgR"], {"R": redstone, "g": glass}, 8)
    # mod_AdditionalPipes#modsLoaded: eight ingots around dye 4.
    shaped(TETHER, ["iii", "iLi", "iii"], {"i": "minecraft:iron_ingot", "L": "minecraft:lapis_lazuli"}, 4)


def names():
    blocks = {**{name: title for name, (title, _) in PIPES.items()}, TETHER: "Teleport Tether"}
    lang = {f"block.{MOD}.{name}": title for name, title in blocks.items()}
    lang[f"itemGroup.{MOD}.{MOD}"] = TITLE
    lang[f"key.{MOD}.lasers"] = "Turn on/off chunk loader boundries"
    lang[f"key.categories.{MOD}"] = TITLE
    write(ASSETS / "lang/en_us.json", dict(sorted(lang.items())))
    write(DATA / f"horizon/creative_tab/{MOD}.json", {
        "title": f"itemGroup.{MOD}.{MOD}", "icon": f"{MOD}:pipe_items_teleport",
        "items": sorted(f"{MOD}:{name}" for name in blocks)})


def manifest():
    description = "Teleport, distribution, filter and redstone pipes for BuildRust, and a chunk loader."
    text(CONTENT / "horizon-mod.toml", f"""# Horizon Content Mod Manifest (API 0.2)
# scripts/package_hooks.py adds [native] when it assembles the 26.4.1 package.

id = "{MOD}"
name = "{TITLE}"
version = "0.1.0"
description = "{description}"
authors = ["Rekkit Contributors"]
api = "0.2"
side = "both"
capabilities = ["registries"]

# Its pipes join BuildRust's, and most recipes take buildrust:pipe_waterproof or buildrust:diamond_gear.
[dependencies]
buildrust = "*"
""")
    text(HERE / "horizon-registry.toml", f"""# Horizon Mod Registry Page Metadata (docs/api/mod-index.md)
# Used by horizon-rust/horizon-mods CI when indexing GitHub releases.

name = "{TITLE}"
summary = "{description}"
description = \"\"\"
# {TITLE}

Based on [Additional Pipes](https://github.com/tcooc/AdditionalPipesBC) by Zeldo, DaStormBringer and tcooc.

Item, liquid and power teleport pipes, the
distribution, advanced wooden, advanced insertion and redstone pipes for BuildRust, and the Teleport Tether.
\"\"\"
authors = ["Rekkit Contributors"]
license = "MIT"
""")


def check():
    """Every model and texture this mod's JSON names exists."""
    def walk(value, key=None):
        if isinstance(value, dict):
            for k, v in value.items():
                walk(v, "textures" if key == "textures" else k)
        elif isinstance(value, list):
            for v in value:
                walk(v, key)
        elif isinstance(value, str) and value.startswith(f"{MOD}:"):
            path = value.split(":", 1)[1]
            if key in ("model", "parent"):
                assert (ASSETS / f"models/{path}.json").is_file(), f"no model {value}"
            elif key == "textures":
                assert (ASSETS / f"textures/{path}.png").is_file(), f"no texture {value}"

    for path in CONTENT.rglob("*.json"):
        walk(json.loads(path.read_text(encoding="utf-8")))


def main():
    textures()
    templates()
    for name, (_, sprite) in PIPES.items():
        pipe(name, sprite)
    tether()
    recipes()
    names()
    for menu in ("teleport", "distributor", "advanced_wood"):
        write(DATA / f"horizon/menu/{menu}.json", {"slots": 1})
    manifest()
    check()


if __name__ == "__main__":
    main()
