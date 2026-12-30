# Nether Ores (Rusty Nether Ores): technical specification

Class names without a version are 2.3.2B1's (`assets/decompiled/NetherOres-[1.7.10]2.3.2B1-25`; quote the path). Registry ids below are `rusty_nether_ores:<name>`.

## 1. Overview & Version Target

| Version | Pack | Minecraft | Archive | Decompiled |
|---|---|---|---|---|
| 1.2.1 (its code says `1.2.5R1.2.2`) | Tekkit | 1.2.5 | `assets/tekkit/client/mods/NetherOres_Client_1.2.1.zip`, server `assets/tekkit/mods/mod_NetherOres.jar` | `assets/decompiled/NetherOres_Client_1.2.1` |
| 2.3.2B1 | Agrarian Skies 2 | 1.7.10 | `assets/agrarian/mods/NetherOres-[1.7.10]2.3.2B1-25.jar` | `assets/decompiled/NetherOres-[1.7.10]2.3.2B1-25` |

- **Authors** (`mcmod.info`): PowerCrystals, TehKrush, AtomicStryker, skyboy026. 2.3.2B1 needs CoFHCore.
- **Licence**: neither archive has a licence file (open question Q1).
- **What it is**: 32 ores in netherrack that double the normal ore, but can explode when mined and anger the zombified piglins around; and the hellfish, a silverfish of the Nether.

### Versions

| Feature | 1.2.1 | 2.3.2B1 | Used |
|---|---|---|---|
| Ores | 8 | 32 | 2.3.2B1 |
| Mining level | iron, coal, copper, tin: stone pickaxe; the rest iron | all iron (level 2) | 2.3.2B1 |
| Explosion | 3 tries at a random diagonal neighbour; fuse 75 ticks; armed state is meta bit 8 | each of the 26 neighbours, 75 in 1000; fuse 80; an entity | 2.3.2B1 |
| Anger | every player break | not with Silk Touch | 2.3.2B1 |
| Drops | always the ore block | gems, dusts and coal drop as items without Silk Touch | 2.3.2B1 |
| Furnace | 1 normal ore (coal 1, diamond 1, lapis 8, redstone 6) | 2 normal ore | 2.3.2B1 |
| Macerator | coal, diamond 2; gold, iron dust 4; lapis 8; redstone 6; copper, tin ore 2 | see section 5 | 2.3.2B1 |
| Ore veins | own counts and heights | section 2.6 | 2.3.2B1 |
| Quartz override, hellfish, creative tab, Thermal Rustpansion and AE recipes | no | yes | 2.3.2B1 |

Nothing exists only in 1.2.1. Its fuse sound packet (`mod_NetherOres#onPacketData`) is only how it played the sound: not ported.

## 2. Systems

### 2.1 Exploding ores
`BlockNetherOres#checkExplosionChances`, `EntityArmedOre`. When an ore goes, each of its 26 neighbours that is a nether ore has a 75 in 1000 chance to be armed: an `armed_ore` entity at its centre, and the primed TNT sound (volume 1, pitch 1) at the block that went.
- **Armed ore**: invisible, size 0, no collision, not pickable. Fuse 80, counted down each tick; it explodes on the tick that finds the fuse at 0. While the block it marks is still there the client shows smoke 0.5 above its centre each tick. It explodes only if the same block is still there: power 2, sets fire, breaks blocks. Saves `Fuse` and the target block's id (`STarget`).
- **When it is checked**: once per break (`func_149749_a`) unless the player used Silk Touch; again `random(0..fortune-1)` more times when mined with Fortune, only if the level is above 0 (`removedByPlayer`); once for each ore an explosion destroys (`onBlockExploded`), the chain reaction.
- **Silk Touch never sets anything off** (`planning/classic-bug-policy.md`, section 10, fixes this; 2.3.2B1 already does it, 1.2.1 did not). Machines breaking an ore (quarries) do: leave as the original.

### 2.2 Angry zombified piglins
`BlockNetherOres#angerPigmen`. Every zombified piglin within 32 blocks (a box, 32 each way) turns on the player who mined the ore; not with Silk Touch by default. A break by no player (a quarry, a piston, a command) makes them angry with no target. An ore destroyed by an explosion does not anger them by default: the code does the opposite of what the setting's comment says (Q4).

### 2.3 Drops and experience
`BlockNetherOres#getDrops`, `quantityDropped`, `getExpDrop`; `Ores#setDropItem`; numbers per ore in section 5.
- Silk Touch always gives the ore block. Without it, metals still give the ore block; coal, gems, dusts and salt give their item, and uranium, iridium and magnesium one ingot, if such an item exists. If it does not, the ore block.
- Count for a drop count D above 1: `k = random(0..fortune) + 1` (1 without Fortune), then `random(0..D*k-1) + k`. Otherwise 1.
- Experience, only when D is above 1 and the item drops: `random(X..2X+1)`, plus `random(0..X-1)` when X is above 1. None with Silk Touch.

### 2.4 Overrides
`BlockNetherOverrideOre`. Vanilla nether quartz ore (`minecraft:nether_quartz_ore`) keeps its look, drops and recipes and gets 2.1, 2.2 and the endless fire of 3.1. The setting `Overrides` and the message `registerOverrideOre` do the same for other mods' blocks (never vanilla ones). In the port: a block part on the vanilla block and a block tag, `rusty_nether_ores:acts_as_nether_ore`, that other mods add to. Any block of the mod or the tag counts as a neighbour to arm.

### 2.5 Hellfish
`EntityHellfish` (extends the silverfish), `RenderHellfish`, `BlockHellfish#spawnHellfish`.
- Health 12.5; attack 1.5 to 2.5, knockback resistance 0 to 1 and speed 0.925 to 1.025, random per mob. Fire immune, step height 1. Speed is on 1.7.10's old AI scale, where the silverfish had 0.6 (Q6).
- Sets what it hits on fire for 3 seconds.
- Hurt, it calls the others 20 ticks later, as a silverfish does: looks through y ±5, x and z ±10 from the middle out; each `hellfish_netherrack` found is broken (with `mobGriefing` off: turned to netherrack) and frees two hellfish, one because the block went and one from the call, with a 1 in 2 chance to stop after each.
- Idle, with no target or path, it picks one of 6 neighbours each tick; if that is netherrack, 1 in 3 it hides: the block becomes `hellfish_netherrack` and the mob is gone, with a puff. It prefers to walk on netherrack.
- Drops nothing. It comes only from its block: no natural spawning, no spawn egg.
- Texture `assets/netherores/textures/mob/hellfish.png` (64x32) on the silverfish model.

