"""GUI lines: each block's screen holds what is put in its slots, at the slot numbers its contract gives (the contract's
"gui" slot list, in the order of the Java slots)."""

from gen_steps import merge, put, test
from gen_steps import items as stacks
from scenario_text import attr, item

RE_BATTERY = item("re_battery")
UPGRADES = [item("overclocker_upgrade"), item("overclocker_upgrade"), item("transformer_upgrade"), item("energy_storage_upgrade")]
#: The GUI line that the screen shows, the slot count of the contract and the item in each slot the line names.
SCREENS = {
    "electrolyzer": ("GUI with a water cell", 2, {0: item("water_cell"), 1: item("electrolyzed_water_cell")}),
    "induction_furnace": ("GUI with inputs", 5, {0: "minecraft:sand", 1: "minecraft:sand", 2: RE_BATTERY, 3: "minecraft:glass", 4: "minecraft:gold_ingot"}),
    "mass_fabricator": ("GUI with the amplifier", 2, {0: item("scrap"), 1: item("uu_matter")}),
    "crop_matron": ("GUI with fertilizer", 9, {0: item("fertilizer"), 1: item("fertilizer"), 2: item("fertilizer"),
                                               3: item("hydration_cell"), 4: item("hydration_cell"), 5: item("hydration_cell"),
                                               6: item("weed_ex"), 7: item("weed_ex"), 8: item("weed_ex")}),
    "iron_furnace": ("GUI with input [56,17]", 3, {0: "minecraft:sand", 1: "minecraft:coal", 2: "minecraft:glass"}),
    "miner": ("GUI with the drill slot", 4, {0: RE_BATTERY, 1: item("od_scanner"), 2: item("mining_pipe"), 3: item("mining_drill")}),
    "pump": ("GUI with a cell slot", 2, {0: item("empty_cell"), 1: RE_BATTERY}),
    "canning_machine": ("GUI with input [69,17]", 4, {0: "minecraft:apple", 1: RE_BATTERY, 2: item("filled_tin_can"), 3: item("tin_can")}),
    "macerator": ("GUI with input [56,17], charge", 7, {0: "minecraft:cobblestone", 1: RE_BATTERY, 2: "minecraft:gravel", 3: UPGRADES[0],
                                                       4: UPGRADES[1], 5: UPGRADES[2], 6: UPGRADES[3]}),
    "extractor": ("GUI with input [56,17], charge", 7, {0: item("rubber_wood"), 1: RE_BATTERY, 2: item("rubber")}),
    "compressor": ("GUI with input [56,17], charge", 7, {0: "minecraft:snowball", 1: RE_BATTERY, 2: "minecraft:snow"}),
    "electric_furnace": ("GUI with input [56,17], charge", 7, {0: "minecraft:sand", 1: RE_BATTERY, 2: "minecraft:glass", 3: UPGRADES[0],
                                                             4: UPGRADES[1], 5: UPGRADES[2], 6: UPGRADES[3]}),
    "recycler": ("GUI with input [56,17] and scrap", 7, {0: "minecraft:dirt", 2: item("scrap")}),
    "personal_safe": ("a private chest", 54, {0: "minecraft:cobblestone", 53: "minecraft:dirt"}),
    "trade_o_mat": ("the owner's GUI", 4, {0: "minecraft:gold_ingot", 1: "minecraft:dirt", 2: "minecraft:stone", 3: "minecraft:sand"}),
    "batbox": ("GUI with a charge slot at [56,17]", 2, {0: RE_BATTERY, 1: RE_BATTERY}),
    "mfe": ("GUI with a charge slot at [56,17]", 2, {0: RE_BATTERY, 1: RE_BATTERY}),
    "mfsu": ("GUI with a charge slot at [56,17]", 2, {0: RE_BATTERY, 1: RE_BATTERY}),
    "generator": ("GUI with the fuel slot at [65,53]", 2, {0: RE_BATTERY, 1: "minecraft:coal"}),
    "geothermal_generator": ("GUI with a lava slot", 2, {0: RE_BATTERY, 1: item("lava_cell")}),
    "water_mill": ("GUI with the fuel slot at [80,53]", 2, {0: RE_BATTERY, 1: "minecraft:coal"}),
    "wind_mill": ("charge slot at [80,26]", 1, {0: RE_BATTERY}),
    "solar_panel": ("charge slot at [80,26]", 1, {0: RE_BATTERY}),
}


def screen(block, prefix, size, slots):
    """Puts each item in its slot, opens the block, and finds each one in the slot the contract gives it."""
    left_out = " (not shown: a customer's)" if block == "trade_o_mat" else ""
    return test("its screen shows its slots" + left_out, 2, attr(block, prefix), put(0, 0, 0, block),
                merge(0, 0, 0, Items=stacks(*[slots.get(i) for i in range(size)])), {"interact": [0, 0, 0]},
                [{"expect_slot": [300 + i, id, "==1"]} for i, id in slots.items()])


SCENARIOS = {block: [screen(block, prefix, size, slots)] for block, (prefix, size, slots) in SCREENS.items()}
