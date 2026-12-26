"""Facts U: the zero ring's freeze of a water pool and its motion clause, and the watch of flowing time's motion clause at
charge 0 and 4. The energy collector mk1's screen bars are not here: the screen reply has no drawn text or bar heights,
and a photo check only compares regions (see the report).

A pig with movement speed 0 does not walk by itself; its Motion starts it along +X. Each mob's travel is its x minus its
summon x, so the far mob's x minus the near one's is 9 plus the difference of the two travels."""

from gen_steps import check, wait
from scenario_text import item
from scenarios.gear import cells, count, press
from scenarios.magic_more import A, give, hold

COAL = "equivalent_rust_2:alchemical_coal"
WATER = "minecraft:water"
PIG = "minecraft:pig"
ICE = "minecraft:ice"


def pig(tag, at):
    nbt = f"{{Tags:[{tag}],Motion:[1.0d,0.0d,0.0d],attributes:[{{id:'minecraft:movement_speed',base:0.0}}]}}"
    return {"summon": PIG, "at": at, "nbt": nbt}


def travel(near_at, far_at):
    return [pig("near", near_at), pig("far", far_at), wait(40),
            {"data": {"entity": "@e[tag=near,limit=1]", "path": "Pos[0]"}, "save": "near_x"},
            {"data": {"entity": "@e[tag=far,limit=1]", "path": "Pos[0]"}, "save": "far_x"}]


def zero_freezes_pool():
    ring = item("zero_ring")
    pool = [1, 0, 0, 3, 0, 2]  # 9 water sources in front of the player, inside the 9 by 9 by 9 area
    outside = [6, 0, 0, 6, 0, 0]  # 6 blocks along x: beyond the area
    return A("zero_ring", "while active, it freezes blocks",
             "zero ring on freezes a water pool inside its 9 by 9 by 9 area into ice, and leaves water outside it",
             give(COAL, 4), hold(ring), press("g"), cells(pool, WATER), cells(outside, WATER), wait(200),
             count(pool, ICE, "ice"), check("$ice >= 1"), {"expect_blocks": [*outside, WATER, "==1"]})


def zero_slows_near():
    ring = item("zero_ring")
    return A("zero_ring", "while active, mobs within 5 blocks",
             "zero ring on slows a mob 3 blocks away moving along x, and not one 12 blocks away",
             give(COAL, 4), hold(ring), press("g"), *travel([3, 1, 0], [12, 1, 0]), check("$far_x - $near_x > 10"), area=[24, 24])


def watch_slows(charge):
    return A("watch_of_flowing_time", "mobs within 10 blocks",
             f"watch of flowing time at charge {charge} slows a mob 3 blocks away moving along x, and not one 14 blocks away",
             hold("watch_of_flowing_time", charge), *travel([3, 1, 0], [14, 1, 0]), check("$far_x - $near_x > 12.5"), area=[24, 24])


SCENARIOS = {
    "zero_ring": [zero_freezes_pool(), zero_slows_near()],
    "watch_of_flowing_time": [watch_slows(0), watch_slows(4)],
}
