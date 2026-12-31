# Forustry map: core, circuits, fluids, factory, energy

Sources: NEW = forestry_1.7.10-4.2.16.64 (wins where both versions share a feature). OLD = forustry (tagged "version": "1.4.7" where only OLD has it). Names from assets/forestry/lang/en_US.lang in the NEW jar. Java read: BlockRegistryCore, ItemRegistryCore, ItemRegistryFluids, BlockRegistryFactory, BlockRegistryEnergy, PluginCore, PluginFluids, PluginFactory, PluginEnergy, Fluids, Circuit, EnumElectronTube, EnumCircuitBoardType, ItemCraftingMaterial, ItemFruit, BlockCoreType, BlockEngineType, BlockFactoryTesrType, BlockFactoryPlainType, BlockResourceOre, BlockResourceStorage, BlockSoil, the factory and engine tiles' constructors, and OLD PluginForustryCore, PluginForustryEnergy, PluginForustryFactory, ForustryItem, ForustryBlock.

Left out: copper ingot, copper ore, copper block (Minecraft 26.4.1 has them); their recipes are listed below and marked. Tin and bronze are shared materials (shared_with rekkit_core).

Not read: PluginCore.FuelHandler (line 304), Bottler, Centrifuge, Worktable and Analyzer process bodies, TilePowered and TileMill base classes, the Circuit subclass constants' limits, OLD machine and engine block meta.

### Core blocks and items

- Registry: BlockRegistryCore (core, soil, resources, resourceStorage), ItemRegistryCore (40 item fields), ItemRegistryFluids (3 empty containers plus one per fluid and container type). Registration names differ from field names: sturdyMachine, hardenedMachine, chipsets, iodineCapsule, oakStick, naturalistHelmet, thermionicTubes.
- BlockCore (BlockCoreType): ANALYZER meta 0, ESCRITOIRE meta 1. Analyzer tile: honey tank 10000, TilePowered("analyzer", 800, 5000). Escritoire: TileBase, no tank.
- BlockSoil (SoilType): humus meta 0, bog earth meta 1, peat meta 2 (lang). Bog earth and peat are created by the carpenter and by natural growth (not read).
- BlockResourceOre (ResourceType APATITE, COPPER, TIN): apatite ore, copper ore (vanilla, left out), tin ore.
- BlockResourceStorage (ResourceType APATITE, COPPER, TIN, BRONZE): block of apatite, block of copper (left out), block of tin, block of bronze. Meta 0, 1, 2, 3 in lang order.
- ItemElectronTube (EnumElectronTube, 13 types, colour pairs in the enum): COPPER, TIN, BRONZE, IRON, GOLD, DIAMOND, OBSIDIAN, BLAZE, RUBBER, EMERALD, APATITE, LAPIS, ENDER (meta 0 to 12, lang ex-0 to ex-12).
- ItemCircuitBoard (EnumCircuitBoardType): BASIC 1 socket, ENHANCED 2, REFINED 3, INTRICATE 4. Colours 7196662, 13335602, 13224393, 14863211; base colour 1644825.
- ItemCraftingMaterial (7 variants, definition order): pulsatingDust 0, pulsatingMesh 1, silkWisp 2, wovenSilk 3, dissipationCharge 4, iceShard 5, scentedPaneling 6.
- ItemFruit (EnumFruit, 7 types): CHERRY 0, WALNUT 1, CHESTNUT 2, LEMON 3, PLUM 4, DATES 5, PAPAYA 6. Each registers an ore dictionary entry.
- ItemSolderingIron: setMaxDamage(5), not repairable (method name not confirmed). Used with ItemInventorySolderingIron for layouts.
- Bronze tools: ItemForustryTool bronze pickaxe and shovel, harvest level 3, each broken into a broken pickaxe or shovel. Kits: ItemAssemblyKit (kitPickaxe, kitShovel) hold the tool and a carton.
- ItemWrench, ItemPipette (pipette empties tanks, see hints), ItemArmorNaturalist (spectacles), ItemResearchNote, ItemForustryBonemeal (fertilizer compound). Their behaviour is not read.
- OLD only (version 1.4.7): vialCatalyst (ItemForustry, ForustryItem field, created in PluginForustryCore.registerItems line 129; no lang name). OLD liquid items (liquidBiomass, liquidBiofuel, liquidSeedOil, liquidJuice, liquidHoney, liquidMead, liquidGlass, liquidIce, bucket and can item fields) are replaced by NEW fluid containers.

