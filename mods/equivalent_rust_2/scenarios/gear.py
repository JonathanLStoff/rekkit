"""Contract scenarios for the gear group: dark and red matter tools and armour, the gem armour, klein stars and covalence dust."""

import re

from gen_lib import MOD
from gen_steps import became, put, test, wait
from gen_steps import shows
from scenario_text import FEATURES, charge_of, item

COAL = "minecraft:coal_ore"
STONE = "minecraft:stone"
DIRT = "minecraft:dirt"
GRAVEL = "minecraft:gravel"
LOG = "minecraft:oak_log"
LEAVES = "minecraft:oak_leaves"
KEPT_LEAVES = LEAVES + "[persistent=true]"  # loose leaves decay before the click, and the test would pass by itself
ZOMBIE = "minecraft:zombie"
FUEL = [{"give": f"{MOD}:klein_star_ein[custom_data={{points:'50000'}}]", "count": 1}]
ROW = (0, 0, 0, 2, 0, 0)
WALL = (0, 0, 0, 2, 2, 0)
FIELD = (-2, 0, 0, 2, 0, 4)
DIFFICULTY = {"command": "difficulty easy"}
SUMMON_ZOMBIE = [DIFFICULTY, {"summon": ZOMBIE, "at": [0, 0, 0], "nbt": "{NoAI:1b,PersistenceRequired:1b}"}]
# No armour, no burning in the sun, and more health than any tool takes at once.
TARGET = [DIFFICULTY, {"summon": ZOMBIE, "at": [0, 0, 0], "nbt":
    "{NoAI:1b,PersistenceRequired:1b,Health:100f,active_effects:[{id:'minecraft:fire_resistance',duration:-1}],"
    "attributes:[{id:'minecraft:max_health',base:100.0},{id:'minecraft:armor',base:0.0}]}"}]
SUMMON_SHEEP = [DIFFICULTY, {"summon": "minecraft:sheep", "at": [0, 0, 0], "nbt": "{NoAI:1b,PersistenceRequired:1b}"}]
SHEEP_HEALTH = {"entity": "@e[type=minecraft:sheep,limit=1,sort=nearest]", "path": "Health"}
ZOMBIE_HEALTH = {"entity": f"@e[type={ZOMBIE},limit=1,sort=nearest]", "path": "Health"}


def attr_in(name, part):
    """The attribute of `name` that contains `part`, without its level prefix."""
    return next(re.sub(r"^L\d: ", "", text) for text in FEATURES[name] if part in text)


def hold(stack, count=1):
    return [{"hold": stack, "count": count}]


def cells(box, block):
    x1, y1, z1, x2, y2, z2 = box
    return [put(x, y, z, block) for x in range(x1, x2 + 1) for y in range(y1, y2 + 1) for z in range(z1, z2 + 1)]


def gone(box, block):
    return {"expect_blocks": [*box, block, "==0"]}


def count(box, block, save):
    return {"blocks": [*box, block], "save": save}


def use_on(stack, x, y, z):
    return {"use": stack, "on": [x, y, z], "keep": True}  # the Klein star in the inventory is its fuel


def press(key):
    return [{"key": key, "seconds": 0.2}, wait(5)]


# The offensive mode stays on for the player: the next test's key would switch it off (a key works once in 20 ticks).
MODE_OFF = [wait(25), press("v")]


def points(save):
    """The points of the Klein star in the inventory, as the inventory reply shows them."""
    return {"ctl": ["inventory"], "save": {"name": save, "regex": r"points\D+(\d+)"}}


def hit(name, dmg):
    return test(f"{name} hits for {dmg}", 2, attr_in(name, "hits for"), hold(item(name)), TARGET, wait(20),
                {"data": ZOMBIE_HEALTH, "save": "whole"}, {"attack": ZOMBIE}, {"data": ZOMBIE_HEALTH, "save": "left"},
                {"expect_value": f"abs($whole - $left - {dmg}) < 0.01"})


