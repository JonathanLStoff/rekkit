"""Mail: the mailbox, trade station and stamp collector (1.7.10 BlockMail). The letters, stamps and catalogue are
gen_gear_items.py's. Run with `python mods/forustry/gen_mail.py`."""

import json

import gen_lib as g
from gen_core_blocks import ATTRIBUTES, attribute, contract, proves
from gen_steps import CHEST, holds, items, put, shows, test, wait

# name: (title, sprite set, sprites of down, up, north, south, west, east, menu slots, gui)
BLOCKS = {
    "mail_mailbox": ("Mailbox", "mailbox", (0, 1, 2, 2, 2, 2), 84, "mailbox"),
    "mail_trade_station": ("Trade Station", "tradestation", (0, 1, 2, 3, 4, 4), 40, "mailtrader2"),
    "mail_stamp_collector": ("Stamp Collector", "philatelist", (0, 1, 2, 3, 2, 2), 28, "philatelist"),
}
F = "forustry:"

for source in ("mailbox", "mailtrader2", "philatelist", "tradername", "mailalert"):
    g.art(source, source, kind="gui")
g.write(g.DATA / "horizon/menu/mail_trade_name.json", {"slots": 1, "data_slots": 1})

CLEAR, ESC = {"command": "clear @a"}, [{"key": "escape"}, wait(5)]
USED = [{"look": [0, -60]}, {"use_item": 0.2}, wait(5)]  # at the sky: a letter used at a mailbox is posted
STAMPS = (1, 2, 5, 10, 20, 50, 100)
DIRT, EMERALD, PAPER, COBBLE = "minecraft:dirt", "minecraft:emerald", "minecraft:paper", "minecraft:cobblestone"


def full(item):
    return item if ":" in item else F + item


def give(item, count=1):
    return {"give": full(item), "count": count}


def move(hotbar, to):
    return [{"click_slot": hotbar}, {"click_slot": to}]


def slot(n, item, count="==1"):
    return {"expect_slot": [n, full(item), count]}


def screen(n):
    return {"ctl": ["ui"], "expect": f"slot-{n}"}


def have(item, count):
    return {"expect_item": [full(item), count]}


def look(pos):
    return [{"interact": pos}, wait(5)]


def station(name, pos):
    """A trade station named `name` that sells a dirt for an emerald, its screen open."""
    return [{"command": "gamemode survival @a"}, CLEAR, give(DIRT), give(EMERALD), put(*pos, "mail_trade_station"),
            {"interact": pos, "keep": True}, wait(5), {"ctl": ["type", name]}, {"ctl": ["key", "key.keyboard.enter"]}, wait(10), screen(339),
            move(0, 300), move(1, 301)]


def stocked(*stacks):
    """Into the station's open screen, from an empty hotbar: (item, count, station slot)."""
    return [[give(item, count) for item, count, _ in stacks], [move(n, to) for n, (_, _, to) in enumerate(stacks)]]


def letter(to):
    """A blank letter already addressed to the trade station `to`: its carrier button has no step."""
    saved = {"processed": False, "state": "Fresh", "sender": None, "recipient": {"trader": True, "name": to},
             "text": "", "slots": [None] * 22}
    return {"hold": f"{F}letters[custom_data={{\"forustry:letter\":'{json.dumps(saved, separators=(',', ':'))}'}}]"}


def post(mailbox):
    return [{"use": F + "letters", "on": mailbox}, wait(10)]


def order(to, mailbox, *stamps):
    """With no screen open: a letter paying an emerald to `to`, stamped with `stamps`, posted at `mailbox`."""
    return [CLEAR, letter(to), give(EMERALD), [give(f"stamps_{v}n") for v in stamps], USED, screen(321),
            move(1, 300), [move(n + 2, 318 + n) for n in range(len(stamps))], ESC, post(mailbox), have("letters", "==0")]


def virtual(name, pos, mailbox, *stamps):
    return [put(*mailbox, "mail_mailbox"), station(name, pos), ESC, {"command": f"forustry mail virtualize {name}"},
            order(name, mailbox, *(stamps or (2,)))]


