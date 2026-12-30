"""The plates: placing and aiming, the recipes, what each does to an entity on it, its screen (a sneaking
multimeter; 176x100, 284x166 for the teleport plate with its tab; rects in hooks/src/glue/plates.rs) and its RF."""

from gen_steps import holds, items, put, saved, sees, test, wait
from scenarios.buttons import attr
from scenarios.linked import CLOSE, SNEAK, STAND, STRANGER, cmd, held_data

MOD = "thermal_rustpansion"
METER = f"{MOD}:multimeter"
WRENCH = f"{MOD}:wrench"
CREATIVE = f"{MOD}:cell_creative"
FRAME, SIGNAL, IMPULSE, TRANSLOCATE, CHARGE, EXCURSION, TELEPORT = (
    f"{MOD}:plate_{n}" for n in ("frame", "signal", "impulse", "translocate", "charge", "excursion", "teleport"))
AIR_SIGNAL = f"{MOD}:air_signal"
AIR_FORCE = f"{MOD}:air_force"
THIN = "a thin plate"
AIMS = "aims up when placed"

# Screen points (button centres).
DIST_DOWN = [17, 73]
REDSTONE = [144, 73]
CHARGE_ITEMS = [130, 46]
EX_DIST_DOWN = [53, 73]
INTENSITY_UP = [33, 73]
# The teleport plate's: the box of its name, the check, the cross, the plus and the list's first line.
NAME, SET, CLEAR_OWN, GO, LINE = [60, 32], [141, 32], [161, 32], [147, 62], [40, 78]
TELEPORT_SCREEN = (284, 166)
CHARGE_ACCESS = [127, 74]


def floor(x, z=0, block="minecraft:stone"):
    return put(x, -1, z, block)


def state(x, y, z, block, props):
    return cmd(f"execute if block {{x}} {{y}} {{z}} {block}[{props}]", (x, y, z))


def summon(kind, x, y, z, nbt="{NoAI:1b}"):
    return {"ctl": ["command", f"execute positioned {{x}} {{y}} {{z}} run summon {kind} ~0.5 ~ ~0.5 {nbt}"],
            "at": [x, y, z]}


def pig(x, y=0, z=0):
    return summon("minecraft:pig", x, y, z)


def there(x, y, z, kind="minecraft:pig", found=True):
    return cmd(f"execute positioned {{x}} {{y}} {{z}} {'if' if found else 'unless'} entity @e[type={kind},dx=0,dy=0,dz=0]",
               (x, y, z))


CLEAR = [{"command": "kill @e[type=minecraft:pig,distance=..24]"},
         {"command": "kill @e[type=minecraft:item,distance=..24]"}]


def config(x, y, z, *clicks, size=(176, 100)):
    """Sneaks with the multimeter on the plate, presses the buttons (a text is typed) and closes the screen."""
    steps = [{"give": METER, "count": 1}, {"hold": METER}, SNEAK, {"use": METER, "on": [x, y, z], "keep": True}, STAND,
             wait(5)]
    for click in clicks:
        typed = isinstance(click, str)
        steps += [{"ctl": ["type", click]} if typed else {"click_at": click, "size": list(size)}, wait(3)]
    return steps + [CLOSE, wait(3)]


def named(x, name, *clicks):
    """Gives the teleport plate at `x` a name (and with it the first free channel), then presses the buttons."""
    return config(x, 0, 0, NAME, name, SET, *clicks, size=TELEPORT_SCREEN)


def broken(*xs):
    """Breaks the teleport plates by hand, so their channels are free for the next scenario."""
    return [[{"break": [x, 0, 0]}, wait(5)] for x in xs]


def still(block):
    """The plate on the floor with its movement off: no push, or a redstone control that waits for a signal."""
    if block not in (IMPULSE, TRANSLOCATE):
        return []
    return put(0, 0, 0, f"{block}[facing=up,aim=up]", state=saved({"intensity": 0, "redstone": "High"}))


