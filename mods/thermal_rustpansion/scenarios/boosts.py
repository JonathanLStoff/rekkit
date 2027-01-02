"""Machine, dynamo and augment attributes the other modules leave open: tiered augments, side rules, redstone modes,
smelter and transposer recipes, light and the Nether. A tiered machine is placed from its item (custom data `tier`), so
that its augments fit; a saved RF number is read before and after to give what a process cost."""

from gen_steps import holds, items, put, sees, test, use, wait, water
from scenarios.buttons import open_screen
from scenarios.crafting import FEATURE_ENTRIES, VANILLA, craft, scenario
from scenarios.flows import KEEP
from scenarios.ticks import frozen, stepped

MOD = "thermal_rustpansion"
TE = f"{MOD}:"
HOPPER = "minecraft:hopper"
SAND = "minecraft:sand"
GLASS = "minecraft:glass"
COBBLE = "minecraft:cobblestone"
MOSSY = "minecraft:mossy_cobblestone"
REDSTONE = "minecraft:redstone"
LAMP = "minecraft:redstone_lamp"
LOG = "minecraft:oak_log"
CREATIVE = f"{TE}cell_creative"
SCREEN = [176, 166]
REDSTONE_BUTTON = [32, 77]
SIDE_UP_BUTTON = [86, 77]

SCENARIOS = {}


def add(item, start, *steps, name=None):
    """A scenario for the attribute of `item` that starts with `start`, at the attribute's level."""
    text = next(t for t in FEATURE_ENTRIES[item] if t.split(": ", 1)[1].startswith(start))
    level, body = text.split(": ", 1)
    SCENARIOS.setdefault(item, []).append(test(name or f"{item}: {body[:60]}", int(level[1:]), body, *steps))


def cmd(line, at=(0, 0, 0), expect=None, save=None):
    step = {"ctl": ["command", line], "at": list(at)}
    if expect:
        step["expect"] = expect
    if save:
        step["save"] = save
    return step


def power(x=0, y=0, z=1):
    return put(x, y, z, CREATIVE)


def merge_items(x, *stacks):
    return cmd(f"data merge block {{x}} {{y}} {{z}} {{Items:{items(*stacks)}}}", (x, 0, 0))


def merge_fluids(*tanks):
    text = ",".join(f'{{Fluid:"{fluid}",Amount:{mb}}}' for fluid, mb in tanks)
    return cmd(f"data merge block {{x}} {{y}} {{z}} {{fluids:[{text}]}}")


def rf(name, at=(0, 0, 0)):
    """Saves the machine's or dynamo's stored RF."""
    return cmd("data get block {x} {y} {z} state", at, save={"name": name, "regex": r"stored_rf\W+(\d+)"})


def in_slot(slot, item, at=(0, 0, 0)):
    return cmd(f"execute if items block {{x}} {{y}} {{z}} container.{slot} {item}", at, expect="Test passed")


def insert(x, y, z, item, n=1):
    return {"insert": [x, y, z, item, n]}


def tiered(block, x=0):
    """Places a resonant machine (3 free augment slots) by hand on the floor. The spot is cleared by a setblock, which
    is also how contract_check knows that something stands there for the later clicks."""
    return [put(x, 0, 0, "minecraft:air"), {"use": f'{TE}{block}[custom_data={{tier:"3"}}]', "on": [x, -1, 0]}]


def install(augment, x=0):
    return [{"give": f"{TE}{augment}", "count": 1}, {"hold": f"{TE}{augment}"}, use(f"{TE}{augment}", x, 0, 0)]


def take_out(times=1):
    """Sneak, empty hand: takes the last augment out, `times` times (a new machine's defaults give no item)."""
    return [{"key": "shift", "action": "down"}, [{"interact": [0, 0, 0]} for _ in range(times)],
            {"key": "shift", "action": "up"}]


def press(at):
    return [open_screen(0, 0, 0), {"click_at": at, "size": SCREEN}, wait(5), {"ctl": ["close"]}, wait(3)]


