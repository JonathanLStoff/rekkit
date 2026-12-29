# Oxidized Shards: technical specification

Class names are 1.26's (`assets/decompiled/soulshards`, package `com.shadwdrgn.soulshards`; Minecraft's own names in it are obfuscated 1.4.7 ones). Registry ids below are `oxidized_shards:<name>`.

## 1. Overview & Version Target

| Version | Pack | Minecraft | Archive | Decompiled |
|---|---|---|---|---|
| 1.26 | Direwolf20 | 1.4.7 (its `mcmod.info` says 1.4.6) | `assets/direwolf20/mods/soulshards.zip` | `assets/decompiled/soulshards` |

- **Authors** (`mcmod.info`): ShadwDrgn.
- **Licence**: the archive has no licence file (Q1).
- **What it is**: killing mobs fills a soul shard with that mob's souls; a full enough shard put in a soul cage makes a spawner whose speed, count and rules depend on the shard's tier. The soul forge makes the shards and the corrupted materials.
- One version only, so there is nothing to merge.

## 2. Systems

### 2.1 Soul collection
`HandlerForgeEvents#livingDeath`, `CommonProxy#livingDeath`, `CommonProxy#processShard`. When a player kills a mob of a listed type (2.2), directly or with a projectile, one shard gains 1 soul plus the Soul Stealer level (2.7).
- Inventory slots 0 to 9 are searched in order (the hotbar and the first slot above it); the first match is used and the search stops. A match is a blank shard, a soul shard with no type yet, or a soul shard of the same type and the same special flag.
- A blank shard loses one from its stack and a soul shard of that type with those souls is thrown in the world at the player. A soul shard gains the souls in place, up to 1024.
- The special flag is a wither skeleton or a zombie villager: they have their own shards, apart from skeleton and zombie.
- Mobs a soul cage spawned give nothing (2.6).

