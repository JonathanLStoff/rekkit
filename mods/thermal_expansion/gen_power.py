#!/usr/bin/env python3
"""Writes Thermal Expansion's dynamos (five; facing and active), cells (five; facing and a 0-8 charge level) and
conduits (energy and liquid; six connection booleans, a multipart blockstate and collision shapes) under
mods/thermal_expansion/content/: block and item JSON, blockstates, models, textures, loot tables, pickaxe tags,
lang, creative tab and recipes. Ids and names come from names.py.

Importing gen_blocks runs it first (its main() writes the shared files, and importing it runs gen_items' main()),
so this script only merges its own entries into lang, the creative tab and the mining tags:

    python mods/thermal_expansion/gen_power.py
"""
import json
import sys
from pathlib import Path

MOD = Path(__file__).resolve().parent
sys.path.insert(0, str(MOD))
import gen_blocks as gb  # noqa: E402  (runs gen_blocks' main(), which runs gen_items' main())
from names import CELLS, CONDUITS, DYNAMOS, FRAMES  # noqa: E402

g = gb.g
NS, DATA, ASSETS, TE = g.NS, g.DATA, g.ASSETS, gb.TE
ours, block_ref = gb.ours, gb.block_ref
FACINGS = gb.FACINGS  # north, east, south, west
ROT = gb.ROT
SIDES = ["down", "up", "north", "south", "west", "east"]  # Java ForgeDirection order, as the pipes' bit order

# Dynamo: the coil points along `facing` (TileDynamoBase.facing, default UP); the base sits on the opposite side.
# Blockstate rotations follow the vanilla convention (x applied before y), as the pipe blockstates do.
DYN_FACINGS = ["down", "up", "north", "south", "west", "east"]
DYN_ROT = {"up": {}, "down": {"x": 180}, "north": {"x": 90}, "south": {"x": 270},
           "west": {"x": 90, "y": 270}, "east": {"x": 90, "y": 90}}
DYN_SPEC = dict(hard=15.0, res=25, sounds="minecraft:iron_block", template="minecraft:iron_block", tier="iron")
DYN_LIGHT = 7  # TileDynamoBase.getLightValue: 7 while active, else 0; the magmatic one gives 14
# Cell: BlockCell.HARDNESS and RESISTANCE per type (creative is unbreakable).
CELL_HARD = {"creative": (-1.0, 1200), "basic": (5.0, 15), "hardened": (15.0, 90), "reinforced": (20.0, 120),
             "resonant": (20.0, 120)}
# Conduit: BlockConduit ctor (c(3.0F), b(150.0F)); arm rotations as the pipe blockstates.
CONDUIT_SPEC = dict(hard=3.0, res=150, sounds="minecraft:glass", template="minecraft:glass", tier=None)
PIPE_ROT = {"north": {}, "south": {"y": 180, "uvlock": True}, "west": {"y": 270, "uvlock": True},
            "east": {"y": 90, "uvlock": True}, "up": {"x": 270, "uvlock": True}, "down": {"x": 90, "uvlock": True}}
# BlockConduit.a(...) collision boxes, [x0, y0, z0, x1, y1, z1] in block units; the centre box is always present.
CONDUIT_CENTRE = [0.25, 0.25, 0.25, 0.75, 0.75, 0.75]
CONDUIT_ARM = {"down": [0.25, 0.0, 0.25, 0.75, 0.75, 0.75], "up": [0.25, 0.25, 0.25, 0.75, 1.0, 0.75],
               "north": [0.25, 0.25, 0.0, 0.75, 0.75, 0.75], "south": [0.25, 0.25, 0.25, 0.75, 0.75, 1.0],
               "west": [0.0, 0.25, 0.25, 0.75, 0.75, 0.75], "east": [0.25, 0.25, 0.25, 1.0, 0.75, 0.75]}
# Recipes (RecipeAugmentable with no augments; the augment slots are not modelled).
DYN_RECIPE = {
    "dynamo_steam": ("#c:gears/copper", "#c:ingots/copper"),
    "dynamo_magmatic": ("#c:gears/invar", "#c:ingots/invar"),
    "dynamo_compression": ("#c:gears/tin", "#c:ingots/tin"),
    "dynamo_reactant": ("#c:gears/bronze", "#c:ingots/bronze"),
    "dynamo_enervation": ("#c:gears/electrum", "#c:ingots/electrum"),
}

