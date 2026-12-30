# forestry: farm_logic slice

Source: forestry 1.7.10 4.2.16.64 (NEW): `forestry/farming/logic/*` (39 classes), `forestry/farming/circuits/CircuitFarmLogic.java`,
`forestry/plugins/PluginFarming.java` (preInit 78-116, doInit 124-146, registerRecipes 246-287), `forestry/plugins/compat/PluginIC2.java`
(preInit rubber circuit line 139, registerRecipes 254-285), `forestry/plugins/compat/PluginExtraUtilities.java` (doInit 43-51), `forestry/farming/FarmHelper.java`.
The controller (`farm_block`) owns the housing, the farm tile and the farm's circuit slots; this slice owns what each logic plants, harvests and collects.

Trait the logics implement (`farm_block-controller`, mods/forestry/src/farm/controller.rs): `name`, `icon`, `sprite_sheet`, `fertilizer_consumption`,
`water_consumption(hydration)`, `accepts_resource`, `accepts_germling`, `accepts_windfall`, `set_manual`, `cultivate(x,y,z,dir,extent) -> bool`,
`harvest(x,y,z,dir,extent) -> Option<Vec<Crop>>` (None = the logic does not harvest), `collect() -> Option<Vec<ItemStack>>`. Java names: IFarmLogic.

### farm_logic: base
FarmLogic (abstract, FarmLogic.java:21-107). Fields: `housing` (IFarmHousing), `isManual`. `setManual(flag)` returns self.
`translateWithOffset(x,y,z,dir,step)` = housing position + dir.forge_vector * step. `setBlock` = world set with flag 3 (notify and send).
`isAirBlock` = material air. `isWaterSourceBlock` = water block at meta 0 (source, not flowing).
`collectEntityItems(toWorldHeight)`: the box is housing coords + offset to coords + offset + area; the top is the housing area top, or the world
height when `toWorldHeight` is true. Every EntityItem in the box that is not dead and is an accepted germling or windfall is copied and killed.
Used by Crops (`collect`, false), Arboreal (true) and the soil logics via `collect`.
Circuit side (CircuitFarmLogic.java:8-68): a board slot `i` writes `FarmDirection.values()[i]`; the logic is built with `new(housing)`,
then `setManual(isManual)`. Removal resets that slot. Board limit 4 (`setLimit(4)`). Circuits are `isCircuitable` only on IFarmHousing tiles.
Per logic the code path is `cultivate` (plant and maintain soil, water, crops), `harvest` (returns crops to break) and `collect` (returns items).
Abstract `isAcceptedWindfall` is the only accept method every logic must have; the others default to false in the logics that do not use them.

### farm_logic: soil and water
FarmLogicWatered (abstract, FarmLogicWatered.java:20-176). Fields: `ground` (the soil item), `resource` (the item the soil is made from), `produce`.
Constants: fertilizer 5, water `(int)(20 * hydration)`. `isAcceptedGround(stack)` = identical item to `ground` (Crops and Peat override it).
`cultivate(x,y,z,dir,extent)` = `maintainSoil` ? true : (not manual and `maintainWater` ? true : `maintainCrops(x, y+1, z)`).
`maintainSoil` (per i in 0..extent, position p = translate(x,y,z,i)): if the soil at p is not accepted ground and the housing has 1 resource, and the block
under p is in `FarmHelper.bricks`: if the block at p is not air and not replaceable, its drops go to `produce`, p becomes air and `trySetSoil(p)` returns;
otherwise, when not manual and p is not a water source, `trySetWater(p)` succeeds or `trySetSoil(p)` returns. If the block under p is not a brick the loop breaks.
`maintainWater(extent)`: per i, stop when the block under p is not a brick; `trySetWater(p)` returns true on success.
`trySetSoil(p)`: needs 1 `resource` in the farm inventory; sets `ground` (block and meta) at p; removes the resource.
`trySetWater(p)`: fails if p is a water source or `canPlaceWater` is false, or the housing has no 1000 mB water. Else drops go to `produce`, p becomes water source (meta 0), 1000 mB removed.
`canPlaceWater(p)`: false if any water source lies in the 5x5 square around p at the same height, or if any of the 3 cross tiles along x or along z (p +-1) is air.
Brick platform list (FarmHelper.java:15-17): brick_block, stonebrick, sandstone, nether_brick, quartz_block.

