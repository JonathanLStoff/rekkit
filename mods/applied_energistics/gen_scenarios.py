"""Adds to the contract files of Applied Energistics what a player finds each thing doing, and the scenarios that
prove it; the rest of a file is from gen_contract_blocks.py and gen_contract_items.py.
`python mods/applied_energistics/gen_scenarios.py`"""

import json
from pathlib import Path

MOD = "applied_energistics"
FOLDER = Path(__file__).resolve().parents[2] / "planning" / "mods" / f"{MOD}.contract"
CHEST = "minecraft:chest"
N = "[facing=north]"
DIAMOND, LOG, PLANKS = "minecraft:diamond", "minecraft:oak_log", "minecraft:oak_planks"
COLOURS = ["blue", "black", "white", "brown", "red", "yellow", "green"]


def full(name):
    return name if name.split("[")[0].split("{")[0].count(":") else f"{MOD}:{name}"


def flat(steps):
    steps = [steps] if isinstance(steps, dict) else steps
    return [one for step in steps for one in (flat(step) if isinstance(step, (list, tuple)) else [step])]


def test(level, covers, *steps, area=None):
    made = {"name": f"{covers} ({level})", "level": level, "covers": [covers], "steps": flat(steps)}
    return {**made, "area": area} if area else made


def wait(ticks):
    return {"wait": ticks}


def put(x, y, z, block):
    if "{" in block:  # the harness's own setblock takes no data
        return {"ctl": ["command", f"setblock {{x}} {{y}} {{z}} {full(block)}"], "at": [x, y, z]}
    return {"setblock": [x, y, z, full(block)]}


def give(x, y, z, slot, item, count=1):
    """Puts a stack in a slot of a block."""
    return {"ctl": ["command", f"item replace block {{x}} {{y}} {{z}} container.{slot} with {full(item)} {count}"], "at": [x, y, z]}


def has(x, y, z, item, count=">=1"):
    return {"expect_container": [x, y, z, full(item), count]}


def is_block(x, y, z, regex):
    return {"expect_block": [x, y, z, regex]}


def data(x, y, z, regex):
    return {"expect_data": [x, y, z, regex]}


def say(value):
    return json.dumps(value, separators=(",", ":"))


def ghost(item, count=1):
    return {"id": item, "damage": 0, "count": count}


def device(name, **settings):
    """A block with settings, as its screen would make them."""
    return f"{name}{{device:'{say(settings)}'}}"


def cell(*stacks, size="1k"):
    """A storage cell that holds these (item, count)."""
    return f"storage_cell_{size}[custom_data={{cell:'{say({'i': [ghost(*s) for s in stacks]})}'}}]"


def pattern(grid, output, count):
    grid = [item and {"id": item, "damage": 0} for item in grid]
    return f"encoded_pattern[custom_data={{pattern:'{say({'in': grid, 'out': ghost(output, count)})}'}}]"


POWER = 'controller{power:"9000000.0"}'
FULL = [None] * 4 + [LOG] + [None] * 4
PLANK_PATTERN = pattern(FULL, PLANKS, 4)
WIDE = [8, 6]


def net(cables, *stacks, power=POWER):
    """A controller, so many cables east of it, and a drive on the first one with a cell."""
    return [put(0, 0, 0, power), [put(1 + i, 0, 0, "blue_cable") for i in range(cables)], put(1, 1, 0, f"drive{N}"),
            give(1, 1, 0, 0, cell(*stacks) if stacks else "storage_cell_1k"), wait(15)]


def click(slot, **how):
    return {"click_slot": slot, **how}


def close():
    return [{"ctl": ["close"]}, wait(3)]


def opens(x, y, z):
    return [{"interact": [x, y, z]}, wait(8)]


def slot(at, item, count=">=1"):
    return {"expect_slot": [at, item, count]}


def keeps(covers, *steps, seen, area=WIDE):
    return test(5, covers, steps, wait(10), seen, {"reload_chunk": True}, wait(25), seen, area=area)


def crafted(covers, made, *grid, seen=()):
    """A crafter with this grid drops what it makes in the chest below it."""
    slots = [give(0, 1, 0, at, item) for at, item in enumerate(grid) if item]
    return test(2, covers, put(0, 0, 0, CHEST), put(0, 1, 0, "minecraft:crafter[orientation=down_north]"), slots,
                put(1, 1, 0, "minecraft:redstone_block"), wait(20), has(0, 0, 0, made), seen)


