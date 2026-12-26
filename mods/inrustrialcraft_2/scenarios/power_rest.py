"""The rest of the power lane: the 2049 cables (2048 held), the shock spares at the melt limit, the batbox's six redstone modes,
the transformers' unpowered packets, the electrolyzer's rates and cell refills, the water mill with no fuel, the solar panel's
coal, the reactor's output and the reactor cells. A packet is fed by one source, as in cable_facts.py."""

from gen_steps import POWER, became, check, holds, put, read, saved, test, wait
from gen_steps import items as stacks
from scenarios.reactor_parts import part, part_damage, parts
from scenario_text import attr, item
from scenarios.tools import clock

# the source that gives one packet of exactly the packet's EU: a batbox 32, an mfe 128, an mfsu 512, a powered hv transformer 2048
KINDS = [(32, "batbox"), (128, "mfe"), (512, "mfsu"), (2048, "hv_transformer")]
HV_MELT = ["hv_cable", "insulated_hv_cable", "double_insulated_hv_cable", "quadruple_insulated_hv_cable",
           "eu_detector_cable", "eu_splitter_cable"]
PIG = "@e[type=minecraft:pig,limit=1,sort=nearest]"
PIG_HEALTH = {"data": {"entity": PIG, "path": "Health"}}
MODES = ["Emit if full", "Emit if partially filled", "Emit if empty", "Do not output energy(?! unless)",
         "Do not output energy unless full", "Nothing"]


def feed(packet):
    """A source at the origin that pushes exactly `packet` EU east in one packet; the hv transformer needs redstone to send it whole."""
    kind = next(name for cap, name in KINDS if packet <= cap)
    if kind == "hv_transformer":
        return [put(0, 0, 0, f"{kind}[facing=east]", energy=packet), put(0, 1, 0, POWER)]
    return [put(0, 0, 0, f"{kind}[facing=east]", energy=packet)]


def holds_2048(name):
    """A packet of 2048 EU through the cable leaves it standing."""
    return test(f"{name} holds at 2048 EU (not shown: 2049, no source reaches it)", 2, [attr(name, "melts at 2049")],
                feed(2048), put(1, 0, 0, name), put(2, 0, 0, "hv_transformer[facing=west]", energy=0), wait(20), became(1, 0, 0, item(name)))


def spare(name, packet, covers, note):
    """A pig with no AI on the cable: a packet at this level does not hurt it."""
    return test(f"{name} spares a pig at {packet} EU {note}", 3, covers, feed(packet), put(1, 0, 0, name),
                {"summon": "minecraft:pig", "at": [1, 1, 0], "nbt": "{NoAI:1b}"}, dict(PIG_HEALTH, save="before"), wait(5),
                dict(PIG_HEALTH, save="after"), check("$after == $before"))


def batbox_modes():
    """Each click of the mode button shows the next of the six messages, and the sixth goes back to the first."""
    steps = [put(0, 0, 0, "batbox", energy=0), {"interact": [0, 0, 0]}]
    for text in MODES:
        steps += [{"click_at": [162, 14], "size": [176, 166]}, {"expect_message": "Redstone Behavior: " + text}]
    return test("batbox cycles its six redstone modes (not shown: what each mode does to its signal)", 4,
                [attr("batbox", "redstone modes 0 to 5")], steps)


def lv_transformer():
    """An mfe gives 128 EU to an unpowered lv transformer, and the batbox beyond gets all 128 (4 packets of 32)."""
    return test("lv_transformer takes 128 EU and sends it on (not shown: the rate per tick, only the total after 5 ticks)", 3,
                [attr("lv_transformer", "unpowered it sends up to 4 packets of 32")],
                put(0, 0, 0, "mfe[facing=east]", energy=128), put(1, 0, 0, "lv_transformer[facing=west]"),
                put(2, 0, 0, "batbox", energy=0), wait(5), read(2, 0, 0, "energy", "sink"), check("abs($sink - 128) < 0.5"))


