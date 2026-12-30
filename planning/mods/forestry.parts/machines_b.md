# Forestry machines_b: fermenter, moistener, squeezer, still, rain tank, rainmaker

Source: forestry_1.7.10-4.2.16.64 (NEW). Classes: factory/tiles (TileFermenter, TileMoistener, TileSqueezer, TileStill, TileRaintank), core/tiles (TileMill), factory/tiles TileMillRainmaker, factory/inventory, factory/gui, factory/recipes managers. Recipes and mode defaults: planning/mods/forestry.parts/map_core.md (not repeated here). Energy numbers are the Java values in Forestry energy units; the RF conversion belongs to `engines-powered-base`.

Power: fermenter, squeezer and still extend TilePowered (`engines-powered-base`). Moistener, raintank and rainmaker extend TileBase: no energy.

### machines_b: Fermenter
- Class TileFermenter extends TilePowered (`super("fermenter", 2000, 8000)`), energy per work cycle 4200 (`setEnergyPerWorkCycle(4200)`).
- Tanks: resourceTank FilteredTank 10000, filter FermenterRecipeManager.recipeFluidInputs, mode INPUT. productTank FilteredTank 10000, filter recipeFluidOutputs, mode OUTPUT. tankManager(resource, product).
- Items (InventoryFermenter, 5 slots, name "Items"):
  - 0 resource (SlotFiltered 85,23): accepts FermenterRecipeManager.isResource (any recipe resource, crafting-equivalent). Taken into the recipe when a recipe starts.
  - 1 fuel (SlotFiltered 75,57): accepts FuelManager.fermenterFuel key (fertilizer compound, compost).
  - 2 can output (SlotOutput 150,58): extract only, every side.
  - 3 can input (SlotFiltered 150,22): accepts fillable containers; filled from product tank into slot 2.
  - 4 liquid input (SlotFiltered 10,40): accepts a container whose fluid the tank manager accepts; drained into resourceTank.