FarmLogicHomogeneous (abstract, FarmLogicHomogeneous.java:17-103). Fields: `resource`, `soilBlock`, `germlings` (list of IFarmable, copied in the ctor), `produce`.
`isAcceptedSoil(stack)` = identical to `soilBlock` (Arboreal overrides it). `isAcceptedGermling` = any germling accepts it. `isAcceptedWindfall` = any germling accepts it as windfall.
`cultivate(x,y,z,dir,extent)` = `maintainSoil(x, y, z)` ? true : `maintainGermlings(x, y+1, z, dir, extent)` (abstract, per logic).
`maintainSoil(x, yGround, z, dir, extent)`: returns false unless the housing has 1 `resource`. Per i: if the block at p is a brick, stop. If the soil at p is not the accepted soil: if the block under p is a brick, `produce` gets p's drops, p becomes `soilBlock` (block and meta), 1 resource removed, return true; otherwise stop the loop. Accepted soil lets the loop move on.

FarmLogicCrops (abstract, FarmLogicCrops.java:18-108, extends Watered). Ctor: `resource` = dirt (block field_150346_d), `ground` = farmland (field_150458_ak, meta 0), `seeds` = the list.
`isAcceptedGround` = Watered's or farmland (any meta, wildcard 32767). `isAcceptedGermling` / `isAcceptedWindfall` = any seed accepts it.
`collect()`: returns `produce`, then `produce = collectEntityItems(false)` (box stops at the farm area top, not the world).
`maintainCrops(x, y, z, dir, extent)`: per i, p = translate; if p is air or replaceable and the block under p is the ground item with meta > 0 (moist farmland), return `trySetCrop(p)`. Otherwise false.
`trySetCrop(p)`: the first seed whose `housing.plantGermling` succeeds.
`harvest(x,y,z,dir,extent)`: a Stack of crops; per i, p = translate(x, y+1, z, i), for each seed, `getCropAt(p)` non-null is pushed. Returns the stack.

FarmLogicGourd and the non-watered logics are listed in their own headings below.

### farm_logic: crop and farmable types
Crop (abstract, Crop.java:10-39): fields `world`, `position`. `harvest()` = null if not `isCrop(position)`, else `harvestBlock(position)`.
CropBlock (CropBlock.java:10-37): `block` and `meta`. isCrop = block equals and meta equals. harvestBlock = the block's drops at meta, destroy effect, block set to air (flag 2 via removal).
CropRubber (CropRubber.java:12-25, extends CropBlock): harvestBlock returns one IC2 resin (copy), destroy effect, and sets the block to `meta + 6` (drained, flag 2). The block stays.
CropPeat (CropPeat.java:15-40): isCrop = block is BlockSoil and its type from meta is PEAT. harvestBlock returns one Forestry peat item and sets the block to dirt (meta 0, flag 2).
CropFruit (CropFruit.java:13-49): isCrop = tile is IFruitBearer, `hasFruit()` and ripeness >= 0.9. harvestBlock = `pickFruit(null)` from the tile, with a LEAF FX signal.
CropBasicFruit (CropBasicFruit.java:10-37): block and meta; isCrop = block equals and meta equals `matureMeta`. harvestBlock = drops of block at meta, destroy effect, then the block is re-placed at meta 0 (flag 2) — it replants, it does not vanish.

