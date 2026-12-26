"""Gates, wires and facades: what players fix onto pipes."""

from gen_lib import MOD
from gen_steps import (CHEST, COAL, LAMP, POWER, check, crafted, holds, items, lit, merge, put, saved, sees, shows, test, use,
                       wait)

PIPE = "pipe_items_cobblestone"
SINGLE_TRIGGER = [73, 62]  # the middle of its left cell
STONE = "minecraft:stone"
KINDS = {"iron": 2, "gold": 3, "diamond": 4}
#: Rows that are on beside a chest with something in it, on an empty pipe with no redstone.
ON = [{"Redstone": {"active": False}}, {"Inventory": "Contains"}, {"Contents": "Empty"}, {"Inventory": "Space"}]
#: Rows that are off there. Redstone turns the first of each list over.
OFF = [{"Redstone": {"active": True}}, {"Inventory": "Empty"}, {"Contents": "Items"}, {"Inventory": "Full"}]


def gate(kind, triggers, action, pulser=False, wires=()):
    """The data of a pipe with a gate whose rows all do `action`."""
    fill = lambda row: row + [None] * (8 - len(row))
    return {"kit_live": "1b", "kit": saved({
        "gate": {"kind": kind, "pulser": {"progress": 0.0, "part": 0, "active": False} if pulser else None,
                 "triggers": fill(triggers), "filters": [None] * 8, "actions": fill([action] * len(triggers))},
        "wires": [color in wires for color in ("Red", "Blue", "Green", "Yellow")]})}


def signals(kind, triggers, before):
    """A lamp on the gate's pipe, before and after redstone reaches the pipe."""
    return [put(-1, 0, 0, CHEST, Items=items(COAL)), put(0, 1, 0, LAMP), put(0, 0, 0, PIPE, **gate(kind, triggers, "Redstone")),
            wait(30), lit(0, 1, 0, before), put(0, 0, 1, POWER), wait(30), lit(0, 1, 0, not before)]


def pulses(kind, triggers, pulsing):
    """A wooden pipe with no power but its gate's pulser: whether anything leaves the chest."""
    return [put(-1, 0, 0, CHEST, Items=items((COAL, 10))), put(1, 0, 0, PIPE), put(2, 0, 0, CHEST),
            put(0, 0, 0, "pipe_items_wood", **gate(kind, triggers, "Pulser", pulser=True)), wait(80),
            holds(-1, 0, 0, COAL, "<10" if pulsing else "==10")]


def fixed(name, kind, pulser, covers):
    """A click on a pipe with the gate puts it there; the pipe drops it when it goes."""
    return test("goes on a pipe", 2, covers, put(0, 0, 0, PIPE), {"command": "gamemode survival"}, use(f"{MOD}:{name}", 0, 0, 0), wait(5),
                sees(0, 0, 0, rf"kind\W+{kind}\b"), sees(0, 0, 0, r"pulser\W+" + ("progress" if pulser else "null")),
                {"break": [0, 0, 0]}, {"tp": [0, 0, 0]}, wait(20),  # onto the drop
                {"command": "gamemode creative"}, {"expect_item": [f"{MOD}:{name}", "==1"]})


def gates():
    made = {
        "pipe_gate": [
            fixed("pipe_gate", "Single", False, "single gate (Single kind): one trigger and one action"),
            test("its action follows its trigger", 3, "one trigger and one action; triggers include redstone and pipe contents",
                 signals("Single", OFF[:1], False)),
            # A click on the left cell turns the trigger.
            test("its screen sets its trigger", 3, "one trigger and one action; triggers include redstone and pipe contents",
                 put(0, 0, 0, PIPE, **gate("Single", [None], "Redstone")), {"interact": [0, 0, 0]}, wait(20),
                 {"ctl": ["ui"], "expect": '"container"'}, {"click_at": SINGLE_TRIGGER, "size": [175, 207]}, wait(10), {"key": "escape"},
                 sees(0, 0, 0, r'triggers\W+(?!null)\w')),
            test("sees what is in the pipe", 3, "one trigger and one action; triggers include redstone and pipe contents",
                 # The coal is only in the pipe for a moment: a dropper that was powered then has lost its stone.
                 put(0, 1, 0, "minecraft:dropper[facing=up]", Items=items(STONE)), put(1, 0, 0, CHEST),
                 put(0, 0, 0, PIPE, **gate("Single", OFF[2:3], "Redstone")), wait(30), holds(0, 1, 0, STONE, "==1"),
                 put(-2, 0, 0, CHEST, Items=items((COAL, 3))), put(-1, 0, 0, "pipe_items_wood", mj="1.0f"),
                 wait(130), holds(0, 1, 0, STONE, "==0")),
        ],
        "pipe_gate_autarchic": [
            fixed("pipe_gate_autarchic", "Single", True, "autarchic single gate with an energy pulser"),
            test("its pulser runs a wooden pipe", 3, "the pulser sends 1 MJ to the pipe's power store from the WEST side per pulse",
                 pulses("Single", ON[:1], True)),
            test("no pulse without its trigger", 3, "the pulser sends 1 MJ to the pipe's power store from the WEST side per pulse",
                 pulses("Single", OFF[:1], False)),
        ],
    }
    for metal, rows in KINDS.items():
        for logic in ("and", "or"):
            kind, label = f"{logic.title()}{rows}", f"{metal.title()} {logic.upper()} Gate"
            count = {2: "both triggers are", 3: "all three triggers are", 4: "all four triggers are"}[rows]
            either = "either" if rows == 2 else "any"
            slots = ", parameter slots" if rows > 2 else ""
            fires = f"fires its action only when {count} active" if logic == "and" else f"fires its action when {either} trigger is active"
            made[f"pipe_gate_{metal}_{logic}"] = [
                fixed(f"pipe_gate_{metal}_{logic}", kind, False, f"{label} ({logic.upper()}_{rows}), {rows} triggers and {rows} actions{slots}"),
                test("its logic", 3, fires, signals(kind, ON[:rows] if logic == "and" else OFF[:rows], logic == "and")),
            ]
            name = f"pipe_gate_autarchic_{metal}_{logic}"
            covers = f"{logic.upper()} logic as {label}; pulses 1 MJ when active"
            most = ON[:rows - 1] + OFF[:1] if logic == "and" else ON[:1] + OFF[1:rows]
            made[name] = [
                fixed(name, kind, True, f"autarchic {label} with an energy pulser"),
                test("one trigger is off", 3, covers, pulses(kind, most, logic == "or")),
                test("all triggers are alike", 3, covers, pulses(kind, ON[:rows] if logic == "and" else OFF[:rows], logic == "and")),
            ]
    return made


