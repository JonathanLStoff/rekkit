#!/usr/bin/env python3
"""Merge the attribute lists below into planning/mods/inrustrialcraft_2.features.json.

Keeps one entry per line. Fails when a block or item has no entry here, or when an
entry names an id the features file does not have. Levels: L2 used/placed/opened,
L3 a function over time or saved with the chunk, L4 works with another block.
"""
import json
import sys
from pathlib import Path

PATH = Path(__file__).resolve().parents[2] / "planning/mods/inrustrialcraft_2.features.json"

ATTRS = {
    # ---- blocks ----
    "tin_ore": ["L2: generates in veins of 6 at y 0 to 39 (sea level 63)"],
    "uranium_ore": ["L2: generates in veins of 3 at y 0 to 63 (sea level 63)"],
    "rubber_wood": [
        "L2: a treetap on a wet hole drops 1 to 3 sticky resin and dries the hole",
        "L3: a dry hole closes with chance 1/5 per tap and fills again at 1/200 per 100-tick check",
        "L4: breaking it marks rubber leaves within 4 blocks to decay",
    ],
    "rubber_leaves": [
        "L2: drops a rubber sapling 1 time in 35 when harvested",
        "L3: decays once a rubber wood block within 4 blocks breaks",
    ],
    "rubber_tree_sapling": [
        "L2: bone meal grows it into a rubber tree at once",
        "L3: grows on 1 in 30 random ticks with light 9 or more; drops itself without soil",
    ],
    "resin_sheet": [],
    "rubber_sheet": [
        "L2: a non-cube that bounces falling entities (no fall damage, speed x1.1)",
        "L3: needs a supporting side neighbour and breaks when that support goes",
    ],
    "iron_fence": [
        "L2: a pole fence; an iron pole with metal boots climbs while redstone-powered",
        "L3: each boosted tick uses one of its redstone meta and adds 0.075 climb speed",
    ],
    "reinforced_stone": [],
    "reinforced_glass": [],
    "reinforced_door": ["L2: opens and closes as a door with IC2's own top and bottom sprites"],
    "construction_foam": [
        "L2: placed by the CF sprayer; a non-cube",
        "L3: each random tick sets to a foam wall with chance light x 6 / 1000 (9% at light 15), else retries after 500 ticks",
    ],
    "construction_foam_wall": [
        "L2: a cube wall (BlockWall keeps Block's cube rules); a paint colour item sets its colour 0 to 15",
        "L3: breaks without a drop (BlockWall.java:30-32 quantityDropped is 0, createStackedBlock null)",
    ],
    "scaffold": [
        "L2: wood scaffold, strength 2 standard and 5 reinforced (2 sticks); strength is one less than the best neighbour and it is removed at -1; walkable with fall capped at -0.15 per tick",
        "L3: re-checked 1 tick after a neighbour changes; a reinforced one that loses its pillar drops 2 sticks",
    ],
    "iron_scaffold": [
        "L2: iron scaffold, strength 5 standard and 12 reinforced (1 iron fence); strength is one less than the best neighbour",
        "L3: re-checked 1 tick after a neighbour changes; a reinforced one that loses its pillar drops its fence",
    ],
    "tin_block": [],
    "bronze_block": [],
    "uranium_block": [],
    "insulated_copper_cable": [
        "L2: loss 0.2 EU per block (the fraction is never taken from the packet), 6/16 thick, melts at 33 EU or more per path",
        "L3: shocks entities touching it when more than 32 EU passes (1 hit per started 64 EU above 32)",
        "L4: joins neighbouring cables unless both are painted in different colours",
    ],
    "uninsulated_copper_cable": [
        "L2: loss 0.3 EU per block, 4/16 thick, melts at 33 EU or more per path; cannot be painted",
        "L3: shocks entities touching it when more than 8 EU passes",
        "L4: joins neighbouring cables unless both are painted in different colours",
    ],
    "gold_cable": [
        "L2: loss 0.5 EU per block, 3/16 thick, melts at 129 EU or more per path; cannot be painted",
        "L3: shocks entities touching it when more than 8 EU passes",
        "L4: joins neighbouring cables unless both are painted in different colours",
    ],
    "insulated_gold_cable": [
        "L2: loss 0.45 EU per block, 5/16 thick, melts at 129 EU or more per path",
        "L3: shocks entities touching it when more than 32 EU passes",
        "L4: joins neighbouring cables unless both are painted in different colours",
    ],
    "double_insulated_gold_cable": [
        "L2: loss 0.4 EU per block, 6/16 thick, melts at 129 EU or more per path",
        "L3: shocks entities touching it when more than 128 EU passes",
        "L4: joins neighbouring cables unless both are painted in different colours",
    ],
    "hv_cable": [
        "L2: loss 1.0 EU per block, 6/16 thick, melts at 2049 EU or more per path; cannot be painted",
        "L3: shocks entities touching it on any packet over 0 EU",
        "L4: joins neighbouring cables unless both are painted in different colours",
    ],
    "insulated_hv_cable": [
        "L2: loss 0.95 EU per block, 8/16 thick, melts at 2049 EU or more per path",
        "L3: shocks entities touching it when more than 128 EU passes",
        "L4: joins neighbouring cables unless both are painted in different colours",
    ],
    "double_insulated_hv_cable": [
        "L2: loss 0.9 EU per block, 10/16 thick, melts at 2049 EU or more per path",
        "L3: shocks entities touching it when more than 512 EU passes",
        "L4: joins neighbouring cables unless both are painted in different colours",
    ],
    "quadruple_insulated_hv_cable": [
        "L2: loss 0.8 EU per block, 12/16 thick, melts at 2049 EU or more per path",
        "L3: never shocks (insulation absorbs 9001 EU)",
        "L4: joins neighbouring cables unless both are painted in different colours",
    ],
    "glass_fibre_cable": [
        "L2: loss 0.025 EU per block, 4/16 thick, melts at 513 EU or more per path",
        "L3: never shocks (insulation absorbs 9001 EU)",
    ],
    "ultra_low_current_cable": [
        "L2: loss 0.025 EU per block, 5/16 thick, melts at 6 EU or more per path; cannot be painted",
        "L3: shocks entities touching it when more than 3 EU passes",
    ],
    "eu_detector_cable": [
        "L2: loss 0.5 EU per block, 8/16 thick, melts at 2049 EU or more per path; cannot be painted",
        "L3: every 20 ticks reads the EU that has passed through it; active while that total rises",
    ],
    "eu_splitter_cable": [
        "L2: loss 0.5 EU per block, 8/16 thick, melts at 2049 EU or more per path; cannot be painted",
        "L3: in the energy net only while it is not redstone-powered, rechecked every 20 ticks",
    ],
    "generator": [
        "L2: GUI with the fuel slot at [65,53] and the charge slot at [65,17]; wrench drop rate 0.9",
        "L3: stores 4000 EU and makes 10 EU per tick while it burns fuel (coal, 400 ticks, = 4000 EU); fuel and storage saved with the chunk",
        "L4: pushes up to 10 EU per tick into the net",
    ],
    "geothermal_generator": [
        "L2: GUI with a lava slot at [65,53] and the charge slot at [65,17]; wrench drop rate 0.9",
        "L3: makes 20 EU per tick; a lava bucket or cell adds 1000 fuel (1000 ticks = 20000 EU); holds up to 24000 lava fuel",
    ],
    "water_mill": [
        "L2: GUI with the fuel slot at [80,53] and the charge slot at [80,17]; no storage bar",
        "L3: a water bucket gives 500 ticks at 1 EU per tick, a water cell 500 ticks at 2 EU per tick",
        "L4: with no fuel it makes count/100 EU per tick from the water blocks around it (up to 26)",
    ],
    "solar_panel": [
        "L2: GUI shows a sun icon while the sky is visible; charge slot at [80,26]",
        "L3: makes 1 EU per tick while the block above sees the sky (checked every 128 ticks); no fuel",
    ],
    "wind_mill": [
        "L2: GUI with a power gauge and an overheat gauge; charge slot at [80,26]",
        "L3: power = wind strength (10 to 19 at start, a slow random walk) x (y - 64 - obscured blocks) / 750, every 128 ticks; x1.5 or x1.2 in bad weather",
        "L3: above 5 power, a roll of nextInt(5000) at or below power - 5 breaks it into a Generator and drops 0 to 4 sticks",
    ],
    "nuclear_reactor": [
        "L2: GUI grid of 6 rows and 3 to 9 columns (3 plus adjacent reactor chambers)",
        "L3: each 20-tick cycle, uranium pulses set the output; output sends 5 EU per tick until the next cycle",
        "L3: heat effects start at 40% of max heat (4000 of 10000); explosion at 100%; plating raises the max",
        "L4: reactor chambers add columns and pass up to 1200 EU per tick",
    ],
    "batbox": [
        "L2: GUI with a charge slot at [56,17] and a dischargeable slot at [56,53]; wrench sets the output side",
        "L3: stores 40000 EU and outputs 32 EU per tick from its facing side; explodes on any injection over 32 EU",
        "L4: redstone modes 0 to 5 (always, when full, partly full, empty, or held by redstone); accepts from five sides",
    ],
    "mfe": [
        "L2: GUI with a charge slot at [56,17] and a dischargeable slot at [56,53]; wrench sets the output side",
        "L3: stores 600000 EU and outputs 128 EU per tick; explodes on any injection over 128 EU",
        "L4: an electrolyzer beside it runs at 8 EU per tick (tier 2)",
    ],
    "mfsu": [
        "L2: GUI with a charge slot at [56,17] and a dischargeable slot at [56,53]; wrench sets the output side",
        "L3: stores 10000000 EU and outputs 512 EU per tick; explodes on any injection over 512 EU",
        "L4: an electrolyzer beside it runs at 32 EU per tick (tier 3)",
    ],
    "lv_transformer": [
        "L2: wrench sets its facing side; redstone flips it between stepping down and stepping up",
        "L3: buffer 256 EU; unpowered it sends up to 4 packets of 32 EU per tick and takes 128; powered it sends 128 per tick and takes 32",
        "L3: explodes on an injection over its safe input (128 unpowered, 32 powered)",
    ],
    "mv_transformer": [
        "L2: wrench sets its facing side; redstone flips it between stepping down and stepping up",
        "L3: buffer 1024 EU; unpowered it sends up to 4 packets of 128 EU per tick and takes 512; powered it sends 512 per tick and takes 128",
        "L3: explodes on an injection over its safe input (512 unpowered, 128 powered)",
    ],
    "hv_transformer": [
        "L2: wrench sets its facing side; redstone flips it between stepping down and stepping up",
        "L3: buffer 4096 EU; unpowered it sends up to 4 packets of 512 EU per tick with no input limit; powered it sends 2048 per tick and takes 512",
        "L3: explodes on an injection over 512 EU while powered",
    ],
    "machine_block": [],
    "iron_furnace": [
        "L2: GUI with input [56,17], fuel [56,53] and output [116,35]; takes vanilla fuel and uses no EU",
        "L3: 160 ticks per smelt, only while there is smeltable work and room for the output; fuel and progress saved",
        "L4: from above it takes input, from below fuel, from the sides output",
    ],
    "electric_furnace": [
        "L2: GUI with input [56,17], charge [56,53], output [116,35] and four upgrade slots at x 152",
        "L3: 3 EU per tick for 130 ticks (390 EU per smelt); buffer 421; explodes on an injection over 32 EU",
        "L4: upgrades: overclocker x1.6 EU and x0.7 time (max 32), transformer x4 input (max 10), storage +10000 EU",
    ],
    "macerator": [
        "L2: GUI with input [56,17], charge [56,53], output [116,35] and four upgrade slots at x 152; wrench drop rate 0.85",
        "L3: 2 EU per tick for 400 ticks (800 EU per op); buffer 831; explodes on an injection over 32 EU",
        "L4: upgrades: 1 overclocker 3 EU per tick over 280 ticks, 2 overclockers 5 EU per tick over 196; 1 transformer input 128 tier 2",
    ],
    "extractor": [
        "L2: GUI with input [56,17], charge [56,53] and output [116,35]; wrench drop rate 0.85",
        "L3: 2 EU per tick for 400 ticks (800 EU per op); buffer 831; explodes on an injection over 32 EU",
        "L4: upgrades: overclocker x1.6 EU and x0.7 time (max 32), transformer x4 input (max 10)",
    ],
    "compressor": [
        "L2: GUI with input [56,17], charge [56,53] and output [116,35]; wrench drop rate 0.85",
        "L3: 2 EU per tick for 400 ticks (800 EU per op); buffer 831; explodes on an injection over 32 EU",
        "L4: with a ready pump beside it (200 charge ticks) it empties the pump's water and makes one snow item per cycle",
    ],
    "canning_machine": [
        "L2: GUI with input [69,17], charge [30,45], output [119,35] and the mode item at [69,53]; 1 EU per tick",
        "L3: the mode item picks the job: tin can (50 ticks per food point), empty fuel can or jetpack (600 ticks), CF pack (50 ticks per pellet); buffer 631",
    ],
    "miner": [
        "L2: GUI with the drill slot [45,22], pipe slot [81,22], scanner [117,22] and charge [81,59]; needs a mining pipe and a drill",
        "L3: mines one block per 200 ticks at 1 EU per tick (diamond drill: 50 ticks at 15 EU per tick); electric drill 50 EU and diamond drill 80 EU per block",
        "L4: lays a mining pipe down each column (10 EU) and withdraws pipe every 20 ticks",
    ],
    "pump": [
        "L2: GUI with a cell slot at [62,17] and charge slot at [62,53]; buffer 200 EU, max input 32",
        "L3: 1 EU makes 1 charge tick; at 200 charge it fills a bucket or cell, or removes the water or lava below",
        "L4: the compressor beside it turns its water into snow",
    ],
    "magnetizer": [
        "L2: buffer 100 EU, max input 32 (over 32 explodes it); raises iron fences in its column up to 20 blocks each way to meta 15",
        "L3: each raise costs EU; the tick retries after 10 ticks when nothing changed",
    ],
    "electrolyzer": [
        "L2: GUI with a water cell slot at [53,35] and an electrolyzed cell slot at [112,35]",
        "L3: every 16 ticks it finds an electric block below, above or beside; drains it at 70% charge or above, powers it at 30% or below",
        "L3: 20000 EU makes an electrolyzed cell from a water cell; 12000 + 2000 x tier EU makes a water cell back",
        "L4: rate 2 EU per tick for an MFE of tier 1 or tier 4+, 8 for tier 2, 32 for tier 3",
    ],
    "recycler": [
        "L2: GUI with input [56,17] and scrap output [116,35]; wrench drop rate 0.85",
        "L3: 1 EU per tick for 45 ticks (45 EU per item); buffer 76; 1 in 8 items gives a scrap; blacklisted items give nothing",
    ],
    "advanced_machine_block": [],
    "induction_furnace": [
        "L2: GUI with inputs [47,17] and [63,17], charge [56,53], outputs [113,35] and [131,35]",
        "L3: heats at 1 EU per tick to heat 10000; a recipe adds 15 EU per tick and 4000 progress at floor(heat/30) per tick; cools 4 heat per tick when idle",
        "L3: explodes on an injection over 128 EU",
        "L4: redstone power keeps the heater running with no work",
    ],
    "mass_fabricator": [
        "L2: GUI with the amplifier slot at [114,54] and the UU-matter output at [114,18]",
        "L3: 1000000 EU per UU-matter, at most one per tick; buffer 1100000; explodes with power 15 on an injection over 512 EU",
        "L3: while scrap lasts each EU in is worth 6 EU (one scrap per EU, scrap up to about 1000)",
        "L4: redstone power stops it taking energy",
    ],
    "terraformer": [
        "L2: no GUI; right-click inserts a blueprint, the wrench ejects it",
        "L3: each attempt spends the blueprint's EU (2000 to 8000); a failure costs a tenth; range 25 to 60 blocks; idle for 30 ticks it goes inactive",
    ],
    "teleporter": [
        "L2: linked by a frequency transmitter; when redstone-powered it teleports the nearest entity without a rider in x-1..x+2, y..y+3, z-1..z+2",
        "L3: drops its link when the target teleporter is gone from the target chunk",
        "L4: its cost is drawn from adjacent energy storage",
    ],
    "tesla_coil": [
        "L2: buffer 10000 EU; takes up to 128 EU per injection",
        "L3: while redstone-powered it drains 1 EU per tick and shocks every 32 ticks for energy / 400 damage (needs 400 EU)",
        "L3: a shock that hits empties it",
    ],
    "crop_matron": [
        "L2: GUI with fertilizer slots at [62,20], [62,38], [62,56], hydrating cells at x 98 and weed-ex at x 134; buffer 1000 EU, max input 32",
        "L3: scans a 9 x 3 x 9 box one crop per 1 EU step; fertilizer (+90 nutrients), hydration to 180 and weed-ex cost 10 EU each",
        "L4: UP inserts hydrating cells, DOWN weed-ex, other sides fertilizer",
    ],
    "personal_safe": [
        "L2: a private chest; only its owner opens it and the wrench refuses to take it while it holds items",
        "L4: a Trade-O-Mat beside it trades with its contents when both have the same owner",
    ],
    "trade_o_mat": [
        "L2: the owner's GUI has the wanted stock at [24,17], the offer at [24,53], input [80,17] and output [80,53], and a customer's shows them at [50,19], [50,38], [143,17] and [143,53]",
        "L3: trades with adjacent inventories of the same owner with 18+ slots; a trade takes the offer and puts the wanted items in",
    ],
    "energy_o_mat": [
        "L2: the wrench takes it only with owner access",
    ],
    "luminator": [
        "L4: a cable feeds it only when it accepts power (canCableConnectFrom)",
    ],
    "crop": [
        "L2: right-click plants a seed or fertilizer, left-click picks, right-click with a cropnalyzer shows its scan",
        "L3: grows by 3 to 9 plus its growth stat per tick, scaled by humidity, nutrients, air and tier; water and nutrients each drop 1 per crop tick (256 game ticks)",
        "L3: humidity, nutrients and air refresh every 1024 ticks; a weed spreads when nextInt(50) minus growth is 2 or less",
        "L4: crosses with a neighbour crop by ratio (same card 500, +5 per shared attribute)",
    ],
    "barrel": [
        "L2: right-click with a water bucket or cell (max 32), wheat or hops (max 64) or sugar; a treetap taps it",
        "L3: rum ages for 1200 x amount x 0.95^(amount-1) ticks; breaking it drops the barrel with its contents as meta",
    ],
    "industrial_tnt": [
        "L2: lit by flint and steel or redstone; the entity fuse is 60 ticks, power 5.5",
        "L3: entity drop rate 0.9 and entity damage 0.3",
    ],
    "nuke": [
        "L2: creative list only unless crafting nukes is enabled; fuse 300 ticks, power 35",
        "L3: players within 100 blocks without full hazmat get hunger (120 x (100-d) ticks); within 30 they get radiation (80 x (30-d) ticks)",
        "L4: a wrench in hand defuses it (1 damage) with no explosion",
    ],
    "placed_dynamite": [
        "L2: placed on a block face by plain dynamite; lit by redstone",
        "L3: when its support goes it turns into a dynamite entity with fuse 5",
    ],
    "remote_dynamite": [
        "L2: a stick linked to a Dynamite-O-Mote; right-click again with the same remote to unlink",
        "L3: the remote keeps the stick's coordinates; launching detonates each linked stick",
    ],
    "mining_pipe": [
        "L2: placed by a miner as it digs; the miner takes it back as it withdraws",
        "L3: each pipe placed at the column head costs the miner 10 EU and one pipe from slot 2",
    ],
    "mining_pipe_tip": [
        "L2: the tip the miner keeps at the bottom of its column while it mines",
    ],
    "reactor_chamber": [
        "L2: next to a nuclear reactor it shows the reactor's grid and slots; the grid is 3 plus adjacent chambers (max 9)",
        "L4: passes up to 1200 EU per tick (240 x 5) to the net with no multiplier",
    ],
    "foamed_cable": [
        "L2: a cable sealed in construction foam; soft foam can only be repainted in its foam colour",
        "L3: soft foam hardens on a 1/500 tick roll that also needs light x 6 >= random 1000",
    ],
    # ---- items ----
    "coal_dust": [],
    "iron_dust": [],
    "gold_dust": [],
    "copper_dust": [],
    "tin_dust": [],
    "bronze_dust": [],
    "small_pile_of_iron_dust": [],
    "refined_iron": [],
    "tin_ingot": [],
    "bronze_ingot": [],
    "mixed_metal_ingot": [],
    "refined_uranium": [],
    "uranium_drop": [],
    "clay_dust": [],
    "silver_dust": [],
    "hydrated_coal_dust": [],
    "sticky_resin": ["L2: a treetap on a wet rubber wood hole drops 1 to 3"],
    "rubber": [],
    "empty_cell": [],
    "lava_cell": ["L4: geothermal generator: 1000 fuel (1000 ticks, 20000 EU)"],
    "h_coal_cell": [],
    "coalfuel_cell": [],
    "bio_cell": [],
    "biofuel_cell": [],
    "water_cell": [
        "L4: water mill fuel: 500 ticks at 2 EU per tick",
        "L4: an electrolyzer turns one into an electrolyzed cell for 20000 EU",
    ],
    "electrolyzed_water_cell": ["L4: an electrolyzer turns one back into a water cell for 12000 + 2000 x MFE tier EU"],
    "compressed_air_cell": ["L4: the scuba helmet uses one at breath 100 or less, adding 150 breath"],
    "re_enriched_uranium_cell": ["L4: a depleted isotope cell that takes a pulse turns into one; the reactor keeps it"],
    "near_depleted_uranium_cell": ["L3: a uranium cell at damage 9999 becomes one with chance 1/3; stack size is the cell count"],
    "hydration_cell": ["L2: right-click a crop to add water up to 200 (the cropmatron fills to 180); 10000 damage"],
    "empty_fuel_can": ["L4: canning machine mode 2 fills it, storing the fuel value as its NBT value"],
    "filled_fuel_can": ["L3: its NBT value is the fuel total; an iron furnace burns value x 2 ticks"],
    "re_battery": ["L2: holds 10000 EU at tier 1, moves 100 EU per tick"],
    "single_use_battery": ["L2: right-click charges the electric items in the hotbar (1000 EU in all) and it is used up"],
    "energy_crystal": ["L2: holds 100000 EU at tier 2, moves 250 EU per tick"],
    "lapotron_crystal": ["L2: holds 1000000 EU at tier 3, moves 600 EU per tick"],
    "uranium_cell": [
        "L2: one-cell fuel: 1 pulse per cycle (5 EU per tick until the next cycle), 4 heat when alone; explosion +2",
        "L3: 10000 damage, one per cycle; at 9999 it becomes a near-depleted cell with chance 1/3",
    ],
    "dual_uranium_cell": [
        "L2: two-cell fuel: 4 pulses per cycle (2 per cell); explosion +4",
        "L3: 10000 damage, one per cycle it runs",
    ],
    "quad_uranium_cell": [
        "L2: four-cell fuel: 12 pulses per cycle (3 per cell); explosion +8",
        "L3: 10000 damage, one per cycle it runs",
    ],
    "10k_coolant_cell": ["L2: stores 10000 reactor heat; overflow melts it with no drop"],
    "30k_coolant_cell": ["L2: stores 30000 reactor heat; overflow melts it with no drop"],
    "60k_coolant_cell": ["L2: stores 60000 reactor heat; overflow melts it with no drop"],
    "reactor_plating": ["L2: raises the heat ceiling by 1000; multiplies heat effects and explosion power by 0.95"],
    "heat_capacity_reactor_plating": ["L2: raises the heat ceiling by 2000; multiplies heat effects and explosion power by 0.99"],
    "containment_reactor_plating": ["L2: raises the heat ceiling by 500; multiplies heat effects and explosion power by 0.9"],
    "heat_exchanger": ["L2: stores 2500 heat; each cycle levels heat with neighbour storage (up to 12 each) and the reactor (up to 4)"],
    "reactor_heat_exchanger": ["L2: stores 5000 heat; each cycle moves up to 72 heat with the reactor"],
    "component_heat_exchanger": ["L2: stores 5000 heat; each cycle moves up to 36 heat with each neighbour storage cell"],
    "advanced_heat_exchanger": ["L2: stores 10000 heat; each cycle moves up to 24 with neighbours and 8 with the reactor"],
    "heat_vent": ["L2: stores 1000 heat; vents 6 of its own heat each cycle"],
    "reactor_heat_vent": ["L2: vents 5 of its own heat and 5 of the reactor's each cycle"],
    "overclocked_heat_vent": ["L2: vents 20 of its own heat and 36 of the reactor's each cycle"],
    "component_heat_vent": ["L2: removes 4 heat per cycle from each neighbour that stores heat"],
    "advanced_heat_vent": ["L2: vents 12 of its own heat each cycle; stores 1000"],
    "depleted_isotope_cell": ["L2: each pulse sets damage to damage - 1 - reactor heat / 3000; at 0 or less it becomes a re-enriched cell"],
    "heating_cell": [
        "L2: each cycle sends 1 heat per item to neighbour storage cells while the reactor is under 1000 per item",
        "L3: adds count / 10 to the explosion power",
    ],
    "neutron_reflector": [
        "L2: reflects a pulse (output +1) and wears by 1 each time; breaks at 10000",
        "L3: lowers explosion power by 1",
    ],
    "thick_neutron_reflector": [
        "L2: reflects a pulse (output +1) and wears by 1 each time; breaks at 40000",
        "L3: lowers explosion power by 1",
    ],
    "rsh_condensator": ["L2: takes heat from a part beside it until its 20000 limit is full"],
    "lzh_condensator": ["L2: takes heat from a part beside it until its 100000 limit is full"],
    "tfbp_empty": [],
    "tfbp_cultivation": ["L2: insert into a terraformer: grows plants; 4000 EU per attempt, range 40"],
    "tfbp_irrigation": ["L2: insert into a terraformer: spreads grass and leaves; 3000 EU per attempt, range 60"],
    "tfbp_chilling": ["L2: insert into a terraformer: turns surrounded ground to snow; 2000 EU per attempt, range 50"],
    "tfbp_desertification": ["L2: insert into a terraformer: removes plants and makes desert; 2500 EU per attempt, range 40"],
    "tfbp_flatification": ["L2: insert into a terraformer: removes listed blocks; 4000 EU per attempt, range 40"],
    "tfbp_mushroom": ["L2: insert into a terraformer: grows mushrooms; 8000 EU per attempt, range 25"],
    "mining_drill": [
        "L2: mines its block set at speed 8 and costs 50 EU per block broken",
        "L2: holds 10000 EU at tier 1; charges at 100 EU per tick",
    ],
    "diamond_drill": [
        "L2: mines its block set at speed 16 and costs 80 EU per block broken",
        "L2: holds 10000 EU at tier 1; charges at 100 EU per tick",
    ],
    "chainsaw": [
        "L2: speed 12 on leaves and shearable blocks; 100 EU per block broken",
        "L2: a hit does 9 damage for 100 EU; shearing an entity or block costs 100 EU",
        "L2: holds 10000 EU at tier 1; charges at 100 EU per tick",
    ],
    "electric_hoe": [
        "L2: speed 16 on its dirt, grass and plant set; 50 EU per break started",
        "L2: holds 10000 EU at tier 1; charges at 100 EU per tick",
    ],
    "electric_treetap": [
        "L2: 50 EU per click on rubber wood, spent even when no hole matches",
        "L2: holds 10000 EU at tier 1; charges at 100 EU per tick",
    ],
    "mining_laser": [
        "L2: seven modes: mining 1250 EU, low-focus 100, long-range 5000, horizontal 3000, super-heat 2500, scatter 10000, explosive 5000",
        "L3: beam power mining 5, low-focus 5 (range 4), long-range 20, super-heat 8, scatter 12 (25 beams), explosive 12 with a blast of 5",
        "L2: holds 200000 EU at tier 2; charges at 120 EU per tick",
    ],
    "electric_wrench": [
        "L2: a turn costs 50 EU, a removal 500 EU, a lossless removal 10000 EU; holds 12000 EU at tier 1, 250 per tick",
        "L2: right-click air toggles lossless mode, stored in NBT",
    ],
    "od_scanner": [
        "L2: 50 EU; scans 5 x 5 columns down to y 1 and reports ore density (0 to 1000)",
        "L2: holds 10000 EU at tier 1; 50 per tick",
    ],
    "ov_scanner": [
        "L2: 250 EU; scans 9 x 9 columns down to y 1 and reports ore value",
        "L2: holds 10000 EU at tier 2; 50 per tick",
    ],
    "nano_saber": [
        "L2: right-click toggles it on for at least 16 EU; on mines at speed 4 and hits for 20 (off: speed 1, hits for 4)",
        "L2: holds 40000 EU at tier 2; 128 per tick; 80 EU per block broken",
        "L3: in the hotbar it drains 512 EU every 16 ticks; elsewhere 128 EU every 64 ticks",
        "L4: a hit drains 4800 EU from each NanoSuit piece the target wears (QuantumSuit 30000)",
    ],
    "eu_reader": [
        "L2: right-click one block twice; reports EU in, out and gain per tick over the interval",
        "L2: no charge and no durability",
    ],
    "wrench": [
        "L2: right-click turns a machine (1 damage); removal costs 10 damage and rolls the block's drop chance; lossless removal costs 200 damage",
        "L3: drop chance: generators 0.9, reactor 0.8, macerator, extractor, compressor, canner and recycler 0.85, mass fabricator 0.7, cables 0.0",
    ],
    "insulation_cutter": [
        "L2: right-click a cable with rubber to add insulation (1 rubber, 1 damage); removal costs 3 damage and drops 1 rubber",
        "L2: 512 damage; a stack loses one cutter per 513th damage",
    ],
    "painter": [],
    "black_painter": [
        "L2: paints a paintable block or a sheep black (colour 0); 32 uses",
        "L3: with auto refill on (mode key in air) the last use takes one black dye from the inventory",
    ],
    "red_painter": [
        "L2: paints a paintable block or a sheep red (colour 1); 32 uses",
        "L3: with auto refill on (mode key in air) the last use takes one red dye from the inventory",
    ],
    "green_painter": [
        "L2: paints a paintable block or a sheep green (colour 2); 32 uses",
        "L3: with auto refill on (mode key in air) the last use takes one green dye from the inventory",
    ],
    "brown_painter": [
        "L2: paints a paintable block or a sheep brown (colour 3); 32 uses",
        "L3: with auto refill on (mode key in air) the last use takes one brown dye from the inventory",
    ],
    "blue_painter": [
        "L2: paints a paintable block or a sheep blue (colour 4); 32 uses",
        "L3: with auto refill on (mode key in air) the last use takes one blue dye from the inventory",
    ],
    "purple_painter": [
        "L2: paints a paintable block or a sheep purple (colour 5); 32 uses",
        "L3: with auto refill on (mode key in air) the last use takes one purple dye from the inventory",
    ],
    "cyan_painter": [
        "L2: paints a paintable block or a sheep cyan (colour 6); 32 uses",
        "L3: with auto refill on (mode key in air) the last use takes one cyan dye from the inventory",
    ],
    "light_gray_painter": [
        "L2: paints a paintable block or a sheep light gray (colour 7); 32 uses",
        "L3: with auto refill on (mode key in air) the last use takes one light gray dye from the inventory",
    ],
    "gray_painter": [
        "L2: paints a paintable block or a sheep gray (colour 8); 32 uses",
        "L3: with auto refill on (mode key in air) the last use takes one gray dye from the inventory",
    ],
    "pink_painter": [
        "L2: paints a paintable block or a sheep pink (colour 9); 32 uses",
        "L3: with auto refill on (mode key in air) the last use takes one pink dye from the inventory",
    ],
    "lime_painter": [
        "L2: paints a paintable block or a sheep lime (colour 10); 32 uses",
        "L3: with auto refill on (mode key in air) the last use takes one lime dye from the inventory",
    ],
    "yellow_painter": [
        "L2: paints a paintable block or a sheep yellow (colour 11); 32 uses",
        "L3: with auto refill on (mode key in air) the last use takes one yellow dye from the inventory",
    ],
    "light_blue_painter": [
        "L2: paints a paintable block or a sheep light blue (colour 12); 32 uses",
        "L3: with auto refill on (mode key in air) the last use takes one light blue dye from the inventory",
    ],
    "magenta_painter": [
        "L2: paints a paintable block or a sheep magenta (colour 13); 32 uses",
        "L3: with auto refill on (mode key in air) the last use takes one magenta dye from the inventory",
    ],
    "orange_painter": [
        "L2: paints a paintable block or a sheep orange (colour 14); 32 uses",
        "L3: with auto refill on (mode key in air) the last use takes one orange dye from the inventory",
    ],
    "white_painter": [
        "L2: paints a paintable block or a sheep white (colour 15); 32 uses",
        "L3: with auto refill on (mode key in air) the last use takes one white dye from the inventory",
    ],
    "cf_sprayer": [
        "L2: right-click a block sprays 13 mass of foam: one CF pellet from the backpack, or 100 damage with none; refuses above 1501 damage without a pellet",
        "L2: clicking a scaffold sprays foam in the directions the player faces",
    ],
    "toolbox": ["L2: right-click packs the inventory in; right-click again unpacks it; it cannot go in another toolbox"],
    "treetap": [
        "L2: 16 uses; each click on rubber wood spends one, even with no hole to tap",
        "L2: a wet hole gives 1 to 3 resin and dries; a dry hole closes with chance 1/5 per tap",
    ],
    "cropnalyzer": [
        "L2: right-click a crop with it to show its name; scanning a seed costs 90 EU (level 1), 900 (level 2) or 9000 (level 3)",
        "L2: a level 4 seed is moved out with no charge",
    ],
    "fertilizer": ["L2: right-click a crop: nutrients +100 (refused at 100 or more); the cropmatron adds 90"],
    "weed_ex": [
        "L2: right-click a crop: +50 Weed-EX storage (refused at 150; by hand also at 100); a 1 in 3 roll (1 in 5 by hand) weakens a weed with 75 or more",
        "L2: 64 uses; one damage per use",
    ],
    "dynamite_o_mote": [
        "L2: right-click a dynamite stick to link it (damage counts the links); right-click it again to unlink",
        "L2: right-click air detonates every linked stick and clears the list",
    ],
    "frequency_transmitter": ["L2: right-click two teleporters to link them; a link does not wear it"],
    "dynamite": ["L2: stacks 16; right-click a block face to place a stick, or throw it for a 1.0-power blast with fuse 100 ticks"],
    "sticky_dynamite": [
        "L2: stacks 16; sticks to any face it hits; thrown, it runs its fuse down 3 faster while stuck",
        "L2: a 1.0-power blast",
    ],
    "bronze_pickaxe": ["L2: bronze material: 350 durability, harvest level 2 (iron)"],
    "bronze_axe": ["L2: bronze material: 350 durability, harvest level 2 (iron)"],
    "bronze_sword": ["L2: bronze material: 350 durability, attack bonus 2"],
    "bronze_shovel": ["L2: bronze material: 350 durability, harvest level 2 (iron)"],
    "bronze_hoe": ["L2: bronze material: 350 durability, harvest level 2 (iron)"],
    "bronze_helmet": ["L2: 165 durability; 3 armour points"],
    "bronze_chestplate": ["L2: 240 durability; 8 armour points"],
    "bronze_leggings": ["L2: 225 durability; 6 armour points"],
    "bronze_boots": ["L2: 195 durability; 3 armour points"],
    "composite_vest": ["L2: chest armour, 800 durability"],
    "nanosuit_helmet": ["L2: absorbs 13.5% of hits and spends 800 EU per damage point; holds 100000 EU at tier 2, 160 per tick"],
    "nanosuit_bodyarmor": ["L2: absorbs 36% of hits and spends 800 EU per damage point; holds 100000 EU at tier 2, 160 per tick"],
    "nanosuit_leggings": ["L2: absorbs 27% of hits and spends 800 EU per damage point; holds 100000 EU at tier 2, 160 per tick"],
    "nanosuit_boots": [
        "L2: absorbs 13.5% of hits and spends 800 EU per damage point; holds 100000 EU at tier 2, 160 per tick",
        "L2: a fall under 8 damage is cancelled for 800 EU per point",
    ],
    "quantumsuit_helmet": [
        "L2: absorbs 15% of hits and spends 900 EU per damage point; holds 1000000 EU at tier 3, 1000 per tick",
        "L3: 1000 EU adds 200 breath when breath is under 100; eats a tin can for 1000 EU when food is low",
    ],
    "quantumsuit_bodyarmor": ["L2: absorbs 44% of hits and spends 900 EU per damage point; holds 1000000 EU at tier 3, 1000 per tick"],
    "quantumsuit_leggings": [
        "L2: 100 EU per tick while sprinting on the ground (1000 EU per 10 ticks); pushes forward 0.22 per tick",
        "L2: holds 1000000 EU at tier 3, 1000 per tick",
    ],
    "quantumsuit_boots": [
        "L2: 1000 EU refills the jump boost on landing; a jump boost multiplies sideways speed by 3.5 on the first tick",
        "L2: falls cost 900 EU per damage point (fall distance - 3)",
    ],
    "electric_jetpack": [
        "L2: holds 30000 EU at tier 1, 60 per tick; 7 EU per tick flying, 4 hovering",
        "L2: thrust 0.7; flight ceiling 200 blocks",
    ],
    "batpack": ["L2: holds 60000 EU at tier 1; gives EU out at 100 per tick; no armour protection"],
    "lappack": ["L2: holds 300000 EU at tier 2; gives EU out at 250 per tick; no armour protection"],
    "nightvision_goggles": [
        "L2: holds 20000 EU at tier 1, 200 per tick; costs 1 EU per tick while on",
        "L3: in sky light over 12 it applies one effect for 100 + (light - 13) x 50 ticks; under a roof the other for 250 ticks",
    ],
    "jetpack": [
        "L2: holds 18000 units of combustion fuel (its damage bar); 9 units per tick flying, 6 hovering",
        "L2: jump with the mode key toggles hover mode",
    ],
    "cf_backpack": ["L2: holds 259 CF pellets (its damage counts them); each spray uses one"],
    "solar_helmet": ["L2: charges the chest-slot electric item 1 EU per tick while the sky above is visible"],
    "static_boots": ["L2: charges the chest-slot electric item 1 to 3 EU per 5 blocks walked"],
    "scuba_helmet": [
        "L2: 64 durability; with the full set it absorbs electric and radiation damage; at breath 100 or less it uses an air cell (+150)",
        "L3: in lava it applies a 20-tick effect",
    ],
    "hazmat_suit": ["L2: 64 durability; with the full set it absorbs electric and radiation damage; without it a hit costs double durability"],
    "hazmat_suit_leggings": ["L2: 64 durability; one of the four full hazmat pieces"],
    "rubber_boots": ["L2: 64 durability; hazmat boots: falls under 8 damage are absorbed and cost (fall + 1) / 2 durability"],
    "overclocker_upgrade": ["L2: in a machine's upgrade slot: EU per tick x1.6 and operation time x0.7 per upgrade (max 32)"],
    "transformer_upgrade": ["L2: in a machine's upgrade slot: max input x4 and tier +1 per upgrade (max 10)"],
    "energy_storage_upgrade": ["L2: in a machine's upgrade slot: buffer +10000 EU per upgrade"],
    "electronic_circuit": [],
    "advanced_circuit": [],
    "advanced_alloy": [],
    "raw_carbon_fibre": [],
    "raw_carbon_mesh": [],
    "carbon_plate": [],
    "uu_matter": ["L2: the mass fabricator makes one per 1000000 EU"],
    "iridium_ore": [],
    "iridium_plate": [],
    "dense_copper_plate": [],
    "cf_pellet": ["L4: canning machine mode 3 turns each pellet into 2 pellets on a CF backpack, 50 ticks each"],
    "grin_powder": ["L2: a Venomilia crop at size 5 drops it"],
    "scrap": ["L2: a recycler makes one for 1 in 8 items it recycles"],
    "scrap_box": [
        "L2: use to roll a drop; one box per use",
        "L3: first entry weight 5.01 (9001 with suddenly-hoes set); the rest weigh 0.05 to 5.0",
    ],
    "coal_ball": [],
    "compressed_coal_ball": [],
    "coal_chunk": [],
    "industrial_credit": [],
    "h_coal": [],
    "plantball": [],
    "compressed_plants": [],
    "unknown_seeds": [
        "L2: right-click a crop to plant a size-1 crop with the seed's growth, gain and resistance",
        "L2: at scan 4 the tooltip shows growth, gain and resistance",
        "L4: the cropnalyzer scans it up to level 4 (90, 900, 9000 EU)",
    ],
    "stone_mug": ["L2: the empty mug left after drinking booze"],
    "coffee": [],
    "dark_coffee": [],
    "coffee_with_milk": [],
    "booze_mug": ["L2: beer lasts 300 to 2400 ticks by solid ratio; rum 600 ticks; leaves a stone mug"],
    "coffee_beans": ["L2: dropped by the coffee crop at sizes other than 4"],
    "coffee_powder": [],
    "hops": ["L2: dropped by the hops crop; a barrel takes up to 64"],
    "terra_wart": ["L2: dropped by the terra wart crop at size 3"],
    "filled_tin_can": ["L2: canned food; the quantum helmet eats one for 1000 EU when food is low"],
    "tin_can": ["L2: canning machine mode 1: each food point takes one empty tin can, 50 ticks per point"],
}


