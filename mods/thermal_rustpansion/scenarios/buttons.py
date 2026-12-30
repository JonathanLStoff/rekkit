"""Button-set modes and faces: the extruder, precipitator, insolator and transposer screens, the cells' face buttons and
the tesseract's send buttons. A screen opens with a right-click (a "use" on the block) and click_at presses a button
(176x166 screen; the rects are in hooks/src/glue/screens.rs, cells.rs and tesseracts.rs). Each check reads a result
only the press can make."""

import re

from gen_steps import holds, items, merge, put, sees, test, wait, water
from scenarios.crafting import FEATURE_ENTRIES

MOD = "thermal_rustpansion"
SCREEN = [176, 166]
EXTRUDER = f"{MOD}:extruder"
PRECIPITATOR = f"{MOD}:precipitator"
INSOLATOR = f"{MOD}:insolator"
TRANSPOSER = f"{MOD}:transposer"
TESSERACT = f"{MOD}:tesseract"
CREATIVE = f"{MOD}:cell_creative"
BASIC = f"{MOD}:cell_basic"
COBBLE = "minecraft:cobblestone"
STONE = "minecraft:stone"
OBSIDIAN = "minecraft:obsidian"
SNOWBALL = "minecraft:snowball"
SNOW = "minecraft:snow"
ICE = "minecraft:ice"
WHEAT_SEEDS = "minecraft:wheat_seeds"
FERTILIZER = "thermal_rustpansion:fertilizer"
BUCKET = "minecraft:bucket"
COAL_BUCKET = "thermal_rustpansion:coal_bucket"
COAL = "thermal_rustpansion:coal"
CHEST = "minecraft:chest"
HOPPER = "minecraft:hopper"
TWO_TANKS = f'[{{Fluid:"minecraft:lava",Amount:1000}},{{Fluid:"minecraft:water",Amount:1000}}]'
RF_SOME = r"stored_rf\W+[1-9]"
RF_LOW = r"stored_rf\W+\d{1,3}\b"
RF_HIGH = r"stored_rf\W+[1-9]\d{3,}\b"
NORTH, SOUTH = 2, 3  # Side::ALL indexes: Down, Up, North, South, West, East

# Screen points (the centre of each button's rect).
EXTRUDER_MODE = [[58, 27], [88, 27], [118, 27]]
PRECIPITATOR_MODE = [[58, 27], [88, 27], [118, 27]]
INSOLATOR_LOCK = [88, 61]
TRANSPOSER_EMPTY = [126, 57]
# The tesseract's screen is 176 wide with a tab of 108 beside it; the tab's buttons lie 18 apart.
TESSERACT_SCREEN = [284, 166]
TESSERACT_ITEMS, TESSERACT_FLUIDS, TESSERACT_ENERGY, TESSERACT_REDSTONE, TESSERACT_ACCESS = (
    [256, 14 + 18 * row] for row in range(5))
TESSERACT_NUMBER, TESSERACT_SET, TESSERACT_CLEAR = [115, 32], [141, 28], [161, 28]
TESSERACT_NAME, TESSERACT_ADD, TESSERACT_REMOVE = [60, 48], [147, 48], [163, 48]
TESSERACT_LINE = [40, 63]
ERASE = {"ctl": ["key", "backspace", "tap"]}


def attr(item, start):
    """The attribute text of `item` that starts with `start`, without its level prefix (as `covers` takes it)."""
    for text in FEATURE_ENTRIES.get(item, []):
        body = re.sub(r"^L\d: ", "", text)
        if body.startswith(start):
            return body
    raise KeyError(f"{item}: no attribute starts with {start!r}")


def open_screen(x, y, z):
    """Right-clicks the block at [x, y, z] with a stick, which opens its screen."""
    return [{"use": "minecraft:stick", "on": [x, y, z], "keep": True}, wait(8)]