### Circuits

- Circuit (abstract class, NEW): uid "forustry.<name>", requiresDiscovery flag, limit (default 1), registered in ChipsetManager.circuitRegistry from its constructor. Named constants: energyElectricChoke1, energyElectricEfficiency1, energyElectricBoost1, energyElectricBoost2, farm* (managed and manual, 20 constants), machineSpeedUpgrade1, machineSpeedUpgrade2, machineEfficiencyUpgrade1.
- Effects from lang text (not Java): Electric Choke -10 RF/t output, -2 EU/t intake; Electric Efficiency -1 EU/t; Electric Boost I +20 RF/t, +7 EU/t; Electric Boost II +40 RF/t, +15 EU/t; Speed Boost I +12.5% speed, +5% power; Speed Boost II +25%, +10%; Machine Efficiency -10% power.
- Layouts: "machine.upgrade" (CircuitSocketType.MACHINE, registered in PluginFactory.preInit) and "engine.tin" (electric engine, in lang). Solder recipes map tubes onto that layout (see Core recipes).
- OLD only (version 1.4.7): energyDampener1 (legacy id 2, "Fire Dampener" in lang, not a NEW Circuit constant). OLD legacy mappings: energyChoke1 (1), energyDampener1 (2), energyEfficiency1 (3), energyBoost1 (4), energyBoost2 (5).

### Fluids

