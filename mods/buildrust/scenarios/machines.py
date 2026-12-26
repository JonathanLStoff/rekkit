"""Tanks, liquids, the machines that dig and pump, the refinery, the laser and its tables, gears and chipsets."""

import json

from gen_lib import DATA, MOD
from gen_steps import (CHEST, COAL, POWER, became, check, crafted, holds, items, keeps, merge, put, read, saved, sees, shows, side, test, use,
                       wait, water)

LOG, PLANKS, STONE = "minecraft:oak_log", "minecraft:oak_planks", "minecraft:stone"
OIL, FUEL = f"{MOD}:oil", f"{MOD}:fuel"
SOURCE = f"{OIL}[level=0]"
WRENCH = f"{MOD}:wrench"


def shaped(name):
    """The grid of a crafting recipe of the mod."""
    recipe = json.loads((DATA / f"recipe/{name}.json").read_text(encoding="utf-8"))
    return [recipe["key"].get(cell) for row in recipe["pattern"] for cell in row.ljust(3)]


def amount(x, y, z, name, tank=0):
    return read(x, y, z, f"fluids[{tank}].Amount", name)


def opens(block, size, covers, **slots):
    """`slots`: what is seen where in its screen, as s<slot>="id"."""
    stacks = [None] * size
    for slot, item in slots.items():
        stacks[int(slot[1:])] = item
    return test("its screen shows its slots", 2, covers, put(0, 0, 0, block), merge(0, 0, 0, Items=items(*stacks)),
                {"interact": [0, 0, 0]}, [{"expect_slot": [300 + int(slot[1:]), item, "==1"]} for slot, item in slots.items()])


#: Nothing with slots is open.
NO_SCREEN = {"ctl": ["ui"], "expect": '^(?!.*"slot-)'}


def assembling(recipe, stored, *stacks, **more):
    """An assembly table that runs the recipe with this number and holds this much power."""
    state = {"planned": [{"Recipe": recipe}], "current": {"Recipe": recipe},
             "ledger": {"stored": float(stored), "recent": [0.0] * 20, "tick": 0}}
    return put(0, 0, 0, "assembly_table", state=saved(state), Items=items(*stacks), **more)


def chipset(name, recipe, mj, *stacks):
    return [test("comes off the assembly table", 2, "crafting item with its own name and texture", put(1, 0, 0, CHEST),
                 assembling(recipe, mj, *stacks), wait(20), holds(1, 0, 0, f"{MOD}:{name}"))]


def workbench(stored, block="advanced_crafting_table"):
    """An advanced crafting table with a log in its grid and one in its storage."""
    grid = [{"item_id": LOG, "count": 1}] + [None] * 8
    state = {"ledger": {"stored": float(stored), "recent": [0.0] * 20, "tick": 0}}
    return [put(0, 0, 0, block, filters=saved(grid), state=saved(state), Items=items(LOG)), wait(20)]


REDSTONE = "minecraft:redstone"
#: Bedrock, two stones and a mining well on top.
def clock(name):
    """The game time in ticks, read around a reading so that a rate is checked against the ticks that passed."""
    return {"ctl": ["command", "time query gametime"], "save": {"name": name, "regex": r"(\d+)"}}


WELL = [put(0, 0, 0, "minecraft:bedrock"), put(0, 1, 0, STONE), put(0, 2, 0, STONE), put(0, 3, 0, "mining_well", mj="1000.0f"),
        wait(100)]
DUG = [became(0, 2, 0, f"{MOD}:mining_pipe"), became(0, 1, 0, f"{MOD}:mining_pipe"), became(0, 0, 0, "minecraft:bedrock")]
#: Two blocks of oil in a stone box, and a pump on it.
POOL = [{"build": {"layers": [["SSSS", "SOOS", "SSSS"]], "key": {"S": STONE, "O": SOURCE}, "at": [0, 0, 0]}}]
QUARRY_ROOM = [16, 16, 16]
#: A quarry six blocks up, in front of a layer of stone just under its box.
QUARRY = [{"build": {"layers": [["S" * 11] * 11], "key": {"S": STONE}, "at": [1, 5, 1]}}, put(6, 7, 0, CHEST),
          put(6, 6, 0, "quarry[facing=north]", mj="6000.0f")]


