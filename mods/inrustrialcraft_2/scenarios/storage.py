"""Storage: what a battery, MFE or MFSU holds and outputs from its facing side, what a transformer buffers, and what a reload keeps."""

from gen_steps import check, keeps, put, read, test, wait
from scenario_text import attr
from scenarios.tools import clock

# name: (capacity, output per tick, the sink that takes its output without exploding)
STORAGE = {"batbox": (40000, 32, "mfe"), "mfe": (600000, 128, "mfsu"), "mfsu": (10000000, 512, "mfsu")}
TRANSFORMERS = {"lv_transformer": 256, "mv_transformer": 1024, "hv_transformer": 4096}


def stores(name, capacity, out, sink):
    """Holds `capacity` EU, and 20 ticks of output reach the sink on its facing (north) side and not the south one."""
    return test(f"{name} stores and outputs from its facing side", 3, attr(name, f"stores {capacity} EU"),
                clock("a0"), put(0, 0, 0, f"{name}[facing=north]", energy=capacity), put(0, 0, -1, sink, energy=0),
                put(0, 0, 1, sink, energy=0), clock("a1"),
                read(0, 0, 0, "eu_capacity", "cap"), check(f"$cap == {capacity}"), wait(20), clock("b0"),
                read(0, 0, -1, "energy", "north"), read(0, 0, 1, "energy", "south"), clock("b1"),
                check(f"$north >= {out} * ($b0 - $a1) - {out}"), check(f"$north <= {out} * ($b1 - $a0) + {out}"),
                check("$south == 0"))


def kept(name, capacity):
    return keeps(f"{name} energy", put(0, 0, 0, name, energy=capacity // 2), seen=[rf"energy[^0-9]+{capacity // 2}"])


def buffers(name, buffer):
    return test(f"{name} buffers {buffer} EU", 3, attr(name, f"buffer {buffer} EU"), put(0, 0, 0, name),
                read(0, 0, 0, "eu_capacity", "cap"), check(f"$cap == {buffer}"))


SCENARIOS = {
    **{name: [stores(name, capacity, out, sink), kept(name, capacity)] for name, (capacity, out, sink) in STORAGE.items()},
    **{name: [buffers(name, buffer), keeps(f"{name} energy", put(0, 0, 0, name, energy=buffer // 2),
                                          seen=[rf"energy[^0-9]+{buffer // 2}"])] for name, buffer in TRANSFORMERS.items()},
}
