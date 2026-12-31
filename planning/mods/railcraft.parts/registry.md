# RustyRails registry

Source: `assets/decompiled/rustyrails/rustyrails/` (Minecraft 1.4.7). Names: `rustyrails/common/lang/en_US.lang` inside `assets/direwolf20/mods/rustyrails.jar`. Lang keys are the `tag` values, so `rc.cube.steel.block` is `cube.steel.block=Block of Steel`.

Legend: `UNSURE` = not read yet or not confirmed. Metadata = enum ordinal unless a table says otherwise.

## 1. Blocks

### 1.1 Block registration (`blocks/RustyRailsBlocks.java`)

Each block is registered only if its config id is > 0 (`RustyRailsConfig.getBlockId`). Harvest levels come from `MinecraftForge.setBlockHarvestLevel`.

| Block (config key) | Item class | Harvest tool and level | Notes |
|---|---|---|---|
| `block.track` (`BlockTrack`) | `ItemTrack` | crowbar 0, pickaxe 0 | `registerBlockTrack` |
| `block.elevator` (`BlockTrackElevator`) | default item | crowbar 0, pickaxe 0 | `registerBlockRailElevator`; recipe below |
| `block.detector` (`BlockDetector`) | `ItemDetector` | UNSURE | one stack per `BlockDetector.Detector` value, name from `getBlockNameFromMetadata` |
| `block.machine.alpha` (`BlockMachine`) | `ItemMachine` | see 1.3 | all 16 light opacity 255 |
| `block.machine.beta` (`BlockMachine`) | `ItemMachine` | see 1.3 | light opacity 0 for engines, iron tank parts, boiler tanks, sentinel |
| `block.machine.gamma` (`BlockMachine`) | `ItemMachine` | see 1.3 | light opacity 0 for liquid loader and unloader; a creative tab `tj.e` is set (UNSURE which tab) |
| `block.signal` (`BlockSignal`) | `ItemSignal` | pickaxe 2, crowbar 0 | see 1.5 |
| `block.post` (`BlockPost`) | `ItemPost` | pickaxe not set for wood (axe 0, `ModuleStructures:32`); stone and metal posts pickaxe 1 (`ModuleStructures:36,40`) | 3 metas (wood, stone, metal); hardness 3 (`BlockPost` `c(3.0F)`) |
| `block.post.metal` (`BlockPostMetal`) | `ItemPostMetal` | pickaxe 1 (`ModuleStructures:40`) | 16 colour metas; hardness inherited from its base (`BlockPostMetal` sets only sound; base class UNSURE) |

### 1.2 Aesthetics

**Cube** (`blocks/aesthetics/cube/EnumCube.java`, `BlockCube`). Hardness and resistance are the enum's values; both are `float`.

| Meta | Enum | Tag | Name | Hardness | Resistance | Module | Creative tab |
|---|---|---|---|---|---|---|---|
| 0 | `WORLD_ANCHOR` (deprecated) | `world.anchor` | World Anchor | 10 | 60 | AUTOMATION | no |
| 1 | `CONCRETE_BLOCK` | `concrete.block` | Block of Concrete | 3 | 15 | STRUCTURES | yes |
| 2 | `STEEL_BLOCK` | `steel.block` | Block of Steel | 5 | 15 | FACTORY | yes |
| 3 | `INFERNAL_BRICK` | `brick.infernal` | Infernal Brick | 3 | 15 | STRUCTURES | yes |
| 4 | `CRUSHED_OBSIDIAN` | `crushed.obsidian` | Crushed Obsidian | 2 | 45 | FACTORY | yes |
| 5 | `SANDY_BRICK` | `brick.sandy` | Sandy Brick | 2 | 10 | STRUCTURES | yes |

Crushed Obsidian is a falling cube (`EntityFallingCube`); the enum does not say more. UNSURE: falling and drop behaviour (`CrushedObsidian.java`, not read).

**Post** (`blocks/aesthetics/post/EnumPost.java`, `BlockPost`). Texture index is a sprite index into the RustyRails terrain sheet.

| Meta | Enum | Tag | Name (lang) | Texture |
|---|---|---|---|---|
| 0 | `WOOD` | `rc.post.wood` | Wooden Post | 87 |
| 1 | `STONE` | `rc.post.stone` | Stone Post | 103 |
| 2 | `METAL` (in `BlockPostMetal`) | `rc.post.metal` | Metal Post | 169 |

Metal posts (`BlockPostMetal`) add 16 colours: black, blue, brown, cyan, gray, green, light blue, light gray, lime, magenta, orange, pink, purple, red, white, yellow (lang `post.metal.<colour>`). Colour meta order: UNSURE (`BlockPostMetal.java`, not read).

Post hardness 3 (`BlockPost` `c(3.0F)`), resistance not set in `BlockPost` (vanilla default; UNSURE). Metal post inherits the base (UNSURE).

**Wall** (`blocks/aesthetics/wall/EnumWall.java`, `BlockRustyRailsWall`). Hardness: infernal 3, sandy 2, concrete 3 (from `EnumCube`); every other wall takes the hardness of its source block (`BlockRustyRailsWall` default branch, `block.m(world,x,y,z)`). Resistance: infernal, sandy, concrete use `EnumCube` resistance x 3/5 (`BlockRustyRailsWall:201-205`); others use the source block.

| Meta | Enum | Name (lang) | Texture | Uses block texture | Source block (recipe input) |
|---|---|---|---|---|---|
| 0 | `INFERNAL` | Infernal Brick Wall | 215 | yes | `EnumCube.INFERNAL_BRICK` |
| 1 | `SANDY` | Sandy Brick Wall | 214 | yes | `EnumCube.SANDY_BRICK` |
| 2 | `CONCRETE` | Concrete Wall | 103 | yes | `EnumCube.CONCRETE_BLOCK` |
| 3 | `SNOW` | Snow Wall | 66 | no | snow block (`amq.aX`) |
| 4 | `ICE` | Ice Wall | 67 | no | ice (`amq.aW`) |
| 5 | `STONE_BRICK` | Stone Brick Wall | 54 | no | stone brick meta 0 |
| 6 | `STONE_BRICK_MOSSY` | Mossy Stone Brick Wall | 100 | no | stone brick meta 1 |
| 7 | `STONE_BRICK_CRACKED` | Cracked Stone Brick Wall | 101 | no | stone brick meta 2 |
| 8 | `STONE_BRICK_CHISELED` | Chiseled Stone Brick Wall | 213 | no | stone brick meta 3 |
| 9 | `NETHER_BRICK` | Nether Brick Wall | 224 | no | nether brick (`amq.bD`) |
| 10 | `BRICK` | Brick Wall | 7 | no | brick (`amq.ao`) |
| 11 | `SANDSTONE` | Sandstone Wall | 192 | no | sandstone meta 0 |
| 12 | `SANDSTONE_CHISELED` | Chiseled Sandstone Wall | 229 | no | sandstone meta 1 |
| 13 | `SANDSTONE_SMOOTH` | Smooth Sandstone Wall | 230 | no | sandstone meta 2 |
| 14 | `OBSIDIAN` | Obsidian Wall | 37 | no | obsidian (`amq.as`) |

Wall recipe (`EnumWall.registerRecipes`): 6 walls from 6 blocks in shape `SSS / SSS`; Nether Brick Wall gives 5 from `S_S / SSS`. Each wall is only registered if enabled (module STRUCTURES and sub-block config).

Cube enabling (`EnumCube.isEnabled`): Concrete, Infernal and Sandy use STRUCTURES; Steel and Crushed Obsidian use FACTORY; World Anchor uses AUTOMATION.

### 1.3 Multi-block and machine blocks (names and stats only)

