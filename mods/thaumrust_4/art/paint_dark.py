import random
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import paint_blocks as pb

SHEET = pb.ROOT / "tmp/qa/tc4_dark.png"
CRUST = ["4a2a5e", "5e3478", "3a2048", "6a3f88"]
CRUST_SPECK = "a070e0"
SOIL = ["3e2448", "4a2c56", "32203c"]
FIBRE = ["6a3a80", "7a4a90", "5a2a70"]
RUNE_A = {(4, 3), (5, 3), (6, 3), (5, 4), (5, 5), (4, 6), (6, 6), (3, 8), (7, 8)}
RUNE_B = {(9, 9), (10, 10), (11, 9), (10, 11), (10, 12), (9, 13), (11, 13)}
GLYPH = (176, 112, 255)


def pick(cols, t):
    return cols[min(len(cols) - 1, int(t * len(cols)))]


def blot(seed, cols, speck=None):
    j = pb.jitter(random.Random(seed))

    def fn(x, y):
        t = j[y][x]
        return pb.col(speck if speck and t > 0.93 else pick(cols, t))
    return fn


def edged(fn, f=0.7):
    def out(x, y):
        c = fn(x, y)
        return pb.shade(c, f) if x in (0, 15) or y in (0, 15) else c
    return out


def glyph(fn, pts):
    def out(x, y):
        return GLYPH if (x, y) in pts else fn(x, y)
    return out


def alpha(fn, a):
    def out(x, y):
        return (*fn(x, y), a)
    return out


def fibre_fn(seed, cols):
    j = pb.jitter(random.Random(seed))

    def fn(x, y):
        if y < 6 or (x * 3 + y * 5 + seed) % 5 > 1:
            return None
        return pb.col(pick(cols, j[y][x]))
    return fn


def stalk_fn(seed, cap):
    j = pb.jitter(random.Random(seed))

    def fn(x, y):
        if y < 6 or not 6 <= x <= 9:
            return None
        if cap and y < 9:
            return pb.col(cap)
        return pb.col(pick(FIBRE, j[y][x]))
    return fn


def pod_fn(stage, seed):
    j = pb.jitter(random.Random(seed))
    top = 15 - (3 + stage)
    r = 1.2 + 0.45 * stage

    def fn(x, y):
        if (x - 7.5) ** 2 + (y - top) ** 2 <= r * r:
            return pb.col(pick(["5f7fe0", "8fb0ff", "4a60c0"], j[y][x]))
        if 7 <= x <= 8 and top <= y <= 15:
            return pb.col("3f6a3a")
        return None
    return fn


def tiles():
    out = {
        "infernal_furnace": blot(31, ["4a2a1a", "5a3020", "3a1e12"], speck="ff8030"),
        "warded_stone": glyph(pb.stone_fn(32, pb.ANC), {(x, 8) for x in range(3, 13)}),
        "portable_hole": edged(blot(33, ["0a0a14", "14101e", "1a1428"], speck="b070ff"), 1.6),
        "crusted_taint": blot(34, CRUST, speck=CRUST_SPECK),
        "tainted_soil": blot(35, SOIL, speck="7a3fa0"),
        "fibrous_taint": fibre_fn(36, FIBRE),
        "tainted_grass": fibre_fn(37, ["5a3a70", "6a4a80", "4a2a60"]),
        "tainted_plant": fibre_fn(38, ["7a3a90", "8a4aa0", "6a2a80"]),
        "spore_stalk": stalk_fn(39, None),
        "spore_stalk_mature": stalk_fn(40, "c070ff"),
        "eldritch_altar": glyph(edged(pb.stone_fn(41, pb.OBS)), RUNE_A),
        "eldritch_obelisk": glyph(edged(pb.stone_fn(42, pb.OBS)), {(7, y) for y in range(2, 14)}),
        "eldritch_capstone": glyph(edged(pb.stone_fn(43, pb.OBS)), RUNE_B),
        "glowing_crusted_stone": blot(44, CRUST, speck="d090ff"),
        "glyphed_stone": glyph(pb.stone_fn(45, pb.OBS), RUNE_A),
        "ancient_doorway": glyph(pb.stone_fn(46, pb.ANC), {(x, y) for x in (1, 14) for y in range(16)}),
        "ancient_locking_mechanism": glyph(pb.stone_fn(47, pb.METAL), RUNE_B),
        "crusted_opening": blot(48, CRUST, speck=CRUST_SPECK),
        "runed_stone": glyph(pb.stone_fn(49, pb.OBS), RUNE_B),
        "eldritch_portal": blot(50, ["0c0814", "1a1030", "080510"]),
        "flux_goo_all": blot(51, ["7a2fb0", "8a3fc0", "5a1f90"]),
        "flux_gas_all": alpha(blot(52, ["b070e0", "c080f0", "9a60d0"]), 150),
        "purifying_fluid_all": blot(53, ["c8f0ff", "a8e0ff", "e0f8ff"]),
        "liquid_death_all": blot(54, ["2a1a3a", "3a0f3a", "1a1a1a"], speck="6a2a6a"),
    }
    for stage in range(8):
        out[f"mana_pod_{stage}"] = pod_fn(stage, 60 + stage)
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
