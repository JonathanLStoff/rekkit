# Thaumcraft 4 (4.2.3.5) behaviour spec, part F: the world

Source: `assets/decompiled/Thaumcraft-1.7.10-4.2.3.5`. Clean-room: behaviour only, in our own words.
Numbers are the Java values as read. "unverified" marks anything not confirmed.

## 1. Aura nodes (TileNode, BlockAiry)

### 1.1 Node types (NodeType, in ordinal order)
NORMAL (0), UNSTABLE (1), DARK (2), TAINTED (3), HUNGRY (4), PURE (5). The ordinal is saved as one byte.

### 1.2 Node modifiers (NodeModifier, ordinal order)
BRIGHT (0), PALE (1), FADING (2). Saved as one byte; -1 means no modifier.

### 1.3 Spawn (ThaumcraftWorldGenerator.createRandomNodeAt)
- Type: silverwood spawn forces PURE. Eerie spawn forces DARK. Otherwise 1 in `Config.specialNodeRarity` rolls a special type: roll 0-2 DARK, 3-5 UNSTABLE, 6-8 PURE, 9 HUNGRY. Else NORMAL.
- Modifier: 1 in `specialNodeRarity / 2` rolls a modifier, uniformly BRIGHT, PALE or FADING. Otherwise none.
- Base aura: `BiomeHandler.getBiomeAura(biome)` (see part 3). In a taint biome the aura is multiplied by 1.5. Then, with 50% chance, a non-PURE node becomes TAINTED and the aura is multiplied by 1.5 again.
- Silverwood or "small" spawn: aura divided by 4 (integer).
- Total vis value = random in `[aura/2, aura/2 + aura/2)`.
- Aspects: a biome tag from `BiomeHandler.getRandomBiomeTag(biome)` at amount 2. If there is none, one random complex aspect (amount 1) and one random primal aspect (amount 1).
- Then each of 3 rolls with 50% adds one aspect at amount 1: a complex aspect with chance 1/`specialNodeRarity`, otherwise a primal.
- Type extras: HUNGRY adds HUNGER 2, and GREED 1 with 50%. PURE adds LIFE 2 or ORDER 2 (50/50). DARK adds each of DEATH, UNDEAD, ENTROPY, DARKNESS at 1 with 50% each.
- Surroundings (11x11x11 box centred on the node): water blocks > 100 adds WATER 1; lava > 100 adds FIRE 1 and EARTH 1; plain stone > 500 adds EARTH 1; foliage > 100 adds PLANT 1.
- Split: each aspect gets a weight of 50-74 if its amount is 2, else 25-74. The total vis value is shared by weight, integer division per aspect.
- Placement: if the target cell is air, BlockAiry is set there (meta 0). The TileNode gets type, modifier and aspects (both current and base set to the same list).

### 1.4 Natural placement (generateWildNodes, generateTotem)
- Wild node: 1 in `Config.nodeRarity` per chunk (only when `Config.genAura`). Surface height is the first uncovered Y. If that is under 2, the Y is recomputed as sea level + random(-32..31) + surface, and if still under 2 it becomes 32 + random(0..63). Y is raised by 1 if the block above is air, then by a random 0-3 if that cell is air or replaceable. Nodes above the world height are skipped.
- Totem (structure node): only in overworld and dim 1, only in a fresh chunk, and only when no wild node was made. Chance 1 in `nodeRarity * 10`. Searches down from the surface, skipping leaves and a surface tree root, until grass. Requires 2+ free cells above, builds a cosmetic solid pillar (meta 1 at base, meta 0 above), and at a random cell above count 1 with chance 1/4 places a node at +count and stops. Otherwise a node is placed at +5 with a meta 8 solid cap. The node is made with `silverwood=false, eerie=false, small=true` (so aura / 4). Totems are the "ruined totems" of the brief.

