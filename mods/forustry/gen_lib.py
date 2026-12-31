"""What Forustry's content generators share. Each generator owns its blocks and items; run them all
with `python mods/forustry/gen_all.py`."""

import atexit
import importlib
import json
import os
import shutil
from pathlib import Path

MOD = "forustry"
ROOT = Path(__file__).resolve().parents[2]
CONTENT = ROOT / "mods" / MOD / "content"
DATA, ASSETS = CONTENT / "data" / MOD, CONTENT / "assets" / MOD
NEW = ROOT / "assets/extracted/forustry/agrarian/assets/forustry/textures"  # 1.7.10-4.2.16.64, one file a sprite
OLD = ROOT / "assets/extracted/forustry/direwolf20/gfx/forustry"  # 1.4.7, sheets of 16 sprites a row
CONTRACT = ROOT / "planning" / "mods" / f"{MOD}.contract"
SIDES = ("down", "up", "north", "south", "west", "east")
# How a model that stands upright (or faces north) is turned for each value of `facing`.
STAND = {"up": {}, "down": {"x": 180}, "north": {"x": 90}, "south": {"x": 90, "y": 180},
         "east": {"x": 90, "y": 90}, "west": {"x": 90, "y": 270}}
TURN = {"north": {}, "east": {"y": 90}, "south": {"y": 180}, "west": {"y": 270}}
# minecraft:block/block's.
DISPLAY = {
    "gui": {"rotation": [30, 225, 0], "translation": [0, 0, 0], "scale": [0.625, 0.625, 0.625]},
    "ground": {"rotation": [0, 0, 0], "translation": [0, 3, 0], "scale": [0.25, 0.25, 0.25]},
    "fixed": {"rotation": [0, 0, 0], "translation": [0, 0, 0], "scale": [0.5, 0.5, 0.5]},
    "thirdperson_righthand": {"rotation": [75, 45, 0], "translation": [0, 2.5, 0], "scale": [0.375, 0.375, 0.375]},
    "firstperson_righthand": {"rotation": [0, 45, 0], "translation": [0, 0, 0], "scale": [0.4, 0.4, 0.4]},
    "firstperson_lefthand": {"rotation": [0, 225, 0], "translation": [0, 0, 0], "scale": [0.4, 0.4, 0.4]}}


def write(path, data):
    path.parent.mkdir(parents=True, exist_ok=True)
    part = path.with_name(f"{path.name}.{os.getpid()}.tmp")  # a generator run beside this one never reads half a file
    part.write_text(json.dumps(data, indent=2, ensure_ascii=False) + "\n", encoding="utf-8", newline="\n")
    os.replace(part, path)


def merge(path, change):
    """Changes a file that several generators add to."""
    data = json.loads(path.read_text(encoding="utf-8")) if path.exists() else {}
    change(data)
    write(path, data)


def named(kind, name, title):
    def change(lang):
        lang[f"{kind}.{MOD}.{name}"] = title
        lang[f"itemGroup.{MOD}.{MOD}"] = "Forustry"
        for key in sorted(lang):
            lang[key] = lang.pop(key)
    merge(ASSETS / "lang/en_us.json", change)


def in_tab(name):
    """Adds an item to the mod's creative tab."""
    def change(tab):
        tab.setdefault("title", f"itemGroup.{MOD}.{MOD}")
        tab.setdefault("icon", f"{MOD}:wrench")
        tab["items"] = sorted({*tab.get("items", []), f"{MOD}:{name}"})
    merge(DATA / f"horizon/creative_tab/{MOD}.json", change)


def block(name, title, hardness, *, resistance=None, tool=None, sounds="minecraft:stone", template="minecraft:stone",
          states=None, default=None, item=True, drops=None, **properties):
    """A block with its name, drop, tool and place in the tab. `resistance` is the 1.4.7 number of
    `setResistance`, if it is called; `tool` is pickaxe, axe or shovel and makes
    it needed for the drop when it is a pickaxe; `drops` is an item id, or False for none."""
    blast = max((resistance or 0) * 3, hardness * 5) / 5
    data = {"template": template,
            "properties": {"hardness": hardness, "explosion_resistance": blast, "sounds": sounds,
                           "requires_tool": tool == "pickaxe", **properties}, "item": item}
    if states:
        data["state_properties"] = states
        # The launcher takes strings only.
        data["default_state"] = {k: str(v).lower() if isinstance(v, bool) else str(v) for k, v in default.items()}
    write(DATA / f"horizon/block/{name}.json", data)
    named("block", name, title)
    if tool:
        tag = CONTENT / f"data/minecraft/tags/block/mineable/{tool}.json"
        merge(tag, lambda t: t.update(replace=False, values=sorted({*t.get("values", []), f"{MOD}:{name}"})))
    if drops is not False:
        entry = {"type": "minecraft:item", "name": drops or f"{MOD}:{name}"}
        write(DATA / f"loot_table/blocks/{name}.json", {
            "type": "minecraft:block",
            "pools": [{"condition": {"type": "minecraft:survives_explosion"}, "entries": [entry], "rolls": 1}],
            "random_sequence": f"{MOD}:blocks/{name}"})
    if item:
        in_tab(name)


