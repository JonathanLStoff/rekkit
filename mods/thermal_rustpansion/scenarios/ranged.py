"""Behaviour of the metal bows: a fully drawn shot straight up leaves an arrow with the metal's base damage (a vanilla
arrow's 2.0 times 1 + D/8) at the full vanilla speed, which the original's arrow speed 2.0 is."""

import re

from gen_steps import test
from scenarios.gear import METALS, MOD, attr

# No sort=nearest: the harness would bound it to 32 blocks, which the arrow leaves within a second.
ARROW = "@e[type=minecraft:arrow,limit=1]"


def shot(item):
    """Read right after the release: a full-speed arrow (3 blocks a tick) still rises faster than 1.6 a dozen ticks on, one at half speed under 1.5 at once."""
    text = attr(item, "arrow damage ")
    if text is None:
        return []
    damage = 2 * (1 + float(re.search(r"1 \+ ([\d.]+)/8", text).group(1)) / 8)
    return [test(f"{item} shoots arrows of damage {damage} at full speed", 2, text,
                 {"command": "kill @e[type=minecraft:arrow]"},
                 {"give": f"{MOD}:{item}", "count": 1}, {"give": "minecraft:arrow", "count": 8},
                 {"hold": f"{MOD}:{item}"}, {"look": [0, -90]}, {"ctl": ["use-item", "--hold", "1.5"]},  # ctl: no wait after the release
                 {"data": {"entity": ARROW, "path": "Motion[1]"}, "save": "up"},
                 {"data": {"entity": ARROW, "path": "damage"}, "save": "damage"},
                 {"expect_value": "$up > 1.6"}, {"expect_value": f"$damage == {damage}"},
                 {"command": "kill @e[type=minecraft:arrow]"})]


SCENARIOS = {f"{metal}_bow": shot(f"{metal}_bow") for metal in METALS}
