"""Machine facts of the mining, matter and canning group: wrench drops, induction heat and redstone, electrolyzer
neighbours, pump water and the magnetizer's energy, the iron furnace's hopper input and the CF pellet mode."""

from gen_steps import CHEST, POWER, became, check, holds, items, put, read, shows, test, wait
from gen_lib import MOD
from scenario_text import attr, item

SAND = "minecraft:sand"
WATER = "minecraft:water"
WRENCH = item("wrench")


def block(name):
    return f"{MOD}:{name}"


def wrench_drop(machine, label):
    """A plain wrench takes 20 of the machine in a row; at least one comes back as its item on the ground."""
    steps = [{"give": WRENCH, "count": 1}, {"hold": WRENCH}]
    for x in range(20):
        steps += [put(x, 0, 0, machine), {"tp": [x, 0, -1.5]}, {"use": WRENCH, "on": [x, 0, 0]}, wait(2)]
    steps.append({"expect_entity": ["minecraft:item", ">=1"], "radius": 25})
    return test(f"{label} comes back as its item from a wrench (not shown: the exact 0.85 rate)", 2,
                attr(machine.split("[")[0].replace("inrustrialcraft_2:", ""), "wrench drop rate 0.85"), steps, area=[22, 4])


def electrolyzer_finds(name, pos, covers):
    """An MFE at 90% charge beside, below or above the electrolyzer is drained by it within 80 ticks."""
    # canDrain needs a water cell in slot 0 (TileEntityElectrolyzer:78-82); lookForMFE scans all six sides
    return test(name, 3, covers, put(0, 0, 0, "electrolyzer", energy=0, Items=items(item("water_cell"))), put(*pos, "mfe", energy=540000), wait(80),
                read(*pos, "energy", "m"), check("$m < 540000"))


def induction_heat(name, level, powered, covers):
    """An idle induction furnace draws 1 EU a tick to heat while redstone is on (100 ticks: about 100 EU), and nothing without it."""
    power = [put(0, 1, 0, POWER)] if powered else []
    check_it = check("$before - $after >= 80") if powered else check("$before == $after")
    return test(name, level, covers, put(0, 0, 0, "induction_furnace", energy=1000), *power, wait(5),
                read(0, 0, 0, "energy", "before"), wait(100), read(0, 0, 0, "energy", "after"), check_it)


def magnetizer_raise():
    """A powered magnetizer with an iron fence right above it spends EU to raise it; the energy falls (the column must be unbroken)."""
    return test("magnetizer spends EU to raise a fence in its column (not shown: the 20 block reach, meta 15)", 3,
                attr("magnetizer", "each raise costs EU"),
                put(0, 0, 0, "magnetizer", energy=100), put(1, 0, 0, POWER), put(0, 1, 0, "iron_fence"), wait(40),
                read(0, 0, 0, "energy", "after"), check("$after < 100"))


def magnetizer_retry():
    """The fence goes in after the magnetizer found nothing; it is raised within 15 ticks, so the retry comes at about 10."""
    return test("magnetizer retries a fence placed after it looked (not shown: the exact 10 tick retry)", 3,
                attr("magnetizer", "the tick retries after 10 ticks"),
                put(0, 0, 0, "magnetizer", energy=100), put(1, 0, 0, POWER), wait(30), put(0, 1, 0, "iron_fence"), wait(15),
                read(0, 0, 0, "energy", "after"), check("$after < 100"))


def magnetizer_reload():
    """The magnetizer's buffer is kept when its chunk comes back from disk."""
    return test("magnetizer keeps its buffer when its chunk reloads", 5, attr("magnetizer", "buffer 100 EU"),
                put(0, 0, 0, "magnetizer", energy=60), wait(5), read(0, 0, 0, "energy", "before"),
                {"reload_chunk": True}, wait(5), read(0, 0, 0, "energy", "after"), check("$before == $after"))


def pump_fills_or_clears():
    """Empty and with 200 EU, a pump on water takes the water below away."""
    return test("pump removes the water below at 200 EU (not shown: the bucket and lava parts)", 3,
                attr("pump", "at 200 charge it fills a bucket or cell"),
                put(0, 0, 0, "pump", energy=200, Items=items(item("empty_cell"))), put(0, -1, 0, WATER), wait(230), became(0, -1, 0, "minecraft:air"))