### 2.2 Shard types and home dimension
`ItemShard` static initialiser (`homeDims`), `ItemShard#canSpawnhere`. The list is both the mobs that give souls and where their cage may work below tier 4: Nether, the End, or anywhere else.
- Nether: blaze, ghast, zombified piglin, magma cube; also the wither skeleton (a skeleton's special flag).
- End: enderman.
- Elsewhere: cave spider, silverfish, skeleton, spider, slime, zombie, creeper, witch, sheep, cow, mooshroom, chicken, bat, ocelot, wolf, pig.
- Also `entBrainyZombie` (elsewhere) and `entFirebat` (Nether), Thaumcraft's mobs by entity name.
- The names are read from obfuscated classes and confirmed in "Souls by mob".

### 2.3 Shard tiers
`ItemShard#a(ur, qx, List, boolean)` (tooltip), `ItemShard#a` (creative list). Souls are 1024 minus the damage value. Tier is `floor(log2(souls)) - 5`, at least 0:

| Tier | Souls |
|---|---|
| 0 | 0 to 63 |
| 1 | 64 |
| 2 | 128 |
| 3 | 256 |
| 4 | 512 |
| 5 | 1024 |

The stack keeps `mobtype`, `mobname` and `specialmob`. The tooltip shows the mob, `Tier: n` and `Killed: n`. The creative tab lists six untyped soul shards: a full one (damage 0), then one at the start of each tier 1 to 5 (damage 960, 896, 768, 512, 0).

### 2.4 Absorbing a spawner
`ItemShard#a(ur, qx, yc, int...)`, second branch. Using a typed shard on a vanilla monster spawner of the same mob removes the spawner (with its break effect) and adds 200 souls (setting `between_Tiers`), up to 1024.

### 2.5 Filling a soul cage
`ItemShard#a(ur, qx, yc, int...)`, first branch. Using a typed shard of tier 1 or more on a cage uses up the shard and sets the cage's mob, special flag and tier; it spawns at once. Below tier 4 it is refused outside the mob's home dimension (2.2). A cage that is already filled takes the new shard and loses the old one.

### 2.6 Soul cage spawning
`TESoulCage#g`, `#setTier`, `#getCanSpawnHere`; `BlockCage`.

| Tier | Mobs per wave | Seconds between waves | Needs a player near | Dimension | Light | Redstone stops it |
|---|---|---|---|---|---|---|
| 1 | 2 | 20 | yes | home only | mob's own rules | no |
| 2 | 4 | 10 | yes | home only | mob's own rules | no |
| 3 | 4 | 5 | no | home only | mob's own rules | no |
| 4 | 6 | 5 | no | any | mob's own rules | no |
| 5 | 6 | 2 | no | any | ignored: only needs room and no liquid | yes |

- A wave stops when twice the wave's count or more of the same mob is within 8 blocks sideways and 4 up and down of the cage.
- Each mob appears up to 4 blocks away sideways and from 1 below to 1 above. From tier 3 its mobs never despawn.
- Every mob gets the mark `mobcage`: killing it gives no souls (2.1).
- Blaze, skeleton and zombie are spawned as the mod's own entities (3.4).
- Smoke and flame around it while filled, and the small spinning mob inside, as a vanilla spawner.
- Breaking a filled cage drops the shard with exactly its tier's souls (the surplus is lost), and the cage itself.

### 2.7 Soul Stealer
`EnchantmentSoulStealer`; registered as `SoulShards.eSoulStealer`, id 85, weight 10. Levels 1 to 5, weapon type, only on the Vile Sword, at the enchanting table too. Cost at level L: from `(L-1)*11` to `10L+21`. Each level is one more soul a kill.

### 2.8 Soul forge smelting
`TESoulForge#g` and its static tables. A furnace of three slots (input, fuel, output) that burns only corrupted essence, 1600 ticks each. Recipes and times are in section 7. It works by item alone, whatever the input's damage value. Lost fuel resets the progress to 0.

### 2.9 Settings
`SoulShards#preinit`. One setting that is not a block or item id: `between_Tiers`, 200 (2.4).

## 3. Machines / devices

### 3.1 Soul cage
`BlockCage`, `TESoulCage`. The spawner of 2.5 and 2.6. Extends the vanilla spawner block. Hardness 5.

### 3.2 Soul forge
`BlockSoulForge`, `TESoulForge`, `ContainerSoulForge`, `GUISoulForge`. The furnace of 2.8; turns to the player, has a lit look. Hardness 5. The only GUI of the mod.

### 3.3 Soul crystal
`BlockSoulTower`, `TESoulTower`, `BRSoulTower`, `TESRSoulTower`, `ModelSoulTower`. Decoration, with one effect: a soul forge draws enchanting glyphs from crystals two blocks away (`BlockSoulForge:107-137`, section "Soul forge glyphs"). A crystal drawn by code (`crystal.png`), in a box 0.2 to 0.8 wide and from 0.2 to 2 high, light level 15, hardness 5. It has no recipe (creative only) and its block entity does nothing: besides the forge's glyphs, only the unregistered infuser refers to it (section 6.1).

### 3.4 Spawned mobs
`EntitySpawnedBlaze`, `EntitySpawnedSkeleton`, `EntitySpawnedZombie`: the vanilla mob with one change each, for the cage.
- Blaze: drops 0 to 1 blaze rods (more with Looting) without needing a player's hit.
- Skeleton: with the special flag a wither skeleton with a stone sword, otherwise a normal one with its bow, in any dimension.
- Zombie: with the special flag a zombie villager.

## 4. Tools, armor, items

### 4.1 Materials
- **Vile dust** (`ItemVileDust`): soul sand smelted.
- **Corrupted essence** (`ItemCorruptedEssence`): vile dust and glowstone dust; the soul forge's only fuel.
- **Corrupted fragment** (`ItemCorruptedFragment`) and **corrupted ingot** (`ItemCorruptedIngot`): from the soul forge; 9 fragments make an ingot.

### 4.2 Shards
- **Blank soul shard** (`ItemBlankShard`): named "Soul Shard" too; becomes a soul shard at the first kill.
- **Soul shard** (`ItemShard`): holds 0 to 1024 souls of one mob (2.1 to 2.5). Stack size 1, not repairable.

### 4.3 Vile sword
`ItemCorruptedSword`, called `corruptedSword` in the code. Iron tool material. The only item that takes Soul Stealer.

## 5. World generation & resources

None.

## 6. Complete registry

3 blocks, 7 items, 5 entity types for the original's 3, 3 block entities, 1 enchantment, 1 GUI. All in `SoulShards#init`, but the enchantment, which is a static field of `SoulShards`. Numeric ids are the config's defaults; the game adds 256 to an item's. All have damage value 0; the soul shard's is its souls.

| Id | Name | Kind | Original id | Original name | Sprite |
|---|---|---|---|---|---|
| `soul_cage` | Soul Cage | block | 1475 | `soulcage` | `soulshards-b.png` |
| `soul_forge` | Soul Forge | block | 1476 | `soulforge` | `soulshards-b.png` |
| `soul_crystal` | Soul Crystal | block | 1478 | `soultower` | `crystal.png` |
| `vile_dust` | Vile Dust | item | 8077 | `vileDust` | `soulshards-i.png#1` |
| `corrupted_essence` | Corrupted Essence | item | 8078 | `corruptedEssence` | `soulshards-i.png#3` |
| `blank_soul_shard` | Soul Shard | item | 8076 | `blankSoulShard` | `soulshards-i.png#0` |
| `soul_shard` | Soul Shard | item | 8075 | `soulShard` | `soulshards-i.png#0` |
| `corrupted_fragment` | Corrupted Fragment | item | 8079 | `corruptedFragment` | `soulshards-i.png#18` |
| `corrupted_ingot` | Corrupted Ingot | item | 8080 | `corruptedIngot` | `soulshards-i.png#34` |
| `vile_sword` | Vile Sword | item | 8081 | `corruptedSword` | `soulshards-i.png#50` |
| `spawned_blaze` | Blaze | entity | 1 | `SpawnedBlaze` | vanilla's |
| `spawned_skeleton` | Skeleton | entity | 2 | `SpawnedSkeleton` | vanilla's |
| `spawned_wither_skeleton` | Wither Skeleton | entity | 2, special | `SpawnedSkeleton` | vanilla's |
| `spawned_zombie` | Zombie | entity | 3 | `SpawnedZombie` | vanilla's |
| `spawned_zombie_villager` | Zombie Villager | entity | 3, special | `SpawnedZombie` | vanilla's |
| `soul_stealer` | Soul Stealer | enchantment | 85 | `soulstealer` | |

Block entities: `cage` (`TESoulCage`), `soulforge` (`TESoulForge`), `soultower` (`TESoulTower`). The entities have no name in the language registry; the names above are vanilla's.

### 6.1 Unregistered in the original: not ported

Unfinished work in the archive that no player could ever get. `SoulShards#init` is the only place that creates or registers anything; `CommonProxy`, `ClientProxy`, `HandlerForgeEvents` and the static initialisers of `SoulShards`, `ItemShard` and `TESoulForge` register no block or item.

| What | Classes | Evidence |
|---|---|---|
| Diffuser | `BlockDiffuser`, `TEDiffuser`, `ContainerDiffuser`, `GUIDiffuser` | `preinit` reads the id (1479); `blockDiffuser` is never assigned and `TEDiffuser` has no `registerTileEntity`. `HandlerGUI` opens its GUI only for a `TEDiffuser`, which only `BlockDiffuser` makes. |
| Infuser | `BlockInfuser`, `TEInfuser`, `ContainerInfuser`, `GUIInfuser` | the same, id 1480 |
| Corrupted pickaxe | `ItemCorruptedPickaxe` | id 8083 read, `itemCorruptedPickaxe` never assigned; `TEInfuser` only refers to the empty field |
| Shadow element | `ItemShadowElement` | id 8086 read, `itemShadowElement` never assigned |
| Shadow pickaxe | `ItemShadowPickaxe` | id 8089 read, `itemShadowPickaxe` never assigned; `TEInfuser` only refers to the empty field |
| Corrupted shovel, axe, hoe; shadow sword, shovel, axe, hoe | no class | ids 8082, 8084, 8085, 8087, 8088, 8090, 8091 read, fields never assigned |

Also not features: `NEISoulShardsConfig` and `SoulForgeRecipeHandler` (the Not Enough Items page of the soul forge), and `BlockSoulForge.burnRecipes` (coal and stone; the forge works from `TESoulForge`'s tables).

## 7. Recipes

13: 6 in `SoulShards#init`, 7 in the static initialiser of `TESoulForge`.

| Result | Kind | Ingredients |
|---|---|---|
| `vile_dust` | furnace, no experience | soul sand |
| `corrupted_essence` | shapeless | `vile_dust`, glowstone dust |
| `soul_forge` | shaped `RRR` `OEO` `OOO` | R stone, O obsidian, E `corrupted_essence` |
| `corrupted_ingot` | shaped 3x3 | 9 `corrupted_fragment` |
| `vile_sword` | shaped `I` `I` `S` | I `corrupted_ingot`, S stick |
| `soul_cage` | shaped `XXX` `X X` `XXX` | 8 iron bars |

Machine recipe type `oxidized_shards:soul_forge`, one input:

| Input | Output | Ticks |
|---|---|---|
| diamond | 3 `blank_soul_shard` | 12800 (8 essence) |
| iron ore | 3 `corrupted_fragment` | 200 |
| gold ore | 1 `corrupted_ingot` | 200 |
| iron ingot | 3 `corrupted_fragment` | 200 |
| gold ingot | 1 `corrupted_ingot` | 200 |
| stone bricks, any kind | 1 nether bricks (block) | 200 |
| cobblestone | 1 netherrack | 200 |

`soul_crystal` and `soul_shard` have no recipe. Everything not `oxidized_shards:` is `minecraft:`; nothing is shared with another ported mod.

## 8. Hazards

- **Mob build-up**: tiers 3 to 5 spawn with no player near, and mobs that never despawn; only the count limit of 2.6 holds them.
- **Hostile mobs in any light**: tier 5 ignores light, so creepers and others appear in lit bases.
- **Spawners are destroyed** by absorbing them (2.4).
- No explosions, meltdowns or radiation.
- Original log spam (`Processing Shard` at each kill, `TESoulTower` printing its charge) is not ported.

## 9. Hooks needed

`mod_api::Hooks` (Horizon 26.4.1), in `mods/<mod>/hooks`. No native mixins. Names are from `make hook-find`, confirmed by the parts.

| mod_api | Feature |
|---|---|
| `living_death` | 2.1: `source.causing` is the player, projectiles included |
| `use_on` (item part) | 2.4, 2.5: the shard on a spawner and on a cage |
| `tooltip` (item part) | 2.3 |
| `is_combine_repairable`, `can_grindstone_repair` (item part) | 4.2: two shards combine in an anvil only |
| `block_entity_ticks`, `block_entity_tick` (block entity part) | 2.6, 2.8 |
| `neighbor_changed` (block part) | 2.6: the redstone signal |
| `block_entity_client_tick` (block entity part) | 2.6: smoke and flame |
| `block_animate_tick` | the soul forge's glyphs |
| `pre_remove_side_effects` (block entity part) | 2.6: a filled cage drops its shard |
| `menu_quick_move`, `screen_draw_v2` (block entity part) | 3.2: the GUI |
| `register_special_model_renderer` | 3.3: the crystal as an item |
| `finalize_spawn` | 3.4: no baby zombies |
| `register_configs`, `config_loading`, `config_reloading` | 2.9 |
| `block_entity_on_load` (block entity part) | 2.6: a cage read from disk forgets its old wait; the whole delay runs anew |
| `block_changed`, `chunk_unload`, `level_unload` | 2.6: a cage that is gone or unloaded is forgotten |
| `tags_updated` | 2.8: the forge forgets the recipes it has looked up |
| `block_entity_submit` (block entity part) | the mob in the cage; the soul crystal |
| content `entity_type` with a vanilla `template`, `EntityPart` | 3.4 |

Host calls: `level_spawn_mob`, `living_enchantment_level`, `level_has_neighbor_signal`, `level_entities_in`, `level_has_collisions`, `mob_set_persistence_required`, `living_set_equipment`, `level_level_event`, `block_entity_data_slots`, `block_entity_set_data_slot`.

- Data, not hooks: the enchantment (`content/data/oxidized_shards/enchantment/`), the crafting and furnace recipes, the creative tab with the shard's stacks, the spawned mobs' loot tables.
- The mark of 2.6 is an `AttachmentType` ("Cage mark"). No host call asks a mob's own spawn rules: the port has its own table ("Soul cage spawn rules").

## 10. Uses from rekkit_core

`inventory` (the soul forge's three slots) and `hooks`/`util` (`TickTimer`, `XorShift64`). No energy, fluids, grids, side config, multiblocks or frequencies. Nothing new is needed in the core.

## 11. Open questions

- **Q1**: no licence in the archive; a person decides on the original's art.
- **Q2**, settled: the mob names of 2.2 are right ("Souls by mob").
- **Q3**, decided: filling a filled cage loses the first shard, as in the original ("Shard on a cage").
- **Q4**: mobs newer than 1.4.7 give no souls by the original's list. Proposed: keep the list, as a tag another mod or pack can add to.
- **Q5**: iron and gold ore meant the only ones of 1.4.7. Decided: the deepslate ores too, by the vanilla ore tags.

<!-- parts:begin (make spec-merge writes this; edit the part files) -->
## Part details

### block_entities

### Soul cage block entity
- **Entity cap (the port's own, `planning/classic-bug-policy.md` 17):** a cage of tier 3 or more needs no player and its mobs never despawn, and those that walk out of the crowd box are no longer counted, so a cage left alone would fill the world until the game stops. A wave is lost (its tick not counted, as for a full crowd) while 200 or more living cage-made mobs are within 128 blocks of the cage, at any height. Counted only when a wave is due. Slimes and magma cubes that split off are not marked and not counted (accepted: something must kill the large ones first).
- **A lost wave costs a tick more.** `TESoulCage#g` returns before `count++` when no player is near (tiers 1 and 2) and when the crowd is full, so the next wave comes `delay + 1` ticks later. So it does when the kind does not exist. All three are asked before the signal: a tier 5 cage under a signal with a full crowd loses the tick too. Otherwise a wave stopped by the signal or by a bad place counts its tick.
- The mob whose room is tested is the mob that spawns: a slime or magma cube keeps the size it was tested with.
`TESoulCage`. Corrections and additions to 2.6, whose table is right. Every tick on the server:
- **Timer**: a wave each `delay` ticks (400, 200, 100, 100, 40 for tiers 1 to 5). Filling sets the counter to `delay`: the first wave is at once. A wave ends the wait whether or not any mob appeared.
- **Player**: tiers 1 and 2 need a player within 16 blocks of the cage's centre (the vanilla spawner's check). Without one the wave is lost, not kept back.
- **Per mob, in this order** (`mobCount` times): the crowd check, a position, the rules, the spawn. The crowd check is made again before each mob: a wave stops the moment the count reaches twice `mobCount`, so there are never more than that (4, 8, 8, 12, 12).
- **Crowd**: the cage's block box grown by 8 sideways and 4 up and down. It counts by class: only cage-made blazes, skeletons and zombies for those three, wild ones too for the rest, and a subclass counts for its parent: cave spiders for a spider cage, magma cubes for slime, mooshrooms for cow (not the other way round).
- **Position**: x and z are the block's **corner** plus `(random - random) * 4`; y is the cage's plus -1, 0 or 1; random yaw. One try per mob: a bad place loses that mob.
- **Rules**: "Soul cage spawn rules". Tier 5 with a redstone signal spawns nothing; the signal has no effect on tiers 1 to 4.
- **Spawn**: first setup (equipment) as for any spawner's mob, the mark, joins the world, level event 2004 at the cage, the puff at the mob. From tier 3 it never despawns.
- It ignores the dimension (only filling checks it), the `doMobSpawning` rule and the difficulty.
- **Saves** mob, special flag, `mobCount`, `delay`, tier and signal. The counter is written but never read back (`tier` is read from it, then overwritten): after a reload the full delay runs again.
- The signal is read on a neighbour's change (`BlockCage#a`) and when a shard fills the cage (`ItemShard#a`, line 65): "Soul cage signal".
- No inventory, no GUI, no sides, no energy.

### Soul cage spawn rules
What the original asks. `TESoulCage#g`: tiers 1 to 4 `mob.getCanSpawnHere()`, the mob's own rules; tier 5 the same **or** `TESoulCage#getCanSpawnHere`, which is only: no entity in the way in the mob's box, no block collision, no liquid. There is no class check in it.

**Horizon cannot be asked.** No host method runs `SpawnPlacements.checkSpawnRules`, `Mob.checkSpawnRules` or `Mob.checkSpawnObstruction` for a kind and place a mod chooses. `mob_spawn_placement_check` and `mob_spawn_position_check` only listen when the game itself asks (natural spawning, vanilla spawners), and `level_spawn_mob` says that no spawn rules apply. The mob it returns has already joined.

**Replacement**: the original's rules as our own table, in pure Rust, over reads Horizon has. Being 1.4.7's (monsters by light 0 to 7, not today's block light 0) it is closer to the original than asking the game would be. Those classes are vanilla's and not in our archives: the numbers are from knowledge of 1.4.7.

"Room" is the mob's box, feet at the position: no block collision, no liquid, no mob, player, boat, minecart, lit TNT or falling block in it. "Dark" is: sky light not above `nextInt(32)`, and light not above `nextInt(8)`, at the feet. "Light" is the larger of block light and the sky's light less the darkening of the hour and weather; "dark" alone takes a fixed 10 for a thunderstorm instead (`EntityMob#isValidLightLevel`). "Full light" is the same without any darkening (`World#getFullBlockLightValue`): animals spawn on open grass at night too. **The End has no sky light here:** 1.4.7's had none, today's has it at full strength, which would stop every enderman cage of tier 1 to 4 in the open. There the sky's light, darkened or full, reads 0.

| Mob | Rule |
|---|---|
| zombie, zombie villager, skeleton, wither skeleton, spider, cave spider, creeper, witch, enderman | room, dark |
| blaze | room, light 12 or less (11 in the Nether) |
| silverfish | room, light 12 or less or stone below, no player within 5 blocks |
| zombified piglin, magma cube | room, not peaceful; always a grown piglin without a chicken |
| ghast | room, not peaceful, 1 in 20 |
| slime | room, and either: swamp, y 51 to 69, 1 in 2, by the moon's fullness, light not above `nextInt(8)`; or: slime chunk, y below 40, 1 in 10. On peaceful only size 1. On a superflat world only 1 try in 4, before all this |
| bat | room, y below 63, 1 in 2, light not above `nextInt(4)`; from 20 October to 3 November no 1 in 2, and light not above `nextInt(7)` (the original by the computer's local date, the port by the UTC date: a mod gets no time zone; a few hours at each end) |
| sheep, cow, mooshroom, chicken, pig, wolf | room, grass block below, full light above 8 |
| ocelot | room, 2 in 3, y 63 or higher, grass block or leaves below |
| any other | room; dark if `entity_type_is_enemy`; grass and full light above 8 if `entity_type_is_animal` |

Reads: `entity_type_dimensions` (box; a slime or magma cube 1, 2 or 4 times 0.52, at random), `level_has_collisions`, `level_fluid_state` over the box's cells, `level_entities_in`, `level_brightness` for both layers, `level_get_sky_darken`, `level_difficulty`, `level_biome_at`, `chunk_is_slime_chunk`, `level_block_state`, `level_online_players`. The moon's fullness from the day time.

### Soul cage on Horizon
- `block_entity_ticks` and `block_entity_tick` for the timer; spawning only through the functions of "Cage mob functions" (`kind_for`, `counts_as`, `spawn`), after "Soul cage spawn rules" said yes. The three subclass pairs of the crowd are added by the cage.
- `level_level_event` 2004 at the cage; `entity_broadcast_event` 20 on the mob is the puff.
- `neighbor_changed` and `fill` read `level_has_neighbor_signal` and keep it in the block entity.
- The client needs the mob and tier (and the special flag, see *Soul cage look*): `block_entity_update_tag`, and `block_entity_sync` when filled.

### Soul cage look
- **The special flag is drawn (the user, 2026-12-29):** the cage shows the mob it spawns, a wither skeleton or a zombie villager. `TESoulCage#setMobType` (34-38) gave the spawner's renderer the plain name only, so the original showed a skeleton and a zombie.
`TESoulCage#g` on the client, and the vanilla spawner's renderer (vanilla, not in our archives). Only when filled, whether or not a player is near or a signal stops it:
- One smoke and one flame each tick at the same random point in the block, no speed: `block_entity_client_ticks`, `add_particle`.
- The mob spins inside: angle +4.5454545 a tick, drawn times 10 (45.45 degrees a tick, about 8 ticks a turn), between ticks interpolated. In order: to the block's bottom centre, up 0.4, turn about y, tilt -30 about x, down 0.4, scale 0.4375.
- Port: `block_entity_submit`, with `bake_layer("minecraft:zombie#main")` once per kind (it knows vanilla's layers), `keep_model`, and `kept_model` with the mob's vanilla texture, in the model's own frame (as `model_part` describes). A kind without a layer draws nothing.

### Soul forge block entity
- **The front stays lit** when the fuel ends in the tick that finishes a smelt: `TESoulForge#g` (123-124) does not redraw the block then, and the next tick lights new fuel if there is any and something to cook. Without them it goes dark a tick later. (Deliberate: with no input left the original forgot that redraw too, and its front looked lit until something else updated the block.)
`TESoulForge#g`, `#canCook`, `#burnFuel`, `#doBurnRecipe`. The recipes and times of section 7 are right. Two counters: fuel left (`burnTime`, of `currentItemBurnTime` 1600) and progress (`cookTime`, of the input's time).
- **Lighting**: at fuel 0, with a recipe whose output fits, it takes one `corrupted_essence`: fuel 1600. The tick that lights it cooks nothing; each tick after takes 1 fuel and adds 1 progress. A long smelt takes its next essence without a lost tick: a diamond is 8 essence exactly, 12801 ticks from cold.
- **Done**: at full progress, in the same tick: one input less, the output added, progress 0. When the fuel ends in that very tick, the next one relights: 8 iron ore an essence, 1601 ticks.
- Only the item counts, not its damage. The output must be the same item and fit in 64.
- **Input runs out**: progress to 0, the fuel burns on to waste. No new fuel is lit without an input.
- **Output full or another item in it**: progress to 0 at once (not held), the fuel burns on to waste, none is lit.
- **Fuel runs out**: progress to 0; the input stays, the essence already burnt is lost.
- **Fault**: another input put in by a swap keeps the progress; if that is past the new input's time (a diamond half done, then iron), it never finishes and burns fuel until the input is taken out. Port: progress above the input's time goes to 0. Nothing else changes.
- Saves the three slots, `burnTime`, `cookTime`, `currentItemBurnTime`, `itemCookTime`. The block shows lit while fuel is left.

### Soul forge sides
`TESoulForge` is a plain `IInventory` with no sided access: no face differs, whichever way it faces.

| Face | Takes | Gives | Energy, fluids |
|---|---|---|---|
| front, back, left, right, top, bottom | any item into any slot, in slot order: input, fuel, output | any slot, in the same order | none |

A pipe therefore fills the input first (essence too, if the input is empty), and one that takes out takes the input first. Limit 64 a slot.

### Soul forge GUI
- Shift-click takes what the forge itself uses (the user, 2026-12-29): any input of its recipes to the input slot, corrupted essence to the fuel slot. It also still asks the game's own furnace list, as the original did (`ContainerSoulForge#b`, 43). Today's list is longer than 1.4.7's, so for example stone goes to the input slot too, where the forge does nothing with it.
`ContainerSoulForge`, `GUISoulForge`. 176 x 166 on vanilla's `gui/furnace.png`. "Soul Forge" at (60, 6), "Inventory" at (8, 72), both 0x404040, no shadow. Slots: input (56, 17), fuel (56, 53), output (116, 35); the player's at (8, 84) and (8, 142).

| Gauge | At | From | Size | Shows | Grows |
|---|---|---|---|---|---|
| flame | (56, 36) | (176, 0) | 14 x 14 | a store: fuel left of the last essence's 1600 | up; height `fuel * 12 / 1600 + 2`, its bottom edge fixed at y 50 |
| arrow | (79, 34) | (176, 14) | 24 x 16 | a progress: `cookTime` of the input's time | right; width `progress * 24 / time + 1`; only while fuel is left |

- All three slots take any item by hand, also the output.
- **Shift-click** (`ContainerSoulForge#b`): out of the forge to the player's inventory, from the output into the hotbar first. Into it: what the forge or a vanilla **furnace** smelts goes to the input, corrupted essence and vanilla **fuel** to the fuel slot, all else swaps between hotbar and the rest. The original left out diamonds, ingots, stone bricks and essence. Coal goes to the fuel slot, where it does nothing.
- Usable within 8 blocks of the centre.
- Port: a mod menu and `screen_draw_v2` with vanilla's furnace sprites; data slots for the four counters; `menu_quick_move`. Vanilla's `minecraft:furnace` menu would refuse items in the output slot.

### Soul crystal block entity
`TESoulTower`. Does nothing: on the client it counts ticks and would print its `charge` when that changes, which nothing ever does. Saves nothing, has no inventory, GUI or sides. The print is not ported.

### Soul crystal look
`TESRSoulTower#drawCrystal`, `ModelSoulTower`. The same cube drawn three times (a = 0, 1, 2), with `crystal.png` (64 x 32), alpha blending, brightness 220. `t` is the player's age in ticks; the random numbers come from a generator seeded each frame with `x * y + z` of the block, so they are constant for a crystal.
- Model: a 16-pixel cube from (-16, -16, 0), pivot (0, 32, 0), not mirrored (the Java sets the flag after adding the box), turned 0.7071 rad about x and about z.
- Each layer: moved to (0.5, bob, 0.5) of the block, bob = `sin(t / 14) * 0.066`; turned about y by `(nextInt(5) + 45) * a + partial tick + t % 360` degrees (1 a tick); scaled `0.35 + r * 0.05`, `0.9 + r * 0.1`, `0.35 + r * 0.05`, each r a new `nextFloat`.
- Colour: red and blue `0.9 + p`, green `0.2 + p`, p = `sin(t / (10 + a)) * 0.1`: pink, each layer pulsing at its own pace.
- Port: `block_entity_submit`, `register_layer_definitions` or a `ModelPart` with `keep_model`. The random numbers are Java's `Random`: a small port of it gives each crystal its own look.

### blocks

### Block properties
`SoulShards#init` (106 to 108), the constructors. The same for all three: hardness 5, explosion resistance 5 (never set: 1.4.7 derives it from the hardness), stone material, so any pickaxe is needed to get the block and by hand it is lost; step sound "stone" at pitch 1.5, today's metal (`"sounds": "minecraft:iron_block"`). Pistons do not move them (block entities).

| | Soul cage | Soul forge | Soul crystal |
|---|---|---|---|
| Class | `BlockCage`, a vanilla spawner | `BlockSoulForge` | `BlockSoulTower` |
| Shape, collision | full | full | [0.2, 0.2, 0.2, 0.8, 2, 0.8], both |
| Hides its neighbours' faces, stops light | no | yes | no |
| Drawn | holes in the texture (cutout) | solid | by code only |
| Light | 0 | 0, also when lit | 15 |
| Facing | none | to the player, 4 ways | none |
| Port template | `minecraft:stone`, `occludes: false` | `minecraft:white_glazed_terracotta`, state `lit` | `minecraft:stone`, `shapes`, `occludes: false`, `render_shape: ENTITYBLOCK_ANIMATED` |

Not `minecraft:glass` for the cage: glass hides the faces between two of its kind, the original draws them.

### Block faces
`soulshards-b.png`, 256 x 256, 16-pixel cells.

| Block | Face | Sprite |
|---|---|---|
| soul cage | all, filled or not | `soulshards-b.png#0` (124 of its 256 pixels are clear) |
| soul forge | bottom | `soulshards-b.png#16` |
| soul forge | sides and back | `soulshards-b.png#17` |
| soul forge | front, no fuel left | `soulshards-b.png#18` |
| soul forge | front, fuel left | `soulshards-b.png#19` |
| soul forge | top | `soulshards-b.png#20` |
| soul crystal | the turned cube | `crystal.png` (64 x 32, the whole file is the cube) |

- Forge in the world: `BlockSoulForge#d`; the front is the face the block's data names. As an item (`#a(int)`): top 20, the front 18 on the **west** face, 17 elsewhere, always unlit.
- In 1.4.7's inventory view the west face is the left one and a vanilla furnace's front the right one (worked out from vanilla's transform, which is not in our archives). Port: the block model with a `display.gui` rotation of [30, 135, 0] instead of [30, 225, 0] shows the north front on the left.
- 32 to 36 of the sheet belong to the blocks of 6.1: not used.
- The crystal's constructor passes texture 0 and it has no texture file of its own, so its breaking particles are cell 0 of vanilla's terrain, the grey grass top. Port: the model's `particle` is `minecraft:block/grass_block_top`. It looks like a leftover, but it is what the original shows.

### Soul cage signal
Two places read it, both "a signal strong or weak from any side" (`B` or `A` of the world):
- `BlockCage#a(yc, int, int, int, int)`, lines 28 to 35: on a neighbour's change, filled or not.
- `ItemShard#a(ur, qx, yc, ...)`, line 65: when a shard fills the cage, before mob and tier are set.

So a cage put down beside a lit torch does not know the signal while it is empty, but knows it from the moment it is filled. Port: `cage::fill` in `hooks/src/cage.rs` reads `level_has_neighbor_signal` at the cage and stores it, then sets mob, flag and tier, and makes the next tick a wave; `neighbor_changed` stores it too. A tier 5 cage filled under a signal must make no first wave.

The signal only matters at tier 5. The cage gives no signal, has no comparator output and does not change its look.

### Soul cage drops
`BlockCage#a(yc, int, int, int, int, int)`, lines 41 to 61, `#a(int, Random, int)`, `#a(Random)`, `#f`:
- With a pickaxe the cage drops itself, 1. No experience (`#f` is emptied: a vanilla spawner's would come out).
- A **filled** cage also gives one soul shard whenever the block goes, whatever broke it: pickaxe, hand, creative, explosion, `/setblock`. An empty one gives none.
- The shard has the cage's mob and the **first soul of its tier**, 2 ^ (tier + 5): 64, 128, 256, 512, 1024 (damage 960, 896, 768, 512, 0). Souls above that are lost.
- **The special flag is not written** (only `mobtype` and `mobname` are): a wither skeleton cage gives a skeleton shard, a zombie villager cage a zombie shard. This is the original's behaviour and is kept.
- Port: `pre_remove_side_effects` of the cage's part pushes `shard::stack_of(Soul { mob, special: false }, souls)` onto `drops`.

### Soul forge block
- **Placing**: `#a(yc, int, int, int, md)`: the front looks at the player. The glazed terracotta template's `facing` is that face. The neighbour rule of `#setDefaultDirection` only shows for a block no player placed; the port's default is north.
- **Lit**: the front is 19 while `burnTime` is above 0. No light, no smoke, no flame, no sound.
- **Right-click** opens the GUI, on every face.
- **Drops**: `#a(yc, int, int, int, int, int)`, lines 147 to 182: the contents of all three slots, whatever broke it; the block itself only with a pickaxe. Fuel already burning and progress are lost. In the port the game scatters the slots of a block entity's own container by itself: `pre_remove_side_effects` must not add them again.
- `burnRecipes` (line 19) and `isActive` are read by nothing.

### Soul forge glyphs
`BlockSoulForge#a(yc, int, int, int, Random)`, lines 107 to 137, the enchanting table's effect with soul crystals for bookshelves. The only thing a soul crystal does. Client only, at a random display tick of the forge, lit or not:
- The 16 columns of the ring at distance 2 (dx or dz is -2 or 2), each looked at 1 time in 10 (`nextInt(10)`; the vanilla table's is 16).
- In a column, dy 0 then 1: if a soul crystal is there and the block at (dx / 2, dy, dz / 2), rounded towards 0, is air, one glyph. If it is not air, the column ends.
- Particle `enchantmenttable`, today's `minecraft:enchant`, at the forge + (0.5, 2, 0.5), speed (dx + r - 0.5, dy - r - 1, dz + r - 0.5), each r a new `nextFloat`: it flies from the crystal to the forge.
- Port: `block_animate_tick`, `add_particle`. The game picks 667 blocks a tick near the player today, 1000 in 1.4.7: a little rarer. Not an attribute, the harness cannot count particles.

### Soul crystal block
- Bounds are set once in the constructor, for outline and collision: it reaches a block above its own, and starts 0.2 above the floor. Another block can still be put in the space above.
- Drops itself with a pickaxe. No facing, no states, no particles of its own.
- **As an item** (`BRSoulTower#renderInventoryBlock`) it is the same crystal by the same code, turned 90 degrees about y and moved (-0.5, -1, -0.5), with the seed of position 0, 0, 0. It turns and pulses there too.
- Port: item model `minecraft:special` with `register_special_model_renderer`: three parts of one cube model, each posed and tinted by "Soul crystal look" with seed 0 at t = 0. Horizon asks a renderer once for each new stack, so the item stands still.

### Crate layout
For the two scaffold tickets; the files are the ones the tickets of all parts name.
- `mods/oxidized_shards/src/lib.rs`: `pub mod cage; pub mod forge; pub mod shard; pub mod spawn_rules;`, each an empty file with a one-line doc comment.
- `mods/oxidized_shards/hooks/src/lib.rs`: `mod cage; mod cage_look; mod collection; mod crystal; mod forge; mod forge_glyphs; mod forge_screen; mod settings; mod shard; mod spawned_mobs;`. Each has `pub fn register(r: &mut dyn Registrar)`, empty at first, where it attaches its parts; `Hooks::register` calls all ten.
- The game-wide hooks `lib.rs` hands on, each to an empty function of the same name: `living_death` to `collection`, `block_changed`, `chunk_unload` and `level_unload` to `cage`, `tags_updated` to `forge`, `finalize_spawn` to `spawned_mobs`, `block_animate_tick` to `forge_glyphs`, `register_special_model_renderer` to `crystal`, `register_configs`, `config_loading` and `config_reloading` to `settings`. (`screen_draw_v2` belongs to a block entity part: `forge_screen` attaches it in its `register`.)
- After that only the module's own ticket edits a module, and none has to edit `lib.rs`.

### entities

### Spawned mobs in the original
`EntitySpawnedBlaze`, `EntitySpawnedSkeleton`, `EntitySpawnedZombie`, made only by `TESoulCage#g`. `SoulShards#init` registers them with ids 1 to 3, tracking 160 blocks, every 5 ticks. No spawn egg, natural spawning, own texture or name. Corrections and additions to 3.4:
- **Blaze** (`#a`, the drops): `nextInt(2 + Looting)` blaze rods, so 0 to 1 + Looting, whoever killed it. Vanilla's blaze needs a recent hit by a player. Its experience still does.
- **Skeleton** (`#bG`, first setup), no flag: random armour and a bow, always. Vanilla 1.4.7 made 4 in 5 of the Nether's skeletons wither skeletons; this one never.
- **Skeleton, special**: wither skeleton, stone sword, melee, no random armour.
- **Zombie** (`#bG`): random armour. A villager only with the flag; vanilla's own 1 in 20 is gone. Never a baby.
- All else is vanilla's: picking up items by difficulty, a pumpkin on the head at Halloween (1 in 4, never dropped), health, damage, sounds, the skeleton's and zombie's drops.
- `special` is not saved in the mob: it only picks the form when the mob is made.
- The cage counts by class: only cage-made blazes, skeletons and zombies count towards its limit, special and normal together. A mob of any other kind counts wild ones too.

### Spawned mobs on Horizon
Five content entity types, `data/oxidized_shards/horizon/entity_type/<name>.json`, each `{"template": ..., "attributes": {}}`: size, model, texture, sounds, goals and attributes come from the template. The hooks declare each type's attribute row (`declare_entity_attributes`, with its template); a content file alone gives it none.

| Type | Template | Stands for | Name |
|---|---|---|---|
| `spawned_blaze` | `minecraft:blaze` | blaze | Blaze |
| `spawned_skeleton` | `minecraft:skeleton` | skeleton | Skeleton |
| `spawned_wither_skeleton` | `minecraft:wither_skeleton` | skeleton, special | Wither Skeleton |
| `spawned_zombie` | `minecraft:zombie` | zombie | Zombie |
| `spawned_zombie_villager` | `minecraft:zombie_villager` | zombie, special | Zombie Villager |

A type cannot change its template while the game runs, and today's vanilla has the special forms as types of their own: hence five for the original's three.

| Original | Replaced by |
|---|---|
| `EntitySpawnedBlaze#a` | loot table `oxidized_shards:entities/spawned_blaze`: vanilla's, without `killed_by_player` |
| `EntitySpawnedSkeleton#bG` | the template's own finalization (bow and armour, or stone sword); no hook |
| `EntitySpawnedZombie#bG` | the same, and hook `finalize_spawn`: for the two zombie types `group = Some(SpawnGroup::Zombie { baby: false, jockey: false, tried_camel: None })`, or 1 in 20 is a baby |
| `special` | the cage picks the type |
| the constructors, `registerModEntity` | the entity type files; tracking is the template's and cannot be set |

- **Loot**: a content type has its own table, empty if the file is missing. The other four hold one `minecraft:loot_table` entry for the template's table (`minecraft:entities/skeleton`).
- **Tags**: a content type is in none of vanilla's entity type tags. Without them it does not burn by day, is no undead for Smite and healing, and wither and golem treat it wrongly. Each type goes in every vanilla tag that names its template directly (`skeletons`, `zombies`, `burn_in_daylight`, `fall_damage_immune` and so on; tags nested in others follow).
- With vanilla's looting function the rods' range and average are the original's; only the spread within the range differs.

### Cage mark
How a mob is known as cage-made. The original: `getEntityData()` boolean `mobcage`, set by `TESoulCage#g` on every mob before it joins the world, saved with it, read by `CommonProxy#livingDeath`.
- Port: `static CAGE_MADE: AttachmentType<bool>`, namespace `oxidized_shards`, name `mobcage`, default false, with a codec (saved with the mob), `copy_on_death: false`, `sync: false`. It works on vanilla's and other mods' mobs alike.
- Set: `level_spawn_mob` (`SpawnReason::Spawner`) returns a handle; `set(host, Holder::Entity(id), true)` in the same call, before the mob can be hit.
- Read: in `living_death`, `has(host, Holder::Entity(event.entity))`. `get` would store the default on every mob killed.
- The five `spawned_*` types give no souls even unmarked (from `/summon`): the list of 2.2 holds the vanilla ids only, in the original too.
- **Children are not marked**: the small slimes and magma cubes of a cage-made one give souls, as in the original. `mob_split` is not used.
- **Conversions differ**: Horizon copies attachments with a codec to the new mob, so a cage-made pig struck by lightning gives no souls. In the original the new mob had no mark. Kept: it is the mark's purpose.
- Not a vanilla entity tag: `/tag` and other mods could clear it.

### Cage mob functions
`mods/oxidized_shards/hooks/src/spawned_mobs.rs`, used by the cage (2.6) and the soul collection (2.1):
- `kind_for(mob, special) -> kind`: blaze, skeleton and zombie to the five types above, any other mob unchanged.
- `counts_as(kind) -> kinds`: what the cage's limit counts. The two skeleton types together, the two zombie types together, else the kind itself.
- `spawn(host, level, kind, pos, keep) -> Option<handle>`: spawns, marks, and with `keep` (tier 3 and up) calls `mob_set_persistence_required`.
- `is_cage_made(host, entity) -> bool`.
- `finalize_spawn(event)`: the zombie rule above, only for `oxidized_shards:` kinds.

### items

### Materials
`ItemVileDust`, `ItemCorruptedEssence`, `ItemCorruptedFragment`, `ItemCorruptedIngot`. Plain items: stack 64, no use, no tooltip, no glint. Sprites on `soulshards-i.png` (256 x 256, 16-pixel cells): 1, 3, 18, 34. All were in the Materials tab but vile dust, which was in none.

### Blank soul shard
`ItemBlankShard`. Sprite 0, stack 64, Miscellaneous tab. No use of its own: right-clicking a cage or a spawner does nothing. It turns into a soul shard by a kill ("Soul collection in detail").

### Soul shard
`ItemShard`. Stack 1, `max_damage` 1024, sprite 0 in every state: the same picture as the blank one, no overlay, no glint.
- **Data**: souls = 1024 - damage. The original's tags `mobtype`, `mobname`, `specialmob` become `minecraft:custom_data` `{mobtype: "minecraft:skeleton", specialmob: 1b}`. No `mobname`: the name comes from the type. A wither skeleton is `minecraft:skeleton` with the flag, a zombie villager `minecraft:zombie` with the flag; every other mob is its own type without it. A shard without `mobtype` is untyped.
- **Test stack**: a pig shard of tier 3 is `oxidized_shards:soul_shard[damage=768,custom_data={mobtype:"minecraft:pig"}]`.
- **A plain one** (`/give`, damage 0) is untyped with 1024 souls, tier 5. Its first kill gives it a type; it stays full.
- **Tooltip** (`#a(ur, qx, List, boolean)`), grey, in this order: the mob's name if typed ("Wither Skeleton", "Zombie Villager" with the flag); `Tier: n` always; `Killed: n` if there are souls. The original's log formula gives exactly the table of 2.3 for all of 1 to 1024.
- **Bar**: the vanilla damage bar. Nearly empty and red at 1 soul, longer and greener with souls, none at 1024.
- **Creative search**: today's search does not find a shard by its tier or kills (the original's read the tooltip): Horizon leaves an item part's lines out of the search (`horizon-search-parts`).
- **Two shards combine in an anvil only.** `canRepair = false` stops the crafting grid (and today's grindstone): `is_combine_repairable` and `can_grindstone_repair` answer false. 1.4.7's anvil did not ask it, and today's does not either: it adds the souls of both and 122 (12% of 1024), at most 1024, and keeps the left shard's mob whatever the right one holds. Kept: `planning/classic-bug-policy.md` 17 ("anvil-combining shards: leave like original"). The port does nothing to the anvil; vanilla's own rule gives this. Renaming works. The shard is in no enchantable tag.
- **Not ported**: `getContainerItemStack` (a shard left in the grid with one soul less). No recipe uses a shard.

### Souls by mob
`ItemShard` static initialiser, 21 vanilla mobs and 2 of Thaumcraft's. Settles Q2: the list of 2.2 is right. `pk` is the wolf: Twilight Forest's `EntityTFHostileWolf` in the same pack extends it. In the same way `pd` is the pig (`EntityTFBoar`), `pe` the sheep, `oz` the cow, `qg` the ghast, `qo` the slime, `qp` the spider, `qn` the skeleton, `qr` the zombie, `qa` the blaze. The rest are fixed by the alphabetical order between those.

Three entity type tags of `oxidized_shards`:

| Tag | Holds |
|---|---|
| `home_nether` | blaze, ghast, zombified_piglin, magma_cube, wither_skeleton |
| `home_end` | enderman |
| `gives_souls` | `#oxidized_shards:home_nether`, `#oxidized_shards:home_end`, cave_spider, silverfish, skeleton, spider, slime, zombie, zombie_villager, creeper, witch, sheep, cow, mooshroom, chicken, bat, ocelot, wolf, pig |

- **Home** below tier 4: `home_nether` only in the Nether, `home_end` only in the End, any other of `gives_souls` in every dimension but those two (other mods' too). A mob not in `gives_souls` has no home. A shard's tag lookup uses the special form's own type (`minecraft:wither_skeleton`).
- A pack or mod adds a mob by adding to one tag. We add none: no cat, husk, stray, drowned or squid, villager, golem.
- Exact types only, as the original's exact classes: the `spawned_*` types are not in the tags.
- Thaumcraft's `entBrainyZombie` (elsewhere) and `entFirebat` (Nether) have no type to name today: left out.

### Soul collection in detail
`CommonProxy#livingDeath`, `#processShard`. Additions to 2.1:
- A mob killed by an explosion gives no soul, whoever lit it: in 1.4.7 an explosion's damage names nobody. Horizon names the player for player-lit TNT (`minecraft:player_explosion`), so that type is left out.
- The killer is the damage's causing entity, so arrows count; it must be a player. Creative players collect too.
- Souls of the kill: 1 + the Soul Stealer level of the item in the main hand at that moment, whatever made the kill.
- Slots 0 to 9 in order; the first that is a blank shard **or** a fitting soul shard wins. A blank stack in slot 0 is thus used before a half full shard in slot 1.
- Blank: one less in the stack; a new soul shard, typed, with exactly the kill's souls, appears as a dropped item at the player's feet without a pickup delay.
- A fitting shard that is full takes the kill and gains nothing; the search stops there.
- Untyped: takes the mob's type and gains the souls.
- Damage never goes below 0.

### Shard on a spawner
`ItemShard#a(ur, qx, yc, ...)`, second branch. Additions to 2.4, server only:
- Needs a type; tier, home and special flag do not matter. The spawner's mob must equal `mobtype`: a wither skeleton shard absorbs a plain skeleton spawner, a zombie villager shard a zombie spawner. Port: a spawner of the special form's own type also matches a shard with the flag.
- Gains `between_Tiers` (200) souls, up to 1024. A full shard destroys the spawner all the same.
- The spawner is gone without drops or experience, with its break sound and particles (level event 2001).
- The click counts as not handled (no swing); any other mob's spawner: nothing.
- In creative the original's stack is put back after the click: the spawner goes, the shard gains nothing.
- Port: `block_entity_data` of the spawner, `SpawnData.entity.id`; `level_destroy_block` without drops.

### Shard on a cage
The same method, first branch. Additions to 2.5, server only:
- Refused without a word, shard kept: untyped; tier 0 (under 64 souls); tier 1 to 3 away from home.
- Accepted: the cage takes the type, flag and tier, reads its redstone signal there and then, and spawns at the next tick. The shard is used up. In creative it is kept (vanilla's own rule of that time).
- A filled cage takes the new shard; the first is destroyed (decided, as in the original).
- Tier 4 and 5 are accepted in any dimension, also for a type that is in no tag.
- Port: `use_on` calls `cage::fill(host, pos, mob, special, tier)` of `hooks/src/cage.rs`. The client answers `Consume` when the same test passes there, otherwise `Pass`.

### Shard functions
`mods/oxidized_shards/src/shard.rs`, no engine:
- `Soul { mob, special }`; `Soul::of_kill(kind)` (wither skeleton and zombie villager to their base and the flag) and `Soul::kind()` (back again).
- `souls(damage)`, `damage(souls)`, `tier(souls)`, `add(damage, souls) -> damage`.
- `Home { Nether, End, Elsewhere, None }`, `may_fill(tier, home, dimension) -> bool`.
- `pick(slots, soul) -> Option<(slot, Pick)>`: the search of slots 0 to 9; `Pick` is blank, untyped or same.
- `absorbs(soul, spawner_kind) -> bool`; `tooltip(soul, souls)` as lines.

`mods/oxidized_shards/hooks/src/shard.rs`: `read(stack) -> Option<Soul>`, `stack_of(soul, souls) -> ItemStack` (the cage's drop uses it too), `home(host, soul)` and the item part.

### Vile sword
`ItemCorruptedSword`, made with `uq.c`, the iron tool material: 250 uses, 6 attack damage, enchantability 14. Sprite 50, stack 1, Combat tab, no tooltip. Wears 1 a hit and 2 a block, breaks cobweb fast, as every sword.
- **Repair** (`#a(ur, ur)`): with corrupted ingots, not iron; two vile swords combine as usual.
- Those are today's iron sword's numbers. Port: template `minecraft:iron_sword`, `minecraft:repairable` `{items: "oxidized_shards:corrupted_ingot"}`, in the item tag `minecraft:swords` (the enchantable tags follow from it).
- Soul Stealer: 2.7.

### Creative tab
Vanilla has no Miscellaneous or Materials tab any more: the port has one tab, `oxidized_shards:soul_shards` (a tab named like its mod keeps the original's name), title "Oxidized Shards", icon the soul shard. In this order: soul cage, soul forge, soul crystal; the six soul shards of 2.3, untyped (damage 0, 960, 896, 768, 512, 0: the full one is there twice, as in the original); blank soul shard, vile dust, corrupted essence, corrupted fragment, corrupted ingot, vile sword. Vile dust is added: the harness wants every item in a tab. The tab file takes stacks with components, so `build_creative_mode_tab_contents` (section 9) is not needed.

### other

### Soul Stealer in detail
`EnchantmentSoulStealer`, `CommonProxy#processShard` line 21. Additions to 2.7:
- **Effect**: a kill gives 1 + level souls: 2 to 6 with Soul Stealer I to V. Only the item in the main hand at the kill counts. No other effect, no damage. It is read by "Soul collection in detail"; the enchantment itself does nothing.
- **Goes on** the Vile Sword only, at the table, in the anvil and by a book. A plain book can get it at the table (1.4.7 asks books nothing); that book works on a Vile Sword only.
- **Cost** at level L: `(L-1)*11` to `21 + 10L` (`super.a` is vanilla's `1 + 10L`): 0 to 31, 11 to 41, 22 to 51, 33 to 61, 44 to 71. Weight 10, as Sharpness. An iron sword's enchantability is 14, so the table gives IV at best; V takes two IV in an anvil.
- Goes together with every other enchantment. Not a curse, no treasure.
- **Not from villagers, loot or the creative tabs**: 1.4.7's list of enchanted books is made before mods load and the mod does not add itself (from knowledge of 1.4.7, those classes are not in our archives). Today's creative tab lists every enchantment's books by itself: accepted.
- Port: `data/oxidized_shards/enchantment/soul_stealer.json`: `supported_items` `oxidized_shards:vile_sword`, weight 10, `max_level` 5, `min_cost` {0, 11}, `max_cost` {31, 10}, `anvil_cost` 1 (what 1.4.7 asked for weight 10), slot `mainhand`, no effects, no exclusive set. In the tag `minecraft:in_enchanting_table`, not in `non_treasure`: that one would bring it to villagers and loot. Same shape as `mods/rustpower_2/content/data/rustpower_2/enchantment/disjunction.json`.
- **Test**: `/enchant` refuses another sword and level 6. The table without its chance: `/item modify entity @s weapon.mainhand {function:"minecraft:enchant_with_levels",levels:30,options:"#minecraft:in_enchanting_table"}` on about 40 Vile Swords gives it at least once (about 1 in 5 each), on iron swords never.

### Setting between_Tiers
`SoulShards#preinit` line 100: `general.between_Tiers`, a whole number, default 200, no limits. Read in one place, `ItemShard#a` line 87: the souls a shard gains from a spawner. Despite its name it has nothing to do with the tiers, and the cage does not read it (`TESoulCage` refers to no setting).
- Port: `register_configs` pushes one `Common` config (the window and a dedicated server both read that kind), `config/oxidized_shards.toml`, with a comment, `[general]` and `between_Tiers = 200`. `config_loading` and `config_reloading` hear every mod's file: only `oxidized_shards`'s is read.
- `mods/oxidized_shards/hooks/src/settings.rs`: `between_tiers() -> i32`, 200 until a file is read. A missing, unreadable or negative value gives 200 and one line in the log; above 1024 just fills the shard.
- The other 22 values of the original's file are block and item ids: today's ids are names, so none is ported.

### English names
`SoulShards#init`, lines 118 to 128, and what vanilla named by itself. All of `en_us.json`, written once by `entities-types`:

| Key | Name |
|---|---|
| `block.oxidized_shards.soul_cage` | Soul Cage |
| `block.oxidized_shards.soul_forge` | Soul Forge |
| `block.oxidized_shards.soul_crystal` | Soul Crystal |
| `item.oxidized_shards.vile_dust` | Vile Dust |
| `item.oxidized_shards.corrupted_essence` | Corrupted Essence |
| `item.oxidized_shards.blank_soul_shard` | Soul Shard |
| `item.oxidized_shards.soul_shard` | Soul Shard |
| `item.oxidized_shards.corrupted_ingot` | Corrupted Ingot |
| `item.oxidized_shards.corrupted_fragment` | Corrupted Fragment |
| `item.oxidized_shards.vile_sword` | Vile Sword |
| `enchantment.oxidized_shards.soul_stealer` | Soul Stealer |
| `entity.oxidized_shards.spawned_blaze` | Blaze |
| `entity.oxidized_shards.spawned_skeleton` | Skeleton |
| `entity.oxidized_shards.spawned_wither_skeleton` | Wither Skeleton |
| `entity.oxidized_shards.spawned_zombie` | Zombie |
| `entity.oxidized_shards.spawned_zombie_villager` | Zombie Villager |

### Registrations checked
Every registration of `SoulShards` (`preinit`, `init`, static fields), `ClientProxy#initTextures` and `HandlerGUI` against the outline:

| Kind | Registered | Outlined |
|---|---|---|
| blocks | 3 | 3 |
| items | 7 | 7 |
| entities | 3 | 5 (the special forms are types of their own) |
| block entities | 3 | 3, with their blocks |
| recipes: furnace, shapeless, shaped | 1, 1, 4 | 1, 1, 4 |
| recipes of the soul forge | 7 | 7 |
| enchantments | 1 | 1 |
| GUIs | 1 that can open | 1 |
| event handlers | 1, `LivingDeathEvent` | 1 |
| renderers | 2, both the soul crystal's | 2 |
| textures | 3 | 3 |
| names | 11 | 11, and 5 of entities |
| config | 23: 22 ids, 1 setting | 1 setting |
| world generators, structures, biomes, ores | none | none |
| natural spawns, spawn eggs | none | none |
| multiblocks | none | none |
| packets, keys, commands | none | none |
| own creative tab, sounds, ore dictionary, fuels, achievements, loot | none | a creative tab, decided in "Creative tab" |
<!-- parts:end -->