### 1.5 Node regeneration and decay (TileNode.handleRecharge, count = ticks since load)
- Base regeneration interval (ticks per +1 vis per aspect): 600. BRIGHT 400, PALE 900, FADING 0 (no regeneration).
- Locked (see 1.7): lock 1 doubles it, lock 2 multiplies it by 20.
- Every 600-equivalent interval (`count % regeneration == 0`, and not in a wait) one random aspect below its base gains +1 from the node's own store, unless `wait > 0`.
- Every 1200 ticks, each aspect with 0 stored vis loses 1 from its base. With 1/20 chance (or base <= 0) the aspect is removed entirely. Then with 1/5 chance: BRIGHT clears, no modifier becomes PALE; and if PALE, with 1/5 chance it becomes FADING. The node is refreshed after removing an aspect.
- When no aspects remain, the node is removed: BlockAiry is set to air; a magical log loses one meta step.
- Offline catch-up: on load, if `now - lastActive > regen * 75 ms`, the node refills up to min(elapsed/interval, base vis count) single points, each to a random aspect below base.
- `wait` is set to `regeneration / 2` on the node that was drained from (see 1.6), delaying its refill.
- A node change (`nodeChange`) resets regeneration to -1, so the interval is recomputed next tick.

### 1.6 Wand drain (onUsingWandTick)
- Drains every 5 ticks of holding the wand. Tap amount is 1; +1 with research NODETAPPER1 and +1 with NODETAPPER2 (max 3).
- Sneaking is required to take all of a primal, unless NODEPRESERVE research is done. With NODEPRESERVE (and not sneaking) at least one point is kept in the node (tap = amount - 1 when it would empty the aspect). It is not kept for wood rods or iron caps.
- The wand receives as much as it has room for; the rest stays in the node. Only the amount actually taken is removed.
- Visual: the node's drain colour is the aspect colour.

### 1.7 Locks (checkLock)
- A node is "locked" when the block below it is the stone device (ConfigBlocks.blockStoneDevice) with meta 9 (lock 1) or meta 10 (lock 2), and no redstone power is on that block. Checked when `count <= 1` or `count % 50 == 0`.
- A locked node cannot be discharged by neighbouring nodes (`getLock() == 1` stops discharge in handleDischarge) and can still be drained by a wand under the normal rules (1.6).
- A lock change resets regeneration.

### 1.8 Node-to-node flow (handleDischarge, handleRecharge)
- Every node with `count % inc == 0` (inc = 2 normal; 1 for HUNGRY or BRIGHT; 3 for PALE; PALE also skips half the ticks randomly) picks a random offset in x, y, z within -4..4 (a difference of two random 0-4 values). If an airy block node is there and it is not locked:
  - If the other node's average vis (aspects + base, divided by 2) is below this node's: it moves one point of a random aspect it holds. If this node is under its base for that aspect, the point is stored locally; otherwise the point is taken into the base (1 in 1+base/1.5 for shiny, 1 in 1+base for normal) and a 1/3 chance drops the other node's base by 1.
  - The other node's `wait` is set to its regeneration / 2 and a zap particle packet is sent (radius 32).
- A PALE node that gains base has a 1/100 chance per gain to lose its PALE modifier.

### 1.9 Node behaviours by type (per tick, server side)
- HUNGRY: each tick does a visual ray-cast. Every 50 ticks it picks a random point in a 16-block cube; if the ray from the node hits a block within 16 (256 squared), the block is removed if its hardness is 0 to 5 (and not air). Client shows particles. With `Config.hardNode`, entities within 15 blocks are pulled and get a pull impulse; living entities within 2 blocks take 1 damage per tick, and when they die the node may gain one aspect from the entity's scanned primals.
- TAINTED: every 50 ticks, a random point within 8 blocks gets its biome set to the taint biome. With `Config.hardNode` and 50% chance, a random fibre spread at offset 5 (BlockTaintFibres.spreadFibres). A non-PURE/non-TAINTED node in a taint biome becomes TAINTED with 1/500 chance every 100 ticks.
- UNSTABLE: every 100 ticks with 50%: if unlocked, drops one random primal as an aspect orb; if locked, with 1/(10000/lock) chance per try it becomes NORMAL. A FADING modifier with lock > 0 becomes PALE with 1/(12500/lock).
- DARK: every 50 ticks (client counts sinister nodes in the compass list every 50 ticks). If the node's biome is not blacklisted, a random point within 12 blocks becomes the eerie biome. With `hardNode` and 50%, a giant brainy zombie spawns within 5 blocks if the area has 3 or fewer such mobs in a 10x6x10 box and the spawn is valid.
- PURE: every 50 ticks in overworld-like dimensions (not -1, 1, or blacklisted): a random point within 8 blocks in a non-blacklisted biome: taint biome becomes magical forest; a magical log on the node's own cell also converts the point to magical forest.
- NORMAL: no per-tick effect beyond the above.