### 2.6 World generation
`NetherOresWorldGenHandler#generateNether`, `WorldGenNetherOres`. In the Nether only, per chunk, veins at y 1 to 126 (uniform), replacing netherrack. The vein shape is 1.7.10's ore formula, not today's: the port has its own vein code (part ore_gen2, *Vein shape*), because `minecraft:ore` draws one ball fewer and places nothing at size 2. An ore generates only if a furnace or grinding recipe was found for it, that is, if some installed mod has its material; the port asks once, in `register`, through `RegistrationContext::mods()`.
Hellfish: 9 veins of 12 `hellfish_netherrack` per chunk, y 1 to 126, after the ores. Ores may replace it.

| Ore | Veins per chunk | Vein size |
|---|---|---|
| Coal | 8 | 16 |
| Diamond | 4 | 3 |
| Gold | 8 | 6 |
| Iron | 8 | 8 |
| Lapis | 6 | 6 |
| Redstone | 6 | 8 |
| Copper | 8 | 8 |
| Tin | 8 | 8 |
| Emerald | 3 | 2 |
| Silver | 6 | 4 |
| Lead | 6 | 6 |
| Uranium | 3 | 2 |
| Nikolite | 8 | 4 |
| Ruby | 6 | 3 |
| Peridot | 6 | 3 |
| Sapphire | 6 | 3 |
| Platinum | 1 | 3 |
| Nickel | 4 | 6 |
| Steel | 3 | 4 |
| Iridium | 1 | 2 |
| Osmium | 8 | 7 |
| Sulfur | 12 | 12 |
| Titanium | 3 | 2 |
| Mithril | 6 | 6 |
| Adamantium | 5 | 4 |
| Rutile | 3 | 4 |
| Tungsten | 8 | 8 |
| Amber | 5 | 6 |
| Tennantite | 8 | 8 |
| Salt | 5 | 5 |
| Saltpeter | 6 | 4 |
| Magnesium | 4 | 5 |

### 2.7 Settings
`NetherOresCore#loadConfig`, `Ores#loadConfig`. Defaults:
- Hazards: ExplosionPower 2, ExplosionProbability 75 (of 1000), ExplosionEnable, ExplosionChainReactEnable, FortuneExplosionEnable, AngryPigmenEnable and MobsAngerPigmen true, PigmenAggroRange 32, SilkyAngryPigmenEnable false, HellFish.MaxHealth 12.5 (at least 8), RequireSilkTouch true.
- Recipes: SmeltToOre true (false: smelt to the ingot, gem or dust instead), and one switch each for furnace, macerator, pulverizer, induction smelter and grinder, all true.
- Worldgen: OreGen true, ForceOreSpawn false, AllDimensionWorldGen false, OverrideNetherQuartz true. Hellfish: Enable true, EnableSpawningFromOre false, SpawningFromOreChance 1000 (of 10000), GroupsPerChunk 9, BlocksPerGroup 12, MinY 1, MaxY 127, Retrogen true.
- Per ore: MinY 1, MaxY 127, veins, size, Disable, Force, MiningLevel 2, Retrogen, output counts, name prefixes, DropCount, Exp, RequireSilkTouch.