Hardness 2 and resistance 4.5 for machine blocks (`TileMachineBase#getHardness`, `#getResistance`; explosion resistance x 3/5). World Anchor and Sentinel: hardness 20, resistance 60 (`TileAnchorWorld`, `TileSentinel`). Iron Tank: resistance 15 (`TileTankIron`). Light: `TileMachineBase` 0; Boiler firebox and multi-block oven 13 while burning and structure valid (`TileBoilerFirebox`, `TileMultiBlockOven`). Harvest level is from `RustyRailsBlocks`.

**Alpha** (`blocks/machine/alpha/EnumMachineAlpha.java`, `block.machine.alpha`). Textures are indexes per face (array); index beyond length uses 0.

| Meta | Enum | Name (lang) | Module | Harvest (pickaxe level, crowbar) | Creative tab |
|---|---|---|---|---|---|
| 0 | `WORLD_ANCHOR` | World Anchor (`machine.alpha.world.anchor`) | CHUNK_LOADING | pickaxe 3, crowbar 0 | yes |
| 1 | `TURBINE` | Steam Turbine Housing (`machine.alpha.turbine`) | ENERGY | pickaxe 2, crowbar 0 | yes |
| 2 | `PERSONAL_ANCHOR` | Personal Anchor (`machine.alpha.personal.anchor`) | CHUNK_LOADING | pickaxe 3, crowbar 0 | yes |
| 3 | `STEAM_OVEN` | Steam Oven (`machine.alpha.steam.oven`) | FACTORY | pickaxe 2, crowbar 0 | yes |
| 4 | `LIQUID_UNLOADER` (deprecated) | Liquid Unloader | none | pickaxe 2, crowbar 0 | no |
| 5 | `ITEM_UNLOADER_ADVANCED` (deprecated) | Adv. Item Unloader | none | pickaxe 2, crowbar 0 | no |
| 6 | `DISPENSER_CART` (deprecated) | Cart Dispenser | none | pickaxe 2, crowbar 0 | no |
| 7 | `COKE_OVEN` | Coke Oven (`machine.alpha.coke.oven`) | FACTORY | pickaxe 2, crowbar 0 | yes |
| 8 | `ROLLING_MACHINE` | Rolling Machine | FACTORY | pickaxe 2, crowbar 0 | yes |
| 9 | `ENERGY_LOADER` (deprecated) | Energy Loader | none | pickaxe 2, crowbar 0 | no |
| 10 | `ENERGY_UNLOADER` (deprecated) | Energy Unloader | none | pickaxe 2, crowbar 0 | no |
| 11 | `FEED_STATION` | Feed Station (`machine.alpha.feed.station`) | AUTOMATION | axe 1, crowbar 0 | yes |
| 12 | `BLAST_FURNACE` | Blast Furnace (`machine.alpha.blast.furnace`) | FACTORY | pickaxe 2, crowbar 0 | yes |
| 13 | `DISPENSER_TRAIN` (deprecated) | Train Dispenser | none | pickaxe 2, crowbar 0 | no |
| 14 | `TANK_WATER` | Water Tank (`machine.alpha.tank.water`) | TRANSPORT | axe 1, crowbar 0 | yes |
| 15 | `ROCK_CRUSHER` | Rock Crusher (`machine.alpha.rock.crusher`) | FACTORY | pickaxe 2, crowbar 0 | yes |

Alpha metas are the ordinals. Note: `FEED_STATION` and `TANK_WATER` use axe 1, the anchors use pickaxe 3, everything else pickaxe 2.

Alpha textures (index list per enum, from `EnumMachineAlpha`): e.g. `BLAST_FURNACE` `{215,215,215,215,216,215,216,217}`, `COKE_OVEN` `{170,170,170,170,171,170,171,172}`, `ROCK_CRUSHER` `{3,5,4,4,4,4}`. Full table: UNSURE, re-read the enum if needed.

Multi-block sizes from lang (`gui.tip.*`): Blast Furnace 3x4x3 hollow; Coke Oven 3x3x3 hollow; Rock Crusher 3x2x2; Water Tank 3x3x3 hollow; Iron Tank parts, boiler tanks, boiler fireboxes: variable size.

**Beta** (`blocks/machine/beta/EnumMachineBeta.java`, `block.machine.beta`).

| Meta | Enum | Name (lang) | Module | Harvest | Light opacity |
|---|---|---|---|---|---|
| 0 | `TANK_IRON_WALL` | Iron Tank Wall | TRANSPORT | pickaxe 2, crowbar 0 | 0 |
| 1 | `TANK_IRON_GAUGE` | Iron Tank Gauge | TRANSPORT | pickaxe 2, crowbar 0 | 0 |
| 2 | `TANK_IRON_VALVE` | Iron Tank Valve | TRANSPORT | pickaxe 2, crowbar 0 | 0 |
| 3 | `BOILER_TANK_LOW_PRESSURE` | Low Pressure Boiler | ENERGY | pickaxe 2, crowbar 0 | 0 |
| 4 | `BOILER_TANK_HIGH_PRESSURE` | High Pressure Boiler | ENERGY | pickaxe 2, crowbar 0 | 0 |
| 5 | `BOILER_FIREBOX_SOLID` | Solid Fueled Firebox | ENERGY | pickaxe 2, crowbar 0 | 255 |
| 6 | `BOILER_FIREBOX_LIQUID` | Liquid Fueled Firebox | ENERGY | pickaxe 2, crowbar 0 | 255 |
| 7 | `ENGINE_STEAM_HOBBY` | Hobbyist's Steam Engine | ENERGY | pickaxe 2, crowbar 0 | 0 |
| 8 | `ENGINE_STEAM_LOW` | Commercial Steam Engine | ENERGY | pickaxe 2, crowbar 0 | 0 |
| 9 | `ENGINE_STEAM_HIGH` | Industrial Steam Engine | ENERGY | pickaxe 2, crowbar 0 | 0 |
| 10 | `SENTINEL` | Anchor Sentinel | CHUNK_LOADING | pickaxe 3, crowbar 0 | 0 |

Beta bug to note: `RustyRailsBlocks.registerBlockMachineBeta` sets the `SENTINEL` harvest level on `blockMachineAlpha` (not beta) at lines 162-163. UNSURE whether this is intended. Port should not copy it blindly.

Beta gui tips: boilers, tanks and engine states as in lang `gui.tip.boiler.*` and `gui.tip.tank.*`.

**Gamma** (`blocks/machine/gamma/EnumMachineGamma.java`, `block.machine.gamma`). All harvest pickaxe 2, crowbar 0.

| Meta | Enum | Name (lang) | Module | Light opacity |
|---|---|---|---|---|
| 0 | `ITEM_LOADER` | Item Loader | TRANSPORT | 255 |
| 1 | `ITEM_UNLOADER` | Item Unloader | TRANSPORT | 255 |
| 2 | `ITEM_LOADER_ADVANCED` | Adv. Item Loader | TRANSPORT | 255 |
| 3 | `ITEM_UNLOADER_ADVANCED` | Adv. Item Unloader | TRANSPORT | 255 |
| 4 | `LIQUID_LOADER` | Liquid Loader | TRANSPORT | 0 |
| 5 | `LIQUID_UNLOADER` | Liquid Unloader | TRANSPORT | 0 |
| 6 | `ENERGY_LOADER` | Energy Loader | IC2 | 255 |
| 7 | `ENERGY_UNLOADER` | Energy Unloader | IC2 | 255 |
| 8 | `DISPENSER_CART` | Cart Dispenser | AUTOMATION | 255 |
| 9 | `DISPENSER_TRAIN` | Train Dispenser | TRAIN | 255 |

