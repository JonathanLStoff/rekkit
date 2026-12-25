"""Crop facts: planting with an unknown seed, growth, water and nutrient drain, weed spread, crossing, weed-ex, and the
cropmatron's scan and fertilizer. A crop keeps its state as the Plant struct does (src/crops/plant.rs)."""

from gen_steps import became, check, put, saved, sees, test, wait
from scenario_text import attr, item

FARM = "minecraft:farmland"
SEED = "{growth:7,gain:6,resistance:5,scan:4}"
WEED_EX_CROPS = list(range(0, 24, 2))


def plant_at(x, card="wheat", size=1, y=0, z=0, **state):
    """A crop at `x` on farmland, its saved state as the crop block keeps it."""
    plant = {"card": card, "size": size, "growth": 1, "gain": 1, "resistance": 1, **state}
    return [put(x, y - 1, z, FARM), put(x, y, z, "crop", state=saved(plant))]


def field(name, key, at=(0, 0, 0)):
    """A number of the crop's stored state at `at`, saved as `name`."""
    return {"ctl": ["command", "data get block {x} {y} {z}"], "at": list(at),
            "save": {"name": name, "regex": rf"[^_a-z]{key}\W+(-?\d+)"}}


def weakened(x):
    """Weed-ex on the crop at `x` twice (50, then 100 with the 1 in 5 roll); its resistance is saved as `r<x>`."""
    return [{"use": item("weed_ex"), "on": [x, 0, 0]}, wait(2), {"use": item("weed_ex"), "on": [x, 0, 0]}, wait(2),
            field(f"r{x}", "resistance", at=(x, 0, 0))]


WEED_EX = [plant_at(x, size=4, growth=31, gain=31, resistance=31, ex=0) for x in WEED_EX_CROPS]
WEED_EX_SUM = " + ".join(f"$r{x}" for x in WEED_EX_CROPS)

