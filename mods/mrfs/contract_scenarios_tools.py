CAPACITOR = "mrfs:capacitor[facing=north]"
EXTRACTOR = "mrfs:extractor[facing=north]"
START = [{"command": "gamemode survival @s"}, {"command": "clear @s"}, {"wait": 5}]


def data_text(**values):
    return "{" + ",".join(f'{key}:"{value}"' for key, value in values.items()) + "}"


def with_data(item, **values):
    return f"mrfs:{item}[custom_data={data_text(**values)}]"


def check(test, expect="Test passed"):
    return {"ctl": ["command", f"execute if items entity @s {test}"], "expect": expect}


def held(item, **values):
    return check(f"weapon.mainhand mrfs:{item}[custom_data~{data_text(**values)}]")


def carries(item, **values):
    return check(f"container.* mrfs:{item}" + (f"[custom_data~{data_text(**values)}]" if values else ""))


def lacks(item):
    return {"ctl": ["command", f"execute unless items entity @s container.* mrfs:{item}"], "expect": "Test passed"}


def block(at, name):
    return {"setblock": [*at, name]}


def placed(at, name, nbt):
    return [block(at, name), {"ctl": ["command", f"data merge block {{x}} {{y}} {{z}} {nbt}"], "at": list(at), "expect": "(?i)modified"}]


def slot(at, index, item):
    return {"ctl": ["command", f"item replace block {{x}} {{y}} {{z}} container.{index} with {item}"], "at": list(at), "expect": "(?i)replaced"}


def in_slot(at, index, item):
    return {
        "ctl": ["command", f"execute if items block {{x}} {{y}} {{z}} container.{index} {item}"],
        "at": list(at),
        "expect": "Test passed",
    }


def use(tool, face="up", at=(0, 0, 0)):
    return [{"give": tool, "count": 1}, {"ctl": ["command", f"item replace entity @s weapon.mainhand with {tool}"]}, {"use": tool, "on": list(at), "face": face, "keep": True}, {"wait": 5}]


def scenario(name, covers, steps, level=3):
    return {"name": name, "level": level, "covers": covers, "steps": START + steps}


def full(item, fe=1_000_000):
    return with_data(item, mffs_fe=fe)


def charging(item, start, rate, cap):
    at = (0, 0, 0)
    return [
        *placed(at, CAPACITOR, '{"mrfs:stored":"9000000","mrfs:mode":"3","mrfs:switch_mode":"2","mrfs:switch_value":"1"}'),
        {"command": "tick freeze"},
        slot(at, 2, with_data(item, mffs_fe=start)),
        {"command": "tick step 1"},
        {"wait": 10},
        in_slot(at, 2, f"mrfs:{item}[custom_data~{data_text(mffs_fe=min(start + rate, cap))}]"),
        {"command": "tick unfreeze"},
    ]


def read_cycles(at, expr):
    return [{"data": [*at, "mrfs:ex_cycles"], "save": "c"}, {"expect_value": expr}]


def fuel(item, cycles):
    at = (0, 0, 0)
    powered = f'{{"mrfs:ex_cycles":"{cycles - 5}","energy":200000,"mrfs:active":"true"}}'
    return [block(at, EXTRACTOR), {"wait": 5}, slot(at, 0, f"{item} 2"), {"wait": 10},
            {"ctl": ["command", f"data merge block {{x}} {{y}} {{z}} {powered}"], "at": list(at), "expect": "(?i)modified"},
            {"wait": 260}, {"expect_container": [*at, item, "==1"]}, *read_cycles(at, "$c < 100")]


def fuel_cell(cycles):
    at = (0, 0, 0)
    cell = f"mrfs:forcicium_cell[custom_data={data_text(mffs_charge=10)}]"
    powered = f'{{"mrfs:ex_cycles":"{cycles - 5}","energy":200000,"mrfs:active":"true"}}'
    return [block(at, EXTRACTOR), {"wait": 5}, slot(at, 4, cell), {"wait": 10},
            {"ctl": ["command", f"data merge block {{x}} {{y}} {{z}} {powered}"], "at": list(at), "expect": "(?i)modified"},
            {"wait": 260}, in_slot(at, 4, f"mrfs:forcicium_cell[custom_data~{data_text(mffs_charge=9)}]"), *read_cycles(at, "$c < 100")]


WRENCH_LINE = "rotates an MFFS block for 1000 FE, picks it up for 1000 FE when the clicked side is its facing; repairs a burnt projector for 10,000 FE"
CRYSTAL_LIMIT = "refuses an insert above its maximum and a drain below zero"
WRITES_ID = "writes a personal ID from a blank card for 1000 FE"
BLANK_IN_INVENTORY = {"ctl": ["command", "item replace entity @s inventory.5 with mrfs:blank_card"], "expect": "(?i)replaced"}

