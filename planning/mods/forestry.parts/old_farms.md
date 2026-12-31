# Forestry 1.4.7 slice: old_farms (with old_crops)

Version 1.4.7 only (assets/decompiled/forestry). Obfuscated names are not translated here: `amq` = Block, `up` = Item, `ur` = ItemStack, `yc` = World, `la` = IInventory, `qx` = EntityPlayer. Where a meaning is worked out from use, it says so. Block and item ids come from the 26.4.1 port's `minecraft:` names only where the meaning is certain; otherwise "not pinned".

Covers: the planter machines (planters/, gadgets/BlockPlanter, TilePlanter), the harvester machines (harvesters/, gadgets/BlockHarvester, TileHarvester), the crop providers and crop entities (providers/), the planter and harvester GUIs and containers (gui/), PackagesCultivation (energy and recipes of the planter and harvester packages), and the Apiarist's propolis pipe (pipes/). Not covered (other slices own them or no map id exists): farming/ (farm multiblock, farm_logic_*), MillGrower/MillForester/MillTreetap as machines (no map id, see H11), the sapling blocks (BlockSaplings, BlockGermling, BlockFirSapling), WorldGenFirTrees, WorldGenRubberTrees, Overgrowth*, PackagesCultivation's forester and treetap packages, CropProviderRubber (IC2 plugin, not in this slice), CropProviders (the lists per machine, not in this slice).

## Shared facts

- Server only: every planter and harvester `doWork` returns false when `Proxies.common.isSimulating` is false.
- Each machine is a `TileMachine` (TilePlanter, TileHarvester) with a `MachinePackage` from `GadgetManager.getPlanterPackage(meta)` / `getHarvesterPackage(meta)`. Registration (PluginForestryCultivation.java:69-79): planter meta 0 Arboretum, 1 Farm, 2 Rubber plantation, 3 Pumpkin farm; harvester meta 0 Logger, 1 Combine, 2 Rubber harvester, 3 Pumpkin harvester. The rest of the meta list is in PluginForestryCultivation.java after line 79 (not read).
- Rubber planter and rubber harvester: `doWork` returns false unless IC2 is loaded (PluginIC2). Without IC2 they do nothing.
- Throttles come from Config (`planterThrottle`, `harvesterThrottle`, `planterSideSensitive`, `harvesterSideSensitive`, `applePickup`, `craftingFarmsEnabled`); the values are not in this slice.
- Items placed by the player are handled by the machine's `addItem`/`extractItem`/`getStartInventorySide` (see H1, H2).
- Sides: Forge direction 0 = DOWN, 1 = UP, 2 = NORTH, 3 = SOUTH, 4 = WEST, 5 = EAST.

### Old farms: planter rule

Shared by all seven planters (`old_farms-planter-base`, mods/forestry/src/farm/planter.rs). Planter.java:21-653, base class `Planter extends Machine`.

Inventory: 12 slots (`new TileInventoryAdapter(tile, 12, "Items")`):
- slots 0-3: soil (`SLOT_SOIL_1 = 0`, 4 slots). `addItem` puts a stack into 0-3 when `stack.a(validSoil)`.
- slots 4-7: germlings (`SLOT_GERMLING_1 = 4`, 4 slots). `addItem` puts a stack into 4-7 when `hasGermlingBySeed(stack)`.
- slots 8-11: disposal (`SLOT_WASTE_1 = 8`, 4 slots): waste and products. Only `extractItem` takes from these (one `validDisposal` item per call, and only when the slot holds one).
- Stack size 64 per slot in the fuel/resource sums (`hasFuelMin`/`hasResourcesMin` use `max += 64`).

Sides (`getStartInventorySide(side)`, `getSizeInventorySide` returns 4 for every side): DOWN starts at slot 0 (soil), UP starts at slot 4 (germlings), the four horizontal sides start at slot 8 (disposal). Each side exposes 4 slots.