### 1.10 Node stabilizer, jars, relays, energised nodes, vis network
- Node stabilizer (TileNodeStabilizer, 5 methods): unverified, see 1.11.
- Jar node (TileJarNode, 26 methods): unverified; to be read.
- Vis relays and VisNetHandler: unverified; to be read.

### 1.11 Unverified in this draft
- Node stabilizer, transducer, energized node (TileNodeEnergized), node in jar (TileJarNode), vis relay network range/charge, and totem details beyond part 1.4 are not yet confirmed.

## 2. World generation

### 2.1 Entry and dimensions (ThaumcraftWorldGenerator.worldGeneration)
- Outer (eldritch) dimension id from `Config.dimensionOuterId` (default in Config, see 5): maze generation only.
- Nether (-1): totem and wild nodes only (no ores, trees, structures).
- End (1): nothing.
- Every other dimension: surface pass (generateSurface).
- Blacklist: `getDimBlacklist` returns -1 (none), 0 and 2 mean "no ores/aura" (level 0 and 2 skip ores and aura; -1 allows all).
- Flat worlds (generator name starting "flat") skip vegetation, aura and structures.

### 2.2 Surface pass order (generateSurface)
1. Vegetation (if not blacklisted, `genTrees`, new chunk or `regenTrees`): see 2.5 and 2.6.
2. Ores (if not level 0 or 2): see 2.3.
3. Aura: a scattered-feature check at the chunk centre places one node at that feature's Y + 3 (once per structure hash); then wild nodes (2.4 / node part 1.4).
4. Structures (overworld only, `genStructure`, not flat): one random column per chunk at surface - 9.
   - 1 in 150: a mound (WorldGenMound), placed at the column; on success a node is placed at +9 x, +8 y, +9 z, eerie (DARK) type. A random value 400-599 is computed but unused.
   - Else 1 in 66: an eldritch stone ring (WorldGenEldritchRing), width and height each 11 + 2*random(0..5) (11 to 21). Y raised by 8. On success a node at +2 y, eerie type, and a maze thread starts for the ring.
   - Else 1 in 40: hilltop stones (WorldGenHilltopStones), Y raised by 9. On success a node at +5 y, eerie type.
   - Then a totem attempt (1.4).

### 2.3 Ores (generateOres, only in biomes not blacklisted at level 0 or 2)
- Cinnabar: 18 tries per chunk. X,Z uniform in chunk; Y uniform in [0, worldHeight/5). If the target is plain stone (replaceable ore-gen rule with stone), set `blockCustomOre` meta 0. Gated by `genCinnibar`.
- Amber: 20 tries per chunk. X,Z uniform; Y = surface - random(0..24). Replace stone with `blockCustomOre` meta 7, placed with flag 2. Gated by `genAmber`.
- Infused stone: 8 clusters per chunk. X,Z uniform; Y uniform in [0, max(5, surface - 5)). Cluster meta from 1 to 6 (random). With 1/3 chance the biome's tag decides the meta instead: no tag -> random 1-6; AIR 1; FIRE 2; WATER 3; EARTH 4; ORDER 5; ENTROPY 6. The cluster is a minable blob of size 6 in stone (`blockCustomOre` at that meta). Gated by `genInfusedStone`.
- Infused meta-to-aspect map (block `blockCustomOre` metas 1-6): 1 AIR, 2 FIRE, 3 WATER, 4 EARTH, 5 ORDER, 6 ENTROPY. Meta 7 is amber (not infused).

