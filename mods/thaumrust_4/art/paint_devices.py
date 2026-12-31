import random
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import paint_alchemy as pa
import paint_blocks as pb

SHEET = pb.ROOT / "tmp/qa/tc4_devices.png"
WOOD = ["8a6a3e", "7a5a32", "9a7a4a"]
WOOD_LIT = ["c08a3e", "b07a32", "d09a4a"]
WOOD_DARK = ["5e4526", "4f3a20", "6e5030"]
COLOURS = tuple(pb.WAX)


def tint(c, seed, edge=0.7, grain=0.12):
    j = pb.jitter(random.Random(seed))

    def fn(x, y):
        f = edge if x in (0, 15) or y in (0, 15) else 1.0
        return pb.shade(c, f * (1 - grain + 2 * grain * j[y][x]))
    return fn


def facet(c, seed):
    j = pb.jitter(random.Random(seed))
    base = pb.col(c)

    def fn(x, y):
        band = (x + 2 * y) // 6 % 3
        f = (0.7, 1.0, 1.25)[band] * (0.9 + 0.2 * j[y][x])
        if x in (0, 15) or y in (0, 15):
            f *= 0.65
        return tuple(max(0, min(255, round(v * f))) for v in base)
    return fn


def cloth(c, seed):
    j = pb.jitter(random.Random(seed))
    base = pb.col(c)

    def fn(x, y):
        f = 1.0 - 0.1 * (x % 4 == 0) - 0.3 * (x in (0, 15) or y in (0, 15)) + 0.15 * (j[y][x] - 0.5)
        return tuple(max(0, min(255, round(v * f))) for v in base)
    return fn


def tiles():
    out = {
        "vis_charge_relay": pa.metal(1, "5a6a7a", "40c0ff"),
        "vis_relay": pa.metal(2, "4f5a66", "40c0ff"),
        "vis_relay_crystal": facet("8a4fd0", 3),
        "arcane_lamp": pa.metal(4, "6a5a3a", "f0c040"),
        "arcane_lamp_lit": pa.metal(5, "8a7a4a", "fff0a0"),
        "lamp_of_growth": pa.metal(6, "3f6a3a", "60d060"),
        "lamp_of_growth_lit": pa.metal(7, "5a8a4a", "a0ffa0"),
        "lamp_of_fertility": pa.metal(8, "6a3f5a", "f080b0"),
        "lamp_of_fertility_lit": pa.metal(9, "8a5a7a", "ffb0d0"),
        "lamp_nozzle": pa.metal(10, "4a4a5e", "8a8aa0"),
        "arcane_ear": pb.planks_fn(11, WOOD),
        "arcane_ear_powered": pb.planks_fn(12, WOOD_LIT),
        "arcane_pressure_plate": pb.planks_fn(13, WOOD),
        "arcane_pressure_plate_on": pb.planks_fn(14, WOOD_LIT),
        "arcane_bore_base": pb.planks_fn(15, WOOD_DARK),
        "arcane_bore": pb.planks_fn(16, WOOD),
        "arcane_bore_nozzle": pa.metal(17, "5a4a3a", "c08040"),
        "arcane_pedestal": pb.stone_fn(18, pb.ANC),
        "wand_recharge_pedestal": pb.stone_fn(19, pb.ROCK),
        "runic_matrix": pb.stone_fn(20, pb.CRUST),
        "runic_matrix_base": pb.stone_fn(21, pb.OBS),
        "infusion_pillar": pb.stone_fn(22, pb.ANC),
        "infusion_pillar_base": pb.stone_fn(23, pb.ROCK),
        "compound_recharge_focus": pb.stone_fn(24, pb.STONE),
        "compound_recharge_focus_core": facet("40c0ff", 25),
        "node_stabilizer": pa.metal(26, "5a5a6a", "40c0ff"),
        "advanced_node_stabilizer": pa.metal(27, "4f4a66", "c080ff"),
        "node_transducer": pa.metal(28, "5a6a5a", "80ff80"),
        "node_piston": pa.metal(29, "7a7a86"),
        "arcane_spa": pb.stone_fn(30, pb.STONE),
        "arcane_spa_water": tint("3c7ee0", 31, edge=1.0, grain=0.2),
        "focal_manipulator": pb.stone_fn(32, pb.ROCK),
        "focal_manipulator_arm": pa.metal(33, "6a5a4a", "e8a040"),
        "research_table_top": pb.planks_fn(34, WOOD_LIT),
        "research_table_leg": pb.planks_fn(35, WOOD_DARK),
        "research_table_paper": tint("ece2c0", 36, edge=0.8, grain=0.06),
        "research_table_ink": facet("3a3f7a", 37),
        "deconstruction_table_top": pb.planks_fn(38, WOOD),
        "deconstruction_table_leg": pb.planks_fn(39, WOOD_DARK),
        "hungry_chest": pb.planks_fn(40, ["7a4a6a", "6a3f5c", "8a5a7a"]),
        "hungry_chest_lid": pb.planks_fn(41, ["8a5a7a", "7a4a6a", "9a6a8a"]),
        "arcane_door_bottom": pb.stone_fn(42, pb.ANC),
        "arcane_door_top": pb.stone_fn(43, pb.ANC),
        "arcane_levitator": pa.metal(44, "4a5a6a", "a0d8ff"),
        "arcane_levitator_emitter": pa.metal(45, "6a7a8a", "e0f4ff"),
        "magic_mirror_frame": pa.metal(46, "7a6a3a", "e0c060"),
        "magic_mirror_glass": facet("c8dcf0", 47),
        "essentia_mirror_frame": pa.metal(48, "4a4a5e", "8a4fd0"),
        "essentia_mirror_glass": facet("b8a0e0", 49),
        "old_urn": pb.stone_fn(50, ["8a5a3a", "9a6a44", "7a4a2e", "a87a50"]),
        "abandoned_crate_0": pb.planks_fn(51, WOOD),
        "abandoned_crate_1": pb.planks_fn(52, ["6a7a8a", "5a6a7a", "7a8a9a"]),
        "abandoned_crate_2": pb.planks_fn(53, ["c8a040", "b89030", "d8b050"]),
        "banner_pole": pa.metal(54, "6a6a70", "8a8a90"),
        "crimson_cult_banner": cloth("7a1a2a", 55),
    }
    for i, c in enumerate(COLOURS):
        out[f"{c}_thaumic_banner"] = cloth(pb.WAX[c], 60 + i)
    return [(name, pb.paint(fn)) for name, fn in out.items()]


def main():
    items = tiles()
    pb.TEX.mkdir(parents=True, exist_ok=True)
    for name, im in items:
        im.save(pb.TEX / f"{name}.png")
    pb.SHEET = SHEET
    pb.sheet(items)
    print(len(items), "tiles")


if __name__ == "__main__":
    main()
