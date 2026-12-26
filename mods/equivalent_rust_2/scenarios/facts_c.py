"""Facts C: the tools' mining speeds, the fuels' points, the divining rod's cost, the push and pull of the Swiftwolf and Black
Hole Band, the helmets' melee clause, the void and zero rings, the ignition ring's fire, the destruction catalyst's cooldown,
the watch's charge and the talisman's repair. Each test names the attribute it measures.

Not covered here, see the report: the arcana ring's modes, the archangel's smite (needs an air right click step), the
watch's time and motion clauses, the mind and philosopher's stones' custom data."""

import json
import re
from pathlib import Path

from gen_lib import MOD
from gen_steps import check, put, test, wait
from scenario_text import FEATURES, attr, charge_of, item
from scenarios.gear import DIFFICULTY, attr_in, count, cells, gone, hold, press
from scenarios.devices import clock

DIRT = "minecraft:dirt"
STONE = "minecraft:stone"
OBSIDIAN = "minecraft:obsidian"
IRON_ORE = "minecraft:iron_ore"
COBWEB = "minecraft:cobweb"
LEAVES = "minecraft:oak_leaves"
WATER = "minecraft:water"
SURVIVAL = {"command": "gamemode survival"}
PIG = "minecraft:pig"
ITEM = "minecraft:item"
TOOL_DIR = Path(__file__).resolve().parents[1] / "content" / "data" / MOD / "horizon" / "item"
COAL = f"{MOD}:alchemical_coal"


def snbt(value):
    """A JSON value as the SNBT the item predicate reads: unquoted keys, quoted strings."""
    if isinstance(value, dict):
        return "{" + ",".join(f"{key}:{snbt(v)}" for key, v in value.items()) + "}"
    if isinstance(value, list):
        return "[" + ",".join(snbt(v) for v in value) + "]"
    if isinstance(value, bool):
        return "true" if value else "false"
    if isinstance(value, str):
        return json.dumps(value)
    return repr(value) if isinstance(value, float) else str(value)


def speed_covers(name):
    """The attribute of `name` that names its mining speed (its first attribute when none does)."""
    texts = [re.sub(r"^L\d: ", "", t) for t in FEATURES[name]]
    return [next((t for t in texts if "speed" in t), texts[0])]


def timed(tag, block):
    """Breaks one `block` at the origin with the held tool, the game time read before and after."""
    return [put(0, 0, 0, block), clock(f"{tag}0"), {"break": [0, 0, 0]}, clock(f"{tag}1")]


def tool_component(name):
    """The item with exactly the minecraft:tool component of its content file."""
    comp = json.loads((TOOL_DIR / f"{name}.json").read_text(encoding="utf-8"))["components"]["minecraft:tool"]
    return f"{MOD}:{name}[minecraft:tool={snbt(comp)}]"


def component(name):
    """Held, the tool carries the tool component of its content file (the game's own predicate)."""
    expr = f"execute if items entity @s weapon.mainhand {tool_component(name)}"
    return test(f"{name} carries its tool component", 2, speed_covers(name), hold(item(name)),
                {"ctl": ["command", expr], "at": [0, 0, 0], "expect": "Test passed"})


def obsidian(name):
    """Obsidian (hardness 50) takes at least 60 ticks longer at charge 0 than at charge 4."""
    return test(f"{name} mines obsidian at charge 0 at least 60 ticks slower than at charge 4", 2, speed_covers(name),
                SURVIVAL, hold(item(name, 0)), timed("o", OBSIDIAN), {"command": "clear"}, hold(item(name, 4)), timed("p", OBSIDIAN),
                check("($o1 - $o0) >= ($p1 - $p0) + 60"))


