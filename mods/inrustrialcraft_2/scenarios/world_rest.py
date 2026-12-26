"""World and item facts left open in the IC2 lane: the tin and uranium ores, the rubber sheet, rubber wood and its treetap,
the rubber sapling, the wood and iron scaffolds, dynamite stacks, canned food and the booze mug's durations."""

from gen_steps import became, check, put, shows, test, wait, use
from scenario_text import attr, item

STONE = "minecraft:stone"
RUBBER_WOOD = item("rubber_wood")
TREETAP, RESIN = item("treetap"), item("sticky_resin")
RANDOM_FAST, RANDOM_BACK = {"command": "gamerule random_tick_speed 1000"}, {"command": "gamerule random_tick_speed 3"}
SURVIVAL, CREATIVE = {"command": "gamemode survival @s"}, {"command": "gamemode creative @s"}


def ore_cube(feature, ore, covers, name):
    """A 9 by 9 by 9 stone cube with the feature placed in it 50 times (a vein of 3, the size of uranium, is empty more often than not): ore is in the cube."""
    layers = [["SSSSSSSSS"] * 9 for _ in range(9)]
    return test(name, 2, covers,
                {"build": {"layers": layers, "key": {"S": STONE}, "at": [0, 0, 0]}},
                *[{"ctl": ["command", f"place feature inrustrialcraft_2:{feature} {{x}} {{y}} {{z}}"], "at": [x, y, z]}
                  for x in range(2, 7) for y in (4, 6) for z in range(2, 7)],
                # The engine writes ore without telling the client: the server counts it, by taking it away.
                {"ctl": ["command", "execute positioned {x} {y} {z} run fill ~ ~ ~ ~8 ~8 ~8 minecraft:air replace " + item(ore)], "at": [0, 0, 0], "expect": "filled [1-9]"},
                area=[10, 10])


def sheet_row():
    return [put(-1, 1, 0, STONE), put(0, 1, 0, "rubber_sheet"), put(1, 1, 0, STONE)]


def scaffold_row(block, n):
    """A stone pillar, then scaffolds of `block` on it in a row: the last one is n blocks from the pillar."""
    return [put(0, 0, 0, STONE)] + [put(x, 1, 0, block) for x in range(n + 1)]


def tap(x, y, z):
    return {"use": TREETAP, "on": [x, y, z]}


def canned(food, effect):
    return test(f"a canned food ({food}) gives its effect when eaten (not shown: the other food values)" if food == 5
                else f"a canned food ({food}) gives its effect when eaten", 2, attr("filled_tin_can", "canned food"),
                {"give": f"{item('filled_tin_can')}[custom_data={{food:{food}}}]", "count": 1},
                {"hold": f"{item('filled_tin_can')}[custom_data={{food:{food}}}]"},
                {"use_item": 1.5}, wait(5), {"expect_effect": effect})


def duration(name):
    return {"ctl": ["command", "data get entity @s active_effects"], "save": {"name": name, "regex": r"duration\D+(\d+)"}}


def booze(value, label, low, high, covers, effect):
    """ItemBooze.drinkBlackStuff takes a rum whose progress is under 100, so a rum here is aged (progress 100 at bit 7)."""
    mug = f"{item('booze_mug')}[custom_data={{value:{value}}}]"
    regex = r'duration\D+(\d+)[^}]*id: "minecraft:' + effect + '"'
    return test(f"a booze mug of {label} lasts {low} to {high} ticks (not shown: the other solid ratios)", 2, covers,
                {"command": "effect clear @s"}, {"hold": mug}, {"use_item": 1}, wait(5),
                {"ctl": ["command", "data get entity @s active_effects"], "save": {"name": "d", "regex": regex}},
                check(f"$d >= {low - 80}"), check(f"$d <= {high}"))


def stack_scenario(name, covers):
    return test(f"{name} stacks 16 (not shown: the fuse and the blast)", 2, covers,
                {"give": item(name), "count": 17}, {"expect_slot": [0, f".*{name}", "==16"]},
                {"expect_slot": [1, f".*{name}", "==1"]})


