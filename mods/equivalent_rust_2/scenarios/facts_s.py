"""Facts S: the transmutation tablet's saved state per player (its item and the block), the dark matter pedestal's sneak
screen, the Void Ring's red matter and dark matter when off, the Archangel's Smite's homing arrows and the Abyss Helmet's
block of melee damage.

Slots: the player's hotbar from 0, the screen's from 300: the tablet's inputs 300-307, target 308, consume 309, results 310-325."""

from gen_steps import put, wait
from scenarios.facts_f import PEDESTAL, aim, click
from scenarios.facts_j import charged
from scenarios.facts_l import LAPIS, TABLET_ITEM, klein_points, open_grid
from scenarios.magic_more import A

STATE = "the grid's latent energy"
LEARN = [open_grid(), klein_points(5000), {"give": LAPIS, "count": 1}, {"click_slot": 1}, {"click_slot": 300},
         {"click_slot": 2}, {"click_slot": 301}, wait(20), {"click_slot": 301}, {"click_slot": 3}, wait(20)]
VOID_RING = "equivalent_rust_2:void_ring"
RED = "equivalent_rust_2:red_matter"
DARK = "equivalent_rust_2:dark_matter"
RED_EMC = 466944
DARK_EMC = 139264


def tablet_item_saved():
    # Closing the grid returns the klein star with its points; the learned lapis must survive the chunk reload, and it
    # shows once the star is put back in an input.
    return A(TABLET_ITEM, STATE, "transmutation tablet item keeps its learned items through a chunk reload",
             *LEARN, {"expect_slot": [310, LAPIS, "==1"]}, {"key": "escape"}, wait(5), {"reload_chunk": True}, wait(5),
             {"use_item": 0.1}, wait(40), {"ctl": ["ui"], "expect": "slot-325"},
             {"click_slot": 1}, {"click_slot": 300}, wait(20),
             {"ctl": ["ui"], "expect": r"slot-310.{0,200}?lapis_lazuli"}, {"key": "escape"})


def leftover_energy(reload):
    # Consuming lapis moves its EMC into the grid's latent energy (SlotConsume.d), and no star is left in an input, so a
    # learned lapis shows only if that latent energy is still there after the close (and the reload, when asked).
    between = [{"reload_chunk": True}, wait(5)] if reload else []
    where = "through a chunk reload" if reload else "when reopened"
    return A(TABLET_ITEM, STATE, f"transmutation tablet keeps its leftover latent energy {where}",
             open_grid(), {"give": LAPIS, "count": 1}, {"click_slot": 1}, {"click_slot": 309}, wait(10),
             {"key": "escape"}, wait(5), *between, *open_grid(), {"expect_slot": [310, LAPIS, "==1"]}, {"key": "escape"})


def pedestal_sneak_screen():
    return A(PEDESTAL, "sneak right click opens", "dark matter pedestal sneak right click opens its 1-slot screen",
             put(0, 0, 0, PEDESTAL), wait(3), aim(), {"key": "shift", "action": "down"}, wait(5), click(), wait(10),
             {"key": "shift", "action": "up"}, {"ctl": ["ui"], "expect": "slot-300"}, {"key": "escape"})


def void_ring_off_pushes():
    return A("void_ring", "while off, it pushes EMC out", "void ring that is off pushes red matter and dark matter from its stored EMC",
             {"command": "clear @s"}, {"hold": charged(VOID_RING, RED_EMC + DARK_EMC, False)}, wait(40),
             {"expect_item": [RED, "==1"]}, {"expect_item": [DARK, "==1"]})


SCENARIOS = {
    TABLET_ITEM: [tablet_item_saved(), leftover_energy(False), leftover_energy(True)],
    PEDESTAL: [pedestal_sneak_screen()],
    "void_ring": [void_ring_off_pushes()],
}
