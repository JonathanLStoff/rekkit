"""Reactor facts the other reactor modules leave open: the reactor's explosion at its ceiling and its plating's ceiling,
a reflector's wear to its breaking point, the condensators' limits, and what a uranium cell becomes at 9999 damage."""

from gen_lib import MOD
from gen_steps import POWER, became, check, put, sees, test, wait, saved
from scenarios.reactor_parts import REACTOR, damage_regex, heat, part, part_damage, parts, undamaged
from scenario_text import attr


def heat_at(x, save, field="heat"):
    """The reactor's `field` at [x, 0, 0] from its saved state, saved as `save`."""
    return {"ctl": ["command", "data get block {x} {y} {z} state"], "at": [x, 0, 0],
            "save": {"name": save, "regex": field + r'\D+(\d+)'}}


def damage_at(x, name, save):
    """The damage of the part `name` in the reactor at [x, 0, 0], saved as `save`."""
    return {"ctl": ["command", "data get block {x} {y} {z} Items"], "at": [x, 0, 0],
            "save": {"name": save, "regex": damage_regex(name)}}


def explodes():
    """Heat at the ceiling (10000 of 10000) with a cell and power: the reactor is gone within 40 ticks (two cycles)."""
    return test("the reactor explodes when its heat reaches the ceiling", 3, attr("nuclear_reactor", "explosion at 100%"),
                put(0, 0, 0, REACTOR, Items=parts(part(0, "uranium_cell")), state=saved({"heat": 10000, "output": 0})),
                put(0, 1, 0, POWER), wait(40), became(0, 0, 0, "minecraft:air"))


def plating_ceiling():
    """A reactor plating in the grid raises the reactor's max heat by 1000 over the bare reactor's."""
    return test("a reactor plating raises the reactor's heat ceiling by 1000", 3, attr("nuclear_reactor", "plating raises the max"),
                put(0, 0, 0, REACTOR), wait(25), heat("m0", "max_heat"),
                put(0, 0, 0, REACTOR, Items=parts(part(1, "reactor_plating"))), wait(25), heat("m1", "max_heat"),
                check("$m1 - $m0 == 1000"))


def reflector_breaks(name, limit):
    """A reflector at one wear short of its limit takes one pulse per cycle beside a cell: within 100 ticks it is removed."""
    return test(f"{name} is removed once its wear reaches its limit", 2, attr(name, "breaks at"),
                put(0, 0, 0, REACTOR, Items=parts(part(0, "uranium_cell"), part(1, name, limit - 2))), put(0, 1, 0, POWER),
                wait(100), sees(0, 0, 0, f"^(?!.*{name})"))


def reflector_wears(name):
    """Beside a cell, a reflector takes one wear per cycle: 100 ticks (5 cycles) give 4 to 6."""
    return test(f"{name} wears by one per reactor cycle", 2, [],
                put(0, 0, 0, REACTOR, Items=parts(part(0, "uranium_cell"), part(1, name, 0))), put(0, 1, 0, POWER),
                wait(10), part_damage(name, "u0"), wait(100), part_damage(name, "w1"),
                check("$w1 - $u0 >= 4"), check("$w1 - $u0 <= 6"))


def condensator(name, limit):
    """A condensator takes heat from a neighbour until its limit is full. It takes none from the reactor: its processChamber
    is empty, and only a neighbour's alterHeat fills it (ItemReactorHeatSwitch, ItemReactorUranium). A spread heat exchanger
    (5000 heat, up to 36 a cycle to each neighbour) beside it is that neighbour."""
    return test(f"{name} absorbs reactor heat until full", 2, attr(name, f"takes heat from a part beside it until its {limit} limit"),
                put(0, 0, 0, REACTOR, Items=parts(part(0, name, 1), part(1, "component_heat_exchanger", 5000)),
                    state=saved({"heat": 1000, "output": 0})), put(0, 1, 0, POWER),
                wait(10), damage_at(0, name, "c0"), wait(60), damage_at(0, name, "c1"),
                check("$c1 > $c0"))


def wears_out(block, covers):
    """Twenty cells at 9999 damage: each has a chance 1/3 per cycle to become near-depleted, so one always does."""
    return test(f"a uranium cell at 9999 damage becomes near-depleted ({block})", 3, covers,
                put(0, 0, 0, REACTOR, Items=parts(*[part(i, "uranium_cell", 9999) for i in range(20)])), put(0, 1, 0, POWER),
                wait(40), sees(0, 0, 0, "near_depleted_uranium_cell"))


SCENARIOS = {
    "nuclear_reactor": [explodes(), plating_ceiling()],
    "neutron_reflector": [reflector_breaks("neutron_reflector", 10000), reflector_wears("neutron_reflector")],
    "thick_neutron_reflector": [reflector_breaks("thick_neutron_reflector", 40000)],
    "rsh_condensator": [condensator("rsh_condensator", 20000)],
    "lzh_condensator": [condensator("lzh_condensator", 100000)],
    "uranium_cell": [wears_out("uranium_cell", attr("uranium_cell", "at 9999 it becomes a near-depleted cell"))],
    "near_depleted_uranium_cell": [wears_out("near_depleted_uranium_cell",
                                             attr("near_depleted_uranium_cell", "a uranium cell at damage 9999"))],
}


def stores(name, cap, coolant):
    """A part at one short of its `cap` heat, beside a cell that heats it, is melted (its slot empty) within 60 ticks; the same
    part at 0 stays. The overflow line is the coolant cells' own; the drop is not checked."""
    covers = [attr(name, f"stores {cap}")] + ([attr(name, "overflow melts")] if coolant else [])
    return test(f"{name} melts when it overflows at {cap} heat (not shown: no drop)", 2, covers,
                put(0, 0, 0, REACTOR, Items=parts(part(0, "uranium_cell"), part(1, name, cap - 1))), put(0, 1, 0, POWER),
                put(4, 0, 0, REACTOR, Items=parts(part(0, "uranium_cell"), part(1, name, 0))), put(4, 1, 0, POWER),
                wait(60), sees(0, 0, 0, f"^(?!.*{name})"), sees(4, 0, 0, name))


for _name, _cap, _coolant in [("10k_coolant_cell", 10000, True), ("30k_coolant_cell", 30000, True),
                              ("60k_coolant_cell", 60000, True), ("component_heat_exchanger", 5000, False),
                              ("advanced_heat_exchanger", 10000, False)]:
    SCENARIOS.setdefault(_name, []).append(stores(_name, _cap, _coolant))
