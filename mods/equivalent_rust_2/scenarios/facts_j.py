"""Facts J: the red matter a Void Ring or Gem of Eternal Density pushes out before dark matter, and the Talisman of Repair's
low and medium covalence dust.

Red matter is 466944 EMC, dark matter 139264 and a diamond 8192 (src/emc.json)."""

from gen_steps import check, put, saved, sees, test, wait
from scenarios.magic_more import box_count, wall
from scenario_text import attr
from scenarios.gear import gone, press
from scenarios.facts_a import raw, star_slot
from scenarios.facts_c import talisman_repair

GEM = "equivalent_rust_2:gem_of_eternal_density"
VOID_RING = "equivalent_rust_2:void_ring"
RED = "equivalent_rust_2:red_matter"
DARK = "equivalent_rust_2:dark_matter"
DIAMOND = "minecraft:diamond"
RED_EMC = 466944
DARK_EMC = 139264


def charged(item, fuel, active):
    """The item with its charge in custom data, as the port keeps it."""
    flag = "true" if active else "false"
    return item + "[custom_data={charged:'{\"fuel_remaining\":%d,\"active\":%s}'}]" % (fuel, flag)


def off_pushes_red(item, short):
    # Off, the store holds one red matter and one dark matter's worth: the red matter comes out first (dump order: red, dark, diamond).
    return test(f"{short} that is off pushes red matter before dark matter", 4,
                [attr("red_matter", "a Void Ring or Gem of Eternal Density that is off pushes red matter into the inventory from its stored EMC, before dark matter")],
                {"command": "clear @s"}, {"hold": charged(item, RED_EMC + DARK_EMC, False)}, wait(40),
                {"expect_item": [RED, "==1"]}, {"expect_item": [DARK, "==1"]})


KLEIN_CAPACITY = {"klein_star_ein": 50000, "klein_star_zwei": 200000, "klein_star_drei": 800000,
                  "klein_star_vier": 3200000, "klein_star_sphere": 12800000, "klein_star_omega": 51200000}


def klein_bar(star, capacity):
    # A relay with its store full does not drain the star, so the points stay put; the bar is damage 1001 - points / (capacity / 1000)
    # (ItemKleinStar.onUpdate): half full is 501, full at capacity is 1. One reply shows the points and the damage together.
    def bar(points, damage):
        ahead = rf"(?=[\s\S]*points\W+{points}\b)(?=[\s\S]*damage\W+{damage}\b)"
        return [put(0, 0, 0, "antimatter_relay_mk1", state=saved({"scaled_energy": 2147483000}), Items=raw(star_slot(0, points, star))),
                wait(40), sees(0, 0, 0, ahead)]
    return test(f"{star} bar shows its points", 2, [attr(star, "its bar shows its points")],
                *bar(capacity // 2, 501), *bar(capacity, 1))


IGNITION = "equivalent_rust_2:ring_of_ignition"
COAL = "equivalent_rust_2:alchemical_coal"


def ignition_passive():
    # Held, the ring clears the fire in the 9 cells one below the feet (the player stands at 100, the cells are at 99).
    return test("ring of ignition passive removes fire in the 9 cells one below the feet", 4,
                [attr("ring_of_ignition", "passive removes fire in the 9 cells one below the feet")],
                {"give": IGNITION, "count": 1}, {"hold": IGNITION},
                *[put(dx, -1, dz, "minecraft:fire") for dx in (-1, 0, 1) for dz in (-1, 0, 1)], wait(10),
                gone([-1, -1, -1, 1, -1, 1], "minecraft:fire"))


def ignition_burn():
    # Switched on, a mob within 5 blocks catches fire at 1 in 30 a tick: an iron golem without AI loses health in 200 ticks.
    golem = "{NoAI:1b,PersistenceRequired:1b}"
    return test("ring of ignition on burns a mob within 5 blocks while active", 2,
                [attr("ring_of_ignition", "while active, each mob within 5 blocks has a 1 in 30 chance per tick")],
                {"give": IGNITION, "count": 1}, {"give": COAL, "count": 10}, {"hold": IGNITION}, press("g"),
                {"summon": "minecraft:iron_golem", "at": [3, 1, 0], "nbt": golem}, wait(200),
                {"ctl": ["command", "data get entity @e[type=iron_golem,limit=1,distance=..6] Health"],
                 "save": {"name": "h", "regex": r"data: ([\d.]+)"}},
                check("$h < 100"))


def ignition_left_click():
    # A left click throws a pyrokinesis shot, the game's snowball carried by the port.
    return test("ring of ignition left click fires a pyrokinesis projectile", 2,
                [attr("ring_of_ignition", "left click fires a pyrokinesis projectile")],
                wall("minecraft:white_wool", -4, 4, 0, 5, 8), {"hold": IGNITION}, {"look": [0, 0]},
                {"ctl": ["mouse", "left", "down"]}, wait(6), {"ctl": ["mouse", "left", "up"]}, wait(60),
                box_count(-4, 0, 3, 4, 6, 9, "minecraft:fire", "fires"), check("$fires >= 1"))


SCENARIOS = {
    "ring_of_ignition": [ignition_passive(), ignition_burn(), ignition_left_click()],
    **{star: [klein_bar(star, capacity)] for star, capacity in KLEIN_CAPACITY.items()},
    "red_matter": [
        off_pushes_red(GEM, "gem_of_eternal_density"),
        off_pushes_red(VOID_RING, "void_ring"),
    ],
    "low_covalence_dust": [talisman_repair("low", "fishing_rod", 60, 64, 4,
        attr("low_covalence_dust", "the Talisman of Repair uses one low covalence dust"), "low covalence dust is used by the talisman")],
    "medium_covalence_dust": [talisman_repair("medium", "iron_pickaxe", 85, 250, 4,
        attr("medium_covalence_dust", "the Talisman of Repair uses one medium covalence dust"), "medium covalence dust is used by the talisman")],
}