Energy: the planter's `MachinePackage.energyConfig = energyConfigDefaultPlanter`: latency 500, min energy received 10, max energy received 30 (each times the game-mode energy demand modifier), min activation 30, buffer (maxEnergy) 500. Unit as written in Java: MJ. At 1 MJ = 10 RF: intake 100-300 RF per receive, activation at 300 RF, buffer 5000 RF. Latency is written as 500 without a unit in this file. The planter's `doWork` spends no energy itself; the energy gate sits in TileMachine and Machine.java (not in this slice). Its "fuel" is the soil stock (`hasFuelMin` counts slots 0-3) and its "resources" are the germling stock (`hasResourcesMin` counts slots 4-7). Machine's base returns false for both.

Work cycle, one `doWork` call (order is the Java order):
1. If not simulating, return false.
2. Create the construction templates once: arboretum site (from `site`, `siteOffset`), soil and water (from `soil`, `soilOffset`, the same template for both), plantation (from `plantation`, `plantationOffset`). Each is a `StructureConstruction` walked cell by cell.
3. If not `isCleared`: `clearArea()` walks the site template; each non-air block that is not in `GlobalManager.holyBlockIds` is set to air and its drops are spawned as items. It sets `isCleared` when the walk finishes. Return true (the cycle ends here).
4. `maintainWater()`: finds the first water-template cell (the water marker id `amq.E`) whose four horizontal neighbours are all ground or waste blocks. Sets it to water (`waterBlock`). One block per cycle.
5. `if (!maintainSoil() && maintainVegetation())`: `maintainSoil()` first. It walks the soil template (at most `planterThrottle` cells per cycle) for a cell whose template id is the ground id `validGround`, whose current block is not ground, and whose block above is air or `amq.aV`. If the current block is `validWaste` (or gravel when the waste is dirt), `collectSand` clears it and adds `validDisposal` to a disposal slot. Then `fillBlock` places `validGround` at that cell and takes one `validSoil` from the soil slots (`decrSoilStack`). If `fillBlock` succeeds, the cycle ends. If no soil was filled, `maintainVegetation()` walks the plantation template (throttled) for a cell marked with the vanilla sapling id `amq.B`; `plantSapling` then tries every germling slot in order with `provider.doPlant`, and takes one germling on success. One planting per cycle.
6. `dumpStash()`: if BuildCraft pipes touch the planter (`BlockUtil.getPipeDirections`), disposal slots 8-11 go to the pipes through `dumpToPipe`: items go to the horizontal pipe sides only when `planterSideSensitive` is on, otherwise to every pipe side. If no pipe touches, they go to adjacent inventories (`dumpToInventory`), which skips another TilePlanter and stacks into free or matching slots up to the target's max.

Full output: when every disposal slot holds a stack and no stack can be dumped, nothing else happens; `updateServerSide` (every 200 ticks: `getTotalWorldTime % 200 == 0`, it checks `G() % 20 * 10`) sets the error state to NORESOURCE when soil (or germlings, if `requiresGermling`) is empty, to NODISPOSAL when `getFreeDisposalSlot() < 0` (no free disposal slot), and OK otherwise. The planter stops when a full disposal row blocks `collectSand` (`slot < 0` skips the add).

Stops: no soil for the next cell (`fillBlock` returns false, no decrement), no free disposal slot (`collectSand` skips the item and the cell is still cleared), no germling for `maintainVegetation`, the whole template finished (`isUnbroken` set).

Saved (`writeToNBT`): `IsCleared`, `IsBuilt` (= isUnbroken), the inventory (12 slots), and the three construction templates (`TemplateArboretum`, `TemplateSoil`, `TemplatePlantation`), each one compound. `readFromNBT` restores them; the soil and water templates are both rebuilt from `TemplateSoil`.

Triggers (`getCustomTriggers`): `lowSoil25`, `lowSoil10`, `lowGermlings25`, `lowGermlings10`. PlanterBog overrides to `lowSoil25`, `lowSoil10` only.

GUI: each planter's `openGui` opens one of the GuiIds (ArboretumGUI, FarmGUI, PlantationGUI, PumpkinFarmGUI, PeatBogGUI, MushroomFarmGUI, NetherFarmGUI). The GuiHandler (GuiHandlerCultivation.java:21-76) maps them to the GUIs below. Player inventory: 3 rows at (8 + col*18, 84 + row*18), hotbar at (8 + col*18, 142). GUI title centred at y 6, "Inventory" at (8, ySize - 94). Size not read; use 176x166 as the port default.