def mined(x, y, z, tool, into):
    """What a tool gets from the block at x y z goes in the chest at `into`."""
    dx, dy, dz = (a - b for a, b in zip(into, (x, y, z)))
    where = " ".join(f"~{d}" for d in (dx, dy, dz))
    return {"ctl": ["command", f"execute positioned {{x}} {{y}} {{z}} run loot insert {where} mine ~ ~ ~ {tool}"], "at": [x, y, z]}


def cable(name, *more):
    """A cable carries the network to the block behind it."""
    line = [put(0, 0, 0, POWER), put(1, 0, 0, name), put(1, 0, 1, "minecraft:redstone_block") if name == "dark_cable" else [],
            put(2, 0, 0, f"access_terminal[facing=north,color={name.split('_')[0]}]" if name[:-6] in COLOURS else f"access_terminal{N}"), wait(20)]
    on = is_block(2, 0, 0, r"\[.*powered=true")
    return [test(3, "carries power and network to a machine", line, on, put(1, 0, 0, "minecraft:air"), wait(45),
                 is_block(2, 0, 0, r"\[.*powered=false")),
            keeps("joins its network again when its chunk loads", line, seen=on), *more]


def chamber(x):
    """The least assembler chamber, its west side at `x`, with the pattern of planks."""
    cells = [(x + i, j, k) for i in range(3) for j in range(3) for k in range(3)]
    middle = (x + 1, 1, 1)
    kind = {0: "pattern_provider", 1: "heat_vent"}
    return [[put(*at, kind.get(sum(a != b for a, b in zip(at, middle)), "containment_wall")) for at in cells],
            give(*middle, 0, PLANK_PATTERN), wait(15)]


# An interface that wants four planks, on a network that has logs and a chamber: it is crafted for.
ORDER = [put(0, 0, 0, POWER), put(0, 0, 1, "blue_cable"), put(1, 0, 1, "blue_cable"), put(0, 1, 0, f"drive{N}"),
         give(0, 1, 0, 0, cell((LOG, 5))), chamber(2),
         put(1, 0, 0, device("interface", ghosts=[ghost(PLANKS, 4)])), wait(80)]
SHELL_AT = {"containment_wall": (2, 0, 0), "heat_vent": (2, 1, 1), "crafting_cpu": None}


def in_chamber(name):
    at = SHELL_AT[name]
    return [test(4, "is part of a chamber that crafts what the network asks for", ORDER, is_block(*at, r"\[.*complete=true"),
                 has(1, 0, 0, PLANKS, "4"), put(3, 0, 0, "minecraft:air"), wait(30), is_block(*at, r"\[.*complete=false"), area=WIDE)]


DEPOSIT = [net(2, (DIAMOND, 3)), put(2, 1, 0, f"access_terminal{N}"), wait(20)]
TAKE = [opens(2, 1, 0), click(300, shift=True), wait(3), close(), {"expect_item": [DIAMOND, "3"]}]
IMPORT = [net(2), put(3, 0, 0, "import_bus[facing=east]"), put(4, 0, 0, CHEST), give(4, 0, 0, 0, DIAMOND, 3)]
EXPORT = [net(2, (DIAMOND, 3)), put(3, 0, 0, device("export_bus[facing=east]", ghosts=[ghost(DIAMOND)])), put(4, 0, 0, CHEST)]
BUS = [net(2), put(3, 0, 0, "storage_bus[facing=east]"), put(4, 0, 0, CHEST), give(4, 0, 0, 0, DIAMOND, 3),
       put(2, 1, 0, f"access_terminal{N}"), wait(20)]
STOCK = [net(2, (DIAMOND, 9)), put(3, 0, 0, device("interface", ghosts=[ghost(DIAMOND, 2)]))]
EMIT = [net(2, (DIAMOND, 3)), put(3, 0, 0, device("level_emitter[facing=east]", ghosts=[ghost(DIAMOND)], limit=2)), wait(30)]
MONITOR = [net(2, (DIAMOND, 3)), put(2, 1, 0, f"storage_monitor{N}"), wait(20)]
GRIND = [put(0, 0, 0, f"quartz_grindstone{N}"), put(0, 1, 0, "crank_top"), give(0, 0, 0, 0, "minecraft:gravel", 2), wait(5)]
TURN = [{"interact": [0, 1, 0]}, wait(25)]
SIZE = {"encoder": [176, 166], "preformatter": [176, 246]}


