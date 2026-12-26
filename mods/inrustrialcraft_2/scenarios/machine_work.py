"""Furnaces, the mass fabricator, the electrolyzer, the recycler and the injection limits of the machines that take 32 EU."""

from gen_lib import MOD
from gen_steps import became, check, holds, items, put, read, test, wait
from scenario_text import attr, item
from scenarios.tools import clock

GLASS = "minecraft:glass"
SAND = "minecraft:sand"
COAL = "minecraft:coal"
COBBLE = "minecraft:cobblestone"
POWER = "minecraft:redstone_block"


def block(name):
    return f"{MOD}:{name}"


def over32(name, covers):
    """A batbox pushes 32 EU a tick into the machine and it stays; an MFE pushes more and the machine is gone."""
    stays = test(f"{name} takes 32 EU a tick and stays", 3, covers,
                 put(0, 0, 0, "batbox[facing=east]", energy=10000), put(1, 0, 0, f"{name}[facing=north]"), wait(20),
                 became(1, 0, 0, block(name)))
    boom = test(f"{name} explodes on an injection over 32 EU", 3, covers,
                put(0, 0, 0, "mfe[facing=east]", energy=1000000), put(1, 0, 0, f"{name}[facing=north]"), wait(10),
                became(1, 0, 0, "minecraft:air"), area=[6, 4])
    return [stays, boom]


def fabricator_redstone():
    """Unpowered the fabricator takes energy from the batbox; with redstone beside it, none."""
    def run(name, powered, covers):
        redstone = [put(1, 1, 0, POWER)] if powered else []
        check_it = check("$e == 0") if powered else check("$e > 0")
        return test(name, 4, covers, *redstone, put(0, 0, 0, "batbox[facing=east]", energy=10000),
                    put(1, 0, 0, "mass_fabricator", energy=0), wait(20), read(1, 0, 0, "energy", "e"), check_it)
    covers = [attr("mass_fabricator", "redstone power stops it taking energy")]
    return [run("mass fabricator with redstone takes no energy", True, covers),
            run("mass fabricator without redstone takes energy", False, covers)]


def iron_reload():
    """The smelt is 80 ticks in when the chunk is saved and reloaded; it still finishes at 160, not 160 after the reload."""
    return test("iron furnace keeps its smelt across a chunk reload", 3, attr("iron_furnace", "fuel and progress saved"),
                put(0, 0, 0, "iron_furnace", Items=items(SAND, COAL)), wait(80), {"reload_chunk": True}, wait(90),
                holds(0, 0, 0, GLASS))


def electrolyzer_mfe():
    """An electrolyzer drains an MFE at 70% charge or above and powers it at 30% or below; between those it leaves it alone."""
    covers = [attr("electrolyzer", "drains it at 70% charge or above, powers it at 30% or below")]

    def pair(name, own, mfe, check_it):
        # the drain needs a water cell in slot 0 (canDrain); an MFE at 70% or more is found within 16 ticks
        return test(name, 3, covers, put(0, 0, 0, "electrolyzer", energy=own, Items=items(item("water_cell"))),
                    put(1, 0, 0, "mfe", energy=mfe), wait(80),
                    read(1, 0, 0, "energy", "m"), check(check_it))
    # an MFE holds 600000 EU: 90% is 540000 (a 54000 MFE is at 9%, and the electrolyzer powers that one)
    return [pair("electrolyzer drains an MFE at 90% charge", 0, 540000, "$m < 540000"),
            pair("electrolyzer leaves an MFE at 66% charge alone", 0, 396000, "$m == 396000"),
            pair("electrolyzer powers an MFE at 10% charge", 10000, 60000, "$m > 60000"),
            pair("electrolyzer leaves an MFE at 40% charge alone", 10000, 240000, "$m == 240000")]


def recycler_items(stack):
    """64 of `stack` in a recycler that a batbox feeds; the scrap it makes is in the output after 3000 ticks."""
    return [put(0, 0, 0, "batbox[facing=east]", energy=40000), put(1, 0, 0, "recycler[facing=north]", Items=items((stack, 64))),
            wait(3000)]


