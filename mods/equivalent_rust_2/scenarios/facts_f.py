"""Facts F: the dark matter pedestal's right click and its cooldown, its redstone switch, and the items that only said "is given".
Each test names the attribute it measures.

Not covered here, see the report: the pedestal's sneak screen, the bags, the energy condenser, the gem, dark matter, the
harvest band, the klein stars' bars and the energy collector's sun bar."""

from gen_steps import put, test, wait
from scenario_text import attr, item
from scenarios.devices import BAND, machine

PEDESTAL = "dark_matter_pedestal"
RIGHT = "right click toggles the effect of the item on it, with a 20 tick cooldown (60 for the volcanite and evertide amulets)"
REDSTONE = "a redstone signal toggles the effect, except the Archangel's Smite, which only the player can toggle"
REDSTONE_BLOCK = "minecraft:redstone_block"
VOLCANITE = item("volcanite_amulet")
SMITE = item("archangels_smite")


def aim():
    """Looks at the pedestal, so the raw clicks below land on it."""
    return {"ctl": ["look-at-block", "{x}", "{y}", "{z}"], "at": [0, 0, 0]}


def click():
    return {"ctl": ["mouse", "right", "click"]}


def is_on(value):
    """The pedestal's saved state says whether it is on (`true` or `false`)."""
    return {"ctl": ["command", "data get block {x} {y} {z} state"], "at": [0, 0, 0], "expect": rf'on\W+{value}'}


def right_click_cooldown():
    # Two clicks with nothing between: the 20 tick cooldown lets only the first one switch it on.
    return test(f"{PEDESTAL} two clicks inside the cooldown switch it once, a click after it switches it off", 3,
                [attr(PEDESTAL, RIGHT)],
                machine(PEDESTAL, slots={0: BAND}), wait(3), aim(), click(), click(), wait(3), is_on("true"),
                wait(40), click(), wait(3), is_on("false"))


def volcanite_cooldown():
    # The volcanite amulet's cooldown is 60 ticks, and it switches itself off when that ends.
    return test(f"{PEDESTAL} volcanite amulet switches on once, then switches itself off after its 60 tick cooldown", 4,
                [attr(PEDESTAL, RIGHT)],
                machine(PEDESTAL, slots={0: VOLCANITE}), wait(3), aim(), click(), click(), wait(3), is_on("true"),
                wait(90), is_on("false"))


def redstone_switch():
    # A powered block beside the pedestal switches it once: it is still on after more ticks.
    return test(f"{PEDESTAL} a redstone block beside it switches it on once", 4, [attr(PEDESTAL, REDSTONE)],
                machine(PEDESTAL, slots={0: BAND}), wait(3), put(1, 0, 0, REDSTONE_BLOCK), wait(5), is_on("true"),
                wait(40), is_on("true"))


def smite_no_redstone():
    # The Archangel's Smite is switched only by the player: a redstone block beside it leaves it on.
    return test(f"{PEDESTAL} a redstone block does not switch the Archangel's Smite", 4, [attr(PEDESTAL, REDSTONE)],
                machine(PEDESTAL, slots={0: SMITE}), wait(3), aim(), click(), wait(3), is_on("true"),
                put(1, 0, 0, REDSTONE_BLOCK), wait(40), is_on("true"))


def given(name, title):
    """The item is given to the player, and is in the inventory after the give."""
    return test(f"{title} is given to the player", 1, [],
                {"give": item(name), "count": 1}, {"expect_item": [item(name), ">=1"]})


SCENARIOS = {
    PEDESTAL: [right_click_cooldown(), volcanite_cooldown(), redstone_switch(), smite_no_redstone()],
    "alchemical_tome": [given("alchemical_tome", "Alchemical Tome")],
    "transmutation_tablet_item": [given("transmutation_tablet_item", "Transmutation Tablet")],
    "mercurial_eye": [given("mercurial_eye", "Mercurial Eye")],
    "dark_matter": [given("dark_matter", "Dark Matter")],
}
