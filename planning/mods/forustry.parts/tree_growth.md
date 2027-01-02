# Forustry part: tree_growth (genome, growth, fruit, items, treealyzer)

Source: NEW (forestry_1.7.10-4.2.16.64) `forustry/arboriculture/` and `forustry/core/genetics/alleles/EnumAllele.java`. Read: Tree (genetics/Tree.java: 129-143, 158-187, 308-389), GrowthProvider (17-113), GrowthProviderTropical (12-32), TreeGenome (outline), TreeHelper (outline, plantSapling 161-182), TreeDefinition (outline, Oak 78-109, init 1094-1115), TreekeepingMode (8-64), TreeMutation (12-27), AlleleFruit (18-106), AlleleGrowth (12-41), EnumAllele value enums (Fertility, Height, Maturation, Saplings, Sappiness, Yield), EnumTreeChromosome (outline), FruitProviderRipening (15-87), FruitProviderRandom (15-63), ItemGermlingGE (123-185), ItemGrafter (14-38), TileLeaves (onBlockTick 150-219, canMateWith/mateWith 280-296, pickFruit/ripeness 383-423), GuiTreealyzer (outline, pages 1 and 3).
Not read: TreeGenome bodies (getters are one-line), Tree.getProduceList and produceStacks (405-407 delegate), Tree.isDestroyed (221-223 of TileLeaves), TileLeaves setTree beyond 187-219, FruitProviderNone (base ripening default, getFruits default), GuiTreealyzer page 2 (105 lines), TileFruitPod (fruit pods belong to the tree_shapes part), AlleleTreeSpecies bodies, Config mutation boost values, ItemRegistryArboriculture ctor arguments (durability per map_trees), TreeHelper getSpeciesCount/getTree bodies, the leaf effect alleles.

The species list (35 species, their wood, fruit and growth shapes) and the mutation table are in map_trees.md; this part refers to them and does not repeat them. Bee genetics (genome, mutation, breeding engine) are the slice bee_genetics and are reused, not written here.

## Overview of what this part holds
- A tree is an individual with a `TreeGenome` of 13 chromosomes (below). Species and fruit, growth and girth decide how it grows and what it yields.
- Saplings (ItemGermlingGE SAPLING) plant a TileSapling; pollen (ItemGermlingGE POLLEN) mates a leaf tile; the grafter boosts sapling drops.
- Leaves tick: sappiness drives ripening, the leaf effect runs, the caterpillar matures. Fruit leaves hold a ripening store that is picked into products.
- Treekeeping modes scale yield, sappiness, maturation and mutation.
- The treealyzer shows the genome (pages 1 and 3) and the produce and specialty of a tree.

## Genome: chromosomes and alleles
### tree_growth: Tree genome
`EnumTreeChromosome` (`api/arboriculture/EnumTreeChromosome.java:13-48`), in order: SPECIES (IAlleleTreeSpecies), GROWTH (IAlleleGrowth), HEIGHT (float), FERTILITY (float), FRUITS (IAlleleFruit), YIELD (float), PLANT (plant type), SAPPINESS (float), TERRITORY (area), EFFECT (IAlleleLeafEffect), MATURATION (int), GIRTH (int), FIREPROOF (bool). The genome is a `TreeGenome` of one `IChromosome` per type with a primary and a secondary (inactive) allele; getters return the primary allele value. `Tree.getGenome` and `Tree.mate` hold the genome and the mate (a second genome, set when pollinated).