### Old farms: crop providers

One table for `ICropProvider` (providers/CropProvider*.java, 10 classes) and `ICropEntity` (providers/Crop*.java, 10 entity classes). A provider knows the germling (`isGermling`), the crop (`isCrop`), windfall (`getWindfall`), planting (`doPlant`) and yields an entity (`getCrop`). An entity knows `isHarvestable`, `getNextPosition` (the next block up or down in a column) and `doHarvest` (drops and clears the block). Feature id: `crop_providers` (mods/forestry/src/farm/logic_crops.rs).

| Crop (class) | Germling planted (1.4.7 id) | Soil under it | Ripe (isHarvestable) | 26.4.1 block and state | Drops (doHarvest) |
|---|---|---|---|---|---|
| Wheat (CropSeeds / CropProviderSeeds) | wheat seeds (`up.S`) | farmland (`amq.aD`) | meta >= 7 | minecraft:wheat, age=7 | vanilla getBlockDropped (wheat, seeds); block set to air |
| Carrot (CropCarrot / CropProviderCarrots) | carrot (`up.bK`) | farmland (`amq.aD`) | meta >= 7 | minecraft:carrots, age=7 | vanilla getBlockDropped; block set to air |
| Potato (CropPotatoe / CropProviderPotatoes) | potato (`up.bL`) | farmland (`amq.aD`) | meta >= 7 | minecraft:potatoes, age=7 | vanilla getBlockDropped; block set to air |
| Nether wart (CropNetherwart / CropProviderNetherwart) | nether wart (`up.br`) | soul sand (`amq.bf`) | meta >= 3 | minecraft:nether_wart, age=3 | vanilla getBlockDropped; block set to air |
| Pumpkin or melon (CropHerbaceous / CropProviderHerbaceous) | pumpkin or melon seeds (`up.bh`, `up.bg`); the seed-to-stem pairing is not pinned: seed `bg` plants stem `amq.bv`, other seeds plant `amq.bw` | farmland (`amq.aD`) | any fruit block (`amq.bd` pumpkin or `amq.bu` melon) | minecraft:pumpkin or minecraft:melon block, no state | the pumpkin or melon block's vanilla drop; block set to air |
| Brown and red mushroom (CropMushroom / CropProviderMushroom) | brown mushroom (`amq.ai`, plants `ForestryBlock.mushroom` meta 0); red mushroom (`amq.aj`, plants meta 1) | mycelium (`amq.bB`) | a cap block (`amq.bq` brown or `amq.br` red); the column is walked up and down via `getNextPosition` | forestry:mushroom planted; ripe = minecraft:brown_mushroom_block or red_mushroom_block | vanilla getBlockDropped of the cap; block set to air |
| Tree from sapling (CropSapling / CropProviderSapling) | vanilla sapling (`amq.B`, meta = species); planted as `ForestryBlock.sapling` with the germling's damage value | `ForestryBlock.soil` meta & 3 == 0 (humus) | a leaves block (`amq.M`); climbs the column up, then down, via `getNextPosition` | forestry sapling planted; harvested block = the species' leaves (minecraft:<wood>_leaves) | vanilla getBlockDropped of the leaves; block set to air; windfall = vanilla saplings metas 0-3, apple and `ForestryAPI.loggerWindfall` (apple only when `applePickup`) |
| Cactus (CropCacti / CropProviderCacti) | none (`doPlant` returns false) | not planted | this cactus block and the two below are cactus (a 3-tall stalk; the top is cut) | minecraft:cactus, no state | vanilla getBlockDropped (cactus); block set to air |
| Sugar cane (CropReeds / CropProviderReeds) | none (`doPlant` returns false) | not planted | this reed block and the two below are reeds | minecraft:sugar_cane, no state | vanilla getBlockDropped (sugar cane); block set to air |
| Peat (CropPeat / CropProviderPeat) | none (`doPlant` returns false) | not planted | `ForestryBlock.soil` meta == 13 (the low two bits are 1, bog earth family) | forestry soil meta 13 (see note) | `ForestryItem.peat`; block becomes dirt (`amq.y`) |