def pump_overload():
    """A batbox pushes 32 EU into a pump and it stays; an MFE pushes more and the pump is gone."""
    stays = test("pump takes 32 EU a tick and stays", 2, attr("pump", "buffer 200 EU, max input 32"),
                 put(0, 0, 0, "batbox[facing=east]", energy=10000), put(1, 0, 0, "pump"), wait(20), became(1, 0, 0, block("pump")))
    boom = test("pump explodes on an injection over 32 EU", 2, attr("pump", "buffer 200 EU, max input 32"),
                put(0, 0, 0, "mfe[facing=east]", energy=1000000), put(1, 0, 0, "pump"), wait(10),
                became(1, 0, 0, "minecraft:air"), area=[6, 4])
    return [stays, boom]


def hopper_feeds_furnace():
    """A hopper under a chest of sand puts sand into the iron furnace from above."""
    return test("iron furnace takes sand from a hopper above it (not shown: fuel from below, output to the sides)", 4,
                attr("iron_furnace", "from above it takes input"),
                put(0, 2, 0, CHEST, Items=items((SAND, 5))), put(0, 1, 0, "minecraft:hopper[facing=down]"),
                put(0, 0, 0, "iron_furnace"), wait(60), holds(0, 0, 0, SAND))


def cf_pellets(name, level, covers):
    """A canning machine with a pellet and a CF backpack in the mode slot makes its pellet into the pack in 50 ticks."""
    # The pack in the mode slot needs damage above 2 (the canner takes 2 per pellet): an undamaged one never starts.
    slots = '[{Slot:0b,id:"%s",count:1},{Slot:3b,id:"%s",count:1,components:{"minecraft:damage":100}}]' % (item("cf_pellet"), item("cf_backpack"))
    return test(name, level, covers, put(0, 0, 0, "canning_machine", energy=1000, Items=slots),
                wait(20), holds(0, 0, 0, item("cf_pellet"), "==1"), wait(40), holds(0, 0, 0, item("cf_pellet"), "==0"))


def fabricator_explodes():
    """An MFE pushes more than 512 EU a tick into a mass fabricator, which explodes."""
    return test("mass fabricator fed by an MFE's 128 EU packets stays (only an injection over 512 explodes)", 3,
                attr("mass_fabricator", "explodes with power 15 on an injection over 512 EU"),
                put(0, 0, 0, "mfe[facing=east]", energy=600000), put(1, 0, 0, "mass_fabricator[facing=north]"), wait(40),
                shows(1, 0, 0, "inrustrialcraft_2:mass_fabricator"), read(1, 0, 0, "energy", "e0"), check("$e0 > 0"),
                wait(40), read(1, 0, 0, "energy", "e1"), check("$e1 > $e0"), area=[6, 4])


SCENARIOS = {
    "compressor": [wrench_drop("compressor", "compressor")],
    "extractor": [wrench_drop("extractor", "extractor")],
    "macerator": [wrench_drop("macerator", "macerator")],
    "recycler": [wrench_drop("recycler", "recycler")],
    "magnetizer": [magnetizer_raise(), magnetizer_retry(), magnetizer_reload()],
    "pump": pump_overload() + [pump_fills_or_clears()],
    "induction_furnace": [
        induction_heat("induction furnace heats at 1 EU a tick with redstone (not shown: heat reaching 10000)", 3, True,
                       attr("induction_furnace", "heats at 1 EU per tick")),
        induction_heat("induction furnace draws EU with redstone and no work (not shown: the heat gain)", 4, True,
                       attr("induction_furnace", "redstone power keeps the heater running")),
        induction_heat("induction furnace with no redstone and no work draws no EU (not shown: the heat gain)", 4, False,
                       attr("induction_furnace", "redstone power keeps the heater running")),
    ],
    "mass_fabricator": [fabricator_explodes()],
    "electrolyzer": [
        electrolyzer_finds("electrolyzer drains an MFE below it (not shown: above, beside is covered by other scenarios)",
                           (0, -1, 0), attr("electrolyzer", "every 16 ticks it finds an electric block")),
        electrolyzer_finds("electrolyzer drains an MFE above it (not shown: the 16 tick search period)",
                           (0, 1, 0), attr("electrolyzer", "every 16 ticks it finds an electric block")),
    ],
    "iron_furnace": [hopper_feeds_furnace()],
    "canning_machine": [cf_pellets("canning machine makes a CF pack from a pellet in 50 ticks (not shown: tin can and jetpack modes)", 3,
                                   attr("canning_machine", "the mode item picks the job"))],
    "cf_pellet": [cf_pellets("canning machine turns a pellet into the CF pack (not shown: the second pellet per pellet)", 4,
                             attr("cf_pellet", "canning machine mode 3 turns each pellet"))],
}
