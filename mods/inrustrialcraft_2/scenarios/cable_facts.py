"""Cables, from one table: the loss per block, the melt limit, the shock, the join and the paint, and what a reload keeps.
A source sends only whole packets (batbox 32, mfe 128, mfsu 512, powered hv transformer 2048), so each limit is tested
with the smallest packet over it and the largest under it."""

from gen_steps import POWER, became, check, put, read, shows, test, wait
from scenarios.tools import clock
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
# the whole packets a source sends, and the source that sends each
KINDS = [(32, "batbox"), (128, "mfe"), (512, "mfsu"), (2048, "hv_transformer")]
TIERS = [tier for tier, _ in KINDS]


def hurt_tier(shock):
    """The smallest whole packet over the shock threshold (a packet at the threshold does not shock)."""
    return next((tier for tier in TIERS if tier > shock), None)


def spare_tier(shock):
    """The largest whole packet at or under the shock threshold, if a source sends one."""
    return max((tier for tier in TIERS if tier <= shock), default=None)


def under(limit):
    """The largest whole packet under a limit: a cable with this limit takes it and melts at the next size up."""
    return max((tier for tier in TIERS if tier < limit), default=None)


def feed(packet, x=0, y=0, z=0):
    """A source at x,y,z that pushes one whole packet of `packet` EU east; the hv transformer needs redstone to send it."""
    kind = next(name for cap, name in KINDS if packet == cap)
    if kind == "hv_transformer":
        return [put(x, y, z, f"{kind}[facing=east]", energy=packet), put(x, y + 1, z, POWER)]
    return [put(x, y, z, f"{kind}[facing=east]", energy=packet)]


# the empty sink that takes each whole packet, one block past the cable
SINKS = {32: "batbox[facing=east]", 128: "mfe[facing=east]", 512: "mfsu[facing=east]", 2048: "hv_transformer[facing=west]"}


def take(packet, x=2):
    """The sink for this packet at x,0,0; placed last, since a source sends a packet only to a sink it can reach."""
    return put(x, 0, 0, SINKS[packet], energy=0)


def solar():
    """Noon, and a solar panel under open sky: 1 EU a tick, the only source that sends a packet under 32."""
    return [{"command": "time set noon"}, put(0, 0, 0, "solar_panel")]


def loss(name, per_block, limit):
    """A packet through ten cables arrives short by the floor of their summed loss. Java adds the loss a cable at a time
    (EnergyNet#discover) and floors it: 10 x 0.4 is 3.9999999999999996, so 3. Python's sum() is exact, so add in a loop."""
    packet = under(limit)
    total = 0.0
    for _ in range(10):
        total += per_block
    whole = int(total)
    return test(f"{name} loss per packet over 10 cables", 2, [attr(name, f"loss {per_block}")], feed(packet),
                [put(i, 0, 0, name) for i in range(1, 11)], take(packet, 11), wait(5),
                read(11, 0, 0, "energy", "sink"), check(f"abs($sink - {packet - whole}) < 0.05"))


def ultra_flow(name):
    """A 1 EU a tick solar panel over ten cables: the loss floors to 0 on a 1 EU packet, so every EU arrives."""
    return test(f"{name} passes 1 EU a tick over 10 cables", 2, [attr(name, "loss 0.025")], solar(),
                [put(i, 0, 0, name) for i in range(1, 11)], put(11, 0, 0, "batbox", energy=0), wait(20), clock("t0"),
                read(11, 0, 0, "energy", "before"), wait(40), read(11, 0, 0, "energy", "after"), clock("t1"),
                check("$after - $before >= 40"), check("$after - $before <= $t1 - $t0 + 1"), area=[14, 4])


def melt(name, limit):
    """A whole packet over the limit melts the cable; the largest whole packet under it does not. Above 2048 there is no packet to feed."""
    if limit > 2048:
        return [test(f"{name} holds at 2048 EU", 2, [], feed(2048), put(1, 0, 0, name), take(2048), wait(20),
                     became(1, 0, 0, item(name)))]
    over = next(tier for tier in TIERS if tier >= limit)
    covers = [attr(name, f"melts at {limit} EU")]
    tests = [test(f"{name} melts at {limit} EU (a {over} EU packet)", 2, covers, feed(over), put(1, 0, 0, name), take(over),
                  wait(20), became(1, 0, 0, "minecraft:air"))]
    if under(limit):
        tests.append(test(f"{name} holds at {under(limit)} EU", 2, covers, feed(under(limit)), put(1, 0, 0, name),
                          take(under(limit)), wait(20), became(1, 0, 0, item(name))))
    return tests


def shock(name, packet, hurt, limit, covers):
    """A golem (100 health: a pig dies of one shock) with no AI beside the cable: it loses health on this packet, or it does not.
    The sink goes in after the golem's health is saved, since the packet starts as soon as the sink is reachable."""
    golem = "@e[type=minecraft:iron_golem,limit=1,sort=nearest]"
    melts = " (it melts too)" if packet >= limit else ""
    return test(f"{name} {'hurts' if hurt else 'spares'} a golem beside it at {packet} EU{melts}", 3, covers, feed(packet),
                put(1, 0, 0, name), {"summon": "minecraft:iron_golem", "at": [1, 0, 1], "nbt": "{NoAI:1b}"},
                {"data": {"entity": golem, "path": "Health"}, "save": "before"}, take(packet), wait(5),
                {"data": {"entity": golem, "path": "Health"}, "save": "after"},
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
    """After its chunk reloads the solar's 1 EU a tick still passes: the batbox beyond gets more EU."""
    return test(f"{name} carries after its chunk reloads", 5, [], solar(), put(1, 0, 0, name), put(2, 0, 0, "batbox", energy=0),
                wait(20), read(2, 0, 0, "energy", "before"), {"reload_chunk": True}, wait(20),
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
    _list = [ultra_flow(_name) if under(_limit) is None else loss(_name, _loss, _limit)] + melt(_name, _limit)
    if _shock is not None:
        _hurt, _spare = hurt_tier(_shock), spare_tier(_shock)
        if _hurt:
            _list.append(shock(_name, _hurt, True, _limit, [attr(_name, "shocks entities")] if _hurt < _limit else []))
        if _spare:
            _list.append(shock(_name, _spare, False, _limit, [attr(_name, "shocks entities")] if _spare < _limit else []))
    if _name in NEVER:
        _list.append(shock(_name, under(_limit), False, _limit, [attr(_name, "never shocks")]))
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