def pickaxe(name, dmg):
    charged = item(name, 1)
    return {name: [
        hit(name, dmg),
        test(f"{name} refuses bedrock", 2, attr_in(name, "hits for"), put(0, 0, 0, "minecraft:bedrock"),
             FUEL, hold(charged), use_on(charged, 0, 0, 0), wait(5), {"expect_message": "Nice try"}),
        test(f"{name} vein mines ore", 2, attr_in(name, "right click on ore at charge 1"), cells(ROW, COAL),
             FUEL, hold(charged), use_on(charged, 0, 0, 0), wait(5), gone(ROW, COAL)),
        test(f"{name} releases over cube", 2, attr_in(name, "release at charge 1"), cells(ROW, COAL),
             hold(charged), press("r"), gone(ROW, COAL)),
        test(f"{name} tall mode breaks beside", 2, attr_in(name, "the extra key cycles tool mode"), cells(WALL, STONE),
             hold(item(name)), press("c"), {"break": [1, 1, 0]}, wait(5), {"expect_blocks": [*WALL, STONE, "==6"]}),
    ]}


def shovel(name, dmg):
    charged = item(name, 1)
    return {name: [
        hit(name, dmg),
        test(f"{name} digs square", 2, attr_in(name, "right click digs a"), cells(FIELD, DIRT),
             count(FIELD, DIRT, "before"), FUEL, hold(charged), use_on(charged, 0, 0, 2), wait(5),
             count(FIELD, DIRT, "after"), {"expect_value": "$after == $before - 9"}),
        test(f"{name} vein mines gravel", 2, attr_in(name, "right click on gravel"), cells(ROW, GRAVEL),
             FUEL, hold(charged), use_on(charged, 0, 0, 0), wait(5), gone(ROW, GRAVEL)),
    ]}


def axe(name, dmg, red):
    charged = item(name, 1)
    tree = (0, 0, 0, 0, 2, 0)
    log_row = (0, 0, 0, 0, 0, 1)
    chop = [test(f"{name} chops tree", 2, attr_in(name, "right click on a wood block at charge 1"),
                 cells(tree, LOG), put(1, 2, 0, KEPT_LEAVES), FUEL, hold(charged), use_on(charged, 0, 0, 0), wait(5),
                 gone(tree, LOG))]
    if not red:
        chop[0]["steps"].append(gone((1, 2, 0, 1, 2, 0), LEAVES))
    if red:
        release = test(f"{name} release does nothing", 2, attr_in(name, "release does nothing"), cells(log_row, LOG),
                       hold(item(name, 2)), count(log_row, LOG, "before"), press("r"),
                       count(log_row, LOG, "after"), {"expect_value": "$after == $before"})
    else:
        release = test(f"{name} release chops around", 2, attr_in(name, "release breaks wood"), cells(log_row, LOG),
                       FUEL, hold(item(name, 2)), press("r"), gone(log_row, LOG))
    return {name: [hit(name, dmg), *chop, release]}


def sword(name, base, red):
    charged = item(name, 1)
    health = {"data": ZOMBIE_HEALTH, "save": "before"}
    after = {"data": ZOMBIE_HEALTH, "save": "after"}
    tests = [
        hit(name, base),
        test(f"{name} release hits mobs in box", 2, attr_in(name, "release pays 16 fuel"), TARGET, health,
             FUEL, points("fuel_before"), hold(charged), press("r"), after, points("fuel_after"),
             {"expect_value": f"$after == $before - {base + 2}"}, {"expect_value": "$fuel_before - $fuel_after == 128"}),
        test(f"{name} breaks cobweb", 2, attr_in(name, "left click on cobweb"), put(0, 0, 0, "minecraft:cobweb"),
             hold(item(name)), {"command": "gamemode survival"}, {"break": [0, 0, 0]}, {"tp": [0, 0, 0]}, wait(30), {"expect_item": ["minecraft:string", ">=1"]}),
    ]
    if red:
        tests.append(test(f"{name} sword mode message", 2, attr_in(name, "the extra key toggles sword mode"),
                          hold(item(name)), press("c"), {"expect_message": "Sword Slay-(All|Aggro) mode"}))
    return {name: tests}


