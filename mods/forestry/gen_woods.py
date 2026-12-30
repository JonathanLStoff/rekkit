"""The 290 wood blocks: 29 woods x log, planks, slab, stairs, fence, each plain and fireproof. Ids, names and
attribute texts come from planning/mods/forestry.features.json. The fabricator's fireproof recipes are not here."""

import json

from PIL import Image

from gen_lib import (ASSETS, CONTENT, DATA, DISPLAY, MOD, ROOT, SIDES, art, block, blockstate, contract, held, merge, recipe, shapeless,
                     tag, write)
from gen_steps import put, test, use, wait

KINDS = ("log", "planks", "slab", "stairs", "fence")
HARDNESS = {"sequoia": 4.0, "balsa": 1.0, "greenheart": 7.5, "pine": 3.0}  # the rest 2.0; stairs always 2.0
OUTLINE = [b for b in json.loads((ROOT / "planning/mods/forestry.features.json").read_text(encoding="utf-8"))["blocks"]
           if b.get("wood") and b.get("kind") in KINDS]
GROUP = {(k, f): [b for b in OUTLINE if b["kind"] == k and b["fireproof"] == f] for k in KINDS for f in (False, True)}
WOODS = [b["wood"] for b in GROUP["log", False]]


def ident(wood, kind, fireproof):
    return f"{wood}_{kind}" + ("_fireproof" if fireproof else "")


# --- content ------------------------------------------------------------------------------------------------------

def model(name, parent, **textures):
    write(ASSETS / f"models/block/{name}.json",
          {"parent": f"minecraft:block/{parent}", "textures": {k: f"{MOD}:block/{v}" for k, v in textures.items()}})


def boxes(name, sprite, *parts):
    """A model of its own boxes: contract_check takes no vanilla slab, stairs or fence parent. No uv: the box gives it."""
    elements = []
    for part in parts:
        x1, y1, z1, x2, y2, z2 = part
        at = {"down": y1 == 0, "up": y2 == 16, "north": z1 == 0, "south": z2 == 16, "west": x1 == 0, "east": x2 == 16}
        elements.append({"from": [x1, y1, z1], "to": [x2, y2, z2],
                         "faces": {s: {"texture": "#all", **({"cullface": s} if at[s] else {})} for s in SIDES}})
    write(ASSETS / f"models/block/{name}.json", {
        "textures": {"all": f"{MOD}:block/{sprite}", "particle": f"{MOD}:block/{sprite}"}, "display": DISPLAY,
        "elements": elements})


def stair_states(name):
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
                variants[f"facing={facing},half={half},shape={shape}"] = (name + suffix, {**rot, **({"uvlock": True} if rot else {})})
    blockstate(name, variants)


def looks(name, kind, wood, planks_model):
    plank = f"planks_{wood}"
    item_model = name
    if kind == "log":
        ends = {"end": f"heart_{wood}", "side": f"bark_{wood}"}
        model(name, "cube_column", **ends)
        model(f"{name}_horizontal", "cube_column_horizontal", **ends)
        blockstate(name, {"axis=x": (f"{name}_horizontal", {"x": 90, "y": 90}), "axis=y": (name, {}),
                          "axis=z": (f"{name}_horizontal", {"x": 90})})
    elif kind == "planks":
        model(name, "cube_all", all=plank)
        blockstate(name, {"": (name, {})})
    elif kind == "slab":
        boxes(name, plank, (0, 0, 0, 16, 8, 16))
        boxes(f"{name}_top", plank, (0, 8, 0, 16, 16, 16))
        blockstate(name, {"type=bottom": (name, {}), "type=top": (f"{name}_top", {}), "type=double": (planks_model, {})})
    elif kind == "stairs":  # facing east, as vanilla's models
        base, step = (0, 0, 0, 16, 8, 16), (8, 8, 0, 16, 16, 16)
        boxes(name, plank, base, step)
        boxes(f"{name}_inner", plank, base, step, (0, 8, 8, 8, 16, 16))
        boxes(f"{name}_outer", plank, base, (8, 8, 8, 16, 16, 16))
        stair_states(name)
    else:
        boxes(f"{name}_post", plank, (6, 0, 6, 10, 16, 10))
        boxes(f"{name}_side", plank, (7, 12, 0, 9, 15, 9), (7, 6, 0, 9, 9, 9))
        boxes(f"{name}_inventory", plank, (6, 0, 0, 10, 16, 4), (6, 0, 12, 10, 16, 16), (7, 12, -2, 9, 15, 18),
              (7, 6, -2, 9, 9, 18))
        write(ASSETS / f"blockstates/{name}.json", {"multipart": [{"apply": {"model": f"{MOD}:block/{name}_post"}}] + [
            {"when": {way: "true"}, "apply": {"model": f"{MOD}:block/{name}_side", "uvlock": True, **({"y": y} if y else {})}}
            for way, y in (("north", 0), ("east", 90), ("south", 180), ("west", 270))]})
        item_model = f"{name}_inventory"
    held(name, f"block/{item_model}")


