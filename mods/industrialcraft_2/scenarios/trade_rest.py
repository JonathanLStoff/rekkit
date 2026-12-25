"""Teleporters and frequency transmitters: the link a transmitter makes, the damage a link costs, the move of a powered
teleporter's nearest body, its cost from the storage beside it, the link it drops, and what a reload keeps. The Trade-O-Mat is not
claimed here: its contract slots disagree with its outline GUI (see the report). Owner lines need a placed-by-player owner."""

from gen_steps import POWER, check, put, read, test, wait
from scenario_text import attr, item

PIG = "@e[type=minecraft:pig,limit=1]"
PIG_X = {"data": {"entity": PIG, "path": "Pos[0]"}}
LINKED = r"target_set\D+1"
UNLINKED = r"target_set\D+0"


def state(x, y, z, pattern):
    """The teleporter at x,y,z holds `pattern` in its saved state."""
    return {"ctl": ["command", "data get block {x} {y} {z} state"], "at": [x, y, z], "expect": pattern}


def link():
    """Two teleporters at 0,0,0 and 3,0,0; the transmitter is used on the far one, then on the near one."""
    return [put(0, 0, 0, "teleporter"), put(3, 0, 0, "teleporter"), {"give": item("frequency_transmitter"), "count": 1},
            {"use": item("frequency_transmitter"), "on": [3, 0, 0]}, {"use": item("frequency_transmitter"), "on": [0, 0, 0]}]


def linked_both_ways():
    return test("frequency transmitter links two teleporters, both ways", 2, [attr("teleporter", "linked by a frequency transmitter")],
                link(), wait(2), state(0, 0, 0, LINKED), state(3, 0, 0, LINKED))


def each_use_costs_one():
    return test("each use of a frequency transmitter costs 1 damage (not shown: its use in the air)", 2,
                [attr("frequency_transmitter", "each link costs 1 damage")], link(),
                {"ctl": ["inventory"], "expect": r"(?<!max_)damage\W+2\b"})


def powered_moves_pig():
    return test("a powered teleporter sends the pig beside it to its link", 2, [attr("teleporter", "when redstone-powered it teleports")],
                link(), put(0, 1, 0, POWER), {"summon": "minecraft:pig", "at": [1, 1, 0], "nbt": "{NoAI:1b}"},
                dict(PIG_X, save="x0"), wait(20), dict(PIG_X, save="x1"), check("$x0 < 2.5"), check("$x1 > 2.5"))


def cost_from_storage():
    return test("teleporter draws its cost from the storage beside it (not shown: the exact cost)", 4,
                [attr("teleporter", "its cost is drawn from adjacent energy storage")], link(), put(0, 1, 0, POWER),
                put(0, 0, 1, "batbox", energy=40000), read(0, 0, 1, "energy", "before"),
                {"summon": "minecraft:pig", "at": [1, 1, 0], "nbt": "{NoAI:1b}"}, wait(20), read(0, 0, 1, "energy", "after"),
                check("$before > $after"))


def drops_link():
    return test("teleporter drops its link when its target is broken", 3, [attr("teleporter", "drops its link")],
                link(), put(0, 1, 0, POWER), wait(2), {"break": [3, 0, 0]}, wait(5), state(0, 0, 0, UNLINKED))


def keeps_link():
    return test("teleporter keeps its link across a chunk reload", 5, [attr("teleporter", "linked by a frequency transmitter")],
                link(), wait(2), {"reload_chunk": True}, wait(5), state(0, 0, 0, LINKED))


SCENARIOS = {
    "teleporter": [linked_both_ways(), powered_moves_pig(), cost_from_storage(), drops_link(), keeps_link()],
    "frequency_transmitter": [each_use_costs_one()],
}
