"""Facts K: the ring of arcana's extra key and its release by mode: the wind's lightning on a mob, the earth's fertilising, and
the fire mode's right click throwing a shot. The mode is text in custom data, so a test is given the ring in its mode."""

from gen_steps import put, test, wait
from gen_steps import check
from scenario_text import attr
from scenarios.gear import press
from scenarios.magic_more import box_count, wall

RING = "equivalent_rust_2:ring_of_arcana"
WOOL = "minecraft:white_wool"
GOLEM = "@e[type=minecraft:iron_golem,limit=1,sort=nearest]"


def ring(mode):
    return [{"command": "clear @s"},
            {"hold": RING + "[custom_data={arcana:'{\"mode\":\"%s\",\"init\":true,\"thunder\":0}'}]" % mode}, wait(5)]


def fact(name, covers, *steps):
    return test("ring of arcana " + name, 2, [attr("ring_of_arcana", covers)], *steps)


def health(name):
    return {"data": {"entity": GOLEM, "path": "Health"}, "save": name}


def shows_mode(mode):
    return {"ctl": ["command", "data get entity @s SelectedItem"], "expect": 'mode\\W+' + mode}


SCENARIOS = {
    "ring_of_arcana": [
        # doBolt: under open sky, once per 20 ticks. A golem has health to spare and stays a golem.
        fact("wind mode release strikes lightning on a mob within 5 blocks", "wind mode release strikes lightning",
             *ring("wind"), {"summon": "minecraft:iron_golem", "at": [3, 0, 0], "nbt": "{NoAI:1b}"}, wait(5), health("h0"),
             press("r"), wait(20), health("h1"), check("$h1 < $h0")),
        # doFertilize takes one bone meal and grows what is near.
        fact("earth mode release fertilizes a crop for bone meal", "earth mode release fertilizes crops",
             put(3, -1, 0, "minecraft:farmland[moisture=7]"), put(3, 0, 0, "minecraft:wheat[age=0]"),
             *ring("earth"), {"give": "minecraft:bone_meal", "count": 8}, wait(3), press("r"), wait(20),
             {"expect_block": [3, 0, 0, r"age=[1-7]"]}),
        fact("extra key cycles fire, wind, earth, ice", "the extra key cycles ice, fire, wind and earth modes",
             *ring("fire"), *[step for mode in ("wind", "earth", "ice", "fire") for step in (press("c"), wait(25), shows_mode(mode))]),
        # The shot flies to the wool wall and sets fires where it lands.
        fact("fire mode right click fires a projectile", "fire mode right click fires a pyrokinesis projectile",
             wall(WOOL, -4, 4, 0, 5, 8), *ring("fire"), {"look": [0, 0]}, {"use_item": 0.2}, wait(60),
             box_count(-4, 0, 3, 4, 6, 9, "minecraft:fire", "fires"), check("$fires >= 1")),
    ],
}
