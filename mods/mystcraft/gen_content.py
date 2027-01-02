import importlib
import importlib.util
import itertools
import json
import pathlib

import gen_loot as chest_loot
import gen_recipes

ROOT = pathlib.Path(__file__).resolve().parent / "content"
NS = "mystcraft"
HZ = ["north", "east", "south", "west"]
FULL = [[0.0, 0.0, 0.0, 1.0, 1.0, 1.0]]
TEX_SIDE = {"up": "top", "down": "bottom", "north": "side", "south": "side", "east": "side", "west": "side"}


def w(path, obj):
    p = ROOT / path
    p.parent.mkdir(parents=True, exist_ok=True)
    p.write_text(json.dumps(obj, indent=2) + "\n", encoding="utf-8")


def rot_box(b, k):
    x1, y1, z1, x2, y2, z2 = b
    for _ in range(k % 4):
        x1, z1, x2, z2 = 1 - z2, x1, 1 - z1, x2
    return [x1, y1, z1, x2, y2, z2]


def el(b, tex):
    x1, y1, z1, x2, y2, z2 = [round(v * 16, 4) for v in b]
    faces = {f: {"uv": [0, 0, 16, 16], "texture": "#" + tex} for f in ["up", "down", "north", "south", "east", "west"]}
    return {"from": [x1, y1, z1], "to": [x2, y2, z2], "faces": faces}


def model_boxes(boxes, tex, folder="entity"):
    return {"textures": {"particle": "#" + tex, tex: f"{NS}:{folder}/{tex}"}, "elements": [el(b, tex) for b in boxes]}


def cube_model(up, down, north, south, east, west):
    return {
        "parent": "minecraft:block/cube",
        "textures": {"up": f"{NS}:block/{up}", "down": f"{NS}:block/{down}", "north": f"{NS}:block/{north}",
                     "south": f"{NS}:block/{south}", "east": f"{NS}:block/{east}", "west": f"{NS}:block/{west}",
                     "particle": f"{NS}:block/{north}"},
    }


def variants(props, fn):
    keys = list(props)
    out = {}
    for combo in itertools.product(*[props[k] for k in keys]):
        st = dict(zip(keys, combo))
        out[",".join(f"{k}={st[k]}" for k in keys)] = fn(st)
    return {"variants": out}


def states_json(props, default):
    return {"state_properties": {k: {"type": "enum", "values": v} for k, v in props.items()}, "default_state": default}


def block_json(b, props=None, default=None, shapes=None, collision=None):
    properties = {"hardness": b["hard"], "explosion_resistance": b["blast"], "sounds": b["sound"], "requires_tool": b["tool"]}
    if b.get("light"):
        properties["light"] = b["light"]
    if not b.get("occ", True):
        properties["occludes"] = False
    out = {"template": b["template"], "properties": properties, "item": True}
    if props:
        out.update(states_json(props, default))
    out["shapes"] = shapes or {"default": FULL}
    out["collision_shapes"] = collision or shapes or {"default": FULL}
    return out


DESK_SIDE = "writing_desk"
LECTERN_BOXES = [[0, 0, 0, 1, 0.125, 1], [0.25, 0.125, 0.25, 0.75, 0.4375, 0.75]]
STAND_BOXES = [[0.125, 0, 0.125, 0.875, 0.125, 0.875], [0.25, 0.125, 0.25, 0.75, 0.75, 0.75]]
PLATE = {"north": [0, 0, 0, 1, 1, 0.375], "east": [0.625, 0, 0, 1, 1, 1], "south": [0, 0, 0.625, 1, 1, 1],
         "west": [0, 0, 0, 0.375, 1, 1], "up": [0, 0, 0, 1, 0.375, 1]}
RECEPT_ROT = {"north": {"x": 0, "y": 0}, "east": {"x": 0, "y": 90}, "south": {"x": 0, "y": 180}, "west": {"x": 0, "y": 270}, "up": {"x": 90, "y": 0}}
OCT = ["north", "north_east", "east", "south_east", "south", "south_west", "west", "north_west"]
DECAY = ["black", "red", "blue", "purple", "white"]
KIND_TEX = {"0": "black", "1": "red", "2": "blue", "3": "purple", "4": "white", "6": "grey"}
LINK_PANES = {"x": [0.4375, 0, 0, 0.5625, 1, 1], "y": [0, 0.4375, 0, 1, 0.5625, 1], "z": [0, 0, 0.4375, 1, 1, 0.5625]}

