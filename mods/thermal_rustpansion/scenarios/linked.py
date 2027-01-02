"""The tesseract, the cyclic assembler and the two diagrams. A tesseract or an assembler is placed with its saved
state (JSON text), a diagram carries its data as custom data, and a schematic's window is clicked as any menu."""

import json

from gen_steps import keeps, put, saved, sees, test, wait, water
from scenarios.buttons import (TESSERACT_ACCESS, TESSERACT_ADD, TESSERACT_CLEAR, TESSERACT_ENERGY, TESSERACT_FLUIDS,
                               TESSERACT_ITEMS, TESSERACT_LINE, TESSERACT_NAME, TESSERACT_NUMBER, TESSERACT_REDSTONE,
                               TESSERACT_REMOVE, TESSERACT_SCREEN, TESSERACT_SET, dial, press, tune)
from scenarios.links import ACCUMULATOR, CELL, CREATIVE, HOPPER, TANK, attr

MOD = "thermal_rustpansion"
TESSERACT = f"{MOD}:tesseract"
ASSEMBLER = f"{MOD}:assembler"
SCHEMATIC = f"{MOD}:diagram_schematic"
REDPRINT = f"{MOD}:diagram_redprint"
FURNACE = f"{MOD}:furnace"
PULVERIZER = f"{MOD}:pulverizer"
COBBLE = "minecraft:cobblestone"
POWER = "minecraft:redstone_block"
CLOSE = {"ctl": ["close"]}
SNEAK = [{"ctl": ["key", "shift", "down"]}, wait(3)]
STAND = [{"ctl": ["key", "shift", "up"]}, wait(3)]
# An owner who is not the player.
STRANGER = "0" * 31 + "1"
# Nothing's screen is open.
NO_SCREEN = {"ctl": ["state"], "expect": r'^(?!.*"screen": "(?:container|station)")'}
SIDE_UP_BUTTON = [86, 77]
ACCEPT = [135, 44]


def tess(x, y, z, frequency=None, energy="Recv", fluid="Recv", item="Recv", owner="", access="Public"):
    """A tesseract with this frequency and these channel modes, public and without an owner unless they are given."""
    trackers = {f"{kind}_{end}": 0 for kind in ("energy", "fluid", "item") for end in ("adjacent", "remote")}
    return put(x, y, z, TESSERACT, state=saved({
        "owner": owner, "access": access, "frequency": frequency, "energy_mode": energy, "fluid_mode": fluid,
        "item_mode": item, "redstone": "Low", "powered": False, "item_buffer": None, "trackers": trackers}))


def cmd(line, at=(0, 0, 0), expect="Test passed", save=None):
    step = {"ctl": ["command", line], "at": list(at)}
    if save:
        step["save"] = save
    else:
        step["expect"] = expect
    return step


def held_data(key, there):
    """The held stack has (or has not) the custom data entry `key`."""
    word = "if" if there else "unless"
    return cmd(f'execute {word} data entity @p SelectedItem.components."minecraft:custom_data".{key}')


def hold(item, stack=None):
    return [{"give": stack or item, "count": 1}, {"hold": item}]


def empty_slots(at, first, last, there=False):
    word = "if" if there else "unless"
    return [cmd(f"execute {word} items block {{x}} {{y}} {{z}} container.{slot} *", at)
            for slot in (first, last)]


# The assembler.
def schematic_stack(cells, output, count):
    """A schematic's custom data text: `cells` is {grid index: (item, fluid, mb)}."""
    grid = [None] * 9
    for index, (item, fluid, mb) in cells.items():
        grid[index] = {"item": item, "ore": None, "fluid": fluid, "mb": mb}
    return saved({"cells": grid, "output": {"item": output, "count": count}})


