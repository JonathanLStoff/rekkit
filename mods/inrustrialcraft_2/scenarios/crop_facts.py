"""Crop facts: planting with an unknown seed, growth, water and nutrient drain, weed spread, crossing, weed-ex, and the
cropmatron's scan and fertilizer. A crop keeps its state as the Plant struct does (src/crops/plant.rs)."""

from gen_steps import check, put, saved, sees, test, wait
from scenario_text import attr, item
from scenarios.tools import clock

FARM = "minecraft:farmland"
SEED = '{id:"wheat",growth:7,gain:6,resistance:5,scan:4}'
#: The tooltip's stat lines (below its title, which also changes with the scan), for a cursor on hotbar slot 1 at GUI 16,150:
#: x 28-150 and y 149-190 GUI px, boxed with the GUI's centred mapping (see generators.GUI_80_45) for 1280x720 and 1920x1080.
SEED_TIP = [0.34, 0.74, 0.66, 0.96]
# A seed plants only into a bare crop block it is clicked on (ItemCropSeed#a), and only one that carries a card id.
# A fresh crop keeps humidity, nutrients and air at -1: the getters sample them on first read (TileEntityCrop#getHumidity).
BARE = {"card": None, "size": 0}
def bare_crop():
    return put(0, 0, 0, "crop", state=saved(BARE))
WEED_EX_CROPS = list(range(0, 24, 2))
# Farmland with no water within 4 blocks dries and turns to dirt, which breaks the crop above: a water source keeps it wet.
WET_FARM = "minecraft:farmland[moisture=7]"
WATER = put(2, -1, 0, "minecraft:water")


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
    # The player stands 1.5 blocks in front of each crop (in the test's own coordinates, not relative to the last spot).
    # Planted right before: farmland without water dries while the other crops have their turn.
    return [plant_at(x, size=4, growth=31, gain=31, resistance=31, ex=0), put(x, -1, 0, WET_FARM), {"tp": [x, 0, -1.5]}, {"use": item("weed_ex"), "on": [x, 0, 0]}, wait(2), {"use": item("weed_ex"), "on": [x, 0, 0]}, wait(2),
            field(f"r{x}", "resistance", at=(x, 0, 0))]


WEED_EX_SUM = " + ".join(f"$r{x}" for x in WEED_EX_CROPS)

def seed_tooltip():
    """The seed bag's tooltip at scan 4 gives its stat lines; the same bag at scan 0 shows none. The cursor is put on the bag's
    slot by a click that picks it up and one that puts it back."""
    def bag(scan):
        return [{"command": "clear @s"}, {"give": item("unknown_seeds") + "[custom_data=" + SEED.replace("scan:4", f"scan:{scan}") + "]", "count": 1},
                wait(5), {"ctl": ["open-inventory"]}, wait(5), {"click_slot": 36}, wait(2), {"click_slot": 36}, wait(5)]
    return test("at scan 4 the seed bag's tooltip shows growth, gain and resistance (not shown: the numbers)", 2,
                [attr("unknown_seeds", "at scan 4")], bag(0), {"photo": "scan0"}, {"key": "escape"}, wait(5),
                bag(4), {"expect_photo": {"name": "scan4", "diff_from": "scan0", "region": SEED_TIP}}, {"key": "escape"})