def press(menu, x, y):
    return [{"click_at": [x, y], "size": SIZE[menu]}, wait(5)]


BLOCKS = {
    **{f"{c}_cable": cable(f"{c}_cable") for c in COLOURS},
    "cable": cable("cable"),
    "dark_cable": cable("dark_cable", test(4, "carries nothing without a redstone signal", put(0, 0, 0, POWER), put(1, 0, 0, "dark_cable"),
                                           put(2, 0, 0, f"access_terminal{N}"), wait(20), is_block(2, 0, 0, r"\[.*powered=false"))),
    "controller": [
        test(3, "runs the network from its store, which its front shows", put(0, 0, 0, POWER), put(1, 0, 0, f"access_terminal{N}"), wait(20),
             is_block(0, 0, 0, r"\[.*level=5"), is_block(1, 0, 0, r"\[.*powered=true"), put(0, 0, 0, "controller"), wait(20),
             is_block(0, 0, 0, r"\[.*level=0"), is_block(1, 0, 0, r"\[.*powered=false")),
        test(4, "stops a network that has another controller", put(0, 0, 0, POWER), put(1, 0, 0, f"access_terminal{N}"), wait(20),
             is_block(1, 0, 0, r"\[.*powered=true"), put(2, 0, 0, POWER), wait(20), is_block(1, 0, 0, r"\[.*powered=false")),
        keeps("keeps its power", put(0, 0, 0, POWER), seen=data(0, 0, 0, r"power: \W?8[89]\d{5}"))],
    "drive": [
        test(3, "gives the network the items of its cells", DEPOSIT, TAKE, data(1, 1, 0, r"^(?!.*diamond).*storage_cell_1k"), area=WIDE),
        keeps("keeps its cells and what they hold", net(1, (DIAMOND, 3)), seen=data(1, 1, 0, r"diamond.*count\W+3"))],
    "chest": [
        test(3, "gives the network the items of its cell", put(0, 0, 0, POWER), put(1, 0, 0, "blue_cable"), put(2, 0, 0, f"chest{N}"),
             give(2, 0, 0, 0, cell((DIAMOND, 3))), put(1, 1, 0, f"access_terminal{N}"), wait(20), opens(1, 1, 0),
             click(300, shift=True), wait(3), close(), {"expect_item": [DIAMOND, "3"]}),
        test(6, "takes what is piped into it to the network", net(2), put(2, 1, 0, f"chest{N}"), put(2, 2, 0, "minecraft:hopper"),
             give(2, 2, 0, 0, DIAMOND, 2), wait(40), data(1, 1, 0, r"diamond.*count\W+2"), area=WIDE),
        keeps("keeps its cell", put(0, 0, 0, f"chest{N}"), give(0, 0, 0, 0, cell((DIAMOND, 3))), seen=data(0, 0, 0, r"diamond.*count\W+3"))],
    "access_terminal": [
        test(3, "gives out and takes in the network's items", DEPOSIT, TAKE, {"interact": [2, 1, 0], "keep": True}, wait(8), click(0, shift=True), wait(3), close(),
             {"expect_item": [DIAMOND, "0"]}, data(1, 1, 0, r"diamond.*count\W+3"), area=WIDE),
        test(4, "says so when it has no controller", put(0, 0, 0, f"access_terminal{N}"), wait(5), {"interact": [0, 0, 0]},
             {"expect_message": "Unable to communicate with controller"}),
        keeps("shines again when its chunk loads", DEPOSIT, seen=is_block(2, 1, 0, r"\[.*powered=true"))],
    "crafting_terminal": [
        test(3, "crafts from its grid and fills it again from the network", net(2, (LOG, 8)), put(2, 1, 0, f"crafting_terminal{N}"),
             give(2, 1, 0, 4, LOG, 1), wait(20), opens(2, 1, 0), click(327, shift=True), wait(3), close(),
             {"expect_item": [PLANKS, "36"]}, data(1, 1, 0, r"storage_cell_1k"), area=WIDE),
        keeps("keeps its grid", put(0, 0, 0, f"crafting_terminal{N}"), give(0, 0, 0, 4, LOG, 2), seen=has(0, 0, 0, LOG, "2"))],
    "crafting_monitor": [
        test(3, "shows what the network crafts", net(2), put(2, 1, 0, f"crafting_monitor{N}"), wait(20), is_block(2, 1, 0, r"\[.*powered=true"),
             opens(2, 1, 0), {"ctl": ["menu"], "expect": "slots"}, close(), area=WIDE),
        test(4, "says so when its network has no power", put(0, 0, 0, "controller"), put(1, 0, 0, f"crafting_monitor{N}"), wait(20),
             {"interact": [1, 0, 0]}, {"expect_message": "Crafting Monitor has no power"}),
        keeps("shines again when its chunk loads", net(2), put(2, 1, 0, f"crafting_monitor{N}"), wait(10),
              seen=is_block(2, 1, 0, r"\[.*powered=true"))],
    "storage_monitor": [
        test(3, "counts the item it was clicked with", MONITOR, {"use": DIAMOND, "on": [2, 1, 0]}, wait(20),
             data(2, 1, 0, r"minecraft:diamond.*shown\W+3"), area=WIDE),
        test(4, "gives its item to a click when it is locked and upgraded", net(2, (DIAMOND, 3)),
             put(2, 1, 0, device("storage_monitor[facing=north,upgraded=true]", ghosts=[ghost(DIAMOND)], locked=True)), wait(20),
             data(1, 1, 0, "diamond"), {"interact": [2, 1, 0]}, wait(2),  # an item can be picked up after 10 ticks
             {"expect_entity": ["minecraft:item", ">=1"], "radius": 8}, wait(20), data(1, 1, 0, r"^(?!.*diamond).*storage_cell_1k"), area=WIDE),
        keeps("keeps its item", MONITOR, {"use": DIAMOND, "on": [2, 1, 0]}, seen=data(2, 1, 0, r"minecraft:diamond.*shown\W+3"))],
    "import_bus": [
        test(3, "moves items from the block it points at to the network", IMPORT, wait(60), has(4, 0, 0, DIAMOND, "0"),
             data(1, 1, 0, r"diamond.*count\W+3"), area=WIDE),
        keeps("keeps its settings", put(0, 0, 0, device("import_bus[facing=east]", ghosts=[ghost(DIAMOND)], mode=1)),
              seen=data(0, 0, 0, r"diamond.*mode\W+1"))],
    "export_bus": [
        test(3, "moves the items it is set to from the network to the block it points at", EXPORT, wait(60), has(4, 0, 0, DIAMOND, "3"), area=WIDE),
        keeps("keeps its settings", put(0, 0, 0, device("export_bus[facing=east]", ghosts=[ghost(DIAMOND)], mode=1)),
              seen=data(0, 0, 0, r"diamond.*mode\W+1"))],
    "storage_bus": [
        test(3, "gives the network the items of the chest it points at", BUS, TAKE, has(4, 0, 0, DIAMOND, "0"), area=WIDE),
        keeps("keeps its settings", put(0, 0, 0, device("storage_bus[facing=east]", ghosts=[ghost(DIAMOND)], priority=7)),
              seen=data(0, 0, 0, r"diamond.*priority\W+7"))],
    "interface": [
        test(3, "keeps the items it is set to in stock", STOCK, wait(60), has(3, 0, 0, DIAMOND, "2"), data(1, 1, 0, r"diamond.*count\W+7"), area=WIDE),
        test(6, "takes what is piped into it to the network", net(2), put(3, 0, 0, "interface"), put(3, 1, 0, "minecraft:hopper"),
             give(3, 1, 0, 0, DIAMOND, 2), wait(60), data(1, 1, 0, r"diamond.*count\W+2"), area=WIDE),
        keeps("keeps its settings and stock", STOCK, wait(60), seen=has(3, 0, 0, DIAMOND, "2"))],
    "io_port": [
        test(3, "empties a cell into the network", net(2), put(3, 0, 0, "io_port"), give(3, 0, 0, 0, cell((DIAMOND, 3), size="4k")), wait(60),
             data(1, 1, 0, r"diamond.*count\W+3\D"), data(3, 0, 0, r"^(?!.*diamond).*Slot: 6b, id: \W+applied_energistics:storage_cell_4k"), area=WIDE),
        test(4, "fills a cell from the network", net(2, (DIAMOND, 3)), put(3, 0, 0, device("io_port", mode=1, full=1)),
             give(3, 0, 0, 0, "storage_cell_4k"), wait(60), data(3, 0, 0, r"diamond.*count\W+3"), area=WIDE),
        keeps("keeps its cells", put(0, 0, 0, "io_port"), give(0, 0, 0, 0, cell((DIAMOND, 3))), seen=data(0, 0, 0, r"diamond.*count\W+3"))],
    "level_emitter": [
        test(3, "gives a signal while the network holds more than its limit", put(4, 0, 0, "minecraft:redstone_lamp"), EMIT, is_block(3, 0, 0, r"\[.*lit=true"),
             is_block(4, 0, 0, r"\[lit=true"), put(1, 1, 0, "minecraft:air"), wait(30),
             is_block(3, 0, 0, r"\[.*lit=false"), wait(5), is_block(4, 0, 0, r"\[lit=false"), area=WIDE),
        keeps("keeps its limit", EMIT, seen=data(3, 0, 0, r"diamond.*limit\W+2"))],
    "pattern_encoder": [
        test(3, "writes the recipe of its grid on a pattern", put(0, 0, 0, "pattern_encoder"), {"give": f"{MOD}:blank_pattern"}, {"give": LOG},
             wait(3), {"use": LOG, "on": [0, 0, 0], "keep": True}, wait(8), click(0, shift=True), click(1), click(306), click(1), wait(3),
             press("encoder", 130, 66), close(), {"ctl": ["inventory"], "expect": "encoded_pattern"}),
        keeps("keeps its grid", put(0, 0, 0, device("pattern_encoder", ghosts=[ghost(LOG)])), seen=data(0, 0, 0, "oak_log"))],
    "preformatter": [
        test(3, "limits a cell to the items it is set to", put(0, 0, 0, device("preformatter", ghosts=[ghost(DIAMOND)])),
             give(0, 0, 0, 0, "storage_cell_1k"), opens(0, 0, 0), press("preformatter", 124, 16), close(), data(0, 0, 0, r"cell: .*f\W+id\W+minecraft:diamond")),
        keeps("keeps its cell and items", put(0, 0, 0, device("preformatter", ghosts=[ghost(DIAMOND)])), give(0, 0, 0, 0, "storage_cell_1k"),
              seen=data(0, 0, 0, "storage_cell_1k.*diamond|diamond.*storage_cell_1k"))],
    "pattern_provider": [
        test(3, "takes patterns, and has its chamber craft them", ORDER, has(1, 0, 0, PLANKS, "4"), data(0, 1, 0, r"oak_log.*count\W+4"), area=WIDE),
        test(4, "is reached through the wall of its chamber", ORDER, opens(2, 1, 0), {"ctl": ["menu"], "expect": "encoded_pattern"}, close(), area=WIDE),
        keeps("keeps its patterns", put(0, 0, 0, "pattern_provider"), give(0, 0, 0, 0, PLANK_PATTERN), seen=has(0, 0, 0, "encoded_pattern", "1"))],
    "containment_wall": in_chamber("containment_wall"),
    "heat_vent": in_chamber("heat_vent"),
    "crafting_cpu": [test(4, "may stand in a chamber beside its provider", put(0, 0, 0, POWER), put(1, 0, 0, "blue_cable"),
                          [put(2 + i, j, k, "containment_wall") for i in range(4) for j in range(3) for k in range(3)],
                          [put(*at, "heat_vent") for at in ((2, 1, 1), (5, 1, 1), (3, 0, 1), (4, 0, 1), (3, 2, 1), (4, 2, 1), (3, 1, 0), (4, 1, 0),
                                                            (3, 1, 2), (4, 1, 2))],
                          put(3, 1, 1, "pattern_provider"), put(4, 1, 1, "crafting_cpu"), wait(20), is_block(2, 0, 0, r"\[.*complete=true"), area=WIDE)],
    "quartz_grindstone": [
        test(3, "grinds what is in it as its crank turns", GRIND, TURN, TURN, has(0, 0, 0, "minecraft:flint", "1"), has(0, 0, 0, "minecraft:gravel", "1")),
        keeps("keeps what is in it", put(0, 0, 0, f"quartz_grindstone{N}"), give(0, 0, 0, 0, "minecraft:gravel", 2), seen=has(0, 0, 0, "minecraft:gravel", "2")),
        test(6, "takes in what is put in from below only, as the original", put(0, 0, 0, "minecraft:dropper[facing=up]"), put(0, 1, 0, f"quartz_grindstone{N}"),
             put(0, 2, 0, "minecraft:hopper"), give(0, 0, 0, 0, "minecraft:gravel", 1), give(0, 2, 0, 0, "minecraft:sand", 1),
             put(1, 0, 0, "minecraft:redstone_block"), wait(40), has(0, 1, 0, "minecraft:gravel", "1"), has(0, 1, 0, "minecraft:sand", "0"))],
    "crank_top": [test(4, "falls off without a stone below it", put(0, 0, 0, f"quartz_grindstone{N}"), put(0, 1, 0, "crank_top"), wait(5),
                       is_block(0, 1, 0, r"crank_top\["), put(0, 0, 0, "minecraft:air"), wait(2), is_block(0, 1, 0, "minecraft:air"),
                       {"expect_entity": ["minecraft:item", ">=1"], "radius": 8})],
    "wireless_access_point": [
        test(3, "joins the network", net(2), put(2, 1, 0, "wireless_access_point"), wait(20), give(2, 1, 0, 0, "wireless_booster", 16),
             has(2, 1, 0, "wireless_booster", "16"), area=WIDE),
        keeps("keeps its boosters", put(0, 0, 0, "wireless_access_point"), give(0, 0, 0, 0, "wireless_booster", 3),
              seen=has(0, 0, 0, "wireless_booster", "3"))],
    "quartz_ore": [test(2, "gives certus quartz to an iron pickaxe", put(0, 0, 0, "quartz_ore"), put(1, 0, 0, CHEST),
                        mined(0, 0, 0, "minecraft:iron_pickaxe", (1, 0, 0)), has(1, 0, 0, "quartz_crystal"))],
}

