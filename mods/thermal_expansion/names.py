"""Every step-1 id of Thermal Expansion and its English name. Copper ore, block, ingot and nugget, and the iron and
gold ingots and nuggets, are Minecraft's own, so they have no id here.

BLOCKS and ITEMS map id -> name. A block's item has the block's id.
"""

BLOCKS = {
    "tin_ore": "Tin Ore", "silver_ore": "Silver Ore", "lead_ore": "Lead Ore", "nickel_ore": "Nickel Ore",
    "platinum_ore": "Platinum Ore", "mithril_ore": "Mithril Ore",
    "tin_block": "Block of Tin", "silver_block": "Block of Silver", "lead_block": "Block of Lead",
    "nickel_block": "Block of Nickel", "platinum_block": "Block of Platinum", "mithril_block": "Block of Mithril",
    "electrum_block": "Block of Electrum", "invar_block": "Block of Invar", "bronze_block": "Block of Bronze",
    "signalum_block": "Block of Signalum", "lumium_block": "Block of Lumium", "enderium_block": "Block of Enderium",
}

ITEMS = {
    "tin_ingot": "Tin Ingot", "silver_ingot": "Silver Ingot", "lead_ingot": "Lead Ingot",
    "nickel_ingot": "Nickel Ingot", "platinum_ingot": "Platinum Ingot", "mithril_ingot": "Mithril Ingot",
    "electrum_ingot": "Electrum Ingot", "invar_ingot": "Invar Ingot", "bronze_ingot": "Bronze Ingot",
    "signalum_ingot": "Signalum Ingot", "lumium_ingot": "Lumium Ingot", "enderium_ingot": "Enderium Ingot",
    "tin_nugget": "Tin Nugget", "silver_nugget": "Silver Nugget", "lead_nugget": "Lead Nugget",
    "nickel_nugget": "Nickel Nugget", "platinum_nugget": "Platinum Nugget", "mithril_nugget": "Mithril Nugget",
    "electrum_nugget": "Electrum Nugget", "invar_nugget": "Invar Nugget", "bronze_nugget": "Bronze Nugget",
    "signalum_nugget": "Signalum Nugget", "lumium_nugget": "Lumium Nugget", "enderium_nugget": "Enderium Nugget",
    "copper_gear": "Copper Gear", "tin_gear": "Tin Gear", "silver_gear": "Silver Gear", "lead_gear": "Lead Gear",
    "nickel_gear": "Nickel Gear", "platinum_gear": "Platinum Gear", "mithril_gear": "Mithril Gear",
    "electrum_gear": "Electrum Gear", "invar_gear": "Invar Gear", "bronze_gear": "Bronze Gear",
    "signalum_gear": "Signalum Gear", "lumium_gear": "Lumium Gear", "enderium_gear": "Enderium Gear",
    "iron_gear": "Iron Gear", "gold_gear": "Gold Gear",
    "copper_dust": "Copper Dust", "tin_dust": "Tin Dust", "silver_dust": "Silver Dust", "lead_dust": "Lead Dust",
    "nickel_dust": "Nickel Dust", "platinum_dust": "Platinum Dust", "mithril_dust": "Mithril Dust",
    "electrum_dust": "Electrum Dust", "invar_dust": "Invar Dust", "bronze_dust": "Bronze Dust",
    "signalum_dust": "Signalum Dust", "lumium_dust": "Lumium Dust", "enderium_dust": "Enderium Dust",
    "iron_dust": "Iron Dust", "gold_dust": "Gold Dust", "coal_dust": "Coal Dust", "charcoal_dust": "Charcoal Dust",
    "obsidian_dust": "Obsidian Dust", "sulfur_dust": "Sulfur Dust", "niter_dust": "Niter Dust",
    "pyrotheum_dust": "Pyrotheum Dust", "cryotheum_dust": "Cryotheum Dust", "aerotheum_dust": "Aerotheum Dust",
    "petrotheum_dust": "Petrotheum Dust", "mana_dust": "Mana Dust", "blizz_dust": "Blizz Dust",
    "blitz_dust": "Blitz Dust", "basalz_dust": "Basalz Dust",
    "blizz_rod": "Blizz Rod", "blitz_rod": "Blitz Rod", "basalz_rod": "Basalz Rod",
    "crystal_cinnabar": "Crystal Cinnabar",
}

# Machines (block/machine, one block with facing and active states; written by gen_blocks.py).
MACHINES = {
    "furnace": "Furnace", "pulverizer": "Pulverizer", "sawmill": "Sawmill", "smelter": "Smelter",
}

