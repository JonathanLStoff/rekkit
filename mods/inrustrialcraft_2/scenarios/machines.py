"""Electric machines: what a run costs in EU per op, the buffer they hold, and what a reload keeps."""

from gen_steps import check, holds, keeps, put, read, test, wait
from gen_steps import items as stacks
from scenario_text import attr, item

# name: (EU per tick, ticks per op, the input, the cost text the outline gives, the buffer)
MACHINES = {
    "macerator": (2, 400, "minecraft:cobblestone", "2 EU per tick for 400 ticks (800 EU per op)", 831),
    "extractor": (2, 400, item("rubber_wood"), "2 EU per tick for 400 ticks (800 EU per op)", 831),
    "compressor": (2, 400, "minecraft:snowball", "2 EU per tick for 400 ticks (800 EU per op)", 831),
    "electric_furnace": (3, 130, "minecraft:sand", "3 EU per tick for 130 ticks (390 EU per smelt)", 421),
    "recycler": (1, 45, "minecraft:dirt", "1 EU per tick for 45 ticks (45 EU per item)", 76),
}


def runs(name, rate, ticks, src, text):
    """With its input and power, one op takes rate x ticks EU (within 2%) and the input is used up."""
    cost = rate * ticks
    slack = max(1, cost // 50)
    # the store starts at cost * 3 and nothing feeds it, so the op's whole draw is that start less the end
    return test(f"{name} runs its op for {cost} EU", 3, text, put(0, 0, 0, name, energy=cost * 3, Items=stacks(src)),
                wait(ticks + 20), read(0, 0, 0, "energy", "after"),
                holds(0, 0, 0, src, "==0"), check(f"{cost * 3} - $after >= {cost - slack}"),
                check(f"{cost * 3} - $after <= {cost + slack}"))


def buffers(name, buffer):
    return test(f"{name} buffer is {buffer} EU", 3, attr(name, f"buffer {buffer}"), put(0, 0, 0, name),
                read(0, 0, 0, "eu_capacity", "cap"), check(f"$cap == {buffer}"))


def kept(name, src):
    return keeps(f"{name} input", put(0, 0, 0, name, energy=0, Items=stacks(src)), seen=[src.split(":")[-1]])


SCENARIOS = {
    name: [runs(name, rate, ticks, src, text), buffers(name, buffer), kept(name, src)]
    for name, (rate, ticks, src, text, buffer) in MACHINES.items()
}
