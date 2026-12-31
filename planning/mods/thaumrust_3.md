# Thaumcraft 3 (ThaumRust 3) - Specification

## 1. Overview

| | |
|---|---|
| Mod | Thaumcraft 3.0.3, Minecraft 1.4.7 (`mcmod.info`) |
| Pack and archive | Direwolf20 1.4.7, `assets/direwolf20/mods/Thaumcraft.zip` (a client build) |
| Decompiled | `assets/decompiled/Thaumcraft` (367 files; obfuscated vanilla names) |
| Author | Azanor. Credits: Dan Scott, Lorc, bonemouse, Scott Killen, chicken_bones |
| Licence | none stated in `mcmod.info`; see Open questions |
| Port | id `thaumrust_3`, name ThaumRust 3 |

**Scope: 1.4.7 only.** Thaumcraft 4 (4.2.3.5, Minecraft 1.7.10, in Agrarian Skies 2) is out of scope by the person's decision of 2026-12-27. Nothing here comes from it, and there is no merged version.

This is the map: what exists and where. Behaviour is written by the later passes. Where a line says "confirm", the registry classes did not settle it.

## 2. Systems

All classes are under `thaumcraft/`. This pass read the registries, `WandManager` and the world generator; other behaviour below is taken from class and method names, and the later passes confirm it.

### Aura nodes and vis

invisible points, each with a level, a base level, a type (normal, pure, dark, unstable), a lock and its flux. They exchange vis with neighbours, can be moved, and are what wands and machines draw from. One twentieth of a dimension's nodes update per tick, loaded chunks only. **Port rule (planning/classic-bug-policy.md, section 15):** a depleted node regenerates very slowly toward its base level; mark it as a deliberate change.

Classes: `AuraManager, AuraNode, AuraWorldTicker, AuraCalculationThread, AuraUpdateThread, SaveManager, NodeIdStorage`.

### Flux and flux events

waste aspects pile up in the nearest node, at most 100 of each, and set off minor, moderate and major events by aspect (lightning, fire, poison, wisps, giants, growth). Kept as the original has it.

Classes: `AuraManager#addFluxToClosest, #addRandomFlux, #spawnMinorFluxEvent, #spawnModerateFluxEvent, #spawnMajorFluxEvent, AuraCalculationThread#checkFlux, BlockFluxGoo`.

### Aspects

48 aspects (plus UNKNOWN), each with an id, colour, element and an aggressive flag; items, blocks and biomes carry amounts of them.

Classes: `EnumTag, ObjectTags, Config#initTags, ThaumcraftApi#registerObjectTag, ThaumcraftCraftingManager`.

### Research and the Thaumonomicon

85 research pages. At the table, items are spent on notes: safe (15% success, 25% loss), thorough (55%, 75%) or experimental (33%) by default, all config. Losing items on a failure stays as the original has it.

Classes: `ResearchManager, ResearchNoteData, ResearchList, ResearchItem, PlayerManager, TileResearchTable, Config#initResearch, resources/research.xml`.

### Crucible, alembic and essentia

items dissolve into aspects in heated water (it works above heat 150); a recipe takes the aspects it needs plus vis, leftovers spill as flux; alembics, phials and jars hold essentia.

Classes: `TileCrucible, TileAlembic, TileJarFillable, RecipeCrucible, WandManager#refillCrucible`.

### Arcane crafting

a 3x3 grid with a wand slot; the recipe costs vis from the wand and needs its research.

Classes: `TileArcaneWorkbench, TileMagicWorkbench, ShapedArcaneCraftingRecipes, ShapelessArcaneCraftingRecipes`.

### Infusion crafting

as arcane crafting, with aspects too, on the 2x2 altar.

Classes: `TileInfusionWorkbench, InfuserObjectTags, ShapedInfusionCraftingRecipes, ShapelessInfusionCraftingRecipes, ShapelessInfusionCraftingWithNBTRecipes`.

### Wands and vis charge

three casting wands hold vis in NBT `vis`, form the structures below and pay for crafting; the elemental wands act on the world. Worn gear and enchantments discount or speed them.

Classes: `WandManager, ItemWandBasic, ItemWandCasting, WorldTicker (swaps and restores), VirtualSwapper`.

### Golems

eight materials, five cores, seven accessories; each kind has its own job (carry, harvest, fetch water, fill the crucible, guard) set by its GUI and coloured markers. Port rule: fix stuck entities, path failures and the XP duplication.

Classes: `EntityGolemBase, EntityGolemWorker, EntityGolemWarrior, common/entities/ai (AI*, TCPath*), ItemGolemPlacer, ItemGolemCore, ItemGolemDecoration, BlockMarker`.

### Warded blocks and keys

blocks only their owner can break; doors and plates open to key holders. Config allow_warded_stone off makes them cosmetic.

Classes: `BlockWarded, BlockArcaneDoor, TileOwned, ItemKey, TileArcanePressurePlate, WorldTicker (RestorableWardedBlock)`.

### Magic mirrors

a linked pair moves items between places; the hand mirror sends items to its mirror.

Classes: `TileMirror, ItemHandMirror, ContainerHandMirror`.

### Arcane bore

digs blocks and has its own GUI; what it takes, its reach and its power are for the block entity pass.

Classes: `TileArcaneBore, TileArcaneBoreBase, ContainerArcaneBore`.

### Infernal furnace

smelts items thrown in; bellows speed it; a chance of bonus nuggets.

Classes: `TileArcaneFurnace, ThaumcraftApi#addSmeltingBonus`.

### Node magnet and crystal storage

the active core pulls aura nodes; the capacitor stores vis.

Classes: `TileCrystalCore, TileCrystalCapacitor, TileCrystal`.

### Devices

bellows, note-block ear, levitator, hungry chest, nitor light, brain in a jar.

Classes: `TileBellows, TileSensor, TileLifter, TileChestHungry, TileNitor, TileJarBrain`.

### Tools, armour and worn effects

thaumium (harvest 3, 400 uses, speed 7, damage 2, enchantability 22; armour 2/6/5/2, factor 25), elemental (3, 1500, 10, 3, 18), robes, goggles and boots (1/3/2/1).

Classes: `ItemElemental*, ItemThaumium*, ItemRobeArmor, ItemGoggles, ItemBootsTraveller, EventHandler#livingTick, #playerJumps, #doRepair`.

### Enchantments

Potency 4, Frugal 5, Charging 2, Treasure 3, Haste 3, Repair 2: the second constructor argument in Config#initialize (confirm whether it is the weight). Books carry them.

Classes: `EnchantmentPotency, EnchantmentFrugal, EnchantmentCharging, EnchantmentWandFortune, EnchantmentHaste, EnchantmentRepair`.

### Mobs and spawns

Angry Zombie weight 6, groups of 1, in the 12 base biomes and Extrabiomes ones; Firebat weight 10, groups of 1, in the Nether. Both have a config switch. Wisps and giants come from flux events.

Classes: `EntityBrainyZombie, EntityGiantBrainyZombie, EntityWisp, EntityFireBat, Config#initEntitySpawns`.

### Trees, ores and structures

see section 4.

Classes: `ThaumcraftWorldGenerator, WorldGenGreatwoodTrees, WorldGenSilverwoodTrees, WorldGenCustomFlowers, WorldGenMound, WorldGenHilltopStones, CommonProxy#registerBiomes`.

### Wizard villager and tower

a village tower and a villager with his own trades.

Classes: `VillageManager, ComponentWizardTower`.

### Chest loot

see section 4.

Classes: `Config#initLoot`.

### HUD, particles and sounds

wand charge, goggles and thaumometer read-outs, node rendering, aspects shown with Shift, research pop-ups, own sounds.

Classes: `GUITicker, RenderEventHandler, client/fx, EventHandler#loadingSounds`.

### Config

node_rarity 23, special_node_rarity 75, display_aspects, allow_cheat_sheet, allow_warded_stone, golem_chest_interact, portablehole_blacklist, research chances, mob switches, world regeneration switches, aura backups (60 min, 10 files).

Classes: `Config#initialize`.

### Packets

own packets for tile state, aura nodes, key presses, carpet mounting, wisp zaps, research and server config.

Classes: `PacketHandler`.

## 3. Structures

Patterns and costs are from the class named, not from the research book.