# Speed: a resonant furnace with the augments and a plain resonant one at x=2, both with a full 60000 RF buffer and no
# source. A sand smelt costs 1600 RF plain; with the augment 1600 * energy / speed. Ticks bound the process time
# (80 / speed, after a start within 8 ticks).
for level, start, low, high, left in [(1, "doubles", 38, 55, 57600), (2, "quadruples", 18, 35, 56800),
                                      (3, "multiplies", 9, 20, 56000)]:
    add(f"augment_machine_speed_{level}", start,
        tiered("furnace"), tiered("furnace", 2), [install(f"augment_machine_speed_{n}") for n in range(1, level + 1)],
        power(), power(2), wait(200), {"remove": [0, 0, 1]}, {"remove": [2, 0, 1]},
        sees(0, 0, 0, r"stored_rf\W+60000\D"),
        cmd("tick freeze"), merge_items(0, SAND), merge_items(2, SAND),
        stepped(low), holds(0, 0, 0, GLASS, "==0"),
        stepped(high - low), holds(0, 0, 0, GLASS, "==1"), holds(2, 0, 0, GLASS, "==0"),
        sees(0, 0, 0, rf"stored_rf\W+{left}\D"),
        stepped(100 - high), holds(2, 0, 0, GLASS, "==1"), sees(2, 0, 0, r"stored_rf\W+58400\D"),
        cmd("tick unfreeze"))

# Secondary: the machine's roll range, before and after the level's augment (lower levels are its chain).
for level, before, after in [(1, 100, 90), (2, 90, 75), (3, 75, 55)]:
    add(f"augment_machine_secondary_{level}", "lowers",
        tiered("pulverizer"), [install(f"augment_machine_secondary_{n}") for n in range(1, level)],
        sees(0, 0, 0, rf"secondary_chance\W+{before}\D"), install(f"augment_machine_secondary_{level}"),
        sees(0, 0, 0, rf"secondary_chance\W+{after}\D"))


def extruder(level, x=0):
    """A resonant extruder with boosts 1..level, given its fluids after them, run for one 40-tick cycle."""
    return [tiered("extruder", x), [install(f"augment_machine_extruder_boost_{n}", x) for n in range(1, level + 1)],
            cmd(f'data merge block {{x}} {{y}} {{z}} {{fluids:[{{Fluid:"minecraft:lava",Amount:4000}},'
                f'{{Fluid:"minecraft:water",Amount:4000}}]}}', (x, 0, 0))]


for level, count in [(1, 16), (2, 32), (3, 64)]:
    add(f"augment_machine_extruder_boost_{level}", "an extruder makes",
        cmd("tick freeze"), *extruder(level), stepped(60), holds(0, 0, 0, COBBLE, f"=={count}"), cmd("tick unfreeze"))
add("extruder", "the extruder boost augment",
    cmd("tick freeze"), *extruder(1, -2), *extruder(2, 0), *extruder(3, 2), stepped(60),
    holds(-2, 0, 0, COBBLE, "==16"), holds(0, 0, 0, COBBLE, "==32"), holds(2, 0, 0, COBBLE, "==64"), cmd("tick unfreeze"))

# The general augments. A new machine starts with auto output, redstone control and reconfigurable sides (taken out
# last first).
add("augment_general_auto_output", "on a machine, pushes",
    put(0, 0, 0, "furnace"), take_out(3), power(), put(1, 0, 0, HOPPER), merge_items(0, SAND), wait(400),
    holds(0, 0, 0, GLASS, "==1"), holds(1, 0, 0, GLASS, "==0"),
    install("augment_general_auto_output"), wait(30), holds(1, 0, 0, GLASS, "==1"), holds(0, 0, 0, GLASS, "==0"))
add("augment_general_reconfig_sides", "enables side",
    put(0, 0, 0, "furnace"), take_out(1), press(SIDE_UP_BUTTON), sees(0, 0, 0, r"sides\W+1,1,2,2,2,2"),
    install("augment_general_reconfig_sides"), press(SIDE_UP_BUTTON), sees(0, 0, 0, r"sides\W+1,[023],2,2,2,2"))
# Disabled -> Low -> High: in High mode the furnace waits for a signal.
add("augment_general_redstone_control", "enables a redstone",
    put(0, 0, 0, "furnace"), take_out(2), press(REDSTONE_BUTTON), sees(0, 0, 0, r"redstone\W+Disabled"),
    install("augment_general_redstone_control"), press(REDSTONE_BUTTON), press(REDSTONE_BUTTON),
    sees(0, 0, 0, r"redstone\W+High"), power(), merge_items(0, SAND), wait(200), holds(0, 0, 0, GLASS, "==0"),
    put(-1, 0, 0, "minecraft:redstone_block"), wait(200), holds(0, 0, 0, GLASS, "==1"))