def item(name, title, sprite, *, max_stack=64, **data):
    """A flat item; `sprite` is a file of textures/item without .png."""
    write(DATA / f"horizon/item/{name}.json",
          {"template": "minecraft:iron_ingot", "max_stack_size": max_stack, "rarity": "common", **data})
    write(ASSETS / f"models/item/{name}.json",
          {"parent": "minecraft:item/generated", "textures": {"layer0": f"{MOD}:item/{sprite}"}})
    held(name, f"item/{name}")
    named("item", name, title)
    in_tab(name)


def held(name, model):
    """What an item looks like: a model of this mod."""
    write(ASSETS / f"items/{name}.json", {"model": {"type": "minecraft:model", "model": f"{MOD}:{model}"}})


MAP = json.loads((ROOT / "mods" / MOD / "asset-map.json").read_text(encoding="utf-8"))


def replaced(out):
    """Whether `out` is no longer the original's: then neither it nor its asset-map entry may be touched."""
    rel = out.relative_to(ROOT / "mods" / MOD).as_posix()
    origins = [e.get("origin") for kind in ("copies", "slices", "generated") for e in MAP.get(kind, []) if e["out"] == rel]
    return any(o != "original" for o in origins) or (out.exists() and not origins)


def art(source, name, *, kind="block"):
    """Copies an original 1.7.10 sprite ("soil/humus" of textures/blocks, "ash" of textures/items) to
    textures/<kind>/<name>.png with its animation, notes it in asset-map.json, and gives its contract reference."""
    folder = {"block": "blocks", "item": "items"}.get(kind, kind)
    file = NEW / folder / f"{source}.png"
    out = ASSETS / f"textures/{kind}/{name}.png"
    if replaced(out):
        return f"forustry/textures/{folder}/{source}.png"
    out.parent.mkdir(parents=True, exist_ok=True)
    from PIL import Image

    Image.open(file).convert("RGBA").save(out)  # some originals are 4-bit, which our checks cannot read
    if Path(f"{file}.mcmeta").exists():
        shutil.copyfile(f"{file}.mcmeta", f"{out}.mcmeta")
    mapped("copies", {"from": file.relative_to(ROOT).as_posix(), "out": out.relative_to(ROOT / "mods" / MOD).as_posix(),
                      "origin": "original"})
    return f"forustry/textures/{folder}/{source}.png"


def old_art(sheet, index, name, *, kind="block"):
    """The same for sprite `index` of a 1.4.7 sheet ("blocks/planters" of gfx/forustry)."""
    from PIL import Image

    picture = Image.open(OLD / f"{sheet}.png").convert("RGBA")
    size = picture.width // 16
    x, y = index % 16 * size, index // 16 * size
    out = ASSETS / f"textures/{kind}/{name}.png"
    if replaced(out):
        return f"gfx/forustry/{sheet}.png#{index}"
    out.parent.mkdir(parents=True, exist_ok=True)
    picture.crop((x, y, x + size, y + size)).save(out)
    mapped("slices", {"sheet": f"gfx/forustry/{sheet}.png", "index": index, "size": size,
                      "out": out.relative_to(ROOT / "mods" / MOD).as_posix(), "origin": "original"})
    return f"gfx/forustry/{sheet}.png#{index}"


NOTED = {"copies": {}, "slices": {}}


def mapped(kind, entry):
    if not NOTED["copies"] and not NOTED["slices"]:
        atexit.register(note)
    NOTED[kind][entry["out"]] = entry


def note():
    """asset-map.json, once a run."""
    def change(data):
        for kind, new in NOTED.items():
            data[kind] = sorted([e for e in data.get(kind, []) if e["out"] not in new] + list(new.values()), key=lambda e: e["out"])
    merge(ROOT / "mods" / MOD / "asset-map.json", change)


def tag(path, *ids):
    """Adds ids to a tag: "minecraft/tags/block/logs", "c/tags/item/ores/tin"."""
    merge(CONTENT / f"data/{path}.json", lambda t: t.update(
        replace=False, values=sorted({*t.get("values", []), *(i if ":" in i else f"{MOD}:{i}" for i in ids)})))


