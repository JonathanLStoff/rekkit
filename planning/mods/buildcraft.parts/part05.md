# buildrust part05: engines, factory machines, oil, silicon

Source: Direwolf20 client build (obfuscated names kept). Tekkit has no silicon package; lasers and assembly tables are Direwolf20 only. Numbers verified in the Java by the first pass; the gaps filled here are noted inline.

## Systems

### Energy: MJ provider (energy/PowerProvider as used by TileEngine.initialize)
- configure(0, minRecv, maxRecv, 1, maxEnergy): an engine has no output minimum; the buffer is the only store. Perdition and usePipeLoss are not part of the engine path.

### Engine heat and energy stages (energy/Engine, EngineIron)
- Base stage by energy % of maxEnergy: Blue <=25, Green <=50, Yellow <=75, Red <=100, else Explosion (addEnergy triggers an explosion of explosionRange).
- Iron heat: MAX_HEAT 100000, COOLANT_THRESHOLD 49000; stages Blue <=25000, Green <=50000, Yellow <=75000, Red <=100000, Explosion above.

### Iron fuel and coolant (BuildRustEnergy.initialize)
- Lava 1.0 power, burn 20000; oil 1000 mB power 3.0 burn 20000; Fuel 1000 mB power 6.0 burn 100000. Coolant: water 1000 mB at 1.0.

### Oil world generation (energy/OilPopulate)
- Desert biome 3% per chunk surface deposit (search y128 down to 66, radius 3). Medium 0.15% per chunk (sphere r 4..7 at y 20..29, surface r 5..9, column up to y+4). Large 0.005% per chunk (r 8..16 at y 20..29, surface r 20..39, column up to y+30 capped at 128). Two biomes excluded (obfuscated yy.k, yy.j).

### Quarry area (factory/TileQuarry, DefaultAreaProvider)
- Default offsets 10,4,10: footprint 11 x 11, height 5 (minimum height 5), placed behind the quarry. Minimum footprint 3x3. Forces its chunk through ForgeChunkManager; no chunk loader gives a chat message and isAlive false.

