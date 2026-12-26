"""Machine facts left open in the IC2 lane: the miner with its pipes and tip, the magnetizer and the iron pole climb,
the extractor's, macerator's and electric furnace's upgrades, the induction furnace's heat, and the CF sprayer and foam."""

from gen_steps import POWER, became, check, holds, items, put, read, saved, shows, test, use, wait
from scenarios.tools import clock
from scenario_text import attr, item
from scenarios.tools import clock
from scenarios.building import PAINTER

STONE = "minecraft:stone"
PIPE, TIP, DRILL, DIAMOND = item("mining_pipe"), item("mining_pipe_tip"), item("mining_drill"), item("diamond_drill")
FENCE, FOAM, WALL = item("iron_fence"), item("construction_foam"), item("construction_foam_wall")
SAND, RUBBER_WOOD = "minecraft:sand", item("rubber_wood")
SPRAYER, TRANSFORMER = item("cf_sprayer"), item("transformer_upgrade")
COLUMN = [put(0, y, 0, STONE) for y in range(8)]


def column(block, save):
    """How many of `block` are in the column of 8 under the miner, saved as `save`."""
    return {"blocks": [0, 0, 0, 0, 7, 0, block], "save": save}


def miner(drill=DRILL, pipes=16, energy=5000, charge=10000):
    """A miner whose drill starts full (10000 is its capacity): an uncharged drill takes 100 EU a tick from the miner, as in the original."""
    slots = [f'{{Slot:2b,id:"{PIPE}",count:{pipes}}}'] if pipes else []
    if drill:
        slots.append(f'{{Slot:3b,id:"{drill}",count:1,components:{{"minecraft:custom_data":{{charge:{charge}}}}}}}')
    return put(0, 8, 0, "miner[facing=north]", energy=energy, Items="[" + ",".join(slots) + "]")


def energy(name):
    return read(0, 8, 0, "energy", name)



def spray():
    """A held CF sprayer, with no pack, right-clicks the stone at the origin: foam lands round it."""
    return [{"hold": SPRAYER}, {"command": "gamemode survival"}, use(SPRAYER, 0, 0, 0), wait(3)]


def fence_column():
    return [put(0, y, 0, "iron_fence") for y in range(3)]


def upgraded(machine, feed, x, *upgrades, energy=3000):
    return put(x, 0, 0, f"{machine}[facing=north]", energy=energy, Items=items(feed, None, None, *upgrades))


def overclock(machine, feed, covers):
    return test(f"{machine} with an overclocker uses more EU a tick and finishes sooner (not shown: the 0.7 time, the max 32)", 4,
                covers, upgraded(machine, (feed, 64), 0, item("overclocker_upgrade")), upgraded(machine, (feed, 64), 2),
                read(0, 0, 0, "energy", "before"), read(2, 0, 0, "energy", "bare_before"), wait(100),
                read(0, 0, 0, "energy", "after"), read(2, 0, 0, "energy", "bare_after"),
                # (int)(3 * 1.6) is 4 EU a tick in the furnaces, (int)(2 * 1.6) is 3 elsewhere: 1.33 and 1.5 times.
                check("$before - $after >= 1.25 * ($bare_before - $bare_after)"))


def transformed(machine, feed, covers):
    return test(f"{machine} with a transformer takes more EU a tick than a bare one (not shown: the tier 2 and the max 10)", 4,
                covers, put(0, 0, 0, f"{machine}[facing=north]", Items=items(feed, None, None, TRANSFORMER)),
                put(1, 0, 0, "mfe[facing=west]", energy=54000), put(4, 0, 0, f"{machine}[facing=north]", Items=items(feed)),
                put(5, 0, 0, "batbox[facing=west]", energy=40000), wait(3), read(0, 0, 0, "energy", "t"), read(4, 0, 0, "energy", "b"),
                # Both machines are full by now: maxEnergy = e*length + maxInput - 1, so the gap is 128 - 32
                # (TileEntityElectricMachine:190-191; the furnace reads 517 and 421).
                check("$t - $b >= 96"))


