# Forustry slice machines_a: bottler, carpenter, centrifuge, thermionic fabricator

Java (NEW, forestry_1.7.10-4.2.16.64): forustry/factory/tiles/TileBottler, TileCarpenter, TileCentrifuge, TileFabricator;
forustry/factory/inventory/Inventory{Bottler,Carpenter,Centrifuge,Fabricator}; forustry/factory/gui/{Gui,Container}{Bottler,Carpenter,Centrifuge,Fabricator};
forustry/factory/recipes/{Bottler,Carpenter,Centrifuge,Fabricator,FabricatorSmelting}Recipe(Manager); forustry/core/fluids/FluidHelper (fillContainers, drainContainers).
Recipe tables are in planning/mods/forestry.parts/map_core.md (section "Core recipes", sub-lists "Factory crafting"); not repeated here.
TilePowered (base class: energy buffer, work cycle timing, error codes) belongs to the slice `engines`, ticket key `engines-powered-base`.

Energy numbers below are the Java's units; the port reads them as RF 1:1 unless the engines slice says otherwise.
"Level" = a gauge that holds state (store) or a fraction of a cycle (progress); "target" = a marker, not a store.

### machines_a: Bottler

Block: BlockFactoryTesrType meta 0 (TESR). Tile: TileBottler extends TilePowered, ctor `TilePowered("bottler", 1100, 4000)`, no per-cycle energy in the ctor.

Tank: resourceTank StandardTank(10000), no fluid filter (any fluid). TankManager holds only this tank. fill/drain/canFill/canDrain/getTankInfo delegate to the TankManager; no side check in this class (any side).

Slots (InventoryBottler, 3 slots, "Items"):
- 0 empty can input, SlotFiltered at (116,19): accepts FluidHelper.isFillableContainer(stack). Insert only.
- 1 output, SlotOutput at (116,55): insert refused; extract only (canExtractItem true for slot 1 only, any side).
- 2 full can input, SlotFiltered at (26,38): accepts a container whose FluidHelper.getFluidStackInContainer is non-null and whose fluid is registered. Insert only.
- Player inventory at (8,84) (ContainerLiquidTanks).

Sides: insert slot 0 and slot 2 (rules above) from every side; extract slot 1 from every side. Fluid in/out on every side through the tank.

Gauges (GuiBottler, texture bottler.png):
- Tank: TankWidget at (53,17), tank index 0 (the resource tank). Level, stores fluid.
- Progress: drawn at GUI (80,39), texture (176,74), size 24 x 16 with width = progress = getProgressScaled(24). Grows left to right. Progress of the work cycle.

Process (updateServerSide, server only):
1. super.updateServerSide() (TilePowered: energy, cycles; see engines-powered-base).
2. Every 20 ticks (updateOnInterval(20)): FluidHelper.drainContainers(tank, this, 2): a full can in slot 2 is emptied into the tank in place (the empty can stays in slot 2; canEmpty / waxCapsuleEmpty / refractoryEmpty items are removed). Nothing happens if the tank takes none of it.

Recipe (checkRecipe, runs from hasWork and on NBT load): no recipe table. Recipe = BottlerRecipe.getRecipe(tank fluid, slot 0 can): FluidHelper.getFilledContainer(tank fluid, empty can) gives the filled item; input = the fluid inside it. Null if the tank is empty, slot 0 is empty or no filled item exists.
- Kept while it still matches: matches(emptyCan, resource) = slot 0 item equals recipe.empty (isItemEqual), and (the can is an IFluidContainerItem, or the tank contains recipe.input). Java quirk: for IFluidContainerItem cans the fluid is not rechecked, so a stale recipe can stay after the tank changes fluid.
- On a new recipe only (not each tick): fillAmount = min(recipe.input.amount, tank amount); fillTime = fillAmount/1000 x viscMult, viscMult = ((viscosity/1000) - 1)/20 + 1 (viscosity from the fluid in the tank); ticks per work cycle = round(fillTime x 5); energy per work cycle = round(fillTime x 1000). Fixed at the moment of the match (later tank level changes do not recompute).
- Constants TICKS_PER_RECIPE_TIME 5 and ENERGY_PER_RECIPE_TIME 1000 are the base of that formula; a full 1000 mB container of a viscosity-1000 fluid is 5 ticks, 1000 energy.

