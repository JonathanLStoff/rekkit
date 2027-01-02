"""Behaviour of the networks and fluids: the energy conduit's link to a neighbour, the fluid effects of aerotheum,
cryotheum, ender, glowstone, mana, petrotheum, pyrotheum and redstone (the potions, the speed cap, the fire put out, the
creeper taken, the teleport, the redstone signal), and the nine fluid buckets (the fluid placed on the ground and the
empty bucket left). Each scenario checks a potion, a position, a block or an item that only the behaviour can make."""

import re

from gen_steps import lit, put, sees, test, wait
from scenarios.ticks import frozen
from scenarios.crafting import FEATURE_ENTRIES

MOD = "thermal_rustpansion"
FLUIDS = ["aerotheum", "coal", "cryotheum", "ender", "glowstone", "mana", "petrotheum", "pyrotheum", "redstone"]


def attr(item, start):
    """The attribute text of `item` that starts with `start`, without its level prefix (as `covers` takes it)."""
    for text in FEATURE_ENTRIES.get(item, []):
        body = re.sub(r"^L\d: ", "", text)
        if body.startswith(start):
            return body
    raise KeyError(f"{item}: no attribute starts with {start!r}")


def pig(x, y, z, nbt="{NoAI:1b}"):
    return {"summon": "minecraft:pig", "at": [x, y, z], "nbt": nbt}


def near(kind, x, y, z, radius, nbt=""):
    """A living `kind` within `radius` of the spot (its nbt, if any, is a condition too)."""
    selector = f"type={kind},distance=..{radius}" + (f",nbt={nbt}" if nbt else "")
    return {"ctl": ["command", f"execute positioned {{x}} {{y}} {{z}} if entity @e[{selector}]"], "at": [x, y, z],
            "expect": "Test passed"}


def gone(kind, x, y, z, radius):
    """No `kind` within `radius` of the spot."""
    return {"ctl": ["command", f"execute positioned {{x}} {{y}} {{z}} unless entity @e[type={kind},distance=..{radius}]"],
            "at": [x, y, z], "expect": "Test passed"}


def effect(name, x, y, z):
    """A pig within 4 blocks of the spot has the potion effect `name`."""
    return near("pig", x, y, z, 4, f'{{active_effects:[{{id:"minecraft:{name}"}}]}}')


def fire_out(x):
    """The pig at (x, 0, 0) is out of fire: its Fire, read in ticks, is 0 or less."""
    return [{"ctl": ["command", "execute positioned {x} {y} {z} as @e[type=pig,distance=..1,limit=1] run data get entity @s Fire"],
             "at": [x, 0, 0], "save": {"name": f"fire{x}", "regex": r"(-?[0-9]+)s"}},
            {"expect_value": f"$fire{x} <= 0"}]


def bucket(fluid):
    """A fluid bucket used on the top face of a stone block fills the space above with its fluid, and the bucket
    in hand is replaced by an empty minecraft:bucket."""
    return test(f"{fluid} bucket fills {fluid} above a stone block", 2, attr(f"{fluid}_bucket", "carries"),
                {"give": f"{MOD}:{fluid}_bucket", "count": 1}, put(0, 0, 0, "minecraft:stone"),
                {"command": "gamemode survival"},  # creative keeps the full bucket
                {"use": f"{MOD}:{fluid}_bucket", "on": [0, 0, 0], "face": "up"}, wait(5),
                {"expect_blocks": [0, 1, 0, 0, 1, 0, f"{MOD}:{fluid}", "==1"]},
                {"ctl": ["inventory"], "expect": "minecraft:bucket"})


SCENARIOS = {}


def add(item, *found):
    SCENARIOS.setdefault(item, []).extend(found)


add("conduit_energy", test("conduit_energy links to an adjacent energy conduit", 4,
                           attr("conduit_energy", "links to any adjacent energy conduit"),
                           put(0, 0, 0, f"{MOD}:conduit_energy"), put(1, 0, 0, f"{MOD}:conduit_energy"), wait(10),
                           sees(0, 0, 0, "Linked")))

add("aerotheum", test("aerotheum gives a living entity invisibility and water breathing", 3,
                      attr("aerotheum", "every 8 ticks gives living entities two potion effects"),
                      put(0, 0, 0, f"{MOD}:aerotheum"), pig(0, 0, 0), wait(20),
                      effect("invisibility", 0, 0, 0), effect("water_breathing", 0, 0, 0)))

add("cryotheum",
    test("cryotheum puts out a burning entity and caps its speed at 0.05", 3,
         attr("cryotheum", "puts out burning entities"),
         frozen([put(0, 0, 0, f"{MOD}:cryotheum"), pig(0, 0, 0, "{NoAI:1b,Fire:200s}"),
                 put(4, 0, 0, f"{MOD}:cryotheum"), pig(4, 0, 0, "{Motion:[1.0d,0.0d,0.0d]}")], 10,
                *fire_out(0), near("pig", 4, 0, 0, 1))),
    test("cryotheum turns a zombie into a snow golem", 3,
         attr("cryotheum", "every 8 ticks turns a zombie"),
         put(0, 0, 0, f"{MOD}:cryotheum"), {"command": "difficulty easy"},  # peaceful takes no zombie
         {"summon": "minecraft:zombie", "at": [0, 0, 0], "nbt": "{NoAI:1b}"}, wait(10),
         near("snow_golem", 0, 0, 0, 4)))

add("ender", test("ender moves a living entity to a spot 8 blocks away", 3,
                  attr("ender", "every 8 ticks moves a living entity"),
                  put(0, 0, 0, f"{MOD}:ender"), pig(0, 0, 0), wait(12),
                  gone("pig", 0, 0, 0, 0.5)))

add("glowstone", test("glowstone gives a living entity speed and jump boost", 3,
                      attr("glowstone", "every 8 ticks gives living entities two potion effects"),
                      put(0, 0, 0, f"{MOD}:glowstone"), pig(0, 0, 0), wait(20),
                      effect("speed", 0, 0, 0), effect("jump_boost", 0, 0, 0)))

add("petrotheum", test("petrotheum gives a living entity haste, night vision and resistance", 3,
                       attr("petrotheum", "every 8 ticks gives living entities three potion effects"),
                       put(0, 0, 0, f"{MOD}:petrotheum"), pig(0, 0, 0), wait(20),
                       effect("haste", 0, 0, 0), effect("night_vision", 0, 0, 0), effect("resistance", 0, 0, 0)))

add("pyrotheum", test("pyrotheum takes a creeper that enters it", 3,
                      attr("pyrotheum", "a creeper that enters it"),
                      put(0, 0, 0, f"{MOD}:pyrotheum"), {"command": "difficulty easy"}, {"summon": "minecraft:creeper", "at": [0, 0, 0], "nbt": "{NoAI:1b}"},
                      wait(10), gone("creeper", 0, 0, 0, 3)))

for fluid in ("redstone", "mana"):
    add(fluid, test(f"{fluid} fluid powers a redstone lamp next to it", 3,
                    attr(fluid, "gives weak redstone power"),
                    put(0, 0, 0, f"{MOD}:{fluid}"), put(1, 0, 0, "minecraft:redstone_lamp"), wait(5),
                    lit(1, 0, 0)))

for fluid in FLUIDS:
    add(f"{fluid}_bucket", bucket(fluid))