### 2.8 Creative tab
`NOCreativeTab`: "Nether Ores", all 32 ores in order, icon Nether Diamond Ore (block 0, damage 1). The hellfish block is not in it (it is in vanilla's building blocks tab).

## 3. Blocks

### 3.1 The ores
`BlockNetherOres`, one block per `Ores` entry. Full cube, one 16x16 texture on every side (`assets/netherores/textures/blocks/<Name>.png`), no facing, no GUI. Hardness 5, blast resistance 0.6 in today's units (`setResistance(1)`), stone sounds, needs an iron pickaxe. Fire on top never goes out.

### 3.2 Hellfish netherrack
`BlockHellfish`. Looks like vanilla netherrack (`minecraft:block/netherrack`; the jar's `tile.netherores.hellfish.png` is not used by the code). Hardness 0.4, blast resistance 0.4, stone sounds. Drops nothing, Silk Touch included. Any removal, other than while its chunk generates, frees a hellfish. Fire on top never goes out.

## 4. Complete registry

33 blocks, no items of its own, 2 entities (`armed_ore`, `hellfish`), no block entities, no GUIs.
2.3.2B1 ids are names with a damage value; the 1.2.1 id is Tekkit's config (135; the mod's default is 140). Textures are in `assets/netherores/textures/blocks/`.

| Id | Name | 2.3.2B1 id:meta | 1.2.1 id:meta | Texture | Versions |
|---|---|---|---|---|---|
| `nether_coal_ore` | Nether Coal Ore | `netherores.ore.0:0` | `135:0` | `Coal.png` | both |
| `nether_diamond_ore` | Nether Diamond Ore | `netherores.ore.0:1` | `135:1` | `Diamond.png` | both |
| `nether_gold_ore` | Nether Gold Ore | `netherores.ore.0:2` | `135:2` | `Gold.png` | both |
| `nether_iron_ore` | Nether Iron Ore | `netherores.ore.0:3` | `135:3` | `Iron.png` | both |
| `nether_lapis_ore` | Nether Lapis Ore | `netherores.ore.0:4` | `135:4` | `Lapis.png` | both |
| `nether_redstone_ore` | Nether Redstone Ore | `netherores.ore.0:5` | `135:5` | `Redstone.png` | both |
| `nether_copper_ore` | Nether Copper Ore | `netherores.ore.0:6` | `135:6` | `Copper.png` | both |
| `nether_tin_ore` | Nether Tin Ore | `netherores.ore.0:7` | `135:7` | `Tin.png` | both |
| `nether_emerald_ore` | Nether Emerald Ore | `netherores.ore.0:8` | - | `Emerald.png` | 2.3.2B1 |
| `nether_silver_ore` | Nether Silver Ore | `netherores.ore.0:9` | - | `Silver.png` | 2.3.2B1 |
| `nether_lead_ore` | Nether Lead Ore | `netherores.ore.0:10` | - | `Lead.png` | 2.3.2B1 |
| `nether_uranium_ore` | Nether Uranium Ore | `netherores.ore.0:11` | - | `Uranium.png` | 2.3.2B1 |
| `nether_nikolite_ore` | Nether Nikolite Ore | `netherores.ore.0:12` | - | `Nikolite.png` | 2.3.2B1 |
| `nether_ruby_ore` | Nether Ruby Ore | `netherores.ore.0:13` | - | `Ruby.png` | 2.3.2B1 |
| `nether_peridot_ore` | Nether Peridot Ore | `netherores.ore.0:14` | - | `Peridot.png` | 2.3.2B1 |
| `nether_sapphire_ore` | Nether Sapphire Ore | `netherores.ore.0:15` | - | `Sapphire.png` | 2.3.2B1 |
| `nether_platinum_ore` | Nether Platinum Ore | `netherores.ore.1:0` | - | `Platinum.png` | 2.3.2B1 |
| `nether_nickel_ore` | Nether Ferrous Ore | `netherores.ore.1:1` | - | `Nickel.png` | 2.3.2B1 |
| `nether_steel_ore` | Nether Pig Iron Ore | `netherores.ore.1:2` | - | `Steel.png` | 2.3.2B1 |
| `nether_iridium_ore` | Nether Iridium Ore | `netherores.ore.1:3` | - | `Iridium.png` | 2.3.2B1 |
| `nether_osmium_ore` | Nether Osmium Ore | `netherores.ore.1:4` | - | `Osmium.png` | 2.3.2B1 |
| `nether_sulfur_ore` | Nether Sulfur Ore | `netherores.ore.1:5` | - | `Sulfur.png` | 2.3.2B1 |
| `nether_titanium_ore` | Nether Titanium Ore | `netherores.ore.1:6` | - | `Titanium.png` | 2.3.2B1 |
| `nether_mithril_ore` | Nether Mithril Ore | `netherores.ore.1:7` | - | `Mithril.png` | 2.3.2B1 |
| `nether_adamantium_ore` | Nether Adamantium Ore | `netherores.ore.1:8` | - | `Adamantium.png` | 2.3.2B1 |
| `nether_rutile_ore` | Nether Rutile Ore | `netherores.ore.1:9` | - | `Rutile.png` | 2.3.2B1 |
| `nether_tungsten_ore` | Nether Tungsten Ore | `netherores.ore.1:10` | - | `Tungsten.png` | 2.3.2B1 |
| `nether_amber_ore` | Nether Amber Ore | `netherores.ore.1:11` | - | `Amber.png` | 2.3.2B1 |
| `nether_tennantite_ore` | Nether Tennantite Ore | `netherores.ore.1:12` | - | `Tennantite.png` | 2.3.2B1 |
| `nether_salt_ore` | Nether Salt Ore | `netherores.ore.1:13` | - | `Salt.png` | 2.3.2B1 |
| `nether_saltpeter_ore` | Nether Saltpeter Ore | `netherores.ore.1:14` | - | `Saltpeter.png` | 2.3.2B1 |
| `nether_magnesium_ore` | Nether Magnesium Ore | `netherores.ore.1:15` | - | `Magnesium.png` | 2.3.2B1 |
| `hellfish_netherrack` | shown as Netherrack (Q3) | `netherOresBlockHellfish:0` | - | vanilla netherrack | 2.3.2B1 |

| Entity | Original name | Tracking range, interval | Class |
|---|---|---|---|
| `armed_ore` | `ArmedOre` (0) | 80, 5 | `EntityArmedOre` |
| `hellfish` | `netherOresHellfish` (1), "Hellfish" | 160, 5 | `EntityHellfish` |

- The names Ferrous (nickel) and Pig Iron (steel) are the original's.
- `nether_gold_ore` is not `minecraft:nether_gold_ore`: that one drops nuggets and has no hazards.
- **Tags**: the original registers `oreNether<Name>`, never `ore<Name>`. Use `c:ores/nether_<name>`, not `c:ores/<name>`: in the normal tag other mods' ore recipes would take them. Also `minecraft:mineable/pickaxe`, `minecraft:needs_iron_tool`, `minecraft:infiniburn_overworld` (the Nether's and the End's include it).

## 5. Recipes

No crafting recipes. All are made at start-up from the ore dictionary (`NetherOresCore#postInit`, `registerOreDict*`; `Ores#registerSmelting`, `#registerPulverizing`). An ore whose material no installed mod has gets no recipe.

- **Furnace**: 1 nether ore gives 2 of the normal ore, 1.0 experience. With no normal ore, 2 of `<prefix><Name>` (steel: 2 steel ingots).
- **Induction smelter** (`thermal_rustpansion:induction_smelter`), n = 2: ore + sand gives n, 10% rich slag, 3200 RF; ore + rich slag gives 3, slag 100%, 7200 RF.
- **Pulverizer** (`thermal_rustpansion:pulverizer`): the Grind count of the Grind item, 15% netherrack, 3200 RF.
- **Macerator** (`inrustrialcraft_2:macerator`): the same item and count.
- **Grindstone** (`applied_energistics` grinder): the same item and count, twice the turns of the normal ore's recipe, or 16.

The Drop columns are for mining without Silk Touch (section 2.3); names such as `gemRuby` are ore dictionary names. The prefixes are the string arguments in `Ores.java`; `make java-outline` blanks string literals, so read them with `make java-show`.

| Ore | Furnace result in the port | Furnace count | Grind item | Grind count | Drop | Drop count D | Exp X |
|---|---|---|---|---|---|---|---|
| Coal | minecraft:coal_ore | 2 | `dustCoal`, else `crystallineCoal`, else coal | 5 | coal | 1 to 2 | 1 |
| Diamond | minecraft:diamond_ore | 2 | `dustDiamond`, else `gemDiamond` | 5 | gemDiamond | 1 to 2 | 3 |
| Gold | minecraft:gold_ore | 2 | `dustGold`, else `crystallineGold` | 4 | itself | 1 | - |
| Iron | minecraft:iron_ore | 2 | `dustIron`, else `crystallineIron` | 4 | itself | 1 | - |
| Lapis | minecraft:lapis_ore | 2 | `dustLapis`, else `gemLapis` | 24 | gemLapis | 1 to 16 | 2 |
| Redstone | minecraft:redstone_ore | 2 | `dustRedstone`, else `dustRedstone` | 21 | dustRedstone | 1 to 6 | 2 |
| Copper | minecraft:copper_ore | 2 | `dustCopper`, else `crystallineCopper` | 4 | itself | 1 | - |
| Tin | thermal_rustpansion:tin_ore, inrustrialcraft_2:tin_ore, rustpower_2:ore_tin | 2 | `dustTin`, else `crystallineTin` | 4 | itself | 1 | - |
| Emerald | minecraft:emerald_ore | 2 | `dustEmerald`, else `gemEmerald` | 5 | gemEmerald | 1 to 2 | 3 |
| Silver | thermal_rustpansion:silver_ore, rustpower_2:ore_silver | 2 | `dustSilver`, else `crystallineSilver` | 4 | itself | 1 | - |
| Lead | thermal_rustpansion:lead_ore | 2 | `dustLead`, else `crystallineLead` | 4 | itself | 1 | - |
| Uranium | inrustrialcraft_2:uranium_ore | 2 | `dustUranium`, else `crushedUranium` | 4 | ingotUranium | 1 | - |
| Nikolite | rustpower_2:ore_nikolite | 2 | `dustNikolite`, else `dustNikolite` | 21 | dustNikolite | 1 to 7 | 2 |
| Ruby | rustpower_2:ore_ruby | 2 | `dustRuby`, else `gemRuby` | 5 | gemRuby | 1 to 2 | 3 |
| Peridot | rustpower_2:ore_green_sapphire (Q5) | 2 | `dustPeridot`, else `gemPeridot` | 5 | gemPeridot | 1 to 2 | 3 |
| Sapphire | rustpower_2:ore_sapphire | 2 | `dustSapphire`, else `gemSapphire` | 5 | gemSapphire | 1 to 2 | 3 |
| Platinum | thermal_rustpansion:platinum_ore | 2 | `dustPlatinum`, else `crystallinePlatinum` | 4 | itself | 1 | - |
| Nickel | thermal_rustpansion:nickel_ore | 2 | `dustNickel`, else `crystallineNickel` | 4 | itself | 1 | - |
| Steel | railcraft:steel_ingot (no ore exists) | 2 | `dustSteel`, else `crystallineSteel` | 4 | itself | 1 | - |
| Iridium | inrustrialcraft_2:iridium_ore (Q5) | 2 | `dustIridium`, else `dropIridium` | 4 | ingotIridium | 1 | - |
| Osmium | none: no ported mod has it | 2 | `dustOsmium`, else `crystallineOsmium` | 4 | itself | 1 | - |
| Sulfur | railcraft:sulfur_ore, thermal_rustpansion:sulfur_dust | 2 | `dustSulfur`, else `crystalSulfur` | 24 | dustSulfur | 1 to 8 | 1 |
| Titanium | none: no ported mod has it | 2 | `dustTitanium`, else `crystallineTitanium` | 4 | itself | 1 | - |
| Mithril | thermal_rustpansion:mithril_ore | 2 | `dustMithril`, else `crystallineMithril` | 4 | itself | 1 | - |
| Adamantium | none: no ported mod has it | 2 | `dustAdamantium`, else `crystallineAdamantium` | 4 | itself | 1 | - |
| Rutile | none: no ported mod has it | 2 | `dustRutile`, else `crystallineRutile` | 4 | itself | 1 | - |
| Tungsten | rustpower_2:ore_tungsten | 2 | `dustTungsten`, else `crystallineTungsten` | 4 | itself | 1 | - |
| Amber | none: no ported mod has it | 2 | `dustAmber`, else `gemAmber` | 5 | gemAmber | 1 to 2 | 2 |
| Tennantite | none: no ported mod has it | 2 | `dustTennantite`, else `crystallineTennantite` | 4 | itself | 1 | - |
| Salt | none: no ported mod has it | 2 | `dustSalt`, else `foodSalt` | 12 | foodSalt | 1 to 4 | 1 |
| Saltpeter | railcraft:saltpeter_ore, thermal_rustpansion:niter_dust | 2 | `dustSaltpeter`, else `crystalSaltpeter` | 10 | dustSaltpeter | 1 to 3 | 1 |
| Magnesium | none: no ported mod has it | 2 | `dustMagnesium`, else `crushedMagnesium` | 8 | ingotMagnesium | 1 | - |

Where several mods have the ore, the first installed in the order given (the original took the first registered). Every recipe that names another mod's item loads only with that mod.

## 6. Hazards

- Mining an ore can blow up its neighbours (power 2, with fire), and those can set off more.
- The explosions break blocks and light fires whatever `mobGriefing` says.
- Zombified piglins within 32 blocks attack the miner.
- Quarries and other machines set off explosions and anger too: kept.
- Breaking plain-looking netherrack can free a hellfish; hurting one calls more, which break the blocks they come from.

## 7. Hooks needed

`mod_api::Hooks` (Horizon 26.4.1), in `mods/<mod>/hooks`; declarations in `horizon/crates/horizon-mod-vocab/src/hooks/` and `.../src/host/`. No native mixins.

| mod_api | Feature |
|---|---|
| `on_destroyed_by_player` (block part) | the tool: Silk Touch and Fortune, before the block goes; must leave its answer `None` |
| `player_destroyed_block` | player break: arm neighbours, Fortune's extra checks, anger |
| `on_block_exploded` (block part) | chain reaction, and no anger for that block |
| `block_changed` | breaks by no player; hellfish freed on any removal |
| `level_tick_post`, `level_unload`, `server_tick` | works its level's queue (what a hook could not write); drops it; forgets the noted positions |
| `block_drops` | the item of another mod in place of the ore block |
| `exp_drop` (block part) | experience |
| `declare_general_entity`, `entity_part_with_state`, `general_entity_tick` | `armed_ore`: fuse, smoke, explosion |
| content `entity_type` with `minecraft:silverfish` as `template`, `entity_part_with_state`, `general_entity_tick` | `hellfish`: random attributes, calling and hiding |
| `entity_join_level` | hellfish: starts its notes |
| `living_damage_post` | hellfish: notes the hurt one and its burning victim; the next tick acts |
| `entity_invulnerability_check` | hellfish: fire immune |
| `register_entity_renderers` | hellfish model and texture; armed ore draws nothing |
| `register_feature_type`, `RegistrationContext::mods()` | the ore and hellfish veins; only ores whose material is installed |
| `attach_block_part`, `attach_block_part_tag` | the ores, nether quartz ore and `rusty_nether_ores:acts_as_nether_ore` |

Host calls: `level_spawn_entity`, `level_explode`, `level_play_sound`, `level_send_particles`, `level_set_block`, `level_destroy_block`, `level_random`, `entity_discard`, `entity_clear_fire`, `entity_set_remaining_fire_ticks`, `living_set_attribute_base`, `mob_set_target`, `mob_target`, `mob_is_done`, `mob_remove_goal`, `mob_add_goal`.

- Data, not hooks: endless fire is the tag `minecraft:infiniburn_overworld`; the drop formula of the five vanilla-material ores is a loot table (part blocks2, *Drop formula as data*).
- World generation is our own feature types, placed by a biome modifier for `#minecraft:is_nether`; `minecraft:ore` does not fit (2.6). Biome modifiers do not read load conditions, so the check for installed mods is in `register`.
- A hook whose level is read-only queues its work for the next server tick. World generation's writes are not heard, which replaces the original's `ServerProxy#isChunkPopulating` guard.
- Spawn placements are not needed: the hellfish has no natural spawning.
- Who writes `lib.rs`: part other2, *Hook wiring*.
- Missing in the API: a call for a zombified piglin's anger timer (`mob_set_target` is used; check in game that it holds), fire immunity and a texture in entity type files, and a walking preference (left out).

## 8. Uses from rekkit_core

None of energy, tanks, grids, side config, multiblocks or frequencies. Nothing new is needed in the core.

## 9. Decisions

Settled by the conductor on 2026-12-27; Q1 is still a person's.

- **Q1, open**: the licence. Neither archive states one; a person settles it before any release with the original's art.
- **Q2**: other mods' machine recipes stay out of this port: their tables are compiled into them. Furnace recipes ship as data. The interface is a follow-up.
- **Q3**: the hellfish block shows "Netherrack".
- **Q4**: keep the original code's behaviour: no anger from explosions. Breaks by machines always anger; the per-thread flag that sometimes skips it is a bug, not ported.
- **Q5**: match both names: peridot is also RustPower 2's green sapphire, iridium also InrustrialCraft 2's iridium ore.
- **Q6**: hellfish speed is `sqrt(0.1 * old)`. 1.7.10's old AI moves at 0.1 times the attribute, today's at its square (the silverfish: 0.6 then, 0.25 now). The first try, 0.41 in proportion to the silverfish's, was 1.75 times too fast in game.
- **Q7**: register all 32 ores; generate only those whose material is installed.
- **Q8**: settings are constants at the original's defaults. No retrogen in this version.
- **Mod id**: built as `rusty_nether_ores`; `make rename-mod` applies `rusty_nether_ores` when the mod is complete.

<!-- parts:begin (make spec-merge writes this; edit the part files) -->
## Part details

### blocks

# Blocks (1.2.1)

### Older ore block
1.2.1's `BlockNetherOres` has nothing 2.3.2B1 lacks: the same 8 first ores with one id and a meta, hardness 5 and resistance 1. It armed a neighbour by setting meta bit 8 and a 75 tick block update, and could only hit the 8 corner neighbours; 2.3.2B1's armed ore entity replaces that. Everything is written up in part blocks2.

### blocks2

# Blocks (2.3.2B1)

### Ore block class
`BlockNetherOres` (constructor; index 0 holds ores 0 to 15, index 1 the rest). 32 ores, one behaviour: netherrack material, hardness 5, blast resistance 0.6 (`setResistance(1)` is stored as 3 and divided by 5), stone sounds. It has no block entity, redstone, light or facing. In the port: 32 blocks from one table (id, texture, D, X, drop item).

### Ore break order
What happens, by how the ore goes (`BlockNetherOres#removedByPlayer`, `#func_149749_a` (breakBlock), `#onBlockExploded`):

| The ore goes by | Arm the neighbours | Anger |
|---|---|---|
| Player, no Silk Touch | once, plus `random(0..fortune-1)` more times when Fortune is above 0 | on the miner |
| Player, Silk Touch | no (Silk Touch and Fortune exclude each other) | no |
| Explosion | once | no |
| Anything else (command, piston, quarry) | once | with no target |

- A creative player's break counts as a player's: `removedByPlayer` runs for it too.
- The arming check looks at the neighbours only, never at the block that went. The fuse sound plays at the block that went, once per neighbour armed.
- The per-thread flags `explode` and `willAnger` only tell the three cases apart. `willAnger` stays true on a thread after an explosion, which silences later machine breaks: a bug, not ported (decision Q4).

### Anger without a target
`BlockNetherOres#angerPigmen(World...)` passes no player to the piglin's `becomeAngryAt`. In Minecraft 1.7.10 that starts the anger timer (400 to 799 ticks) with no target, and an angry piglin then looks for the nearest player it can see within 16 blocks. (From vanilla 1.7.10, which is not in our decompiled archives.) Today's zombified piglin does not look for one by itself, so the port gives each piglin in the box the nearest player within 16 blocks of it, if it can see one.

### Drop formula as data
`BlockNetherOres#quantityDropped`: `k = random(0..fortune) + 1`, count = `random(0..D*k-1) + k`. This is a loot table with no code: for Fortune level L, L+1 entries of equal weight, entry k (1 to L+1) with `set_count` uniform k to `k + D*k - 1`. Conditions on the entries choose the level, so 1 + 2 + 3 + 4 = 10 entries cover no Fortune to Fortune III (III also serves higher levels), and one more gives the block for Silk Touch. An explosion drops each item with a chance of 1 / power (`explosion_decay`), as the original's did.

### Drop items from other mods
`Ores#setDropItem`: the drop is an item only if some mod has it. Coal, diamond, lapis, redstone and emerald always do. The rest, by the first item that exists:

| Ore | Item | D | X |
|---|---|---|---|
| Nikolite | `rustpower_2:nikolite` | 7 | 2 |
| Ruby | `rustpower_2:ruby` | 2 | 3 |
| Peridot | `rustpower_2:green_sapphire` | 2 | 3 |
| Sapphire | `rustpower_2:sapphire` | 2 | 3 |
| Sulfur | `railcraft:sulfur`, `thermal_rustpansion:sulfur_dust` | 8 | 1 |
| Saltpeter | `railcraft:saltpeter`, `thermal_rustpansion:niter_dust` | 3 | 1 |
| Uranium | `inrustrialcraft_2:refined_uranium` (its `ingotUranium`) | 1 | - |
| Iridium, Magnesium (ingots), Amber, Salt | no ported mod has it: the ore block | 1, 1, 2, 4 | -, -, 2, 1 |

A loot table cannot fall back to the block when the item is missing, so these ores' tables drop the block and a `block_drops` hook swaps the item in. Port decisions: with two suppliers installed the order above wins (the original took whichever registered first), and in an explosion the whole count survives or not with the one block (the original rolled each item; the average is the same).

### Experience ranges
`BlockNetherOres#getExpDrop`, for ores with D above 1 whose drop is an item: X = 1 gives 1 to 3; X = 2 gives 2 to 5 plus 0 to 1 (2 to 6); X = 3 gives 3 to 7 plus 0 to 2 (3 to 9). Both parts are uniform draws, added.

### Override block
`BlockNetherOverrideOre`: 63 methods, nearly all handing on to the block it wraps. Only `removedByPlayer`, `func_149749_a`, `onBlockExploded` and `isFireSource` add anything, and they repeat `BlockNetherOres`. Drops, experience, light, hardness and look stay the wrapped block's. In the port nothing is wrapped: the ore behaviour asks "is it one of our ores, or in `rusty_nether_ores:acts_as_nether_ore`", and that tag holds `minecraft:nether_quartz_ore`.

### Endless fire
`isFireSource` is true for the top face, in every dimension, for the ores, the overridden blocks and `BlockHellfish`. Data alone does it: put them in `minecraft:infiniburn_overworld`, which the Nether's and the End's tags include. No `is_fire_source` hook is needed.

### Hellfish block
`BlockHellfish`: netherrack with hardness 0.4 (blast resistance 0.4) and stone sounds. It drops nothing and cannot be silk-touched (`func_149700_E` is false). `spawnHellfish` runs on every removal, explosions included: the hellfish appears at x + 0.5, y, z + 0.5 with yaw and pitch 0, and the spawn puff. Not while the chunk generates. Ore veins may replace it as they do netherrack (`isReplaceableOreGen`).

### entities

### Armed ore entity
`EntityArmedOre#func_70071_h_`, `#explode`. Size 0, no collision or picking, no gravity or movement: it stays at the block's centre. Tracking range 80, every 5 ticks.
- Fuse 80, `fuse-- <= 0`: it explodes on its 81st tick, and is gone whether it explodes or not.
- It explodes only if the block at its position is still the block it was made for: power 2, fire, blocks broken, no source entity. It ignores `mobGriefing`.
- Smoke each tick at its y + 0.5 (the top of the block) while that block is there.
- Saves `Fuse` (byte) and `STarget` (block id). With no target it never explodes.

### Armed ore on Horizon
Spawning, ticking and exploding are all in the mod API:
- `Registrar::declare_general_entity("armed_ore", GeneralEntityCategory::Misc, 0.0, 0.0, GeneralSavePolicy::Save, true, 5, 5, 1, &[])`: 5 chunks is the original's 80 blocks. Pickable and collidable are off by default.
- `Registrar::entity_part_with_state("rusty_nether_ores:armed_ore", part)`: the state (`EntityPartState`, an `AttachmentType` with a codec) is the fuse and the target block id. The part's `general_entity_tick` has a `ServerHost`.
- Spawner (the hazards ticket): `level_spawn_entity(level, "rusty_nether_ores:armed_ore", centre, &EntitySpawn::new(SpawnBody::General))`, then the state on the returned handle in the same call.
- Explosion: `level_explode(level, None, pos, 2.0, true, ExplosionInteraction::Block, ExplosionSettings::default())`. `Block` ignores `mobGriefing`; `Mob` would not.
- Smoke: `level_send_particles` from the tick, count 1, no spread. Removal: `entity_discard`.
- `register_entity_renderers`: a renderer for the type that draws nothing.

### Hellfish entity
`EntityHellfish`, on the silverfish. Tracking range 160.
- Health 12.5. Rolled per mob: speed 0.925 to 1.025, attack damage 1.5 to 2.5, knockback resistance 0 to 1. Fire immune, step height 1.
- `#func_70652_k`: before each hit, also one that is blocked, the victim burns for 3 seconds.
- The 1.7.10 silverfish it extends looks for players within 8 blocks (from vanilla, which is not in our archives).

### Hellfish calling and hiding
`EntityHellfish#func_70626_be`, each tick. It first runs the silverfish's own turn (`super.func_70626_be`, vanilla, not in our archives) with the countdown saved and put back, so **a hellfish also does what a silverfish does with stone**: idle, it hides in stone it can infest, and hurt, it frees silverfish from infested blocks around it. Then its own part, in this order:
- **Calling**: 20 ticks after a hit by an entity or by magic (a hit during the count does not restart it), it goes through y, then x, then z offsets in the order 0, 1, -1, 2, -2 up to 5, 10, 10. Each `hellfish_netherrack` found is broken without drops (`mobGriefing` off: set to netherrack), then a 1 in 2 chance stops the search.
- **Two come out of each called block**: removing it frees one (`BlockHellfish#func_149749_a`) and the call spawns another.
- **Hiding**: with no target and no path it looks at one of its 6 neighbours, at random, of the block at its y + 0.5. If that is netherrack, 1 in 3: the block becomes `hellfish_netherrack` with no block update, the mob puffs and is gone. Otherwise it picks a new place to walk to. `mobGriefing` does not matter here.
- With a target but no path to it, it forgets the target. The port waits 20 ticks and never does so within 2 blocks: Horizon's path is also done for a moment when it reaches its target.
- `#func_70783_a`: it prefers to walk on netherrack.

### Hellfish on Horizon
- Content file `data/rusty_nether_ores/horizon/entity_type/hellfish.json`: `template` `minecraft:silverfish`; `attributes` `minecraft:max_health` 12.5, `minecraft:movement_speed` 0.312 (Q6), `minecraft:attack_damage` 2, `minecraft:step_height` 1, `minecraft:follow_range` 8. Tracking is the template's: a file cannot set it.
- Rolls on the first tick, once, kept in the part's state: `living_set_attribute_base` for speed (`sqrt(0.1 * old)` of the original's 0.925 to 1.025, so 0.304 to 0.320), attack damage and knockback resistance. `finalize_spawn` does not run on every spawn path.
- Keep the template's `SilverfishWakeUpFriendsGoal` and `SilverfishMergeWithStoneGoal`: they are the silverfish's own turn above, at today's vanilla rates, and the second is also its stroll.
- Calling and hiding: the part's `general_entity_tick` (after the template's own tick), with `level_set_block`, `level_destroy_block`, `level_random`, `mob_target`, `mob_is_done`, `entity_discard`.
- `living_damage_post` cannot write to the level. It notes the hurt hellfish and the burning victim; the next tick starts the count, and burns the victim with `entity_set_remaining_fire_ticks` (60, if it has less).
- **Fire immunity is not in the entity type file.** `entity_invulnerability_check` sets `invulnerable` for damage in `#minecraft:is_fire`, and the tick calls `entity_clear_fire`.
- No call for the walking preference (`getWalkTargetValue`): left out.
- Texture: an entity type file has no texture key. `register_entity_renderers` replaces the template's model, so the renderer builds the silverfish model (vanilla's `SilverfishModel`: 7 body segments and 3 scale layers, with its wriggle) as a `ModelPart` tree and draws it with `model_part` and the original 64x32 `hellfish.png`.