Numeric alleles (`core/genetics/alleles/EnumAllele.java`). Value and dominance (dominant alleles win when both sides are inherited):
- Fertility: a tree's FERTILITY chromosome holds the Saplings floats below (the ints 1 to 4 are the bees' fertility).
- Height (float, scales the tree): SMALLEST 0.25, SMALLER 0.5, SMALL 0.75, AVERAGE 1.0, LARGE 1.25, LARGER 1.5, LARGEST 1.75, GIGANTIC 2.0; none dominant.
- Maturation (int, ticks to mature, `getMaturationTime`): SLOWEST 10 (dominant), SLOWER 7, SLOW 5 (dominant), AVERAGE 4, FAST 3, FASTER 2, FASTEST 1.
- Saplings (float, the sapling chance): LOWEST 0.01, LOWER 0.025, LOW 0.035, AVERAGE 0.05, HIGH 0.1, HIGHER 0.2, HIGHEST 0.3; all dominant.
- Sappiness (float, drives ripening): LOWEST 0.1 (dominant), LOWER 0.2 (dominant), LOW 0.3 (dominant), AVERAGE 0.4 (dominant), HIGH 0.6 (dominant), HIGHER 0.8, HIGHEST 1.0.
- Yield (float, drops per ripening): LOWEST 0.025 (dominant), LOWER 0.05 (dominant), LOW 0.1 (dominant), AVERAGE 0.2 (dominant), HIGH 0.3, HIGHER 0.35, HIGHEST 0.4.
- Girth (int, square side of the trunk): 1 unless set; 2 for dark oak, walnut, chestnut, ipe, zebrawood, mahogany and wenge; 3 for sequoia, ebony and baobab; 4 for giant sequoia.
- Territory, plant type, fireproof: not read here (Territory is an IVect area; Fireproof bool, shown on treealyzer page 1).

Derived values, `Tree.java`:
- `getResilience()` = max(1, (int)(fertility * sappiness * 100)) * 10.
- `getRequiredMaturity()` = maturation time; `getGirth()` = girth; `getHeightModifier()` = height.
- `canStay(world, x, y, z)`: the block under (y-1) must `canSustainPlant` for one of the tree's plant types (sets plantType while checking). Null block: false.

## Mating and offspring
### tree_growth: Mating and offspring
`Tree.getSaplings(world, profile, x, y, z, modifier)` (308-320): chance = fertility * modifier. If `nextFloat <= chance`: if no mate, one sapling of a copy of this genome (a clone, no mutation); if a mate is set, one `createOffspring`. Otherwise nothing.

`Tree.createOffspring` (322-342):
1. `mutateSpecies(genome, mate)`; if null, `mutateSpecies(mate, genome)`.
2. If a mutation fired, the offspring is a tree of the mutation's template chromosomes (the whole template, not a mix).
3. Otherwise each chromosome is inherited: `Chromosome.inheritChromosome(random, parent1[i], parent2[i])`, skipping a slot that is null in either parent.

`mutateSpecies` (344-387) is the species step: with 50% (`nextBoolean`) allele0 = parent1 primary species, allele1 = parent2 secondary species; otherwise the swap (parent2 primary, parent1 secondary). Then for each combination `getCombinations(allele0, allele1, true)`: chance (Mutation base, times the treekeeping mutation modifier); a player who researched the mutation (the arborist tracker) gets `chance += chance * (Config.researchMutationBoostMultiplier - 1)`, capped at `Config.maxResearchMutationBoostPercent`; then if `chance > nextFloat * 100` the first hit returns the template. Chance is in percent. Config values not read.

Pollination (leaf side) is in the Leaves section below.

## Saplings and planting
### tree_growth: Saplings and planting
Sapling item (ItemGermlingGE, type SAPLING, `ItemGermlingGE.java:123-185`), right click on a block:
- If the target is not replaceable, the sapling goes one block up (y+1), and that cell must be air; otherwise it goes in the target cell.
- `tree.canStay` at the place must hold (ground check above).
- `plantSapling` (`TreeHelper.java:161-182`): places the `saplingGE` block with meta 0 and flags 3, requires the tile to be a TileSapling (else removes the block and fails), stores a copy of the tree and the owner.
- One item is used, unless creative.

Pollen (ItemGermlingGE, type POLLEN, 157-180): the target leaf must pass `CheckPollinatable.canMateWith(tree)`; the player's pollinatable (`getOrCreatePollinatable`) must accept the tree; then `mateWith(tree)`, a leaf-destroy effect (LEAF sound) plays, one item is used unless creative.