- Sides: canSlotAccept as above on every side; canExtract (func_102008_b) is slot 2 only, any side. Fluid: fill() goes into resourceTank only; canDrain/drain go through tankManager with the side (TankMode: resource INPUT, product OUTPUT; the side rule is rekkit_core::fluid's).
- updateServerSide: every 20 ticks, drainContainers(tankManager, this, 4) (slot 4 into resourceTank), then fillContainers(tankManager, this, 3, 2, product fluid) if product is non-empty (slot 3 empty into slot 2 filled).
- Matching: checkRecipe (only when currentRecipe == null) takes slot 0 and resourceTank fluid into FermenterRecipeManager.findMatchingRecipe(resource, fluid). Match = isCraftingEquivalent(recipe resource, slot 0) AND fluid non-null AND fluid.isFluidEqual(recipe fluid resource). Recipes added without a liquid use water 1000. On match: fermentationTime = fermentationTotalTime = recipe.getFermentationValue(); currentResourceModifier = item's IVariableFermentable modifier (1.0 otherwise); slot 0 loses 1.
- checkFuel (when fuelBurnTime <= 0): slot 1 item found in FuelManager.fermenterFuel: fuelBurnTime = fuelTotalTime = burnDuration; fuelCurrentFerment = fermentPerCycle; slot 1 loses 1.
- hasWork (order): checkRecipe, checkFuel; flags hasRecipe, hasFuel (fuelBurnTime > 0), hasResource (fermentationTime > 0 or slot 0 non-null), hasFluidResource (resourceTank.canDrain(fuelCurrentFerment)), hasFluidSpace (productTank.canFill(output, productAmount), with the productAmount formula below). Errors: NO_RECIPE, NO_FUEL, NO_RESOURCE, NO_RESOURCE_LIQUID, NO_SPACE_TANK. Returns all five.
- workCycle (one work cycle): fermented = min(fermentationTime, fuelCurrentFerment); productAmount = round(fermented * recipe.getModifier() * currentResourceModifier); productTank.fill(output, productAmount); fuelBurnTime--; resourceTank.drain(fuelCurrentFerment); fermentationTime -= fuelCurrentFerment. If fermentationTime > 0 return false (cycle done, recipe continues). Else currentRecipe = null and return true (recipe finished).
- When input runs out: no resource item and fermentationTime 0 gives NO_RESOURCE, no work. When fuel runs out: fuelBurnTime 0 gives NO_FUEL, no work; the recipe keeps its fermentationTime. When resource fluid runs out: NO_RESOURCE_LIQUID. When the product tank has no room for the cycle's amount: NO_SPACE_TANK, no work.
- Gauges (TileFermenter GUI, GuiFermenter): two TankWidgets, resource at (35,19) and product at (125,19). Fuel gauge: x = left+98, y = top+46+17-fuelRemain, texture (176, 95-fuelRemain), size 4 x fuelRemain, fuelRemain = getBurnTimeRemainingScaled(16); kind: a STORE burning down (fuel left), grows upward from its base. Fermentation gauge: x = left+74, y = top+32+17-bio, texture (176, 77-bio), size 4 x bio, bio = getFermentationProgressScaled(16); kind: PROGRESS, grows upward. (The formulas of getBurnTimeRemainingScaled and getFermentationProgressScaled, TileFermenter 195-201, were not read; the scale is by fuelBurnTime/fuelTotalTime and fermentationTime/fermentationTotalTime as their names say, unverified.)
- GUI network sync: getGUINetworkData ids 0 fuelBurnTime, 1 fuelTotalTime, 2 fermentationTime, 3 fermentationTotalTime.
- Saved: NBT (func_145841_b / func_145839_a) and writeData/readData for the client.
- Constructor slot wiring as above; fuel and recipe values are map_core's (fertilizer value 56 per cycle, 200 cycles; compost 48, 250).

### machines_b: Moistener
- Class TileMoistener extends TileBase (no energy). Tank: resourceTank FilteredTank for water (FluidRegistry.WATER), 10000 (map_core); tankManager.
- Items (InventoryMoistener, 12 slots):
  - 0-5 stash (SlotFiltered at x 39/57/75, y 16 and 34): accepts only FuelManager.moistenerResource keys (wheat, mouldy wheat, decaying wheat). Extract: any stack that is not a moistener resource (products).
  - 6-8 reservoir (SlotFiltered at 39/57/75, y 58): same filter as stash; holds aging stock (stages). Extract: not a moistener resource (products only).
  - 9 working (SlotWorking at 105,37): one item being aged. No canInsert via the filter, no extract.
  - 10 fluid container input (SlotFiltered at 143,55): accepts a container whose fluid the tank accepts (water). Drained by drainContainers(tank, slot 10, 10 mB) every 20 ticks. Extract: always.
  - 11 resource (SlotWatched at 143,19): accepts MoistenerRecipeManager.isResource (exact item match, isIdenticalItem). No extract.
- Sides: canExtract = slot 10 always; slots 0-8 extractable when the stack is not a moistener resource; others none. Insert follows canSlotAccept.
- updateServerSide, every server tick (order):
  1. Every 20 ticks drain slot 10 into the tank.
  2. lightvalue = world light at (x, y+1, z). gloomy = lightvalue <= 11. If not gloomy: error NOT_DARK and no work.
  3. speed from light: >= 9 gives 1; >= 7 gives 2; >= 5 gives 3; else 4 (ticks subtracted per tick).
  4. If burnTime > 0 and pendingProduct == null: if the tank is empty, error NO_RESOURCE_LIQUID and stop; checkRecipe (slot 11); no recipe stops. Else drain 1 mB water; burnTime -= speed; productionTime -= speed; when productionTime <= 0: pendingProduct = currentProduct, slot 11 loses 1, resetRecipe, tryAddPending.
  5. Else if pendingProduct != null: tryAddPending (InventoryUtil.tryAddStack of the product; failure sets NO_SPACE_INVENTORY and keeps the product pending).
  6. Else if rotateWorkingSlot() returns true: checkRecipe; if slot 9 holds a moistener resource: burnTime = totalTime = moistenerValue (this is the ageing time for the item).
  7. Else rotateReservoir().
  Error NO_RECIPE is set when there is no recipe.
- rotateWorkingSlot: if slot 9 holds an item, the deposit is its product (res.product for a moistener resource, else the item itself). Target = first reservoir slot (6-8) holding the same item with room, or empty (getFreeSlot with emptyOnly false). None: NO_SPACE_INVENTORY, return false. Else put or add one; slot 9 loses 1. If slot 9 still holds an item return true. Else take the reservoir resource with the lowest stage (getNextResourceSlot(6, 9)) into slot 9 (one item); none: NO_RESOURCE and return false.
- rotateReservoir (runs when nothing else does): moves non-resource items from reservoir (6-8) into empty stash slots (0-5). Then for each shifted slot (or 2 times when none shifted), moves the lowest-stage resource from the stash (0-5) into a reservoir slot (empty: move the stack; same item: merge). This is how stash stock reaches the reservoir.
- Matching: findMatchingRecipe(item): first recipe whose resource isCraftingEquivalent to the item. isResource (slot 11): isIdenticalItem to any recipe resource.
- Products and time: resetRecipe sets productionTime = timePerItem = recipe.getTimePerItem(). Product and times: map_core (wheat to mouldy wheat, 300; mouldy to decaying, 600; decaying to mulch, 900).
- Gauges (GuiMoistener): water TankWidget at (16,16). Production gauge (only while isProducing, productionTime > 0): x = left+124, y = top+36, texture (176,74), size (16 - i1) x 16, i1 = getProductionProgressScaled(16): kind PROGRESS. Working gauge (only while isWorking: burnTime > 0 and tank non-empty): x = left+93, y = top+18+i1, texture (176, 92+i1), size 29 x (54-i1), i1 = getConsumptionProgressScaled(54): kind STORE burning down (the ageing time left). The formulas of getProductionProgressScaled and getConsumptionProgressScaled (TileMoistener 367-373) were not read; direction as drawn.
- Light dependence is the only speed input: lightvalue decides both whether it works (dark) and speed (1 to 4 ticks per tick). Humidity: none in this class (the water is the only humidity input; the rain tank's water is fed by hand or pipe).
- GUI sync ids 0 burnTime, 1 totalTime, 2 productionTime, 3 timePerItem.
- Saved: NBT and writeData/readData (burnTime, totalTime, productionTime, timePerItem, currentProduct, pendingProduct, tank).

### machines_b: Squeezer
- Class TileSqueezer extends TilePowered; implements ISocketable (1 socket, InventoryAdapter "sockets" of 1), ISpeedUpgradable. Constants: TICKS_PER_RECIPE_TIME 1, ENERGY_PER_RECIPE_TIME 200, ENERGY_PER_WORK_CYCLE 2000 (the constructor sets the TilePowered values; map_core: squeezer ("squeezer", 1100, 5000)).
- Tank: productTank StandardTank, mode OUTPUT, 10000 (map_core). tankManager(productTank).
- Items (InventorySqueezer, 12 slots):
  - 0-8 resources (ContainerSqueezer SlotFiltered 3x3 at x 17/35/53, y 21/39/57): accepts non-empty containers where SqueezerRecipeManager.canUse(stack) is true (a recipe input, crafting-equivalent with flags true,false; or a filled container of a container recipe). Empty containers are refused. Extract: none.
  - 9 remnant (SlotOutput 97,60): extract only, every side. Remnants are added by addRemnant.
  - 10 can input (SlotFiltered 147,24): accepts empty containers (FluidHelper.isEmptyContainer). Filled from the product tank into slot 11 every 20 ticks (fillContainers(tank, slot 10, 11)).
  - 11 can output (SlotOutput 147,60): extract only, every side.
- Sides: canExtract slots 9 and 11 only, every side. Insert as canSlotAccept.
- updateServerSide: super (TilePowered), then every 20 ticks inventory.fillContainers(productTank fluid, tankManager).
- Matching (checkRecipe, run by hasWork): if slots 0-8 hold anything, a current recipe still matching (ItemStackUtil.containsSets(current inputs, slots, true, false) > 0) keeps itself; else SqueezerRecipeManager.findMatchingRecipe(slots). findMatchingRecipe: for each stack in slots 0-8 in order: findMatchingContainerRecipe(stack) (filled container to empty container via FluidHelper.getEmptyContainer, looked up in containerRecipes); if the container recipe yields a recipe for that stack, return it. Then the first recipe where containsSets(recipe inputs, slots, false, false) > 0 (a full set of inputs present, no partial sets).
- On recipe change: setTicksPerWorkCycle(recipe.getProcessingTime() * 1) and setEnergyPerWorkCycle(processingTime * 200). Time per recipe default 10 (map_core): 10 ticks and 2000 energy per cycle. Energy per cycle is therefore the processing time times 200 (ENERGY_PER_RECIPE_TIME).
- hasWork (order): checkRecipe; hasResources (slots 0-8 not empty); if hasResources: hasRecipe = currentRecipe != null; canFill = productTank.canFill(recipe fluid output); if the recipe has remnants, canAdd = inventory.addRemnant(remnants, false) (room in slot 9). Errors: NO_RESOURCE, NO_RECIPE, NO_SPACE_TANK, NO_SPACE_INVENTORY. Returns hasResources && hasRecipe && canFill && canAdd.
- workCycle: removeResources(recipe inputs) from slots 0-8 (InventoryUtil.removeSets, one set, from a mapper of slots 0-8, with player); if that fails, return false (cycle not done, no output). Else productTank.fill(fluid output); if the recipe has remnants and random < remnantsChance: addRemnant(copy, true) into slot 9. Return true. The remnant room is checked in hasWork even when the roll fails.
- When input runs out: NO_RESOURCE, no work. When the output tank has no room: NO_SPACE_TANK, no work (inputs stay). When remnant slot 9 is full and the recipe has remnants: NO_SPACE_INVENTORY, no work. Liquid output is only drained by the tank manager (side rule in rekkit_core::fluid).
- Gauges (GuiSqueezer): product TankWidget at (122,18); socket widget at (75,20) for socket 0 (ISocketable). Progress gauge: x 75, y 41, texture (176,60), size progress x 18, progress = getProgressScaled(43) (TilePowered base; formula not read here); kind PROGRESS, grows rightward.
- Circuit socket: one socket (getSocketCount), type via getSocketType (ICircuitSocketType; not read; circuits slice). Socket data is saved with setSocket/getSocket.
- GUI sync: writeGuiData/readGuiData (socket and progress data).

### machines_b: Still
- Class TileStill extends TilePowered; ENERGY_PER_RECIPE_TIME 200. Tanks: resourceTank FilteredTank (INPUT, 10000), productTank FilteredTank (OUTPUT, 10000), tankManager(resource, product), bufferedLiquid FluidStack (input held inside the machine), map_core: still ("still", 1100, 8000).
- Items (InventoryStill, 3 slots):
  - 0 product (SlotOutput 150,54): extract only, every side; receives filled containers from slot 1.
  - 1 empty container input (SlotFiltered 150,18): accepts isEmptyContainer; filled from the product tank into slot 0 by updateServerSide.
  - 2 liquid input (SlotFiltered 10,36): accepts a container whose fluid the tank accepts; drained into resourceTank every 20 ticks.
- Sides: canExtract slot 0 only, every side. Insert as canSlotAccept (slot 1 empty container, slot 2 accepted fluid container).
- updateServerSide: super, then every 20 ticks: drainContainers(tank, slot 2) and fillContainers(product, slot 1 to slot 0).
- Matching (checkRecipe, run by hasWork): recipeLiquid = bufferedLiquid if set, else resourceTank fluid. If not StillRecipeManager.matches(current recipe, recipeLiquid): currentRecipe = StillRecipeManager.findMatchingRecipe(recipeLiquid); energy per work cycle = 200 * cyclesPerUnit; ticks per work cycle = cyclesPerUnit (0 with no recipe). findMatchingRecipe: null fluid gives null; else first recipe with matches (fluid.containsFluid(recipe input)).
- hasWork (order): checkRecipe; hasRecipe; hasTankSpace = productTank.canFill(recipe output); if bufferedLiquid == null: drainAmount = cyclesPerUnit * input.amount; hasLiquidResource = resourceTank.canDrain(drainAmount); if so, bufferedLiquid = (input, drainAmount) and resourceTank drains it. The drain happens BEFORE the output room check: a full output still takes one unit of input into the buffer. Errors: NO_RECIPE, NO_SPACE_TANK, NO_RESOURCE_LIQUID. Returns hasRecipe && hasLiquidResource && hasTankSpace.
- workCycle: cycles = cyclesPerUnit; product = output with amount output.amount * cycles, productTank.fill(product, true); bufferedLiquid = null; return true.
- When input runs out: NO_RESOURCE_LIQUID (no drain); a buffered unit already taken keeps the machine going to the output. When output is full: NO_SPACE_TANK; the input is buffered but not used until room exists.
- Gauges (GuiStill): two TankWidgets, resource at (35,15), product at (125,15). Fixed icon: texture (176,60) 14 x 14 at (81,57), no value. Progress gauge drawn only while getWorkCounter() > 0: x 84, y top+17+m, texture (176, 74+m), size 4 x (17-m), m = getProgressScaled(16) (TilePowered base; formula not read here); kind PROGRESS, drawn as a column from the bottom.
- GUI sync: TilePowered data only.

### machines_b: Rain tank
- Class TileRaintank extends TileBase; no energy. Tank: resourceTank FilteredTank water 30000 (FluidRegistry.WATER), tankManager(resource).
- Items (InventoryRaintank, 3 slots): 0 input (SlotFiltered 116,19): accepts a container that water can fill (FluidHelper.getFilledContainer(water 1000, stack) != null). 1 output (SlotOutput 116,55): extract only, every side.
- Sides: canExtract slot 1 only. Fluid: fill into resourceTank (water only); drain and canDrain via tankManager with side.
- Biome check (func_145829_t, on load/validate): isValidBiome = BiomeHelper.canRainOrSnow(biome at x,z); not valid gives NO_RAIN_BIOME.
- updateServerSide, every 20 ticks (rain tank fill):
  - errors: NO_RAIN_BIOME (not isValidBiome); NO_SKY_RAIN_TANK (no sky at y+1: world canBlockSeeTheSky); NOT_RAINING (world not raining).
  - if no error (errorLogic.hasErrors() false): resourceTank.fill(water 10 mB, true). So one fill of 10 mB per 20 ticks while raining under sky in a rain biome: 30000 mB needs 60000 ticks (about 50 minutes) from empty.
  - Input slot check: if slot 0 item changed, fillingTime = 0 and usedEmpty reset.
  - If not isFilling: fillContainers(tank, slot 0 to 1, water, simulate): on SUCCESS, fillingTime = 12. If filling: fillingTime--; when <= 0, fill for real (slot 0 to slot 1); on SUCCESS fillingTime = 0. So one container takes 12 checks (240 ticks) to fill.
- Matching: none (fills water only).
- When not raining: NOT_RAINING, tank stops. When the biome is dry: NO_RAIN_BIOME. When the tank is full: fill is refused (no error code in Java; the tank refuses).
- Gauge (GuiRaintank): water TankWidget at (53,17). Fill gauge, drawn only while isFilling(): x 80, y 39, texture (176,74), size (24 - p) x 16, p = getFillProgressScaled(24) (TileRaintank 127-129, not read); kind PROGRESS.
- GUI sync id 0 fillingTime.
- Saved: NBT, writeData/readData, fillingTime, usedEmpty.

### machines_b: Rainmaker (TileMill)
- Base class TileMill extends TileBase (`super(hintKey)`, speed 0.01 by default). Fields: speed (float), stage (0, 1 or 2), charge (0 to 7), progress (float).
- TileMillRainmaker extends TileMill; fields duration (int), reverse (boolean). No energy.
- Item slot (InventoryRainmaker, 1 slot "items"): slot 0 accepts a rain substrate (FuelManager.rainSubstrate key) only when charge == 0 and progress == 0.0, and: if it is raining, only a reverse substrate (dissipation); if not raining, only a non-reverse substrate (iodine). Extract: none specified in the Java (no func_102008_b override: rekkit side rule, see Open questions).
- Setter of slot 0 with a substrate (func_70299_a): addCharge(substrate) if the substrate item matches (metadata).
- openGui (right-click with the held item): if the held item is a rain substrate with charge == 0 and matches: addCharge(substrate) and one is removed from the held stack. The weather check of the slot path is NOT applied here (Java quirk, kept as is in the spec: the port asks on open).
- addCharge: charge = 1; speed = substrate.speed; duration = substrate.duration; reverse = substrate.reverse; send update.
- update (TileMill.update, every server tick via updateServerSide):
  - If charge <= 0: if stage > 0 progress += speed. progress > 0.5: stage = 2. progress > 1.0: progress = 0, stage = 0.
  - Else (charged): progress += speed; if stage <= 0: stage = 1. If progress > 0.5 and stage == 1: stage = 2; if charge < 7: charge++ (one per half cycle). If progress > 1.0: progress = 0, stage = 0; if charge >= 7: activate().
  - Cycle length is 1 / speed ticks (100 ticks at 0.01, about 13 ticks at 0.075). Charging takes about 6 full cycles after addCharge (charge 1 to 7).
- activate (server side only changes the world; client only draws): if reverse: world.setRaining(false). Else world.setRaining(true) and world.setRainTime(duration). Then charge = 0, duration = 0, reverse = false, sendNetworkUpdate. Client: thunder sound and four explosion particles.
- Substance table (values from map_core, read here for the effect): iodine charge (non-reverse): sets rain on for its duration (10000 ticks) at speed 0.01. Dissipation charge (reverse): stops rain at speed 0.075; its duration is stored but not used by the reverse branch.
- Saved: NBT: Charge, Progress, Stage, Duration, Reverse (plus TileMill's own fields); writeData/readData.
- No GUI of its own beyond openGui; TileMill getGui/getContainer: the rainmaker's getGui and getContainer (TileMillRainmaker 105-112) open the inventory (not read; standard slot container).

### machines_b: Recipe managers (matching rules)
- Fermenter (FermenterRecipeManager): see Fermenter. Recipes and fluids as map_core.
- Moistener (MoistenerRecipeManager): findMatchingRecipe = isCraftingEquivalent(recipe resource, item). isResource (slot 11) = isIdenticalItem.
- Squeezer (SqueezerRecipeManager): canUse(stack) = isCraftingEquivalent(recipe input, stack, true, false) for any recipe input, or findMatchingContainerRecipe(stack) != null. findMatchingContainerRecipe(filled) = containerRecipes.get(FluidHelper.getEmptyContainer(filled)). findMatchingRecipe(items) = container recipe first (per stack), then the first recipe with containsSets(inputs, items, false, false) > 0. Recipes and container recipes: map_core.
- Still (StillRecipeManager): findMatchingRecipe(fluid) = null for null, else first recipe with matches; matches(recipe, fluid) = fluid.containsFluid(recipe input). Recipes: map_core.
- Raw matching flags of ItemStackUtil.containsSets and isCraftingEquivalent are rekkit_core::inventory's; the parameters' meanings here are "as the Java passes them".

## Not read
- TilePowered base (engines-powered-base): getProgressScaled, getWorkCounter, ticks and energy buffer rules, updateOnInterval.
- TileFermenter 195-201 and 127-129 of TileRaintank, TileMoistener 367-373, TileStill ctor, TileSqueezer ctor, TileMillRainmaker getGui/getContainer.
- Side rules inside TankManager and InventoryUtil.tryAddStack (its slot-range arguments on the moistener product: 10, 1, true).
- ContainerLiquidTanks, ContainerLiquidTanksSocketed base classes; GuiForestryTitled size.

## Open questions
1. Moistener product placement: tryAddPending calls InventoryUtil.tryAddStack(this, product, 10, 1, true); the target slot range is not read (stash 0-5 expected). Confirm in the ticket for the moistener.
2. Rainmaker slot 0 extraction: no canExtract override; default side rule applies. Confirm whether a substrate can be removed.
3. Still and fermenter fluid sides: the TankManager side rule decides which pipe may drain the input tank (INPUT mode). Left to rekkit_core::fluid.
4. Raintank hint text says it needs energy; the Java has no energy code (TileBase). Taken as no energy.
