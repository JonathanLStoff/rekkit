import sys
import random
from pathlib import Path

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))

import paint_blocks as pb
from paint_blocks import METAL, STONE, col, mix, paint, planks_fn, shade, stone_fn, vnoise, jitter

ROOT = pb.ROOT
SHEET = ROOT / "tmp/qa/tc4_alchemy.png"


def metal(seed, base, trim=None):
    rng = random.Random(seed)
    n = vnoise(rng, 4)
    j = jitter(rng)
    b = col(base)

    def fn(x, y):
        t = 0.8 + 0.3 * n[y][x] + 0.1 * j[y][x]
        c = tuple(max(0, min(255, round(v * t))) for v in b)
        if x in (0, 15) or y in (0, 15):
            c = shade(c, 0.6)
        if trim and x in (7, 8) and 4 <= y <= 11:
            c = col(trim)
        return c

    return fn


def glass(tint, alpha=90):
    def fn(x, y):
        edge = x in (0, 15) or y in (0, 15)
        hl = (x + y) % 9 == 3
        c = mix(tint, "ffffff", 0.5 if hl else 0.0)
        return (*c, 200 if edge else (160 if hl else alpha))

    return fn


def crystal(seed):
    rng = random.Random(seed)
    j = jitter(rng)

    def fn(x, y):
        t = 0.7 + 0.5 * (1 - y / 15) + 0.1 * j[y][x]
        c = tuple(max(0, min(255, round(v * t))) for v in col("8a4fd0"))
        return c

    return fn


def front(seed, lit):
    base = stone_fn(seed, STONE)
    fire = col("e8602a") if lit else col("2a2a2e")

    def fn(x, y):
        if 4 <= x <= 11 and 6 <= y <= 12:
            return fire if (x + y) % 3 else shade(fire, 0.7)
        return base(x, y)

    return fn


def vent(seed, base, dot):
    rng = random.Random(seed)
    b = metal(seed, base)

    def fn(x, y):
        if x % 4 == 2 and y % 4 == 2:
            return col(dot)
        return b(x, y)

    return fn


def grate(opened):
    b = metal(11, "6a6488")

    def fn(x, y):
        if not opened:
            return b(x, y)
        if x % 4 in (0, 1) or y % 4 in (0, 1):
            return b(x, y)
        return None

    return fn


def leather(seed):
    rng = random.Random(seed)
    j = jitter(rng)

    def fn(x, y):
        t = 0.8 + 0.3 * j[y][x]
        return tuple(max(0, min(255, round(v * t))) for v in col("8a5a3a"))

    return fn


def tiles():
    out = {
        "crucible": metal(1, "5a5470", "a09070"),
        "arcane_alembic": metal(2, "6a6488", "c8a040"),
        "alchemical_construct": metal(3, "4f4a66"),
        "advanced_alchemical_construct": metal(4, "5a5470", "40a0c0"),
        "alchemical_furnace_front_off": front(5, False),
        "alchemical_furnace_front_on": front(5, True),
        "alchemical_furnace_side": stone_fn(6, STONE),
        "thaumatorium": metal(7, "3d4a3a", "60c060"),
        "mnemonic_matrix": metal(8, "4a3a66", "b060ff"),
        "jar_warded": glass("c8d8e8"),
        "jar_void": glass("2a1a3a", 160),
        "jar_brain": glass("e0a0b0"),
        "jar_node": glass("7fd0ff"),
        "essentia_tube": metal(9, "6a6488", "c8a040"),
        "filtered_essentia_tube": metal(9, "6a6488", "40a0c0"),
        "restricted_essentia_tube": metal(9, "6a6488", "c04040"),
        "directional_essentia_tube": metal(9, "6a6488", "40c060"),
        "essentia_buffer": metal(10, "8a8a94", "e0e0e0"),
        "essentia_valve_open": metal(12, "6a6488", "40c060"),
        "essentia_valve_closed": metal(12, "6a6488", "c04040"),
        "essentia_reservoir": metal(13, "5a6a7a", "d0d0e0"),
        "alchemical_centrifuge": metal(14, "4f5a66", "c8a040"),
        "essentia_crystallizer": metal(15, "4a4a5e", "8a4fd0"),
        "essentia_crystal": crystal(16),
        "advanced_alchemical_furnace": stone_fn(17, STONE),
        "advanced_alchemical_furnace_tank": metal(18, "5a6a7a", "e8602a"),
        "arcane_bellows_plank": planks_fn(19, ["8a6a3e", "7a5a32", "9a7a4a"]),
        "arcane_bellows_bag": leather(20),
        "item_grate": grate(True),
        "item_grate_closed": grate(False),
        "flux_scrubber_front": vent(21, "4a3a66", "b060ff"),
        "flux_scrubber_side": metal(22, "4a3a66"),
    }
    return [(name, paint(fn)) for name, fn in out.items()]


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
