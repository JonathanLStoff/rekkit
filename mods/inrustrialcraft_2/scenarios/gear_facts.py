"""Gear facts: what charge items hold, take and give, the armour and durability of worn and carried gear, the hazmat set,
the quantum and nano suits in use, the jetpacks, the mining laser's modes, the wrench, the cutter and the scanners."""

from gen_lib import MOD
from gen_steps import became, check, put, test, wait
from scenario_text import attr, charge_of, item
from scenarios.tools import clock, survival

STORAGE = {1: ("batbox", 40000), 2: ("mfe", 60000), 3: ("mfsu", 300000)}
HAZMAT = [("chest", "hazmat_suit"), ("legs", "hazmat_suit_leggings"), ("feet", "rubber_boots"), ("head", "scuba_helmet")]
ELECTRIC = "inrustrialcraft_2:electricity"
RADIATION = "inrustrialcraft_2:radiation"
WATER = [put(0, 0, 0, "minecraft:water"), put(0, 1, 0, "minecraft:water"), put(0, 2, 0, "minecraft:water")]
SURVIVAL = {"command": "gamemode survival @s"}


def hunger(seconds=5):
    """Empties the food bar within a few seconds (copied from equivalent_rust_2's hunger): amplifier 127 overflows."""
    return [{"command": "difficulty easy"}, {"command": "gamemode survival"},
            {"command": f"effect give @s minecraft:hunger {seconds} 255"}, wait(seconds * 20 + 5)]


def held_charge(name):
    """The held item's charge from /data: the inventory reply has other numbers that follow `charge`."""
    return {"ctl": ["command", "data get entity @s SelectedItem"], "save": {"name": name, "regex": r"charge\D+(\d+)"}}


CABLE = "uninsulated_copper_cable"
LOSSLESS_WRENCH = f"{MOD}:electric_wrench[custom_data={{charge:12000,losslessMode:1b}}]"


def stack(name, charge):
    """The item in slot 0 of a storage block, with its charge in custom data."""
    return f'[{{Slot:0b,id:"{item(name)}",count:1,components:{{"minecraft:custom_data":{{charge:{charge}}}}}}}]'


def read(name):
    """The charge of the item in the storage at the origin, saved as `name`."""
    return {"ctl": ["command", "data get block {x} {y} {z} Items"], "at": [0, 0, 0],
            "save": {"name": name, "regex": r"charge\D+(\d+)"}}


def held(name):
    """The charge of the item in hand, saved as `name`."""
    return {"ctl": ["command", "data get entity @s SelectedItem"], "save": {"name": name, "regex": r"charge\D+(\d+)"}}


def damage(name):
    """The damage of the carried or worn item (not its max_damage), saved as `name`; an undamaged item has none."""
    return {"ctl": ["inventory"], "save": {"name": name, "regex": r"[^_]damage\W+(\d+)"}}


def air(name):
    """The player's breath, saved as `name`."""
    return {"ctl": ["command", "data get entity @s Air"], "save": {"name": name, "regex": r"data: (-?\d+)"}}


def duration(name):
    """The duration of the player's first active effect, saved as `name`."""
    return {"ctl": ["command", "data get entity @s active_effects"], "save": {"name": name, "regex": r"duration\D+(\d+)"}}


def equip(name, slot, charge=None):
    return {"equip": item(name, charge), "slot": slot}


def pack_feeds_hoe(pack, capacity, transfer):
    """A pack gives no EU a tick: a tool in hand is filled from it when the tool is used. Tilling dirt takes 50 EU, and the
    hoe is filled from the pack before and after, so it ends full at 10000 (not shown: the other sides)."""
    return test(f"{pack} charges the electric hoe in hand when it is used (not shown: the other sides)", 2,
                [attr(pack, f"gives EU out at {transfer}")], put(0, 0, 0, "minecraft:dirt"),
                equip(pack, "chest", capacity), {"hold": item("electric_hoe", 0)},
                {"interact": [0, 0, 0], "face": "up", "keep": True}, wait(5), held("c1"),
                became(0, 0, 0, "minecraft:farmland"), check("$c1 == 10000"))