def recycler_scrap():
    """Of 64 cobblestone, about 8 give scrap (1 in 8); 64 giving none is not plausible, so at least 2 is checked."""
    return [test("recycler makes scrap from 64 cobblestone", 3, attr("recycler", "1 in 8 items gives a scrap"),
                 recycler_items(COBBLE), holds(1, 0, 0, item("scrap"), ">=2")),
            test("recycler makes scrap from 64 cobblestone (scrap item)", 2, attr("scrap", "a recycler makes one for 1 in 8"),
                 recycler_items(COBBLE), holds(1, 0, 0, item("scrap"), ">=2"))]


def recycler_blacklist():
    """Sticks are blacklisted: 64 of them give no scrap."""
    return test("recycler gives no scrap for a blacklisted item", 3, attr("recycler", "blacklisted items give nothing"),
                recycler_items("minecraft:stick"), holds(1, 0, 0, item("scrap"), "==0"))


def macerator_overclock(count, drop, finish, covers):
    """With `count` overclockers the macerator draws `drop` EU over 100 ticks and makes sand at `finish` ticks, not before."""
    upgrades = [(item("overclocker_upgrade"), count)]
    return test(f"macerator with {count} overclocker{'s' if count > 1 else ''} runs in {finish} ticks", 4, covers,
                put(0, 0, 0, "macerator[facing=north]", energy=3000, Items=items(COBBLE, None, None, *upgrades)),
                clock("c0"), read(0, 0, 0, "energy", "before"), clock("c1"), wait(100), clock("c2"), read(0, 0, 0, "energy", "after"), clock("c3"),
                check(f"$before - $after >= {(drop - 20) / 100} * ($c2 - $c1)"), check(f"$before - $after <= {(drop + 20) / 100} * ($c3 - $c0)"),
                wait(finish - 165), holds(0, 0, 0, "minecraft:sand", "==0"), wait(60),
                holds(0, 0, 0, "minecraft:sand", ">=1"))


def macerator_upgrades():
    covers = [attr("macerator", "upgrades: 1 overclocker 3 EU per tick over 280 ticks")]  # level 4, the fact's own level
    return [macerator_overclock(1, 300, 280, covers), macerator_overclock(2, 500, 196, covers)]


def induction_over128():
    """An MFSU pushes more than 128 EU a tick into an induction furnace, which explodes."""
    return test("induction furnace explodes on an injection over 128 EU", 3, attr("induction_furnace", "explodes on an injection over 128 EU"),
                put(0, 0, 0, "mfsu[facing=east]", energy=1000000), put(1, 0, 0, "induction_furnace[facing=north]"), wait(10),
                became(1, 0, 0, "minecraft:air"), area=[6, 4])


def magnetizer_buffer():
    """The magnetizer holds 100 EU."""
    return test("magnetizer buffer is 100 EU", 2, attr("magnetizer", "buffer 100 EU"),
                put(0, 0, 0, "magnetizer"), read(0, 0, 0, "eu_capacity", "cap"), check("$cap == 100"))


SCENARIOS = {name: over32(name, [attr(name, "explodes on an injection over 32 EU")])
             for name in ["macerator", "extractor", "compressor", "electric_furnace"]}
SCENARIOS["magnetizer"] = over32("magnetizer", [attr("magnetizer", "buffer 100 EU")]) + [magnetizer_buffer()]
SCENARIOS["macerator"] += macerator_upgrades()
SCENARIOS["induction_furnace"] = [induction_over128()]
SCENARIOS["mass_fabricator"] = fabricator_redstone() + [
    test("mass fabricator makes no UU-matter under 1000000 EU", 3, attr("mass_fabricator", "1000000 EU per UU-matter"),
         put(0, 0, 0, "mass_fabricator", energy=999999), wait(20), holds(0, 0, 0, item("uu_matter"), "==0")),
    test("mass fabricator makes UU-matter at 1000000 EU", 3, attr("mass_fabricator", "1000000 EU per UU-matter"),
         put(0, 0, 0, "mass_fabricator", energy=1000000), wait(20), holds(0, 0, 0, item("uu_matter"), ">=1"))]