### items

# Items (1.2.1)

### Older ore item
1.2.1's `ItemNetherOre` is the block item of the 8 first ores (damage 0 to 7, names `itemNetherCoal` to `itemNetherTin`). 2.3.2B1 has everything it does: see part items2.

### items2

# Items (2.3.2B1)

### Ore block items
`ItemBlockNetherOre`: the ores' block items, no behaviour of their own. Stack size 64, no durability, no use. The name key is `tile.netherores.ore.<ore>`; the port's lang keys are `block.rusty_nether_ores.nether_<ore>_ore`. `func_150895_a` lists the ores in the creative tab in the order of `Ores`, 0 to 31. The mod has no other items.

### ore_gen

### World generation in 1.2.1
`NetherOresCore#generateNether`, `WorldGenNetherOres` of 1.2.1. Replaced by 2.3.2B1's; for the record only, nothing here is ported. Veins per chunk, size, y below: coal 24, 12, 128; diamond 3, 8, 32; gold 4, 10, 96; iron 8, 14, 96; lapis 6, 3, 128; redstone 8, 9, 96; copper and tin 8, 14, 96, only when another mod has them. It replaced netherrack only.

### ore_gen2

### What generates
`NetherOresWorldGenHandler#generateNether`. In the Nether, per chunk: all 32 ores in registry order, each with its veins (counts and sizes in section 2.6), then 9 hellfish veins of 12. Each vein starts at a random x and z of the chunk and y 1 to 126. Ores replace netherrack and hellfish netherrack, nothing else (`BlockHellfish#isReplaceableOreGen`); other netherrack-like blocks such as basalt stay.