def hoe(name, dmg, dark):
    charged = item(name, 1)
    tests = [
        hit(name, dmg),
        test(f"{name} tills dirt at charge 0", 2, attr_in(name, "right click on dirt or grass"), put(0, 0, 0, DIRT),
             hold(item(name)), use_on(item(name), 0, 0, 0), wait(5), became(0, 0, 0, "minecraft:farmland")),
        test(f"{name} tills around a crop and leaves it", 2, attr_in(name, "at charge c right click"), put(0, 0, 0, "minecraft:farmland"), put(1, 0, 0, DIRT),
             put(0, 1, 0, "minecraft:wheat[age=7]"), FUEL, hold(charged), use_on(charged, 0, 0, 0), wait(5),
             {"expect_blocks": [0, 1, 0, 0, 1, 0, "minecraft:wheat", "==1"]}, became(1, 0, 0, "minecraft:farmland")),
    ]
    if dark:
        tests.append(test(f"{name} harvests dandelion", 2, attr_in(name, "pulls up a dandelion"),
                          put(0, 0, 0, DIRT), put(0, 1, 0, "minecraft:dandelion"), FUEL, hold(charged),
                          use_on(charged, 0, 0, 0), wait(5), {"expect_blocks": [0, 1, 0, 0, 1, 0, "minecraft:dandelion", "==0"]}))
    return {name: tests}


def shears(name, dmg):
    charged = item(name, 1)
    return {name: [
        test(f"{name} hits sheep for 1", 2, attr_in(name, "hits a sheep"), SUMMON_SHEEP, hold(item(name)),
             {"data": SHEEP_HEALTH, "save": "whole"}, wait(20), {"attack": "minecraft:sheep"},
             {"data": SHEEP_HEALTH, "save": "left"}, {"expect_value": "abs($whole - $left - 1) < 0.01"}),
        test(f"{name} collects leaves", 2, attr_in(name, "right click at charge above 0"),
             cells((0, 0, 0, 1, 0, 0), KEPT_LEAVES),
             FUEL, hold(charged), use_on(charged, 0, 0, 0), wait(5), gone((0, 0, 0, 1, 0, 0), LEAVES)),
        test(f"{name} sheared sheep drops wool", 2, attr_in(name, "a sheep sheared at charge 0"),
             SUMMON_SHEEP, hold(item(name)),
             {"attack": "minecraft:sheep"}, wait(30), {"expect_item": ["minecraft:white_wool", ">=3"]}),
        test(f"{name} sheared mooshroom becomes cow", 2, attr_in(name, "a mooshroom sheared at charge 0"),
             [DIFFICULTY, {"summon": "minecraft:mooshroom", "at": [0, 0, 0], "nbt": "{NoAI:1b,PersistenceRequired:1b}"}], hold(item(name)),
             {"attack": "minecraft:mooshroom"}, {"tp": [0, 0, 0]}, wait(30),
             {"expect_entity": ["minecraft:cow", ">=1"], "radius": 3}, {"expect_item": ["minecraft:red_mushroom", ">=5"]}),
    ]}


def hammer(name, dmg):
    return {name: [
        hit(name, dmg),
        test(f"{name} hammer mode breaks wall", 2,
             [attr_in(name, "with hammer mode on"), attr_in(name, "the extra key toggles hammer mode")],
             cells(WALL, STONE), hold(item(name)), press("c"), {"break": [1, 1, 0]}, wait(5),
             press("c"), gone(WALL, STONE)),  # the mode is the player's: off again for the next test
        test(f"{name} release does nothing", 2, attr_in(name, "release does nothing"), cells(WALL, STONE),
             hold(item(name, 2)), count(WALL, STONE, "before"), press("r"), count(WALL, STONE, "after"),
             {"expect_value": "$after == $before"}),
    ]}


def red_katar():
    name, charged = "red_katar", item("red_katar", 1)
    return {name: [
        hit(name, 23),
        test(f"{name} collects leaves", 2, attr_in(name, "right click on leaves"), cells((0, 0, 0, 1, 0, 0), KEPT_LEAVES),
             FUEL, hold(charged), use_on(charged, 0, 0, 0), wait(5), gone((0, 0, 0, 1, 0, 0), LEAVES)),
        test(f"{name} tills dirt", 2, attr_in(name, "right click on dirt or grass tills it"), put(0, 0, 0, DIRT),
             hold(item(name)), use_on(item(name), 0, 0, 0), wait(5), became(0, 0, 0, "minecraft:farmland")),
        test(f"{name} release hits mobs in box", 2, attr_in(name, "release pays 16 fuel"), SUMMON_ZOMBIE,
             FUEL, points("fuel_before"), hold(charged), press("r"), points("fuel_after"),
             {"expect_entity": [ZOMBIE, "==0"], "radius": 5}, {"expect_value": "$fuel_before - $fuel_after == 128"}),
        test(f"{name} charge stops at 4", 2, attr_in(name, "its maximum charge is 4"), hold(item(name, 4)),
             charge_of("before"), {"key": "v", "seconds": 3}, wait(5), charge_of("after"),
             {"expect_value": "$after <= 4"}),
        test(f"{name} sword mode message", 2, attr_in(name, "the extra key toggles sword mode"), hold(item(name)),
             press("c"), {"expect_message": "Sword Slay-(All|Aggro) mode"}),
    ]}