# Dynamos: with a signal from the start they generate (mode Disabled). Without the default redstone-control augment the
# button does nothing; with it back the button gives Low mode, and the signal stops the generation.
for kind, spec in KEEP.items():
    data = {}
    if "fluids" in spec:
        data["fluids"] = spec["fluids"]
    if "item" in spec:
        data["Items"] = items(spec["item"])
    add(kind, "ignores redstone",
        put(1, 0, 0, "minecraft:redstone_block"), put(0, 0, 0, TE + kind, **data), wait(200 if kind == "dynamo_steam" else 40),
        sees(0, 0, 0, r"stored_rf\W+[1-9]"), take_out(1), press(REDSTONE_BUTTON), sees(0, 0, 0, r"redstone\W+Disabled"),
        install("augment_general_redstone_control"), press(REDSTONE_BUTTON), sees(0, 0, 0, r"redstone\W+Low"),
        wait(10), rf("a"), wait(60), rf("b"), {"expect_value": "$b == $a"})

# The throttle's curve falls below the plain one in the last tenth of the 40000 RF buffer: after 1300 ticks of one
# redstone, the throttled Enervation gains less over 100 ticks than the plain one beside it.
THROTTLE = "augment_dynamo_throttle"
add(THROTTLE, "slows",
    put(0, 0, 0, "dynamo_enervation"), put(2, 0, 0, "dynamo_enervation"),
    install("augment_general_redstone_control"), install(THROTTLE),
    merge_items(0, REDSTONE), merge_items(2, REDSTONE), wait(1300), rf("t1"), rf("p1", (2, 0, 0)), wait(100),
    rf("t2"), rf("p2", (2, 0, 0)), {"expect_value": "$t2 > $t1"}, {"expect_value": "($t2 - $t1) * 4 <= ($p2 - $p1) * 3"})
add(THROTTLE, "crafted from",
    craft(0, THROTTLE), put(-2, 0, 0, "dynamo_enervation"),
    {"key": "shift", "action": "down"}, {"interact": [-2, 0, 0]}, {"key": "shift", "action": "up"},
    install(THROTTLE, -2), {"expect_message": "augment it needs is not installed"},
    {"expect_data": [-2, 0, 0, r"^(?![\s\S]*Throttle)"]},
    install("augment_general_redstone_control", -2), install(THROTTLE, -2), sees(-2, 0, 0, "Throttle"))

VANILLA["#c:gems/quartz"] = "minecraft:quartz"
SCENARIOS.setdefault("frame_illuminator", []).append(scenario("frame_illuminator", "crafted from", ["frame_illuminator"]))

add("dynamo_magmatic", "emits light 14",
    put(0, 0, 0, "dynamo_magmatic", fluids=water(4000, "minecraft:lava")), wait(20),
    {"ctl": ["light", "{x}", "{y}", "{z}", "{x}", "{y}", "{z}"], "at": [0, 0, 0], "expect": r"block\W+e\b"})
add("hardened_glass_illuminated", "emits light 15",
    put(0, 0, 0, "hardened_glass_illuminated"), wait(10),
    {"ctl": ["light", "{x}", "{y}", "{z}", "{x}", "{y}", "{z}"], "at": [0, 0, 0], "expect": r"block\W+f\b"})


def smelt(x, metal):
    """A smelter at x with its own cell, filled, then given `metal` and 4 obsidian dust; its RF before and after."""
    return [put(x, 0, 0, "smelter"), power(x), wait(200), {"remove": [x, 0, 1]}, rf(f"a{x + 3}", (x, 0, 0)),
            merge_items(x, metal, (TE + "obsidian_dust", 4)), wait(300), rf(f"b{x + 3}", (x, 0, 0)),
            {"expect_value": f"$a{x + 3} - $b{x + 3} == 4000"}]


add("hardened_glass", "made in the smelter",
    smelt(0, TE + "lead_ingot"), holds(0, 0, 0, TE + "hardened_glass", "==2"))
add("hardened_glass_illuminated", "made in the smelter",
    smelt(0, TE + "lumium_ingot"), holds(0, 0, 0, TE + "hardened_glass_illuminated", "==2"))
