# farm_block: Forustry farm housing, gearbox, hatch, valve, control and controller

Sources (NEW = forestry_1.7.10-4.2.16.64, the only farm code read; line refs are NEW):
`forustry/farming/multiblock/` (FarmController, FarmHydrationManager, FarmFertilizerManager, FarmMultiblockSizeLimits, InventoryFarm, MultiblockLogicFarm), `forustry/farming/tiles/` (TileFarm, TileFarmPlain, TileFarmGearbox, TileFarmHatch, TileFarmValve, TileFarmControl), `forustry/farming/blocks/` (BlockFarm, BlockFarmType, BlockRegistryFarming), `forustry/farming/render/EnumFarmBlockTexture.java:15-108`, `forustry/farming/gui/` (ContainerFarm, GuiFarm, FarmLedger), `forustry/farming/FarmTarget.java:10-57`, `FarmHelper.java:14-40`, `forustry/api/farming/` (IFarmLogic, IFarmListener, IFarmInventory, ICrop, FarmDirection), `forustry/core/config/Config.java:50-51`.
Not read: `FakeFarmController` (proxy only), RectangularMultiblockControllerBase (base validation, half-unloaded handling), EnergyManager, TankManager, InventoryAdapter, FarmLogicArboreal (default logic body), `IFarmLogic` implementations (farm_logic-base), circuit boards (workbenches-circuit-boards), RenderFarmBlock/RenderFarmItem, the lang file.

Registry: one block class, BlockFarm, registered as `ffarm` (BlockRegistryFarming.java:9), six metadata values (BlockFarmType: BASIC 0, BAND 1, GEARBOX 2, HATCH 3, VALVE 4, CONTROL 5). The 11 surface textures are NBT, not ids (see the block textures heading). Hardness 1.0, pickaxe level 0 (BlockFarm.java:37-42).

Feature map (ids from map_trees.features.json): farm_basic, farm_band, farm_gearbox, farm_hatch, farm_valve, farm_control (blocks); farm_block_textures, farm_housing, farm_control_system, farm_gui (features); farm_multiblock (multiblocks, not features). Not this slice: farm_circuit_layouts (CircuitFarmLogic), farmables, farm_logic_* (farm_logic-base), planters and mushroom (other slices).

### farm_block: structure rules
Size and shape (FarmMultiblockSizeLimits.java:12-44): minimum 36 blocks; X 3..5; Z 3..5; Y exactly 4 (min 4, max 4). Layers from the bottom: y0, y1, y2 (the band layer), y3. The band layer is maxY - 1 (TileFarmPlain.java:10, which is y2 of a 4-high farm).