def mv_transformer():
    """An mfsu gives 512 EU to an unpowered mv transformer, and the mfe beyond gets all 512 (4 packets of 128)."""
    return test("mv_transformer takes 512 EU and sends it on (not shown: the rate per tick, only the total after 5 ticks)", 3,
                [attr("mv_transformer", "unpowered it sends up to 4 packets of 128")],
                put(0, 0, 0, "mfsu[facing=east]", energy=512), put(1, 0, 0, "mv_transformer[facing=west]"),
                put(2, 0, 0, "mfe", energy=0), wait(5), read(2, 0, 0, "energy", "sink"), check("abs($sink - 512) < 0.5"))


def hv_transformer():
    """An unpowered hv transformer holding 2048 EU sends all of it on to an mfsu (4 packets of 512)."""
    return test("hv_transformer sends its 2048 EU out unpowered (not shown: no input limit, the rate per tick)", 3,
                [attr("hv_transformer", "unpowered it sends up to 4 packets of 512")],
                put(0, 0, 0, "hv_transformer[facing=west]", energy=2048), put(1, 0, 0, "mfsu", energy=0), wait(5),
                read(1, 0, 0, "energy", "sink"), check("abs($sink - 2048) < 0.5"))


def cell_in(cell):
    """The electrolyzer's slot 1 holds the cell (slot 0, the water, stays empty)."""
    return stacks(None, item(cell))


def charge(title, neighbour, ticks, lo, hi, covers):
    """An electrolyzed cell in an electrolyzer beside an empty `neighbour`: its energy is lo to hi after `ticks`."""
    return test(title, 4, covers, clock("t0"), put(0, 0, 0, "electrolyzer", Items=cell_in("electrolyzed_water_cell")),
                put(1, 0, 0, neighbour, energy=0), wait(ticks), read(1, 0, 0, "energy", "e"), clock("t1"),
                check(f"$e >= {lo / ticks} * ($t1 - $t0)"), check(f"$e <= {hi / ticks} * ($t1 - $t0) + {hi / ticks}"))


def refill(title, neighbour, ticks, lo, hi, covers, level=4):
    """An electrolyzed cell beside an empty neighbour becomes a water cell and the neighbour gets lo to hi EU."""
    return test(title, level, covers, put(0, 0, 0, "electrolyzer", Items=cell_in("electrolyzed_water_cell")),
                put(1, 0, 0, neighbour, energy=0), wait(ticks), {"expect_container": [0, 0, 0, item("water_cell"), ">=1"]},
                read(1, 0, 0, "energy", "e"), check(f"$e >= {lo}"), check(f"$e <= {hi}"))


def water_no_fuel():
    """The water mill in a 3x3x3 of water (its batbox takes the top place): 25 water blocks give about 25 EU per 100 ticks."""
    water = [[x, y, z, "minecraft:water"] for x in range(3) for y in range(3) for z in range(3)
             if (x, y, z) not in ((1, 1, 1), (1, 2, 1))]
    return test("water mill with no fuel makes 1 EU per 100 water blocks around it (not shown: 26, the batbox takes one place)", 4,
                [attr("water_mill", "with no fuel it makes count/100")],
                {"build": water}, put(1, 1, 1, "water_mill"), put(1, 2, 1, "batbox", energy=0), wait(400),
                read(1, 2, 1, "energy", "e"), check("$e >= 60"), check("$e <= 105"))


def reactor_output(name, pulses, covers, lo, hi, level=3):
    """A reactor with one cell sends its pulses out each cycle: an mfsu beside it gets lo to hi EU per 100 ticks, scaled by the game clock."""
    return test(f"{name} sends {pulses} pulses per cycle to an MFSU (not shown: heat effects)", level, covers,
                put(0, 0, 0, "nuclear_reactor", Items=parts(part(0, name))), put(0, 1, 0, POWER), put(1, 0, 0, "mfsu", energy=0),
                {"ctl": ["command", "time query gametime"], "save": {"name": "t0", "regex": r"(\d+)"}}, wait(100),
                read(1, 0, 0, "energy", "sink"),
                {"ctl": ["command", "time query gametime"], "save": {"name": "t1", "regex": r"(\d+)"}},
                check(f"$sink >= {lo} * ($t1 - $t0) / 100"), check(f"$sink <= {hi} * ($t1 - $t0) / 100"))