def red_morning_star():
    name, charged = "red_morning_star", item("red_morning_star", 1)
    return {name: [
        hit(name, 21),
        test(f"{name} vein mines ore", 2, attr_in(name, "right click on ore at charge 1"), put(0, 0, 0, COAL),
             FUEL, hold(charged), use_on(charged, 0, 0, 0), wait(5), gone((0, 0, 0, 0, 0, 0), COAL)),
        test(f"{name} breaks hammer area", 2, attr_in(name, "right click on a rock block"), cells(WALL, STONE),
             FUEL, hold(charged), count(WALL, STONE, "before"), use_on(charged, 1, 1, 0), wait(5),
             count(WALL, STONE, "after"), {"expect_value": "$after < $before"}),
        test(f"{name} hammer mode breaks wall", 2, attr_in(name, "the extra key toggles hammer mode when no tool mode"),
             cells(WALL, STONE), hold(item(name)), press("c"), {"break": [1, 1, 0]}, wait(5),
             press("c"), gone(WALL, STONE)),  # the mode is the player's: off again for the next test
    ]}


def gem_armour():
    """The gem armour that has an offensive or movement mode, and its key."""
    abyss, infernal, hurricane = "abyss_helmet", "infernal_armor", "hurricane_boots"
    return {
        abyss: [test(f"{abyss} offensive mode message", 2, attr_in(abyss, "the charge key toggles offensive mode"),
                     {"equip": item(abyss), "slot": "head"}, press("v"),
                     {"expect_message": "RM Infernal Offensive Mode Active"}, *MODE_OFF)],
        infernal: [test(f"{infernal} explodes", 2,
                        [attr_in(infernal, "with offensive mode on"), attr_in(infernal, "the charge key toggles")],
                        {"equip": item(infernal), "slot": "chest"}, press("v"), TARGET, wait(5),
                        {"data": ZOMBIE_HEALTH, "save": "before"}, press("c"),
                        {"data": ZOMBIE_HEALTH, "save": "after"}, {"expect_value": "$after < $before"}, *MODE_OFF)],
        hurricane: [
            test(f"{hurricane} movement message", 2, attr_in(hurricane, "the toggle key flips movement mode"),
                 {"equip": item(hurricane), "slot": "feet"}, press("g"),
                 {"expect_message": "RM Infernal Movement Enhancement Active"}, press("g")),  # the mode is the player's: off again
            test(f"{hurricane} adds jump", 2, attr_in(hurricane, "with movement on, each jump"),
                 {"jump_height": True, "save": "bare"}, {"equip": item(hurricane), "slot": "feet"}, press("g"), wait(25),
                 {"jump_height": True, "save": "boots"}, {"expect_value": "$boots >= $bare + 0.05"}),
        ],
    }


ARMOUR = {
    # name: (slot, other-damage percent, attribute part for the other-damage reduction)
    "dark_matter_helmet": ("head", 20, "reduces other helmet"),
    "red_matter_helmet": ("head", 20, "reduces other helmet"),
    "abyss_helmet": ("head", 20, "reduces other helmet"),
    "dark_matter_armor": ("chest", 30, "reduces damage by 30%"),
    "red_matter_armor": ("chest", 30, "reduces damage by 30%"),
    "infernal_armor": ("chest", 30, "reduces damage by 30%"),
    "dark_matter_greaves": ("legs", 30, "reduces damage by 30%"),
    "red_matter_greaves": ("legs", 30, "reduces damage by 30%"),
    "gravity_greaves": ("legs", 30, "reduces damage by 30%"),
    "dark_matter_boots": ("feet", 20, "boot damage by 20%"),
    "red_matter_boots": ("feet", 20, "boot damage by 20%"),
    "hurricane_boots": ("feet", 20, "boot damage by 20%"),
}