def named(name, made):
    """`made`, its station called `name` and the level in each repeat of the steps."""
    title = made["name"].rsplit(" (", 1)[0]
    more = made.pop("more", [])
    return [made, *(json.loads(json.dumps({**made, "name": f"{title} ({level})", "level": level, "covers": covers})
                               .replace(name, f"{name}{level}")) for level, covers in more)]


def at(name, level):
    return name, next(i for i, a in enumerate(ATTRIBUTES[name]) if a.startswith(f"L{level}: "))


BOX, SHOP = [-2, 0, 0], [0, 0, 0]
COLLECT = [(-2, 0, 2), (-1, 0, 2), (0, 0, 2), (1, 0, 2), (-2, 0, 3), (-1, 0, 3), (0, 0, 3)]
FILTERED = put(*SHOP, "mail_stamp_collector", Items=items("forustry:stamps_100n", "forustry:stamps_100n"))

MORE = {
    "mail_mailbox": [
        *named("PostShop", proves("a stamped letter is posted and the answer waits in the box",
               [at("letters", 4), at("mail_mailbox", 3), at("mail_mailbox", 5)],
               put(*BOX, "mail_mailbox"), station("PostShop", SHOP), ESC,
               {"command": "forustry mail virtualize PostShop"},
               CLEAR, give("letters", 2), {"hold": F + "letters"}, USED,
               {"expect_message": "(?i)one letter at a time|wrongstacksize"},
               CLEAR, letter("PostShop"), give(EMERALD), USED, move(1, 300), ESC, post(BOX),
               {"expect_message": "(?i)postage|postpaid|post.paid|stamp"}, have("letters", "==1"),
               order("PostShop", BOX, 2), {"reload_chunk": True}, wait(5), look(BOX), screen(383),
               slot(300, "letters", ">=1"))),
        proves("hoppers neither fill nor drain a mailbox", [at("mail_mailbox", 6)],
               virtual("HopShop", SHOP, [-2, 1, 0]),
               put(-2, 0, 0, "minecraft:hopper"), put(-2, 2, 0, "minecraft:hopper", Items=items(DIRT)), wait(60),
               holds(-2, 2, 0, DIRT, "==1"), holds(-2, 0, 0, F + "letters", "==0")),
    ],
    "mail_trade_station": [
        proves("a trade station sells what a mailed letter pays for", [at("mail_trade_station", 3)],
               put(*BOX, "mail_mailbox"), station("Grocer", SHOP),
               stocked((PAPER, 4, 305), ("stamps_2n", 1, 311), ("stamps_1n", 1, 312), (DIRT, 1, 330)), ESC,
               order("Grocer", BOX, 2), look(SHOP), screen(339), slot(315, EMERALD), slot(330, DIRT, "==0"),
               slot(311, "stamps_2n", "==0"), slot(305, PAPER, "==2")),
        proves("a virtual trade station trades with nothing of its own", [at("mail_trade_station", 3)],
               virtual("Endless", SHOP, BOX), look(SHOP), screen(339), slot(315, EMERALD), slot(300, DIRT)),
        proves("a trade station keeps its goods and what a hopper brought", [at("mail_trade_station", 5)],
               station("Keeper", SHOP), ESC, put(0, 1, 0, "minecraft:hopper", Items=items((PAPER, 3))), wait(60),
               {"reload_chunk": True}, wait(5), {"setblock": [0, 1, 0, "minecraft:air"]}, CLEAR, look(SHOP),
               slot(300, DIRT), slot(301, EMERALD), slot(305, PAPER, "==3")),
        proves("hoppers supply a trade station and drain only its payment", [at("mail_trade_station", 6)],
               put(1, 0, 0, CHEST), put(0, 0, 0, "minecraft:hopper[facing=east]"), put(*BOX, "mail_mailbox"),
               station("Depot", [0, 1, 0]), ESC,
               put(0, 2, 0, "minecraft:hopper",
                   Items=items(COBBLE, (PAPER, 4), ("forustry:stamps_1n", 3), (DIRT, 3))),
               wait(160), holds(0, 2, 0, COBBLE, "==1"), holds(0, 2, 0, PAPER, "==0"), CLEAR, look([0, 1, 0]),
               slot(305, PAPER, "==4"), slot(311, "stamps_1n", "==3"), slot(330, DIRT, "==3"),
               holds(1, 0, 0, DIRT, "==0"), ESC, order("Depot", BOX, 2), wait(40), holds(1, 0, 0, EMERALD, "==1"),
               holds(1, 0, 0, PAPER, "==0"), holds(1, 0, 0, DIRT, "==0"), look([0, 1, 0]), slot(300, DIRT),
               slot(315, EMERALD, "==0")),
    ],
    "mail_stamp_collector": [
        proves("the post office counts each stamp tier and a collector takes it out",
               [at("mail_stamp_collector", 3), *[at(f"stamps_{v}n", 5) for v in STAMPS]],
               virtual("Philately", [2, 0, 0], BOX, 1, 2, 5, 10), order("Philately", BOX, 20, 50, 100),
               {"reload_chunk": True}, wait(5),
               [put(*pos, "mail_stamp_collector", Items=items(f"forustry:stamps_{v}n"))
                for pos, v in zip(COLLECT, STAMPS)],
               wait(60), [holds(*pos, F + f"stamps_{v}n", ">=2") for pos, v in zip(COLLECT, STAMPS)]),
        proves("a collector keeps its stamps", [at("mail_stamp_collector", 5)], FILTERED, wait(5),
               holds(*SHOP, F + "stamps_100n", ">=2"), {"reload_chunk": True}, wait(5),
               holds(*SHOP, F + "stamps_100n", ">=2")),
        proves("a hopper drains a collector's stamps and pushes no junk in", [at("mail_stamp_collector", 6)],
               put(0, 1, 0, "mail_stamp_collector", Items=items("forustry:stamps_100n", "forustry:stamps_100n")),
               put(0, 0, 0, "minecraft:hopper[facing=east]"), put(0, 2, 0, "minecraft:hopper", Items=items(DIRT)),
               wait(60), holds(0, 2, 0, DIRT, "==1"), holds(0, 0, 0, F + "stamps_100n", ">=1")),
    ],
}

