import itertools
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

from gen_lib import *

METAL_SOUND = "minecraft:iron_block"
GLASS_SOUND = "minecraft:glass"
FACING_ROT = {"north": {}, "east": {"y": 90}, "south": {"y": 180}, "west": {"y": 270}, "up": {"x": 270}, "down": {"x": 90}}
FACINGS = tuple(FACING_ROT)
HORIZ = ("north", "east", "south", "west")
COLOURS = ("white", "orange", "magenta", "light_blue", "yellow", "lime", "pink", "gray", "light_gray", "cyan",
           "purple", "blue", "brown", "green", "red", "black")
KINDS = {
    "metal": ("stone", 3.0, 17.0, METAL_SOUND, "pickaxe"),
    "stone": ("stone", 3.0, 25.0, STONE, "pickaxe"),
    "wood": ("oak_planks", 2.5, 10.0, WOOD, "axe"),
}
PLATE_HEIGHT = {"0": 1, "1": 0.5}


def shape(name, parts):
    elements, keys = [], []
    for (x1, y1, z1, x2, y2, z2), key in parts:
        at = {"down": y1 == 0, "up": y2 == 16, "north": z1 == 0, "south": z2 == 16, "west": x1 == 0, "east": x2 == 16}
        faces = {s: {"texture": f"#{key}", **({"cullface": s} if at[s] else {})} for s in SIDES}
        elements.append({"from": [x1, y1, z1], "to": [x2, y2, z2], "faces": faces})
        if key not in keys:
            keys.append(key)
    textures = {k: tx(k) for k in keys}
    textures["particle"] = textures[keys[0]]
    put_model(name, {"textures": textures, "display": DISPLAY, "elements": elements})


def states(name, dims, model_of):
    keys = list(dims)
    out = {}
    for vals in itertools.product(*dims.values()):
        props = dict(zip(keys, vals))
        turn = FACING_ROT[props["facing"]] if "facing" in props else {}
        out[",".join(f"{k}={v}" for k, v in props.items())] = (model_of(props), dict(turn))
    blockstate(name, out)


def register(name, kind, *, light=None, title=None, item=True, drop=True, look=None, hardness=None, resistance=None):
    template, hard, res, sounds, tool = KINDS[kind]
    block(name, template, hardness or hard, resistance or res, sounds=sounds, tool=tool, light=light, title=title, item=item)
    if item:
        held(name, f"block/{look or name}")
    if item and drop:
        self_loot(name)
    else:
        loot(name)


def plain(name, kind, parts, **kw):
    register(name, kind, **kw)
    shape(name, parts)
    blockstate(name, {"": (name, {})})


def pedestal(key):
    return [((2, 0, 2, 14, 2, 14), key), ((5, 2, 5, 11, 13, 11), key), ((1, 13, 1, 15, 15, 15), key)]