def digs(name, level, covers, *more):
    # Two blocks: the first takes no pipe (mineBlock:195-204 places one, updateMineTip:254 puts the tip over it),
    # the second puts one above the tip (updateMineTip:243-245).
    return test(name, level, covers, COLUMN, miner(), wait(450), column(PIPE, "pipes"), check("$pipes >= 1"), *more)


def miner_scenarios():
    electric = attr("miner", "electric drill 50 EU")
    return [
        test("a miner with pipes and no drill mines nothing (not shown: a drill but no pipe)", 2,
             attr("miner", "needs a mining pipe and a drill"),
             COLUMN, miner(drill=None), column(STONE, "before"), wait(260), column(STONE, "after"),
             check("$before == 8"), check("$after == $before")),
        test("a miner with a drill and no pipe mines nothing (not shown: a pipe but no drill)", 2,
             attr("miner", "needs a mining pipe and a drill"),
             COLUMN, miner(pipes=0), column(STONE, "before"), wait(260), column(STONE, "after"),
             check("$after == $before")),
        test("a miner mines one block in 200 ticks at 2 EU a tick (not shown: the drill's own cost)", 3,
             attr("miner", "mines one block per 200 ticks"),
             # 1 EU a tick operating (g:40-41, 52-57) and 1 mining (mine:135); the column head adds 10 (mineBlock:201)
             # and 2 for the depth (mineBlock:192).
             COLUMN, miner(), clock("a0"), energy("e0"), column(STONE, "s0"), wait(230), column(STONE, "s1"), energy("e1"), clock("b1"),
             check("$s0 - $s1 == 1"), check("$e0 - $e1 >= 400"), check("$e0 - $e1 <= 2 * ($b1 - $a0) + 62")),
        # The drill's charge is not seen falling: the miner tops it back up from its own energy every operating tick
        # (TileEntityMiner.g:46-49), so the 50 EU a block shows as miner energy: 400 mining + 50 top-up.
        test("an electric drill costs 50 EU a block, topped up from the miner (not shown: the diamond drill's 80)", 3, electric,
             COLUMN, miner(), clock("a0"), energy("e0"), column(STONE, "s0"), wait(230), column(STONE, "s1"), energy("e1"), clock("b1"),
             check("$s0 - $s1 == 1"), check("$e0 - $e1 >= 450"), check("$e0 - $e1 <= 2 * ($b1 - $a0) + 62")),
        test("a diamond drill mines a block in 60 ticks (not shown: its 80 EU a block)", 3, electric,
             COLUMN, miner(drill=DIAMOND), energy("e0"), column(STONE, "s0"), wait(60), column(STONE, "s1"), energy("e1"),
             check("$s0 - $s1 == 1"), check("$e0 - $e1 >= 600")),
        test("a miner lays a mining pipe down its column (not shown: the 20-tick withdrawal)", 4,
             attr("miner", "lays a mining pipe down each column"),
             COLUMN, miner(), wait(450), column(PIPE, "pipes"), check("$pipes >= 1"), holds(0, 8, 0, PIPE, "<16")),
    ]


def pipe_scenarios():
    return [
        digs("a miner places a mining pipe as it digs (not shown: the tip)", 2,
             attr("mining_pipe", "placed by a miner as it digs")),
        test("a miner takes its pipe back as it withdraws (not shown: the 20-tick rate)", 2,
             attr("mining_pipe", "the miner takes it back as it withdraws"),
             # No drill: the miner only withdraws when it has none (g:58-66, canWithdraw:411).
             [put(0, y, 0, PIPE) for y in range(4, 8)], put(1, 8, 0, "minecraft:chest"), miner(drill=None, pipes=2),
             column(PIPE, "before"), wait(200),
             column(PIPE, "after"), check("$before - $after >= 1"),
             # distributeDrop (StackUtil:11-54) puts the pipe in an inventory beside the miner.
             holds(1, 8, 0, PIPE, ">=1")),
        test("each pipe at the column head costs 10 EU and one pipe from slot 2 (not shown: the exact 10 EU)", 3,
             attr("mining_pipe", "each pipe placed at the column head costs"),
             COLUMN, miner(), energy("e0"), wait(450), energy("e1"), holds(0, 8, 0, PIPE, "<16"),
             # Two blocks, each 1 + 400 (200 ticks at 2) + 10 at the column head, at least: 820.
             check("$e0 - $e1 >= 820")),
    ]


