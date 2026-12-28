# Soul Shards: technical specification

Class names are 1.26's (`assets/decompiled/soulshards`, package `com.shadwdrgn.soulshards`; Minecraft's own names in it are obfuscated 1.4.7 ones). Registry ids below are `soul_shards:<name>`.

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
- The names are read from obfuscated classes; the items pass confirms them (Q2).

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
`ItemShard#a(ur, qx, yc, int...)`, first branch. Using a typed shard of tier 1 or more on a cage uses up the shard and sets the cage's mob, special flag and tier; it spawns at once. Below tier 4 it is refused outside the mob's home dimension (2.2). A cage that is already filled takes the new shard and loses the old one (Q3).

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
`BlockSoulTower`, `TESoulTower`, `BRSoulTower`, `TESRSoulTower`, `ModelSoulTower`. Decoration only: a crystal drawn by code (`crystal.png`), in a box 0.2 to 0.8 wide and from 0.2 to 2 high, light level 15, hardness 5. It has no recipe (creative only) and its block entity does nothing: only the unregistered infuser refers to it (section 6.1).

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

3 blocks, 7 items, 3 entities, 3 block entities, 1 enchantment, 1 GUI. All in `SoulShards#init`, but the enchantment, which is a static field of `SoulShards`. Numeric ids are the config's defaults; the game adds 256 to an item's. All have damage value 0; the soul shard's is its souls.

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
| `spawned_zombie` | Zombie | entity | 3 | `SpawnedZombie` | vanilla's |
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

Machine recipe type `soul_shards:soul_forge`, one input:

| Input | Output | Ticks |
|---|---|---|
| diamond | 3 `blank_soul_shard` | 12800 (8 essence) |
| iron ore | 3 `corrupted_fragment` | 200 |
| gold ore | 1 `corrupted_ingot` | 200 |
| iron ingot | 3 `corrupted_fragment` | 200 |
| gold ingot | 1 `corrupted_ingot` | 200 |
| stone bricks, any kind | 1 nether bricks (block) | 200 |
| cobblestone | 1 netherrack | 200 |

`soul_crystal` and `soul_shard` have no recipe. Everything not `soul_shards:` is `minecraft:`; nothing is shared with another ported mod.

## 8. Hazards

- **Mob build-up**: tiers 3 to 5 spawn with no player near, and mobs that never despawn; only the count limit of 2.6 holds them.
- **Hostile mobs in any light**: tier 5 ignores light, so creepers and others appear in lit bases.
- **Spawners are destroyed** by absorbing them (2.4).
- No explosions, meltdowns or radiation.
- Original log spam (`Processing Shard` at each kill, `TESoulTower` printing its charge) is not ported.

## 9. Hooks needed

`mod_api::Hooks` (Horizon 26.4.1), in `mods/<mod>/hooks`. No native mixins. Names are from `make hook-find`; the part passes confirm each.

| mod_api | Feature |
|---|---|
| `living_death` | 2.1: `source.causing` is the player, projectiles included |
| `use_on` (item part) | 2.4, 2.5: the shard on a spawner and on a cage |
| `tooltip` (item part) | 2.3 |
| `build_creative_mode_tab_contents` | 2.3: the shard's stacks |
| `block_entity_ticks`, `block_entity_tick` (block entity part) | 2.6, 2.8 |
| `neighbor_changed` (block part) | 2.6: the redstone signal |
| `block_animate_tick` (block part) | 2.6: smoke and flame |
| `block_entity_submit` (block entity part) | the mob in the cage; the soul crystal |
| content `entity_type` with a vanilla `template`, `EntityPart` | 3.4 |

Host calls: `level_spawn_entity` or `level_spawn_mob`, `level_entities_in`, `level_has_collisions`, `mob_set_persistence_required`, `living_set_equipment`, `level_level_event`, `block_entity_data_slots`, `block_entity_set_data_slot`.