- Fluids enum (NEW), 17 constants. Created as Forge fluids in PluginFluids.createFluid for the 11 forestryFluids: ETHANOL, BIOMASS, GLASS, HONEY, LEGACY_HONEY, ICE, JUICE, MILK, SEEDOIL, SHORT_MEAD, MEAD. Fluid block created (BlockForustryFluid) only where makeBlock is overridden: ETHANOL, BIOMASS, GLASS, HONEY, ICE, JUICE, MILK, SEEDOIL, SHORT_MEAD, MEAD (10 blocks; constructor numbers 300, 100, 0, 2 are the block's arguments, not read further). LEGACY_HONEY has no block.
- Fluid properties: colour, density, viscosity per constant (ETHANOL 790/1000, BIOMASS 400/6560, GLASS 2400/10000, HONEY 1420/73600, ICE 920/1000, MILK 1030/3000, SEEDOIL 885/5000, SHORT_MEAD 1000/1200, MEAD 1000/1200). Temperature 295 K default, GLASS 1200 K, ICE 265 K.
- Container types per fluid: BUCKET, CAN, CAPSULE, REFRACTORY. ETHANOL, BIOMASS, HONEY, ICE, JUICE, SEEDOIL, SHORT_MEAD, MEAD: all four. GLASS: BUCKET only. WATER: CAN, CAPSULE, REFRACTORY. LAVA: CAN, REFRACTORY. FUEL, OIL: CAN, CAPSULE, REFRACTORY. MILK: vanilla milk bucket as its bucket (not a Forustry item). CREOSOTE, STEAM, LEGACY_HONEY: no containers.
- Container item names: type key + fluid key (bucket, can, waxCapsule, refractory + Ethanol, Biomass...). Empties: canEmpty "Can", waxCapsuleEmpty "Wax Capsule", refractoryEmpty "Refractory Capsule".
- Fluid containers exist only when the fluid is registered; OIL and FUEL are not created by this mod (no fluid in forestryFluids), so their six containers are left out of the feature list.
- Squeezer container recipes (PluginFluids.doInit): empty can + tin ingot, empty wax capsule + beeswax, empty refractory capsule + refractory wax, each with a remnant chance.
- Generator fuels (PluginFluids.doInit): ethanol 32 * setting mode:fuel.ethanol.generator (normal 0.75), rate 4; biomass 8 * setting mode:fuel.biomass.generator (normal 0.75), rate 1.

### Factory machines

- BlockFactoryTesrType (TESR, 8 types, meta = ordinal): BOTTLER 0, CARPENTER 1, CENTRIFUGE 2, FERMENTER 3, MOISTENER 4, SQUEEZER 5, STILL 6, RAINMAKER 7.
- BlockFactoryPlainType (3 types): FABRICATOR 0 (Thermionic Fabricator), RAINTANK 1, WORKTABLE 2. Faces set in preInit.
- Bottler: TilePowered("bottler", 1100, 4000), resource tank 10000 (StandardTank). Process not read.
- Carpenter: TilePowered("carpenter", 1100, 4000), energy per work cycle 2040, FilteredTank 10000 (carpenter recipe fluids), 10-slot ghost crafting grid, craft preview. Recipes below.
- Centrifuge: TilePowered("centrifuge", 800, 5000), socket-able (ISocketable). Process not read.
- Fermenter: TilePowered("fermenter", 2000, 8000), energy per work cycle 4200, input tank 10000 (recipe inputs), product tank 10000 (output).
- Moistener: TileBase("moistener"), water tank 10000 (FluidRegistry.WATER filter). Recipes in the moistener manager (see Core recipes); process body not read.
- Squeezer: TilePowered("squeezer", 1100, 5000), output tank 10000 (OUTPUT mode).
- Still: TilePowered("still", 1100, 8000), input 10000 (INPUT), output 10000 (OUTPUT). Cycles per unit from the recipe.
- Rainmaker: TileMillRainmaker extends TileMill, speed 0.01, accepts a rain substrate item (iodine charge, dissipation charge) that the player inserts to set charge; rainSubstrate fuels: iodine charge 10000 duration, 0.01 charge rate; dissipation charge 0.075 charge rate.
- Raintank: TileBase("raintank"), water tank 30000, collects rain and needs energy to bottle it (hint text).
- Thermionic fabricator (FABRICATOR): TilePowered("fabricator", 1100, 3300), energy per work cycle 200, molten glass tank 8000 (INTERNAL), heat max 5000, ghost crafting 9.
- Worktable: TileBase("worktable") with RecipeMemory and a 10-slot ghost crafting display (ctor body not read in full).
- Escritoire and analyzer use BlockCoreType (see Circuits and Core blocks).
- OLD (version 1.4.7): PluginForustryFactory registers recipe managers in preInit (carpenter, moistener, centrifuge, still, bottler, squeezer, fermenter, fabricator). OLD machines were gadget blocks (BlockMachine, BlockMill) with meta; NEW replaces them with the 11 types above.

### Energy engines

- BlockEngineType (5 types): ELECTRIC 0 (Electrical Engine), PEAT 1 (Peat-fired Engine), BIOGAS 2 (Biogas Engine), GENERATOR 3 (Bio Generator), CLOCKWORK 4 (Clockwork Engine).
- PluginEnergy.preInit adds PEAT, BIOGAS and (if setting energy.engine.clockwork) CLOCKWORK. ELECTRIC and GENERATOR are not added in any method read; their registration is not found.
- TileEngine base: TileEngine(hintKey, maxHeat, maxEnergy). Heat, piston speed, energy output via EnergyManager, canConnectEnergy.
- Peat engine: TileEnginePeat("engine.copper", maxHeat 10000, maxEnergy 200000). Fuel: copper engine fuel map (peat args 10, 5000; bituminous peat args 20, 6000; meaning of the two numbers not read). Ash output: 7500 per item. Burn time and duration from fuel.
- Biogas engine: TileEngineBiogas("engine.bronze", 10000, 300000). Fuel tank 10000 (filtered to bronze engine fuels), heating tank 10000 (lava only, INPUT), burn tank 1000 (INTERNAL). Fuels: biomass (50, 2500*setting mode:fuel.biomass.biogas (normal 0.75), 1), water (10, 1000, 3), milk (10, 10000, 3), seed oil (30, 2500, 1), honey (20, 2500, 1), juice (10, 2500, 1).
- Clockwork engine: TileEngineClockwork(null, 300000 heat, 10000 energy). Constants: wind exhaustion 0.05, wind tension base 0.5, wind delay 10, heat max 300000, energy per cycle 2, wind max 8.0. Damage source "engine.clockwork".
- Electric engine: TileEngineElectric("engine.tin", 3000, 100000). Socket inventory (1 slot), energy config, IC2 energy sink (tier 3) when IC2 present, 'euConfig'.
- Bio generator: TileGenerator("generator"), maxEnergy 30000, resource tank 10000 (filtered to generatorFuel keys), IC2 source 30000 when IC2 present. Fuels: ethanol (rate 4), biomass (rate 1) from PluginFluids.doInit.
- OLD (version 1.4.7): PluginForustryEnergy.preInit creates ForustryBlock.engine (one block, meta per engine), registers five circuit legacy mappings, and registerItems is empty. Engine tiles are the same family.

### Mode defaults

Easy has no cfg file: its column is the GameMode constructor default (forustry/core/config/GameMode.java). Normal and hard are assets/extracted/forestry/agrarian/config/forestry/gamemodes/NORMAL.cfg and HARD.cfg. Values are the setting numbers (multipliers for fuel and energy, counts for recipe outputs, cycles and yields as stated).

| key | easy | normal | hard |
|---|---|---|---|
| energy.demand.modifier | 1.0 | 1.5 | 4.0 |
| energy.engine.clockwork | true | true | true |
| farms.fertilizer.value | 2000 | 1000 | 500 |
| fuel.ethanol.combustion | 1.0 | 0.75 | 0.5 |
| fuel.ethanol.generator | 1.0 | 0.75 | 0.5 |
| fuel.biomass.generator | 1.0 | 0.75 | 0.5 |
| fuel.biomass.biogas | 1.0 | 0.75 | 0.5 |
| recipe.output.can | 12 | 10 | 8 |
| recipe.output.capsule | 4 | 3 | 2 |
| recipe.output.refractory | 4 | 3 | 2 |
| recipe.output.fertilizer.apatite | 8 | 6 | 5 |
| recipe.output.fertilizer.ash | 16 | 10 | 0 |
| recipe.output.compost.wheat | 4 | 2 | 1 |
| recipe.output.compost.ash | 1 | 1 | 1 |
| recipe.output.humus.compost | 8 | 8 | 8 |
| recipe.output.humus.fertilizer | 8 | 8 | 8 |
| recipe.output.bogearth.bucket | 6 | 4 | 4 |
| recipe.output.bogearth.can | 8 | 6 | 5 |
| fermenter.cycles.fertilizer | 200 | 200 | 100 |
| fermenter.cycles.compost | 250 | 250 | 150 |
| fermenter.value.fertilizer | 56 | 56 | 56 |
| fermenter.value.compost | 48 | 48 | 48 |
| fermenter.yield.sapling | 250 | 250 | 50 |
| fermenter.yield.cactus | 50 | 50 | 10 |
| fermenter.yield.wheat | 50 | 50 | 10 |
| fermenter.yield.cane | 50 | 50 | 10 |
| fermenter.yield.mushroom | 50 | 50 | 10 |
| squeezer.liquid.apple | 200 | 100 | 60 |
| squeezer.liquid.seed | 10 | 5 | 3 |
| squeezer.mulch.apple | 20 | 10 | 8 |

### Core recipes

Shape strings are the Java patterns. "dict:<name>" is an ore dictionary entry. "mode:<key>" is an output count read from a mode setting whose default is not found in the Java read. Count is 1 unless stated. Time is the Java argument when given; "not set" when the Java gives none.

Crafting and smelting (PluginCore.registerRecipes and registerCrates):
- Smelting apatite ore -> apatite, xp 0.5 (furnace; time vanilla).
- Smelting tin ore -> tin ingot, xp 0.5.
- Smelting copper ore -> copper ingot, xp 0.5. Vanilla copper, noted only.
- Smelting peat -> ash, xp 0.
- Shapeless bronze ingot x4 from tin ingot + 3 copper ingots (only if Config craft bronze enabled).
- Sturdy casing (sturdyMachine): "###","# #","###", # = bronze ingot.
- Tin can: " # ","# #", # = tin ingot; output mode:recipe.output.can (normal 10).
- Bronze gear: " # ","#X#"," # ", # = bronze ingot, X = dict:gearStone if present else copper ingot.
- Copper gear: same, # = copper ingot. Tin gear: same, # = tin ingot.
- Bronze pickaxe: " X "," X ","###", # = bronze ingot, X = dict:stickWood.
- Bronze shovel: " X "," X "," # ", # = bronze ingot, X = dict:stickWood.
- Pickaxe kit: shapeless bronze pickaxe + carton. Shovel kit: shapeless bronze shovel + carton.
- Spectacles (naturalistHelmet): " X ","Y Y", X = bronze ingot, Y = dict:paneGlass.
- Wrench: "# #"," # "," # ", # = bronze ingot.
- Compost (fertilizerBio): " X ","X#X"," X ", # = dirt, X = dict:cropWheat; output mode:recipe.output.compost.wheat (normal 2).
- Compost from ash: same, X = dict:dustAsh; output mode:recipe.output.compost.ash (normal 1).
- Fertilizer (fertilizerCompound) from apatite: " # "," X "," # ", # = dict:sand, X = dict:gemApatite; output mode:recipe.output.fertilizer.apatite (normal 6).
- Fertilizer from ash: "###","#X#","###", # = dict:dustAsh, X = dict:gemApatite; output mode:recipe.output.fertilizer.ash (normal 10).
- Humus from compost: "###","#X#","###", # = dirt, X = fertilizerBio; output mode:recipe.output.humus.compost (normal 8) (soil, meta 0).
- Humus from fertilizer: same, X = fertilizerCompound; output mode:recipe.output.humus.fertilizer (normal 8).
- Bog earth from bucket: "#Y#","YXY","#Y#", # = dirt, X = bucket, Y = dict:sand; output mode:recipe.output.bogearth.bucket (normal 4).
- Bog earth from can (canWater), wax capsule (water), refractory (water), same pattern X = the water container; output mode:recipe.output.bogearth.can (normal 6). Three recipes.
- Silk wisp string: "#","#","#", # = craftingMaterial silkWisp, output minecraft:string.
- Pipette: "  #"," X ","X  ", X = dict:paneGlass, # = minecraft:wool (any damage).
- Apatite storage block: "###" x3, # = dict:gemApatite. Shapeless 9 apatite from block of apatite.
- Tin storage block: "###" x3, # = dict:ingotTin. Shapeless 9 tin ingots from block of tin.
- Bronze storage block: "###" x3, # = dict:ingotBronze. Shapeless 9 bronze ingots from block of bronze.
- Copper storage block and shapeless 9 copper ingots: vanilla copper, noted only.

Squeezer container recipe (PluginFluids.doInit): time 10 with each container: can -> tin ingot (chance 0.05), wax capsule -> beeswax (0.1), refractory capsule -> refractory wax (0.1).

Engine crafting (PluginEnergy.registerRecipes):
- Peat engine: "###"," X ","YVY", # = dict:ingotCopper (3), X = dict:blockGlass, Y = dict:gearCopper (2), V = minecraft:piston.
- Biogas engine: same pattern, # = dict:ingotBronze, Y = dict:gearBronze.
- Clockwork engine (if energy.engine.clockwork): "###"," X ","ZVY", # = dict:plankWood, X = dict:blockGlass, Y = minecraft:clock, Z = dict:gearCopper, V = piston.
- Electric engine and bio generator: no recipe in the code read.

Factory crafting (PluginFactory.registerRecipes), fabricator recipes use fluid mB:
- Copper electron tube x4: 500 mB molten glass, " X ","#X#","XXX", # = dict:dustRedstone, X = dict:ingotCopper (5). Tin tube x4: X = dict:ingotTin. Bronze tube x4: X = dict:ingotBronze. Iron tube x4: X = dict:ingotIron. Gold tube x4: X = dict:ingotGold. Diamond tube x4: X = dict:gemDiamond. Emerald tube x4: X = dict:gemEmerald. Apatite tube x4: X = dict:gemApatite. Lapis tube x4: X = lapis dye (meta 4). Obsidian tube x4: X = obsidian block. Blaze tube x4: X = blaze powder. Ender tube x4: # = minecraft:ender_pearl, X = minecraft:end_stone meta 0.
- Stained glass (16 dye colours, only with apiculture): 4000 mB molten glass, "#","X", # = dict:dyeX (colour i, meta 15 - i), X = propolis wildcard. Output 4 stained glass.
- Clear glass from propolis: 4000 mB, "#","X" with X = propolis wildcard; output 4 minecraft:glass.
- Carpenter, box and fluid per recipe below (time in ticks = Java argument).

Fabricator smelting (fabricatorSmeltingManager, melting point):
- Glass block -> 1000 mB glass, melting 1000. Glass pane -> 375 mB, 1000. Sand -> 1000 mB, 3000. Red sand -> 1000 mB, 3000. Sandstone (meta 0, 1, 2) -> 4000 mB, 4800.

Squeezer (squeezerManager, time 10 unless shown):
- Apple -> juice (setting mode:squeezer.liquid.apple (normal 100) mB) + mulch (setting mode:squeezer.mulch.apple (normal 10)).
- Carrot -> juice + mulch, same settings.
- Wheat seeds -> seed oil (setting mode:squeezer.liquid.seed (normal 5) mB). Potato -> seed oil. Poisonous potato -> seed oil.
- Phosphor x2 + cobblestone -> 1600 mB lava.
- Cactus -> 500 mB water.
- Snowball + ice shard x4 -> 4000 mB ice.

Still (stillManager, cycles per unit):
- 10 mB biomass -> 3 mB ethanol, 100 cycles.
- 1000 mB legacy honey -> 1000 mB honey, 1 cycle (only if legacy honey fluid registered).

Moistener (moistenerManager, time argument):
- Wheat seeds -> minecraft:mycelium, 5000.
- Cobblestone -> minecraft:mossy_cobblestone, 20000.
- Stone brick -> mossy stone brick (meta 1), 20000.
- Factory preInit moistener resources: wheat -> mouldy wheat (0, 300), mouldy wheat -> decaying wheat (1, 600), decaying wheat -> mulch (2, 900).

Fermenter (addFermenterRecipes, biomass fluid, yield setting):
- Saplings meta 0 to 5 -> biomass, yield mode:fermenter.yield.sapling (normal 250).
- Cactus -> biomass, yield mode:fermenter.yield.cactus (normal 50). Wheat -> biomass, yield mode:fermenter.yield.wheat (normal 50). Potato -> biomass, 2 * yield wheat (normal 2 x 50 = 100). Sugar cane -> biomass, yield mode:fermenter.yield.cane (normal 50). Brown and red mushroom -> biomass, yield mode:fermenter.yield.mushroom (normal 50).
- Preinit fermenter fuels: fertilizer compound (value and cycles from mode:fermenter.value.fertilizer (normal 56) and mode:fermenter.cycles.fertilizer (normal 200)), compost (fertilizerBio and mulch, mode:fermenter.value.compost (normal 48) and mode:fermenter.cycles.compost (normal 250)).

Carpenter (carpenterManager: time, fluid mB, box, output, shape):
- 50, seed oil 250, no box: impregnated casing, "###","# #","###", # = dict:logWood (8).
- 50, seed oil 500, no box: escritoire block (meta 1), "#  ","###","# #", # = dict:plankWood (6).
- 10, seed oil 100, no box: impregnated stick x2, "#","#", # = dict:logWood.
- 5, water 250, no box: wood pulp x4, "#", # = dict:logWood.
- 5, water 250, no box: paper x1, "#","#", # = dict:pulpWood.
- 5, water 1000, no box: humus x9, "###","#X#","###", # = dirt (8), X = mulch.
- 5, water 1000, no box: bog earth x8, "#X#","XYX","#X#", # = dirt (4), X = dict:sand (4), Y = mulch.
- 75, water 5000, no box: hardened casing, "# #"," Y ","# #", # = dict:gemDiamond (4), Y = sturdy casing.
- 20, water 1000, no box: basic circuit board, "R R","R#R","R R", # = dict:ingotTin, R = dict:dustRedstone (6).
- 40, water 1000, no box: enhanced circuit board, "R#R" x3, # = dict:ingotBronze (3), R = redstone (6).
- 80, water 1000, no box: refined circuit board, "R#R" x3, # = dict:ingotIron (3), R = redstone (6).
- 80, water 1000, no box: intricate circuit board, "R#R" x3, # = dict:ingotGold (3), R = redstone (6).
- 40, water 1000, no box: soldering iron, " # ","# #","  B", # = dict:ingotIron (3), B = dict:ingotBronze.
- 5, water 1000, no box: iodine charge (apiculture), "Z#Z","#Y#","X#X", # = pollen cluster (4), X = gunpowder (2), Y = canEmpty, Z = honey drop (2).
- 5, water 1000, no box: dissipation charge (apiculture), "Z#Z","#Y#","X#X", # = royal jelly (4), X = gunpowder (2), Y = canEmpty, Z = honeydew (2).
- 5, water 1000, no box: carton x2, " # ","# #"," # ", # = dict:pulpWood (5).
- 10, water 500, no box: woven silk, "###" x3, # = silk wisp (9).
- 20, no fluid, box carton: bronze pickaxe kit output kitPickaxe, "###"," X "," X ", # = dict:ingotBronze (3), X = dict:stickWood (2).
- 20, no fluid, box carton: kit shovel, " # "," X "," X ", # = bronze ingot (1), X = stickWood (2).
- No time set, no fluid, no box: bronze ingot x2 from broken pickaxe; bronze ingot x1 from broken shovel.
- Pulsating mesh: 100 time, no fluid, " # ","###"," # ", # = pulsating mesh (5), output minecraft:ender_pearl.
- Mode-driven recipes in preInit of PluginFactory: none besides the fuels above.

Factory machine crafting (RecipeUtil.addRecipe):
- Bottler (factoryTESR BOTTLER): "X#X","#Y#","X#X", # = dict:blockGlass (4), X = canEmpty (4), Y = sturdy casing.
- Carpenter: "X#X","XYX","X#X", # = blockGlass (2), X = dict:ingotBronze (6), Y = sturdy casing.
- Centrifuge: "X#X","XYX","X#X", # = blockGlass (2), X = dict:ingotCopper (6), Y = sturdy casing.
- Fermenter: "X#X","#Y#","X#X", # = blockGlass (4), X = dict:gearBronze (4), Y = sturdy casing.
- Moistener: "X#X","#Y#","X#X", # = blockGlass (4), X = dict:gearCopper (4), Y = sturdy casing.
- Squeezer: "X#X","XYX","X#X", # = blockGlass (2), X = dict:ingotTin (6), Y = sturdy casing.
- Still: "X#X","#Y#","X#X", # = blockGlass (4), X = dict:dustRedstone (4), Y = sturdy casing.
- Rainmaker: "X#X","#Y#","X#X", # = blockGlass (4), X = dict:gearTin (4), Y = hardened casing.
- Thermionic fabricator (factoryPlain FABRICATOR): "X#X","#Y#","XZX", # = blockGlass (3), X = dict:ingotGold (4), Y = sturdy casing, Z = dict:chestWood.
- Raintank: "X#X","XYX","X#X", # = blockGlass (2), X = dict:ingotIron (6), Y = sturdy casing.
- Worktable: "B","W","C", B = minecraft:book, W = dict:craftingTableWood, C = dict:chestWood.

Solder recipes (ChipsetManager.solderManager, layout machine.upgrade):
- Electron tube EMERALD (1) -> circuit machineSpeedUpgrade1.
- Electron tube BLAZE (1) -> machineSpeedUpgrade2.
- Electron tube GOLD (1) -> machineEfficiencyUpgrade1.

Crates (PluginCore.registerCrates, registered with StorageManager.crateRegistry, not recipes): 52 crate entries, owned by the storage module; not mapped here.

### Core hazards and hooks

- Forge fluid registration: FluidRegistry.registerFluid with density, viscosity, temperature per Fluids constant; in-world fluid blocks via GameRegistry.registerBlock (ItemBlock). Needs a fluid hook (fluid + block + bucket pickup).
- FillBucketHook and TextureHook (PluginFluids lines 142, 172): fill-bucket for Forustry fluids and a texture hook. Needs fluid bucket and texture hooks.
- Ore dictionary: names registered in ItemRegistryCore and fruits (gemApatite, ingotCopper, ingotTin, ingotBronze, dustAsh, brickPeat, gearBronze, gearCopper, gearTin, itemBeeswax, pulpWood, one per fruit). Recipes depend on dict:* names (sand, logWood, plankWood, dustRedstone, ingotIron, ingotGold, gemDiamond, gemEmerald, chestWood, blockGlass, paneGlass, stickWood, cropWheat, craftingTableWood, dyeX). Needs an ore-dictionary hook.
- Crafting shapes with ore dictionary and wildcard inputs (propolis wildcard, wool wildcard meta 32767 for the pipette). Needs shaped recipes with tag inputs and wildcard damage.
- Custom recipe managers (carpenter, fabricator, fabricator smelting, squeezer, still, moistener, fermenter, solder, container recipe). None are vanilla; each is a Rekkit-side machine recipe table. Needs machine-recipe hooks, not vanilla crafting.
- Fuel managers: FuelManager.generatorFuel, copperEngineFuel, bronzeEngineFuel, fermenterFuel, moistenerResource, rainSubstrate. Needs a fuel registry hook (fluid and item keys).
- GameRegistry.registerFuelHandler(this) in PluginForustryCore preInit (OLD); NEW PluginCore getFuelHandler returns FuelHandler (line 304, body not read). Needs a burn-time hook; NEW FuelHandler not read.
- Tools: bronze pickaxe and shovel harvest level 3; soldering iron durability 5. Needs tool harvest-level and durability fields.
- Clockwork engine: damage source "engine.clockwork" (death message keys in lang), redstone-gated (isRedstoneActivated). Needs a custom damage source hook and redstone input.
- Rainmaker and raintank: weather checks (isRaining, notRaining, noRainBiome, noSkyRainTank, lang errors). Needs world rain, biome rainfall and sky-visibility hooks.
- Electric engine and bio generator: IC2 energy sink (tier 3) and source (30000) only when IC2 is present. Optional hooks, gated by PluginIC2.
- Peat engine: BuildCraft statements trigger (@Method modid BuildCraftAPI|statements, getExternalTriggers). Optional hook; not needed for the port.
- Commands: RootCommand, CommandVersion, CommandPlugins (console). Not needed.
- Mode settings: every recipe output, fuel value, fermenter cycle and squeezer amount reads ForustryAPI.activeMode (GameMode; defaults in the Mode defaults table). Needs a Rekkit mode table carrying the normal numbers.
- Config flags read by the core: Config.isCraftingBronzeEnabled, isFluidEnabled, isBlockEnabled, energy.engine.clockwork, apiculture module gate (PluginManager.Module.APICULTURE) for stained glass and iodine and dissipation recipes.
- Hook for the apiculture-dependent recipes: propolis wildcard, pollen cluster, royal jelly, honeydew, honey drop. These need the apiculture port first.
- Multi-version: OLD has item ids in Config (ids 5000..13556), which NEW drops; no hook needed.
