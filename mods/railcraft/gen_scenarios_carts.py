"""In-game scenarios for carts and the crowbar settings of the launcher, priming and embarking tracks. Loaded by gen_scenarios.py as MORE."""

from gen_scenarios import *
from gen_scenarios_tracks import stepped_ticks

LOCO = "railcraft:steam_locomotive"
CROWBAR = "railcraft:crowbar"
UNDERCUTTER = "railcraft:undercutter_cart"
RELAYER = "railcraft:track_relayer_cart"
GUARDIAN = "minecraft:elder_guardian"  # max health 80 (under the road kill's 100): a hit of 50 leaves 30
ARMOUR = (',equipment:{feet:{id:"minecraft:iron_boots",count:1},legs:{id:"minecraft:iron_leggings",count:1},'
          'chest:{id:"minecraft:iron_chestplate",count:1},head:{id:"minecraft:iron_helmet",count:1}}')
# Peaceful removes the guardian at once; the harness goes back to peaceful after each test.
ROAD = [{"command": "difficulty easy"}, fill(0, 0, 0, 8, 0, 0, STONE), fill(0, 1, 0, 8, 1, 0, RAIL)]  # a straight line, the rail at y 1
HEALTH = "execute positioned {x}.5 {y} {z}.5 as @e[type=minecraft:elder_guardian,distance=..4,limit=1] run data get entity @s Health"


def lined(covers, *steps):
    """A test on the line (its area is the line)."""
    return test(3, covers, *steps, area=LINE)


def guardian(nbt="", x=4):
    """A mob that cannot move, in the locomotive's way at (x,1,0)."""
    return command(x, 1, 0, f"summon {GUARDIAN} {{x}}.5 {{y}}.1 {{z}}.5 {{NoAI:1b{nbt}}}")


def now(x, y, z, block):
    """The server says the block is there now."""
    return command(x, y, z, f"execute if block {{x}} {{y}} {{z}} {block}") | {"expect": "passed"}


def place_loco():
    return [{"tp": [1, 1, 1.5]}, {"use": LOCO, "on": [1, 1, 0]}, wait(3)]


def push_loco(speed):
    """Gives the locomotive a sideways speed, as a run-up would (data merge on the minecart beside (1,1,0))."""
    return command(1, 1, 0, f"execute positioned {{x}}.5 {{y}}.1 {{z}}.5 as @e[type=minecart,distance=..2,limit=1] "
                            f"run data merge entity @s {{Motion:[{speed}d,0d,0d]}}")


def health(expect):
    return command(4, 1, 0, HEALTH) | {"expect": expect}


def one_hit():
    """Runs into the mob at x = 3 for 8 ticks: a second hit counts only 10 ticks after the first, and it would kill.
    A cart without fuel slows below the 0.2 a hit needs after about 1.3 blocks, just short of a mob at x = 4."""
    return [command(0, 1, 0, "tick freeze"), push_loco(0.5), stepped_ticks(8), health(r"entity data: 30\.0f"),
            command(0, 1, 0, "tick unfreeze")]


# Steam locomotive road kill (glue/locomotive.rs road_kill, src/locomotive.rs road_kill_damage 50, hits above 0.2).
ROAD_KILL = {
    "steam_locomotive": [
        lined("a moving locomotive hits a mob in its way for 50", *ROAD,
             place_loco(), guardian(x=3), one_hit()),
        lined("a standing locomotive does not hit a mob", *ROAD,
             place_loco(), guardian(), wait(40), health(r"entity data: 80\.0f")),
        lined("the 50 is not cut by full iron armour: the damage type bypasses it", *ROAD,
             place_loco(), guardian(ARMOUR, x=3),
             command(4, 1, 0, HEALTH.replace("Health", "equipment")) | {"expect": "iron_chestplate"}, one_hit()),
    ],
}


# The crowbar opens each track's number screen (glue/tracks.rs SETTINGS: 176x88 sheet; FOUR buttons at x 13/53/93/133,
# TWO at 53/93, each 30 wide, rows y 50-70). Clicks are in the screen's own pixels.
def setting_test(covers, track, click, want):
    return lined(covers, *line(track),
                {"give": CROWBAR, "count": 1}, {"hold": CROWBAR},
                {"interact": [MIDDLE, 1, 0], "keep": True}, {"click_at": click, "size": [176, 88]}, wait(5),
                {"ctl": ["close"]}, wait(3), {"expect_data": [MIDDLE, 1, 0, f"setting[^0-9]+{want}"]})


