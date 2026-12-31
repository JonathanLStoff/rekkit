import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

from gen_lib import *

METAL_SOUND = "minecraft:iron_block"
GLASS_SOUND = "minecraft:glass"
TUBE_SIDES = {"north": {}, "south": {"y": 180}, "east": {"y": 90}, "west": {"y": 270}, "up": {"x": 270}, "down": {"x": 90}}
TUBE_CORE = (6, 6, 6, 10, 10, 10)
TUBE_ARM = (6, 6, 0, 10, 10, 6)
TUBES = ("essentia_tube", "filtered_essentia_tube", "restricted_essentia_tube", "directional_essentia_tube",
         "essentia_buffer")
JARS = {"warded_jar": "jar_warded", "void_jar": "jar_void", "brain_in_a_jar": "jar_brain", "node_in_a_jar": "jar_node"}
FACING_ROT = {"north": {}, "east": {"y": 90}, "south": {"y": 180}, "west": {"y": 270}, "up": {"x": 270}, "down": {"x": 90}}


def shape(name, parts, render=None):
    elements, keys = [], []
    for (x1, y1, z1, x2, y2, z2), key in parts:
        at = {"down": y1 == 0, "up": y2 == 16, "north": z1 == 0, "south": z2 == 16, "west": x1 == 0, "east": x2 == 16}
        faces = {s: {"texture": f"#{key}", **({"cullface": s} if at[s] else {})} for s in SIDES}
        elements.append({"from": [x1, y1, z1], "to": [x2, y2, z2], "faces": faces})
        if key not in keys:
            keys.append(key)
    textures = {k: tx(k) for k in keys}
    textures["particle"] = textures[keys[0]]
    data = {"textures": textures, "display": DISPLAY, "elements": elements}
    if render:
        data["render_type"] = render
    put_model(name, data)


def facing_states(name, models=None, **extra):
    variants = {}
    for facing, rot in FACING_ROT.items():
        variants[f"facing={facing}"] = (models or name, {**rot})
    blockstate(name, variants)


def multipart(name, parts):
    write(ASSETS / f"blockstates/{name}.json", {"multipart": parts})


def tube_family(name, tex, open_tex=None, closed_tex=None):
    core = (TUBE_CORE, tex)
    arm_box = TUBE_ARM
    core_names = [(f"{name}_core", tex)]
    if open_tex:
        core_names = [(f"{name}_core_open", open_tex), (f"{name}_core_closed", closed_tex)]
    for cname, ctex in core_names:
        shape(cname, [(TUBE_CORE, ctex)])
    shape(f"{name}_arm", [(arm_box, tex)])
    arms = []
    for side, rot in TUBE_SIDES.items():
        arms.append({"when": {side: "true"}, "apply": {"model": f"{MOD}:block/{name}_arm", **rot}})
    if open_tex:
        cores = [{"when": {"open": "true"}, "apply": {"model": f"{MOD}:block/{name}_core_open"}},
                 {"when": {"open": "false"}, "apply": {"model": f"{MOD}:block/{name}_core_closed"}}]
    else:
        cores = [{"apply": {"model": f"{MOD}:block/{name}_core"}}]
    multipart(name, cores + arms)
    states = {s: {"type": "boolean"} for s in TUBE_SIDES}
    default = {s: "false" for s in TUBE_SIDES}
    if open_tex:
        states["open"] = {"type": "boolean"}
        default["open"] = "true"
    path = DATA / f"horizon/block/{name}.json"
    write(path, {**json.loads(path.read_text()), "state_properties": states, "default_state": default})
    shape(f"{name}_item", [(TUBE_CORE, tex)] + [(TUBE_ARM, tex)])
    held(name, f"block/{name}_item")


def furnace_models():
    model("alchemical_furnace", "cube", down="alchemical_furnace_side", up="alchemical_furnace_side",
          north="alchemical_furnace_front_off", south="alchemical_furnace_side",
          east="alchemical_furnace_side", west="alchemical_furnace_side", particle="alchemical_furnace_side")
    model("alchemical_furnace_lit", "cube", down="alchemical_furnace_side", up="alchemical_furnace_side",
          north="alchemical_furnace_front_on", south="alchemical_furnace_side",
          east="alchemical_furnace_side", west="alchemical_furnace_side", particle="alchemical_furnace_side")