LANG = {}
TAB = []
HARVEST = []  # (block id, harvest tier) for the pickaxe tags
WRITTEN = []  # every file this script wrote, for the final check


def put(path, data):
    g.write(path, data)
    WRITTEN.append(path)


def copy(src, dst):
    if not src.exists():
        g.PROBLEMS.append(f"missing source texture {src.relative_to(TE.parents[1])} for {dst.name}")
        return
    g.copy_texture(src, dst)
    WRITTEN.append(dst)


def register_block(b, name, spec, states, default, light, item_model, extra=None):
    props = {"hardness": spec["hard"], "explosion_resistance": spec["res"], "sounds": spec["sounds"],
             "requires_tool": spec["tier"] is not None}
    data = {"template": spec["template"], "properties": props, "item": True,
            "state_properties": states, "default_state": default}
    if light:
        props |= {"light": 0, "dynamic_light": True}  # as gen_blocks' machines
        data["state_light"] = light
    data |= extra or {}
    put(DATA / NS / "horizon/block" / f"{b}.json", data)
    put(DATA / NS / "loot_table/blocks" / f"{b}.json", {"type": "minecraft:block", "pools": [
        {"rolls": 1, "entries": [{"type": "minecraft:item", "name": ours(b)}]}]})
    put(ASSETS / "items" / f"{b}.json", {"model": {"type": "minecraft:model", "model": item_model}})
    LANG[f"block.{NS}.{b}"] = name
    TAB.append(ours(b))
    if spec["tier"]:
        HARVEST.append((b, spec["tier"]))


def box_faces(u0, v0, w, h, d, tex):
    """Faces of a w x h x d box laid out as the standard box UV unwrap at (u0, v0), in texels."""
    return {
        "west": {"uv": [u0, v0 + d, u0 + d, v0 + d + h], "texture": tex},
        "north": {"uv": [u0 + d, v0 + d, u0 + d + w, v0 + d + h], "texture": tex},
        "east": {"uv": [u0 + d + w, v0 + d, u0 + 2 * d + w, v0 + d + h], "texture": tex},
        "south": {"uv": [u0 + 2 * d + w, v0 + d, u0 + 2 * d + 2 * w, v0 + d + h], "texture": tex},
        "up": {"uv": [u0 + d, v0, u0 + d + w, v0 + d], "texture": tex},
        "down": {"uv": [u0 + d + w, v0, u0 + d + 2 * w, v0 + d], "texture": tex},
    }


def scaled_faces(faces, k):
    return {s: {**f, "uv": [k * c for c in f["uv"]]} for s, f in faces.items()}


def rotate_box(box, facing):
    """Centred box {axis: (lo, hi)} of the model with the coil pointing up, turned to `facing`."""
    axis, sign = {"up": ("y", 1), "down": ("y", -1), "north": ("z", -1), "south": ("z", 1),
                  "west": ("x", -1), "east": ("x", 1)}[facing]
    lo, hi = sorted((sign * box["y"][0], sign * box["y"][1]))
    if axis == "y":
        return dict(box, y=(lo, hi))
    return dict(box, y=box[axis], **{axis: (lo, hi)})  # the source's vertical becomes the horizontal axis


def unit(box):
    return [round((box[a][0] + 8) / 16, 6) for a in "xyz"] + [round((box[a][1] + 8) / 16, 6) for a in "xyz"]


def dynamo_shapes():
    # BlockDynamo static block: base Cuboid6(0, 0, 0, 1, 0.625, 1), coil Cuboid6(0.25, 0.5, 0.25, 0.75, 1, 0.75).
    base = {"x": (-8, 8), "y": (-8, 2), "z": (-8, 8)}
    coil = {"x": (-4, 4), "y": (0, 8), "z": (-4, 4)}
    return {"properties": ["facing"], "values": {
        f: [unit(rotate_box(base, f)), unit(rotate_box(coil, f))] for f in DYN_FACINGS}}