SCENARIOS = {
    "tin_ore": [ore_cube("ore_tin", "tin_ore", attr("tin_ore", "generates in veins of 6"),
                         "tin ore generates in stone veins (not shown: the y 0 to 39 range)")],
    "uranium_ore": [ore_cube("ore_uranium", "uranium_ore", attr("uranium_ore", "generates in veins of 3"),
                             "uranium ore generates in stone veins (not shown: the y 0 to 63 range)")],
    "rubber_sheet": [
        test("a rubber sheet bounces a pig falling on it with no fall damage (not shown: the speed x1.1)", 2,
             attr("rubber_sheet", "a non-cube that bounces"), sheet_row(),
             {"summon": "minecraft:pig", "at": [0, 7, 0], "nbt": "{NoAI:0b}"}, wait(1),
             {"data": {"entity": "@e[type=minecraft:pig,limit=1,sort=nearest]", "path": "Health"}, "save": "h0"},
             wait(60), {"data": {"entity": "@e[type=minecraft:pig,limit=1,sort=nearest]", "path": "Health"}, "save": "h1"},
             check("$h1 >= $h0")),
        test("a rubber sheet breaks when both side blocks are gone (not shown: a chain of sheets)", 3,
             attr("rubber_sheet", "needs a supporting side neighbour"), sheet_row(), wait(2),
             {"remove": [-1, 1, 0]}, {"remove": [1, 1, 0]}, wait(5), became(0, 1, 0, "minecraft:air")),
    ],
    "rubber_wood": [
        test("a treetap on a wet hole gives sticky resin and dries the hole (not shown: the 1 to 3 count)", 2,
             attr("rubber_wood", "a treetap on a wet hole drops 1 to 3 sticky resin and dries"),
             put(0, 0, 0, "rubber_wood[hole=wet_north]"), {"give": TREETAP, "count": 1}, {"hold": TREETAP},
             tap(0, 0, 0), wait(5), {"expect_item": [RESIN, ">=1"]}, {"expect_block": [0, 0, 0, ".*hole[^a-z]+dry_"]}),
        test("breaking rubber wood makes the leaves near it decay (not shown: the 4-block reach)", 4,
             attr("rubber_wood", "breaking it marks rubber leaves within 4"),
             put(0, 1, 0, "rubber_wood"), put(2, 1, 0, "rubber_leaves"), RANDOM_FAST, SURVIVAL,
             {"break": [0, 1, 0]}, wait(80), RANDOM_BACK, CREATIVE, became(2, 1, 0, "minecraft:air")),
    ],
    "treetap": [
        test("a treetap spends one use on a rubber wood click with no hole (not shown: the wet close)", 2,
             attr("treetap", "each click on rubber wood spends one"),
             put(0, 0, 0, "rubber_wood"), {"give": TREETAP, "count": 1}, {"hold": TREETAP}, tap(0, 0, 0), wait(3),
             {"ctl": ["inventory"], "expect": r'"damage": 1\b'}),
    ],
    "rubber_tree_sapling": [
        test("a rubber sapling grows into a tree on random ticks in light (not shown: the light 9 rule)", 3,
             attr("rubber_tree_sapling", "grows on 1 in 30 random ticks"),
             put(0, 0, 0, "minecraft:grass_block"), put(0, 1, 0, "rubber_tree_sapling"), RANDOM_FAST, wait(400),
             RANDOM_BACK, {"expect_blocks": [-3, 1, -3, 3, 12, 3, RUBBER_WOOD, ">=1"]}),
        test("a rubber sapling without soil drops itself (not shown: the light and growth rate)", 3,
             attr("rubber_tree_sapling", "drops itself without soil"),
             put(0, 1, 0, "rubber_tree_sapling"), RANDOM_FAST, wait(30), RANDOM_BACK,
             became(0, 1, 0, "minecraft:air"), {"tp": [0, 0, 0]}, wait(30), {"expect_item": [item("rubber_tree_sapling"), ">=1"]}),
    ],
    "scaffold": [
        test("a wood scaffold holds two blocks out from its pillar and falls at three (not shown: the reinforced 5)", 2,
             attr("scaffold", "strength is one less than the best neighbour"), scaffold_row("scaffold", 3), wait(10),
             became(3, 1, 0, "minecraft:air"), shows(2, 1, 0, item("scaffold"))),
        test("a scaffold with no pillar is re-checked a tick after its neighbour goes (not shown: the rule of 1 tick)", 3,
             attr("scaffold", "re-checked 1 tick after a neighbour changes"),
             [put(0, 0, 0, STONE), put(0, 1, 0, "scaffold")], wait(2), {"remove": [0, 0, 0]}, wait(3),
             became(0, 1, 0, "minecraft:air")),
        test("a reinforced scaffold that loses its pillar drops its sticks and is removed (not shown: the count of 2)", 3,
             attr("scaffold", "a reinforced one that loses its pillar drops 2 sticks"),
             [put(0, 0, 0, STONE), put(0, 1, 0, "scaffold[reinforced=true]")], SURVIVAL, {"break": [0, 0, 0]}, wait(5),
             became(0, 1, 0, "minecraft:air"), {"expect_entity": ["minecraft:item", ">=1"], "radius": 5}, CREATIVE),
    ],
    "iron_scaffold": [
        test("an iron scaffold holds five blocks out from its pillar and falls at six (not shown: the reinforced 12)", 2,
             attr("iron_scaffold", "strength is one less than the best neighbour"), scaffold_row("iron_scaffold", 6), wait(10),
             became(6, 1, 0, "minecraft:air"), shows(5, 1, 0, item("iron_scaffold"))),
        test("an iron scaffold with no pillar is re-checked a tick after its neighbour goes (not shown: the rule of 1 tick)", 3,
             attr("iron_scaffold", "re-checked 1 tick after a neighbour changes"),
             [put(0, 0, 0, STONE), put(0, 1, 0, "iron_scaffold")], wait(2), {"remove": [0, 0, 0]}, wait(3),
             became(0, 1, 0, "minecraft:air")),
        test("a reinforced iron scaffold that loses its pillar drops its fence and is removed (not shown: the count)", 3,
             attr("iron_scaffold", "a reinforced one that loses its pillar drops its fence"),
             [put(0, 0, 0, STONE), put(0, 1, 0, "iron_scaffold[reinforced=true]")], SURVIVAL, {"break": [0, 0, 0]}, wait(5),
             became(0, 1, 0, "minecraft:air"), {"expect_entity": ["minecraft:item", ">=1"], "radius": 5}, CREATIVE),
    ],
    "dynamite": [stack_scenario("dynamite", attr("dynamite", "stacks 16"))],
    "sticky_dynamite": [stack_scenario("sticky_dynamite", attr("sticky_dynamite", "stacks 16"))],
    "filled_tin_can": [canned(1, "hunger"), canned(2, "poison"), canned(4, "regeneration"), canned(5, "regeneration")],
    "booze_mug": [
        booze(897, "beer with solid ratio 7", 2300, 2400, attr("booze_mug", "beer lasts 300 to 2400 ticks"), "mining_fatigue"),
        booze(1, "beer with solid ratio 0", 280, 300, attr("booze_mug", "beer lasts 300 to 2400 ticks"), "mining_fatigue"),
        booze(12802, "rum", 580, 600, attr("booze_mug", "rum 600 ticks"), "fire_resistance"),
    ],
}