def wire(color):
    """Three pipes with this wire and a gate on the first; the wire of another colour beside it stays dark."""
    name, other = color.title(), "Blue" if color != "blue" else "Red"
    order = ["Red", "Blue", "Green", "Yellow"]
    flags = lambda on: r"lit\W+" + r"\W+".join("true" if one in on else "false" for one in order)
    plain = lambda wires: {"kit_live": "1b", "kit": saved({"wires": [one in wires for one in order]})}
    covers = f"carries a gate's signal on through the {color} wire of the pipes it joins, and to no other colour"
    return [
        test("goes on a pipe once", 2, f"{color} wire; one per colour per pipe", put(0, 0, 0, PIPE),
             {"command": "gamemode survival"}, use(f"{MOD}:pipe_wire_{color}", 0, 0, 0), wait(5),
             {"expect_item": [f"{MOD}:pipe_wire_{color}", "==0"]},
             sees(0, 0, 0, r'\bwires\W+' + r"\W+".join("true" if one == name else "false" for one in order)),
             use(f"{MOD}:pipe_wire_{color}", 0, 0, 0), wait(5), {"command": "gamemode creative"},
             {"expect_item": [f"{MOD}:pipe_wire_{color}", "==1"]}),
        test("carries a signal", 3, covers, put(1, 0, 0, PIPE, **plain([name, other])), put(2, 0, 0, PIPE, **plain([name])),
             put(3, 0, 0, PIPE, **plain([other])),
             put(0, 0, 0, PIPE, **gate("And4", OFF[:1], {"Signal": name}, wires=[name])), wait(20), sees(2, 0, 0, flags([])),
             put(0, 0, 1, POWER), wait(30), sees(1, 0, 0, flags([name])), sees(2, 0, 0, flags([name])), sees(3, 0, 0, flags([])),
             put(0, 0, 1, "minecraft:air"), wait(30), sees(2, 0, 0, flags([]))),
    ]


FACADE = f'{MOD}:pipe_facade[custom_data={{block:"minecraft:stone"}}]'
SCENARIOS = {
    **gates(),
    **{f"pipe_wire_{color}": wire(color) for color in ("red", "blue", "green", "yellow")},
    "pipe_facade": [
        test("covers a side of a pipe", 2, "facade; shows an opaque full cube's texture on one face", put(0, 0, 0, PIPE),
             {"photo": "bare"}, use(FACADE, 0, 0, 0), wait(5), sees(0, 0, 0, r"facades.*minecraft:stone"),
             {"expect_photo": {"name": "covered", "diff_from": "bare", "no_magenta": True}}),
        test("goes on once and comes off", 3, "sneak-use removes it and returns the item; one item consumed unless creative",
             put(0, 0, 0, PIPE), {"command": "gamemode survival"}, use(FACADE, 0, 0, 0), wait(5),
             {"expect_item": [f"{MOD}:pipe_facade", "==0"]}, sees(0, 0, 0, r"facades.*minecraft:stone"),
             {"key": "shift", "action": "down"}, {**use(FACADE, 0, 0, 0), "face": "north"}, wait(5), {"key": "shift", "action": "up"},
             {"command": "gamemode creative"}, {"ctl": ["command", "data get block {x} {y} {z}"], "at": [0, 0, 0],
                                                "expect": "^(?!.*minecraft:stone)"}),
        test("is solid", 4, "solid: one on top holds a player at the block's full height",
             # A 1/16 plate at the block's top (BlockGenericPipe.java:99-102), 0.25 above the bare pipe's centre cube.
             put(0, 0, 0, PIPE), {"tp": [0, 2, 0]}, wait(20), {"state": "position.1", "save": "pipe"},
             {**use(FACADE, 0, 0, 0), "face": "up"}, wait(5), {"tp": [0, 2, 0]}, wait(20),
             {"state": "position.1", "save": "facade"}, check("abs($facade - $pipe - 0.25) < 0.05")),
    ],
}
