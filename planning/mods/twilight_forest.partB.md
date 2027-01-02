# Twilight Forust (1.4.7) part B: items, recipes, uncrafting table, treasure, achievements, event listeners

Scope: twilightforest/item/* (all item classes), TFRecipes, TFEnchantment, EnchantmentTFFireReact, TFEventListener, TFTickHandler, TFTreasure, TFTreasureItem, TFTreasureTable, ContainerTFUncrafting, InventoryTFGoblinInput, InventoryTFGoblinUncrafting, SlotTFGoblin{Assembly,CraftResult,Uncrafting}, client/GuiTFGoblinCrafting, TFAchievementPage.

Conventions used below. "Key" is the original unlocalized item name (the string the Java passes to the item). "obf X" means a vanilla item, block, enchantment, potion or class that the decompiled code refers to only by an obfuscated name; those are marked "unverified" because the mapping was not confirmed. Numeric item ids come from config (TwilightForestMod), not from this slice; they are not listed. Sprite cells (the x,y pairs from the item ctor) are the sprite-sheet cell, unverified as a pixel mapping.

Stack size, durability, and rarity come from the base item class and the chained calls: setMaxStackSize (`d`/`ck`), setMaxDamage (`e`), and makeRare. Base ItemTF has no durability and stack 64 unless changed.

## 1. Items (TFItems registration, all keys and shown names)

Shown names are the English strings in the registration list. Proposed id = snake_case of the key.

| Key | Shown name | Proposed id | Class | Stack | Durability | Rarity |
|---|---|---|---|---|---|---|
| nagaScale | Naga Scale | naga_scale | ItemTF | 64 | - | common |
| plateNaga | Naga Scale Tunic | naga_scale_tunic | NagaArmor (chest) | 1 | 336 | common |
| legsNaga | Naga Scale Leggings | naga_scale_leggings | NagaArmor (legs) | 1 | 315 | common |
| scepterTwilight | Scepter of Twilight | scepter_twilight | TwilightWand | 1 | 99 | common |
| scepterLifeDrain | Scepter of Life Draining | scepter_life_draining | LifeDrainWand | 1 | 99 | common |
| scepterZombie | Zombie Scepter | zombie_scepter | ZombieWand | 1 | 9 | common |
| oreMeter | Ore Meter [WIP] | ore_meter | OreMeter | 1 | none (unbreakable) | common |
| magicMap | Magic Map | magic_map | MagicMap | 1 | - | common |
| mazeMap | Maze Map | maze_map | MazeMap (no ores) | 1 | - | common |
| oreMap | Maze/Ore Map | maze_ore_map | MazeMap (ores) | 1 | - | common |
| feather | Raven's Feather | ravens_feather | ItemTF | 64 | - | common |
| magicMapFocus | Magic Map Focus | magic_map_focus | ItemTF | 64 | - | common |
| mazeMapFocus | Maze Map Focus | maze_map_focus | ItemTF | 64 | - | common |
| liveRoot | Liveroot | liveroot | ItemTF | 64 | - | common |
| ironwoodRaw | Raw Ironwood Materials | ironwood_raw | ItemTF | 64 | - | common |
| ironwoodIngot | Ironwood Ingot | ironwood_ingot | ItemTF | 64 | - | common |
| ironwoodHelm | Ironwood Helm | ironwood_helm | IronwoodArmor (helm) | 1 | 220 | common |
| ironwoodPlate | Ironwood Plate | ironwood_plate | IronwoodArmor (chest) | 1 | 320 | common |
| ironwoodLegs | Ironwood Legs | ironwood_legs | IronwoodArmor (legs) | 1 | 300 | common |
| ironwoodBoots | Ironwood Boots | ironwood_boots | IronwoodArmor (boots) | 1 | 260 | common |
| ironwoodSword | Ironwood Sword | ironwood_sword | IronwoodSword | 1 | 512 | common |
| ironwoodShovel | Ironwood Shovel | ironwood_shovel | IronwoodShovel | 1 | 512 | common |
| ironwoodPick | Ironwood Pick | ironwood_pick | IronwoodPick | 1 | 512 | common |
| ironwoodAxe | Ironwood Axe | ironwood_axe | IronwoodAxe | 1 | 512 | common |
| ironwoodHoe | Ironwood Hoe | ironwood_hoe | IronwoodHoe | 1 | 512 | common |
| torchberries | Torchberries | torchberries | ItemTF | 64 | - | common |
| venisonRaw | Raw Venison | venison_raw | food, 3 hp, 0.3 sat | 64 | - | common |
| venisonCooked | Venison Steak | venison_steak | food, 8 hp, 0.8 sat | 64 | - | common |
| hydraChop | Hydra Chop | hydra_chop | food, 18 hp, 2.0 sat, gives potion obf l.H level 5 at 100% (unverified) | 64 | - | common |
| fieryBlood | Fiery Blood | fiery_blood | ItemTF | 64 | - | rare |
| trophy | Hydra Trophy | hydra_trophy | ItemTFTrophy | 64 | - | common |
| fieryIngot | Fiery Ingot | fiery_ingot | ItemTF | 64 | - | rare |
| fieryHelm | Fiery Helm | fiery_helm | FieryArmor (helm) | 1 | 275 | common |
| fieryPlate | Fiery Plate | fiery_plate | FieryArmor (chest) | 1 | 400 | common |
| fieryLegs | Fiery Legs | fiery_legs | FieryArmor (legs) | 1 | 375 | common |
| fieryBoots | Fiery Boots | fiery_boots | FieryArmor (boots) | 1 | 325 | common |
| fierySword | Fiery Sword | fiery_sword | FierySword | 1 | 1024 | common |
| fieryPick | Fiery Pick | fiery_pick | FieryPick | 1 | 1024 | common |
| steeleafIngot | Steeleaf | steeleaf | ItemTF | 64 | - | common |
| steeleafHelm | Steeleaf Helm | steeleaf_helm | SteeleafArmor (helm) | 1 | 220 | common |
| steeleafPlate | Steeleaf Plate | steeleaf_plate | SteeleafArmor (chest) | 1 | 320 | common |
| steeleafLegs | Steeleaf Legs | steeleaf_legs | SteeleafArmor (legs) | 1 | 300 | common |
| steeleafBoots | Steeleaf Boots | steeleaf_boots | SteeleafArmor (boots) | 1 | 260 | common |
| steeleafSword | Steeleaf Sword | steeleaf_sword | SteeleafSword | 1 | 131 | common |
| steeleafShovel | Steeleaf Shovel | steeleaf_shovel | SteeleafShovel | 1 | 131 | common |
| steeleafPick | Steeleaf Pick | steeleaf_pick | SteeleafPick | 1 | 131 | common |
| steeleafAxe | Steeleaf Axe | steeleaf_axe | SteeleafAxe | 1 | 131 | common |
| steeleafHoe | Steeleaf Hoe | steeleaf_hoe | SteeleafHoe | 1 | 131 | common |
| minotaurAxe | Minotaur Axe | minotaur_axe | MinotaurAxe | 1 | 1561 (unverified, see tier) | common |
| mazebreakerPick | Mazebreaker | mazebreaker | MazebreakerPick | 1 | 1561 (unverified, see tier) | common |
| transformPowder | Transformation Powder | transformation_powder | TransformPowder | 64 | - | rare |
| meefRaw | Raw Meef | meef_raw | food, 2 hp, 0.3 sat | 64 | - | common |
| meefSteak | Meef Steak | meef_steak | food, 6 hp, 0.6 sat | 64 | - | common |
| meefStroganoff | Meef Stroganoff | meef_stroganoff | soup-style food, 8 hp | 1 (unverified: stack ctor uses stack size 8 arg, see note) | - | common |
| mazeWafer | Maze Wafer | maze_wafer | food, 4 hp, 0.6 sat | 64 | - | common |
| emptyMagicMap | Blank Magic Map | blank_magic_map | EmptyMagicMap | 64 | - | common |
| emptyMazeMap | Blank Maze Map | blank_maze_map | EmptyMazeMap (no ores) | 64 | - | common |
| emptyOreMap | Blank Maze/Ore Map | blank_maze_ore_map | EmptyMazeMap (ores) | 64 | - | common |
| oreMagnet | Ore Magnet | ore_magnet | OreMagnet | 1 | 12 | common |
| crumbleHorn | Crumble Horn | crumble_horn | CrumbleHorn | 1 | 1024 | common |
| peacockFan | Peacock Feather Fan | peacock_feather_fan | PeacockFan | 1 | 1024 | common |
| moonwormQueen | Moonworm Queen | moonworm_queen | MoonwormQueen | 1 | 256 | common |
| charmOfLife1 | Charm of Life I | charm_of_life_1 | ItemTFCharm | 64 | - | common |
| charmOfLife2 | Charm of Life II | charm_of_life_2 | ItemTFCharm | 64 | - | common |
| charmOfKeeping1 | Charm of Keeping I | charm_of_keeping_1 | ItemTFCharm | 64 | - | common |
| charmOfKeeping2 | Charm of Keeping II | charm_of_keeping_2 | ItemTFCharm | 64 | - | common |
| charmOfKeeping3 | Charm of Keeping III | charm_of_keeping_3 | ItemTFCharm | 64 | - | common |
| towerKey | Tower Key | tower_key | ItemTFTowerKey | 64 | - | common |
| borerEssence | Borer Essence | borer_essence | ItemTF | 64 | - | common |
| carminite | Carminite | carminite | ItemTF | 64 | - | rare |
| spawnEgg | Spawn | (spawn egg, creature egg) | ItemTFSpawnEgg | 64 | - | common |

Notes on the table:
- "1" in the stack column is from the `d(1)` chain call. Items without it keep the base stack of 64.
- meefStroganoff uses a soup-style class with an extra argument; the stack value was not confirmed. Treat as unverified, default 1 for soup in vanilla.
- The mod registers ids for `trophy` and `spawnEgg` in the same list; the spawn egg is not a TF creature-egg recipe item in this slice.
- Durability uses the base item's max-damage call on wands and tools (ItemTF tools inherit the tool material uses). Wands and fan/horn have no repair recipe.

### 1a. Armour material numbers (ARMOR_* in TFItems)

Format: name, durability factor, reduction points [helm, chest, legs, boots], enchantability.
- Naga: factor 21, [2, 7, 6, 3], enchant 15. Chest 7 points, legs 6 points. Durability = factor x slot base: chest 336, legs 315.
- Ironwood: factor 20, [2, 7, 5, 2], enchant 15. Helm 2, chest 7, legs 5, boots 2. Durability helm 220, chest 320, legs 300, boots 260.
- Fiery: factor 25, [4, 9, 7, 4], enchant 10. Helm 4, chest 9, legs 7, boots 4. Durability helm 275, chest 400, legs 375, boots 325.
- Steeleaf: the registration passes the IRONWOOD material to every steeleaf armour piece. The STEELEAF material (factor 10, [3, 8, 6, 3], enchant 9) is defined but never used. Oddity. Use: helm 2, chest 7, legs 5, boots 2, enchant 15, durability as ironwood.

Vanilla slot base durability used above: helm 11, chest 16, legs 15, boots 13 (unverified that the port uses the same base).

### 1b. Tool materials (TOOL_* in TFItems)

Format: name, harvest level, uses, mining speed, attack damage bonus, enchantability.
- Ironwood: harvest 2, uses 512, speed 6.5, damage 2, enchant 25.
- Fiery: harvest 4, uses 1024, speed 9.0, damage 4, enchant 10.
- Steeleaf: harvest 3, uses 131, speed 8.0, damage 3, enchant 9.
- Minotaur axe and Mazebreaker use an obf tool material `uq.d`. Likely the vanilla diamond-tier material (named EMERALD in 1.4.7): harvest 3, uses 1561, speed 8.0, damage 3, enchant 10. Unverified; the port should use diamond tier numbers.

Tool attack damage: sword = 4 + material damage. Pick, axe, shovel = vanilla base + material damage (vanilla base unverified in this slice). Hoe has no attack bonus.

### 1c. Item classes, behaviour (right click, hit, use, tooltip)

Charms (ItemTFCharm): no behaviour of their own. The effect is in the event listener (section 4). Charms are plain items, stack 64. Crafting: Life II = 4 x Life I; Keeping II = 4 x Keeping I; Keeping III = 4 x Keeping II (section 2).

Ore magnet (ItemTFOreMagnet): durability 12, stack 1.
- Right click starts a use (use duration constant unverified). Use is server-side only.
- After holding more than 10 ticks, on release: try up to 9 rays from the player's look (centre, then 8 offsets of 10 degrees: right, up-right, up, up-left, left, down-left, down, down-right). Each ray is 32 blocks.
- The first ray that finds an ore block (ore id list in isOre, unverified contents) with a replaceable block before it: it takes the whole vein (connected ore of the same id and meta, found by flood) and moves each vein block into the space at the replaceable block, leaving stone (obf amq.w) behind.
- Durability cost = number of blocks moved. If the stack reaches 0, the held item is removed. Success plays the portal sound.
- Tooltip: none.

Ore meter (ItemTFOreMeter): right click only, no durability (unbreakable). Stack 1.
- Counts blocks in a 7 x 7 chunk square centred on the player's chunk (radius 3 chunks).
- Chat output: "Ore Meter!", then "Metering chunks in radius 3 around chunk [x, z]", then per block: Coal, Iron, Gold, Diamond, Lapis, Redstone, Roots (log meta 5), Ore Roots (log meta 6), each with count and percent of total.
- Oddity: the per-chunk count helper is called with the centre chunk, not the loop variables. The 49 iterations count the centre chunk 49 times. Recommendation: count each chunk once (fix it in the port, record as a bug fix).
- Stone, dirt, gravel are counted in the total but not printed.

Crumble horn (ItemTFCrumbleHorn): durability 1024, stack 1.
- Right click starts use (duration unverified). On each tick after 10 ticks of use, every 5 ticks (server): look box: 3 blocks forward, radius 2 (a 4 x 4 x 4 box centred 3 blocks ahead).
- Crumbling per block: stone (obf amq.w) becomes obf amq.z at 1/5 chance; obf amq.bp meta 0 becomes meta 2 at 1/5; mazestone meta 1 becomes meta 4 at 1/5; obf amq.z becomes obf amq.I (gravel) at 1/5; gravel and dirt (obf amq.I, amq.y) are broken and dropped if harvestable, at 1/20 chance. Each change costs 1 durability.
- Plays "mob.sheep.say" pitch 0.8 each cycle.

Peacock fan (ItemTFPeacockFan): durability 1024, stack 1. Use duration constant unverified, use returns 1 cost per fan.
- Right click, not sneaking: gives potion obf j (identity unverified) for 45 ticks, level 0. If the player is already under that potion, the client gives a launch: x and z velocity x3, y velocity set to 1.5, and fall distance reset.
- Right click while sneaking: fan. Box 3 blocks ahead, radius 2. Blocks in the box: each flower-type block (obf class aje) that is harvestable is removed with a 1/3 chance (dropped as harvest). Entities in the box are pushed (fanEntitiesInAABB, body not read). Costs 1 durability per fan.
- Client particles: 30 "cloud" particles per fan, sound "random.breath".

Transformation powder (ItemTFTransformPowder): stack 64, rare.
- Right click: area particles only (30 magic-crit particles, box 2 blocks ahead, radius 1). No other effect.
- Hit an entity: if the entity has a paired form, it is replaced. The new mob is built in the same world at the same position and rotation; the old mob is removed; one powder is consumed. Client plays "mob.zombie.remedy" particles.
- Pairs (two-way):
  - TF Minotaur <-> obf qk
  - TF Deer <-> obf oz
  - TF Bighorn <-> obf pe
  - TF Boar <-> obf pd
  - TF Raven <-> obf ow
  - TF Hostile Wolf <-> obf pk
  - TF Penguin <-> obf oy
  - TF Hedge Spider <-> obf qp
  - TF Swarm Spider <-> obf qb
  - TF Wraith <-> obf qa
  - TF Redcap <-> obf qu
  - TF Skeleton Druid <-> obf qq
  (The obf side is the vanilla counterpart; exact names unverified.)

Scepter of Life Draining (ItemTFLifeDrainWand): durability 99 charges, stack 1, tooltip "N charges left".
- Right click starts use (duration unverified). Only used while charges remain.
- While held, every 5 ticks (server and client), target = entity under the player's look ray.
  - Target not already burning and health >= 1: sets target on fire (client trail and sound), deals 1 damage, and gives potion obf d (20 ticks, level 2). If the target is at or above the player's health, knocks the target back (velocity). Costs 1 charge.
  - Target health <= 3: shatter, the target is killed, the wand use stops. No charge lost on the kill path beyond the use.
  - Otherwise: deals 3 damage, potion obf d (20 ticks level 2), and every 10 ticks heals the player 1 food unit with 0.1 saturation. Costs 1 charge.
- Fire trail: red magic particle line from player to target.

Scepter of Twilight (ItemTFTwilightWand): durability 99, stack 1, tooltip "N charges left".
- Right click starts use. While held, every 6 ticks plays a fireball sound and fires one twilight bolt (EntityTFTwilightWandBolt) and costs 1 charge (server).

Zombie scepter (ItemTFZombieWand): durability 9, stack 1, tooltip "N charges left".
- Right click: if charges remain, ray up to 20 blocks, spawns one loyal zombie (EntityTFLoyalZombie) at the hit point, sets its owner to the player, and gives the zombie potion obf g for 1200 ticks level 1. Costs 1 charge. No hit: no charge.

Moonworm queen (ItemTFMoonwormQueen): durability 256, stack 1, use action bow-like (animation 0 to 12 ticks cycles two icons).
- Right click, use duration 72000.
- Use on a block (placement): places the moonworm block (TFBlocks.moonworm) on the clicked face. Refused if the block is already a moonworm, or if the stack is at durability limit. Placement costs 1 durability. Plays sound "mob.slime.big".
- Hold more than 12 ticks, release: fires one moonworm shot entity; costs 2 durability; only if durability + 1 < 256.
- Crafting: 3 torchberries plus the queen (damaged, durability -1 input) restores one queen (recipe in section 2).

Minotaur axe (ItemTFMinotaurAxe): tier see 1b. Stack 1.
- Left click on an entity while sprinting: records the target. The next hit on that same entity adds 7 damage (bonus charge damage) and clears the record. Tooltip "Extra charge damage".

Mazebreaker (ItemTFMazebreakerPick): tier see 1b.
- Mining speed x16 against mazestone (TFBlocks.mazestone). Creative tab item: ships pre-enchanted with enchant r level 4, enchant t level 3, enchant u level 2 (enchant obf ids; names unverified).

Fiery pick (ItemTFFieryPick): tier fiery (1b). Stack 1.
- Auto-smelt: when a block is broken, each block drop is smelted (furnace recipe). Smelting XP orbs are dropped (split into orbs as normal), the result item is dropped, and the raw drop is suppressed. Client shows flame particles only.
- Hit entity (player/mob), if it is not fire-immune: sets it on fire for 15 seconds (server).
- Repair material: fiery ingot.
- Can harvest the obf block id amq.as in addition to normal rules (name unverified).
- Tooltip: "Auto-smelting".

Fiery sword: tier fiery. Stack 1, repair material fiery ingot.

Fiery armour (4 pieces): stack 1; armour numbers in 1a; enchant in section 2.
- Armour texture: the fiery render layer (texture set "fiery_").

Naga armour (chest and legs): stack 1; no helm or boots exist. Armour texture set "nagascale_".

Ironwood and Steeleaf tools (sword, shovel, pick, axe, hoe): stack 1, tool tier see 1b. No special effects. Ironwood repair material is not set in this slice (unverified).

Scepter, life drain etc. stack 1.

Trophy (ItemTFTrophy): right click on a block face.
- Refused on the bottom face, on a block that is not solid on that face, and when the placement is not allowed for the player.
- Places the trophy block (TFBlocks.trophy) on the adjacent cell in the clicked direction. Sets the skull owner from the stack's stored owner name; rotation from the player's yaw on top placement (16 steps).
- Consumes 1.

Tower key (ItemTFTowerKey): right click on a tower device block (TFBlocks.towerDevice) with metadata 4. Calls the unlock helper (BlockTFTowerDevice) and consumes 1. Server only. Refused otherwise.

Magic map (ItemTFMagicMap): stack 1. Filled map, no crafting effect of its own in this slice.
- Map data key "magicmap" plus map id counter. Tick updates the map colours from the carrier's surroundings (updateMapData: body not read in this slice; detail unverified).
- Right click: calls the same map-data lookup and shows the map (no item change).
- Achievement and recipes: see sections 2 and 3.

Maze map (ItemTFMazeMap), and maze/ore map (mapOres = true): stack 1.
- Map data "mazemap" plus map id counter. Tick scans around the carrier (YSEARCH = 3 blocks vertical). Ore map variant marks ore positions. Body of updateMapData not read in this slice: detail unverified.

Blank magic map (ItemTFEmptyMagicMap): stack 64 (no d(1)). Right click: consumes 1 blank, creates a new magic map item, and makes map data at scale 4 (each map pixel = 16 blocks, one map spans 2048 blocks), centred on the nearest 2048 grid point to the player, in the current dimension. If the stack is larger than 1, the map is given to the player (inventory or dropped) and the blank stays. Awards achievement "twilightMagicMap" when the made item is a magic map.

Blank maze map (ItemTFEmptyMazeMap): stack 64. Right click: consumes 1, creates a maze map (or ore map for the ore variant) at scale 0 (one map pixel = 1 block... 128 blocks per map), centred on the nearest 128 grid point with an offset of plus 10 blocks, y centre = player Y. Awards achievement "twilightMazeMap" for maze, "twilightOreMap" for ore map. Same give-back rule as magic.

Spawn egg (ItemTFSpawnEgg): stack 64. Creates a creature of the TF list (block or entity types, detail not read). Tooltip and name come from the creature. Not analysed further.

Tower key, trophy: covered above.

Liveroot, feather, torchberries, fiery blood, borer essence, carminite, ironwood raw, steeleaf, fiery ingot, ironwood ingot, transformation powder: plain items. Rare rarity for fiery blood, fiery ingot, transformation powder, carminite.

Rare-ness only changes the name colour. Tooltips: ItemTF default: none, except where listed.

## 2. Recipes (TFRecipes, every one)

Format: result (count) = grid (ingredients). Ingredients named by mod item, or "obf X" for a vanilla item not resolved. Enchantments applied to the result by addEnchantedRecipe (enchant obf id, level). Count 1 unless shown.

Ore dictionary registrations first:
- "woodLog": TF log (meta any), TF magic log (meta any).
- "treeSapling": TF sapling (any meta).
- "treeLeaves": TF leaves, TF magic leaves (any meta).
- "plankWood": TF tower wood (any meta).

Shaped, smelting and misc:
1. Plank (4 TF log meta 0) = "w" (log). Any log in the grid makes 4 planks of meta 0.
2. Plank (4 TF log meta 1) from log meta 1.
3. Plank (4 TF log meta 2) from log meta 2.
4. Plank (4 TF log meta 1) from log meta 3 (note: meta 3 gives plank meta 1, not 3).
5. Smelting: TF log -> obf charcoal-like item (count 1, 0.1 xp).
6. Naga chest (plateNaga) with enchant obf e level 3 = "# #" / "###" / "###" with '#' = naga scale.
7. Naga legs (legsNaga) with enchant obf d level 3 = "###" / "# #" / "# #" with '#' = naga scale.
8. Firefly jar (1) = shapeless firefly block + obf item bt (both one).
9. Scepter of Twilight: shapeless: scepter (damaged) + obf item bn. Result is the scepter with the used charge recharged to the max? (recharge: the result keeps the damage value of the input replaced: recharge). Recharge means the scepter item is reset to full charges (damage 0). Recipe: scepter of twilight + 1 obf bn.
10. Scepter of Life Draining: shapeless scepter of life draining + 1 obf bv (recharge).
11. Zombie scepter (7 recipes, each recharges): scepter zombie + 1 obf bm + 1 obf bs of 7 metadata variants (16281, 16313, 16345, 16377, 8201, 8265, 8233). Those are variant meta values of the obf potion-like item bs (likely the potion/bottle variants). Recipe: zombie scepter + 1 obf bm + 1 of those items => zombie scepter, full charges. Each of the 7 variants is a separate recipe with the same result. Unverified which obf item (bs variants are likely potions).
12. Magic map focus (1) = shapeless: raven's feather + torchberries + obf aT.
13. Blank magic map (1) = "###" / "#X#" / "###", '#' = obf aK (likely paper), 'X' = magic map focus.
14. Blank maze map (1) = same ring, '#' = obf aK, 'X' = maze map focus.
15. Blank maze/ore map (1) = shapeless: maze map (any damage) + obf ak + obf aA + obf al.
16. Obf arrow-like: 4 of obf l = "X" / "#" / "Y" with 'Y' = raven's feather, 'X' = obf ap, '#' = obf D. (count 4).
17. Obf D (stick-like) from plant meta 14 (shapeless: 1 TF plant meta 14 -> 1 obf D).
18. Obf at (count 5) = "B" / "S": 'B' = torchberries, 'S' = obf D.
19. Ironwood raw (1) = shapeless: liveroot + obf o + obf bq.
20. Ironwood ingot (2) = smelting of raw ironwood (1.0 xp).
21. Ironwood helm (enchant obf j level 1) = "###" / "# #" with '#' = ironwood ingot.
22. Ironwood plate (enchant obf d level 1) = "# #" / "###" / "###".
23. Ironwood legs (enchant obf d level 1) = "###" / "# #" / "# #".
24. Ironwood boots (enchant obf f level 1) = "# #" / "# #".
25. Ironwood sword (enchant obf o level 1) = "#" / "#" / "X" with 'X' = obf D.
26. Ironwood shovel (enchant obf t level 1) = "#" / "X" / "X".
27. Ironwood pick (enchant obf r level 1) = "###" / " X " / " X ".
28. Ironwood axe (enchant obf u level 1) = "##" / "#X" / " X".
29. Ironwood hoe (no enchant) = "##" / " X" / " X".
30. Uncrafting table (1) = "###" / "#X#" / "###", '#' = obf aB, 'X' = maze map focus.
31. Venison steak: smelting of raw venison (0.3 xp).
32. Fiery ingot (1) = shapeless: fiery blood + obf o.
33. Fiery helm (enchant react-fire, level 2) = "###" / "# #" with '#' = fiery ingot.
34. Fiery plate (react-fire 2) = "# #" / "###" / "###".
35. Fiery legs (react-fire 2) = "###" / "# #" / "# #".
36. Fiery boots (react-fire 2) = "# #" / "# #".
37. Fiery sword (enchant obf p level 2) = "#" / "#" / "X" with '#' = fiery ingot, 'X' = obf bo.
38. Fiery pick (no enchant) = "###" / " X " / " X " with '#' = fiery ingot, 'X' = obf bo.
39. Steeleaf helm (enchant obf h level 2) = "###" / "# #" with '#' = steeleaf.
40. Steeleaf plate (enchant obf g level 2) = "# #" / "###" / "###".
41. Steeleaf legs (enchant obf e level 2) = "###" / "# #" / "# #".
42. Steeleaf boots (enchant obf f level 2) = "# #" / "# #".
43. Steeleaf sword (enchant obf q level 2) = "#" / "#" / "X" with 'X' = obf D.
44. Steeleaf shovel (enchant obf r level 2) = "#" / "X" / "X".
45. Steeleaf pick (enchant obf u level 2) = "###" / " X " / " X ".
46. Steeleaf axe (enchant obf r level 2) = "##" / "#X" / " X".
47. Steeleaf hoe (no enchant) = "##" / " X" / " X".
48. Meef steak: smelting of raw meef.
49. Moonworm queen (1) = shapeless: damaged moonworm queen (damage -1 input = any queen) + 3 torchberries. Recharge: result is a full queen.
50. Magic map cloning: magic map + blank magic map -> copy (custom recipe, TFMapCloningRecipe).
51. Maze map cloning: maze map + blank maze map -> copy.
52. Maze/ore map cloning: ore map + blank ore map -> copy.
53. Charm of Keeping II (1) = shapeless: 4 x charm of keeping I.
54. Charm of Keeping III (1) = shapeless: 4 x charm of keeping II.
55. Charm of Life II (1) = shapeless: 4 x charm of life I.
56. Tower wood (4, meta 0) = "##" / "##" with '#' = TF log meta 3.

Notes on the recipes:
- The Ironwood hoe, steeleaf hoe have no enchant in the recipe (null enchant).
- Ironwood and steeleaf armour recipes shown by enchant obf ids; the names are unverified.
- Fiery and naga armour: "react fire" enchant (section 4) is applied at the same level in recipes.
- Recipes 13 and 14 (magic map focus based) and 50 (magic map cloning) are duplicated in the file (magic map blank is registered twice: recipe 13 and again later). Recommendation: register once.
- Charms: no charm-of-life I or keeping I recipe in this slice (they are treasure only).
- Charm of Life I recipe is not in this slice (loot-only).

## 3. Uncrafting table (ContainerTFUncrafting, GuiTFGoblinCrafting)

Block: TF uncrafting table (recipe 30). The GUI texture is guigoblintinkering.png. GUI title "Uncrafting Table" at (8, 6). Inventory label at the GUI's inventory row, title text "container.inventory".

Slots (container coordinates, x,y in pixels relative to the GUI top-left):
- Input slot (1): x 13, y 35. Accepts an item only if it can be uncrafted (see rules). Stack 1 for this item in the port.
- Result slot (1): x 147, y 35. Output of the combined assembly and recraft. Taking it runs the recraft logic.
- Uncrafting grid (9 slots, 3x3): x = 300000 + col*18, y = 17 + row*18. Oddity: the x values are off-screen (x 300000). The GUI draws the ghost ingredients with a background helper (drawSlotAsBackground) at the Gui's slot positions instead. Recommendation: port the grid to visible x positions, the ghost ingredients visible in a 3x3 at the left-middle. (The shown positions are not a user-visible slot grid.)
- Assembly grid (9 slots, 3x3): x = 62 + col*18, y = 17 + row*18.
- Player main inventory (27): x 8 + col*18, y 84 + row*18.
- Player hotbar (9): x 8 + col*18, y 142.

Container flow:
1. Put an item in the input slot. The container finds a crafting recipe whose output matches the input (shaped recipes and shaped ore recipes only; shapeless recipes are not supported). Refused otherwise (no output).
2. The uncrafting grid receives the recipe's ingredients laid out in the recipe's width and height (each ingredient count clamped to 1; wildcard metadata becomes 0). Number of items returned to the input when taken: the recipe output count (numberOfInputItems).
3. If the input is damaged, the damaged component count (parts that are damaged) is restored: the same number of grid parts that are tools or armour are set to count 0 (no damage taken back).
4. Problematic ingredients (item with a mark and "itemMatter" in its name, unverified class flags) are removed from the grid.
5. Uncraft cost (levels): if the assembly grid is empty, cost = count of damageable parts in the uncrafting grid. Otherwise cost is 0.
6. Recraft (when a result is put back): the container combines the assembly grid with the uncraft grid and looks up a recipe result. If the input's item class and result item class match (pick/pick, sword/sword, shovel/shovel, hoe/hoe, axe/axe, armour of the same material), the result is shown in the result slot. Recraft cost = input repair cost + total enchant cost + (1 + damaged parts) * enchant count on the output + enchantability difference (input enchantability minus output enchantability), minimum 1. If the result is not a repaired/ damaged item, extra repair cost = input repair + 2 is set on the result.
7. Enchantments: enchants on the input that are still valid for the result (ench.canApply) are moved to the result. Innate enchants on the result keep the higher level of the two.
8. Costs use the player's levels. Taking the uncrafting grid or the result is refused if the cost is above the player's level and the player is not in creative.

Level costs (per enchant weight, used in count functions):
- Enchant rarity 1 (rare) weight 8; rarity 2 weight 4; rarities 3-5 weight 2; rarities 6-10 weight 1 (per level).
- Highest enchant cost and total enchant cost use the same weight table.

What is refused:
- Input is refused unless the recipe exists (output matches a shaped recipe).
- Input is refused for shapeless recipes (not supported).
- Input with a problematic ingredient is not refused; the ingredient is stripped. (Resolved: ingredient removed.)
- Result refused when the recraft cost is above player's levels (creative bypass).
- Uncrafting grid refused when the uncraft cost is above player's levels (creative bypass).
- Assembly slot filled while the uncraft grid is empty: the item slot refuses shift-through.
- Input slot accepts only items with an uncraft recipe; inputs of different class than the result are refused.

Slot classes:
- SlotTFGoblinUncrafting: accepts nothing (the player cannot place items in it). On take: pays the uncraft cost in levels, copies the grid's items into the assembly grid, and returns the number of items to the input.
- SlotTFGoblinCraftResult: on take: pays the recraft cost in levels unless the result is the same as the normal assembly output; clears the uncraft grid and returns the input count to the input slot.
- SlotTFGoblinAssembly: standard assembly slot; updates the container when changed.

GUI draw: two cost numbers drawn at GUI (48, 38) for the uncraft cost and (130, 38) for the recraft cost. Color: red if the player's level is below the cost and not creative, green otherwise. Each uncraft ghost drawn when the grid slot is non-empty.

## 4. Event listener effects (TFEventListener, all branches)

Player-level:
- Pickup: picking up a scepter (any of the three) checks for mastery: if the player holds all three scepter types in the inventory, the achievement "twilightLichScepters" is granted.
- Crafting (onCrafting):
  - Naga plate or naga legs crafted: checks for naga armorer: if the player has naga scale and naga legs in the inventory, grants "twilightNagaArmors".
  - Magic map focus crafted: grants "twilightMagicMapFocus".
  - Blank magic map crafted: grants "twilightMagicMap".
  - Blank maze map crafted: grants "twilightMazeMap".
  - Blank maze/ore map crafted: grants "twilightOreMap".
- Smelting: no effect (empty handler).
- Hurt (entityHurts), for a player hit by a "mob" source (melee from a mob):
  - Fire react enchant: sums modifiers from every armour piece with the react-fire enchant: modifier per piece = (6 + level^2) / 2 (integer). If a random roll 0..24 is below the total, the attacker is set on fire for total/2 seconds.
  - Charm of life check: if the hit would kill the player (see willEntityDie), and the player has Charm of Life II (checked first), or Charm of Life I, the hit is cancelled (damage 0):
    - Charm I: sets health to 8 (4 hearts), grants potion obf l level 0 for 100 ticks.
    - Charm II: sets health to max, grants potion obf l level 3 for 600 ticks, plus potions obf m and obf n level 0 for 600 ticks each (identity unverified; likely resistance and fire resistance).
    - Both show two charm effect entities at the player and play "mob.zombie.unfect" pitch 1.0 volume 1.5.
    - Charm is consumed? No. The charms are not removed on use (not stated in code). Unverified whether charm life is consumed.
- Death damage estimate (willEntityDie): damage is scaled by armour: multiplied by (25 - armour points) / 25 (unless the damage bypasses armour). If the player has resistance potion (obf m), scaled by (25 - (level+1)*5) / 25. Dies if ceil(damage) >= health.

Death (livingDies), only when the game rule keepInventory is off:
- Charm of Keeping III: keeps the whole inventory (main and hotbar) and all armour. The keep record stores the charm.
- Charm of Keeping II (if III absent): keeps all armour and the hotbar (slots 0..8). The keep record stores the charm.
- Charm of Keeping I (if II and III absent): keeps all armour and the currently held slot. The keep record stores the charm.
- Tower key: any tower key in the inventory is kept as well (in addition to the charm rules). This happens regardless of charms.
- Keeping and tower key: the items are removed from the inventory on death and stored in the keep record; the charm item is added to the record too.
- Respawn (onPlayerRespawn): restores the stored items, plays the charm effect (two entities, "mob.zombie.unfect") for the stored charm, then clears the record.
- Logging of dead inventories when more than 1 record is held (log only).

Other events:
- Entity join (entityJoinWorld): handles drops from fiery pick smelts (suppresses the raw drop when the suppress list matches). Body not read in this slice: detail unverified.
- Chunk load, chunk data load and save, world save and load: persist TF data (dimension/structure data). Body not read: unverified.
- Bonemeal on a TF sapling: grows the sapling (calls the sapling grow method) and sets event result to allow. Server only.
- Login, logout, dimension change: handled but bodies not read in this slice (unverified; likely sync the tracked map data).

## 5. Tick handler (TFTickHandler)

Runs per player tick. Scans dropped item entities within 32 blocks of the player (4 blocks if admin-only portals is on and the player is not an admin). For each dropped item of obf item n (likely the Nether star; unverified) standing on a valid spot (material check), in the Overworld or the TF dimension (or any dimension if the allow-other-dimensions config is on):
- Spawns 2 "spell" particles per tick near the item.
- Tries to create a TF portal at the item's block. If it succeeds, the player gets achievement "twilightPortal".
- Admin-only mode: only listed admin names; range 4.

## 6. Treasure (TFTreasure, TFTreasureTable, TFTreasureItem)

Chest roll per treasure type (generate):
- Place an obf chest at the position (block obf ax).
- Common: 4 rolls. Each roll: 1 in 4 from the useless list (if it is not empty), otherwise from the common list.
- Uncommon: 2 rolls, always from the uncommon list.
- Rare: 1 roll. 1 in 4 from the ultrarare list (if not empty), otherwise from the rare list.
- Each roll puts its stack into a random empty slot of the chest. If the chest is missing or full, the roll fails (returns false).
- Seed for the roll RNG = (world seed * cx + cy) XOR cz (precedence as written).

Table weights:
- Each item in a table has a weight (rarity). The default weight is 10. The roll picks an item by weight.
- Stack size: random 1 to the item's max stack size (uniform).
- Enchanted: random enchant at the given level (a random enchant at level N).

Treasure types (id, list by tier; "x n" = stack size or weight count, shown as the second parameter):

Type 1 (hill, first):
- Common: obf o x4, obf T x4, obf K x4, obf aw x1.
- Uncommon: obf U x1, oreMagnet x1, obf M x4, obf l x12, obf at x12.
- Rare: obf p x3, obf g x1, liveroot x3.
- Ultrarare: transformation powder x12, obf n x1, steeleaf x3.

Type 2 (hill, second):
- Common: obf o x4, obf bK x4, obf aI x6, obf aw x1.
- Uncommon: obf bM x2, oreMagnet x1, ironwood ingot x4, obf l x12, obf at x12.
- Rare: naga scale x1, TF uncrafting table x1, transformation powder x12.
- Ultrarare: peacock fan x1, obf bH x6, obf n x1, charm of life I x1.

Type 3 (hill, third):
- Common: obf bq x9, obf bL x4, obf aU x4, torchberries x5.
- Uncommon: obf bT x1, oreMagnet x1, obf M x4, obf l x12, obf at x12, steeleaf x4.
- Rare: naga scale x1, ironwood pick enchanted (enchant r level 1, enchant u level 1), transformation powder x12.
- Ultrarare: moonworm queen x1, TF sapling meta 4 x1, obf n x2, charm of life I x1, charm of keeping I x1.

Type 4 (hedge maze):
- Common: obf A x4, obf ai x4, obf aj x4, obf T x4, obf K x4, obf D x6.
- Uncommon: obf bf x4, obf bh x4, obf bg x4, obf l x12, firefly x4.
- Rare: obf Z x3, obf be x1, obf aA x1, obf k x1, obf j x2.
- Ultrarare: obf Q x1, obf n x1, obf F x1, obf at x1.

Type 5 (labyrinth room):
- Clears useless list.
- Common: obf o x4, mazeWafer x12, obf M x4, ironwood ingot x4, firefly x5, obf aG x1.
- Uncommon: steeleaf x6, steeleaf legs x1, steeleaf plate x1, steeleaf helm x1, steeleaf boots x1, steeleaf pick x1, ironwood plate x1, ironwood sword x1, charm of keeping I x1.
- Rare: maze map focus x1, obf ap x3, obf bs x1 meta 16373 (potion-like variant, unverified).

Type 6 (labyrinth dead end):
- Common: obf D x12, obf m x12, obf l x12, mazeWafer x9, obf aK x12, obf aF x4, obf F x1.
- Uncommon: obf aG x1, obf aK x5, obf o x6, ironwood ingot x8, firefly x5, charm of keeping I x1.
- Rare: steeleaf ingot x8, obf at x1, obf bo x2.

Type 10 (labyrinth vault):
- Clears useless list.
- Common: obf o x9, obf bH x5, mazeWafer x12, ironwood ingot x9, obf bs x1 meta 16369, obf bs x1 meta 16373, obf bs x1 meta 16370.
- Uncommon: obf k enchanted (enchant y level 1, enchant w level 2); obf k enchanted (enchant v level 3, enchant x level 1); steeleaf shovel enchanted (enchant r level 4, enchant t level 2); steeleaf axe enchanted (enchant r level 5); steeleaf ingot x12; steeleaf plate enchanted (enchant d level 3); steeleaf legs enchanted (enchant e level 4); steeleaf boots enchanted (enchant d level 2); steeleaf helm enchanted (enchant i level 3).
- Rare: obf bY x1, obf bV x1, steeleaf pick enchanted (enchant r level 4, enchant s level 1); steeleaf sword enchanted (enchant l level 4, enchant o level 2); steeleaf sword enchanted (enchant n level 5, enchant p level 2); mazebreaker enchanted (enchant r level 4, enchant t level 3, enchant u level 2).

Type 7 (tower room):
- Common: obf bt x6, obf bs x1 meta 0, obf aY x5, obf bu x3, obf bp x1, obf bx x2, obf bv x1, obf bB x2, obf bw x3, obf aK x6.
- Uncommon: random-enchanted obf G (level 10), random-enchanted obf ao (level 7), obf bs meta 16274, 16341, 16307, 16348 x1 each.
- Rare: random-enchanted obf al (level 18), obf bs meta 16306, 16305, 32725, 32764 x1 each, transformation powder x12, charm of life I x1, charm of keeping I x1.
- Ultrarare: random-enchanted obf J (level 20), obf bn x1, obf as x4, obf n x1, moonworm queen x1, peacock fan x1.

Type 8 (tower library):
- Common: obf bt x6, obf bs meta 0 x1, obf aI x6, obf aK x6, obf aX x6, obf bq x6, obf aI x12 (the second aI entry, 12).
- Uncommon: random-enchanted obf af (level 5), obf bE x3, obf aL x5, obf bO x1, obf bs meta 16 x1, meta 16276 x1, meta 16312 x1.
- Rare: random-enchanted obf k (level 5), random-enchanted obf v (level 10), random-enchanted obf r (level 15), obf bs meta 32696 x1, meta 16369 x1, 16373 x1, 16370 x1, transformation powder x12, charm of keeping I x1.
- Ultrarare: random-enchanted obf I (level 10), random-enchanted obf q (level 20), random-enchanted obf k (level 30), obf aq x5, obf bn x2, obf bD x6.

Type 9 (basement):
- Common: obf bs meta 0 x1, obf bm x6, obf bN x2, obf T x6, obf bL x6, obf bK x6, obf bf x6, obf ax x1, firefly/TF item at x12 (obf at), obf F x1, obf aG x1, obf bh x5.
- Uncommon: obf U x8, obf bj x6, obf ar x8, obf bM x8, obf bl x10, obf aV x8.
- Rare: obf bB x12, obf j x12, obf bO x1, charm of keeping I x1.
- Ultrarare: obf at x2, obf bP x2, obf aZ x1, obf aE x1, TF sapling meta 4 x1.

Type 11 (unnamed, listed as 11 in the code):
- Common: obf D x12, obf m meta 1 x12, obf l x12, mazeWafer x9, obf ae meta 14 x1, obf aC x6.
- Uncommon: obf bO x3, obf o x6, ironwood ingot x8, firefly x5, charm of keeping I x1.
- Rare: steeleaf ingot x8, obf n x2.

Type 12 (labyrinth vault variant, clears useless):
- Common: obf o x4, mazeWafer x12, obf M x4, ironwood ingot x4, firefly x5, obf aC x12, obf aT x12.
- Uncommon: steeleaf ingot x6, steeleaf legs x1, steeleaf plate x1, steeleaf helm x1, steeleaf boots x1, steeleaf pick x1, ironwood plate x1, ironwood sword x1, charm of keeping I x1.
- Rare: charm of life I x1, obf bW enchanted (enchant f level 3), obf bW enchanted (enchant o level 2), obf bW enchanted (enchant r level 3).

Type 13 (dark tower or similar, same as type 10 in items):
- Common: obf o x9, obf bH x5, mazeWafer x12, ironwood ingot x9, obf bs meta 16369, 16373, 16370 x1 each.
- Uncommon / rare: same entries as type 10.

Type 9 and type 3 appear as "hill" families; types 13, 10 duplicate. Recommendation: merge duplicates in the port.

Notes on tables:
- "Useless" list (common-only filler, 25% of common rolls): generic items present in types 1 to 9 (bricks, sticks, dirt, etc.). The useless list is cleared for types 5, 10, 12, 13.
- The treasure list item for steeleaf etc. are the TF items from section 1.

Chest counts summary: each chest gets 7 rolls: 4 common, 2 uncommon, 1 rare (the rare roll may come from ultrarare on 1 in 4).

## 7. Achievements (TFAchievementPage)

Each entry: id, shown name, description, grid position (col, row), icon, parent. Some are "special" (the ctor calls `b()` on them; meaning unverified, probably the special frame).

| Key | Shown name | Description | Pos (col,row) | Icon | Parent | Trigger |
|---|---|---|---|---|---|---|
| twilightPortal | Twilight Portal | Build a portal to the Twilight Forust | (-2, 1) | TF portal block | none (root) | hand-lit portal or tick handler portal creation (section 5) |
| twilightArrival | Twilight Arrival | Arrive in the Twilight Forust | (0, 0) | TF log meta 9 | twilightPortal | enter the dimension (not in this slice, unverified) |
| twilightHunter | Twilight Hunter | Hunt some of the local wildlife | (2, 2) | raven's feather | twilightArrival | kill a TF creature (unverified in this slice) |
| twilightMagicMapFocus | With Fire It Writes | Craft the magic map focus with a raven's feather, glowstone dust, and torchberries | (2, 0) | magic map focus | twilightHunter | craft magic map focus (onCrafting) |
| twilightNaga | Naga Hunter | Slay the naga | (2, 4) | naga scale | twilightHunter | kill the naga boss (unverified) |
| twilightNagaArmors | Naga Armorer | Craft naga scale chest and leg armor | (3, 5) | naga scale tunic | twilightNaga | craft naga chest or legs with both naga scale and naga legs present (onCrafting) |
| twilightLich | Lich Hunter | Slay the lich | (4, 3) | scepter of twilight | twilightHunter | kill the lich boss (unverified) |
| twilightLichScepters | Scepter Mastery | Acquire all three scepters of power | (6, 4) | zombie scepter | twilightLich | pick up a scepter with the other two already held (pickupItem) |
| twilightHill1 | The Boots Are Mine! | Defeat a redcap goblin in a small hollow hill | (-2, -1) | obf K (block, unverified) | twilightArrival | kill a redcap in a small hill (unverified) |
| twilightHill2 | Medium Hill [NYI] | Defeat a (no unique monster) in a medium hollow hill | (-3, -2) | obf J (block, unverified) | twilightArrival | not implemented (NYI) |
| twilightHill3 | I See Right Through You | Defeat a twilight wraith in a large hollow hill | (-1, -3) | obf az (block, unverified) | twilightArrival | kill a wraith in a large hill (unverified) |
| twilightHedge | Bug Stomper | Defeat a spider in a hedge maze | (2, -3) | TF hedge block | twilightArrival | kill a spider in a hedge maze (unverified) |
| twilightMagicMap | I Can See For Miles | Craft the magic map | (3, -1) | magic map | twilightMagicMapFocus | craft blank magic map (onCrafting) and use it (empty map use) |
| twilightMazeMap | And Now, to Find the Exit | Craft the maze map after obtaining the focus from a goblin | (-4, -1) | maze map | twilightHill1 | craft blank maze map (onCrafting, use grants too) |
| twilightOreMap | How Can That Be Worth It? | Craft the maze/ore map | (-6, -3) | maze/ore map | twilightMazeMap | craft blank ore map (onCrafting, use grants too) |

Notes:
- Achievement "twilightMazeMap" is also granted when the maze map is used from a blank (empty map use), as above.
- The description of twilightMagicMapFocus names glowstone dust, which is an obf vanilla item (unverified mapping); recipe 12 uses obf aT for that slot.
- The "NYI" achievement (twilightHill2) is registered but has no trigger in this slice.

## 8. Oddities and bugs (with port recommendation)

1. Steeleaf armour uses the ironwood armour material; the steeleaf material is unused. Recommendation: pick one (use the defined steeleaf numbers if the intent was steeleaf stats) and record the decision. Default for this port: keep the shipped numbers (ironwood-based armour, enchant 15) and document.
2. Uncrafting grid slots use x = 300000 offsets. Recommendation: place the grid at visible coordinates with a real 3x3 slot grid (the ghost draw is only a visual).
3. Ore meter counts the centre chunk 49 times. Recommendation: count each chunk once.
4. Duplicate registrations: the magic map blank recipe is registered twice; treasure types 10 and 13 are identical; types 3 and 9 overlap. Recommendation: dedupe.
5. ItemTFMazeMap and magic map update bodies were not read in this slice: unverified detail (colour sampling). Port must read them (not in this slice).
6. Several obf vanilla item, block, potion and enchant ids are unresolved. Every entry with "obf" is unverified. Recommendation: map them in the port's registry before implementing.
7. Peacock fan right-click on ground is a launch when not sneaking and already under the potion: check the potion identity before porting.
8. Charm of life consumption on use is not explicit in the code; recommend: charms are kept (no consumption) unless the classic behaviour says otherwise (unverified).
9. Meef stroganoff stack-size argument unverified.
10. Life drain wand: the kill branch consumes the use without a charge; the port should keep the same sequence.

## Unverified list (summary)

- All vanilla obf ids (items, blocks, potions, enchants, classes) used in recipes, treasure, achievements, and the transformation pairs.
- Use durations for the ore magnet, crumble horn, peacock fan, life drain and scepters (constants not read).
- Entity list bodies: LoyalZombie, TwilightWandBolt, MoonwormShot, CharmEffect, LoyalZombie (not in slice).
- updateMapData bodies for magic and maze maps.
- Chunk, world, login, logout and join handlers in TFEventListener (bodies not read).
- Trophy placement validation details beyond what is shown.
