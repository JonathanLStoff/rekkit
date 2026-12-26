"""Tools, cells and misc: what a chainsaw, cutter, sprayer, backpack, reader, mote, toolbox and box spend or do; bronze pickaxe."""

from gen_lib import MOD
from gen_steps import became, put, shows, test, wait
from scenario_text import attr, charge_of, item
from scenarios.tools import survival

BRONZE = "bronze_pickaxe"
DIAMOND_ORE = "minecraft:diamond_ore"
STONE, COBBLE = "minecraft:stone", "minecraft:cobblestone"
PLACED = "placed_dynamite"
STANDING = f"{PLACED}[facing=up]"
READING = r"Measured power \[EU/t\]: .* in .* out .* gain"
TEXT = attr(BRONZE, "bronze material: 350 durability, harvest level 2 (iron)")


def hold(name, count=1):
    return [{"give": name, "count": count}, {"hold": name}]


SCENARIOS = {
    BRONZE: [
        test("a bronze pickaxe mines diamond ore and takes 1 damage", 2, TEXT, put(0, 0, 0, DIAMOND_ORE),
             {"give": item(BRONZE), "count": 1}, {"hold": item(BRONZE)}, {"break": [0, 0, 0]}, wait(5),
             became(0, 0, 0, "minecraft:air"), {"tp": [0, 0, 0]}, wait(30), {"expect_item": ["minecraft:diamond", "==1"]},
             {"ctl": ["inventory"], "expect": r'"damage": 1\b'}),
        test("a bronze pickaxe at 349 damage breaks on its 350th mine", 2, TEXT, put(0, 0, 0, DIAMOND_ORE),
             {"hold": f"{MOD}:{BRONZE}[damage=349]"},
             {"break": [0, 0, 0]}, wait(5), became(0, 0, 0, "minecraft:air"), {"expect_item": [item(BRONZE), "==0"]}),
    ],
    "chainsaw": [
        test("chainsaw breaks a block and costs 100 EU", 2, attr("chainsaw", "100 EU per block broken"),
             put(0, 0, 0, "minecraft:oak_leaves[persistent=true]"), {"give": item("chainsaw", 10000), "count": 1},
             {"hold": item("chainsaw", 10000)}, charge_of("before"), {"break": [0, 0, 0]}, wait(5), charge_of("after"),
             {"expect_value": "$after == $before - 100"}),
    ],
    "insulation_cutter": [
        test("a cutter insulates a cable with 1 rubber and 1 damage", 2,
             attr("insulation_cutter", "right-click a cable with rubber to add insulation"),
             put(0, 0, 0, "uninsulated_copper_cable"), {"give": item("rubber"), "count": 1},
             {"give": item("insulation_cutter"), "count": 1}, {"hold": item("insulation_cutter")},
             {"use": item("insulation_cutter"), "on": [0, 0, 0]}, wait(5), shows(0, 0, 0, item("insulated_copper_cable")),
             {"expect_item": [item("rubber"), "==0"]}, {"ctl": ["inventory"], "expect": r'"damage": 1\b'}),
        test("a cutter removes insulation for 3 damage and drops 1 rubber", 2,
             attr("insulation_cutter", "removal costs 3 damage and drops 1 rubber"),
             put(0, 0, 0, "insulated_copper_cable"),
             {"hold": item("insulation_cutter")}, {"command": "gamemode survival"},
             {"ctl": ["look-at-block", "{x}", "{y}", "{z}"], "at": [0, 0, 0]}, {"ctl": ["mouse", "left", "click"]}, wait(40),
             shows(0, 0, 0, item("uninsulated_copper_cable")), {"expect_item": [item("rubber"), "==1"]},
             {"ctl": ["inventory"], "expect": r'"damage": 3\b'}),
    ],
    "cf_sprayer": [
        test("a sprayer with no pellet refuses above 1501 damage", 2,
             attr("cf_sprayer", "refuses above 1501 damage without a pellet"), put(0, 0, 0, STONE),
             {"give": f"{MOD}:cf_sprayer[damage=1502]", "count": 1}, {"hold": f"{MOD}:cf_sprayer[damage=1502]"},
             {"use": item("cf_sprayer"), "on": [0, 0, 0]}, wait(5),
             {"expect_blocks": [-2, 0, -2, 2, 2, 2, item("construction_foam"), "==0"]},
             {"ctl": ["inventory"], "expect": r'"damage": 1502\b'}),
    ],
    "cf_backpack": [
        test("each CF spray uses one pellet from the backpack", 2, attr("cf_backpack", "each spray uses one"), put(0, 0, 0, STONE),
             {"command": "gamemode survival"},
             {"command": f"item replace entity @s armor.chest with {MOD}:cf_backpack[damage=5] 1"},
             {"hold": item("cf_sprayer")}, {"use": item("cf_sprayer"), "on": [0, 0, 0]}, wait(5),
             {"ctl": ["inventory"], "expect": r'"damage": 6\b'}),
    ],
    "eu_reader": [
        test("an EU reader measures one block over two clicks and reports the power between them", 2,
             [attr("eu_reader", "right-click one block twice"), attr("eu_reader", "reports EU in, out and gain per tick over the interval"),
              attr("eu_reader", "no charge and no durability")],
             put(0, 0, 0, "batbox", energy=0), {"give": item("eu_reader"), "count": 1}, {"hold": item("eu_reader")},
             {"use": item("eu_reader"), "on": [0, 0, 0]}, {"expect_message": "Starting new measurement"}, wait(20),
             {"use": item("eu_reader"), "on": [0, 0, 0]}, {"expect_message": READING}),
    ],
    "dynamite_o_mote": [
        test("a dynamite o mote links two sticks (not shown: the count as damage, kept as a list here)", 2,
             attr("dynamite_o_mote", "right-click a dynamite stick to link it"),
             put(0, 0, 0, STONE), put(0, 1, 0, STANDING), put(2, 0, 0, STONE), put(2, 1, 0, STANDING),
             hold(item("dynamite_o_mote")), {"use": item("dynamite_o_mote"), "on": [0, 1, 0]},
             {"use": item("dynamite_o_mote"), "on": [2, 1, 0]}, wait(5), {"ctl": ["command", "data get entity @s SelectedItem"], "expect": r'coords: .{1,3}[-\d ]+;[-\d ]+'}),
        test("a dynamite o mote unlinks a stick on a second right-click", 2, attr("dynamite_o_mote", "right-click it again to unlink"),
             put(-2, 0, 0, STONE), put(-2, 1, 0, STANDING), put(2, 0, 0, STONE), put(2, 1, 0, STANDING),
             hold(item("dynamite_o_mote")), {"use": item("dynamite_o_mote"), "on": [-2, 1, 0]},
             {"use": item("dynamite_o_mote"), "on": [2, 1, 0]}, {"use": item("dynamite_o_mote"), "on": [2, 1, 0]},
             {"look": [0, -80]}, wait(5), {"use_item": 0.2}, wait(60), became(-2, 1, 0, "minecraft:air"), shows(2, 1, 0, PLACED)),
        test("a dynamite o mote detonates every linked stick on right-click air", 2,
             attr("dynamite_o_mote", "right-click air detonates every linked stick and clears the list"),
             put(0, 0, 0, STONE), put(0, 1, 0, STANDING), put(2, 0, 0, STONE), put(2, 1, 0, STANDING),
             hold(item("dynamite_o_mote")), {"use": item("dynamite_o_mote"), "on": [0, 1, 0]},
             {"use": item("dynamite_o_mote"), "on": [2, 1, 0]}, {"look": [0, -80]}, wait(5), {"use_item": 0.2}, wait(60),
             became(0, 1, 0, "minecraft:air"), became(2, 1, 0, "minecraft:air")),
    ],
    "toolbox": [
        test("a toolbox unpacks what it packed on a second right-click", 2, attr("toolbox", "right-click again unpacks it"),
             {"give": item("wrench"), "count": 1}, {"hold": item("toolbox")},
             {"use_item": 0.2}, {"expect_item": [item("wrench"), "==0"]}, {"use_item": 0.2}, {"expect_item": [item("wrench"), "==1"]}),
    ],
    "scrap_box": [
        test("a scrap box is used up one box per use", 2, attr("scrap_box", "one box per use"),
             {"give": item("scrap_box"), "count": 2}, {"hold": item("scrap_box")}, {"use_item": 0.2},
             {"expect_item": [item("scrap_box"), "==2"]}),
    ],
}
SCENARIOS = {name: survival(tests) for name, tests in SCENARIOS.items()}
