"""Reactor parts: fuel cells, vents, exchangers and platings. A part's heat or wear is its `minecraft:damage` in the reactor's
Items; the reactor's own heat and ceiling are the `heat` and `max_heat` of its saved state (the `state` key)."""

from gen_lib import MOD
from gen_steps import POWER, check, put, saved, test, wait
from scenario_text import attr, item

REACTOR = "nuclear_reactor"
COOLANT = "10k_coolant_cell"


def part(slot, name, damage=None):
    """A part in a grid slot, with its damage when one is given (its heat, or its wear)."""
    comp = "" if damage is None else f',components:{{"minecraft:damage":{damage}}}'
    return f'{{Slot:{slot}b,id:"{item(name)}",count:1{comp}}}'


def parts(*found):
    return "[" + ",".join(found) + "]"


def part_damage(name, save):
    """The damage of the part `name` in the reactor's data, saved as `save`."""
    return {"ctl": ["command", "data get block {x} {y} {z} Items"], "at": [0, 0, 0],
            "save": {"name": save, "regex": f'{MOD}:{name}"' + r'[^}]*?minecraft:damage\D+(\d+)'}}


def heat(save, field="heat"):
    """The reactor's `field` (heat or max_heat) from its saved state, saved as `save`."""
    return {"ctl": ["command", "data get block {x} {y} {z} state"], "at": [0, 0, 0],
            "save": {"name": save, "regex": field + r'\D+(\d+)'}}


def one_per_cycle(cell, text, level=3):
    """Run 100 ticks (5 cycles): the cell's damage rises by 4 to 6."""
    return test(f"{cell} takes one damage per reactor cycle", level, attr(cell, text),
                put(0, 0, 0, REACTOR, Items=parts(part(0, cell, 0))), put(0, 1, 0, POWER), wait(10), part_damage(cell, "d0"),
                wait(100), part_damage(cell, "d1"), {"expect_value": "$d1 - $d0 >= 4"}, {"expect_value": "$d1 - $d0 <= 6"})


def vents(name, covers, own, reactor=0):
    """A vent at 500 damage loses `own` of its heat per cycle (4 to 6 cycles in 100 ticks), and `reactor` of the reactor's."""
    kw = {"Items": parts(part(0, name, 500))}
    if reactor:
        kw["state"] = saved({"heat": 1000, "output": 0})
    steps = [put(0, 0, 0, REACTOR, **kw), wait(10), part_damage(name, "v0")]
    checks = []
    if reactor:
        steps.append(heat("h0"))
    steps += [wait(100), part_damage(name, "v1")]
    checks += [check(f"$v0 - $v1 >= {4 * own}"), check(f"$v0 - $v1 <= {6 * own}")]
    if reactor:
        steps.append(heat("h1"))
        checks += [check(f"$h0 - $h1 >= {4 * reactor}"), check(f"$h0 - $h1 <= {6 * reactor}")]
    return test(f"{name} vents its heat each cycle", 2, covers, steps, checks)


def plating(name, amount):
    """The reactor's ceiling with the plating in its grid is `amount` above the bare reactor's."""
    return test(f"{name} raises the heat ceiling by {amount}", 2, attr(name, "raises the heat ceiling by"),
                put(0, 0, 0, REACTOR), wait(25), heat("m0", "max_heat"),
                put(0, 0, 0, REACTOR, Items=parts(part(1, name))), wait(25), heat("m1", "max_heat"),
                check(f"$m1 - $m0 == {amount}"))


def pulses(name, count, covers, lo=80, hi=100, heat_per_cycle=None):
    """Each pulse sends 5 EU per tick: 100 ticks sends `count` times 5 times the ticks it runs (after the first cycle)."""
    steps = [put(0, 0, 0, REACTOR, Items=parts(part(0, name))), put(0, 1, 0, POWER), put(1, 0, 0, "batbox", energy=0),
             wait(100), {"data": [1, 0, 0, "energy"], "save": "sink"}]
    checks = [check(f"$sink >= {5 * count * lo}"), check(f"$sink <= {5 * count * hi}")]
    if heat_per_cycle:
        steps.append(heat("h"))
        checks += [check(f"$h >= {4 * heat_per_cycle}"), check(f"$h <= {5 * heat_per_cycle}")]
    return test(f"{name} sends {count} pulses per cycle", 2, covers, steps, checks)