#: One jump at a run, southward from the scenario's origin.
LEAP = [{"tp": [0, 0, 0]}, {"look": [0, 0]}, wait(5), {"ctl": ["move", "forward", "0.8", "--sprint", "--jump"]}, wait(120)]


def hazmat_set(skip=None):
    return [equip(name, slot) for slot, name in HAZMAT if name != skip]


def charge_tests(name, capacity, rate, tier, holds, per_tick):
    """Charged from capacity - 1 it becomes `capacity` and no more; charged from 0 for 10 ticks it takes `rate` per tick."""
    block, energy = STORAGE[tier]
    return [
        test(f"{name} stores {capacity} EU", 2, holds,
             put(0, 0, 0, block, energy=energy, Items=stack(name, capacity - 1)), wait(10), read("c1"),
             check(f"$c1 == {capacity}")),
        test(f"{name} charges {rate} EU a tick", 2, per_tick,
             clock("ta"), put(0, 0, 0, block, energy=energy, Items=stack(name, 0)), clock("t0"), wait(10), clock("t1"), read("c0"),
             clock("t2"), check(f"$c0 >= {rate} * ($t1 - $t0 - 2)"), check(f"$c0 <= {rate} * ($t2 - $ta + 2)")),
    ]


def points(name, slot, amount):
    """The player's armour bare, then with the piece on: the piece's points."""
    return test(f"{name} armour points are {amount}", 2, [attr(name, f"{amount} armour points")],
                {"attribute": "minecraft:armor", "target": "@s", "save": "bare"}, equip(name, slot),
                {"attribute": "minecraft:armor", "target": "@s", "save": "worn"},
                check(f"$worn - $bare == {amount}"))


def durable(name, amount, start, tail=" (not shown: nothing)"):
    """The item's max damage (its durability) is `amount`, as the inventory reply shows it."""
    return test(f"{name} has max damage {amount}{tail}", 2, [attr(name, start)],
                {"give": item(name), "count": 1}, {"hold": item(name)},
                {"ctl": ["inventory"], "expect": rf"max_damage\W+{amount}\b"})


def absorbs(name, level, covers, tail):
    """The full hazmat set takes no electric or radiation damage from a hit of 10."""
    return test(f"{name} {tail}", level, covers, hazmat_set(),
                {"damage": 10, "type": ELECTRIC, "save": "e"}, {"damage": 10, "type": RADIATION, "save": "r"},
                check("$e < 0.5"), check("$r < 0.5"))


def drain(name, level, covers, cost, setup, act, tail=" (not shown: nothing)", charge=10000):
    """An item held with `charge`: after `act` its charge is `cost` less."""
    return test(f"{name} drains {cost} EU{tail}", level, covers, setup, {"give": item(name, charge), "count": 1},
                {"hold": item(name, charge)}, charge_of("before"), act, wait(5), charge_of("after"),
                check(f"$before - $after == {cost}"))


def air_cell(level, covers, name):
    """Scuba helmet in water for 230 ticks: the breath falls to 100 or less, an air cell is used and the breath is back up."""
    return test(name, level, covers, SURVIVAL, equip("scuba_helmet", "head"), {"give": item("compressed_air_cell"), "count": 1},
                WATER, {"tp": [0, 0, 0]}, wait(230), air("a"), {"expect_item": [item("compressed_air_cell"), "==0"]},
                check("$a > 100"))