Notes:
- The soil meta for peat: map_core names soil meta 0 Humus, 1 Bog Earth, 2 Peat. The crop reads meta 13. The two are not reconciled here (follow-up).
- Which provider list each machine uses comes from `CropProviders.arborealCrops`, `cerealCrops`, `herbaceousCrops`, `fungalCrops`, `infernalCrops`, `succulentCrops`, `poaleCrops`, which are not in this slice; the planters and harvesters below name the class they use explicitly where the Java does.
- Provider `isCrop` for cactus, sugar cane and peat checks the block at the position; `getCrop` builds an entity from the block and its meta at that moment.
- Seeds, carrot, potato, nether wart and pumpkin `doPlant` need the block at the position to be air and the block below to be their ground (farmland or soul sand). Mushroom needs mycelium. Sapling needs humus at meta & 3 == 0.

### Old farms: planters arboretum, mushroom, pumpkin

Group A (ticket `old_farms-planters-a`). Each planter follows H1 (planter rule). The configuration is set in each constructor; the plantation template is the planting cell set.

- **planter_saplings: Arboretum** (PlanterSaplings.java:14-86). Providers: `CropProviders.arborealCrops`. Soil and ground: `ForestryBlock.soil` meta 0 (humus), waste and disposal `amq.H`. Site `defaultArboretum` at offset (-7, 0, -7). Soil template `saplingSoil` 13x1x13 at (-6, 0, -6): a 9x9 interior of ground cells (the 0 cells) inside a ring of the ground block. Plantation `saplingPlantation` 13x1x13 at (-6, 1, -6): the sapling markers (`amq.B`) sit on the checkered border of the 13x13 (44 cells), with the interior empty. GUI ArboretumGUI, container ContainerArboretum, GuiArboretum. Recipe (craftingFarmsEnabled): `#X#` / `XYX` / `#Z#`, `#` = `amq.P` (not pinned), X = tubes meta 4, Y = sturdy casing, Z = circuit board meta 0. Energy: planter default. Java name "Arboretum" (localize tile.planter.0).
- **planter_mushroom: Mushroom Farm** (PlanterMushroom.java:13-116). Providers: `fungalCrops`. Soil and ground: `amq.bB` (mycelium), waste and disposal `amq.y` (dirt). Site `mushroomFarm` 17x10x17 at (-8, 0, -8); soil `mushroomSoil` 13x1x13 at (-6, 0, -6); plantation `mushroomPlantation` 13x1x13 at (-6, 1, -6). The site's height (10) is the only volume above the planter. GUI MushroomFarmGUI, container ContainerArboretum (the same slots as the Arboretum), GuiArboretum with `mushroomfarm.png`; Java name tile.planter.5. Recipe: `X#Z` / `#Y#` / `Z#X`, X = brown mushroom (`amq.ai`), Z = red mushroom (`amq.aj`), Y = planter meta 0, `#` = `amq.P`.
- **planter_herbaceous: Pumpkin Farm** (PlanterHerbaceous.java:13-126). Providers: `herbaceousCrops`. Soil `amq.y` (dirt), ground `amq.aD` (farmland), waste `amq.y`, disposal `amq.H`. Site `pumpkinArea` 13x7x13 at (-6, -1, -6): the planter lays into a 7-high volume. Soil `pumpkinSoil` 13x1x13 at (-6, -1, -6); plantation `pumpkinFarm` 13x1x13 at (-6, 0, -6). GUI PumpkinFarmGUI, container ContainerPumpkinFarm (same slots as Arboretum: soil 0-3 accepted, germlings 4-7 accepted, disposal 8-11 closed, so players cannot take them, but pipes and inventories can). Recipe: `Z#X` / `#Y#` / `X#Z`, X = pumpkin block (`amq.bd`), Z = melon block (`amq.bu`), Y = planter meta 0, `#` = `amq.P`. Java name "Pumpkin Farm".