### 2.4 Biome aura and tags (BiomeHandler, registered in Config.registerBiomes)
Biome dictionary types map to an aura level (base vis per node) and a biome tag aspect. A biome's aura is the average of its types' aura values; if a type is unknown the default is 100.
Type registrations (aura, tag, greatwood allowed, greatwood chance):
- WATER 100 WATER no 0; OCEAN 120 WATER no; RIVER 100 WATER no; WET 80 WATER no.
- HOT 100 FIRE; DESERT 100 FIRE; NETHER 120 FIRE; MESA 80 FIRE (all no greatwood).
- DENSE 100 ORDER; SNOWY 80 ORDER; COLD 80 ORDER; FROZEN 100 ORDER; MUSHROOM 140 ORDER (no greatwood).
- CONIFEROUS 100 EARTH greatwood yes 0.2; FOREST 120 EARTH greatwood yes 1.0; SANDY 80 EARTH no; BEACH 80 EARTH no.
- SAVANNA 80 AIR greatwood yes 0.2; MOUNTAIN 100 AIR no; HILLS 120 AIR no; PLAINS 80 AIR greatwood yes 0.2.
- DRY 80 ENTROPY no; SPARSE 80 ENTROPY no; SWAMP 120 ENTROPY greatwood yes 0.2; WASTELAND 80 ENTROPY no.
- JUNGLE 100 PLANT no; LUSH 100 PLANT greatwood yes 0.5.
- MAGICAL 100 no tag, greatwood yes 1.0; END 80 VOID no; SPOOKY 80 SOUL no; DEAD 50 DEATH no.
- Dictionary types for our biomes: taint = MAGICAL + WASTELAND; eerie = MAGICAL + SPOOKY; eldritch lands = MAGICAL + SPOOKY + END; magical forest = MAGICAL + FOREST.
- Random tag for a biome (used by nodes and infused stone): one of the biome's types picked uniformly; its tag (may be none). Greatwood chance for a biome is the first type that allows greatwood.

### 2.5 Biomes
Common settings: temperature and rainfall are the vanilla biome fields; see each below.

- Magical forest (BiomeGenMagicalForest). Weight in the biome manager: `magical_forest_biome_weight` default 5 (WARM and COOL lists). Temperature 0.7, rainfall 0.6, height 0.2 (base) 0.2 (var). Top and filler: `theBiomeDecorator` values set to 2, 10, 12, 6, 6 (roughly tree-density and similar). Name "Magical Forest". Colour: grass 5635969 (blue variant 6728396), foliage 6750149 (blue 7851246), base colour 6747307 (blue 6728396), water multiplier 30702.
  - Flowers: all flower meta values at weight 10 from the vanilla flower block.
  - Trees: 1/14 silverwood (params 8, 5), else 1/10 greatwood, else the big magical tree. Tall grass: 1/4 double, else single.
  - Spawns: wolf 2 (1-3), horse 2 (1-3) as creatures; witch 3, enderman 3, pech 10 (1-2, if `spawn_pechs`), wisp 10 (1-2, if `spawn_wisps`) as monsters.
  - Decoration: 0-2 blobs of block 'Blocks.mossy_cobblestone' (vanilla ore-like blob of meta 0). Random 4x4 grid of big mushrooms, 1/40 each. Then 10 mana pods at Y 64 (see 3.4). Then 8 tries: at a grass block above Y 50, adjacent to a log, place `blockCustomPlant` meta 5 (shimmerleaf type 5, unverified mapping).
- Eerie (BiomeGenEerie). Temperature 0.5, rainfall 0.5, height 1 / 2. Name "Eerie". Grass 4212800, foliage 4215616, sky 2237081, water 3035999.
  - Clears creature list; adds bat 3 (1-1). Monsters: witch 8, enderman 4, brainy zombie 32 (if `spawn_angry_zombies`), giant brainy zombie 8, wisp 3 (if `spawn_wisps`), eldritch guardian 1 (if `spawn_eldercreatures`).