Gamma textures per face: e.g. `ITEM_LOADER` `{12,10,11,11,11,11}`, `LIQUID_UNLOADER` `{26,28,27,27,27,27}`. Note: the Gamma enum lists `ENERGY_*` and `DISPENSER_*` entries that Alpha also lists as deprecated. Only the Gamma entries are live.

### 1.4 Detector (`blocks/detector/`)

`BlockDetector` with `Detector` enum; tiles: `TileDetector`, `TileDetectorAdvanced`, `TileDetectorAnimal`, `TileDetectorFilter`, `TileDetectorItem`, `TileDetectorLocomotive`, `TileDetectorSheep`, `TileDetectorTank`, `TileDetectorTrain`, `TileDetectorVillager`. Names (lang, all `detector.<key>`):

| Name | Lang |
|---|---|
| Detector - Advanced | advanced |
| Detector - Age | age |
| Detector - Animal | animal |
| Detector - Any | any |
| Detector - Cart | cart |
| Detector - Empty | empty |
| Detector - Energy | energy |
| Detector - Explosive | explosive |
| Detector - Item | item |
| Detector - Locomotive | locomotive |
| Detector - Mob | mob |
| Detector - Player | player |
| Detector - Powered | powered |
| Detector - Sheep | sheep |
| Detector - Tank | tank |
| Detector - Train | train |
| Detector - Villager | villager |

Hardness 2 (`BlockDetector` `c(2.0F)`, `blocks/detector/BlockDetector.java:32`). Stack: one per `Detector` value. Meta = `Detector` ordinal (enum order not read: UNSURE). Drop: the block itself (no drop override found).

### 1.5 Signals (`blocks/signals/EnumSignal.java`, `block.signal`) — names and stats

Constructor: `(module, primaryTexture, secondaryTexture, hardness, needsSupport, isPost, tag, tile)`. Hardness is the 4th argument. This table lists the registered constructor values.

| Enum | Name (lang) | Module | Tex 1 | Tex 2 | Hardness | Needs support | Is post |
|---|---|---|---|---|---|---|---|
| `METAL_POST` | Metal Post (`post.metal`) | none | 169 | 240 | 3 | no | yes |
| `WOOD_POST` | Wooden Post | none | 87 | 87 | 3 | no | yes |
| `STONE_POST` | Stone Post | none | 103 | 103 | 3 | no | yes |
| `BLOCK_SIGNAL` | Block Signal (`signal.block.signal`) | SIGNALS | 55 | 55 | 8 | no | no |
| `DUAL_HEAD_BLOCK_SIGNAL` | Dual-Head Block Signal | SIGNALS | 56 | 56 | 8 | no | no |
| `DISTANT_SIGNAL` | Distant Signal | SIGNALS | 55 | 55 | 8 | no | no |
| `DUAL_HEAD_DISTANT_SIGNAL` | Dual-Head Distant Signal | SIGNALS | 56 | 56 | 8 | no | no |
| `SWITCH_MOTOR` | Switch Motor | SIGNALS | 42 | 42 | 8 | yes | no |
| `SWITCH_LEVER` | Switch Lever | SIGNALS | 42 | 42 | 8 | yes | no |
| `BOX_CAPACITOR` | Signal Capacitor Box | SIGNALS | 88 | 101 | 3 | yes | no |
| `BOX_RECEIVER` | Signal Receiver Box | SIGNALS | 88 | 120 | 3 | yes | no |
| `BOX_CONTROLLER` | Signal Controller Box | SIGNALS | 88 | 119 | 3 | yes | no |
| `BOX_BLOCK_RELAY` | Signal Block Relay Box | SIGNALS | 88 | 117 | 3 | yes | no |

Enum order is assumed to be the meta order (UNSURE: the meta mapping in `BlockSignal` was not read). Hardness is the 4th constructor argument (8 for block signals and switches, 3 for posts and boxes). Light: 5 when a signal aspect is lit (`TileSignalBase`, `TileSignalDualHeadBlockSignal`), otherwise 0.

Signal tuner and surveyor are items: section 2.

### 1.6 Tracks (`blocks/tracks/EnumTrack.java`) — names only

Enum constructor: `(module, meta-or-texture int, tag, tile-tag, int, tile class, track class)`. The second int is UNSURE (meta or texture); the third is `tag`. Lang names are `track.<tag>`.

| Enum | Tag | Name (lang) | Module |
|---|---|---|---|
| `BOARDING` | boarding | Boarding Track | TRACKS |
| `HOLDING` | holding | Holding Track | TRACKS |
| `ONEWAY` | oneway | One-Way Track | TRACKS |
| `CONTROL` | control | Control Track | TRACKS |
| `LAUNCHER` | launcher | Launcher Track | EXTRAS |
| `PRIMING` | priming | Priming Track | EXTRAS |
| `JUNCTION` | junction | Junction Track | TRACKS |
| `SWITCH` | switch | Switch Track | SIGNALS |
| `DISEMBARK` | disembarking | Disembarking Track | TRACKS |
| `SUSPENDED` | suspended | Suspended Track | EXTRAS |
| `GATED_ONEWAY` | gated.oneway | Gated One-Way Track | TRACKS |
| `GATED` | gated | Gated Track | TRACKS |
| `SLOW` | slow | Wooden Track | TRACKS_WOOD |
| `SLOW_BOOSTER` | slow.boost | Wooden Booster Track | TRACKS_WOOD |
| `SLOW_JUNCTION` | slow.junction | Wooden Junction Track | TRACKS_WOOD |
| `SLOW_SWITCH` | slow.switch | Wooden Switch Track | SIGNALS |
| `SPEED` | speed | H.S. Track | TRACKS_HIGHSPEED |
| `SPEED_BOOST` | speed.boost | H.S. Booster Track | TRACKS_HIGHSPEED |
| `SPEED_TRANSITION` | speed.transition | H.S. Transition Track | (see file, line 57-59) |
| `SPEED_SWITCH` | speed.switch | H.S. Switch Track | SIGNALS |
| `BOARDING_TRAIN` | boarding.train | Train Boarding Track | TRAIN |
| `HOLDING_TRAIN` | holding.train | Train Holding Track | TRAIN |
| `COUPLER` | coupler | Coupler Track | TRACKS |
| `DECOUPLER` | decoupler | Decoupler Track | TRACKS |
| `REINFORCED` | reinforced | Reinforced Track | TRACKS_REINFORCED |
| `REINFORCED_BOOSTER` | reinforced.boost | Reinforced Booster Track | TRACKS_REINFORCED |
| `REINFORCED_JUNCTION` | reinforced.junction | Reinforced Junction Track | TRACKS_REINFORCED |
| `REINFORCED_SWITCH` | reinforced.switch | Reinforced Switch Track | TRACKS_REINFORCED |
| `BUFFER_STOP` | buffer.stop | Buffer Stop Track | TRACKS |
| `DISPOSAL` | disposal | Disposal Track | TRACKS |
| `DETECTOR_DIRECTION` | detector.direction | Directional Detector Track | TRACKS |
| `EMBARKING` | embarking | Embarking Track | TRACKS |
| `WYE` | wye | Wye Track | TRACKS |
| `SLOW_WYE` | slow.wye | Wooden Wye Track | TRACKS |
| `REINFORCED_WYE` | reinforced.wye | Reinforced Wye Track | TRACKS |
| `SPEED_WYE` | speed.wye | H.S. Wye Track | TRACKS |
| `LOCKDOWN` | lockdown | Lockdown Track | TRACKS |
| `LOCKDOWN_TRAIN` | lockdown.train | Train Lockdown Track | TRAIN |
| `WHISTLE` | whistle | Whistle Track | LOCOMOTIVES |
| `LOCOMOTIVE` | locomotive | Locomotive Track | LOCOMOTIVES |
| `LIMITER` | limiter | Limiter Track | LOCOMOTIVES |

