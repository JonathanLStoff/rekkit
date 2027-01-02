# Forustry part: butterflies (lepidopterology)

Source: forestry_1.7.10-4.2.16.64 (NEW). Package `forustry/lepidopterology/`. 42 classes; this pass read the entity, AI, genetics, items, spawner, mating recipe, tracker and flutterlyzer GUI. Not read (other slices or other passes): see the last section. Species table: planning/mods/forestry.parts/map_bees.md "Butterfly species" (31 butterflies, uid `lepi<Name>`, and 3 moths, uid `moth<Name>`).

### butterflies: genetics
`genetics/Butterfly.java:37-279`, `ButterflyGenome.java:22-116`, `api/lepidopterology/EnumButterflyChromosome.java:14-50`, `ButterflyHelper.java:31-218` (root "rootButterflies", karyotype = EnumButterflyChromosome.values()).
Chromosomes in order (14): SPECIES (species allele), SIZE (float), SPEED (float), LIFESPAN (int), METABOLISM (int), FERTILITY (int), TEMPERATURE_TOLERANCE, HUMIDITY_TOLERANCE (tolerance), NOCTURNAL, TOLERANT_FLYER, FIRE_RESIST (bool), FLOWER_PROVIDER (flowers), EFFECT (effect), TERRITORY (area; not read by any butterfly code here).
Allele values used (EnumAllele, `core/genetics/alleles/EnumAllele.java`):
- Size (float): SMALLEST 0.3, SMALLER 0.4, SMALL 0.5, AVERAGE 0.6, LARGE 0.75, LARGER 0.9, LARGEST 1.0.
- Speed (float): SLOWEST 0.3 (dominant), SLOWER 0.6 (dom), SLOW 0.8 (dom), NORMAL 1.0, FAST 1.2 (dom), FASTER 1.4, FASTEST 1.7.
- Lifespan (int): SHORTEST 10, SHORTER 20 (dom), SHORT 30 (dom), SHORTENED 35 (dom), NORMAL 40, ELONGATED 45 (dom), LONG 50, LONGER 60, LONGEST 70.
- Metabolism and fertility: plain ints set by species (template default METABOLISM 3, FERTILITY 3; species set 5, 8, 10, 2).
- Tolerance: NONE (template default), BOTH_1 (dom at 380), UP_1 (dom), DOWN_1 (dom), UP_2..UP_5, DOWN_2..DOWN_5, BOTH_2..BOTH_5 not read.
- Booleans default false (NOCTURNAL, TOLERANT_FLYER, FIRE_RESIST). FLOWER_PROVIDER default Flowers.VANILLA.
- EFFECT default `AlleleButterflyEffect.butterflyNone`; its doEffect returns the stored data unchanged. No butterfly effect does anything.
Template: `ButterflyBranchDefinition.getTemplate` (40-61) sets SIZE SMALL, SPEED SLOWEST, LIFESPAN SHORTER, METABOLISM 3, FERTILITY 3, both tolerances NONE, booleans false, FLOWER VANILLA, EFFECT none. `ButterflyDefinition.init` (309-316) then sets the species allele, runs `setSpeciesProperties` (climate) and `setAlleles` (per-species overrides), and calls `registerTemplate`. Default individual (no NBT, or a null setIndividual) is `MothDefinition.Brimstone.getTemplate()` (ButterflyHelper 165-167).
Genome getters (ButterflyGenome): getSize, getLifespan, getSpeed, getMetabolism, getFertility, getToleranceTemp/Humid, getNocturnal, getTolerantFlyer, getFireResist, getFlowerProvider, getEffect, getPrimary (active SPECIES), getSecondary (inactive SPECIES).
Individual (Butterfly): constructor from genome calls `IndividualLiving(genome.getLifespan())`. `mate(individual)` stores the mate's genome (Butterfly 245-249). Mutations: `ButterflyHelper.registerMutation` (176-184) has no caller in the read tree and no mutation class is registered in NEW: butterfly mutations are none.
Climate: `isAcceptedEnvironment(world,x,y,z)` (Butterfly 159-176) takes the biome's temperature (EnumTemperature.getFromBiome), humidity (EnumHumidity.getFromValue on biome rainfall), and calls `AlleleManager.climateHelper.isWithinLimits` with the primary species temperature and humidity and the genome's two tolerances.
Flight rule `canFly(world)` (154-156): false when raining and not TOLERANT_FLYER; otherwise `isActiveThisTime(isDay)` (235-237): true if NOCTURNAL, else `isDay != primary.isNocturnal()`. `canTakeFlight` (150-152) = canFly and the climate check. `canSpawn` (119-147) = canFly, then biome: if the species has spawn biomes, any one `BiomeDictionary` type must match (strictSpawnMatch is false for every species, AlleleButterflySpecies 96-98), then the climate check.
Caterpillar (`spawnCaterpillar`, 179-204): null unless a mate is set. Species mutation (`mutateSpecies` 206-233): with a coin flip one parent's SPECIES primary and the other's secondary are taken; each registered butterfly mutation rolls `chance > rand*100`; none are registered, so the result is null. Every chromosome is then `Chromosome.inheritChromosome(rand, p1, p2)` (only when both parents have the chromosome). The child is `new Butterfly(new ButterflyGenome(chromosomes))`, with no mate.
Loot: `getLootDrop` (251-264) rolls each primary butterflyLoot entry at `value * metabolism/10` where metabolism is genome METABOLISM divided by 10 (float). `getCaterpillarDrop` (266-278) does the same with caterpillarLoot, with no nursery argument used. Who calls getCaterpillarDrop is not read (tree_blocks, leaves).
Species fields (AlleleButterflySpecies 23-169): texture path (`getEntityTexture`), serum colour, rarity (default 0.1; set by ButterflyDefinition), flightDistance (default 5.0; setFlightDistance), isActualNocturnal (setNocturnal), spawnBiomes (EnumSet of BiomeDictionary types, addSpawnBiome/addSpawnBiomes), butterflyLoot and caterpillarLoot maps (filled outside the read methods). isSecret is rarity < 0.8. getComplexity = (int)(1.35/rarity*1.5). Research bounty: a serum. Icon colour pass 0 = serum colour, pass 1 = white.
Lepidopterist tracker: see its own section.

