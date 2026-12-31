# Forustry slice: alveary (1.7.10 Java, NEW 4.2.16.64 wins)

Source: forustry/apiculture/multiblock (AlvearyController, TileAlveary*, AlvearyMultiblockSizeLimits, MultiblockLogicAlveary), forustry/apiculture/blocks/BlockAlveary, forustry/apiculture/AlvearyBeeModifier, forustry/apiculture/inventory (InventorySwarmer, InventoryAlvearySieve, InventoryHygroregulator), gui (ContainerAlveary*, GuiAlveary*), forustry/energy/EnergyManager (consumeEnergyToDoWork, setReceiveOnly), forustry/core/multiblock (RectangularMultiblockControllerBase.isMachineWhole).

Other slices: the controller's bee logic is `bee_housing-beekeeping-logic`; the RF parts (fan, heater) use `engines-powered-base`.

Not read (named in notes, the tickets read them where they need them): TileAlveary.getGui/getContainer body, the allowsAutomation bodies of the plain, sieve and fan/heater tiles, the BlockStructure base, the liquid-tank GUI widget size, the EnumTemperature and EnumHumidity thresholds, the bee logic's multiplication of modifiers, BeeManager.inducers values, HiveDecorator.genHive.

### Alveary: structure
- One block type, 8 metas (BlockAlveary.Type): 0 plain, 1 entrance, 2 swarmer, 3 fan, 4 heater, 5 hygroregulator, 6 stabiliser, 7 sieve. Each meta has its own tile (createTileEntity): plain and entrance use TileAlvearyPlain, the rest their own class. Fan and heater both extend TileAlvearyClimatiser.
- Multiblock controller: AlvearyController (RectangularMultiblockControllerBase). Size limits (AlvearyMultiblockSizeLimits): min 27 connected parts, min 3x3x3, max 3x3x3. So the only shape is a solid 3x3x3 cube of alveary parts (27 of 27 cells).
- Layers of the cube (y=0 bottom, y=2 top; local x,z 0..2):
  - Centre cell (1,1,1): must be a Plain tile (plain or entrance). Interior rule (isGoodForInterior).
  - Top layer y=2, all 9 cells: exterior at level 2, must be a Plain tile (plain or entrance); anything else fails (isGoodForExteriorLevel).
  - Bottom layer y=0 (9 cells) and middle ring y=1 (8 cells): any alveary part, any of the 8 metas.
- Above the cube, the layer y=3 over the 3x3 footprint: all 9 cells must be wood slabs (BlockUtil.isWoodSlabBlock) in the bottom half (meta & 8 == 0). Ordered check, after the cube checks.
- Air ring: the 16 cells around the top footprint at height y=2 (the 5x5 ring, outside the 3x3) must not be opaque cubes (block.func_149662_c() false). Air, glass and the like pass.
- Build order of checks (isMachineWhole): (1) base: connected parts < 27 gives "small"; (2) base: bounding box above 3 on any axis gives "large.x/y/z", below 3 gives "small.x/y/z"; (3) base: each cell in the box: a part of another controller type gives "invalid.part" with the cell and the class name; exterior cells call isGoodForExteriorLevel, interior cells isGoodForInterior; (4) alveary: slab layer; (5) alveary: air ring.
- Messages (lang keys, the English text is in the lang file): needPlainOnTop (top layer non-plain), needPlainInterior (centre non-plain), needSlabs (slab layer missing a wood bottom slab), needSpace (air ring opaque), error.small (count) with 3 3 3, error.large.x/y/z and error.small.x/y/z with 3, error.invalid.part with the cell and "AlvearyController".
- Forms (TileAlveary.onMachineAssembled, TileAlvearyPlain.onMachineAssembled): every part re-renders and is re-set in the world. Plain tiles on the top layer that sit on an edge-middle or the top centre (x==1 or z==1 in the cube, so 5 cells: the four edge-middles and the top centre) change meta to ENTRANCE (1). Top corners stay plain. The 5 cells are still TileAlvearyPlain, so the cube stays valid.
- Breaks (TileAlveary.onMachineBroken, TileAlvearyPlain.onMachineBroken): every part re-renders; an entrance goes back to PLAIN (0). The controller's onBlockRemoved removes the part from its modifier, listener, climatiser and active sets.
- Trigger: any neighbour update on an alveary block (BlockAlveary.func_149695_a) calls getController().reassemble(). Removing one part breaks the machine; a half-removed cube is not formed (the check fails and every part is released).
- Faces when formed (block texture, BlockAlveary.func_149691_a and func_149673_e): icons 0 plain, 1 entrance, 2 bottom (used for top and bottom faces of plain, entrance, swarmer, stabiliser and sieve), 3 left and 4 right (side walls of a plain next to an entrance on the X axis, chosen by the Z neighbour), 5 swarmer off and 6 swarmer on (sides), 7 heater off and 8 heater on, 9 fan off and 10 fan on, 11 valve (hygroregulator, all sides), 12 stabiliser (sides), 13 sieve (sides). Fan, heater and hygroregulator use their icon on every face, top and bottom included. Meta 0 and 1 use the func_149691_a rule; metas 2 and up use the tile's getIcon(side).
- Multiblock entry: see features.json (multiblocks.alveary).