def thin(block):
    """Placed on the floor it faces up, is 1/16 high and lets a pig stand in its space on the floor under it."""
    name = block.split(":")[1]
    return test(f"{name}: a thin plate on the clicked face with no collision", 2, attr(name, THIN),
                *CLEAR, floor(0), {"use": block, "on": [0, -1, 0], "face": "up"}, wait(5),
                state(0, 0, 0, block, "facing=up"), still(block),
                summon("minecraft:pig", 0, 0, 0, "{}"), wait(20),
                cmd("execute positioned {x} {y} {z} if entity @e[type=minecraft:pig,distance=..2,nbt={OnGround:1b}]"),
                *CLEAR)


def aims(block):
    name = block.split(":")[1]
    return test(f"{name}: a click in the middle aims up and a wrench steps the direction", 2, attr(name, AIMS),
                floor(0), {"use": block, "on": [0, -1, 0], "face": "up"}, wait(5), state(0, 0, 0, block, "aim=up"),
                put(0, 0, 0, f"{block}[facing=up,aim=up]"), {"give": WRENCH, "count": 1}, {"hold": WRENCH}, {"use": WRENCH, "on": [0, 0, 0], "face": "up"}, wait(5),
                state(0, 0, 0, block, "aim=north"), state(0, 0, 0, block, "facing=up"))


def keeps(block, *steps, reads, also=()):
    """What its screen set is there after its chunk reloads from disk."""
    name = block.split(":")[1]
    return test(f"{name}: keeps its settings when its chunk reloads", 5, [], floor(0), put(0, 0, 0, f"{block}[facing=up]"),
                *steps, [sees(0, 0, 0, text) for text in reads], {"reload_chunk": True}, wait(5),
                [sees(0, 0, 0, text) for text in reads], broken(0, *also) if block == TELEPORT else [])