def armour(name):
    slot, pct, part = ARMOUR[name]
    # Every slot is emptied first: a piece worn by an earlier scenario would make the bare hit not bare.
    # Easy, not peaceful: peaceful regeneration refills the health the bare and worn hits are read from.
    bare_armour = [DIFFICULTY] + [{"command": f"item replace entity @s armor.{where} with air"} for where in EQUIP.values()]
    tests = [test(f"{name} reduces other damage", 2, attr_in(name, part), bare_armour,
                  {"damage": 10, "type": "minecraft:generic", "save": "bare"},
                  {"equip": item(name), "slot": slot},
                  {"damage": 10, "type": "minecraft:generic", "save": "worn"},
                  {"expect_value": f"$worn <= $bare * {1 - pct / 100:.2f}"})]
    if any("takes no durability" in text for text in FEATURES[name]):
        # Seeded at damage 100 so the reply shows the wear; an undamaged piece shows no damage key at all.
        tests.append(test(f"{name} takes no durability", 2, attr_in(name, "takes no durability"),
                          {"equip": f"{item(name)}[damage=100]", "slot": slot},
                          {"ctl": ["command", f"data get entity @s equipment.{EQUIP[slot]}"],
                           "save": {"name": "dur_before", "regex": r"damage\D+(\d+)"}},
                          {"damage": 10, "type": "minecraft:generic", "save": "worn"},
                          {"ctl": ["command", f"data get entity @s equipment.{EQUIP[slot]}"],
                           "save": {"name": "dur_after", "regex": r"damage\D+(\d+)"}},
                          {"expect_value": "$dur_before == 100"}, {"expect_value": "$worn > 0"},
                          {"expect_value": "$dur_after == $dur_before"}))
    return {name: tests}


def stops_fall(name, points, height):
    """The same fall, bare and with the boots: they stop its first `points`."""
    return test(f"{name} stops the first {points} points of a fall", 2, attr_in(name, "points of a fall"),
                [DIFFICULTY] + [{"command": f"item replace entity @s armor.{where} with air"} for where in EQUIP.values()],
                {"command": "gamerule natural_health_regeneration false"},
                {"fall": height, "save": "bare"}, wait(25), {"equip": item(name), "slot": "feet"}, {"fall": height, "save": "worn"},
                {"command": "gamerule natural_health_regeneration true"},
                {"expect_value": f"$bare >= {points}"}, {"expect_value": f"$bare - $worn == {points}"})


EQUIP = {"head": "head", "chest": "chest", "legs": "legs", "feet": "feet"}


def klein(name, points=1000):
    stack = f"{MOD}:{name}[custom_data={{points:'{points}'}}]"
    return {name: [test(f"{name} reports points", 2, attr_in(name, "holds up to"), hold(stack), press("c"),
                        {"expect_message": f"currently holds {points} EMC"})]}


def covalence(name):
    dust = item(name)
    # Java ItemCovalenceDust sets no stack size, so it stacks to 64; the use step uses nothing.
    return {name: [test(f"{name} stacks and does not use", 2, attr_in(name, "stacks; right click"),
                        hold(dust, 64), put(0, 0, 0, DIRT), use_on(dust, 0, 0, 0), wait(5),
                        became(0, 0, 0, DIRT), {"expect_item": [dust, "==64"]})]}


def z_position(save):
    """The zombie's Z coordinate, from `data get entity`."""
    return {"ctl": ["command", "data get entity @e[type=minecraft:zombie,limit=1,sort=nearest] Pos"],
            "save": {"name": save, "regex": r"\[[^,]+,[^,]+,\s*(-?[\d.]+)d"}}


def gravity_push():
    gg = "gravity_greaves"
    return {gg: [test(f"{gg} pushes mobs away when sneaking", 2,
                      [attr_in(gg, "with offensive mode on, sneaking"), attr_in(gg, "the charge key toggles offensive mode")],
                      {"equip": item(gg), "slot": "legs"}, press("v"), DIFFICULTY,
                      # NoAI would keep it from being pushed at all
                      {"summon": ZOMBIE, "at": [0, 0, 0], "nbt": "{PersistenceRequired:1b,attributes:[{id:'minecraft:movement_speed',base:0.0}]}"}, wait(5), z_position("z_before"),
                      {"key": "shift", "seconds": 0.5}, wait(10), z_position("z_after"),
                      {"expect_value": "$z_after > $z_before + 0.3"}, *MODE_OFF)]}


