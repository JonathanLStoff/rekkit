"""Scenarios for signals and detectors that gen_scenarios.py adds to its tables (see its LANES)."""

from gen_scenarios import *

# Signals: a tuner or surveyor pairs the box, and the aspect is the state read back from the block.
SIGNAL_LINE = TRACK_LINE
SWITCH = "switch_track[switched=false,mirrored=false,reversed=false]"  # as switch_test in gen_scenarios.py


def set_reload(*steps):
    """Sets the state, reloads the chunk and checks it is still there."""
    return [*steps, {"reload_chunk": True}, wait(5)]


# A detector GUI: its colour and villager buttons are clicked where the screen draws them (size = the screen).
VILLAGER_NONE = {"click_at": [32, 82], "size": [176, 166]}  # id 3: sees no villager (its button is at 10,75 45x15)
LOCO_RED_SLOT = {"click_at": [43, 34], "size": [176, 170]}  # colour slot 0
ADVANCED_SLOT = {"click_at": [16, 32], "size": [176, 140]}  # filter slot 0

MORE = {
    "signal_box_block_relay": [
        test(3, "a surveyor pairs a block relay: a stopped cart between it and its signal makes the relay red",
             SIGNAL_LINE, put(1, 1, 1, "signal_box_block_relay"), put(5, 1, 1, "block_signal"),
             *pair("railcraft:signal_surveyor", [1, 1, 1], [5, 1, 1]), wait(40),
             is_block(1, 1, 1, "aspect[^a-z]+green"), cart(3, 0.0), wait(40),
             is_block(1, 1, 1, "aspect[^a-z]+red")),
        test(5, "keeps its red aspect toward its paired signal through a chunk reload", SIGNAL_LINE,
             put(1, 1, 1, "signal_box_block_relay"), put(5, 1, 1, "block_signal"),
             *pair("railcraft:signal_surveyor", [1, 1, 1], [5, 1, 1]), cart(3, 0.0), wait(40),
             is_block(1, 1, 1, "aspect[^a-z]+red"),
             *set_reload(), is_block(1, 1, 1, "aspect[^a-z]+red")),
    ],
    "signal_box_capacitor": [
        test(3, "a paired receiver that is green charges the capacitor next to it, which turns red",
             SIGNAL_LINE, put(1, 1, 1, "signal_box_controller"), put(5, 1, 1, "signal_box_receiver"),
             put(5, 1, 2, "signal_box_capacitor"), wait(10), is_block(5, 1, 2, "aspect[^a-z]+off"),
             *pair("railcraft:signal_tuner", [1, 1, 1], [5, 1, 1]), wait(20),
             is_block(5, 1, 1, "aspect[^a-z]+green"), wait(10), is_block(5, 1, 2, "aspect[^a-z]+red")),
        test(5, "keeps its charge through a chunk reload", SIGNAL_LINE,
             put(1, 1, 1, "signal_box_controller"), put(5, 1, 1, "signal_box_receiver"),
             put(5, 1, 2, "signal_box_capacitor"), *pair("railcraft:signal_tuner", [1, 1, 1], [5, 1, 1]), wait(20),
             is_block(5, 1, 1, "aspect[^a-z]+green"),
             # The receiver goes red and green again (a fresh 200 ticks), then away, so nothing refills the capacitor:
             # only the saved `charge` keeps it red. A reload costs about 150 of the 200.
             put(1, 2, 1, POWER), wait(20), put(1, 2, 1, STONE), put(5, 1, 1, STONE),
             {"expect_data": [5, 1, 2, "charge[^a-z0-9]+(?:1[6-9][0-9]|200)\\b"]},
             {"reload_chunk": True}, {"expect_data": [5, 1, 2, "charge[^a-z0-9]+[1-9]"]},
             is_block(5, 1, 2, "aspect[^a-z]+red")),
    ],
    "signal_box_controller": [
        test(5, "keeps its pairing and the red it gave its receiver through a chunk reload", SIGNAL_LINE,
             put(1, 1, 1, "signal_box_controller"), put(5, 1, 1, "signal_box_receiver"),
             *pair("railcraft:signal_tuner", [1, 1, 1], [5, 1, 1]), wait(20),
             put(1, 2, 1, POWER), wait(20), is_block(5, 1, 1, "aspect[^a-z]+red"),
             *set_reload(), wait(20), is_block(5, 1, 1, "aspect[^a-z]+red")),
    ],
    "signal_box_receiver": [
        # The plot is wide enough to hold the receiver: past its edge the hill stays and hides it.
        test(3, "a paired controller's aspect reaches it, and it gives redstone out only while it shows green",
             TRACK_LINE,
             put(1, 1, 1, "signal_box_controller"), put(5, 1, 1, "signal_box_receiver"), put(6, 1, 1, "minecraft:redstone_lamp"),
             *pair("railcraft:signal_tuner", [1, 1, 1], [5, 1, 1]), wait(20),
             is_block(5, 1, 1, "aspect[^a-z]+green"), is_block(6, 1, 1, "lit[^a-z]+true"),
             put(1, 2, 1, POWER), wait(20), is_block(5, 1, 1, "aspect[^a-z]+red"), is_block(6, 1, 1, "lit[^a-z]+false"), area=[12, 6]),
        test(5, "keeps its pairing and its red through a chunk reload, and lets go of the lamp only while red", TRACK_LINE,
             put(1, 1, 1, "signal_box_controller"), put(5, 1, 1, "signal_box_receiver"), put(6, 1, 1, "minecraft:redstone_lamp"),
             *pair("railcraft:signal_tuner", [1, 1, 1], [5, 1, 1]), wait(20), put(1, 2, 1, POWER), wait(20),
             is_block(5, 1, 1, "aspect[^a-z]+red"), *set_reload(), is_block(5, 1, 1, "aspect[^a-z]+red"),
             is_block(6, 1, 1, "lit[^a-z]+false"), put(1, 2, 1, STONE), wait(20),
             is_block(5, 1, 1, "aspect[^a-z]+green"), is_block(6, 1, 1, "lit[^a-z]+true"), area=[12, 6]),
    ],
    "signal_distant": [
        test(3, "a distant signal blinks red unpaired, then shows its controller's green, and red once the controller is powered",
             SIGNAL_LINE, put(1, 1, 1, "signal_box_controller"), put(5, 1, 1, "signal_distant"), wait(10),
             is_block(5, 1, 1, "aspect[^a-z]+blink_red"),
             *pair("railcraft:signal_tuner", [1, 1, 1], [5, 1, 1]), wait(20),
             is_block(5, 1, 1, "aspect[^a-z]+green"), put(1, 2, 1, POWER), wait(20),
             is_block(5, 1, 1, "aspect[^a-z]+red")),
    ],
    "switch_motor": [
        test(3, "a paired controller's red throws the switch track beside it, and the switch goes back when the red goes",
             line(SWITCH), set_block(4, 0, -1, STONE), put(4, 1, -1, "switch_motor"),
             put(1, 1, -1, "signal_box_controller"), *pair("railcraft:signal_tuner", [1, 1, -1], [4, 1, -1]), wait(20),
             is_block(4, 1, 0, "switched[^a-z]+false"), put(1, 2, -1, POWER), wait(20),
             is_block(4, 1, 0, "switched[^a-z]+true"), put(1, 2, -1, STONE), wait(20),
             is_block(4, 1, 0, "switched[^a-z]+false"), area=LINE),
        test(5, "keeps its pairing and its throw through a chunk reload", line(SWITCH), set_block(4, 0, -1, STONE),
             put(4, 1, -1, "switch_motor"), put(1, 1, -1, "signal_box_controller"),
             *pair("railcraft:signal_tuner", [1, 1, -1], [4, 1, -1]), wait(20), put(1, 2, -1, POWER), wait(20),
             is_block(4, 1, 0, "switched[^a-z]+true"), *set_reload(), is_block(4, 1, 0, "switched[^a-z]+true"),
             put(1, 2, -1, STONE), wait(20), is_block(4, 1, 0, "switched[^a-z]+false"), area=LINE),
    ],
    "detector_advanced": [
        test(5, "keeps its cart filter through a chunk reload", put(2, 0, 0, STONE), put(2, 1, 0, "detector_advanced"),
             {"give": "minecraft:chest_minecart", "count": 1}, {"interact": [2, 1, 0], "keep": True},
             {"click_slot": 0}, ADVANCED_SLOT, wait(5), {"ctl": ["close"]}, wait(3),
             spawn("minecraft:chest_minecart"), wait(20), is_block(2, 1, 0, "powered[^a-z]+true"),
             *set_reload(), is_block(2, 1, 0, "powered[^a-z]+true")),
    ],
    "detector_villager": [
        test(5, "keeps its no-villager setting through a chunk reload", put(2, 0, 0, STONE), put(2, 1, 0, "detector_villager"),
             {"interact": [2, 1, 0], "keep": True}, VILLAGER_NONE, wait(5), {"ctl": ["close"]}, wait(3),
             spawn(CART, '{Passengers:[{id:"minecraft:villager",NoAI:1b}]}'), wait(20),
             is_block(2, 1, 0, "powered[^a-z]+false"), *set_reload(), is_block(2, 1, 0, "powered[^a-z]+false")),
    ],
    "detector_locomotive": [
        test(3, "sees a locomotive, and not a plain cart", put(2, 0, 0, STONE), put(2, 1, 0, "detector_locomotive"),
             put(2, 2, 0, RAIL), wait(10), is_block(2, 1, 0, "powered[^a-z]+false"),
             {"give": "railcraft:steam_locomotive", "count": 1}, {"use": "railcraft:steam_locomotive", "on": [2, 2, 0]},
             wait(20), is_block(2, 1, 0, "powered[^a-z]+true")),
        test(5, "keeps its colour filter through a chunk reload", put(2, 0, 0, STONE), put(2, 1, 0, "detector_locomotive"),
             {"give": "minecraft:red_dye", "count": 1}, {"interact": [2, 1, 0], "keep": True},
             {"click_slot": 0}, LOCO_RED_SLOT, wait(5), {"ctl": ["close"]}, wait(3),
             put(2, 2, 0, RAIL), {"give": "railcraft:steam_locomotive", "count": 1},
             {"use": "railcraft:steam_locomotive", "on": [2, 2, 0]}, wait(20),
             is_block(2, 1, 0, "powered[^a-z]+false"), *set_reload(), is_block(2, 1, 0, "powered[^a-z]+false")),
    ],
    "whistle_tuner": [
        # A locomotive keeps its pitch on the item it drops: "1" when never tuned, a fraction from 0.5 to 1.5 after.
        test(2, "changes the pitch of a locomotive's whistle", RAIL_LINE,
             {"give": "railcraft:steam_locomotive", "count": 1}, {"use": "railcraft:steam_locomotive", "on": [2, 1, 0]}, wait(5),
             {"give": "minecraft:diamond_sword", "count": 1}, {"give": "railcraft:whistle_tuner", "count": 1}, {"hold": "railcraft:whistle_tuner"},
             # A sword just taken in hand hits weakly for 13 client ticks: 40 server ticks at the harness's 60 a second.
             tp_beside(2), *on_cart(2), wait(5), {"command": "gamemode survival"}, {"hold": "minecraft:diamond_sword"},
             {"ctl": ["look-at", "{x}.5", "{y}.4", "{z}.5"], "at": [2, 1, 0]}, wait(60),
             {"ctl": ["mouse", "left", "click"]}, {"tp": [7, 1, 0.5]}, wait(10),
             command(2, 1, 0, "execute positioned {x} {y} {z} as @e[type=item,distance=..4,limit=1] run data get entity @s Item")
             | {"expect": r"pitch[^0-9]+[01]\.[0-9](?s:.*)steam_locomotive"}),
    ],
    "magnifying_glass": [
        test(2, "names a Railcraft tile or cart on right-click", RAIL_LINE,
             {"command": "gamemode survival"}, {"give": TANK_CART, "count": 1}, {"use": TANK_CART, "on": [2, 1, 0]}, wait(5),
             {"give": "railcraft:magnifying_glass", "count": 1}, {"hold": "railcraft:magnifying_glass"},
             tp_beside(2), *on_cart(2), wait(10), {"expect_message": "was placed by"}),
    ],
}
