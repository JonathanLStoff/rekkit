# Forustry map: arboriculture, farming, cultivation (map_trees)

Sources: NEW = forestry_1.7.10-4.2.16.64 (wins), OLD = forustry (1.4.7, read for planters, harvesters, farm logics, species and mutations NEW lacks). Read by method; nothing else opened. Names: NEW lang `assets/extracted/forestry/agrarian/assets/forestry/lang/en_US.lang` (grammar and woodType keys); OLD names are 1.4.7 lang. Vanilla ids: 1.7.10 SRG names resolved through `target/fleet/mcp/fields.csv`; 1.4.7 obfuscated names (`amq.*`, `up.*`, `ur`, `yc`) have no mapping in the repo and stay "unmapped".

### Arboriculture registry (BlockRegistryArboriculture, ItemRegistryArboriculture)
NEW, `forustry\arboriculture\blocks\BlockRegistryArboriculture.java:9-62`: 16 registrations. Wood-typed: logs, planks, slabs, slabsDouble, fences, stairs (BlockLog, BlockPlanks, BlockSlab, BlockArbFence, BlockArbStairs) and the fireproof set (logsFireproof, planksFireproof, slabsFireproof, slabsDoubleFireproof, fencesFireproof, stairsFireproof). Each takes its wood by meta (EnumWoodType ordinal). Other blocks: saplingGE (BlockSapling, the sapling block), leaves (BlockForustryLeaves, `BlockForustryLeaves.java:48-284`), pods (BlockFruitPod, `BlockFruitPod.java:22-119`), arboriculture (BlockArboriculture, meta 0 = ARBCHEST, TileArboristChest, `BlockArboricultureType.java:9-40`). Ore dict wildcards: logWood, plankWood, slabWood, fenceWood, stairWood, treeSapling, treeLeaves.
Items, `forustry\arboriculture\items\ItemRegistryArboriculture.java:7-21`: sapling (ItemGermlingGE SAPLING, item name not found in lang), pollenFertile (ItemGermlingGE POLLEN), treealyzer (ItemTreealyzer), grafter (ItemGrafter 4 uses), grafterProven (ItemGrafter 149 uses).
Shared: fruit items are ItemFruit (core) meta 0-6, `forustry\core\items\ItemFruit.java:53-93`.

### Wood types (EnumWoodType)
NEW, `forustry\api\arboriculture\EnumWoodType.java:7-79`: 29 types in order LARCH, TEAK, ACACIA, LIME, CHESTNUT, WENGE, BAOBAB, SEQUOIA, KAPOK, EBONY, MAHOGANY, BALSA, WILLOW, WALNUT, GREENHEART, CHERRY, MAHOE, POPLAR, PALM, PAPAYA, PINE, PLUM, MAPLE, CITRUS, GIGANTEUM, IPE, PADAUK, COCOBOLO, ZEBRAWOOD. Hardness: SEQUOIA 4.0, BALSA 1.0, GREENHEART 7.5, PINE 3.0, others default (2.0). Vanilla oak, birch, spruce, jungle and acacia logs are the vanilla blocks (TreeDefinition.vanillaWood, `acacia_vanilla` species), not wood types.
OLD, `forustry\arboriculture\WoodType.java:3-55`: 16 types (LARCH..CHERRY), all also in NEW.
Names (NEW lang): log "%TYPE Wood", planks "%TYPE Wood Planks", slab "%TYPE Wood Slab", stairs "%TYPE Stairs", fence "%TYPE Fence", fireproof "%s (Fireproof)" wrapped around the base name (e.g. "Larch Wood (Fireproof)"). Display names (`for.trees.woodType.*`): Larch, Teak, Desert Acacia, Lime, Chestnut, Wenge, Baobab, Sequoia, Kapok, Ebony, Mahogany, Balsa, Willow, Walnut, Greenheart, Cherry, Mahoe, Poplar, Palm, Papaya, Pine, Plum, Maple, Citrus, Giant Sequoia (GIGANTEUM), Ipe, Padauk, Cocobolo, Zebrawood.
Vanilla name clashes (26.4.1 has these names): ACACIA ("Desert Acacia") and CHERRY. Both are Forustry's own woods with their own textures (`textures/blocks/wood/bark.acacia.png`, `planks.acacia.png`, `bark.cherry.png`, `planks.cherry.png`, plus heart.* files), so their 10 entries each carry `not_vanilla` in the JSON. No other wood, species or item name clashes with a vanilla 26.4.1 name (oak, birch, spruce, jungle and dark oak are vanilla logs, not Forustry woods).