Block types allowed where (FarmController.java:169-204, plus the base class's own validity, not read):
- Gearbox: at least one TileFarmGearbox anywhere in the structure (isMachineWhole, line 181).
- Band layer (exterior level 2, y2 on the shell): only TileFarmPlain. Message `for.multiblock.farm.error.needPlainBand`.
- Interior (not on the shell): only TileFarmPlain. Interior is (X-2)*(Z-2)*2 blocks, so 2 for a 3x3 footprint, 18 for 5x5. Message `for.multiblock.farm.error.needPlainInterior`.
- Other exterior blocks (y0, y1, y3 on the shell): any TileFarm type: plain, gearbox, hatch, valve or control. No count limit is set in this code (the base class may add one, not read).
- Missing gearbox: message `for.multiblock.farm.error.needGearbox`, thrown after the base checks pass (super.isMachineWhole at line 171 runs first).
Messages are the lang keys above; their text is in the lang file (not read).

Forming (isMachineWhole succeeds): the base assembles the controller; each TileFarm gets onMachineAssembled (TileFarm.java:47-50, re-renders the block). TileFarmPlain also sets its own block metadata to 1 (band) when it sits on y2 (TileFarmPlain.java:8-14). Controller onBlockAdded (FarmController.java:146-155) adds any Listener's farm listener (the control block) and, for any Active component (gearbox, hatch), a random tick offset 0..255 for its update timing.

Breaking (onMachineDisassembled, FarmController.java:187-190): clears the cached targets. onBlockRemoved (158-167) removes the listener and the active component. TileFarmPlain.onMachineBroken sets its metadata back to 0 (TileFarmPlain.java:17-20). A farm block still holds its texture: BlockFarm.removedByPlayer drops one item per block (getDrops, BlockFarm.java:85-99), with metadata meta != 1 ? meta : 0 (so a band block drops farm_basic) and the tile's texture in the item NBT.

Placement: BlockFarm.func_149689_a (65-71) restores the texture from the placed stack's NBT when present; a stack with no NBT keeps BRICK_STONE.

Half unloaded: this farm adds no handling. onAssimilate and onAssimilated are empty (FarmController.java:207-212). The base class decides what happens when part of the structure unloads (not read).

Failed checks reach the player only as the validation messages above. While not assembled, the controller's internal inventory is FakeInventoryAdapter (FarmController.java:123-125) and the GUI reads nothing from it.

Redstone: BlockFarm.canConnectRedstone is true only for metadata 5, the control block (line 178-180).

### farm_block: block textures
EnumFarmBlockTexture (render/EnumFarmBlockTexture.java:15-108) has 11 values, ordinal = the value stored in NBT:

| ordinal | value | base item (block, meta) |
|---|---|---|
| 0 | BRICK_STONE (default) | stone brick (0) |
| 1 | BRICK_MOSSY | stone brick (1) |
| 2 | BRICK_CRACKED | stone brick (2) |
| 3 | BRICK | brick block |
| 4 | SANDSTONE_SMOOTH | sandstone (2) |
| 5 | SANDSTONE_CHISELED | sandstone (1) |
| 6 | BRICK_NETHER | nether brick block |
| 7 | BRICK_CHISELED | stone brick (3) |
| 8 | QUARTZ | quartz block (0) |
| 9 | QUARTZ_CHISELED | quartz block (1) |
| 10 | QUARTZ_LINES | quartz block (2) |

Storage: NBT int "FarmBlock" = ordinal, written to the item (BlockFarm.getDrops, creative list) and to the tile (TileFarm.java:75-78, read 69-72). Missing or out-of-range value reads as BRICK_STONE (getFromCompound, lines 98-107).

Faces shown. Base surface: the tile's base block's icon for the side (BlockFarm.func_149673_e, 157-166); the item shows the BRICK icon (func_149691_a 135-137). Overlay per type (getIcon, lines 59-83), drawn over the base:
- BASIC (plain housing): sides 0 and 1 (bottom, top) get `farm/top`; side 2 gets `farm/reverse`; sides 3, 4, 5 get `farm/plain`.
- BAND: `farm/band` on every side.
- GEARBOX: `farm/gears` on every side.
- HATCH: `farm/hatch` on every side.
- VALVE: `farm/valve` on every side.
- CONTROL: `farm/control` on every side.
Icon names are registered by registerIcons (lines 41-52).

Recipes (from map_trees.md, PluginFarming.registerRecipes 246-287, not read here): for each of the 11 textures, 5 registrations (55): basic "I#I","WCW" (# the texture's base item, W slabWood, C tin tube, I copper ingot); gearbox " # ","TTT" (# the basic farm block of that texture, T gearTin); hatch " # ","TDT" (T gearTin, D trapdoor); valve " # ","XTX" (T gearTin, X blockGlass); control " # ","XTX" (X gold tube, T redstone dust). Ingredients resolve through rekkit_core::materials and c: tags.

Creative list (BlockFarm.java:45-57): metadata 0, 2, 3, 4, 5 each with all 11 textures (55 stacks); metadata 1 is not listed.

Field rule (FarmHelper.bricks, lines 15-17): the farmland a farm works is one of stone brick, brick, sandstone, nether brick or quartz block (any meta). This is not the farm block's own texture.

### farm_block: controller work cycle
Who calls doWork: each TileFarmGearbox, once its work counter reaches 4 and its tick is a multiple of 5 (see gearbox energy). Each gearbox therefore runs its own clock; more gearboxes do more work.

FarmController.doWork (lines 396-458), in order:
1. farmWorkTicks++. If targets is empty or farmWorkTicks % 20 == 0, setUpFarmlandTargets (targets heading).
2. If pendingProduce is not empty: try to add the top stack to product slots 12..19 (tryAddPendingProduce: peek, add, pop on success). Error NO_SPACE_INVENTORY = not added. Return the result. Nothing else runs this call.
3. Fertilizer: maintainFertilizer (resources heading). If it returns false, error NO_FERTILIZER is set and doWork returns false.
4. If pendingCrops is not empty: cullCrop on the top crop with harvestProvider (the logic that found it). Return true and pop if culled, else false. Nothing else runs this call.
5. Otherwise, for each FarmDirection in order N, E, S, W:
   a. logic = farm logic on that side. Skip if null, or if any farm listener's cancelTask is true (the control block, redstone heading).
   b. collectWindfall(logic): logic.collect(); each stack goes to inventory.addProduce, then pendingProduce.push (even when addProduce reduced it to 0). didWork = true if any.
   c. If stage is HARVEST: harvested = harvestTargets(targets[side], logic) (first target that yields crops; one target per call). didWork = harvested non-empty (this overwrites b's flag). If non-empty: pendingCrops.addAll, harvestProvider = logic.
   d. If stage is CULTIVATE: cultivateTargets (cultivation heading).
   e. Stop the loop at the first side with didWork.
6. If stage is CULTIVATE, set errors: NO_FARMLAND if no target had extent > 0, NO_FERTILIZER if fertilizer for one step is short, NO_LIQUID_FARM if water for one step is short (values from the last cultivateTargets).
7. stage = stage.next() (CULTIVATE and HARVEST alternate on every call that reaches step 5, whether or not work was done). Return didWork.

Stage starts as CULTIVATE (FarmController.java:74). Stage enum lines 765-772.

Cull (cullCrop, lines 635-672), for the top pending crop:
1. Any listener's beforeCropHarvest returns true: return true (crop is dropped from the queue, nothing harvested).
2. Fertilizer for the provider's fertilizer consumption: if not available, NO_FERTILIZER set, return false.
3. Water: waterConsumption = provider.getWaterConsumption(hydrationModifier), as a water FluidStack. If the amount is above 0 and the resource tank cannot drain it, NO_LIQUID_FARM set, return false.
4. harvested = crop.harvest(). If null, log "Failed to harvest crop", return true (crop dropped, nothing used).
5. Remove fertilizer and water, afterCropHarvest to listeners, stowHarvest(harvested, pendingProduce). Return true.

### farm_block: targets and extents

Controller coords are the centre of the multiblock, (min + max) / 2 on each axis rounded down, so y is the lowest layer + 1: the ground is searched from 3 above to 2 below the lowest layer. The windfall box uses the same centre. In a harvest step a side's windfall does not count as work: only found crops end the turn.

setUpFarmlandTargets (FarmController.java:460-469):
- targetStart = controller coords (getCoords); min and max coords from the base.
- sizeNS = |maxZ - minZ| + 1; sizeEW = |maxX - minX| + 1.
- allowedExtent = max(sizeNS, sizeEW) * Config.farmSize + 1, with Config.farmSize = 2 (Config.java:50). A 3x3 farm gives 7; a 5x5 gives 11.
- createTargets, then setExtents.

createTargets (471-511), for each side:
- farmWidth = sizeNS for E and W, sizeEW for N and S.
- targetMaxLimit = allowedExtent + farmWidth.
- layoutDirection = getLayoutDirection(side): N to W, W to S, S to E, E to N (91-104).
- corner = FarmHelper.getFarmMultiblockCorner(world, targetStart, side, layout) (FarmHelper.java:25-39: walk from start along side while the tile is an IFarmComponent, step back once, then walk along the opposite of layout the same way, step back once).
- firstGround = getGroundPosition(corner + side): test y offsets +2, +1, 0, -1, -2, -3 (lines 514-520) for a block in FarmHelper.bricks; the first hit is the ground Y. None: the side gets no list (the map keeps any old list for that side; see notes).
- For i in 0..allowedExtent: corner = corner + side; the ground block at (x, groundY, z) must be a brick block, else stop. limit = targetMaxLimit, or targetMaxLimit - i - 1 when Config.squareFarms is false (squareFarms = false, Config.java:51, so the default is the shrinking, triangular layout). Add FarmTarget(corner, layout, limit).

setExtents (535-545): for each non-empty list, groundPosition = getGroundPosition(list[0].start). Each target's setExtentAndYOffset (FarmTarget.java:39-56): if groundPosition is null, extent 0. Else extent counts up from 0 while the platform block at position (step by side's direction) is a brick block, up to limit; yOffset = groundY + 1 - start.y.

Caching: targets (per side, FarmTarget list), allowedExtent, and the biome (cachedBiome, set once on first use, getBiome 131-138; never cleared in this code) are cached on the controller. Targets are rebuilt every 20 doWork calls and when empty; cleared on disassembly. Extents are only recomputed with the targets.

### farm_block: resources and hydration
Per step costs come from the farm logic: fertilizerConsumption = logic.getFertilizerConsumption(), waterConsumption = logic.getWaterConsumption(hydrationModifier) in mB (for the Watered base, 5 fertilizer and 20 x hydrationModifier water; map_trees.md, FarmLogicWatered.java:33-40). One cultivated target or one culled crop costs those amounts once. Crop harvests consume the same cost (cullCrop).

Fertilizer (FarmFertilizerManager, lines 11-63):
- storedFertilizer is a point store. fertilizerValue = the setting farms.fertilizer.value (default is FARM_FERTILIZER_VALUE = 2000; a negative setting means unlimited).
- maintainFertilizer, called at doWork step 3: if stored <= 200: if fertilizerValue < 0, stored += 2000; else if inventory.useFertilizer() (takes one item from slot 20; fails if it is not fertilizer), stored += fertilizerValue. Returns stored > 0.
- hasFertilizer(n): fertilizerValue < 0 or stored >= n. removeFertilizer(n): if fertilizerValue >= 0, stored -= n, floor 0.
- getStoredFertilizerScaled(scale) = 0 if stored is 0, else stored * scale / (fertilizerValue + 200) (lines 51-53). The GUI calls it with 16.
- Saved: "StoredFertilizer".

Hydration (FarmHydrationManager, lines 15-95), updated every controller tick by updateServer (FarmController.java:215-216), state "HydrationDelay" and "TicksSinceRainfall" saved:
- Each tick: if it is not raining, or the biome cannot rain or snow: hydrationDelay = 100 and ticksSinceRainfall += 1 (saturating at Integer.MAX_VALUE). Else if hydrationDelay > 0: hydrationDelay -= 1. Else: ticksSinceRainfall = 0.
- So ticksSinceRainfall resets only after 100 consecutive rain ticks, and grows while dry.
- tempMod = max(exact temperature, 0.8).
- humidMod = min(1 / exact humidity, 2.0).
- rainMod = ticksSinceRainfall / 24000, clamped to [0.5, 15.0].
- hydrationModifier = tempMod * humidMod * rainMod (line 41-43).
- drought (days, shown in the GUI) = round(ticksSinceRainfall / 24000 * 10) / 10.

Water: resourceTank is FilteredTank(10000 mB, WATER) (FarmController.java:108). hasLiquid(fluid) is resourceTank.canDrain(fluid); removeLiquid drains that amount (lines 680-687). Water enters only through a valve (valve heading) and the can slot (inventory heading).

### farm_block: gearbox energy
TileFarmGearbox (TileFarmGearbox.java:10-94): energyManager = EnergyManager(200, 10000) (constructor argument meaning not read; check in engines-powered-base). Constants: WORK_CYCLES = 4, ENERGY_PER_OPERATION = 200.
Each server tick (updateServer with its offset tick):
1. If stored energy is 0, nothing happens.
2. If activationDelay > 0: activationDelay -= 1. (Only counted down while energy is present.)
3. Else: if workCounter < 4 and consumeEnergyToDoWork(4, 200) succeeds: workCounter += 1. Each increment costs 200 (per the constants; call's argument order not read). Energy is taken once per increment, so a failed attempt does not refund or re-spend it.
4. If workCounter >= 4 and tick % 5 == 0: doWork. Success: workCounter = 0, previousDelays = 0. Failure: activationDelay = min(10 * previousDelays, 120), previousDelays += 1, workCounter stays 4.
So a successful farm step costs 800 energy per gearbox (4 x 200), and failed steps back off 0, 10, 20 ... 120 ticks.

Controller power check (FarmController.java:221-240): hasPower = any gearbox has stored energy > 0. If none: noPowerTime counts up; on the 6th consecutive controller tick without power, error NO_POWER is set. Any power clears it at once.

Energy interface: receiveEnergy, extractEnergy, getEnergyStored, getMaxEnergyStored, canConnectEnergy all delegate to the energyManager for any side (lines 72-94). Any side may connect.

### farm_block: inventory and sides
InventoryFarm (InventoryFarm.java:24-223), 22 slots, one per farm controller:
- 0..5 resources (6): accepted if any farm logic accepts it as a resource (isAcceptedResource). Shown as SlotFiltered.
- 6..11 germlings (6): accepted if any logic accepts it as a germling. SlotFiltered.
- 12..19 products (8): not accepted from outside (canSlotAccept false). Extract allowed from any side only for 12..19 (canExtractItem, lines 68-70). SlotOutput.
- 20 fertilizer (1): accepted only if it is PluginCore.items.fertilizerCompound (IC2 fertilizer is not used: other-mod compat is out of scope). SlotFiltered.
- 21 can (1): accepted if the fluid in the container is accepted by the controller's tank. Every 20 controller ticks, drainCan fills the tank from the can (FluidHelper.drainContainers).
Slot ranges are checked with SlotUtil.isSlotInRange in canSlotAccept (lines 52-65). The side argument is ignored.

Adding produce from a windfall (addProduce, 168-182): germlings first, then resources, then products; any remainder is lost (the return is not checked).
Adding harvest (stowHarvest, 184-197): germlings first, then products; remainder goes to pendingProduce (the queue doWork retries). So windfall also tries resources, harvests do not.
tryAddPendingProduce (199-208): InventoryUtil.tryAddStack into products, all-or-nothing, pop on success.
plantGermling (156-166): the first germling stack that the farmable accepts and plants; one item consumed.
useFertilizer (210-222): one fertilizer item from slot 20.

Sides of the tile types (inherit the controller's inventory through TileFarm.getInternalInventory, lines 59-61):
- Plain, gearbox, valve, control: allowsAutomation false (TileFarm.java:64-66). Pipes and automation cannot use them.
- Hatch: allowsAutomation true (TileFarmHatch.java:33-35). Insertion as the slot rules above; extraction from 12..19 on any side.

Tank (valve heading): the controller's tankManager holds the one water tank. The valve exposes fill, drain (by fluid or by amount), canFill, canDrain and tank info from every side (TileFarmValve.java:12-39).

### farm_block: hatch and valve
TileFarmHatch (TileFarmHatch.java:22-59): the block that moves products out. Every 40 server ticks (on its tick offset):
1. productInventory = controller's product slots 12..19.
2. moveOneItemToPipe(productInventory, tileCache, [DOWN]): one item to a pipe below.
3. If no pipe took one: moveItemStack to the adjacent inventories from AdjacentInventoryCache, filtered to tiles that are not TileFarm and sit lower than the hatch (line 28).
No product is moved when none of these accept it.
Hatch is an Active component (gearbox and hatch get the 0..255 offset).

TileFarmValve (TileFarmValve.java:11-40): the fluid connection. It has no logic of its own; every fill, drain and tank query goes to the controller's tankManager (the 10000 mB water tank, from any side).

### farm_block: control block and redstone
TileFarmControl (TileFarmControl.java:12-41): a TileFarm that is an IFarmComponent.Listener. Its ControlFarmListener.cancelTask (27-32) returns true for a side's cycle when redstone reaches the control block from the neighbour on that side, or from the neighbour above or below. Redstone at the top or bottom therefore cancels all four sides; redstone at the side cancels only that side.
Check (34-39): the neighbour position on that side; world.func_72878_l (strong power) or func_72879_k (weak power) from that neighbour > 0.
Cancelled sides are skipped in doWork step 5a, before windfall too.
canConnectRedstone is true only for the control block (BlockFarm.java:178-180).

### farm_block: circuit socket
One socket (sockets: InventoryAdapter(1, "sockets")), CircuitSocketType FARM (getSocketType). Accepts a circuit board or nothing (setSocket, FarmController.java:730-748): removal calls chipset.onRemoval(this) for the old one; the stack is stored; refreshFarmLogics runs; insertion calls chipset.onInsertion(this) for the new one.
refreshFarmLogics (326-338): every side is reset to FarmLogicArboreal (resetFarmLogic, 710-712), then the board in slot 0 gets onLoad(this). The logic each side ends up with is the circuit's (farm_logic-base and workbenches-circuit-boards own the layouts). setFarmLogic(direction, null) throws NullPointerException (701-707).
readFromNBT calls refreshFarmLogics too (line 272).

### farm_block: gauges and GUI
GuiFarm (GuiFarm.java:13-44): texture `textures/gui/mfarm.png`, xSize 216, ySize 220. Player inventory offset (28, 138) (ContainerFarm line 13).
Widgets, in the GUI's own coordinates:
- Water tank gauge: TankWidget at (15, 19), overlay origin (216, 18), reads the controller's tank 0.
- Circuit socket: SocketWidget at (69, 40), tile slot 0.
- Four logic icons: FarmLogicSlot N at (69, 22), S at (69, 58), W at (51, 40), E at (87, 40). Each shows the side's logic icon with its name in a tooltip.
Fertilizer gauge (func_146976_a, lines 36-44): drawn at x = guiLeft + 81, y = guiTop + 94 + 17 - f, 4 px wide, f px tall, f = getStoredFertilizerScaled(16) (0..16), grows upward. Source in the GUI texture: u = 216, v = 17 - f.
Ledgers: ClimateLedger (controller climate: temperature and humidity) and FarmLedger (FarmLedger.java:19-46): hydration header, then heat %, humidity %, rainfall % with drought days in brackets, and overall %, all from the hydration manager's getters (heat = tempMod, humidity = humidMod, rainfall = rainMod, overall = hydrationModifier). The ledger shows only when fully open.

Slots (ContainerFarm.java:12-41, slot x, y in the GUI):
- 0..5 resources: x 123 and 141, y 22, 40, 58 (2 columns, 3 rows).
- 6..11 germlings: x 164 and 182, y 22, 40, 58.
- 12..15 products: x 123 and 141, y 86, 104.
- 16..19 products: x 164 and 182, y 86, 104.
- 20 fertilizer: (63, 95).
- 21 can: (15, 95).
Container update sends the tile's state to the crafters (func_75142_b).

### farm_block: persistence
Controller NBT (writeToNBT, FarmController.java:255-273): sockets, hydration ("HydrationDelay", "TicksSinceRainfall"), tank, fertilizer ("StoredFertilizer"), inventory. On read, refreshFarmLogics runs.
Tile NBT: TileFarm.func_145841_b writes the texture ("FarmBlock"), func_145839_a reads it back. Gearbox state (energy, activationDelay, previousDelays, workCounter) is in TileFarmGearbox's own NBT (lines 23-36, not read here).
Not saved: farmWorkTicks, stage, pendingCrops, pendingProduce, harvestProvider, noPowerTime, cachedBiome, targets (rebuilt on demand), farmActiveComponents offsets.

### farm_block: errors
Error states (set on the controller's error logic):
- NO_POWER: 6 consecutive controller ticks with no gearbox energy.
- NO_SPACE_INVENTORY: a pending product cannot enter slots 12..19.
- NO_FERTILIZER: no fertilizer store and no fertilizer item (doWork 3), or fertilizer short for a crop cull, or short for a cultivation step in CULTIVATE.
- NO_FARMLAND: CULTIVATE finished with no target of extent > 0 on any side.
- NO_LIQUID_FARM: water short for a cultivation step (CULTIVATE) or for a cull.
Validation messages (structure heading) are not errors; they are assembly failures.