BLOCKS = [
    dict(id="writing_desk", name="Writing Desk", template="minecraft:oak_planks", hard=2.5, blast=2.5, sound="minecraft:wood", tool=True),
    dict(id="bookbinder", name="Book Binder", template="minecraft:oak_planks", hard=2.0, blast=2.0, sound="minecraft:wood", tool=True),
    dict(id="linkmodder", name="Link Modifier", template="minecraft:stone", hard=2.0, blast=2.0, sound="minecraft:stone", tool=True),
    dict(id="lectern", name="Lectern", template="minecraft:oak_planks", hard=2.0, blast=2.0, sound="minecraft:wood", tool=True, occ=False),
    dict(id="bookstand", name="Book Stand", template="minecraft:oak_planks", hard=2.0, blast=2.0, sound="minecraft:wood", tool=False, occ=False),
    dict(id="receptacle", name="Book Receptacle", template="minecraft:glass", hard=1.0, blast=1.0, sound="minecraft:glass", tool=True, occ=False),
    dict(id="crystal", name="Crystal", template="minecraft:glass", hard=1.0, blast=0.5, sound="minecraft:glass", tool=True),
    dict(id="linkportal", name="Link Portal", template="minecraft:glass", hard=-1.0, blast=3600000.0, sound="minecraft:glass", tool=False, occ=False),
    dict(id="starfissure", name="Star Fissure", template="minecraft:glass", hard=1.0, blast=1.0, sound="minecraft:glass", tool=False, occ=False),
    dict(id="unstable", name="Unstable Block", template="minecraft:stone", hard=0.5, blast=2.5, sound="minecraft:stone", tool=False),
    dict(id="lavaflow", name="Flowing Myst Lava", template="minecraft:lava", hard=100.0, blast=100.0, sound="minecraft:stone", tool=False, light=15, occ=False),
    dict(id="lavastill", name="Still Myst Lava", template="minecraft:lava", hard=100.0, blast=100.0, sound="minecraft:stone", tool=False, light=15, occ=False),
    dict(id="volcanocontroller", name="Volcano Controller", template="minecraft:stone", hard=1.0, blast=1.0, sound="minecraft:stone", tool=True, light=15),
]

ITEMS = [
    dict(id="agebook", name="Age Book", template="minecraft:book", stack=1, dur=10),
    dict(id="linkbook", name="Linkbook", template="minecraft:book", stack=1, dur=10),
    dict(id="notebook", name="Notebook", template="minecraft:book", stack=1),
    dict(id="page", name="Page", template="minecraft:paper", stack=16),
    dict(id="writing_desk_item", name="Writing Desk", template="minecraft:oak_planks", stack=64),
    dict(id="vial", name="Ink Vial", template="minecraft:glass_bottle", stack=16),
    dict(id="liquid", name="Liquid Ink", template="minecraft:ink_sac", stack=64),
]

ENTITIES = {
    "meteor": {"template": "minecraft:fireball", "width": 0.625, "height": 0.625},
    "falling_block": {"template": "minecraft:falling_block", "width": 0.98, "height": 0.98},
}

DROP_SELF = {"writing_desk": "writing_desk_item", "bookbinder": "bookbinder", "linkmodder": "linkmodder", "lectern": "lectern",
             "bookstand": "bookstand", "receptacle": "receptacle", "crystal": "crystal", "volcanocontroller": "volcanocontroller"}


