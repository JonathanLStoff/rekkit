"""Cables, from one table: the loss per block, the melt limit, the shock, the join and the paint, and what a reload keeps.
A source holds exactly the packet it is fed, so each limit is tested at the limit and one less."""

from gen_steps import POWER, became, check, merge, put, read, shows, test, wait
from scenario_text import attr, item

# name: (loss per block, melt limit in EU per path, shock: a pig beside it is hit on a packet over this; None: no shock fact)
CABLES = {
    "uninsulated_copper_cable": (0.3, 33, 8), "insulated_copper_cable": (0.2, 33, 32),
    "gold_cable": (0.5, 129, 8), "insulated_gold_cable": (0.45, 129, 32), "double_insulated_gold_cable": (0.4, 129, 128),
    "hv_cable": (1.0, 2049, 0), "insulated_hv_cable": (0.95, 2049, 128), "double_insulated_hv_cable": (0.9, 2049, 512),
    "quadruple_insulated_hv_cable": (0.8, 2049, None), "glass_fibre_cable": (0.025, 513, None),
    "ultra_low_current_cable": (0.025, 6, 3), "eu_detector_cable": (0.5, 2049, None), "eu_splitter_cable": (0.5, 2049, None),
}
# these never shock: the packet just under the melt limit must not hurt the pig
NEVER = {"glass_fibre_cable", "quadruple_insulated_hv_cable"}
# the cables with a join fact; the paintable ones also keep apart when painted in different colours
JOINS = ["uninsulated_copper_cable", "insulated_copper_cable", "gold_cable", "insulated_gold_cable",
         "double_insulated_gold_cable", "hv_cable", "insulated_hv_cable", "double_insulated_hv_cable", "quadruple_insulated_hv_cable"]
PAINTABLE = ["insulated_copper_cable", "insulated_gold_cable", "double_insulated_gold_cable", "insulated_hv_cable",
             "double_insulated_hv_cable", "quadruple_insulated_hv_cable"]
# the source that gives one packet of up to its voltage: a batbox 32, an mfe 128, an mfsu 512, a powered hv transformer 2048
KINDS = [(32, "batbox"), (128, "mfe"), (512, "mfsu"), (2048, "hv_transformer")]


def feed(packet, x=0, y=0, z=0):
    """A source at x,y,z that pushes exactly `packet` EU east in one packet; the hv transformer needs redstone to send it whole."""
    kind = next(name for cap, name in KINDS if packet <= cap)
    if kind == "hv_transformer":
        return [put(x, y, z, f"{kind}[facing=east]", energy=packet), put(x, y + 1, z, POWER)]
    return [put(x, y, z, f"{kind}[facing=east]", energy=packet)]


def loss(name, per_block, limit):
    """A packet through ten cables arrives short by ten times the loss per block."""
    packet = min(32, limit - 1)
    return test(f"{name} loss per packet over 10 cables", 2, [attr(name, f"loss {per_block}")], feed(packet),
                [put(i, 0, 0, name) for i in range(1, 11)], put(11, 0, 0, "batbox", energy=0), wait(5),
                read(11, 0, 0, "energy", "sink"), check(f"abs($sink - {packet - round(10 * per_block, 6)}) < 0.05"))


def melt(name, limit):
    """Fed the limit in one packet the cable melts; fed one less it stays. Above the hv transformer's 2048 there is no packet to feed."""
    if limit > 2048:
        return [test(f"{name} holds at 2048 EU", 2, [], feed(2048), put(1, 0, 0, name), wait(20), became(1, 0, 0, item(name)))]
    covers = [attr(name, f"melts at {limit} EU")]
    return [test(f"{name} melts at {limit} EU", 2, covers, feed(limit), put(1, 0, 0, name), wait(20),
                 became(1, 0, 0, "minecraft:air")),
            test(f"{name} holds at {limit - 1} EU", 2, covers, feed(limit - 1), put(1, 0, 0, name), wait(20),
                 became(1, 0, 0, item(name)))]


def shock(name, packet, hurt, covers):
    """A pig with no AI on the cable: it loses health on this packet, or it does not."""
    pig = "@e[type=minecraft:pig,limit=1]"
    return test(f"{name} {'hurts' if hurt else 'spares'} a pig at {packet} EU", 3, covers, feed(packet), put(1, 0, 0, name),
                {"summon": "minecraft:pig", "at": [1, 1, 0], "nbt": "{NoAI:1b}"},
                {"data": {"entity": pig, "path": "Health"}, "save": "before"}, wait(5),
                {"data": {"entity": pig, "path": "Health"}, "save": "after"},
                check("$after < $before" if hurt else "$after == $before"))