Track base hardness 1.05 (`BlockTrack` `c(1.05F)`, `blocks/tracks/BlockTrack.java:29`). Reinforced track classes return 80 (`TrackReinforced*`, which of hardness or resistance: UNSURE). Drop: `BlockTrack#quantityDropped` (line 236). Lang also has `track.standard` (Track), `track.elevator` (Elevator Track, `RustyRailsBlocks`), `track.powered` (Booster Track). Track metas: UNSURE.

Drops and light for ores: `BlockOre` hardness 3 (`c(3.0F)`, `blocks/ore/BlockOre.java:53`), tool stone-level (`amq.h` sound). Drop and light for ores: UNSURE (not read). Posts, walls and cubes: no light (0) found in their classes.

## 2. Items

Item stats: `c(n)` is the sprite index (icon), `d(n)` is the max stack size, `e(n)` is the max durability. Evidence: `ItemMagnifyingGlass` uses `d(1)` alongside a stack-1 tool, `RustyRailsPartItems` uses `e(30000)` on the turbine rotor. UNSURE until `Item` is checked. Items with no `d` call are the default stack size (UNSURE: 64 or 1 by durability).

Armour durability is not set in these classes. The material gives a base value. Per-slot durability below uses the vanilla 1.4.7 slot array `{11,16,15,13}` (helmet, chest, legs, boots), not read from the decompiled source, so UNSURE.

### 2.1 Materials (`items/ItemMaterials.java`)

| Material | Kind | Values |
|---|---|---|
| `RAILCRAFT_STEEL` | tool | harvest level 2, durability 500, speed 7.0, attack damage 2, enchantability 9 |
| `RAILCRAFT_STEEL` | armour | base 25, damage reduction `{2,6,5,2}` (helmet, chest, legs, boots), enchantability 8 |
| `RAILCRAFT_GOGGLES` | armour | base 20, damage reduction `{1,3,2,1}`, enchantability 15 |
| `RAILCRAFT_OVERALLS` | armour | base 5, damage reduction `{1,3,2,1}`, enchantability 15 |

Derived armour durability (base times the UNSURE slot array): steel helmet 275, steel chest 400, steel legs 375, steel boots 325, goggles (helmet slot) 220, overalls (legs slot) 75.

### 2.2 Tools and armour (`items/RustyRailsToolItems.java`, `ItemCrowbar`, `ItemSteel*`)

| Item (tag) | Class | Icon `c()` | Durability | Harvest / tool class | Repair | Loot (config weight) |
|---|---|---|---|---|---|---|
| Crowbar (`rc.tool.crowbar`) | `ItemCrowbar` (ItemTool) | 8 | UNSURE (material `uq.c` not read) | class `crowbar` 0; attack 3 | none set | `tool.crowbar` 10 (mineshaft/dungeon, `addLootTool` 1-1) |
| Steel Sword (`rc.tool.steel.sword`) | `ItemSteelSword` | UNSURE | 500 | attack 2 | `ingotSteel` | `addLootWarrior` 1-1, weight 5 |
| Steel Shovel (`rc.tool.steel.shovel`) | `ItemSteelShovel` | UNSURE | 500 | class `shovel` 2 | `ingotSteel` | `addLootTool` 1-1, weight 5 |
| Steel Pickaxe (`rc.tool.steel.pickaxe`) | `ItemSteelPickaxe` | UNSURE | 500 | class `pickaxe` 2 | `ingotSteel` | `addLootTool`, weight 5 |
| Steel Axe (`rc.tool.steel.axe`) | `ItemSteelAxe` | 48 | 500 | class `axe` 2 | `ingotSteel` | `addLootTool`, weight 5 |
| Steel Hoe (`rc.tool.steel.hoe`) | `ItemSteelHoe` | UNSURE | 500 | none set | `ingotSteel` | none |
| Steel Helmet (`rc.armor.steel.helmet`) | `ItemSteelArmor(type 0)` | UNSURE | 275 derived | armour slot 0 | `ingotSteel` | `addLootWarrior` weight 5 (`armor.steel.helmet`) |
| Steel Chestplate (`rc.armor.steel.plate`) | `ItemSteelArmor(type 1)` | UNSURE | 400 derived | slot 1 | `ingotSteel` | weight 5 |
| Steel Leggings (`rc.armor.steel.legs`) | `ItemSteelArmor(type 2)` | UNSURE | 375 derived | slot 2 | `ingotSteel` | weight 5 |
| Steel Boots (`rc.armor.steel.boots`) | `ItemSteelArmor(type 3)` | UNSURE | 325 derived | slot 3 | `ingotSteel` | weight 5 |
| Engineer's Overalls (`rc.armor.overalls`) | `ItemOveralls` (legs slot) | 11 | 75 derived | armour legs | blue wool (wool meta 3) | none |
| Trackman's Goggles (`rc.armor.goggles`) | `ItemGoggles` (helmet slot) | 10 | 220 derived | armour helmet | `ingotSteel` | none |
| Whistle Tuner (`rc.tool.whistle.tuner`) | `ItemWhistleTuner` | 25 | 250 | none | none | none |
| Magnifying Glass (`tool.magnifying.glass`) | `ItemMagnifyingGlass` | 23 | none (`e(0)`) | none | none | none |

Crowbar (`ItemCrowbar`) uses. Each use costs 1 durability unless stated:

| Action | Condition | Effect | Durability |
|---|---|---|---|
| Right-click | any | holds for 72000 ticks (`c_` use duration), like eating; `a` consumes nothing | 0 |
| Wrench a block | `canWrench` true | `wrenchUsed` | 1 |
| Whack a block | `canWhack` true | `onWhack` | 1 |
| Link a cart | player is sneaking (`ah()`) | `onLink` | 1 |
| Boost a cart | player not sneaking | `onBoost` | 3 |

Crowbar can go in a Toolbox (`canBeStoredInToolbox` true).

Goggles (`ItemGoggles`): worn in the helmet slot. The aura is stored in NBT `aura` as index 0 `NONE`, 1 `ANCHOR`, 2 `TUNING`. Use (right-click) cycles the aura and shows `gui.goggles.mode` in chat on the client. Tooltip shows the mode and `gui.goggles.tip`.

Magnifying Glass: right-click on a RustyRails tile shows its name and owner (`gui.mag.glass.placedby`), nothing consumed. Right-click on a cart (event handler) shows the cart's item name and owner, and cancels the interaction.

Whistle Tuner: no use logic in `ItemWhistleTuner`; pitch is changed in the locomotive GUI (`gui.locomotive.tooltip.whistle`), not read.

Overalls: `isPlayerWearing` checks the legs slot. Repair by blue wool.

Steel Helmet/Plate/Legs/Boots recipes are in `RustyRailsToolItems` after line 200, not read: UNSURE.

### 2.3 Parts (`items/RustyRailsPartItems.java` and `Item*.java`)

