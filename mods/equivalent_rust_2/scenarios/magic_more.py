"""Magic, second half: the rings not in magic.py, the life, body and mind stones, the hyperkinetic and catalytic lenses,
the divining rods, the iron band and the 16 alchemical bags. Not covered, see the report: the left clicks (no step
clicks a block with the left hand), the mercurial eye and transmutation tablet (their screens have no slot numbers
the scenarios can rely on), the chance per tick (zero ring freezes, harvest growth, ring of ignition mobs), mob pulls
and pushes, the homing arrows, the repair charm in a bag."""

from gen_steps import check, test, use, wait
from scenario_text import FEATURES, attr, item

COAL = "equivalent_rust_2:alchemical_coal"
MINE_COAL = "minecraft:coal"
DIRT = "minecraft:dirt"
STONE_ID = "minecraft:stone"
ICE_FLOOR = "minecraft:water"
LAVA_FLOOR = "minecraft:lava"
OBSIDIAN = "minecraft:obsidian"
CACTUS = "minecraft:cactus"
COLOURS = ["white", "orange", "magenta", "light_blue", "yellow", "lime", "pink", "gray",
           "light_gray", "cyan", "purple", "blue", "brown", "green", "red", "black"]


def A(name, start, title, *steps, area=None):
    """A scenario for the attribute of `name` that starts with `start`, at the level the outline gives it."""
    body = attr(name, start)
    level = int(next(a for a in FEATURES[name] if a.endswith(body))[1])
    return test(title, level, [body], *steps, area=area)


def full(name, charge=None):
    """A full id is used as it is; a bare name is this mod's item, with its charge if given."""
    return name if ":" in name else item(name, charge)


def hold(name, charge=None):
    return {"hold": full(name, charge)}


def give(name, count=1, charge=None):
    return {"give": full(name, charge), "count": count}


def use_fuel(item, x, y, z):
    """Right-click with the fuel kept in the inventory (the harness clears it otherwise)."""
    return {"use": item, "on": [x, y, z], "keep": True}


def plate(block, x1, x2, z1, z2, y=-1):
    """A flat layer of `block` at height y, from its lowest north-west corner."""
    return {"build": {"layers": [["S" * (x2 - x1 + 1)] * (z2 - z1 + 1)], "key": {"S": block}, "at": [x1, y, z1]}}


def wall(block, x1, x2, y1, y2, z):
    """A wall of `block` in the plane z, one row deep."""
    return {"build": {"layers": [["S" * (x2 - x1 + 1)] for _ in range(y2 - y1 + 1)], "key": {"S": block}, "at": [x1, y1, z]}}


def box_count(x1, y1, z1, x2, y2, z2, block, save):
    return {"blocks": [x1, y1, z1, x2, y2, z2, block], "save": save}


def hunger(seconds=5):
    """Empties the food bar within a few seconds, so the stones have something to refill."""
    # On peaceful, exhaustion never takes food and regeneration refills health within a few ticks.
    return [{"command": "difficulty easy"}, {"command": "gamemode survival"},
            {"command": f"effect give @s minecraft:hunger {seconds} 255"},
            wait(seconds * 20 + 5)]


def bag_test(colour):
    """A stone put in the bag of this colour is in it after the bag is closed and opened again."""
    bag = f"equivalent_rust_2:{colour}_alchemical_bag"
    return A(f"{colour}_alchemical_bag", "right click or the extra key",
             f"{colour} bag keeps what is put in it",
             give(f"{colour}_alchemical_bag"), hold(f"{colour}_alchemical_bag"),
             give("minecraft:cobblestone"), {"use_item": 0.1}, wait(5),
             {"click_slot": 2}, {"click_slot": 310}, wait(3), {"key": "escape"}, wait(5),
             {"use_item": 0.1}, wait(5), {"expect_slot": [310, "minecraft:cobblestone", "==1"]})


