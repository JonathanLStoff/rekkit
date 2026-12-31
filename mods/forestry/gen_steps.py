"""The steps the scenarios of scenarios/ are made of. Positions are [dx, dy, dz] from the patch origin; the player
stands at [0, 0, -1.5]. A machine is placed with what it saves, so that a scenario starts where it matters."""

import json

from gen_lib import MOD, scenario

CHEST = "minecraft:chest"
COAL = "minecraft:coal"
LAMP = "minecraft:redstone_lamp"
POWER = "minecraft:redstone_block"
WAYS = ["down", "up", "north", "south", "west", "east"]


def test(name, level, covers, *steps, area=None):
    """One scenario; a step may be a list of steps; its level in its name keeps one that serves two apart."""
    def flat(steps):
        return [one for step in steps for one in (flat(step) if isinstance(step, (list, tuple)) else [step])]

    made = scenario(f"{name} ({level})", level, covers, flat(steps))
    return {**made, "area": area} if area else made


def put(x, y, z, block, **nbt):
    """A block, with this data if any is given."""
    block = block if ":" in block.split("[")[0] else f"{MOD}:{block}"
    if not nbt:
        return {"setblock": [x, y, z, block]}
    text = "{" + ",".join(f"{key}:{value}" for key, value in nbt.items()) + "}"
    return {"ctl": ["command", f"setblock {{x}} {{y}} {{z}} {block}{text}"], "at": [x, y, z]}


def merge(x, y, z, **nbt):
    text = "{" + ",".join(f"{key}:{value}" for key, value in nbt.items()) + "}"
    return {"ctl": ["command", f"data merge block {{x}} {{y}} {{z}} {text}"], "at": [x, y, z]}


def saved(what):
    """A machine's own state, which it keeps as text."""
    return "'" + json.dumps(what, separators=(",", ":")) + "'"


def items(*stacks):
    """The slots from 0 on: "id", ("id", count) or None."""
    pairs = [(slot, stack if isinstance(stack, tuple) else (stack, 1)) for slot, stack in enumerate(stacks) if stack]
    return "[" + ",".join(f'{{Slot:{slot}b,id:"{item}",count:{count}}}' for slot, (item, count) in pairs) + "]"


def water(mb, fluid="minecraft:water"):
    return f'[{{Fluid:"{fluid}",Amount:{mb}}}]'


def wait(ticks):
    return {"wait": ticks}


def holds(x, y, z, item, count=">=1"):
    return {"expect_container": [x, y, z, item, count]}


def sees(x, y, z, regex):
    return {"expect_data": [x, y, z, regex]}


def shows(x, y, z, block, regex=""):
    return {"expect_block": [x, y, z, f"{block}{regex}"]}


def became(x, y, z, block):
    """Exactly this block is here now, where the scenario put another."""
    if block == "minecraft:air":  # `blocks` lists no air, so a count can't see it
        return {"ctl": ["command", "execute if block {x} {y} {z} minecraft:air"], "at": [x, y, z], "expect": "Test passed"}
    return {"expect_blocks": [x, y, z, x, y, z, block, "==1"]}


def keeps(what, *steps, at=(0, 0, 0), seen, area=None):
    """What the machine at `at` is seen to hold is still there when its chunk comes back from disk."""
    seen = [sees(*at, regex) for regex in seen]
    return test(f"keeps {what}", 5, f"keeps {what} when its chunk reloads", steps, wait(5), seen, {"reload_chunk": True}, wait(5),
                seen, area=area)


def side(way, on):
    return f".*{way}[^a-z]+{'true' if on else 'false'}"


def lit(x, y, z, on=True):
    return shows(x, y, z, LAMP, side("lit", on))


def read(x, y, z, path, name):
    return {"data": [x, y, z, path], "save": name}


def check(expression):
    return {"expect_value": expression}


def use(item, x, y, z):
    return {"use": item, "on": [x, y, z]}


def scoop(item, x):
    """A click with only `item` in the bag at the fluid block at [x, 0, 0], which the aim of `use` does not see. The
    stone round the fluid keeps it from running."""
    walls = [{"setblock": [x + dx, 0, dz, "minecraft:stone"]} for dx, dz in ((-1, 0), (1, 0), (0, -1), (0, 1))]
    return [*walls, {"command": "clear @a"}, {"hold": item}, {"tp": [x, 0, -2]}, {"look": [0, 20]}, {"use_item": 0.1},
            {"wait": 5}]


def crafted(name, grid):
    """A crafter makes `name` out of `grid` (nine ids or None) and puts it in the chest under it."""
    return [put(0, 0, 0, CHEST), put(0, 1, 0, "minecraft:crafter[orientation=down_north]", Items=items(*grid)),
            wait(4), put(1, 1, 0, POWER), wait(12), holds(0, 0, 0, name)]