def devices():
    plain("vis_charge_relay", "metal", [((2, 0, 2, 14, 3, 14), "vis_charge_relay"), ((6, 3, 6, 10, 12, 10), "vis_charge_relay"),
                                       ((4, 12, 4, 12, 14, 12), "vis_charge_relay")])

    shape("vis_relay", [((4, 0, 4, 12, 3, 12), "vis_relay"), ((6, 3, 6, 10, 11, 10), "vis_relay"),
                        ((5, 11, 5, 11, 15, 11), "vis_relay_crystal")])
    register("vis_relay", "metal", light=10)
    states("vis_relay", {"facing": FACINGS}, lambda p: "vis_relay")

    shape("arcane_lamp", [((5, 8, 0, 11, 14, 1), "arcane_lamp"), ((7, 11, 1, 9, 12, 5), "arcane_lamp"),
                          ((5, 4, 5, 11, 11, 11), "arcane_lamp_lit"), ((4, 11, 4, 12, 12, 12), "arcane_lamp"),
                          ((6, 3, 6, 10, 4, 10), "arcane_lamp")])
    register("arcane_lamp", "metal", light=15, title="Arcane Lamp")
    blockstate("arcane_lamp", {"": ("arcane_lamp", {})})

    for lamp, title in (("lamp_of_growth", "Lamp of Growth"), ("lamp_of_fertility", "Lamp of Fertility")):
        body = [((4, 4, 4, 12, 12, 12), None), ((6, 6, 0, 10, 10, 4), "lamp_nozzle")]
        shape(lamp, [((4, 4, 4, 12, 12, 12), lamp), body[1]])
        shape(f"{lamp}_lit", [((4, 4, 4, 12, 12, 12), f"{lamp}_lit"), body[1]])
        register(lamp, "metal", light=15, title=title)
        states(lamp, {"facing": FACINGS, "charged": ("false", "true")},
               lambda p, n=lamp: f"{n}_lit" if p["charged"] == "true" else n)

    shape("arcane_ear", [((0, 0, 0, 16, 16, 16), "arcane_ear")])
    shape("arcane_ear_powered", [((0, 0, 0, 16, 16, 16), "arcane_ear_powered")])
    register("arcane_ear", "wood")
    states("arcane_ear", {"facing": FACINGS, "powered": ("false", "true")},
           lambda p: "arcane_ear_powered" if p["powered"] == "true" else "arcane_ear")

    for mode, height in PLATE_HEIGHT.items():
        for on in ("", "_on"):
            shape(f"arcane_pressure_plate_m{mode}{on}", [((1, 0, 1, 15, height, 15), f"arcane_pressure_plate{on}")])
    register("arcane_pressure_plate", "wood", look="arcane_pressure_plate_m0")
    states("arcane_pressure_plate", {"mode": tuple(PLATE_HEIGHT), "powered": ("false", "true")},
           lambda p: f"arcane_pressure_plate_m{p['mode']}" + ("_on" if p["powered"] == "true" else ""))

    plain("arcane_bore_base", "wood", [((0, 0, 0, 16, 16, 16), "arcane_bore_base")])
    shape("arcane_bore", [((0, 0, 0, 16, 16, 16), "arcane_bore"), ((4, 4, -2, 12, 12, 0), "arcane_bore_nozzle")])
    register("arcane_bore", "wood")
    states("arcane_bore", {"facing": FACINGS}, lambda p: "arcane_bore")

    plain("arcane_pedestal", "stone", pedestal("arcane_pedestal"))
    plain("wand_recharge_pedestal", "stone", pedestal("wand_recharge_pedestal"))
    plain("runic_matrix", "stone", [((1, 0, 1, 15, 3, 15), "runic_matrix_base"), ((4, 3, 4, 12, 13, 12), "runic_matrix"),
                                    ((1, 13, 1, 15, 16, 15), "runic_matrix_base")], light=10)

    for corner in ("false", "true"):
        lean = 1 if corner == "true" else 0
        shape(f"infusion_pillar_lower_{corner}", [((2, 0, 2, 14, 2, 14), "infusion_pillar_base"),
                                                  ((5 + lean, 2, 5 + lean, 11 + lean, 16, 11 + lean), "infusion_pillar")])
        shape(f"infusion_pillar_upper_{corner}", [((5 + lean, 0, 5 + lean, 11 + lean, 12, 11 + lean), "infusion_pillar"),
                                                  ((3 + lean, 12, 3 + lean, 13 + lean, 14, 13 + lean), "infusion_pillar_base")])
    register("infusion_pillar", "stone", item=False)
    states("infusion_pillar", {"half": ("lower", "upper"), "corner": ("false", "true")},
           lambda p: f"infusion_pillar_{p['half']}_{p['corner']}")

    plain("compound_recharge_focus", "stone", [((3, 0, 3, 13, 6, 13), "compound_recharge_focus"),
                                               ((5, 6, 5, 11, 12, 11), "compound_recharge_focus_core"),
                                               ((1, 12, 1, 15, 16, 15), "compound_recharge_focus")])
    for name in ("node_stabilizer", "advanced_node_stabilizer", "node_transducer"):
        plain(name, "stone", [((3, 0, 3, 13, 13, 13), name), ((0, 6, 6, 3, 10, 10), "node_piston"),
                              ((13, 6, 6, 16, 10, 10), "node_piston"), ((6, 6, 0, 10, 10, 3), "node_piston"),
                              ((6, 6, 13, 10, 10, 16), "node_piston"), ((5, 13, 5, 11, 15, 11), "node_piston")])

    plain("arcane_spa", "stone", [((1, 0, 1, 15, 2, 15), "arcane_spa"), ((1, 2, 1, 15, 8, 3), "arcane_spa"),
                                  ((1, 2, 13, 15, 8, 15), "arcane_spa"), ((1, 2, 3, 3, 8, 13), "arcane_spa"),
                                  ((13, 2, 3, 15, 8, 13), "arcane_spa"), ((3, 2, 3, 13, 4, 13), "arcane_spa_water")])
    plain("focal_manipulator", "stone", [((2, 0, 2, 14, 4, 14), "focal_manipulator"),
                                         ((6, 4, 6, 10, 10, 10), "focal_manipulator_arm"),
                                         ((3, 10, 3, 13, 14, 13), "focal_manipulator")])

    for part, legs in (("left", (0, 2)), ("right", (14, 16))):
        x0, x1 = legs
        parts = [((0, 12, 0, 16, 14, 16), "research_table_top"), ((x0, 0, 0, x1, 12, 2), "research_table_leg"),
                 ((x0, 0, 14, x1, 12, 16), "research_table_leg")]
        if part == "left":
            parts += [((3, 14, 4, 10, 14.5, 12), "research_table_paper"), ((11, 14, 5, 13, 16, 8), "research_table_ink")]
        shape(f"research_table_{part}", parts)
    register("research_table", "wood", item=False)
    states("research_table", {"facing": HORIZ, "part": ("left", "right")}, lambda p: f"research_table_{p['part']}")

    plain("deconstruction_table", "wood", [((0, 13, 0, 16, 16, 16), "deconstruction_table_top"),
                                           ((0, 0, 0, 2, 13, 2), "deconstruction_table_leg"),
                                           ((14, 0, 0, 16, 13, 2), "deconstruction_table_leg"),
                                           ((0, 0, 14, 2, 13, 16), "deconstruction_table_leg"),
                                           ((14, 0, 14, 16, 13, 16), "deconstruction_table_leg")])

    shape("hungry_chest", [((1, 0, 1, 15, 10, 15), "hungry_chest"), ((1, 10, 1, 15, 14, 15), "hungry_chest_lid")])
    register("hungry_chest", "wood")
    states("hungry_chest", {"facing": FACINGS}, lambda p: "hungry_chest")

    block("arcane_door", "stone", 15.0, 999.0, sounds=METAL_SOUND, tool="pickaxe")
    for half, tex in (("lower", "arcane_door_bottom"), ("upper", "arcane_door_top")):
        for opened in ("false", "true"):
            for hinge in ("left", "right"):
                box = (0, 0, 6, 16, 16, 10) if opened == "false" else ((0, 0, 0, 3, 16, 16) if hinge == "left" else (13, 0, 0, 16, 16, 16))
                shape(f"arcane_door_{half}_{opened}_{hinge}", [(box, tex)])
    states("arcane_door", {"facing": HORIZ, "half": ("lower", "upper"), "hinge": ("left", "right"), "open": ("false", "true")},
           lambda p: f"arcane_door_{p['half']}_{p['open']}_{p['hinge']}")
    held("arcane_door", "block/arcane_door_lower_false_left")
    self_loot("arcane_door")

    plain("arcane_levitator", "stone", [((2, 0, 2, 14, 3, 14), "arcane_levitator"),
                                        ((4, 3, 4, 12, 9, 12), "arcane_levitator_emitter"),
                                        ((1, 9, 1, 15, 11, 15), "arcane_levitator")], hardness=2.5, resistance=15.0)

    for name in ("magic_mirror", "essentia_mirror"):
        shape(name, [((0, 14, 0, 16, 16, 2), f"{name}_frame"), ((0, 0, 0, 16, 2, 2), f"{name}_frame"),
                     ((0, 2, 0, 2, 14, 2), f"{name}_frame"), ((14, 2, 0, 16, 14, 2), f"{name}_frame"),
                     ((2, 2, 0, 14, 14, 1), f"{name}_glass")])
        block(name, "glass", 1.0, 10.0, sounds=GLASS_SOUND)
        states(name, {"facing": FACINGS}, lambda p, n=name: n)
        held(name, f"block/{name}")
        self_loot(name)

    shape("old_urn", [((4, 0, 4, 12, 2, 12), "old_urn"), ((3, 2, 3, 13, 12, 13), "old_urn"),
                      ((5, 12, 5, 11, 14, 11), "old_urn"), ((4, 14, 4, 12, 15, 12), "old_urn")])
    block("old_urn", "stone", 0.15, 0.0, sounds=STONE)
    blockstate("old_urn", {"": ("old_urn", {})})
    held("old_urn", "block/old_urn")

    block("abandoned_crate", "oak_planks", 0.15, 0.0, sounds=WOOD, tool="axe")
    for rarity in ("0", "1", "2"):
        shape(f"abandoned_crate_{rarity}", [((1, 0, 1, 15, 14, 15), f"abandoned_crate_{rarity}"),
                                           ((0, 14, 0, 16, 16, 16), f"abandoned_crate_{rarity}")])
    states("abandoned_crate", {"rarity": ("0", "1", "2")}, lambda p: f"abandoned_crate_{p['rarity']}")
    held("abandoned_crate", "block/abandoned_crate_0")

    for name in [f"{c}_thaumic_banner" for c in COLOURS] + ["crimson_cult_banner"]:
        shape(name, [((7, 0, 7, 9, 16, 9), "banner_pole"), ((3, 6, 7, 13, 16, 8), name)])
        shape(f"{name}_wall", [((3, 4, 0, 13, 16, 1), name)])
        block(name, "oak_planks", 2.5, 10.0, sounds=WOOD, tool="axe")
        variants = {f"rotation={r}": (name, {"y": 90 * (r // 4)}) for r in range(16)}
        variants.update({f"facing={f}": (f"{name}_wall", dict(FACING_ROT[f])) for f in HORIZ})
        blockstate(name, variants)
        held(name, f"block/{name}")
        self_loot(name)


def main():
    devices()
    write_tags()
    write(CONTENT.parent / "lang/devices.part.json", dict(sorted(LANG.items())))
    print(f"device blocks {sum(1 for k in LANG if k.startswith(f'block.{MOD}.'))}, textures {len(TEXTURES)}")


if __name__ == "__main__":
    main()