def dark_furnace_fuel():
    """A fuel lights the Dark Matter furnace while its input is smeltable: 64 sand, so the cooking outlasts the check
    (a furnace with nothing left to smelt puts its burn out, as the original does)."""
    furnace = f"{MOD}:dark_matter_furnace"
    tests = []
    for fuel in ("alchemical_coal", "mobius_fuel", "aeternalis_fuel"):
        name = fuel
        tests.append(test(f"{name} lights the furnace", 3, attr_in(name, "burns"),
                          put(0, 0, 0, "dark_matter_furnace", Items=items_text((0, f"{MOD}:{name}"), (1, "minecraft:sand", 64))),
                          wait(10), shows(0, 0, 0, furnace, r"\[.*lit=true")))
    return {"alchemical_coal": [tests[0]], "mobius_fuel": [tests[1]], "aeternalis_fuel": [tests[2]]}


def items_text(*slots):
    """Slots of a block's Items: (slot, id) or (slot, id, count) tuples."""
    return "[" + ",".join(f'{{Slot:{slot[0]}b,id:"{slot[1]}",count:{slot[2] if len(slot) > 2 else 1}}}' for slot in slots) + "]"


def klein_craft(name, ingredient, out_points, grid=(0, 1)):
    """Two or four klein stars of 1000 points in a crafter's top left 2x2 make `name` with the points of their sum."""
    slots = [0, 1, 3, 4] if len(grid) == 4 else [0, 1]
    stacks = ",".join(
        f'{{Slot:{slot}b,id:"{MOD}:{ingredient}",count:1,components:{{"minecraft:custom_data":{{points:"1000"}}}}}}'
        for slot in slots)
    return {name: [test(f"{name} crafts points of the sum", 2, attr_in(name, "the crafting of"),
                        put(0, 0, 0, "minecraft:chest"),
                        put(0, 1, 0, "minecraft:crafter[orientation=down_north]", Items=f"[{stacks}]"),
                        wait(4), put(1, 1, 0, "minecraft:redstone_block"), wait(12),
                        {"expect_data": [0, 0, 0, f"points\\W+{out_points}\\b"]})]}


def merged(*groups):
    """One list of scenarios per id, from every group that names it."""
    out = {}
    for group in groups:
        for name, tests in group.items():
            out.setdefault(name, []).extend(tests)
    return out


SCENARIOS = merged(
    pickaxe("dark_matter_pickaxe", 9),
    pickaxe("red_matter_pickaxe", 11),
    shovel("dark_matter_shovel", 7),
    shovel("red_matter_shovel", 10),
    axe("dark_matter_axe", 1, red=False),
    axe("red_matter_axe", 17, red=True),
    sword("dark_matter_sword", 12, red=False),
    sword("red_matter_sword", 14, red=True),
    hoe("dark_matter_hoe", 9, dark=True),
    hoe("red_matter_hoe", 13, dark=False),
    shears("dark_matter_shears", 1),
    shears("red_matter_shears", 1),
    hammer("dark_matter_hammer", 15),
    hammer("red_matter_hammer", 19),
    red_katar(),
    red_morning_star(),
    gem_armour(),
    gravity_push(),
    dark_furnace_fuel(),
    klein_craft("klein_star_zwei", "klein_star_ein", 4000, (0, 1, 2, 3)),
    klein_craft("klein_star_drei", "klein_star_zwei", 4000, (0, 1, 2, 3)),
    klein_craft("klein_star_vier", "klein_star_drei", 4000, (0, 1, 2, 3)),
    klein_craft("klein_star_sphere", "klein_star_vier", 4000, (0, 1, 2, 3)),
    klein_craft("klein_star_omega", "klein_star_sphere", 4000, (0, 1, 2, 3)),
    *[armour(name) for name in ARMOUR],
    {"dark_matter_boots": [stops_fall("dark_matter_boots", 5, 8)], "red_matter_boots": [stops_fall("red_matter_boots", 10, 16)],
     "hurricane_boots": [stops_fall("hurricane_boots", 15, 21)]},
    klein("klein_star_ein"),
    klein("klein_star_zwei", 2000),
    klein("klein_star_drei", 3000),
    klein("klein_star_vier", 4000),
    klein("klein_star_sphere", 5000),
    klein("klein_star_omega", 6000),
    covalence("low_covalence_dust"),
    covalence("medium_covalence_dust"),
    covalence("high_covalence_dust"),
)
