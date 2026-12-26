"""What the other reactor modules leave open: how much heat the vents and exchangers hold, how strong the blast is, that parts cool
without redstone, and the reinforced door."""

from gen_steps import POWER, became, check, keeps, put, saved, sees, shows, test, wait
from scenarios.reactor_parts import COOLANT, REACTOR, clock, cycle_checks, heat, part, part_damage, parts
from scenario_text import attr, item

STONE = [4, 0, 4]  # The reactor's place in its stone, 9 x 5 x 9.
HOT = saved({"heat": 100000, "output": 0})


def holds_heat(name, cap, start):
    """One heat short of `cap` beside a quad cell (96 a cycle) the part melts; with none it stays."""
    return test(f"{name} melts when it overflows at {cap} heat", 2, attr(name, start),
                put(0, 0, 0, REACTOR, Items=parts(part(0, "quad_uranium_cell"), part(1, name, cap - 1))), put(0, 1, 0, POWER),
                put(4, 0, 0, REACTOR, Items=parts(part(0, "quad_uranium_cell"), part(1, name, 0))), put(4, 1, 0, POWER),
                wait(60), sees(0, 0, 0, f"^(?!.*{name})"), sees(4, 0, 0, name), area=[6, 4])


def blast(save, *grid):
    """A redstone-powered reactor past its ceiling in a block of stone (the reactor melts only when powered); the stone its blast leaves is saved as `save`."""
    x, y, z = STONE
    return [
        {"build": [[a, b, c, "minecraft:stone"] for a in range(9) for b in range(5) for c in range(9) if [a, b, c] != STONE]},
        put(x, y, z, REACTOR, Items=parts(*grid), state=HOT), put(x, y + 1, z, POWER), wait(45), became(x, y, z, "minecraft:air"),
        {"blocks": [0, 0, 0, 8, 4, 8, "minecraft:stone"], "save": save}]


def blasts(name, level, covers, less, more):
    """The blast with the grid `less` leaves more stone than the one with `more`."""
    return test(name, level, covers, blast("less", *less), blast("more", *more), check("$less > $more"), area=[9, 9])