def main():
    data = json.loads(PATH.read_text(encoding="utf-8"))
    entries = data["blocks"] + data["items"]
    ids = [e["id"] for e in entries]
    dupes = sorted({i for i in ids if ids.count(i) > 1})
    missing = [i for i in ids if i not in ATTRS]
    unknown = [k for k in ATTRS if k not in ids]
    if dupes or missing or unknown:
        sys.exit(f"duplicate: {dupes}\nmissing: {missing}\nunknown: {unknown}")
    for e in entries:
        # One fact a line: a scenario that covers a line must show all of it.
        facts = [(line[:4], fact) for line in ATTRS[e["id"]] for fact in line[4:].split("; ")]
        # How thick a cable is, is the `shape` of its contract, which the harness checks itself.
        facts = [(level, part) for level, fact in facts for part in (fact.split(", ") if "/16 thick" in fact else [fact])]
        e["attributes"] = [level + fact for level, fact in facts if "/16 thick" not in fact]
    lines = ["{"]
    keys = list(data)
    for n, key in enumerate(keys):
        comma = "," if n < len(keys) - 1 else ""
        if isinstance(data[key], list):
            rows = [f"  {json.dumps(e, ensure_ascii=False)}" for e in data[key]]
            lines.append(f' "{key}": [')
            lines.append(",\n".join(rows))
            lines.append(f" ]{comma}")
        else:
            lines.append(f' "{key}": {json.dumps(data[key], ensure_ascii=False)}{comma}')
    lines.append("}")
    PATH.write_text("\n".join(lines) + "\n", encoding="utf-8")
    levels = {"L2": 0, "L3": 0, "L4": 0}
    for e in entries:
        for line in e["attributes"]:
            levels[line[:2]] = levels.get(line[:2], 0) + 1
    empty = sum(1 for e in entries if not e["attributes"])
    print(f"{len(entries)} entries, {empty} without attributes, lines by level: {levels}")


if __name__ == "__main__":
    main()