def loot_slab(name):
    full = f"{MOD}:{name}"
    write(DATA / f"loot_table/blocks/{name}.json", {"type": "minecraft:block", "pools": [{"rolls": 1, "entries": [{
        "type": "minecraft:item", "name": full, "modifier": [
            {"type": "minecraft:set_count", "count": 2,
             "condition": {"type": "minecraft:block_state_property", "block": full, "properties": {"type": "double"}}},
            {"type": "minecraft:explosion_decay"}]}]}], "random_sequence": f"{MOD}:blocks/{name}"})


def content():
    refs = {w: {s: art(f"wood/{s}.{w}", f"{s}_{w}") for s in ("planks", "bark", "heart")} for w in WOODS}
    for w in WOODS:  # some originals are 4-bit, which scripts/art.py cannot read
        for s in refs[w]:
            out = ASSETS / f"textures/block/{s}_{w}.png"
            Image.open(out).convert("RGBA").save(out)
    flammable, kept = [], []  # stairs never burned
    for entry in OUTLINE:
        name, kind, wood, fireproof = entry["id"], entry["kind"], entry["wood"], entry["fireproof"]
        assert name == ident(wood, kind, fireproof), name
        template = {"log": "oak_log", "planks": "oak_planks", "slab": "oak_slab", "stairs": "oak_stairs", "fence": "oak_fence"}[kind]
        block(name, entry["name"], 2.0 if kind == "stairs" else HARDNESS.get(wood, 2.0), tool="axe",
              sounds="minecraft:oak_planks", template=f"minecraft:{template}", drops=False if kind == "slab" else None,
              explosion_resistance=3.0)
        if kind == "slab":
            loot_slab(name)
        if fireproof:  # the oak item it copies is a fuel; a fireproof block burns for 0 ticks
            merge(DATA / f"horizon/block/{name}.json", lambda d: d.update(components={"!minecraft:cooking_fuel": {}}))
        (kept if fireproof or kind == "stairs" else flammable).append(name)
        looks(name, kind, wood, ident(wood, "planks", fireproof))
    tag(f"{MOD}/tags/block/flammable", *flammable)
    tag(f"{MOD}/tags/block/fireproof", *kept)

    ids = {kind: [b["id"] for b in OUTLINE if b["kind"] == kind] for kind in KINDS}
    for kind, names in (("logs", ids["log"]), ("planks", ids["planks"]), ("wooden_slabs", ids["slab"]),
                        ("wooden_stairs", ids["stairs"]), ("wooden_fences", ids["fence"])):
        for registry in ("block", "item"):
            tag(f"minecraft/tags/{registry}/{kind}", *names)
    for registry in ("block", "item"):
        tag(f"minecraft/tags/{registry}/logs_that_burn", *[b["id"] for b in GROUP["log", False]])
    tag(f"{MOD}/tags/item/logs", *ids["log"])
    tag(f"{MOD}/tags/item/planks", *ids["planks"])

    for wood in WOODS:
        for fireproof in (False, True):
            of = {kind: ident(wood, kind, fireproof) for kind in KINDS}
            key = {"#": f"{MOD}:{of['planks']}"}
            shapeless(of["planks"], [f"{MOD}:{of['log']}"], count=4)
            recipe(of["slab"], ["###"], key, count=6)
            recipe(of["fence"], ["#X#", "#X#"], {**key, "X": "minecraft:stick"}, count=3)
            recipe(of["stairs"], ["#  ", "## ", "###"], key, count=4)
    write(DATA / "recipe/charcoal_from_logs.json", {
        "type": "minecraft:smelting", "ingredient": f"#{MOD}:logs", "result": {"id": "minecraft:charcoal"},
        "experience": 0.15, "cookingtime": 200})
    return refs


