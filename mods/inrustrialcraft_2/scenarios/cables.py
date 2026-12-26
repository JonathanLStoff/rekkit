"""Cables: the loss per block, the melt limit, the shock, the join, the paint and what a reload keeps."""

import math

from gen_steps import became, check, put, read, shows, test, wait
from scenario_text import attr, item

# name: (loss per block, melt limit in EU per path)
CABLES = {
    "insulated_copper_cable": (0.2, 33), "uninsulated_copper_cable": (0.3, 33), "gold_cable": (0.5, 129),
    "insulated_gold_cable": (0.45, 129), "double_insulated_gold_cable": (0.4, 129), "hv_cable": (1.0, 2049),
    "insulated_hv_cable": (0.95, 2049), "double_insulated_hv_cable": (0.9, 2049),
    "quadruple_insulated_hv_cable": (0.8, 2049), "glass_fibre_cable": (0.025, 513),
    "ultra_low_current_cable": (0.025, 6), "eu_detector_cable": (0.5, 2049), "eu_splitter_cable": (0.5, 2049),
}
# cables in a row whose loss adds up to a whole number of EU per packet
RUN = {"insulated_copper_cable": 5, "uninsulated_copper_cable": 10, "gold_cable": 2, "insulated_gold_cable": 20,
       "double_insulated_gold_cable": 5, "hv_cable": 3, "insulated_hv_cable": 20, "double_insulated_hv_cable": 10,
       "quadruple_insulated_hv_cable": 5, "glass_fibre_cable": 40, "eu_detector_cable": 2, "eu_splitter_cable": 2}
# name: (storage that pushes into it, whether a pig beside it is hurt): the shock threshold sits under the push
SHOCK = {"uninsulated_copper_cable": ("batbox", True), "gold_cable": ("batbox", True), "insulated_copper_cable": ("mfe", True),
         "insulated_gold_cable": ("mfe", True), "double_insulated_gold_cable": ("mfsu", True), "hv_cable": ("batbox", True),
         "insulated_hv_cable": ("mfsu", True), "double_insulated_hv_cable": ("mfsu", False),
         "quadruple_insulated_hv_cable": ("mfsu", False), "glass_fibre_cable": ("mfsu", False),
         "ultra_low_current_cable": ("batbox", True)}
PAINT_NOT = ("uninsulated_copper_cable", "gold_cable", "hv_cable", "ultra_low_current_cable", "eu_detector_cable", "eu_splitter_cable")
ENERGY = {"batbox": 10000, "mfe": 1000000, "mfsu": 10000000}
#: a plain copper cable that can take paint, the control for the paint tests
CONTROL = "insulated_copper_cable"


def source(kind, x, y, z):
    """A storage pushes east, full enough to keep pushing."""
    return put(x, y, z, f"{kind}[facing=east]", energy=ENERGY[kind])


def loses(name, n, loss, covers):
    """A batbox holding 24 packets of 32 EU pushes them east into n cables and an empty batbox. Java floors the summed loss
    per packet (EnergyNet#emit), and the float sum can fall just under: 10 x 0.3 is 2.9999999999999996, so 2 EU, not 3.
    The source runs dry, so no packet is in flight when the sink is read."""
    total = 0.0
    for _ in range(n):  # not sum(): Python's makes up for the rounding, Java's loop does not
        total += loss
    whole = math.floor(total)
    packets = 24
    return test(f"{name} loses {whole} EU per packet over {n} cables", 2, covers,
                put(0, 0, 0, "batbox[facing=east]", energy=32 * packets), [put(i, 0, 0, name) for i in range(1, n + 1)],
                put(n + 1, 0, 0, "batbox", energy=0), wait(40), read(0, 0, 0, "energy", "after"), read(n + 1, 0, 0, "energy", "sink"),
                check("$after == 0"), check(f"abs($sink - {packets * (32 - whole)}) < 0.5"), area=[n + 4, 4])


def melts(name, kind):
    """The empty mfsu draws the packets: with no sink nothing flows, and nothing can melt."""
    return test(f"{name} melts under {kind}", 2, [], put(2, 0, 0, "mfsu", energy=0), source(kind, 0, 0, 0), put(1, 0, 0, name), wait(20),
                became(1, 0, 0, "minecraft:air"))