TOOL_SCENARIOS = {
    "wrench": [
        scenario("wrench: turning a capacitor costs 1000 FE", [WRENCH_LINE], [
            block((0, 0, 0), CAPACITOR), {"wait": 5}, *use(full("wrench")),
            {"expect_block": [0, 0, 0, "facing=up"]}, held("wrench", mffs_fe=999_000)]),
        scenario("wrench: without FE nothing turns", [], [
            block((0, 0, 0), CAPACITOR), {"wait": 5}, *use(full("wrench", 999)),
            {"expect_block": [0, 0, 0, "facing=north"]}, held("wrench", mffs_fe=999)]),
        scenario("wrench: clicking a capacitor's facing side picks it up for 1,000 FE", [WRENCH_LINE], [
            {"setblock": [0, 0, 0, "mrfs:capacitor[facing=north]"]}, {"wait": 5}, *use(full("wrench"), face="north"), {"wait": 20},
            {"expect_block": [0, 0, 0, "minecraft:air(\\[.*\\])?"]}, held("wrench", mffs_fe=999_000)]),
        scenario("wrench: repairing a burnt projector costs 10,000 FE", [WRENCH_LINE], [
            *placed((0, 0, 0), "mrfs:projector[facing=north]", '{"mrfs:burnt":"true"}'), {"wait": 5}, *use(full("wrench")),
            {"expect_data": [0, 0, 0, "mrfs:burnt\\D+false"]}, held("wrench", mffs_fe=990_000)]),
    ],
    "switch": [
        scenario("switch: turning an extractor on costs 1000 FE", ["toggles a switchable MFFS block for 1000 FE when the player has Edit MFFS Block"], [
            block((0, 0, 0), EXTRACTOR), {"wait": 5}, *use(full("switch")), held("switch", mffs_fe=999_000),
            {"use": full("switch", 999_000), "on": [0, 0, 0], "face": "up", "keep": True}, {"wait": 5}, held("switch", mffs_fe=998_000)]),
    ],
    "personal_id_writer": [
        scenario("personal ID writer: a blank card becomes the player's card for 1000 FE", [WRITES_ID], [
            block((0, 0, 0), "minecraft:stone"), BLANK_IN_INVENTORY, *use(full("personal_id_writer")),
            carries("personal_id_card", mffs_card="id"), lacks("blank_card"), held("personal_id_writer", mffs_fe=999_000)]),
        scenario("personal ID writer: without FE the blank card stays", [WRITES_ID], [
            block((0, 0, 0), "minecraft:stone"), BLANK_IN_INVENTORY, *use(full("personal_id_writer", 999)),
            carries("blank_card"), lacks("personal_id_card")]),
        scenario("personal ID writer: a machine gives a data link card for 1000 FE",
                 ["writes a data link card from a machine for 1000 FE, needs Use Control System"], [
            block((0, 0, 0), CAPACITOR), {"wait": 10}, BLANK_IN_INVENTORY, *use(full("personal_id_writer")),
            carries("data_link_card", mffs_name="mrfs:capacitor"), lacks("blank_card"), held("personal_id_writer", mffs_fe=999_000)]),
    ],
    "multitool": [
        scenario("multitool: a capacitor charges it by 50,000 FE a tick", ["holds up to 1,000,000 FE and charges at 50,000 FE per tick"],
                 charging("multitool", 100_000, 50_000, 1_000_000)),
        scenario("multitool: it takes no more than 1,000,000 FE", ["holds up to 1,000,000 FE and charges at 50,000 FE per tick"],
                 charging("multitool", 990_000, 50_000, 1_000_000)),
    ],
    "power_card": [
        scenario("power card: a capacitor moves 1,000,000 FE into it a pass", ["stores up to 10,000,000 FE and moves up to 1,000,000 FE per pass"],
                 charging("power_card", 100_000, 1_000_000, 10_000_000)),
        scenario("power card: it takes no more than 10,000,000 FE", ["stores up to 10,000,000 FE and moves up to 1,000,000 FE per pass"],
                 charging("power_card", 9_900_000, 1_000_000, 10_000_000)),
    ],
    "force_power_crystal": [
        scenario("force power crystal: a full one takes nothing more", [CRYSTAL_LIMIT], charging("force_power_crystal", 4_990_000, 50_000, 5_000_000)),
        scenario("force power crystal: an empty one gives nothing", [CRYSTAL_LIMIT], [
            *placed((0, 0, 0), CAPACITOR, '{"mrfs:stored":"5000","mrfs:mode":"4","mrfs:switch_mode":"2","mrfs:switch_value":"1"}'), {"wait": 2},
            slot((0, 0, 0), 2, with_data("force_power_crystal", mffs_fe=0)), {"wait": 10},
            {"data": [0, 0, 0, "mrfs:stored"], "save": "s"}, {"expect_value": "$s == 5000"},
            in_slot((0, 0, 0), 2, f"mrfs:force_power_crystal[custom_data~{data_text(mffs_fe=0)}]")]),
        scenario("force power crystal: its FE survives a chunk reload", ["keeps stored FE through reload_chunk"], [
            block((0, 0, 0), "minecraft:chest"), slot((0, 0, 0), 3, with_data("force_power_crystal", mffs_fe=1234567)), {"reload_chunk": True},
            in_slot((0, 0, 0), 3, f"mrfs:force_power_crystal[custom_data~{data_text(mffs_fe=1234567)}]")], level=5),
    ],
    "capacitor_capacity_upgrade": [
        scenario("capacitor capacity upgrade: 2,000,000 FE each, nine at most", ["adds 2,000,000 FE capacity per upgrade in the capacitor, max 9"], [
            block((0, 0, 0), CAPACITOR), {"wait": 5}, {"data": [0, 0, 0, "mrfs:capacity"], "save": "a"},
            slot((0, 0, 0), 0, "mrfs:capacitor_capacity_upgrade 1"), {"wait": 5}, {"data": [0, 0, 0, "mrfs:capacity"], "save": "b"},
            slot((0, 0, 0), 0, "mrfs:capacitor_capacity_upgrade 9"), {"wait": 5}, {"data": [0, 0, 0, "mrfs:capacity"], "save": "c"},
            {"expect_value": "$b - $a == 2000000"}, {"expect_value": "$c - $a == 18000000"},
            {"give": "mrfs:capacitor_capacity_upgrade", "count": 1}, {"hold": "mrfs:capacitor_capacity_upgrade"},
            check("weapon.mainhand mrfs:capacitor_capacity_upgrade[max_stack_size=9]")]),
    ],
    "capacitor_range_upgrade": [
        scenario("capacitor range upgrade: 8 blocks a level, 80 at nine", ["sets transmit range to 8 x (level + 1) blocks, max 80 at 9"], [
            block((0, 0, 0), CAPACITOR), {"wait": 5}, {"data": [0, 0, 0, "mrfs:range"], "save": "a"},
            slot((0, 0, 0), 1, "mrfs:capacitor_range_upgrade 1"), {"wait": 5}, {"data": [0, 0, 0, "mrfs:range"], "save": "b"},
            slot((0, 0, 0), 1, "mrfs:capacitor_range_upgrade 9"), {"wait": 5}, {"data": [0, 0, 0, "mrfs:range"], "save": "c"},
            {"expect_value": "$a == 8"}, {"expect_value": "$b == 16"}, {"expect_value": "$c == 80"}]),
    ],
    "forcicium": [scenario("forcicium: one gives 250 work cycles", ["burns as extractor fuel for 250 work cycles"], fuel("mrfs:forcicium", 250))],
    "forcicium_cell": [
        scenario("forcicium cell: one use gives 230 work cycles", ["burns as extractor fuel for 230 work cycles per use"],
                 fuel_cell(230)),
        scenario("forcicium cell: only the cell that was switched on fills", ["the active state is saved per stack, not shared between cells"], [
            {"ctl": ["command", "item replace entity @s inventory.5 with mrfs:forcicium 20"], "expect": "(?i)replaced"},
            {"ctl": ["command", f"item replace entity @s inventory.4 with {with_data('forcicium_cell', mffs_charge=500)}"], "expect": "(?i)replaced"},
            {"ctl": ["command", f"item replace entity @s weapon.mainhand with {with_data('forcicium_cell', mffs_charge=0)}"], "expect": "(?i)replaced"},
            {"use_item": True}, {"wait": 60}, carries("forcicium_cell", mffs_charge=20), carries("forcicium_cell", mffs_charge=500),
            lacks("forcicium")]),
    ],
    "blank_card": [
        scenario("blank card: each of the five cards has its recipe", ["shapeless recipe from any of the five cards gives 1 blank card"], [
            {"ctl": ["command", f"recipe give @s mrfs:blank_card_from_{card}"], "expect": "(?i)unlocked"}
            for card in ("access_card", "data_link_card", "personal_id_card", "power_link_card", "security_link_card")]),
    ],
}
