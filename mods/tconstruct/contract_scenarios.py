import json
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
CONTRACTS = ROOT / "planning" / "mods" / "tconstruct.contract"
OWNED = re.compile(
    r"^(aluminum_|cobalt_|ardite_|manyullyn_block$|alumite_block$|alubrass_block$|iron_gravel_ore$|gold_gravel_ore$|glass_|[a-z_]+_stained_clear_glass(_pane)?$)"
)
AIR = "minecraft:air(\\[.*\\])?"
BEACON_AREA = [6, 6]
AREA = [4, 4]


def ns(block):
    return f"tconstruct:{block}"


def rx(block):
    return ns(block) + "\\b.*"


def dig_window(hardness):
    if hardness <= 0.5:
        return 1, 6
    if hardness <= 3.0:
        return 7, 25
    return 25, 70


def dig_steps(block, hardness, gravel, drop):
    early, late = dig_window(hardness)
    tool = "minecraft:iron_shovel" if gravel else "minecraft:iron_pickaxe"
    steps = [
        {"command": "gamemode survival"},
        {"tp": [0, 2, 2]},
        {"setblock": [0, 1, 0, ns(block)]},
        {"command": "clear @s"},
        {"hold": tool},
        {"look": [180, 45]},
        {"wait": 5},
        {"ctl": ["mouse", "left", "down"]},
        {"wait": early},
        {"expect_block": [0, 1, 0, rx(block)]},
        {"wait": late - early},
        {"ctl": ["mouse", "left", "up"]},
        {"wait": 5},
        {"expect_block": [0, 1, 0, AIR]},
    ]
    if drop:
        steps.append({"expect_item": [ns(block), ">=1"]})
    return steps


def bare_hand_steps(block, hardness):
    return [
        {"command": "gamemode survival"},
        {"tp": [0, 2, 2]},
        {"setblock": [0, 1, 0, ns(block)]},
        {"command": "clear @s"},
        {"look": [180, 45]},
        {"wait": 5},
        {"ctl": ["mouse", "left", "down"]},
        {"wait": int(30 * hardness) + 40},
        {"ctl": ["mouse", "left", "up"]},
        {"wait": 5},
        {"expect_block": [0, 1, 0, AIR]},
        {"expect_item": [ns(block), "==0"]},
    ]


def fall_steps(block):
    return [
        {"setblock": [0, 2, 0, ns(block)]},
        {"setblock": [0, 1, 0, "minecraft:air"]},
        {"wait": 10},
        {"expect_block": [0, 1, 0, rx(block)]},
        {"expect_block": [0, 2, 0, AIR]},
    ]


def beacon_steps(block):
    steps = [{"command": "gamemode survival"}, {"tp": [0, 3, 3]}]
    for x in (-1, 0, 1):
        for z in (-1, 0, 1):
            steps.append({"setblock": [x, 1, z, ns(block)]})
    steps += [
        {"setblock": [0, 2, 0, "minecraft:beacon"]},
        {"wait": 100},
        {"ctl": ["command", "data get block {x} {y} {z} Levels"], "at": [0, 2, 0], "expect": "block data: 1\\b"},
    ]
    return steps


def place_steps(block):
    return [
        {"setblock": [0, 1, 0, ns(block)]},
        {"wait": 2},
        {"expect_block": [0, 1, 0, rx(block)]},
    ]


def adjoin_steps(block, neighbour=None):
    neighbour = neighbour or block
    return [
        {"setblock": [0, 1, 0, ns(block)]},
        {"setblock": [1, 1, 0, ns(neighbour)]},
        {"wait": 4},
        {"expect_block": [0, 1, 0, rx(block)]},
        {"expect_block": [1, 1, 0, rx(neighbour)]},
    ]


def join_steps(block, prop):
    return [
        {"setblock": [0, 1, 0, ns(block)]},
        {"setblock": [1, 1, 0, ns(block)]},
        {"wait": 4},
        {"expect_block": [0, 1, 0, ns(block) + "\\[.*" + prop + "=true.*\\]"]},
    ]


PARTIAL = {
    "dig": "checks the timed window and the drop-free state only, not exact tick counts or the other tool tiers",
    "drop": "checks an item lands in the world, not its stack count or the loot table's chance",
    "hand": "checks no item drops from a bare-hand break, not the break time",
    "fall": "checks one fall of one cell, not the fall animation or entity damage",
    "beacon": "checks beacon Levels 1 from a 3x3 base, not the potion effect on a player",
    "place": "checks the block is placed and stands, not its look, opacity or sprite",
    "join": "checks the neighbour blockstate, not the sprite",
    "adjoin": "checks both blocks stand side by side, not the sprite or colour join",
}


def scenario(block, hardness, level, text):
    gravel = "gravel" in block
    if "beacon" in text:
        return "beacon", beacon_steps(block), BEACON_AREA, 3
    if "falls" in text:
        return "fall", fall_steps(block), AREA, 3
    if "needs a pickaxe" in text:
        return "hand", bare_hand_steps(block, hardness), AREA, 2
    if "breaking drops" in text:
        return "drop", dig_steps(block, hardness, gravel, True), AREA, 2
    if "hardness" in text:
        return "dig", dig_steps(block, hardness, gravel, False), AREA, 1
    if "connects to a neighbouring pane" in text:
        return "join", join_steps(block, "east"), AREA, 1
    if "joins to neighbouring panes" in text:
        return "join", join_steps(block, "east"), AREA, 1
    if "sprite joins" in text or "connects only" in text:
        return "adjoin", adjoin_steps(block), AREA, 1
    if "places" in text or "not opaque" in text:
        return "place", place_steps(block), AREA, 1
    raise ValueError(f"no generator for {block}: {text}")


def build(path):
    data = json.loads(path.read_text(encoding="utf-8"))
    block = data["id"]
    hardness = float(data.get("hardness") or 0.0)
    scenarios = []
    for entry in data.get("attributes", []):
        level_text, text = entry.split(": ", 1)
        level = int(level_text.lstrip("L"))
        kind, steps, area, lvl = scenario(block, hardness, level, text)
        scenarios.append({
            "name": f"tconstruct:{block}: {text}",
            "level": lvl,
            "covers": [text],
            "steps": steps,
            "area": area,
            "partial": PARTIAL[kind],
        })
    data["scenarios"] = scenarios
    path.write_text(json.dumps(data, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    return [s["name"] for s in scenarios]


def main():
    names = []
    for path in sorted(CONTRACTS.glob("*.json")):
        if not OWNED.match(path.stem):
            continue
        if json.loads(path.read_text(encoding="utf-8")).get("type") != "block":
            continue
        names += build(path)
    sys.stdout.write("\n".join(names) + "\n")


if __name__ == "__main__":
    main()
