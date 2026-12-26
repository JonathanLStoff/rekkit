"""Scenarios for the track blocks that gen_scenarios.py does not cover yet; main() merges MORE into its tables."""

from gen_scenarios import *

RAIL_REINFORCED = on("railcraft:reinforced_track")
# A cart's data as `data get entity` prints it: the link is saved in its state (`links`, two ids or nulls).
LINKED = r"links[^a-z]+(?:null,)?\d"
# The cart is there (its Motion is printed) and holds no link.
UNLINKED = r"(?s)^(?=.*Motion)((?!links[^a-z]+(?:null,)?\d).)*$"
STEAM = "railcraft:steam_locomotive"


def reinforced_line(track):
    """The line with reinforced rail on every tile but the track under test, so the cart is capped on all of it."""
    return [line(track), fill(2, 1, 0, 3, 1, 0, RAIL_REINFORCED), fill(5, 1, 0, 6, 1, 0, RAIL_REINFORCED)]


def read_entities(radius, expect):
    """Saves the carts' data in the chunk and reads it back (the links are written with the entity), then checks it:
    the data of the carts within `radius` of the middle of the line."""
    return [{"reload_chunk": True}, wait(5),
            command(MIDDLE, 1, 0, f"execute positioned {{x}} {{y}} {{z}} as @e[type=minecart,distance=..{radius}] run data get entity @s")
            | {"expect": expect}]


def read_carts(expect):
    return read_entities(12, expect)


def read_loco(expect):
    return read_entities(2, expect)


def motion(name="motion"):
    """Saves the Motion of the cart next to (3, 1, 0), its speed in blocks a tick."""
    return {**command(3, 1, 0, "execute positioned {x} {y} {z} as @e[type=minecart,distance=..4,limit=1] run data get entity @s Motion"),
            "save": {"name": name, "regex": r"\[(-?[0-9.]+)d"}}


def capped(track, covers):
    """A cart at 0.6 starts at x=1.5 on reinforced rail; frozen ticks step it 10 ticks. Two ticks start
    on the detector rail (0.4 each), then the cap holds until drag takes the cart below it: 4.456 blocks (4.0 on plain
    rail, 4.50 with no cap at all). The world is unfrozen before the check, so a failed check leaves it running."""
    return test(3, covers, reinforced_line(track), command(0, 1, 0, "tick freeze"), cart(1, 0.6),
                pos_x(1, "x0"), stepped_ticks(10), pos_x(4, "x"), command(0, 1, 0, "tick unfreeze"),
                {"expect_value": "$x - $x0 > 4.4"}, {"expect_value": "$x - $x0 < 4.475"}, area=LINE)


def stepped_ticks(n):
    """Runs n ticks of a frozen world. `wait` counts server ticks, so in a frozen world it hangs until it times out:
    two harmless queries give the steps their time instead."""
    return [command(0, 1, 0, f"tick step {n}"), command(0, 1, 0, "tick query"), command(0, 1, 0, "tick query"),
            command(0, 1, 0, "tick query")]


def pos_x(x, name):
    """Saves the absolute x of the cart within 4 blocks of (x, 1, 0): the reply is `[x d, y d, z d]` with no `Pos:`."""
    return {**command(x, 1, 0, "execute positioned {x} {y} {z} as @e[type=minecart,distance=..4,limit=1] run data get entity @s Pos"),
            "save": {"name": name, "regex": r"\[(-?[0-9.E]+)d"}}


def capped_switch(title, track, z, start, branch, end, thrown=False):
    """switch_test with a cart at 0.6 on reinforced rail, 2 frozen ticks short of the switch. Motion is the uncapped stored
    velocity (0.6 here); the 0.499 cap limits the distance moved per tick (run_on in glue/tracks.rs). Two ticks at the cap
    move 0.998, a plain rail's 0.4 gives 0.8 and the uncapped 0.6 gives 1.2."""
    t = switch_test(title, title, track, z, start, 0.6, branch, end, thrown=thrown)
    steps = t["steps"]
    at = steps.index(cart_at(start, z, 0.6))
    rails = [fill(2, 1, z, 3, 1, z, RAIL_REINFORCED), fill(5, 1, z, 6, 1, z, RAIL_REINFORCED)]
    steps[at + 1:at + 1] = [pos_x(start, "x0"), *stepped_ticks(2), pos_x(start, "x"), command(0, 1, 0, "tick unfreeze"),
                            {"expect_value": "$x - $x0 > 0.85"}, {"expect_value": "$x - $x0 < 1.1"}]
    steps[at:at] = [*rails, command(0, 1, 0, "tick freeze")]
    return t


def set_state(setting):
    """Sets the number a launcher or priming track keeps in its state (its screen is not ported, so it is set here)."""
    return command(4, 1, 0, "data merge block {x} {y} {z} {state:'{\"setting\":%d}'}" % setting)