def dynamo_models(b):
    for active in (False, True):
        # Base texture (64x64): the active look is the top rows, the inactive one 32 rows lower.
        # Coil texture (32x32): active is the top 16 rows, inactive the lower 16; the model is 64 texels, so x2.
        base = {"from": [0, 0, 0], "to": [16, 10, 16], "faces": box_faces(0, 0 if active else 32, 16, 10, 16, "#base")}
        coil_v = 0 if active else 16
        coil = {"from": [4, 8, 4], "to": [12, 16, 12], "faces": scaled_faces(box_faces(0, coil_v, 8, 8, 8, "#coil"), 2)}
        name = f"{b}_active" if active else b
        put(ASSETS / "models/block" / f"{name}.json", {
            "texture_size": [64, 64],
            "textures": {"particle": "#base", "base": block_ref(b), "coil": block_ref("dynamo_coil_redstone")},
            "elements": [base, coil]})


def write_dynamo(b, name):
    states = {"facing": {"type": "enum", "values": DYN_FACINGS}, "active": {"type": "boolean"}}
    light = {"property": "active", "values": {"true": 14 if b == "dynamo_magmatic" else DYN_LIGHT, "false": 0}}
    register_block(b, name, DYN_SPEC, states, {"facing": "up", "active": "false"}, light, block_ref(b),
                   extra={"shapes": dynamo_shapes()})
    gb.write_no_loot(b)  # the dynamo's glue drops it (pre_remove_side_effects in glue/dynamos.rs)
    copy(TE / "blocks/dynamo" / f"Dynamo_{b[len('dynamo_'):].title()}.png", ASSETS / "textures/block" / f"{b}.png")
    dynamo_models(b)
    variants = {}
    for active in ("false", "true"):
        for f in DYN_FACINGS:
            v = {"model": block_ref(b + ("_active" if active == "true" else "")), **DYN_ROT[f]}
            variants[f"facing={f},active={active}"] = v
    put(ASSETS / "blockstates" / f"{b}.json", {"variants": variants})