SCENARIOS = {
    "crop": [
        test("right-click plants a seed on farmland (not shown: left-click picks, cropnalyzer scan)", 2,
             [attr("crop", "right-click plants a seed or fertilizer")], put(0, -1, 0, WET_FARM), WATER, bare_crop(),
             {"hold": f"{item('unknown_seeds')}[custom_data={SEED}]"}, {"interact": [0, 0, 0], "keep": True},
             wait(5), sees(0, 0, 0, r"card\W+wheat")),
        test("a crop with growth 31 gains growth points each tick (not shown: the exact 3 to 9 roll and the scaling)", 3,
             [attr("crop", "grows by 3 to 9")], {"command": "time set day"}, plant_at(0, growth=31, water=200, nutrients=200), put(0, -1, 0, WET_FARM), WATER,
             field("g0", "growth_points"), wait(1200), field("g1", "growth_points"), check("$g1 != $g0")),
        test("water and nutrients each drop 1 per crop tick", 3,
             [attr("crop", "water and nutrients each drop")], plant_at(0, water=200, nutrients=200),
             field("w0", "water"), field("n0", "nutrients"), wait(2560), field("w1", "water"), field("n1", "nutrients"),
             check("abs($w0 - $w1 - 10) <= 1"), check("abs($n0 - $n1 - 10) <= 1")),
        test("a weed spreads to a neighbour farmland (not shown: the exact 1 in 50 roll)", 3,
             [attr("crop", "a weed spreads")], # It goes west or north only; at growth 31 it tries on two cycles in three (TileEntityCrop.java:167-186).
             put(-1, -1, 0, WET_FARM), put(-1, 0, 0, "crop", state=saved(BARE)), plant_at(0, card="weed", size=1, growth=31),
             put(0, -1, 0, WET_FARM), WATER, wait(9000), sees(-1, 0, 0, r"card\W+weed"), sees(-1, 0, 0, r"\bgrowth\W+31\b")),
        test("a bare upgraded spot between two size-4 wheat crops crosses into a crop (not shown: the ratio)", 4,
             [attr("crop", "crosses with a neighbour crop")], plant_at(-1, size=4), plant_at(1, size=4),
             put(-1, -1, 0, WET_FARM), put(0, -1, 0, WET_FARM), put(1, -1, 0, WET_FARM), WATER, put(0, 0, 0, "crop", state=saved({"card": None, "size": 1, "upgraded": True})),
             wait(2000), sees(0, 0, 0, r"card\W+[a-mo-z]")),
    ],
    "unknown_seeds": [
        seed_tooltip(),
        test("unknown seeds plant a size-1 crop with their stats (not shown: the tooltip at scan 4)", 2,
             [attr("unknown_seeds", "right-click a crop to plant")], put(0, -1, 0, FARM), bare_crop(),
             {"give": f"{item('unknown_seeds')}[custom_data={SEED}]", "count": 1},
             {"hold": f"{item('unknown_seeds')}[custom_data={SEED}]"}, {"use": item("unknown_seeds"), "on": [0, 0, 0]},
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
             [attr("weed_ex", "a 1 in 3 roll")], {"give": item("weed_ex"), "count": 24}, {"hold": item("weed_ex")},
             [weakened(x) for x in WEED_EX_CROPS], check(f"{WEED_EX_SUM} < {31 * len(WEED_EX_CROPS)}"), area=[26, 4]),
    ],
    "fertilizer": [
        test("the cropmatron adds 90 nutrients to the crop it scans (not shown: nothing)", 2,
             [attr("fertilizer", "the cropmatron adds 90")],
             *plant_at(-3, y=-1, z=-4, nutrients=0),
             put(0, 0, 0, "crop_matron", energy=1000, Items=f"[{{Slot:0b,id:\"{item('fertilizer')}\",count:1}}]"), wait(3),
             field("n", "nutrients", at=(-3, -1, -4)),
             check("$n >= 85"), check("$n <= 90")),
    ],
    "crop_matron": [
        test("the cropmatron scans one spot a tick for 1 EU (not shown: the feed)", 3,
             [attr("crop_matron", "scans a 9 x 3 x 9")], clock("t0"), put(0, 0, 0, "crop_matron", energy=1000),
             wait(40), clock("t1"), {"ctl": ["command", "data get block {x} {y} {z}"], "at": [0, 0, 0],
                                     "save": {"name": "e1", "regex": r"energy\D+(\d+)"}},
             check("1000 - $e1 <= $t1 - $t0 + 5"), check("1000 - $e1 >= $t1 - $t0 - 5")),
        test("the cropmatron adds 90 fertilizer nutrients to the crop it scans (not shown: hydration to 180 and weed-ex)", 3,
             [attr("crop_matron", "fertilizer (+90 nutrients)"), attr("fertilizer", "the cropmatron adds 90")],
             *plant_at(-3, y=-1, z=-4, nutrients=0),
             put(0, 0, 0, "crop_matron", energy=1000, Items=f"[{{Slot:0b,id:\"{item('fertilizer')}\",count:1}}]"), wait(3),
             field("n", "nutrients", at=(-3, -1, -4)),
             check("$n >= 85"), check("$n <= 90")),
    ],
}