### Alveary: plain and entrance
- Plain (meta 0) and entrance (meta 1): no RF, no fluid, no items, no tick work (no updateServer). Each is a structure part. Their getGui/getContainer come from TileAlveary (not read; expected to open the bee housing GUI, see controller GUI).
- Automation: TileAlvearyPlain overrides allowsAutomation (42-44); the body is not read here, so the default is "no automation" pending the ticket's read.
- Trigger for the entrance: only the meta changes; the tile is the same TileAlvearyPlain.

### Alveary: swarmer (meta 2)
- Tile TileAlvearySwarmer (ISidedInventory, IActivatable). Inventory InventorySwarmer: 4 slots (0..3), canSlotAccept only when the stack is a key of BeeManager.inducers. Gui slots (ContainerAlvearySwarmer, player inventory at 8,87): slot 0 at (79,52), slot 1 at (100,39), slot 2 at (58,39), slot 3 at (79,26), all SlotFiltered (inducers). No gauge. Automation allowed (allowsAutomation true); sides via the inventory adapter (default, not read).
- Queen source: getPrincessStack = the controller's bee inventory queen (getBeeInventory().getQueen()), only if BeeManager.beeRoot.isMated(queen). The queen is not consumed.
- updateServer(tickCount), run by the controller every tick:
  1. If pendingSpawns is non-empty: active = true; if tickCount % 1000 == 0, trySpawnSwarm(). Else active = false.
  2. If tickCount % 500 == 0 and a mated queen exists: consumeInducerAndGetChance() takes one inducer from the first slot holding a BeeManager.inducers key (decrements the slot by 1) and returns its chance value (per 1000); no inducer means chance 0 and nothing happens. The inducer is used even when the roll fails. If nextInt(1000) < chance: copy the queen's bee (getMember), setIsNatural(false) (an ignoble princess), and push its princess stack onto pendingSpawns.
  3. trySpawnSwarm: peek the top of pendingSpawns, build a HiveDescriptionSwarmer and a Hive, pick a random chunk within 40 blocks of the swarmer in x and z, and call HiveDecorator.genHive. On success pop the stack; on failure it stays queued and the next attempt is 1000 ticks later.
- Output of the process: an ignoble princess (natural=false) goes into the world as a hive/swarm, never into an item slot. Nothing is stored in the swarmer's own slots except the inducers.
- No RF, no fluid. Active texture: sides 6 while active, 5 while idle; top and bottom 2.
- Save (func_145841_b): "Active" flag and "PendingSpawns" list (entries with "Slot" byte and the stack).