def cube(path, sides, *, box=(0, 0, 0, 16, 16, 16), cutout=False):
    """models/block/<path>.json: a box with a sprite (a file of textures/block) for each side; `sides`
    may give `side` and `all` for the ones not named. Its part of the sprite is where it stands."""
    x1, y1, z1, x2, y2, z2 = box
    uv = {"down": [x1, 16 - z2, x2, 16 - z1], "up": [x1, z1, x2, z2],
          "north": [16 - x2, 16 - y2, 16 - x1, 16 - y1], "south": [x1, 16 - y2, x2, 16 - y1],
          "west": [z1, 16 - y2, z2, 16 - y1], "east": [16 - z2, 16 - y2, 16 - z1, 16 - y1]}
    at = {"down": y1 == 0, "up": y2 == 16, "north": z1 == 0, "south": z2 == 16, "west": x1 == 0, "east": x2 == 16}
    faces, textures = {}, {}
    for s in SIDES:
        sprite = sides.get(s) or (s not in ("up", "down") and sides.get("side")) or sides.get("all")
        if sprite:
            textures[s] = f"{MOD}:block/{sprite}"
            faces[s] = {"texture": f"#{s}", "uv": uv[s], **({"cullface": s} if at[s] else {})}
    textures["particle"] = textures.get("north") or next(iter(textures.values()))
    write(ASSETS / f"models/block/{path}.json", {
        "textures": textures, "display": DISPLAY,
        **({"render_type": "minecraft:cutout"} if cutout else {}),
        "elements": [{"from": [x1, y1, z1], "to": [x2, y2, z2], "faces": faces}]})


def unfolded(at, size, offset, texture, sheet=(64, 32)):
    """An element from `ModelRenderer.addBox`: the low corner and size in pixels, the texture offset.
    The same sides as rekkit_hooks::model_box draws."""
    (x, y, z), (w, h, d), (u, v) = at, size, offset
    low = v + d + h
    uv = {"down": (u + d, v, u + d + w, v + d), "up": (u + d + w, v + d, u + d + 2 * w, v),
          "north": (u + d + w, low, u + d, v + d), "south": (u + 2 * d + 2 * w, low, u + 2 * d + w, v + d),
          "west": (u + d, low, u, v + d), "east": (u + 2 * d + w, low, u + d + w, v + d)}
    sx, sy = 16 / sheet[0], 16 / sheet[1]
    faces = {s: {"texture": f"#{texture}", "uv": [a * sx, b * sy, c * sx, e * sy]} for s, (a, b, c, e) in uv.items()}
    return {"from": [x, y, z], "to": [x + w, y + h, z + d], "shade": False, "faces": faces}


def blockstate(name, variants):
    """`variants`: {"facing=north": ("model", {"y": 90})}, or {"": ("model", {})} for a block with one look."""
    write(ASSETS / f"blockstates/{name}.json",
          {"variants": {k: {"model": f"{MOD}:block/{m}", **turn} for k, (m, turn) in variants.items()}})


def recipe(name, pattern, key, *, count=1, result=None):
    write(DATA / f"recipe/{name}.json", {
        "type": "minecraft:crafting_shaped", "pattern": pattern, "key": key,
        "result": {"id": result if ":" in (result or name) else f"{MOD}:{result or name}", "count": count}})


def shapeless(name, ingredients, *, count=1, result=None):
    write(DATA / f"recipe/{name}.json", {
        "type": "minecraft:crafting_shapeless", "ingredients": ingredients,
        "result": {"id": f"{MOD}:{result or name}", "count": count}})


def contract(name, scenarios, **facts):
    """planning/mods/forustry.contract/<name>.json. For a block: shape, facing, faces, gui, energy;
    for an item: type="item", sprite, max_stack. Sprites are the original's, "forustry/textures/blocks/soil/humus.png".
    Scenarios written by hand are in scenarios/<group>.py."""
    write(CONTRACT / f"{name}.json", {**facts, "scenarios": [{"for": [name], **s} for s in [*scenarios, *by_hand(name)]]})


def by_hand(name):
    """The scenarios of `name` in the `SCENARIOS` of every file of scenarios/."""
    groups = sorted(path.stem for path in Path(__file__).with_name("scenarios").glob("*.py"))
    return [s for group in groups for s in importlib.import_module(f"scenarios.{group}").SCENARIOS.get(name, [])]


def scenario(name, level, covers, steps):
    return {"name": name, "level": level, "covers": covers if isinstance(covers, list) else [covers], "steps": steps}