def depleted_damage():
    """A uranium cell pulses into a depleted cell beside it each cycle: the depleted cell loses 3 to 6 damage in 100 ticks."""
    return test("depleted isotope cell loses one damage per pulse (not shown: the reactor heat term)", 2,
                [attr("depleted_isotope_cell", "each pulse sets damage")],
                put(0, 0, 0, "nuclear_reactor", Items=parts(part(0, "uranium_cell"), part(1, "depleted_isotope_cell", 100))), put(0, 1, 0, POWER),
                part_damage("depleted_isotope_cell", "d0"), wait(100), part_damage("depleted_isotope_cell", "d1"),
                {"expect_value": "$d0 - $d1 >= 3"}, {"expect_value": "$d0 - $d1 <= 6"})


def depleted_to_re_enriched(level, covers, name):
    """A depleted cell at 2 damage takes two pulses and turns into a re-enriched cell in the reactor's slot 1."""
    return test(name, level, covers,
                put(0, 0, 0, "nuclear_reactor", Items=parts(part(0, "uranium_cell"), part(1, "depleted_isotope_cell", 2))),
                put(0, 1, 0, "minecraft:redstone_block"),
                wait(100), {"expect_container": [0, 0, 0, item("re_enriched_uranium_cell"), ">=1"]})


def re_enriched_kept():
    """A re-enriched cell in the reactor's slot 1 is still there after 100 ticks beside a uranium cell."""
    return test("re-enriched cell stays in the reactor (not shown: its damage)", 4, [attr("re_enriched_uranium_cell", "the reactor keeps it")],
                put(0, 0, 0, "nuclear_reactor", Items=parts(part(0, "uranium_cell"), part(1, "re_enriched_uranium_cell"))),
                wait(100), {"expect_container": [0, 0, 0, item("re_enriched_uranium_cell"), ">=1"]})