Farmable (IFarmable; the ones the logics use, all in forestry/farming/logic):
- FarmableGenericSapling(sapling block, saplingMeta or -1 for any, windfall...): isSaplingAt = block equals the sapling (meta equals unless -1; air is false).
  getCropAt = if the block at p is wood (`block.isWood`), CropBlock(block, meta). isGermling = sapling item (meta equals unless -1). plantSaplingAt = item use on (x, y-1, z) from the top face.
- FarmableVanillaSapling (ctor: sapling block, meta -1, windfall apple and cocoa beans meta 3). plantSaplingAt: if Arboriculture is enabled, `TreeManager.treeRoot.plantSapling` with the tree's genetic equivalent, else item use.
- FarmableGE: sapling_ge block (Arboriculture). isGermling = any tree species genome (`TreeGenome.getSpecies` non-null). getCropAt = wood as above. plantSaplingAt = item use on y-1.
- FarmableVanillaMushroom (extends GenericSapling): getCropAt = the big brown or red mushroom block (CropBlock at its meta). isGermling = the small mushroom item. plantSaplingAt = places Forestry's `mushroom` block (meta 1 for red, 0 for brown) at p (flag 3); it grows into the big block.
- FarmableGenericCrop(seed ItemStack, block, mature meta, windfall...): getCropAt = block at p equals and meta == mature → CropBlock. isGermling = seed item and meta (meta exact when seed meta >= 0). plantSaplingAt = item use on (x, y-1, z). isWindfall = listed items.
- FarmableStacked(block, matureHeight, matureMeta): getCropAt = the block at (x, y + matureHeight-1, z) is the block → CropBlock(meta matureMeta) at that top. isGermling = same block item. plantSaplingAt = block set at p (meta 0, flag 2).
- FarmableGourd(seed, stem, fruit): getCropAt = p is not air, p's block is the fruit block and its meta equals the fruit meta → CropBlock(fruit block). isGermling = seed (ItemStack equal). plantSaplingAt = stem block set at p (flag 2). No windfall.
- FarmableBasicFruit(block, matureMeta): getCropAt = block at p equals and meta == matureMeta → CropBasicFruit. isGermling = block item. plantSaplingAt = block set at p (meta 0). No windfall.
- FarmableCocoa: block = cocoa plant (field_150375_by). getCropAt = block is cocoa and `getMaturityPod(meta) >= 2` → CropBlock. isGermling = cocoa beans with meta 3. plantSaplingAt = BlockUtil.tryPlantPot (cocoa plant on a jungle log side).

The lists (PluginFarming.preInit 80-110; these are the registry `Farmables.farmables`, keyed by the farm name):
- farmArboreal: FarmableVanillaSapling, then FarmableGE if Arboriculture is enabled. IC2 adds the rubber sapling via IMC `add-farmable-sapling` (PluginIC2 registerRecipes 254-259) with resin as windfall.
- farmOrchard: FarmableBasicFruit(wheat, 7), FarmableBasicFruit(potatoes, 7), FarmableBasicFruit(carrots, 7). IC2 crop adds FarmableBasicIC2Crop (IC2 crops are out, see open questions).
- farmShroom: FarmableVanillaMushroom(red_mushroom, 0), FarmableVanillaMushroom(brown_mushroom, 0).
- farmWheat: FarmableGenericCrop(wheat_seeds, wheat, 7).
- farmGourd: FarmableGourd(pumpkin_seeds, pumpkin_stem, pumpkin), FarmableGourd(melon_seeds, melon_stem, melon_block).
- farmInfernal: FarmableGenericCrop(nether_wart item, nether_wart block, 3).
- farmPoales: FarmableStacked(reeds, 3, 0).
- farmSucculentes: FarmableStacked(cactus, 3, 0).
- farmVegetables: FarmableGenericCrop(potato item, potatoes, 7), FarmableGenericCrop(carrot item, carrots, 7).
- farmEnder: only ExtraUtilities adds FarmableGenericCrop(ender lily, ender lily block, 7) (PluginExtraUtilities.java:46-49).