def stays(name, kind):
    return test(f"{name} stays under {kind}", 2, [], put(2, 0, 0, "mfsu", energy=0), source(kind, 0, 0, 0), put(1, 0, 0, name), wait(20),
                became(1, 0, 0, item(name)))


SHOCKS = {"hv_cable": "shocks entities touching it on any packet over 0 EU",
          "ultra_low_current_cable": "shocks entities touching it when more than 3 EU passes"}


def shock(name, kind, hurt, covers):
    """A golem (100 health: a pig dies of two shocks) with no AI beside the cable: it loses health when the push is over the threshold, and not when it is not."""
    pig = "@e[type=minecraft:iron_golem,limit=1,sort=nearest]"
    return test(f"{name} {'shocks' if hurt else 'does not shock'} a golem beside it", 3, covers,
                source(kind, 0, 0, 0), put(1, 0, 0, name), {"summon": "minecraft:iron_golem", "at": [1, 0, 1], "nbt": "{NoAI:1b}"},
                {"data": {"entity": pig, "path": "Health"}, "save": "before"}, put(2, 0, 0, "mfsu", energy=0), wait(40),
                {"data": {"entity": pig, "path": "Health"}, "save": "after"},
                check("$after < $before" if hurt else "$after == $before"))


def joins(name):
    """Two cables of one kind in a row pass a packet on to a batbox beyond them."""
    return test(f"{name} joins its neighbour", 4, [], source("batbox", 0, 0, 0), put(1, 0, 0, name), put(2, 0, 0, name),
                put(3, 0, 0, "batbox", energy=0), wait(10), read(3, 0, 0, "energy", "sink"), check("$sink > 0"), area=[6, 4])


def keeps_flow(name):
    """After its chunk reloads a cable still carries: the batbox beyond gets more EU."""
    return test(f"{name} still carries after its chunk reloads", 5, [], source("batbox", 0, 0, 0), put(1, 0, 0, name),
                put(2, 0, 0, "batbox", energy=0), wait(5), {"reload_chunk": True}, wait(5), read(2, 0, 0, "energy", "before"),
                wait(10), read(2, 0, 0, "energy", "after"), check("$after > $before"), area=[6, 4])


def paint(name):
    """A red painter on this cable does nothing, while the same painter colours a copper cable beside it."""
    return test(f"{name} cannot be painted", 2, [attr(name, "cannot be painted")], put(0, 0, 0, name), put(2, 0, 0, CONTROL),
                {"give": item("red_painter"), "count": 1}, {"use": item("red_painter"), "on": [0, 0, 0]},
                {"use": item("red_painter"), "on": [2, 0, 0]}, wait(2), shows(2, 0, 0, item(CONTROL), ".*color[^a-z]+red"),
                {"expect_block": [0, 0, 0, item(name) + "(?!.*color)"]})


SCENARIOS = {}
for _name, (_loss, _melt) in CABLES.items():
    _body = attr(_name, f"loss {_loss}")
    _list = [keeps_flow(_name)] if _melt > 6 else []
    if _name in RUN:
        _list.append(loses(_name, RUN[_name], _loss, [] if "(" in _body else [_body]))
    if _melt < 512:
        _list.append(melts(_name, "mfsu"))
    if _melt == 33:
        _list.append(stays(_name, "batbox"))
    elif 6 < _melt <= 129:
        _list.append(stays(_name, "mfe"))
    elif _melt >= 513:
        _list.append(stays(_name, "mfsu"))
    if _melt == 6:
        _list.append(melts(_name, "batbox"))
    if _name in SHOCK:
        _kind, _hurt = SHOCK[_name]
        _list.append(shock(_name, _kind, _hurt, [attr(_name, SHOCKS[_name])] if _name in SHOCKS else []))
    if _melt > 6:
        _list.append(joins(_name))
    if _name in PAINT_NOT:
        _list.append(paint(_name))
    SCENARIOS[_name] = _list