### Refinery recipe (BuildRustEnergy.loadRecipes)
- Oil 1 mB -> fuel 1 mB, energy 12, 1 tick per op. (The spec's 1000 mB reading is wrong.)

### Assembly recipes (BuildRustSilicon)
- Energy units as the Java `AssemblyRecipe` gives them; see the table in 7.3 of the spec.

## Blocks

### engine_wood: Redstone Engine (energy/EngineWood, BlockEngine, TileEngine)
- maxEnergy 1000, maxEnergyReceived 50, explosionRange 1, no burn. +1 energy every 20 ticks while redstone-powered. Piston speed 0.01/0.02/0.04/0.08 by stage. No GUI. Never connects to pipes. Texture base_wood.png.

### engine_stone: Stirling Engine (energy/EngineStone)
- maxEnergy 10000, maxEnergyExtracted 100, maxEnergyReceived 200, explosionRange 4. Burns one fuel item when redstone-powered and burnTime 0 (furnace burn time); 1 energy per tick while burning. delete() drops the fuel stack. Piston 0.02/0.04/0.08/0.16. GUI 21 (steam: steam_engine_gui.png, title tile.engineStone, flame bar x80 y24, 12 px tall, 14 wide). Fuel slot (80,41). Texture base_stone.png.

### engine_iron: Combustion Engine (energy/EngineIron)
- maxEnergy 100000, maxEnergyExtracted 500, maxEnergyReceived 2000, explosionRange 8. Fuel tank and coolant tank 10000 mB each. Heat rises by powerPerCycle per burning tick; burnTime = totalBurningTime/1000 ticks per 1 mB of fuel. Heat falls 10 per tick when unpowered or in penalty; losing power sets penaltyCooling 600. Water coolant (1000 mB) drains when heat > 49000. Piston 0.04/0.05/0.06/0.07. GUI 20 (combustion_engine_gui.png, title tile.engineIron y6, fuel gauge x104 y19, 58 px tall, 16 wide; coolant gauge x122 y19; fuel slot (52,41)). Texture base_iron.png.
- Engine output: TileEngine.g() at progress 0.5 pushes extractEnergy one block forward. Wrench switchOrientation turns it to a face with a powered tile. isPipeConnected: every face except the front.
- Ledger: current output MJ/t, stored MJ, heat/10 C.

### oil_still (energy/BlockOilStill)
- Liquid id from config. Constructor c(100.0) hardness, h(3) light. Texture DefaultProps.TEXTURE_BLOCKS. isBlockReplaceable true. Bucketable by OilBucketHandler: still/moving source with meta 0 becomes a bucket_oil.

### oil_flowing (energy/BlockOilFlowing)
- Same constructor values as oil_still. Flow decay 0..7 per block, updateFlow raises meta by 1 per step; flow cost picks the optimal direction per call (four neighbours). Texture DefaultProps.TEXTURE_BLOCKS.

### bucket_oil (energy/ItemBucketOil)
- Oil bucket, stack size 1, container BuildRustEnergy.oilMoving. Creative tab tabBuildRust. Texture TEXTURE_ITEMS. Filled by OilBucketHandler.fillCustomBucket: meta 0 source block becomes air, returns bucket_oil.

### bucket_fuel (BuildRustEnergy.bucketFuel; class not read)
- Fuel bucket, 1000 mB, container of fuel. Meaning of the set call c(3).d(1) unverified.

### fuel (BuildRustEnergy.fuel; item named "Fuel")
- Fluid item for combustion engines; burn value in iron_engine_fuel (Fuel 1000 mB, power 6.0, burn 100000).

### quarry (factory/TileQuarry, BlockQuarry)
- MAX_ENERGY 15000. configure(20,25,100,25,15000). dig() configure(20,30,500,50,15000); 60 energy per target. Each tick energy = 2 + stored/500 used; head moves 0.1 + energy/200 blocks per tick. Mines a block when canChangeBlock and not soft; drops via BlockUtil; items go to an adjacent inventory, then a pipe, then the ground. Block hardness 1.5, resistance 10; textures front 39, top 40, side 41; placed facing away from the player. No GUI. Wrench reinitialises the area.
- Break: marks frame blocks to decay.

### mining_well (factory/TileMiningWell, BlockMiningWell)
- configure(50,1,25,25,1000); 25 energy per operation. Each operation replaces the first non-pipe block below with a mining_pipe, and puts its drops into an inventory, a pipe, or the ground. Stops when it cannot change one (no extension to bedrock; the spec's 3.2 says it does). Block hardness 1.5, resistance 10; textures front 35, top 36, sides 37, back 38. doWork call rate not read.

### mining_pipe (factory BlockPlainPipe)
- Sheet tile 32. Bounds x,z 0.25..0.75, y 0..1; height 0.5 in the model.

### auto_workbench (factory/TileAutoWorkbench)
- 9-slot 3x3 recipe grid (not a material buffer). Materials are pulled from neighbouring inventories (getNearbyItem*). ContainerAutoWorkbench: grid (30+k*18, 17+l*18), result (124,35), player rows 84, 142. GUI 30 uses the vanilla /gui/crafting.png texture; title tile.autoWorkbenchBlock y6. Block hardness 1.0; sheet top 43, sides 44.

### hopper (factory/TileHopper, Direwolf20 only)
- 4 slots, stack limit 64. Every 5 ticks moves one item into the block below (Transactor). ContainerHopper slots (62,18),(80,18),(98,18),(80,36); player rows 71, 129. GUI 32: hopper_gui.png, no title. Block hardness 5; not a cube; renders by entity model (RenderHopper: top box 16x7x16 at y 1, middle frustum from hopper_middle.png, bottom box 6x3x6 at y -8; textures hopper.png, hopper_middle.png).

### frame (factory BlockFrame)
- Sheet 34, hardness 0.5. Meta 1 decays on a random tick with 40 percent chance (nextInt(10) > 5). Collision box 0.25..0.75, widened to the face when a frame or pipe neighbour is present (Utils.checkLegacyPipesConnections). Not a cube. Pipes connect to frames only.

### pump (factory/TilePump, BlockPump)
- MAX_LIQUID 1000. configure(20,1,10,10,100); 10 energy per pumped block. Flood fill of the same liquid id, horizontal radius 64 (dx^2 + dz^2 > 4096 excluded), upward layers. The tube lowers 0.01 per tick; rescan every 100 ticks. Outputs to adjacent tank containers. Hardness 5; sheet bottom 100, top 101, sides 99. consumeWaterSources config removes water sources.

### tank (factory/TileTank, BlockTank)
- LiquidTank 16000 mB. moveLiquidBelow. Bounds x,z 0.125..0.875, y 0..1. Sheet 98 top/bottom, 96 sides, 97 side when a tank is below. Right-click: a bucket fills it, an empty bucket draws from it. No GUI. Hardness 0.5. Liquid level render (RenderTank): box x,z 0.135..0.865, 100 display stages.

### refinery (factory/TileRefinery, BlockRefinery)
- configure(20,25,100,25,1000). Two ingredient tanks and one result tank, 4000 mB each. Recipe: 12 energy per 1 tick op. GUI 31. Block hardness 0.5; wrench turns WEST -> SOUTH -> EAST -> NORTH; a liquid container in hand fills the tank, else the GUI opens. Placed facing away from the player.
- GUI 31: 175x207, refinery_filter.png, title tile.refineryBlock y6, arrows "->" at (63,59) and "<-" at (106,59); filter slots (38,54) and (126,54); result (82,54); inventory rows at y 123 and 181. Tank gauges not read (GuiAdvancedInterface draws slots with AdvancedSlot sprites; gauge positions unverified).
- RenderRefinery: tank box 8x16x8, liquid box 0.26..0.74 in x,z, 100 display stages; magnet boxes 8x4x4.

### laser (silicon/TileLaser, BlockLaser; Direwolf20 only)
- configure(20,25,25,25,1000). Draws up to 4 energy per tick into the target (useEnergy(0,4)). powerRequest 25 while a laser exists or stored >= 200; with no power the laser is removed. Searches a box 5 blocks each way, cut in half on the facing axis, for an ILaserTarget with work; picks one at random. Block hardness 0.5, isACube; sheet front 46, back 47, sides 45.

### assembly_table (silicon/TileAssemblyTable, BlockAssemblyTable meta 0; Direwolf20 only)
- 12 slots (3 wide, 4 tall) at (8+k*18, 36+l*18). Output planning list. Energy from receiveLaserEnergy; a recipe runs when energyStored >= recipe.energy. Output goes to an adjacent inventory, then a pipe, then the ground. GUI id = meta (0 table): 175x207, assembly_table.png, title tile.assemblyTableBlock y15, 8 recipe slots at x134/152, y 36..90, progress bar x95 y36 (70 px), energy ledger (MJ; MJ/t as average/100). Sheet top 108, bottom 47, sides 107.

### advanced_crafting_table (silicon/TileAssemblyAdvancedWorkbench, BlockAssemblyTable meta 1; Direwolf20 only)
- 500 energy per craft (getRequiredEnergy). 27 storage slots, 9x3 at (8+j*18, 85+k*18). 3x3 craft grid at (31+j*18, 16+k*18); output (124,35). GUI id 1 (meta 1): GuiAssemblyAdvancedWorkbench 175x240, assembly_advancedworkbench.png, title tile.assemblyWorkbenchBlock y6; player rows 153, 211. Sheet top 63, sides 62.
- BlockAssemblyTable: createNewTileEntity meta 0 makes the table, else the advanced workbench.

## Items

### bucket_oil, bucket_fuel, fuel
- See the Blocks section for the behaviour of each; stack limit 1 for the buckets.

## Recipes

### Engines (BuildRustEnergy.loadRecipes)
- Wood engine: w plankWood, g obfuscated item (amq.P, not named), G woodenGear, p obfuscated item (amq.ac). Stone engine: w cobblestone, G stoneGear. Iron engine: w iron ingot, G ironGear.

### Refinery
- oil 1 mB -> fuel 1 mB, energy 12, 1 tick.

### Assembly (Direwolf20; part of spec 7.3)
- Chipsets: redstone 10000 MJ (iron plate ...), iron 20000, golden 40000, diamond 80000, pulsating 40000 (Java output count 2; addName says 1).
- Gates belong to part06 (pipes).

## Hazards and hooks

- Explosions: engine explosion at stage Explosion (world explosion of explosionRange). Quarry and mining well drops go to the ground when no target exists.
- Redstone: wood engine powered by redstone; stone engine burns fuel only when powered; iron heat falls unpowered.
- Block entity tick: engines, quarry, mining well, pump, refinery, hopper, auto workbench, laser, assembly tables.
- Power consumer and producer: engines produce; every other machine consumes via MjReceiver.
- Fluid tanks per face: tank, pump, refinery (two ingredient, one result), iron engine (fuel and coolant).
- Item menus: GUI 20 and 21 (engines), 30 (auto workbench), 31 (refinery), 32 (hopper), assembly tables by meta (0 table, 1 advanced; ids 0 and 1 collide with other GUI ids unless offset, unverified).
- Bucket pickup: OilBucketHandler (meta 0 source of oil only).
- World generation: OilPopulate (three deposit sizes).
- Chunk loading: quarry forces its chunk.

## Contradicts planning/mods/buildrust.md

- 3.4 refinery says oil 1000 mB to fuel 1000 mB; Java is 1 mB each.
- 3.5 says the auto workbench has a 9-slot material buffer; Java is a 9-slot recipe grid, materials from neighbours.
- 3.1 quarry default "11x11 or 9x9"; Java default is 11x11, height 5.
- 3.2 mining well extends the pipe to bedrock; Java converts the first non-pipe block below and stops when it cannot.
- 3.6 laser power unchecked; Java is 4 per tick.
- Assembly GUI id: the spec says meta 1 is the advanced workbench, Java GUI id = meta.

## Not read (gaps)

- GuiAdvancedInterface tank gauge positions (refinery and iron engine).
- Refinery and engine GUI default size (GuiEngine, GuiHopper) assumed 176x166.
- Name and class of bucketFuel and fuel items.
- PowerProvider perdition formula; the mining well doWork call rate.
- EntityMechanicalArm, BptBlock*, SiliconRenderBlock, SiliconProxy, PacketHandlerSilicon, ItemAssemblyTable.