def explosion_proof():
    return [put(0, 5, 0, "eternal_spring"), put(0, 6, 0, "minecraft:obsidian"),
            put(1, 5, 0, "minecraft:oak_planks"), {"summon": "minecraft:tnt", "at": [1, 6, 0], "nbt": "{fuse:1}"}, wait(20), became(0, 5, 0, f"{MOD}:eternal_spring"),
            became(1, 5, 0, "minecraft:air")]


SCENARIOS = {
    **{f"{gear}_gear": [test("is crafted", 2, "crafting item with its own name and texture",
                             crafted(f"{MOD}:{gear}_gear", shaped(f"{gear}_gear")))]
       for gear in ("wooden", "stone", "iron", "gold", "diamond")},
    "redstone_chipset": chipset("redstone_chipset", 4, 10_000, REDSTONE),
    "iron_chipset": chipset("iron_chipset", 5, 20_000, REDSTONE, "minecraft:iron_ingot"),
    "golden_chipset": chipset("golden_chipset", 6, 40_000, REDSTONE, "minecraft:gold_ingot"),
    "diamond_chipset": chipset("diamond_chipset", 7, 80_000, REDSTONE, "minecraft:diamond"),
    "pulsating_chipset": chipset("pulsating_chipset", 8, 40_000, REDSTONE, "minecraft:ender_pearl"),
    "wrench": [test("turns a machine, not when sneaking", 3,
                    "wrenchUsed runs on each use, sneak click passes through to the block", put(0, 0, 0, "refinery[facing=west]"),
                    use(WRENCH, 0, 0, 0), shows(0, 0, 0, f"{MOD}:refinery", ".*facing[^a-z]+south"), {"key": "shift", "action": "down"},
                    use(WRENCH, 0, 0, 0), {"key": "shift", "action": "up"}, shows(0, 0, 0, f"{MOD}:refinery", ".*facing[^a-z]+south"))],
    "tank": [
        test("knows a tank below it", 2, "bounds 0.125..0.875 in x and z, sheet 98 top/bottom, 96 sides, 97 when a tank is below",
             put(0, 1, 0, "tank"), wait(5), shows(0, 1, 0, f"{MOD}:tank", side("joined", False)), put(0, 0, 0, "tank"), wait(5),
             shows(0, 1, 0, f"{MOD}:tank", side("joined", True))),
        test("holds 16000 mB", 3, "holds 16000 mB", put(0, 0, 0, "tank", fluids=water(15000)),
             use("minecraft:water_bucket", 0, 0, 0), {"expect_item": ["minecraft:bucket", "==1"]}, amount(0, 0, 0, "full"),
             check("$full == 16000"), use("minecraft:water_bucket", 0, 0, 0), {"expect_item": ["minecraft:water_bucket", "==1"]},
             amount(0, 0, 0, "still"), check("$still == 16000")),
        test("a bucket fills and empties it", 4, "a bucket fills it on right-click and an empty bucket draws from it; moves liquid down",
             put(0, 0, 0, "tank"), use("minecraft:water_bucket", 0, 0, 0), amount(0, 0, 0, "held"), check("$held == 1000"),
             use("minecraft:bucket", 0, 0, 0), {"expect_item": ["minecraft:water_bucket", ">=1"]}, amount(0, 0, 0, "out"),
             check("$out == 0")),
        test("pours into the tank below", 4, "a bucket fills it on right-click and an empty bucket draws from it; moves liquid down",
             put(0, 0, 0, "tank", fluids=water(15500)), put(0, 1, 0, "tank", fluids=water(2000)), wait(40),
             amount(0, 0, 0, "below"), amount(0, 1, 0, "above"), check("$below == 16000"), check("$above == 1500")),
    ],
    "bucket_oil": [
        test("empties into the world", 2, "stack size 1, tabBuildRust, texture from the item sheet",
             use(f"{MOD}:bucket_oil", 0, -1, 0), shows(0, 0, 0, OIL, ".*level[^0-9]+0")),
        test("fills from a source", 3, "right-click on an oil source (meta 0) fills the bucket and removes the source",
             put(0, -1, 0, "minecraft:stone"), put(0, 0, 0, SOURCE), {"use": "minecraft:bucket", "on": [0, -1, 0], "face": "up"},
             wait(20), {"expect_item": [f"{MOD}:bucket_oil", "==1"]}, became(0, 0, 0, "minecraft:air")),
    ],
    "bucket_fuel": [
        test("goes into a tank", level, covers, put(0, 0, 0, "tank"), use(f"{MOD}:bucket_fuel", 0, 0, 0),
             {"expect_item": ["minecraft:bucket", "==1"]}, sees(0, 0, 0, FUEL), amount(0, 0, 0, "held"), check("$held == 1000"))
        for level, covers in [(2, "stack size 1, fuel-bucket texture"), (3, "holds 1000 mB of fuel")]],
    "fuel": [
        test("comes back out of a tank", 2, "a fuel item shown as Fuel in the language file",
             put(0, 0, 0, "tank", fluids=water(2000, FUEL)), use("minecraft:bucket", 0, 0, 0),
             {"expect_item": [f"{MOD}:bucket_fuel", "==1"]}, amount(0, 0, 0, "left"), check("$left == 1000")),
        test("burns in a combustion engine", 3, "a combustion engine burns 1000 mB at power 6.0 for 100000 ticks", put(0, 0, 1, POWER),
             put(0, 0, 0, "engine_iron", fluids=f'[{{Fluid:"{FUEL}",Amount:5000}},{{Fluid:"minecraft:water",Amount:10000}}]'),
             wait(20), sees(0, 0, 0, r"output\W+6"), amount(0, 0, 0, "before"), wait(400), amount(0, 0, 0, "after"),
             check("$before - $after >= 3"), check("$before - $after <= 6")),
    ],
    "oil": [
        test("a block can take its place", 2, "hardness 100, dims light by 3, replaceable", put(0, 0, 0, SOURCE), use(STONE, 0, -1, 0),
             became(0, 0, 0, STONE)),
        test("flows out", 2, "flows across the world with decay 0..7 per block, using the oil texture", put(3, 0, 3, SOURCE), wait(40),
             [shows(3 + n, 0, 3, OIL, f".*level[^0-9]+{n}") for n in (1, 2)], area=[10, 10]),
        test("a bucket takes its source", 3, "a bucket taken from meta 0 removes the block and returns bucket_oil",
             put(2, 0, 2, SOURCE), {"hold": "minecraft:bucket"}, {"tp": [2, 0, 0]}, {"look": [0, 30]}, {"use_item": 0.1}, wait(5), {"expect_item": [f"{MOD}:bucket_oil", "==1"]},
             shows(2, 0, 2, "minecraft:air")),
        test("stops after seven blocks", 3, "flow spreads to the lowest decay direction and stops at 8 steps", put(8, 0, 8, SOURCE),
             wait(150), became(8, 0, 15, OIL), became(8, 0, 16, "minecraft:air"), area=[18, 18]),
        test("runs to a hole", 3, "flow spreads to the lowest decay direction and stops at 8 steps",
             {"build": {"layers": [["SSSSS"] * 5, ["....."] * 5], "key": {"S": STONE}, "at": [0, 0, 0]}},
             put(4, 0, 2, "minecraft:air"), put(2, 1, 2, SOURCE), wait(25), became(3, 1, 2, OIL), became(1, 1, 2, "minecraft:air")),
    ],
    "eternal_spring": [
        test("survives an explosion", 2, "blast resistance 6000000; cannot be broken by explosions", explosion_proof(),
             area=[6, 6, 10]),
        test("makes water above it", 3, "places a fluid block above it when that cell is air",
             {"build": {"layers": [["SSS"] * 3, ["SSS", "S S", "SSS"]], "key": {"S": STONE}, "at": [0, 0, 0]}},
             put(1, 0, 1, "eternal_spring"), put(1, 1, 1, STONE), put(1, 1, 1, "minecraft:air"), wait(5),
             became(1, 1, 1, "minecraft:water")),
        # SpringPopulate (core/SpringPopulate.java:21-47) looks for bedrock only in the world's lowest five layers (y 0..4 there,
        # min_y -64 here), puts the spring one above it, and bores up from there. So a bedrock layer goes at min_y first, and
        # the spring is expected at y -63 (relative -163 from the patch's y 100).
        test("stands on the bedrock floor", 4, "world generation places springs by SpringPopulate",
             {"command": "fill ~0 -64 ~2 ~15 -64 ~17 minecraft:bedrock"},
             {"place": "feature", "id": f"{MOD}:eternal_spring", "at": [0, 0, 0]},
             {"expect_blocks": [0, -163, 0, 15, -163, 15, f"{MOD}:eternal_spring", "==1"]},
             # The bedrock again, and the spring's column of water stays below the patch (it bores up from y -62).
             {"command": "fill ~0 -64 ~2 ~15 -64 ~17 minecraft:air"}, area=[18, 18]),
    ],
    "frame": [
        test("reaches to what it joins", 2, "not a cube; collision 0.25..0.75 widens to the face of a frame or pipe neighbour",
             put(0, 0, 0, "frame"), put(1, 0, 0, "frame"), put(-1, 0, 0, STONE), wait(5), shows(0, 0, 0, f"{MOD}:frame", side("east", True)),
             shows(0, 0, 0, f"{MOD}:frame", side("west", False))),
        test("a loose one decays", 3, "meta 1 decays on a random tick with 40 percent chance", put(0, 0, 0, "frame[decaying=true]"),
             put(2, 0, 0, "frame"), {"command": "gamerule random_tick_speed 2000"}, wait(60),
             {"command": "gamerule random_tick_speed 3"}, became(0, 0, 0, "minecraft:air"), became(2, 0, 0, f"{MOD}:frame")),
        test("joins frames, not machines", 4, "pipes connect to frames only", put(0, 0, 0, "frame"), put(0, 0, 1, "frame"),
             put(1, 0, 0, "mining_well"), put(-1, 0, 0, CHEST), wait(5), shows(0, 0, 0, f"{MOD}:frame", side("south", True)),
             shows(0, 0, 0, f"{MOD}:frame", side("east", False)), shows(0, 0, 0, f"{MOD}:frame", side("west", False))),
    ],
    "hopper": [
        keeps("its items", put(0, 1, 0, "hopper", Items=items((COAL, 7))), at=(0, 1, 0), seen=[r"minecraft:coal.*7|7.*minecraft:coal"]),
        opens("hopper", 9, "GUI 32 with four slots at (62,18),(80,18),(98,18),(80,36); hardness 5; not a cube; entity model renders "
              "the funnel", s0=COAL, s3=STONE),
        test("holds four stacks", 3, "four slots of stack 64", put(0, 1, 0, "hopper"), wait(2),
             {"insert": [0, 1, 0, "minecraft:cobblestone", 256]}, wait(10), holds(0, 1, 0, "minecraft:cobblestone", "==256")),
        test("drops one item at a time", 4, "moves one item every 5 ticks into the block below", put(0, 0, 0, CHEST),
             put(0, 1, 0, "hopper", Items=items((COAL, 64))), wait(50), holds(0, 0, 0, COAL, ">=8"), holds(0, 0, 0, COAL, "<=30")),
    ],
    "mining_pipe": [
        test("stands on its own", 2, "a pipe segment 1 tall with a 0.25..0.75 cross-section, sheet tile 32",
             use(f"{MOD}:mining_pipe", 0, -1, 0), became(0, 0, 0, f"{MOD}:mining_pipe"), {"tp": [2, 1, 0]}, wait(20),
             {"state": "position.1", "save": "floor"}, {"tp": [0, 1, 0]}, wait(20), {"state": "position.1", "save": "on_it"},
             check("abs($on_it - $floor - 1.0) < 0.05")),
        test("a well leaves a column of it", 3, "placed by the mining well as a column of pipe", WELL, DUG),
    ],
    "mining_well": [
        test("keeps its power", 5, "keeps its power when its chunk reloads",
             # PowerProvider.java:70-101: an operation every 50 ticks while it holds 25, spending 25 even on bedrock; 1 MJ lost at
             # once and every 100 ticks. The timers restart on a reload, so it spends and loses once more then.
             clock("t0"), put(0, 0, 0, "minecraft:bedrock"), put(0, 1, 0, "mining_well", mj="500.0f"), wait(5), {"reload_chunk": True},
             wait(5), clock("t1"), read(0, 1, 0, "mj", "kept"), clock("t2"),
             check("$kept <= 448"), check("$kept >= 500 - 25 * (2 + ($t2 - $t0) / 50) - (2 + ($t2 - $t0) / 100)")),
        test("faces the player", 2, "placed with front 35 top 36 sides 37 back 38", use(f"{MOD}:mining_well", 0, -1, 0),
             shows(0, 0, 0, f"{MOD}:mining_well", ".*facing[^a-z]+north")),
        test("25 MJ a block", 3, "holds 1000 MJ and spends 25 MJ per operation",
             # Two stone blocks, and the bedrock check costs 25 too (doWork spends first); 1 MJ is lost at once and at 100 ticks.
             clock("t0"), WELL, clock("t1"), read(0, 3, 0, "mj", "left"), clock("t2"),
             check("$left <= 923"), check("$left >= 1000 - 25 * (1 + ($t2 - $t0) / 50) - (1 + ($t2 - $t0) / 100)")),
        test("digs down to bedrock", 4, "converts the first non-pipe block below into a mining_pipe, then stops when it cannot change one",
             put(1, 3, 0, CHEST), WELL, DUG, holds(1, 3, 0, "minecraft:cobblestone", "==2")),
    ],
    "pump": [
        keeps("its liquid", put(0, 0, 0, "pump", fluids=water(700)), seen=[r"minecraft:water", r"Amount\W+700\b"]),
        test("has no screen", 2, "right-click has no GUI; bottom 100, top 101, sides 99, hardness 5", put(0, 0, 0, "pump"),
             {"interact": [0, 0, 0]}, NO_SCREEN),
        test("holds a bucket", 3, "holds 1000 mB", POOL, put(1, 1, 1, "pump", mj="100.0f"), wait(300), amount(1, 1, 1, "held"),
             check("$held == 1000"), {"expect_blocks": [1, 0, 1, 2, 0, 1, OIL, ">=1"]}),
        test("empties a pool into a tank", 4, "draws 10 MJ per pumped block and pumps the same liquid from a flood fill of radius 64, "
             "outputs to an adjacent tank", POOL, put(1, 2, 1, "tank"), put(1, 1, 1, "pump", mj="100.0f"), wait(500),
             amount(1, 2, 1, "came"), check("$came == 2000"), {"expect_blocks": [1, 0, 1, 2, 0, 1, SOURCE.split("[")[0], "==0"]},
             read(1, 1, 1, "mj", "left"), check("$left <= 80"), check("$left >= 70")),
    ],
    "quarry": [
        test("faces the player, without a screen", 2, "placed facing away from the player, front 39 top 40 side 41, no GUI, hardness 1.5",
             use(f"{MOD}:quarry", 0, -1, 0), shows(0, 0, 0, f"{MOD}:quarry", ".*facing[^a-z]+north"), put(2, 0, 0, "quarry"),
             {"interact": [2, 0, 0]}, NO_SCREEN, area=QUARRY_ROOM),
        test("says what it loads", 2, "tells who placed it how many chunks it keeps loaded", use(f"{MOD}:quarry", 0, -1, 0),
             {"expect_message": r"The quarry at -?\d+ -?\d+ -?\d+ will keep \d+ chunks loaded"}, area=QUARRY_ROOM),
        test("pays for its frame", 3, "holds up to 15000 MJ and draws 25 MJ per tick at minimum energy", QUARRY, wait(60),
             read(6, 6, 0, "mj", "left"), check("$left < 6000"), {"expect_blocks": [0, 6, 0, 13, 11, 13, f"{MOD}:frame", ">=1"]},
             area=QUARRY_ROOM),
        test("frames its box and digs", 4, "mines an 11 by 11 by 5 default area behind it, drops items into an adjacent inventory or "
             "pipe, then the ground", QUARRY, wait(900), {"expect_blocks": [1, 6, 1, 11, 10, 11, f"{MOD}:frame", ">=80"]},
             holds(6, 7, 0, "minecraft:cobblestone"), area=QUARRY_ROOM),
        test("goes on with nobody near", 5, "forces its chunk while it runs; without a chunk loader it reports and stops", QUARRY,
             wait(20), read(6, 6, 0, "mj", "near"), {"tp": [2000, 0, 0]}, wait(200), read(6, 6, 0, "mj", "far"), check("$far < $near"),
             area=QUARRY_ROOM),
    ],
    "refinery": [
        test("opens its screen", 2, "right-click opens GUI 31 with arrows at (63,59) and (106,59), filter slots (38,54) and (126,54), "
             "result (82,54)", put(0, 0, 0, "refinery"), {"interact": [0, 0, 0]}, {"ctl": ["ui"], "expect": '"slot-'}),
        test("a tank holds 4000 mB", 3, "two 4000 mB ingredient tanks and one 4000 mB result tank",
             put(0, 0, 0, "refinery", fluids=water(3000, OIL)), use(f"{MOD}:bucket_oil", 0, 0, 0), amount(0, 0, 0, "first"),
             amount(0, 0, 0, "result", 2), check("$first == 4000"), check("$result == 0")),
        test("turns oil into fuel", 4, "turns 1 mB of oil into 1 mB of fuel a tick, for 12 MJ",
             put(0, 0, 0, "refinery", mj="1000.0f", fluids=water(50, OIL)), wait(120), amount(0, 0, 0, "fuel", 2),
             amount(0, 0, 0, "oil"), read(0, 0, 0, "mj", "left"), check("$fuel == 50"), check("$oil == 0"), check("$left <= 400"),
             check("$left >= 390"), sees(0, 0, 0, FUEL)),
        test("a wrench turns it", 5, "wrench turns it WEST to SOUTH to EAST to NORTH", put(0, 0, 0, "refinery[facing=west]"),
             [[use(WRENCH, 0, 0, 0), shows(0, 0, 0, f"{MOD}:refinery", f".*facing[^a-z]+{way}")] for way in ("south", "east", "north")]),
    ],
    "laser": [
        keeps("its power", put(0, 0, 0, "laser", mj="500.0f"), seen=[r"mj\W+(500|49\d)"]),
        test("stands on what it was put against", 2, "front 46 back 47 sides 45, hardness 0.5, a cube", use(f"{MOD}:laser", 0, -1, 0),
             shows(0, 0, 0, f"{MOD}:laser", ".*facing[^a-z]+up")),
        test("holds its power without work", 3, "holds 1000 MJ and needs 25 MJ to run", put(0, 2, 0, "laser[facing=down]", mj="1000.0f"),
             put(0, 0, 0, "assembly_table"), wait(60), read(0, 2, 0, "mj", "left"), check("$left >= 998")),
        test("feeds a table", 4, "draws up to 4 MJ per tick into one ILaserTarget in range (5 blocks each way, half on the facing "
             "axis), chosen at random", assembling(4, 0, REDSTONE), put(0, 2, 0, "laser[facing=down]", mj="1000.0f"), wait(150),
             read(0, 2, 0, "mj", "one"), wait(20), read(0, 2, 0, "mj", "two"), check("$one < 1000"), check("$two < $one"),
             check("$one - $two <= 160"), sees(0, 0, 0, r"stored\W+[1-9]")),
    ],
    "assembly_table": [
        keeps("its plan and its items", assembling(4, 5000, REDSTONE), seen=[r"stored\W+5000", r"planned\W+Recipe\W+4", REDSTONE]),
        opens("assembly_table", 12, "GUI 0 (table) with 8 recipe slots at x134/152 y36..90, progress bar at x95 y36 (70 px), 12 slots, "
              "title tile.assemblyTableBlock y15", s0=REDSTONE, s11=STONE),
        test("a click plans what it can make", 2, "GUI 0 (table) with 8 recipe slots at x134/152 y36..90, progress bar at x95 y36 "
             "(70 px), 12 slots, title tile.assemblyTableBlock y15", put(0, 0, 0, "assembly_table"),
             merge(0, 0, 0, Items=items(REDSTONE)), wait(10), {"interact": [0, 0, 0]}, {"click_at": [142, 44], "size": [175, 207]}, wait(5),
             sees(0, 0, 0, r"planned\W+Recipe\W+4")),
        test("keeps its plan and its power", 3, "holds the planned recipe and the energy ledger in MJ", assembling(4, 5000, REDSTONE),
             wait(10), {"reload_chunk": True}, sees(0, 0, 0, r"planned\W+Recipe\W+4"), sees(0, 0, 0, r"stored\W+5000")),
        test("puts it in the chest beside it", 4, "runs a recipe when stored energy reaches the recipe cost, output to adjacent "
             "inventory, pipe, then the ground", put(1, 0, 0, CHEST), assembling(4, 9999, REDSTONE), wait(20),
             holds(1, 0, 0, f"{MOD}:redstone_chipset", "==0"), assembling(4, 10000, REDSTONE), wait(20),
             holds(1, 0, 0, f"{MOD}:redstone_chipset", "==1"), holds(0, 0, 0, REDSTONE, "==0")),
        test("or on the ground", 4, "runs a recipe when stored energy reaches the recipe cost, output to adjacent inventory, pipe, "
             "then the ground", {"tp": [3, 0, 3]},  # beyond picking it up
             assembling(4, 10000, REDSTONE), wait(20), {"expect_entity": ["minecraft:item", ">=1"], "radius": 5}),
    ],
    "advanced_crafting_table": [
        keeps("its power and its grid", workbench(300), seen=[r"stored\W+300\b", r"filters.*oak_log"]),
        opens("advanced_crafting_table", 27, "GUI 1 (advanced) 175x240 with 27 storage slots at (8+j*18, 85+k*18), a 3x3 grid at "
              "(31+j*18, 16+k*18), result (124,35)", s0=COAL, s26=STONE),
        test("500 MJ a craft", 3, "holds 27 storage slots and 500 MJ per craft", workbench(499), holds(0, 0, 0, LOG, "==1"),
             put(0, 0, 0, "minecraft:air"), wait(2), workbench(700), holds(0, 0, 0, LOG, "==0"), sees(0, 0, 0, r"stored\W+200\b")),
        test("crafts what its grid shows", 4, "crafts the recipe when it has 500 MJ and the grid matches", workbench(500),
             {"ctl": ["command", "data get block {x} {y} {z}"], "at": [0, 0, 0], "expect": f"{PLANKS}.*4|4.*{PLANKS}"}),
    ],
    "auto_workbench": [
        keeps("its grid", put(0, 0, 0, "auto_workbench", Items=items(LOG, None, COAL)), seen=[LOG, COAL]),
        test("its screen shows its slots", 2, "right-click opens GUI 30 with a 3x3 grid at (30+k*18, 17+l*18) and result (124,35); "
             "crafting texture is vanilla", put(0, 0, 0, "auto_workbench"), merge(0, 0, 0, Items=items(LOG)), {"interact": [0, 0, 0]},
             {"expect_slot": [300, LOG, "==1"]}),
        test("takes its materials next door", 3, "keeps no materials; the 9-slot grid holds the recipe and takes materials from "
             "neighbouring inventories", put(1, 0, 0, CHEST, Items=items((LOG, 3))), put(0, 0, 0, "auto_workbench", Items=items(LOG)),
             wait(40), holds(0, 0, 0, LOG, "==1"), holds(0, 0, 0, PLANKS, "==4"), holds(1, 0, 0, LOG, "==2")),
        test("waits for its materials", 4, "crafts the recipe when neighbours supply every input",
             put(0, 0, 0, "auto_workbench", Items=items(LOG)), wait(40), holds(0, 0, 0, PLANKS, "==0"),
             put(1, 0, 0, CHEST, Items=items((LOG, 3))), wait(40), holds(0, 0, 0, PLANKS, "==4")),
        test("gives back the empty buckets", 5, "a recipe that uses milk buckets leaves an empty bucket for each, put back in the "
             "slot it came from", put(0, 0, 0, "auto_workbench", Items=items("minecraft:milk_bucket", "minecraft:milk_bucket",
             "minecraft:milk_bucket", "minecraft:sugar", "minecraft:egg", "minecraft:sugar", "minecraft:wheat", "minecraft:wheat",
             "minecraft:wheat")), put(1, 0, 0, CHEST, Items=items("minecraft:milk_bucket", "minecraft:milk_bucket",
             "minecraft:milk_bucket", ("minecraft:sugar", 2), "minecraft:egg", ("minecraft:wheat", 3))), wait(40),
             holds(0, 0, 0, "minecraft:cake", "==1"), holds(1, 0, 0, "minecraft:bucket", "==3")),
    ],
}
