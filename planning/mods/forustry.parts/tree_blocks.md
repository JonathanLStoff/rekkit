# Forustry slice: tree blocks (tree_blocks)

Sources: NEW = forestry_1.7.10-4.2.16.64 (wins). Read by method: BlockForustryLeaves, TileLeaves, TileSapling, BlockSapling, TileTreeContainer and BlockTreeContainer (base), BlockFruitPod, TileFruitPod, BlockWood, TileWood, BlockLog, BlockPlanks, BlockSlab, BlockArbStairs, BlockArbFence, BlockArboriculture, LeafDecayHelper, VillageHandlerArboriculture. Not read: TileNaturalistChest (the chest's GUI and inventory, another slice), fruit provider bodies, WorldGenArboriculture, ItemGrafter, the plugin's fuel handler, IconProviderWood, the render classes, TileLeaves load (func_145839_a 71-106), TileWood load, and the bodies of BlockSapling.getPickBlock, BlockForustryLeaves.isShearable (read), BlockLog.canSustainLeaves and isWood.

Tree genetics (species, genome, getSaplings, produceStacks, getRequiredMaturity, getTreeGenerator, canStay, doEffect, mate) belong to `tree_growth-tree-genome` and `tree_shapes-base`; this part calls them and does not restate them.

## Systems

- Leaves: BlockForustryLeaves (`forustry\arboriculture\blocks\BlockForustryLeaves.java:48-284`), TileLeaves (`tiles\TileLeaves.java:52-489`), LeafDecayHelper (`arboriculture\LeafDecayHelper.java:13-95`).
- Saplings: BlockSapling (`blocks\BlockSapling.java:31-155`), TileSapling (`tiles\TileSapling.java:13-87`), base BlockTreeContainer (`blocks\BlockTreeContainer.java:10-28`) and TileTreeContainer (`tiles\TileTreeContainer.java:23-120`).
- Fruit pods: BlockFruitPod (`blocks\BlockFruitPod.java:22-119`), TileFruitPod (`tiles\TileFruitPod.java:28-173`).
- Wood: BlockWood (`blocks\BlockWood.java:25-106`), TileWood (`tiles\TileWood.java:23-104`), the wood table EnumWoodType (in map_trees).
- Logs: BlockLog (`blocks\BlockLog.java:19-102`).
- Planks: BlockPlanks (`blocks\BlockPlanks.java:15-44`).
- Slabs: BlockSlab (`blocks\BlockSlab.java:30-150`), single and double.
- Stairs: BlockArbStairs (`blocks\BlockArbStairs.java:29-112`).
- Fences: BlockArbFence (`blocks\BlockArbFence.java:33-149`).
- Arborist chest: BlockArboriculture and BlockArboricultureType (`blocks\BlockArboriculture.java:6-11`, `blocks\BlockArboricultureType.java:9-40`), TileArboristChest (`tiles\TileArboristChest.java:6-10`, extends TileNaturalistChest).
- Village trades: VillageHandlerArboriculture (`arboriculture\VillageHandlerArboriculture.java:18-31`).
- Registry: BlockRegistryArboriculture (`blocks\BlockRegistryArboriculture.java:9-62`): 16 registrations, the 12 wood-typed ones (logs, planks, slabs, slabsDouble, fences, stairs and their fireproof twins) and saplingGE, leaves, pods, arboriculture.

### tree_blocks: Leaves

BlockForustryLeaves extends the vanilla leaves, implements tile entity and IGrowable. TileLeaves is the block entity. There is no GUI, no energy, no items or fluids sides.

Saved (TileLeaves.func_145841_b, 116-147): id "forustry.Leaves", x, y, z. If decorative: species only (writeToNBTDecorative 108-113). Else: "ContainedTree" (the tree's NBT), "owner" (GameProfile), "RT" (ripeningTime int), "ENC" (damage int), and if a caterpillar is present "CATMAT" (maturationTime) and "CATER" (caterpillar NBT). Not written here: colours, ripeningPeriod, isFruitLeaf, textureIndexFruits, species, colourFruits, isPollinatedState; setTree (187-219) recomputes them on tree set. The load path (71-106) was not read, so whether setTree runs on load is unverified.

Tree set (setTree, 187-219): species = genome primary. If the tree can bear fruit: fruit provider; isFruitLeaf = provider.markAsFruitLeaf(...); if fruit leaf: textureIndexFruits = -1 when species is Oak and provider is apple, else provider.getIconIndex(..., ripeningTime, true); ripeningPeriod = provider.getRipeningPeriod(). Else isFruitLeaf false, textureIndexFruits -1. colourLeaves = species.getLeafColour(false); colourLeavesPollinated = species.getLeafColour(true). If destroyed (damage > tree resilience): colourLeaves += (92, 61, 0) per RGB component (addRGBComponents). Else if caterpillar present: colourLeaves *= 1.5 (multiplyRGBComponents). Then markDirty.

Colours: getFoliageColour(player) = colourLeavesPollinated when isPollinatedState and the player has the naturalist eye (GeneticsUtil.hasNaturalistEye), else colourLeaves. The block colour multiplier (func_149720_d, 200-212): no tile gives vanilla; else colour = getFoliageColour(client player); if that equals PluginArboriculture.proxy.getFoliageColorBasic() the vanilla foliage colour is used instead. Fruit colour (getFruitColour, 235-241): cached in colourFruits; computed once from provider.getColour(genome, world, x, y, z, ripeningTime) when colourFruits is 0 and the leaf has fruit. Not reset by setTree.

Random tick (func_149674_a, 179-189): if tile exists and not decorative: LeafDecayHelper.leafDecay (below); then if the tile is still valid and nextFloat <= 0.1 (about one tick in ten): TileLeaves.onBlockTick.

Decay (LeafDecayHelper.leafDecay, 13-95): only where the decay flag (meta bit 8) is set and bit 4 is clear. Scan a 9x9x9 box around the leaf (radius 4). Cells whose block cannot sustain leaves seed 0; leaf cells get -2; then up to 8 layers of breadth-first spread through leaf cells (values 1..8). If the centre value is 0 or more the flag bit 8 is cleared (meta & -9, flag 4: no re-render); else the leaf drops as an item (dropBlockAsItem, fortune 0) and is removed. Logs sustain leaves (canSustainLeaves; body not read). beginLeavesDecay (162-167): only non-decorative leaves get the vanilla decay marking.

onBlockTick (TileLeaves 150-184), in order, for a non-decorative leaf with a tree:
1. For each leaf tick handler of the primary species' root: if one returns true, stop. (Handlers belong to the species slice.)
2. If not destroyed: damage-- when damage > 0.
3. If hasFruit and ripeningTime < ripeningPeriod: sappiness = genome.getSappiness() * treekeeping.getSappinessModifier(genome, 1.0); with chance sappiness (nextFloat < sappiness): ripeningTime++ and sendNetworkUpdateRipening.
4. If a caterpillar is present: matureCaterpillar.
5. effectData = tree.doEffect(effectData, world, x, y, z) (effects belong to the tree slice).

Ripeness: getRipeness = ripeningTime / ripeningPeriod (1.0 if ripeningPeriod is 0, 0.0 with no tree). hasFruit = isFruitLeaf and not destroyed. addRipeness(add) (418-423): when tree, fruit leaf, ripeningTime < ripeningPeriod and not decorative: ripeningTime += (int)(ripeningPeriod * add).

Destroyed: damage > tree.getResilience(). Caterpillar metabolism adds to damage each tick (matureCaterpillar 429-452).

Pollination (IPollinatable): canMateWith(individual): false if no tree, decorative, or the tree already has a mate; else true only for an ITree that is not genetically equal. mateWith: tree.mate(individual) and markBlockForUpdate.

Picking fruit (pickFruit(tool), 383-395): with a tree, hasFruit and not decorative: produceStacks(world, x, y, z, ripeningTime) is returned, ripeningTime = 0 and sendNetworkUpdateRipening. The tool argument is not used. Otherwise an empty list. The caller of pickFruit (hand pick or tool pick) was not read; the bare-hand rule is unverified.

Right-click (func_149727_a, 255-267): a held IToolScoop with a caterpillar present drops the caterpillar's butterfly stack at the block and clears the caterpillar; otherwise the vanilla use.

Caterpillar (matureCaterpillar 429-452): maturationTime++; damage += caterpillar metabolism; mature when maturationTime >= round(lifespan / (fertility * 2)) and canTakeFlight. It then spawns the butterfly on the first air block of west (x-1), east (x+1), north (z-1), south (z+1), in that order (attemptButterflySpawn), and clears the caterpillar. Otherwise, if it just became destroyed, sendNetworkUpdate.

Drops (BlockForustryLeaves):
- Break (func_149681_a, 80-100): on a non-decorative leaf, fortune from the held enchantment; on the server, a held IToolGrafter gives saplingModifier = grafter.getSaplingModifier(held, ...), costs the grafter 1 durability, and if the stack empties the player's item is destroyed. Then the drop list is getLeafDrop(world, profile, x, y, z, saplingModifier, fortune) and is kept for getDrops.
- getDrops (102-110): the kept list if set, else getLeafDrop with saplingModifier 1.0 and no profile.
- getLeafDrop (112-132): for a non-decorative leaf with a tree: tree.getSaplings(world, profile, x, y, z, saplingModifier) gives sapling germlings (SAPLING stack per non-null entry); if hasFruit: produceStacks(world, x, y, z, ripeningTime) is added. Decorative leaves and leaves without a tree give nothing. The chance per sapling is the tree's (tree_growth-tree-genome).
- Shears (isShearable true; onSheared 147-160): the vanilla shear drops, and each ItemBlockLeaves stack gets the decorative NBT (species only), so a sheared leaf keeps its species and no fruit or tree.

Fire and light: flammability 60 on every face; isFlammable true; fire spread DOWN 20, UP 5, every side 10. Light/opacity is the vanilla leaves (func_149662_c and func_149646_a not read beyond the names).

Bonemeal (IGrowable): canGrow (func_149851_a, 269-272) true when the leaf has fruit and ripeness < 1.0; grow always succeeds (func_149852_a true); the growth (func_149853_b, 278-283) adds a full ripeness (addRipeness(1.0)), so bonemeal ripens the fruit at once.

Hitbox (func_149668_a 169-172) and the leaf's entity-collide hook (func_149670_a 174-177) were not read.

### tree_blocks: Saplings

BlockSapling extends BlockTreeContainer (which implements the random tick and the tile entity: `BlockTreeContainer.func_149674_a` calls TileTreeContainer.onBlockTick when nextFloat <= 0.1, about one tick in ten). TileSapling is the block entity.

Saved (TileSapling 23-26 and 17-20): the base tree container data, plus "TT" (timesTicked int).

Random tick: TileSapling.onBlockTick: timesTicked++, then tryGrow(false).

tryGrow(bonemealed) (61-86):
1. No tree: nothing.
2. maturity = getRequiredMaturity = round(tree.getRequiredMaturity() * treekeeping.getMaturationModifier(genome, 1.0)) (34-38).
3. If timesTicked < maturity: if bonemealed, timesTicked = maturity; otherwise nothing.
4. Else: generator = tree.getTreeGenerator(world, x, y, z, bonemealed). If it is a WorldGenBase: generate(world, x, y, z, bonemealed); otherwise the vanilla generate(world, rand, x, y, z). If generated: breedingTracker.registerBirth(tree).
The sapling is replaced by the generated tree; the tree size and height checks are in WorldGenArboriculture.canGrow and generate (`tree_shapes-base`). A failed attempt keeps timesTicked, so every later random tick tries again.

Bonemeal: canGrow (BlockSapling func_149851_a 140-143 -> TileSapling.canAcceptBoneMeal 40-59): no tree false; timesTicked < maturity true; otherwise the generator (when it is WorldGenArboriculture) runs preGenerate and then canGrow(world, x, y, z) decides; a non-arboriculture generator gives true. Success roll (func_149852_a 145-147): nextFloat < 0.45. Growth (func_149853_b 149-154): tryGrow(true).

Validity (func_149718_j, 96-103): no tile false; else tree.canStay(world, x, y, z). Neighbour update (func_149695_a, 105-111): when not valid, the sapling drops as a sapling item and is removed.

Breaking (removedByPlayer, 122-128): on the server, unless creative, if the player can harvest the block, dropAsSapling (the tree's SAPLING germling at the block, 130-138); then the block is removed. getDrops (113-115) returns nothing, so the sapling item comes only from removedByPlayer or the neighbour update.

Render: render class not read. Shape: not a full cube (func_149662_c false, func_149686_d false). Hitbox func_149668_a (50-52) not read.

### tree_blocks: Fruit pods

A detached pod in the original gives nothing (its drop list is empty). DECISION: the port drops the fruit of a ripe pod, so nothing is lost.

BlockFruitPod extends the vanilla cocoa block, so it sits on a side of a tree block (func_149718_j: BlockUtil.getDirectionalMetadata >= 0). TileFruitPod is the block entity. No GUI, no energy, no items or fluids sides.

Stages: maturity 0, 1, 2 (MAX_MATURITY 2). getRipeness = maturity / 2.0. Stage textures (getIcon 90-92) not read.

Set (setFruit 35-43): allele (IAlleleFruit), sappiness (float), indices (copied int array).

Saved (func_145841_b 59-68): "UID" (allele UID, if set), "MT" (maturity short), "SP" (sappiness float), "IN" (indices int array). The load path (45-57) was not read.

Random tick (BlockFruitPod 31-41): if the pod is no longer attached, it drops as an item (dropBlockAsItem with its meta) and is removed; else TileFruitPod.onBlockTick: if canMature (maturity < 2) and nextFloat <= sappiness: mature() (maturity++, sendNetworkUpdateRipening).

Bonemeal: canGrow (104-107) = canMature; success always (109-111); growth (113-118) = mature() (one stage).

Drops: removedByPlayer (43-54): on the server, every stack of getDrop() (the fruit provider's getFruits at the current maturity, 98-100) is dropped at the block, then the vanilla removal. getDrops (56-58) is empty. Picking fruit (pickFruit, 129-138): no allele gives an empty list; else the getDrop() stacks, maturity = 0 and sendNetworkUpdateRipening. The tool argument is not used. Hand-pick caller not read (as for leaves).

Fruit providers (FruitProviderPod, FruitProviderRandom, FruitProviderRipening, FruitProviderNone) belong to the tree_growth slice; their getFruits and getColour bodies were not read.

Fire: not set in the pod class (vanilla cocoa defaults; not read).

### tree_blocks: Wood

Every wood block (logs, planks, slabs, stairs, fences, fireproof and not) is a BlockWood or subclass with a TileWood block entity. TileWood holds woodType (EnumWoodType, default LARCH) and saves it as "WT" (ordinal). The block's meta is the registry's wood index, not used for the wood type once the tile is there. The item form carries the wood in NBT (ItemBlockWood.saveToItemStack, not read).

Wood type table (EnumWoodType, NEW 7-79): 29 types in order LARCH, TEAK, ACACIA, LIME, CHESTNUT, WENGE, BAOBAB, SEQUOIA, KAPOK, EBONY, MAHOGANY, BALSA, WILLOW, WALNUT, GREENHEART, CHERRY, MAHOE, POPLAR, PALM, PAPAYA, PINE, PLUM, MAPLE, CITRUS, GIGANTEUM, IPE, PADAUK, COCOBOLO, ZEBRAWOOD. Hardness: SEQUOIA 4.0, BALSA 1.0, GREENHEART 7.5, PINE 3.0, all others 2.0. Vanilla clashes (`not_vanilla`): ACACIA and CHERRY (see map_trees).

Hardness (BlockWood.func_149712_f, BlockSlab.func_149712_f, BlockArbFence.func_149712_f): the wood's hardness, or 2.0 with no tile. Stairs and the ctor-set hardness: BlockArbStairs and BlockArbFence ctors set hardness 2.0 (BlockArbStairs has no override, so stairs are always 2.0). Resistance: 5.0 for logs, planks, slabs, fences and stairs (setResistance 5.0). Harvest: axe, level 0. Material: wood; sound: wood; creative tab: arboriculture.

Fire, non-fireproof (BlockWood.isFlammable/getFlammability/getFireSpreadSpeed): flammable, flammability 20, fire spread 5 on every face. Fireproof: not flammable, flammability 0, spread 0.

Logs (BlockLog overrides spread only): non-fireproof spread DOWN 20, UP 5, sides 10; fireproof spread 0. Flammability 20 inherited.

Break drops (BlockWood.func_149681_a -> TileWood.getDrops): the same block with the wood's stack, one item. Double slab: two single slabs of the same wood.

Placement axis (logs only, func_149660_a 46-63): the clicked face sets the axis bit: top or bottom face keeps meta 0 (vertical), the x-faces (4, 5) set 4, the z-faces (2, 3) set 8.

Placing a log (func_149749_a 30-44): the vanilla placement, then every block within radius 4 gets beginLeavesDecay, so nearby leaves start their decay check.

Textures: planks use the plank icon of the tile's wood on every face (func_149673_e) and the item icon by meta (func_149691_a). Logs use IconProviderWood.getLogIcon(type, meta, side) on every face (func_149673_e) and the item icon for LARCH. Slabs use the plank icon of the tile's wood on every face (world) and LARCH plank (item). Stairs use the tile's plank icon (world) and LARCH plank (item). Fences use the tile's plank icon (world) and LARCH plank (item). The icon provider's internals were not read.

Fuel value: not in these classes. It belongs to the plugin's fuel handler (not read in this slice).

### tree_blocks: Logs

Logs are BlockLog (fireproof flag from the registry). Per wood: "log" and "log_fireproof". Behaviour as in Wood, plus: axis placement (func_149660_a), spread rules above, decay trigger on placement (func_149749_a). canSustainLeaves (95-97) and isWood (99-101) return values not read; treat logs as leaf-sustaining per the decay rule only if confirmed.

### tree_blocks: Planks

BlockPlanks (fireproof from the registry). Per wood: "planks" and "planks_fireproof". Uses the Wood rules unchanged (fire from BlockWood, hardness from the wood). Item icon from meta (func_149691_a), world icon from the tile.

### tree_blocks: Slabs

BlockSlab(doubleSlab, fireproof). Half slab and double slab are the same block class; the registry has four slab blocks per wood (slabs, slabsDouble, and their fireproof twins). For the port the double slab is a state of the slab (26.4.1 vanilla slab shape: top, bottom, double), so no separate id. Half slab placement: top or bottom half by the click (vanilla slab). getPickBlock returns the single slab; a double slab breaks into two single slabs of the same wood (TileWood.getPickBlock, amount 2). Hardness per wood (func_149712_f). Fire: non-fireproof flammable 20, spread 5 on every face; fireproof 0 and 0. Item block: func_149694_d returns the block item.

### tree_blocks: Stairs

BlockArbStairs(par2Block, fireproof) extends the vanilla stairs with the base block passed in the registry (the registry call was not read, so the base block's identity is unverified). Per wood: "stairs" and "stairs_fireproof". Facing and half from the vanilla stairs. Hardness 2.0 always, resistance 5.0, harvest axe 0. Drops the stairs of the wood (TileWood.getDrops). Fire: no override in BlockArbStairs, so the vanilla stairs flammability (not flammable) applies to both fireproof and not. Java oddity: the fireproof flag does nothing to fire on stairs; the port matches the Java unless decided otherwise (open question). Opaque: func_149710_n returns true (name not mapped).

### tree_blocks: Fences

BlockArbFence(fireproof) extends the vanilla fence. Per wood: "fence" and "fence_fireproof". Connects to other fences of the valid list (PluginArboriculture.validFences, isFence) and to blocks that are solid and not fence gates or leaves (func_149826_e 59-68). Hardness per wood (func_149712_f 113-116), resistance 5.0, harvest axe 0. Drops the fence of the wood. Fire: non-fireproof flammable 20, spread 5 on every face; fireproof 0 and 0.

### tree_blocks: Arborist chest

BlockArboriculture (one block, registry arboriculture) with BlockArboricultureType ARBCHEST at meta 0, block entity TileArboristChest extends TileNaturalistChest. The GUI, inventory and sides belong to the naturalist chest (another slice); this slice writes only the block's placement and the arboriculture recipe (`" # ","XYX","XXX"` in map_trees).

### tree_blocks: Village trades

VillageHandlerArboriculture.manipulateTradesForVillager (19-30) adds three trades per villager, in order:
1. 8 emeralds for a random tree's sapling (random template from the tree root, genome, tree in the villager's world, SAPLING germling).
2. 2 emeralds for PluginArboriculture.items.grafterProven.
3. 1 emerald for 32 planks of a random wood (EnumWoodType.getRandom, woodItemAccess.getPlanks(wood, false)).
Emerald is Items.field_151166_bC (vanilla emerald, in 26.4.1 the emerald item).
