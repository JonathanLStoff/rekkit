"""Facts E: the philosopher's stone's log change. Each test names the attribute it measures.

Not covered here, see the report: the arcana ring's modes, the archangel's smite (homing arrows), the watch's motion,
the mind stone's XP, and the bags' repair and pull clauses."""

from gen_steps import test
from scenario_text import attr, item
from scenarios.gear import gone

OAK_LOG = "minecraft:oak_log"
SURVIVAL = {"command": "gamemode survival"}


def stone_log():
    """Right click on an oak log with the philosopher's stone turns the log into another block (the Java sets its meta bits)."""
    return test("philosophers stone right click on an oak log changes it", 2,
                attr("philosophers_stone", "right click on an oak log"),
                SURVIVAL, {"give": item("philosophers_stone"), "count": 1}, {"setblock": [0, 0, 0, OAK_LOG]},
                {"use": item("philosophers_stone"), "on": [0, 0, 0]}, gone([0, 0, 0, 0, 0, 0], OAK_LOG))


SCENARIOS = {"philosophers_stone": [stone_log()]}
