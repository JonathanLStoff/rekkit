"""Facts I: the dark matter a Void Ring or Gem of Eternal Density makes from its stored EMC (off, and on with a target below
dark matter), and the gem's stored EMC kept through a chunk reload.

Dark matter is 139264 EMC and a diamond 8192, so a store of one dark matter and one diamond's worth dumps both when off."""

from gen_steps import check, put, saved, test, wait
from scenario_text import attr
from scenarios.devices import raw

GEM = "equivalent_rust_2:gem_of_eternal_density"
VOID_RING = "equivalent_rust_2:void_ring"
DARK = "equivalent_rust_2:dark_matter"
DIAMOND = "minecraft:diamond"
DARK_EMC = 139264
DIAMOND_EMC = 8192


def charged(item, fuel, active):
    """The item with its charge in custom data, as the port keeps it."""
    flag = "true" if active else "false"
    return item + "[custom_data={charged:'{\"fuel_remaining\":%d,\"active\":%s}'}]" % (fuel, flag)


def off_pushes_dark(item, short):
    # Off, the store pays one dark matter first (dump order: red, dark, diamond), then one diamond from the 8192 left.
    return test(f"{short} that is off pushes dark matter from its stored EMC", 4,
                [attr("dark_matter", "a Void Ring or Gem of Eternal Density that is off pushes dark matter")],
                {"command": "clear @s"}, {"hold": charged(item, DARK_EMC + DIAMOND_EMC, False)}, wait(40), {"expect_item": [DARK, "==1"]})


def on_condenses_dark(item, short):
    # On, with diamonds (8192 EMC, below dark matter): each tick takes the cheapest item, so the dark matter made stays
    # until the diamonds are gone; then it is condensed too, towards red matter.
    return test(f"{short} that is on turns stored EMC into dark matter when the target is below dark matter", 4,
                [attr("dark_matter", "a Void Ring or Gem of Eternal Density turns stored EMC into dark matter when the target is below dark matter")],
                {"command": "clear @s"}, {"hold": charged(item, DARK_EMC, True)}, {"give": DIAMOND, "count": 640}, wait(20),
                {"expect_item": [DARK, ">=1"]})


GEM_IN_SLOT = ('{Slot:1b,id:"' + GEM + '",count:1,components:{"minecraft:custom_data":'
               "{charged:'{\"fuel_remaining\":100,\"active\":false}'}}}")


def gem_keeps_stored_emc():
    # The gem sits in a condenser's slot with 100 stored (iron, the cheapest it makes, costs 256); after a chunk reload the number is still there.
    return test("gem_of_eternal_density keeps its stored EMC through a chunk reload", 5,
                [attr("gem_of_eternal_density", "its stored EMC is kept as an NBT int")],
                {"command": "clear @s"}, put(0, 0, 0, "energy_condenser", state=saved({"scaled_energy": 0}), Items=raw(GEM_IN_SLOT)),
                wait(5), {"reload_chunk": True}, wait(5),
                {"ctl": ["command", "data get block {x} {y} {z}"], "at": [0, 0, 0],
                 "save": {"name": "fuel", "regex": r"fuel_remaining\W+(-?\d+)"}},
                check("$fuel == 100"))


SCENARIOS = {
    "dark_matter": [
        off_pushes_dark(GEM, "gem_of_eternal_density"),
        off_pushes_dark(VOID_RING, "void_ring"),
        on_condenses_dark(GEM, "gem_of_eternal_density"),
        on_condenses_dark(VOID_RING, "void_ring"),
    ],
    "gem_of_eternal_density": [gem_keeps_stored_emc()],
}