SCENARIOS = {
    "air_signal": [
        test("air_signal: powers a lamp beside it and goes with its plate", 3, attr("air_signal", "air "),
             *CLEAR, floor(0), put(0, 0, 0, f"{SIGNAL}[facing=up]"), put(1, 16, 0, "minecraft:redstone_lamp"), pig(0),
             wait(10), state(1, 16, 0, "minecraft:redstone_lamp", "lit=true"),
             put(0, 0, 0, "minecraft:air"), wait(5), cmd("execute if block {x} {y} {z} minecraft:air", (0, 16, 0)), *CLEAR),
    ],
    "air_force": [
        test("air_force: the beam lets things through and goes with its plate", 3, attr("air_force", "air "),
             *CLEAR, floor(0), put(0, 0, 0, f"{EXCURSION}[facing=up]"), put(1, 0, 0, CREATIVE), wait(40),
             state(0, 3, 0, AIR_FORCE, "facing=up"), put(0, 0, 0, "minecraft:air"), wait(5),
             cmd("execute if block {x} {y} {z} minecraft:air", (0, 3, 0))),
    ],
    "multimeter": [
        test("multimeter: a sneaking click on a signalum plate opens its settings", 2,
             attr("multimeter", "sneak right-click a config block"),
             floor(0), put(0, 0, 0, f"{SIGNAL}[facing=up]"), config(0, 0, 0, DIST_DOWN),
             sees(0, 0, 0, r"distance\W+14\b")),
    ],
    "plate_frame": [
        thin(FRAME),
        test("plate_frame: crafted from signalum ingots, invar ingots and hardened glass", 2,
             attr("plate_frame", "crafted from"),
             put(0, 0, 0, "minecraft:chest"),
             put(0, 1, 0, "minecraft:crafter[orientation=down_north]", Items=items(
                 f"{MOD}:signalum_ingot", f"{MOD}:hardened_glass", f"{MOD}:signalum_ingot",
                 f"{MOD}:invar_ingot", None, f"{MOD}:invar_ingot",
                 f"{MOD}:signalum_ingot", f"{MOD}:invar_ingot", f"{MOD}:signalum_ingot")),
             wait(4), put(1, 1, 0, "minecraft:redstone_block"), wait(12), holds(0, 0, 0, FRAME)),
    ],
    "plate_signal": [
        keeps(SIGNAL, config(0, 0, 0, DIST_DOWN),
              reads=[r"distance\W+14\b"]),
        thin(SIGNAL), aims(SIGNAL),
        # Default distance 15: the signal stands 16 blocks above a floor plate. It goes 20 ticks after the pig.
        test("plate_signal: a pig on it makes a signal past its distance for its duration", 3,
             attr("plate_signal", "an entity on it"),
             *CLEAR, floor(0), put(0, 0, 0, f"{SIGNAL}[facing=up]"), put(1, 16, 0, "minecraft:redstone_lamp"),
             pig(0), wait(10), state(0, 16, 0, AIR_SIGNAL, "power=15"), state(1, 16, 0, "minecraft:redstone_lamp", "lit=true"),
             *CLEAR, wait(40), cmd("execute if block {x} {y} {z} minecraft:air", (0, 16, 0))),
        test("plate_signal: its screen's distance button moves where the signal is made", 3,
             attr("plate_signal", "its GUI"),
             *CLEAR, floor(0), put(0, 0, 0, f"{SIGNAL}[facing=up]"),
             config(0, 0, 0, DIST_DOWN), pig(0), wait(10), state(0, 15, 0, AIR_SIGNAL, "power=15"), *CLEAR),
    ],
    "plate_impulse": [
        keeps(IMPULSE, config(0, 0, 0, INTENSITY_UP),
              reads=[r"intensity\W+11\b"]),
        thin(IMPULSE), aims(IMPULSE),
        test("plate_impulse: throws a pig up, and landing on it does not hurt", 4, attr("plate_impulse", "throws an entity"),
             *CLEAR, floor(0), floor(2), put(0, 0, 0, f"{IMPULSE}[facing=up,aim=up]"),
             summon("minecraft:pig", 0, 0, 0, '{attributes:[{id:"minecraft:movement_speed",base:0.0d}]}'),  # it stays over the plate
             wait(6), there(0, 0, 0, found=False), wait(200),
             # It lands on the plate over and over; one that falls beside it from half as high is hurt.
             cmd("execute positioned {x} ~ {z} if entity @e[type=minecraft:pig,dx=0,dy=40,dz=0,nbt={Health:10.0f}]"),
             *CLEAR, summon("minecraft:pig", 2, 8, 0, "{}"), wait(40),
             cmd("execute positioned {x} {y} {z} unless entity @e[type=minecraft:pig,distance=..4,nbt={Health:10.0f}]", (2, 0, 0)),
             *CLEAR),
        # Intensity 1.0 by default; ten more (a right click) throws higher than 4 blocks.
        test("plate_impulse: its screen's intensity button makes it throw higher", 3, attr("plate_impulse", "its GUI"),
             *CLEAR, floor(0), put(0, 0, 0, f"{IMPULSE}[facing=up,aim=up]"),
             config(0, 0, 0, INTENSITY_UP), sees(0, 0, 0, r"intensity\W+11\b"), *CLEAR),
    ],
    "plate_translocate": [
        keeps(TRANSLOCATE, config(0, 0, 0, DIST_DOWN, REDSTONE),
              reads=[r"distance\W+15\b", r"redstone\W+Low"]),
        thin(TRANSLOCATE), aims(TRANSLOCATE),
        test("plate_translocate: sends a pig its distance east, and not into a solid block", 4,
             attr("plate_translocate", "teleports an entity"),
             *CLEAR, floor(0), floor(0, 2), floor(16),
             put(0, 0, 2, f"{TRANSLOCATE}[facing=up,aim=east]"), put(16, 0, 2, "minecraft:stone"), pig(0, 0, 2),
             wait(10), there(0, 0, 2),
             put(0, 0, 0, f"{TRANSLOCATE}[facing=up,aim=east]"), pig(0), wait(10), there(16, 0, 0), *CLEAR),
        test("plate_translocate: a dropped item keeps its place in the block it goes to", 4,
             attr("plate_translocate", "teleports an entity"),
             *CLEAR, floor(0), floor(16), put(0, 0, 0, f"{TRANSLOCATE}[facing=up,aim=east]"),
             {"ctl": ["command", "execute positioned {x} {y} {z} run summon minecraft:item ~0.2 ~ ~0.2 "
                      '{Item:{id:"minecraft:stick",count:1},PickupDelay:32767s}'], "at": [0, 0, 0]},
             wait(10), cmd("execute positioned {x} {y} {z} positioned ~0.2 ~ ~0.2 if entity "
                           "@e[type=minecraft:item,distance=..0.2]", (16, 0, 0)), *CLEAR),
        test("plate_translocate: its screen sets the distance and the redstone control", 3,
             attr("plate_translocate", "its GUI"),
             floor(0), put(0, 0, 0, f"{TRANSLOCATE}[facing=up]"), config(0, 0, 0, DIST_DOWN, REDSTONE),
             sees(0, 0, 0, r"distance\W+15\b"), sees(0, 0, 0, r"redstone\W+Low")),
    ],
    "plate_charge": [
        keeps(CHARGE, config(0, 0, 0, CHARGE_ITEMS, CHARGE_ACCESS),
              reads=[r"charge_items\W+false", r"access\W+Friends"]),
        thin(CHARGE),
        test("plate_charge: upgraded from a signalum plate", 2, attr("plate_charge", "upgraded from"),
             put(0, 0, 0, "minecraft:chest"),
             put(0, 1, 0, "minecraft:crafter[orientation=down_north]", Items=items(
                 f"{MOD}:electrum_ingot", "minecraft:diamond", f"{MOD}:electrum_ingot",
                 f"{MOD}:power_coil_silver", SIGNAL, f"{MOD}:power_coil_silver",
                 f"{MOD}:electrum_ingot", f"{MOD}:power_coil_gold", f"{MOD}:electrum_ingot")),
             wait(4), put(1, 1, 0, "minecraft:redstone_block"), wait(12), holds(0, 0, 0, CHARGE)),
        test("plate_charge: takes RF from a neighbour into its buffer", 3, attr("plate_charge", "takes RF"),
             put(0, 0, 0, f"{CHARGE}[facing=up]"), put(1, 0, 0, CREATIVE), wait(100),
             sees(0, 0, 0, r"energy\W+80000\b")),
        test("plate_charge: charges a dropped RF item and one a mob holds", 4, attr("plate_charge", "charges the held"),
             *CLEAR, floor(0), floor(2), put(0, 0, 0, f"{CHARGE}[facing=up]"), put(1, 0, 0, CREATIVE),
             put(2, 0, 0, f"{CHARGE}[facing=up]"), put(3, 0, 0, CREATIVE), wait(20),
             summon("minecraft:item", 0, 0, 0, f'{{Item:{{id:"{MOD}:capacitor_basic",count:1}},PickupDelay:32767s}}'),
             summon("minecraft:armor_stand", 2, 0, 0,
                    f'{{equipment:{{mainhand:{{id:"{MOD}:capacitor_basic",count:1}}}}}}'),
             wait(20),
             cmd('data get entity @e[type=minecraft:item,limit=1,distance=..8] Item.components."minecraft:custom_data".energy',
                 expect=r"\d"),
             cmd('data get entity @e[type=minecraft:armor_stand,limit=1,distance=..8] equipment.mainhand.components."minecraft:custom_data".energy',
                 expect=r"\d"),
             {"command": "kill @e[type=minecraft:armor_stand,distance=..16]"}, *CLEAR),
        test("plate_charge: a private plate charges only what its owner holds", 4, attr("plate_charge", "a private one"),
             *CLEAR, floor(0), put(0, 0, 0, f"{CHARGE}[facing=up]"),
             config(0, 0, 0, CHARGE_ACCESS, CHARGE_ACCESS), sees(0, 0, 0, r"access\W+Private"),
             put(1, 0, 0, CREATIVE), wait(20),
             summon("minecraft:armor_stand", 0, 0, 0,
                    f'{{equipment:{{mainhand:{{id:"{MOD}:capacitor_basic",count:1}}}}}}'),
             wait(20),
             cmd("execute if data entity @e[type=minecraft:armor_stand,limit=1,distance=..8] equipment.mainhand.id"),
             cmd("execute unless data entity @e[type=minecraft:armor_stand,limit=1,distance=..8] "
                 'equipment.mainhand.components."minecraft:custom_data".energy'),
             {"command": "kill @e[type=minecraft:armor_stand,distance=..16]"}, *CLEAR),
        test("plate_charge: a stranger's plate for friends charges nothing of the player's, the player's own does", 4,
             attr("plate_charge", "one for friends"),
             *CLEAR, floor(0), floor(3), put(1, 0, 0, CREATIVE), put(4, 0, 0, CREATIVE),
             put(0, 0, 0, f"{CHARGE}[facing=up]", state=saved({"owner": STRANGER, "access": "Friends", "charge_items": True})),
             {"use": CHARGE, "on": [3, -1, 0], "face": "up"}, wait(5), config(3, 0, 0, CHARGE_ACCESS),
             sees(3, 0, 0, r"access\W+Friends"), {"command": "clear"},
             {"give": f"{MOD}:capacitor_basic", "count": 1}, {"hold": f"{MOD}:capacitor_basic"},
             {"tp": [0, 0, 0]}, wait(30), held_data("energy", False),
             {"tp": [3, 0, 0]}, wait(30), held_data("energy", True)),
        test("plate_charge: its screen turns the charging of dropped items off", 3, attr("plate_charge", "its GUI"),
             floor(0), put(0, 0, 0, f"{CHARGE}[facing=up]"), config(0, 0, 0, CHARGE_ITEMS),
             sees(0, 0, 0, r"charge_items\W+false")),
    ],
    "plate_excursion": [
        keeps(EXCURSION, config(0, 0, 0, EX_DIST_DOWN),
              reads=[r"distance\W+23\b"]),
        thin(EXCURSION),
        test("plate_excursion: upgraded from an impulse plate", 2, attr("plate_excursion", "upgraded from"),
             put(0, 0, 0, "minecraft:chest"),
             put(0, 1, 0, "minecraft:crafter[orientation=down_north]", Items=items(
                 f"{MOD}:signalum_ingot", "minecraft:quartz_block", f"{MOD}:signalum_ingot",
                 "minecraft:quartz_block", IMPULSE, "minecraft:quartz_block",
                 f"{MOD}:signalum_ingot", f"{MOD}:power_coil_gold", f"{MOD}:signalum_ingot")),
             wait(4), put(1, 1, 0, "minecraft:redstone_block"), wait(12), holds(0, 0, 0, EXCURSION)),
        test("plate_excursion: a beam carries a pig up and ends at a block", 4, attr("plate_excursion", "makes a beam"),
             *CLEAR, floor(0), put(0, 6, 0, "minecraft:stone"), put(0, 0, 0, f"{EXCURSION}[facing=up]"),
             put(1, 0, 0, CREATIVE), wait(40), state(0, 5, 0, AIR_FORCE, "facing=up"),
             state(0, 6, 0, "minecraft:stone", ""), cmd("execute if block {x} {y} {z} minecraft:air", (0, 7, 0)),
             pig(0), wait(80), there(0, 0, 0, found=False), *CLEAR),
        test("plate_excursion: a redstone signal under High control missing turns the beam to pull", 4,
             attr("plate_excursion", "the beam pulls"),
             floor(0), put(0, 0, 0, f"{EXCURSION}[facing=up]"), put(1, 0, 0, CREATIVE), config(0, 0, 0, REDSTONE, REDSTONE),
             wait(40), state(0, 3, 0, AIR_FORCE, "facing=down")),
        test("plate_excursion: holds 200000 RF", 3, attr("plate_excursion", "holds 200000"),
             floor(0), put(0, 1, 0, "minecraft:stone"), put(0, 0, 0, f"{EXCURSION}[facing=up]"),
             put(1, 0, 0, CREATIVE), wait(100), sees(0, 0, 0, r"energy\W+200000\b")),
        test("plate_excursion: its screen's distance button shortens the beam", 3, attr("plate_excursion", "its GUI"),
             floor(0), put(0, 0, 0, f"{EXCURSION}[facing=up]"), put(1, 0, 0, CREATIVE), config(0, 0, 0, EX_DIST_DOWN),
             wait(40), state(0, 23, 0, AIR_FORCE, "facing=up"),
             cmd("execute if block {x} {y} {z} minecraft:air", (0, 24, 0))),
    ],
    "plate_teleport": [
        # The other plate is the only line of its list.
        keeps(TELEPORT, floor(3), put(3, 0, 0, f"{TELEPORT}[facing=up]"), named(3, "There"), named(0, "Here", LINE, GO),
              reads=[r"frequency\W+\d", r"name\W+Here", r"destination\W+\d"], also=[3]),
        thin(TELEPORT),
        test("plate_teleport: upgraded from a translocation plate", 2, attr("plate_teleport", "upgraded from"),
             put(0, 0, 0, "minecraft:chest"),
             put(0, 1, 0, "minecraft:crafter[orientation=down_north]", Items=items(
                 f"{MOD}:enderium_ingot", f"{MOD}:bronze_ingot", f"{MOD}:enderium_ingot",
                 f"{MOD}:bronze_ingot", TRANSLOCATE, f"{MOD}:bronze_ingot",
                 f"{MOD}:enderium_ingot", f"{MOD}:cell_hardened", f"{MOD}:enderium_ingot")),
             wait(4), put(1, 1, 0, "minecraft:redstone_block"), wait(12), holds(0, 0, 0, TELEPORT)),
        # The second plate has the only channel; the first sends there after 130 ticks.
        test("plate_teleport: after 130 ticks sends a pig to the plate of its destination", 4,
             attr("plate_teleport", "after standing"),
             *CLEAR, floor(0), floor(3), put(0, 0, 0, f"{TELEPORT}[facing=up]"), put(3, 0, 0, f"{TELEPORT}[facing=up]"),
             put(-1, 0, 0, CREATIVE),
             named(3, "There"), config(0, 0, 0, LINE, GO, size=TELEPORT_SCREEN),
             pig(0), wait(60), there(0, 0, 0), wait(100), there(3, 0, 0), *CLEAR, broken(0, 3)),
        # The plate it comes to is linked back: it stays there, however long it stands on it.
        test("plate_teleport: does not send back what stands on the plate it came to", 4,
             attr("plate_teleport", "what it sent"),
             *CLEAR, floor(0), floor(3), put(0, 0, 0, f"{TELEPORT}[facing=up]"), put(3, 0, 0, f"{TELEPORT}[facing=up]"),
             put(-1, 0, 0, CREATIVE), put(4, 0, 0, CREATIVE),
             named(0, "Here"), named(3, "There", LINE, GO), config(0, 0, 0, LINE, GO, size=TELEPORT_SCREEN),
             sees(0, 0, 0, r"destination\W+\d"), sees(3, 0, 0, r"destination\W+\d"),
             pig(0), wait(170), there(3, 0, 0), wait(300), there(3, 0, 0), *CLEAR, broken(0, 3)),
        test("plate_teleport: holds 2000000 RF", 3, attr("plate_teleport", "holds 2000000"),
             put(0, 0, 0, f"{TELEPORT}[facing=up]"), put(1, 0, 0, CREATIVE), wait(100),
             sees(0, 0, 0, r"energy\W+[1-9]\d{4,}\b")),
        # The list has the other plate alone, never its own; a broken plate leaves it.
        test("plate_teleport: its screen names it, lists the other plates and sets where it sends", 3,
             attr("plate_teleport", "its GUI"),
             floor(0), floor(3), put(0, 0, 0, f"{TELEPORT}[facing=up]"), put(3, 0, 0, f"{TELEPORT}[facing=up]"),
             named(0, "Here", LINE, GO), sees(0, 0, 0, r"frequency\W+\d"), sees(0, 0, 0, r"destination\W+null"),
             named(3, "There", LINE, GO), sees(3, 0, 0, r"name\W+There"), sees(3, 0, 0, r"destination\W+\d"),
             config(3, 0, 0, CLEAR_OWN, size=TELEPORT_SCREEN), sees(3, 0, 0, r"frequency\W+null"),
             config(0, 0, 0, LINE, GO, size=TELEPORT_SCREEN), sees(0, 0, 0, r"destination\W+null"), broken(0, 3)),
    ],
}
