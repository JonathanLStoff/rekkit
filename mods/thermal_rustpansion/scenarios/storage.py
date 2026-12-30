"""Behaviour of the storage blocks: the energy cells (capacity and RF/t, the output face, persistence, the creative cell)
and the fluid tanks (capacity, the container fill and drain, the wrench's push, the creative tank, a broken tank's fluid).
Each cell and tank tier is written once as a function of its numbers and looped over the tiers. Energy and fluid are
read from the machine's saved state, which keeps them as text, so a check is a pattern over that text."""

import json
import re
from pathlib import Path

from gen_steps import keeps, put, test, wait, water
from scenarios.ticks import frozen

HERE = Path(__file__).resolve().parents[1]
MOD = "thermal_rustpansion"
FEATURES = HERE.parents[1] / "planning" / "mods" / f"{MOD}.features.json"
WRENCH = f"{MOD}:wrench"
STONE = "minecraft:stone"
WATER_BUCKET = "minecraft:water_bucket"
LAVA_BUCKET = "minecraft:lava_bucket"
EMPTY_BUCKET = "minecraft:bucket"
MAX_U64 = 18446744073709551615
# (tier, capacity in RF, RF/t in and out) from the port's CellTier
CELLS = [("basic", 400_000, 200), ("hardened", 2_000_000, 800), ("reinforced", 20_000_000, 8_000), ("resonant", 80_000_000, 32_000)]
# (tier, capacity in mB) from the port's TANKS
TANKS = [("basic", 8_000), ("hardened", 32_000), ("reinforced", 128_000), ("resonant", 512_000)]
# A tank with no fluid left: no Amount above zero in its saved state.
EMPTY = r"\A(?!.*Amount\W+[1-9])"


def _digits(a, b):
    """A regex for the digit strings from a to b, both of one length and a <= b."""
    if a == b:
        return a
    if len(a) == 1:
        return f"[{a}-{b}]"
    if a[0] == b[0]:
        return a[0] + _digits(a[1:], b[1:])
    parts = [a[0] + _digits(a[1:], "9" * (len(a) - 1))]
    if b[0] > chr(ord(a[0]) + 1):
        parts.append(f"[{chr(ord(a[0]) + 1)}-{chr(ord(b[0]) - 1)}][0-9]{{{len(a) - 1}}}")
    parts.append(b[0] + _digits("0" * (len(a) - 1), b[1:]))
    return "(?:" + "|".join(parts) + ")"


def num(lo, hi):
    """A regex for the whole numbers lo to hi."""
    a, b = str(lo), str(hi)
    if len(a) == len(b):
        return _digits(a, b)
    return f"(?:{_digits(a, '9' * len(a))}|{num(10 ** len(a), hi)})"


def rf_between(lo, hi):
    return rf"stored_rf\W+{num(lo, hi)}\D"


def rf_exact(value):
    return rf"stored_rf\W+{value}\D"


def amount_is(mb):
    return rf"Amount\W+{mb}\D"


def attr(item, start):
    """The attribute text of `item` that starts with `start`, without its level prefix (as `covers` takes it)."""
    entries = {}
    for key in ("blocks", "items"):
        for entry in json.loads(FEATURES.read_text(encoding="utf-8"))[key]:
            entries.setdefault(entry["id"], []).extend(entry["attributes"])
    for text in entries[item]:
        body = re.sub(r"^L\d: ", "", text)
        if body.startswith(start):
            return body
    raise KeyError(f"{item}: no attribute starts with {start!r}")


def bucket(item):
    """Uses a bucket on the block at the origin, on its top face."""
    return {"use": item, "on": [0, 0, 0], "face": "up"}


def power():
    """A creative energy cell south of the cell: the RF source."""
    return put(0, 0, 1, "thermal_rustpansion:cell_creative")


SCENARIOS = {}


def add(name, *scenarios):
    SCENARIOS.setdefault(name, []).extend(scenarios)


