"""The energy net: transformers step packets down or up, machines that take more than their tier explode, and the
detector, splitter and luminator take what the cables carry."""

from gen_steps import POWER, became, check, put, read, shows, test, wait
from scenario_text import attr, item
from scenarios.tools import clock

TICKS = 20
# name: (tier, what it takes unpowered, what it takes powered); powered it sends four times what it takes
TRANSFORMERS = {"lv_transformer": (128, 32), "mv_transformer": (512, 128), "hv_transformer": (512, 512)}
FEED = {"lv_transformer": "mfe", "mv_transformer": "mfsu", "hv_transformer": "mfsu"}


def steps_through(name, kind, powered, take):
    """A storage pushes east into the transformer, a storage of 10 million takes its output on the far side.
    Each reading has a clock before and after it, so the ticks between the two source readings are known (reading takes ticks too)."""
    redstone = [put(1, 1, 0, POWER)] if powered else []
    return [put(0, 0, 0, f"{kind}[facing=east]", energy=1000000),
            put(1, 0, 0, f"{name}[facing={'east' if powered else 'west'}]"), *redstone, put(2, 0, 0, "mfsu", energy=0), wait(3),
            clock("t0"), read(0, 0, 0, "energy", "before"), read(2, 0, 0, "energy", "sinkbefore"), clock("t1"),
            wait(TICKS),
            clock("t2"), read(0, 0, 0, "energy", "after"), read(2, 0, 0, "energy", "sink"), clock("t3")]


def hv_chain():
    """A powered hv transformer sends 2048 EU packets, which no storage takes whole: an unpowered one takes them and passes
    them on in 512 packets to an mfsu. Steady state the far mfsu gets what the source gives up: 512 a tick, the powered take."""
    steps = [put(0, 0, 0, "mfsu[facing=east]", energy=1000000), put(1, 0, 0, "hv_transformer[facing=east]"), put(1, 1, 0, POWER),
             put(2, 0, 0, "hv_transformer[facing=west]"), put(3, 0, 0, "mfsu", energy=0), wait(3),
             clock("t0"), read(0, 0, 0, "energy", "before"), read(3, 0, 0, "energy", "sinkbefore"), clock("t1"),
             wait(TICKS), clock("t2"), read(0, 0, 0, "energy", "after"), read(3, 0, 0, "energy", "sink"), clock("t3")]
    return test("hv_transformer powered sends 2048 packets that an unpowered one takes and passes on to an mfsu", 3,
                [attr("hv_transformer", "powered it sends 2048 per tick and takes 512")], steps,
                check("($before - $after) >= 0.9 * 512 * ($t2 - $t1)"), check("($before - $after) <= 1.1 * 512 * ($t3 - $t0)"),
                check("($sink - $sinkbefore) >= 0.9 * 512 * ($t2 - $t1) - 2048"),
                check("($sink - $sinkbefore) <= 1.1 * 512 * ($t3 - $t0)"), area=[10, 4])


def passes(name, unpowered, powered):
    """Unpowered it takes its input and sends it on; with redstone it takes less and sends it on in packets four times its take.
    Steady state, both the source and the far side move `take` EU a tick: rates are per real tick (between the clocks)."""
    take_u, take_p = unpowered, powered
    covers = []

    def rate_checks(take):
        # the sink may still hold up to one packet (4 x take) that has not gone on yet
        return [check(f"($before - $after) >= 0.9 * {take} * ($t2 - $t1)"), check(f"($before - $after) <= 1.1 * {take} * ($t3 - $t0)"),
                check(f"($sink - $sinkbefore) >= 0.9 * {take} * ($t2 - $t1) - {4 * take}"),
                check(f"($sink - $sinkbefore) <= 1.1 * {take} * ($t3 - $t0)")]

    return [
        test(f"{name} takes {take_u} EU a tick unpowered and passes it on", 3, covers,
             steps_through(name, FEED[name], False, take_u), *rate_checks(take_u), area=[8, 4]),
        test(f"{name} takes {take_p} EU a tick powered and passes it on in packets of {take_p * 4}", 3,
             [attr(name, f"powered it sends {take_p * 4} per tick and takes {take_p}")],
             steps_through(name, "batbox" if name == "lv_transformer" else "mfe" if name == "mv_transformer" else "mfsu", True, take_p),
             *rate_checks(take_p), area=[8, 4]) if name != "hv_transformer" else hv_chain(),
    ]