def blocks():
    block("crucible", "stone", 3.0, 17.0, sounds=METAL_SOUND, tool="pickaxe")
    shape("crucible", [((0, 0, 0, 3, 3, 3), "crucible"), ((13, 0, 0, 16, 3, 3), "crucible"),
                       ((0, 0, 13, 3, 3, 16), "crucible"), ((13, 0, 13, 16, 3, 16), "crucible"),
                       ((0, 3, 0, 16, 12, 2), "crucible"), ((0, 3, 14, 16, 12, 16), "crucible"),
                       ((0, 3, 2, 2, 12, 14), "crucible"), ((14, 3, 2, 16, 12, 14), "crucible"),
                       ((2, 3, 2, 14, 4, 14), "crucible")])
    blockstate("crucible", {"": ("crucible", {})})
    held("crucible", "block/crucible")
    self_loot("crucible")

    block("arcane_alembic", "stone", 3.0, 17.0, sounds=METAL_SOUND, tool="pickaxe")
    shape("arcane_alembic", [((2, 0, 2, 4, 4, 4), "arcane_alembic"), ((12, 0, 2, 14, 4, 4), "arcane_alembic"),
                             ((2, 0, 12, 4, 4, 14), "arcane_alembic"), ((12, 0, 12, 14, 4, 14), "arcane_alembic"),
                             ((4, 4, 4, 12, 10, 12), "arcane_alembic"), ((7, 10, 7, 9, 14, 9), "arcane_alembic")])
    blockstate("arcane_alembic", {"": ("arcane_alembic", {})})
    held("arcane_alembic", "block/arcane_alembic")
    self_loot("arcane_alembic")

    for name, light in (("alchemical_construct", 0), ("advanced_alchemical_construct", 11)):
        block(name, "stone", 3.0, 17.0, sounds=METAL_SOUND, tool="pickaxe", light=light)
        shape(name, [((0, 14, 0, 16, 16, 16), name), ((0, 0, 0, 16, 2, 16), name),
                     ((0, 2, 0, 2, 14, 2), name), ((14, 2, 0, 16, 14, 2), name),
                     ((0, 2, 14, 2, 14, 16), name), ((14, 2, 14, 16, 14, 16), name)])
        blockstate(name, {"": (name, {})})
        held(name, f"block/{name}")
        self_loot(name)

    furnace_models()
    block("alchemical_furnace", "stone", 3.0, 25.0, sounds=STONE, tool="pickaxe")
    blockstate("alchemical_furnace", {"lit=false": ("alchemical_furnace", {}), "lit=true": ("alchemical_furnace_lit", {})})
    held("alchemical_furnace", "block/alchemical_furnace")
    self_loot("alchemical_furnace")

    block("thaumatorium", "stone", 3.0, 17.0, sounds=METAL_SOUND, tool="pickaxe", item=False)
    shape("thaumatorium", [((0, 0, 0, 3, 4, 3), "thaumatorium"), ((13, 0, 0, 16, 4, 3), "thaumatorium"),
                           ((0, 0, 13, 3, 4, 16), "thaumatorium"), ((13, 0, 13, 16, 4, 16), "thaumatorium"),
                           ((0, 4, 0, 16, 16, 2), "thaumatorium"), ((0, 4, 14, 16, 16, 16), "thaumatorium"),
                           ((0, 4, 2, 2, 16, 14), "thaumatorium"), ((14, 4, 2, 16, 16, 14), "thaumatorium"),
                           ((2, 4, 2, 14, 5, 14), "thaumatorium")])
    shape("thaumatorium_upper", [((0, 0, 0, 16, 2, 2), "thaumatorium"), ((0, 0, 14, 16, 2, 16), "thaumatorium"),
                                 ((0, 0, 2, 2, 2, 14), "thaumatorium"), ((14, 0, 2, 16, 2, 14), "thaumatorium")])
    variants = {}
    for facing, rot in FACING_ROT.items():
        variants[f"facing={facing},half=lower"] = ("thaumatorium", rot)
        variants[f"facing={facing},half=upper"] = ("thaumatorium_upper", rot)
    blockstate("thaumatorium", variants)
    loot("thaumatorium", pool(drop("alchemical_construct")))

    block("mnemonic_matrix", "stone", 3.0, 17.0, sounds=METAL_SOUND, tool="pickaxe")
    model("mnemonic_matrix", "cube_all", all="mnemonic_matrix")
    blockstate("mnemonic_matrix", {"": ("mnemonic_matrix", {})})
    held("mnemonic_matrix", "block/mnemonic_matrix")
    self_loot("mnemonic_matrix")

    for name, tex in JARS.items():
        block(name, "glass", 0.3, 0.3, sounds=GLASS_SOUND, light=10)
        shape(name, [((3, 0, 3, 13, 12, 13), tex), ((5, 12, 5, 11, 14, 11), tex), ((5, 14, 5, 11, 16, 11), tex)],
              render="minecraft:translucent")
        blockstate(name, {"": (name, {})})
        held(name, f"block/{name}")
        if name not in ("warded_jar", "void_jar"):
            self_loot(name)

    for name in TUBES:
        block(name, "stone", 3.0, 17.0, sounds=METAL_SOUND, tool="pickaxe")
        tube_family(name, name)
        self_loot(name)
    block("essentia_valve", "stone", 3.0, 17.0, sounds=METAL_SOUND, tool="pickaxe")
    tube_family("essentia_valve", "essentia_valve_open", "essentia_valve_open", "essentia_valve_closed")
    self_loot("essentia_valve")

    block("essentia_reservoir", "glass", 2.0, 17.0, sounds=METAL_SOUND, tool="pickaxe")
    shape("essentia_reservoir", [((2, 0, 2, 14, 16, 14), "essentia_reservoir")])
    blockstate("essentia_reservoir", {"": ("essentia_reservoir", {})})
    held("essentia_reservoir", "block/essentia_reservoir")
    self_loot("essentia_reservoir")

    block("alchemical_centrifuge", "stone", 3.0, 17.0, sounds=METAL_SOUND, tool="pickaxe")
    shape("alchemical_centrifuge", [((2, 0, 2, 14, 4, 14), "alchemical_centrifuge"),
                                    ((6, 4, 6, 10, 12, 10), "alchemical_centrifuge"),
                                    ((3, 12, 3, 13, 16, 13), "alchemical_centrifuge")])
    blockstate("alchemical_centrifuge", {"": ("alchemical_centrifuge", {})})
    held("alchemical_centrifuge", "block/alchemical_centrifuge")
    self_loot("alchemical_centrifuge")

    block("essentia_crystallizer", "stone", 3.0, 17.0, sounds=METAL_SOUND, tool="pickaxe")
    shape("essentia_crystallizer", [((3, 0, 3, 13, 8, 13), "essentia_crystallizer"),
                                    ((1, 8, 1, 4, 14, 4), "essentia_crystal"),
                                    ((12, 8, 1, 15, 14, 4), "essentia_crystal"),
                                    ((1, 8, 12, 4, 14, 15), "essentia_crystal"),
                                    ((12, 8, 12, 15, 14, 15), "essentia_crystal")])
    blockstate("essentia_crystallizer", {"": ("essentia_crystallizer", {})})
    held("essentia_crystallizer", "block/essentia_crystallizer")
    self_loot("essentia_crystallizer")

    block("advanced_alchemical_furnace", "stone", 3.0, 17.0, sounds=STONE, tool="pickaxe", item=False)
    shape("advanced_alchemical_furnace", [((3, 0, 3, 13, 6, 13), "advanced_alchemical_furnace"),
                                          ((6, 2, 0, 10, 12, 3), "advanced_alchemical_furnace_tank"),
                                          ((6, 2, 13, 10, 12, 16), "advanced_alchemical_furnace_tank"),
                                          ((0, 2, 6, 3, 12, 10), "advanced_alchemical_furnace_tank"),
                                          ((13, 2, 6, 16, 12, 10), "advanced_alchemical_furnace_tank")])
    blockstate("advanced_alchemical_furnace", {"": ("advanced_alchemical_furnace", {})})
    loot("advanced_alchemical_furnace")

    block("arcane_bellows", "oak_planks", 2.5, 10.0, sounds=WOOD, tool="axe")
    shape("arcane_bellows", [((1, 0, 1, 15, 2, 15), "arcane_bellows_plank"),
                             ((1, 14, 1, 15, 16, 15), "arcane_bellows_plank"),
                             ((3, 2, 3, 13, 14, 13), "arcane_bellows_bag")])
    facing_states("arcane_bellows")
    held("arcane_bellows", "block/arcane_bellows")
    self_loot("arcane_bellows")

    block("item_grate", "stone", 3.0, 17.0, sounds=METAL_SOUND, tool="pickaxe")
    shape("item_grate", [((0, 0, 0, 16, 2, 1), "item_grate"), ((0, 0, 15, 16, 2, 16), "item_grate"),
                         ((0, 0, 1, 1, 2, 15), "item_grate"), ((15, 0, 1, 16, 2, 15), "item_grate")])
    shape("item_grate_closed", [((0, 0, 0, 16, 2, 16), "item_grate_closed")])
    blockstate("item_grate", {"open=true": ("item_grate", {}), "open=false": ("item_grate_closed", {})})
    held("item_grate", "block/item_grate")
    self_loot("item_grate")

    block("flux_scrubber", "stone", 3.0, 25.0, sounds=STONE, tool="pickaxe")
    model("flux_scrubber", "cube", down="flux_scrubber_side", up="flux_scrubber_side",
          north="flux_scrubber_front", south="flux_scrubber_side", east="flux_scrubber_side",
          west="flux_scrubber_side", particle="flux_scrubber_side")
    facing_states("flux_scrubber")
    held("flux_scrubber", "block/flux_scrubber")
    self_loot("flux_scrubber")


def main():
    blocks()
    write_tags()
    write(CONTENT.parent / "lang/alchemy.part.json", dict(sorted(LANG.items())))
    print(f"alchemy blocks {sum(1 for k in LANG if k.startswith(f'block.{MOD}.'))}, textures {len(TEXTURES)}")


if __name__ == "__main__":
    main()