Grafter (ItemGrafter, `ItemGrafter.java:14-38`): stack size 1; durability set from the registry (grafter 4 uses, grafter proven 149 uses, per map_trees); harvest level "grafter" 3; efficiency 4.0 on the proper material; canHarvestBlock is true for leaves and leaf material, else the tool default. `getSaplingModifier` = 100.0 for both grafters: fertility * 100 is at least 100%, so a grafted leaf always drops its saplings through getSaplings.

GrowthProvider sapling check uses the same ids (see Growth).

## Growth providers
### tree_growth: Growth providers
`GrowthProvider.canGrow(genome, world, x, y, z, girth, height)` (17-25): false if `hasRoom` fails; false if the growth conditions are HOSTILE; else `hasSufficientSaplings`.

Room (`hasRoom`, 66-71): offset = (girth - 1) / 2; start = (x - offset, y + 1, z + offset); area = (girth - offset, height + 1, girth - offset) as written in `Vect` (the x and z size are `-offset + girth`). `checkArea` (73-85): every cell in the box must be air or `BlockUtil.isReplaceableBlock`.

Saplings (`hasSufficientSaplings`, 87-113): girth 1 is always true. Otherwise each cell of the girth x girth square at height y (the trunk level, not y+1) must be non-air, must hold a TileSapling, and that sapling's tree must have the same primary species UID as the genome's.

Light (`getConditionFromLight`, 53-64): the light at (x, y+1, z): above 13 EXCELLENT; above 11 GOOD; above 8 NORMAL; above 6 PALTRY; else HOSTILE.

Growth alleles (`AlleleGrowth.java:12-41`): lightlevel (GrowthProvider), acacia (GrowthProvider, the same class), tropical (GrowthProviderTropical). The base `getGrowthConditions` is the light condition.

Tropical (`GrowthProviderTropical.java:12-32`): light, rainfall (jungle biome rainfall as minimum, maximum 2.0) and temperature (between the jungle temperature and the desert temperature minus 0.1) are each a condition; any HOSTILE gives HOSTILE; otherwise the highest condition (by enum order) is the result.

Description strings: "growth.normal" (base). The EnumGrowthConditions order is HOSTILE < PALTRY < NORMAL < GOOD < EXCELLENT (by use in the tropical max; exact enum order not read).

## Fruit providers
### tree_growth: Fruit providers
Fruit providers (`FruitProviderNone` base, bodies of the base not read: `getFruits`, `getProducts`, ripening default). Concrete classes:
- FruitProviderRandom (`FruitProviderRandom.java:15-63`): constant colour (default white 16777215); each product (stack, modifier) drops with `nextFloat <= yield * treekeeping yield modifier * modifier`; no ripening. Used by apple (POMES, `ItemStack(apple)`, modifier 1.0, colour 16723502, overlay "pomes").
- FruitProviderRipening (`FruitProviderRipening.java:15-87`): ripening stage = 1 if ripeningTime >= period, else ripeningTime / period. Nothing drops below stage 0.5. Each product drops with `nextFloat <= yield * modifier * treekeeping yield modifier * 5 * stage`. Colour: callow colour plus (ripe - callow) per channel times stage. Specialty list empty; markAsFruitLeaf true.
- FruitProviderPod (pods, JUNGLE family, cocoa and dates and papaya): read only as the allele constructor in AlleleFruit; body not read (see tree_shapes).