def dark_block_drop():
    """A dark matter pickaxe breaks a dark matter block in survival within 400 ticks (the harness needs about 200 of them; at speed 12 it would take days), and the block drops itself."""
    return test("dark_matter_pickaxe breaks a dark matter block in seconds and drops it", 2, speed_covers("dark_matter_pickaxe"),
                SURVIVAL, hold(item("dark_matter_pickaxe")), put(0, 0, 0, f"{MOD}:dark_matter_block"), clock("t0"),
                {"break": [0, 0, 0]}, clock("t1"), check("$t1 - $t0 <= 400"),
                {"ctl": ["command", f'execute if entity @e[type=item,distance=..4,nbt={{Item:{{id:"{MOD}:dark_matter_block"}}}}]'],
                 "at": [0, 0, 0], "expect": "Test passed"})


def fuel(name, cost_name, points):
    """Tilling one dirt with one fuel item in the inventory: the hoe keeps the points left, minus the 1 point the till costs."""
    charged = item("dark_matter_hoe", 1)
    return test(f"{cost_name} gives {points} fuel points to a dark matter hoe", 2, attr(name, f"adds {points} fuel points"),
                SURVIVAL, put(0, 0, 0, DIRT), {"give": f"{MOD}:{cost_name}", "count": 1},
                {"hold": charged}, {"use": charged, "on": [0, 0, 0], "keep": True}, wait(5),
                {"ctl": ["command", "data get entity @s SelectedItem"],
                 "save": {"name": "left", "regex": r"[Ff]uel\w*\W+(\d+)"}},
                {"expect_value": f"$left == {points} - 1"},
                {"expect_item": [f"{MOD}:{cost_name}", "==0"]})


def divining():
    """A scan takes 2 fuel points; a second click within 60 ticks spends nothing, a click after 70 ticks spends 2 more."""
    rod = item("divining_rod")
    fuel_left = {"ctl": ["command", "data get entity @s SelectedItem"],
                 "save": {"name": "left", "regex": r"\"fuel\":(-?\d+)"}}
    return test("divining rod scan costs 2 fuel and a 60 tick cooldown", 2, attr_in("divining_rod", "takes 2 fuel points"),
                SURVIVAL, put(0, 0, 0, STONE), {"give": f"{MOD}:alchemical_coal", "count": 1}, {"hold": rod}, {"ctl": ["select", f"{MOD}:divining_rod"]}, {"interact": [0, 0, 0], "keep": True}, wait(5), fuel_left,
                {"expect_value": "$left == 62"},
                {"ctl": ["select", f"{MOD}:divining_rod"]}, {"interact": [0, 0, 0], "keep": True}, wait(5), fuel_left,
                {"expect_value": "$left == 62"},
                wait(70),
                {"ctl": ["select", f"{MOD}:divining_rod"]}, {"interact": [0, 0, 0], "keep": True}, wait(5), fuel_left,
                {"expect_value": "$left == 60"})


def swiftwolf_push():
    """The extra key switches the push on; a pig 3 blocks away that cannot walk is pushed beyond 3 blocks."""
    rending = item("swiftwolfs_rending_gale", 1)
    return test("swiftwolfs rending gale pushes a mob 3 blocks away", 2,
                attr_in("swiftwolfs_rending_gale", "the extra key toggles the push"),
                DIFFICULTY, {"summon": PIG, "at": [3, 0, 0], "nbt": "{NoAI:1b,PersistenceRequired:1b,attributes:[{id:'minecraft:movement_speed',base:0.0}]}"},
                {"hold": rending}, press("c"), wait(20),
                {"expect_entity": [PIG, "==0"], "radius": 3})


def band_pull():
    """A switched-on Black Hole Band pulls a dirt item 5 blocks away into 3 blocks, in 20 ticks."""
    band = item("black_hole_band")
    near = {"expect_entity": [ITEM, ">=1"], "radius": 3}
    return test("black hole band pulls a dirt item 5 blocks away closer", 2, attr_in("black_hole_band", "while on, item entities"),
                {"give": band, "count": 1}, {"hold": band}, {"key": "g"}, wait(5),
                {"command": "kill @e[type=item,distance=..12]"},
                {"summon": ITEM, "at": [5, 0, 0], "nbt": '{Item:{id:"minecraft:dirt",count:1},PickupDelay:32767s,Tags:["T"]}'},
                wait(2), {"expect_entity": [ITEM, "==0"], "radius": 3}, wait(20), near, area=[12, 6])


