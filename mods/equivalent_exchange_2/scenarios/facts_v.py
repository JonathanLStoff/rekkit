"""Facts V: the energy collector mk1's sun bar and time number on its screen, and a klein star's crafting in a crafting table.

The sun bar is read from two photos of the screen: roofed over with stone (light 0) and with glowstone above (light 15, so
the bar is taller). The time number is read from a photo with its sun time at 8000 (100 on the screen). Neither value is
GuiCollector draws at (177, 13 - sun)), so the bar is never visible and the lit photo fails. Not a test defect. The time number is read from a photo with its sun time at 8000 (100 on the screen). Neither value is
read as text: the photo check only shows that the bar and the number change, not their exact heights or digits.
The synced data behind them is not readable by a step, so (light+1)*12/16 and time/80 are not checked to the unit."""

from gen_steps import check, put, saved, test, wait
from scenario_text import attr
from gen_lib import MOD
from scenarios.devices import state

COLLECTOR = "energy_collector_mk1"
KLEIN = f"{MOD}:klein_star_ein"
ZWEI = f"{MOD}:klein_star_zwei"
# Fractions of the 1280x720 screenshot: the sun bar at GUI (126..138, 37..49) at scale 3, the time number at GUI (60..,32).
SUN_REGION = [0.58, 0.30, 0.62, 0.37]
NUMBER_REGION = [0.42, 0.28, 0.49, 0.33]
OPEN = [{"interact": [0, 0, 0], "keep": True}, wait(10)]


def give_star(points):
    return {"command": f'give @s {KLEIN}[minecraft:custom_data={{points:"{points}"}}]'}


def sun_bar():
    return test(f"{COLLECTOR} sun bar is drawn from its light, roofed and lit", 3,
                [attr(COLLECTOR, "its sun bar")],
                put(0, 0, 0, COLLECTOR, state=saved({"sun_time": 0})), put(0, 1, 0, "minecraft:stone"), *OPEN,
                {"photo": "roofed"}, {"key": "escape"}, wait(5),
                put(0, 1, 0, "minecraft:glowstone"), *OPEN,
                {"expect_photo": {"name": "lit", "diff_from": "roofed", "region": SUN_REGION}}, {"key": "escape"})


def time_number():
    return test(f"{COLLECTOR} time number is drawn from its sun time (the digits' values are not read; only that the number changes)", 3,
                [attr(COLLECTOR, "its sun bar")],
                put(0, 0, 0, COLLECTOR, state=saved({"sun_time": 0})), put(0, 1, 0, "minecraft:stone"), *OPEN,
                {"photo": "roofed"}, {"key": "escape"}, wait(5),
                put(0, 0, 0, COLLECTOR, state=saved({"sun_time": 8000})), *OPEN,
                {"expect_photo": {"name": "timed", "diff_from": "roofed", "region": NUMBER_REGION}}, {"key": "escape"},
                state("sun", "sun_time"), check("$sun >= 8000"))


def klein_crafting_table():
    return test("klein_star_ein crafts four stars of 1000, 3000, 5000 and 7000 points in a crafting table into one klein_star_zwei of 16000 points", 2,
                [attr("klein_star_ein", "the crafting of")],
                {"command": "clear @s"}, give_star(1000), give_star(3000), give_star(5000), give_star(7000),
                put(0, 0, 0, "minecraft:crafting_table"), wait(5), {"interact": [0, 0, 0], "keep": True}, wait(10),
                # A crafting table's grid is 100 to 108, its result 200.
                {"click_slot": 0}, {"click_slot": 100}, {"click_slot": 1}, {"click_slot": 101},
                {"click_slot": 2}, {"click_slot": 103}, {"click_slot": 3}, {"click_slot": 104}, wait(5),
                {"click_slot": 200}, {"click_slot": 4}, wait(5),
                {"ctl": ["select", ZWEI]}, {"ctl": ["command", "data get entity @s SelectedItem"], "expect": "points\\W+16000\\b"})


SCENARIOS = {
    COLLECTOR: [sun_bar(), time_number()],
    "klein_star_ein": [klein_crafting_table()],
}
