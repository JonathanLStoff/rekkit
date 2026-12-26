"""Markers, the filler, and the way from a marker box through the architect table and the library to the builder."""

from gen_lib import MOD
from gen_steps import became, check, holds, items, keeps, merge, put, read, saved, sees, shows, side, test, wait

COBBLE = "minecraft:cobblestone"
BRICKS = "minecraft:bricks"
PIPE, WIRE = f"{MOD}:pipe_items_cobblestone", f"{MOD}:pipe_wire_red"
LINKED = r"origin\W+-?\d"
ALONE = r"origin\W+null"
CLICK_A = {"interact": [4, 1, 4]}


def mark(x, z):
    return put(x, 0, z, "marker")


def filler(mj, left=(COBBLE, 64)):
    """A filler with the fill pattern beside a marked box of 3 by 3."""
    return [mark(1, 1), mark(3, 1), mark(1, 3), {"interact": [1, 0, 1]}, wait(5),
            put(1, 0, 0, "filler", mj=mj, Items=items(*[BRICKS] * 9, left)), wait(80)]


#: What the marked box holds.
INSIDE = (put(5, 1, 5, COBBLE), put(6, 1, 6, COBBLE))


def drawn(kind, inside=INSIDE):
    """An architect table beside a marked box with `inside` in it; its slot 1 has the written `kind` at the end."""
    # One stone under each marker (y 0, not a floor: a template's row 0 is built at the builder's height), cleared by CLEARED.
    return [put(4, 0, 4, "minecraft:stone"), put(6, 0, 4, "minecraft:stone"), put(4, 0, 6, "minecraft:stone"),
            put(4, 1, 4, "marker"), put(6, 1, 4, "marker"), put(4, 1, 6, "marker"), {"tp": [4, 0, 1]}, CLICK_A, wait(5), *inside,
            put(3, 1, 4, "architect_table[facing=north]", Items=items(f"{MOD}:{kind}")), wait(230)]


#: Takes the original away and leaves the table on its own.
CLEARED = [put(x, 1, z, "minecraft:air") for x, z in ((5, 5), (6, 6))] + [put(x, 0, z, "minecraft:air") for x, z in ((4, 4), (6, 4), (4, 6))]


def built(kind="template", path=(), facing="north", inside=INSIDE, stock=((COBBLE, 10),)):
    """The written item goes down a hopper into a builder with `stock`."""
    return [drawn(kind, inside), CLEARED, *path, put(2, 0, 4, f"builder[facing={facing}]", mj="5000.0f", Items=items(None, *stock)),
            put(3, 0, 4, "minecraft:hopper[facing=west]"), wait(20), holds(2, 0, 4, f"{MOD}:{kind}", "==1"), wait(700)]


def placed(count):
    return {"expect_blocks": [-2, 0, -1, 12, 4, 19, COBBLE, count]}


ROOM = [14, 20, 8]
LIBRARY = [176, 225]
NUMBERED = r"bpt\W+[1-9]"


def press(x, y):
    return {"click_at": [x, y], "size": LIBRARY}


#: A written template goes down a hopper into a library, which reads it into its book.
SHELVED = [drawn("template"), [put(x, 0, 3, "minecraft:air") for x in (2, 3, 4)], put(2, 0, 4, "blueprint_library"),
           put(3, 0, 4, "minecraft:hopper[facing=west]"), wait(140), sees(2, 0, 4, r"page.*\.bpt")]