An ore generates only if its material is installed (Q7). In the port that is one of these mods:

| Ores | Generate with |
|---|---|
| Coal, Diamond, Gold, Iron, Lapis, Redstone, Copper, Emerald | always |
| Tin, Silver | thermal_rustpansion, inrustrialcraft_2 or rustpower_2 |
| Lead, Platinum, Nickel, Mithril | thermal_rustpansion |
| Uranium, Iridium | inrustrialcraft_2 |
| Nikolite, Ruby, Peridot, Sapphire, Tungsten | rustpower_2 |
| Steel | railcraft |
| Sulfur, Saltpeter | railcraft or thermal_rustpansion |
| Osmium, Titanium, Adamantium, Rutile, Amber, Tennantite, Salt, Magnesium | never: no ported mod has the material |

### Vein shape
`WorldGenNetherOres#func_76484_a`: Minecraft 1.7.10's ore vein, plus two rules for small ones. Size 1 grows to 2 when the first end is higher than the second; then size 2 grows to 3 when the angle is above a quarter turn, which is half the time.

**`minecraft:ore` is not the same.** The original draws size + 1 balls along the vein (`var20 <= var6`); today's feature draws size. Blocks per vein, from a simulation of 20,000 veins each:

| Size | Original | `minecraft:ore` |
|---|---|---|
| 2 | 0.23 | 0 |
| 3 | 0.46 | 0.45 |
| 4 | 2.41 | 2.00 |
| 5 | 3.63 | 3.14 |
| 6 | 4.41 | 4.08 |
| 8 | 5.80 | 5.70 |
| 12 | 11.96 | 11.60 |
| 16 | 20.08 | 19.59 |