| Item (tag) | Meta | Name (lang) | Icon `b(meta)` or `c()` | Durability | Stack | Notes |
|---|---|---|---|---|---|---|
| `rc.part.rail` (`ItemRail`) | 0 | Standard Rail | 105 | none set | UNSURE | |
| | 1 | Advanced Rail | 121 | | | |
| | 2 | Wooden Rail | 151 | | | |
| | 3 | H.S. Rail | 137 | | | |
| | 4 | Reinforced Rail | 102 | | | |
| `rc.part.plate` (`ItemPlate`) | 0 | Iron Plate | 35 | none | UNSURE | |
| | 1 | Steel Plate | 51 | | | |
| | 2 | Tin Plate | 67 | | | |
| `rc.part.tie` (`ItemTie`) | 0 | Wooden Tie | 22 | none | UNSURE | |
| | 1 | Stone Tie | 54 | | | |
| `rc.part.railbed` (`ItemRailbed`) | 0 | Wooden Railbed | 6 | none | UNSURE | |
| | 1 | Stone Railbed | 38 | | | |
| `rc.part.ingot.steel` | - | Steel Ingot | 181 (`c`) | none | UNSURE | smelting XP 1.0, ore dict `ingotSteel`, loot `steel.ingot` 5-9, weight 10 |
| `rc.dust` (`ItemDust`) | enum | Sulfur, Saltpeter, Obsidian, Charcoal | UNSURE | none | UNSURE | ore dicts `dustSulfur`, `dustSaltpeter`, `dustObsidian`, `dustCharcoal`; enum order not read |
| `rc.nugget` (`ItemNugget`) | IRON | Iron Nugget | 164 (`b`) | none | UNSURE | ore dict `nuggetIron` |
| | STEEL | Steel Nugget | 148 (`b`) | | | ore dict `nuggetSteel` |
| `rc.part.gear` (`ItemGear`) | GOLD_PLATE | Gold-Plate Gear | 9 | none | UNSURE | |
| | IRON | Iron Gear | 165 | | | |
| | STEEL | Steel Gear | 149 | | | |
| `rc.part.rebar` | - | Rebar | 153 (`c`) | none | UNSURE | |
| `rc.part.turbine.blade` | - | Turbine Blade | 39 | none | UNSURE | |
| `rc.part.turbine.disk` | - | Turbine Disk | 40 | none | UNSURE | |
| `rc.part.turbine.rotor` | - | Turbine Rotor | 24 | 30000 | 1 | |
| `rc.part.signal.lamp` | - | Signal Lamp | 134 | none | UNSURE | |
| `rc.circuit` (`ItemCircuit`) | CONTROLLER | Controller Circuit | 150 | none | UNSURE | |
| | RECEIVER | Receiver Circuit | 166 | | | |
| | SIGNAL | Signal Circuit | 133 | | | |

Rails and parts are `ItemRustyRails` or subclasses with `e(0)` (no durability). Plates, rails and similar report `hasSubtypes`.

Item data names: RustyRails's own `rc.part.plate` lang key is `part.plate.*`. `ItemPlate` sets the unlocalized name `rc.parrt.plate` (typo in the Java). The registered name still resolves through `d(stack)`, so this only matters if a port copies the string.

Liquids, carts, bore heads, tunnel bore, signal tuner, signal block surveyor, locomotives, track relayer and anchor items: not read yet (section 2.5).

### 2.4 Recipes for parts (shape, count, source)

| Output | Count | Shape or input | Station | Source |
|---|---|---|---|---|
| Crowbar | 1 | `" RI"`, `"RIR"`, `"IR "`; I iron ingot (`up.o`), R dye red (`dyeRed`) | crafting | `RustyRailsToolItems#registerCrowbar` |
| Crowbar | 3 steel ingots (smelt) | input crowbar, cook 3840 | blast furnace | `RustyRailsToolItems#registerCrowbar` |
| Crowbar | 3 steel ingots (smelt) | input crowbar, cook `burnTime*3` (3600) | blast furnace | `ModuleFactory` line 84 (duplicate, UNSURE which wins) |
| Overalls | 1 | `"III"`, `"I I"`, `"I I"`; I blue wool (wool meta 3) | crafting | `RustyRailsToolItems#registerOveralls` |
| Steel Sword | 1 | `" I "`, `" I "`, `" S "`; I `ingotSteel`, S stick | crafting (ore dict, not mirrored) | `RustyRailsToolItems#registerSteelSword` |
| Steel Shovel | 1 | `" I "`, `" S "`, `" S "` | crafting table (`wn` vanilla list) | `RustyRailsToolItems#registerSteelShovel` |
| Steel Pickaxe | 1 | `"III"`, `" S "`, `" S "` | crafting table | `RustyRailsToolItems#registerSteelPickaxe` |
| Steel Axe | 1 | `"II "`, `"IS "`, `" S "` | crafting table (mirrored) | `RustyRailsToolItems#registerSteelAxe` |
| Steel Hoe | 1 | `"II "`, `" S "`, `" S "` | crafting table (mirrored) | `RustyRailsToolItems#registerSteelHoe` |
| Steel Helmet | 1 | `"III"`, `"I I"`; I `ingotSteel` | crafting (mirrored) | `RustyRailsToolItems#registerSteelHelmet` |
| Goggles | 1 | `"GCG"`, `"I I"`, `"LLL"`; C receiver circuit, I `ingotSteel`, L `up.aF`, G `amq.bt` (glass) | crafting (mirrored) | `ItemGoggles#registerItem` |
| Magnifying Glass | 1 | `" G"`, `"S "`; S stick (`up.D`), G glass (`amq.bt`) | crafting | `ItemMagnifyingGlass#register` |
| Whistle Tuner | 1 | `"N N"`, `"NNN"`, `" N "`; N `nuggetSteel` | crafting (mirrored) | `ItemWhistleTuner#registerItem` |
| Standard Rail | 8 | `"I I"` x3; I iron ingot | rolling machine | `ItemRail#defineRecipes` |
| Standard Rail | 6 | same; I `ingotBronze` | rolling machine (ore dict) | same |
| Standard Rail | 10 | same; I `ingotRefinedIron`, only if `ic2.refinedIron.useSteel` is false | rolling machine (ore dict) | same |
| Standard Rail | 16 | same; I `ingotSteel` | rolling machine (ore dict) | same |
| Advanced Rail | 8 | `"IRG"` x3; I standard rail, R redstone (`up.aC`), G gold ingot (`up.p`) | rolling machine | same |
| Wooden Rail | 8 | `"W I"` x3; I standard rail, W wooden tie | rolling machine | same |
| H.S. Rail | 6 | `"IBG"` x3; I `ingotSteel`, B `up.bw` (UNSURE), G gold ingot | rolling machine | same |
| Reinforced Rail | 6 | `"IDI"` x3; I `ingotSteel`, D `dustObsidian` | rolling machine (ore dict) | same |
| Iron Plate | 4 | `"II"`, `"II"`; I iron ingot | rolling machine | `ItemPlate#defineRecipes` |
| Steel Plate | 4 | `"II"`, `"II"`; I `ingotSteel` | rolling machine (ore dict) | same |
| Tin Plate | 4 | `"IT"`, `"TI"`; I iron ingot, T `ingotTin` | rolling machine (ore dict) | same |
| Wooden Tie | 1 | `" O "`, `"###"`; O any creosote container (bucket, bottle, can, wax, refactory, cell), # `slabWood` | crafting (ore dict) | `RustyRailsPartItems#getTieItem` |
| Stone Tie | 1 | `" O "`, `"###"`; O rebar, # `amq.an` meta 0 (UNSURE: stone slab) | crafting | same |
| Wooden Railbed | 1 | shapeless: 4 wooden ties | crafting (shapeless) | `RustyRailsPartItems#getRailbedItem` |
| Stone Railbed | 1 | shapeless: 4 stone ties | crafting (shapeless) | same |
| Steel Ingot | 1 | smelt from iron ingot (`up.o`), cook 1200 | blast furnace | `ModuleFactory` line 73 |
| Steel Ingot | 5 | smelt from `up.ad`, cook 6000 (1200 x 5) | blast furnace | `ModuleFactory` line 74 (`up.ad` UNSURE: iron helmet) |
| Steel Ingot | 8 | smelt from `up.ae`, cook 9600 | blast furnace | line 75 (UNSURE: iron chestplate) |
| Steel Ingot | 7 | smelt from `up.af`, cook 8400 | blast furnace | line 76 (UNSURE: iron leggings) |
| Steel Ingot | 4 | smelt from `up.ag`, cook 4800 | blast furnace | line 77 (UNSURE: iron boots) |
| Steel Ingot | 2 | smelt from `up.q`, cook 2400 | blast furnace | line 78 (UNSURE: iron sword) |
| Steel Ingot | 1 | smelt from `up.f`, cook 1200 | blast furnace | line 79 (UNSURE: iron shovel) |
| Steel Ingot | 3 | smelt from `up.g`, cook 3600 | blast furnace | line 80 (UNSURE: iron pickaxe) |
| Steel Ingot | 2 | smelt from `up.P`, cook 2400 | blast furnace | line 81 (UNSURE: iron hoe) |
| Steel Helmet/Chest/Legs/Boots | 4/6/5/3 ingots | smelt, cook `recycleTime` x 4/6/5/3 where `recycleTime = burnTime/2 = 600` | blast furnace | `ModuleFactory` lines 86-89 |
| Steel Sword | 1 ingot | cook 600 | blast furnace | line 90 |
| Steel Pickaxe | 2 ingots | cook 1200 | blast furnace | line 91-92 |
| Steel Hoe | 1 ingot | cook 600 | blast furnace | line 93 |
| Steel Block | 1 | shapeless: 9 steel ingots (reverse: 9 ingots from the block) | crafting | `ModuleFactory` line 254 |
| Steel Block | 1 | smelt from iron block `amq.al`, cook 11520 | blast furnace | `ModuleFactory` line 258 |
| Iron Nugget | 9 | shapeless: 1 iron ingot | crafting | `ItemNugget#getNuggetItem` |
| Iron Ingot | 1 | `"NNN"` x3; N `nuggetIron` | crafting | same |
| Steel Nugget | 9 | shapeless: 1 steel ingot | crafting | same |
| Steel Ingot | 1 | `"NNN"` x3; N `nuggetSteel` | crafting | same |
| Iron Gear | 1 | `" I "`, `"ISI"`, `" I "`; I iron ingot, S stone gear (BuildRust `stoneGearItem`, needs BuildRust) | crafting | `ItemGear` line 73 |
| Steel Gear | 1 | same; I `ingotSteel` | crafting (ore dict) | `ItemGear` line 77 |
| Gold-Plate Gear | 1 | `" G "`, `"GSG"`, `" G "`; G `up.bq`, S stone gear | crafting | `ItemGear` line 76 |
| Rebar | 4 | `"  I"`, `" I "`, `"I  "`; I iron ingot | rolling machine | `RustyRailsPartItems#getRebar` |
| Rebar | 4 / 6 / 8 | same; I `ingotBronze` / `ingotRefinedIron` / `ingotSteel` | rolling machine (ore dict) | same |
| Turbine Blade | 1 | `"I"`, `"I"`, `"I"`; I `ingotSteel` | crafting (ore dict) | `RustyRailsPartItems#getTurbineBlade` |
| Turbine Disk | 1 | `"BBB"`, `"BAB"`, `"BBB"`; A `blockSteel`, B turbine blade | crafting (ore dict) | `RustyRailsPartItems#getTurbineDisk` |
| Turbine Rotor | 1 | `"DDD"`; D turbine disk | crafting | `RustyRailsPartItems#getTurbineRotor` |
| Signal Lamp | 1 | `"PG "`, `"PYT"`, `"PRS"`; G lime dye, Y yellow dye, R red dye, S redstone (`up.aC`), T `up.aT` (UNSURE), P glass (`amq.bt`) | crafting (ore dict) | `RustyRailsPartItems#getSignalLamp` |
| Controller Circuit | 1 | `" #S"`, `"BGR"`, `"SRL"`; # `up.bb`, G gold ingot, S wool meta 14, R redstone, B `up.aM`, L `up.aW` meta 4 (UNSURE all) | crafting | `ItemCircuit#registerItem` |
| Receiver Circuit | 1 | same; S wool meta 13 | crafting | same |
| Signal Circuit | 1 | same; S wool meta 4 | crafting | same |

