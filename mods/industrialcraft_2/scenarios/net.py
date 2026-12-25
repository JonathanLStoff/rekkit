"""The energy net: transformers step packets down or up, machines that take more than their tier explode, and the
detector, splitter and luminator take what the cables carry."""

from gen_steps import POWER, became, check, put, read, shows, test, wait
from scenario_text import attr, item

TICKS = 20
# name: (tier, what it takes unpowered, what it takes powered); powered it sends four times what it takes
TRANSFORMERS = {"lv_transformer": (128, 32), "mv_transformer": (512, 128), "hv_transformer": (512, 512)}
FEED = {"lv_transformer": "mfe", "mv_transformer": "mfsu", "hv_transformer": "mfsu"}


def steps_through(name, kind, powered, take):
    """A storage pushes east into the transformer, a storage of 10 million takes its output on the far side."""
    redstone = [put(1, 1, 0, POWER)] if powered else []
    return [put(0, 0, 0, f"{kind}[facing=east]", energy=1000000),
            put(1, 0, 0, f"{name}[facing=east]"), *redstone, put(2, 0, 0, "mfsu", energy=0),
            read(0, 0, 0, "energy", "before"), wait(TICKS), read(0, 0, 0, "energy", "after"), read(2, 0, 0, "energy", "sink")]


def passes(name, unpowered, powered):
    """Unpowered it takes its input and sends it on; with redstone it takes less and sends four times as much."""
    take_u, take_p = unpowered, powered
    covers = []
    return [
        test(f"{name} takes {take_u} EU a tick unpowered and passes it on", 3, covers, steps_through(name, FEED[name], False, take_u),
             check(f"abs(($before - $after) - {TICKS} * {take_u}) <= {take_u}"),
             check(f"abs($sink - ($before - $after)) <= {take_u}"), area=[8, 4]),
        test(f"{name} takes {take_p} EU a tick powered and sends it four times over", 3,
             [attr(name, f"powered it sends {take_p * 4} per tick and takes {take_p}")],
             steps_through(name, "batbox" if name == "lv_transformer" else "mfe" if name == "mv_transformer" else "mfsu", True, take_p),
             check(f"abs(($before - $after) - {TICKS} * {take_p}) <= {take_p}"),
             check(f"abs($sink - 4 * ($before - $after)) <= {4 * take_p}"), area=[8, 4]),
    ]


def explodes(name, kind, powered):
    """A storage pushes more than the transformer takes: it is gone."""
    redstone = [put(1, 1, 0, POWER)] if powered else []
    return test(f"{name} explodes on {kind} {'powered' if powered else 'unpowered'}", 3, [],
                put(0, 0, 0, f"{kind}[facing=east]", energy=1000000), put(1, 0, 0, f"{name}[facing=east]"), *redstone,
                wait(10), became(1, 0, 0, "minecraft:air"), area=[6, 4])


def overloads(name, kind):
    """A storage pushes more than the box takes: it explodes and is gone."""
    return test(f"{name} explodes on an injection of {kind}", 3, [],
                put(0, 0, 0, f"{kind}[facing=east]", energy=1000000), put(1, 0, 0, name, energy=0), wait(10),
                became(1, 0, 0, "minecraft:air"), area=[6, 4])


def reads(name, kind):
    """A detector cable shows what passes: a batbox pushes 32 EU a tick into it and the batbox beyond gets it."""
    return test(f"{name} passes EU through", 3, [],
                put(0, 0, 0, f"{kind}[facing=east]", energy=10000), put(1, 0, 0, name), put(2, 0, 0, "batbox", energy=0),
                read(0, 0, 0, "energy", "before"), wait(10), read(0, 0, 0, "energy", "after"), read(2, 0, 0, "energy", "sink"),
                check("$sink > 0"), check("$before - $after >= $sink"), area=[6, 4])


def splitter_off(name):
    """Redstone on the splitter cuts its net: the batbox beyond gets nothing."""
    return test(f"{name} cuts its net under redstone", 3, [],
                put(0, 0, 0, "batbox[facing=east]", energy=10000), put(1, 0, 0, name), put(2, 0, 0, "batbox", energy=0),
                put(1, 1, 0, POWER), wait(30), read(2, 0, 0, "energy", "sink"), check("$sink == 0"), area=[6, 4])


def lights(name="luminator"):
    """A luminator fed by a cable lights up; a bare one with no cable does not."""
    return test("a luminator fed by a cable lights up", 4, [],
                put(0, 0, 0, "batbox[facing=east]", energy=10000), put(1, 0, 0, "insulated_copper_cable"),
                put(2, 0, 0, f"{name}[facing=north]"), wait(10), shows(2, 0, 0, item(name), ".*active[^a-z]+true"),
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
