"""Charge items: each holds its EU at its tier and takes its rate per tick from a storage block of that tier, which
has plenty of EU. The item sits in the storage's charge slot (slot 0); its charge is the `charge` of its custom data."""

from gen_lib import MOD
from gen_steps import check, put, test, wait
from scenario_text import attr, item
from scenarios.tools import clock

STORAGE = {1: ("batbox", 40000), 2: ("mfe", 60000), 3: ("mfsu", 300000)}


def stack(name, charge):
    """The item in slot 0 of a storage block, with its charge in custom data."""
    return f'[{{Slot:0b,id:"{item(name)}",count:1,components:{{"minecraft:custom_data":{{charge:{charge}}}}}}}]'


def read(name):
    """The charge of the item in the storage at the origin, saved as `name`."""
    return {"ctl": ["command", "data get block {x} {y} {z} Items"], "at": [0, 0, 0],
            "save": {"name": name, "regex": r"charge\D+(\d+)"}}


def charges(name, capacity, rate, tier, covers):
    """Charged from 0 for 10 ticks it takes `rate` per tick; charged from capacity - 1 it becomes `capacity` and no more."""
    block, energy = STORAGE[tier]
    if rate:
        rate_test = test(f"{name} charges at {rate} per tick", 2, covers,
                         clock("ta"), put(0, 0, 0, block, energy=energy, Items=stack(name, 0)), clock("t0"), wait(10), clock("t1"),
                         read("c0"), clock("t2"),
                         check(f"$c0 >= {rate} * ($t1 - $t0 - 2)"), check(f"$c0 <= {rate} * ($t2 - $ta + 2)"))
    cap_test = test(f"{name} holds {capacity} EU", 2, covers,
                    put(0, 0, 0, block, energy=energy, Items=stack(name, capacity - 1)), wait(10), read("c1"),
                    check(f"$c1 == {capacity}"))
    return [rate_test, cap_test] if rate else [cap_test]


def holds(name, capacity, tier, covers):
    """A charge item that holds `capacity` (no charge rate in its text): charged from capacity - 1 it becomes `capacity`."""
    block, energy = STORAGE[tier]
    return test(f"{name} holds {capacity} EU", 2, covers,
                put(0, 0, 0, block, energy=energy, Items=stack(name, capacity - 1)), wait(10), read("c1"),
                check(f"$c1 == {capacity}"))


def unarmoured(name, slot="chest"):
    """Worn, a pack adds no armour points to the player."""
    return test(f"{name} gives no armour", 2, attr(name, "no armour protection"),
                {"attribute": "minecraft:armor", "target": "@s", "save": "bare"}, {"equip": item(name), "slot": slot},
                {"attribute": "minecraft:armor", "target": "@s", "save": "worn"}, check("$worn == $bare"))


SCENARIOS = {
    "chainsaw": charges("chainsaw", 10000, 100, 1, [attr("chainsaw", "holds 10000 EU at tier 1"), attr("chainsaw", "charges at 100")]),
    "diamond_drill": charges("diamond_drill", 10000, 100, 1,
                             [attr("diamond_drill", "holds 10000 EU at tier 1"), attr("diamond_drill", "charges at 100")]),
    "electric_hoe": charges("electric_hoe", 10000, 100, 1,
                            [attr("electric_hoe", "holds 10000 EU at tier 1"), attr("electric_hoe", "charges at 100")]),
    "electric_treetap": charges("electric_treetap", 10000, 100, 1,
                                [attr("electric_treetap", "holds 10000 EU at tier 1"), attr("electric_treetap", "charges at 100")]),
    "mining_drill": charges("mining_drill", 10000, 100, 1,
                            [attr("mining_drill", "holds 10000 EU at tier 1"), attr("mining_drill", "charges at 100")]),
    "electric_wrench": charges("electric_wrench", 12000, 250, 1,
                               [attr("electric_wrench", "holds 12000 EU at tier 1, 250 per tick")]),
    "energy_crystal": charges("energy_crystal", 100000, 250, 2,
                              [attr("energy_crystal", "holds 100000 EU at tier 2, moves 250 EU per tick")]),
    "lapotron_crystal": charges("lapotron_crystal", 1000000, 600, 3,
                                [attr("lapotron_crystal", "holds 1000000 EU at tier 3, moves 600 EU per tick")]),
    "batpack": [holds("batpack", 60000, 1, attr("batpack", "holds 60000 EU at tier 1")), unarmoured("batpack")],
    "lappack": [holds("lappack", 300000, 2, attr("lappack", "holds 300000 EU at tier 2")), unarmoured("lappack")],
}
