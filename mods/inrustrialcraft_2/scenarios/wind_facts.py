"""The wind mill. A mill counts every 128 ticks; high above the ground it makes power, by the ground none."""

from gen_steps import check, keeps, put, saved, test, wait
from scenario_text import attr
from scenarios.generators import GUI_80_45

HIGH = 180
#: A saved count of blocks in the way far below zero: the next count of the wind (every 128 ticks) is a gale that always
#: breaks the mill. Every 1024 ticks the count is taken anew, so two mills are placed 150 ticks apart.
#: A new mill counts on its tick 0, so these start at 1.
GALE = saved({"ticker": 1, "obscured": -1000000})


def mill(x, y=HIGH):
    return put(x, y, 0, "wind_mill")


def stand(x, y):
    """A stone under the player at the mill's height; the player stands on it, looks at the mill and opens its GUI."""
    return [put(x, y - 1, -3, "minecraft:stone"), {"tp": [x, y, -3]},
            {"ctl": ["look-at-block", "{x}", "{y}", "{z}"], "at": [x, y, 0]}, {"interact": [x, y, 0], "keep": True}, wait(10)]


def gauges():
    """A mill by the ground (no wind power) and one high up: the high GUI's gauges paint over the low one's picture."""
    return test("the wind mill's GUI shows a power gauge and an overheat gauge (not shown: which is full, and by how much)", 2,
                [attr("wind_mill", "GUI with a power gauge")],
                put(3, 60, 0, "wind_mill"), put(0, HIGH, 0, "wind_mill"), wait(300),
                stand(3, 60), {"photo": "low"}, {"key": "escape"}, wait(5),
                stand(0, HIGH), {"expect_photo": {"name": "high", "diff_from": "low", "region": GUI_80_45}}, {"key": "escape"},
                put(3, 59, -3, "minecraft:air"), put(0, HIGH - 1, -3, "minecraft:air"))


SCENARIOS = {
    "wind_mill": [
        gauges(),
        test("a wind mill makes more power high up than near the ground (not shown: the exact power)", 3,
             attr("wind_mill", "power = wind strength"), mill(0), mill(0, 60), wait(700),
             {"ctl": ["command", "data get block {x} {y} {z} state"], "at": [0, HIGH, 0], "save": {"name": "high", "regex": r"subproduction\D+(\d+)"}}, {"ctl": ["command", "data get block {x} {y} {z} state"], "at": [0, 60, 0], "save": {"name": "low", "regex": r"subproduction\D+(\d+)"}}, check("$high > $low")),
        test("a storm turns the mill faster (not shown: 1.5 and 1.2)", 3, attr("wind_mill", "x1.5 or x1.2"),
             {"command": "weather clear"}, mill(0), wait(300), {"ctl": ["command", "data get block {x} {y} {z} state"], "at": [0, HIGH, 0],
                                                                "save": {"name": "calm", "regex": r"subproduction\D+(\d+)"}},
             {"command": "weather thunder"}, wait(400), {"ctl": ["command", "data get block {x} {y} {z} state"], "at": [0, HIGH, 0],
                                                         "save": {"name": "storm", "regex": r"subproduction\D+(\d+)"}},
             {"command": "weather clear"}, check("$storm >= $calm"), check("$storm >= 1")),
        test("a gale breaks the mill into a generator (not shown: the sticks, the 1 in 5000 odds)", 3, attr("wind_mill", "above 5 power"),
             put(0, 0, 0, "wind_mill", state=GALE), wait(150), put(3, 0, 0, "wind_mill", state=GALE), wait(150),
             {"expect_blocks": [0, 0, 0, 3, 0, 0, "inrustrialcraft_2:generator", ">=1"]}, area=[6, 4]),
        keeps("its power", mill(0, 0), wait(140), seen=["subproduction"])],
}