LINKED = [net(2, (DIAMOND, 3)), put(2, 1, 0, "wireless_access_point"), wait(20), {"give": f"{MOD}:wireless_access_terminal"}, wait(3),
          {"use": f"{MOD}:wireless_access_terminal", "on": [0, 0, 0], "keep": True}, wait(8), click(0, shift=True), wait(5)]
SNEAK, STAND = {"ctl": ["key", "shift", "down"]}, {"ctl": ["key", "shift", "up"]}


def held_cell(size, part):
    name = f"storage_cell_{size}"
    return [test(2, "comes apart when it is empty and its holder sneaks", {"hold": f"{MOD}:{name}"}, SNEAK, wait(2), {"ctl": ["mouse", "right", "click"]},
                 wait(5), STAND, {"expect_item": [f"{MOD}:{part}", "1"]}, {"expect_item": [f"{MOD}:storage_cell_housing", "1"]})]


def on_block(covers, tool, before, after):
    return test(2, covers, put(0, 0, 0, before), {"use": f"{MOD}:{tool}", "on": [0, 0, 0]}, wait(5),
                {"ctl": ["block", "{x}", "{y}", "{z}"], "at": [0, 0, 0], "expect": after})


def digs(tool, block):
    return [test(2, "digs, and wears off", {"command": "gamemode survival"}, put(0, 0, 0, block), {"hold": f"{MOD}:{tool}"}, {"break": [0, 0, 0]}, wait(5),
                 {"ctl": ["inventory"], "expect": r'"damage": 1\b'}, {"command": "gamemode creative"})]