### Tree species
NEW, `forustry\arboriculture\genetics\TreeDefinition.java:77-1141`: one enum constant per species with a body (world generator, setAlleles, setSpeciesProperties, registerMutations). OLD, `forustry\plugins\PluginForustryArboriculture.java:318-559` (createAlleles): `Allele.tree*` constants (AlleleTreeSpecies, `forustry\arboriculture\genetics\AlleleTreeSpecies.java:14-102`, default generator WorldGenBalsa).
NEW has 35 species; OLD has 23 tree alleles. Every OLD species except Palm and Boojum is a NEW species (OLD "treeMahogony" is NEW's Mahogany). 1.4.7-only species: Palm (`treePalm`, "Palm", Cocos nucifera, no branch, no generator set, fruit fruitPalm = FruitProviderNone) and Boojum (`treeBoojum`, "Boojum", Fouquieria columnaris, no branch, no generator set). Both use the AlleleTreeSpecies default generator WorldGenBalsa. OLD also sets fruit alleles (fruitNone, fruitApple, fruitCocoa, fruitChestnut, fruitPalm, fruitWalnut, fruitCherry), growth alleles (growthLightlevel, growthAcacia, growthTropical) and leavesNone.

| id | wood | fruit | growth shape class |
|---|---|---|---|
| oak | vanilla oak log meta 0 | apple (fruitApple) | WorldGenOak |
| dark_oak | vanilla dark oak log meta 1 | none set | WorldGenDarkOak |
| birch | vanilla birch log meta 2 | none set | WorldGenBirch |
| lime | LIME | none set | WorldGenSilverLime |
| walnut | WALNUT | walnut | WorldGenWalnut |
| chestnut | CHESTNUT | chestnut | WorldGenChestnut |
| cherry | CHERRY | cherry | WorldGenCherry |
| lemon | CITRUS | lemon | WorldGenLemon |
| plum | PLUM | plum | WorldGenPlum |
| maple | MAPLE | none set | WorldGenMaple |
| spruce | vanilla spruce log meta 1 | none set | WorldGenSpruce |
| larch | LARCH | none set | WorldGenLarch |
| pine | PINE | none set | WorldGenPine |
| sequoia | SEQUOIA | none set | WorldGenSequoia |
| giant_sequoia | GIGANTEUM | none set | WorldGenGiganteum |
| jungle | vanilla jungle log meta 3 | cocoa (fruitCocoa) | WorldGenJungle |
| teak | TEAK | none set | WorldGenTeak |
| ipe | IPE | none set | WorldGenIpe |
| kapok | KAPOK | none set | WorldGenKapok |
| ebony | EBONY | none set | WorldGenEbony |
| zebrawood | ZEBRAWOOD | none set | WorldGenZebrawood |
| mahogany | MAHOGANY | none set | WorldGenMahogany |
| acacia_vanilla | vanilla acacia log meta 0 | none set | WorldGenAcaciaVanilla |
| acacia | ACACIA | none set | WorldGenAcacia |
| padauk | PADAUK | none set | WorldGenPadauk |
| balsa | BALSA | none set | WorldGenBalsa |
| cocobolo | COCOBOLO | none set | WorldGenCocobolo |
| wenge | WENGE | none set | WorldGenWenge |
| baobab | BAOBAB | none set | WorldGenBaobab |
| mahoe | MAHOE | none set | WorldGenMahoe |
| willow | WILLOW | none set | WorldGenWillow |
| sipiri | GREENHEART | none set | WorldGenGreenheart |
| papaya | PAPAYA | papaya | WorldGenPapaya |
| date | PALM | dates | WorldGenDate |
| poplar | POPLAR | none set | WorldGenPoplar |
| palm (1.4.7 only) | none (no wood) | palm (fruitPalm, none) | default WorldGenBalsa, no generator set |
| boojum (1.4.7 only) | none (no wood) | none | default WorldGenBalsa, no generator set |

Notes: "none set" means setAlleles does not set FRUITS. Fruit families are set per species in setSpeciesProperties (not in this table). Vanilla wood meta is `vanillaWood` in each constructor. Palm and Boojum are not in NEW: NEW's "date" species uses the PALM wood, and NEW has no Boojum.

### Tree mutations
NEW, registerMutations of each species in TreeDefinition.java:107-969 (`registerMutation(p1, p2, chance)`). OLD, `PluginForustryArboriculture.createMutations` (`PluginForustryArboriculture.java:596-623`): 22 mutations, every OLD result exists in NEW. The 1.4.7 column shows the differences.

| result | parent 1 + parent 2 | chance | condition | 1.4.7 |
|---|---|---|---|---|
| lime | birch + oak | 15 | none | same |
| walnut | lime + cherry | 10 | none | same |
| chestnut | walnut + lime | 10 | none | same |
| chestnut | walnut + cherry | 10 | none | same |
| cherry | lime + oak | 10 | none | same |
| cherry | lime + birch | 10 | none | same |
| lemon | lime + cherry | 5 | none | NEW only |
| plum | lemon + cherry | 5 | none | NEW only |
| maple | spruce + larch | 5 | none | NEW only |
| larch | spruce + birch | 10 | none | 1.4.7 chance 15 |
| larch | spruce + oak | 10 | none | 1.4.7 chance 15 |
| pine | spruce + larch | 10 | none | same |
| sequoia | larch + pine | 5 | none | same |
| teak | dark oak + jungle | 10 | none | 1.4.7 parents lime + jungle |
| ipe | teak + dark oak | 10 | none | NEW only |
| kapok | jungle + teak | 10 | none | same |
| ebony | dark oak + kapok | 10 | none | 1.4.7 parents kapok + teak |
| zebrawood | ebony + poplar | 5 | none | NEW only |
| mahogany | kapok + ebony | 10 | none | same |
| acacia | teak + balsa | 10 | none | same |
| padauk | acacia vanilla + jungle | 10 | none | NEW only |
| balsa | teak + acacia vanilla | 10 | none | 1.4.7 parents teak + lime |
| cocobolo | acacia + dark oak | 10 | none | NEW only |
| wenge | cocobolo + balsa | 10 | none | 1.4.7 parents acacia + balsa |
| baobab | balsa + wenge | 10 | none | same |
| mahoe | balsa + acacia | 5 | none | NEW only |
| willow | oak + birch | 10 | temperature WARM-HOT, humidity DAMP | 1.4.7 temperature 0.7-1.5, rainfall 0.9-2.0 |
| willow | oak + lime | 10 | temperature WARM-HOT, humidity DAMP | 1.4.7 same as above |
| willow | lime + birch | 10 | temperature WARM-HOT, humidity DAMP | 1.4.7 same as above |
| sipiri | kapok + mahogany | 10 | temperature WARM-HOT, humidity DAMP | 1.4.7 temperature 0.9-1.9, rainfall 0.9-2.0 |
| papaya | jungle + cherry | 5 | none | NEW only |
| date | jungle + papaya | 5 | none | NEW only |
| poplar | birch + willow | 5 | none | NEW only |
| poplar | oak + willow | 5 | none | NEW only |
| poplar | lime + willow | 5 | none | NEW only |

Totals: NEW 35 mutations; OLD 22. Parent species names in 1.4.7 are the same ids except mahogany (spelled "Mahogony" in NEW). Chance and condition are read; NEW gives mutations no chance change for Larch, Teak, Ebony, Balsa, Wenge (see column).

### Tree genetics and generation
- `forustry\arboriculture\genetics\TreeBranchDefinition.java:19-231`: 8 branch enums with templates (QUERCUS, BETULA, TILIA, JUGLANS, CASTANEA, PRUNUS, CITRUS, ...). Not read in detail.
- `forustry\arboriculture\genetics\TreeHelper.java`, `Tree.java`, `TreeGenome.java`, `TreeMutation.java`, `TreeFactory.java`, `TreekeepingMode.java`: genetics core (classes only; method bodies not found in this pass).
- `forustry\arboriculture\worldgen\WorldGenArboriculture.java:20-309`: abstract tree generator base: generate(), canGrow(), getLeaf(), getWood(); generateTreeTrunk with vines and lean; generatePods (minPodHeight 3); generateSupportStems; generateBranches; addWood/addLeaf/addVine. Per-species subclasses WorldGen<Species> (see Tree species).
- `forustry\arboriculture\tiles\TileLeaves.java:52-489`: tree container, pollination (IPollinatable), fruit bearer, butterfly nursery, ripening packets. `TileFruitPod.java:28-173`: fruit pod ripening. Block classes: `BlockFruitPod.java`, `BlockForustryLeaves`, `BlockSapling` (saplingGE). Method bodies of TileLeaves and TileFruitPod not read.
- Fruit providers, `forustry\arboriculture\FruitProviderNone.java:15-112` with FruitProviderPod, FruitProviderRandom, FruitProviderRipening (subclasses; bodies not read).
- `forustry\arboriculture\genetics\alleles\AlleleFruit.java:18-106`: fruit alleles (fruitApple, fruitWalnut, fruitChestnut, fruitCherry, fruitLemon, fruitPlum, fruitDates, fruitPapaya, fruitCocoa).
- `forustry\arboriculture\render\RenderLeavesBlock.java`, `RenderSaplingBlock.java`, `RenderFruitPodBlock.java`: client rendering only.
- `forustry\arboriculture\items\ItemGrafter.java:14-38`: grafter tool. `ItemGermlingGE.java:34-190`: saplings and pollen.
- `forustry\arboriculture\network\packets\PacketRipeningUpdate.java`: ripening packet.
- `forustry\arboriculture\VillageHandlerArboriculture.java:18-31`: village trade handler.

### Plugin: PluginArboriculture (NEW)
`forustry\plugins\PluginArboriculture.java:71-399`: preInit (104-133) registers wood items per type and fireproof, the ARBCHEST machine definition (bounding box 0.0625,0,0.0625 to 0.9375,0.875,0.9375), valid fences, and a tree command. registerRecipes (172-307): see Tree and farm recipes. createAlleles (309-315), registerErsatzGenomes (317-330), registerDungeonLoot (358-372), fuelBurnTimeEvent (375-388, FuelHandler).

### Farming registry (BlockRegistryFarming, BlockFarm, BlockMushroom)
NEW, `forustry\farming\blocks\BlockRegistryFarming.java:7-10`: mushroom (BlockMushroom, ItemBlockTyped, MushroomType RED only, `BlockMushroom.java:109-112`), farm (BlockFarm, ItemBlockFarm, `BlockFarm.java:34-185`). BlockFarmType (`BlockFarmType.java:3-12`): BASIC 0, BAND 1, GEARBOX 2, HATCH 3, VALVE 4, CONTROL 5: six farm block types, six ids (farm_basic, farm_band, farm_gearbox, farm_hatch, farm_valve, farm_control).
Brick texture variants: stored as NBT on the farm block, not as separate ids or block variants. The farm block's surface is EnumFarmBlockTexture (`forustry\farming\render\EnumFarmBlockTexture.java:15-108`): 11 textures (BRICK_STONE default, BRICK_MOSSY, BRICK_CRACKED, BRICK, SANDSTONE_SMOOTH, SANDSTONE_CHISELED, BRICK_NETHER, BRICK_CHISELED, QUARTZ, QUARTZ_CHISELED, QUARTZ_LINES), kept in the NBT of each farm block (TileFarm.farmBlock, default BRICK_STONE). So the JSON has one farm_basic id, not 11. OLD does the same: its recipe loop writes one farm item per TileFarm.EnumFarmBlock value as NBT (the OLD count is not read).

### Farm multiblock (NEW)
`forustry\farming\multiblock\MultiblockLogicFarm.java:7-19`, `forustry\farming\gadgets\TileFarmPlain.java:43-867` (60 methods, the farm housing; doWork 306-421, setExtents 265-298, createTargets 151-263), `TileControl.java:12-84` (control block, IFarmListener), `forustry\farming\tiles\TileFarm.java:31-168` (base: texture, sockets, GUI). `forustry\farming\gui\GuiFarm.java:15-141` with FarmLogicSlot (`GuiFarm.java:90-140`) and `forustry\farming\gui\widgets\FarmLogicSlot.java`. Farm interface: `forustry\api\farming\IFarmHousing`, `IFarmLogic` (getFertilizerConsumption, getWaterConsumption(hydrationModifier), collect, cultivate, harvest, isAcceptedResource, isAcceptedGermling).
Circuits: `forustry\farming\circuits\CircuitFarmLogic.java:8-68` (one circuit per logic, insertion/removal hooks, isManual flag).

### Farm logics (NEW and OLD)
Abstract bases (NEW): FarmLogic, FarmLogicHomogeneous (Ender), FarmLogicWatered, FarmLogicCrops (extends Watered), FarmLogicArboreal (base of Shroom). Bases' numbers: Watered fertilizer 5 and water 20 x hydrationModifier (`FarmLogicWatered.java:33-40`); OLD Watered fertilizer 10 and the same water (`FarmLogicWatered.java:25-32` in the OLD tree). Crops (NEW) sets resource dirt (minecraft:dirt, `field_150346_d`) and ground farmland (minecraft:farmland, any meta; `FarmLogicCrops.java:18-30`).

| logic | plants and harvests | soil | fertilizer | water (x hydration) | version |
|---|---|---|---|---|---|
| Arboreal | saplings (FarmableVanillaSapling, FarmableGE) planted, trees harvested via getHarvestBlocks | not read | 10 | 10 | NEW |
| Shroom | mushrooms (extends Arboreal), collect | not read | 20 | 80 | NEW |
| Cereal | wheat: minecraft:wheat_seeds planted on farmland, minecraft:wheat (meta 7) harvested at y+1 (farmWheat, `FarmLogicCereal.java:11-13`) | dirt resource, farmland ground (Crops) | 5 | 20 | NEW |
| Cocoa | cocoa pods on jungle logs (FarmableCocoa) | not read | 120 | 20 | NEW |
| Crops (base) | seeds passed in ctor; plants on ground, harvests at y+1 | dirt resource, farmland ground | 5 | 20 | NEW |
| Ender | harvests ender-type germlings at y+1 (getCropAt per farmable in `germlings`); maintainGermlings plants on air above accepted soil (`FarmLogicEnder.java:53-98`); collect returns null | end_stone (minecraft:end_stone, both resource and ground) | 20 | 0 | NEW only |
| Gourd | pumpkin and melon stems (FarmableGourd x2) | not read | 10 | 40 | NEW |
| Infernal | nether wart (FarmableGenericCrop, meta 3) | not read | 20 | 0 | NEW |
| Orchard | fruit blocks at meta 7 (FarmableBasicFruit x3) | not read | 10 | 40 | NEW |
| Peat | harvests PEAT soil blocks (CropPeat, scanning the extent: `FarmLogicPeat.java:63-83`); accepts no germlings, no windfall | bog earth (PluginCore soil BOG_EARTH meta 1); accepts bog earth or peat soil (`FarmLogicPeat.java:27-40`) | 2 | 20 (inherited) | NEW |
| Reeds | reeds (sugar cane) planted and harvested | not read | 10 | 20 | NEW only |
| Rubber | rubber tree sap (FarmLogicRubber) | not read | 40 | 5 | NEW |
| Succulent | cactus stacks (FarmableStacked, 3) | not read | 10 | 1 | NEW |
| Watered (base) | soil, water, crops | dirt resource, farmland ground | 5 | 20 | NEW |
| Poale (Reed) | reeds from farmPoales (FarmableStacked, 3); harvested | not read | 10 | 20 | 1.4.7 only |
| Crops (base, 1.4.7) | seeds passed in ctor; maintainCrops plants a seed on the ground below when the ground item matches (`FarmLogicCrops.java:73-85`), harvest at y+1 for each seed (`:98-114`) | ground amq.aD, resource amq.y (unmapped 1.4.7 names); waste amq.y, amq.x | 10 (Watered) | 20 (Watered) | 1.4.7 only |
| Vegetable | potato (potatoes, meta 7) and carrot (carrots, meta 7), from farmVegetables (`FarmLogicVegetable.java:9-11`); extends Crops | Crops ground (unmapped amq.aD) | 10 | 20 | 1.4.7 only |

Ender and Peat in detail: Ender's germling list is farmEnder; no `farmEnder` registration is in the NEW PluginFarming.preInit (`PluginFarming.java:78-116`), so its source is not found in this pass. Peat's icon is the PluginCore peat item; its names are "Managed Peat Bog" and "Manual Peat Bog". Cereal's icon is wheat (minecraft:wheat); its names are "Managed Farm" and "Manual Farm". Ender's icon is ender_eye (minecraft:ender_eye); its name is "Managed Ender Farm".
Homogeneous is named Homogenous in 1.4.7. NEW FarmLogicCrops outline was not read; its fertilizer and water are taken from Watered (NEW Crops overrides only isAcceptedGround in the read lines).

### Farmables and circuit layouts (NEW)
PluginFarming.preInit (`forustry\plugins\PluginFarming.java:78-116`): Farmables.farmables lists (blocks named from the 1.7.10 field csv): farmArboreal (FarmableVanillaSapling, FarmableGE), farmOrchard (FarmableBasicFruit x3 at meta 7: minecraft:wheat, minecraft:potatoes, minecraft:carrots), farmShroom (FarmableVanillaMushroom x2: minecraft:brown_mushroom, minecraft:red_mushroom, meta 0), farmWheat (FarmableGenericCrop: minecraft:wheat_seeds, minecraft:wheat, meta 7), farmGourd (FarmableGourd x2: pumpkin_seeds/pumpkin_stem/pumpkin; melon_seeds/melon_stem/melon_block), farmInfernal (FarmableGenericCrop: minecraft:nether_wart, meta 3), farmPoales (FarmableStacked minecraft:reeds, 3), farmSucculentes (FarmableStacked minecraft:cactus, 3), farmVegetables (FarmableGenericCrop x2: potato and carrot, meta 7). The farmEnder list is not in preInit (see the Ender row). Circuit layouts "farms.managed" and "farms.manual" (CircuitSocketType.FARM). registerRecipes (246-287): see Tree and farm recipes.

### Old planters and harvesters (1.4.7)
OLD, `forustry\cultivation\planters\Planter.java:21-653` (base: soil, ground, waste, germling slots 0/4/8; blueprints site, soil, plantation; requiresSoil, requiresGermling; cropProviders). `forustry\cultivation\harvesters\Harvester.java:18-465` (base: area 21x13x21, offset -10,-2,-10, 8 harvest slots, windfall slots, doWork). Blocks: BlockPlanter, BlockHarvester (`forustry\cultivation\gadgets\`), TilePlanter, TileHarvester, GUIs GuiPlanter and subclasses, GuiArboretum, ContainerArboretum, `forustry\cultivation\PackagesCultivation.java:33-363`.

| class | type | lang name (tile.planter.N / tile.harvester.N) | soil / ground | crop providers | notes |
|---|---|---|---|---|---|
| PlanterSaplings | planter | Arboretum (planter.0) | ForustryBlock.soil meta 0 / same | arborealCrops | blueprints saplingSoil, saplingPlantation 13x1x13 |
| PlanterSeeds | planter | Farm (planter.1) | amq.y (unmapped) / amq.aD (unmapped) | cerealCrops | wheatSoil, wheatPlantation 15x1x15 |
| PlanterRubber | planter | Rubber Farm (planter.2) | ForustryBlock.soil meta 0 | CropProviderRubber if IC2 | rubberSoil, rubberPlantation 13x1x13 |
| PlanterHerbaceous | planter | Pumpkin Farm (planter.3) | amq.y / amq.aD (unmapped) | herbaceousCrops | pumpkinArea 13x7x13 |
| PlanterBog | planter | Peat Bog (planter.4) | ForustryBlock.soil meta 1 | none (requiresGermling false) | bogEarth 15x1x15 |
| PlanterMushroom | planter | Mushroom Farm (planter.5) | amq.bB / amq.bB (unmapped) | fungalCrops | mushroomFarm 17x10x17 |
| PlanterNetherwarts | planter | Infernal Farm (planter.6) | amq.bf / amq.bf (unmapped) | infernalCrops | netherwartSoil 15x1x15 |
| HarvesterSapling | harvester | Logger (harvester.0, by class) | n/a | arborealCrops | default area 21x13x21 |
| HarvesterSeeds | harvester | Combine (harvester.1) | n/a | cerealCrops | not side sensitive |
| HarvesterRubber | harvester | Rubber Tree Harvester (harvester.2) | n/a | CropProviderRubber if IC2, windfall from provider | doWork overridden |
| HarvesterHerbaceous | harvester | Pumpkin Harvester (harvester.3) | n/a | herbaceousCrops | not side sensitive |
| HarvesterPeat | harvester | Turbary (harvester.4) | n/a | CropProviderPeat | area 21x6x21 |
| HarvesterCacti | harvester | Cacti Harvester (harvester.5) | n/a | succulentCrops | area 21x6x21 |
| HarvesterMushroom | harvester | Mushroom Picker (harvester.6) | n/a | fungalCrops | not side sensitive |
| HarvesterReeds | harvester | Sugar Cane Harvester (harvester.7) | n/a | poaleCrops | area 21x6x21 |
| HarvesterNetherwart | harvester | Infernal Harvester (harvester.8) | n/a | infernalCrops | not side sensitive |

Lang names are matched by the class's crop type and the tile.harvester/tile.planter key order; the getName() bodies of the harvesters were not read, so harvester names are the lang text by matching class, not by a read getName(). Soil "amq.y" etc. are 1.4.7 obfuscated Block fields, unmapped in the repo (not found in the 1.7.10 csv).

### Old farm (1.4.7)
OLD PluginForustryFarming (`forustry\plugins\PluginForustryFarming.java:68-354`): preInit 91-131: farm block id 1395 (BlockFarm, pickaxe level 0), mushroom id 1375, the same farmable lists as NEW plus farmVegetables; lowResource triggers (ids 621-627: liquid 50%/25%, soil 128/64/32, fertilizer 50%/25%). Farm logics OLD-only: FarmLogicPoale, FarmLogicVegetable (table). OLD-only planters/harvesters: all listed in the table. OLD farm recipes: Tree and farm recipes.

### Tree and farm recipes
NEW, PluginArboriculture.registerRecipes (`PluginArboriculture.java:172-307`):
- smelting: all logs (meta 32767) to charcoal (meta 1), xp 0.15, 1 output.
- per wood (29x), shapeless: 4 planks from 1 log; 4 fireproof planks from 1 fireproof log.
- per wood, priority: 6 slabs from "###" of planks (3 planks); 6 fireproof slabs from fireproof planks.
- per wood: 3 fences "#X#","#X#" (planks # , stickWood X); 3 fireproof fences.
- per wood: 4 stairs "#  ","## ","###" from planks; 4 fireproof stairs.
- when FACTORY and APICULTURE: fabricator (fluid glass 500), per wood: 1 fireproof log from logs + refractory wax ring; 5 fireproof planks "X#X","#X#","X#X" from planks + refractory wax. (58 recipes)
- when FACTORY: carpenter (100 ticks, water 2000) treealyzer "X#X","X#X","RDR" (pane glass, copper ingot, redstone dust, diamond).
- when FACTORY: squeezer (time 20 cherry: seed oil 5x, mulch 5 arg), (60 walnut: seed oil 18x, arg 5), (70 chestnut: seed oil 22x, arg 2), (10 lemon: juice 2x, arg floor 0.5x mulch), (10 plum: juice floor 0.5x, arg 3x mulch), (10 papaya: juice 3x, arg floor 0.5x mulch), (10 dates: juice floor 0.25x, arg 1x mulch). Multipliers come from game mode settings (squeezer.liquid.seed, squeezer.liquid.apple, squeezer.mulch.apple).
- when FACTORY: fermenter, sapling into biomass, yield setting fermenter.yield.sapling.
- grafter "  B"," # ","#  " (ingotBronze B, stickWood #).
- analyzer (core block) "XTX"," Y ","X X" (sturdyCasing Y, treealyzer T, bronze ingot X).
- ARBCHEST " # ","XYX","XXX" (blockGlass #, treeSapling X, chestWood Y).
Counts: 303 registered calls (236 unconditional, 9 FACTORY, 58 FACTORY and APICULTURE).

OLD, PluginForustryArboriculture.registerRecipes (`PluginForustryArboriculture.java:243-316`): 16 planks, 16 slabs, 16 fences, 16 stairs (shapeless or shaped as NEW), treealyzer, 3 squeezer (cherry, walnut, chestnut), fermenter sapling, grafter. 70 registrations.

NEW, PluginFarming.registerRecipes (`PluginFarming.java:246-287`): for each of the 11 farm textures (55 registrations): basic "I#I","WCW" (texture base #, slabWood W, tin tube C, copper ingot I); gearbox " # ","TTT" (gearTin); hatch " # ","TDT" (gearTin, trapdoor D); valve " # ","XTX" (gearTin, blockGlass); control " # ","XTX" (gold tube, redstone dust). Solder recipes (15): managed layout copper tube to farmArborealManaged, tin to farmPeatManaged, bronze to farmCerealManaged, iron to farmVegetableManaged, blaze to farmInfernalManaged, apatite to farmShroomManaged; manual layout copper to farmOrchardManual, tin to farmPeatManual, bronze to farmCerealManual, iron to farmVegetableManual, gold to farmSucculentManual, diamond to farmPoalesManual, obsidian to farmGourdManual, apatite to farmShroomManual, lapis to farmCocoaManual. 70 registrations in total.

OLD, PluginForustryFarming.registerRecipes (`PluginForustryFarming.java:299-353`):
- basic: for each TileFarm.EnumFarmBlock value, shaped "I#I","WCW" (# block's crafting ingredient, W "slabWood", C ForustryItem tubes meta 1, I "ingotCopper"), output farm meta 0 with that texture's NBT (count = number of EnumFarmBlock values, not read).
- gearbox " # ","TTT" (# basic, T "gearTin") = farm meta 2, keeps NBT.
- hatch " # ","TDT" (T "gearTin", D amq.bn unmapped) = farm meta 3, keeps NBT.
- valve " # ","XTX" (T "gearTin", X amq.P unmapped) = farm meta 4, keeps NBT.
- control " # ","XTX" (T tubes meta 4, X up.aC unmapped) = farm meta 5, keeps NBT.
- uncrafting: registerUncraftingRecipes only when crafting farms is off and uncrafting is on.
- solder, managed layout: tubes meta 0 farmArborealManaged, 1 farmPeatManaged, 2 farmCerealManaged, 3 farmVegetableManaged, 7 farmInfernalManaged, 10 farmShroomManaged.
- solder, manual layout: tubes meta 0 farmOrchardManual, 1 farmPeatManual, 2 farmCerealManual, 3 farmVegetableManual, 4 farmSucculentManual, 5 farmPoalesManual, 6 farmGourdManual, 10 farmShroomManual, 11 farmCocoaManual; meta 8 farmRubberManual only if PluginIC2.resin and rubberwood are non-null.
OLD farm recipe ingredients amq.bn, amq.P, up.aC are 1.4.7 obfuscated and unmapped.

### Tree and farm hazards and hooks
- World tree generation and leaves ticking: WorldGenArboriculture places trees in the world and TileLeaves/TileFruitPod tick (pollination, ripening). Needs a world-generation hook and a block tick hook (leaves, fruit pods, saplings growing into trees).
- Genetic growth: sapling growth decides a species from the genome; mutations with temperature and humidity restrictions (Willow, Sipiri) need biome temperature and humidity queries (EnumTemperature WARM/HOT, EnumHumidity DAMP; 1.4.7 used numeric ranges).
- Fireproof planks and logs: the fireproof flag is stored per block (state), not by item name.
- Farm multiblock: rectangular controller validation of the farm, farmland platform (smooth sandstone, brick, stone brick), water from valve blocks, fertilizer item consumption; needs multiblock and fluid hooks.
- Farm circuits: chipset (circuit) insertion into sockets, layouts per farm type, solder recipes; needs the socket/circuit hook from rekkit_core if present.
- Planter and harvester (OLD): scan and place/break in a 21x13x21 (or 21x6x21) area, owned by a GameProfile, with windfall and dump to pipes or inventories; needs block break/place with owner and item dump hooks.
- Dungeon loot (PluginArboriculture.registerDungeonLoot), village trades (VillageHandlerArboriculture), fuel burn time (fuelBurnTimeEvent, FuelHandler): loot, villager trade and fuel hooks.
- Ore dictionary registration (logWood, plankWood, slabWood, fenceWood, stairWood, treeSapling, treeLeaves) and sapling/leaves items: ore-dict hook.
- Commands: PluginArboriculture.preInit adds a tree command (CommandTree, OLD too): command hook.
- Packets: PacketRipeningUpdate (ripening sync): packet hook.
- Keys, config: not read (Config.java out of scope).
- Not found: no key bindings in these modules; the NEW farming module has no commands.

### Blocks and items outlined (feature files)
- Wood-typed, per wood (29): log, planks, slab, stairs, fence and each fireproof version (290 entries). Double slabs (slabsDouble, slabsDoubleFireproof) are the same wood meta, not listed.
- Arboriculture: sapling_ge, leaves, fruit_pod, arboriculture_chest.
- Farming: mushroom, farm_basic, farm_band, farm_gearbox, farm_hatch, farm_valve, farm_control (one id per farm type; brick texture variants are NBT).
- Items: sapling, pollen_fertile, treealyzer, grafter, grafter_proven, fruit_cherry/walnut/chestnut/lemon/plum/dates/papaya (ItemFruit meta 0-6, core class).
- 1.4.7 only: 7 planters, 9 harvesters.
- Features: tree species and mutations, leaves, fruit pods, farm logics, farm block, multiblock, GUI, circuit layouts, farmables; 1.4.7 species Palm and Boojum.

### Open items (not settled here)
- 1.4.7 obfuscated names (amq.y, amq.aD, amq.bB, amq.bf, amq.bn, amq.P, amq.x, up.j, up.aC, up.aW) have no mapping in the repo's csv files: Planter soils, Crops ground and resource, and farm recipe ingredients stay unmapped.
- NEW Ender germling list (farmEnder) is not registered in PluginFarming.preInit; source not found.
- NEW FarmLogicCrops and the NEW logic bases other than Watered were not outlined; their fertilizer and water are as stated above.