def explodes(name, kind, powered):
    """A storage pushes more than the transformer takes: it is gone."""
    redstone = [put(1, 1, 0, POWER)] if powered else []
    return test(f"{name} explodes on {kind} {'powered' if powered else 'unpowered'}", 3, [],
                put(0, 0, 0, f"{kind}[facing=east]", energy=1000000), put(1, 0, 0, f"{name}[facing={'east' if powered else 'west'}]"), *redstone,
                wait(10), became(1, 0, 0, "minecraft:air"), area=[6, 4])


def overloads(name, kind):
    """A storage pushes more than the box takes: it explodes and is gone."""
    return test(f"{name} explodes on an injection of {kind}", 3, [],
                put(0, 0, 0, f"{kind}[facing=east]", energy=1000000), put(1, 0, 0, name, energy=0), wait(10),
                became(1, 0, 0, "minecraft:air"), area=[6, 4])


def reads(name, kind):
    """A detector cable shows what passes: ten packets of 32 EU go into it and the batbox beyond gets all 320 (one cable floors to 0 loss).
    The source runs dry, so no packet is in flight when the sink is read."""
    return test(f"{name} passes EU through", 3, [],
                put(0, 0, 0, f"{kind}[facing=east]", energy=320), put(1, 0, 0, name), put(2, 0, 0, "batbox", energy=0),
                wait(40), read(0, 0, 0, "energy", "after"), read(2, 0, 0, "energy", "sink"),
                check("$after == 0"), check("abs($sink - 320) < 0.5"), area=[6, 4])


def splitter_off(name):
    """Redstone on the splitter cuts its net: the batbox beyond gets nothing. Its check runs every 20 ticks
    (TileEntityCableSplitter#g), so the redstone and cable go first and the source comes after the first check."""
    return test(f"{name} cuts its net under redstone", 3, [],
                put(1, 1, 0, POWER), put(1, 0, 0, name), wait(25),
                put(0, 0, 0, "batbox[facing=east]", energy=10000), put(2, 0, 0, "batbox", energy=0),
                wait(40), read(2, 0, 0, "energy", "sink"), check("$sink == 0"), area=[6, 4])


def lights(name="luminator"):
    """A luminator fed by a cable lights up; a bare one with no cable does not."""
    return test("a luminator fed by a cable lights up", 4, [],
                put(0, 0, 0, "batbox[facing=east]", energy=10000), put(1, 0, 0, "insulated_copper_cable"),
                put(2, 0, 0, f"{name}[facing=east]"), wait(10), shows(2, 0, 0, item(name), ".*active[^a-z]+true"),
                area=[6, 4])


# what over-injects each transformer: (storage, powered); a 512 push never beats an unpowered HV or MV safe input
OVER = {"lv_transformer": [("mfsu", False), ("mfe", True)], "mv_transformer": [("mfsu", True)], "hv_transformer": []}

SCENARIOS = {}
for _name in TRANSFORMERS:
    _unp, _pow = TRANSFORMERS[_name]
    SCENARIOS[_name] = passes(_name, _unp, _pow) + [explodes(_name, kind, powered) for kind, powered in OVER[_name]]
SCENARIOS["batbox"] = [overloads("batbox", "mfe")]
SCENARIOS["mfe"] = [overloads("mfe", "mfsu")]
SCENARIOS["mfsu"] = []
SCENARIOS["eu_detector_cable"] = [reads("eu_detector_cable", "batbox")]
SCENARIOS["eu_splitter_cable"] = [splitter_off("eu_splitter_cable")]
SCENARIOS["luminator"] = [lights(), test(
    "a cable feeds a luminator from the block it hangs on, not from its front", 4, attr("luminator", "a cable feeds it only"),
    [[put(x, 0, 0, "batbox[facing=east]", energy=2000), put(x + 1, 0, 0, "insulated_copper_cable"),
      put(x + 1, 1, 0, f"luminator[facing={way}]")] for x, way in ((0, "up"), (4, "down"))], wait(40),
    shows(1, 1, 0, item("luminator"), r"\[.*active=true"), shows(5, 1, 0, item("luminator"), r"\[.*active=false"), area=[8, 4])]