def gen_block(b):
    bid = b["id"]
    tex = bid
    if bid == "writing_desk":
        props = {"facing": HZ, "part": ["head", "foot"]}
        w(f"assets/{NS}/models/block/{bid}.json", cube_model(*(["writing_desk"] * 6)))
        w(f"assets/{NS}/blockstates/{bid}.json", variants(props, lambda s: {"model": f"{NS}:block/{bid}", "y": DIRS_Y[s["facing"]]}))
        w(f"data/{NS}/horizon/block/{bid}.json", block_json(b, props, {"facing": "north", "part": "foot"}))
    elif bid == "bookbinder":
        w(f"assets/{NS}/models/block/{bid}.json", cube_model("bookbinder_top", "bookbinder_bottom", "bookbinder_side", "bookbinder_side", "bookbinder_side", "bookbinder_side"))
        w(f"assets/{NS}/blockstates/{bid}.json", {"variants": {"": {"model": f"{NS}:block/{bid}"}}})
        w(f"data/{NS}/horizon/block/{bid}.json", block_json(b))
    elif bid == "linkmodder":
        w(f"assets/{NS}/models/block/{bid}.json", cube_model("linkmodder_top", "linkmodder_bottom", "linkmodder_front", "linkmodder_side", "linkmodder_side", "linkmodder_front"))
        w(f"assets/{NS}/blockstates/{bid}.json", {"variants": {"": {"model": f"{NS}:block/{bid}"}}})
        w(f"data/{NS}/horizon/block/{bid}.json", block_json(b))
    elif bid == "lectern":
        props = {"facing": HZ}
        w(f"assets/{NS}/models/block/{bid}.json", model_boxes(LECTERN_BOXES, "lectern"))
        w(f"assets/{NS}/blockstates/{bid}.json", variants(props, lambda s: {"model": f"{NS}:block/{bid}", "y": DIRS_Y[s["facing"]]}))
        sh = {f: [rot_box(x, i) for x in LECTERN_BOXES] for i, f in enumerate(HZ)}
        w(f"data/{NS}/horizon/block/{bid}.json", block_json(b, props, {"facing": "north"}, sh))
    elif bid == "bookstand":
        props = {"facing": OCT}
        w(f"assets/{NS}/models/block/{bid}.json", model_boxes(STAND_BOXES, "bookstand"))
        w(f"assets/{NS}/blockstates/{bid}.json", variants(props, lambda s: {"model": f"{NS}:block/{bid}", "y": OCT.index(s["facing"]) * 45}))
        sh = {f: [rot_box(x, i // 2) if i % 2 == 0 else x for x in STAND_BOXES] for i, f in enumerate(OCT)}
        w(f"data/{NS}/horizon/block/{bid}.json", block_json(b, props, {"facing": "north"}, sh))
    elif bid == "receptacle":
        props = {"facing": ["north", "east", "south", "west", "up"]}
        w(f"assets/{NS}/models/block/{bid}.json", model_boxes([[0, 0, 0, 1, 1, 0.375]], "receptacle_all", "block"))
        w(f"assets/{NS}/blockstates/{bid}.json", variants(props, lambda s: {"model": f"{NS}:block/{bid}", **{k: v for k, v in RECEPT_ROT[s["facing"]].items() if v}}))
        sh = {f: [PLATE[f]] for f in props["facing"]}
        w(f"data/{NS}/horizon/block/{bid}.json", block_json(b, props, {"facing": "north"}, sh))
    elif bid == "crystal":
        w(f"assets/{NS}/models/block/{bid}.json", cube_model(*(["crystal"] * 6)))
        w(f"assets/{NS}/blockstates/{bid}.json", {"variants": {"": {"model": f"{NS}:block/{bid}"}}})
        w(f"data/{NS}/horizon/block/{bid}.json", block_json(b))
    elif bid == "linkportal":
        props = {"axis": ["x", "y", "z"]}
        for ax, box in LINK_PANES.items():
            w(f"assets/{NS}/models/block/{bid}_{ax}.json", {"textures": {"particle": f"{NS}:block/{bid}", "tex": f"{NS}:block/{bid}"}, "elements": [el(box, "tex")]})
        w(f"assets/{NS}/blockstates/{bid}.json", variants(props, lambda s: {"model": f"{NS}:block/{bid}_{s['axis']}"}))
        w(f"data/{NS}/horizon/block/{bid}.json", block_json(b, props, {"axis": "x"}, shapes={"default": []}))
    elif bid == "starfissure":
        w(f"assets/{NS}/models/block/{bid}.json", {"textures": {"particle": f"{NS}:block/{bid}"}, "elements": []})
        w(f"assets/{NS}/blockstates/{bid}.json", {"variants": {"": {"model": f"{NS}:block/{bid}"}}})
        w(f"data/{NS}/horizon/block/{bid}.json", block_json(b, shapes={"default": []}))
    elif bid == "unstable":
        props = {"kind": list(KIND_TEX)}
        for tex in sorted(set(KIND_TEX.values())):
            w(f"assets/{NS}/models/block/unstable_{tex}.json", cube_model(*([f"unstable_{tex}"] * 6)))
        w(f"assets/{NS}/blockstates/{bid}.json", variants(props, lambda s: {"model": f"{NS}:block/unstable_{KIND_TEX[s['kind']]}"}))
        w(f"data/{NS}/horizon/block/{bid}.json", block_json(b, props, {"kind": "0"}))
    elif bid in ("lavaflow", "lavastill"):
        w(f"data/{NS}/horizon/fluid/{bid}.json", {"sprite": f"minecraft:block/{'lava_flow' if bid == 'lavaflow' else 'lava_still'}",
                                                  "world": {"bucket": False}, "bucket_item": "minecraft:lava_bucket"})
        return
    elif bid == "volcanocontroller":
        w(f"assets/{NS}/models/block/{bid}.json", cube_model(*([bid] * 6)))
        w(f"assets/{NS}/blockstates/{bid}.json", {"variants": {"": {"model": f"{NS}:block/{bid}"}}})
        w(f"data/{NS}/horizon/block/{bid}.json", block_json(b))
    if bid == "unstable":
        w(f"assets/{NS}/items/{bid}.json", {"model": {"type": "minecraft:model", "model": f"{NS}:block/unstable_black"}})
    else:
        w(f"assets/{NS}/items/{bid}.json", {"model": {"type": "minecraft:model", "model": f"{NS}:block/{bid}"}})


DIRS_Y = {"north": 0, "east": 90, "south": 180, "west": 270}


def gen_loot():
    for b in BLOCKS:
        bid = b["id"]
        if bid in DROP_SELF:
            item = DROP_SELF[bid]
            pools = [{"entries": [{"type": "minecraft:item", "name": f"{NS}:{item}"}], "rolls": 1}]
        else:
            pools = []
        w(f"data/{NS}/loot_table/blocks/{bid}.json", {"type": "minecraft:block", "pools": pools,
                                                     "random_sequence": f"{NS}:blocks/{bid}"})


def gen_items():
    for it in ITEMS:
        iid = it["id"]
        out = {"template": it["template"], "max_stack_size": it["stack"]}
        if it.get("dur"):
            out["components"] = {"minecraft:max_damage": it["dur"]}
        w(f"data/{NS}/horizon/item/{iid}.json", out)
        w(f"assets/{NS}/items/{iid}.json", {"model": {"type": "minecraft:model", "model": f"{NS}:item/{iid}"}})
        w(f"assets/{NS}/models/item/{iid}.json", {"parent": "minecraft:item/generated", "textures": {"layer0": f"{NS}:item/{iid}"}})


def gen_entities():
    for eid, e in ENTITIES.items():
        w(f"data/{NS}/horizon/entity_type/{eid}.json", e)


def gen_tags():
    tool = [f"{NS}:{b['id']}" for b in BLOCKS if b["tool"]]
    w("data/minecraft/tags/block/mineable/pickaxe.json", {"replace": False, "values": tool})


def gen_creative():
    entries = [f"{NS}:{b['id']}" for b in BLOCKS if b["id"] not in ("lavaflow", "lavastill")] + [f"{NS}:{i['id']}" for i in ITEMS]
    w(f"data/{NS}/horizon/creative_tab/{NS}.json", {"title": f"itemGroup.{NS}", "icon": f"{NS}:agebook", "items": entries})


def gen_lang():
    path = ROOT / "assets" / NS / "lang" / "en_us.json"
    lang = json.loads(path.read_text(encoding="utf-8")) if path.exists() else {}
    lang[f"itemGroup.{NS}"] = "Mystcraft"
    for b in BLOCKS:
        lang[f"block.{NS}.{b['id']}"] = b["name"]
    for i in ITEMS:
        lang[f"item.{NS}.{i['id']}"] = i["name"]
    for eid in ENTITIES:
        lang[f"entity.{NS}.{eid}"] = eid.replace("_", " ").title()
    w(f"assets/{NS}/lang/en_us.json", lang)


if __name__ == "__main__":
    for b in BLOCKS:
        gen_block(b)
    gen_loot()
    gen_items()
    gen_tags()
    gen_creative()
    gen_entities()
    gen_lang()
    chest_loot.main()
    gen_recipes.main()
    if importlib.util.find_spec("gen_lang") is not None:
        importlib.import_module("gen_lang").main()