So `minecraft:ore` would never place emerald, uranium, iridium or titanium. The port has its own vein code.

### World generation on Horizon
- `Registrar::register_feature_type` (`horizon/crates/horizon-mod-vocab/src/parts/features.rs`; trait `FeatureType` in `src/world/feature_type.rs`; guide `horizon/docs/modding/src/how-to/world/feature-types.md`). It is native only, which our hooks are.
- Two types with no config, `rusty_nether_ores:ore_veins` and `rusty_nether_ores:hellfish_veins`, each doing a whole chunk from the origin's x and z (it ignores the origin's y). The original's + 8 offset is dropped: today's chunk origin already accounts for it.
- Data: a `worldgen/feature` and a `worldgen/placed_feature` (empty `placement`) for each, and one `neoforge/biome_modifier` (`neoforge:add_features`, `#minecraft:is_nether`, step `top_layer_modification`, ores first).
- Which mods are installed: `RegistrationContext::mods().get(id)` in `register`, kept in the feature type. Biome modifiers do not read `neoforge:conditions`.
- Draw only from `FeatureContext::random`, and write only where `ensure_can_write` allows.

### other

### Registrations in 1.2.1
`mod_NetherOres#load`, `NetherOresCore#init`, `OreHandler#registerOre`. One block with 8 ores (damage 0 to 7), its item, 8 names, 8 ore dictionary names (`oreNether<Name>`), the Nether generator, 6 settings (block id, ExplosionPower 2, ExplosionChances 3, the furnace and macerator switches), one network channel. No entities, block entities, GUIs, keys or commands. All of it is in 2.3.2B1 in a newer form, which wins:
- **Recipes**: furnace 1 to 1 (coal, diamond, gold ore, iron ore; lapis 8, redstone 6; copper and tin 1 of the first ore registered) and macerator 2 to 8. Replaced by section 5's.
- **Pickaxe levels**: 1 (stone) for coal, iron, copper and tin, 2 (iron) for the rest. 2.3.2B1 asks 2 for all.
- **Packet** on channel `mod_NetherOres` (three ints: x, y, z): the client plays the fuse sound there. The port's `level_play_sound` reaches the clients itself: no packet.