hasWork (each tick): checkRecipe; no recipe gives NO_FLUID; otherwise FluidHelper.fillContainers(tank, this, 0, 1, recipe fluid, doFill=false). Status NO_FLUID sets NO_RESOURCE_LIQUID; NO_SPACE sets NO_SPACE_INVENTORY; work only on SUCCESS. INVALID_INPUT (no can in slot 0) is not an error and not work.

workCycle: fillContainers(tank, this, 0, 1, recipe fluid, doFill=true), returns true on SUCCESS.
fillContainers body (FluidHelper:97-160): fillAmount = the container's capacity (IFluidContainerItem: min(1000, capacity)); canDrain = tank drain of that amount without doing it; nothing drained gives NO_FLUID; filled = the container with the drained fluid; if the container is now full (amount >= capacity) it moves to slot 1 (slot 1 full or a different item gives NO_SPACE), and one can leaves slot 0; if it is only partly full it replaces slot 0 in place (partial fill accepted), but a slot 0 stack larger than 1 gives NO_SPACE.

Input run-out: tank without the recipe fluid or with less than the full container: NO_RESOURCE_LIQUID (no fill) or a partial fill (see above). Slot 0 empty: no recipe, NO_RESOURCE_LIQUID.
Output full: slot 1 full or holds another item: NO_SPACE_INVENTORY, the full can waits in slot 0, nothing is drained.
Store full (tank 10000): the tank refuses more fluid from outside; the bottler itself sets no error and keeps working on its stock.

Saved: tankManager (tank contents). currentRecipe is not saved; rebuilt by checkRecipe on load (func_145839_a). Items saved by the base inventory.

### machines_a: Carpenter

Block: BlockFactoryTesrType meta 1 (TESR). Tile: TileCarpenter extends TilePowered, ctor `TilePowered("carpenter", 1100, 4000)`, setEnergyPerWorkCycle(2040) (default until a recipe matches).

Tank: resourceTank FilteredTank(10000, CarpenterRecipeManager.getRecipeFluids()): accepts only fluids used by some carpenter recipe (the set of recipe liquids). Any side through the TankManager.