ITEMS = {
    "storage_cell_1k": held_cell("1k", "storage_cell"),
    "storage_cell_4k": held_cell("4k", "storage_segment"),
    "storage_cell_16k": held_cell("16k", "storage_block"),
    "storage_cell_64k": held_cell("64k", "storage_cluster"),
    "encoded_pattern": [test(2, "is blank again when its holder sneaks", {"hold": full(PLANK_PATTERN)}, SNEAK, wait(2),
                             {"ctl": ["mouse", "right", "click"]}, wait(5), STAND, {"expect_item": [f"{MOD}:blank_pattern", "1"]})],
    "entropy_accelerator": [on_block("turns stone to cobblestone", "entropy_accelerator", "minecraft:stone", "minecraft:cobblestone")],
    "vibration_catalyst": [on_block("melts ice", "vibration_catalyst", "minecraft:ice", "minecraft:water"),
                           on_block("smelts a block where it stands", "vibration_catalyst", "minecraft:sand", "minecraft:glass")],
    "quartz_wrench": [test(2, "turns a machine", put(0, 0, 0, f"drive{N}"), {"use": f"{MOD}:quartz_wrench", "on": [0, 0, 0]}, wait(5),
                           is_block(0, 0, 0, r"drive\[.*facing=(east|south|west)"))],
    "quartz_cutting_knife": [crafted("stays in the grid of a recipe, a little blunter", "basic_processor_assembly", None,
                                     "quartz_cutting_knife", None, "minecraft:redstone", "minecraft:gold_ingot", "minecraft:redstone", None, "silicon",
                                     None, seen=data(0, 0, 0, r"damage\W+1.*quartz_cutting_knife|quartz_cutting_knife.*damage\W+1"))],
    "wireless_access_terminal": [
        test(2, "opens the network it was linked to, near an access point", LINKED, click(301, shift=True), wait(3), close(),
             {"ctl": ["select", f"{MOD}:wireless_access_terminal"]}, {"look": [180, 0]}, wait(3), {"ctl": ["mouse", "right", "click"]}, wait(10),
             {"ctl": ["menu"], "expect": DIAMOND}, close(), area=WIDE),
        test(2, "has no signal before it is linked", {"hold": f"{MOD}:wireless_access_terminal"}, wait(3), {"ctl": ["mouse", "right", "click"]}, wait(5),
             {"expect_message": "Wireless Access Terminal - No Signal"})],
    "quartz_pickaxe": digs("quartz_pickaxe", "minecraft:stone"),
    "quartz_shovel": digs("quartz_shovel", "minecraft:dirt"),
    "quartz_axe": digs("quartz_axe", "minecraft:oak_log"),
    "quartz_hoe": [on_block("tills dirt", "quartz_hoe", "minecraft:dirt", "minecraft:farmland")],
    "quartz_sword": [test(2, "wears off when it hits", {"command": "gamemode survival"}, {"summon": "minecraft:pig", "at": [0, 0, 0], "nbt": "{NoAI:1b}"},
                          {"hold": f"{MOD}:quartz_sword"}, {"attack": "minecraft:pig"}, {"ctl": ["inventory"], "expect": r'"damage": 1\b'},
                          {"command": "gamemode creative"})],
    "wooden_crank": [test(2, "goes on a grind stone", put(0, 0, 0, f"quartz_grindstone{N}"), {"use": f"{MOD}:wooden_crank", "on": [0, 0, 0]}, wait(5),
                          is_block(0, 1, 0, r"crank_top\["))],
    "conversion_matrix": [test(2, "upgrades a storage monitor", put(0, 0, 0, f"storage_monitor{N}"), {"hold": f"{MOD}:conversion_matrix"}, SNEAK, wait(2),
                               {"use": f"{MOD}:conversion_matrix", "on": [0, 0, 0], "keep": True}, wait(3), STAND, is_block(0, 0, 0, r"\[.*upgraded=true"))],
}


def main():
    for path in sorted(FOLDER.glob("*.json")):
        name = path.stem
        scenarios = BLOCKS.get(name) or ITEMS.get(name) or []
        contract = json.loads(path.read_text(encoding="utf-8"))
        contract["attributes"] = [f"L{s['level']}: {s['covers'][0]}" for s in scenarios]
        contract["scenarios"] = [{"for": [name], **s, "name": f"{name}: {s['name']}"} for s in scenarios]
        path.write_text(json.dumps(contract, indent=2, ensure_ascii=False) + "\n", encoding="utf-8", newline="\n")
    unknown = {*BLOCKS, *ITEMS} - {p.stem for p in FOLDER.glob("*.json")}
    assert not unknown, unknown


if __name__ == "__main__":
    main()
