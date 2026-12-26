"""Facts H: the energy condenser's output per target EMC, its refusal of a damaged target, and its intake from a collector.

The stored energy is kept in 1/80 units (`scaled_energy`); iron ingot is 256 EMC, so one iron costs 20480 units."""

from gen_steps import check, holds, put, saved, test, wait
from scenario_text import attr
from scenarios.devices import DIAMOND, IRON, NOON, grows, machine, raw, state

BLOCK = "energy_condenser"
IRON_UNITS = 256 * 80
DAMAGED_SWORD = '{Slot:0b,id:"minecraft:diamond_sword",count:1,components:{"minecraft:damage":50}}'


def makes_one_per_emc():
    # Three irons' worth of stored EMC and 8000 units spare: three irons come out beside the target, 8000 stay.
    return test(f"{BLOCK} makes one target item for each target's EMC stored", 3,
                [attr(BLOCK, "makes one target item for each target's EMC stored; the GUI shows the buffer as EMC")],
                machine(BLOCK, {"scaled_energy": 3 * IRON_UNITS + 8000}, {0: IRON}), wait(5),
                holds(0, 0, 0, IRON, "==4"), state("after", "scaled_energy"), check("$after == 8000"))


def damaged_target_makes_nothing():
    # A damaged target is worth 0 in the original's getTargetValue (the int cast drops the share), so the condenser
    # neither condenses nor absorbs its input iron.
    return test(f"{BLOCK} with a damaged target makes nothing and absorbs nothing", 3,
                [attr(BLOCK, "a damaged target is worth 0 EMC (the original drops the ")],
                put(0, 0, 0, BLOCK, state=saved({"scaled_energy": 3 * IRON_UNITS}),
                    Items=raw(DAMAGED_SWORD, '{Slot:1b,id:"minecraft:iron_ingot",count:64}')),
                wait(5), holds(0, 0, 0, IRON, "==64"), state("after", "scaled_energy"), check("$after == %d" % (3 * IRON_UNITS)))


def takes_from_collector():
    # The energy collector (mk1) puts 16 units a tick at noon into the condenser beside it, with a diamond as target.
    return grows(f"{BLOCK} takes energy from a collector beside it", 4,
                 [attr(BLOCK, "accepts energy from an adjacent collector or relay side while it can condense, up to the buffer cap")],
                 [NOON, machine("energy_collector_mk1", {"sun_time": 0}),
                  machine(BLOCK, {"scaled_energy": 0}, {0: DIAMOND}, (1, 0, 0))],
                 ("scaled_energy", (1, 0, 0)), 16)


GEM = "equivalent_rust_2:gem_of_eternal_density"


def gem_off_pushes_gold():
    # Off, the gem's dump pays its stored 2048 EMC out as one gold ingot (dump order: red, dark, diamond, gold, ...).
    # The gem is off by default: it is never switched on here.
    gem = f"{GEM}[custom_data={{charged:'{{\"fuel_remaining\":2048,\"active\":false}}'}}]"
    return test("gem_of_eternal_density while off pushes gold out of its stored EMC", 4,
                [attr("gem_of_eternal_density", "while off, it pushes red matter, dark matter, diamond, gold, iron and cobblestone out of its stored EMC")],
                {"hold": gem}, wait(40), {"expect_item": ["minecraft:gold_ingot", ">=1"]})


SCENARIOS = {
    BLOCK: [makes_one_per_emc(), damaged_target_makes_nothing(), takes_from_collector()],
    "gem_of_eternal_density": [gem_off_pushes_gold()],
}