def exchange(name, covers, drop, gain_neighbour=None, gain_reactor=None, start=5000):
    """An exchanger at `start` heat moves `drop` per cycle; its neighbours and the reactor (1000 heat) take their share."""
    steps = [put(0, 0, 0, REACTOR, Items=parts(part(0, name, start), part(1, COOLANT, 0)), state=saved({"heat": 1000, "output": 0})),
             wait(10), part_damage(name, "x0"), part_damage(COOLANT, "c0"), heat("h0"),
             wait(100), part_damage(name, "x1"), part_damage(COOLANT, "c1"), heat("h1")]
    checks = [check(f"$x0 - $x1 >= {4 * drop}"), check(f"$x0 - $x1 <= {6 * drop}")]
    if gain_neighbour:
        checks += [check(f"$c1 - $c0 >= {4 * gain_neighbour}"), check(f"$c1 - $c0 <= {6 * gain_neighbour}")]
    if gain_reactor:
        checks += [check(f"$h1 - $h0 >= {4 * gain_reactor}"), check(f"$h1 - $h0 <= {6 * gain_reactor}")]
    return test(f"{name} moves heat each cycle", 2, covers, steps, checks)


def reactor_exchange(name, covers, rate):
    """An exchanger beside the reactor only: it moves `rate` heat per cycle to the reactor (heat 1000)."""
    return test(f"{name} moves heat to the reactor", 2, covers,
                put(0, 0, 0, REACTOR, Items=parts(part(0, name, 5000)), state=saved({"heat": 1000, "output": 0})),
                wait(10), heat("h0"), wait(100), heat("h1"),
                check(f"$h1 - $h0 >= {4 * rate}"), check(f"$h1 - $h0 <= {6 * rate}"))


SCENARIOS = {
    "uranium_cell": [
        one_per_cycle("uranium_cell", "10000 damage, one per cycle"),
        pulses("uranium_cell", 1, attr("uranium_cell", "one-cell fuel"), heat_per_cycle=4),
    ],
    "dual_uranium_cell": [one_per_cycle("dual_uranium_cell", "10000 damage, one per cycle it runs"),
                          pulses("dual_uranium_cell", 4, [])],
    "quad_uranium_cell": [one_per_cycle("quad_uranium_cell", "10000 damage, one per cycle it runs"),
                          pulses("quad_uranium_cell", 12, [], lo=80, hi=100)],
    "heat_vent": [vents("heat_vent", attr("heat_vent", "vents 6 of its own heat each cycle"), 6)],
    "advanced_heat_vent": [vents("advanced_heat_vent", attr("advanced_heat_vent", "vents 12 of its own heat each cycle"), 12)],
    "reactor_heat_vent": [vents("reactor_heat_vent", attr("reactor_heat_vent", "vents 5 of its own heat and 5"), 5, reactor=5)],
    "overclocked_heat_vent": [vents("overclocked_heat_vent",
                                    attr("overclocked_heat_vent", "vents 20 of its own heat and 36"), 20, reactor=36)],
    "reactor_plating": [plating("reactor_plating", 1000)],
    "heat_capacity_reactor_plating": [plating("heat_capacity_reactor_plating", 2000)],
    "containment_reactor_plating": [plating("containment_reactor_plating", 500)],
    "advanced_heat_exchanger": [exchange("advanced_heat_exchanger",
                                         attr("advanced_heat_exchanger", "each cycle moves up to 24"), 32, 24, 8)],
    "heat_exchanger": [exchange("heat_exchanger", attr("heat_exchanger", "each cycle levels heat"), 16, 12, 4, start=2500)],
    "reactor_heat_exchanger": [reactor_exchange("reactor_heat_exchanger",
                                                attr("reactor_heat_exchanger", "each cycle moves up to 72"), 72)],
}
