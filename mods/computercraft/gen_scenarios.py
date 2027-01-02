"""Writes ComputerCraft's outline and contract files: what each block and item is, and the scenarios that prove it.
A scenario types a program into a computer; the program leaves its answer in the computer's label, which the
scenario reads. `python mods/computercraft/gen_scenarios.py`"""

import json
from pathlib import Path

MOD = "computercraft"
PLAN = Path(__file__).resolve().parents[2] / "planning" / "mods"
SHEET = "dan200/computer/client/terrain.png#"
CHEST = "minecraft:chest"
COAL, STONE = "minecraft:coal", "minecraft:stone"


def flat(steps):
    steps = [steps] if isinstance(steps, dict) else steps
    return [one for step in steps for one in (flat(step) if isinstance(step, (list, tuple)) else [step])]


def test(level, covers, *steps, name=None, area=None):
    made = {"name": f"{name or covers} ({level})", "level": level, "covers": [covers], "steps": flat(steps)}
    return {**made, "area": area} if area else made


def wait(ticks):
    return {"wait": ticks}


def put(x, y, z, block):
    return {"setblock": [x, y, z, block if ":" in block.split("[")[0] else f"{MOD}:{block}"]}


def give(x, y, z, slot, item, count=1):
    """Puts a stack in a slot of a block."""
    item = item if ":" in item.split("[")[0] else f"{MOD}:{item}"
    return {"ctl": ["command", f"item replace block {{x}} {{y}} {{z}} container.{slot} with {item} {count}"], "at": [x, y, z]}


def key(name):
    return {"ctl": ["key", f"key.keyboard.{name}", "tap"]}


def typed(text):
    return [{"ctl": ["type", text]}, key("enter")]


def close():
    return [{"ctl": ["close"]}, wait(3)]


def shell(x, y, z, *lines, pause=20):
    """Opens a computer and enters these lines at its prompt."""
    return [{"interact": [x, y, z]}, wait(25), [[typed(line), wait(pause)] for line in lines], close()]


def lua(x, y, z, *lines, pause=10):
    """Enters these lines at the prompt of its `lua` program."""
    return [{"interact": [x, y, z]}, wait(25), typed("lua"), wait(10), [[typed(line), wait(pause)] for line in lines], close()]


def tell(expression):
    return f'os.setComputerLabel("="..tostring({expression}))'


def said(x, y, z, answer):
    """The computer's label is this answer."""
    return {"expect_data": [x, y, z, r"label\W+=" + answer + r"\W"]}


def has(x, y, z, item, count=">=1"):
    return {"expect_container": [x, y, z, item if ":" in item else f"{MOD}:{item}", count]}


def is_block(x, y, z, regex):
    return {"expect_block": [x, y, z, regex]}


def keeps(covers, *steps, seen, area=None):
    return test(5, covers, steps, wait(10), seen, {"reload_chunk": True}, wait(10), seen, area=area)


def crafted(covers, made, *grid, seen=()):
    """A crafter with this grid drops what it makes in the chest below it."""
    slots = [give(0, 1, 0, slot, item) for slot, item in enumerate(grid) if item]
    return test(2, covers, put(0, 0, 0, CHEST), put(0, 1, 0, "minecraft:crafter[orientation=down_north]"), slots,
                put(1, 1, 0, "minecraft:redstone_block"), wait(20), has(0, 0, 0, made), seen)


def turtle(left=None, right=None, more=""):
    """A turtle put down by the player: it looks away from them, to the south."""
    sides = ",".join(f'{side}:"{name}"' for side, name in (("left", left), ("right", right)) if name)
    return [put(0, 0, 0, "minecraft:air"), {"use": f"{MOD}:turtle[minecraft:custom_data={{{sides}{more}}}]", "on": [0, -1, 0], "face": "up"}, wait(5)]


def fuelled(*sides):
    return [turtle(*sides), give(0, 0, 0, 0, COAL, 2)]


def horizontal(front, side, top):
    """/setblock puts them down looking south, which the contract calls the back."""
    return {"back": f"{SHEET}{front}", "side": f"{SHEET}{side}", "top": f"{SHEET}{top}", "bottom": f"{SHEET}{top}"}


def block(title, java, facing, shape, faces, gui, *scenarios):
    return title, java, {"shape": shape, "facing": facing, "faces": faces, "gui": gui}, scenarios