def assembler(x, y, z, stacks, rf=0, sides=(1, 1, 2, 2, 2, 2), tank=0):
    """An assembler holding `stacks` ({slot: (item, count[, custom data text])}), `rf` RF and these side states."""
    entries = []
    for slot, (item, count, *text) in sorted(stacks.items()):
        extra = f',components:{{"minecraft:custom_data":{{schematic:{text[0]}}}}}' if text else ""
        entries.append(f'{{Slot:{slot}b,id:"{item}",count:{count}{extra}}}')
    state = {"energy": {"stored_rf": rf, "capacity_rf": 24000, "max_receive_rf": 200, "max_extract_rf": 200},
             "inventory": {"slots": [None] * 21}, "tank": {"capacity_mb": 10000, "contents": None},
             "sides": list(sides)}
    nbt = {"Items": "[" + ",".join(entries) + "]", "state": saved(state)}
    if tank:
        nbt["fluids"] = water(tank)
    return put(x, y, z, ASSEMBLER, **nbt)


def full(first, last):
    return {slot: (COBBLE, 64) for slot in range(first, last + 1)}


CLAY = schematic_stack({0: (f"{MOD}:slag", None, 0), 1: (f"{MOD}:slag", None, 0), 3: ("minecraft:dirt", None, 0),
                        4: ("minecraft:water_bucket", "minecraft:water", 1000)}, "minecraft:clay_ball", 4)
# Up takes row 1 (state 3), north row 2 (state 4), south and down give the output (state 2), west all (state 1).
SIDES = (2, 3, 4, 2, 1, 2)


def feeder(x, y, z, facing="down"):
    return put(x, y, z, f"{HOPPER}[facing={facing}]", Items=f'[{{Slot:0b,id:"minecraft:dirt",count:1}}]')


def landed(at, slot):
    return cmd(f"execute if items block {{x}} {{y}} {{z}} container.{slot} minecraft:dirt", at)


ASSEMBLER_TESTS = [
    # 30 RF pays one craft of 20 and not a second, with ingredients for two; dirt sits in the last buffer slot.
    test("assembler crafts clay from buffer slots 3 to 20 and its water for 20 RF", 3,
         attr("assembler", "crafts the schematic"),
         assembler(0, 0, 0, {0: (SCHEMATIC, 1, CLAY), 3: (f"{MOD}:slag", 4), 20: ("minecraft:dirt", 2)},
                   rf=30, tank=3000),
         wait(20), {"expect_container": [0, 0, 0, "minecraft:clay_ball", "==4"]},
         {"expect_container": [0, 0, 0, f"{MOD}:slag", "==2"]}, {"expect_container": [0, 0, 0, "minecraft:dirt", "==1"]},
         sees(0, 0, 0, r"stored_rf\W+10\b"), sees(0, 0, 0, r"Amount\W+2000\D")),
    # The log is picked up from the hotbar onto the cursor and copied into the grid's first cell.
    test("assembler's schematic takes the 3x3 grid only when Accept is pressed", 2,
         attr("assembler", "writing the 3x3 grid"),
         hold(SCHEMATIC), {"give": "minecraft:oak_log", "count": 1}, {"use_item": 0.2}, wait(8),
         {"click_slot": 1}, wait(3), {"click_slot": 300}, wait(5), held_data("schematic", False),
         {"click_at": ACCEPT, "size": [176, 166]}, wait(5), {"click_slot": 1}, CLOSE, wait(3),
         cmd("data get entity @p SelectedItem", expect="minecraft:oak_planks")),
    test("assembler's sides take row 1, row 2 or the whole buffer, and give only the output slot", 6,
         attr("assembler", "buffer sides take"),
         # state 3 from above: row 1, and nothing into row 2 once row 1 is full
         assembler(0, 0, 0, {}, sides=SIDES), feeder(0, 1, 0),
         assembler(2, 0, 0, full(3, 11), sides=SIDES), feeder(2, 1, 0),
         # state 4 from the north: row 2
         assembler(4, 0, 0, {}, sides=SIDES), feeder(4, 0, -1, "south"),
         # state 1 from the west: past rows 1 and 2 to the last slot
         assembler(7, 0, 0, full(3, 19), sides=SIDES), feeder(6, 0, 0, "east"),
         # state 2 below: the output slot leaves, the buffer stays
         put(9, 0, 0, HOPPER),
         assembler(9, 1, 0, {1: ("minecraft:oak_planks", 1), 3: (COBBLE, 1)}, sides=SIDES),
         wait(30), landed((0, 0, 0), 3), landed((4, 0, 0), 12), landed((7, 0, 0), 20),
         {"expect_container": [2, 1, 0, "minecraft:dirt", "==1"]}, empty_slots((2, 0, 0), 12, 20),
         {"expect_container": [9, 0, 0, "minecraft:oak_planks", "==1"]},
         {"expect_container": [9, 0, 0, COBBLE, "==0"]}, {"expect_container": [9, 1, 0, COBBLE, "==1"]}),
    # Its schematic (as data), its buffer, tank and RF: with nothing to make it changes none of them by itself.
    keeps("the assembler's schematic, buffer, water and RF",
          assembler(0, 0, 0, {0: (SCHEMATIC, 1, CLAY), 5: (COBBLE, 7), 20: ("minecraft:dirt", 2)}, rf=12000, tank=3000),
          seen=[r"stored_rf\W+12000\D", r"Amount\W+3000\D", r"diagram_schematic", r"cobblestone"]),
]