add("obsidian_dust", "4 with 1 lead",
    [smelt(x, TE + metal) for x, metal in [(-3, "lead_ingot"), (-1, "lead_dust"), (1, "lumium_ingot"), (3, "lumium_dust")]],
    holds(-3, 0, 0, TE + "hardened_glass", "==2"), holds(-1, 0, 0, TE + "hardened_glass", "==2"),
    holds(1, 0, 0, TE + "hardened_glass_illuminated", "==2"), holds(3, 0, 0, TE + "hardened_glass_illuminated", "==2"))

# Frames: the tank loses the recipe's fluid and the buffer its 16000 RF.
for empty, full, fluid, mb in [("frame_cell_reinforced_empty", "frame_cell_reinforced_full", "redstone", 4000),
                               ("frame_cell_resonant_empty", "frame_cell_resonant_full", "redstone", 4000),
                               ("frame_tesseract_empty", "frame_tesseract_full", "ender", 1000)]:
    add(full, "a transposer fills",
        put(0, 0, 0, "transposer", fluids=water(5000, TE + fluid)), power(), wait(450), {"remove": [0, 0, 1]}, rf("a"),
        merge_items(0, TE + empty), wait(700), in_slot(2, TE + full), rf("b"), {"expect_value": "$a - $b == 16000"},
        sees(0, 0, 0, rf"{fluid}\D{{0,20}}{5000 - mb}\b"))
# The light and the plates cost 2000 RF each (BlockLight#postInit, BlockPlate#postInit).
for empty, full, fluid, mb in [("frame_illuminator", "illuminator", "glowstone", 500), ("plate_frame", "plate_signal", "redstone", 1000),
                               ("plate_frame", "plate_impulse", "glowstone", 1000), ("plate_frame", "plate_translocate", "ender", 1000)]:
    add(full, "made by a fluid transposer",
        put(0, 0, 0, "transposer", fluids=water(5000, TE + fluid)), power(), wait(450), {"remove": [0, 0, 1]}, rf("a"),
        merge_items(0, TE + empty), wait(250), in_slot(2, TE + full), rf("b"), {"expect_value": "$a - $b == 2000"},
        sees(0, 0, 0, rf"{fluid}\D{{0,20}}{5000 - mb}\b"))

add("pyrotheum_dust", "furnace fuel",
    put(0, 0, 0, "minecraft:furnace", Items=items(SAND, TE + "pyrotheum_dust")), wait(10),
    sees(0, 0, 0, r"(?:lit_total_time|BurnTime)\W+(?:24000|239\d\d)\D"))

# Sides. Hoppers: above pushes into the top, one east pulls from a side, one in the floor from the bottom.
SIDE_HOPPERS = [put(0, 1, 0, HOPPER), put(1, 0, 0, HOPPER), put(0, -1, 0, HOPPER)]

add("insolator", "primary output goes",
    put(0, 0, 0, "insolator", Items=items("minecraft:wheat_seeds", TE + "fertilizer"), fluids=water(4000)), take_out(3),
    power(), wait(700), in_slot(2, "minecraft:wheat"), in_slot(3, "minecraft:wheat_seeds"))
add("insolator", "input sides fill",
    put(0, 0, 0, "insolator", fluids=water(4000)), SIDE_HOPPERS, power(),
    insert(0, 1, 0, "minecraft:wheat_seeds"), insert(0, 1, 0, TE + "fertilizer"), wait(800),
    holds(0, 1, 0, "minecraft:wheat_seeds", "==0"), holds(0, 1, 0, TE + "fertilizer", "==0"),
    holds(1, 0, 0, "minecraft:wheat", "==1"), holds(0, -1, 0, "minecraft:wheat_seeds", ">=1"))
add("pulverizer", "the top side is input",
    put(0, 0, 0, "pulverizer"), SIDE_HOPPERS, power(), insert(0, 1, 0, LAMP), wait(400),
    sees(0, 0, 0, r"sides\W+3,1,2,2,2,2"), holds(1, 0, 0, "minecraft:glowstone_dust", "==4"),
    holds(1, 0, 0, REDSTONE, "==0"), holds(0, -1, 0, REDSTONE, "==4"))
add("sawmill", "input and output sides",
    put(0, 0, 0, "sawmill"), SIDE_HOPPERS, power(), insert(0, 1, 0, LOG), wait(300),
    sees(0, 0, 0, r"sides\W+3,1,2,2,2,2"), holds(1, 0, 0, "minecraft:oak_planks", "==6"),
    holds(0, -1, 0, TE + "sawdust", "==1"))