def void_pull():
    """A switched-on Void Ring pulls a dirt item 5 blocks away into 3 blocks, in 20 ticks."""
    ring = item("void_ring")
    near = {"expect_entity": [ITEM, ">=1"], "radius": 3}
    return test("void ring on pulls a dirt item 5 blocks away closer", 4, attr_in("void_ring", "pulls item entities"),
                {"give": ring, "count": 1}, {"give": COAL, "count": 2}, {"hold": ring}, {"key": "g"}, wait(5),
                {"command": "kill @e[type=item,distance=..12]"},
                {"summon": ITEM, "at": [5, 0, 0], "nbt": '{Item:{id:"minecraft:dirt",count:1},PickupDelay:32767s,Tags:["T"]}'},
                wait(2), {"expect_entity": [ITEM, "==0"], "radius": 3}, wait(20), near, area=[12, 6])


def zero_freeze():
    """A switched-on Zero Ring freezes some of 100 water sources 4 blocks around within 200 ticks."""
    ring = item("zero_ring")
    box = [-5, 0, -5, 4, 0, 4]
    return test("zero ring on freezes water within 4 blocks into ice", 4, attr_in("zero_ring", "while active, it freezes blocks"),
                {"give": ring, "count": 1}, {"give": COAL, "count": 4}, {"hold": ring}, press("g"),
                cells(box, WATER), wait(200), count(box, "minecraft:ice", "ice"), check("$ice >= 1"))


def ignition_burn():
    """A switched-on Ring of Ignition sets a pig 3 blocks away, with 100 health, back by 5 fire damage within 300 ticks."""
    ring = item("ring_of_ignition")
    pig = "{NoAI:1b,PersistenceRequired:1b,attributes:[{id:'minecraft:max_health',base:100.0}],Health:100.0f}"
    return test("ring of ignition on hurts a pig 3 blocks away within 300 ticks", 4,
                attr_in("ring_of_ignition", "while active, each mob within 5 blocks"),
                {"give": ring, "count": 1}, {"give": COAL, "count": 10}, {"hold": ring}, press("g"),
                {"summon": PIG, "at": [3, 1, 0], "nbt": pig}, wait(300),
                {"ctl": ["command", "data get entity @e[type=pig,limit=1,distance=..6] Health"],
                 "save": {"name": "h", "regex": r"data: ([\d.]+)"}},
                check("$h < 100"))


def ignition_passive():
    """Held in the hotbar, the Ring of Ignition puts out fire in the cell below and beside the player."""
    ring = item("ring_of_ignition")
    return test("ring of ignition passive removes fire below the feet", 2, attr_in("ring_of_ignition", "passive removes fire"),
                {"give": ring, "count": 1}, {"hold": ring}, put(1, -1, 0, "minecraft:fire"), wait(10),
                gone([1, -1, 0, 1, -1, 0], "minecraft:fire"))


def catalyst_cooldown(name):
    """Aimed once, then two raw clicks with nothing between: one 3 by 3 layer of a 3 by 3 by 3 stone cube breaks, not two.
    The cube is in front of the player (at z 0 to 2), so nothing stands between the player and the clicked block."""
    box = [-1, -1, 0, 1, 1, 2]
    return test(f"{name} two uses 2 ticks apart break once", 2, attr_in(name, "a 5 tick cooldown"),
                SURVIVAL, {"give": COAL, "count": 1}, hold(item(name)), cells(box, STONE),
                {"ctl": ["look-at-block", "{x}", "{y}", "{z}"], "at": [0, 0, 0]},
                {"command": "tick rate 20"},  # at the tests' 60 the second click comes after the cooldown
                {"ctl": ["mouse", "right", "click"]}, {"ctl": ["mouse", "right", "click"]}, wait(10), {"command": "tick rate 60"},
                count(box, STONE, "n"), check("$n == 18"), area=[24, 24])