def cell_model(t, n):
    # RenderCell: core, frame (inside faces 3/16 in), then TileCell#getTexture's side config and front meter.
    creative = t == "creative"
    tex = {"frame": f"cell_{t}", "inner": f"cell_{t}_inner", "out": "cell_config_orange",
           "core": "cell_center_solid" if t in ("basic", "hardened") else "redstone_still",
           "meter": "cell_meter_creative" if creative else f"cell_meter_{n}"}
    if not creative:
        tex["in"] = "cell_config_blue"

    def box(lo, hi, faces):
        return {"from": lo, "to": hi, "faces": {d: {"texture": f"#{k}"} for d, k in faces.items()}}

    elements = [box([2.4] * 3, [13.6] * 3, {d: "core" for d in SIDES}),
                box([0.02] * 3, [15.98] * 3, {d: "frame" for d in SIDES})]
    for i, d in enumerate(SIDES):  # SIDES pairs opposites: down/up, north/south, west/east
        axis, at = (1, 2, 0)[i // 2], 13 if i % 2 else 3
        lo, hi = [0.02] * 3, [15.98] * 3
        lo[axis] = hi[axis] = at
        elements.append(box(lo, hi, {SIDES[i ^ 1]: "inner"}))
    # The default sides: bottom output, the others input; a creative cell outputs everywhere.
    elements.append(box([0.01] * 3, [15.99] * 3, {d: "out" if creative or d == "down" else "in" for d in SIDES}))
    elements.append(box([0] * 3, [16] * 3, {"north": "meter"}))
    return {"render_type": "minecraft:cutout",
            "textures": {"particle": block_ref(f"cell_{t}"), **{k: block_ref(v) for k, v in tex.items()}},
            "elements": elements}


def cell_textures(t):
    # (source under textures/blocks/cell, name under textures/block)
    return [(f"Cell_{t.title()}", f"cell_{t}"), (f"Cell_{t.title()}_Inner", f"cell_{t}_inner"),
            ("Cell_Config_Orange", "cell_config_orange"), ("Cell_Config_Blue", "cell_config_blue"),
            ("Cell_Center_Solid", "cell_center_solid")]


def write_cell(b, name):
    t = b[len("cell_"):]
    hard, res = CELL_HARD[t]
    spec = dict(hard=hard, res=res, sounds="minecraft:iron_block", template="minecraft:iron_block",
                tier=None if t == "creative" else "iron")
    states = {"facing": {"type": "enum", "values": FACINGS},
              "level": {"type": "enum", "values": [str(n) for n in range(9)]}}
    register_block(b, name, spec, states, {"facing": "north", "level": "0"}, None, block_ref(f"{b}_0"))
    gb.write_no_loot(b)  # the cell's glue drops it (pre_remove_side_effects in glue/cells.rs)
    for source, dst in cell_textures(t):
        copy(TE / "blocks/cell" / f"{source}.png", ASSETS / "textures/block" / f"{dst}.png")
    variants = {}
    for n in range(9):
        put(ASSETS / "models/block" / f"{b}_{n}.json", cell_model(t, n))
        for f in FACINGS:
            variants[f"facing={f},level={n}"] = {"model": block_ref(f"{b}_{n}"), **({"y": ROT[f]} if ROT[f] else {})}
    put(ASSETS / "blockstates" / f"{b}.json", {"variants": variants})


def write_cell_meters():
    for n in range(9):
        copy(TE / "blocks/cell" / f"Cell_Meter_{n}.png", ASSETS / "textures/block" / f"cell_meter_{n}.png")
    copy(TE / "blocks/cell" / "Cell_Meter_Creative.png", ASSETS / "textures/block/cell_meter_creative.png")


def sheet_uv(faces):
    """Box faces in the 128x64 conduit sheet's texels to the model's 0-16 scale: x / 8, y / 4."""
    return {s: {**f, "uv": [f["uv"][0] / 8, f["uv"][1] / 4, f["uv"][2] / 8, f["uv"][3] / 4]} for s, f in faces.items()}


def write_conduit(b, name):
    states = {s: {"type": "boolean"} for s in SIDES}
    shapes = {"properties": SIDES, "values": {}}
    for bits in range(64):
        on = [s for i, s in enumerate(SIDES) if bits >> (5 - i) & 1]
        key = ",".join("true" if s in on else "false" for s in SIDES)
        shapes["values"][key] = [CONDUIT_CENTRE] + [CONDUIT_ARM[s] for s in SIDES if s in on]
    register_block(b, name, CONDUIT_SPEC, states, {s: "false" for s in SIDES}, None, block_ref(b),
                   extra={"shapes": shapes})
    copy(TE / "render" / f"{b}.png", ASSETS / "textures/block" / f"{b}.png")
    tex = block_ref(b)
    # RenderBlockConduit: base_model is generateBox(-3,-3,-3, 6,6,6) at sheet (0,16); side_models[1] (connection 1)
    # is the UP arm generateBox(-3,3,-3, 6,5,6) at sheet (32,0). Boxes are in pixels, the block centre at 8.
    centre = {"from": [5, 5, 5], "to": [11, 11, 11], "faces": sheet_uv(box_faces(0, 16, 6, 6, 6, "#tex"))}
    arm = {"from": [5, 11, 5], "to": [11, 16, 11], "faces": sheet_uv(box_faces(32, 0, 6, 5, 6, "#tex"))}
    put(ASSETS / "models/block" / f"{b}.json", {"textures": {"particle": "#tex", "tex": tex}, "elements": [centre]})
    put(ASSETS / "models/block" / f"{b}_arm.json", {"textures": {"particle": "#tex", "tex": tex}, "elements": [arm]})
    parts = [{"apply": {"model": tex}}]
    parts += [{"when": {s: "true"}, "apply": {"model": block_ref(f"{b}_arm"), **DYN_ROT[s]}} for s in SIDES]
    put(ASSETS / "blockstates" / f"{b}.json", {"multipart": parts})


# Cell frames: BlockFrame.HARDNESS / RESISTANCE per type; the outer sprite is the cell's own (getFrameIcon).
FRAME_TEX = {"frame_cell_basic": "cell/Cell_Basic", "frame_cell_hardened": "cell/Cell_Hardened",
             "frame_cell_reinforced_empty": "cell/Cell_Reinforced", "frame_cell_reinforced_full": "cell/Cell_Reinforced",
             "frame_cell_resonant_empty": "cell/Cell_Resonant", "frame_cell_resonant_full": "cell/Cell_Resonant",
             "frame_illuminator": "light/Illuminator_Frame"}
FRAME_SPEC = {"frame_cell_basic": (5.0, 15, "stone"), "frame_cell_hardened": (15.0, 90, "iron"),
              "frame_cell_reinforced_empty": (20.0, 120, "iron"), "frame_cell_reinforced_full": (20.0, 120, "iron"),
              "frame_cell_resonant_empty": (20.0, 120, "iron"), "frame_cell_resonant_full": (20.0, 120, "iron"),
              "frame_illuminator": (3.0, 150, "stone")}  # BlockFrame HARDNESS / RESISTANCE meta 12; tier approximated
# BlockFrame meta 12 (names.py's FRAMES lists the cell frames); the sprite is getFrameIcon's "FrameIlluminator".
ILLUMINATOR = {"frame_illuminator": "Illuminator Frame"}


def write_frame(b, name):
    hard, res, tier = FRAME_SPEC[b]
    spec = dict(hard=hard, res=res, sounds="minecraft:iron_block", template="minecraft:iron_block", tier=tier)
    register_block(b, name, spec, {}, {}, None, block_ref(b))
    copy(TE / "blocks" / f"{FRAME_TEX[b]}.png", ASSETS / "textures/block" / f"{b}.png")
    put(ASSETS / "models/block" / f"{b}.json", {"parent": "minecraft:block/cube_all", "textures": {"all": block_ref(b)}})
    put(ASSETS / "blockstates" / f"{b}.json", {"variants": {"": {"model": block_ref(b)}}})


def shaped_recipes():
    for b, (gear, ingot) in DYN_RECIPE.items():
        gb.shaped(b, [" C ", "GIG", "IRI"],
                  {"C": ours("power_coil_silver"), "G": gear, "I": ingot, "R": "minecraft:redstone"}, ours(b))
    # ThermalExpansionTransport#loadRecipes: "IGI" with the ingot and glass, yielding 4.
    for b, ingot in (("conduit_energy", "#c:ingots/electrum"), ("conduit_liquid", "#c:ingots/copper")):
        g.recipe(b, {"type": "minecraft:crafting_shaped", "category": "misc", "pattern": ["IGI"],
                     "key": {"I": ingot, "G": ours("hardened_glass")}, "result": {"id": ours(b), "count": 4}})
    # BlockFrame#postInit. "blockGlass" is vanilla glass; "blockGlassHardened" is hardened glass.
    gb.shaped("frame_cell_basic", ["IGI", "GXG", "IGI"],
              {"I": "#c:ingots/lead", "G": "minecraft:glass", "X": "minecraft:redstone_block"}, ours("frame_cell_basic"))
    gb.shaped("frame_cell_hardened", [" I ", "IXI", " I "],
              {"I": "#c:ingots/invar", "X": ours("frame_cell_basic")}, ours("frame_cell_hardened"))
    gb.shaped("frame_cell_reinforced_empty", ["IGI", "GXG", "IGI"],
              {"I": "#c:ingots/electrum", "G": ours("hardened_glass"), "X": "#c:gems/diamond"},
              ours("frame_cell_reinforced_empty"))
    gb.shaped("frame_cell_resonant_empty", [" I ", "IXI", " I "],
              {"I": "#c:ingots/enderium", "X": ours("frame_cell_reinforced_empty")}, ours("frame_cell_resonant_empty"))
    # BlockFrame#postInit: quartz, hardened glass and a signalum ingot, 2 made.
    g.recipe("frame_illuminator", {"type": "minecraft:crafting_shaped", "category": "misc", "pattern": [" Q ", "G G", " S "],
             "key": {"Q": "#c:gems/quartz", "G": ours("hardened_glass"), "S": "#c:ingots/signalum"},
             "result": {"id": ours("frame_illuminator"), "count": 2}})
    # The full frames are only made by TransposerManager fill recipes (not written here).
    for b in ("frame_cell_reinforced_full", "frame_cell_resonant_full"):
        g.PROBLEMS.append(f"{b}: no crafting recipe; the original fills the empty frame in a transposer "
                          "(TransposerManager.addTEFillRecipe), which this mod does not write")
    # BlockCell#postInit, the plain shaped recipes. The upgrade recipes (RecipeUpgradeOverride) copy NBT: not written.
    gb.shaped("cell_basic", [" I ", "IXI", " P "],
              {"I": "#c:ingots/copper", "X": ours("frame_cell_basic"), "P": ours("power_coil_electrum")}, ours("cell_basic"))
    gb.shaped("cell_hardened", [" I ", "IXI", " P "],
              {"I": "#c:ingots/copper", "X": ours("frame_cell_hardened"), "P": ours("power_coil_electrum")},
              ours("cell_hardened"))
    gb.shaped("cell_hardened_from_basic_frame", ["IYI", "YXY", "IPI"],
              {"I": "#c:ingots/invar", "Y": "#c:ingots/copper", "X": ours("frame_cell_basic"),
               "P": ours("power_coil_electrum")}, ours("cell_hardened"))
    gb.shaped("cell_reinforced", [" X ", "YCY", "IPI"],
              {"C": ours("frame_cell_reinforced_full"), "I": "#c:ingots/lead", "P": ours("power_coil_electrum"),
               "X": "#c:ingots/electrum", "Y": "#c:ingots/electrum"}, ours("cell_reinforced"))
    gb.shaped("cell_resonant", [" X ", "YCY", "IPI"],
              {"C": ours("frame_cell_resonant_full"), "I": "#c:ingots/lead", "P": ours("power_coil_electrum"),
               "X": "#c:ingots/electrum", "Y": "#c:ingots/electrum"}, ours("cell_resonant"))


def merge_list(path, values):
    cur = json.loads(path.read_text(encoding="utf-8"))["values"] if path.exists() else []
    put(path, {"values": list(dict.fromkeys(cur + values))})
    return len(cur), len(dict.fromkeys(cur + values))


def merge_shared():
    lang_path = ASSETS / "lang/en_us.json"
    lang = json.loads(lang_path.read_text(encoding="utf-8"))
    before = len(lang)
    lang.update(LANG)
    put(lang_path, dict(sorted(lang.items())))
    tab_path = DATA / NS / "horizon/creative_tab" / f"{NS}.json"
    tab = json.loads(tab_path.read_text(encoding="utf-8"))
    tab_before = len(tab["items"])
    tab["items"] = list(dict.fromkeys(tab["items"] + TAB))
    put(tab_path, tab)
    pick = DATA / "minecraft/tags/block/mineable/pickaxe.json"
    pick_counts = merge_list(pick, [ours(b) for b, _ in HARVEST])
    need = {t: merge_list(DATA / f"minecraft/tags/block/needs_{t}_tool.json", [ours(b) for b, x in HARVEST if x == t])
            for t in ("stone", "iron", "diamond")}
    print(f"lang {before} -> {len(lang)} entries; creative tab {tab_before} -> {len(tab['items'])}; "
          f"pickaxe tag {pick_counts[0]} -> {pick_counts[1]}; "
          + "; ".join(f"needs_{t}_tool {a} -> {b}" for t, (a, b) in need.items()))


def check():
    """Every written JSON parses; every model texture and blockstate or item model named exists."""
    bad = []
    for p in WRITTEN:
        if p.suffix != ".json":
            continue
        data = json.loads(p.read_text(encoding="utf-8"))
        if ASSETS / "models" in p.parents:
            for v in data.get("textures", {}).values():
                if isinstance(v, str) and v.startswith(f"{NS}:block/"):
                    tex = ASSETS / "textures/block" / (v[len(f"{NS}:block/"):] + ".png")
                    if not tex.exists():
                        bad.append(f"{p.name}: missing texture {v}")
        names = []
        if "variants" in data:
            names = [x["model"] for x in data["variants"].values()]
        if "multipart" in data:
            names = [x["apply"]["model"] for x in data["multipart"]]
        if "model" in data and isinstance(data["model"], dict):
            names = [data["model"]["model"]]
        for m in names:
            if m.startswith(f"{NS}:block/") and not (ASSETS / "models/block" / (m[len(f"{NS}:block/"):] + ".json")).exists():
                bad.append(f"{p.name}: missing model {m}")
    return bad


def main():
    copy(TE / "blocks/dynamo" / "Dynamo_Coil_Redstone.png", ASSETS / "textures/block/dynamo_coil_redstone.png")
    for b, name in DYNAMOS.items():
        write_dynamo(b, name)
    write_cell_meters()
    for b, name in {**FRAMES, **ILLUMINATOR}.items():
        write_frame(b, name)
    for b, name in CELLS.items():
        write_cell(b, name)
    for b, name in CONDUITS.items():
        write_conduit(b, name)
    shaped_recipes()
    merge_shared()
    bad = check()
    print(f"written {len(WRITTEN)} files: dynamos {len(DYNAMOS)}, cells {len(CELLS)}, conduits {len(CONDUITS)}")
    print(f"problems {len(g.PROBLEMS)} (generator), check {len(bad)}")
    for p in g.PROBLEMS:
        print("  " + p)
    for p in bad:
        print("  CHECK " + p)


if __name__ == "__main__":
    main()