- Taint (BiomeGenTaint). Weight `taint_biome_weight` default 2 (WARM and COOL). Name "Tainted Land". Height 2/2/-999 min (no vanilla vegetation). Grass 7160201, foliage 8154503, sky 8144127, water 13373832. No temperature/rainfall rain (`func_150566_k` returns null: no mushroom/no swamp variant).
  - Creature list cleared; monster list cleared; taintacle (1, 1-1) if `spawn_taintacles`.
  - Trees: 1/8 big magical tree; else default.
  - Decoration: 0-2 taint blobs (WorldGenBlockBlob of taint block meta 0). Ten tries: at a grass top, taint fibres (meta 0, flag 2) on grass; on any replaceable block above grass, taint fibres. Eight tries: columns become taint biome and an adjacent-to-solid air cell gets taint fibres.
- Eldritch lands (BiomeGenEldritch). Registered but not weighted; used in the outer dimension. Details unverified (not read).
- Taint spread (taint biome, not a generated biome): `taint_biome_spread` default in Config (see 5); 0 disables.

### 2.6 Trees
- Greatwood: generated from `generateGreatwood` at 1 in 25 chunks, placed at a random column; success needs biome greatwood chance > random float (see 2.4). Uses WorldGenGreatwoodTrees(false) with a 1/8 flag for a bigger version. Exact shape: unverified (444-line class, not read in this draft).
- Silverwood: `generateSilverwood` at 1 in 60 chunks. Allowed in magical forest, taint, and any MAGICAL biome that is not the plains (id 1 vanilla) or ice-plains-like; other biomes refuse. Uses WorldGenSilverwoodTrees(false, 7, 4). Exact shape: unverified.
- Magical forest biome trees: silverwood (8, 5), greatwood, or big magical tree (see 2.5).
- Magical logs and leaves: BlockMagicalLog and BlockMagicalLeaves; shapes unverified in this draft.
- Saplings and mana beans: unverified.

### 2.7 Plants, mana pods, mounds, rings, totems, villages, retrogen
- Mana pods (WorldGenManaPods, 1 method): placed 10 per magical forest chunk at Y 64. Details unverified.
- Mound (WorldGenMound, 2546 lines): placed with 1/150 per chunk. Internal layout unverified.
- Hilltop stones, eldritch ring, totems: see 2.2 and 1.4.
- Villages: wizard tower component (ComponentWizardTower, 5 methods) and banker house (ComponentBankerHome, 7 methods), registered by VillageWizardManager and VillageBankerManager. Villager trades are unverified.
- Retrogen: `regen_*` keys in config (see 5). With the key `regen_key` changed, existing chunks rerun the enabled passes (aura, structures, cinnabar, amber, infused stone, trees, taint).

## 3. Taint, flux and potions

### 3.1 Taint block (BlockTaint, metas 0 crust, 1 soil, 2 flesh)
- Hardness 2.0, blast resistance 10.0, gore sound, ticks randomly. Creative tab TC. Material: taint (MaterialTaint). Metas 0-2 in the creative tab.
- Textures: taint_crust (meta 0), taint_soil (meta 1), fleshblock (meta 2). Grass tint for soil is the taint biome grass colour; the block colour is a 9-cell average of the biome grass colour.
- Random tick (server only), meta 2 does nothing:
  1. Biome spread attempt (see 3.3).
  2. Meta 0 (crust) falls as a falling block if unsupported, or slides one block sideways into an empty space that has crust support below for 4 cells.
  3. A random cell at offset (x -1..1, y -3..1, z -1..1). If its column biome is the taint biome, try to place taint fibres there (see 3.2). Meta 0 also has 1/200 chance per tick (when the cell above is air and nearby taint-spore swarmers are absent within 16 blocks) to despawn itself and spawn a taint spore swarmer above it; otherwise, if all six neighbours are taint and the cell above is taint, it becomes flux goo (quanta = `BlockFluxGoo.getQuanta()`, flag 3).
  4. Outside the taint biome: meta 0 becomes flux goo with 1/20 per tick; meta 1 (soil) reverts to dirt with 1/10 per tick.

### 3.2 Taint fibres (BlockTaintFibres, spreadFibres)
- A fibre is placed in an air or replaceable cell (or flower or leaves) that is next to a solid block and is not only touched by taint. Not allowed in liquid cells.
- Meta choice on placement: 0 (default) most of the time; if the cell above is air and the cell below is solid, a 9-in-10 roll is meta 1, then 10-in-12 meta 2, else meta 3 (the four variants are the visual types). Flag 3, then a block-update notify.

