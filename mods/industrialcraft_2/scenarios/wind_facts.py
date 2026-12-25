"""The wind mill. A mill counts every 128 ticks; high above the ground it makes power, by the ground none."""

from gen_steps import check, keeps, put, saved, test, wait
from scenario_text import attr

HIGH = 180
#: A saved count of blocks in the way far below zero: the next count of the wind (every 128 ticks) is a gale that always
#: breaks the mill. Every 1024 ticks the count is taken anew, so two mills are placed 150 ticks apart.
GALE = saved({"obscured": -1000000})


def mill(x, y=HIGH):
    return put(x, y, 0, "wind_mill")


SCENARIOS = {
    "wind_mill": [
        test("a wind mill makes more power high up than near the ground (not shown: the exact power)", 3,
             attr("wind_mill", "power = wind strength"), mill(0), mill(0, 60), wait(700),
             {"data": [0, HIGH, 0, "energy"], "save": "high"}, {"data": [0, 60, 0, "energy"], "save": "low"}, check("$high > $low")),
        test("a storm turns the mill faster (not shown: 1.5 and 1.2)", 3, attr("wind_mill", "x1.5 or x1.2"),
             {"command": "weather clear"}, mill(0), wait(300), {"ctl": ["command", "data get block {x} {y} {z} state"], "at": [0, HIGH, 0],
                                                                "save": {"name": "calm", "regex": r"subproduction\D+(\d+)"}},
             {"command": "weather thunder"}, wait(400), {"ctl": ["command", "data get block {x} {y} {z} state"], "at": [0, HIGH, 0],
                                                         "save": {"name": "storm", "regex": r"subproduction\D+(\d+)"}},
             {"command": "weather clear"}, check("$storm >= $calm"), check("$storm >= 1")),
        test("a gale breaks the mill into a generator (not shown: the sticks, the 1 in 5000 odds)", 3, attr("wind_mill", "above 5 power"),
             put(0, 0, 0, "wind_mill", state=GALE), wait(150), put(3, 0, 0, "wind_mill", state=GALE), wait(150),
             {"expect_blocks": [0, 0, 0, 3, 0, 0, "industrialcraft_2:generator", ">=1"]}, area=[6, 4]),
        keeps("its power", mill(0, 0), wait(140), seen=["subproduction"])],
}