- Data, not hooks: the enchantment (`content/data/soul_shards/enchantment/`), the crafting and furnace recipes, the spawned blaze's loot table.
- Not found by `hook-find`, to settle in the parts: the mark of 2.6 (an `AttachmentType` on the mob should do) and asking a mob's own spawn rules (light, room) before it is added.

## 10. Uses from rekkit_core

`inventory` (the soul forge's three slots) and `hooks`/`util` (`TickTimer`, `XorShift64`). No energy, fluids, grids, side config, multiblocks or frequencies. Nothing new is needed in the core.

## 11. Open questions

- **Q1**: no licence in the archive; a person decides on the original's art.
- **Q2**: the mob names of 2.2 come from the alphabetical order of the obfuscated classes (`qa` to `qr`, `ow` to `pk`). Least sure: `pk` as wolf.
- **Q3**: filling a filled cage loses the first shard. Keep it as the original, or refuse or give the old shard back (`planning/classic-bug-policy.md`)?
- **Q4**: mobs newer than 1.4.7 give no souls by the original's list. Proposed: keep the list, as a tag another mod or pack can add to.
- **Q5**: iron and gold ore meant the only ones of 1.4.7. Proposed: the deepslate ores too, by the vanilla ore tags.

<!-- parts:begin (make spec-merge writes this; edit the part files) -->
## Part details

### block_entities

### Soul cage block entity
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
- The signal is only read on a neighbour's change (`BlockCage#a`): a cage put down beside a lit torch does not know it yet.
- No inventory, no GUI, no sides, no energy.

### Soul cage spawn rules
What the original asks. `TESoulCage#g`: tiers 1 to 4 `mob.getCanSpawnHere()`, the mob's own rules; tier 5 the same **or** `TESoulCage#getCanSpawnHere`, which is only: no entity in the way in the mob's box, no block collision, no liquid. There is no class check in it.

**Horizon cannot be asked.** No host method runs `SpawnPlacements.checkSpawnRules`, `Mob.checkSpawnRules` or `Mob.checkSpawnObstruction` for a kind and place a mod chooses. `mob_spawn_placement_check` and `mob_spawn_position_check` only listen when the game itself asks (natural spawning, vanilla spawners), and `level_spawn_mob` says that no spawn rules apply. The mob it returns has already joined.

**Replacement**: the original's rules as our own table, in pure Rust, over reads Horizon has. Being 1.4.7's (monsters by light 0 to 7, not today's block light 0) it is closer to the original than asking the game would be. Those classes are vanilla's and not in our archives: the numbers are from knowledge of 1.4.7.

"Room" is the mob's box, feet at the position: no block collision, no liquid, no mob, player, boat or minecart in it. "Dark" is: sky light not above `nextInt(32)`, and light (sky less the darkening of the hour, 10 in a thunderstorm; block light) not above `nextInt(8)`, at the feet.

| Mob | Rule |
|---|---|
| zombie, zombie villager, skeleton, wither skeleton, spider, cave spider, creeper, witch, enderman | room, dark |
| blaze | room, light 12 or less (11 in the Nether) |
| silverfish | room, light 12 or less or stone below, no player within 5 blocks |
| zombified piglin, magma cube | room, not peaceful |
| ghast | room, not peaceful, 1 in 20 |
| slime | room, and either: swamp, y 51 to 69, 1 in 2, by the moon's fullness, light not above `nextInt(8)`; or: slime chunk, y below 40, 1 in 10 |
| bat | room, y below 63, 1 in 2, light not above `nextInt(4)` |
| sheep, cow, mooshroom, chicken, pig, wolf | room, grass block below, light above 8 |
| ocelot | no collision or entity in the way, 2 in 3, y 63 or higher, grass block or leaves below |
| any other | room; dark if `entity_type_is_enemy`; grass and light above 8 if `entity_type_is_animal` |

Reads: `entity_type_dimensions` (box; a slime or magma cube 1, 2 or 4 times 0.52, at random), `level_has_collisions`, `level_fluid_state` over the box's cells, `level_entities_in`, `level_brightness` for both layers, `level_get_sky_darken`, `level_difficulty`, `level_biome_at`, `chunk_is_slime_chunk`, `level_block_state`, `level_online_players`. The moon's fullness from the day time.

### Soul cage on Horizon
- `block_entity_ticks` and `block_entity_tick` for the timer; spawning only through the functions of "Cage mob functions" (`kind_for`, `counts_as`, `spawn`), after "Soul cage spawn rules" said yes. The three subclass pairs of the crowd are added by the cage.
- `level_level_event` 2004 at the cage; `entity_broadcast_event` 20 on the mob is the puff.
- `neighbor_changed` reads `level_has_neighbor_signal` and keeps it in the block entity.
- The client needs the mob, special flag and tier: `block_entity_update_tag`, and `block_entity_sync` when filled.

### Soul cage look
`TESoulCage#g` on the client, and the vanilla spawner's renderer (vanilla, not in our archives). Only when filled, whether or not a player is near or a signal stops it:
- One smoke and one flame each tick at the same random point in the block, no speed: `block_entity_client_ticks`, `add_particle`.
- The mob spins inside: angle +4.5454545 a tick, drawn times 10 (45.45 degrees a tick, about 8 ticks a turn), between ticks interpolated. In order: to the block's bottom centre, up 0.4, turn about y, tilt -30 about x, down 0.4, scale 0.4375.
- Port: `block_entity_submit`, with `bake_layer("minecraft:zombie#main")` once per kind (it knows vanilla's layers), `keep_model`, and `kept_model` with the mob's vanilla texture, in the model's own frame (as `model_part` describes). A kind without a layer draws nothing.

### Soul forge block entity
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
`ContainerSoulForge`, `GUISoulForge`. 176 x 166 on vanilla's `gui/furnace.png`. "Soul Forge" at (60, 6), "Inventory" at (8, 72), both 0x404040, no shadow. Slots: input (56, 17), fuel (56, 53), output (116, 35); the player's at (8, 84) and (8, 142).

| Gauge | At | From | Size | Shows | Grows |
|---|---|---|---|---|---|
| flame | (56, 36) | (176, 0) | 14 x 14 | a store: fuel left of the last essence's 1600 | up; height `fuel * 12 / 1600 + 2`, its bottom edge fixed at y 50 |
| arrow | (79, 34) | (176, 14) | 24 x 16 | a progress: `cookTime` of the input's time | right; width `progress * 24 / time + 1`; only while fuel is left |

- All three slots take any item by hand, also the output.
- **Shift-click** (`ContainerSoulForge#b`): out of the forge to the player's inventory, from the output into the hotbar first. Into it: what a vanilla **furnace** smelts goes to the input, what is vanilla **fuel** to the fuel slot, all else swaps between hotbar and the rest. So diamonds, ingots, stone bricks and essence are not moved in, and coal goes to the fuel slot, where it does nothing.
- Usable within 8 blocks of the centre.
- Port: a mod menu and `screen_draw` with vanilla's furnace sprites; data slots for the four counters; `menu_quick_move`. Vanilla's `minecraft:furnace` menu would refuse items in the output slot.

### Soul crystal block entity
`TESoulTower`. Does nothing: on the client it counts ticks and would print its `charge` when that changes, which nothing ever does. Saves nothing, has no inventory, GUI or sides. The print is not ported.

### Soul crystal look
`TESRSoulTower#drawCrystal`, `ModelSoulTower`. The same cube drawn three times (a = 0, 1, 2), with `crystal.png` (64 x 32), alpha blending, brightness 220. `t` is the player's age in ticks; the random numbers come from a generator seeded each frame with `x * y + z` of the block, so they are constant for a crystal.
- Model: a 16-pixel cube from (-16, -16, 0), pivot (0, 32, 0), mirrored, turned 0.7071 rad about x and about z.
- Each layer: moved to (0.5, bob, 0.5) of the block, bob = `sin(t / 14) * 0.066`; turned about y by `(nextInt(5) + 45) * a + partial tick + t % 360` degrees (1 a tick); scaled `0.35 + r * 0.05`, `0.9 + r * 0.1`, `0.35 + r * 0.05`, each r a new `nextFloat`.
- Colour: red and blue `0.9 + p`, green `0.2 + p`, p = `sin(t / (10 + a)) * 0.1`: pink, each layer pulsing at its own pace.
- Port: `block_entity_submit`, `register_layer_definitions` or a `ModelPart` with `keep_model`. The random numbers are Java's `Random`: a small port of it gives each crystal its own look.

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
Five content entity types, `data/soul_shards/horizon/entity_type/<name>.json`, each just `{"template": ...}`: size, model, texture, sounds, goals and attributes come from the template.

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
| `EntitySpawnedBlaze#a` | loot table `soul_shards:entities/spawned_blaze`: vanilla's, without `killed_by_player` |
| `EntitySpawnedSkeleton#bG` | the template's own finalization (bow and armour, or stone sword); no hook |
| `EntitySpawnedZombie#bG` | the same, and hook `finalize_spawn`: for the two zombie types `group = Some(SpawnGroup::Zombie { baby: false, jockey: false, tried_camel: None })`, or 1 in 20 is a baby |
| `special` | the cage picks the type |
| the constructors, `registerModEntity` | the entity type files; tracking is the template's and cannot be set |

- **Loot**: a content type has its own table, empty if the file is missing. The other four hold one `minecraft:loot_table` entry for the template's table (`minecraft:entities/skeleton`).
- **Tags**: a content type is in none of vanilla's entity type tags. Without them it does not burn by day, is no undead for Smite and healing, and wither and golem treat it wrongly. Each type goes in every vanilla tag that names its template directly (`skeletons`, `zombies`, `burn_in_daylight`, `fall_damage_immune` and so on; tags nested in others follow).
- With vanilla's looting function the rods' range and average are the original's; only the spread within the range differs.

### Cage mark
How a mob is known as cage-made. The original: `getEntityData()` boolean `mobcage`, set by `TESoulCage#g` on every mob before it joins the world, saved with it, read by `CommonProxy#livingDeath`.
- Port: `static CAGE_MADE: AttachmentType<bool>`, namespace `soul_shards`, name `mobcage`, default false, with a codec (saved with the mob), `copy_on_death: false`, `sync: false`. It works on vanilla's and other mods' mobs alike.
- Set: `level_spawn_mob` (`SpawnReason::Spawner`) returns a handle; `set(host, Holder::Entity(id), true)` in the same call, before the mob can be hit.
- Read: in `living_death`, `has(host, Holder::Entity(event.entity))`. `get` would store the default on every mob killed.
- The five `spawned_*` types give no souls even unmarked (from `/summon`): the list of 2.2 holds the vanilla ids only, in the original too.
- **Children are not marked**: the small slimes and magma cubes of a cage-made one give souls, as in the original. `mob_split` is not used.
- **Conversions differ**: Horizon copies attachments with a codec to the new mob, so a cage-made pig struck by lightning gives no souls. In the original the new mob had no mark. Kept: it is the mark's purpose.
- Not a vanilla entity tag: `/tag` and other mods could clear it.

### Cage mob functions
`mods/soul_shards/hooks/src/spawned_mobs.rs`, used by the cage (2.6) and the soul collection (2.1):
- `kind_for(mob, special) -> kind`: blaze, skeleton and zombie to the five types above, any other mob unchanged.
- `counts_as(kind) -> kinds`: what the cage's limit counts. The two skeleton types together, the two zombie types together, else the kind itself.
- `spawn(host, level, kind, pos, keep) -> Option<handle>`: spawns, marks, and with `keep` (tier 3 and up) calls `mob_set_persistence_required`.
- `is_cage_made(host, entity) -> bool`.
- `finalize_spawn(event)`: the zombie rule above, only for `soul_shards:` kinds.
<!-- parts:end -->