### Alveary: fan and heater (meta 3 and 4)
- Both extend TileAlvearyClimatiser; they differ only in their definition (below). Energy: EnergyManager(capacity 1000, max 2000), receive-only (setReceiveOnly), from any side (side rules in the energy manager, not read). No items, no fluids, no gui of their own (inherit TileAlveary's).
- Per controller tick (changeClimate): if workingTime < 20 and the buffer has 50 RF (consumeEnergyToDoWork(1, 50): 50 RF per call), workingTime += 5. Then if workingTime > 0: workingTime--, and the climate changes by the definition's amount for this tick. setActive(workingTime > 0).
- Steady state: 50 RF every 5 ticks, 10 RF per tick average; the first 4 ticks after start use 50 RF each tick (the counter builds up to 24 ticks banked, 20 to 24 range).
- Fan definition: change -0.01 per tick on temperature, bounds: floor 0.05 (boundaryDown), ceiling 2.5 (boundaryUp). Icons off 9, on 10.
- Heater definition: change +0.01 per tick, bounds: floor 0.0, ceiling 2.5. Icons off 7, on 8.
- Bounds: the controller clamps each change so biome temperature plus the total change stays between the floor and the ceiling (addTemperatureChange, below).
- Save: EnergyManager NBT and "Heating" (workingTime).

### Alveary: hygroregulator (meta 5)
- Tile TileAlvearyHygroregulator (IFluidHandler, IInventory). Tank FilteredTank 10000 mB, accepts water, lava and liquid ice only (TankManager). Input slot 0 (InventoryHygroregulator: accepts a container only when the tank accepts its fluid); gui slot 0 at (56,38), SlotFiltered; the gauge is a TankWidget at (104,17) on tank 0 (widget size not read). Player inventory at 8,84. Automation allowed; fill goes through the tank manager.
- Recipes (in order water, lava, ice; matched by isFluidEqual): water: transferTime 1 tick per mB, humidity +0.01, temperature -0.005 per tick; lava: 10 ticks per mB, humidity -0.01, temperature +0.005; liquid ice: 10 ticks per mB, humidity +0.02, temperature -0.01.
- changeClimate, per controller tick: if transferTime <= 0 and the tank holds fluid: currentRecipe = recipe for the tank's fluid; if a recipe exists, drain its 1 mB and set transferTime = recipe.transferTime. If transferTime > 0: transferTime--, and with a current recipe add its humidity change (bounds 0 and 1) and its temperature change (bounds 0 and 2); with no recipe set transferTime = 0. Every 20 ticks FluidHelper.drainContainers on the container slot.
- Consumption: water 1 mB per tick (full speed); lava and ice 0.1 mB per tick each.
- Gauge: the tank gauge (TankWidget at 104,17 for tank 0). No progress gauge.
- Save: tank NBT, "TransferTime", "CurrentLiquid" (the recipe's liquid when a recipe is current).

### Alveary: stabiliser (meta 6)
- Tile TileAlvearyStabiliser: a bee modifier (AlvearyStabiliserBeeModifier): getMutationModifier returns 0.0 for every mutation chance in this alveary. The bee logic (bee_housing slice) multiplies the housing's modifiers into the mutation chance, so 0.0 stops mutation in a formed alveary (confirm the multiplication in that slice).
- No RF, fluid, items, gui of its own, no tick work. Icons: 12 on sides, 2 on top and bottom.

### Alveary: sieve (meta 7)
- Tile TileAlvearySieve, inventory InventoryAlvearySieve (5 slots). Slots 0..3 hold the pollen (SlotOutput in ContainerAlvearySieve at (94,52), (115,39), (73,39), (94,26)); slot 4 is the woven silk (SlotFiltered at (43,39); canSlotAccept only woven silk). Player inventory at 8,87. Gui texture sieve.png. No gauge.
- Bee listener (AlvearySieveBeeListener.onPollenRetrieved): if canStorePollen (silk in slot 4 and at least one empty slot in 0..3), the pollen stack goes into the first empty pollen slot and the listener returns true; otherwise it returns false and the pollen is not stored.
- Pickup rules (onPickupFromSlot): taking a pollen (slots 0..3) clears the silk in slot 4 (the silk is used up); taking the silk clears all four pollen slots.
- No RF, fluid, tick work. Icon: 13 on sides, 2 on top and bottom.

### Alveary: climate sums
- Each controller tick, in order: (1) active components update (swarmers); (2) beekeeping logic canWork and doWork (bee slice); (3) every climatiser's changeClimate, in set order (fans, heaters, hygroregulators), each adding its change; (4) tempChange and humidChange are equalised: each is multiplied by 0.95, and set to 0 when within plus or minus 0.001.
- addTemperatureChange(change, floor, ceiling): tempChange += change; tempChange = max(floor - T, tempChange); tempChange = min(ceiling - T, tempChange), where T is the biome temperature at the controller's coordinates. So biome temperature plus tempChange stays within [floor, ceiling] after each add.
- addHumidityChange(change, floor, ceiling): the same with humidity (biome rainfall, field_76751_G) and humidChange.
- Exact values: temperature = biome temperature at the reference coordinate + tempChange; humidity = biome rainfall + humidChange. getTemperature returns HELLISH if the bee modifier is hellish or the biome is hellish and tempChange >= 0; otherwise EnumTemperature.getFromValue (thresholds not read). getHumidity uses EnumHumidity.getFromValue (thresholds not read).
- Fade: with no source, each tick multiplies the change by 0.95 (about 13 ticks to halve). From 0.01 to 0.001 takes about 45 ticks.
- Limits in one line: temperature change is kept between floor and ceiling of each source (fan 0.05 to 2.5, heater 0 to 2.5, hygroregulator 0 to 2 by its own bounds); humidity between 0 and 1 for hygroregulator changes.
- Hygroregulator water drives humidity up and cools; lava warms and dries; ice humidifies strongly and cools.

### Alveary: bee changes
- AlvearyBeeModifier, added in the controller's constructor: getTerritoryModifier returns 2.0 for every bee housed in a formed alveary (territory doubled).
- Stabiliser: mutation modifier 0.0 (see stabiliser).
- Hellish and temperature/humidity: through the controller's getTemperature/getHumidity (above).
- Bees' production and breeding run through the bee logic (bee_housing slice). The alveary's bee inventory is InventoryBeeHousing with 9 slots (queen, drones, frames) and the controller's beekeepingLogic (bee slice).
- Swarmer effect: ignoble princess (natural=false) into a swarm; see the swarmer section.

### Alveary: controller GUI
- GuiAlveary (controller UI, ContainerAlveary: bee slots through ContainerBeeHelper.addSlots at player inventory 8,108). Only the health meter is drawn here: at (guiLeft+20, guiTop+37), 4 px wide, height getHealthScaled(46) out of 46, drawn from the bottom up (y+46-height), texture x = 176 + tank-level-scaled 16 (EnumTankLevel.rateTankLevel of getHealthScaled(100)), y 0. Its value is the controller's getHealthScaled (the bee logic, not read).

### Alveary: persistence
- Controller: "TempChange", "HumidChange" floats, the bee logic and bee inventory (bee slice).
- Fan and heater: EnergyManager NBT, "Heating". Hygroregulator: tank, "TransferTime", "CurrentLiquid". Swarmer: "Active", "PendingSpawns". Plain, entrance, stabiliser, sieve: TileAlveary base only (the sieve's inventory through its adapter).