# Simple blocks (block/simple and block/glass; written by gen_blocks.py). Rockwool has one block per dye colour.
SIMPLE_BLOCKS = {
    "machine_frame": "Machine Frame", "machine_frame_hardened": "Hardened Machine Frame",
    "machine_frame_reinforced": "Reinforced Machine Frame", "machine_frame_resonant": "Resonant Machine Frame",
    "hardened_glass": "Hardened Glass", "hardened_glass_illuminated": "Illuminated Hardened Glass",
    "rockwool_white": "White Rockwool", "rockwool_orange": "Orange Rockwool", "rockwool_magenta": "Magenta Rockwool",
    "rockwool_light_blue": "Light Blue Rockwool", "rockwool_yellow": "Yellow Rockwool", "rockwool_lime": "Lime Rockwool",
    "rockwool_pink": "Pink Rockwool", "rockwool_gray": "Gray Rockwool", "rockwool_light_gray": "Light Gray Rockwool",
    "rockwool_cyan": "Cyan Rockwool", "rockwool_purple": "Purple Rockwool", "rockwool_blue": "Blue Rockwool",
    "rockwool_brown": "Brown Rockwool", "rockwool_green": "Green Rockwool", "rockwool_red": "Red Rockwool",
    "rockwool_black": "Black Rockwool",
}

# Machine items (block/machine parts; written by gen_blocks.py, not by gen_items.py's ITEMS).
MACHINE_ITEMS = {
    "power_coil_gold": "Gold Power Coil", "power_coil_silver": "Silver Power Coil",
    "power_coil_electrum": "Electrum Power Coil", "pneumatic_servo": "Pneumatic Servo", "lock": "Lock",
    "sawdust": "Sawdust", "compressed_sawdust": "Compressed Sawdust", "slag": "Slag", "rich_slag": "Rich Slag",
    "fertilizer": "Fertilizer", "rich_fertilizer": "Rich Fertilizer",
}

# Fluids (ThermalFoundation TFFluids; written by gen_fluids.py): id -> (English name, light level, has a bucket).
# Steam has a block but no bucket in the original. Density, viscosity, temperature, gaseous and rarity have no
# field in the fluid schema, so they are not written.
FLUIDS = {
    "redstone": ("Redstone", 7, True), "glowstone": ("Glowstone", 15, True), "ender": ("Ender", 3, True),
    "pyrotheum": ("Pyrotheum", 15, True), "cryotheum": ("Cryotheum", 0, True),
    "aerotheum": ("Aerotheum", 0, True), "petrotheum": ("Petrotheum", 0, True), "mana": ("Mana", 15, True),
    "steam": ("Steam", 0, False), "coal": ("Coal", 0, True),
}

# Power blocks (block/dynamo, block/cell, block/transport; written by gen_power.py).
DYNAMOS = {
    "dynamo_steam": "Steam Dynamo", "dynamo_magmatic": "Magmatic Dynamo", "dynamo_compression": "Compression Dynamo",
    "dynamo_reactant": "Reactant Dynamo", "dynamo_enervation": "Enervation Dynamo",
}
CELLS = {
    "cell_creative": "Creative Cell", "cell_basic": "Basic Cell", "cell_hardened": "Hardened Cell",
    "cell_reinforced": "Reinforced Cell", "cell_resonant": "Resonant Cell",
}
CONDUITS = {"conduit_energy": "Energy Conduit", "conduit_liquid": "Liquid Conduit"}

# Cell frames (BlockFrame.NAMES 4-9, sheet by BlockFrame.getFrameIcon; written by gen_power.py).
FRAMES = {
    "frame_cell_basic": "Basic Cell Frame", "frame_cell_hardened": "Hardened Cell Frame",
    "frame_cell_reinforced_empty": "Empty Reinforced Cell Frame", "frame_cell_reinforced_full": "Reinforced Cell Frame",
    "frame_cell_resonant_empty": "Empty Resonant Cell Frame", "frame_cell_resonant_full": "Resonant Cell Frame",
}

# Fluid and energy machines (block/machine, block/tesseract; written by gen_fluid_machines.py).
MORE_MACHINES = {
    "crucible": "Magma Crucible", "transposer": "Fluid Transposer", "precipitator": "Glacial Precipitator",
    "extruder": "Igneous Extruder", "charger": "Energetic Infuser", "tesseract": "Tesseract",
}

# Tesseract frames (block/tesseract, BlockFrame metas 10 and 11; written by gen_fluid_machines.py).
TESSERACT_FRAMES = {
    "frame_tesseract_empty": "Tesseract Frame (Empty)", "frame_tesseract_full": "Tesseract Frame (Full)",
}

# Portable tanks (block/tank, BlockTank metas 0-4; written by gen_tanks.py).
TANKS = {
    "tank_creative": "Creative Portable Tank", "tank_basic": "Portable Tank", "tank_hardened": "Hardened Portable Tank",
    "tank_reinforced": "Reinforced Portable Tank", "tank_resonant": "Resonant Portable Tank",
}
