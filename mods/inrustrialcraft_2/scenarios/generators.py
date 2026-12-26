"""Generators: what a fuelled generator makes and stores, and what a geothermal one makes from lava."""

from gen_steps import check, holds, keeps, put, read, test, wait
from gen_steps import items as stacks
from scenario_text import attr
from scenarios.tools import clock

#: The window box of the GUI picture at 80,45 (14x14: the sun, the wind mill's gauges). The GUI is 176x166 centred in the
#: window at GUI scale s, so GUI x is at 0.5 + (x - 88) * s / W across the window and y at 0.5 + (y - 83) * s / H down it.
#: Auto scale (1280x720 at 3, 1920x1080 at 4) puts 80..94 x 45..59 at x 0.47-0.52, y 0.34-0.41; this box adds a margin.
GUI_80_45 = [0.46, 0.33, 0.53, 0.42]
#: The water mill's bolt at 80,36 (about 14x16): the same mapping, y 36..52 at y 0.30-0.39.
WATER_80_36 = [0.46, 0.29, 0.53, 0.40]


def stored(name):
    """The EU a generator holds, saved as `name`: the port keeps its state in the text key `state` (`energy`, Java's `storage`)."""
    return {"ctl": ["command", "data get block {x} {y} {z} state"], "at": [0, 0, 0],
            "save": {"name": name, "regex": r"energy\D+(\d+)"}}


def burns_coal():
    """One coal burns 400 ticks at 10 EU per tick: after 420 ticks the 4000 EU store is full and the coal is gone."""
    return test("burns coal into a full 4000 EU store", 3, attr("generator", "stores 4000 EU"),
                put(0, 0, 0, "generator", Items=stacks(None, "minecraft:coal")), wait(420), stored("e"),
                check("$e >= 3950"), check("$e <= 4000"), holds(0, 0, 0, "minecraft:coal", "==0"))


def lava():
    """A lava bucket in the fuel slot makes 20 EU per tick for the store beside it."""
    return test("makes 20 EU per tick on lava", 3, attr("geothermal_generator", "makes 20 EU per tick"),
                put(0, 0, 0, "geothermal_generator", Items=stacks(None, "minecraft:lava_bucket")),
                put(1, 0, 0, "mfe", energy=0), wait(10), clock("t0"), read(1, 0, 0, "energy", "e0"), clock("t1"), wait(200),
                clock("t2"), read(1, 0, 0, "energy", "e1"), clock("t3"), check("$e1 - $e0 >= 20 * ($t2 - $t1) - 40"),
                check("$e1 - $e0 <= 20 * ($t3 - $t0) + 40"))


def sun():
    """In daylight under open sky a solar panel makes 1 EU a tick: 400 ticks give 200 or more, and no more than the game clock allows."""
    return test("makes 1 EU per tick in daylight", 3, [], clock("t0"), {"command": "time set noon"}, put(0, 0, 0, "solar_panel"),
                put(0, 0, -1, "batbox", energy=0), wait(400), read(0, 0, -1, "energy", "e"), clock("t1"),
                check("$e >= 200"), check("$e <= $t1 - $t0 + 1"))


def water_bucket():
    """A water bucket in the fuel slot (slot 1) gives 1 EU a tick for 500 ticks, bracketed by the game clock."""
    return test("a water bucket burns at 1 EU per tick", 3, [],
                put(0, 0, 0, "water_mill", Items=stacks(None, "minecraft:water_bucket")), put(0, 0, -1, "batbox", energy=0),
                clock("t0"), wait(100), read(0, 0, -1, "energy", "e"), clock("t1"),
                check("$e >= ($t1 - $t0) - 40"), check("$e <= ($t1 - $t0) + 40"))


def sun_icon():
    """The solar panel's GUI paints its sun icon only while the sky is visible: a stone roof blanks it, its removal brings it back."""
    open_gui = [{"interact": [0, 0, 0], "keep": True}, wait(10)]
    return test("solar panel GUI shows a sun icon while the sky is visible (not shown: the sun's pixels)", 2,
                [attr("solar_panel", "GUI shows a sun icon while the sky is visible")],
                {"command": "time set noon"}, put(0, 1, 0, "minecraft:stone"), put(0, 0, 0, "solar_panel"), *open_gui,
                {"photo": "roofed"}, {"key": "escape"}, wait(5),
                put(0, 1, 0, "minecraft:air"), wait(140), *open_gui,  # it looks at the sky every 128 ticks
                {"expect_photo": {"name": "sky", "diff_from": "roofed", "region": GUI_80_45}}, {"key": "escape"})


def water_screen():
    """`GuiWaterGenerator` draws no storage: a full mill's screen is an empty one's. The bolt it does draw is the control."""
    def shot(photo, **state):
        return [put(0, 0, 0, "water_mill", **state), {"interact": [0, 0, 0], "keep": True}, wait(10), photo, {"key": "escape"}, wait(5)]
    same = {"name": "full", "diff_from": "empty", "region": [0.36, 0.25, 0.64, 0.48], "max_changed": 20}
    return test("the water mill's GUI is the same with an empty and a full store, and lights its bolt over a bucket", 2,
                [attr("water_mill", "no storage bar")],
                shot({"photo": "empty"}), shot({"expect_photo": same}, energy=4),
                shot({"expect_photo": {"name": "lit", "diff_from": "empty", "region": WATER_80_36}},
                     Items=stacks(None, "minecraft:water_bucket")))


SCENARIOS = {
    "generator": [burns_coal(), keeps("generator store", put(0, 0, 0, "generator", energy=2000), seen=[r"energy[^0-9]+2000"])],
    "geothermal_generator": [lava()],
    "solar_panel": [sun(), sun_icon()],
    "water_mill": [water_bucket(), water_screen()],
}