# --- scenarios: one per attribute of a kind, each checking all 29 woods --------------------------------------------

def says(pos, command):
    return {"ctl": ["command", command], "at": list(pos), "expect": "Test passed"}


def is_(pos, state, word="if"):
    state = state if ":" in state.split("[")[0] else f"{MOD}:{state}"
    return says(pos, f"execute {word} block {{x}} {{y}} {{z}} {state}")


def grid(i, step=2, off=0):
    return (off + step * (i % 6), 0, off + step * (i // 6))


def gone(name):
    """Every block of this wood goes, wherever it landed: a click may repeat."""
    return {"ctl": ["command", f"execute positioned {{x}} {{y}} {{z}} run fill ~-3 ~ ~-3 ~3 ~3 ~3 minecraft:air replace {MOD}:{name}"],
            "at": [1, 0, 1]}


def placing(kind, names):
    if kind == "log":
        ways = (("up", (1, 1, 1), "y"), ("west", (0, 0, 1), "x"), ("north", (1, 0, 0), "z"))
        steps = [put(1, 0, 1, "minecraft:stone")]
        for i, name in enumerate(names):
            face, at, axis = ways[i % 3]
            steps += [{**use(f"{MOD}:{name}", 1, 0, 1), "face": face}, is_(at, f"{name}[axis={axis}]"), gone(name)]
        return test("a player places each on a face", 1, [], steps)
    if kind == "planks":
        steps = [[{**use(f"{MOD}:{n}", 1, -1, 1), "face": "up"}, is_((1, 0, 1), n), gone(n)] for n in names]
        return test("a player places each", 1, [], steps)
    if kind == "slab":
        steps = [put(0, 2, 1, "minecraft:stone")]
        for n in names:
            item = f"{MOD}:{n}"
            steps += [{**use(item, 1, -1, 1), "face": "up"}, is_((1, 0, 1), f"{n}[type=bottom]"),
                      {**use(item, 1, 0, 1), "face": "up"}, is_((1, 0, 1), f"{n}[type=double]"), gone(n),
                      {**use(item, 0, 2, 1), "face": "down"}, is_((0, 1, 1), f"{n}[type=top]"), gone(n)]
        return test("placed bottom, top and double", 1, [], steps)
    if kind == "stairs":
        steps = [put(0, 2, 1, "minecraft:stone")]
        for i, n in enumerate(names):
            item = f"{MOD}:{n}"
            x, z, facing = (1, 1, "south") if i % 2 else (3, 0, "east")
            steps += [{**use(item, x, -1, z), "face": "up"}, is_((x, 0, z), f"{n}[facing={facing},half=bottom]"), gone(n),
                      {**use(item, 0, 2, 1), "face": "down"}, is_((0, 1, 1), f"{n}[facing=south,half=top]"), gone(n)]
        return test("placed with facing and half", 1, [], steps)
    steps = []
    for i, n in enumerate(names):
        x, z = 4 * (i % 6), 2 * (i // 6)
        steps += [put(x + 1, 0, z, n), put(x, 0, z, names[(i + 1) % len(names)]), put(x + 2, 0, z, "minecraft:stone"),
                  is_((x + 1, 0, z), f"{n}[east=true,west=true,north=false,south=false]")]
    return test("joins fences and solid blocks", 1, [], steps, area=[26, 12])


def axe(kind, names):
    return test("is an axe's block", 2, [], [put(*grid(i), n) for i, n in enumerate(names)],
                [says(grid(i), "execute if block {x} {y} {z} #minecraft:mineable/axe") for i in range(len(names))],
                area=[14, 12])


def drops(kind, names):
    at, steps = (1, 0, 1), [{"command": "gamemode survival"},
                            {"command": "item replace entity @s weapon.mainhand with minecraft:netherite_axe"}]
    for n in names:
        for state, count in (("[type=double]", 2), ("[type=bottom]", 1)) if kind == "slab" else (("", 1),):
            # The tool that breaks it may walk close enough to pick the drop up: it is counted in the bag.
            steps += [put(*at, n + state), {"tp": [1, 0, -2]}, {"break": list(at)}, wait(5),
                      {"command": "tp @e[type=item,distance=..40] @p"}, wait(20),
                      {"expect_item": [f"{MOD}:{n}", f"=={count}"]}, {"command": f"clear @a {MOD}:{n}"}]
    return test("drops itself", 4, [], steps)


def reload(kind, names):
    state = {"log": "[axis=x]", "planks": "", "slab": "[type=top]", "stairs": "[facing=east,half=top]",
             "fence": "[east=true]"}[kind]
    seen = [is_(grid(i), n + state) for i, n in enumerate(names)]
    return test("comes back with its chunk", 5, [], [put(*grid(i), n + state) for i, n in enumerate(names)], wait(5), seen,
                {"reload_chunk": True}, wait(5), seen, area=[14, 12])


def fire(names, burns):
    """Fire kept around and on every block; an oak plank in the last cell shows that the fire was one that burns."""
    cells = [grid(i, off=1) for i in range(len(names) + 1)]
    blocks = [*names, "minecraft:oak_planks"]
    relight = [{"ctl": ["command", "execute positioned {x} {y} {z} run fill ~ ~ ~ ~12 ~1 ~10 minecraft:fire replace minecraft:air"],
                "at": [0, 0, 0]}, wait(60)]
    return test("burns" if burns else "does not burn", 3, [], {"command": "weather clear"},
                [put(*at, b) for at, b in zip(cells, blocks)], [relight] * 12,
                [is_(at, b, "unless" if burns else "if") for at, b in zip(cells, names)],
                is_(cells[-1], "minecraft:oak_planks", "unless"), area=[16, 14])


def villager():
    """58 planks of the original: the arborist's sale, 32 planks of one wood for one emerald."""
    return test("the arborist sells 32 planks for an emerald", 3, [],
                {"summon": "minecraft:villager", "at": [0, 0, 1],
                 "nbt": '{NoAI:1b,VillagerData:{profession:"forestry:arborist",level:1,type:"minecraft:plains"}}'},
                wait(10), {"give": "minecraft:emerald", "count": 1}, wait(5), {"interact_entity": "minecraft:villager"}, wait(10),
                {"click_slot": 0}, {"click_slot": 300}, wait(5), {"click_slot": 302, "shift": True}, wait(5),
                {"ctl": ["command", "execute if items entity @s container.* #forestry:planks"], "expect": r"count: 32\b"})


def scenarios(kind, fireproof):
    """By attribute: the text says which scenario proves it."""
    group = GROUP[kind, fireproof]
    names = [b["id"] for b in group]
    made = []
    for text in group[0]["attributes"]:
        level, covers = text.split(": ", 1)
        if "leaf decay" in covers:
            continue  # with the leaves
        level = int(level[1:])
        if "villager" in covers:
            if fireproof:
                continue  # one scenario for both, in larch_planks.json
            one, whose = villager(), names + [b["id"] for b in GROUP[kind, True]]
        else:
            one = (placing(kind, names) if level == 1 else axe(kind, names) if level == 2 else drops(kind, names) if level == 4
                   else reload(kind, names) if level == 5 else fire(names, covers.startswith("burns")))
            whose = names
        assert one["name"].endswith(f"({level})"), text
        made.append({**one, "name": f"{kind}{' fireproof' if fireproof else ''}: {one['name']}", "covers": [covers], "for": whose})
    return made


def contracts(refs):
    anchors = {names[0]["id"]: scenarios(*group) for group, names in GROUP.items()}
    shapes = {"slab": [0, 0, 0, 16, 8, 16], "fence": [6, 0, 6, 10, 16, 10]}
    for entry in OUTLINE:
        name, kind, sprite = entry["id"], entry["kind"], refs[entry["wood"]]
        faces = {"top": sprite["heart"], "bottom": sprite["heart"], "side": sprite["bark"]} if kind == "log" else {"all": sprite["planks"]}
        contract(name, anchors.get(name, []), id=name, java=entry["java"], shape=shapes.get(kind, "full"),
                 facing="horizontal" if kind == "stairs" else "none", faces=faces, gui=None, energy=None)


if __name__ == "__main__":
    assert len(OUTLINE) == 290 and len(WOODS) == 29, (len(OUTLINE), len(WOODS))
    contracts(content())
    print(f"{len(OUTLINE)} wood blocks")