def joins(name, limit):
    """A packet through two cables in a row reaches a batbox beyond them."""
    return test(f"{name} joins two cables in a row", 4, [attr(name, "joins neighbouring cables")], feed(min(32, limit - 1)),
                put(1, 0, 0, name), put(2, 0, 0, name), put(3, 0, 0, "batbox", energy=0), wait(5),
                read(3, 0, 0, "energy", "sink"), check("$sink > 0"))


def paint_pair(name, limit, first, second):
    """Two cables painted first and second in a row: a packet passes only when the colours match."""
    same = first == second
    return test(f"{name} {'joins' if same else 'does not join'} {first} and {second} cables", 4,
                [attr(name, "joins neighbouring cables")], feed(min(32, limit - 1)), put(1, 0, 0, f"{name}[color={first}]"),
                put(2, 0, 0, f"{name}[color={second}]"), put(3, 0, 0, "batbox", energy=0), wait(5),
                read(3, 0, 0, "energy", "sink"), check("$sink > 0" if same else "$sink == 0"))


def keeps_flow(name):
    """After its chunk reloads a 5 EU packet still passes: the batbox beyond gets more EU."""
    return test(f"{name} carries after its chunk reloads", 5, [], feed(5), put(1, 0, 0, name), put(2, 0, 0, "batbox", energy=0),
                wait(5), read(2, 0, 0, "energy", "before"), {"reload_chunk": True}, wait(5), merge(0, 0, 0, energy=5), wait(5),
                read(2, 0, 0, "energy", "after"), check("$after > $before"))


def detector(name):
    """The detector shows active while energy passes it, and inactive without."""
    return [test(f"{name} shows active while energy passes", 3,
                 [attr(name, "every 20 ticks"), attr(name, "active while")], put(0, 0, 0, "batbox[facing=east]", energy=10000),
                 put(1, 0, 0, name), put(2, 0, 0, "batbox", energy=0), wait(40), shows(1, 0, 0, item(name), r".*active[^a-z]+true")),
            test(f"{name} shows inactive without energy", 3, [attr(name, "active while")], put(1, 0, 0, name), wait(40),
                 shows(1, 0, 0, item(name), r".*active[^a-z]+false"))]


def splitter(name):
    """The splitter passes energy unpowered, and parts the net while redstone powers it (power first, so nothing leaks)."""
    covers = [attr(name, "in the energy net only")]
    return [test(f"{name} passes energy unpowered", 3, covers, put(0, 0, 0, "batbox[facing=east]", energy=10000),
                 put(1, 0, 0, name), put(2, 0, 0, "batbox", energy=0), wait(40), read(2, 0, 0, "energy", "sink"), check("$sink > 0")),
            test(f"{name} parts the net under redstone", 3, covers, put(1, 1, 0, POWER), put(1, 0, 0, name), wait(25),
                 put(0, 0, 0, "batbox[facing=east]", energy=10000), put(2, 0, 0, "batbox", energy=0), wait(40),
                 read(2, 0, 0, "energy", "sink"), check("$sink == 0"))]


SCENARIOS = {}
for _name, (_loss, _limit, _shock) in CABLES.items():
    _list = [loss(_name, _loss, _limit)] + melt(_name, _limit)
    if _shock is not None:
        # the hit above the shock limit is only fed when it sits under the melt limit: else the cable is gone first
        _can = _shock + 1 < _limit
        _list.append(shock(_name, _shock + 1, True, [attr(_name, "shocks entities")] if _can else []))
        _list.append(shock(_name, _shock, False, [attr(_name, "shocks entities")] if _can else []))
    if _name in NEVER:
        _list.append(shock(_name, _limit - 1, False, [attr(_name, "never shocks")]))
    if _name in JOINS:
        _list.append(joins(_name, _limit))
    if _name in PAINTABLE:
        _list.append(paint_pair(_name, _limit, "red", "red"))
        _list.append(paint_pair(_name, _limit, "red", "blue"))
    if _name == "ultra_low_current_cable":
        _list.append(keeps_flow(_name))
    if _name == "eu_detector_cable":
        _list += detector(_name)
    if _name == "eu_splitter_cable":
        _list += splitter(_name)
    SCENARIOS[_name] = _list