def click_loco(x, y, z):
    """Right-clicks the locomotive at (x, y, z) from the floor beside it, looking at it (as machines' click_cart)."""
    return [{"tp": [x + 1.5, 1, z + 0.5]}, {"ctl": ["look-at", "{x}.5", "{y}.4", "{z}.5"], "at": [x, y, z]}, wait(20),
            {"ctl": ["mouse", "right", "click"]}, wait(2)]


def steam_on(track_at):
    """Gives a steam locomotive and puts it on the rail at `track_at` by a right-click, from the front of the rail."""
    return [{"give": STEAM, "count": 1}, {"tp": [track_at[0], 1, 1.5]}, {"use": STEAM, "on": track_at}]


SPEED_RAIL = on("railcraft:speed_track")


def around(track, rail):
    """The line with `rail` on every tile but the track under test."""
    return [line(track), fill(2, 1, 0, 3, 1, 0, rail), fill(5, 1, 0, 6, 1, 0, rail)]


def motion_at(x, name="motion"):
    """Saves the Motion of the cart within 4 blocks of (x, 1, 0), its speed in blocks a tick."""
    return {**command(x, 1, 0, "execute positioned {x} {y} {z} as @e[type=minecart,distance=..4,limit=1] run data get entity @s Motion"),
            "save": {"name": name, "regex": r"\[(-?[0-9.]+)d"}}


def motion_leg(x, name="motion"):
    """Saves the speed along the branch (the z of Motion, the branch runs north-south), within 4 blocks of (x, 1, 0)."""
    return {**command(x, 1, 0, "execute positioned {x} {y} {z} as @e[type=minecart,distance=..4,limit=1] run data get entity @s Motion"),
            "save": {"name": name, "regex": r"\[[^,\]]*,\s*[^,\]]*,\s*(-?[0-9.E-]+)d"}}


def stepped(covers, rails, start, speed, lo, hi):
    """A cart at `speed` from `start`, frozen and stepped 10 ticks: it must have moved between lo and hi blocks.
    A plain rail moves it 4.0 in 10 ticks and a stopped cart 0, so both fail."""
    return test(3, covers, rails, command(0, 1, 0, "tick freeze"), cart(start, speed), pos_x(start, "x0"),
                stepped_ticks(10), pos_x(4, "x"), command(0, 1, 0, "tick unfreeze"),
                {"expect_value": f"$x - $x0 > {lo}"}, {"expect_value": f"$x - $x0 < {hi}"}, area=LINE)


def routed(title, track, branch, end, rail, lo, hi, *, thrown=False, fast=False):
    """switch_test with a cart at 0.6 from x=3 on `rail` round the switch. After 3 ticks the cart has turned onto the
    branch, so its branch speed (the z of Motion) is read on the switch (x=4) and must lie between lo and hi.
    `fast`: a powered speed transition at x=3 turns the cart fast (it is past 0.39 and the track ahead is speed rail:
    its speed becomes 0.4, then +0.04 a tick), and the branch is speed track, which keeps a fast cart, so the branch speed is above a plain rail's 0.4."""
    t = switch_test(title, title, track, 0, 3, 0.6, branch, end, thrown=thrown)
    steps = t["steps"]
    at = steps.index(cart_at(3, 0, 0.6))
    steps[at + 1:at + 1] = [*stepped_ticks(3), motion_leg(4), command(0, 1, 0, "tick unfreeze"), {"expect_value": f"$motion > {lo}"}, {"expect_value": f"$motion < {hi}"}]
    steps.insert(at, command(0, 1, 0, "tick freeze"))
    if fast:
        steps[at:at] = [fill(2, 1, 0, 2, 1, 0, rail), put(3, 0, 0, POWER),
                        put(3, 1, 0, "speed_transition_track[shape=east_west]"),
                        fill(5, 1, 0, 6, 1, 0, rail)]
        for step in steps:
            if isinstance(step, dict) and "ctl" in step:
                step["ctl"][1] = step["ctl"][1].replace("minecraft:rail[shape=north_south]",
                                                        "railcraft:speed_track[shape=north_south]")
    else:
        steps[at:at] = [fill(2, 1, 0, 3, 1, 0, rail), fill(5, 1, 0, 6, 1, 0, rail)]
    return t