### 3.3 Taint biome spread (BlockTaintFibres.taintBiomeSpread)
- Only when `biome_taint_spread` (Config key) is above 0. Per tick, one random neighbour column in x and z (-1..1 each) is checked. If the column is not taint biome and `rand(taintSpreadRate * 5) == 0` and at least 2 adjacent taint cells exist, the column becomes the taint biome. The "1 in n per block update" wording in the config comment is therefore 1 in n*5 in practice.

### 3.4 Flux goo (BlockFluxGoo, fluid, quanta metas 0-7, slime size from meta)
- Fluid block with a custom material; sound gore. Still and flow icons: fluxgoo.
- Entity contact: a thaumic slime entity takes size +1 with 50% chance while size is below the goo meta; a goo cell with meta above 1 drops to meta-1, else it is removed.
- Random tick:
  - Meta 2 to 5 and the cell above is air: 1/25 chance to remove the goo and spawn a thaumic slime of size 1 (sound gore).
  - Meta 6 or 7 and the cell above is air: 1/25 chance to spawn a size-2 thaumic slime; otherwise, if `biome_taint_from_flux` is on, 1/50 chance the column becomes taint biome and the cell becomes fibres.
  - Other metas: 1/30 chance to lose one quanta (remove at meta 0); with 50% also emit flux gas (BlockFluxGas, meta 0) in the cell above when it is air.
- The goo's own quanta metas: `getQuanta()` (the default fluid quanta is set in the constructor of BlockFluidFinite; unverified value).

### 3.5 Flux gas (BlockFluxGas)
- Gas fluid with a density direction (`getDensityDir`/`setDensityDir`) so it rises. Still and flow icons: unverified (texture names not read). Render: BlockGasRenderer (client, not read in detail).

### 3.6 Potions
- Flux taint (PotionFluxTaint, id from Config potionTaintPoisonID default 19): icon index (3,1), effectiveness 0.25, beneficial flag true (rendered as beneficial by the code). Applies once every `40 >> amplifier` ticks (so amplifier 0 every 40 ticks, amplifier 1 every 20, and so on). Each application: a taint-type mob (ITaintedMob) is healed 1; other mobs and players take 1 taint damage on the schedule, the exact gating (health above 1, invulnerability check) unverified. Damage source is the taint source.
- Vis exhaust (PotionVisExhaust, id Config potionVisExhaustID default 18): icon (5,1), effectiveness 0.25. No per-tick effect; it is a timer that blocks vis-related gains in the wand logic (unverified usage).
- Infectious vis exhaust (potionInfVisExhaustID default 18), blurred (potionBlurredID default 18), thaumarhia (potionThaumarhiaID default 18), unnatural hunger (potionUnHungerID default 17), sun scorned (default 17), warp ward (default 23), death gaze (default 17): classes exist (PotionInfectiousVisExhaust, PotionUnnaturalHunger, PotionWarpWard, PotionDeathGaze, and others); their numbers are unverified in this draft.
- Potion ids are taken from the first free vanilla slots at init (`initPotions`, 8 custom potions); the id defaults above are only fallbacks. Unverified: whether ids collide on a vanilla-sized list.

## 4. Loot

- Loot bag (ItemLootBag, meta 0 common, 1 uncommon, 2 rare; stack size 16, not damageable, creative tab TC). Textures: lootbag, lootbagunc, lootbagrare. Tooltip "tc.lootbag".
- Right-click use: rolls 8 + random(0..4) items (8 to 12) from `Utils.generateLoot(meta, random)`, drops each as an item entity at the player, plays the coins sound at 0.75 volume, and consumes one bag. Loot generation table: unverified (Utils.generateLoot not read).
- Loot urns and loot crates (BlockLoot family, BlockLootCrateRenderer, BlockLootUrnRenderer): their chest-style loot additions and chest hook into loot tables: unverified in this draft.

## 5. Config keys (Config.initialize, registerBiomes; defaults as read)

