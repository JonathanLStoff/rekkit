"""Behaviour of the item machines: furnace, pulverizer, sawmill and smelter. Each is placed at the patch origin with a
creative energy cell on its south side (the RF source) and a hopper on its east side (its output side). The rules are
the original's: energy per process, the outputs and counts, the chance of a secondary output."""

import json
import re
from pathlib import Path

from gen_steps import holds, put, test, wait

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
    """Puts `n` of `item` into the machine's container (its first slot that takes it)."""
    return {"insert": [x, y, z, item, n]}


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

SCENARIOS = {
    FURNACE: [
        test("furnace smelts 1 sand into 1 glass with RF", 3, attr(FURNACE, "smelts its input into its output using RF"),
             put(0, 0, 0, "thermal_expansion:furnace"), power(), insert(0, 0, 0, SAND_ITEM), wait(200), holds(0, 0, 0, GLASS, "==1")),
        test("furnace without RF smelts nothing", 3, attr(FURNACE, "will not start a smelt without enough RF"),
             put(0, 0, 0, "thermal_expansion:furnace"), insert(0, 0, 0, SAND_ITEM), wait(200), holds(0, 0, 0, GLASS, "==0"),
             holds(0, 0, 0, SAND_ITEM, "==1")),
        test("furnace puts its glass into a hopper on its east side", 6, attr(FURNACE, "a hopper on an input side fills"),
             put(0, 0, 0, "thermal_expansion:furnace"), power(), put(1, 0, 0, HOPPER), insert(0, 0, 0, SAND_ITEM), wait(200),
             holds(1, 0, 0, GLASS, "==1")),
        test("furnace takes sand from a hopper above it into its input", 6, attr(FURNACE, "a hopper on an input side fills"),
             put(0, 0, 0, "thermal_expansion:furnace"), power(), put(0, 1, 0, HOPPER), insert(0, 1, 0, SAND_ITEM), wait(200),
             holds(0, 1, 0, SAND_ITEM, "==0"), holds(0, 0, 0, GLASS, "==1")),
    ],
    PULVERIZER: [
        test("pulverizer crushes 1 glass into 1 sand with RF", 3, attr(PULVERIZER, "crushes its input into a primary output"),
             put(0, 0, 0, "thermal_expansion:pulverizer"), power(), insert(0, 0, 0, GLASS), wait(300), holds(0, 0, 0, SAND_ITEM, "==1")),
        test("pulverizer makes 4 redstone at 100% from a redstone lamp's 4 glowstone", 3,
             attr(PULVERIZER, "crushes its input into a primary output"),
             put(0, 0, 0, "thermal_expansion:pulverizer"), power(), insert(0, 0, 0, "minecraft:redstone_lamp"), wait(300),
             holds(0, 0, 0, "minecraft:glowstone_dust", "==4"), holds(0, 0, 0, "minecraft:redstone", "==4")),
        test("pulverizer without RF crushes nothing", 3, attr(PULVERIZER, "crushes its input into a primary output"),
             put(0, 0, 0, "thermal_expansion:pulverizer"), insert(0, 0, 0, GLASS), wait(300), holds(0, 0, 0, SAND_ITEM, "==0"),
             holds(0, 0, 0, GLASS, "==1")),
    ],
    SAWMILL: [
        test("sawmill cuts 1 chest into 8 planks with RF", 3, [],
             put(0, 0, 0, "thermal_expansion:sawmill"), power(), insert(0, 0, 0, CHEST_ITEM), wait(200), holds(0, 0, 0, PLANKS, "==8")),
        test("sawmill without RF cuts nothing", 3, attr(SAWMILL, "processes its input into a primary and secondary"),
             put(0, 0, 0, "thermal_expansion:sawmill"), insert(0, 0, 0, CHEST_ITEM), wait(200), holds(0, 0, 0, PLANKS, "==0"),
             holds(0, 0, 0, CHEST_ITEM, "==1")),
    ],
    SMELTER: [
        test("smelter smelts 2 cobblestone and 1 sand into a stone brick and a slag with RF", 3,
             attr(SMELTER, "smelts two inputs (primary and secondary)"),
             put(0, 0, 0, "thermal_expansion:smelter"), power(), insert(0, 0, 0, COBBLE, 2), insert(0, 0, 0, SAND_ITEM), wait(300),
             holds(0, 0, 0, "minecraft:stone_bricks", "==1"), holds(0, 0, 0, "thermal_expansion:slag", "==1")),
        test("smelter makes 2 hardened glass from 1 lead dust and 4 obsidian dust", 3,
             attr(SMELTER, "an alloy recipe takes 1 lead or lumium"),
             put(0, 0, 0, "thermal_expansion:smelter"), power(), insert(0, 0, 0, "thermal_expansion:lead_dust"),
             insert(0, 0, 0, "thermal_expansion:obsidian_dust", 4), wait(300),
             holds(0, 0, 0, "thermal_expansion:hardened_glass", "==2")),
    ],
}


def reload_test(machine, feeds, checks, ticks):
    """The machine keeps what it holds, and its process goes on, after its chunk is saved and read back."""
    return test(f"{machine} keeps its input and its process through a chunk reload", 5, "keeps its input through a chunk reload",
                put(0, 0, 0, f"thermal_expansion:{machine}"), power(), [insert(0, 0, 0, *feed) for feed in feeds], wait(40),
                {"reload_chunk": True}, wait(5), holds(0, 0, 0, feeds[0][0], ">=1"), wait(ticks), checks)


SCENARIOS[FURNACE].append(reload_test(FURNACE, [(SAND_ITEM, 1)], holds(0, 0, 0, GLASS, "==1"), 200))
SCENARIOS[PULVERIZER].append(reload_test(PULVERIZER, [(GLASS, 1)], holds(0, 0, 0, SAND_ITEM, "==1"), 300))
SCENARIOS[SAWMILL].append(reload_test(SAWMILL, [(CHEST_ITEM, 1)], holds(0, 0, 0, PLANKS, "==8"), 200))
SCENARIOS[SMELTER].append(reload_test(SMELTER, [(COBBLE, 2), (SAND_ITEM, 1)], holds(0, 0, 0, "minecraft:stone_bricks", "==1"), 300))