MORE = {
    "coupler_track": [
        # The first cart stands on the unpowered coupler: no link. Powered, a second cart arrives and links to it.
        test(3, "links carts together",line("coupler_track"), cart(MIDDLE, 0.0), wait(5),
             read_carts(UNLINKED), power(), cart(MIDDLE, 0.0), wait(5), read_carts(LINKED), area=LINE),
    ],
    "decoupler_track": [
        # Two carts linked on a powered coupler at 2 are pushed through the decoupler at 4: the link must be gone after.
        test(3, "breaks the link between carts", line("decoupler_track"), put(2, 1, 0, on("coupler_track")), put(2, 0, 0, POWER),
             wait(3), cart(2, 0.0), wait(3), cart(2, 0.0), wait(5), read_carts(LINKED), put(2, 0, 0, STONE), put(MIDDLE, 0, 0, POWER), wait(3),
             command(2, 1, 0, "execute positioned {x} {y} {z} run data merge entity @e[type=minecart,distance=..1.5,limit=1] {Motion:[0.3d,0d,0d]}"),
             wait(70), read_carts(UNLINKED), area=LINE),
    ],
    "reinforced_track": [capped("reinforced_track", "caps a cart at 0.499 speed")],
    "reinforced_junction_track": [capped("reinforced_junction_track", "routes a cart, capped at 0.499 speed")],
    "reinforced_wye_track": [
        capped_switch("routes a cart, capped at 0.499 speed", "reinforced_wye_track[switched=false,mirrored=false]",
                      0, 2, "south", (4, 2), thrown=True),
    ],
    "reinforced_switch_track": [
        capped_switch("routes a cart by a lever or motor, capped at 0.499 speed",
                      "reinforced_switch_track[switched=false,mirrored=false,reversed=false]", 0, 2, "south", (4, 2), thrown=True),
    ],
    "locomotive_track": [
        # The steam locomotive on the track keeps its mode: Shutdown (index 2) is set by the track only while powered.
        # The locomotive's mode is Running until the powered track sets Shutdown (the track's mode is by name).
        # Water first (a bucket click fills 1000 mB), so the steam locomotive does not shut itself down for want of it.
        test(3, "sets a locomotive's mode when powered", line("locomotive_track[mode=idle]"), steam_on([MIDDLE, 1, 0]),
             {"give": "minecraft:water_bucket", "count": 1}, {"hold": "minecraft:water_bucket"}, click_loco(MIDDLE, 1, 0), wait(10),
             read_loco(r"mode[^a-z]+Running"), power(), wait(10), read_loco(r"mode[^a-z]+Idle"), area=LINE),
    ],
    "limiter_track": [
        # The speed cap is Max until the powered track sets Slowest (the track's mode is by name).
        test(3, "sets a locomotive's speed when powered", line("limiter_track[mode=slowest]"), steam_on([MIDDLE, 1, 0]), wait(10),
             read_loco(r"(?s)^(?=.*Motion)((?!Slowest).)*$"), power(), wait(10), read_loco(r"speed[^a-z]+Slowest"), area=LINE),
    ],
    # Capped tracks: a cart at 0.6 on the track, stepped 10 ticks. Slow rails are set round by reinforced (0.499 is above
    # the slow cap, so it does not cap the cart); speed rails are set round by speed track (plain would cap at 0.4).
    "slow_track": [stepped("caps a cart at 0.12 speed", around("slow_track", RAIL_REINFORCED), 4, 0.6, 0.6, 2.0)],
    "slow_junction_track": [
        stepped("routes a cart, capped at 0.12 speed", around("slow_junction_track", RAIL_REINFORCED), 4, 0.6, 0.6, 2.0)],
    "slow_wye_track": [
        routed("routes a cart, capped at 0.12 speed", "slow_wye_track[switched=false,mirrored=false]", "south", (4, 2),
               RAIL_REINFORCED, 0.05, 0.2, thrown=True)],
    "slow_switch_track": [
        routed("routes a cart by a lever or motor, capped at 0.12 speed",
               "slow_switch_track[switched=false,mirrored=false,reversed=false]", "south", (4, 2), RAIL_REINFORCED, 0.05, 0.2,
               thrown=True)],
    "speed_track": [stepped("lets a cart run up to the high-speed cap of 0.39", around("speed_track", SPEED_RAIL), 1, 0.6, 3.55, 3.7)],  # 0.4 off the detector rail, then 0.39 and drag: 3.62 (plain 4.0)
    "speed_switch_track": [
        routed("routes a cart by a lever or motor at high speed", "speed_switch_track[switched=false,mirrored=false,reversed=false]",
               "south", (4, 2), SPEED_RAIL, 0.4, 0.7, thrown=True, fast=True)],
    "speed_wye_track": [
        routed("routes a cart at high speed", "speed_wye_track[switched=false,mirrored=false]", "south", (4, 2), SPEED_RAIL,
               0.4, 0.7, thrown=True, fast=True)],
    "launcher_track": [
        # Level 5 readback: the number is set in the state, the chunk reloads, and the number is still there.
        test(5, "keeps its setting through a chunk reload", line("launcher_track"), set_state(3), wait(5), {"reload_chunk": True},
             wait(5), {"expect_data": [4, 1, 0, "setting[^0-9]+3"]}, area=LINE)],
    "priming_track": [
        test(5, "keeps its setting through a chunk reload", line("priming_track"), set_state(40), wait(5), {"reload_chunk": True},
             wait(5), {"expect_data": [4, 1, 0, "setting[^0-9]+40"]}, area=LINE)],
}
