"""Misc items: what a dynamite stick places, what a frequency transmitter links, what a toolbox packs and what a scrap box spends."""

from gen_steps import put, shows, test, wait
from scenario_text import attr, item

COBBLE, STONE = "minecraft:cobblestone", "minecraft:stone"


SCENARIOS = {
    "dynamite": [
        test("a dynamite stick is placed on the north face it is used on (not shown: the top face)", 2, [], put(0, 0, 0, STONE), {"command": "gamemode survival"},
             {"give": item("dynamite"), "count": 1}, {"hold": item("dynamite")}, {"use": item("dynamite"), "on": [0, 0, 0]},
             wait(5), shows(0, 0, -1, item("placed_dynamite"), ".*facing[^a-z]+north"), {"expect_item": [item("dynamite"), "==1"]}),
    ],
    "frequency_transmitter": [
        test("two teleporters link and the transmitter does not wear", 2, attr("frequency_transmitter", "right-click two"),
             put(0, 0, 0, "teleporter"), put(2, 0, 0, "teleporter"), {"give": item("frequency_transmitter"), "count": 1},
             {"hold": item("frequency_transmitter")}, {"use": item("frequency_transmitter"), "on": [0, 0, 0]},
             {"use": item("frequency_transmitter"), "on": [2, 0, 0]}, wait(5),
             {"ctl": ["inventory"], "expect": r"^(?=[\s\S]*frequency_transmitter)(?![\s\S]*damage)"}),
    ],
    "toolbox": [
        test("a toolbox packs the inventory in and unpacks it", 2, attr("toolbox", "right-click packs"),
             {"give": item("wrench"), "count": 1}, {"hold": item("toolbox")},
             {"use_item": 0.2}, {"expect_item": [item("wrench"), "==0"]}, {"use_item": 0.2}, {"expect_item": [item("wrench"), "==1"]}),
    ],
    "scrap_box": [
        test("a scrap box is used up, one per use", 2, attr("scrap_box", "use to roll"),
             {"command": "gamemode survival @s"},
             {"give": item("scrap_box"), "count": 1}, {"hold": item("scrap_box")}, {"use_item": 0.2}, wait(5),
             {"expect_item": [item("scrap_box"), "==1"]}),
    ],
}