Fruit alleles (`AlleleFruit.java:18-106`), family, provider, notes:
- none: FruitProviderNone, family null.
- apple: Random, POMES, apple 1.0, colour 16723502, overlay pomes.
- cocoa: Pod, JUNGLE, COCOA pod type.
- chestnut: Ripening, NUX, chestnut 1.0, period 6, colours ripe 8336189 / callow 12898890, dominant, overlay nuts.
- walnut: Ripening, NUX, walnut 1.0, period 8, colours ripe 16491080 / callow 12898890, dominant, overlay nuts.
- cherry: Ripening, PRUNES, cherry 1.0, period default (base not read), colours ripe 16723502 / callow 12898890, dominant, overlay berries.
- dates: Pod, JUNGLE, DATES pod type, stack 4.
- papaya: Pod, JUNGLE, PAPAYA pod type.
- lemon: Ripening, PRUNES, lemon 1.0, period default, colours ripe 15658496 / callow 10092288, dominant, overlay citrus.
- plum: Ripening, PRUNES, plum 1.0, period default, colours ripe 6698054 / callow 15662874, dominant, overlay plums.
- coconut and jujube: fields declared, not in the registration list: not registered in NEW.

Family per species (from the map): the species table in map_trees.md gives each species' fruit allele; the family is the provider's family (NUX, PRUNES, POMES, JUNGLE). A species with no fruit set has fruit none.

## Leaves tick, pollination and fruit
### tree_growth: Leaves tick, pollination and fruit
TileLeaves (`TileLeaves.java:52-489`).

`setTree` (187-219): the species is the primary; a tree that can bear fruit gets `isFruitLeaf` from the provider's `markAsFruitLeaf`; for a fruit leaf the ripening period = provider `getRipeningPeriod()` (default 32766 for non-fruit leaves). Colours: leaf colour from the species, pollinated colour for the mated state; a destroyed tree (damage) is tinted brown, a caterpillar tile is brightened 1.5x.

`onBlockTick` (150-184), once per random tick: for each leaf tick handler of the primary species' root, the first that returns true ends the tick. If not destroyed: damage decrements by 1 when above 0; if the leaf has fruit and ripeningTime < ripeningPeriod, ripeningTime increments by 1 with chance `sappiness * treekeeping sappiness modifier`; a caterpillar matures; then the leaf effect runs (`tree.doEffect`).

Pollination (`canMateWith` 280-288, `mateWith` 291-296): a leaf accepts pollen only if it has a tree, is not decorative, has no mate yet, and the pollen is an ITree not genetically equal to it. `mateWith` calls `tree.mate(pollen)` and triggers a block update.

Pick and ripeness: `pickFruit` (383-395) on a fruit leaf that is not decorative: `produceStacks(ripeningTime)` then ripeningTime = 0. `getRipeness` = ripeningTime / ripeningPeriod (1.0 when the period is 0). `hasFruit` = fruit leaf and not destroyed. `addRipeness(add)` (418-423) adds (int)(period * add) to ripeningTime if the leaf is a fruit leaf, not full and not decorative. Fruit family of the leaf = the tree's fruit provider family.

## Treekeeping modes
### tree_growth: Treekeeping modes
`TreekeepingMode` (`TreekeepingMode.java:8-64`): constructor (name, yield, sappiness, maturation, mutation). Height modifier is always 1.0.
- EASY: yield 1.4, sappiness 1.3, maturation 1.2, mutation 1.2.
- NORMAL: 1.0, 1.0, 1.0, 1.0.
- HARD: 0.9, 0.9, 0.9, 0.9.
- HARDCORE: yield 0.7, sappiness 0.7, maturation 0.5, mutation 0.5.
- INSANE: yield 0.5, sappiness 0.5, maturation 0.2, mutation 0.1.
The active mode is `TreeHelper.getTreekeepingMode(world)`; it is applied at fruit drop (yield), leaf ripening (sappiness), mutation (mutation) and maturation.

## Species and templates
### tree_growth: Species and templates