### farm_logic: modern crop states
Replaces 1.7.10 metadata with 26.4.1 block states. "Ripe" is the Java's mature meta.
- wheat: `minecraft:wheat`, age 0-7, ripe = age 7. Seed item `wheat_seeds`.
- carrots: `minecraft:carrots`, age 0-7, ripe = age 7. Item `carrot`.
- potatoes: `minecraft:potatoes`, age 0-7, ripe = age 7. Item `potato`.
- nether_wart: `minecraft:nether_wart`, age 0-3, ripe = age 3. Item `nether_wart`.
- cocoa: `minecraft:cocoa`, age 0-2 and facing, ripe = age 2 (pod). Item `cocoa_beans` (the jungle log side is the support).
- pumpkin_stem / melon_stem: `minecraft:pumpkin_stem` / `minecraft:melon_stem`, age 0-7; the fruit is the separate `minecraft:pumpkin` / `minecraft:melon` block (ripe = the fruit block exists, meta 0 in Java).
- reeds: `minecraft:sugar_cane`, no age; ripe = a stack of 3 (the top block at +2 exists). Item `sugar_cane`.
- cactus: `minecraft:cactus`, no age; ripe = a stack of 3. Item `cactus`.
- vanilla sapling: the `#minecraft:saplings` tag, stage 0-1; the wood is the `#minecraft:logs` tag. Windfall: `apple` and `cocoa_beans`.
- red / brown mushroom: `minecraft:red_mushroom` / `minecraft:brown_mushroom` (small); the big `minecraft:red_mushroom_block` / `minecraft:brown_mushroom_block` (faces east/west/north/south/up/down, ripe = the block exists).
- Soil: `minecraft:farmland` with `moisture` 0-7 (moist = moisture > 0 in Java's meta > 0); `minecraft:dirt`, `minecraft:sand`, `minecraft:mycelium`, `minecraft:soul_sand`, `minecraft:end_stone`. Forestry soils (`soil_humus`, `soil_bog_earth`, `soil_peat`) are the Forestry blocks of `soil_*` ids in map_trees.
- Brick platform: `minecraft:bricks`, `minecraft:stone_bricks`, `minecraft:sandstone`, `minecraft:nether_bricks`, `minecraft:quartz_block`.
- Rubber: IC2 rubber wood and resin belong to industrialcraft_2 (shared_with industrialcraft_2); CropRubber needs its `meta 2..5` tapped state.

### farm_logic: tube bindings
A farm's circuit board holds an electron tube (ItemElectronTube meta: copper 0, tin 1, bronze 2, iron 3, gold 4, diamond 5, obsidian 6, blaze 7,
rubber 8, emerald 9, apatite 10, lapis 11, ender 12). The tube picks the layout (managed `farms.managed` or manual `farms.manual`) and the logic (PluginFarming.doInit 131-145, solder recipes 272-292).
Managed layout: copper = arboreal; tin = peat; bronze = cereal; iron = vegetable; blaze = infernal; apatite = shroom.
Manual layout: copper = orchard (not flagged manual); tin = peat (manual); bronze = cereal (manual); iron = vegetable (manual); gold = succulent (manual);
diamond = reeds (the `manualPoales` circuit uses FarmLogicReeds); obsidian = gourd (manual); apatite = shroom (manual); lapis = cocoa (manual); rubber = rubber (PluginIC2 line 139, 283-285; needs IC2).
No tube: ender (only the ExtraUtilities `managedEnder` circuit, and no tube recipe read for it), emerald, and the rest. Managed has no cocoa, orchard, gourd, reeds, succulent or rubber.
Manual `isManual` effect: only Watered-based logics read it (no water in `maintainSoil`/`cultivate`). Arboreal, Shroom, Homogeneous, Cocoa, Orchard, Rubber, Gourd, Reeds and Succulent never read it,
so a manual Shroom, Reeds or Succulent only changes the name (Shroom and Reeds accept nothing when manual; see their headings).