def watch_charge():
    """Pressing the charge key 6 times on the watch of flowing time stops its charge at 4."""
    watch = item("watch_of_flowing_time")
    keys = [step for _ in range(6) for step in press("v")]
    return test("watch of flowing time charge stops at 4", 2, attr_in("watch_of_flowing_time", "its maximum charge is 4"),
                {"give": watch, "count": 1}, hold(watch), *keys, charge_of("ch"), check("$ch == 4"))


def talisman_repair(tier, tool, damage, durability, level=2, covers=None, title=None):
    """Carried, the Talisman of Repair mends a damaged tool once with one covalence dust of its tier: the held tool's
    durability is `durability` after the repair (the Java takes the tier's value off the damage, once per tick)."""
    stack = f"minecraft:{tool}[damage={damage}]"
    return test(title or f"talisman of repair mends a {tool} with {tier} covalence dust", level,
                covers or attr_in("talisman_of_repair", "each repair uses one covalence dust"),
                {"give": item("talisman_of_repair"), "count": 1}, {"give": f"{MOD}:{tier}_covalence_dust", "count": 10},
                hold(stack), wait(20),
                {"ctl": ["state"], "save": {"name": "dur", "regex": r"durability_left\W+(\d+)"}},
                check(f"$dur == {durability}"), {"expect_item": [f"{MOD}:{tier}_covalence_dust", "==9"]})


def shears_reach():
    """Charge 1 shears, right clicked in the air, collect leaves within charge+2 = 3 blocks of the player and leave those 4 away."""
    kept = f"{LEAVES}[persistent=true]"
    return test("red_matter_shears at charge 1 collects leaves 3 blocks away, not 4", 2,
                attr_in("red_matter_shears", "right click at charge above 0"),
                SURVIVAL, {"give": COAL, "count": 1}, hold(item("red_matter_shears", 1)), put(3, 0, 0, kept), put(4, 0, 0, kept), wait(5),
                {"use_item": 0.2}, wait(10), gone([3, 0, 0, 3, 0, 0], LEAVES),
                count([4, 0, 0, 4, 0, 0], LEAVES, "kept"), check("$kept == 1"), area=[12, 6])


SCENARIOS = {}
for _name in ["dark_matter_axe", "red_matter_axe", "dark_matter_shovel", "red_matter_shovel"]:
    SCENARIOS[_name] = [component(_name)]
SCENARIOS["dark_matter_pickaxe"] = [component("dark_matter_pickaxe"), obsidian("dark_matter_pickaxe"), dark_block_drop()]
SCENARIOS["red_matter_pickaxe"] = [component("red_matter_pickaxe"), obsidian("red_matter_pickaxe")]
SCENARIOS["alchemical_coal"] = [fuel("alchemical_coal", "alchemical_coal", 64)]
SCENARIOS["mobius_fuel"] = [fuel("mobius_fuel", "mobius_fuel", 256)]
SCENARIOS["aeternalis_fuel"] = [fuel("aeternalis_fuel", "aeternalis_fuel", 1024)]
SCENARIOS["divining_rod"] = [divining()]
SCENARIOS["swiftwolfs_rending_gale"] = [swiftwolf_push()]
SCENARIOS["black_hole_band"] = [band_pull()]
SCENARIOS["void_ring"] = [void_pull()]
SCENARIOS["zero_ring"] = [zero_freeze()]
SCENARIOS["ring_of_ignition"] = [ignition_burn(), ignition_passive()]
SCENARIOS["destruction_catalyst"] = [catalyst_cooldown("destruction_catalyst")]
SCENARIOS["watch_of_flowing_time"] = [watch_charge()]
SCENARIOS["talisman_of_repair"] = [talisman_repair("high", "diamond_pickaxe", 600, 1481),
                                  talisman_repair("medium", "iron_pickaxe", 85, 250),
                                  talisman_repair("low", "fishing_rod", 60, 64)]
SCENARIOS["high_covalence_dust"] = [talisman_repair("high", "diamond_pickaxe", 600, 1481, 4,
    attr("high_covalence_dust", "the Talisman of Repair uses one high covalence dust"), "high covalence dust is used by the talisman")]
SCENARIOS["red_matter_shears"] = [shears_reach()]
