"""Facts D: the alchemical chest's repair, Black Hole Band pull and interdiction flag, the matter furnaces' smelt rates, the
matter blocks' missing logic and hardness, and the energy condenser's absorb rate and red matter refusal.

Not covered here, see the report: the charged-item control of the repair, the dark and red matter and
Void Ring / Gem facts in a chest or inventory, the pedestal's toggle and sneak screen, the collector's sun bar, the mind
stone, philosopher's stone, watch, harvest band and talisman dust."""

from gen_steps import became, holds, put, shows, test, wait
from scenario_text import attr, item
from scenarios.devices import BAND, COAL, DIAMOND, DIRT, GLASS, IRON, SAND, clock, contents, machine, rate, summon, summon_item

CHEST = "alchemical_chest"
RED = item("red_matter")
REPAIR = item("talisman_of_repair")
TORCH = item("interdiction_torch")
DAMAGE = r'minecraft:damage"?:\s*(\d+)'


def repair_chest():
    # A talisman of repair takes one point back from each damaged item every 21 ticks (the timer of 20 plus this tick).
    sword = '{Slot:1b,id:"minecraft:diamond_sword",count:1,components:{"minecraft:damage":50}}'
    charm = '{Slot:0b,id:"%s",count:1}' % REPAIR
    return test(f"{CHEST} repairs a damaged item by one every 21 ticks", 4,
                [attr(CHEST, "a repair charm in any slot repairs")],
                put(0, 0, 0, CHEST, Items="[" + charm + "," + sword + "]"),
                clock("t0"), contents("d0", DAMAGE), clock("t1"), wait(105),
                clock("t2"), contents("d1", DAMAGE), clock("t3"),
                rate("$d0 - $d1", 0.8 / 21, 1.2 / 21))


def band_pull():
    # A Black Hole Band in the chest pulls an item entity 5 blocks away in; it ends inside the chest.
    return test(f"{CHEST} pulls an item 5 blocks away in with a Black Hole Band", 4,
                [attr(CHEST, "a Black Hole Band in any slot turns on")],
                machine(CHEST, slots={0: BAND}), {"command": "kill @e[type=item,distance=..12]"},
                summon_item(5, 1, 0, DIRT, "lured"), wait(100), holds(0, 0, 0, DIRT), area=[12, 4])


def condenses(gem):
    # AnalyzeTier: 8 iron (256 each) pay for the dearest product they can, a gold ingot (2048).
    return test(f"{CHEST} condenses eight iron into gold with a {gem}", 4,
                [attr(CHEST, "a Void Ring or Gem of Eternal Density in any slot")],
                machine(CHEST, slots={0: item(gem), 5: (IRON, 8)}), wait(20),
                holds(0, 0, 0, "minecraft:gold_ingot", "==1"), holds(0, 0, 0, IRON, "==0"))


def interdiction_flag():
    # A torch of damage 0 in the chest sets the chest's interdicting block state.
    torch = '{Slot:0b,id:"%s",count:1}' % TORCH
    return test("interdiction torch in an alchemical chest sets its interdicting flag", 4,
                [attr("interdiction_torch", "a torch of damage 0")],
                put(0, 0, 0, CHEST, Items="[" + torch + "]"), wait(5),
                {"ctl": ["command", "execute if block {x} {y} {z} equivalent_rust_2:alchemical_chest[interdicting=true]"],
                 "at": [0, 0, 0], "expect": "Test passed"})


def smelt(block, output, ticks, per_tick, covers, title):
    """The output stack grows by one per `ticks` ticks: 64 sand in, glass out, counted over 60 to 90 ticks."""
    count = rf"count:\s*(\d+),\s*Slot:\s*{output}b"
    return test(title, 3, covers,
                machine(block, slots={0: COAL, 1: (SAND, 64), output: (GLASS, 1)}), wait(2),
                clock("t0"), contents("n0", count), clock("t1"), wait(60 if ticks < 5 else 90),
                clock("t2"), contents("n1", count), clock("t3"),
                rate("$n1 - $n0", per_tick * 0.75, per_tick * 1.25))


def dark_furnace():
    block = "dark_matter_furnace"
    return smelt(block, 10, 9, 1 / 9, [attr(block, "smelts one item every 9 ticks")],
                 f"{block} smelts one item every 9 ticks")


def red_furnace():
    block = "red_matter_furnace"
    return smelt(block, 14, 3, 1 / 3, [attr(block, "smelts one item every 3 ticks")],
                 f"{block} smelts one item every 3 ticks")


def matter_block(block, hardness):
    return [
        test(f"{block} has no logic and no block entity", 3, [attr(block, "a block with no logic")],
             put(0, 0, 0, block), {"ctl": ["command", "data get block {x} {y} {z}"], "at": [0, 0, 0],
                                  "expect": "not a block entity"}),
        test(f"{block} survives a tnt blast that breaks dirt beside it", 3, [attr(block, f"its hardness is {hardness}")],
             put(0, 0, 0, block), put(1, 0, 0, DIRT), summon("minecraft:tnt", 1, 1, 0, "{fuse:1}"), wait(40),
             shows(0, 0, 0, item(block)), became(1, 0, 0, "minecraft:air")),
    ]


def condenser_absorb():
    block = "energy_condenser"
    count = r"count:\s*(\d+),\s*Slot:\s*1b"
    return test(f"{block} absorbs one input item per tick", 3, [attr(block, "absorbs one input item per tick")],
                machine(block, slots={0: DIAMOND, 1: (IRON, 64)}), wait(2),
                clock("t0"), contents("n0", count), clock("t1"), wait(40),
                clock("t2"), contents("n1", count), clock("t3"),
                rate("$n0 - $n1", 0.75, 1.25))


def condenser_refuses_red():
    block = "energy_condenser"
    return test(f"{block} refuses red matter as an input", 4, [attr("red_matter", "an energy condenser refuses red matter")],
                machine(block, slots={0: DIAMOND, 1: (RED, 64)}), wait(40), holds(0, 0, 0, RED, "==64"))


SCENARIOS = {
    CHEST: [repair_chest(), band_pull(), condenses("gem_of_eternal_density"), condenses("void_ring")],
    "interdiction_torch": [interdiction_flag()],
    "dark_matter_furnace": [dark_furnace()],
    "red_matter_furnace": [red_furnace()],
    "dark_matter_block": matter_block("dark_matter_block", 1000000),
    "red_matter_block": matter_block("red_matter_block", 2000000),
    "energy_condenser": [condenser_absorb()],
    "red_matter": [condenser_refuses_red()],
}