def press(x, y, z, at, right=False, size=SCREEN):
    """Opens the block's screen, clicks the point `at` (a right click when `right`) and closes the screen."""
    click = {"click_at": at, "size": size}
    if right:
        click["right"] = True
    return [open_screen(x, y, z), click, wait(5), {"ctl": ["close"]}, wait(3)]


def dial(x, y, z, *does):
    """Opens the tesseract's screen, clicks each point and types each text in turn, and closes the screen."""
    steps = [open_screen(x, y, z)]
    for what in does:
        step = {"click_at": what, "size": TESSERACT_SCREEN} if isinstance(what, list) else what
        steps += [{"ctl": ["type", what]} if isinstance(what, str) else step, wait(3)]
    return steps + [wait(2), {"ctl": ["close"]}, wait(3)]


def tune(x, y, z, number):
    """Types the tesseract's frequency and presses the check. Its box starts with the current one: erased first."""
    return dial(x, y, z, TESSERACT_NUMBER, *[ERASE] * 3, number, TESSERACT_SET)


def face(index):
    """A cell's face button for Side::ALL[index]: rects at x 154, y 10 + 12 * index, centre x 163."""
    return [163, 16 + 12 * index]


def cell_faces(tier):
    """A cell's Off and Out faces. The Off face takes no RF from the creative cell south of it; the Out face on the
    cell at x 2 sends RF into the basic cell north of it. A control cell with no press takes RF on the same face."""
    block = f"{MOD}:cell_{tier}"
    return test(f"GUI: {tier} cell's south button sets Off (no RF) and north sets Out (RF sent on)", 6,
                attr(f"cell_{tier}", "each face is off"),
                put(0, 0, 0, block), press(0, 0, 0, face(SOUTH)), put(0, 0, 1, CREATIVE),
                put(4, 0, 0, block), put(4, 0, 1, CREATIVE),
                put(2, 0, 0, block), press(2, 0, 0, face(NORTH), right=True),
                put(2, 0, 1, CREATIVE), put(2, 0, -1, BASIC),
                wait(30), sees(0, 0, 0, r"stored_rf\W+0\b"), sees(4, 0, 0, RF_SOME), sees(2, 0, -1, RF_SOME))