SCENARIOS = {
    "marker": [
        test("falls with its block", 2, "stands on a full block and drops when that goes", put(1, 0, 1, "minecraft:stone"),
             put(1, 1, 1, "marker"), wait(5), became(1, 1, 1, f"{MOD}:marker"), put(1, 0, 1, "minecraft:air"), wait(5),
             became(1, 1, 1, "minecraft:air"), {"expect_entity": ["minecraft:item", ">=1"], "radius": 6}),
        test("links and lets go", 2, "placed and broken like a block; shows its laser signals when linked", mark(1, 1), mark(3, 1),
             {"interact": [1, 0, 1]}, wait(5), sees(1, 0, 1, LINKED), sees(3, 0, 1, LINKED), {"break": [3, 0, 1]}, wait(10),
             shows(3, 0, 1, "minecraft:air"), sees(1, 0, 1, ALONE)),
        test("three form a box", 3, "three markers set their axis vectors and form one shared box, capped at 64", mark(1, 1),
             mark(3, 1), mark(1, 3), {"interact": [1, 0, 1]}, wait(5), [sees(x, 0, z, LINKED) for x, z in ((1, 1), (3, 1), (1, 3))]),
        test("not over 63 blocks", 3, "three markers set their axis vectors and form one shared box, capped at 64", mark(0, 1),
             mark(64, 1), {"interact": [0, 0, 1]}, wait(5), {"ctl": ["command", "data get block {x} {y} {z}"], "at": [0, 0, 1],
                                                             "expect": r"^(?!.*origin\W+-?\d)"},
             mark(63, 1), {"interact": [0, 0, 1]}, wait(5), sees(0, 0, 1, LINKED), area=[66, 6]),
        test("a filler takes the box", 4, "a filler or builder next to the marker reads the box", filler("0.0f"),
             sees(1, 0, 0, r"area\W+-?\d"), [shows(x, 0, z, "minecraft:air") for x, z in ((1, 1), (3, 1), (1, 3))]),
    ],
    "filler": [
        keeps("its box and its pattern", filler("0.0f"), at=(1, 0, 0), seen=[r"area\W+-?\d", r"pattern\W+FillAll", COBBLE]),
        test("its screen shows its slots", 2, "36 slots: a 3x3 pattern grid and 27 storage slots; GUI 175 x 240",
             put(0, 0, 0, "filler"),
             merge(0, 0, 0, Items=items(BRICKS, *[None] * 34, (COBBLE, 5))), {"interact": [0, 0, 0]},
             {"expect_slot": [300, BRICKS, "==1"]}, {"expect_slot": [335, COBBLE, "==5"]}),
        test("25 MJ a block", 3, "fills the marker box with the stack, costing 25 MJ per block placed", filler("100.0f"),
             {"expect_blocks": [1, 0, 1, 3, 0, 3, COBBLE, ">=3"]}, {"expect_blocks": [1, 0, 1, 3, 0, 3, COBBLE, "<=4"]}),
        test("fills the whole box", 4, "the 3x3 recipe picks the pattern and the fill runs to completion", filler("1000.0f"),
             {"expect_blocks": [1, 0, 1, 3, 0, 3, COBBLE, "==9"]}, holds(1, 0, 0, COBBLE, "==55"), sees(1, 0, 0, r"\bdone\W+1b")),
    ],
    "architect_table": [
        keeps("its box", mark(1, 1), mark(3, 1), mark(1, 3), {"interact": [1, 0, 1]}, wait(5), put(0, 0, 1, "architect_table"),
              at=(0, 0, 1), seen=[r"area\W+-?\d"]),
        test("its screen shows its slots", 2, "two slots, input at (55,35) and output at (114,35)", put(0, 0, 0, "architect_table"),
             merge(0, 0, 0, Items=items(f"{MOD}:template", f"{MOD}:blueprint")), {"interact": [0, 0, 0]},
             {"expect_slot": [300, f"{MOD}:template", "==1"]}, {"expect_slot": [301, f"{MOD}:blueprint", "==1"]}),
        test("starts with a blank item", 3, "starts computing only with a blueprint item in slot 0 and an empty slot 1", mark(1, 1),
             mark(3, 1), mark(1, 3), {"interact": [1, 0, 1]}, wait(5), put(0, 0, 1, "architect_table"), wait(10),
             sees(0, 0, 1, r"computing\W+false"), merge(0, 0, 1, Items=items(f"{MOD}:template", f"{MOD}:template")), wait(10),
             sees(0, 0, 1, r"computing\W+false"), merge(0, 0, 1, Items=items(f"{MOD}:template")), wait(10),
             sees(0, 0, 1, r"computing\W+true")),
        test("writes what is in the box", 4, "writes a template or blueprint item from a marker box", drawn("template"),
             holds(3, 1, 4, f"{MOD}:template", "==1"), sees(3, 1, 4, NUMBERED), area=ROOM),
    ],
    "template": [
        test("is written by the table", 2, "the architect writes a template item into its output slot", drawn("template"),
             sees(3, 1, 4, r"Slot\W+1b"), sees(3, 1, 4, NUMBERED), area=ROOM),
        test("a builder reads it", 3, "holds the template data the builder reads", built("template"), placed("==2"), area=ROOM),
    ],
    "blueprint": [
        test("is written by the table", 2, "the architect writes a blueprint item into its output slot", drawn("blueprint"),
             sees(3, 1, 4, r"Slot\W+1b"), sees(3, 1, 4, NUMBERED), area=ROOM),
        test("a builder builds it", 3, "the builder builds the blocks it holds", built("blueprint"), placed("==2"), area=ROOM),
        test("copies a pipe's wires", 4, "keeps the wires and gate of a pipe, and the builder pays for them",
             built("blueprint", inside=[put(5, 1, 5, "pipe_items_cobblestone", kit_live="1b", kit=saved({"wires": [True, False, False, False]}))],
                   stock=((PIPE, 2), (WIRE, 2))), holds(2, 0, 4, PIPE, "==1"), holds(2, 0, 4, WIRE, "==1"),
             {"expect_blocks": [-2, 0, -1, 12, 4, 19, PIPE, "==1"]}, area=ROOM),
    ],
    "builder": [
        keeps("its path and its items", put(1, 0, 0, "path_marker"), put(5, 0, 0, "path_marker"), {"interact": [1, 0, 0]}, wait(5),
              put(0, 0, 0, "builder", Items=items(None, (COBBLE, 9))), seen=[r"path\W+-?\d", COBBLE]),
        test("its screen shows its slots", 2, "28 slots, one blueprint input and 27 storage; GUI 176 x 225", put(0, 0, 0, "builder"),
             merge(0, 0, 0, Items=items(f"{MOD}:template", *[None] * 26, (COBBLE, 5))), {"interact": [0, 0, 0]},
             {"expect_slot": [300, f"{MOD}:template", "==1"]}, {"expect_slot": [327, COBBLE, "==5"]}),
        test("takes no MJ with nothing to build", 2, "powerRequest is 0 without a blueprint, so the MJ stays out of it",
             put(0, 0, 0, "builder", mj="5000.0f"), wait(10), sees(0, 0, 0, r"mj_shut\W+1")),
        test("pays for each step", 3, "each path step costs 25 MJ and advances the build", built(), placed("==2"),
             holds(2, 0, 4, COBBLE, "==8"), read(2, 0, 4, "mj", "left"), check("$left <= 4950"), area=ROOM),
        test("builds along a path", 4, "builds the blueprint along the path marker chain",
             built(path=[put(2, 0, 5, "path_marker"), put(2, 0, 14, "path_marker"),
                         {"tp": [0, 0, 4]}, {"interact": [2, 0, 5]}, wait(10)]),
             wait(600), placed(">=4"), area=ROOM),
    ],
    "path_marker": [
        test("searches and links", 2, "places as a marker with two path links", put(0, 0, 0, "path_marker"),
             {"interact": [0, 0, 0]}, wait(5), shows(0, 0, 0, f"{MOD}:path_marker", side("linking", True)),
             put(4, 0, 2, "path_marker"), wait(5), sees(0, 0, 0, r"links\W+-?\d"), sees(4, 0, 2, r"links\W+-?\d"), area=[12, 8]),
        test("links to the nearest", 3, "links to the nearest free path marker within 64 blocks and forms a chain",
             put(0, 0, 0, "path_marker"), put(2, 0, 0, "path_marker"), put(5, 0, 0, "path_marker"), {"interact": [0, 0, 0]}, wait(5),
             sees(2, 0, 0, r"links\W+-?\d"), {"ctl": ["command", "data get block {x} {y} {z}"], "at": [5, 0, 0],
                                              "expect": r"^(?!.*links\W+-?\d)"},
             {"interact": [2, 0, 0]}, wait(5), sees(5, 0, 0, r"links\W+-?\d"), area=[12, 8]),
        test("a builder takes the chain", 4, "a builder beside the chain takes the chain as its path", put(1, 0, 0, "path_marker"),
             put(5, 0, 0, "path_marker"), {"interact": [1, 0, 0]}, wait(5), put(0, 0, 0, "builder"), wait(5),
             sees(0, 0, 0, r"path\W+-?\d"), shows(1, 0, 0, "minecraft:air"), shows(5, 0, 0, "minecraft:air"), area=[12, 8]),
    ],
    "blueprint_library": [
        keeps("its page and its items", SHELVED, at=(2, 0, 4), seen=[r"page.*\.bpt", NUMBERED], area=ROOM),
        test("its screen shows its slots", 2, "four item slots; names listed 12 per page", put(0, 0, 0, "blueprint_library"),
             merge(0, 0, 0, Items=items(None, f"{MOD}:template", None, f"{MOD}:blueprint")), {"interact": [0, 0, 0]},
             {"expect_slot": [301, f"{MOD}:template", "==1"]}, {"expect_slot": [303, f"{MOD}:blueprint", "==1"]}),
        test("its buttons work", 3, "next, previous, lock and delete commands work on the page", SHELVED,
             {"interact": [2, 0, 4]}, press(130, 120), sees(2, 0, 4, r"locked\W+true"),
             press(130, 120), sees(2, 0, 4, r"locked\W+false"), press(20, 28), sees(2, 0, 4, r"selected\W+0"),
             press(130, 30), sees(2, 0, 4, r"selected\W+null"), press(105, 30), sees(2, 0, 4, r"page.*\.bpt"),
             press(20, 28), sees(2, 0, 4, r"selected\W+0"), press(105, 120), sees(2, 0, 4, r"selected\W+null"), area=ROOM),
        test("writes a stored one on a blank", 4, "stored blueprints can be taken out and fed to the builder", SHELVED,
             {"interact": [2, 0, 4]}, press(20, 28), {"key": "escape"},
             merge(2, 0, 4, Items=items(None, None, f"{MOD}:template")), wait(120), sees(2, 0, 4, r"Slot\W+3b"),
             sees(2, 0, 4, NUMBERED), area=ROOM),
    ],
}
