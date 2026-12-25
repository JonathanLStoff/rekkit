"""Crop items: what weed-ex, fertilizer and the cropnalyzer do to a crop's saved state, what a crop drops at its size,
and what a treetap taps from a dry rubber wood hole."""

from gen_steps import became, put, saved, sees, test, wait
from scenario_text import attr, item

FARM, STONE = "minecraft:farmland", "minecraft:stone"


def crop(card, size, x=0, **state):
    """A crop of `card` at `size` on farmland, its saved state as the crop block keeps it."""
    plant = {"card": card, "size": size, "growth": 1, "gain": 1, "resistance": 1, **state}
    return [put(x, -1, 0, FARM), put(x, 0, 0, "crop", state=saved(plant))]


def harvest(name, card, size, count=">=1", covers=None, x=0):
    """A crop that is harvested by hand drops the item."""
    return test(f"a {card} crop at size {size} drops {name}", 2, covers or [], crop(card, size, x),
                {"break": [x, 0, 0]}, wait(5), {"expect_item": [item(name), count]})


SCENARIOS = {
    "weed_ex": [
        test("weed-ex adds 50 storage to a crop, capped at 150", 2, attr("weed_ex", "right-click a crop: +50 Weed-EX storage"),
             crop("wheat", 1, 0, ex=0), crop("wheat", 1, 2, ex=120),
             {"give": item("weed_ex"), "count": 2}, {"hold": item("weed_ex")},
             {"use": item("weed_ex"), "on": [0, 0, 0]}, wait(5), sees(0, 0, 0, r"\bex\W+50\b"),
             {"use": item("weed_ex"), "on": [2, 0, 0]}, wait(5), sees(2, 0, 0, r"\bex\W+150\b")),
        test("weed-ex has 64 uses, one damage per use", 2, [attr("weed_ex", "64 uses"), attr("weed_ex", "one damage per use")], crop("wheat", 1, 0, ex=0),
             {"give": f"{item('weed_ex')}[damage=63]", "count": 1}, {"hold": f"{item('weed_ex')}[damage=63]"},
             {"use": item("weed_ex"), "on": [0, 0, 0]}, wait(5),
             {"expect_item": [item("weed_ex"), "==0"]}),
    ],
    "fertilizer": [
        test("fertilizer adds 100 nutrients, refused at 100 or more", 2,
             attr("fertilizer", "right-click a crop: nutrients +100 (refused at 100 or more)"), crop("wheat", 1, 0, nutrients=0),
             {"give": item("fertilizer"), "count": 2}, {"hold": item("fertilizer")},
             {"use": item("fertilizer"), "on": [0, 0, 0]}, wait(5), sees(0, 0, 0, r"\bnutrients\W+100\b"),
             {"use": item("fertilizer"), "on": [0, 0, 0]}, wait(5), {"expect_item": [item("fertilizer"), "==1"]},
             sees(0, 0, 0, r"\bnutrients\W+100\b")),
    ],
    "hops": [harvest("hops", "hops", 4, covers=attr("hops", "dropped by the hops crop"))],
    "terra_wart": [harvest("terra_wart", "terra_wart", 3, covers=attr("terra_wart", "dropped by the terra wart crop at size 3"))],
    "coffee_beans": [
        test("the coffee crop drops beans at sizes other than 4", 2, attr("coffee_beans", "dropped by the coffee crop at sizes other than 4"),
             crop("coffee", 3, 0), crop("coffee", 4, 2), {"break": [0, 0, 0]}, wait(5), {"expect_item": [item("coffee_beans"), "==1"]},
             {"break": [2, 0, 0]}, wait(5), {"expect_item": [item("coffee_beans"), "==1"]}),
    ],
    "grin_powder": [harvest("grin_powder", "venomilia", 5, covers=attr("grin_powder", "a Venomilia crop at size 5 drops it"))],
    "cropnalyzer": [
        test("a cropnalyzer shows the name of a crop", 2, attr("cropnalyzer", "right-click a crop with it to show its name"),
             crop("venomilia", 1, 0), {"give": item("cropnalyzer", 10000), "count": 1}, {"hold": item("cropnalyzer", 10000)},
             {"use": item("cropnalyzer", 10000), "on": [0, 0, 0]}, {"expect_message": "[Vv]enomilia"}),
    ],
    "sticky_resin": [
        test("a treetap on a dry rubber wood hole drops 1 to 3 resin", 2,
             attr("sticky_resin", "a treetap on a dry rubber wood hole drops 1 to 3"),
             put(0, 0, 0, "rubber_wood[hole=dry_north]"), {"give": item("treetap"), "count": 1}, {"hold": item("treetap")},
             {"use": item("treetap"), "on": [0, 0, 0]}, wait(5), {"expect_item": [item("sticky_resin"), ">=1"]},
             {"expect_item": [item("sticky_resin"), "<=3"]}),
    ],
    "treetap": [
        test("a dry hole gives resin and wets", 2, attr("treetap", "a dry hole gives 1 to 3 resin and wets"),
             put(0, 0, 0, "rubber_wood[hole=dry_north]"), {"give": item("treetap"), "count": 1}, {"hold": item("treetap")},
             {"use": item("treetap"), "on": [0, 0, 0]}, wait(5), {"expect_item": [item("sticky_resin"), ">=1"]},
             {"expect_block": [0, 0, 0, f"{item('rubber_wood')}.*hole[^a-z]+wet_"]}),
    ],
}