Shared GUI layout for group A: soil slots 0-3 at (19,35), (19,53), (37,35), (37,53); germling slots 4-7 at (71,35), (71,53), (89,35), (89,53); disposal slots 8-11 at (123,35), (123,53), (141,35), (141,53) (closed).

### Old farms: planters farm, infernal, peat bog

Group B (ticket `old_farms-planters-b`).

- **planter_seeds: Farm** (PlanterSeeds.java:13-91). Providers: `cerealCrops`. Soil `amq.y` (dirt), ground `amq.aD` (farmland), waste `amq.y`, disposal `amq.H`. Site `defaultFarm` at (-7, 0, -7); soil `wheatSoil` 15x1x15 at (-7, 0, -7): a 9x9 farmland interior with water channels (`amq.E`) on the marked rows; plantation `wheatPlantation` 15x1x15 at (-7, 1, -7): wheat markers (`amq.B`) on the 9x9 interior. GUI FarmGUI, container ContainerFarm (slots 0-7 only; disposal 8-11 has no slot in this GUI, so the output goes only to pipes or inventories). GuiFarm (farm.png). Recipe: `#X#` / `XYX` / `#Z#`, X = tubes meta 2, Y = sturdy casing, Z = circuit board meta 0, `#` = `amq.P`. Java name "Farm".
- **planter_netherwarts: Infernal Farm** (PlanterNetherwarts.java:13-89). Providers: `infernalCrops`. Soil and ground `amq.bf` (soul sand), waste and disposal `amq.y`/`amq.H` (waste dirt, disposal `amq.H`). Site `defaultFarm`-sized 15x1x15 soil `netherwartSoil` at (-7, 0, -7); plantation `netherwartPlantation` 15x1x15 at (-7, 1, -7). GUI NetherFarmGUI, container ContainerPlanterSoilGermling (soil 0-3 and germlings 4-7 are shown; disposal 8-11 has no slot), GuiNetherFarm (texture not read). Recipe: `X#X` / `#Y#` / `X#X`, X = nether wart (`up.br`), Y = planter meta 0. Java name "Netherwart Farm" (map name "Infernal Farm").
- **planter_bog: Peat Bog** (PlanterBog.java:15-80). No providers in its constructor (`super(tile)`, so the list is empty and no germling is planted; `requiresGermling` false). Soil `ForestryBlock.soil` meta 1 (bog earth), ground the same, waste and disposal `amq.y` (dirt). Site `defaultFarm` at (-7, 0, -7); soil `bogEarth` 15x1x15 at (-7, 0, -7). Triggers lowSoil25 and lowSoil10 only. GUI PeatBogGUI, container ContainerPlanterSoilWaste (soil 0-3 normal; disposal 8-11 as SlotClosed: the GUI shows them at (107,35), (107,53), (125,35), (125,53), players cannot place into them, and they are readable but the SlotClosed `isItemValid` returns false). GuiPeatBog (peatbog.png). Recipe: `#X#` / `XYX` / `#Z#`, X = tubes meta 0, Y = sturdy casing, Z = circuit board meta 0. Java name "Peat Bog" (tile.planter.4).

Shared GUI layout for group B: soil slots 0-3 at (34,35), (34,53), (52,35), (52,53); germling slots 4-7 at (107,35), (107,53), (125,35), (125,53).

### Old farms: planter rubber

Group C (ticket `old_farms-planters-c`).

- **planter_rubber: Rubber Farm** (PlanterRubber.java:15-96). Providers: `CropProviderRubber` added only when IC2 is available (not in this slice). Soil and ground `ForestryBlock.soil` meta 0 (humus), waste and disposal `amq.H`. Site `defaultArboretum` at (-7, 0, -7); soil `rubberSoil` 13x1x13 at (-6, 0, -6); plantation `rubberPlantation` 13x1x13 at (-6, 1, -6) (the same checkered border as the Arboretum). `doWork` returns false unless IC2 is available. GUI PlantationGUI, container ContainerPlantation: all 12 planter slots are normal slots (disposal 8-11 at (123,35), (123,53), (141,35), (141,53) can be taken by the player), GuiPlantation (plantation.png). No recipe (the Java passes null). Java name "Rubber Farm" (tile.planter.2).