Slots (InventoryCarpenter, 30 slots, "Items"):
- 9 box, SlotFiltered at (83,20): accepts CarpenterRecipeManager.isBox (identical to some recipe's box). Insert only from sides.
- 10 product, SlotOutput at (120,56): insert refused; extract only (canExtractItem slot 10, any side).
- 11 fluid can, SlotFiltered at (120,20): accepts a container whose fluid the tank accepts (tank.accepts(fluid)). Insert only.
- 12-29 storage, 2 rows of 9 at (8+k*18, 90+i*18) (player-style rows; k 0-8, i 0-1): accepts anything that is neither slot-11 nor slot-9 stock. Ingredients are kept here.
- Ghost crafting grid: 3x3 visible cells, SlotCraftMatrix at (10+k*18, 20+l*18), cells 0-8 (cell index k+3l). craftingInventory is InventoryGhostCrafting(this, 10); cell 9 is not shown in the container and not used by the Java here (not found what it is for). Ghost cells hold copies of what the player set, not real items: the real items come from slots 12-29.
- Craft preview: craftPreviewInventory slot 0, SlotLocked at (80,51): display only; sent to the client (PacketItemStackDisplay) when it changes.
- Player inventory at (8,136) (ContainerLiquidTanks).

Sides: insert slots 9, 11 and 12-29 (by the rules above) from every side; extract slot 10 from every side.

Gauges (GuiCarpenter, carpenter.png, GUI height 218):
- Tank: TankWidget at (150,17), tank index 0. Level, stores fluid.
- Progress: drawn at GUI (98, 51+16-p), texture (176, 76-p), size 4 x p, p = getProgressScaled(16). Grows upward, bottom at y 67. Progress of the cycle.

Recipe (checkRecipe, server only; runs from hasWork every 20 ticks and from the container when the grid changes):
- Kept while matches(recipe, tank fluid, slot 9 box, ghost grid) holds. matches: recipe non-null; recipe liquid null, or tank contains the recipe liquid (fluid type only, no amount); recipe box null, or the box slot is crafting-equivalent to the recipe box; and the ghost grid matches the recipe's shaped grid (RecipeUtil.matches).
- Otherwise findMatchingRecipe: first recipe in the set (HashSet order, not defined) that matches.
- On a new recipe: ticks per work cycle = packagingTime; energy per work cycle = packagingTime x 204. Preview slot 0 = the recipe's crafting result (copy of getCraftingGridRecipe result); no recipe clears it.

updateServerSide: super (TilePowered); every 20 ticks drainContainers(tank, this, 11): fluid can in slot 11 emptied into the tank in place.

hasWork (each tick): if updateOnInterval(20), checkRecipe. No recipe: NO_RECIPE, no work. Then: removeLiquidResources(false) false gives NO_RESOURCE_LIQUID; removeItemResources(false) false gives NO_RESOURCE_INVENTORY; tryAddStack(slot 10, 1 item, doAdd=false) false gives NO_SPACE_INVENTORY. Work only when all pass.

workCycle (one craft):
1. removeLiquidResources(true): if the recipe has a liquid: canDrain, then drain liquid.amount from the tank (false if not enough, no work).
2. removeItemResources(true): if the recipe has a box: slot 9 needs at least one, and one is removed. Then removeSets(storage 12-29, ghost cells 0-8, owner player, doRemove=true); false if any ingredient is missing.
3. Add the recipe's crafting result to slot 10 (tryAddStack, 1 item). The return value is not checked in workCycle: the room check is only in hasWork, so the port must check room before it consumes.

Input run-out: no liquid (NO_RESOURCE_LIQUID), no box or a missing ingredient (NO_RESOURCE_INVENTORY); no work, nothing taken.
Output full: slot 10 cannot take the product (NO_SPACE_INVENTORY); no work, nothing taken.
Store full (tank 10000): the tank refuses more; no error, keeps working on its stock.

Saved: tankManager (tank), craftingInventory (ghost grid, writeToNBT). Items by the base inventory. Preview and currentRecipe are not saved (rebuilt by checkRecipe).

### machines_a: Centrifuge

Block: BlockFactoryTesrType meta 2 (TESR). Tile: TileCentrifuge extends TilePowered, ctor `TilePowered("centrifuge", 800, 5000)`. Implements ISocketable and ISidedInventory. Constants TICKS_PER_RECIPE_TIME 1, ENERGY_PER_RECIPE_TIME 160; ENERGY_PER_WORK_CYCLE 3200 (default until a recipe matches).

No tank.

Slots (InventoryCentrifuge, 10 slots, "Items"):
- 0 input, SlotFiltered at (30,37): accepts a stack that CentrifugeRecipeManager.findMatchingRecipe matches (crafting-equivalent to a recipe input). Insert only.
- 1-9 outputs, SlotOutput at (98+k*18, 19+l*18), k 0-2, l 0-2 (x 98/116/134, y 19/37/55): extract only (canExtractItem slots 1-9, any side).
- Circuit socket: sockets = InventoryAdapter(1, "sockets"), separate from the 10 slots, not part of the sided rules. One socket, type CircuitSocketType.MACHINE. SocketWidget at (71,37), index 0.
- Player inventory at (8,84) (ContainerSocketed).

Sides: insert slot 0 from every side (recipe match rule); extract slots 1-9 from every side. Sockets not exposed to sides.

Circuit sockets (setSocket(slot, stack)): accepts null or a chipset only (ChipsetManager.circuitRegistry.isChipset). Replacing or removing a chipset calls its onRemoval(this) first; inserting calls onInsertion(this). getSocketCount = 1. Effects of the chipset itself are the circuits slice's, not read here.

Gauges (GuiCentrifuge, centrifugesocket.png):
- Progress: drawn at GUI (58, 36+17-p), texture (176, 17-p), size 4 x p, p = getProgressScaled(16). Grows upward, bottom at y 53.

Recipe (checkRecipe, from hasWork every tick): recipe = CentrifugeRecipeManager.findMatchingRecipe(slot 0). When it changes: ticks per work cycle = processingTime; energy per work cycle = processingTime x 160. The recipe is per item: one input item gives one cycle's products.

Products (CentrifugeRecipe.getProducts(world random)): for each (product, probability) in the recipe's outputs, in map order: probability >= 1 gives the product; otherwise one random.nextFloat() per entry, the product if the roll is below the probability. Each entry rolls once per cycle, independently. Copy of the product stack.

workCycle (returns true when an input was consumed):
1. tryAddPending(): if the pending list has a head product, it is placed into slots 1-9 (tryAddStack(1, 9), doAdd). If placed, workCycle returns false (this cycle only placed a product, no input used).
2. If pending products remain (no room), return false.
3. No recipe: return false.
4. Roll products, add them to the pending list (a Java Stack), remove one input from slot 0, tryAddPending again (may place the first one), return true.

hasWork: checkRecipe; true only when slot 0 is non-empty. Error NO_RESOURCE when empty. Pending products are placed only inside workCycle, so with an empty slot 0 they wait (Java behaviour; see open questions).
Output full: tryAddPending fails, NO_SPACE_INVENTORY, the pending list keeps the product, nothing is consumed.
Input run-out: slot 0 empty, NO_RESOURCE, no work.
No store: no tank; the energy store is the TilePowered buffer (engines slice).

Saved: sockets (writeToNBT), and PendingProducts list (each entry: byte Slot index, stack). currentRecipe not saved (rebuilt by checkRecipe). Items by the base inventory.

### machines_a: Thermionic fabricator

Block: BlockFactoryPlainType meta 0 (plain model, faces set in preInit). Tile: TileFabricator extends TilePowered, ctor `TilePowered("fabricator", 1100, 3300)`, setEnergyPerWorkCycle(200). Ticks per work cycle not set in this class (TilePowered default, engines slice). Implements ISidedInventory, ILiquidTankTile, IFluidHandler, ISlotPickupWatcher.

Constants: MAX_HEAT 5000.

Tank: moltenTank FilteredTank(8000, Fluids.GLASS) (molten glass, the fluid of fluid_glass in map_core), tankMode INTERNAL. Only the smelting step fills it. Whether pipes may fill/drain it depends on the StandardTank INTERNAL mode, not read here (open question).

Slots (InventoryFabricator, 30 slots):
- 0 metal input, SlotFiltered at (26,21): accepts an item that findMatchingSmelting matches. Insert only.
- 1 plan, SlotFiltered at (139,17): accepts FabricatorRecipeManager.isPlan (identical item to any recipe plan). Insert only.
- 2 result, SlotOutput at (139,53): insert refused; extract only (slot 2, any side).
- 12-29 storage, 2 rows of 9 at (8+k*18, 84+i*18): accepts any stack that is not a plan and not a smeltable metal. Ingredients kept here.
- Ghost crafting grid: 3x3 SlotCraftMatrix at (67+k*18, 17+l*18), InventoryGhostCrafting(this, 9), cells 0-8 (cell index k+3l). Ghost cells as in the carpenter.
- ReservoirWidget at (26,48), tank index 0 (the molten tank).
- Player inventory at (8,129) (ContainerLiquidTanks).

Sides: insert slot 0, slot 1 and slots 12-29 (rules above) from every side; extract slot 2 from every side.

Gauges (GuiFabricator, fabricator.png, GUI height 211):
- Heat (level, stores heat 0-5000): drawn when h > 0, at GUI (55, 17+52-h), texture (192, 52-h), size 4 x h, h = heat x 52 / 5000 (integer, getHeatScaled(52)). Grows upward, bottom at y 69.
- Melting point (target marker, not a store): drawn when m > 0, at GUI (52, 15+52-m), texture (196, 0), size 10 x 5, m = getMeltingPoint() x 52 / 5000 (getMeltingPointScaled(52)). Marks the melting point of the metal in slot 0 (or of the molten tank's last melt). Bottom at y 67.
- Reservoir: ReservoirWidget at (26,48), molten tank index 0.

getMeltingPoint(): if slot 0 is non-empty: the smelting recipe's melting point, or 0 if none; else if molten amount > 0: the stored meltingPoint field; else 0.

updateServerSide (each tick, server, after super):
1. If the molten tank is not full: trySmelting. Slot 0 item with a smelting recipe whose meltingPoint <= heat, and moltenTank.canFill(recipe product): remove one item from slot 0, fill the product (recipe product amount) into the tank, set the stored meltingPoint = recipe meltingPoint. Heat only gates it; no other check.
2. If the molten tank is not empty and heat < getMeltingPoint() - 100: drain 5 mB from the molten tank (lost; the molten glass cools away).
3. Heat cooling: heat > 2500 gives heat -= 2; else heat > 0 gives heat -= 1.

workCycle (returns true always, so a cycle is always counted):
1. heat += 100, capped at 5000.
2. craftResult().

Heat rises only through workCycle; cycles run while hasWork is true.

Recipe (FabricatorRecipeManager.findMatchingRecipe(plan, ghost grid)): first recipe whose plan is null or crafting-equivalent to slot 1, and whose ingredients match the 3x3 ghost grid by RecipeUtil.matches(ingredients, width, height, grid). HashSet order, first match wins. getRecipe() (used by craftResult and getResult): returns null when the molten tank has a different fluid than the recipe liquid (liquid non-null and not containsFluid(recipe liquid)). Java hazard: getRecipe calls recipe.getLiquid() even when the recipe is null, so a null recipe with molten glass in the tank throws; the port must guard this.

hasWork (each tick): recipe = findMatchingRecipe(slot 1, ghost grid). No recipe: NO_RECIPE, returns false. Recipe: NO_RESOURCE_INVENTORY if removeFromInventory(grid, null, doRemove=false) fails; NO_RESOURCE_LIQUID if moltenTank.canDrain(recipe liquid) fails. Returns true whenever a recipe matches, even when the items or the liquid are missing (the Java keeps working: it heats and spends energy). Open question.

craftResult (inside each work cycle):
1. myRecipe = getRecipe(); null stops.
2. result = getResult() (recipe output copy). Needs result non-null and slot 2 empty (no output = no craft; the slot 2 check does not stop hasWork).
3. removeFromInventory(grid 9 cells, doRemove=false) must pass (ingredients in 12-29) and moltenTank.canDrain(recipe liquid); then removeFromInventory(grid, doRemove=true) (ingredients taken from 12-29; removeSets with the owner player not used for the grid), moltenTank drains recipe liquid amount, plan slot 1: if the plan item is an ICraftingPlan, it becomes planUsed(plan, result) (may be null: the plan is consumed), slot 2 = result.

Metal run-out: slot 0 empty: no smelting, nothing melts; the molten tank drains only by cooling.
Molten run-out: canDrain fails: NO_RESOURCE_LIQUID; no craft; heat still rises.
Ingredients run-out: NO_RESOURCE_INVENTORY; no craft; heat still rises.
Output full: slot 2 holds a result: craft skipped (no error set); heat still rises.
Store full (8000 mB molten): no smelting (trySmelting skipped when full); the metal waits in slot 0.

Saved: Heat (int), tankManager (molten tank), ghost grid (craftingInventory). NOT saved: meltingPoint (after reload it reads 0 until the next smelt; getMeltingPoint then reports 0 for a non-empty tank). Items by the base inventory. The client gets heat (GUI net id 0) and meltingPoint (net id 1) through getGUINetworkData / sendGUINetworkData.

### machines_a: Recipe managers (matching rules only; tables in map_core)

- Carpenter (CarpenterRecipeManager, static set): addRecipe(time, liquid, box, product, materials) (liquid and box may be null). isBox(stack) = identical item to any recipe box. getRecipeFluids() = the liquids of all recipes (feeds the tank filter). Matching rule in "machines_a: Carpenter".
- Centrifuge (CentrifugeRecipeManager, static set): addRecipe(timePerItem, input, map product->probability). findMatchingRecipe(stack): first recipe whose input is ItemStackUtil.isCraftingEquivalent to the stack (wildcard rules of that helper not read). Recipe holds processingTime, input, outputs.
- Fabricator (FabricatorRecipeManager): recipes hold plan (may be null), liquid (FluidStack), ingredients 3x3 shaped with width/height, crafting output. isPlan = isIdenticalItem to any plan. findMatchingRecipe(plan, grid) as in the fabricator section.
- Fabricator smelting (FabricatorSmeltingRecipeManager): FabricatorSmeltingRecipe(resource, molten FluidStack, meltingPoint). findMatchingSmelting(stack) = first recipe with isCraftingEquivalent(resource, stack). Null for null input. Smelting table in map_core ("Fabricator smelting").
- Bottler: no table. Recipe derived from FluidHelper.getFilledContainer(tank fluid, empty can) as above.
- Recipe managers keep sets in HashSet order: where two recipes match, the first one iterated wins; not defined by the Java (port: keep the recipe list order from the content file).
