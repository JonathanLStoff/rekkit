"""Facts R: the divining rod's scan along the clicked face's axis, the harvest goddess band's left click bone meal, and
the philosopher's stone's and mind stone's own data kept through a chunk reload."""

from gen_steps import put, test, wait
from scenarios.magic_more import A, give, hold, plate

COAL = "equivalent_rust_2:alchemical_coal"
ROD = "equivalent_rust_2:divining_rod"
RING = "harvest_goddess_band"
PHIL = "philosophers_stone"
MIND = "mind_stone"
OBSIDIAN = "minecraft:obsidian"
STONE = "minecraft:stone"
FARMLAND = "minecraft:farmland[moisture=7]"
BONE_MEAL = "minecraft:bone_meal"


HELD = "data get entity @s SelectedItem"


def held(regex):
    return {"ctl": ["command", HELD], "expect": regex}


def kept(*regexes):
    """What the mod wrote on the stack in hand is still there after its chunk came back from disk."""
    return [*map(held, regexes), {"reload_chunk": True}, wait(5), *map(held, regexes)]


def divining():
    # Clicked obsidian (64) on the top face: the scan runs 3 down and 1 up, 3 wide. Floor stone (1 each) at y=-1 counts,
    # the stone at y=-3 is the far end of the scan, the obsidian at x=2 is outside it. Sum 74 over 11 = 6.7, floor 6.
    return A("divining_rod", "the scan starts from the clicked block",
             "divining rod scans 3 blocks along the clicked face's axis and 3 wide",
             put(0, 0, 0, OBSIDIAN), put(0, -3, 0, STONE), put(2, 0, 0, OBSIDIAN),
             give(COAL, 1), give("divining_rod"),
             {"use": ROD, "on": [0, 0, 0], "face": "up", "keep": True}, wait(5),
             {"expect_message": "Divining suggests a value around\\.\\.\\. 6\\.0"})


def harvest_band():
    # The cube is 3 blocks out from the player, who stands at (0, 0, -2) (ItemHarvestRing.java:23-31).
    grown = [(3, 0, 1), (-2, 0, 1)]
    return A(RING, "left click with bone meal grows crops",
             "harvest band left click grows crops in its 7 cube for 4 bone meal",
             plate(FARMLAND, -2, 5, -1, 1), hold(RING, 10000), give(BONE_MEAL, 8),
             *[put(*at, "minecraft:wheat[age=0]") for at in [*grown, (4, 0, 1)]], put(0, 0, 0, STONE),
             {"command": "gamemode survival"}, {"ctl": ["look-at-block", "{x}", "{y}", "{z}"], "at": [0, 0, 0]},
             {"ctl": ["mouse", "left", "click"]}, wait(5),
             *[{"expect_block": [*at, r"age=[1-7]"]} for at in grown],
             {"expect_block": [4, 0, 1, r"age=0"]}, {"expect_item": [BONE_MEAL, "==4"]}, area=[8, 4])


def philosopher():
    return A(PHIL, "the charge level and transmute mode",
             "philosopher's stone keeps its charge through a chunk reload (not shown: the mode)",
             hold(PHIL, 0), {"key": "v"}, wait(12), {"key": "v"}, wait(12), *kept(r"\bcharge\W+2\b"))


def mind():
    return A(MIND, "its stored XP is kept in its NBT", "mind stone keeps its stored XP through a chunk reload",
             {"command": "gamemode survival"}, {"command": "xp add @s 30 points"}, wait(2), hold(MIND), {"key": "g"},
             wait(20), {"key": "g"}, wait(2), *kept(r"fuel_remaining\W+[12]\d\b"))


def essence():
    """The release key throws the essence along the look: the pig it hits becomes another animal (transmuteMob), for one
    glowstone dust or its worth in redstone."""
    pig = "minecraft:pig"
    return test("philosopher's stone release key turns a pig into another animal", 2, [], {"command": "kill @e[type=pig]"},
                {"summon": pig, "at": [0, 0, 2], "nbt": "{NoAI:1b,PersistenceRequired:1b}"}, {"give": "minecraft:redstone", "count": 64}, hold(PHIL, 0),
                {"command": "tp @s ~ ~ ~ 0 18"}, wait(5), {"expect_entity": [pig, "==1"], "radius": 10}, {"key": "r"}, wait(40),
                {"expect_entity": [pig, "==0"], "radius": 10}, area=[8, 8])


def tablet_key():
    return test("transmutation tablet opens from the hand with the extra key", 2, [], hold("transmutation_tablet_item"),
                {"key": "c"}, wait(40), {"ctl": ["ui"], "expect": "slot-325"}, {"key": "escape"})


SCENARIOS = {"divining_rod": [divining()], "harvest_goddess_band": [harvest_band()],
             "philosophers_stone": [philosopher(), essence()], "transmutation_tablet_item": [tablet_key()], "mind_stone": [mind()]}