### butterflies: species
`genetics/ButterflyDefinition.java:20-344` (31 butterflies, enum constants with rarity, dominant flag, serum colour, branch), `genetics/MothDefinition.java:18-97` (3 moths: Brimstone (default template, uid mothBrimstone), LatticedHeath (SIZE SMALLEST, rarity 0.5), Atlas (SIZE LARGEST, not dominant, rarity 0.1)), `genetics/ButterflyBranchDefinition.java:13-117` (24 branches, each a BranchButterflies with uid `moth.<name>`), `genetics/ButterflyFactory.java:10-29` (createSpecies registers the allele on the SPECIES chromosome).
Constructor (ButterflyDefinition 286-300): uid `forustry.lepi<Name>`, unlocalised name `for.butterflies.species.<branch>.<speciesName>`, texture `forustry:textures/entity/butterflies/lepi<Name>.png`, authority "Sengir", rarity from the constant (`setRarity`). Moths use the same pattern with uid `moth<Name>`.
Species count: 31 + 3 = 34. Dominance, rarity, serum colour and per-species allele values are in map_bees.md (the table). Climate overrides (setSpeciesProperties): CitrusSwallow, EmeraldPeacock, ThoasSwallow, MBlueMorpho, PBlueMorpho, RBlueMorpho, Batesia and Malachite set WARM+DAMP (Malachite WARM+DAMP per map), BlueDuke COLD, Glasswing WARM.