CHARGED = {
    "nanosuit_helmet": charge_tests("nanosuit_helmet", 100000, 160, 2,
                                    [attr("nanosuit_helmet", "holds 100000 EU at tier 2, 160 per tick")],
                                    [attr("nanosuit_helmet", "holds 100000 EU at tier 2, 160 per tick")]),
    "nanosuit_bodyarmor": charge_tests("nanosuit_bodyarmor", 100000, 160, 2,
                                       [attr("nanosuit_bodyarmor", "holds 100000 EU at tier 2, 160 per tick")],
                                       [attr("nanosuit_bodyarmor", "holds 100000 EU at tier 2, 160 per tick")]),
    "nanosuit_leggings": charge_tests("nanosuit_leggings", 100000, 160, 2,
                                      [attr("nanosuit_leggings", "holds 100000 EU at tier 2, 160 per tick")],
                                      [attr("nanosuit_leggings", "holds 100000 EU at tier 2, 160 per tick")]),
    "nanosuit_boots": charge_tests("nanosuit_boots", 100000, 160, 2,
                                   [attr("nanosuit_boots", "holds 100000 EU at tier 2, 160 per tick")],
                                   [attr("nanosuit_boots", "holds 100000 EU at tier 2, 160 per tick")]),
    "quantumsuit_helmet": charge_tests("quantumsuit_helmet", 1000000, 1000, 3,
                                       [attr("quantumsuit_helmet", "holds 1000000 EU at tier 3, 1000 per tick")],
                                       [attr("quantumsuit_helmet", "holds 1000000 EU at tier 3, 1000 per tick")]),
    "quantumsuit_bodyarmor": charge_tests("quantumsuit_bodyarmor", 1000000, 1000, 3,
                                          [attr("quantumsuit_bodyarmor", "holds 1000000 EU at tier 3, 1000 per tick")],
                                          [attr("quantumsuit_bodyarmor", "holds 1000000 EU at tier 3, 1000 per tick")]),
    "quantumsuit_leggings": charge_tests("quantumsuit_leggings", 1000000, 1000, 3,
                                         [attr("quantumsuit_leggings", "holds 1000000 EU at tier 3, 1000 per tick")],
                                         [attr("quantumsuit_leggings", "holds 1000000 EU at tier 3, 1000 per tick")]),
    "nightvision_goggles": charge_tests("nightvision_goggles", 20000, 200, 1,
                                        [attr("nightvision_goggles", "holds 20000 EU at tier 1, 200 per tick")],
                                        [attr("nightvision_goggles", "holds 20000 EU at tier 1, 200 per tick")]),
    "electric_jetpack": charge_tests("electric_jetpack", 30000, 60, 1,
                                     [attr("electric_jetpack", "holds 30000 EU at tier 1, 60 per tick")],
                                     [attr("electric_jetpack", "holds 30000 EU at tier 1, 60 per tick")]),
    "mining_laser": charge_tests("mining_laser", 200000, 120, 2,
                                 [attr("mining_laser", "holds 200000 EU at tier 2")],
                                 [attr("mining_laser", "charges at 120 EU per tick")]),
    "nano_saber": charge_tests("nano_saber", 40000, 128, 2,
                               [attr("nano_saber", "holds 40000 EU at tier 2")],
                               [attr("nano_saber", "128 per tick")]),
    "od_scanner": charge_tests("od_scanner", 10000, 50, 1,
                               [attr("od_scanner", "holds 10000 EU at tier 1")],
                               [attr("od_scanner", "50 per tick")]),
    "ov_scanner": charge_tests("ov_scanner", 10000, 50, 2,
                               [attr("ov_scanner", "holds 10000 EU at tier 2")],
                               [attr("ov_scanner", "50 per tick")]),
}
EXTRA = {
    "bronze_helmet": [points("bronze_helmet", "head", 3)],
    "bronze_chestplate": [points("bronze_chestplate", "chest", 8)],
    "bronze_leggings": [points("bronze_leggings", "legs", 6)],
    "bronze_boots": [points("bronze_boots", "feet", 3)],
    "bronze_axe": [durable("bronze_axe", 350, "bronze material: 350 durability",
                           " (not shown: harvest level 2)")],
    "bronze_hoe": [durable("bronze_hoe", 350, "bronze material: 350 durability",
                           " (not shown: harvest level 2)")],
    "bronze_shovel": [durable("bronze_shovel", 350, "bronze material: 350 durability",
                              " (not shown: harvest level 2)")],
    "bronze_sword": [durable("bronze_sword", 350, "bronze material: 350 durability",
                             " (not shown: attack bonus 2)")],
    "hazmat_suit": [
        durable("hazmat_suit", 64, "64 durability"),
        absorbs("hazmat_suit", 2, [attr("hazmat_suit", "with the full set it absorbs electric")],
                "absorbs electric and radiation with the full set (not shown: nothing)"),
        test("hazmat chest alone takes double durability on a hit of 4 (not shown: the set's other rules)", 2,
             [attr("hazmat_suit", "without it a hit costs double")], equip("hazmat_suit", "chest"),
             {"damage": 4, "type": "minecraft:generic"}, wait(2), {"ctl": ["inventory"], "expect": r"[^_]damage\W+8\b"}),
    ],
    "hazmat_suit_leggings": [
        durable("hazmat_suit_leggings", 64, "64 durability"),
        test("without the leggings a hazmat piece still takes the electric hit whole and wears (not shown: the durability cost)", 2,
             [attr("hazmat_suit_leggings", "one of the four full hazmat")], hazmat_set(skip="hazmat_suit_leggings"),
             {"damage": 10, "type": ELECTRIC, "save": "e"}, wait(2), {"ctl": ["inventory"], "expect": r"damage\W+\d"},
             check("$e < 0.5")),
    ],
    "scuba_helmet": [
        durable("scuba_helmet", 64, "64 durability"),
        absorbs("scuba_helmet", 2, [attr("scuba_helmet", "with the full set it absorbs electric")],
                "absorbs electric and radiation with the full set (not shown: nothing)"),
        air_cell(2, [attr("scuba_helmet", "at breath 100 or less")],
                 "scuba helmet uses an air cell at breath 100 or less (not shown: nothing)"),
        test("scuba helmet in lava gives fire resistance (not shown: its 20 ticks, a hit by the lava gives 60)", 3,
             [attr("scuba_helmet", "in lava it applies")], SURVIVAL, hazmat_set(),
             put(0, 0, 0, "minecraft:lava"), put(0, 1, 0, "minecraft:lava"),
             {"tp": [0, 0, 0]}, wait(2), duration("d"), check("$d >= 1"), check("$d <= 60")),
    ],
    "compressed_air_cell": [
        air_cell(4, [attr("compressed_air_cell", "the scuba helmet uses one at breath 100")],
                 "a scuba helmet swaps one air cell at breath 100 or less (not shown: nothing)"),
    ],
    "insulation_cutter": [
        durable("insulation_cutter", 512, "512 damage"),
        # Right-click on a bare cable with rubber adds insulation for 1 damage (ItemToolCutter.a): 512 -> 513 breaks it.
        test("insulation cutter stack loses one cutter at 512 damage (not shown: the 513th)", 2,
             [attr("insulation_cutter", "a stack loses one cutter")],
             {"give": f"{MOD}:insulation_cutter[damage=511]", "count": 2}, {"give": item("rubber"), "count": 1},
             put(0, 0, 0, CABLE), {"use": item("insulation_cutter"), "on": [0, 0, 0]}, wait(5),
             {"expect_item": [item("insulation_cutter"), "==1"]}),
    ],
    "quantumsuit_helmet": [
        test("quantum helmet adds 200 breath under 100 for 1000 EU (not shown: nothing)", 3,
             [attr("quantumsuit_helmet", "1000 EU adds 200 breath")], SURVIVAL,
             WATER, {"tp": [0, 0, 0]}, wait(170), equip("quantumsuit_helmet", "head", 1000000), wait(20), air("a2"), charge_of("c2"),
             check("$c2 == 999000"), check("$a2 > 150")),
        test("quantum helmet eats a tin can for 1000 EU when food is low (not shown: nothing)", 3,
             [attr("quantumsuit_helmet", "eats a tin can"), attr("filled_tin_can", "the quantum helmet eats one")], SURVIVAL,
             equip("quantumsuit_helmet", "head", 1000000), *hunger(5),
             {"ctl": ["command", "data get entity @s foodLevel"], "save": {"name": "food", "regex": r"entity data: (\d+)"}},
             charge_of("before"), {"give": f"{MOD}:filled_tin_can", "count": 1}, wait(80), charge_of("after"),
             check("$food < 20"), check("$before - $after == 1000"), {"expect_item": [f"{MOD}:tin_can", "==1"]}),
    ],
    "rubber_boots": [
        test("hazmat boots absorb a fall of 4 for 1 durability (not shown: the falls of 8 or more)", 2,
             [attr("rubber_boots", "hazmat boots: falls under 8")], equip("rubber_boots", "feet"),
             {"fall": 4, "save": "worn"}, check("$worn == 0"), {"ctl": ["inventory"], "expect": r"[^_]damage\W+1\b"}),
    ],
    "quantumsuit_boots": [
        test("quantum boots: a boosted jump costs 1000 EU on landing (not shown: nothing)", 2,
             [attr("quantumsuit_boots", "1000 EU refills the jump boost")], equip("quantumsuit_boots", "feet", 1000000),
             {"tp": [0, 0, 0]}, {"look": [0, 0]}, wait(5), charge_of("before"),
             {"ctl": ["move", "forward", "0.8", "--sprint", "--jump"]}, wait(120), charge_of("after"),
             check("$before - $after >= 1000"), area=[6, 40, 14]),
        test("quantum boots carry a running jump further (not shown: the exact 3.5)", 2,
             [attr("quantumsuit_boots", "a jump boost multiplies sideways speed")], LEAP, {"state": "position.2", "save": "bare"},
             equip("quantumsuit_boots", "feet", 1000000), LEAP, {"state": "position.2", "save": "worn"}, {"tp": [0, 0, 0]},
             {"state": "position.2", "save": "start"}, check("$worn - $start > ($bare - $start) * 1.3"), area=[6, 40, 14]),
    ],
    "quantumsuit_leggings": [
        test("quantum leggings draw 100 EU a tick sprinting on the ground (not shown: nothing)", 2,
             [attr("quantumsuit_leggings", "100 EU per tick while sprinting")], equip("quantumsuit_leggings", "legs", 1000000),
             # ItemArmorQuantumSuit: 1000 EU per 10 sprinting ticks, so 100 per tick. The walk stands still a while at both ends.
             {"command": "tick rate 20"}, charge_of("before"), {"ctl": ["command", "time query gametime"], "save": {"name": "t0", "regex": r"(\d+)"}},
             {"walk_speed": 3, "sprint": True, "save": "sp"},
             {"ctl": ["command", "time query gametime"], "save": {"name": "t1", "regex": r"(\d+)"}}, charge_of("after"),
             {"command": "tick rate 60"},
             check("$before - $after <= 100 * ($t1 - $t0) + 1000"), check("$before - $after >= 3000"), area=[6, 40, 14]),
        test("quantum leggings push forward faster when sprinting (not shown: the exact 0.22 per tick)", 2,
             [attr("quantumsuit_leggings", "pushes forward 0.22")], {"walk_speed": 2, "sprint": True, "save": "bare"},
             equip("quantumsuit_leggings", "legs", 1000000), {"walk_speed": 2, "sprint": True, "save": "worn"},
             check("$worn > $bare * 1.3")),
    ],
    "nano_saber": [
        test("nano saber hits for 4 off and 20 on (not shown: mining speed 4)", 2,
             [attr("nano_saber", "on mines at speed 4 and hits for 20")],
             {"give": item("nano_saber", 40000), "count": 1}, {"hold": item("nano_saber", 40000)},
             {"summon": "minecraft:iron_golem", "at": [0, 0, 1], "nbt": "{NoAI:1b,PersistenceRequired:1b}"},
             {"attack": "minecraft:iron_golem", "save": {"name": "off", "path": "health"}}, {"use_item": 0.2},
             {"attack": "minecraft:iron_golem", "save": {"name": "on", "path": "health"}}, check("$off == 96"), check("$on == $off - 20")),
        test("nano saber drains 80 EU per block broken (not shown: nothing)", 2,
             [attr("nano_saber", "80 EU per block broken")], put(0, 0, 0, "minecraft:torch"),
             {"give": item("nano_saber", 40000), "count": 1}, {"hold": item("nano_saber", 40000)}, {"use_item": 0.2},
             clock("t0"), held_charge("before"), {"break": [0, 0, 0]}, wait(5), held_charge("after"), clock("t1"),
             check("$before - $after >= 80"), check("($before - $after - 80) % 512 == 0"),
             check("$before - $after <= 80 + 512 * (($t1 - $t0) / 16 + 1)")),
        test("nano saber in the hotbar drains 512 EU every 16 ticks (not shown: nothing)", 3,
             [attr("nano_saber", "in the hotbar it drains")],
             {"give": item("nano_saber", 40000), "count": 1}, {"hold": item("nano_saber", 40000)}, {"use_item": 0.2},
             charge_of("before"), clock("t0"), wait(64), charge_of("after"), clock("t1"),
             check("$before - $after >= 32 * ($t1 - $t0 - 17)"), check("$before - $after <= 32 * ($t1 - $t0 + 2)")),
        test("nano saber outside the hotbar drains 128 EU every 64 ticks (not shown: nothing)", 3,
             [attr("nano_saber", "elsewhere 128 EU")],
             {"command": "clear @s"}, {"hold": item("nano_saber", 40000)}, {"use_item": 0.2},
             {"ctl": ["command", "item replace entity @s inventory.9 from entity @s weapon.mainhand"]},
             {"ctl": ["command", "item replace entity @s weapon.mainhand with minecraft:air"]},
             wait(10), charge_of("before"), clock("t0"), wait(128), charge_of("after"), clock("t1"),
             check("$before - $after >= 2 * ($t1 - $t0 - 64)"), check("$before - $after <= 2 * ($t1 - $t0 + 2)")),
    ],
    "nightvision_goggles": [
        test("nightvision goggles cost 1 EU a tick while on (not shown: nothing)", 2,
             [attr("nightvision_goggles", "costs 1 EU per tick while on")], equip("nightvision_goggles", "head", 20000),
             {"use_item": 0.2}, charge_of("before"), clock("t0"), wait(100), charge_of("after"), clock("t1"),
             check("abs(($before - $after) - ($t1 - $t0)) <= 10")),
        test("nightvision goggles in sky light give an effect for 100 + (light - 13) x 50 ticks (not shown: the effect's kind)", 3,
             [attr("nightvision_goggles", "in sky light over 12")], equip("nightvision_goggles", "head", 20000),
             {"command": "time set noon"}, {"use_item": 0.2}, wait(10), duration("d"), check("$d >= 150"), check("$d <= 210")),
        test("nightvision goggles under a roof give the other effect for 250 ticks (not shown: the effect's kind)", 3,
             [attr("nightvision_goggles", "under a roof")], equip("nightvision_goggles", "head", 20000),
             put(0, 2, -2, "minecraft:stone"), {"command": "time set noon"}, {"use_item": 0.2}, wait(10), duration("d"),
             check("$d >= 230"), check("$d <= 255")),
    ],
    "od_scanner": [
        test("od scanner reports ore density (not shown: the 5 x 5 columns down to y 1)", 2,
             [attr("od_scanner", "scans 5 x 5 columns")], {"give": item("od_scanner", 10000), "count": 1},
             {"hold": item("od_scanner", 10000)}, {"use_item": 0.2}, wait(5), {"expect_message": r"Ore density\D+\d+"}),
    ],
    "ov_scanner": [
        test("ov scanner reports ore value (not shown: the 9 x 9 columns down to y 1)", 2,
             [attr("ov_scanner", "scans 9 x 9 columns")], {"give": item("ov_scanner", 10000), "count": 1},
             {"hold": item("ov_scanner", 10000)}, {"use_item": 0.2}, wait(5), {"expect_message": r"Ore value\D+\d+"}),
    ],
    "electric_wrench": [
        test("electric wrench right-click in air sets lossless mode in its NBT (not shown: nothing)", 2,
             [attr("electric_wrench", "right-click air toggles lossless")],
             {"give": item("electric_wrench", 12000), "count": 1}, {"hold": item("electric_wrench", 12000)},
             {"key": "shift", "action": "down"}, wait(10), {"use_item": 0.2}, wait(10), {"key": "shift", "action": "up"}, wait(2),
             {"ctl": ["inventory"], "expect": r"losslessMode\W+1"}),
    ],
    "chainsaw": [
        test("chainsaw shears a sheep for 100 EU (not shown: shearing a block)", 2,
             [attr("chainsaw", "shearing an entity or block costs 100 EU")],
             {"summon": "minecraft:sheep", "at": [0, 0, 1]}, {"give": item("chainsaw", 10000), "count": 1},
             {"hold": item("chainsaw", 10000)}, charge_of("before"), {"interact_entity": "minecraft:sheep"}, wait(5),
             charge_of("after"), check("$before - $after == 100")),
        test("chainsaw breaks leaves at once (not shown: speed 12)", 2, [attr("chainsaw", "speed 12 on leaves")],
             put(0, 0, 0, "minecraft:oak_leaves[persistent=true]"), {"give": item("chainsaw", 10000), "count": 1},
             {"hold": item("chainsaw", 10000)}, {"break": [0, 0, 0]}, wait(5), became(0, 0, 0, "minecraft:air")),
    ],
    "electric_hoe": [
        drain("electric_hoe", 2, [attr("electric_hoe", "50 EU per break started")], 50,
              put(0, 0, 0, "minecraft:stone"), [{"break": [0, 0, 0]}, wait(5)], " a break started (not shown: nothing)"),
    ],
    "mining_laser": [
        test(f"mining laser {mode} mode costs {cost} EU a shot (not shown: beam power)", 2,
             [attr("mining_laser", "seven modes")],
             put(0, 0, 0, "minecraft:stone"),
             {"give": f"{MOD}:mining_laser[custom_data={{charge:200000,laserSetting:{index}}}]", "count": 1},
             {"hold": f"{MOD}:mining_laser[custom_data={{charge:200000,laserSetting:{index}}}]"},
             {"look": [0, 45]}, held("before"), {"use_item": 0.2}, wait(5), held("after"),
             check(f"$before - $after == {cost}"))
        for mode, index, cost in [("mining", 0, 1250), ("low focus", 1, 100), ("long range", 2, 5000),
                                  ("horizontal", 3, 3000), ("super heat", 4, 2500), ("scatter", 5, 10000),
                                  ("explosive", 6, 5000)]
    ] + [],
    "batpack": [pack_feeds_hoe("batpack", 60000, 100)],
    "lappack": [pack_feeds_hoe("lappack", 300000, 250)],
    "static_boots": [
        test("static boots charge the chest item 1 to 3 EU per 5 blocks walked (not shown: the exact rate)", 2,
             [attr("static_boots", "charges the chest-slot")], equip("static_boots", "feet"),
             equip("nanosuit_bodyarmor", "chest", 0), {"walk_speed": 5, "save": "s"}, charge_of("c"),
             check("$c >= $s * 0.8"), check("$c <= $s * 3.6")),
    ],
    "wrench": [
        test("wrench removes a batbox for 10 damage (not shown: machine drop rates)", 2,
             [attr("wrench", "removal costs 10 damage")], put(0, 0, 0, "batbox[facing=north]"), {"give": item("wrench"), "count": 1},
             {"hold": item("wrench")}, {"use": item("wrench"), "on": [0, 0, 0], "face": "north"}, wait(5), became(0, 0, 0, "minecraft:air"),
             {"ctl": ["inventory"], "expect": r"[^_]damage\W+10\b"}),
        test("wrench removes a batbox at drop rate 1 (not shown: the drop, the inventory check cannot see it)", 2,
             [attr("wrench", "drop chance: generators")], put(0, 0, 0, "batbox[facing=north]"), {"give": item("wrench"), "count": 1},
             {"hold": item("wrench")}, {"use": item("wrench"), "on": [0, 0, 0], "face": "north"}, wait(5),
             became(0, 0, 0, "minecraft:air")),
        test("electric wrench in lossless mode removes a generator for 10000 EU, 200 points (not shown: nothing)", 2,
             [attr("wrench", "lossless removal costs 200")], put(0, 0, 0, "generator"),
             {"give": LOSSLESS_WRENCH, "count": 1}, {"hold": LOSSLESS_WRENCH}, charge_of("before"),
             {"use": LOSSLESS_WRENCH, "on": [0, 0, 0]}, wait(5), charge_of("after"),
             check("$before - $after == 10000"), became(0, 0, 0, "minecraft:air")),
    ],
    "jetpack": [
        test("jetpack burns 9 units a tick flying (not shown: hovering)", 2, [attr("jetpack", "9 units per tick flying")],
             {"equip": f"{MOD}:jetpack[damage=1]", "slot": "chest"}, {"tp": [0, 4, 0]}, wait(10), damage("d0"), clock("t0"), {"key": "space", "seconds": 1},
             damage("d1"), clock("t1"), check("$d1 - $d0 >= 0.6 * 9 * ($t1 - $t0)"), check("$d1 - $d0 <= 1.05 * 9 * ($t1 - $t0)")),
        test("jetpack hover mode toggles with jump and the mode key (not shown: the exact 6 units)", 2,
             [attr("jetpack", "jump with the mode key")], equip("jetpack", "chest"), {"command": "tick rate 20"}, {"tp": [0, 60, 0]}, wait(3),
             {"key": "shift", "action": "down"}, {"key": "space", "seconds": 0.1}, {"key": "shift", "action": "up"},
             {"expect_message": "Hover Mode enabled."},
             wait(5), damage("d0"), wait(40), damage("d1"), {"command": "tick rate 60"},  # it fires only while it falls
             check("$d1 - $d0 >= 6"), check("$d1 - $d0 <= 300")),
    ],
    "electric_jetpack": [
        test("electric jetpack costs 7 EU a tick flying (not shown: hovering 4 EU)", 2,
             [attr("electric_jetpack", "7 EU per tick flying")], equip("electric_jetpack", "chest", 30000),
             {"tp": [0, 4, 0]}, wait(10), {"state": "position.1", "save": "y0"}, charge_of("before"), clock("t0"), {"key": "space", "seconds": 1},
             {"state": "position.1", "save": "y1"}, charge_of("after"), clock("t1"), check("$y1 > $y0 + 0.5"),
             check("$before - $after >= 0.6 * 7 * ($t1 - $t0)"), check("$before - $after <= 1.05 * 7 * ($t1 - $t0)")),
        test("electric jetpack stops at the 200 block ceiling (not shown: nothing)", 2,
             [attr("electric_jetpack", "flight ceiling 200")], equip("electric_jetpack", "chest", 30000),
             {"key": "space", "seconds": 25}, {"state": "position.1", "save": "y"},
             check("$y <= 201"), check("$y >= 180")),
    ],
}

SCENARIOS = {}
for part in (CHARGED, EXTRA):
    for key, tests in part.items():
        SCENARIOS.setdefault(key, []).extend(tests)
SCENARIOS = {key: survival(tests) for key, tests in SCENARIOS.items()}
# The can's own file has the attribute too.
SCENARIOS["filled_tin_can"] = [{**t, "level": 2} for t in SCENARIOS["quantumsuit_helmet"] if "tin can" in t["name"]]
