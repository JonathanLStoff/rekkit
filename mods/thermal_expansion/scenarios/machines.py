"""Behaviour of the item machines: furnace, pulverizer, sawmill and smelter. Each is placed at the patch origin with a
creative energy cell on its south side (the RF source) and a hopper on its east side (its output side). The rules are
the original's: energy per process, the outputs and counts, the chance of a secondary output."""

import json
import re
from pathlib import Path

from gen_steps import holds, put, sees, test, wait

HERE = Path(__file__).resolve().parents[1]
MOD = "thermal_expansion"
FEATURES = HERE.parents[1] / "planning" / "mods" / f"{MOD}.features.json"
HOPPER = "minecraft:hopper"
SAND = "minecraft:sand"
GLASS = "minecraft:glass"
COBBLE = "minecraft:cobblestone"
SAND_ITEM = "minecraft:sand"
PLANKS = "minecraft:oak_planks"
CHEST_ITEM = "minecraft:chest"


def insert(x, y, z, item, n=1):
    """Puts `n` of `item` into a vanilla container (a hopper here): the machines' own containers refuse insert."""
    return {"insert": [x, y, z, item, n]}


def items(*stacks):
    """The machine's slots from 0 on, as its saved Items: "id", ("id", count) or None."""
    pairs = [(slot, stack if isinstance(stack, tuple) else (stack, 1)) for slot, stack in enumerate(stacks) if stack]
    return "[" + ",".join(f'{{Slot:{slot}b,id:"{item}",count:{count}}}' for slot, (item, count) in pairs) + "]"


def power():
    """A creative energy cell south of the machine: the RF source."""
    return put(0, 0, 1, "thermal_expansion:cell_creative")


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


FURNACE = "furnace"
PULVERIZER = "pulverizer"
SAWMILL = "sawmill"
SMELTER = "smelter"

# The buffer fills at 80 RF/t and the power grows with it: a first 1600 RF process ends about 215 ticks after the start.
SCENARIOS = {
    FURNACE: [
        test("furnace smelts 1 sand into 1 glass with RF", 3, attr(FURNACE, "smelts its input into its output using RF"),
             put(0, 0, 0, "thermal_expansion:furnace", Items=items(SAND_ITEM)), power(), wait(320), holds(0, 0, 0, GLASS, "==1")),
        test("furnace without RF smelts nothing", 3, attr(FURNACE, "will not start a smelt without enough RF"),
             put(0, 0, 0, "thermal_expansion:furnace", Items=items(SAND_ITEM)), wait(320), holds(0, 0, 0, GLASS, "==0"),
             holds(0, 0, 0, SAND_ITEM, "==1")),
        test("furnace puts its glass into a hopper on its east side", 6, attr(FURNACE, "a hopper on an input side fills"),
             put(0, 0, 0, "thermal_expansion:furnace", Items=items(SAND_ITEM)), power(), put(1, 0, 0, HOPPER), wait(320),
             sees(0, 0, 0, r"auto_output\W+true"), holds(0, 0, 0, GLASS, "==0"), holds(1, 0, 0, GLASS, "==1")),
        test("furnace takes sand from a hopper above it into its input", 6, attr(FURNACE, "a hopper on an input side fills"),
             put(0, 0, 0, "thermal_expansion:furnace"), power(), put(0, 1, 0, HOPPER), insert(0, 1, 0, SAND_ITEM, 1), wait(320),
             holds(0, 1, 0, SAND_ITEM, "==0"), holds(0, 0, 0, GLASS, "==1")),
    ],
    PULVERIZER: [
        test("pulverizer crushes 1 glass into 1 sand with RF", 3, attr(PULVERIZER, "crushes its input into a primary output"),
             put(0, 0, 0, "thermal_expansion:pulverizer", Items=items(GLASS)), power(), wait(300), holds(0, 0, 0, SAND_ITEM, "==1")),
        test("pulverizer makes 4 redstone at 100% from a redstone lamp's 4 glowstone", 3,
             attr(PULVERIZER, "crushes its input into a primary output"),
             put(0, 0, 0, "thermal_expansion:pulverizer", Items=items("minecraft:redstone_lamp")), power(), wait(300),
             holds(0, 0, 0, "minecraft:glowstone_dust", "==4"), holds(0, 0, 0, "minecraft:redstone", "==4")),
        test("pulverizer without RF crushes nothing", 3, attr(PULVERIZER, "crushes its input into a primary output"),
             put(0, 0, 0, "thermal_expansion:pulverizer", Items=items(GLASS)), wait(300), holds(0, 0, 0, SAND_ITEM, "==0"),
             holds(0, 0, 0, GLASS, "==1")),
    ],
    SAWMILL: [
        test("sawmill cuts 1 chest into 8 planks with RF", 3, [],
             put(0, 0, 0, "thermal_expansion:sawmill", Items=items(CHEST_ITEM)), power(), wait(320), holds(0, 0, 0, PLANKS, "==8")),
        test("sawmill without RF cuts nothing", 3, attr(SAWMILL, "processes its input into a primary and secondary"),
             put(0, 0, 0, "thermal_expansion:sawmill", Items=items(CHEST_ITEM)), wait(320), holds(0, 0, 0, PLANKS, "==0"),
             holds(0, 0, 0, CHEST_ITEM, "==1")),
    ],
    SMELTER: [
        test("smelter smelts 2 cobblestone and 1 sand into a stone brick and a slag with RF", 3,
             attr(SMELTER, "smelts two inputs (primary and secondary)"),
             put(0, 0, 0, "thermal_expansion:smelter", Items=items((COBBLE, 2), SAND_ITEM)), power(), wait(300),
             holds(0, 0, 0, "minecraft:stone_bricks", "==1"), holds(0, 0, 0, "thermal_expansion:slag", "==1")),
        test("smelter makes 2 hardened glass from 1 lead dust and 4 obsidian dust", 3,
             attr(SMELTER, "an alloy recipe takes 1 lead or lumium"),
             put(0, 0, 0, "thermal_expansion:smelter",
                 Items=items("thermal_expansion:lead_dust", ("thermal_expansion:obsidian_dust", 4))),
             power(), wait(300), holds(0, 0, 0, "thermal_expansion:hardened_glass", "==2")),
    ],
}


def reload_test(machine, feeds, output, ticks):
    """The machine keeps its input and goes on with its process after its chunk is saved and read back. The reload itself takes
    some 300 ticks, in which one process ends: the machine has 16 to do, so input is left over and more comes out after."""
    return test(f"{machine} keeps its input and its process through a chunk reload", 5, "keeps its input through a chunk reload",
                put(0, 0, 0, f"thermal_expansion:{machine}", Items=items(*[(item, 16 * n) for item, n in feeds])), power(), wait(10),
                {"reload_chunk": True}, wait(5), holds(0, 0, 0, feeds[0][0], ">=1"),
                {"ctl": ["container", "{x}", "{y}", "{z}"], "at": [0, 0, 0], "save": {"name": "before", "count": output}},
                wait(ticks), holds(0, 0, 0, output, ">$before"))


SCENARIOS[FURNACE].append(reload_test(FURNACE, [(SAND_ITEM, 1)], GLASS, 200))
SCENARIOS[PULVERIZER].append(reload_test(PULVERIZER, [(GLASS, 1)], SAND_ITEM, 300))
SCENARIOS[SAWMILL].append(reload_test(SAWMILL, [(CHEST_ITEM, 1)], PLANKS, 200))
SCENARIOS[SMELTER].append(reload_test(SMELTER, [(COBBLE, 2), (SAND_ITEM, 1)], "minecraft:stone_bricks", 300))