### farm_logic: arboreal
FarmLogicArboreal (extends Homogeneous, FarmLogicArboreal.java:29-196). Name "Managed Arboretum". Fertilizer 10, water `(int)(10 * h)`. Sprite sheet blocks. Icon sapling block meta 0.
Ctor: resource dirt, soil = humus (Forestry soil meta 0), germlings = farmArboreal. `isAcceptedSoil`: the humus item, or any BlockSoil whose type from meta is HUMUS.
`collect()`: `produce` returned, then `produce = collectEntityItems(true)` (box to world top).
`harvest(x,y,z,dir,extent)`: a per-start rotating index `lastExtentsHarvest` (reset to 0 when it exceeds extent). Probes p = translate(x, y+1, z, index); returns `getHarvestBlocks(p)`; index += 1.
`getHarvestBlocks(p)`: for each germling, `getCropAt(p)`; the first non-null is pushed and seeds the flood; no germling = empty.
Flood (`processHarvestBlock`): all 26 neighbours of the current block (not itself, not seen), with |dx| <= 20 and |dz| <= 20 from the start (BRANCH_RANGE 20; no y limit); each neighbour with a crop (wood) is pushed, added and marked seen. Repeat until no new candidates.
`maintainGermlings(x, ySaplings, z, dir, extent)`: per i, p = translate; if p is air and the block under p is accepted soil → `plantSapling(p)` returns. `plantSapling(p)`: shuffles the germlings, returns true on the first `housing.plantGermling`.
Circuit: managed copper only.
Rubber germlings (IC2, via IMC) are in this list too, so this logic harvests IC2 rubber trees with the resin windfall.

### farm_logic: shroom
FarmLogicShroom (extends Arboreal, FarmLogicShroom.java:13-45). Ctor: resource mycelium, soil mycelium, germlings farmShroom. Name "Manual Shroom Farm" if manual, else "Managed Shroom Farm".
Fertilizer 20, water `(int)(80 * h)`. Icon big brown mushroom block. `collect()` = `produce` returned, then reset (no entity collection, unlike Arboreal).
Harvest, flood and planting are Arboreal's (the cropped blocks are the big mushroom blocks). Planting places Forestry `mushroom` (meta 0 brown, 1 red) that grows into the big block.
The manual form has no extra behavior (see tube bindings).
Circuit: managed apatite and manual apatite (same logic, different layout).

### farm_logic: cereal
FarmLogicCereal (extends Crops, FarmLogicCereal.java:10-25). Ctor: seeds = farmWheat. Name "Managed Farm" or "Manual Farm". Icon wheat item.
Inherits Crops (soil, water, planting and harvest in "farm_logic: crops"). Circuit: managed bronze, manual bronze.

### farm_logic: vegetable
FarmLogicVegetable (extends Crops, FarmLogicVegetable.java:10-25). Ctor: seeds = farmVegetables (potato, then carrot). Name "Managed Vegetable Farm" or "Manual Vegetable Farm". Icon carrot item.
Circuit: managed iron, manual iron.

### farm_logic: crops
Shared base for cereal and vegetable: see "farm_logic: base" (Watered) plus Crops above (seeds, ground farmland, `maintainCrops`, `harvest`, `collect`). Planted crops use the farmable's `plantSaplingAt` (item use on the soil under p). Cultivate order: soil, water (managed only), then crops at y+1.

### farm_logic: gourd
FarmLogicGourd (extends FarmLogic, FarmLogicGourd.java:18-91). Name "Gourd Farm". Fertilizer 10, water `(int)(40 * h)`. Icon melon item.
Harvest only: `isAcceptedResource`, `isAcceptedGermling`, `isAcceptedWindfall` are false; `collect()` = null; `cultivate` = false (the player plants by hand; the logic never plants).
`harvest(x,y,z,dir,extent)`: per i, p = translate(x, y+1, z); for each of the 2 gourd farmables, `getCropAt(p)` non-null is pushed (the pumpkin or melon fruit block at meta 0). Returns the stack.
Circuit: manual obsidian only.