S, R, G = STONE, "minecraft:redstone", "minecraft:glass_pane"
FACING = "[facing=north]"
C, A, D, P = (f"{name}{FACING}" for name in ("computer", "advanced_computer", "disk_drive", "printer"))
OUT = 'redstone.setOutput("left",true)'
PRINT = ['p=peripheral.wrap("right")', 'p.newPage()', 'p.write("hello")', 'p.setPageTitle("Letter")', tell("p.endPage()")]

BLOCKS = {
    "computer": block(
        "Computer", "BlockComputer, TileEntityComputer, GuiComputer", "horizontal", "full", horizontal(16, 19, 18),
        {"size": [350, 187], "title": "Computer", "slots": []},
        crafted("is made of seven stone, redstone and a glass pane", "computer", S, S, S, S, R, S, S, G, S),
        crafted("makes its author's head with a wither skeleton skull", "minecraft:player_head", "computer", "minecraft:wither_skeleton_skull",
                seen={"expect_data": [0, 0, 0, "dan200"]}),
        test(3, "runs the Lua a player types", put(0, 0, 0, C), lua(0, 0, 0, tell("6*7")), said(0, 0, 0, "42")),
        test(3, "its face lights up while it runs", put(0, 0, 0, C), is_block(0, 0, 0, "screen[^a-z]+off"), {"interact": [0, 0, 0]}, wait(20),
             is_block(0, 0, 0, "screen[^a-z]+(on|blinking)"), close()),
        test(3, "has no colours", put(0, 0, 0, C), lua(0, 0, 0, tell("term.isColor()")), said(0, 0, 0, "false")),
        test(4, "gives a redstone signal on a side",
             put(0, 0, 0, C), put(1, 0, 0, "minecraft:redstone_lamp"), put(-1, 0, 0, "minecraft:redstone_lamp"),
             lua(0, 0, 0, OUT), {"expect_blocks": [-1, 0, 0, 1, 0, 0, "minecraft:redstone_lamp[lit=true]", "==1"]}),
        test(4, "reads the redstone signal of each side", put(0, 0, 0, C), put(0, 0, 1, "minecraft:redstone_block"),
             lua(0, 0, 0, tell('redstone.getInput("back")')), said(0, 0, 0, "true"),
             lua(0, 0, 0, tell('redstone.getInput("front")')), said(0, 0, 0, "false")),
        keeps("keeps its label when its chunk reloads", put(0, 0, 0, C), lua(0, 0, 0, tell('"kept"')), seen=said(0, 0, 0, "kept")),
        test(5, "keeps its files when its chunk reloads", put(0, 0, 0, C),
             lua(0, 0, 0, 'f=fs.open("note","w") f.write("safe") f.close()'), {"reload_chunk": True}, wait(10),
             lua(0, 0, 0, 'f=fs.open("note","r")', tell("f.readAll()")), said(0, 0, 0, "safe")),
        test(2, "takes its label along when it is broken", put(0, 0, 0, C), lua(0, 0, 0, tell('"mine"')),
             {"command": "gamemode survival"}, {"break": [0, 0, 0]}, wait(20),
             {"ctl": ["entities", "8", "minecraft:item"], "expect": f"{MOD}:computer"})),
    "advanced_computer": block(
        "Advanced Computer", "BlockComputer (subtype advanced), ItemComputer damage 16384", "horizontal", "full", horizontal(21, 24, 23),
        {"size": [350, 187], "title": "Advanced Computer", "slots": []},
        test(3, "has colours", put(0, 0, 0, A), lua(0, 0, 0, tell("term.isColor()")), said(0, 0, 0, "true")),
        test(3, "tells its program where the mouse clicks", put(0, 0, 0, A), {"interact": [0, 0, 0]}, wait(25), typed("lua"), wait(10),
             typed('e,b=os.pullEvent("mouse_click") os.setComputerLabel("="..e..b)'), wait(5),
             {"click_at": [100, 100], "size": [350, 187]}, wait(10), close(), said(0, 0, 0, "mouse_click1")),
        keeps("keeps its label when its chunk reloads", put(0, 0, 0, A), lua(0, 0, 0, tell('"kept"')), seen=said(0, 0, 0, "kept"))),
    "disk_drive": block(
        "Disk Drive", "BlockPeripheral meta 0, TileEntityDiskDrive, ContainerDiskDrive", "horizontal", "full", horizontal(32, 33, 35),
        {"size": [176, 166], "title": "Disk Drive", "slots": [[80, 35]]},
        crafted("is made of seven stone and two redstone", "disk_drive", S, S, S, S, R, S, S, R, S),
        test(3, "shows on its face what it holds", put(0, 0, 0, D), is_block(0, 0, 0, "disk[^a-z]+empty"), give(0, 0, 0, 0, "floppy_disk"), wait(10),
             is_block(0, 0, 0, "disk[^a-z]+media"), give(0, 0, 0, 0, "minecraft:stick"), wait(10), is_block(0, 0, 0, "disk[^a-z]+item")),
        test(4, "gives the computer beside it the disk's files", put(0, 0, 0, C), put(1, 0, 0, D), give(1, 0, 0, 0, "floppy_disk"), wait(10),
             lua(0, 0, 0, 'f=fs.open("disk/a","w") f.write("x") f.close()', tell('fs.exists("disk/a")')), said(0, 0, 0, "true"),
             give(1, 0, 0, 0, "minecraft:air", 1), wait(10), lua(0, 0, 0, tell('fs.exists("disk")')), said(0, 0, 0, "false")),
        test(4, "ejects its disk for a program", put(0, 0, 0, C), put(1, 0, 0, D), give(1, 0, 0, 0, "floppy_disk"), wait(10),
             shell(0, 0, 0, "eject left"), has(1, 0, 0, "floppy_disk", "==0"), {"expect_entity": ["minecraft:item", ">=1"], "radius": 6}),
        test(6, "takes a disk from a hopper", put(0, 0, 0, D), put(0, 1, 0, "minecraft:hopper"), give(0, 1, 0, 0, "floppy_disk"), wait(30),
             has(0, 0, 0, "floppy_disk", "==1")),
        keeps("keeps its disk when its chunk reloads", put(0, 0, 0, D), give(0, 0, 0, 0, "floppy_disk"),
              seen=has(0, 0, 0, "floppy_disk", "==1"))),
    "printer": block(
        "Printer", "BlockPeripheral meta 3, TileEntityPrinter, ContainerPrinter", "horizontal", "full", horizontal(144, 148, 149),
        {"size": [176, 166], "title": "Printer", "slots": [[13, 35], *[[61 + 18 * i, y] for y in (22, 49) for i in range(6)]]},
        crafted("is made of seven stone, redstone and black dye", "printer", S, S, S, S, R, S, S, "minecraft:black_dye", S),
        test(3, "prints a page with ink and paper", put(0, 0, 0, C), put(-1, 0, 0, P), give(-1, 0, 0, 0, "minecraft:black_dye"),
             give(-1, 0, 0, 1, "minecraft:paper"), lua(0, 0, 0, *PRINT), said(0, 0, 0, "true"),
             has(-1, 0, 0, "printed_page", "==1"), has(-1, 0, 0, "minecraft:paper", "==0"), has(-1, 0, 0, "minecraft:black_dye", "==0")),
        test(3, "prints nothing without ink", put(0, 0, 0, C), put(-1, 0, 0, P), give(-1, 0, 0, 1, "minecraft:paper"),
             lua(0, 0, 0, 'p=peripheral.wrap("right")', tell("p.newPage()")), said(0, 0, 0, "false"), has(-1, 0, 0, "minecraft:paper", "==1")),
        test(6, "takes paper from a hopper above", put(0, 0, 0, P), put(0, 1, 0, "minecraft:hopper"), give(0, 1, 0, 0, "minecraft:paper", 2),
             wait(40), has(0, 0, 0, "minecraft:paper", "==2")),
        test(6, "gives its pages to a hopper below", put(0, 0, 0, "minecraft:hopper"), put(0, 1, 0, P), give(0, 1, 0, 7, "printed_page"),
             wait(40), has(0, 0, 0, "printed_page", "==1")),
        keeps("keeps its paper when its chunk reloads", put(0, 0, 0, P), give(0, 0, 0, 1, "minecraft:paper", 3),
              seen=has(0, 0, 0, "minecraft:paper", "==3"))),
    "monitor": block(
        "Monitor", "BlockPeripheral meta 2, TileEntityMonitor", "horizontal", "full", horizontal(96, 84, 80), None,
        crafted("is made of eight stone and a glass pane", "monitor", S, S, S, S, G, S, S, S, S),
        test(2, "joins the monitors beside it to one screen", put(0, 0, 0, "monitor[facing=north]"), is_block(0, 0, 0, r"piece\W+0\W"),
             put(1, 0, 0, "monitor[facing=north]"), wait(10), is_block(0, 0, 0, r"piece\W+[1-9]"), is_block(1, 0, 0, r"piece\W+[1-9]"),
             put(1, 0, 0, "minecraft:air"), wait(10), is_block(0, 0, 0, r"piece\W+0\W")),
        test(4, "is a screen for the computer beside it", put(0, 0, 0, C), put(-1, 0, 0, "monitor[facing=north]"), wait(10),
             lua(0, 0, 0, 'm=peripheral.wrap("right") m.write("abc")', tell("m.getCursorPos()")), said(0, 0, 0, "4"),
             lua(0, 0, 0, 'm=peripheral.wrap("right")', tell("m.isColor()")), said(0, 0, 0, "false")),
        test(4, "is bigger when more are joined", put(1, 0, 0, C), put(0, 0, 0, "monitor[facing=north]"), wait(10),
             lua(1, 0, 0, 'm=peripheral.wrap("right")', tell("m.getSize()")), said(1, 0, 0, "7"),
             put(-1, 0, 0, "monitor[facing=north]"), wait(10), lua(1, 0, 0, tell('peripheral.call("right","getSize")')),
             said(1, 0, 0, "18"))),
    "advanced_monitor": block(
        "Advanced Monitor", "BlockPeripheral meta 4, TileEntityMonitor", "horizontal", "full", horizontal(192, 180, 176), None,
        test(4, "has colours", put(0, 0, 0, C), put(-1, 0, 0, "advanced_monitor[facing=north]"), wait(10),
             lua(0, 0, 0, tell('peripheral.call("right","isColor")')), said(0, 0, 0, "true")),
        test(4, "tells the computer where it is touched", put(1, 0, 0, C), put(0, 0, 0, "advanced_monitor[facing=north]"), wait(10),
             lua(1, 0, 0, 'e,s=os.pullEvent("monitor_touch") os.setComputerLabel("="..e..s)'), {"interact": [0, 0, 0]}, wait(10),
             said(1, 0, 0, "monitor_touchright"))),
    "wireless_modem": block(
        "Wireless Modem", "BlockPeripheral meta 1, TileEntityWirelessModem", "all", [2, 2, 0, 14, 14, 3], {"all": f"{SHEET}48", "front": f"{SHEET}49", "right": f"{SHEET}49"}, None,
        crafted("is made of eight stone and a redstone torch", "wireless_modem", S, S, S, S, "minecraft:redstone_torch", S, S, S, S),
        test(2, "falls off when the block behind it goes", put(0, 0, 1, STONE), put(0, 0, 0, "wireless_modem[facing=south]"), wait(5),
             is_block(0, 0, 0, "facing[^a-z]+south"), put(0, 0, 1, "minecraft:air"), wait(10), is_block(0, 0, 0, "minecraft:air")),
        test(4, "lights up while a computer listens", put(0, 0, 0, C), put(-1, 0, 0, "wireless_modem[facing=east]"), wait(5),
             lua(0, 0, 0, 'rednet.open("right")'), is_block(-1, 0, 0, "active[^a-z]+true"),
             lua(0, 0, 0, 'rednet.close("right")'), is_block(-1, 0, 0, "active[^a-z]+false")),
        test(4, "sends messages between computers", put(0, 0, 0, C), put(-1, 0, 0, "wireless_modem[facing=east]"),
             put(3, 0, 0, C), put(2, 0, 0, "wireless_modem[facing=east]"), wait(5),
             lua(0, 0, 0, 'rednet.open("right") i,m=rednet.receive() os.setComputerLabel("="..m)'),
             lua(3, 0, 0, 'rednet.open("right") rednet.broadcast("ping")'), wait(10), said(0, 0, 0, "ping"), area=[8, 6])),
    "turtle": block(
        "Turtle", "BlockTurtle, TileEntityTurtle, ContainerTurtle, GuiTurtle", "horizontal", [2, 2, 2, 14, 14, 14],
        {"all": "drawn by the original's code"},
        {"size": [254, 217], "title": "Turtle", "slots": [[176 + 18 * (i % 4), 135 + 18 * (i // 4)] for i in range(16)]},
        crafted("is made of seven iron, a computer and a chest", "turtle", *["minecraft:iron_ingot"] * 4, "computer", "minecraft:iron_ingot",
                "minecraft:iron_ingot", CHEST, "minecraft:iron_ingot"),
        crafted("takes a tool and a modem on its sides", "turtle", *[None] * 3, "minecraft:diamond_pickaxe", "turtle", "wireless_modem",
                seen=[{"expect_data": [0, 0, 0, "pickaxe"]}, {"expect_data": [0, 0, 0, "modem"]}]),
        test(3, "runs the tunnel program", fuelled("pickaxe"), put(0, 0, 1, STONE), put(0, 1, 1, STONE), put(0, 0, 2, STONE), put(0, 1, 2, STONE),
             shell(0, 0, 0, "refuel", "tunnel 3"), wait(300), {"expect_blocks": [0, 0, 1, 0, 1, 2, STONE, "==0"]}, area=[8, 8]),
        test(3, "burns fuel to move", fuelled(), lua(0, 0, 0, tell("turtle.refuel()")), said(0, 0, 0, "true"),
             lua(0, 0, 0, tell("turtle.getFuelLevel()")), said(0, 0, 0, "160"), lua(0, 0, 0, "exit()"), shell(0, 0, 0, "go up"), is_block(0, 0, 0, "minecraft:air"),
             is_block(0, 1, 0, "turtle")),
        test(3, "stays where it is without fuel", turtle(), lua(0, 0, 0, tell("turtle.up()")), said(0, 0, 0, "false"), is_block(0, 0, 0, "turtle")),
        test(3, "digs with its pickaxe and keeps the block", turtle("pickaxe"), put(0, 0, 1, STONE), lua(0, 0, 0, tell("turtle.dig()")),
             said(0, 0, 0, "true"), is_block(0, 0, 1, "minecraft:air"), has(0, 0, 0, "minecraft:cobblestone", "==1")),
        test(3, "cannot dig without a tool", turtle(), put(0, 0, 1, STONE), lua(0, 0, 0, tell("turtle.dig()")), said(0, 0, 0, "false"),
             is_block(0, 0, 1, STONE)),
        test(3, "puts down blocks", turtle(), give(0, 0, 0, 0, "minecraft:oak_planks", 2), lua(0, 0, 0, tell("turtle.place()")),
             said(0, 0, 0, "true"), is_block(0, 0, 1, "minecraft:oak_planks"), has(0, 0, 0, "minecraft:oak_planks", "==1")),
        test(3, "kills creatures and takes what they drop", turtle("sword"), {"summon": "minecraft:pig", "at": [0, 0, 1], "nbt": "{NoAI:1b,Health:2f}"},
             wait(5), lua(0, 0, 0, tell("turtle.attack()"), pause=40), said(0, 0, 0, "true"), {"expect_entity": ["minecraft:pig", "==0"], "radius": 6},
             has(0, 0, 0, "minecraft:porkchop")),
        test(3, "crafts with a workbench", turtle(None, "workbench"), give(0, 0, 0, 0, "minecraft:oak_log"), lua(0, 0, 0, tell("turtle.craft()")),
             said(0, 0, 0, "true"), has(0, 0, 0, "minecraft:oak_planks", "==4")),
        test(4, "drops into a chest and takes from it", turtle(), put(0, 0, 1, CHEST), give(0, 0, 0, 0, "minecraft:dirt", 5),
             lua(0, 0, 0, tell("turtle.drop(3)")), has(0, 0, 1, "minecraft:dirt", "==3"), lua(0, 0, 0, tell("turtle.suck()")),
             has(0, 0, 1, "minecraft:dirt", "==0"), has(0, 0, 0, "minecraft:dirt", "==5")),
        test(4, "sends messages with its own modem", turtle(None, "modem"), put(3, 0, 0, C), put(2, 0, 0, "wireless_modem[facing=east]"), wait(5),
             lua(3, 0, 0, 'rednet.open("right") i,m=rednet.receive() os.setComputerLabel("="..m)'),
             lua(0, 0, 0, 'rednet.open("right") rednet.broadcast("ping")'), wait(10), said(3, 0, 0, "ping"), area=[8, 6]),
        test(6, "takes items from a hopper", turtle(), put(0, 1, 0, "minecraft:hopper"), give(0, 1, 0, 0, "minecraft:dirt", 2), wait(40),
             has(0, 0, 0, "minecraft:dirt", "==2")),
        keeps("keeps its items when its chunk reloads", turtle("pickaxe"), give(0, 0, 0, 3, "minecraft:dirt", 5),
              seen=has(0, 0, 0, "minecraft:dirt", "==5")),
        test(5, "keeps its fuel and tool when its chunk reloads", fuelled("pickaxe"), lua(0, 0, 0, "turtle.refuel()"), {"reload_chunk": True},
             wait(10), lua(0, 0, 0, tell("turtle.getFuelLevel()")), said(0, 0, 0, "160"), put(0, 0, 1, STONE),
             lua(0, 0, 0, tell("turtle.dig()")), said(0, 0, 0, "true"))),
}

#: Why these are not RedPower's blocks of the same name.
OTHERS = {"disk_drive": "holds a floppy disk for a computer beside it; RedPower's boots its 6502 over ribbon cable",
          "monitor": "a screen that joins its neighbours and shows what a program writes; RedPower's shows its own CPU's text"}
READER = 'opens it to read'
SHEETS = [f"printed_page[minecraft:custom_data={{title:\"{n}\"}}]" for n in "ab"]


def paper(name, title, damage):
    """A page can be read in the hand."""
    return title, f"ItemPrintout damage {damage}, GuiPrintout", {"sprite": f"{SHEET}{160 + damage}", "max_stack": 1, "durability": None, "use": READER}, [
        test(2, "is read in the hand", {"hold": f"{MOD}:{name}"}, {"look": [0, -30]}, {"ctl": ["mouse", "right", "click"]}, wait(5),
             {"ctl": ["ui"], "expect": r'"screen": "(?!playing)'}, close())]


ITEMS = {
    "floppy_disk": ("Floppy Disk", "ItemDisk", {"sprite": f"{SHEET}64", "max_stack": 1, "durability": None}, [
        test(3, "carries files from one computer to another", put(0, 0, 0, C), put(1, 0, 0, D), put(2, 0, 0, C), give(1, 0, 0, 0, "floppy_disk"),
             wait(10), lua(0, 0, 0, 'f=fs.open("disk/a","w") f.write("moved") f.close()'),
             lua(2, 0, 0, 'f=fs.open("disk/a","r")', tell("f.readAll()")), said(2, 0, 0, "moved"), area=[8, 6]),
        test(3, "bears the label a program gives it", put(0, 0, 0, C), put(1, 0, 0, D), give(1, 0, 0, 0, "floppy_disk"), wait(10),
             shell(0, 0, 0, "label set left games"), {"expect_data": [1, 0, 0, "games"]}),
        crafted("is made of redstone and paper", "floppy_disk", R, "minecraft:paper"),
        crafted("takes the colour of a dye", "floppy_disk", "floppy_disk", "minecraft:red_dye", seen={"expect_data": [0, 0, 0, "dyed_color"]})]),
    "printed_page": paper("printed_page", "Printed Page", 0),
    "printed_pages": paper("printed_pages", "Printed Pages", 1),
    "printed_book": paper("printed_book", "Printed Book", 2),
}
ITEMS["printed_pages"][3].append(crafted("is two pages and string", "printed_pages", *SHEETS, "minecraft:string"))
ITEMS["printed_book"][3].append(crafted("is a page, leather and string", "printed_book", SHEETS[0], "minecraft:leather", "minecraft:string"))


def attributes(scenarios):
    return [f"L{s['level']}: {s['covers'][0]}" for s in scenarios]


def write(path, data):
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(data, indent=2, ensure_ascii=False) + "\n", encoding="utf-8", newline="\n")


def main():
    outline = {"mod": MOD, "version": "1.5 (Minecraft 1.4.7)", "blocks": [], "items": [], "features": [
        {"id": "lua", "name": "The Lua machine and its APIs", "java": "LuaJLuaMachine, apis/*", "spec": "4"},
        {"id": "craftos", "name": "CraftOS and its programs", "java": "lua/bios.lua, lua/rom", "spec": "4"},
        {"id": "rednet", "name": "Wireless messages", "java": "WirelessNetwork, rom/apis/rednet", "spec": "3.4"},
        {"id": "turtles", "name": "Turtles, their tools and recipes", "java": "dan200.turtle.shared", "spec": "2.4"}], "scenarios": []}
    for kind, all_of in (("blocks", BLOCKS), ("items", ITEMS)):
        for name, (title, java, facts, scenarios) in all_of.items():
            apart = {"not_shared": OTHERS[name]} if name in OTHERS else {}
            outline[kind].append({"id": name, "name": title, "java": java, **apart, "attributes": attributes(scenarios)})
            write(PLAN / f"{MOD}.contract" / f"{name}.json", {**facts, "scenarios": [
                {"for": [name], **s, "name": f"{name}: {s['name']}"} for s in scenarios]})
    write(PLAN / f"{MOD}.features.json", outline)


if __name__ == "__main__":
    main()