for name, (title, sheet, faces, slots, gui) in BLOCKS.items():
    g.block(name, title, 1.5, tool="pickaxe", sounds="minecraft:iron_block", requires_tool=False,
            states={"facing": {"type": "enum", "values": ["north", "south", "west", "east"]}}, default={"facing": "north"})
    refs, sprites = {}, {}
    for side, index in zip(g.SIDES, faces):
        refs[side] = g.art(f"{sheet}.{index}", f"{name}_{index}")
        sprites[side] = f"{name}_{index}"
    g.cube(name, sprites)
    g.held(name, f"block/{name}")
    g.blockstate(name, {f"facing={way}": (name, turn) for way, turn in g.TURN.items()})
    g.write(g.DATA / f"horizon/menu/{name}.json", {"slots": slots, "data_slots": 24})
    steps = [put(0, 0, 0, name), {"interact": [0, 0, 0]}, wait(5), {"ctl": ["ui"], "expect": "slot-"}]
    if name == "mail_trade_station":
        steps = [put(0, 0, 0, name), {"interact": [0, 0, 0]}, wait(5), {"ctl": ["type", "Shop1"]},
                 {"ctl": ["key", "key.keyboard.enter"]}, wait(10), ESC, {"interact": [0, 0, 0]}, wait(5),
                 {"ctl": ["ui"], "expect": "slot-339"}]
    contract(name, [test(f"{title} opens its own screen", 4, attribute(name, 2)[1], steps),
                      test(f"{title} is placed", 1, attribute(name, 0)[1],
                           put(0, 0, 0, name), wait(5), shows(0, 0, 0, F + name, ".*facing")), *MORE[name]],
               shape="full", facing="horizontal", faces=refs, gui=f"forustry/textures/gui/{gui}.png", energy=None)

g.recipe("mail_mailbox", [" # ", "#Y#", "XXX"],
         {"#": "#c:ingots/tin", "X": "#c:chests/wooden", "Y": F + "sturdy_casing"}, result="mail_mailbox")
g.recipe("mail_trade_station", ["Z#Z", "#Y#", "XWX"],
         {"#": F + "electron_tube_bronze", "X": "#c:chests/wooden", "Y": F + "sturdy_casing", "Z": F + "electron_tube_iron",
          "W": F + "circuit_board_refined"}, result="mail_trade_station")