SCENARIOS["iron_furnace"] = [
    test("iron furnace smelts with vanilla coal and no EU", 2, attr("iron_furnace", "takes vanilla fuel and uses no EU"),
         put(0, 0, 0, "iron_furnace", Items=items(SAND, COAL)), wait(170), holds(0, 0, 0, GLASS)),
    test("iron furnace smelts in 160 ticks", 3, attr("iron_furnace", "160 ticks per smelt"),
         put(0, 0, 0, "iron_furnace", Items=items(SAND, COAL)), wait(60), holds(0, 0, 0, GLASS, "==0"),
         wait(110), holds(0, 0, 0, GLASS)),
    test("iron furnace waits for room in its output", 3, attr("iron_furnace", "160 ticks per smelt"),
         put(0, 0, 0, "iron_furnace", Items=items(SAND, COAL, (GLASS, 64))), wait(170), holds(0, 0, 0, SAND, "==1")),
    iron_reload()]
SCENARIOS["uu_matter"] = [
    test("the mass fabricator makes one UU-matter per 1000000 EU", 2, attr("uu_matter", "the mass fabricator makes one per 1000000 EU"),
         put(0, 0, 0, "mass_fabricator", energy=999999), wait(20), holds(0, 0, 0, item("uu_matter"), "==0"),
         put(0, 0, 0, "mass_fabricator", energy=1000000), wait(20), holds(0, 0, 0, item("uu_matter"), ">=1"))]
SCENARIOS["electrolyzer"] = electrolyzer_mfe() + [
    test("electrolyzer makes an electrolyzed cell at 20000 EU", 3, attr("electrolyzer", "20000 EU makes an electrolyzed cell"),
         put(0, 0, 0, "electrolyzer", energy=20000, Items=items(item("water_cell"))), put(1, 0, 0, "mfe", energy=540000), wait(60),
         holds(0, 0, 0, item("electrolyzed_water_cell")), holds(0, 0, 0, item("water_cell"), "==0")),
    test("electrolyzer under 20000 EU makes no electrolyzed cell", 3, attr("electrolyzer", "20000 EU makes an electrolyzed cell"),
         put(0, 0, 0, "electrolyzer", energy=19999, Items=items(item("water_cell"))), wait(60),
         holds(0, 0, 0, item("electrolyzed_water_cell"), "==0"))]
SCENARIOS["water_cell"] = [
    test("electrolyzer turns a water cell into an electrolyzed cell at 20000 EU", 4,
         attr("water_cell", "an electrolyzer turns one into an electrolyzed cell for 20000 EU"),
         put(0, 0, 0, "electrolyzer", energy=20000, Items=items(item("water_cell"))), put(1, 0, 0, "mfe", energy=540000), wait(60),
         holds(0, 0, 0, item("electrolyzed_water_cell")))]
SCENARIOS["recycler"] = recycler_scrap()[:1] + [recycler_blacklist()]
SCENARIOS["scrap"] = [recycler_scrap()[1]]


def pump_charge():
    """A pump on water with an empty cell fills it after 200 EU of charge ticks: 200 EU does it, 100 EU does not."""
    covers = [attr("pump", "1 EU makes 1 charge tick")]
    return [test("pump fills a cell with 200 EU", 3, covers,
                 put(1, 0, 0, "minecraft:chest"), put(0, 0, 0, "pump", energy=200, Items=items(item("empty_cell"))),
                 put(0, -1, 0, "minecraft:water"), wait(230), holds(1, 0, 0, item("water_cell"), "==1")),
            test("pump does not fill a cell with 100 EU", 3, covers,
                 put(0, 0, 0, "pump", energy=100, Items=items(item("empty_cell"))), put(0, -1, 0, "minecraft:water"), wait(230),
                 holds(0, 0, 0, item("water_cell"), "==0"))]


SCENARIOS["pump"] = pump_charge()