### Old farms: harvester rule

Shared by all nine harvesters (`old_farms-harvester-base`, mods/forestry/src/farm/harvester.rs). Harvester.java:18-465, `Harvester extends Machine`.

Storage: `harvestStacks` of length 8. Slots 0-3 are products (`productSlot1 = 0`), slots 4-7 are windfall (`windfallSlot1 = 4`). Products go to a free or matching product slot (`getFreeProductSlot`, stack limit = item max); windfall goes to a free or matching windfall slot (`getFreeWindfallSlot`, limit = `c()`).

Scan area: `area = 21 x 13 x 21` by default (21 x 6 x 21 for Cacti, Reeds and Turbary), `posOffset = (-10, -2, -10)`. The box is the machine position plus the offset, so it reaches 10 blocks out on X and Z, 2 below and 10 above (y -2 .. y +10 for the default area; the Turbary and the 6-high harvesters reach y -2 .. y +3).

Work cycle, one `doWork` call:
1. If not simulating, return false.
2. If `posNext` is set (a tree continuing up or down), take that one position: get its provider and entity; if the entity is harvestable, `hewTree(entity)`. Return true.
3. Otherwise walk up to `Config.harvesterThrottle` cells: `advanceAxe()` moves z, then x, then y, and sets `isFinished` at the end of the area. At each cell, get the provider for the block at `posCurrent + tile + posOffset`; if the entity is harvestable, `hewTree` on it and stop the walk for this cycle.
4. `collectWindfall()`: finds item entities in the box whose stack matches a windfall id (`hasWindfallById`) and stores them in a windfall slot, then removes the entity (only when the store succeeded).
5. `dumpStash()`: if pipes touch the harvester, `dumpToPipe`; otherwise `dumpToInventory` into adjacent inventories (`Utils.getChest`, `StackUtils.stowInInventory`), skipping TilePlanter.
6. If `isFinished`, `resetAxe()` (position back to 0, `isFinished` false).

`hewTree(entity)`: `doHarvest()` returns the drops, `storeProduct` puts them into product slots (a full product row returns early and loses the rest of the drops), then `getNextPosition()` sets `posNext` for a tree column. Harvesting clears the block.