for tier, cap, rate in CELLS:
    name = f"cell_{tier}"
    # The source offers far more than the cell takes, so it fills at its RF/t; 80 ticks past full would overshoot any cap.
    # A wait of N ticks runs N+4 to 2.3N, so the rate windows are rate*N to rate*(2.5N+12).
    add(name, test(f"{name} fills to exactly {cap} RF and takes up to {rate} RF/t", 3, attr(name, "stores up to"),
                   frozen([put(0, 0, 0, f"{MOD}:{name}"), power()], 10, {"expect_data": [0, 0, 0, rf_between(10 * rate, 11 * rate)]}),
                   wait(cap // rate + 80), {"expect_data": [0, 0, 0, rf_exact(cap)]}))
    if tier != "basic":  # cell_basic's chunk reload is in power.py
        add(name, keeps(f"{name}'s RF", put(0, 0, 0, f"{MOD}:{name}"), power(), wait(60), seen=[r"stored_rf\W+[1-9][0-9]{4,}\D"]))
    # No side mode can be set in-game (cells.rs has no side hook), so this covers only the default output face: no covers.
    add(name, test(f"{name}'s down face pushes RF into the cell below it", 6, [],
                   put(0, 0, 0, f"{MOD}:{name}"), power(), put(0, -1, 0, f"{MOD}:{name}"), wait(40),
                   {"expect_data": [0, -1, 0, rf_between(40 * rate, 112 * rate)]}))

add("cell_creative", test("cell_creative pushes into the cell below it at that cell's rate and keeps its full store", 3, [],
                          put(0, 0, 0, f"{MOD}:cell_creative"), put(0, -1, 0, f"{MOD}:cell_resonant"), wait(20),
                          {"expect_data": [0, -1, 0, rf_between(20 * 32_000, 62 * 32_000)]},
                          {"expect_data": [0, 0, 0, rf_exact(MAX_U64)]}))
add("cell_creative", keeps("cell_creative's full store", put(0, 0, 0, f"{MOD}:cell_creative"), wait(5), seen=[rf_exact(MAX_U64)]))

for tier, cap in TANKS:
    name = f"tank_{tier}"
    # One more bucket than fits: the last one must be refused, so the tank holds exactly its capacity.
    add(name, test(f"{name} holds exactly {cap} mB and refuses more", 3, attr(name, "holds"),
                   put(0, 0, 0, f"{MOD}:{name}", fluids=water(cap - 1000)), {"tp": [0, 0, -1.5]},
                   bucket(WATER_BUCKET), wait(2), {"expect_data": [0, 0, 0, amount_is(cap)]},
                   bucket(WATER_BUCKET), wait(2), {"expect_data": [0, 0, 0, amount_is(cap)]},
                   put(0, 1, 0, "minecraft:air")))  # the refused bucket was poured out on top
    add(name, test(f"{name} takes a fluid container to fill and an empty one to drain", 2,
                   attr(name, "right-click with a fluid container"),
                   put(0, 0, 0, f"{MOD}:{name}"), {"tp": [0, 0, -1.5]}, bucket(WATER_BUCKET), wait(2),
                   {"expect_data": [0, 0, 0, amount_is(1000)]},
                   bucket(EMPTY_BUCKET), wait(2), {"expect_data": [0, 0, 0, EMPTY]},
                   # neither bucket was also poured out in the world
                   {"expect_blocks": [-1, 0, -1, 1, 2, 1, "minecraft:water", "==0"]}))
    # The broken tank's item keeps its fluid: picked up, held, and placed on the stone (a `use` would give a new, empty tank).
    add(name, test(f"{name} keeps its fluid when broken and placed again", 2, [],
                   put(0, -1, 0, STONE), put(0, 0, 0, f"{MOD}:{name}", fluids=water(4000)), wait(2), {"break": [0, 0, 0]},
                   {"tp": [0, 0, 0]}, wait(20), {"tp": [0, 0, -1.5]}, {"hold": f"{MOD}:{name}"},
                   {"ctl": ["look-at-block", "{x}", "{y}", "{z}", "up"], "at": [0, -1, 0]}, {"ctl": ["mouse", "right", "click"]},
                   wait(5), {"expect_data": [0, 0, 0, amount_is(4000)]}))
    if tier in ("reinforced", "resonant"):  # basic and hardened are in power.py
        # The source's 4000 mB goes to the tank below in a few ticks: the source is empty and the target holds all of it.
        add(name, test(f"{name} with its output mode pushes its fluid into the tank below", 4,
                       attr(name, "with mode 1"),
                       put(0, 0, 0, f"{MOD}:{name}", fluids=water(4000)), {"use": WRENCH, "on": [0, 0, 0]},
                       put(0, -1, 0, f"{MOD}:{name}"), wait(10),
                       {"expect_data": [0, -1, 0, amount_is(4000)]}, {"expect_data": [0, 0, 0, amount_is(0)]}))
    if tier == "resonant":
        # Without the wrench click the tank keeps its 4000 mB and the tank below stays empty.
        add(name, test(f"{name} without the wrench click pushes nothing", 3, [],
                       put(0, 0, 0, f"{MOD}:{name}", fluids=water(4000)), put(0, -1, 0, f"{MOD}:{name}"), wait(10),
                       {"expect_data": [0, 0, 0, amount_is(4000)]}, {"expect_data": [0, -1, 0, amount_is(0)]}))

add("tank_creative", test("tank_creative holds one fluid type with no limit: fill replaces the fluid, drain never runs out", 3,
                          attr("tank_creative", "holds one fluid type"),
                          put(0, 0, 0, f"{MOD}:tank_creative"), bucket(WATER_BUCKET), wait(2),
                          {"expect_data": [0, 0, 0, "minecraft:water"]},
                          bucket(LAVA_BUCKET), wait(2),
                          {"expect_data": [0, 0, 0, "minecraft:lava"]}, {"expect_data": [0, 0, 0, r"\A(?!.*minecraft:water)"]},
                          bucket(EMPTY_BUCKET), wait(2), {"expect_data": [0, 0, 0, "minecraft:lava"]},
                          bucket(EMPTY_BUCKET), wait(2),
                          {"expect_data": [0, 0, 0, amount_is(1000)]}))
# Placed in mode 1: on a slow machine one held click of the wrench steps twice, back to mode 0.
add("tank_creative", test("tank_creative with mode 1 pushes 64000 mB per tick down into the fluid handler below", 4,
                          attr("tank_creative", "with mode 1 pushes"),
                          frozen([put(0, 0, 0, f"{MOD}:tank_creative[output=true]"), bucket(WATER_BUCKET),
                                  put(0, -1, 0, f"{MOD}:tank_resonant")], 1,
                                 {"expect_data": [0, -1, 0, r"Amount\W+(64000|128000)\D"]}),
                          frozen([], 7, {"expect_data": [0, -1, 0, amount_is(512000)]})))