SCENARIOS = {
    "crop": [
        test("right-click plants a seed on farmland (not shown: left-click picks, cropnalyzer scan)", 2,
             [attr("crop", "right-click plants a seed or fertilizer")], put(0, -1, 0, FARM), put(0, 0, 0, "minecraft:air"),
             {"give": f"{item('unknown_seeds')}[custom_data={SEED}]", "count": 1},
             {"hold": f"{item('unknown_seeds')}[custom_data={SEED}]"}, {"use": item("unknown_seeds"), "on": [0, -1, 0]},
             wait(5), became(0, 0, 0, "industrialcraft_2:crop")),
        test("a crop with growth 31 gains growth points each tick (not shown: the exact 3 to 9 roll and the scaling)", 3,
             [attr("crop", "grows by 3 to 9")], plant_at(0, growth=31, water=200, nutrients=200),
             field("g0", "growth_points"), wait(1200), field("g1", "growth_points"), check("$g1 != $g0")),
        test("water and nutrients each drop 1 per crop tick", 3,
             [attr("crop", "water and nutrients each drop")], plant_at(0, water=200, nutrients=200),
             field("w0", "water"), field("n0", "nutrients"), wait(2560), field("w1", "water"), field("n1", "nutrients"),
             check("abs($w0 - $w1 - 10) <= 1"), check("abs($n0 - $n1 - 10) <= 1")),
        test("a weed spreads to a neighbour farmland (not shown: the exact 1 in 50 roll)", 3,
             [attr("crop", "a weed spreads")], put(1, -1, 0, FARM), put(1, 0, 0, "minecraft:air"), plant_at(0, card="weed", size=1, growth=0),
             wait(12000), became(1, 0, 0, "industrialcraft_2:crop")),
        test("a bare upgraded spot between two size-4 wheat crops crosses into a crop (not shown: the ratio)", 4,
             [attr("crop", "crosses with a neighbour crop")], plant_at(-1, size=4), plant_at(1, size=4),
             put(0, -1, 0, FARM), put(0, 0, 0, "crop", state=saved({"card": None, "size": 1, "upgraded": True})),
             wait(2000), sees(0, 0, 0, r"card\W+[a-mo-z]")),
    ],
    "unknown_seeds": [
        test("unknown seeds plant a size-1 crop with their stats (not shown: the tooltip at scan 4)", 2,
             [attr("unknown_seeds", "right-click a crop to plant")], put(0, -1, 0, FARM),
             {"give": f"{item('unknown_seeds')}[custom_data={SEED}]", "count": 1},
             {"hold": f"{item('unknown_seeds')}[custom_data={SEED}]"}, {"use": item("unknown_seeds"), "on": [0, -1, 0]},
             wait(5), sees(0, 0, 0, r"\bsize\W+1\b"), sees(0, 0, 0, r"\bgrowth\W+7\b"), sees(0, 0, 0, r"\bgain\W+6\b"),
             sees(0, 0, 0, r"\bresistance\W+5\b")),
    ],
    "hydration_cell": [
        test("hydration cell fills a crop's water up to 200 (not shown: the cropmatron's 180)", 2,
             [attr("hydration_cell", "right-click a crop to add water up to 200")], plant_at(0, water=150),
             {"give": item("hydration_cell"), "count": 1}, {"hold": item("hydration_cell")},
             {"use": item("hydration_cell"), "on": [0, 0, 0]}, wait(5), sees(0, 0, 0, r"\bwater\W+200\b")),
        test("hydration cell has max damage 10000", 2, [attr("hydration_cell", "10000 damage")],
             {"give": item("hydration_cell"), "count": 1}, {"hold": item("hydration_cell")},
             {"ctl": ["inventory"], "expect": r"max_damage\W+10000\b"}),
    ],
    "weed_ex": [
        test("a 1 in 3 roll weakens a weed with 75 or more (not shown: the 1 in 5 by hand, tested over 12 crops)", 2,
             [attr("weed_ex", "a 1 in 3 roll")], WEED_EX, {"give": item("weed_ex"), "count": 24}, {"hold": item("weed_ex")},
             [weakened(x) for x in WEED_EX_CROPS], check(f"{WEED_EX_SUM} < {31 * len(WEED_EX_CROPS)}"), area=[26, 4]),
    ],
    "fertilizer": [
        test("the cropmatron adds 90 nutrients to the crop it scans (not shown: nothing)", 2,
             [attr("fertilizer", "the cropmatron adds 90")],
             put(0, 0, 0, "crop_matron", energy=1000, Items=f"[{{Slot:0b,id:\"{item('fertilizer')}\",count:1}}]"),
             plant_at(-3, y=-1, z=-4, nutrients=0), wait(3), field("n", "nutrients", at=(-3, -1, -4)),
             check("$n >= 85"), check("$n <= 90")),
    ],
    "crop_matron": [
        test("the cropmatron scans one spot a tick for 1 EU (not shown: the feed)", 3,
             [attr("crop_matron", "scans a 9 x 3 x 9")], put(0, 0, 0, "crop_matron", energy=1000),
             wait(40), {"ctl": ["command", "data get block {x} {y} {z}"], "at": [0, 0, 0],
                        "save": {"name": "e1", "regex": r"energy\D+(\d+)"}},
             check("1000 - $e1 >= 30"), check("1000 - $e1 <= 50")),
        test("the cropmatron adds 90 fertilizer nutrients to the crop it scans (not shown: hydration to 180 and weed-ex)", 3,
             [attr("crop_matron", "fertilizer (+90 nutrients)"), attr("fertilizer", "the cropmatron adds 90")],
             put(0, 0, 0, "crop_matron", energy=1000, Items=f"[{{Slot:0b,id:\"{item('fertilizer')}\",count:1}}]"),
             plant_at(-3, y=-1, z=-4, nutrients=0), wait(3), field("n", "nutrients", at=(-3, -1, -4)),
             check("$n >= 85"), check("$n <= 90")),
    ],
}