Config-driven: old recipes swap in vanilla items when `RustyRailsConfig.useOldRecipes()`. Gunpowder recipe with sulfur, saltpeter and charcoal dust is config `recipes.rustyrails.misc.gunpowder` (default true).

### 2.5 Items not read yet

- `items/ItemCircuit.java` lines 1-24 and 80-165 (names, metas).
- `items/ItemGear.java` lines 1-30 (the gear loop).
- `items/ItemDust.java`, `ItemNugget.java` enum order.
- `items/RustyRailsToolItems.java` lines 200-294: steel helmet recipe rest, chest/legs/boots, sword list, coal coke item (`registerCoalCoke`).
- `items/ItemSteel*.java` icons, `ItemSteelHoe`.
- `liquids/LiquidItems.java`, `LiquidManager.java`: creosote containers, buckets, bottles.
- `carts/*`: cart items, bore heads (`ItemBoreHead*`), `ItemTunnelBore`, `ItemLocomotive`, `ItemCart`, signal tuner and surveyor (`blocks/signals/ItemSignalTuner.java`, `ItemSignalBlockSurveyor.java`).

## 3. Recipes outside items

### 3.1 Coke oven (`RustyRailsCraftingManager.cokeOven.addRecipe`, `ModuleFactory`)

| Input | Output | Liquid out | Cook ticks | Source |
|---|---|---|---|---|
| Coal (`up.m` meta 0) | Coal Coke (`RustyRailsToolItems.getCoalCoke`) | Creosote Oil 500 mB | 3000 | `ModuleFactory` line 46 (enabled only if coke oven sub-block is on) |
| Rubber wood log (IC2, if installed) | Charcoal (`up.m` meta 1) x1 | Creosote Oil 250 mB | 3000 | line 51 |
| Log (ore-dict `log`, line 313) | Charcoal x1 | Creosote Oil 250 mB | 3000 | line 313 |

Coke oven multi-block: 3x3x3 hollow (lang `gui.tip.coke.oven`).
Coke oven brick recipe (crafting, 1 item): `"MBM"`, `"BMB"`, `"MBM"`; M sand (`amq.H`), B brick (`up.aH`). Output: Coke Oven Brick (`machine.alpha.coke.oven`).

### 3.2 Blast furnace (`RustyRailsCraftingManager.blastFurnace`)

Fuel: Charcoal (`up.m` meta 1). Blast furnace multi-block 3x4x3 hollow.
`burnTime` = 1200 by default; it becomes `RustyRailsConfig.getSteelCookTime()` when IC2 refined-iron options are set (UNSURE value). `recycleTime = burnTime / 2`.

Recipes are in recipes.md (authoritative) and 2.4. Blast furnace brick recipe (crafting): `"MBM"`, `"BPB"`, `"MBM"`; M `amq.bf` (UNSURE), B nether brick (`amq.bD`), P `up.bx` (UNSURE). Output: Blast Furnace Brick.

### 3.3 Rock crusher (`RustyRailsCraftingManager.rockCrusher`, `ModuleFactory` lines 102-241)

Multi-block 3x2x2. Recipe item: `"PDP"`, `"DSD"`, `"PDP"`; D `up.n` (UNSURE), P `amq.ac` (UNSURE), S `blockSteel`. Output: 4 Rock Crushers (`getItem(4)`).

Recipes are inputs with weighted outputs (weight is the chance per output). Each crusher output entry is `ItemStack -> chance`.