Alleles each species sets over the default template (checked against the original's tree definitions):

  - treeOak: FRUITS fruitApple, FERTILITY saplingsAverage, MATURATION maturationFaster
  - treeDarkOak: FERTILITY saplingsAverage, MATURATION maturationFaster, GIRTH i2d
  - treeBirch: FERTILITY saplingsAverage, MATURATION maturationFaster
  - treeLime: FERTILITY saplingsLow, SAPPINESS sappinessLower, YIELD yieldLower
  - treeWalnut: FRUITS fruitWalnut, FERTILITY saplingsLower, YIELD yieldAverage, SAPPINESS sappinessLower, HEIGHT heightAverage, GIRTH i2d
  - treeChestnut: FRUITS fruitChestnut, YIELD yieldAverage, SAPPINESS sappinessLower, HEIGHT heightLarge, GIRTH i2d
  - treeCherry: FRUITS fruitCherry, FERTILITY saplingsLow, YIELD yieldAverage, SAPPINESS sappinessLow, HEIGHT heightSmaller
  - treeLemon: FRUITS fruitLemon, YIELD yieldLower, SAPPINESS sappinessAverage, HEIGHT heightSmallest
  - treePlum: FRUITS fruitPlum, YIELD yieldHigh, SAPPINESS sappinessAverage, HEIGHT heightSmallest
  - treeMaple: FERTILITY saplingsLow, SAPPINESS sappinessLower, HEIGHT heightAverage
  - treeSpruce: FERTILITY saplingsAverage, HEIGHT heightAverage, MATURATION maturationFaster
  - treeLarch: FERTILITY saplingsLow, SAPPINESS sappinessLower, HEIGHT heightAverage
  - treePine: FERTILITY saplingsLow, SAPPINESS sappinessLower, HEIGHT heightAverage
  - treeSequioa: HEIGHT heightLargest, SAPPINESS sappinessLower, MATURATION maturationSlower, GIRTH i3d, FIREPROOF boolTrue
  - treeGigant: HEIGHT heightGigantic, SAPPINESS sappinessLowest, MATURATION maturationSlowest, GIRTH i4d, FIREPROOF boolTrue
  - treeJungle: FRUITS fruitCocoa, HEIGHT heightLarger, MATURATION maturationFast
  - treeTeak: SAPPINESS sappinessLower
  - treeIpe: SAPPINESS sappinessLower, HEIGHT heightLarge, GIRTH i2d
  - treeKapok: HEIGHT heightLarge, SAPPINESS sappinessLow, MATURATION maturationSlow
  - treeEbony: HEIGHT heightAverage, SAPPINESS sappinessLow, MATURATION maturationSlower, GIRTH i3d
  - treeZebrawood: HEIGHT heightLarge, GIRTH i2d
  - treeMahogony: HEIGHT heightLarge, SAPPINESS sappinessLow, MATURATION maturationSlow, GIRTH i2d
  - treeAcacia: PLANT plantTypeDesert
  - treePadauk: SAPPINESS sappinessLower, HEIGHT heightLarge
  - treeBalsa: FERTILITY saplingsHigh, SAPPINESS sappinessLower, HEIGHT heightLarge
  - treeCocobolo: HEIGHT heightLargest
  - treeWenge: FERTILITY saplingsLowest, GIRTH i2d
  - treeBaobab: HEIGHT heightLarge, PLANT plantTypeDesert, SAPPINESS sappinessLower, MATURATION maturationSlow, GIRTH i3d
  - treeMahoe: HEIGHT heightSmall, SAPPINESS sappinessHigh, MATURATION maturationSlowest
  - treeWillow: HEIGHT heightAverage, SAPPINESS sappinessLow, MATURATION maturationFaster
  - treeSipiri: GROWTH growthTropical, HEIGHT heightLarge, SAPPINESS sappinessLow, MATURATION maturationSlow
  - treePapaya: FRUITS fruitPapaya, FERTILITY saplingsLow, SAPPINESS sappinessLower, HEIGHT heightAverage
  - treeDate: FRUITS fruitDates, FERTILITY saplingsLow, YIELD yieldLow, SAPPINESS sappinessLow, HEIGHT heightAverage
  - treePoplar: HEIGHT heightSmall, SAPPINESS sappinessLow, MATURATION maturationSlower

`TreeDefinition` (`TreeDefinition.java:77-1141`): one enum constant per species (35 NEW species, see map_trees.md). Each constant passes (branch, uid name, binomial, flag, leaf type, two colours, the wood meta, vanilla wood ItemStack) to its constructor, then overrides `getWorldGenerator`, `setAlleles`, `setSpeciesProperties` (fruit families via addFruitFamily), `registerMutations`. Oak example: FRUITS = fruitApple, FERTILITY = AVERAGE saplings, MATURATION = FASTER; family POMES.
`init()` (1104-1111): set species properties, take the branch template, set SPECIES to the species, apply setAlleles, build the genome from the template, register the template with the root. `initTrees()` runs init for all species, then registerMutations for all.
`registerMutation(parent1, parent2, chance)` (1113-1115): `treeMutationFactory.createMutation(species1, species2, template, chance)`.
`TreeHelper` (`TreeHelper.java:43-345`): root UID "rootTrees"; registers templates, mutations (`getMutations(shuffle)`), treekeeping modes, and the tree member stacks (`getMemberStack` for sapling, pollen).

## Mutation
### tree_growth: Mutation
`TreeMutation` (`TreeMutation.java:12-27`): extends the Mutation base; its chance = base chance * treekeeping mutation modifier (`getMutationModifier`), zero if the base is zero or less. The mutation table itself (parents, chance, requirements, template) is in map_trees.md. The roll is in Offspring above. Shared engine: bee_genetics-mutation.

## Treealyzer
### tree_growth: Treealyzer

Specimens: a Forustry sapling, pollen, or a vanilla sapling; analysing a vanilla sapling turns it into the Forustry sapling of that species.

ItemTreealyzer (`ItemTreealyzer.java:11-25`): a GUI item (`getGui`, `getContainer` with ItemInventoryTreealyzer). Recipe (carpenter, 100 ticks, water 2000, "X#X","X#X","RDR" with pane glass, copper ingot, redstone dust, diamond) is in map_trees.md, Tree and farm recipes.

GuiTreealyzer (`GuiTreealyzer.java:31-275`): three pages, text-laid-out (`textLayout.startPage`):
- Page 1 (85-129): two columns, active at x 90 and inactive at x 155, labels at x 12. Rows: species (primary and secondary, with custom name keys), saplings (fertility chromosome), maturity (maturation), height, girth shown as "NxN" (active, inactive), yield, sappiness, fireproof yes/no (active, inactive), effect.
- Page 2 (131-235): not read (105 lines).
- Page 3 (237-274): produce row (`getProduceList`) and specialty row (`getSpecialtyList`), each item drawn at 18 px steps from x 12, wrapping to a new line past x 148.

## Items
### tree_growth: Items
The arboriculture item registry (`ItemRegistryArboriculture.java:7-21`): sapling (ItemGermlingGE SAPLING), pollen_fertile (ItemGermlingGE POLLEN), treealyzer, grafter (4 uses), grafter_proven (149 uses). The sapling's item name is not in the lang file (map_trees). Fruits: `ItemFruit` (core) meta 0 to 6 (cherry, walnut, chestnut, lemon, plum, dates, papaya); the fruit item for each provider is its EnumFruit stack (`ItemFruit.EnumFruit.<X>.getStack()`).

Attributes for the player: placing a sapling on ground that can hold a tree; pollen on a leaf; grafter breaking; treealyzer opens the GUI on right click; fruit drops from ripe leaves and pods.

## Open questions and not read
- Girth allele value table (not found in the files read).
- The default ripening period in FruitProviderNone (cherry, lemon, plum use it).
- FruitProviderNone and FruitProviderPod bodies; TileFruitPod (tree_shapes).
- Tree.getProduceList, produceStacks and TileLeaves.isDestroyed bodies.
- Treealyzer page 2.
- Config values (research mutation boost).
