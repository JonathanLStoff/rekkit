"""Facts no other scenario tests, the ones a headless game can reach: a Black Hole Band held and switched on pulls a loot
ball within 10 blocks. Not covered, see the report: the 16 alchemical bags (the repair charm and the Black Hole Band or
Void Ring in the bag: their contents are only reachable by clicks in the bag screen, which a headless game does not
drive), the alchemical bag's grab of loot balls within 0.55 blocks, the charged-item exception, the mercurial eye and
tablet screens, the watch, the condenser's input and buffer, the matter blocks' hardness, and the tome's grid rules."""

from gen_steps import check, test, wait
from scenario_text import attr, item

BAND = item("black_hole_band")
PULLED = "@e[type=minecraft:item,tag=pulled,limit=1]"


def loot_pull():
    """A switched-on Black Hole Band in the hand pulls a loot ball 5 blocks away: its motion points at the player."""
    return test("Black Hole Band pulls a loot ball 5 blocks away", 4,
                [attr("loot_ball", "a Black Hole Band pulls loot balls")],
                {"give": BAND, "count": 1}, {"hold": BAND},
                {"key": "g"}, wait(5), {"ctl": ["inventory"], "expect": r"active\W+true"},
                {"command": "kill @e[type=item,distance=..12]"},
                {"summon": "minecraft:item", "at": [5, 1, 0],
                 "nbt": '{Item:{id:"equivalent_rust_2:loot_ball",count:1},NoGravity:1b,PickupDelay:32767s,Tags:["pulled"]}'},
                wait(2), {"data": {"entity": PULLED, "path": "Motion[0]"}, "save": "mx"},
                check("$mx < -0.02"), area=[12, 4])


SCENARIOS = {"loot_ball": [loot_pull()]}