### farm_logic: reeds
FarmLogicReeds (extends FarmLogic, FarmLogicReeds.java:20-93). Name "Managed Reed Farm" or "Manual Reed Farm". Fertilizer 10, water `(int)(20 * h)`. Icon reeds item.
Accepts: resource = sand or dirt (managed only, false when manual); germling = the reeds (sugar cane) item (managed only); windfall false. `collect()` = null; `cultivate` = false.
`harvest`: per i, p = translate(x, y+1, z); for each farmPoales farmable, `getCropAt(p)` pushed (FarmableStacked reeds: the top block at +2, meta 0). Returns the stack.
Circuit: manual diamond ("manualPoales"). With manual set, the logic accepts nothing, so it only harvests.

### farm_logic: succulent
FarmLogicSucculent (extends FarmLogic, FarmLogicSucculent.java:20-93). Name "Managed Succulent Farm" or "Manual Succulent Farm". Fertilizer 10, water fixed 1. Icon dye item meta 2.
Same shape as Reeds: resource sand (managed only), germling cactus item (managed only), windfall false, `collect` null, `cultivate` false, `harvest` per i at y+1 over farmSucculentes (cactus stack of 3, top block).
Circuit: manual gold only.

### farm_logic: infernal
FarmLogicInfernal (extends Homogeneous, FarmLogicInfernal.java:21-99). Name "Managed Infernal Farm". Fertilizer 20, water 0. Icon nether_wart item.
Ctor: resource and soil = soul sand; germlings = farmInfernal (nether wart seed, meta 0).
`collect()` = null (no entity collection). `harvest`: per i, p = translate(x, y+1, z); the nether wart farmable's `getCropAt` (block at meta 3) pushed.
`maintainGermlings(x, y, z, dir, extent)`: per i, p = translate(x, y, z); if p is air or replaceable and the block under p is soul sand (accepted soil), `trySetCrop(p)` returns; `trySetCrop` tries germlings in order.
Circuit: managed blaze only.

### farm_logic: ender
FarmLogicEnder (extends Homogeneous, FarmLogicEnder.java:21-99). Name "Managed Ender Farm". Fertilizer 20, water 0. Resource and soil = end_stone; germlings = farmEnder.
Same shape as Infernal (harvest at y+1, `maintainGermlings` as Infernal with the accepted soil end_stone; collect null). The germling is the ExtraUtilities ender lily.
Not built in Rekkit: no tube is bound in this build and the crop comes from ExtraUtilities (not in planning/mod-names.json). Open question.

### farm_logic: peat
FarmLogicPeat (extends Watered, FarmLogicPeat.java:19-90). Name "Managed Peat Bog" or "Manual Peat Bog". Fertilizer 2 (overrides the 5 of Watered). Water `(int)(20 * h)` (Watered). Icon peat item.
Resource = bog earth soil item; ground = bog earth. `isAcceptedGround` = Watered's or any BlockSoil whose type is BOG_EARTH or PEAT.
Germling and windfall: false. `harvest(x,y,z,dir,extent)`: per i, p = translate(x, y, z) (not y+1); the block at p is BlockSoil of type PEAT → `CropPeat(p)` pushed. Returns the stack.
The peat crop is broken by `CropPeat.harvestBlock`: one peat, p becomes dirt. Soil and water are Watered's `cultivate`.
Circuit: managed tin and manual tin.