| Structure | Build and trigger | Java |
|---|---|---|
| Infernal Furnace | 3x3x3 of nether brick (corners) and obsidian around lava, one iron bars in the middle layer's side, top centre open; casting wand, 100 vis | `WandManager#fitArcaneFurnace, #replaceArcaneFurnace` |
| Infusion Workbench | flat 2x2 of Arcane Stone Blocks; casting wand, 25 vis | `WandManager#fitInfusionWorkbench, #createInfusionWorkbench` |
| Node Magnet | four 2-high Obsidian Totem pillars at the corners of a 3x3, Crystal Core over the centre one layer above them; casting wand, 300 vis | `WandManager#fitNodeMagnet, #createNodeMagnet, TileCrystalCore#activate` |
| Research Table | two Tables side by side and Scribing Tools, no vis (from the book's diagram in `Config#initRecipes`; confirm in the classes) | `BlockTable, ItemInkwell` |

Single blocks a casting wand changes: bookshelf to Thaumonomicon (25 vis), cauldron to Crucible (25 vis), Table to Arcane Worktable (0 vis). The book lists these in `Config#initRecipes`; the costs of the first two are in `WandManager`.

## 4. World generation

From `ThaumcraftWorldGenerator`, per chunk; not on flat worlds for trees and structures.

| What | How |
|---|---|
| Cinnabar Ore | 15 tries, single blocks in stone, Y 0 to a fifth of world height |
| Amber Bearing Stone | 15 tries, single blocks in stone, 5-29 below the surface |
| Infused stone (air, fire, water, earth, vis) | 8 veins of size 4 below Y 60; one in three takes the biome's element |
| Silverwood | 1 chunk in 100; else Greatwood 1 in 20 of the rest. The biome must have the silverwood flag for either, so none in taiga (`CommonProxy#registerBiomes`) |
| Cinderpearl | 1 in 30, on sand in biomes with temperature over 1.0 |
| Aura node | 1 chunk in `node_rarity` (23), at least 64 blocks apart, level half to all of the biome's aura; 1 in 75 is pure, dark or unstable. Overworld and Nether |
| Totem under a new node | Obsidian Tile with Obsidian Totems on it: 1 in 6, 1 in 2 in the Nether or for a special node |
| Mound (`WorldGenMound`) | 1 chunk in 100, none with a dark node within 250; adds a dark node of 400-599 |
| Hilltop stones (`WorldGenHilltopStones`) | 1 in 3 of the other chunks, if the site fits and no unstable node is within 250; adds an unstable node of 400-599 |
| Structure node | a normal node of 800-999, 3 above ground, at the nearest scattered feature (desert or jungle temple, witch hut) |
| Wizard tower | villages (`VillageManager`, `ComponentWizardTower`) |

Shimmerleaf generates only with a silverwood tree, which also makes a pure node of 200-399.

Chest loot (`Config#initLoot`): thaumium ingots, amber and knowledge fragments, and rarely a thaumium sword, pickaxe, axe or hoe, in dungeons, both pyramids, mineshafts and strongholds. Libraries have extra fragments; village blacksmiths have thaumium.

## 5. Complete registry

### Blocks

100 port ids from 24 original blocks. Ids are the 1.4.7 config defaults.

| Port id | Name | Original id:meta | Registered as | Java | Note |
|---|---|---|---|---|---|
| `thaumrust_3:flux_goo` | Flux Goo | 2400 | blockFluxGoo | `BlockFluxGoo` | creative only, nothing in the original places it; no name string in the registry classes |
| `thaumrust_3:empty_space` | Empty Space | 2401 | blockHole | `BlockHole (TileHole)` | what a Portable Hole turns blocks into; meta 15 is only the blank cell in research-book diagrams |
| `thaumrust_3:cinnabar_ore` | Cinnabar Ore | 2402:0 | blockCustomOre | `BlockCustomOre` | iron-level pickaxe; smelts to Quicksilver |
| `thaumrust_3:air_infused_stone` | Air Infused Stone | 2402:1 | blockCustomOre | `BlockCustomOre` |  |
| `thaumrust_3:fire_infused_stone` | Fire Infused Stone | 2402:2 | blockCustomOre | `BlockCustomOre` |  |
| `thaumrust_3:water_infused_stone` | Water Infused Stone | 2402:3 | blockCustomOre | `BlockCustomOre` |  |
| `thaumrust_3:earth_infused_stone` | Earth Infused Stone | 2402:4 | blockCustomOre | `BlockCustomOre` |  |
| `thaumrust_3:vis_infused_stone` | Vis Infused Stone | 2402:5 | blockCustomOre | `BlockCustomOre` |  |
| `thaumrust_3:dull_infused_stone` | Dull Infused Stone | 2402:6 | blockCustomOre | `BlockCustomOre` | generates only in a biome whose aspect is Death (one Extrabiomes biome) |
| `thaumrust_3:amber_bearing_stone` | Amber Bearing Stone | 2402:7 | blockCustomOre | `BlockCustomOre` | iron-level pickaxe; smelts to Amber |
| `thaumrust_3:greatwood_sapling` | Greatwood Sapling | 2403:0 | blockCustomPlant | `BlockCustomPlant` |  |
| `thaumrust_3:silverwood_sapling` | Silverwood Sapling | 2403:1 | blockCustomPlant | `BlockCustomPlant` |  |
| `thaumrust_3:shimmerleaf` | Shimmerleaf | 2403:2 | blockCustomPlant | `BlockCustomPlant` |  |
| `thaumrust_3:cinderpearl` | Cinderpearl | 2403:3 | blockCustomPlant | `BlockCustomPlant` |  |
| `thaumrust_3:greatwood_log` | Greatwood Log | 2404:0 | blockMagicalLog | `BlockMagicalLog` | burns 400 ticks (Thaumcraft#getBurnTime: check which metas); smelts to charcoal |
| `thaumrust_3:silverwood_log` | Silverwood Log | 2404:1 | blockMagicalLog | `BlockMagicalLog` | burns 400 ticks (Thaumcraft#getBurnTime: check which metas); smelts to charcoal |
| `thaumrust_3:greatwood_leaves` | Greatwood Leaves | 2405:0 | blockMagicalLeaves | `BlockMagicalLeaves` |  |
| `thaumrust_3:silverwood_leaves` | Silverwood Leaves | 2405:1 | blockMagicalLeaves | `BlockMagicalLeaves` |  |
| `thaumrust_3:infernal_furnace` | Infernal Furnace | 2406:0-10 | blockArcaneFurnace | `BlockArcaneFurnace (TileArcaneFurnace)` | the parts of the formed 3x3x3 furnace: 0 the lava, 1-9 the cell in its layer, 10 the iron bars; not an item |
| `thaumrust_3:crucible` | Crucible | 2407:0 | blockCrucible | `BlockCrucible (TileCrucible)` | made from a cauldron with a wand, 25 vis |
| `thaumrust_3:arcane_alembic` | Arcane Alembic | 2407:1 | blockCrucible | `BlockCrucible (TileAlembic, registered TileSiphon)` |  |
| `thaumrust_3:white_marker` | White Marker | 2408:0 | blockMarker | `BlockMarker (TileMarker)` | golem marker; meta = wool colour |
| `thaumrust_3:orange_marker` | Orange Marker | 2408:1 | blockMarker | `BlockMarker (TileMarker)` |  |
| `thaumrust_3:magenta_marker` | Magenta Marker | 2408:2 | blockMarker | `BlockMarker (TileMarker)` |  |
| `thaumrust_3:light_blue_marker` | Light Blue Marker | 2408:3 | blockMarker | `BlockMarker (TileMarker)` |  |
| `thaumrust_3:yellow_marker` | Yellow Marker | 2408:4 | blockMarker | `BlockMarker (TileMarker)` |  |
| `thaumrust_3:lime_marker` | Lime Marker | 2408:5 | blockMarker | `BlockMarker (TileMarker)` |  |
| `thaumrust_3:pink_marker` | Pink Marker | 2408:6 | blockMarker | `BlockMarker (TileMarker)` |  |
| `thaumrust_3:gray_marker` | Gray Marker | 2408:7 | blockMarker | `BlockMarker (TileMarker)` |  |
| `thaumrust_3:light_gray_marker` | Light Gray Marker | 2408:8 | blockMarker | `BlockMarker (TileMarker)` |  |
| `thaumrust_3:cyan_marker` | Cyan Marker | 2408:9 | blockMarker | `BlockMarker (TileMarker)` |  |
| `thaumrust_3:purple_marker` | Purple Marker | 2408:10 | blockMarker | `BlockMarker (TileMarker)` |  |
| `thaumrust_3:blue_marker` | Blue Marker | 2408:11 | blockMarker | `BlockMarker (TileMarker)` |  |
| `thaumrust_3:brown_marker` | Brown Marker | 2408:12 | blockMarker | `BlockMarker (TileMarker)` |  |
| `thaumrust_3:green_marker` | Green Marker | 2408:13 | blockMarker | `BlockMarker (TileMarker)` |  |
| `thaumrust_3:red_marker` | Red Marker | 2408:14 | blockMarker | `BlockMarker (TileMarker)` |  |
| `thaumrust_3:black_marker` | Black Marker | 2408:15 | blockMarker | `BlockMarker (TileMarker)` |  |
| `thaumrust_3:table` | Table | 2409:0 | blockTable | `BlockTable (TileTable)` |  |
| `thaumrust_3:research_table` | Research Table | 2409:placed | blockTable | `BlockTable (TileResearchTable)` | two Tables and Scribing Tools; metas in BlockTable; not an item |
| `thaumrust_3:arcane_worktable` | Arcane Worktable | 2409:15 | blockTable | `BlockTable (TileArcaneWorkbench)` | a Table and a casting wand |
| `thaumrust_3:hungry_chest` | Hungry Chest | 2410 | blockChestHungry | `BlockChestHungry (TileChestHungry)` |  |
| `thaumrust_3:tallow_candle` | Tallow Candle | 2411:0 | blockCandle | `BlockCandle` | meta = wool colour; 0 is the plain candle |
| `thaumrust_3:orange_tallow_candle` | Orange Tallow Candle | 2411:1 | blockCandle | `BlockCandle` |  |
| `thaumrust_3:magenta_tallow_candle` | Magenta Tallow Candle | 2411:2 | blockCandle | `BlockCandle` |  |
| `thaumrust_3:light_blue_tallow_candle` | Light Blue Tallow Candle | 2411:3 | blockCandle | `BlockCandle` |  |
| `thaumrust_3:yellow_tallow_candle` | Yellow Tallow Candle | 2411:4 | blockCandle | `BlockCandle` |  |
| `thaumrust_3:lime_tallow_candle` | Lime Tallow Candle | 2411:5 | blockCandle | `BlockCandle` |  |
| `thaumrust_3:pink_tallow_candle` | Pink Tallow Candle | 2411:6 | blockCandle | `BlockCandle` |  |
| `thaumrust_3:gray_tallow_candle` | Gray Tallow Candle | 2411:7 | blockCandle | `BlockCandle` |  |
| `thaumrust_3:light_gray_tallow_candle` | Light Gray Tallow Candle | 2411:8 | blockCandle | `BlockCandle` |  |
| `thaumrust_3:cyan_tallow_candle` | Cyan Tallow Candle | 2411:9 | blockCandle | `BlockCandle` |  |
| `thaumrust_3:purple_tallow_candle` | Purple Tallow Candle | 2411:10 | blockCandle | `BlockCandle` |  |
| `thaumrust_3:blue_tallow_candle` | Blue Tallow Candle | 2411:11 | blockCandle | `BlockCandle` |  |
| `thaumrust_3:brown_tallow_candle` | Brown Tallow Candle | 2411:12 | blockCandle | `BlockCandle` |  |
| `thaumrust_3:green_tallow_candle` | Green Tallow Candle | 2411:13 | blockCandle | `BlockCandle` |  |
| `thaumrust_3:red_tallow_candle` | Red Tallow Candle | 2411:14 | blockCandle | `BlockCandle` |  |
| `thaumrust_3:black_tallow_candle` | Black Tallow Candle | 2411:15 | blockCandle | `BlockCandle` |  |
| `thaumrust_3:arcane_stone_block` | Arcane Stone Block | 2412:0 | blockInfusionWorkbench | `BlockInfusionWorkbench` |  |
| `thaumrust_3:infusion_altar` | Infusion Workbench | 2412:1-4 | blockInfusionWorkbench | `BlockInfusionWorkbench (TileInfusionWorkbench)` | the formed 2x2 of Arcane Stone Blocks, 25 vis; not an item |
| `thaumrust_3:arcane_wood_block` | Arcane Wood Block | 2413 | blockWooden | `BlockWooden` |  |
| `thaumrust_3:warded_jar` | Warded Jar | 2414:0 | blockJar | `BlockJar (TileJarFillable)` | dropped filled it is the Jar of Essentia item |
| `thaumrust_3:brain_in_a_jar` | Brain in a Jar | 2414:1 | blockJar | `BlockJar (TileJarBrain)` |  |
| `thaumrust_3:arcane_door` | Arcane Door | 2415 | blockArcaneDoor | `BlockArcaneDoor (TileOwned)` | placed by the Arcane Door item; registered with no name of its own |
| `thaumrust_3:black_warded_stone` | Warded Stone Block | 2416:0 | blockArcaneDoor (BlockWarded, config BlockSecure) | `BlockWarded (TileOwned)` | meta = dye damage (black 0 ... white 15), colour in the tooltip |
| `thaumrust_3:red_warded_stone` | Warded Stone Block | 2416:1 | blockArcaneDoor (BlockWarded, config BlockSecure) | `BlockWarded (TileOwned)` |  |
| `thaumrust_3:green_warded_stone` | Warded Stone Block | 2416:2 | blockArcaneDoor (BlockWarded, config BlockSecure) | `BlockWarded (TileOwned)` |  |
| `thaumrust_3:brown_warded_stone` | Warded Stone Block | 2416:3 | blockArcaneDoor (BlockWarded, config BlockSecure) | `BlockWarded (TileOwned)` |  |
| `thaumrust_3:blue_warded_stone` | Warded Stone Block | 2416:4 | blockArcaneDoor (BlockWarded, config BlockSecure) | `BlockWarded (TileOwned)` |  |
| `thaumrust_3:purple_warded_stone` | Warded Stone Block | 2416:5 | blockArcaneDoor (BlockWarded, config BlockSecure) | `BlockWarded (TileOwned)` |  |
| `thaumrust_3:cyan_warded_stone` | Warded Stone Block | 2416:6 | blockArcaneDoor (BlockWarded, config BlockSecure) | `BlockWarded (TileOwned)` |  |
| `thaumrust_3:light_gray_warded_stone` | Warded Stone Block | 2416:7 | blockArcaneDoor (BlockWarded, config BlockSecure) | `BlockWarded (TileOwned)` |  |
| `thaumrust_3:gray_warded_stone` | Warded Stone Block | 2416:8 | blockArcaneDoor (BlockWarded, config BlockSecure) | `BlockWarded (TileOwned)` |  |
| `thaumrust_3:pink_warded_stone` | Warded Stone Block | 2416:9 | blockArcaneDoor (BlockWarded, config BlockSecure) | `BlockWarded (TileOwned)` |  |
| `thaumrust_3:lime_warded_stone` | Warded Stone Block | 2416:10 | blockArcaneDoor (BlockWarded, config BlockSecure) | `BlockWarded (TileOwned)` |  |
| `thaumrust_3:yellow_warded_stone` | Warded Stone Block | 2416:11 | blockArcaneDoor (BlockWarded, config BlockSecure) | `BlockWarded (TileOwned)` |  |
| `thaumrust_3:light_blue_warded_stone` | Warded Stone Block | 2416:12 | blockArcaneDoor (BlockWarded, config BlockSecure) | `BlockWarded (TileOwned)` |  |
| `thaumrust_3:magenta_warded_stone` | Warded Stone Block | 2416:13 | blockArcaneDoor (BlockWarded, config BlockSecure) | `BlockWarded (TileOwned)` |  |
| `thaumrust_3:orange_warded_stone` | Warded Stone Block | 2416:14 | blockArcaneDoor (BlockWarded, config BlockSecure) | `BlockWarded (TileOwned)` |  |
| `thaumrust_3:white_warded_stone` | Warded Stone Block | 2416:15 | blockArcaneDoor (BlockWarded, config BlockSecure) | `BlockWarded (TileOwned)` |  |
| `thaumrust_3:arcane_bellows` | Arcane Bellows | 2417:0 | blockWoodenDevice | `BlockWoodenDevice (TileBellows)` |  |
| `thaumrust_3:arcane_ear` | Arcane Ear | 2417:1 | blockWoodenDevice | `BlockWoodenDevice (TileSensor)` |  |
| `thaumrust_3:arcane_pressure_plate` | Arcane Pressure Plate | 2417:2, 3 | blockWoodenDevice | `BlockWoodenDevice (TileArcanePressurePlate)` | 3 has no name of its own: read as the pressed state, confirm in BlockWoodenDevice |
| `thaumrust_3:arcane_bore_base` | Arcane Bore Base | 2417:4 | blockWoodenDevice | `BlockWoodenDevice (TileArcaneBoreBase)` |  |
| `thaumrust_3:arcane_bore` | Arcane Bore | 2417:5 | blockWoodenDevice | `BlockWoodenDevice (TileArcaneBore)` |  |
| `thaumrust_3:arcane_levitator` | Arcane Levitator | 2418 | blockLifter | `BlockLifter (TileLifter)` |  |
| `thaumrust_3:nitor` | Nitor | 2419 | blockNitor | `BlockNitor (TileNitor)` | placed by the Nitor item (item_resource 1): one id for block and item |
| `thaumrust_3:air_crystal_cluster` | Air Crystal Cluster | 2420:0 | blockCrystal | `BlockCrystal (TileCrystal)` |  |
| `thaumrust_3:fire_crystal_cluster` | Fire Crystal Cluster | 2420:1 | blockCrystal | `BlockCrystal (TileCrystal)` |  |
| `thaumrust_3:water_crystal_cluster` | Water Crystal Cluster | 2420:2 | blockCrystal | `BlockCrystal (TileCrystal)` |  |
| `thaumrust_3:earth_crystal_cluster` | Earth Crystal Cluster | 2420:3 | blockCrystal | `BlockCrystal (TileCrystal)` |  |
| `thaumrust_3:vis_crystal_cluster` | Vis Crystal Cluster | 2420:4 | blockCrystal | `BlockCrystal (TileCrystal)` |  |
| `thaumrust_3:mixed_crystal_cluster` | Mixed Crystal Cluster | 2420:5 | blockCrystal | `BlockCrystal (TileCrystal)` |  |
| `thaumrust_3:crystal_core` | Crystal Core | 2420:6 | blockCrystal | `BlockCrystal (TileCrystalCore)` | heart of the node magnet |
| `thaumrust_3:crystal_capacitor` | Crystal Capacitor | 2420:7 | blockCrystal | `BlockCrystal (TileCrystalCapacitor)` |  |
| `thaumrust_3:amber_block` | Amber Block | 2421:0 | blockCosmeticOpaque | `BlockCosmeticOpaque` |  |
| `thaumrust_3:amber_bricks` | Amber Bricks | 2421:1 | blockCosmeticOpaque | `BlockCosmeticOpaque` |  |
| `thaumrust_3:warded_glass` | Warded Glass | 2421:2 | blockCosmeticOpaque | `BlockCosmeticOpaque (TileOwned: confirm)` |  |
| `thaumrust_3:obsidian_totem` | Obsidian Totem | 2422:0 | blockCosmeticSolid | `BlockCosmeticSolid` | also placed by aura node generation |
| `thaumrust_3:obsidian_tile` | Obsidian Tile | 2422:1 | blockCosmeticSolid | `BlockCosmeticSolid` |  |
| `thaumrust_3:magic_mirror` | Magic Mirror | 2423 | blockMirror | `BlockMirror (TileMirror)` |  |

### Items

94 port ids, 2 of them deferred (Flying Carpet, Rod of the Nine Hells), so 92 to build; block items left out except where the item has its own class. Ids are the config defaults, counted in the order `Config#initialize` reads them (Minecraft adds 256 in game).

| Port id | Name | Original id:meta | Config key | Java | Note |
|---|---|---|---|---|---|
| `thaumrust_3:wand_of_the_apprentice` | Wand of the Apprentice | 25000 | WandCastingApprentice | `ItemWandCastingApprentice` | crafted at damage 50 |
| `thaumrust_3:wand_of_the_adept` | Wand of the Adept | 25001 | WandCastingAdept | `ItemWandCastingAdept` |  |
| `thaumrust_3:wand_of_the_thaumaturge` | Wand of the Thaumaturge | 25002 | WandCastingMage | `ItemWandCastingMage` |  |
| `thaumrust_3:wand_of_fire` | Wand of Fire | 25003 | WandFire | `ItemWandFire` |  |
| `thaumrust_3:wand_of_lightning` | Wand of Lightning | 25004 | WandLightning | `ItemWandLightning` |  |
| `thaumrust_3:glass_phial` | Glass Phial | 25005:0 | ItemEssence | `ItemEssence` |  |
| `thaumrust_3:essentia_phial` | Essentia <aspect> | 25005:tag id + 1 | ItemEssence | `ItemEssence` | one per aspect (48), tinted by EnumTag.color; port as one item with an aspect component |
| `thaumrust_3:wisp_essence` | Wispy Essence | 25006:tag | ItemWispEssence | `ItemWispEssence` | one per aspect; name from ItemWispEssence#l |
| `thaumrust_3:alumentum` | Alumentum | 25007:0 | ItemResource | `ItemResource` | fuel, 6400 ticks; dispensers throw it (BehaviorDispenseAlumetum) |
| `thaumrust_3:nitor` | Nitor | 25007:1 | ItemResource | `ItemResource` | the block's item |
| `thaumrust_3:thaumium_ingot` | Thaumium Ingot | 25007:2 | ItemResource | `ItemResource` |  |
| `thaumrust_3:quicksilver` | Quicksilver | 25007:3 | ItemResource | `ItemResource` |  |
| `thaumrust_3:magic_tallow` | Magic Tallow | 25007:4 | ItemResource | `ItemResource` |  |
| `thaumrust_3:zombie_brain` | Zombie Brain | 25007:5 | ItemResource | `ItemResource` |  |
| `thaumrust_3:amber` | Amber | 25007:6 | ItemResource | `ItemResource` |  |
| `thaumrust_3:enchanted_fabric` | Enchanted Fabric | 25007:7 | ItemResource | `ItemResource` |  |
| `thaumrust_3:flux_filter` | Flux Filter | 25007:8 | ItemResource | `ItemResource` |  |
| `thaumrust_3:knowledge_fragment` | Knowledge Fragment | 25007:9 | ItemResource | `ItemResource` |  |
| `thaumrust_3:mirrored_glass` | Mirrored Glass | 25007:10 | ItemResource | `ItemResource` |  |
| `thaumrust_3:air_shard` | Air Shard | 25008:0 | ItemShard | `ItemShard` |  |
| `thaumrust_3:fire_shard` | Fire Shard | 25008:1 | ItemShard | `ItemShard` |  |
| `thaumrust_3:water_shard` | Water Shard | 25008:2 | ItemShard | `ItemShard` |  |
| `thaumrust_3:earth_shard` | Earth Shard | 25008:3 | ItemShard | `ItemShard` |  |
| `thaumrust_3:vis_shard` | Vis Shard | 25008:4 | ItemShard | `ItemShard` |  |
| `thaumrust_3:dull_shard` | Dull Shard | 25008:5 | ItemShard | `ItemShard` |  |
| `thaumrust_3:research_notes` | Research notes | 25009:0-63 | ItemResearchNotes | `ItemResearchNotes` | meta = primary aspect id (tint); progress in ResearchNoteData |
| `thaumrust_3:discovery` | Discovery | 25009:64+ | ItemResearchNotes | `ItemResearchNotes` | finished notes: meta 64 + aspect id; right-click learns it |
| `thaumrust_3:scribing_tools` | Scribing Tools | 25010 | ItemInkwell | `ItemInkwell` | uses wear out; an ink sac refills it |
| `thaumrust_3:thaumonomicon` | Thaumonomicon | 25011 | ItemThaumonomicon | `ItemThaumonomicon` | a second, creative-only version grants all research when config allow_cheat_sheet is on |
| `thaumrust_3:portable_hole` | Portable Hole | 25012 | ItemPortableHole | `ItemPortableHole` |  |
| `thaumrust_3:thaumometer` | Thaumometer | 25013 | ItemThaumometer | `ItemThaumometer` |  |
| `thaumrust_3:flying_carpet` | Flying Carpet | 25014 | ItemFlyingCarpet | `ItemFlyingCarpet` | deferred 2026-12-27, see Open questions |
| `thaumrust_3:wood_golem_worker` | Wood Golem Worker | 25015:0-4 | ItemGolemPlacer | `ItemGolemPlacer` | meta = 0 + core; cores 0-4 |
| `thaumrust_3:clay_golem_worker` | Clay Golem Worker | 25015:16-20 | ItemGolemPlacer | `ItemGolemPlacer` | meta = 16 + core; cores 0-4 |
| `thaumrust_3:stone_golem_worker` | Stone Golem Worker | 25015:32-36 | ItemGolemPlacer | `ItemGolemPlacer` | meta = 32 + core; cores 0-4 |
| `thaumrust_3:tallow_golem_worker` | Tallow Golem Worker | 25015:48-52 | ItemGolemPlacer | `ItemGolemPlacer` | meta = 48 + core; cores 0, 1, 3, 4 |
| `thaumrust_3:straw_golem_worker` | Straw Golem Worker | 25015:64-68 | ItemGolemPlacer | `ItemGolemPlacer` | meta = 64 + core; cores 0-3 |
| `thaumrust_3:advanced_clay_golem_worker` | Advanced Clay Golem Worker | 25015:80 | ItemGolemPlacer | `ItemGolemPlacer` | meta = 80 + core; one variant |
| `thaumrust_3:advanced_stone_golem_worker` | Advanced Stone Golem Worker | 25015:96 | ItemGolemPlacer | `ItemGolemPlacer` | meta = 96 + core; one variant |
| `thaumrust_3:iron_golem_guardian` | Iron Golem Guardian | 25015:112-116 | ItemGolemPlacer | `ItemGolemPlacer` | meta = 112 + core; cores 0-4 |
| `thaumrust_3:goggles_of_revealing` | Goggles of Revealing | 25016 | ItemGoggles | `ItemGoggles` | head slot |
| `thaumrust_3:thaumium_helmet` | Thaumium Helm | 25017 | Thaumhelm | `ItemThaumiumArmor` |  |
| `thaumrust_3:thaumium_chestplate` | Thaumium Chestplate | 25018 | Thaumchest | `ItemThaumiumArmor` |  |
| `thaumrust_3:thaumium_leggings` | Thaumium Leggings | 25019 | Thaumlegs | `ItemThaumiumArmor` |  |
| `thaumrust_3:thaumium_boots` | Thaumium Boots | 25020 | Thaumboots | `ItemThaumiumArmor` |  |
| `thaumrust_3:thaumium_shovel` | Thaumium Shovel | 25021 | Thaumshovel | `ItemThaumiumShovel` |  |
| `thaumrust_3:thaumium_pickaxe` | Thaumium Pickaxe | 25022 | ThaumPick | `ItemThaumiumPickaxe` |  |
| `thaumrust_3:thaumium_axe` | Thaumium Axe | 25023 | Thaumaxe | `ItemThaumiumAxe` |  |
| `thaumrust_3:thaumium_sword` | Thaumium Sword | 25024 | Thaumsword | `ItemThaumiumSword` |  |
| `thaumrust_3:thaumium_hoe` | Thaumium Hoe | 25025 | Thaumhoe | `ItemThaumiumHoe` |  |
| `thaumrust_3:golem_animation_core_basic` | Golem Animation Core | 25026:0 | ItemGolemCore | `ItemGolemCore` | tooltip 'Basic'; item name from ItemGolemCore#l, confirm |
| `thaumrust_3:golem_animation_core_speed` | Golem Animation Core | 25026:1 | ItemGolemCore | `ItemGolemCore` | tooltip 'Speed'; item name from ItemGolemCore#l, confirm |
| `thaumrust_3:golem_animation_core_intelligence` | Golem Animation Core | 25026:2 | ItemGolemCore | `ItemGolemCore` | tooltip 'Intelligence'; item name from ItemGolemCore#l, confirm |
| `thaumrust_3:golem_animation_core_perception` | Golem Animation Core | 25026:3 | ItemGolemCore | `ItemGolemCore` | tooltip 'Perception'; item name from ItemGolemCore#l, confirm |
| `thaumrust_3:golem_animation_core_strength` | Golem Animation Core | 25026:4 | ItemGolemCore | `ItemGolemCore` | tooltip 'Strength'; item name from ItemGolemCore#l, confirm |
| `thaumrust_3:wand_of_equal_trade` | Wand of Equal Trade | 25027 | WandTrade | `ItemWandTrade` |  |
| `thaumrust_3:wand_of_excavation` | Wand of Excavation | 25028 | WandExcavation | `ItemWandExcavation` |  |
| `thaumrust_3:arcane_door` | Arcane Door | 25029 | ItemArcaneDoor | `ItemArcaneDoor` | the door block's item |
| `thaumrust_3:tin_nugget` | Tin Nugget | 25030:2 | ItemNugget | `ItemNugget` |  |
| `thaumrust_3:silver_nugget` | Silver Nugget | 25030:3 | ItemNugget | `ItemNugget` |  |
| `thaumrust_3:lead_nugget` | Lead Nugget | 25030:4 | ItemNugget | `ItemNugget` |  |
| `thaumrust_3:quicksilver_drop` | Quicksilver Drop | 25030:5 | ItemNugget | `ItemNugget` |  |
| `thaumrust_3:native_iron_cluster` | Native Iron Cluster | 25030:16 | ItemNugget | `ItemNugget` |  |
| `thaumrust_3:native_copper_cluster` | Native Copper Cluster | 25030:17 | ItemNugget | `ItemNugget` |  |
| `thaumrust_3:native_tin_cluster` | Native Tin Cluster | 25030:18 | ItemNugget | `ItemNugget` |  |
| `thaumrust_3:native_silver_cluster` | Native Silver Cluster | 25030:19 | ItemNugget | `ItemNugget` |  |
| `thaumrust_3:native_lead_cluster` | Native Lead Cluster | 25030:20 | ItemNugget | `ItemNugget` |  |
| `thaumrust_3:native_gold_cluster` | Native Gold Cluster | 25030:31 | ItemNugget | `ItemNugget` |  |
| `thaumrust_3:boots_of_the_traveller` | Boots of the Traveller | 25031 | BootsTraveller | `ItemBootsTraveller` |  |
| `thaumrust_3:chicken_nugget` | Chicken Nugget | 25032 | ItemNuggetChicken | `ItemNuggetEdible` | Infernal Furnace smelting bonus |
| `thaumrust_3:beef_nugget` | Beef Nugget | 25033 | ItemNuggetBeef | `ItemNuggetEdible` | Infernal Furnace smelting bonus |
| `thaumrust_3:pork_nugget` | Pork Nugget | 25034 | ItemNuggetPork | `ItemNuggetEdible` | Infernal Furnace smelting bonus |
| `thaumrust_3:jar_of_essentia` | Jar of Essentia | 25035 | BlockJarFilledItem | `ItemJarFilledItem` | a Warded Jar with its contents |
| `thaumrust_3:golem_top_hat` | Top Hat | 25036:0 | ItemGolemDecoration | `ItemGolemDecoration` | golem accessory |
| `thaumrust_3:golem_spectacles` | Spectacles | 25036:1 | ItemGolemDecoration | `ItemGolemDecoration` | golem accessory |
| `thaumrust_3:golem_bowtie` | Bowtie | 25036:2 | ItemGolemDecoration | `ItemGolemDecoration` | golem accessory |
| `thaumrust_3:golem_fez` | Fez | 25036:3 | ItemGolemDecoration | `ItemGolemDecoration` | golem accessory |
| `thaumrust_3:golem_dart_launcher` | Dart Launcher | 25036:4 | ItemGolemDecoration | `ItemGolemDecoration` | golem accessory |
| `thaumrust_3:golem_visor` | Visor | 25036:5 | ItemGolemDecoration | `ItemGolemDecoration` | golem accessory |
| `thaumrust_3:golem_iron_plating` | Iron Plating | 25036:6 | ItemGolemDecoration | `ItemGolemDecoration` | golem accessory |
| `thaumrust_3:rod_of_the_nine_hells` | Rod of the Nine Hells | 25037 | Hellrod | `ItemHellrod` | deferred 2026-12-27, see Open questions |
| `thaumrust_3:wand_of_frost` | Wand of Frost | 25038 | WandFrost | `ItemWandFrost` |  |
| `thaumrust_3:triple_meat_treat` | Triple Meat Treat | 25039 | TripleMeatTreat | `Config#initialize (plain food)` | food 6, saturation 0.8, wolves eat it; 66% chance of 5 s of the potion ll.l (confirm) |
| `thaumrust_3:sword_of_the_zephyr` | Sword of the Zephyr | 25040 | ElementalSword | `ItemElementalSword` |  |
| `thaumrust_3:shovel_of_the_earthmover` | Shovel of the Earthmover | 25041 | ElementalShovel | `ItemElementalShovel` |  |
| `thaumrust_3:pickaxe_of_the_core` | Pickaxe of the Core | 25042 | ElementalPickaxe | `ItemElementalPickaxe` |  |
| `thaumrust_3:axe_of_the_stream` | Axe of the Stream | 25043 | ElementalAxe | `ItemElementalAxe` |  |
| `thaumrust_3:hoe_of_growth` | Hoe of Growth | 25044 | ElementalHoe | `ItemElementalHoe` |  |
| `thaumrust_3:thaumaturges_robe` | Thaumaturge's Robe | 25045 | Robechest | `ItemRobeArmor` |  |
| `thaumrust_3:thaumaturges_leggings` | Thaumaturge's Leggings | 25046 | Robelegs | `ItemRobeArmor` |  |
| `thaumrust_3:thaumaturges_boots` | Thaumaturge's Boots | 25047 | Robeboots | `ItemRobeArmor` |  |
| `thaumrust_3:iron_arcane_key` | Iron Arcane Key | 25048:0 | ArcaneDoorKey | `ItemKey` |  |
| `thaumrust_3:gold_arcane_key` | Gold Arcane Key | 25048:1 | ArcaneDoorKey | `ItemKey` |  |
| `thaumrust_3:magic_hand_mirror` | Magic Hand Mirror | 25049 | HandMirror | `ItemHandMirror` |  |

### Left to vanilla or not registered

- Iron Nugget (`ItemNugget` 0) and Copper Nugget (`ItemNugget` 1): use `minecraft:iron_nugget` and `minecraft:copper_nugget`. The iron ingot and nugget recipes go with them.
- Tin, Silver and Lead Nuggets (`ItemNugget` 2-4) come from another mod where one has them (tin and silver from rustpower_2, lead from thermal_expansion); else the mod gives its own, which shows only where the metal's ingot exists.
- Protective runes (`ItemRunicArmor`, four `item.Item*Runic` names): `Config#initialize` never creates them, so they do not exist in the game.
- `EntityFallingFluxGoo`: the class exists but `Config#initEntities` does not register it.

### Entities

18, all in `Config#initEntities`; 1 is deferred (Flying Carpet), so 17 to build.

| Port id | Name | Registered as | Java |
|---|---|---|---|
| `thaumrust_3:magic_item` | Magic Item | entSpecialItem | `EntitySpecialItem` |
| `thaumrust_3:following_item` | Following Item | entFollowItem | `EntityFollowingItem` |
| `thaumrust_3:flying_carpet` | Flying Carpet | entFlyingCarpet (deferred 2026-12-27) | `EntityFlyingCarpet` |
| `thaumrust_3:clay_golem` | Clay Golem | entGolemClay | `EntityGolemClay` |
| `thaumrust_3:advanced_clay_golem` | Advanced Clay Golem | entGolemClayAdv | `EntityGolemClayAdvanced` |
| `thaumrust_3:wood_golem` | Wood Golem | entGolemWood | `EntityGolemWood` |
| `thaumrust_3:tallow_golem` | Tallow Golem | entGolemTallow | `EntityGolemTallow` |
| `thaumrust_3:straw_golem` | Straw Golem | entGolemStraw | `EntityGolemStraw` |
| `thaumrust_3:iron_golem_guardian` | Iron Golem Guardian | entGolemIron | `EntityGolemIronGuardian` |
| `thaumrust_3:stone_golem` | Stone Golem | entGolemStone | `EntityGolemStone` |
| `thaumrust_3:advanced_stone_golem` | Advanced Stone Golem | entGolemStoneAdv | `EntityGolemStoneAdvanced` |
| `thaumrust_3:angry_zombie` | Angry Zombie | entBrainyZombie | `EntityBrainyZombie` |
| `thaumrust_3:giant_angry_zombie` | Giant Angry Zombie | entGiantBrainyZombie | `EntityGiantBrainyZombie` |
| `thaumrust_3:alumentum` | Alumentum | entAlumentum | `EntityAlumentum` |
| `thaumrust_3:wisp` | Wisp | entWisp | `EntityWisp` |
| `thaumrust_3:firebat` | Firebat | entFirebat | `EntityFireBat` |
| `thaumrust_3:frost_shard` | Frost Shard | entFrostShard | `EntityFrostShard` |
| `thaumrust_3:golem_dart` | Golem Dart | entDart | `EntityDart` |

### GUIs

14. Server ids in `CommonProxy#getServerGuiElement`: golems 0 clay, 1 wood, 2 stone, 3 tallow, 4 advanced clay, 5 advanced stone, 6 iron; 10 research table; 13 arcane worktable; 14 infusion workbench; 15 arcane bore; 16 hand mirror. Client only or vanilla: 12 Thaumonomicon (`GuiResearchWindow`, `GuiResearchRecipe`), 11 hungry chest. The straw golem has no GUI id.

### Aspects

Wind, Motion, Void, Vision, Knowledge, Flight, Fire, Destruction, Light, Power, Mechanism, Rock, Metal, Exchange, Cloth, Earth, Armor, Weapon, Tool, Crystal, Water, Weather, Cold, Sound, Heal, Life, Death, Trap, Poison, Spirit, Valuable, Wood, Flower, Fungus, Crop, Plant, Pure, Magic, Time, Control, Dark, Craft, Beast, Flesh, Insect, Evil, Flux, Eldritch. These are the `EnumTag` constants (ids, colours and elements there); so are the names players see ("Aspect lists").

## 6. Recipes

All in `Config#initRecipes` (`Config:800-1841`) except the nugget, cluster and smelting-bonus lines at the end of `Config#initialize`, and the ore-dictionary ones in `Config#initModCompatibility` (`Config:2822-3097`, not counted here). The hooks refuse more than 200 lines at once: read it by line range.

| Kind | Port type | Count | What |
|---|---|---|---|
| Crafting | `minecraft:crafting_*` | 39 | 16 markers, 5 amber and obsidian blocks, research notes, phial, table, quicksilver, apprentice wand, 9 thaumium tools and armour, 3 scribing tools, triple meat treat |
| Arcane | `thaumrust_3:arcane` | 46 | 17 candles, 3 building blocks, fabric, 3 robes, thaumometer, 2 keys, 16 warded stones, warded glass, jar, bore base; 1-50 vis |
| Infusion | `thaumrust_3:infusion` | 78 | 30 golems, 5 cores, 7 accessories, 7 wands, 5 elemental tools, 6 clusters, 18 others; 10-250 vis plus aspects |
| Crucible | `thaumrust_3:crucible` | 11 | alumentum, gunpowder, nitor, thaumium, tallow, gold nuggets, and iron, copper, tin, silver and lead nuggets; 5 vis each plus aspects |
| Smelting | `minecraft:smelting` | 5 | cinnabar, amber, magical logs, iron cluster, gold cluster |
| Infernal Furnace bonus | `thaumrust_3:smelting_bonus` | 6 | gold and iron nuggets, quicksilver drop, chicken, beef and pork nuggets |

The copper, tin, silver and lead crucible recipes exist only when another mod supplies the metal (`foundCopper` and the like): use `c:` tags. Copper is now vanilla, so it is always on. Arcane, infusion and crucible recipes each name the research that unlocks them. Wool-coloured metas run white 0 to black 15; dye metas run the other way.

## 7. Hazards

- Flux events: lightning, fire, poison, hostile spawns and spreading flux near a fouled node (`AuraManager#spawn*FluxEvent`). Kept.
- Flux goo slows what stands in it (`BlockFluxGoo`). It has no source in the original: creative only, it does not spread sideways, and it lands only in goo of fewer than 8 layers or above a cell it can fall into.
- Failed research eats the items (`ResearchManager`). Kept.
- Alumentum explodes where it lands (`EntityAlumentum`).
- Wands of fire, lightning, excavation and equal trade, the portable hole and the arcane bore change the world: respect protection and the hole blacklist.
- Hungry chest and infernal furnace swallow dropped items.
- The original updates nodes on its own threads. Do it on the server tick instead.

## 8. Hooks

| API | Entry points | Used for |
|---|---|---|
| 8-10 | `native_open_menu` | the GUIs that are not a block's own |
| 12 | `native_tooltip` | aspects, vis, golem cores, warded colours |
| 13-14 | `native_use_item_on`, `native_use_item`, `native_destroy_block`, `native_place_block` | wands, structures, keys, placing golems, warded blocks |
| 15-18 | block entity hooks, `native_set_block_property` | every tile above |
| 19-20 | `native_screen*`, `native_menu_button`, `native_insert_item`, `native_block` | GUIs, Thaumonomicon |
| 21-22 | `native_explosion_detonate`, `native_piston_move` | warded blocks, alumentum |
| 23-26 | `native_level_tick_*`, `native_set_block`, `native_play_sound`, `native_config_dir` | aura, trade-wand swaps, sounds, config |
| 27-30 | `native_block_in_tag`, `native_item_in_tag`, `native_interact_entity` | tags for the ore dictionary, golem GUIs |
| 31-35 | `native_player_tick`, `native_random_tick`, `native_schedule_block_tick` | worn gear, saplings, crystals, plates |
| 36 | `native_recipes_of_type`, `native_recipe_ingredient`, `native_recipe_result` | arcane, infusion and crucible recipes |
| 37 | `native_spawn_mob` and the mob hooks | golems, wisps, flux events |
| 38 | `native_block_signal`, `native_is_signal_source` | arcane ear, pressure plate |
| 39 | `native_hurt_enemy`, `native_inventory_tick`, `native_on_equip` | elemental tools, wand charging, Repair |
| 40 | `native_net_*` | aura nodes, research, packets |

Not in the hook table, so to be checked before scaffolding: custom entities with their own AI and models, a ridden entity (the carpet), world generation that also registers an aura node, HUD overlays and nodes drawn in the world, and enchantments.

### Engine support

What Horizon 241c96ae1f61 offers for the features the hook table does not cover (read from its docs and declarations, not run in game).

- **Custom entities:** PARTLY. Two routes. (a) Living type: data/<id>/horizon/entity_type/<name>.json with a vanilla hostile, villager/trader, wolf, cat or parrot template, attributes, box, sounds (horizon/docs/modding/src/how-to/content-mods.md:905-1060). Goals: entity_part + register_goals (horizon/crates/horizon-mod-vocab/src/parts/entities.rs:249, entity/goals.rs:105; native only), remove species goals with mob_remove_goal (horizon/crates/horizon-mod-vocab/src/host/mobs.rs:304). Per-type tick: hooks/general_entity_tick.rs:31. Saved data: attachments. No iron golem or bat template listed. (b) declare_general_entity (horizon/crates/horizon-mod-vocab/src/parts/entity_types.rs:175): free type, saved payload, own tick, but no template AI; the mod moves it. Prior example: none. Fallback: zombie template for golems and brainy zombies, vex/blaze/ghast for wisps and fire bats, species goals removed.
- **Entity rendering:** SUPPORTED. register_entity_renderers (horizon/crates/horizon-mod-vocab/src/hooks/register_entity_renderers.rs:81), EntityRenderer::submit (client/entity_renderers.rs:294), drawing cube/block/item/model_part (horizon/crates/horizon-mod-vocab/src/host/draw.rs:671,689,721,843). It replaces the template's model and held items, so draw held items yourself. Covers thrown, living and general types, not boats or minecarts. Prior example: none.
- **Steered carpet (deferred with the Flying Carpet):** PARTLY. entity_start_riding (horizon/crates/horizon-mod-vocab/src/host/entities.rs:1376), entity_set_velocity :1122, entity_move_self :1131. entity_controlling_passenger answers only for boats and mobs (horizon/crates/horizon-client/src/game/modding/native_entity_riding.rs:345), so a general entity has no built-in steering. Input: movement_input on the client (horizon/crates/horizon-mod-vocab/src/hooks/movement_input.rs) sent by mod packet; the server hook player_input is documented for guests only (hooks/player_input.rs:5), single player unconfirmed. No client prediction for custom entities (client/entity_renderers.rs, EntityRenderState doc), so expect lag. Prior example: none. Fallback: general entity moved in general_entity_tick from the packets, or a worn/held flight item.
- **Projectiles and beams:** SUPPORTED. snowball-template entity_type + spawn_projectile_from_rotation (horizon/crates/horizon-mod-vocab/src/host/projectiles.rs:33) + own renderer; world beams/lines/quads: WorldDrawContext (horizon/crates/horizon-mod-vocab/src/host/draw.rs:919; beam :940 is a vertical beacon beam, so wand beams use lines/quads or pipeline_quads). Prior: mods/equivalent_rust_2/hooks/src/glue/projectile.rs (vanilla snowball).
- **HUD and overlays:** SUPPORTED. register_gui_layers + gui_layer_draw (horizon/crates/horizon-mod-vocab/src/hooks/register_gui_layers.rs:40, gui_layer_draw.rs:15); in world: render_level_stage (horizon/crates/horizon-mod-vocab/src/hooks/render_level_stage.rs:34), submit_custom_geometry.rs:41. World quads are untextured; textured nodes need pipeline_quads (a mod shader). Prior: mods/not_enough_items/hooks/src/glue/overlays.rs:66 (world), panel.rs (gui_render_post).
- **Particles and sounds:** SUPPORTED. assets/<ns>/particles/<path>.json + register_particle_providers (horizon/crates/horizon-mod-vocab/src/hooks/register_particle_providers.rs:65); server send_particles (horizon/crates/horizon-mod-vocab/src/world/types.rs:2086), client add_particle (horizon/crates/horizon-mod-vocab/src/host/effects.rs:146). Sounds: assets/<id>/sounds.json. Prior: sounds in equivalent_rust_2, inrustrialcraft_2, railcraft; particles only vanilla (equivalent_rust_2/hooks/src/glue/harvest.rs:513).
- **Saved data and world ticks:** SUPPORTED. AttachmentType<T> on Level, Chunk, Player, Entity; sync and copy_on_death (horizon/crates/horizon-mod-runtime/src/attachments.rs:437; horizon/docs/modding/src/concepts/attachments.md); OwnerAttachmentType for research only its player gets (attachments/owner.rs:18). Tick: level_tick_post (horizon/crates/horizon-mod-vocab/src/hooks/level_tick_post.rs:9). Prior: mods/railcraft/hooks/src/glue/carts.rs:97, mods/buildrust/hooks/src/lib.rs:16.
- **Spawns, structures, trees, villagers:** SUPPORTED, partly in code. Features and add_spawns by data/<ns>/neoforge/biome_modifier (horizon/docs/modding/src/how-to/content-mods.md:1331-1346); spawn rule declare_spawn_placement (horizon/crates/horizon-mod-vocab/src/parts/spawn_placements.rs:35); code features register_feature_type (parts/features.rs:28); structures register_structure_type (parts/structures.rs:31). World generation has no Host: an aura node must be registered later, e.g. chunk_load with `new`. Professions: hook register_villager_professions (horizon/crates/horizon-mod-vocab/src/hooks/register_villager_professions.rs:15) plus trade_set/villager_trade data; JSON alone registers none. Prior: six mods have biome_modifier features (e.g. mods/railcraft/content/data/railcraft); none for spawns, structures or professions.
- **Enchantments:** SUPPORTED. data/<ns>/enchantment/<name>.json (horizon/docs/modding/src/how-to/content-mods.md:1298); behaviour in ordinary hooks reading the stack, or enchant_effect_v2 (horizon/crates/horizon-mod-vocab/src/hooks/enchant_effect_v2.rs:26, main-hand melee post_attack only). Prior: mods/rustpower_2/content/data/rustpower_2/enchantment/, hooks/src/glue/vorpal.rs.
- **Thaumonomicon:** SUPPORTED. mod_screen_open (horizon/crates/horizon-mod-vocab/src/host/screens.rs:120), no inventory slots; draw in screen_render_post, clip with push_clip (horizon/docs/modding/src/how-to/client/screen-clipping.md), clicks/drag/wheel by screen hooks. Pages are the mod's own state. Prior: mods/computercraft/hooks/src/glue/screen.rs:178, printout.rs:97.

- **First-person hand drawing:** SUPPORTED by the hooks `render_hand` (horizon/crates/horizon-mod-vocab/src/hooks/render_hand.rs: one hand, its pose, drawing in it, cancelling vanilla's) and `render_arm` (render_arm.rs), for the Thaumometer and the research notes.
- **Block entity renderers:** supported by the hook `block_entity_submit` (horizon/crates/horizon-mod-vocab/src/hooks/block_entity_submit.rs), with `block_entity_render_bounding_box` and `block_entity_view_distance`. Prior: mods/buildrust/hooks/src/glue/laser.rs, quarry.rs (read only).

Decisions: golems and brainy zombies are living types on the zombie template, wisps and fire bats on vex or blaze, species goals removed, own goals and renderer. The carpet is deferred. Aura nodes and research are attachments; nodes are created at `chunk_load` with `new`, not in world generation.

### Test commands

Not in the original. For operators only (level 2), so that scenarios can set up what the world makes by itself. All under `/thaumrust_3`; contracts, code and tests use exactly these forms:

- `node add <x y z> <level> <base> [normal|pure|dark|unstable]`: a node exactly there
- `node clear <x y z>`: removes every node that serves the position
- `node level <x y z>`: answers the nearest node's level
- `node flux <x y z> <aspect> <amount>`: adds flux to the nearest node
- `node info <x y z>`: answers the nearest node's level, base, type and its flux by aspect
- `node drain <x y z> <amount>`: takes that much vis from the nearest node
- `flux_event <x y z> <aspect> minor|moderate|major`: runs one such event at the nearest node
- `node list <x y z> <range>`: every node in range with position, level, base and type; `node info` answers the position too
- `generate <x> <z> trees|structures|aura|cinnabar|amber|infused`: runs that step of new-chunk generation on the chunk that holds that block position
- `config get|set <option> [value]`: reads an option of the mod's config, or changes it in memory until the server stops (the file is not written)
- `aspect set|get <x y z> <aspect> [amount]`: what a crucible, alembic or jar holds
- `vis <player> <amount>`: the vis stored in the wand in the main hand
- `research <player> give|take|list <key|all>`

`aspect get` answers `<aspect>: <amount>`, 0 when there is none. Aspect names are the lower-case EnumTag constants. `node flux` with 0 adds nothing and answers `<aspect>: <amount>`, that node's flux after it; every other `node` command answers with the state after it. Recipe NBT matching is proven by unit tests, not in play. So are rules that need a second player, a rejoin, a tooltip's text or which sound was played.

Built by lk-test-commands, `research` by o3-research-player.

## 9. Uses from rekkit_core

`inventory` (stacks, grids, golem inventories), `side` (`Direction`), `frequency::DyeColor` (markers, candles, warded stone), `multiblock` (section 3; the patterns are fixed, so check it takes mixed blocks), `util` (`TickTimer`, `XorShift64`), `hooks`. Aspects, vis and research stay in this mod; no other queued mod is known to need them.

## 10. Open questions

1. The licence is not in the archive. A person must settle it before original art ships.
2. Does the engine support the five things listed under Hooks?
3. Tin and silver nuggets are marked shared with rustpower_2 and lead with thermal_expansion. Without those mods the metals are missing, so their crucible recipes and cluster smelting must switch off, as the original's do. Is that wanted?
4. How fast is "very slowly" for node regeneration? The policy gives no number.

### Deferred

By the person, 2026-12-27; no ticket builds them, and the outline lists them under `deferred`.

- `flying_carpet`, item and entity: left out for now. In the original no player can get it: no recipe, loot, research, use action or creative tab entry.
- `rod_of_the_nine_hells`: creative only in the original (no recipe, loot or research), so it waits.

<!-- parts:begin (make spec-merge writes this; edit the part files) -->
## Part details

### biome_gen

### Extrabiomes biome API

The mod registers no biome of its own. `extrabiomes.api` (`BiomeManager`, `Biomes`, `GetBiomeIDEvent`) is another mod's interface, bundled so that Thaumcraft compiles and runs without ExtrabiomesXL.

`CommonProxy#registerBiomes` uses it: after the vanilla biomes it asks `Biomes.getBiome("<name>")` for each ExtrabiomesXL biome and, when present, gives it an aura level, an aspect and its tree flags, as it does the vanilla ones. `BiomeManager`'s weighted tree and grass methods belong to that API; no use of them was looked for.

The port needs none of the three classes. A biome of another mod gets its aura data from the table in "Biome aura data", by tag, and unknown biomes the default (200, air).

### block_entities

Vis cost, flux and node calls below (`AuraManager#decreaseClosestAura`, `#addFluxToClosest`) belong to the aura system; aspects are `ObjectTags`. GUI positions are from the GUI's top left, sizes in pixels. Unless said otherwise a GUI is 176x166, its background is drawn from (0, 0) of its own sheet, and it draws no gauge.

### Crucible block entity

**Port rule:** (2026-12-27, deliberate change) an item without aspects is thrown back out whole, with the pop sound (TileCrucible#attemptSmelt has a branch that throws such an item back, but getBonusTags never returns null, so it never runs and the original swallows the item; restore the whole stack, which the original has already emptied by then). Also from the Java: an arcane alembic can only be placed beside a crucible.

`TileCrucible`, `BlockCrucible:49-74`, `:161-196`. State: heat 0-200, water 0-1000 with a "full" flag, aspects (no cap; over 500 it leaks).
- Fills with a water bucket or other water container by right-click (only when not full; the container empties), or by pipes from any side: 1000 mB, nothing accepted once full; it never drains. The original takes any liquid into an empty one and counts it as water at 1000.
- Full and with lava or fire directly below: heat rises 1 + 2 per bellows each tick up to 200, and it boils above 150 (151 ticks from cold with no bellows). Without a heat source it loses 1 a tick. Without water it does not heat.
- Boiling: an item falling in is melted whole, adding its aspects times the stack size (bubble sound); an item with no aspects is thrown back up at 0.35 with a pop. A living entity (not a tallow golem) takes 1 damage (`lh.m`: confirm the type) every 10th contact, 1 in 25 of those adds 1 Flesh.
- Over 500 aspects: each tick 1 random point leaves as flux to the closest node, until 500 remain.
- When anything takes aspects (a wand recipe), or the block breaks, the rest spills: first into alembics on the four sides already holding that aspect, then into any that take it, the remainder as flux. The crucible ends empty, dry and cold.
- Output full does not apply; input runs out: it stays hot and waits. Saved: heat, water, liquid, aspects.
- Bellows on the four sides are counted on placing, neighbour change and spill. Fluid surface: 0.7 of the height (scaled by water while filling) plus up to 0.3 for aspects/500, capped at 1.0; froth, bubbles in an aspect's colour, and overflow over the rim above 500 are particles. No GUI.

### Arcane Alembic block entity

`TileAlembic`: holds one aspect, 16 at most. Takes any amount up to its room when empty or already that aspect, returns the rest. Filled by an adjacent crucible's spill, emptied by glass phials and tallow golems (`ItemEssence`, other parts). Taking more than it holds takes nothing. Broken with contents: they become flux. Full: it refuses, so the crucible's rest becomes flux. No GUI, no energy, no pipes. Saved: aspect, amount.

**Corrected from the Java (2026-12-27):** It is placed only beside a crucible, never by clicking the crucible's top or bottom, and turns to it (BlockCrucibleItem:25-91).

### Warded Jar block entity

`TileJarFillable`, `BlockJar:51-87`: holds one aspect, 64 at most, same rules as the alembic. Broken with contents it drops one Jar of Essentia carrying the aspect and amount; empty it drops itself. Fill level and the aspect's colour show through the glass. A right-click with an empty hand does nothing (`BlockJar:136-185` rings and wobbles the brain jar only); a hit makes a still jar wobble (`addBlockHitEffects:90-124`). No GUI. Saved: aspect, amount.

### Brain in a Jar block entity

`TileJarBrain`, `BlockJar:136-186`: pulls experience orbs from 6 blocks around (strength falls to nothing at 7) and eats those touching it, up to 1000 xp; at 1000 it stops pulling and eating. Right-click gives back a random 0 to min(xp, 63) xp as orbs and stops eating for 40 ticks. Broken, it drops all its xp as orbs. The brain turns to a player within 6 blocks or an orb, and sighs every 5-30 s. Saved: xp. No GUI.

**Corrected from the Java (2026-12-27, second round):** Broken, it also drops the jar itself, without xp (BlockJar#getBlockDropped:85-87).

### Arcane Bore block entity

`TileArcaneBore`, `ContainerArcaneBore`, `GuiArcaneBore`. Two slots: a Wand of Excavation (0) and a pickaxe (1).
- Digs only while redstone powers it or its base, both slots hold a tool with more than 1 durability left, and a node is in range. It mines blocks in front of its face, out to 64, in a disc of radius 2 + the wand's Potency (width shown = 1 + 2 x radius), sweeping a spiral of 2 degrees a step.
- Each block takes max(10 - speed, floor(hardness x 2) - speed x 2) ticks, speed = the pickaxe's Efficiency. It skips air, unbreakable blocks (hardness below 0) and those with no collision; a block in the way of the target is mined instead. Every third block costs 1 vis from the closest node; with no node or vis it stops finding blocks.
- Drops: Fortune = the higher of the wand's and the pickaxe's; Silk Touch gives the block; the Pickaxe of the Core turns ore into native clusters at 0.275 + 0.075 x fortune. Items lying within 1 block of the hole are collected too. Each block costs 1 damage on both tools.
- Output: into the inventory in the base's facing direction, through the side facing the base; if there is none or it is full, thrown out of the base that way.
- Self-repair, server side: a wand with Charging gains 5 durability per 50 ticks for 1 vis; a pickaxe with Repair 1 / 2 gains 1 per 40 / 20 ticks (faster above 2: 20 - min(15, 2 x (level - 2))) for 1 vis. These run without power.
- Facing: any of six, changed with a wand; the head swings to it. Right-click without a wand opens the GUI. Sides: no energy, no fluids; hoppers use the two slots from any side (the port must keep each slot to its tool).
- Saved: orientation, base side, both slots. Wrong with a 1-durability tool: idle, not broken.
- GUI: `gui_arcanebore.png`, 176x141, slots wand (26, 18), pickaxe (74, 18), player inventory below. No gauge: a 16x16 mark from (184, 0) covers a slot whose tool is nearly broken. Half-size text at (112, 8): "Width: n", "Speed: +n" (10 lower), "Other properties:" (24), then "Native Clusters", "Fortune n", "Silk Touch" as they apply.

**Corrected from the Java (2026-12-27):** Without a node in range it still digs two blocks before it stops: it asks for vis only on every third block, and 0 vis is always granted (TileArcaneBore:456, AuraManager:256). It stands only on a bore base and drops with its tools when the base goes (BlockWoodenDevice:230-243).

**Corrected from the Java (2026-12-27, third round):** Decided: when only part of a stack fits in the inventory, the rest drops as an item; the original loses it (TileArcaneBore:247-250).

### Arcane Bore Base block entity

`TileArcaneBoreBase`: stores only the horizontal direction items leave by (default north), turned with a wand. It carries redstone to the bore above or below it and has no slots or GUI. Saved: orientation.

### Infernal Furnace block entity

`TileArcaneFurnace` in the centre block (meta 0) of the built structure. 32 stacks, no GUI and no pipe or hopper access: items fall in from the top (`BlockArcaneFurnace:65-97`).
- An item that smelts is stored, stacking; one that does not is burnt with a fizz. With all 32 slots taken the item stays lying on top. A living thing in it takes 3 lava damage and burns 10 s.
- One item every 80 - 20 x bellows ticks (bellows two blocks out on the four sides, at most 3: 80, 60, 40, 20), needing no fuel. Each costs 1 vis from the closest node; without vis the item stays and is tried again next cycle.
- The result flies out of the front (toward the iron-bars block, meta 10) with the recipe's xp. Items with a smelting bonus also give nuggets: with no bellows 1 in 4 for one, else one coin flip per bellows; items on the exclusion list give none.
- Each smelt has 1 in 15 + 5 x bellows chance of 1 Fire or Evil flux to the closest node. Saved: items, cook time. Empty: idle.

**Corrected from the Java (2026-12-27):** When a checked cell is gone, every cell turns back to its own block, the lava vanishes, one Blaze appears above it and the stored items are lost (BlockArcaneFurnace:99-158).

**Corrected from the Java (2026-12-27, third round):** As in the original, the cell south of the heart and the one above it are not checked (BlockArcaneFurnace:121).

### Arcane Pressure Plate block entity

`TileArcanePressurePlate` extends `TileOwned` (owner and access list). One setting, 0-2, changed by right-click by the owner or a full-access ("1") player, others get nothing: "It will now trigger on everything.", "...everything except you.", "...just you." Setting 0 reacts to every entity, 1 to living things that are not the owner or on the list, 2 to the owner and the list. The plate's area is 2 pixels in from each side, 4 high. Emits redstone while pressed. Saved: setting, owner, list. No GUI.

**Corrected from the Java (2026-12-27):** It senses 4 pixels high, not 4 blocks (BlockWoodenDevice:453-461). Kept different on purpose (2026-12-28): a guest on the plate's list also opens an arcane door beside it; in the original a slip in the code stops that.

### Arcane Worktable block entity

`TileArcaneWorkbench` (on `TileMagicWorkbench`): 3x3 grid (0-8), output 9, wand 10. The output first shows the vanilla recipe for the grid; if none, the arcane recipe when the wand's charge covers its cost less the player's discount (up to 50%). Taking it uses the vis. Grid and wand stay in the block when closed.
- GUI: `gui_arcaneworkbench.png`, 176x176, output (124, 29), wand (124, 61), grid (30, 17) step 18, player inventory at (8, 94). No gauge. Half-size centred text: "n vis" the wand holds at (132, 77), the recipe's cost at (132, 49). Too little charge: the result is drawn dim at (124, 28), with "Insufficient charge" or "This wand is too weak" at (132, 82).
- A wand on it lies on the block's top.

**Corrected from the Java (2026-12-27):** It charges the wand on it from the closest node at the wand's own interval (TileMagicWorkbench:137-148). Hoppers neither fill nor empty it (0 slots on every side, :133-135). Deliberate change: breaking it drops the ingredients and wand but never the uncrafted result (Utils#dropItems:830 drops both, a dupe).

### Arcane Bellows block entity

`TileBellows`: no inventory. Speeds a crucible beside it (+2 heat a tick each) and an infernal furnace two blocks away. On a vanilla furnace it adds 1 cook tick every 3 ticks while it is cooking (progress 1-198), so a smelt takes about 150 ticks, using no more fuel. Pumps from 1.0 down to 0.35 by 0.075 and up by 0.025 a tick, wheezing at the top. Faces the thing it serves. Saved: orientation, whether it is on a vanilla furnace.

### Hungry Chest block entity

`TileChestHungry`, `BlockChestHungry:90-114`: 27 slots, the vanilla chest GUI titled "Hungry Chest" (slots from (8, 18) step 18). An item entity that touches it is stored with an eating sound and the lid snaps open; what does not fit stays outside. Never joins into a double chest. Hoppers use every slot from every side. Spills its contents when broken. Lid opens 0.1 a tick with the chest sounds. Saved: items.

### Crystal cluster block entities

`TileCrystal` (six clusters): one side, the one it hangs on. Every 300 s (the first after a random part of that) it gives 1 vis to the lowest node in range, up to 110% of its base level. Five crystals in the cluster's colour; the mixed one has one of each. No GUI. Saved: orientation. The original counts wall-clock time; the port counts game ticks (6000).

### Crystal Core block entity

`TileCrystalCore`, the node magnet's heart. Inactive until built with a wand; then spins up (speed + 0.001 + speed/100 a tick to 1.0, down 0.01 a tick) and from 0.9 on, every 20 ticks: checks its eight pillar blocks (the corners one and two below), finds the closest node within 24 blocks, and pulls it 1/20 block toward itself; every 80 ticks costs the closest node 1 vis. With a node under 0.2 blocks away it takes it in fully and stops. Broken pillars, or no node: it stops and must be built again. Shows a beam to the node, runes on the pillars, the core rising by its speed. Saved: active, speed, node.

**Corrected from the Java (2026-12-27):** It drops a nether star and 20 shards (BlockCrystal#getBlockDropped).

### Crystal Capacitor block entity

`TileCrystalCapacitor`: stores 100 vis. Every 5 s (100 ticks in the port) it takes 1 vis from the first node in range above its base level, or gives 1 to the first one below. Full: takes none. Empty: gives none. No GUI; brightness shows the amount. Saved: storedVis.

**Corrected from the Java (2026-12-27):** In range means within the node's full base level in blocks, not base / 4 (AuraManager#getAurasWithin:235-242). It keeps its vis on its item (BlockCrystal:171-187).

### Empty Space block entity

`TileHole` (on `TileMemory`), what the Portable Hole makes: remembers the block and block entity it replaced and puts them back after 120 ticks. A hole with depth left opens the 3x3 ring around itself (one deep) and the next block along its direction on its first tick, until depth or an unbreakable block ends it. No collision, unbreakable, no item. Its walls show the moving star field where they touch solid blocks, with sparkles at the edges. Saved: old block, its data, countdown, count, direction.

**Corrected from the Java (2026-12-27):** A hole never replaces a block that has a block entity, so it never holds a chest (ItemPortableHole:45, :52).

### Infusion altar screen

`GuiInfusionWorkbench`, `ContainerInfusionWorkbench`: 176x187, `gui_infusionworkbench.png`; output (132, 28), wand (132, 61), grid (36, 8) step 20, player inventory at (8, 106) and the hotbar below. Takes arcane recipes first, then infusion. For an infusion recipe its aspects are drawn in a row of 16x16 icons at (24 + 16 x n + 8 x (5 - count), 72) with their amounts, pulsing faint when the altar has not found enough; hovering names the aspect. Charge text at (140, 77), cost at (140, 49), dim result and warnings as on the worktable. No gauge.

### Research table screen

`GuiResearchTable`, `ContainerResearchTable`: 240x242, `guiresearchtable.png`; five item slots (15, 16) step 24 down, notes (75, 65), paper (75, 97), player inventory (40, 160), hotbar (40, 218). Not gauges: the research button at (76, 40), 15x15, from (241, 0) when usable, (241, 15) when not (150 ms between presses); the switch at (51, 130), 29x7, from (109, 246) "Cursory" or (87, 246) "Thorough". Button ids: 0 research, 1 switch. The five offered aspects show at (48, 32 + 16 x n) with amount and bonus, faint after 10 failures. The notes' aspects orbit (167, 76) at 15 + 40 x progress pixels, unknown below 20-30% progress, joined by shaking lines that steady with progress and boxed when finished. Hovering (103, 12) 17x17 unrolls the parchment: the research's text, in the enchanting alphabet below 50% total progress.

### Hand mirror screen

`GuiHandMirror`, `ContainerHandMirror`: 176x166, `guihandmirror.png`, one slot (80, 24). An item put in goes to the linked mirror at once; the mirror itself put in closes the screen; if it cannot be sent it stays and comes back on closing.

### Golem screens

Right-clicking a golem opens its screen (176x166, golem drawn at (51, 75) in a fixed pose, a wood golem without the intelligence core with its head hanging); a worker pauses while it is open. The `display type` 2 (`getGolemTypeForDisplay`) is a golem with the intelligence core.
- Colour picker: arrows 8x8, minus at (139, 10), plus at (153, 10), ids 0 and 1, through none, 0-15; swatch 6x6 from (200, 0) tinted at (147, 11); the name above on hover ("Any color").
- Clay (`guigolemclay.png`): slot (142, 22); with intelligence also (129, 48), (155, 48) and an amount switch at (102, 50), 18x13, id 2 ("Precise amount" / "Any amount"). "What do you want me to keep in this container, Master?"
- Stone (`guigolemstone.png`): the same slots, no switch. "Master, should I move everything from this container, or something specific?"
- Tallow (`guigolemtallow.png`): slot (144, 22), with intelligence (144, 48); its picker is 2 further right. Text by tallow type (water or essences).
- Wood (`guigolemwood.png`): only with intelligence slots (144, 16), (144, 44).
- Iron guardian (`guigolemiron.png`): no slots; with intelligence four 13x13 checks at (124, 5 + 16 x n): Monsters, Animals, Players, Creepers, ids 0-3.
- Advanced clay and stone (`guigolemclay2.png`, `guigolemstone2.png`): six slots at (97, 17), (125, 17), (153, 17), (97, 54), (125, 54), (153, 54), each with its picker at (94 + 28 x c, 5 + 37 x r) and 14 right of it (ids 0-5 down, 6-11 up); clay also the switch at (72, 62), id 22. One of six silly lines, picked on opening.

### Thaumonomicon map screen

`GuiResearchWindow`: 256x230, `gui_research.png` over `gui_researchback.png`. A map dragged with the mouse, view 224x196 at (16, 17), one research per 24-pixel cell at its column and row, clamped to the used area; it reopens where it was closed. Frames 26x26 from row 230 by kind: normal x 0, special + 26, stub 54, lost 86. Finished: full bright; can be learnt: pulsing; not yet: nearly black; hidden ones not learnt are not drawn. Parents and siblings are joined by lines (grey finished, pulsing green when open). Hover shows name and text (unlearnt ones in the enchanting alphabet), "Research Completed!" or "Missing research". Clicking a finished one with pages opens its pages.

### Thaumonomicon recipe pages

`GuiResearchRecipe`: 256x181 drawn at 1.3, `gui_researchbook.png`, overlay `gui_researchbook_overlay.png`. Two pages at a time from `research.xml`, arrows at the bottom corners, Esc or the inventory key back to the map. Page kinds: text, crucible (result, cost "n vis", its aspects), crafting, arcanecrafting, infusioncrafting, compoundcrafting (a structure in layers). Lists of alternatives change every second. Hovering an ingredient shows its tooltip and, if another finished research makes it, "Click for research", which opens it. Warded stone, glass and door pages are stamped "NERFED" when the config turns warding off.

### Research completed popup

`GuiResearchPopup`: a 160x32 achievement-style box sliding in at the top left for 3 s: "Research Completed!", the research's name (shrunk to 125 pixels) and its icon; several queue. The Thaumonomicon then opens at the last one.

### Block entity renderers

Models are the original's `Model*` classes. Sheets under `thaumcraft/resources/`: alembic.png, Bore.png (bore, base; vortex.png in the head, jar.png on it), worktable.png, bellows.png, chesthungry.png, table.png, restable.png, crystal.png (clusters, core), crystalcapacitor.png, jar.png with jarbrine.png and brain2.png, ss_core.png (wand on a table, mirror face), the water tile for the crucible.
- Moves: the bore's turning head and spinning emitter with two beams while digging; bellows pumping; the chest lid; the core spinning and rising; jars wobbling; the brain turning and bobbing; the wand floating over the infusion altar.
- Magic mirror (linked) and empty space draw the end-portal star field (16 layers) on their faces; an unlinked mirror a flat glass.
- `TileFloatingCrystalRenderer` has no user in the original: do not port it.
- `TileTableRenderer` turns the table a quarter for meta 1; `TileResearchTableRenderer` turns four ways and lays the parchment and the inkwell on top.

### block_entities2

None of these blocks takes or gives energy or fluids. The altar reports no slots to any side (`getSizeInventorySide` 0): hoppers and pipes do nothing. The research table is a plain 7 slot inventory open to every side. Vis and flux calls belong to the aura system, aspects are `ObjectTags`. Names of vanilla blocks and effects below are read from obfuscated 1.4.7 ids; the contract writers confirm them.

### Infusion Altar block entity

`TileInfusionWorkbench` on `TileMagicWorkbench`, `BlockInfusionWorkbench:145-242`. Eleven slots: grid 0-8, output 9, wand 10; only the north-west cell (part 1) has them.
- Structure: a flat 2x2 of Arcane Stone Blocks; a casting wand on any of them forms it for 25 vis, trying the square to the north-west first. Parts 1 north-west, 2 north-east, 3 south-west, 4 south-east. No rotations. Short of vis, nothing happens.
- One part gone: the others turn back to Arcane Stone Blocks with a fizz and smoke, part 1 throws out the grid and wand (never the output). Each part drops one Arcane Stone Block. Hardness 4, resistance 100, stone. Only the unformed block counts for a beacon.
- Right-click any part, not sneaking, opens the screen of part 1. Usable within 8 blocks.
- The wand recharges while it lies there, at its own interval (as on the Arcane Worktable).
- Aspect sources: while there is a wand and something in the grid, every 20 ticks it looks 12 blocks out sideways and 5 up and down for crucibles, alembics and warded jars. For each aspect only the one source holding most counts: amounts are never added together. It looks again whenever the grid changes.
- Result order: vanilla crafting; arcane, if the wand has the vis; infusion, if the wand has the vis and every aspect has a source with enough. Otherwise the output is empty.
- Taking the result: takes each aspect from its source, the vis (with the player's discount) from the wand, and one of each grid item, leaving container items. Vanilla crafting costs nothing.
- Runs out: no output, everything stays. The output is a preview, so it is never full. Number keys do not swap with the output or wand slot.
- Looks: coloured streams run from each source in use to the altar; the wand floats over it.
- Saved: all slots. Sources are found again after loading. Sent to clients: the wand and the aspects found with their source positions.
- Sprites (`ss_core.png`): unformed 54 on every side; formed tops and bottoms 48, 49, 50, 51 for parts 1-4, sides 52 and 53 as in `BlockInfusionWorkbench:31-84`.

**Corrected from the Java (2026-12-27):** Deliberate change, as on the arcane worktable: breaking it never drops an uncrafted result.

### Arcane Levitator block entity

`TileLifter`, `BlockLifter`. Lifts and cushions living things, boats and carts (whatever can be pushed; not dropped items) in the column above and below it.
- Range each way 10 blocks, plus 10 for each unpowered levitator stacked directly behind (below it for the upward range, above it for the downward). It stops at the first solid cube. Worked out every 200 ticks, and when the stack or its redstone changes.
- Above: upward speed below 0.35 gains 0.1 a tick. Below: falling speed is multiplied by 0.9 a tick. Both clear the fall distance.
- Redstone turns it off, and no longer lets it add to its neighbours' range.
- Costs 1 vis from the closest node per 101 entity-ticks; it works on without vis.
- Nothing saved: count and ranges start again on loading. No GUI.
- Looks: sprite 80 top and bottom, 81 on the sides, over an inner glow (`ss_world.png` 18), top tinted by shard colour 4, bottom 1, sides 5 (`BlockCustomOreItem.colors`), brighter while on. Sparkles above and below while it has range. Hardness 2.5, wood; the four sides are solid, top and bottom not.

### Marker block entity

`TileMarker`, `BlockMarker`: what golems look for, 16 colours. Every loaded marker is on a list by position and dimension, and leaves it when broken.
- Keeps three lists of neighbours, renewed every 100 ticks and on a neighbour change: containers on any side (one kind of container, class `anr`, only above and below: confirm which), jars on any side, and water: water blocks and tanks holding water.
- For a golem it answers which side of a container it touches, which is the side the golem uses.
- Nothing saved but the block. No GUI. Hardness 2.5, resistance 10, wood; drops itself.
- Looks: `ss_core.png` 64 on every side with 65 over it in the marker's colour (`BlockMarkerItem.colors`).
- Port: keep the list per dimension from loading and unloading, not a global map with a 20 tick delay.

### Magic Mirror block entity

`TileMirror`, `BlockMirror`, `BlockMirrorItem`. A pane 1/16 thick on any of the six faces of a solid block; it drops when that block goes. No collision, glass, hardness 2.5, no GUI.
- Linking: right-click a placed mirror that has no valid link with a mirror in hand: one of the stack becomes a linked mirror ("Linked to x,y,z in <dimension>"). Placing that one links both ways, across dimensions too, unless the other has been linked meanwhile. On an already linked mirror: "That mirror is already linked to a valid destination."
- Items: a dropped item that touches it with no pickup delay left goes to the other mirror and leaves it at 0.15 blocks a tick with a pickup delay of 20, whole stack at once, item data kept. Portal sound and dark motes at both ends.
- Cost: the closest node must have at least 1 vis or a sixteenth of the stack, whichever is more; then 1 vis is taken for each 16 items passed, counted over many stacks. Without vis, or with a broken link, the item stays where it is.
- The link is checked on every transport: the other must be there and point back, or this one unlinks. A dimension that is not loaded: nothing passes and the link stays.
- Breaking a linked mirror unlinks the other and drops a mirror that still knows its destination, so placing it again restores the pair.
- The dropped mirror names its own dimension, not the one it is linked to (original bug): the port names the destination's.
- Saved: linked, x, y, z, dimension, the item count towards the next vis. Item sprites 112 with 113, linked 112 with 115 (`ss_core.png`).

**Corrected from the Java (2026-12-27):** The vis is drawn from all serving nodes together, nearest first, all or nothing (AuraManager:302-318): use the shared draw.

### Hand mirror container

`ContainerHandMirror`, `ItemHandMirror#transport`. One slot. The item put in leaves at once through the linked mirror, as above, for the larger of 1 and an eighth of the stack in vis from the node closest to the player. Without that vis it stays in the slot and is given back on closing. If the mirror is gone the hand mirror loses its link: "Destination mirror is missing or misplaced. Link broken." Putting the hand mirror itself in closes the screen, and shift-click never moves a hand mirror.

### Nitor block entity

`TileNitor`, `BlockNitor`: a floating flame, light 15, outline 0.3 to 0.7, no collision, breaks at once, drops the Nitor item; middle-click gives the same. Drawn only by particles (two kinds of wisp, 1 in 3 and 1 in 5 ticks, and sparkles), so no block model. Nothing saved.

### Owned blocks

`TileOwned`: the owner and an access list, on warded stone, warded glass, the arcane door and the arcane pressure plate (which adds a setting). The player who places the block owns it.
- Access has two levels: 0 (iron key) may use it, 1 (gold key) may also link keys to give others access and, on a plate, change the setting.
- Keys (`ItemKey:43-138`): an unlinked key used by the owner (or by level 1 with an iron key) becomes a key for that block; used by someone without access it adds them at its level, on both halves of a door, and is spent. Messages for linking, access gained, "The key is not linked to this.", "You already have access."
- With `wardedStone` on, survival players cannot break these blocks, and whatever removes one another way is queued to be put back (`WorldTicker#addBlockToRestore`). A creative player can break them. The owner takes one back with a casting wand, which drops the item (`ItemWandCasting:150-189`); both halves of a door go.
- With it off: ordinary hardness (stone 10, door 15, glass 5), normal drops, any player's wand removes them.
- Saved: owner, access list. The original keys on names: the port saves the player's UUID with the name.

### Arcane Door block entity

`BlockArcaneDoor`, `ItemArcaneDoor`. A two-high iron-material door, owner and access on both halves. The owner and anyone with access open and close it by hand; others get "The door refuses to budge." and a fail sound. Redstone does nothing. Only an arcane pressure plate beside it moves it: pressed (3) opens, released (2) closes, and only if the plate's owner or access list shares a player with the door's. The original compares plain names with the plate's level-prefixed list, so a plate's guests never match: the port compares the player. Needs a solid block below; the hinge side depends on the blocks and doors beside it. Sprites 41 lower, 25 upper. `setResistance(999)`, which is an explosion resistance of 599.4 (times 3, divided by 5).

### Table and Research Table block entities

`TileTable`, `TileResearchTable`, `BlockTable`, `ItemInkwell:26-59`.
- Table: turns two ways by where the player looks; holds nothing; its top is solid. Hardness 2.5, wood.
- Structure: Scribing Tools used on a Table with another Table beside it (sides tried north, south, west, east) make the pair a Research Table and use the tools up, no vis. The clicked half holds the contents and points at the other. Four rotations.
- One half gone: the other becomes a plain Table, the contents drop, the Scribing Tools are not given back. Each half drops a Table.
- Right-click either half, not sneaking, opens the screen of the half with the contents. Usable within 8 blocks.
- Seven slots: 0-4 any items, 5 unfinished research notes only, 6 paper only. Shift-click moves to the first that takes it. Any side accepts items, slot limit 64.
- The five offered aspects: the aspects of the five items added up (one of each stack), the five largest, each with the bonus of the next section.
- The button: with no notes, a research matching the offered aspects is picked and notes are made from one paper (no paper: nothing). Then the notes progress by the chance, with amounts plus rounded bonuses. Finished notes become a Discovery (damage + 64), which the notes slot refuses but keeps.
- After every press each of the five item stacks loses one by the loss chance, also on success. Safe ("Cursory") 15% success and 25% loss, unsafe ("Thorough") 55% and 75%, both config.
- Finished notes in the slot stop progress, yet items are still lost, as in the original.
- Saved: contents and the safe switch. Not saved: aspects and bonuses, worked out again on loading.

**Corrected from the Java (2026-12-27):** The aspects of the five items are merged, the larger amount of each kept, not added up (TileResearchTable:170, ObjectTags:96-106). Pressing the button on finished notes loses nothing (GuiResearchTable:350-361).

**Corrected from the Java (2026-12-27, second round):** A broken research table, either half, does give Scribing Tools back, with one use left (Utils#dropItems:852-862, BlockTable:64-84). Decided: the aspects and chances are worked out on loading too; the original leaves them empty until a slot changes (TileResearchTable:36-49).

**Corrected from the Java (2026-12-27, third round):** Decided: neither half of a finished research table can start a second one (ItemInkwell:29 checks only one of its states).

### Research table bonuses

`TileResearchTable:213-425`, worked out with the aspects each time the contents change. A bonus counts only for an offered aspect and stops at 5.0; a step that would pass 5.0 is not added.
- Place: Dark 1 at night with light under 4 and no sky; Light 1 by day with light over 11 and sky; Wind 1 each above half, 0.66 and 0.75 of the world height (128, 169 and 192 in the original, keep those); Weather 1 in rain; Weather, Power and Wind 1 in thunder.
- Living things within 15 blocks, each: airborne Flight 0.5; hurt Flesh 0.5; undead Death and Evil 0.3, Spirit 0.2; poisoned Poison 0.5, regenerating Heal 0.5, resistant Armor 0.5, night vision Vision 0.5, nauseous Flux 0.5; spider Insect 0.3; animal Beast 0.2; sheep Cloth 0.2; player Control 0.4; villager Control 0.3, Exchange 0.5; iron golem Armor and Weapon 0.5; blaze Fire 0.3; creeper Destruction and Flux 0.3.
- Blocks within 10, each, the first match in the Java's order: the list in `TileResearchTable:324-412` (jukebox Sound 0.5, beacon Control and Light 1, bookshelf Knowledge 0.5, diamond block Crystal and Valuable 1, and so on). Port it as a data table in that order.
- 9261 blocks are looked at per change: the port reads them once per change, never each tick.

### Arcane Ear block entity

`TileSensor`, `BlockWoodenDevice` meta 1. Hears vanilla note blocks.
- Right-click raises its note by one (0-24, then 0) and plays it. The instrument comes from the block below: stone bass drum, sand snare, glass hat, wood bass, else harp; set on a neighbour change. The port compares the instrument vanilla gives that block.
- When a note block within 64 blocks plays the same note and instrument, it gives redstone on every side, strong and weak, for 10 ticks; hearing it again starts the 10 anew. Other ears do not set it off.
- It sounds only with air above, but hears without.
- Saved: note and instrument, not the redstone count. No GUI. Drops itself.
- The original reads the world's private block event list every tick; the port listens for a note block playing.

### Golem containers

`ContainerGolem*`, slot places in "Golem screens". Opening one pauses the golem, closing lets it work again; the port must also resume it when the player leaves or disconnects. Every change clicks softly. The colour runs none (-1), 0-15 and round again, both ways.
- Slots: clay and stone 1, or 3 with the intelligence core; tallow 1 or 2; wood 0 or 2; both advanced 6; iron none.
- Shift-click moves between golem and player; stone, tallow and wood keep to the golem's own stack limit, clay does not. Tallow's second slot is left out of shift-click (original slip): the port includes it.
- Tallow works out what it carries again after every slot change and on closing.
- Iron: buttons 0-3 switch hostiles, animals, players, creepers.

**Corrected from the Java (2026-12-27):** Decided: the tallow golem has no second slot, and the advanced stone golem's limit of 1 also holds for shift-click (the original's merge forgets it, ContainerGolemStoneAdvanced:66). The iron guardian's players switch turns on only when the server allows PvP (EntityGolemWarrior:93-100).

### Shared containers

`ContainerArcaneBore` (wand of excavation slot, pickaxe slot, 8 blocks), `ContainerArcaneWorkbench` and `SlotCraftingArcaneWorkbench` are written up under their blocks in the first part. `SlotWorkbenchWand` takes only casting wands, `SlotLimited` only its item class, `ContainerDummy` is an empty stand-in for vanilla recipe matching. `TileMemory` is the base of the Empty Space.

### blocks

The blocks without a block entity of their own, and the owned ones (warded stone and glass). None has a GUI, takes or gives energy, items or fluids, or has a gauge. Every sprite is an index on `ss_core.png` or `ss_world.png`, as named. Vanilla blocks below are read from obfuscated 1.4.7 ids; the contract writers confirm them.

### Cinnabar Ore and Amber Bearing Stone

`BlockCustomOre` meta 0 and 7 (`ss_world.png` 16 and 19 on every side). Hardness 1.5, resistance 5, stone; both need an iron pickaxe (`setBlockHarvestLevel` 2).
- Cinnabar drops itself.
- Amber Bearing Stone drops 1 amber, with fortune 1 to 1 + level. Silk touch gives the block.

### Infused stones

`BlockCustomOre` meta 1-6: air, fire, water, earth, vis, dull. Hardness 1.5, resistance 5, any pickaxe.
- Looks: `ss_world.png` 17 on every side with 22 over it, tinted by `BlockCustomOreItem.colors` (air ffff7e, fire ff3c01, water 0090ff, earth 00a000, vis aa32fc, dull b0b0bc), the overlay at brightness 160. Hitting any but dull gives sparkles in its colour.
- Drops 1 or 2 shards of its own kind (dull: dull shards), up to 2 + level with fortune; never the block, silk touch does nothing. Xp 3 to 7, more with fortune.
- On a random tick, 1 in 500, it looks at the aura nodes in range, in order:
  - an element stone gives 10 vis to the first node at least 10 below its base level and turns dull;
  - else, 1 in 50, if a node is 100 or more above its base, the first plain stone touching it becomes the same infused stone, for 50 vis;
  - a dull stone takes 10 vis from the first node at least 10 above its base and gains an element: that of an infused stone touching it (air first, then fire, water, earth, vis), else 1 in 3 the biome's element, else one of five at random.

**Corrected from the Java (2026-12-27):** In range means within the node's full base level in blocks, not base / 4 (AuraManager#getAurasWithin:216-253).

### Magical saplings

`BlockCustomPlant` meta 0 and 1, `ss_world.png` 64 and 65, crossed planes, outline 0.8 wide and 0.8 high, breaks at once, drops itself.
- Soil: grass, dirt or farmland. It drops when the soil goes or when light is under 8 with no sky.
- Growth on a random tick with light 9 or more above: greatwood 1 in 25, silverwood 1 in 50. If the tree does not fit, the sapling stays. A grown greatwood is never a spider tree.
- Silverwood also costs vis: value 50-99, the closest node pays 1.5 times that; without a node that can pay it does not grow. The tree gets a new pure node of level value, one block above the sapling's place.
- Bone meal does nothing in this class. The elemental hoe grows them at once (`ItemElementalHoe:57-72`, 20 and 150 durability): `growGreatTree` and `growSilverTree` are shared functions.
- The silverwood sapling gives light 7, the greatwood none.

**Corrected from the Java (2026-12-27, second round):** The vis for a silverwood comes from all serving nodes together, nearest first, all or nothing (AuraManager:302-318): use the shared draw.

### Shimmerleaf and Cinderpearl

`BlockCustomPlant` meta 2 and 3, `ss_world.png` 66 and 67, shape and light rules as the saplings, light 7.
- Shimmerleaf stands on grass, dirt or farmland; Cinderpearl also on sand.
- Broken by hand: 1 quicksilver, or 1 blaze powder; with fortune 1 to 1 + level. Shears give the plant itself.
- Looks: pale blue-green wisps, 1 display tick in 3; smoke and flame, 1 in 2.

**Corrected from the Java (2026-12-27):** Besides the soil they need a light of 8 or open sky to stay (BlockCustomPlant:47-50).

**Corrected from the Java (2026-12-27, third round):** Decided: a player can plant cinderpearl on sand.

### Magical logs

`BlockMagicalLog`: greatwood (side 96, ends 97) and silverwood (98, 99) on `ss_world.png`. Hardness 2.5, wood, drops itself, lies along the axis of the face it is placed on (`BlockMagicalLog:51-69`).
- Both keep leaves alive and count as wood; silverwood gives light 7.
- Fuel: a greatwood log burns 400 ticks, a silverwood log does not (`Thaumcraft#getBurnTime` names meta 0 only). No burn properties are set, so fire does not spread to logs or leaves.

**Corrected from the Java (2026-12-27, third round):** Decided: both logs burn for 300, as any wooden block did in 1.4.7; the handler's 400 / none (Thaumcraft#getBurnTime:114-120) was never reached for a block of wood material (BlockMagicalLog:13).

### Magical leaves

`BlockMagicalLeaves`: greatwood 80, silverwood 82 on `ss_world.png` (81 and 83 are the opaque fast-graphics ones). Hardness 0.2, light opacity 1.
- Greatwood takes the biome's foliage colour; silverwood is always 8899aa, gives light 7 and sparkles, 1 display tick in 10.
- They decay when no log is within 4 blocks through leaves. Leaves placed by the player follow the same rule.
- Broken or decayed: a greatwood sapling 1 in 300, a silverwood sapling 1 in 500, fortune does not help. Shears give the leaves.

**Corrected from the Java (2026-12-27, second round):** Leaves placed by hand never decay (BlockMagicalLeavesItem:23-25 sets the bit that BlockMagicalLeaves:97 skips). Grown ones are checked only after a log or leaf nearby is broken (:249-251).

### Tallow candles

`BlockCandle`, 16 colours, `BlockMarkerItem.colors`. Hardness 0.1, light 14, drops itself.
- Outline 6,0,6 to 10,8,10 pixels, no collision. Stands only on a block with a solid top and drops when that goes.
- Looks: the body is `ss_core.png` 67 in the candle's colour, with 1 to 5 small drips around its foot chosen from the position; the wick is 66, uncoloured, 0.475-0.525 wide, from 0.5 to 0.625 high. Smoke and flame at 0.7 high on each display tick.

**Corrected from the Java (2026-12-27):** No collision, hardness 0.1; smoke and flame at y + 0.7; 1 to 5 drips and an uncoloured wick, sprite 66 (BlockCandle, BlockCandleRenderer).

### Arcane Wood Block

`BlockWooden`, `ss_core.png` 68 on every side. Hardness 2, resistance 10, wood, drops itself, counts for a beacon's base.

### Warded stones

`BlockWarded` with `TileOwned`, 16 colours, `ss_core.png` 96 on every side tinted by `BlockWardedItem.colors` (dye order, black 0 to white 15). All are named "Warded Stone Block" with the colour as a tooltip line. Rules in "Owned blocks"; keys have no use on them.
- With `wardedStone` on: unbreakable, resistance 999, no drops, pistons cannot push it. Whatever removes it other than a creative player or its owner's wand is undone on the next world tick, with its owner (`WorldTicker:78-98`, `WorldTicker#addBlockToRestore`).
- The owner's casting wand takes it back as an item.
- With it off: hardness 10, drops itself, any wand takes it, not in the creative tab.

### Warded Glass

`BlockCosmeticOpaque` meta 2 with `TileOwned`. As warded stone, but hardness 5 with the switch off, and no drop when broken even then: only a wand gives it back.
- Looks: `ss_world.png` 34, see-through, with a frame strip 3 pixels wide from sprite 50 along each edge where the block beside it is not warded glass, so a wall of it has one frame round the outside (`BlockCosmeticOpaqueRenderer:31-76`).

### Amber Block and Amber Bricks

`BlockCosmeticOpaque` meta 0 and 1, `ss_world.png` 32 and 33 on every side, see-through, light opacity 3. Hardness 1.5, resistance 5, stone, solid on every side, drops itself.

### Obsidian Totem and Obsidian Tile

`BlockCosmeticSolid` meta 0 and 1, hardness 35, resistance 999, stone, drops itself. Tile: `ss_world.png` 41 on every side. The totem has 41 on top and bottom; its sides (`BlockCosmeticSolid:40-51`):
- another totem above it: 46;
- none above but one below: a carving, 42 + |(side + x%4 + y%4 + z%4) % 4|, sides 2-5 being north, south, west, east, so each side differs and it changes with the position;
- alone: 47.
The node magnet's pillars are made of these (`TileCrystalCore`), which accepts either meta.

### Flux Goo

`BlockFluxGoo`, 1 to 8 layers (meta 0-7), `ss_world.png` 15, see-through. Hardness 5, resistance 10, the "gore" step sound, light 4, drops nothing, not in the creative tab, no display name in the registry classes, on the portable hole's blacklist.
- No collision. Anything in it has its speed multiplied by 1 - 0.1 x meta each tick, and its fall distance too: meta 7 leaves 0.3.
- Ticks 5 ticks after it is placed or a block beside it changes, and on random ticks. Falling: over air, fire, water, lava or goo with fewer than 8 layers it drops one layer as a falling flux goo entity ("Falling flux goo"); where the chunks around are not loaded the whole block moves down at once.
- Spreading: with 2 or more layers it picks one of the four sides and would move one layer there, if `BlockFluxGoo#b` allows the cell. That method always returns false, so goo never spreads sideways, and a falling layer that lands on bare ground is lost. The port does the same.
- Looks: a surface like a fluid's, each corner as high as the highest of the four cells round it, (meta + 1) / 8, full where goo lies above.
- Nothing in the mod places it: spilled crucibles and flux events do not use this block. Creative only.

**Corrected from the Java (2026-12-27):** The block's state property is `layers`, 1 to 8.

### entities

### Golem base entity

`EntityGolemBase` (`EntityGolemWorker` adds only its step sound offset and a missing-items hook). Box 0.4 x 0.95, step height 1. Health 10; the Top Hat adds 5 (10 on the Iron Guardian). Speed 0.28, or 0.36 with the speed core; Bowtie x1.1, Iron Plating x0.88. Work range from home 16 blocks, 24 with the perception core, x1.2 with Spectacles. Carries 16 items, 32 with the strength core.

- `setup(type, colour, side)`: type is the core (0 basic, 1 speed, 2 intelligence, 3 perception, 4 strength). Home is the block it was placed at, `homeFacing` the clicked side; its home container is home minus that side's offset.
- Regenerates 1 health every 200 ticks (Iron Guardian 100; halved by the Fez), each costing 2 vis from the closest aura node; no vis, no healing.
- 48 or more blocks from home, or stuck inside a block, it teleports to a free spot with solid ground beside home and drops its path. Never despawns, does not drown, ignores one damage source (`lh.g`, read as cactus). While `paused` its AI stops; damage unpauses it.
- Right-click (`customInteraction`): an accessory is fitted and used up; the food `up.bc` (read as a cookie) is eaten, heals 5 and gives Speed I (600 ticks per pass, three passes that add up while under 2400); anything but a casting wand opens its GUI: 0 clay, 1 wood, 2 stone, 3 tallow, 4 advanced clay, 5 advanced stone, 6 iron; straw has none.
- Accessories exclude each other in pairs: Fez/Top Hat, Spectacles/Visor, Bowtie/Iron Plating. Dart Launcher, Visor and Iron Plating fit only the Iron Guardian.
- Saved: home, facing, colour, type, accessories, carried stack, owner, `Watched` (its filter or work inventory). On death it drops its inventory (`InventoryMob#dropAllItems`) and the carried stack. The experience duplication named under Golems is a bug to leave out: give no experience.
- Port: engine navigation, not a copy of `TCPath*`, the original's own copy of the 1.4.7 path finder. A golem that makes no progress towards its target gives that target up and goes home.

**Corrected from the Java (2026-12-27):** Saved under the original's keys: GolemType, Decoration, ItemCarried, Owner, Targets, TallowType. 16 / 24 blocks is getRange:160-167 only; tasks have their own reach: looking for items is 10, 16 with perception, x1.2 rounded down with Spectacles (AIGotoItemEntity:29-32). The other AIGoto classes have their own numbers too: read each.

### Wood golem entity

`EntityGolemWood`: gatherer. 10 health, 2 filter slots. Goals in order: avoid swelling creepers, swim, put the carried stack in the home container, pick up an item within reach, walk to a dropped item, open doors, return home. Sounds `golemwood`.

### Clay golem entity

`EntityGolemClay`: supplier. 15 health, 3 filter slots with amounts. Works out what the home container lacks (`getMissingItems`): the first filtered stack whose count there is below the wanted amount; both halves of a double chest count, a sided container is read through the home side. With `toggle` on it fetches every filtered item without counting. Takes from marked containers, puts into the home container. Sounds `golemstone`.

### Advanced clay golem entity

`EntityGolemClayAdvanced`: the clay golem with 6 filter slots, each with its own marker colour (-1 any) (`getColors`, `setColors`, `AITakeSupplyInvAdv`, `AIGotoSupplyInvAdv`). 15 health.

### Stone golem entity

`EntityGolemStone`: distributor. 15 health, 3 filter slots. Takes from the home container and carries to marked containers (`AITakeHomeInv`, `AIGotoProvideInv`, `AIPlaceProvideInv`). No creeper avoidance. Sounds `golemstone`.

### Advanced stone golem entity

`EntityGolemStoneAdvanced`: 6 filter slots, each with its own marker colour (`AIPlaceProvideInvAdv`, `AIGotoProvideInvAdv`). 15 health.

### Straw golem entity

`EntityGolemStraw`: harvester. 8 health, sound volume 0.3, no GUI. Walks to a grown crop (`AIGotoGrownCrops`) and harvests it (`AIHarvestCrop`). Sounds `step.grass`.

**Corrected from the Java (2026-12-27):** It replants only with the intelligence core, from the drops, also onto free farmland around the crop (AIHarvestCrop:83).

### Tallow golem entity

`EntityGolemTallow`: 10 health; its job is fixed when placed. Against a crucible it fills it with water (`AIFillCrucible`, `AIGatherWater`, `AIGotoWater`). Against an alembic it empties it (`AIEmptyAlembic`), fills jars (`AIPlaceInJar`, `AIGotoJar`), then takes phials to marked containers, and fetches glass phials (`getMissingItems`: up to 64). The job (`tallowType` 0 or 1) is saved.

**Corrected from the Java (2026-12-27):** Decided: one slot whatever its core. The original draws a second one past the end of its one-slot inventory (EntityGolemTallow:32, ContainerGolemTallow:12-14).

### Iron golem guardian entity

`EntityGolemWarrior` and `EntityGolemIronGuardian`: 40 health, armour 8 (+1 Visor, +4 Iron Plating, 20 at most), melee 4 (6 with the strength core), attack speed 20 ticks. Sounds `golemiron`.

- Targets are four switches in its GUI: hostiles, animals, players, creepers. Never its owner; the animals switch spares tamed animals and golems.
- Visor: its hits count as a player's (`recentlyHit` 60), so victims drop experience and player-only loot.
- Dart Launcher: adds `AIDartAttack`; a dart's damage is set to 0.4 x the melee strength, speed 1.6, spread 7.0 (3.5 with the perception core), sound `golemironshoot`.

**Corrected from the Java (2026-12-27):** The four target switches show and work only with the intelligence core (GuiGolemIron:47, :95). Darts are always 30 ticks apart with a range of 12, whatever the core (AIDartAttack:12-19 reads the core before it is set).

### Golem dart entity

`EntityDart`: an arrow with five smoke particles at launch and its own model (`RenderDart`).

### Angry zombie entity

`EntityBrainyZombie`: 25 health, 6 melee damage, armour 3 above a zombie's (20 at most), 1.25 x speed (and 1.5 x more as a baby). Hunts players and villagers within 24 blocks. Skin `bzombie.png`, `bzombievil.png` when a villager. Drops 0-3 rotten flesh (three even chances) and, half the time, a zombie brain, more often with Looting. Does not spawn in the Nether or the two mushroom biomes. Spawn weight 6, groups of 1.

### Giant angry zombie entity

`EntityGiantBrainyZombie`: 60 health, 15 experience, 8 damage plus up to 5 with anger. Anger starts at 1.0, rises 0.1 per hit to 2.0, falls 0.002 a tick; its size is (1.2 + anger) x a zombie's, so 2.2 to 3.2 times. Leaps at its target. Drops 12 even chances of 2 rotten flesh, a brain half the time, and as rare drop one of thaumium ingot, carrot, potato, amber. Only flux events make it (`AuraManager`).

### Wisp entity

`EntityWisp`: flying, 22 health, 5 experience, box 0.9. Drifts between waypoints within 16 blocks, only where the way is clear, not over liquid, with ground within 11 blocks below. Its aspect (`Type`, flux by default) sets its colour and whether it attacks first; any wisp turns on what hurts it. Within 16 blocks and in sight it zaps every 20 to 40 ticks: 4 damage at 66% on a still target, 3 at 40% on a moving one, with a bolt drawn to the target. A fire wisp is immune to fire. Gone on Peaceful. Drops wisp essence of its aspect. Made by flux events.

### Firebat entity

`EntityFireBat`: 5 health, box 0.5 x 0.9, immune to fire and explosions, takes 1 damage when wet. Always bright, trails smoke and flame. Hangs from blocks until a player comes within 4, then attacks players within 12. At reach, every 20 ticks: 10% it blows up (1.5, no block damage or fire) and dies, else half the time bites for 1, else sets fire for 2 seconds. Summoned ones (Rod of the Nine Hells, flux events) bite for 2 plus `damBonus`, burn for 4 seconds, take 2 damage while they have no target and drop nothing; others drop gunpowder. Spawns in the Nether, weight 10, groups of 1, light 7 or less.

**Corrected from the Java (2026-12-27):** Natural ones drop gunpowder; summoned ones drop nothing and take 2 damage while without a target (EntityFireBat:153-156).

### Alumentum projectile

`EntityAlumentum`: thrown by the alumentum item and by dispensers (`BehaviorDispenseAlumetum`). Explodes 1.5 on hitting anything; breaks blocks only when `mobGriefing` is on. Trail of `wispFX2` and sparkles; no model (`RenderAlumentum` draws nothing).

### Frost shard projectile

`EntityFrostShard`: shot by the Wand of Frost at speed 1 + Potency / 2. Damage is speed x its `damage`; twice `damage` squared against Firebats and two vanilla mobs (`qa`, `qd`, read as blaze and Enderman). In still water it turns that block to ice and is spent. Off a wall it bounces at about a tenth of its speed; on a floor it rests and goes after 200 ticks. A block of hardness 0 to 0.33 it hits (glass, leaves) breaks. Gravity 0.05, drag 0.99, 0.1 in water.

**Corrected from the Java (2026-12-27):** The shard flies at 1.5 x the speed it is given (EntityFrostShard:78); its damage field stays 1.0 (:20).

### Magic and following items

`EntitySpecialItem` is a dropped stack with its own gravity (0.04), 5 health and 6000 ticks of life; the crucible and the wand's Thaumonomicon conversion make it. `EntityFollowingItem` flies to an entity or point, faster as its `age` counts from 20 to 1, through blocks on the way to an entity, then falls as a magic item; it trails sparkles of its type, or bubbles for type 10. The elemental axe and shovel make it.

**Corrected from the Java (2026-12-27):** A magic item at rest hangs in the air: gravity is taken off only while its vertical speed is above 0 (EntitySpecialItem:58-60).

### Flying carpet entity

**Deferred** by the person, 2026-12-27: left out for now, with its item. No ticket builds it.

`EntityFlyingCarpet`: box 1.5 x 0.6, one standing rider. The rider's motion x 2.3 is added each tick, jump adds 0.03 up, sneak 0.03 down; at most 0.5 a tick on each horizontal axis, drag 0.9 (0.91 vertical), turning 20 degrees a tick at most. While moving it takes 1 vis from the closest node about every 41 ticks; it flies without vis too. Damage x 10 adds up and falls 1 a tick; above 40 it breaks and drops its item, at once for a creative player. It clears snow layers and lily pads it touches and pushes living things aside. Sparkle trail. Sneak lowers the carpet, so it must not also dismount.

### Falling flux goo

`EntityFallingFluxGoo` is not in `Config#initEntities`, and nothing refers to its renderer, `EntityFallingFluxGooRenderer`. `BlockFluxGoo` makes it. It takes one layer from the goo it starts in, falls at 0.04 a tick, and adds one layer to goo of fewer than 8 layers where it lands. New goo is placed only above a cell goo can fall into (`BlockFluxGoo#canFallBelow`); on any other ground the layer is lost. It goes after 300 ticks. Port: a general entity that is also drawn.

**Corrected from the Java (2026-12-27):** It carries the block's `layers` property, 1 to 8.

### items

Items of Thaumcraft 3 for 1.4.7. Sprites are `<sheet>#<index>`, `core` = `thaumcraft/resources/ss_core.png`, `world` = `thaumcraft/resources/ss_world.png`. "1 vis" means 1 vis from the closest aura node (`AuraManager#decreaseClosestAura`); nothing happens when no node can give it. Timers the original reads from the wall clock are given in ticks, 50 ms each.

### Casting wands

`ItemWandCasting` and its three tiers. Stack 1, no durability of its own, not repairable, held like a tool.

| Wand | Most vis | 1 vis every | Rarity | Sprite |
|---|---|---|---|---|
| Apprentice | 50 | 10 ticks | uncommon | core#128 |
| Adept | 250 | 7 ticks | rare | core#129 |
| Thaumaturge | 1000 | 5 ticks | epic | core#130 |

- Vis is on the stack (NBT `vis`). It charges in any inventory slot, held or not. A wand without the tag becomes full on its first tick; one crafted at damage 50 starts at its maximum minus 50, so a crafted Apprentice starts empty.
- Tooltip: "This wand currently holds N vis".
- `WandManager#spendCharge`: cost x (100 - discount) / 100, rounded; the discount is the sum over worn gear, at most 50. Creative players need the vis but keep it. Sound `wand`, 0.5. Too little: "The wand does not have enough charge to do that."

**Corrected from the Java (2026-12-27):** Vis is saved as `vis` in `minecraft:custom_data`.

### Casting wand actions

`ItemWandCasting#onItemUseFirst`, `#a` (on a golem). Right-click on:
- a plain table: it becomes the arcane worktable with the wand in slot 10 and out of the hand; no vis.
- a warded block, warded glass, pressure plate or arcane door of the player's: taken back as an item (Owned blocks).
- an arcane bore: turns its head to the clicked face if the block on that side is free and it is not the face away from its base; a bore base (side faces only): turns its output there. Sound `tool`. No vis.
- a bookshelf: 25 vis, becomes a floating, motionless Thaumonomicon.
- a cauldron: 25 vis, becomes the crucible.
- obsidian, nether brick or iron bars: 100 vis, the infernal furnace, with research INFERNALFURNACE.
- a cosmetic solid block or a crystal cluster: 300 vis, starts the crystal core, with CRYSTALCORE.
- an arcane stone of a 2x2: 25 vis, the infusion altar, with MAGBLOCK.
- an alembic: pours all its essentia into the crucible behind it if that boils (heat above 150, water); sneaking spills it as flux. No vis.
- a crucible with water, heat above 150 and aspects: crafts for `getCrucibleOutputCost`; sneaking spills the aspects.
- a golem: it becomes its item again, with its core and accessories, sound `zap`. The original checks no owner, and what the golem carried or was set to is lost.

A failed structure match costs nothing.

**Corrected from the Java (2026-12-27):** The side a bore refuses is the one towards its base, not the one away from it (ItemWandCasting:193, TileArcaneBore:197): a bore on its base can be turned up.

### Charged wands

`ItemWandBasic`: stack 1, enchantability 5, rare, not repairable on an anvil. Each unit of wear is skipped with Frugal at 20% a level (`EnchantmentFrugal#doDamage`). With Charging, in any slot, 1 vis every 50 ticks gives back 5 wear (Equal Trade 4). `getPotency` and `getTreasure` read Potency and Wand Fortune.

| Wand | Uses | Sprite |
|---|---|---|
| Fire | 2000 | core#131 |
| Lightning | 2000 | core#132 |
| Frost | 2000 | core#133 |
| Excavation | 2000 | core#134 |
| Equal Trade | 1500 | core#135 |
| Nine Hells (deferred) | 9 charges, durability 1 never used | core#136 |

The streams (fire, lightning, excavation) are used by holding right-click, 50 ticks a pull, the bow pose; a pull ends when the ticks used exceed the uses left. The original counts them in one field of the item shared by all players: the port counts per player.

### Wand of Fire

`ItemWandFire`. Range 17, through everything the player can see along the look line (`getTargets`, box grown by 1 to 1.25): each living or hittable thing in sight, not fire-immune, burns 4 + Potency seconds and takes 2 + Potency "inFire" damage every tick it can be hurt. Players only when the server allows PvP. Sound `fireloop` 0.25 every 10 ticks. Client: 3 scorch particles a tick (`UtilsFX#shootFire`).

Wear: 1 a tick of use, whether the pull runs its full 50 ticks or is let go early. A deliberate change by the person, 2026-12-27: in the original a pull let go early costs nothing, because `chargecount` is zeroed before it is charged, which looks like a bug. Test: `{"use_item": 1}` on a new wand leaves about 20 wear.

Hitting something: 5 s of fire and 1 wear.

### Wand of Lightning

`ItemWandLightning`. The one thing nearest the look line within 20 blocks (`Utils#getPointedEntity`) takes 3 + Potency player damage every tick it can be hurt. Sound `shock` 0.25 and a new bolt every 2 ticks; the bolt goes to the thing, else to the block looked at within 10, else 20 blocks out, with 5 sparkles at its end. Wear: 1 a tick, also when let go early. Hitting something: 4 damage, 1 wear. The original does not check PvP here.

### Wand of Frost

`ItemWandFrost`. Each right-click throws a frost shard (Frost shard projectile) with damage 1 + Potency / 2, 1 wear, sound `ice` 0.4. No cooldown.

**Corrected from the Java (2026-12-27):** 1 + Potency / 2 is only the shard's speed factor, multiplied by a further 1.5; it is not its damage (ItemWandFrost:24, EntityFrostShard:78).

### Rod of the Nine Hells

**Deferred** by the person, 2026-12-27: creative only in the original, so it is not built for now. No ticket builds it.

`ItemHellrod`. Holds up to 9 charges (NBT `charges`, new ones at 0). In any slot it gains one every 50 ticks (25 with Charging) for 6 vis. Right-click with something living within 32 blocks on the look line, other than a firebat: a summoned firebat leaves the wand and hunts it, with Potency as bonus damage; 1 charge; sound `wandfail`. Players only with PvP on. No target: nothing.

How to get it: creative only. It is in the creative tab and nowhere else: `Config:641` is the only code naming it, with no recipe, loot, research or wand action.

### Wand of Equal Trade

`ItemWandTrade`, `WorldTicker#swapTicks`. Sneak and right-click a block without a block entity: the wand remembers it (NBT `blockid`, `blockmd`; the port keeps the block state). It never breaks blocks.
- Right-click a block: it and the same blocks touching it (26 ways, only those with an open face) turn into the remembered one, 3 + Potency steps out. Left-click: only that block.
- One swap a tick for each dimension. Each needs the block still there, one of the remembered block in the inventory (used up) and the wand still in its slot; it costs 1 wear. What the old block drops goes to the player, or falls if there is no room, with Wand Fortune as Fortune.
- Never unbreakable blocks (hardness below 0), blocks with a block entity, or a block onto itself.
- Sound `wand` 0.25, sparkles and the break effect. The remembered block is shown over its hotbar slot (HUD).

**Corrected from the Java (2026-12-27, third round):** Decided: a remembered block is paid for with its item whatever its rotation (the original can never pay for a sideways log).

### Wand of Excavation

`ItemWandExcavation`. Digs the block looked at within 10 blocks. Each tick adds 0.1 + 0.1 x Potency; stone, grass, dirt and sand 1 + 0.25 x Potency; obsidian 50 + 5 x Potency. The block goes when the sum reaches (hardness / the player's relative digging speed with this wand) / 100. Looking at another block or away starts again. Drops as mined, with Wand Fortune as Fortune. Unbreakable blocks stay. Wear: 1 a block, charged on letting go or at the next pull. Sound `rumble` 0.3 every 24 ticks. A green beam (65382) from the hand to the point, thicker on a hit, with the crack stages on the block.

### Portable Hole

`ItemPortableHole`, `TileHole`. Stack 1, 321 durability used as charge, not repairable, sprite core#208. In any slot with 10 or more wear, 1 vis gives back 10 every tick.
- Right-click a face: counts blocks inward up to 33, stopping at a blacklisted block, bedrock, another hole, air or an unbreakable block. Costs 10 charge a block; too little: "The portable hole does not have enough charge to do that." So a full one reaches 32 blocks. Then the first hole is made and digs on 1 block a tick, each opening the 8 blocks round it: a 3x3 tunnel. It closes after 120 ticks. Sound: the enderman's teleport, also when it fails.
- `createHole` refuses, one block at a time: a block with a block entity; one on the blacklist; bedrock; another hole; air or an unknown id; a block things can walk through (`getBlocksMovement`: plants, fluids, torches); an unbreakable one (hardness -1). The tunnel ends there. The count above does not look at block entities or walk-through blocks, so the charge for the full distance is spent anyway. Kept.
- Blacklist (`CommonProxy:92-212`, plus the config list): flux goo, infernal furnace, infusion altar, the wooden blocks (`blockWooden`), bed, wooden door, iron door. The port reads a block tag `thaumrust_3:portable_hole_blacklist`.

### Axe of the Stream

`ItemElementalAxe`. Elemental material: harvest 3, 1500 uses, speed 10, damage +3, enchantability 18; rare; sprite core#195. All elemental and thaumium tools are repaired with thaumium ingots on an anvil.
- Breaking a log (any log the mod's oredict list or "can sustain leaves" knows) without sneaking breaks instead the farthest connected log of the same kind (26 ways, up to 1024 counted). Its drops fly to the player as following items (type 10, bubbles). 1 wear.
- Right-click on a log does the same without breaking time, for 2 then 1 wear in turn (1.5 on average). Sound `bubble` 0.15, boil effect at both ends.
- Sneaking: an ordinary axe.

**Corrected from the Java (2026-12-27, third round):** All vanilla overworld logs count as one kind, as in the original, where they shared one id (ItemElementalAxe#findBlocks); greatwood and silverwood, one block id in the original too, count as one other kind (corrected 2026-12-28).

### Pickaxe of the Core

`ItemElementalPickaxe`, core#194. Same material.
- Mining iron, gold, copper, tin, silver or lead ore, not sneaking and not in creative: chance 27.5% + 7.5% a Fortune level that the drop is the native cluster instead (`Utils#findSpecialMiningResult`), same count, with an orb ping 0.2. The clusters smelt to two ingots.
- Right-click a face: looks at the 3x3 column of 8 blocks behind it and shows on the face the strongest aspect among what they would drop, with its amount. 5 wear, sound `wand` 0.1.
- Hitting something sets it on fire for 2 s (players only with PvP).

The original pays no wear for a block mined as ore this way, and cancels normal breaking for any ore it knows, giving its plain drop by hand. In 26.4.1 the ore drops raw metal: match the ore block tags, not the dropped item.

### Shovel of the Earthmover

`ItemElementalShovel`, core#193. Same material.
- Digging a block a shovel is good for also digs the other 8 of the horizontal 3x3 that a shovel is good for; each costs 1 wear and its drops fly to the player (following items, type 3). Fortune counts. Sneaking digs one.
- Right-click a block: on the 3x3 above the clicked face (always spread in x and z) puts blocks of the clicked kind from the inventory into air, vines, tall grass, dead bushes, fluids, snow and replaceable blocks; grass blocks also take dirt. 1 wear each.

**Corrected from the Java (2026-12-27):** When not sneaking the struck block costs no wear, so a full 3x3 costs 8 (ItemElementalShovel:86-124).

### Hoe of Growth

`ItemElementalHoe`, core#196. Same material. Not sneaking, right-click tills the 3x3; sneaking one.
If nothing could be tilled it works as bone meal on the block for 5 wear. If that also fails, a greatwood sapling grows for 20 wear and a silverwood sapling for 150, only when that much is left. Sound `wand` 0.75.

**Corrected from the Java (2026-12-27):** Its enchantability is 5, not the material's 18 (ItemElementalHoe:20-22).

### Sword of the Zephyr

`ItemElementalSword`, core#192. Same material.
- Hitting something also hits every other living thing within 1.1 blocks of it with a full attack (criticals, enchantments, 1 wear each), except the player's own golems and pets. Sound `swing`.
- Holding right-click (blocking in the original): the player falls slower (speed / 1.2 a tick, and the fall distance with it) and everything within 2.5 blocks is pushed away, harder the closer. 1 wear every 20 ticks, also at the start; sound `wind` 0.5 every 20 ticks; smoke spiral.

### Thaumium tools and armour

`ItemThaumium*`. Tools: harvest 3, 400 uses, speed 7, damage +2, enchantability 22; sword core#149, shovel #150, pickaxe #151, axe #152, hoe #153. Armour: factor 25, 2/6/5/2 points, enchantability 25, helm core#145, chestplate #146, leggings #147, boots #148; layers `thaumium_1.png`, `thaumium_2.png` (leggings). Uncommon. Repaired with thaumium ingots. No powers of their own.

Uses by slot are the vanilla armour base x 25: helm 275, chestplate 400, leggings 375, boots 325.

**Corrected from the Java (2026-12-27, second round):** The hoe's enchantability is 5, not 22 (ItemThaumiumHoe:18-20). The sword hits as hard as an iron one, 6 in the original (ThaumcraftApi:22). Decided: it does not block on right-click, as no sword does in the current game.

### Repair by vis

Everything `IVisRepairable` (thaumium and elemental gear, robes, goggles, Traveller boots) with the Repair enchantment mends by itself in any slot, worn or not: 1 wear for 1 vis every 40 ticks at level I, 20 at level II (`EventHandler#doRepair`).

### Goggles, robes and Traveller boots

"Special" armour: factor 25, 1/3/2/1 points, enchantability 25.
- Goggles of Revealing (`ItemGoggles`): head, 350 uses, 5% vis discount, rare, core#144, layer `goggles.png`. Worn, they show the aura HUD and nodes in the world, and on the block looked at the aspects in a warded jar, alembic or crucible (`RenderEventHandler#blockHighlight`).
- Robe, leggings, boots (`ItemRobeArmor`): 2, 2 and 1% discount, uncommon, core#162, #163, #164, layers `robes_1.png`, `robes_2.png` (leggings), repaired with enchanted fabric. Uses 400, 375, 325.
- Boots of the Traveller (`ItemBootsTraveller`, `EventHandler:251-288`): 350 uses, rare, core#224, layer `bootstraveler.png`. Not while flying: walking speed 0.155 instead of 0.1, air speed 0.033 instead of 0.02, steps up whole blocks, x1.133 a tick in water, fall distance shrinks 0.25 a tick, jumps 0.275 a tick faster upward (about two blocks more). The Haste enchantment is applied once, by its own file ("Enchantment definitions"), not again here; the original gives 0.007 a level with these boots and 0.015 on others.

All goggles and robes together give 10%.

### Thaumometer

`ItemThaumometer`. Stack 1, uncommon, not repairable; two layers, core#209 and the needle #210. Its only use is how it is drawn in the hand (`HandheldItemRenderer#renderThaumometer`): the needle turns to the closest known aura node in this dimension, moving 1/33 of the way each frame, and rests upright when there is none. Right-click does nothing.

### Phials and wisp essence

- `ItemEssence`: empty phial core#176; with an aspect the overlay #177 tinted in its colour, "Essentia <aspect>", its meaning as tooltip. Stack 64.
- Empty on an alembic or warded jar with 8 or more: takes 8, gives a filled phial (drops it when there is no room). Filled on a jar with room for 8 and the same aspect or none: puts 8 in. Sound: swimming 0.25. The original gives no empty phial back.
- `ItemWispEssence`: "Wispy Essence" for every aspect, core#179 tinted. Aspects: 4 of its own, 1 spirit, 1 flux. Wisps drop it.
- 48 aspects: one item each with an aspect component.

### Jar of Essentia

`ItemJarFilledItem`, `ItemJarFilledRenderer`. What a warded jar with essentia drops: tags `amount` and `tag`. Named "Jar of <aspect>", tooltip the aspect's meaning and "Holds N essentia"; drawn as the jar with its fluid. Placing it puts the jar down with its contents, by the usual rules.

### Resources and shards

- `ItemResource`, `world` sheet, index 208 + meta: alumentum #208, nitor #209 (block), thaumium ingot #210, quicksilver #211, magic tallow #212, zombie brain #213, amber #214, enchanted fabric #215, flux filter #216, knowledge fragment #217, mirrored glass #218. Stack 64.
- Alumentum: right-click throws it (Alumentum projectile), used up outside creative, the bow's sound 0.3. A dispenser throws it too (`BehaviorDispenseAlumetum`, 0.1 up). Burns 6400 ticks. The others only craft.
- `ItemShard`: one sprite core#178, tinted by `BlockCustomOreItem.colors[meta + 1]`: air, fire, water, earth, vis, dull.

### Nuggets, clusters and food

- `ItemNugget`, `world` sheet, index 144 + meta: tin #146, silver #147, lead #148, quicksilver drop #149, iron cluster #160, copper #161, tin #162, silver #163, lead #164, gold #175. Iron and copper nuggets (metas 0, 1) are vanilla's now. Nine quicksilver drops make quicksilver.
- Iron and gold clusters smelt to 2 ingots with 1 xp (`Config:612-613`). The other metals only appear when another mod has the ore; their smelting is in the compatibility code.
- `ItemNuggetEdible`: chicken `world`#176, beef #177, pork #178: 2 food, 0.3 saturation, eaten in 10 ticks, wolves eat them.
- Triple Meat Treat `world`#192: 6 food, 0.8 saturation, can be eaten when full, wolves eat it, 66% chance of 5 s of Regeneration I (`ll.l`).

### Research items

- Research notes and Discovery (`ItemResearchNotes`): stack 1; notes core#141 with overlay #139, discovery #142 with overlay #140, both tinted by the main aspect; notes rare, discovery epic. Not in the creative tab. Tooltip: the research's name from 20% progress, "Unknown theory" before; "N% complete" on notes above a third.
- Right-click at full progress: learns the research, with any sibling whose requirements are met, uses the item, sound `learn` 0.75. Requirements missing: "You do not have all the knowledge required to understand this." Already known: nothing.
- Scribing Tools (`ItemInkwell`): 50 uses, core#143. On a table beside another table they form the research table (Table and Research Table). Refilled by crafting with an ink sac.
- Thaumonomicon (`ItemThaumonomicon`): stack 1, core#158, uncommon; right-click opens the map screen with the sound `page`. With `allow_cheat_sheet` a second one, epic, "Cheat Sheet", teaches everything on opening.

**Corrected from the Java (2026-12-27, second round):** Decided: notes and discoveries save their research key, aspects and progress as the list `tcr` in `minecraft:custom_data`; the cheat sheet is the item with `cheat_sheet: 1b` there. Empty Scribing Tools stay, at damage 50, and an ink sac refills them: they never break (ResearchManager#consumeInk). Only the overlay sprites 139/140 are tinted, in the colour of the main aspect, the item's damage; white only for aspect id 0 and for notes written on blank ones, never the base 141/142 (ItemResearchNotes:55-62).

### Golem placers

`ItemGolemPlacer`: stack 16, core#213 + kind (wood, clay, stone, tallow, straw, advanced clay, advanced stone, iron guardian), overlay #196 + core for cores 1-4. Tooltip "Fast", "Smart", "Perceptive", "Strong", and the names of its accessories in dark green.

Port: one item for each kind, its core and accessories as components. The original's 30 variants are in the creative tab: every core except tallow with intelligence and straw with strength; the advanced ones have only the basic.

Right-click on a block puts the golem in the block on that side, facing at random, owned by the player, home there (half a block up on top of a fence and on a nether fence); one item used outside creative.
- Straw and iron guardian: any block. Tallow: only a crucible or alembic, else "The golem cannot be placed here."
- The rest: only a block with an inventory, not the arcane worktable, and on a furnace's sides only the stone kinds (the others only its top and bottom), else "Not a valid inventory."

**Corrected from the Java (2026-12-27):** Component: `minecraft:custom_data` with `core` (0 to 4) and `deco` (a string of the accessory letters HGBFRVP).

### Golem cores and accessories

- `ItemGolemCore`, "Golem Animation Core", stack 64, rare, core#181 to #185, tooltip Basic, Speed, Intelligence, Perception, Strength. Only for crafting golems.
- `ItemGolemDecoration`, "Accessory: <name>", stack 64, core#229 to #235: Top Hat (H), Spectacles (G), Bowtie (B), Fez (F), Dart Launcher (R), Visor (V), Iron Plating (P). Right-clicking a golem fits one (Golem base entity); the letter is what the golem and its item save.

**Corrected from the Java (2026-12-27, third round):** The item's name is 'Accessory: Top Hat' and so on.

### Arcane keys

`ItemKey`: iron core#42, gold #58, stack 64, uncommon, glint and a tooltip once linked: "This key grants access to the / arcane door (arcane pressure plate) at / x X, z Z, y Y". Linking and using them is in Owned blocks.

### Magic Hand Mirror

`ItemHandMirror`: stack 1, uncommon, core#116, glint when linked, tooltip "Linked to x,y,z in <dimension>".
- Right-click a magic mirror: links to it, "Link established.", sound `jar`.
- Right-click otherwise: opens its screen (Hand mirror container) if the linked mirror is there; if not the link is wiped, sound `zap`, "Destination mirror is missing or misplaced. Link broken." Unlinked, or a dimension that is not loaded: nothing.

### Flying Carpet item

**Deferred** by the person, 2026-12-27: left out for now, with its entity. No ticket builds it.

`ItemFlyingCarpet`: stack 1, epic, core#211, not repairable, and nothing else. The class has no use method, `new EntityFlyingCarpet` is nowhere in the mod, and the item has no recipe, loot, research or wand action and is not even in the creative tab (its constructor sets none). In the original no player can get or place it without commands: the carpet was left unfinished. Its entity works once spawned, and gives the item when broken.

### Not registered items

`ItemRunicArmor` is never registered (nothing constructs it); `ItemInterface` and `ItemApi` are lookups for other mods. Left out.

### ore_gen

### Biome aura data

`CommonProxy#registerBiomes`, stored by `ThaumcraftApi#registerBiomeInfo(biome, aura, aspect, greatwood, silverwood)`. The aspect's element (`EnumTag`) picks the infused stone: air 1, fire 2, water 3, earth 4, vis 5.

| Biome (1.4.7) | Aura | Aspect, element | Greatwood flag | Silverwood flag |
|---|---|---|---|---|
| beach | 400 | wind, air | no | no |
| desert, desert hills | 300 | fire, fire | no | no |
| extreme hills | 500 | rock, earth | no | no |
| extreme hills edge | 600 | rock, earth | yes | yes |
| forest, forest hills | 700 | wood, earth | yes | yes |
| frozen ocean, frozen river | 400 | cold, water | no | no |
| hell | 300 | evil, vis | no | no |
| ice mountains | 300 | cold, water | no | no |
| ice plains | 300 | cold, water | no | yes |
| jungle | 800 | plant, earth | no | no |
| jungle hills | 800 | plant, earth | no | yes |
| mushroom island and shore | 1000 | fungus, earth | no | no |
| ocean | 500 | water, water | no | no |
| plains | 600 | wind, air | no | yes |
| river | 500 | water, water | yes | yes |
| sky (the End) | 500 | wind, air | no | no |
| swampland | 700 | water, water | no | no |
| taiga, taiga hills | 700, 600 | wind, air | yes | no |

Any other biome: aura 200, the unknown aspect (element air), no trees.

**Quirk:** `generateGreatwood` asks `getBiomeSupportsSilverwood`, not `...Greatwood`. So in the original both trees grow in the biomes with the silverwood flag, and taiga has neither. The port keeps this (the person, 2026-12-27).

### Ore veins

`ThaumcraftWorldGenerator#generateSurface`, per overworld chunk:

- **Cinnabar Ore:** 15 tries, one block each, x and z anywhere in the chunk, y 0 to a fifth of the world's height (`random(height / 5)`), only where the block is stone-replaceable.
- **Amber Bearing Stone:** 15 tries, one block each, 5 to 29 blocks below the surface height, stone-replaceable only.
- **Infused stone:** 8 vanilla ore veins of size 4, y 0-59. Each picks one of the five elements evenly; one time in three it takes the biome's element instead ("Biome aura data"). Dull Infused Stone is never generated.

These also run on flat worlds. None generate in the Nether. The heights stay the original's; they are not stretched to the deeper modern world.

### Greatwood tree

`WorldGenGreatwoodTrees`, the vanilla big-oak algorithm with other numbers, run twice, the second time starting at the top of the first. Chance per chunk: 1 in 20 when the silverwood roll (1 in 100) failed; not on flat worlds.

- Trunk 2x2. Height limit 8 + random(8), attenuation 0.618, branch density 1.0, branch slope 0.38, leaf density 1.5, leaf distance 4, scale width 1.25 for the first tier and 1.66 for the second.
- All four trunk columns need grass or dirt below (ids 2 and 3) and a free column; a blocked one shortens the tree, under 6 it fails.
- **Spider tree, 1 in 8** (world generation only): a cave spider spawner one below the base, a chest with dungeon loot two below, and 50 tries for a cobweb touching greatwood leaves or logs, from 7 west and north to 6 east and south, 0-9 up.

**Corrected from the Java (2026-12-27, fourth round):** The placed feature's id is `thaumrust_3:greatwood_tree`, its 1 in 8 spiders included.

### Silverwood tree

`WorldGenSilverwoodTrees`, the same algorithm run three times, each on top of the last. Chance per chunk: 1 in 100; not on flat worlds.

- Trunk 1x1, height limit 5 + random(5) per tier, attenuation 0.618, branch density 1.0, branch slope -0.3, leaf density 1.5, leaf distance 4, scale width 1.0.
- When it grows in world generation (`ThaumcraftWorldGenerator#generateSilverwood`): a pure node of level 200-399 one above the base, and a Shimmerleaf patch around it.

**Corrected from the Java (2026-12-27, fourth round):** The placed feature's id is `thaumrust_3:silverwood_tree`, its pure node and shimmerleaf included.

### Shimmerleaf and Cinderpearl patches

`WorldGenCustomFlowers`: 18 tries at up to 7 blocks sideways and 3 up or down, in air on grass or sand.

- **Shimmerleaf:** only around a silverwood tree as it generates. It is the plant's only source in the world.
- **Cinderpearl:** 1 chunk in 30, when the chosen column's biome has sand on top and a temperature over 1.0; not on flat worlds.

**Corrected from the Java (2026-12-27, fourth round):** The cinderpearl patch's feature id is `thaumrust_3:magical_flower_patches`.

### Aura node placement

`ThaumcraftWorldGenerator#generateAura`, overworld and Nether, once per new chunk that got no node from a mound, hilltop or structure:

- 1 chunk in `node_rarity` (23), at a random column. Start at the first uncovered y (one up if air), then rise 0-5, and again by the same amount (0-4 when it was 5), each only if that spot is air.
- Nothing if any node is within 64 blocks.
- Level: half the biome's aura plus random up to the other half. Type: normal; 1 in `special_node_rarity` (75) is pure, dark or unstable, evenly.
- **Totem under it:** 1 in 6, 1 in 2 in the Nether or for a special node. From the surface (down through leaves to grass, and through snow or tall grass), on grass, sand, dirt, stone or netherrack with 2 blocks of air: an Obsidian Tile replaces the ground and 1 to 4 Obsidian Totems stand on it; from the second on, 1 in 4 to stop.
- **Structure node:** before it, the game's scattered-feature finder (`adp`) is asked for the nearest one from the chunk's middle: a desert or jungle temple or a witch hut. When it gives one, a normal node of level 800-999 is put 3 above the surface at its place.

Port: world generation has no Host. Everything that makes or asks for a node runs from `chunk_load` with `new` ("Engine support"), in the original's order: silverwood, mound or hilltop, structure node, random node.

**Corrected from the Java (2026-12-27):** Totems need one block of air above, not two, and the roll to stop starts after the second. As in the original no totem stands in the Nether: it looks one block below the surface (ThaumcraftWorldGenerator:81, :97-111).

### Hilltop stones

`WorldGenHilltopStones`: 1 in 3 of the chunks that did not roll a mound, when no unstable node is within 250 blocks and the site fits; not on flat worlds.

- **Site:** y 85 or higher; five points, as (x, z) from the centre: (-2, -2), (0, 0), (2, 0), (2, 2), (0, 2), each at most 2 blocks below air, on a valid ground block (`#GetValidSpawnBlocks`) or on snow or tall grass over one.
- **Platform:** 7x7 without its corners, at the surface y; each block evenly Obsidian Tile or mossy cobblestone. Air, snow and plants up to 4 below are filled with the biome's top block.
- **Pillars:** eight, on the platform's edge one block either side of the middle of each side: Obsidian Totems 2 to 4 high (from the second on, even odds to stop). Unless the biome's `c()` is true (taken to mean snowy; obfuscated, confirm), vines hang from the top, 1 in 3 per side.
- **Middle:** a wisp spawner at the platform's y, an Obsidian Tile on it, a chest on that, with dungeon loot rolled twice and 1 time in 10 one of the five elemental tools.
- **Node:** unstable, level 400-599, 5 above the platform.

### Burial mound

`WorldGenMound`: a chunk whose seeded random (`957234911`) gives 0 of 100, when no dark node is within 250 blocks and the site fits; not on flat worlds. A mound 19x16x19 (x, y, z) whose origin is 9 below the surface.

- **Site:** centre and four corners, each at most 2 blocks up to air, on a valid ground block or on snow or tall grass over one.
- **Blocks:** about 2,450 single placements. `scripts/convert_mound.py --mod-id <id> --out <the .nbt>` turns them into the structure template `burial_mound`; a person approved it (2026-12-27). Never read the class.
- **Three chests:** (9, 1, 7) with the jungle temple loot, (9, 1, 11) with the stronghold library loot, (10, 1, 9) with the mod's own table `chests/burial_mound`: the vanilla dungeon table, plus 1 time in 20 one of the five elemental tools.
- **Spawners:** skeleton at (4, 5, 4), zombie at (4, 5, 14).
- **Node:** dark, level 400-599, at (9, 8, 9) from the origin, the middle of the mound.

### other

The api, client and particle classes. Entity models and renderers are written up under entities, the wizard's under structure_gen, block entity models and screens under block_entities, the biome API under biome_gen. The Flying Carpet and the Rod of the Nine Hells are deferred.

### Aspect lists
`EnumTag`, `ObjectTags`. 48 aspects and UNKNOWN (id 63); each constant holds its id, player-facing name ("Aura", "Motus", "Vacuos"), meaning ("Air, Wind, Breath"), element, aggressive flag and colour, so the names are in `EnumTag:8-56`, not set elsewhere.
- `add` sums; `merge` keeps the larger; `reduceAmount` fails and changes nothing if there is too little; a result of 0 removes the aspect.
- `remove` with some but too little changes nothing; with none it stores a negative amount, which a later `add` works off. The complex tables below rely on it.
- Shown sorted by name.

### Aspects of items
`ThaumcraftApi#registerObjectTag`, `#registerComplexObjectTag`, `#exists`, `ThaumcraftApiHelper#cullTags`, `Config#initTags:1843-2097`.
- An entry is for one item and damage, or for any damage (-1). `exists` tries the exact entry, then the any-damage one.
- An entry keeps at most 5 aspects: while there are more, the smallest goes. Ties fall in hash order; the port drops the lowest id.
- A plain entry is the list as given. A complex entry adds the listed aspects to those worked out from the item's recipes (`ThaumcraftCraftingManager#generateTags`, another part). If an entry exists already, the original merges the old amounts into themselves, so a new aspect arrives with 0: treat 0 as absent.
- Tables: vanilla items 1844-2022, enchantable potions 2023-2034 (every potion as the water bottle), own items 2036-2096. Essentia phial: 8 of its aspect. Wisp Essence: 4 of its aspect, 1 Spirit, 1 Flux.
- Item ids in the tables are obfuscated 1.4.7 names: confirm each. Items newer than 1.4.7 have no entry and get aspects from recipes only.

### Arcane and infusion recipe matching
`ShapedArcaneCraftingRecipes`, `ShapelessArcaneCraftingRecipes`, `ShapedInfusionCraftingRecipes`, `ShapelessInfusionCraftingRecipes`, `ShapelessInfusionCraftingWithNBTRecipes`.
- Every recipe has a research key and a vis cost; infusion adds aspects. With a key, it matches only for a player who finished that research; an empty key needs none.
- Shaped: at any offset in the 3x3 grid, also mirrored; every other cell empty. Shapeless: each filled cell uses up one ingredient, none left over.
- An ingredient matches on item, and on damage unless it is -1. If it carries NBT, each of those tags must be equal on the input; other tags on the input do not matter. Stack size is not looked at.
- The NBT kind: each input must carry one tag equal to any in the recipe's list.
- `getCraftingRecipeKey` finds the research by the output (damageable outputs by item only), "" if none.
- One research key can point at a recipe for the book (`craftingRecipesForResearch`).

### Crucible recipe matching
`RecipeCrucible`. Research key, own key (the same unless given), output, aspects, vis cost. Matches when the crucible holds at least each amount; crafting takes exactly those and leaves the rest. Choosing between several matches is `ThaumcraftCraftingManager#getCrucibleOutput`, another part.

### Research entries
`ResearchItem`, `ResearchList`, `ResearchPlayer`. Key; name, long text and popup text from `research.xml` by key (empty if missing); aspects with amounts; column and row on the map; an icon, either an item or an index. Links: parents, hidden parents, siblings. Flags: special, stub, alternate, hidden, lost, auto-unlock.
- The map's bounds grow with each entry. The main aspect is the one with the largest amount, the first on a tie; an unknown key gives 0 or "".
- `ResearchPlayer` holds the finished keys by player. The 85 entries are `Config#initResearch`, another part.

**Corrected from the Java (2026-12-27):** When aspects tie for the main one, the port takes the first listed (the original's order is not fixed).

### Known aura nodes on the client
`AuraManagerClient`. For each node sent: position, dimension, level, base level, key, flux; the level and flux before the last update; a drawn position that moves 1/50 of the way to the real one each tick. All cleared on leaving a world or changing dimension. The goggles and the Thaumometer read it.

### Goggles HUD
`GUITicker#renderGogglesHUD`. With the Goggles worn, no screen open: the closest node of this dimension, at the bottom left.
- "A: level/base" at (18, height - 28), white. "F: " at (18, height - 18): None (888888), Minimal above 0 (8888AA), Moderate above 50 (AA8888), High above 150 (FF8888), Dangerous above 500 (FF1111).
- From `particles.png`: frame 10x56 from (240, 0) at (5, height - 61); inside it the level gauge, 8 wide from (224, 48 - h) at (6, height - 9 - h), h = level / (2 x base) x 48, a store that fills upward. The original does not cap h; cap it at 48.
- At (6, height - 37) an 8x8 arrow: from (208, 0) when the level rose, (216, 0) when it fell. While flux rises, a 16x16 bubble from row 32, 14 frames of 50 ms, moves down the gauge 2 pixels each 50 ms, over 1.25 s.
- In the world, for up to 10 nodes with flux, each tick with chance flux/1000 a type 5 bolt goes from the drawn node to a point within 5 blocks.

### Wand HUD
`GUITicker#renderCastingWandHud`, `#renderWandTradeHud`. No screen open.
- Casting wand in hand with vis: at (width/2 + 10, height - 28.5 - s), s 6 in creative, 20 in survival, 29 under water. An 80x8 bar from `particles.png`: the full part from (0, 248), the rest from row 240; a store, grows rightward. Over it at half size "N vis", and "-N%" for the discount when above 0.
- Wand of Equal Trade with a block picked: above its hotbar slot, that block's icon at (width/2 - 88 + 20 x slot, height - 50 - s) over a 32x32 glow of 32 frames from (0, 96), s 0 in creative and 20 otherwise.
- The Rod of the Nine Hells' charge row (`#renderWandHellrodHud`): deferred.

### Aspects shown in screens
`GUITicker#guiTicker`. In any container screen, holding Shift shows the aspects of the item under the cursor, sorted by name, right of the cursor, 18 pixels apart, with bonus aspects counted (`ThaumcraftCraftingManager#getBonusTags`). With `display_aspects` on they show without Shift, and Shift hides them.

### Thaumometer in the hand
`HandheldItemRenderer#renderItem`, `#renderThaumometer`. First person only: held up in both hands like a map, drawn at double size, and tilted by the view's pitch as a map is. The base is layer 0 and still; the needle layer turns by the angle to the nearest known node and tips by its height, both 1/33 of the way each frame, bobbing by up to 0.03. With no node both angles go back to 0. In third person it is a flat item.

### Research notes in the hand
`HandheldItemRenderer#renderResearchNotes`. First person, held like a map: `parchment.png`, 142 square around a 128 area.
- Title at (10, 10), colour 685E4A, shrunk to 110 wide; in the enchanting-table font below 20% progress.
- The aspects, four to a row, 30 by 13 apart from (15, 28): shown once any progress is made on one, or all from 50% in total. The icon is the unknown one below 30% of that aspect, then its own in its colour; from a third, "N%" beside it.
- Below them the long text, at 0.63, wrapped at 180; in the enchanting-table font below 50%.

### Particles
`ClientProxy:311-595`, `client/fx`. Drawn at full brightness and adding light unless noted. Counts: 0 on minimal, x1 on decreased, x2 on all. Wisps, arcs and bubbles are not made beyond 50 blocks (25 on fast graphics).
- Sparkle: `particles.png`, 8 to a row from cell 16; 8 colour types (5 is near black and blends normally); shrinks away; slows by 0.908 a tick.
- Wisp: `p_large.png`; lives 36 to 51 ticks; grows then shrinks, or only shrinks. The arc kind goes from one point to another over a curve.
- Bubble: `particles.png` cell 16 of 16 a row, popping through the next cells in its last ticks; froth and falling froth kinds.
- Burst: `burst.png`, 32 frames, 31 ticks. Smoke spiral (world light, normal blend): cells 5 to 8, two turns around a sphere, 20 to 29 ticks, not below its lowest y. Block runes: one of cells 160 to 175 flat on one of four sides, fading in and out over 3 x the given time.
- Bore digging: block crumbs and, one in ten, a sparkle, flying into the bore (`FXBoreParticles`, `FXBoreSparkle`).
- Beams (`FXBeam*`) and bolts (`FXLightningBolt*`) belong to the wand and bore tickets, as does scorch fire (`FXScorch`).
- `WRMat4`, `WRVector3`, `QuadHelper`: vector helpers, not ported.

### Animated sprites
`ClientProxy:220-225`. Real frames: flux goo (`at_fluxgoo.png`, world#15, delay 1), Thaumometer needle (`at_thaumometer.png`, core#210, delay 1), candle (`at_candle.png`, core#67, delay 2). Computed each tick and to be baked into frames: a potion-like liquid (core#177), infused stone (world#22), lava (world#18).

### Flux goo has no source
Nothing found in the 1.4.7 jar places the first Flux Goo. The only writes of the block by name are in `EntityFallingFluxGoo:73`, `:106`, and only `BlockFluxGoo:153` makes that entity. In survival it does not appear; it stays a creative block.

### Not ported from the api
`ItemApi`, the reflection wrappers in `ThaumcraftApi` and `ThaumcraftApiHelper`, and `registerResearchXML` are for other Java mods. `TCFontRenderer` is a font renderer: use the game's own.

### other2

Thaumcraft 3, part other2: the aura engine, flux events, drawing nodes, the enchantments, the config file, chest loot and the data tables of `Config`. Most of this part's 50 files were already covered: tile models by the block renderer tickets, golem goals by the entities part, block registration by the blocks parts, `InventoryHandMirror` by the hand mirror tickets, the step sounds and the creative tab icon (Wand of the Apprentice) by the content tickets.

### Aura node engine

`AuraManager`, `AuraWorldTicker#tickEnd`, `AuraCalculationThread#updateNode`, `AuraUpdateThread#run`, `AuraDeleteThread#run`.

- A node: key, exact position, dimension, level, base level, type (normal, pure, dark, unstable), lock, flux per aspect. Level and base never drop below 0; each flux aspect is held to 100.
- **Rate:** the ticker handles 1/20 of a dimension's nodes per tick, so each node in a loaded chunk updates once per 20 ticks. Port: spread by key, server level tick, no threads.
- **Neighbours:** two nodes are neighbours when they are within max(base A, base B) / 4 blocks. The list is remade when a node moves.
- **Influence:** a node serves a position when it is within base / 4 blocks and its chunk is loaded.
- **Drawing vis** (`decreaseClosestAura`): nearest node first, then the next, all or nothing: the total must be found or nothing is taken. Amount 0 is always granted. `doit` false only tests.
- **Giving vis** (`increaseLowestAuraWithLimit`): to the lowest-level serving node still under base x limit. `increaseLowestAura`: the same without a limit.
- **Nearest node for the magnet** (`getClosestAuraWithinRange`): unlocked, loaded, within the range.
- **Exchange per update, for each loaded neighbour:** when level < base and level < the neighbour's level, with chance 1 - level / neighbour level: 1 vis moves in, and random flux 1 is tried.
- **Pull:** when 0.25 < squared distance < (level A + level B) / 2, each unlocked node moves toward the other by offset / squared distance x other level / sum of levels; 1 in 25 adds 1 Motion flux.
- **Merge:** when squared distance <= 0.3 and no pull applied: the higher base survives (ties: the neighbour), gains 75% of the other's level and 33% of its base, moves to the midpoint, takes all its flux, plus Exchange flux of 10% and random flux of 30% of a base; the other is deleted.
- **Overfull:** level > base: with chance 1 - base / level, random flux 1.
- **Not ported:** `Config.foundIMP` (drains 5 vis per update and changes research when a certain other mod's achievement is present).

**Corrected from the Java (2026-12-27):** Two ranges: drawing vis uses base / 4, while getAurasWithin (crystal capacitor, infused stones) uses the full base level.

### Aura regeneration

Deliberate change (planning/classic-bug-policy.md, section 15). The Java has no regeneration of its own: a node rises only from a neighbour or from a crystal cluster (`TileCrystal`, up to 110% of base). So the fallback rate applies: +1 vis per node per 1200 ticks while its chunk is loaded, up to its base level, from 0 as well, as one constant `AURA_REGEN_TICKS`. It never lowers a node above base.

### Aura storage

One attachment per level: the next key and every node by key, with a chunk index rebuilt on load and kept on moves. The original stored nodes in chunk data and a file with timed backups (`backup_interval`, `backup_files`); those two options have no use here and are left out. `remove_aura_nodes` true clears the nodes at the next start and is set back to false.

### Flux on nodes

`AuraManager#addFluxToClosest, #addRandomFlux, #removeRandomFlux`, `AuraCalculationThread#checkFlux`.

- Spilled aspects go to the nearest node that serves the position; with none, they are lost.
- **Random flux n:** n tries, each 1 in 5; then evenly the biome's aspect, one from the weighted list of 20 (`addRandomFlux`), or Flux.
- **By type, per update:** pure 1 in 20 tries to remove 1 (1 in 5, the first aspect only); dark 1 in (5 + average flux) adds 1 Evil or Death; unstable 1 in (1 + average flux) tries random flux 1.
- Aspects whose element is 999 are dropped from a node when a change is applied.

### Flux events

`AuraCalculationThread#checkFlux`, `AuraManager#spawnMinorFluxEvent` and the methods it calls. Per update, for each aspect a roll of 2500: under 10 with 10 or more: minor; 10-14 with 25 or more: moderate; 15-19 with 50 or more: major. The first hit ends the check. At most one event runs per tick. Success removes 10, 25 or 50 of the aspect.

- **Minor:** 1 in 3 a wisp of that aspect at the node; otherwise by aspect: Power, Destruction: lightning on a creature under open sky; Death: Angry Zombie; Evil: witch; Fire: Firebat; Crop, Plant, Wood: bone meal on the surface; Pure: only the flux goes; others below. No entry: nothing.
- **Effects** (up to 3 creatures within base / 4, 100-299 ticks, level I): Poison, Insect: poison; Dark, Void: blindness; Armor: resistance; Motion: speed; Flight: jump boost; Tool: haste; Rock: mining fatigue; Cold: slowness; Sound, Knowledge, Fungus: nausea. Players read "The air around you suddenly becomes suffused with strange energies." (dark green, italic).
- **Moderate:** Pure: only the flux goes; Weather: 1 in 10, when not raining, rain and "It begins to rain as flux disrupts the weather"; Death: Giant Angry Zombie 5 above the surface and "A nearby node spews forth something foul." to players within 64.
- **Major:** Pure; Weather, Power: when not raining, rain (no thunder: the original sets its timer to 1, so the game ends it a tick later) and "The sky tears with thunder as flux disrupts the weather." (blue, italic).
- Zombies and Firebats from flux have Strength I for 32000 ticks. Spawns are off by up to base / 12 (growth: base / 8).
- **Java bug not kept:** a node with a base under 12 (8 for growth) makes the random offset fail, and that event blocks the queue for good. Clamp the offset range to at least 1, and take every event off the queue whatever its outcome.

### Aura node sync and drawing

`AuraManager#sendNodePacket, #sendNodeTransferFXPacket`, `RenderEventHandler#renderAuraNodes`.

- A node is sent to players within max(32, base / 4) blocks after any change and every 200 ticks (10 seconds in the Java); a deletion is sent at once; a transfer sends its two ends to players within the distance + 32.
- Drawn only with the Goggles of Revealing worn, for at most 10 nodes within 64 blocks, through no depth writes, added to the picture. Sizes scale with level / 1000. Layers: `aura_1`, `aura_2`, `aura_3` turning at 500, -400 and 300 ticks a turn and pulsing; then `aura_1` again at -200 (normal) or `pure`, `vortex` (blended normally) or `chaos` at -90; `aura_lock` on top when locked. The shown position trails the real one by 1/50 a frame.
- `RenderEventHandler#renderGogglesHUD` is never called: `GUITicker` has its own. `#blockHighlight` and `#drawTagOnJar` are the goggles' block read-out, in the items part.

### Enchantment definitions

`Config#initialize:456-480` and the six classes; the second constructor argument is the weight. Every max cost is 61 + 10 per further level.

| Id (name) | Weight | Levels | Min cost | Goes on | Not with |
|---|---|---|---|---|---|
| potency (Potency) | 4 | 3 | 10 + 11 | charged wands | |
| frugal (Frugal) | 5 | 3 | 5 + 11 | charged wands | Charging |
| charging (Charging) | 2 | 1 | 20 | charged wands | Frugal |
| wandfortune (Treasure) | 3 | 3 | 15 + 9 | Equal Trade, Excavation | |
| haste (Haste) | 3 | 3 | 15 + 9 | boots | |
| repair (Repair) | 2 | 2 | 20 + 10 | vis-repairable gear, not wands | Unbreaking |

All six come from the enchanting table and on books. The Rod of the Nine Hells is deferred. **Haste** (`EventHandler:243-249`): walking speed +0.015 per level (base 0.1), not while flying: a `movement_speed` attribute effect in the enchantment's file. Its air speed part (+0.0099 per level) has no attribute. What the others do is in the wand, bore and Repair tickets.

### Config file

`Config#initialize:386-455`. General: node_rarity 23, special_node_rarity 75, display_aspects false, allow_cheat_sheet false, allow_warded_stone true, golem_chest_interact true, portablehole_blacklist (iron door). World_Regeneration: regen_key DEFAULT; aura_nodes, remove_aura_nodes, structures, cinnibar_ore, amber_ore, infused_stone, trees all false. Research: base_exp_chance 33, base_safe_chance 15, base_safe_loss 25, base_thorough_chance 55, base_thorough_loss 75. Monster_Spawning: spawn_angry_zombies, spawn_fire_bats true. Block, item, entity and enchantment ids have no use here. The hole always refuses, besides the option: flux goo, infernal furnace, infusion altar blocks, arcane wood, bed, wooden and iron doors (`CommonProxy#registerBlocks`). Port rules (the conductor's decisions): no `backup_interval` and `backup_files` (Config:396-401), the aura is saved with the world; Angry Zombies spawn in every overworld biome but mushroom fields (Config:767-782 names the twelve of its time); only a plate's owner works a door with it, not its guests, as in the original.

### Chest loot tables

`Config#initLoot`. Thaumium ingot and amber (common), knowledge fragment (uncommon), thaumium sword, pickaxe, axe and hoe (rare):

| Chest | Common | Uncommon | Rare |
|---|---|---|---|
| dungeon | 1-3, weight 20 | 1-2, 15 | 1, 5 |
| jungle temple, desert pyramid | 1-3, 5 | 1-2, 4 | 1, 1 |
| mineshaft, stronghold corridor, crossing, library | 1-3, 4 | 1-2, 3 | 1, 1 |

Also: library, knowledge fragment 3-6, weight 20; village blacksmith, thaumium ingot 1-3, weight 10.

### Object aspect tables

`Config#initModCompatibility` (2822-3086) gives aspects to ore dictionary names and other mods' items, and sets the found-metal flags the research entries use. `Config#initTags` (1843-2097) gives them to vanilla and own objects; that table, the aspect list and the rules of an entry are in part other ("Aspects of items"); how an object without an entry gets aspects from its recipe is `ThaumcraftCraftingManager` (part other3).

### Research entry table

`Config#initResearch` (2158-2780): about 85 entries, each with key, aspects, map column and row, icon, and parents, siblings, hidden, stub or auto-unlock marks. Texts are in `research.xml`. Metals that no installed mod has are left out (`foundCopper`, `foundTin`, ...). The Flying Carpet and Rod of the Nine Hells entries are deferred.

**Corrected from the Java (2026-12-27):** None of the 85 projects in research.xml is the Flying Carpet's or the Rod of the Nine Hells': port all 85.

### Teleporter

`BETeleporter`: a teleporter that builds no portal and moves nothing, used by `WorldTicker` when an item or player crosses dimensions. Nothing to port of its own.

### other3

Thaumcraft 3, part other3: what the other parts left. Research progress and who knows what, the book's texts, aspects worked out from recipes, the network messages, chunk regeneration, sounds, the recipes of blocks and of other mods' metals. The mod has no key bindings (only the space bar on the deferred carpet), no commands, no achievements (`Config#initAchievements` is empty).

### Research notes progress

`ResearchManager`, `ResearchNoteData`. A note holds the research key, its aspects, a progress count per aspect and 64 "failed" counts per aspect id. Total progress is the sum of the counts over the sum of the research's amounts; an aspect's is its count over its amount. A note whose aspects no longer match the research is rebuilt, keeping the counts of the aspects still there.
- Matching (table without notes): of the researches that are not stub, alternate, lost or finished and whose requirements are met, the one sharing the most of the five offered aspects; the first on a tie, none at 0.
- Lost research: notes without data (crafted from nine knowledge fragments) become, at the first press, a random research flagged lost, not finished, requirements met. When there is none, the slot turns into 7 to 9 knowledge fragments.
- Table press: each offered aspect the research does not have adds round((2 + random(loss chance)) / 10) to its failed count, up to 100. Each aspect it has gets 1 + amount / 2 tries (whole division), each at the success chance, times 0.9 after every success; a success adds 1, never above the research's amount.
- Experimental (crucible): per aspect one try, success when random(100) <= chance; +1, and the chance becomes chance x 0.9, rounded down.
- A new note in the pack needs scribing tools with uses left (one use) and one paper; a note for the same research already in the pack is used instead.

### Who knows which research

`ResearchManager:358-468`, `PacketHandler:681-710`. Kept per player and through death. At login the 18 auto-unlocked entries are added and the whole list goes to that player only; finishing one sends its key, which also queues the popup.
- An unknown key counts as finished. The requirements are all parents and all hidden parents.
- Finishing one already known does nothing. The achievement check that switched research off (`foundIMP`) is left out.

### Crucible crafting with the wand

`ThaumcraftCraftingManager:138-224`, `ResearchManager#isCrucibleCreationSuccessful`. Of the recipes that match the crucible, the one with the most different aspects; the first on a tie. It repeats while it matches: the output count and the vis cost (5 each) grow with every round.
- Research finished: always succeeds. Requirements missing: nothing is made. Otherwise it is an experiment: find or make notes for it ("Your discover something, but you can't record your findings!" when that fails), progress them at base_exp_chance (33) + the square root of output count x 8, rounded down. On progress: "You've learned something new!", and the item is made with a chance equal to the notes' total progress; at 100% the notes become a Discovery. Without progress no item.
- Whatever happens, the aspects of the recipe are used and the rest spills.

### Aspects worked out from recipes

`ThaumcraftCraftingManager:386-1028`. An item: its own entry, else its any-damage entry, else from recipes; the result is remembered. Items already being looked at give nothing, and the search stops at 100 items. The kinds are tried in this order; the first that gives something wins:
1. Crucible: Magic round(cost / 10), and each aspect / output count, whole division.
2. Arcane: ingredients, plus Magic round(cost / 10 / output count). Of several recipes the one with the largest sum of ingredient aspects, the last on a tie.
3. Infusion: the same, plus the recipe's own aspects, round(amount / output count). The kind that tests NBT gives nothing.
4. Crafting: the ingredients only; the recipe with the smallest sum above 0. For a tag the first item with aspects.
- An ingredient aspect counts as amount x number / output count; at 0.5 or less it is dropped, else max(round(0.8 x that), 1). Aspects the ingredient's container item (bucket) also has are left out. Smelting is not used.
- The filled jar adds its essentia. A potion adds Water 1, Destruction 2 when it is thrown, and per effect Magic 2 x level and 3 x level of: speed Motion, slowness Trap, haste Tool, mining fatigue Trap, strength Weapon, healing Heal, harming Death, jump boost Flight, nausea Eldritch, regeneration Heal, resistance Armor, water breathing Wind, invisibility Vision, blindness Dark, night vision Vision, hunger Death, weakness Death, poison Poison; fire resistance Armor 1 x level and Fire 2 x level.
- The list keeps five aspects (Aspects of items).

**Corrected from the Java (2026-12-27, second round):** Joined by the larger amount of each aspect (ObjectTags#merge), not added (ThaumcraftCraftingManager:407-598).

### Bonus aspects of gear

`ThaumcraftCraftingManager#getBonusTags`, added for one stack in the crucible, the research table and the hover display. Armour: Armor its points + 1. Sword: Weapon damage x 2 - 4. Bow: Weapon 6, Flight 2. Tools: Tool (harvest level + 1) x 2. Two other damageable tools (`vi`, `uo`: take shears and hoes, unconfirmed) Tool 1, 2, 4 or 8 up to wood, stone or gold, iron, and above.
- Each enchantment, at 2 x level: respiration Wind, aqua affinity Water, bane of arthropods Insect, efficiency Tool, feather falling Flight, fire aspect Fire, flame Fire, fortune Valuable, infinity Craft, knockback Wind, looting Valuable, power Weapon, protection Armor, punch Wind, sharpness Weapon, silk touch Exchange, smite Destruction, unbreaking Rock, Charging Exchange, Frugal Control, Haste Motion, Potency Power, Wand Fortune Valuable. At 1 x level each: blast protection Armor and Destruction, fire protection Armor and Fire, projectile protection Armor and Flight, thorns Weapon and Plant, Repair Craft and Tool. Then Magic 2 x the sum of all levels. Books count their stored enchantments.

**Corrected from the Java (2026-12-27):** Merged, the larger amount kept, not added: Sharpness V on an iron sword gives Weapon 10, not 18. Potions too (ThaumcraftCraftingManager:417-598).

### Aspect icon

`UtilsFX#drawTag`: 16x16 on screen from a 32x32 cell of `ss_tags_1.png` (`ss_tags_2.png` for the grey form, at most 0.8 opaque), column id % 8, row id / 8, tinted with the aspect's colour. Optional backing 18x18, colour 0xAA000000. An amount above 1 in half-size white text with a black outline at the bottom right; a bonus above 0 at the top left over a sparkle from `particles.png` (row 3, 32 frames, one a tick).

### Network messages

`PacketHandler`, channels TC (from the server) and TCF (from the client). Packets 0-12 and 14-16 are block entity state: the engine's block entity sync does that. Of our own:

| Original | Message | To |
|---|---|---|
| 13 | bore dig (be1-bore-dig) | within 96 blocks |
| 20, 21, 22 | node, transfer, deletion (o2-aura-sync) | Aura node sync and drawing |
| 41 | wisp zap: source and target | within 64 blocks |
| 60 | block sparkle: position, colour (0 wand structures, 3 trade wand) | within 64 blocks |
| 61 | block bubbles: position, colour, on the four sides (Axe of the Stream) | within 64 blocks |
| 100, 101 | research finished (popup); all finished | that player |
| 110 | server config | that player at login |
| 30, 40 | space bar, carpet mount | deferred with the carpet |

Server config: allow_cheat_sheet, allow_warded_stone, the four table chances and base_exp_chance. The client uses these while connected and its own again afterwards.

### Chunk regeneration

`EventHandler:176-191`, `WorldTicker:44-70`. Every saved chunk is marked with regen_key. A loaded chunk without the current mark is queued when any of the six World_Regeneration switches is on; 10 chunks a dimension a tick are worked off with the chunk's own world generation seed, running only the steps whose switch is on, then marked. Changing regen_key does old chunks again.
- `ThaumcraftWorldGenerator:126-222`. Trees switch: silverwood, greatwood, cinderpearl; the others: structures, aura, cinnabar, amber, infused stone. In the Nether only the aura step.
- The engine places a feature in a loaded chunk: `level.place_feature` (configured, one position) or `level.place_placed_feature`, server only, with the 3x3 chunks around it loaded. The second refuses a `minecraft:biome` filter and rolls with the level's random, so the first is used, at positions rolled from the chunk's seed.

**Corrected from the Java (2026-12-27):** Decided: a chunk that is queued keeps its old mark until its steps are done. The original marks every chunk it saves, so one saved while queued is skipped (EventHandler:96-100).

### Sounds

`EventHandler#loadingSounds`: 53 ogg files in `thaumcraft/sound/`, 26 sounds; numbered files are picked at random: spill, bubble (4), golemwood (3), golemstone (3), golemiron (3), golemironshoot, jar (4), key, doorfail, page (2), learn, brain (4), crystal, wispdead, wisplive (3), wand (3), wandfail, rumble, ice (3), shock (2), fireloop, zap (2), dw, swing (2), wind (2), tool (2).

### Warded objects destroy ender pearls

`EventHandler#entitySpawns`: an ender pearl that appears within 5 blocks each way of an owned block vanishes; its thrower reads, in dark purple italics, "The magic of a nearby warded object destroys the ender pearl." `EventHandler#playerInteract`: using anything on an iron guardian owned by someone else is refused with "You are not my Master!".

### Research texts and pages

`research.xml`: 85 projects (one per entry), each with a name, popup text, long text and pages, 213 in all, of kind text, crucible, crafting, arcanecrafting, infusioncrafting or compoundcrafting; a recipe page names a recipe key. `ResearchList.craftingRecipesForResearch` maps that key to a recipe, or for compounds to a structure: size x, y, z, vis cost, and its blocks.
- Structures: THAUMONOMICON (wand over a bookshelf, 25 vis), CRUCIBLE (wand over a cauldron, 25), ACTABLE (wand over a table, 0), RESTABLE (scribing tools over two tables, 0), INFBENCH (2x1x2 arcane stone, 25), INFERNALFURNACE (3x3x3, 100), NODEMAGNET (3x3x3, 300): `Config:836-961`.
- Alternatives that change on the page: MARKERBLOCK, WARDEDSTONE (any colour), TABLE.
- Other mods could add research files (`registerResearchXML`); not ported.

### Recipes of blocks

`Config:805-823, 828, 842-853, 909-1021, 1045-1060, 1093-1281, 1562-1581, 1683-1706`. The item tickets write only recipes that make items. Blocks: 20 crafting (16 markers, amber block, amber bricks, obsidian tile, table), 39 arcane (17 candle, arcane stone, 2 arcane wood, 16 warded stone, warded glass, jar, bore base), 18 infusion (crystal core, hungry chest, levitator, ear, mirror, arcane door, pressure plate, brain jar, 6 clusters, capacitor, alembic, bellows, bore).

All recipes in the Java (`Config:609-613, 800-1841`), blocks and items: 41 crafting (20 blocks, 21 items; two of these are iron ingot to nuggets and back, which vanilla has, so 39 to port), 46 arcane (39, 7), 78 infusion (18, 60), 11 crucible (nitor is a block), 5 smelting (cinnabar, amber, silverwood and greatwood log to charcoal, iron and gold cluster). For each of copper, tin, silver and lead another mod has: 1 smelting and 2 crafting more. The flying carpet and the Rod of the Nine Hells have no recipe.

### Smelting bonus and other mods' metals

`ThaumcraftApi#addSmeltingBonus`, `Config#initModCompatibility`. Extra output of the infernal furnace, by the smelted result: gold ingot gold nugget, iron ingot iron nugget, quicksilver a drop, cooked chicken, beef and pork their nugget; copper, tin, silver and lead ingots their nugget. Dusts of iron, gold, copper, tin, silver and lead as input give none.
- When another mod has the ingot, the copper, tin, silver and lead clusters smelt to 2 of it with 1 xp, and the metal counts as found (its transmutation research and crucible recipe exist). Copper is vanilla now, so always found. The nugget and cluster of a metal that is not found are not in the creative tab (`ItemNugget:20-44`). Ingots to nuggets and back is left to the mod that owns the metal.
- RedPower flax is a crop golems harvest at growth 4.

### Not ported from the other3 files

`SaveManager`, `NodeIdStorage` and the aura backup files: attachments. `PlayerInfo`, `PlayerManager`: the carpet's space bar. `TCVec3`, `TCVec3Pool`, `Utils#copyFile`: the engine's own. `foundIMP` and its popup. The GraviGun and PortalGun messages: those mods are not ported; they could lift warded stone, arcane doors, warded glass and pressure plates.

### structure_gen

### Wizard tower structure

`ComponentWizardTower`, a village piece added by `VillageManager#getVillagePieceWeight`: weight 15, at most 0 to 1 per village (one more in a large one: `random(0 + size, 1 + size)`). It sits at the average ground level. In the port the tower joins the vanilla village house pools through a pool file with `horizon:add_to` (Lithostitched's `add_template_pool_elements`; horizon/docs/modding/src/how-to/content-mods.md:1317-1330). Local coordinates (x, y, z), before the village turns it:

- Shell 1..5 by 1..5, y 0-11, without its corner columns: cobblestone walls, air inside, plank floors at y 0, 5 and 10. Below y -1 cobblestone fills down to the ground; above y 12 is cleared.
- Chiseled stone bricks on the four corners (1 and 5) at y 0, 5 and 10.
- Glass panes at (3, 7-8, 1), (3, 7-8, 5) and (3, 2-3, 5). Glowstone at (3, 5, 3), in the middle floor.
- Ladder on x 4, z 3, y 1-9, with a trapdoor over it at y 10.
- Door at (3, 1-2, 1); a cobblestone stair at (3, 0, 0) when that is air over a solid block.
- Chest at (2, 6, 2) on the upper floor, with the tower's own loot table, 4 to 8 stacks (corrected 2026-12-28, `ComponentWizardTower:82-83`): `ComponentWizardTower:10-20`.
- One wizard villager is spawned with the piece, at local (7, 1, 1).

Not read here, so take them from the Java: the loot entries, the piece's bounding box, and `b(int)`, the villager's profession.

**The port's pools (2026-12-28):** the original rolls a limit of 0 or 1 for each village (`VillageManager:23-25`), which a fixed `limit` cannot say, so the tower has weight 1 and limit 1 in the house pools (`thaumrust_3:wizard_tower`, and `thaumrust_3:wizard_tower_desert` for desert villages): about 35 to 55% of villages get one, never two. In a desert the tower is sandstone, cut sandstone and chiseled sandstone, foundation included (`ComponentWizardTower:102-108`). Magical trees grow in windswept_forest (the old extreme hills edge) and sparse_jungle (jungle hills).

**Corrected from the Java (2026-12-27, fourth round):** Kept as the original: the cobblestone foundation and the clearing cover x 0 to 4, z 0 to 11, so none goes under the wall at x 5 (ComponentWizardTower:91-96).

### Wizard villager trades

`Thaumcraft#load` registers villager type `Config.entWizardId` with the skin `/thaumcraft/resources/wizard.png`, and `VillageManager` as its trade handler (`manipulateTradesForVillager`). The offers, give then get:

| Gives | Gets |
|---|---|
| 1 emerald | 1 knowledge fragment |
| 4-6 quicksilver | 1 emerald |
| 1 emerald | 1 alumentum |
| 4-6 amber | 1 emerald |
| 1 emerald | 1 Nitor (`Config.itemResource` meta 1) |
| 24-31 chicken nuggets | 1 emerald (listed twice, so twice as likely) |
| 2-3 bookshelves | 1 knowledge fragment |
| 1 emerald | 2-3 shards of one kind, air, fire, water, earth or vis |
| 1 Wand of the Adept | 2-3 knowledge fragments |

The amounts are rolled once per villager and kept. The 1.4.7 villager shuffles the list, starts with one offer and gains more as he trades: that part is vanilla's code, not in this archive. He has no work block, so in the current game the port must keep his profession from being reset (a villager with no job site, level 1 and no experience loses it).

### Wizard villager look

The vanilla villager body with `thaumcraft/resources/wizard.png` as its whole skin; the mod has no model or renderer of its own for him. The current game draws a villager as a biome skin with a profession layer on top, so the port's profession layer must be opaque wherever the original skin is, or the biome's robe shows through.
<!-- parts:end -->
