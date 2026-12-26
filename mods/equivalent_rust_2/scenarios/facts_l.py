"""Facts L: the transmutation tablet's item (its grid, the outputs shown for its energy), the alchemical tome in the grid
and the mercurial eye's screen and transmutation. The tablet's knowledge kept per player has no relog step, so it is not here.
Slots: the player's hotbar from 0, the screen's from 300: the tablet's inputs 300-307, target 308, consume 309, results 310-325;
the eye's star 300, target 301."""

from gen_steps import became, check, put, test, wait
from scenario_text import attr, item
from scenarios.magic import is_
from scenarios.magic_more import A, hold

TABLET_ITEM = "transmutation_tablet_item"
TOME = "alchemical_tome"
EYE = "mercurial_eye"
KLEIN = item("klein_star_ein")
EYE_ID = item(EYE)
TOME_ID = item(TOME)
TABLET_ID = item(TABLET_ITEM)
LAPIS = "minecraft:lapis_lazuli"
BEDROCK = "minecraft:bedrock"
IRON = "minecraft:iron_block"
DIRT = "minecraft:dirt"
PRISMARINE = "minecraft:prismarine"


def klein_points(points):
    """A klein star with this many points, given to the player (the give's NBT is the star's custom data)."""
    return {"command": f'give @s {KLEIN}[minecraft:custom_data={{points:"{points}"}}]'}


def open_grid():
    return [hold(TABLET_ITEM), {"use_item": 0.1}, wait(40)]


def tablet_item():
    right_air = A(TABLET_ITEM, "right click in air", "transmutation tablet opens the grid in air",
                  hold(TABLET_ITEM), {"use_item": 0.1}, wait(40), {"ctl": ["ui"], "expect": "slot-325"}, {"key": "escape"})
    right_block = A(TABLET_ITEM, "right click in air", "transmutation tablet opens the grid on a block",
                    put(0, 0, 0, "minecraft:stone"), {"use": f"equivalent_rust_2:{TABLET_ITEM}", "on": [0, 0, 0]}, wait(40),
                    {"ctl": ["ui"], "expect": "slot-325"}, {"key": "escape"}, area=[10, 4])
    # Energy comes from a klein star in an input (calculateEMC: currentEnergy = klein points). Lapis is learned when
    # it sits in an input; a result is never an item still on the grid (isOnGridBut), so it shows once taken out.
    learned = A(TABLET_ITEM, "an item with EMC placed", "transmutation tablet learns lapis and shows it as an output",
                open_grid(), klein_points(5000), {"give": LAPIS, "count": 1}, {"click_slot": 1}, {"click_slot": 300},
                {"click_slot": 2}, {"click_slot": 301}, wait(20), {"click_slot": 301}, {"click_slot": 3}, wait(20),
                {"expect_slot": [310, LAPIS, "==1"]}, {"key": "escape"})
    shown = A(TABLET_ITEM, "an output is shown only when", "transmutation tablet output goes when its lapis is taken out",
              open_grid(), klein_points(5000), {"give": LAPIS, "count": 1}, {"click_slot": 1}, {"click_slot": 300},
              {"click_slot": 2}, {"click_slot": 301}, wait(20), {"click_slot": 301}, {"click_slot": 3}, wait(20),
              {"expect_slot": [310, LAPIS, "==1"]}, {"key": "escape"})
    return [right_air, right_block, learned, shown]


def tome():
    in_grid = A(TOME, "placed in the transmutation grid", "tome in the grid makes every item known and shows the target",
                open_grid(), klein_points(5000), {"give": TOME_ID, "count": 1}, {"give": LAPIS, "count": 1},
                {"click_slot": 1}, {"click_slot": 301}, {"click_slot": 2}, {"click_slot": 309},
                # Every item is known once the tome is eaten; with no target the display shows the most valuable
                # item the energy covers (displayResults), so the target (slot 308) limits it. Prismarine has no EMC in
                # the port's table (src/emc.json), so it cannot be a target: lapis (864) is.
                {"click_slot": 3}, {"click_slot": 308}, wait(20),
                {"expect_slot": [310, LAPIS, "==1"]}, {"key": "escape"})
    tome_fed = A(TOME, "it is the one zero-EMC item", "consume slot takes the tome",
                 open_grid(), {"give": TOME_ID, "count": 1}, {"click_slot": 1}, {"click_slot": 309}, wait(10),
                 {"key": "escape"}, {"expect_item": [TOME_ID, "==0"]})
    bedrock_refused = A(TOME, "it is the one zero-EMC item", "consume slot refuses bedrock",
                        open_grid(), {"give": BEDROCK, "count": 1}, {"click_slot": 1}, {"click_slot": 309}, wait(10),
                        {"click_slot": 3}, wait(10), {"expect_slot": [3, BEDROCK, "==1"]}, {"key": "escape"})
    return [in_grid, tome_fed, bedrock_refused]


def eye_pays(name, spot, points):
    """Clears the player, gives a star of `points`, puts it and the iron block into the screen, and right clicks `spot`."""
    return [
        put(*spot, DIRT), {"command": "clear @s"}, hold(EYE), klein_points(points), {"give": IRON, "count": 1},
        {"key": "c"}, wait(5), {"click_slot": 1}, {"click_slot": 300}, {"click_slot": 2}, {"click_slot": 301},
        {"key": "escape"}, wait(5), {"key": "g"}, wait(5), {"key": "g"}, wait(5),
        {"ctl": ["select", EYE_ID]}, {"interact": list(spot), "keep": True}, wait(10),
    ]


def eye():
    screen = A(EYE, "the extra key opens", "mercurial eye's extra key opens its 2-slot screen",
               hold(EYE), {"key": "c"}, wait(5), {"ctl": ["ui"], "expect": "slot-301"}, {"key": "escape"})
    pays = A(EYE, "right click on a block with a Klein star", "mercurial eye transmutes dirt to iron for klein points",
             *eye_pays("pays", (0, 0, 0), 10000), became(0, 0, 0, IRON),
             {"key": "c"}, wait(5), {"click_slot": 300}, {"click_slot": 3}, {"click_slot": 301}, {"click_slot": 4},
             {"key": "escape"}, wait(5), {"ctl": ["select", KLEIN]}, wait(5),
             {"ctl": ["command", "data get entity @s SelectedItem"], "save": {"name": "pts", "regex": r"points\D+(\d+)"}},
             check("$pts == 10000 - 2303"), area=[10, 4])
    refused = A(EYE, "a payment the star", "mercurial eye refuses an iron block its 100 points cannot pay for",
                *eye_pays("refused", (2, 0, 0), 100), is_(2, 0, 0, DIRT), area=[10, 4])
    return [screen, pays, refused]


SCENARIOS = {TABLET_ITEM: tablet_item(), TOME: tome(), EYE: eye()}