### farm_logic: orchard
FarmLogicOrchard (extends FarmLogic, FarmLogicOrchard.java:33-229). Name "Orchard". Fertilizer 10, water `(int)(40 * h)`. Icon fruit item (PluginCore.items.fruits meta 0).
Accepts nothing; `collect` = null; `cultivate` = false. Harvest only.
Traversal blocks (built in the ctor): farmland and dirt when IC2 is enabled (AgriCraft and IC2 add farmland, IC2 adds dirt); water when PlantMegaPack is enabled (out); a GrowthCraft grape vine (out).
`harvest`: a per-start rotating index as Arboreal (probe at y+1). `getHarvestBlocks(p)`: if p is not wood and not a traversal block and not a fruit bearer → empty.
Else the flood `processHarvestBlock(start, position)`: offsets x -2..2, y 0..1, z -1..1 (x and z within 5 of the start), not seen, not air. Wood or traversal blocks are candidates; a fruit bearer is a candidate and its `getCrop` is pushed.
The flood repeats while candidates exist and `crops.size() < 20` (checked between rounds only).
`isFruitBearer(p)`: tile is IFruitBearer, or a farmable's `isSaplingAt(p)` (wheat, potato and carrot blocks in farmOrchard).
`getCrop(p)`: IFruitBearer tile with fruit and ripeness >= 0.9 → CropFruit; a non-fruit tile → the first farmOrchard farmable with `getCropAt` non-null (CropBasicFruit at age 7).
Circuit: manual copper only (manual flag not set, so `isManual` is false here).

### farm_logic: cocoa
FarmLogicCocoa (extends FarmLogic, FarmLogicCocoa.java:26-192). Name "Cocoa Plantation". Fertilizer 120, water `(int)(20 * h)`. Icon cocoa beans meta 3.
Accepts: germling = cocoa beans with meta 3 (via FarmableCocoa); resource false; windfall false; `collect` = null.
`cultivate(x,y,z,dir,extent)`: a per-start rotating index (`lastExtentsCultivation`); probe p = translate(x, y+1, z, index). `tryPlantingCocoa(p)`: walks up from p while the block is a jungle log (log meta type 3); on each step it tries the 4 horizontal sides; the first air side gets `housing.plantGermling(cocoa)` and returns its result. The walk stops when more than 1 above p. Returns false otherwise.
`harvest(x,y,z,dir,extent)`: a per-start rotating index (`lastExtentsHarvest`); probe p = translate(x, y+1, z, index). `getHarvestBlocks(p)`: if p is not wood, `cocoa.getCropAt(p)` (age 2 pod) is the first crop, or the result is empty; else no first crop.
Flood (`processHarvestBlock`): offsets x -1..1, y 0..1, z -1..1 (x and z within 5 of the start), not seen, not the position: a cocoa crop is pushed and added; a wood block is added. Repeats while candidates exist and `crops.size() < 20`.
Circuit: manual lapis only.

### farm_logic: rubber
FarmLogicRubber (extends FarmLogic, FarmLogicRubber.java:25-157). Name "Rubber Plantation". Fertilizer 40, water `(int)(5 * h)`. Icon IC2 resin (or the vanilla fruit item when IC2 is off).
Init: if the IC2 rubber wood or resin is missing, the logic logs a warning and is inactive (`inActive`): `harvest` returns null.
Accepts nothing; `collect` = null; `cultivate` = false. Harvest only.
`harvest`: a per-start rotating index (`lastExtents`); probe p = translate(x, y+1, z, index). `getHarvestBlocks(p)`: the block at p must be IC2 rubber wood, else empty; the start block is pushed as CropRubber if its meta is in 2..5.
Flood (`processHarvestBlock`): only the column above (y+1, the block at p+1 for each step; the start itself is not added). Each rubber wood above with meta 2..5 is pushed as CropRubber, the block is added. Repeats while `crops.size() < 100`.
`CropRubber.harvestBlock`: one resin, the block becomes meta + 6 (drained, flag 2). The tapped state (meta 2..5) is the crop.
Circuit: manual rubber (tube 8) only, from PluginIC2 (IC2 must be on, and the farming module on).

### farm_logic: circuit gates
All circuit slots and tubes live in the controller and circuit slices. This slice only supplies the constructors used by `CircuitFarmLogic`: one per logic class with signature `new(housing)` and `setManual`.