def tip_scenarios():
    return [digs("the mining pipe tip sits at the bottom of the column (not shown: its drop)", 2,
                 attr("mining_pipe_tip", "the tip the miner keeps at the bottom"),
                 column(TIP, "tips"), check("$tips == 1"))]


def magnetizer_scenarios():
    return [test("a magnetizer raises an iron fence in its column to state 15 (not shown: the 20-block reach)", 2,
                 attr("magnetizer", "raises iron fences in its column"),
                 put(0, 0, 0, "magnetizer", energy=1000), put(0, 1, 0, "iron_fence"), wait(40),
                 shows(0, 1, 0, FENCE, ".*state[^a-z]+15"))]


def fence_scenarios():
    return [test("an iron pole with iron boots climbs while redstone-powered (not shown: the climb per boosted tick)", 2,
                 attr("iron_fence", "an iron pole with metal boots climbs"),
                 fence_column(), put(1, 0, 0, POWER), {"equip": "minecraft:iron_boots", "slot": "feet"},
                 {"tp": [0.5, 0, 0.5]}, {"state": "position.1", "save": "y0"}, {"key": "space", "seconds": 2},
                 {"state": "position.1", "save": "y1"}, check("$y1 - $y0 >= 1"))]


def upgrade_scenarios():
    return [
        overclock("extractor", RUBBER_WOOD, attr("extractor", "upgrades: overclocker x1.6 EU")),
        transformed("extractor", RUBBER_WOOD, attr("extractor", "upgrades: overclocker x1.6 EU")),
        transformed("macerator", "minecraft:cobblestone", attr("macerator", "1 transformer input 128")),
        overclock("electric_furnace", SAND, attr("electric_furnace", "upgrades: overclocker x1.6 EU")),
        transformed("electric_furnace", SAND, attr("electric_furnace", "upgrades: overclocker x1.6 EU")),
        test("an electric furnace storage upgrade adds 10000 EU to its buffer (not shown: the other upgrades)", 4,
             attr("electric_furnace", "upgrades: overclocker x1.6 EU"),
             upgraded("electric_furnace", SAND, 0, item("energy_storage_upgrade"), energy=10500),
             upgraded("electric_furnace", SAND, 2, energy=10500), wait(5),
             read(0, 0, 0, "energy", "kept"), read(2, 0, 0, "energy", "bare"),
             check("$kept >= 10400"), check("$bare < 10000")),
    ]


def heat(save):
    """The induction furnace's heat from its saved state, saved as `save` (its state is text, see machine::store)."""
    return {"ctl": ["command", "data get block {x} {y} {z} state"], "at": [0, 0, 0], "save": {"name": save, "regex": r"heat\D+(\d+)"}}


def induction_scenarios():
    return [
        test("an induction furnace draws about 15 EU a tick while it smelts (not shown: the progress rate)", 3,
             attr("induction_furnace", "a recipe adds 15 EU per tick"),
             put(0, 0, 0, "induction_furnace", energy=5000, state=saved({"heat": 10000}), Items=items((SAND, 64))),
             clock("a0"), read(0, 0, 0, "energy", "e0"), clock("a1"), wait(50), clock("b0"), read(0, 0, 0, "energy", "e1"), clock("b1"),
             # 15 to smelt and 1 to hold the heat
             check("$e0 - $e1 >= 16 * ($b0 - $a1) - 16"), check("$e0 - $e1 <= 16 * ($b1 - $a0) + 16")),
        test("an idle induction furnace cools 4 heat a tick (not shown: the heat it gains)", 3,
             attr("induction_furnace", "cools 4 heat per tick when idle"),
             put(0, 0, 0, "induction_furnace", energy=5000, state=saved({"heat": 1000})),
             clock("a0"), heat("h0"), clock("a1"), wait(50), clock("b0"), heat("h1"), clock("b1"),
             check("$h0 - $h1 >= 4 * ($b0 - $a1) - 4"), check("$h0 - $h1 <= 4 * ($b1 - $a0) + 4")),
    ]