| Input (block/item, meta) | Outputs (chance) | Line |
|---|---|---|
| Obsidian `amq.as` meta 0 | Crushed Obsidian (1.0), Obsidian dust (0.25) | 107 |
| Crushed Obsidian (cube) | Obsidian dust (1.0), Obsidian dust (0.25) | 111 |
| Coke Oven (machine) | Coke Oven Brick x3 (1.0), brick x1 (0.5), sand x1 (0.25) x5 | 120 |
| Blast Furnace (machine) | UNSURE: outputs not read | 125 |
| World Anchor, Personal Anchor | UNSURE outputs | 136, 147 |
| `amq.z`, `amq.ar`, `amq.I`, `amq.w`, `amq.T` (any), `amq.ao`, `amq.aZ`, `amq.bp` (any), `amq.aK`, `amq.bA`, `amq.bF`, `amq.bz`, `amq.an` metas 0,1,3,4,5, `amq.aW` meta 0, `amq.bE`, `amq.bg`, `amq.bO`, item `up.aX`, item `up.bo`, charcoal (`up.m` meta 1) | UNSURE: outputs not read | 151-235 |

### 3.4 Rolling machine (`RollingMachineCraftingManager`)

Shaped 3x3 only: `addRecipe(output, Object[] components)`. Ore-dict shaped recipes are added by `getRecipeList().add(ShapedOreRecipe)`. Recipes are listed in 2.4 with `rolling machine`.

### 3.5 Other crafting (not read yet)

- `ModuleFactory` lines 36-50 (coke recipe context), 56-64 (other machine recipes: `MBM/BPB/MBM` variants), 96-120, 241-300, 362 (Forustry carpenter tie recipe, 40 cycles, 750 mB creosote, `"###"` slab wood: UNSURE).
- `ModuleCore.java`, `ModuleStructures.java`, `ModuleTrack*.java`, `ModuleLocomotives.java`, `ModuleAutomation.java`: not read.
- Walls (`EnumWall.registerRecipes`): 6 walls from 6 blocks, `"SSS"`, `"SSS"`; Nether Brick Wall 5 from `"S S"`, `"SSS"`. Source per wall is in section 1.2.
- Cube recipes: Infernal Brick `" B "`, `"BPB"`, `" B "` (B infernal brick item, P `up.bx`, UNSURE); Sandy Brick `" B "`, `" S "`, `" B "` (S cobblestone `amq.H`).
- Steel Block from iron block: see 2.4.
- Signal/track/detector/machine recipes (beta, gamma, tracks, signals): not read yet.

## 4. World generation

Ore: `EnumOre` meta 0 = Sulfur (`ore.sulfur`, texture index 1), meta 1 = Saltpeter (`ore.saltpeter`, texture 17). Both use `BlockOre` (`block.ore`). Stats (hardness, tool): UNSURE, `BlockOre.java` not read. Enabled only if module WORLD and the sub-block config is on. Generation is gated by config `worldgen.world.generate.sulfur` and `worldgen.world.generate.saltpeter` (both default true).

### 4.1 Sulfur (`blocks/ore/SulfurDecorator`, `WorldGenSulfur`)

- Hooks `OreGenEvent.Post`, once per chunk, via `TerrainGen.generateOre`.
- Biomes: biome objects `yy.e` and `yy.v` only (names UNSURE).
- 90 attempts per chunk. Each attempt at x = chunk x + rand(16), y = 6 + rand(10) (so y 6 to 15), z = chunk z + rand(16).
- `WorldGenSulfur` places a vein of up to 10 blocks (`AMOUNT = 10`) per successful attempt. It only places when `nearLava` finds lava or flowing lava on a side (sides 2-5) or within 4 blocks below (UNSURE on the exact branch in `WorldGenSulfur.a`, not fully read). Veins replace only replaceable blocks (`isGenMineableReplaceable`).

### 4.2 Saltpeter (`blocks/ore/SaltpeterDecorator`, `WorldGenSaltpeter`)

- Hooks `OreGenEvent.Post`, once per chunk, via `TerrainGen.generateOre`.
- 64 attempts per chunk. Each attempt at x, z random in the chunk; y = surface height (`world.i(x,z)`) minus 1, minus 1 more except when `rand(100) == 0`.
- Accept only if `50 <= y <= 100`.
- Biome test: not `yy.j`, and two biome fields `F >= 1.5` and `G <= 0.1` and not `d()` (UNSURE: these are temperature/rainfall/snow in the 1.4.7 biome class). Only for the saltpeter decorator.
- `WorldGenSaltpeter`: vein amount, size and replace rules not read (UNSURE). It uses `EnumOre.SALTPETER` meta 1.

### 4.3 Abyssal stone, quarried stone, firestone

Not in the decompiled RustyRails source (grep of `assets/decompiled/rustyrails` for abyssal, quarried and geode: no matches). Not in this port.

### 4.4 Loot (chest entries via `LootPlugin.addLoot*`)

| Entry key | Function | Count | Weight (config `loot.*`) | Source |
|---|---|---|---|---|
| `tie.wood` | mineshaft | 4-16 | 20 | `RustyRailsPartItems` line 199 |
| `steel.ingot` | tool | 5-9 | 10 | line 283 |
| `tool.crowbar` | tool | 1-1 | 10 | `RustyRailsToolItems` line 52 |
| `tool.steel.sword` | warrior | 1-1 | 5 | line 92 |
| `tool.steel.shovel` | tool | 1-1 | 5 | line 114 |
| `tool.steel.pickaxe` | tool | 1-1 | 5 | line 136 |
| `tool.steel.axe` | tool | 1-1 | 5 | line 158 |
| `armor.steel.helmet`/`plate`/`legs`/`boots` | warrior | 1-1 | 5 each | `RustyRailsToolItems` lines 201-267 |
| `fuel.coke` (Coal Coke) | (chance per config) | UNSURE | 20 | `RustyRailsToolItems#registerCoalCoke`, not read |
| `creosote.bottle` | mineshaft | 4-16 | 20 | `LiquidItems` line 91 |
| `cart.basic` | mineshaft | 1-1 | 10 | `ModuleCore` line 183 |
| `cart.chest` | mineshaft | 1-1 | 10 | line 184 |
| `track.basic` | mineshaft | 8-32 | 30 | line 185 |
| `cart.tnt`, `cart.work`, carts from `ModuleExtras` (`cart.getTag()`) | mineshaft | 1-3 / 1-1 | 5 (tnt), 8 (work) | `ModuleExtras` lines 37, 56 |
| `steel.block` | tool | 1-1 | 5 | `ModuleFactory` line 255 |

Loot weights are from `RustyRailsConfig` defaults (section 5). The "mineshaft" and "tool" functions are `LootPlugin` helpers (not read). Dungeon and blacksmith pools not read.

## 5. Config (`core/RustyRailsConfig.java`, 901 lines)

File: `rustyrails.cfg` in the mod config folder. Categories: `anchors`, `auras`, `loot`, `worldgen`, `recipes`, `carts`, `subblocks`, `tweaks.carts`, `tweaks.tracks`, `tweaks.blocks`, `block` (IDs).