SCENARIOS = {
    "zero_ring": [
        A("zero_ring", "right click in air or release turns air over a solid block into snow",
          "zero ring snows the 3 by 3 at charge 0",
          plate("minecraft:air", -3, 3, -4, 2, y=0), plate(STONE_ID, -3, 3, -4, 2), give("zero_ring", charge=0), hold("zero_ring", 0), {"use_item": 0.2}, wait(5),
          box_count(-3, 0, -4, 3, 0, 2, "minecraft:snow", "snow"), check("$snow == 9")),
        A("zero_ring", "right click in air or release turns air over a solid block into snow",
          "zero ring snows the 5 by 5 at charge 1",
          plate("minecraft:air", -3, 3, -4, 2, y=0), plate(STONE_ID, -3, 3, -4, 2), give("zero_ring", charge=1), hold("zero_ring", 1), {"use_item": 0.2}, wait(5),
          box_count(-3, 0, -4, 3, 0, 2, "minecraft:snow", "snow"), check("$snow == 25")),
        A("zero_ring", "right click in air or release turns air over a solid block into snow",
          "zero ring release snows the 3 by 3",
          plate("minecraft:air", -3, 3, -4, 2, y=0), plate(STONE_ID, -3, 3, -4, 2), give("zero_ring", charge=0), hold("zero_ring", 0), {"key": "r"}, wait(5),
          box_count(-3, 0, -4, 3, 0, 2, "minecraft:snow", "snow"), check("$snow == 9")),
        A("zero_ring", "right click in air or release turns air over a solid block into snow",
          "zero ring turns water to ice",
          plate("minecraft:air", -3, 3, -4, 2, y=0), plate(ICE_FLOOR, -3, 3, -4, 2), plate(STONE_ID, 0, 0, 0, 0), {"tp": [0.5, 0, 0.5]},
          give("zero_ring", charge=0), hold("zero_ring", 0), {"use_item": 0.2}, wait(5),
          box_count(-3, -1, -4, 3, -1, 2, "minecraft:ice", "ice"), check("$ice == 8")),
        A("zero_ring", "right click in air or release turns air over a solid block into snow",
          "zero ring turns a lava source to obsidian",
          plate("minecraft:air", -3, 3, -4, 2, y=0), plate(LAVA_FLOOR, -3, 3, -4, 2), plate(STONE_ID, 0, 0, 0, 0), {"tp": [0.5, 0, 0.5]},
          give("zero_ring", charge=0), hold("zero_ring", 0), {"use_item": 0.2}, wait(5),
          box_count(-3, -1, -4, 3, -1, 2, OBSIDIAN, "ob"), check("$ob == 8")),
    ],
    "harvest_goddess_band": [
        A("harvest_goddess_band", "right click on sand plants cactus",
          "harvest band plants a cactus on sand in a 5 spaced grid",
          plate(STONE_ID, -6, 6, -12, 12, y=-2), plate("minecraft:sand", -6, 6, -12, 12),
          give(CACTUS, 20), give("equivalent_rust_2:harvest_goddess_band"),
          use_fuel("equivalent_rust_2:harvest_goddess_band", 0, -1, 0), wait(10),
          box_count(-6, 0, -12, 6, 0, 12, CACTUS, "cacti"), check("$cacti == 9"),
          {"expect_item": [CACTUS, "==11"]}, area=[30, 30]),
    ],
    "black_hole_band": [
        A("black_hole_band", "its toggle sets its damage",
          "black hole band toggle sets its damage to 1 then back to 0",
          # The original keeps "on" in the damage value, the port in the charge state its icon follows.
          give("black_hole_band"), hold("black_hole_band"),
          {"key": "g"}, wait(5), {"ctl": ["inventory"], "expect": r"active\W+true"},
          {"key": "g"}, wait(5), {"ctl": ["inventory"], "expect": r"active\W+false"}),
    ],
    "iron_band": [
        A("iron_band", "right click, toggle and release do nothing",
          "iron band does nothing on right click, toggle or release",
          give("iron_band", 1), hold("iron_band"), {"use_item": 0.2}, {"key": "g"}, {"key": "r"}, wait(5),
          {"expect_item": ["equivalent_rust_2:iron_band", "==2"]}),
    ],
    "hyperkinetic_lens": [
        A("hyperkinetic_lens", "right click in air fires a hyperkinesis projectile",
          "hyperkinetic lens at charge 0 takes 3 coal for its cost 1",
          wall(DIRT, -3, 3, -1, 3, 6), give(MINE_COAL, 10), give("hyperkinetic_lens", charge=0), hold("hyperkinetic_lens", 0),
          {"tp": [0, 0, -1.5]}, {"look": [0, 0]}, {"use_item": 0.2}, wait(30),
          {"expect_item": [MINE_COAL, "==7"]}, area=[24, 24]),
        A("hyperkinetic_lens", "a projectile that hits a block with fuel explodes",
          "hyperkinetic lens at charge 0 breaks dirt with its explosion",
          wall(DIRT, -3, 3, -1, 3, 6), box_count(-3, -1, 6, 3, 3, 6, DIRT, "before"), give(MINE_COAL, 10),
          give("hyperkinetic_lens", charge=0), hold("hyperkinetic_lens", 0), {"tp": [0, 0, -1.5]}, {"look": [0, 0]},
          {"use_item": 0.2}, wait(30), box_count(-3, -1, 6, 3, 3, 6, DIRT, "after"), check("$before - $after >= 1"), area=[24, 24]),
        A("hyperkinetic_lens", "a projectile that hits a block with no fuel",
          "hyperkinetic lens with no fuel leaves the dirt wall whole",
          wall(DIRT, -3, 3, -1, 3, 6), box_count(-3, -1, 6, 3, 3, 6, DIRT, "before"),
          give("hyperkinetic_lens", charge=0), hold("hyperkinetic_lens", 0), {"tp": [0, 0, -1.5]}, {"look": [0, 0]},
          {"use_item": 0.2}, wait(30), box_count(-3, -1, 6, 3, 3, 6, DIRT, "after"), check("$after == $before"), area=[24, 24]),
        A("hyperkinetic_lens", "a player within",
          "hyperkinetic lens stops at a player close to the hit with no fuel spent",
          wall(DIRT, -3, 3, -1, 3, 0), box_count(-3, -1, 0, 3, 3, 0, DIRT, "before"), give(MINE_COAL, 10),
          give("hyperkinetic_lens", charge=0), hold("hyperkinetic_lens", 0), {"use_item": 0.2}, wait(30),
          box_count(-3, -1, 0, 3, 3, 0, DIRT, "after"), check("$after == $before"),
          {"expect_item": [MINE_COAL, "==10"]}),
        A("hyperkinetic_lens", "right click in air fires a hyperkinesis projectile",
          "hyperkinetic lens at charge 1 takes 6 coal for its cost 2",
          wall(DIRT, -3, 3, -1, 3, 6), give(MINE_COAL, 10), give("hyperkinetic_lens", charge=1), hold("hyperkinetic_lens", 1),
          {"tp": [0, 0, -1.5]}, {"look": [0, 0]}, {"use_item": 0.2}, wait(30),
          {"expect_item": [MINE_COAL, "==4"]}, area=[24, 24]),
        A("hyperkinetic_lens", "a projectile that hits a block with fuel explodes",
          "hyperkinetic lens at charge 3 breaks stone far from the player",
          wall(STONE_ID, -3, 3, -1, 3, 6), box_count(-3, -1, 6, 3, 3, 6, STONE_ID, "before"), give(MINE_COAL, 18),
          give("hyperkinetic_lens", charge=3), hold("hyperkinetic_lens", 3), {"tp": [0, 0, -1.5]}, {"look": [0, 0]},
          {"use_item": 0.2}, wait(40), box_count(-3, -1, 6, 3, 3, 6, STONE_ID, "after"), check("$before - $after >= 1"),
          {"expect_item": [MINE_COAL, "==0"]}, area=[24, 24]),
    ],
    "catalytic_lens": [
        A("catalytic_lens", "the release key fires a hyperkinesis projectile",
          "catalytic lens released at charge 0 blows dirt and takes 3 coal",
          wall(DIRT, -3, 3, -1, 3, 6), box_count(-3, -1, 6, 3, 3, 6, DIRT, "before"), give(MINE_COAL, 10),
          give("catalytic_lens", charge=0), hold("catalytic_lens", 0), {"tp": [0, 0, -1.5]}, {"look": [0, 0]},
          {"key": "r", "seconds": 0.2}, wait(30), box_count(-3, -1, 6, 3, 3, 6, DIRT, "after"), check("$before - $after >= 1"),
          {"expect_item": [MINE_COAL, "==7"]}, area=[24, 24]),
        A("catalytic_lens", "right click in air sweeps from the player",
          "catalytic lens in air at charge 0 sweeps the dirt in front of the player",
          wall(DIRT, -3, 3, -1, 3, -1), box_count(-3, -1, -1, 3, 3, -1, DIRT, "before"), give(MINE_COAL, 10),
          give("catalytic_lens", charge=0), hold("catalytic_lens", 0), {"tp": [0, 0, -1.5]}, {"look": [0, 0]},
          {"use_item": 0.2}, wait(30), box_count(-3, -1, -1, 3, 3, -1, DIRT, "after"), check("$before - $after >= 1"), area=[24, 24]),
    ],
    "divining_rod": [
        A("divining_rod", "right click on a block",
          "divining rod averages the obsidian and the stone under it to 32",
          plate(OBSIDIAN, -1, 1, 1, 3, y=0), give(COAL, 1), give("divining_rod"),
          use_fuel("equivalent_rust_2:divining_rod", 0, 0, 2), wait(5),
          {"expect_message": "Divining suggests a value around\\.\\.\\. 32\\.0"}),
    ],
    "divining_rod_mk2": [
        A("divining_rod_mk2", "the toggle key switches between short",
          "divining rod mk2 toggle names the mid range",
          give("divining_rod_mk2"), hold("divining_rod_mk2"), {"key": "g"}, wait(3),
          {"expect_message": "mid range \\(16x3x3\\)"}),
        A("divining_rod_mk2", "the chat also gives the best EMC found",
          "divining rod mk2 reports the best EMC of the obsidian scan",
          plate(OBSIDIAN, -1, 1, 1, 3, y=0), give(COAL, 2), give("divining_rod_mk2"),
          use_fuel("equivalent_rust_2:divining_rod_mk2", 0, 0, 2), wait(5),
          {"expect_message": "Best found: 64"}),
    ],
    "divining_rod_mk3": [
        A("divining_rod_mk3", "the toggle key cycles short",
          "divining rod mk3 toggle cycles to mid then long range",
          give("divining_rod_mk3"), hold("divining_rod_mk3"), {"key": "g"}, wait(3),
          {"expect_message": "mid range \\(16x3x3\\)"}, {"key": "g"}, wait(3),
          {"expect_message": "long range \\(64x3x3\\)"}),
        A("divining_rod_mk3", "the chat gives the best, second and third",
          "divining rod mk3 reports best, second and third EMC of the obsidian scan",
          plate(OBSIDIAN, -1, 1, 1, 3, y=0), give(COAL, 2), give("divining_rod_mk3"),
          use_fuel("equivalent_rust_2:divining_rod_mk3", 0, 0, 2), wait(5),
          {"expect_message": "Best found: 64"}, {"expect_message": "Second: 1 Third: 0"}),
    ],
    "life_stone": [
        A("life_stone", "right click or release gives 1 food point and 2 health points",
          "life stone right click refills food and health",
          hunger(), {"command": "damage @s 6 minecraft:generic"},  # the `damage` step would feed the player first
          give(COAL, 2), hold("life_stone"),
          {"state": "food", "save": "bf"}, {"state": "health", "save": "bh"}, check("$bf < 19"),
          {"use_item": 0.1}, wait(5), {"state": "food", "save": "af"}, {"state": "health", "save": "ah"},
          check("$af - $bf >= 1"), check("$ah - $bh >= 2")),
        A("life_stone", "while active, every 10 ticks",
          "life stone active refills food over 60 ticks",
          hunger(), give(COAL, 4), hold("life_stone"), {"key": "g"},
          {"state": "food", "save": "bf"}, wait(60), {"state": "food", "save": "af"},
          check("$bf < 19"), check("$af - $bf >= 3")),
    ],
    "body_stone": [
        A("body_stone", "right click or release gives 1 food point for 4 fuel",
          "body stone right click gives one food point",
          hunger(), give(COAL, 2), hold("body_stone"),
          {"state": "food", "save": "bf"}, check("$bf < 19"), {"use_item": 0.1}, wait(5),
          {"state": "food", "save": "af"}, check("$af - $bf >= 1")),
        A("body_stone", "while active and food is below 19",
          "body stone active gives food over 60 ticks",
          hunger(), give(COAL, 4), hold("body_stone"), {"key": "g"},
          {"state": "food", "save": "bf"}, wait(60), {"state": "food", "save": "af"},
          check("$bf < 19"), check("$af - $bf >= 3")),
    ],
    "mind_stone": [
        A("mind_stone", "while active, it takes about one XP point per tick",
          "mind stone active drains player experience",
          {"command": "xp add @s 30 points"}, wait(2),
          {"ctl": ["command", "xp query @s points"], "save": {"name": "xb", "regex": r"(\d+)"}},
          hold("mind_stone"), {"key": "g"}, wait(20), {"key": "g"}, wait(2),
          {"ctl": ["command", "xp query @s points"], "save": {"name": "xa", "regex": r"(\d+)"}},
          check("$xb - $xa >= 10")),
        A("mind_stone", "right click takes one level",
          "mind stone right click gives stored experience back",
          {"command": "xp add @s 30 points"}, wait(2), hold("mind_stone"), {"key": "g"}, wait(20), {"key": "g"}, wait(2),
          {"ctl": ["command", "xp query @s points"], "save": {"name": "p1", "regex": r"(\d+)"}},
          {"use_item": 0.1}, wait(5),
          {"ctl": ["command", "xp query @s points"], "save": {"name": "p2", "regex": r"(\d+)"}},
          check("$p2 - $p1 >= 5")),
    ],
    "volcanite_amulet": [
        A("volcanite_amulet", "right click on air at charge 0 places one lava block",
          "volcanite lava shot 6 blocks away makes lava in the air cell in front of the wall and takes one redstone",
          wall(DIRT, -3, 3, -1, 3, 6), give("minecraft:redstone", 3), give("volcanite_amulet", charge=0), hold("volcanite_amulet", 0),
          {"tp": [0, 0, 0]}, {"look": [0, 0]}, {"key": "r", "seconds": 0.2}, wait(30),
          box_count(0, 1, 5, 0, 1, 5, "minecraft:lava", "lava"), check("$lava == 1"),
          {"expect_item": ["minecraft:redstone", "==2"]}, area=[24, 24]),
    ],
    "swiftwolfs_rending_gale": [
        A("swiftwolfs_rending_gale", "right click in air fires a wind essence projectile",
          "wind essence in a storm 6 blocks away on a wall pays two glowstone dust for its bolts",
          wall(DIRT, -3, 3, -1, 3, 6), give("minecraft:glowstone_dust", 3), give("swiftwolfs_rending_gale"), hold("swiftwolfs_rending_gale"),
          {"command": "weather thunder 6000"}, {"tp": [0, 0, 0]}, {"look": [0, 0]}, {"use_item": 0.2}, wait(30),
          {"expect_item": ["minecraft:glowstone_dust", "==1"]}, area=[24, 24]),
    ],
    **{f"{colour}_alchemical_bag": [bag_test(colour)] for colour in COLOURS},
}
SCENARIOS = {name: steps for name, steps in SCENARIOS.items() if steps}