SCENARIOS = {
    "extruder": [
        # The mode is pressed while the tanks are empty, so it holds for the first process. The fluids start one after the
        # other's checks, so what a wait runs over does not add up; each check stands clear of the next product's tick.
        test("GUI: extruder's three buttons make cobblestone in 40 ticks, stone in 80 and obsidian in 120, with no RF", 3,
             [attr("extruder", "makes cobblestone, stone or obsidian per mode"),
              attr("extruder", "each mode takes 40, 80 or 120 ticks per cycle")],
             *[[put(x, 0, 0, EXTRUDER), press(x, 0, 0, EXTRUDER_MODE[mode])] for mode, x in enumerate((0, 2, 4))],
             *[[merge(x, 0, 0, fluids=TWO_TANKS), wait(early), holds(x, 0, 0, made, "==0"),
                wait(late), holds(x, 0, 0, made, "==1")]
               for x, made, early, late in ((0, COBBLE, 20, 27), (2, STONE, 50, 40), (4, OBSIDIAN, 85, 50))]),
    ],
    "precipitator": [
        # Placed unpowered and pressed before the creative cell, so the mode applies to its first process.
        test("GUI: precipitator's three buttons make 4 snowballs, a snow or an ice from water", 3,
             attr("precipitator", "in each of its three modes"),
             put(0, 0, 0, PRECIPITATOR, fluids=water(500)), press(0, 0, 0, PRECIPITATOR_MODE[0]),
             put(1, 0, 0, PRECIPITATOR, fluids=water(500)), press(1, 0, 0, PRECIPITATOR_MODE[1]),
             put(2, 0, 0, PRECIPITATOR, fluids=water(1000)), press(2, 0, 0, PRECIPITATOR_MODE[2]),
             put(0, 0, 1, CREATIVE), put(1, 0, 1, CREATIVE), put(2, 0, 1, CREATIVE),
             wait(400), holds(0, 0, 0, SNOWBALL, "==4"), holds(1, 0, 0, SNOW, "==1"), holds(2, 0, 0, ICE, "==1")),
    ],
    "insolator": [
        # Locked, slot 0 refuses wheat seeds (they go to slot 1) and takes fertilizer; unlocked, slot 0 takes the seeds.
        test("GUI: insolator's lock button makes slot 0 accept fertilizer only", 3,
             attr("insolator", "lock mode makes slot 0"),
             put(0, 0, 0, INSOLATOR), press(0, 0, 0, INSOLATOR_LOCK),
             put(2, 0, 0, INSOLATOR),
             put(0, 2, 0, CHEST, Items=items(WHEAT_SEEDS, FERTILIZER)), put(0, 1, 0, f"{HOPPER}[facing=down]"),
             put(2, 2, 0, CHEST, Items=items(WHEAT_SEEDS, FERTILIZER)), put(2, 1, 0, f"{HOPPER}[facing=down]"),
             wait(40), open_screen(0, 0, 0), {"expect_slot": [300, FERTILIZER, "==1"]}, {"ctl": ["close"]}, wait(3),
             open_screen(2, 0, 0), {"expect_slot": [300, WHEAT_SEEDS, "==1"]}),
    ],
    "transposer": [
        # An idle transposer switches its mode at once (`TileTransposer#handleModePacket`).
        test("GUI: transposer's Empty button turns a coal bucket into coal in its tank", 3,
             attr("transposer", "reverse mode turns items"),
             put(0, 0, 0, TRANSPOSER), press(0, 0, 0, TRANSPOSER_EMPTY), put(0, 0, 1, CREATIVE), wait(5),
             merge(0, 0, 0, Items=items(COAL_BUCKET)), wait(200),
             sees(0, 0, 0, r"coal\D{0,20}1000\b")),
    ],
    "cell_basic": [cell_faces("basic")],
    "cell_hardened": [cell_faces("hardened")],
    "cell_reinforced": [cell_faces("reinforced")],
    "cell_resonant": [cell_faces("resonant")],
    "cell_creative": [
        # The creative cell's south button sets In: it takes the basic cell's RF and voids it, so that cell stays low.
        # The control cell (no sink) fills, which shows the source works.
        test("GUI: creative cell's south button set to In accepts energy and voids it", 6,
             attr("cell_creative", "each face is off"),
             put(0, 0, 0, CREATIVE), press(0, 0, 0, face(SOUTH)),
             put(0, 0, 1, BASIC), press(0, 0, 1, face(NORTH), right=True),
             put(0, 0, 2, CREATIVE),
             put(2, 0, 1, BASIC), put(2, 0, 2, CREATIVE),
             wait(30), sees(0, 0, 1, RF_LOW), sees(2, 0, 1, RF_HIGH)),
    ],
    "tesseract": [
        # Both on frequency 10, typed; sender's items and energy set to Send. Fluid is not covered here.
        test("GUI: tesseract's Send buttons send energy and items to a tesseract on its frequency", 4,
             attr("tesseract", "sends items, fluid and energy"),
             put(0, 0, 0, TESSERACT), put(2, 0, 0, TESSERACT),
             tune(0, 0, 0, "10"), tune(2, 0, 0, "10"),
             press(0, 0, 0, TESSERACT_ITEMS, right=True, size=TESSERACT_SCREEN),
             press(0, 0, 0, TESSERACT_ENERGY, right=True, size=TESSERACT_SCREEN),
             put(2, 0, -1, CHEST), put(0, 1, 0, f"{HOPPER}[facing=down]", Items=items(COBBLE)),
             put(0, 0, 1, CREATIVE), put(2, 0, 1, BASIC),
             wait(60), holds(2, 0, -1, COBBLE, "==1"), sees(2, 0, 1, RF_SOME)),
    ],
}