### other2

### Registrations in 2.3.2B1
`NetherOresCore#preInit`, `#load`, `#postInit`, `#loadComplete`, `Ores#load`. Registered against outlined:

| Kind | In the Java | In the outline |
|---|---|---|
| Blocks | 2 ore blocks of 16 ores, 1 hellfish block | 33 blocks |
| Overridden blocks | nether quartz ore, any in `Overrides` or sent by `registerOverrideOre` | `nether_quartz_override`, `override_ores` |
| Items | block items only | none of its own |
| Entities, renderers | 2, 2 | 2 entities |
| Generators | 1, placing ores and hellfish | `nether_ore_worldgen`, `hellfish_worldgen` |
| Recipes | 5 kinds, for each ore; no crafting | `ore_processing` |
| Settings | 29, 15 more per ore, the `Overrides` list | `config` |
| Creative tabs | 1 | `creative_tab` |
| Block entities, GUIs, packets, keys, commands, sounds, achievements | none | none |

Not ported: the update checker (`UpdateManager`), the alias names of `registerCustomItemStack`, retrogen (Q8), and the chunk populating events (`ServerProxy`), since world generation's writes fire no hook. `OreRegisterEvent` only adds recipes for materials registered late: load conditions do that.

### Settings in the port
Constants in `hooks/src/settings.rs`, no config file (Q8): explosion power 2.0, explosion chance 75 in 1000, piglin range 32, hellfish health 12.5, 9 hellfish veins of 12, y 1 to 126 for every vein (the original's MaxY 127 is exclusive). A switch that is on by default is simply what the code does; one that is off (Silk Touch anger, hellfish from ores, all dimensions, forced ores) is not written. Per-ore numbers stay in the table that uses them (`worldgen.rs`, `drops.rs`).

`settings::register(r, ctx)` also keeps the ids of the installed mods, from `RegistrationContext::mods()`, and `settings::installed(id)` answers from them.

### Hook wiring
`hooks/src/lib.rs` is written once, by the ticket `entities-armed-ore`; every other hook ticket comes after it and fills only its own module. Beside `register`, `lib.rs` hands these hooks on, each to a function of the same name and arguments, empty until its ticket:

| Hook | Module |
|---|---|
| `block_drops` | `drops` |
| `player_destroyed_block`, `block_changed`, `level_tick_post` (works its level's queue), `level_unload` (drops it), `server_tick` (clears the notes) | `hazards` |
| `entity_join_level`, `living_damage_post`, `entity_invulnerability_check` | `hellfish` |
| `register_entity_renderers` | `armed_ore`, then `hellfish` |

Block and entity part hooks (`exp_drop`, `on_destroyed_by_player`, `on_block_exploded`, `general_entity_tick`) and the feature types are attached in each module's own `register`, so they need nothing in `lib.rs`.

### Furnace recipe files
`Ores#registerSmelting`. Data only (Q2): `data/rusty_nether_ores/recipe/<ore>_from_smelting_<mod>.json`, `minecraft:smelting`, ingredient `rusty_nether_ores:nether_<ore>_ore`, result count 2, experience 1.0, cookingtime 200. No blasting recipe: the original has none.
- **Always** (8 files, no condition): coal, diamond, gold, iron, lapis, redstone, copper, emerald to `minecraft:<name>_ore`.
- **One mod** (condition `neoforge:mod_loaded` of the result's mod): lead, platinum, nickel, mithril to `thermal_rustpansion:<name>_ore`; uranium, iridium to `inrustrialcraft_2:<name>_ore`; nikolite, ruby, sapphire, tungsten to `rustpower_2:ore_<name>`; peridot to `rustpower_2:ore_green_sapphire`; steel to `railcraft:steel_ingot`.
- **First installed in this order**: tin: `thermal_rustpansion:tin_ore`, `inrustrialcraft_2:tin_ore`, `rustpower_2:ore_tin`; silver: `thermal_rustpansion:silver_ore`, `rustpower_2:ore_silver`; sulfur: `railcraft:sulfur_ore`, `thermal_rustpansion:sulfur_dust`; saltpeter: `railcraft:saltpeter_ore`, `thermal_rustpansion:niter_dust` (its `dustSaltpeter`). One file each; a later one also has `{"type": "neoforge:not", "value": {"type": "neoforge:mod_loaded", "modid": "<earlier>"}}` for every earlier mod, so exactly one loads. The two dusts are the original's fallback when no mod has the ore (`<prefix><Name>`).
- **No file**: osmium, titanium, adamantium, rutile, amber, tennantite, salt, magnesium.

29 files. Conditions: `horizon/docs/modding/src/how-to/items/conditional-data.md`.
<!-- parts:end -->