def slots(name, count):
    """`count` of a part in the three columns a reactor without chambers has."""
    return [part(9 * (i // 3) + i % 3, name) for i in range(count)]


def reflects(name):
    """A cell alone gives one pulse a cycle, beside a reflector two; each wears the reflector by one."""
    return test(f"{name} sends a pulse back and wears", 2, attr(name, "reflects a pulse"),
                put(0, 0, 0, REACTOR, Items=parts(CELL)), put(0, 1, 0, POWER), wait(45), heat("alone", "output"),
                put(0, 0, 0, REACTOR, Items=parts(CELL, part(1, name, 5))), wait(45), heat("both", "output"), part_damage(name, "w"),
                check("$alone == 1"), check("$both == 2"), check("$w >= 6"))


def fuel_blast(name, text, level=2):
    return blasts(f"{name} strengthens the reactor's blast (not shown: the exact power)", level, attr(name, text), [],
                  slots(name, 18))


def takes_from_neighbour(name, text, rate):
    """Five cycles take `rate` heat each from the coolant cell beside the part, and none from one that stands apart."""
    return test(f"{name} draws {rate} heat per cycle from its neighbour", 2, attr(name, text),
                put(0, 0, 0, REACTOR, Items=parts(part(0, COOLANT, 5000), part(1, name))), wait(5), clock("t0"), part_damage(COOLANT, "c0"),
                wait(100), part_damage(COOLANT, "c1"), clock("t1"), *cycle_checks("$c0 - $c1", rate, "t0", "t1"))


def weakens(name, text, level=2):
    return blasts(f"{name} weakens the reactor's blast (not shown: the exact factor)", level, attr(name, text), slots(name, 18), [])


def wool(x, degrees):
    """A reactor of this heat in the middle of a 5 x 5 x 5 block of wool."""
    return [{"build": [[x + a, b, c, "minecraft:white_wool"] for a in range(5) for b in range(5) for c in range(5) if (a, b, c) != (2, 2, 2)]},
            put(x + 2, 2, 2, REACTOR, state=saved({"heat": degrees, "output": 0}))]


FOURTH = part(3, "uranium_cell", 5)
COLUMNS = [put(1, 0, 0, REACTOR, Items=parts(FOURTH)), wait(30), sees(1, 0, 0, "^(?!.*uranium_cell)"),
           put(1, 0, 0, REACTOR), put(0, 0, 0, "reactor_chamber"), put(1, 0, 0, REACTOR, Items=parts(FOURTH)), wait(30),
           sees(1, 0, 0, "uranium_cell")]
PASSED = [put(3, 0, 0, REACTOR, Items=parts(part(0, "uranium_cell", 5))), put(3, 1, 0, POWER), put(4, 0, 0, "reactor_chamber"),
          put(5, 0, 0, "batbox[facing=east]"), wait(100), {"data": [5, 0, 0, "energy"], "save": "sent"}, check("$sent >= 300")]
CELL = part(0, "uranium_cell", 5)
SCENARIOS = {
    "heat_vent": [holds_heat("heat_vent", 1000, "stores 1000")],
    "advanced_heat_vent": [holds_heat("advanced_heat_vent", 1000, "stores 1000")],
    "heat_exchanger": [holds_heat("heat_exchanger", 2500, "stores 2500")],
    "reactor_heat_exchanger": [holds_heat("reactor_heat_exchanger", 5000, "stores 5000")],
    "containment_reactor_plating": [weakens("containment_reactor_plating", "multiplies heat effects")],
    "neutron_reflector": [reflects("neutron_reflector"), weakens("neutron_reflector", "lowers explosion power", 3)],
    "thick_neutron_reflector": [reflects("thick_neutron_reflector"), weakens("thick_neutron_reflector", "lowers explosion power", 3)],
    "uranium_cell": [blasts("uranium cells strengthen the reactor's blast (not shown: exactly 2 each)", 2,
                            attr("uranium_cell", "explosion +2"), [], slots("uranium_cell", 18))],
    "reactor_plating": [weakens("reactor_plating", "multiplies heat effects")],
    "dual_uranium_cell": [fuel_blast("dual_uranium_cell", "explosion +4")],
    "quad_uranium_cell": [fuel_blast("quad_uranium_cell", "explosion +8")],
    "component_heat_vent": [takes_from_neighbour("component_heat_vent", "removes 4 heat", 4)],
    "component_heat_exchanger": [takes_from_neighbour("component_heat_exchanger", "each cycle moves up to 36", 36)],
    "heating_cell": [
        blasts("heating cells strengthen the reactor's blast by a tenth of their count", 3, attr("heating_cell", "adds count"), [],
               [cell.replace("count:1", "count:64") for cell in slots("heating_cell", 18)]),
        test("a heating cell gives its neighbour 1 heat a cycle, and none in a reactor at 1000", 2, attr("heating_cell", "each cycle sends 1 heat"),
             put(0, 0, 0, REACTOR, Items=parts(part(0, "heating_cell"), part(1, "10k_coolant_cell", 100))), wait(10),
             part_damage("10k_coolant_cell", "c0"), wait(100), part_damage("10k_coolant_cell", "c1"), check("$c1 - $c0 >= 4"), check("$c1 - $c0 <= 6"),
             put(0, 0, 0, "minecraft:air"), wait(2),
             put(0, 0, 0, REACTOR, Items=parts(part(0, "heating_cell"), part(1, "10k_coolant_cell", 100)), state=saved({"heat": 1000, "output": 0})),
             wait(110), part_damage("10k_coolant_cell", "hot"), check("$hot == 100"))],
    "nuclear_reactor": [
        test("a reactor has three columns, and one more for a chamber (not shown: up to nine)", 2, attr("nuclear_reactor", "GUI grid of 6"), COLUMNS),
        test("a chamber adds a column and passes energy on (not shown: 1200 EU)", 4, attr("nuclear_reactor", "reactor chambers add"), COLUMNS,
             put(0, 0, 0, "minecraft:air"), PASSED),
        test("a reactor at 4500 heat sets the wool around it on fire, one at 3500 does not", 3, attr("nuclear_reactor", "heat effects start"),
             wool(0, 4500), wool(8, 3500), wait(600), {"blocks": [0, 0, 0, 4, 4, 4, "minecraft:white_wool"], "save": "hot"},
             {"blocks": [8, 0, 0, 12, 4, 4, "minecraft:white_wool"], "save": "cold"}, check("$hot < 124"), check("$cold == 124"), area=[14, 6]),
        test("a reactor without redstone still cools", 3, [],
             put(0, 0, 0, REACTOR, Items=parts(CELL, part(9, "reactor_heat_vent")), state=saved({"heat": 1000, "output": 0})),
             wait(5), heat("h0"), wait(100), heat("h1"), part_damage("uranium_cell", "d"), check("$h1 < $h0"), check("$d == 5"))],
    "reactor_chamber": [
        test("a chamber opens the reactor's grid", 2, attr("reactor_chamber", "next to a nuclear reactor"),
             put(1, 0, 0, REACTOR, Items=parts(CELL)), put(0, 0, 0, "reactor_chamber"), {"interact": [0, 0, 0]}, wait(5),
             {"expect_slot": [300, ".*uranium_cell", "==1"]}),
        test("a chamber adds a fourth column (not shown: up to nine)", 2, attr("reactor_chamber", "the grid is 3 plus"), COLUMNS),
        test("a chamber passes the reactor's energy on (not shown: 1200 EU)", 4, attr("reactor_chamber", "passes up to 1200"), PASSED),
        test("a chamber breaks without a reactor", 3, [], put(0, 0, 0, "reactor_chamber"), wait(5), became(0, 0, 0, "minecraft:air")),
        keeps("its fourth column of parts", put(1, 0, 0, REACTOR, Items=parts(part(3, "uranium_cell", 5))), put(0, 0, 0, "reactor_chamber"),
              wait(30), at=(1, 0, 0), seen=["uranium_cell"])],
    "reinforced_door": [
        test("a reinforced door opens and closes with redstone", 2, attr("reinforced_door", "opens and closes"),
             {"use": item("reinforced_door"), "on": [0, -1, 0]}, wait(5), shows(0, 0, 0, "reinforced_door", r"\[.*open=false"),
             put(1, 0, 0, POWER), wait(5), shows(0, 0, 0, "reinforced_door", r"\[.*open=true"),
             put(1, 0, 0, "minecraft:air"), wait(5), shows(0, 0, 0, "reinforced_door", r"\[.*open=false"))],
}