# The diagrams.
def up_side(x, name):
    return cmd("data get block {x} {y} {z} state", (x, 0, 0), save={"name": name, "regex": r"sides\W+\d+\W+(\d+)"})


def click(x, item=REDPRINT):
    return [{"use": item, "on": [x, 0, 0], "keep": True}, wait(5)]


REDPRINT_TESTS = [
    # A has its top side changed; B (same machine) takes it by paste, C (another machine) keeps its own.
    test("redprint copies a furnace by sneak right-click and pastes it onto a furnace only", 2,
         attr("diagram_redprint", "sneak right-click on a data tile"),
         put(0, 0, 0, FURNACE), put(2, 0, 0, FURNACE), put(4, 0, 0, PULVERIZER),
         press(0, 0, 0, SIDE_UP_BUTTON),
         up_side(0, "a"), up_side(2, "b"), up_side(4, "c"), {"expect_value": "$a != $b"},
         hold(REDPRINT), SNEAK, click(0), STAND, held_data("redprint", True),
         click(2), click(4), up_side(2, "pasted"), up_side(4, "other"),
         {"expect_value": "$pasted == $a"}, {"expect_value": "$other == $c"}),
    test("redprint's data is cleared by a sneaking right-click in the air", 2,
         attr("diagram_redprint", "sneak right-click clears"),
         put(0, 0, 0, FURNACE), hold(REDPRINT), click(0), held_data("redprint", True),
         {"remove": [0, 0, 0]}, SNEAK, {"use_item": 0.2}, wait(5), STAND, held_data("redprint", False)),
]

SCHEMATIC_TESTS = [
    test("schematic's recipe is cleared by a sneaking right-click in the air", 2,
         attr("diagram_schematic", "sneak right-click clears"),
         hold(SCHEMATIC, f"{SCHEMATIC}[custom_data={{schematic:{CLAY}}}]"), held_data("schematic", True),
         SNEAK, {"use_item": 0.2}, wait(5), STAND, held_data("schematic", False)),
]


# The tesseract.
def pair(x, frequency, send, recv):
    """A sender fed by a creative cell, and a receiver three blocks south with a basic cell behind it."""
    return [tess(x, 0, 0, frequency, energy=send), tess(x, 0, 3, frequency, energy=recv), put(x, 0, 4, CELL),
            put(x, 0, 1, CREATIVE)]


def hand(stack=TESSERACT):
    return {"use": stack, "on": [0, -1, 0]}


def tab(at, right=False):
    return press(0, 0, 0, at, right, TESSERACT_SCREEN)


KEPT = json.dumps([7, "Send", "Blocked", "SendRecv"], separators=(",", ":"))
HELD = [r"frequency\W+7\b", r"energy_mode\W+Send\b", r"fluid_mode\W+Blocked\b", r"item_mode\W+SendRecv\b"]