SCENARIOS = {
    "hv_cable": [holds_2048("hv_cable")],
    "insulated_hv_cable": [holds_2048("insulated_hv_cable")],
    "double_insulated_hv_cable": [holds_2048("double_insulated_hv_cable")],
    "quadruple_insulated_hv_cable": [holds_2048("quadruple_insulated_hv_cable")],
    "eu_detector_cable": [holds_2048("eu_detector_cable")],
    "eu_splitter_cable": [holds_2048("eu_splitter_cable")],
    "insulated_copper_cable": [spare("insulated_copper_cable", 32, [attr("insulated_copper_cable", "shocks entities touching it when more than 32")],
                                     "(not shown: 33 EU, the melt limit, and the hits per 64 EU)")],
    "double_insulated_gold_cable": [spare("double_insulated_gold_cable", 128,
                                          [attr("double_insulated_gold_cable", "shocks entities touching it when more than 128")],
                                          "(not shown: 129 EU, the melt limit)")],
    "batbox": [batbox_modes()],
    "lv_transformer": [lv_transformer()],
    "mv_transformer": [mv_transformer()],
    "hv_transformer": [hv_transformer()],
    "electrolyzer": [
        charge("electrolyzer charges an MFE of tier 2 at 8 EU per tick", "mfe", 200, 1400, 1600,
               [attr("mfe", "an electrolyzer beside it runs at 8")]),
        charge("electrolyzer charges a tier 1 batbox at 2 EU per tick (not shown: tiers 4 and up)", "batbox", 200, 330, 420,
               [attr("electrolyzer", "rate 2 EU per tick")]),
        refill("electrolyzer makes a water cell back for 16000 EU into a tier 2 MFE (not shown: tier 1 cost)", "mfe", 2100,
               15900, 16100, [attr("electrolyzer", "12000 + 2000 x tier")], level=3),
        refill("electrolyzer makes a water cell back for 18000 EU into a tier 3 MFSU (not shown: tier 1 cost)", "mfsu", 700,
               17800, 18200, [attr("electrolyzer", "12000 + 2000 x tier")], level=3),
    ],
    "mfe": [charge("mfe takes 8 EU per tick from an electrolyzer", "mfe", 200, 1400, 1600, [attr("mfe", "an electrolyzer beside it runs at 8")])],
    "mfsu": [charge("mfsu takes 32 EU per tick from an electrolyzer", "mfsu", 200, 5600, 6400,
                    [attr("mfsu", "an electrolyzer beside it runs at 32")])],
    "electrolyzed_water_cell": [
        refill("electrolyzed cell becomes a water cell for 16000 EU at tier 2 (not shown: tier 1 cost)", "mfe", 2100, 15900, 16100,
               [attr("electrolyzed_water_cell", "an electrolyzer turns one back")]),
        refill("electrolyzed cell becomes a water cell for 18000 EU at tier 3 (not shown: tier 1 cost)", "mfsu", 700, 17800, 18200,
               [attr("electrolyzed_water_cell", "an electrolyzer turns one back")]),
    ],
    "water_mill": [water_no_fuel()],
    "lava_cell": [test("geothermal generator burns a lava cell for 20000 EU", 4, [attr("lava_cell", "geothermal generator: 1000 fuel")],
                       put(0, 0, 0, "geothermal_generator", Items=stacks(None, item("lava_cell"))), put(1, 0, 0, "batbox", energy=0),
                       wait(1000), read(1, 0, 0, "energy", "sink"), check("$sink >= 19800"), check("$sink <= 20100"))],
    "geothermal_generator": [test("a geothermal generator takes a lava cell up to 24000 fuel and none above it", 3,
                                  [attr("geothermal_generator", "holds up to 24000")],
                                  [put(x, 0, 0, "geothermal_generator", state=saved({"fuel": fuel, "energy": 32}),
                                       Items=stacks(None, item("lava_cell"))) for x, fuel in ((0, 24500), (3, 20000))], wait(20),
                                  holds(0, 0, 0, item("lava_cell"), "==1"), holds(3, 0, 0, item("lava_cell"), "==0"), area=[6, 4])],
    "solar_panel": [test("solar panel keeps coal in its slot (no fuel)", 3, [attr("solar_panel", "no fuel")],
                         put(0, 0, 0, "solar_panel", Items=stacks("minecraft:coal")), wait(100), holds(0, 0, 0, "minecraft:coal", "==1"))],
    "nuclear_reactor": [reactor_output("uranium_cell", 1, [attr("nuclear_reactor", "each 20-tick cycle, uranium pulses set the output")],
                                       350, 500)],
    "dual_uranium_cell": [reactor_output("dual_uranium_cell", 4, [attr("dual_uranium_cell", "two-cell fuel")], 1400, 2000, level=2)],
    "quad_uranium_cell": [reactor_output("quad_uranium_cell", 12, [attr("quad_uranium_cell", "four-cell fuel")], 4200, 6000, level=2)],
    "depleted_isotope_cell": [depleted_damage(),
                              depleted_to_re_enriched(2, [attr("depleted_isotope_cell", "at 0 or less it becomes")],
                                                      "depleted isotope cell at 0 damage becomes a re-enriched cell")],
    "re_enriched_uranium_cell": [depleted_to_re_enriched(4, [attr("re_enriched_uranium_cell", "a depleted isotope cell that takes a pulse")],
                                                         "depleted isotope cell that takes a pulse becomes re-enriched (4)"),
                                 re_enriched_kept()],
}
