"""Open attributes of IC2: weed-ex by hand (the 100 rule), and the wrench's drop chances by machine group.
Each drop test puts a block in a row and wrenches it from the side; the item count on the ground says how many came back."""

from gen_steps import check, put, shows, test, wait
from scenario_text import attr, item
from scenarios.crop_facts import field, plant_at

WEED_EX = item("weed_ex")
WRENCH = item("wrench")
TRIES = 40


def weed_ex_by_hand():
    """Weed-ex in hand: 0 goes to 50, 99 to 149, and 100 is refused (not shown: the 1 in 3 roll, the 150 cap is the cropmatron's)."""
    return test("right-click with weed-ex adds 50 ex: 0 to 50, 99 to 149, 100 refused (not shown: the 1 in 3 roll)", 2,
                [attr("weed_ex", "right-click a crop: +50 Weed-EX storage (refused at 150"),
                 attr("weed_ex", "by hand also at 100)")],
                plant_at(0, ex=0), plant_at(1, ex=99), plant_at(2, ex=100), put(-2, -1, 0, "minecraft:water"),
                {"give": WEED_EX, "count": 3}, {"hold": WEED_EX},
                {"use": WEED_EX, "on": [0, 0, 0]}, wait(2), {"use": WEED_EX, "on": [1, 0, 0]}, wait(2),
                {"use": WEED_EX, "on": [2, 0, 0]}, wait(2),
                field("a", "ex", at=(0, 0, 0)), field("b", "ex", at=(1, 0, 0)), field("c", "ex", at=(2, 0, 0)),
                check("$a == 50"), check("$b == 149"), check("$c == 100"), area=[6, 4])


def wrench_row(machine, rate_text, covers, tries=TRIES):
    """A row of `tries` blocks, each wrenched once: fewer item entities than blocks on the ground means some did not drop
    (not shown: the exact rate, which the 40 tries only bound; a rate of 1.0 would leave 40)."""
    steps = [{"give": WRENCH, "count": 1}, {"hold": WRENCH}]
    for x in range(tries):
        steps += [put(x, 0, 0, machine), {"tp": [x, 0, -1.5]}, {"use": WRENCH, "on": [x, 0, 0]}, wait(2)]
    steps.append({"expect_entity": ["minecraft:item", f"<{tries}"], "radius": tries + 10})
    return test(f"a wrench takes {tries} {machine} blocks and some do not drop (not shown: the exact {rate_text} rate)", 3, covers, *steps,
                area=[tries + 2, 4])


def cable_wrench():
    """TileEntityCable#wrenchCanRemove is false: a wrench leaves a cable where it is, and nothing drops."""
    return test("a wrench leaves a copper cable in place and nothing drops", 3,
                [attr("wrench", "drop chance: generators")],
                put(0, 0, 0, "uninsulated_copper_cable"), {"give": WRENCH, "count": 1},
                {"use": WRENCH, "on": [0, 0, 0]}, wait(10), shows(0, 0, 0, item("uninsulated_copper_cable"), ""),
                {"expect_entity": ["minecraft:item", "==0"], "radius": 6})


DROP = attr("wrench", "drop chance: generators")

SCENARIOS = {
    "weed_ex": [weed_ex_by_hand()],
    "wrench": [
        wrench_row("generator", "0.9", [DROP]),
        wrench_row("macerator", "0.85", [DROP]),
        wrench_row("mass_fabricator", "0.7", [DROP]),
        cable_wrench(),
    ],
}