### butterflies: entity
`entities/EntityButterfly.java:44-441` (extends EntityCreature). Constants: COOLDOWNS 1500, EXHAUSTION_REST 1000, EXHAUSTION_CONSUMPTION 100000, MAX_LIFESPAN 168000 (ticks). Default size 0.75, default state FLYING.
- Datawatcher (func_70088_a 77-82): 16 species uid (string), 17 size*100 (int, default 75), 18 state ordinal (byte).
- Ctors: (world) runs setDefaults (AI, below); (world, butterfly) also calls setIndividual.
- setIndividual (247-264): null becomes the default individual; contained = butterfly; fire immunity from FIRE_RESIST; `size = genome.getSize()`; hitbox `setSize(size, 0.4)`; species = genome primary. Server writes datawatcher 17 = (int)(size*100) and 16 = species uid. Client sets the texture from `species.getEntityTexture()`.
- Client update (352-369): if species null, reads uid from dw16 and size from dw17/100; state from dw18 (setState if different).
- Server and client update (371-386): vertical velocity *= 0.6 every tick. If exhaustion > 100000, 1 in 20 chance per tick of 1 damage (DamageSource field_76377_j). If age > 168000, 1 damage every tick. Cooldowns cooldownEgg and cooldownPollination count down to 0.
- Movement steering (updateAITasks, 389-402): only when the state moves (FLYING, GLIDING, RISING) and a flightTarget is set. Velocity eases toward signum(diff) * (0.5, 0.7, 0.5) at 0.1 per tick; yaw follows atan2 of the horizontal velocity; move speed = genome speed each tick.
- Drops on death (func_70628_a 339-350): contained.getLootDrop, then the pollen stack (POLLEN type of the pollen's tree root) if any.
- Interaction (func_70085_c 311-337): dead returns false; empty hand returns false; held item must be IToolScoop, else false. Server: the catch counts as the tracker's registerCatch (primary and secondary species), drops a BUTTERFLY stack of contained at the entity, then removes the entity. Client: player swing.
- Pick block (getPickedResult 431-440): a BUTTERFLY stack built from the species' template (not the individual).
- Save (func_70014_b 98-111, func_70037_a 113-128): NBT "BTFLY" (genome), "PLN" (pollen, optional), "STATE" (byte), "EXH" (int). Not saved: cooldowns, flightTarget, destination. Load uses TreeManager.treeRoot.getMember for PLN.
- Render: `RenderButterflyEntity` (9-34): model scale = getSize(); draws only when isRenderable (species set); texture = species texture; wing flap = state.getWingFlap. RESTING and HOVER use an irregular wing yaw (RenderButterflyItem.getIrregularWingYaw) seeded from the system time and the species uid hashCode; other states use age + partial tick. getSwingProgress (418-425) is the flap interpolation.
- Fixed behaviour: canBePushed false (296), collideWithEntity none (300), no fall damage or fall state (404-412, empty), canTriggerWalking false (404), not a pressure-plate trigger (414, true), isAIEnabled true (303), portal time 1000 (287), sound volume 0.1 (427), canDespawn (307-309) = age > 168000, canSpawn (283) = true (natural spawn is only from the spawner, see spawner), getName = species name when set.
- Health: no setMaxHealth in this class; the health is the EntityCreature default (not set here; the 1.7.10 default is not in the read code).
- Exhaustion: changeExhaustion clamps at 0. Movement and Rise add 1 per update tick; Rest subtracts 1 per update tick. canFly = contained.canTakeFlight at the entity's position.
- EnumButterflyState: FLYING (moves), GLIDING (moves; never set in the read code), RISING (moves), RESTING (no movement), HOVER (no movement; set when no target is found). Wing flap per state as above.

AI tasks (setDefaults 84-91; priority: lower runs first; mutex bits from the base class):
| priority | class | role |
| 8 | AIButterflyFlee | flee a player |
| 9 | AIButterflyMate | mate at a nursery |
| 10 | AIButterflyPollinate | pollinate a flower |
| 11 | AIButterflyRest | land on a block |
| 12 | AIButterflyRise | climb |
| 12 | AIButterflyWander | wander (added after Rise, so Rise is tried first) |
Mate and Pollinate extend AIButterflyInteract with mutex bits 3 (move and look); the others set no mutex.

### butterflies: flight goals
`entities/AIButterflyBase.java:8-51`, `AIButterflyMovement.java:5-52`, `AIButterflyFlee.java:5-35`, `AIButterflyRise.java:3-65`, `AIButterflyWander.java:3-27`, `AIButterflyRest.java:11-87`, `EnumButterflyState.java:5-29`.
- Base targets: getRandomDestination: in water, the upward target; else RandomPositionGenerator within 16 horizontal and 7 vertical of the butterfly. validateDestination: y >= 1; the block is not liquid unless allowed (upward allows liquid); the block is replaceable; the species accepts the environment there. getRandomDestinationUpwards: y + (rand 0..9) + 2.
- Flee (priority 8, 11-34): a player within the primary species flightDistance (`world.getClosestPlayerToEntity`) who is not sneaking and that the butterfly can see. A random target is picked; rejected if the player is nearer to the target than to the butterfly. On success: destination set, state FLYING.
- Movement (the base of Flee, Rise and Wander): continues while state is FLYING, the target is set, the destination equals it, and the distance to it is more than 2.0 (else destination null). Update: in water picks an upward target; if the butterfly collided with a block (field_70132_H) a random 50/50 choice of new random target or null; else a 1 in 300 chance of a new random target. Sets the destination and adds 1 exhaustion per tick. Reset clears the target.
- Rise (priority 12, 9-64): starts only with no destination, and then with a 1 in 64 chance unless blocked horizontally. Target is upward; null sets HOVER (if the state moves) and fails; else sets state RISING. Continues while RISING and the distance is more than 2.0. Update: in water upward; a 1 in 62 chance to drop the target when collided vertically; sets destination; +1 exhaustion.
- Wander (priority 12, 9-26): starts with no destination; random target (null sets HOVER); else FLYING. Uses Movement's continue and update.
- Rest (priority 11, 17-86): does not start when exhaustion < 1000 and canFly. Else at (x, floor y, z): canLand needs the block at the position replaceable and either a plant (flower, IPlantable, IGrowable, plant material) or a fence, wall or leaves below; the block one below must not be air or liquid, and the species must accept it. Start: destination null, state RESTING. Continues while not (exhaustion <= 0 and canFly) and not in water. Update: -1 exhaustion per tick. The state stays RESTING after Rest ends until another goal sets it.

### butterflies: mating and pollination
`entities/AIButterflyInteract.java:5-47`, `AIButterflyMate.java:8-47`, `AIButterflyPollinate.java:9-59`.
Base: starts only in state RESTING, with the block under the butterfly not air (the "rest" block), and canInteract(); continues while canInteract and not hasInteracted. Reset clears the flags.
- Mate (priority 9): canInteract = cooldownEgg <= 0 and the genome has a mate and the world has at most spawnConstraint (100) EntityButterfly and `GeneticsUtil.canNurse(butterfly, world, rest)`. Update (once): if the rest block is an IButterflyNursery (a leaf, tree_blocks) that canNurse: `setCaterpillar(butterfly.spawnCaterpillar(nursery))`; with chance 1/fertility the butterfly dies (health set to 0). Then hasInteracted and cooldownEgg = 1500.
- Pollinate (priority 10): canInteract = cooldownPollination <= 0 and `PluginLepidopterology.isPollinationAllowed` (config allowPollination true), a check-pollinatable at the rest block that the genome's flower provider accepts, and (no pollen held or canMateWith(pollen)). Update: if no pollen held, take the block's pollen; else if the block canMateWith the held pollen, mateWith it and drop the held pollen. Then hasInteracted and cooldownPollination = 1500.
- A caterpillar put in a nursery is the ItemButterflyGE caterpillar path (items section); the leaf's own maturing is tree_blocks.

### butterflies: spawner
`ButterflySpawner.java:12-52` (ILeafTickHandler; registered by PluginLepidopterology, config spawnConstraint 100, entityConstraint 1000).
On a random leaf tick (onRandomLeafTick): fail unless rand < tree sappiness * tree yield. Pick a uniform random template from the 34 butterfly templates. Fail unless rand < species rarity * 0.5. Fail if the world has more than spawnConstraint (100) EntityButterfly. Fail unless `spawn.canSpawn(world,x,y,z)` (canFly and biome and climate). Then the first free block of (x-1,y,z), (x+1,y,z), (x,y,z-1), (x,y,z+1) gets a copy of the butterfly at y + 0.1 (`spawnButterflyInWorld`, `EntityUtil.spawnEntity`). Always returns false (the leaf is not destroyed).
Tree sappiness and yield are the tree genome's (tree_blocks / tree_growth).

### butterflies: mating recipe
`recipes/MatingRecipe.java:11-62` (IRecipe, 2-slot crafting; `getRecipeSize` 2).
Matches (func_77569_a): exactly one BUTTERFLY-type item that is not mated (isMated false) and exactly one SERUM-type item; other items are ignored. Output (func_77572_b): copy of the butterfly, `mate(serum genome)`, as a BUTTERFLY stack. Result preview (func_77571_b): last matched butterfly, else a BUTTERFLY stack of the default template (unknown). Registered in PluginLepidopterology.registerRecipes (105-137).

### butterflies: lepidopterist tracker
`genetics/LepidopteristTracker.java:11-35` (extends BreedingTracker, speciesRootUID "rootButterflies"). Per player file "LepidopteristTracker.<player id or common>" in the world (ButterflyHelper.getBreedingTracker 196-207). registerCatch(butterfly) registers the primary and secondary species with the player's tracker; registerPickup does nothing. Used by the scoop catch.

### butterflies: items
`items/ItemButterflyGE.java:34-206` (one class, 3 registrations: butterflyGE = BUTTERFLY, serumGE = SERUM, caterpillarGE = CATERPILLAR; `items/ItemRegistryLepidopterology.java:6-11`). Creative tab lepidopterology. Metadata is the NBT genome. Name: "???" with no NBT, else the individual's display name. Creative list: all 34 templates; hidden secrets (rarity < 0.8) unless debug. Passes 2 (pass 0 species colour, pass 1 white). Icons: BUTTERFLY and SERUM "liquids/jar.contents" and "liquids/jar.bottle"; CATERPILLAR "caterpillar.body" and "caterpillar.body2".
- butterfly_ge (BUTTERFLY): on the ground (onEntityItemUpdate 85-129): only after age >= 80 ticks, server only, a 1 in 24 chance per tick, the butterfly canTakeFlight at the item, and the world has at most entityConstraint (1000) EntityButterfly; then spawns an EntityButterfly and shrinks the stack by 1 (or removes the item). Use on blocks: none (returns false).
- serum_ge (SERUM): no ground release, no block use. Its only use is the mating recipe.
- caterpillar_ge (CATERPILLAR): block use (func_77648_a 171-205), server only: the target tile must be an IButterflyNursery (a leaf, tree_blocks) that canNurse(butterfly); then setCaterpillar(butterfly), a leaf-destroy FX (BLOCK_DESTROY, LEAF sound), and 1 item used unless creative. Otherwise false.
- Stacks produced by the entity and the recipe are BUTTERFLY or SERUM stacks through `butterflyRoot.getMemberStack`.

### butterflies: flutterlyzer
`items/ItemFlutterlyzer.java:11-25` (ItemWithGui; getGui = GuiFlutterlyzer, getContainer = ContainerAlyzer over ItemInventoryFlutterlyzer(butterflyRoot); hints key "flutterlyzer"). `gui/GuiFlutterlyzer.java:23-261` (extends GuiAlyzer, key "gui.flutterlyzer"). Creative icon map: one BUTTERFLY stack per species (hideSecrets false).
- Page choice (func_146976_a 38-73): loop inventory slots k = 1..6 skipping 5; the first slot holding an analysed butterfly sets page = k. Pages: 1 genetics, 2 climate and behaviour, 3 loot, 4 mutations (GuiAlyzer), 6 classification (GuiAlyzer); 0 and 5 show the overview (GuiAlyzer). Slot 5 never selects a page.
- Page 1 (75-146): text layout columns "active" at x 90 and "inactive" at x 155; rows: species, size, lifespan, speed (the size row takes its tooltip key from SPEED), metabolism (GenericRatings.rateMetabolism of both alleles), fertility (drawFertilityInfo at 90 and 155, colour by dominance), flowers (descriptions), effect (names).
- Page 2 (148-223): climate and humidity rows show the primary species value in both columns (lines 156-157 and 170-171 use getPrimary for both); tolerance rows (active 90, inactive 155) for temperature then humidity; diurnal and nocturnal yes/no per column (active: genome nocturnal or primary; inactive: the inactive NOCTURNAL allele or secondary); tolerant flyer and fire resist rows.
- Page 3 (225-260): "loot.butterfly" heading, then icons of the primary butterflyLoot keys from x 12 in steps of 18, a new line past x 148; then "loot.caterpillar" with caterpillarLoot icons the same way.
- Gauges: none. The class draws only text and item icons (no drawTexturedModalRect). Inventory slot layout is in ItemInventoryAlyzer and ContainerAlyzer (not read here).

### butterflies: lepidopterist chest
`blocks/BlockLepidopterology.java:6-11` (BlockBase<BlockLepidopterologyType>, creative tab lepidopterology, `super(true)`), `blocks/BlockLepidopterologyType.java:9-40` (LEPICHEST, meta 0, tile ident "forustry.LepiChest", renderer `Proxies.render.getRenderChest("lepichest")`), `tiles/TileLepidopteristChest.java:6-10` (extends TileNaturalistChest with butterflyRoot). `blocks/BlockRegistryLepidopterology.java:6-8` registers it.
- Shape: chest renderer. Facing: not found in these classes.
- Contents and GUI: the naturalist chest (TileNaturalistChest, owned by bee_housing-naturalist-chest). Its screen is not part of this slice.

## Not read in this part
- `AlleleButterflyEffectNone` (12 lines, the no-effect allele, trivial), `ItemRegistryLepidopterology` and `BlockRegistryLepidopterology` (registrations, covered by map_bees.md).
- `ProxyLepidopterology`, `ProxyLepidopterologyClient`, `ModelButterfly`, `RenderButterflyItem` (getIrregularWingYaw is used here but not read), `CommandButterfly`, `CommandButterflyKill` (the "other" pass).
- `GuiAlyzer` (overview, mutations and classification pages), `ItemInventoryAlyzer`, `ContainerAlyzer` (bee_housing or core).
- `TileLeaves` (the nursery: canNurse, setCaterpillar, the caterpillar's maturing and getCaterpillarDrop callers; tree_blocks).
- `IndividualLiving` (how the lifespan integer ages the individual in NBT; core).
- `PluginLepidopterology` (config spawnConstraint 100, entityConstraint 1000, allowPollination true; registerRecipes 105-137; registered entity and spawner).
- Where butterflyLoot and caterpillarLoot maps are filled (not in the read classes).