def foam_scenarios():
    spray_covers = attr("cf_sprayer", "right-click a block sprays 13 mass")
    return [
        test("right-click with the sprayer sprays foam and, with no pack, takes 100 damage (not shown: a pellet from a pack)",
             2, spray_covers, put(0, 0, 0, STONE), spray(),
             {"ctl": ["inventory"], "expect": r'"damage": 100\b'}, {"expect_blocks": [-2, 0, -2, 2, 2, 2, FOAM, ">=1"]}),
        test("a sprayed construction foam appears round the block (not shown: its non-cube shape)", 2,
             attr("construction_foam", "placed by the CF sprayer"),
             put(0, 0, 0, STONE), spray(), {"expect_blocks": [-2, 0, -2, 2, 2, 2, FOAM, ">=1"]}),
        test("clicking a scaffold with the sprayer turns it to foam and drops the scaffold (not shown: the pack's pellets)", 2,
             attr("cf_sprayer", "clicking a scaffold sprays foam"),
             put(0, 0, 0, STONE), put(0, 1, 0, "scaffold"), {"hold": SPRAYER}, {"command": "gamemode survival"},
             use(SPRAYER, 0, 1, 0), wait(3), {"expect_blocks": [0, 1, 0, 0, 1, 0, FOAM, ">=1"]},
             {"expect_entity": ["minecraft:item", ">=1"], "radius": 5}),
        test("construction foam hardens to a foam wall on random ticks (not shown: the 500-tick retry)", 3,
             attr("construction_foam", "each random tick sets to a foam wall"),
             {"command": "gamerule random_tick_speed 1000"}, put(0, 0, 0, "construction_foam"), wait(200),
             {"command": "gamerule random_tick_speed 3"}, became(0, 0, 0, WALL)),
        test("a paint item sets a foam wall's colour (not shown: the other 15 colours)", 2,
             attr("construction_foam_wall", "a cube wall"),
             put(0, 0, 0, "construction_foam_wall"), {"give": PAINTER, "count": 1}, {"hold": PAINTER},
             use(PAINTER, 0, 0, 0), wait(2), shows(0, 0, 0, WALL, ".*color[^a-z]+red")),
        test("a broken coloured foam wall drops nothing (BlockWall.java quantityDropped is 0; not shown: the paint)", 3,
             attr("construction_foam_wall", "breaks without a drop"),
             put(0, 0, 0, "construction_foam_wall"), {"give": PAINTER, "count": 1}, {"hold": PAINTER},
             use(PAINTER, 0, 0, 0), wait(2), {"command": "gamemode survival @s"}, {"break": [0, 0, 0]}, wait(5),
             {"expect_entity": ["minecraft:item", "==0"], "radius": 5}, {"command": "gamemode creative @s"}),
    ]


SCENARIOS = {
    "miner": miner_scenarios(),
    "mining_pipe": pipe_scenarios(),
    "mining_pipe_tip": tip_scenarios(),
    "magnetizer": magnetizer_scenarios(),
    "iron_fence": fence_scenarios(),
    "extractor": upgrade_scenarios()[:2],
    "macerator": upgrade_scenarios()[2:3],
    "electric_furnace": upgrade_scenarios()[3:],
    "induction_furnace": induction_scenarios(),
    "construction_foam": foam_scenarios()[1:2] + foam_scenarios()[3:4],
    "cf_sprayer": [foam_scenarios()[0], foam_scenarios()[2]],
    "construction_foam_wall": foam_scenarios()[4:],
}