Sides (`isSideSensitive`, default true; false for Seeds, Herbaceous, Mushroom, Netherwart, Cacti, Reeds, Turbary; and `harvesterSideSensitive` from Config):
- `extractItem`: a product comes out of the horizontal sides (N, S, E, W) when sensitive, and from any side otherwise. A windfall comes out of UP and DOWN when sensitive, from any side otherwise. One item per call; `doRemove` decrements the slot.
- `dumpToPipe`: windfall goes to the horizontal pipe sides when sensitive; products go to UP and DOWN pipes when sensitive; any pipe otherwise.
- `addItem` returns 0: a harvester accepts nothing.
- `getStartInventorySide`/`getSizeInventorySide` are not read for the harvester (the Planter's are in H1).
- `isWorking` returns true always.
- Energy: default harvester config, latency 500, min 20, max 40, min activation 40, buffer 500 (MJ units as written; RF = x10: receive 200-400 RF, activate at 400 RF, buffer 5000 RF). No per-action cost in these files: `doWork` spends none; the gate is in TileMachine and Machine.java (not in this slice).

GUI: none. `openGui` is empty for the harvester (Harvester.java:101-102), and GuiHandlerCultivation has no harvester id. The player cannot open a harvester.

Saved (`writeToNBT`): every non-null product or windfall stack as a compound with `Slot` (byte), plus `IsFinished`. `readFromNBT` restores them.

Tile: TileHarvester gives the package per meta (`GadgetManager.getHarvesterPackage`). BlockHarvester places the block facing the player's yaw (NORTH, EAST, SOUTH, WEST by `(yaw * 4 / 360 + 0.5) & 3`), not a cube, with textures from the package's `textures` (bottom, top, left, right, front, back).

Recipes are in H1's shape with the harvester block (`ForestryBlock.harvester` meta 0) as Y.

### Old farms: harvesters logger, combine, infernal

Group D (ticket `old_farms-harvesters-d`).

- **harvester_sapling: Logger** (HarvesterSapling.java:8-24). Providers: `arborealCrops`. Sideways sensitive (default). Area default 21x13x21. Texture array 48-53. Recipe: `#X#` / `XYX` / `#Z#`, X = tubes meta 5, Y = sturdy casing, Z = circuit board meta 0, `#` = `amq.P`. Java name "Logger". Energy: harvester default.
- **harvester_seeds: Combine** (HarvesterSeeds.java:8-25). Providers: `cerealCrops`. Side sensitive false. Area default 21x13x21. Texture 32-37. Recipe: `#X#` / `XYX` / `#Z#`, X = tubes meta 3, Y = sturdy casing, Z = circuit board meta 0. Java name "Combine".
- **harvester_netherwart: Infernal Combine** (HarvesterNetherwart.java:8-25). Providers: `infernalCrops`. Side sensitive false. Area default. Texture 160-165. Recipe: `X#X` / `#Y#` / `X#X`, X = nether wart (`up.br`), Y = harvester meta 0. Java name "Infernal Combine" (map name "Infernal Harvester").

### Old farms: harvesters rubber, pumpkin, mushroom

Group E (ticket `old_farms-harvesters-e`).

- **harvester_rubber: Rubber Tree Harvester** (HarvesterRubber.java:10-43). Provider: `CropProviderRubber` only when IC2 is available (not in this slice). `doWork` returns false without IC2. Side sensitive (default). Area default. Texture 64-69. No recipe (null). Java name "Rubber Tree Harvester".
- **harvester_herbaceous: Pumpkin Harvester** (HarvesterHerbaceous.java:8-25). Providers: `herbaceousCrops`. Side sensitive false. Area default. Texture 80-85. Recipe: `Z#X` / `#Y#` / `X#Z`, X = pumpkin (`amq.bd`), Z = melon (`amq.bu`), Y = harvester meta 0. Java name "Pumpkin Harvester".
- **harvester_mushroom: Mushroom Picker** (HarvesterMushroom.java:8-25). Providers: `fungalCrops`. Side sensitive false. Area default. Texture 128-133. Recipe: `X#Z` / `#Y#` / `Z#X`, X = brown mushroom (`amq.ai`), Z = red mushroom (`amq.aj`), Y = harvester meta 0. Java name "Mushroom Picker".

### Old farms: harvesters turbary, cacti, sugar cane

Group F (ticket `old_farms-harvesters-f`).

- **harvester_peat: Turbary** (HarvesterPeat.java:9-29). Provider `CropProviderPeat` explicitly. Area 21x6x21. Side sensitive false. Texture 16-21. Recipe: `#X#` / `XYX` / `#Z#`, X = tubes meta 1, Y = sturdy casing, Z = circuit board meta 0. Java name "Turbary". It cuts peat (soil meta 13) and gives peat items; the cut block becomes dirt.
- **harvester_cacti: Cacti Harvester** (HarvesterCacti.java:9-27). Providers: `succulentCrops`. Area 21x6x21. Side sensitive false. Texture 112-117. Recipe: `X#X` / `#Y#` / `X#X`, X = cactus (`amq.aY`), Y = harvester meta 0. Java name "Cacti Harvester".
- **harvester_reeds: Sugar Cane Harvester** (HarvesterReeds.java:9-27). Providers: `poaleCrops`. Area 21x6x21. Side sensitive false. Texture 144-149. Recipe: `X#X` / `#Y#` / `X#X`, X = `up.aJ` (sugar cane item, not pinned), Y = harvester meta 0. Java name "Sugar Cane Harvester".

### Old farms: apiarist's propolis pipe

Feature `propolis_pipe` ("Apiarist's Pipe", map_goods). Pipe item class PipeItemsPropolis.java:16-80 (`extends Pipe`, BuildCraft), logic PipeLogicPropolis.java:20-226 (`extends PipeLogic`), screen GuiPropolisPipe.java:25-209 and ContainerPropolisPipe.java:8-32, the GUI id `PropolisPipeGUI`, the GuiHandlerPipes.java:11-47, EnumFilterType.java:5-30. BuildCraft (pipe base, pipe transport) is Rekkit's buildrust, reached through `rekkit_hooks::conduit`; the pipe's own rules live in bees/propolis_pipe.rs.

Data: 6 side filters (`typeFilter`, one per Forge direction, default CLOSED) and 6 x 3 x 2 species filters (`genomeFilter[side][pattern][allele]`; allele 0 = primary species, 1 = secondary species; a null entry matches anything). NBT keys: `TypeFilter<i>` (byte, EnumFilterType ordinal) and `GenomeFilterS<i>-<j>-<k>` (species UID string, present only when set).

EnumFilterType (order matters, it is saved by ordinal): CLOSED, ANYTHING, ITEM, BEE, DRONE, PRINCESS, QUEEN, PURE_BREED, NOCTURNAL, PURE_NOCTURNAL, FLYER, PURE_FLYER, CAVE, PURE_CAVE. `getType(stack)`: drone item -> DRONE, princess -> PRINCESS, queen -> QUEEN, anything else -> ITEM.

Routing (`filterPossibleMovements`, PipeItemsPropolis.java:32-71), in this order:
1. Type from the stack. If it is not ITEM, the bee comes from `BeeManager.beeInterface.getBee`.
2. For each open side (not CLOSED; this is `isClosed`):
   - ANYTHING side (`isIndiscriminate`) goes to the default list.
   - ITEM stack: the side goes to the filtered list.
   - bee stack: the side's genome rows are read (`getGenomeFilters`: rows with a non-null entry). No rows: the side goes to the typed list. Rows present: the side goes to the filtered list when a row matches (`matchAllele(pattern[0], bee.getIdent())` and `matchAllele(pattern[1], secondary UID)`; a null allele matches any).
3. Result: the filtered list if not empty, else the typed list if not empty, else the default list.

Caveat: `matchType` (PipeLogicPropolis.java:91-128: BEE, PURE_BREED, NOCTURNAL, FLYER, CAVE and their PURE forms) is not called from this file. The type filter therefore reduces to CLOSED, ANYTHING, and "any bee passes a side with no species rows". The caller of `matchType` is outside this slice; treat the other filter types as unverified (follow-up).

`blockActivated` (PipeLogicPropolis.java:70-81): when the player holds a BuildCraft pipe block, the click does not open the GUI; otherwise it opens PropolisPipeGUI. Server: `isSimulating` check first.

Screen (GuiPropolisPipe, texture `analyzer.png`, xSize 175, ySize 225): title "Apiarist's Pipe" at (56, 6). Six TypeFilterSlots at (8, 18 + side*18), one per side (side order is Forge order). Thirty-six SpeciesFilterSlots at x = 44 + pattern*45 + allele*18, y = 18 + side*18 (pattern 0-2, allele 0-1). Player inventory: 3 rows at (8 + col*18, 140 + row*18), hotbar at (8 + col*18, 198). The container's own slot list is empty (`GenericInventoryAdapter(0, "Empty")`).

The screen opens a client request (`requestFilterSet`) and sends each change to the server (`sendTypeFilterChange`, `sendGenomeFilterChange`); the server applies them to its copy.

Saved: all 6 type filters and the 36 species filter entries (see NBT keys above).

Propolis pipe items (`propolis`, `sticky_propolis`, `pulsating_propolis`, `silky_propolis`) are not in this slice; the pipe only reads bees, drones, princesses and queens.

### Old farms: forester and treetap (no map id)

MillForester (gadgets/MillForester.java:16-72), MillTreetap (gadgets/MillTreetap.java:11-121), MillGrower (gadgets/MillGrower.java:13-224) are in this slice's Java but have no id in the map (map_core, map_trees, map_goods contain no forester, treetap or grower machine). Outline facts only: MillGrower default area 21x3x21 with offset (-10, -1, -10); energy default grower (latency 1000, min 10, max 200, min activation 200, buffer 500). MillTreetap area 21x13x21, offset (-10, -2, -10); its packages are `PackagesCultivation.getForesterPackage` and `getTreetapPackage` (lines 341-362, not read). Follow-up: give them ids or assign them to the mill slice.