TESSERACT_TESTS = [
    test("tesseract's buttons step each channel through send, receive, both and blocked, and RF follows", 4,
         attr("tesseract", "each channel is set"),
         # every channel starts at receive: one press is both, two blocked, three send, a right press send
         tess(0, 0, 0), tab(TESSERACT_ITEMS), sees(0, 0, 0, r"item_mode\W+SendRecv\b"),
         tab(TESSERACT_ITEMS), sees(0, 0, 0, r"item_mode\W+Blocked\b"),
         tab(TESSERACT_ITEMS), sees(0, 0, 0, r"item_mode\W+Send\b"),
         tab(TESSERACT_ITEMS), sees(0, 0, 0, r"item_mode\W+Recv\b"),
         tab(TESSERACT_FLUIDS, right=True), sees(0, 0, 0, r"fluid_mode\W+Send\b"), {"remove": [0, 0, 0]},
         pair(0, 11, "Send", "Recv"), pair(3, 12, "SendRecv", "SendRecv"), pair(6, 13, "Blocked", "Recv"),
         pair(9, 14, "Recv", "Recv"), pair(12, 15, "Send", "Send"), pair(15, 16, "Send", "Blocked"),
         wait(30), sees(0, 0, 4, r"stored_rf\W+[1-9]"), sees(3, 0, 4, r"stored_rf\W+[1-9]"),
         *[sees(x, 0, 4, r"stored_rf\W+0\b") for x in (6, 9, 12, 15)], area=[18, 8]),
    test("tesseract's frequency is typed, 0 to 999, and the cross clears it, whatever its access", 2,
         attr("tesseract", "the frequency (0-999) is typed"),
         # the box takes three digits
         tess(0, 0, 0), tune(0, 0, 0, "9998"), sees(0, 0, 0, r"frequency\W+999\b"),
         tune(0, 0, 0, "0"), sees(0, 0, 0, r"frequency\W+0\b"),
         dial(0, 0, 0, TESSERACT_CLEAR), sees(0, 0, 0, r"frequency\W+null"),
         # placed by the player, so its owner: friends, then private
         {"remove": [0, 0, 0]}, hand(), wait(5), tab(TESSERACT_ACCESS), sees(0, 0, 0, r"access\W+Friends\b"), tune(0, 0, 0, "12"), sees(0, 0, 0, r"frequency\W+12\b"),
         tab(TESSERACT_ACCESS), sees(0, 0, 0, r"access\W+Private\b"), tune(0, 0, 0, "13"), sees(0, 0, 0, r"frequency\W+13\b")),
    test("tesseract's screen names a channel, lists it for the others and forgets it", 2,
         attr("tesseract", "its GUI names channels"),
         tess(0, 0, 0), dial(0, 0, 0, TESSERACT_NUMBER, "7", TESSERACT_NAME, "Homebase", TESSERACT_ADD),
         sees(0, 0, 0, r"frequency\W+null"),
         # the other one takes it from the list's first line
         tess(2, 0, 0), dial(2, 0, 0, TESSERACT_LINE, TESSERACT_SET), sees(2, 0, 0, r"frequency\W+7\b"),
         dial(2, 0, 0, TESSERACT_LINE, TESSERACT_REMOVE, TESSERACT_CLEAR),
         dial(2, 0, 0, TESSERACT_LINE, TESSERACT_SET), sees(2, 0, 0, r"frequency\W+null")),
    test("tesseract's redstone button steps from low to high and to ignored", 2, attr("tesseract", "its GUI sets the redstone"),
         tess(0, 0, 0), tab(TESSERACT_REDSTONE), sees(0, 0, 0, r"redstone\W+High"),
         tab(TESSERACT_REDSTONE), sees(0, 0, 0, r"redstone\W+Disabled")),
    test("tesseract of a stranger opens for nobody but the friends the stranger named", 2,
         attr("tesseract", "one that is not public"),
         tess(0, 0, 0, 5, owner=STRANGER, access="Friends"), {"use": "minecraft:stick", "on": [0, 0, 0], "keep": True}, wait(8),
         NO_SCREEN, sees(0, 0, 0, r"frequency\W+5\b")),
    test("tesseract: /cofh friend adds, lists and removes a player's friends", 2,
         attr("tesseract", "/cofh friend"),
         cmd("cofh friend add Steve_1", expect="Steve_1.{0,8}successfully added to your friends list"),
         cmd("cofh friend add Bad-Name", expect="not a valid username"),
         cmd("cofh friend list", expect="Friends List: .*steve_1"),
         cmd("cofh friend remove STEVE_1", expect="successfully removed from your friends list"),
         cmd("cofh friend remove Steve_1", expect="was not your friend"),
         cmd("cofh friend list", expect="Friends List: (?!.*steve_1)")),
    test("tesseract holds no water or RF when nothing receives it", 3,
         attr("tesseract", "holds no energy"),
         tess(0, 0, 0, 21, fluid="Send"), put(1, 0, 0, ACCUMULATOR, fluids=water(4000)),
         # the control: the same source with a receiver does drain
         tess(0, 0, 3, 22, fluid="Send"), put(1, 0, 3, ACCUMULATOR, fluids=water(4000)),
         tess(4, 0, 3, 22), put(5, 0, 3, TANK),
         tess(8, 0, 0, 23, energy="Send"), put(8, 0, 1, CREATIVE), wait(30),
         {"remove": [8, 0, 1]}, tess(8, 0, 3, 23), put(8, 0, 4, CELL), wait(20),
         sees(1, 0, 0, r"Amount\W+4000\D"), sees(5, 0, 3, r"Amount\W+[1-9]"), sees(8, 0, 4, r"stored_rf\W+0\b"),
         area=[10, 6]),
    test("tesseract takes a hopper's item only with a frequency set and no redstone signal", 6,
         attr("tesseract", "accepts items from a side"),
         tess(0, 0, 0, None, item="Send"), tess(2, 0, 0, 31, item="Send"), put(2, 0, 1, POWER),
         tess(4, 0, 0, 32, item="Send"), wait(5),
         *[put(x, 1, 0, HOPPER, Items=f'[{{Slot:0b,id:"{COBBLE}",count:1}}]') for x in (0, 2, 4)], wait(30),
         {"expect_container": [0, 1, 0, COBBLE, "==1"]}, {"expect_container": [2, 1, 0, COBBLE, "==1"]},
         {"expect_container": [4, 1, 0, COBBLE, "==0"]}, sees(4, 0, 0, "cobblestone")),
    test("tesseract takes its frequency and modes from its item and drops them with it", 2,
         attr("tesseract", "its frequency and channel modes"),
         hand(f"{TESSERACT}[custom_data={{tesseract:'{KEPT}'}}]"), wait(5), [sees(0, 0, 0, text) for text in HELD],
         # creative kept the placed item: clear it, so that only the drop can be in the inventory afterwards
         {"command": "clear"}, {"break": [0, 0, 0]}, {"tp": [0, 0, 0]}, wait(20),
         {"ctl": ["command", "data get entity @s Inventory"],
          "expect": r"\[7\W{1,6}Send\W{1,6}Blocked\W{1,6}SendRecv"}),
    # Placed by hand, so it has an owner.
    test("tesseract keeps its frequency, modes and owner when its chunk reloads", 5, [],
         hand(f"{TESSERACT}[custom_data={{tesseract:'{KEPT}'}}]"), wait(5),
         [sees(0, 0, 0, text) for text in [*HELD, r"owner\W+[0-9a-f]{32}"]], {"reload_chunk": True}, wait(5),
         [sees(0, 0, 0, text) for text in [*HELD, r"owner\W+[0-9a-f]{32}"]]),
]

SCENARIOS = {
    "assembler": ASSEMBLER_TESTS,
    "diagram_redprint": REDPRINT_TESTS,
    "diagram_schematic": SCHEMATIC_TESTS,
    "tesseract": TESSERACT_TESTS,
}