Biomes:
- `taint_biome_weight` 2; `biome_taint` id (default from field, unverified); `magical_forest_biome_weight` 5; `biome_magical_forest` id (unverified); `biome_eerie` id (unverified); `biome_eldritch` id (unverified); `outer_lands_dim` id (unverified).
- `blue_magical_forest` (boolean, default from field, unverified).
- `biome_taint_from_flux` (boolean, default from field, unverified).
- `biome_taint_spread` (int, default from field, unverified).
- `glowing_taint` (boolean, default from field, unverified).

World_Generation (booleans, all default true): `generate_aura_nodes`, `generate_structures`, `generate_cinnibar_ore`, `generate_amber_ore`, `generate_infused_stone`, `generate_trees`, `generate_taint`.

World_Regeneration (booleans, all default false): `aura_nodes`, `structures`, `cinnibar_ore`, `amber_ore`, `infused_stone`, `trees`, `taint`. `regen_key` string default "DEFAULT" (changing it reruns the enabled passes).

Research: `research_difficulty` 0 (0 normal, -1 easy, 1 hard); `aspect_total_cap` 100.

Monster_Spawning (booleans, default true): `spawn_angry_zombies`, `spawn_fire_bats`, `spawn_taintacles`, `spawn_wisps`, `spawn_taint_spores`, `spawn_pechs`, `spawn_eldercreatures`. `champion_mobs` default from field (unverified).

General: `node_rarity` 36 (one node per 36 chunks on average), `special_node_rarity` 18, `hard_mode_nodes` (default from field, unverified), `allow_cheat_sheet` false, `allow_warded_stone` true, `allow_mirrors` (from field), `color_blind`, `shaders`, `crooked`, `wuss_mode`, `wand_dial_bottom`, `golem_delay` 5 ticks, `golem_ignore_delay` 10000 ms (min 1000), `golem_link_quality` 16 (below 4 disables), `notification_delay` 5000 ms, `notification_max` 15, `display_aspects` false, `golem_chest_interact` true, `portablehole_blacklist` "iron_door", `thaumcraft_villager_id` and `thaumcraft_banker_id` from ConfigEntities.

Runic_Shielding: `runic_recharge_speed` (ms, min 500), `runic_recharge_delay` (ticks, min 0), `runic_cost` (centi-vis, min 0), defaults from fields (unverified).

Enchantments: `ench_haste` (id 150), `ench_repair` (id 151).

Field defaults (no config key read here): aura size constant 4.0F (`auraSize`); `nodeRarity`, `specialNodeRarity` as above.

## 6. Table of textures (named in the code, files not read)

| Name | Used by | What it shows |
|---|---|---|
| thaumcraft:taint_crust | taint block meta 0 | crusted taint surface |
| thaumcraft:taint_soil | taint block meta 1 | taint-tinted soil |
| thaumcraft:fleshblock | taint block meta 2 | flesh |
| thaumcraft:fluxgoo | flux goo still and flow | goo |
| thaumcraft:lootbag, lootbagunc, lootbagrare | loot bag meta 0/1/2 | bag, uncommon bag, rare bag |
| thaumcraft:potions (misc/potions.png) | taint and vis exhaust icons | status icon sheet |

Other texture names (fibres, gas, crates, urns, nodes): unverified.

## 7. Oddities and bugs

- Node decay uses `count % regeneration` with regeneration -1 or 0 in some states; FADING sets regeneration to 0, so no refill happens. Recommendation: keep FADING as "no refill" explicitly.
- The "1 in n per block update" taint spread wording is off by a factor of 5 in code (rand(rate * 5)). Recommendation: document the real chance (1 in 5n per attempt).
- Taint-to-biome and blacklist checks compare biome ids with `Config.biomeTaintID` in one place and the field `ThaumcraftWorldGenerator.biomeTaint` in others. Recommendation: use one id source in the port.
- Mound (WorldGenMound) is 2546 lines of generated data; its shape is unverified and must be read before porting.
- Unverified: greatwood and silverwood tree shapes, mana beans and pods, cinderpearl, vishroom, shimmerleaf details, node stabilizer, transducer, energised node, node in jar, vis relay range and charge, totems in detail, villager trade tables, loot tables, and most potion numbers beyond those listed.