add("sawdust", "the sawmill's output",
    put(0, 0, 0, "sawmill", Items=items(LOG)), power(), wait(300),
    cmd("execute if items block {x} {y} {z} container.* #c:dusts/wood", expect="Test passed"))
add("smelter", "input sides take",
    put(0, 0, 0, "smelter", Items=items(None, None, None, None, COBBLE)), SIDE_HOPPERS, power(),
    insert(0, 1, 0, COBBLE, 2), insert(0, 1, 0, SAND), wait(400),
    holds(0, 1, 0, COBBLE, "==0"), holds(0, 1, 0, SAND, "==0"), holds(1, 0, 0, "minecraft:stone_bricks", "==1"),
    holds(0, -1, 0, TE + "slag", "==1"), holds(0, -1, 0, COBBLE, "==1"))
add("transposer", "input sides fill",
    put(0, 0, 0, "transposer", fluids=water(1000)), put(0, 1, 0, HOPPER), put(1, 0, 0, HOPPER), power(),
    insert(0, 1, 0, COBBLE), wait(500), holds(0, 1, 0, COBBLE, "==0"), holds(1, 0, 0, MOSSY, "==1"))

# Both directions with a redstone bucket: filled from the tank, then (mode button) emptied into it.
add("transposer", "fill mode",
    put(0, 0, 0, "transposer", fluids=water(2000, TE + "redstone")), power(), merge_items(0, "minecraft:bucket"), wait(200),
    in_slot(2, TE + "redstone_bucket"), sees(0, 0, 0, r"redstone\D{0,20}1000\b"),
    merge_items(0), press([126, 57]), merge_items(0, TE + "redstone_bucket"), wait(200),
    in_slot(2, "minecraft:bucket"), sees(0, 0, 0, r"redstone\D{0,20}2000\b"))

add("crucible", "input sides fill",
    put(0, 0, 0, "crucible"), put(1, 0, 0, "tank_basic"), put(0, 1, 0, HOPPER), insert(0, 1, 0, "minecraft:blaze_rod"),
    wait(40), holds(0, 1, 0, "minecraft:blaze_rod", "==0"), in_slot(0, "minecraft:blaze_rod"),
    frozen([merge_fluids(("minecraft:lava", 4000))], 4, sees(0, 0, 0, r"lava\D{0,20}2000\b")))
# An accumulator gives water out of every side: one above a precipitator (an input side) fills it, one beside another
# (an item side) does not.
add("precipitator", "accepts water",
    put(0, 0, 0, "precipitator"), put(3, 0, 0, "precipitator"), put(0, 1, 0, "accumulator", fluids=water(4000)),
    put(2, 0, 0, "accumulator", fluids=water(4000)), wait(20), sees(0, 0, 0, r"water\D{0,20}[1-9]"),
    cmd("data get block {x} {y} {z} fluids", (3, 0, 0), expect=r"^(?![\s\S]*Amount: [1-9])"))


def nether(line, expect=None):
    return cmd(f"execute in minecraft:the_nether {line}", expect=expect)


HAS_WATER = 'data block {x} %s {z} fluids[{Fluid:"minecraft:water"}]'
add("accumulator", "does not fill",
    put(0, 0, 0, "accumulator"), put(1, 0, 0, "minecraft:water"), put(-1, 0, 0, "minecraft:water"),
    nether("run forceload add {x} {z}"), wait(20),
    nether("run setblock {x} 100 {z} thermal_rustpansion:accumulator"),
    nether("positioned {x} 100 {z} run setblock ~1 ~ ~ minecraft:water"),
    nether("positioned {x} 100 {z} run setblock ~-1 ~ ~ minecraft:water"), wait(60),
    cmd("execute if " + HAS_WATER % "{y}", expect="Test passed"),
    nether("if block {x} 100 {z} thermal_rustpansion:accumulator", "Test passed"),
    nether("unless " + HAS_WATER % "100", "Test passed"),
    nether("positioned {x} 100 {z} run setblock ~1 ~ ~ minecraft:air"),
    nether("positioned {x} 100 {z} run setblock ~-1 ~ ~ minecraft:air"),
    nether("run setblock {x} 100 {z} minecraft:air"), nether("run forceload remove {x} {z}"))