SETTINGS = {
    # Launcher: default 5; the +10 button (x 133) gives 15.
    "launcher_track": [setting_test("a crowbar sets the launcher's force with its +10 button", "launcher_track", [148, 60], 15)],
    # Priming: default 80; the +10 button gives 90.
    "priming_track": [setting_test("a crowbar sets the priming fuse with its +10 button", "priming_track", [148, 60], 90)],
    # Embarking: default 2; the +1 button (x 93, the second of two) gives 3.
    "embarking_track": [setting_test("a crowbar sets the embarking radius with its +1 button", "embarking_track", [108, 60], 3)],
}


# Undercutter (glue/work_carts.rs undercut): click_slot takes the ui slot id (menu = 300+): stock 300-301 (under,
# side), pattern n at 302+n. Pattern 0 is the block under the track (stone here); pattern 4 filters stock 0 (dirt).
UNDERCUT = {
    "undercutter_cart": [
        lined("replaces the block under its track with its stock, and takes one from the stock", 
             fill(0, 0, 0, 8, 0, 0, STONE), put(4, 1, 0, RAIL),
             tp_beside(4), {"give": UNDERCUTTER, "count": 1}, {"use": UNDERCUTTER, "on": [4, 1, 0]}, wait(3),
             plain_click(4), {"give": "minecraft:stone", "count": 1}, {"hold": "minecraft:stone"}, {"click_slot": 1},
             {"click_slot": 302}, {"click_slot": 1},
             {"give": "minecraft:dirt", "count": 4}, {"hold": "minecraft:dirt"}, {"click_slot": 2}, {"click_slot": 306},
             {"click_slot": 2}, {"click_slot": 2, "shift": True},
             {"ctl": ["close"]}, wait(3), wait(20), now(4, 0, 0, "minecraft:dirt")),
    ],
}


# Track relayer (glue/work_carts.rs relay, ContainerTrackRelayer): stock 300 is the track it places, pattern 0 (301) the
# track to find, pattern 1 (302) the track it places (the stock's filter). A stationary cart acts (no velocity check in replace).
RELAY = {
    "track_relayer_cart": [
        lined("lays its stock track over the track it stands on", *ROAD,
             tp_beside(4), {"give": RELAYER, "count": 1}, {"use": RELAYER, "on": [4, 1, 0]}, wait(3),
             plain_click(4), {"give": "minecraft:rail", "count": 1}, {"give": "minecraft:powered_rail", "count": 4},
             {"give": "minecraft:powered_rail", "count": 1}, {"click_slot": 1}, {"click_slot": 301}, {"click_slot": 1},
             {"click_slot": 2}, {"click_slot": 302}, {"click_slot": 2}, {"click_slot": 2, "shift": True}, {"ctl": ["close"]}, wait(3), wait(20), now(4, 1, 0, "minecraft:powered_rail")),
    ],
}

# Level 5: the launcher's force is set with the crowbar, the chunk is reloaded, and the force is still there.
SETTINGS["launcher_track"].append(
    test(5, "keeps its launch force through a chunk reload", *line("launcher_track"),
         {"give": CROWBAR, "count": 1}, {"hold": CROWBAR},
         {"interact": [MIDDLE, 1, 0], "keep": True}, {"click_at": [148, 60], "size": [176, 88]}, wait(5),
         {"ctl": ["close"]}, wait(3), {"reload_chunk": True}, wait(5),
         {"expect_data": [MIDDLE, 1, 0, "setting[^0-9]+15"]}, area=LINE))

# A track with a settings screen opens it for a crowbar only: a minecart in hand is placed.
SETTINGS["launcher_track"].append(
    lined("a click with a minecart places it instead of opening the settings", *line("launcher_track"),
          {"tp": [MIDDLE, 1, 1.5]}, {"use": "minecraft:minecart", "on": [MIDDLE, 1, 0]}, wait(10),
          {"expect_entity": ["minecraft:minecart", "==1"], "radius": 6}))

# Whistle: a powered whistle track whistles a locomotive on it, which starts the whistle's delay (WHISTLE_DELAY 160 ticks,
# counting down). The delay is saved in the locomotive's state, so after a chunk reload it reads nonzero only if it whistled.
WHISTLE = {
    "whistle_track": [
        lined("makes a locomotive whistle when powered", *line("whistle_track"), power(),
              {"give": LOCO, "count": 1}, {"tp": [MIDDLE, 1, 1.5]}, {"use": LOCO, "on": [MIDDLE, 1, 0]}, wait(10),
              {"reload_chunk": True}, wait(5),
              command(MIDDLE, 1, 0, "execute positioned {x} {y} {z} as @e[type=minecart,distance=..2] run data get entity @s")
              | {"expect": r"whistle_delay[^0-9]+[1-9]"}),
    ],
}

MORE = {**ROAD_KILL, **SETTINGS, **UNDERCUT, **RELAY, **WHISTLE}
