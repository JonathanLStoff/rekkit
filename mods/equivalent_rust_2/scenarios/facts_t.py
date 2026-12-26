"""Facts T: the transmutation tablet block's saved grid, the red matter shears' mining speed on cobweb, the harvest band's
passive growth and grass in its cube, the Archangel's Smite's homing, and the alchemical bag's grab of loot balls.
Each test names the attribute it measures.

Not covered here, see the report: the shears' speed 15 on vines and leaves and 5 on white wool (one break takes about 95
ticks of harness time, so those differences are too small to read)."""

from gen_steps import check, test, wait
from scenario_text import attr, item
from scenarios.devices import clock, machine
from scenarios.facts_c import SURVIVAL, timed
from scenarios.facts_l import LAPIS, klein_points
from scenarios.magic_more import A, give, hold, plate

TABLET_BLOCK = "transmutation_tablet"
BLOCK_LEARN = [{"give": "minecraft:stone", "count": 1}, {"interact": [0, 0, 0], "keep": True}, wait(40),
               klein_points(5000), {"give": LAPIS, "count": 1}, {"click_slot": 1}, {"click_slot": 300},
               {"click_slot": 2}, {"click_slot": 301}, wait(20), {"click_slot": 301}, {"click_slot": 3}, wait(20)]
COBWEB = "minecraft:cobweb"
SHEARS = item("red_matter_shears")
BAND = item("harvest_goddess_band")
WHEAT_AGE0 = "minecraft:wheat[age=0]"
FARMLAND = "minecraft:farmland[moisture=7]"
DIRT = "minecraft:dirt"
GRASS = "minecraft:grass_block"
GOLEM = "minecraft:iron_golem"
LOOT = item("loot_ball")
BLACK_HOLE = item("black_hole_band")
BAG = "white_alchemical_bag"


def block_saved():
    return A(TABLET_BLOCK, "the grid's knowledge",
             "transmutation tablet block keeps the grid's knowledge and energy per player through a chunk reload",
             machine(TABLET_BLOCK), wait(3), *BLOCK_LEARN, {"expect_slot": [310, LAPIS, "==1"]}, {"key": "escape"}, wait(5),
             {"reload_chunk": True}, wait(5),
             {"interact": [0, 0, 0], "keep": True}, wait(40), {"ctl": ["ui"], "expect": "slot-325"},
             {"click_slot": 1}, {"click_slot": 300}, wait(20),
             {"ctl": ["ui"], "expect": r"slot-310.{0,200}?lapis_lazuli"}, {"key": "escape"})


def shears_speed():
    return A("red_matter_shears", "mining speed is 15",
             "red_matter_shears breaks cobweb at least 60 ticks faster than by hand",
             SURVIVAL, hold(SHEARS), timed("s", COBWEB), {"command": "clear"}, timed("h", COBWEB),
             check("($h1 - $h0) >= ($s1 - $s0) + 60"))


def passive_growth():
    # The band's cube is 11 by 11 by 11 round the player at (0, 0, -2): x -5..5, y -5..5, z -7..3. Wheat sits on moist
    # farmland at y=1, dirt has air above it; vanilla random ticks are off so only the band's passive changes them.
    wheat = (-5, 5, -7, -4)
    dirt = (-5, 5, -1, 3)
    wheat_box = [-5, 1, -7, 5, 1, -4]
    grass_box = [-5, 0, -1, 5, 0, 3]
    return A("harvest_goddess_band", "passive grows wheat",
             "harvest band's passive grows wheat and turns dirt to grass in its 11 by 11 by 11 cube",
             {"command": "gamerule random_tick_speed 0"},
             plate(FARMLAND, *wheat, y=0), plate(WHEAT_AGE0, *wheat, y=1), plate(DIRT, *dirt, y=0), wait(5),
             hold(BAND),
             {"blocks": [*grass_box, GRASS], "save": "g0"},
             clock("t0"), wait(400), clock("t1"),
             # The block count ignores the age, so a grown wheat is found by its state in the reply.
             {"blocks": [*wheat_box, "minecraft:wheat"], "save": {"name": "grown", "regex": r"wheat\[age=([1-7])\]"}},
             {"blocks": [*grass_box, GRASS], "save": "g1"},
             check("$grown >= 1"), check("$g1 > $g0"),
             {"command": "gamerule random_tick_speed 3"}, area=[16, 16, 8])


def smite_homing():
    return A("archangels_smite", "the arrows home in",
             "archangel's smite arrows home in on an iron golem 4 blocks to the side of the shot line",
             hold(item("archangels_smite")), give("minecraft:arrow", 8),
             {"command": "tp @s ~ ~ ~ 0 0"},
             {"summon": GOLEM, "at": [-4, 0, 6], "nbt": "{NoAI:1b,PersistenceRequired:1b}"}, wait(5),
             {"use_item": 0.1}, wait(60),
             {"data": {"entity": f"@e[type={GOLEM},limit=1]", "path": "Health"}, "save": "hp"},
             check("$hp < 100"), area=[16, 16, 4])


def loot_level_two():
    return test("loot ball is given to the player (2)", 2, [],
                {"give": LOOT, "count": 1}, {"expect_item": [LOOT, "==1"]})


def bag_grab():
    return A("loot_ball", "an alchemy bag in the attraction state",
             "an alchemy bag in the attraction state takes a loot ball within 0.55 blocks into its contents",
             give(BAG), hold(BAG), give(BLACK_HOLE), {"use_item": 0.1}, wait(5),
             {"click_slot": 301}, {"click_slot": 0}, {"key": "escape"}, wait(5),
             {"summon": "minecraft:item", "at": [0, 0, -2],
              "nbt": '{Item:{id:"equivalent_rust_2:loot_ball",count:1,components:{"minecraft:custom_data":{droplist:\'[{"id":"minecraft:cobblestone","count":2,"damage":0,"extra":null}]\'}}},PickupDelay:0s}'},
             wait(60), {"use_item": 0.1}, wait(5), {"expect_entity": ["minecraft:item", "==0"], "radius": 3},
             {"expect_slot": [300, "minecraft:cobblestone", "==2"]}, area=[10, 10])


SCENARIOS = {
    TABLET_BLOCK: [block_saved()],
    "red_matter_shears": [shears_speed()],
    "harvest_goddess_band": [passive_growth()],
    "archangels_smite": [smite_homing()],
    "loot_ball": [loot_level_two(), bag_grab()],
}