| Key | Default | Notes |
|---|---|---|
| `block.detector` | 450 | block id |
| `block.machine.alpha` | 451 | |
| `block.machine.beta` | 452 | |
| `block.machine.gamma` | 453 | |
| `block.track` | 454 | |
| `block.elevator` | 455 | |
| `block.signal` | 456 | |
| `block.cube` | 457 | |
| `block.ore` | 458 | |
| `block.post` | 459 | |
| `block.post.metal` | 460 | |
| `block.wall` | 461 | |
| `block.worldlogic` | 462 | |
| Item ids | from 7500 upward (`nextItemId = 7500`) | assigned per item key; exact keys not read |
| `worldgen.world.generate.sulfur` | true | |
| `worldgen.world.generate.saltpeter` | true | |
| `recipes.minecraft.furnace.creosote` | false | adds creosote smelting recipes to the vanilla furnace |
| `recipes.rustyrails.track.useAltRecipes` | false | |
| `recipes.rustyrails.misc.gunpowder` | true | sulfur, saltpeter, charcoal dust gunpowder |
| `recipes.rustyrails.cart.bronze` | true | |
| `recipes.rustyrails.cart.steel` | true | |
| `recipes.rustyrails.cart.furnace` | false | |
| `recipes.ic2.macerator.obsidian` | false | |
| `recipes.ic2.macerator.charcoal` | true | |
| `recipes.ic2.macerator.ores` | true | |
| `recipes.ic2.macerator.bones` | true | |
| `recipes.ic2.macerator.blaze` | true | |
| `recipes.ic2.macerator.cobble` | true | |
| `recipes.ic2.macerator.dirt` | true | |
| `recipes.ic2.refinedIron.useSteel` | false | |
| `recipes.forestry.misc.fertilizer` | true | |
| `recipes.forestry.carpenter.ties` | true | |
| `loot.tie.wood` | 20 | |
| `loot.cart.basic` | 10 | |
| `loot.cart.chest` | 10 | |
| `loot.cart.tnt` | 5 | |
| `loot.cart.work` | 8 | |
| `loot.fuel.coke` | 20 | |
| `loot.creosote.bottle` | 20 | |
| `loot.track.basic` | 30 | |
| `loot.steel.ingot` | 10 | |
| `loot.steel.block` | 5 | |
| `loot.tool.crowbar` | 10 | |
| `loot.tool.steel.sword`/`shovel`/`pickaxe`/`axe` | 5 each | |
| `loot.armor.steel.helmet`/`plate`/`legs`/`boots` | 5 each | |
| `carts.*` | enabled per cart | `cart.tnt`, `cart.pumpkin`, `cart.gift`, `cart.tank`, `cart.bore`, `cart.energy.batbox/mfe/mfsu`, `cart.anchor`, `cart.anchor.personal`, `cart.work`, `cart.track.relayer`, `cart.undercutter`, `cart.loco.steam` (defaults UNSURE) |
| `maxHighSpeed` | 1.1 | field default in `RustyRailsConfig` |
| `minecartTankCapacity` | 16 | field default |
| `minecartTankFillRate` | 25 | field default |

Not read yet in config: the anchor refuel values (`anchors`), aura categories, `subblocks` defaults, `tweaks.*` values, and the `loadRecipeProperty` lines 288-302 (IC2/Forustry entries past line 288). `RustyRailsConfig.java` lines 52-80 and 124-260 not read.

## 2.6 Resolved (session 2)

| Item | Stack | Durability | Icon | Notes |
|---|---|---|---|---|
| Signal Tuner (`rc.tool.signal.tuner`) | 1 (`d(1)`) | 0 (`e(0)`) | 118 | right-click pairs a receiver with a controller via NBT `controllerDim/X/Y/Z`; success message `gui.tuner.success`; clears data on success or when the controller is gone |
| Signal Block Surveyor (`rc.tool.surveyor`) | 1 | 0 | 86 | right-click a signal block to start a survey (NBT `signalDim/X/Y/Z`); no rail found gives an error; right-click the same block to abandon |
| Steel Bore Head (`boreHeadSteel`) | 1 (`ck = 1`) | 3000 | 184 | harvest 2, dig 1.2 |
| Diamond Bore Head (`boreHeadDiamond`) | 1 | 6000 | 168 | harvest 3, dig 1.4 |
| Iron Bore Head (`boreHeadIron`) | 1 | 1500 | 152 | harvest 2, dig 1.0 (read from the `return` values, UNSURE which is which) |
| Creosote Oil liquid (`rc.liquid.creosote.liquid`) | not an item stack | - | 0 | 1000 mB per container (`getCreosoteOilLiquid`) |
| Creosote bucket (`rc.liquid.creosote.bucket`) | 1 | - | 1 | `registerBucket`, 1000 mB, `up.aw` (empty bucket) |
| Creosote bottle (`rc.liquid.creosote.bottle`) | default | - | 2 | `registerBottle`, 1000 mB; mineshaft loot 4-16 |
| Creosote can (`rc.liquid.creosote.can`) | default | - | 3 | `registerCan`, 1000 mB; Forustry-registered if installed |
| Creosote wax (`rc.liquid.creosote.wax`) | default | - | 4 | `registerWax`, 1000 mB |
| Creosote refactory (`rc.liquid.creosote.refactory`) | default | - | 5 | `registerRefactory`, 1000 mB |
| Creosote cell (`rc.liquid.creosote.cell`) | default | - | 6 | `registerCell`, 1000 mB; IC2 cell if installed |

Default stack and durability for items not listed (`c`/`d`/`e` semantics in section 2): see `recipes.md`. Stack size of most parts is the default (UNSURE: 64 or 1).

Config defaults resolved from `core/RustyRailsConfig.java` (in addition to section 5): `anchors.delete.anchors` false; `anchors.craftable` true; `anchors.personal.craftable` true; `anchors.print.locations` true; `anchors.fuel.itemID` 368 (ender pearl); `anchors.interact.with.pipes` true; `tweaks.blocks.cartdispenser.delay` 0; `tweaks.blocks.irontank.maxsize` 9 (min 3, max 9); `tweaks.blocks.irontank.allow.stacking` true; `tweaks.blocks.signals.printDebug` false; `tweaks.tracks.launch.force.max` 30 (min 5, max 50); `tweaks.carts.general.maxStackSize` 3 (min 1, max 64); `tweaks.carts.general.breakOnDrop` false; `tweaks.carts.general.collideWithItems` false; `tweaks.carts.general.solid.carts` true; `tweaks.carts.general.register.collision.handler` true; `tweaks.carts.basic.adjustDrag` true; `tweaks.carts.bore.destroyBlocks` false; `tweaks.carts.bore.mineAllBlocks` true; `tweaks.carts.tank.useCustomValues` false (capacity 16, fill rate 25 when false); `carts.*` default true (`loadCartProperty`); `recipes.rustyrails.rockCrusher.ores` true; `ic2.refinedIron.steelCookTime` 320; `ic2.refinedIron.disable` and `useSteel` per section 5.

Not resolved: `anchors.refuel` and `anchors.personal.refuel` defaults (argument order unclear, UNSURE), `tweaks.tracks.speed.max.speed` default (UNSURE), `tweaks.blocks.signals.update.interval` default (UNSURE), `subblocks` defaults (`loadBlockFeature` default not read).


## Not read yet

- Part 1: `blocks/aesthetics/cube/CrushedObsidian.java`, `blocks/aesthetics/post/BlockPost.java`, `BlockPostMetal.java`, `wall/BlockRustyRailsWall.java` (hardness, tool, drop, light); `blocks/machine/TileMachineBase.java` and `BlockMachine.java` (stats); `blocks/detector/BlockDetector.java` (metas, stats); `blocks/signals/EnumSignal.java` lines 1-42 and 56-190 (`getTexture` mapping); `blocks/tracks/BlockTrack.java`, `EnumTrack.java` lines 1-38 and 57-59, `EnumTrackMeta.java`; `blocks/ore/BlockOre.java`.
- Part 2: see 2.5.
- Part 3: see 3.5 and the blast furnace and rock crusher output lists.
- Part 4: `WorldGenSaltpeter.java` size, vein amount, `WorldGenSulfur.a` branch; biome field meanings; firestone and abyssal stone not searched.
- Part 5: see section 5.
