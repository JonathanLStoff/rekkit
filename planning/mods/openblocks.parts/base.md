# OpenBlocks: group `base` (part base)

The ground every group stands on: eleven crafting material items (one id each, decision 1) with their recipes, the creative tab, the config table of the whole mod, the game rule, the radio villager, the mob blacklist, and the tags the recipes use. Source: OpenBlocks 1.7.10-1.6 (Agrarian Skies 2). Java paths are under `assets/decompiled/OpenBlocks-1.7.10-1.6/openblocks/`. Vanilla field names (`field_151116_aA`) are looked up in `planning/mods/openblocks.names.md`.

Work that belongs to another group is listed under "For the other groups" at the end and is not in base's tickets.

## Corrections to the map outline

- `MetasGeneric` has 12 constants (ordinals 0-11). `cursor` (8) is disabled (`isEnabled()` false) and `miracleMagnet` (4) needs OpenPeripheralCore and turtles: both left out (decision 1). Ten ported metas on `generic` plus `pointer` on `generic_unstackable`: eleven ids. The map's "13 meta recipes" is wrong.
- `Config.register` lines 376-381 (`initRecipes`) disappear: each material is its own item, so its recipe is a data file, not a call. The other recipe lines of `Config.register` belong to their groups (list at the end).
- `openmods.block.OpenBlock` is not ported as a shared base (decision 2): every group writes its own blocks.

## The eleven materials (one id each)

Each is a plain item (max stack 64, except `pointer`: 1) in the creative tab. Recipe ingredients use the tags of `## Tags` and vanilla ids from the names file. A shaped recipe with an item stack matches metadata 0 only, so the white wool of `pointer` is `minecraft:white_wool`.

| Id | Original | Sprite (meta name) | Recipe (shaped, result) |
|---|---|---|---|
| `gliderwing` | `MetasGeneric.gliderWing` | gliderwing | two mirrored shapes, result 1: `" sl"/"sll"/"lll"` and `"ls "/"lls"/"lll"`; s = `c:rods/wooden`, l = `minecraft:leather` (field `field_151116_aA`) |
| `beam` | beam | beam | two mirrored shapes, result 2: `"iii"/"b y"/"iii"` and `"iii"/"y b"/"iii"`; i = `c:ingots/iron`, b = `c:dyes/black`, y = `c:dyes/yellow` |
| `crane_engine` | craneEngine | crane_engine | `"iii"/"isi"/"iri"`, result 1; i `c:ingots/iron`, s `c:rods/wooden`, r `c:dusts/redstone` |
| `crane_magnet` | craneMagnet | crane_magnet | two mirrored shapes, result 1: `"biy"/"iri"` and `"yib"/"iri"`; i `c:ingots/iron`, r `c:dusts/redstone`, b `c:dyes/black`, y `c:dyes/yellow` |
| `line` | line | line | `"sss"/"bbb"/"sss"`, result 2; s = `minecraft:string` (field `field_151007_F`), b = `c:slime_balls` |
| `map_controller` | mapController | map_controller | `" r "/"rgr"/" r "`, result 1; r `c:dusts/redstone`, g `c:ingots/gold` |
| `map_memory` | mapMemory | map_memory | `"rg"/"rg"/"rg"`, result 1; g `c:nuggets/gold`, r `c:dusts/redstone` |
| `assistant_base` | assistantBase | assistant_base | `"iei"/"iri"`, result 1; i `c:ingots/iron`, e `minecraft:ender_pearl` (field `field_151079_bi`), r `c:dusts/redstone` |
| `unprepared_stencil` | unpreparedStencil | unprepared_stencil | `" p "/"pip"/" p "`, result 1; p `minecraft:paper` (field `field_151121_aF`), i `c:ingots/iron` |
| `sketching_pencil` | sketchingPencil | sketching_pencil | `"c  "/" s "/"  s"`, result 1; c = coal of any metadata (coal or charcoal, field `field_151044_h`: the tag `minecraft:coals`), s `c:rods/wooden` |
| `pointer` | `MetaPointer` in `generic_unstackable` | pointer | `"w  "/"ww "/"w  "`, result 1, max stack 1; w = `minecraft:white_wool` (metadata 0 only) |

Not ported: `miracle_magnet` and `cursor` (decision 1).

### pointer (behaviour)

`MetaPointer#onItemRightClick` (`common/item/MetaPointer.java:17-62`), server side only, when the player sneaks:
- Ray-casts from the eye (player y + 1.62) 10 blocks along the look direction.
- If the hit block's tile entity is `IPointable`: stores its position and the dimension in the stack's tag `lastPoint` (`x`, `y`, `z`, `d`) and calls `onPointingStart(stack, player)`.
- Else, if `lastPoint` is stored: if the dimension matches and the chunk at that position is loaded, calls `onPointingEnd(stack, player, hitX, hitY, hitZ)` on the stored tile when it is `IPointable`.
- The stored point is never cleared (decision 7), as in the original. The port keeps that, and the chunk-loaded check.
- `IPointable` implementers are the cannon (group `world`); others not checked.
- Client: sprite `pointer`.

## Creative tab (`tabOpenBlocks`)

`OpenBlocks.tabOpenBlocks` (`OpenBlocks.java:245-266`), label `tabOpenBlocks`.
- Icon: the item `openblocks:flag` (decision: the port's icon is the flag; the original's vanilla fallback is not used).
- Client list: the super list, then the enchanted books of `explosive`, `lastStand`, `flimFlam` when those enchantments exist (group `enchant`).
- Order: declaration order of `OpenBlocks.Blocks` then `OpenBlocks.Items` (`OpenBlocks.java:454-612`); the materials stand where `generic` is registered, after the hang glider, in the order of the table above; the pointer (`genericUnstackable`) after the golden eye. Whether the original's `ModStartupHelper` keeps declaration order is not checked; the port uses declaration order.
- Entries are the blocks and items of every group; `base-content` writes the order.
- Filled tanks are listed when `displayAllFluids` is true (xp group).

## Config table (the whole mod)

`Config.java` (lines 46-245 and 246-375 hold the fields and their `@ConfigProperty` annotations). Each row: key (category/name), Java field, default, and the group that reads it. "left out" is the turtle integration.

| Category/name | Java field | Default | Group |
|---|---|---|---|
| dropblock/searchDistance | elevatorTravelDistance | 20 | transport |
| dropblock/ignoreAllBlocks | elevatorIgnoreBlocks | false | transport (limit: the world's height, decision 4) |
| dropblock/ignoreHalfBlocks | elevatorIgnoreHalfBlocks | false | transport |
| dropblock/maxPassThrough | elevatorMaxBlockPassCount | 4 | transport |
| dropblock/centerOnBlock | elevatorCenter | false | transport |
| dropblock/specialBlockRules | elevatorRules | [] | transport |
| dropblock/elevatorXpDrainRatio | elevatorXpDrainRatio | 0.0 | transport (xp drain: xp) |
| dropblock/irregularBlocksArePassable | irregularBlocksArePassable | true | transport |
| tanks/bucketsPerTank | bucketsPerTank | 16 | xp |
| tanks/tankTicks | shouldTanksUpdate | true | xp |
| tanks/displayAllFluids | displayAllFilledTanks | true | xp |
| tanks/fluidDifferenceUpdateThreshold | tankFluidUpdateThreshold | 0 | xp |
| tanks/emitLight | tanksEmitLight | true | xp |
| trophy/trophyDropChance | trophyDropChance | 0.001 (legacy) | decor |
| trophy/trophyDropChanceFormula | trophyDropChanceFormula | `let([bias=rand()/4, selection=rand()], (looting + bias) * chance - selection)` | decor (default written as Rust, decision 3) |
| sprinkler/fertilizeChance | sprinklerFertilizeChance | 500 | machines |
| sprinkler/bonemealFertilizeChance | sprinklerBonemealFertizizeChance | 200 | machines |
| sprinkler/effectiveRange | sprinklerEffectiveRange | 4 | machines |
| sprinkler/internalTankCapacity | sprinklerInternalTank | 50 mB | machines (not online-modifiable) |
| sprinkler/bonemealConsumeRate | sprinklerBonemealConsumeRate | 600 | machines |
| sprinkler/waterConsumeRate | sprinklerWaterConsumeRate | 20 | machines |
| glasses/opacity | sonicGlassesOpacity | 0.95 | gadgets (sonic glasses) |
| glasses/useTexture | sonicGlassesUseTexture | true | gadgets |
| imaginary/fadingSpeed | imaginaryFadingSpeed | 0.0075 | imaginary |
| imaginary/numberOfUses | imaginaryItemUseCount | 10.0 | imaginary |
| crane/doCraneCollisionCheck | doCraneCollisionCheck | false | crane |
| crane/boringMode | craneShiftControl | true | crane |
| crane/turtleMagnetRange | turtleMagnetRange | 32.0 | left out (turtles) |
| crane/turtleMagnetDeactivateRange | turtleMagnetRangeDeactivate | 3.0 | left out (turtles) |
| crane/addTurtles | enableCraneTurtles | true | left out (turtles) |
| crane/showTurtles | showCraneTurtles | true | left out (turtles) |
| hacks/enableExperimentalFeatures | experimentalFeatures | false | none found in the Java read (not checked) |
| tomfoolery/weAreSeriousPeople | soSerious | true | gadgets (brick key and `BrickManager`); it does not gate the serious glasses |
| tomfoolery/doItWhileTyping | fartTypying | false | gadgets (brick key) |
| tomfoolery/flimFlamBlacklist | flimFlamList | [] | enchant |
| tomfoolery/reverseBlacklist | flimFlamWhitelist | false | enchant |
| tomfoolery/safeOnly | safeFlimFlams | false | enchant |
| tomfoolery/sillyLoreDisplay | loreDisplay | 1 | gadgets (lore generator) |
| debug/goldenEyeDebug | eyeDebug | false | eye |
| debug/gravesDebug | debugGraves | false | death |
| graves/destructiveGraves | destructiveGraves | false | death |
| graves/spawnRange | graveSpawnRange | 10 | death |
| graves/storeContents | backupGraves | true | death |
| graves/spawnSkeletons | spawnSkeletons | true | death |
| graves/skeletonSpawnRate | skeletonSpawnRate | 0.002 | death |
| graves/requiresGraveInInv | requiresGraveInInv | false | death |
| graves/specialActionFrequency | graveSpecialAction | 0.03 | death |
| graves/canSpawnBase | graveBase | true | death |
| graves/minimalPosY | minGraveY | -58 (original 6) | death |
| graves/maximalPosY | maxGraveY | 313 (original 249) | death |
| features/explosiveEnchantmentId | explosiveEnchantmentId | 211 | enchant (numeric enchant id: the port has none) |
| features/lastStandEnchantmentId | lastStandEnchantmentId | 212 | enchant (as above) |
| features/flimFlamEnchantmentId | flimFlamEnchantmentId | 213 | enchant (as above) |
| features/explosiveEnchantGrief | explosiveEnchantGrief | true | enchant |
| features/lastStandFormula | lastStandEnchantmentFormula | `max(1, 50*(1-(hp-dmg))/ench)` | enchant (default written as Rust, decision 3) |
| features/infoBook | spamInfoBook | true | gadgets (info book on join, see For the other groups) |
| features/xpToLiquidRatio | xpToLiquidRatio | 20 | xp |
| cursor/cursorMaxDistance | cursorDistanceLimit | 64 (cut at 128, decision 4) | gadgets (cursor, disabled item) |
| additional/disableMobNames | disableMobNames | [] | base (mob blacklist) |
| additional/dumpDeadPlayersInventories | dumpStiffsStuff | true | death |
| cartographer/blockBlacklist | mapBlacklist | ["Natura:Cloud"] | maps |
| cartographer/reportInvalidRequest | alwaysReportInvalidMapRequests | false | maps |
| radio/radioVillagerId | radioVillagerId | 6156 | base (radio villager) |
| radio/radioVillagerSellsRecords | radioVillagerRecords | true | base (radio villager) |
| fan/fanForce | fanForce | 0.05 | transport |
| fan/fanRange | fanRange | 10.0 | transport |
| fan/isRedstoneActivated | redstoneActivatedFan | true | transport |
| sponge/spongeStickUseCount | spongeMaxDamage | 256 | simple (sponge on a stick) |
| sponge/spongeRange | spongeRange | 3 | simple (sponge block) |
| sponge/spongeStickRange (own key, decision 5) | spongeStickRange | 3 | simple (sponge on a stick). The original shares the key `spongeRange` with the block: a bug, fixed |
| projector/lightUpWhenWorking | litWhenDisplayingMap | true | maps |
| projector/renderHolographicCone | renderHoloCone | true | maps |
| projector/brightness | coneBrightness | -1 | maps (0-255 or -1) |
| projector/lightLevel | projectorLightLevelValue | 10 | maps (clamped to 0..15) |
| projector/renderHolographicGrid | renderHoloGrid | false | maps |
| loot/donationStation | donationStationLoot | false | decor |
| loot/sonicGlasses | sonicGlassesLoot | false | gadgets |
| loot/technicolorGlasses | technicolorGlassesLoot | true | imaginary |
| loot/stencil | stencilLoot | false | paint |
| loot/paintBrush | paintBrushLoot | false | paint |
| guide/redstoneSensitivity | guideRedstone | 1 | guide |
| guide/renderDistanceSq | guideRenderRangeSq | 65536.0 | guide |
| guide/useAdvancedRenderer | useAdvancedRenderer | true | guide |
| scaffolding/despawnRate | scaffoldingDespawnRate | 4 | simple |
| egg/pickBlocks | eggCanPickBlocks | true | egg |
| magnet/pickEntities | canMagnetPickEntities | true | crane |
| magnet/pickBlocks | canMagnetPickBlocks | true | crane |
| ladder/infiniteMode | infiniteLadder | false | simple |
| devnull/sneakClickToGui | devNullSneakGui | true | gadgets |
| hangglider/enableThermal | hanggliderEnableThermal | true | glider |

90 rows in the table; the 4 turtle rows are left out, so the port has 86 keys (the sponge stick range is one of them, its own key). Loot flags insert `WeightedRandomChestContent` entries into `ChestGenHooks` when set; each group does its own insert (`Config.java` lines 563-567 donation station, 665-668 sonic glasses, 683-687 technicolor glasses, 734-752 paint brushes and stencils).

## Game rules

`GameRuleManager` (`common/GameRuleManager.java:7-23`), registered in `OpenBlocks.preInit` (line 384).
- On every world load (`Load` event), if the rule `openblocks:spawn_graves` is not set, it is set to `"true"`. The constant `GameRule.SPAWN_GRAVES` holds the name.
- Owner of the use: `death` (the grave reads it). Base owns the rule itself.

## Radio villager

`RadioVillagerTradeManager` (`common/RadioVillagerTradeManager.java:15-42`), an `IVillageTradeHandler` attached in `OpenBlocks.preInit` (lines 363-366) when `radioVillagerId > 0` (default 6156; -1 disables).

Trades added to every villager of that profession on generation:
1. If `radioVillagerRecords` (default true): for every music disc (ore dictionary `record`, the tag `minecraft:music_discs`), with chance `nextFloat() < 0.01`: buy 7 to 14 emeralds (`nextInt(8) + 7`), sell the disc.
2. With chance `nextFloat() > 0.5`: buy 1 emerald (`nextInt(1) + 1` is always 1), sell one `note_block` (field `field_150323_B`).
3. With chance `nextFloat() > 0.25` or when the list is empty: buy 3 to 6 emeralds (`nextInt(4) + 3`), sell one `jukebox` (field `field_150421_aI`).

The emerald is `minecraft:emerald` (field `field_151166_bC`). Horizon has no villager profession id to register: the profession question is an open question (follow-up), and base's ticket makes the trades on the engine's villager hook once it exists.

## Mob blacklist

`EntityEventHandler` (`common/EntityEventHandler.java:19-90`), the blacklist part only; the info book is in "For the other groups".
- `disableMobNames` (config, `additional`): names resolved to entity types (by registered name and by class name). Unresolvable names log a warning.
- On entity join, a blacklisted entity is removed (`setDead`) and the join is cancelled.
- The list is rebuilt when `additional/disableMobNames` is reconfigured.
- Keeps the constant names `OpenBlocks` as the persistent tag root (used by the info book in gadgets).

## Tags and vanilla names

No ore dictionary names are registered (decision 3 of the groups file: recipes use tags). `OpenBlocks.registerOreDictionary` (`OpenBlocks.java:449-452`) is replaced by tags:
- `craftingTableWood` -> `minecraft:crafting_table` (vanilla id, field `field_150462_ai`).
- `chestWood` -> `c:chests/wooden` (field `field_150486_ae`).

Tags used by base's recipes: `c:ingots/iron`, `c:ingots/gold`, `c:nuggets/gold`, `c:dusts/redstone`, `c:rods/wooden`, `c:dyes/black`, `c:dyes/yellow`, `c:slime_balls`, `minecraft:coals`, `minecraft:music_discs`. Vanilla ids: `minecraft:leather`, `minecraft:string`, `minecraft:ender_pearl`, `minecraft:paper`, `minecraft:white_wool`, `minecraft:emerald`, `minecraft:note_block`, `minecraft:jukebox`.

Tag files written by `base-content` (`data/minecraft/tags`): the climbable block tag for the ladders (the names of the ladder items are in the simple group's `## For base`), and any tool or sword tag a part names.

## For base

What base's shared files must carry (read by `base-content` and `base-textures`):

- Display names (en_us) for the eleven material items: gliderwing "Glider Wing", beam "Beam", crane_engine "Crane Engine", crane_magnet "Crane Magnet", line "Line", map_controller "Map Controller", map_memory "Map Memory", assistant_base "Assistant Base", unprepared_stencil "Unprepared Stencil", sketching_pencil "Sketching Pencil", pointer "Pointer". The original's display names are the language keys `item.openblocks:<name>` in its lang file (not checked): the port's english names are these.
- Creative tab: label `tabOpenBlocks`, icon `openblocks:flag`, entries in the order of the Registration order above.
- Textures: one sprite per material named after the meta (gliderwing, beam, crane_engine, crane_magnet, line, map_controller, map_memory, assistant_base, unprepared_stencil, sketching_pencil, pointer). The original's texture files are in the jar (`assets/openblocks/textures/items/`, names not checked): the asset map names them when `base-textures` reads the jar.
- Sounds: none in base.
- Tag files: the `minecraft:coals`, `c:` tags above are shared and created once here.

## For the other groups

Work moved out of base (decision 2 and the owners). Each row is taken out of base's tickets; the named group does it.

- Map updates every 11 server ticks (`ServerTickHandler`, `common/ServerTickHandler.java:12-33`): group `maps`.
- Flim flam karma per player tick (`ServerTickHandler`): group `enchant`.
- Glider update on each render tick (`ClientTickHandler`, `client/ClientTickHandler.java:11-37`): group `glider`.
- Glasses sound update on client tick (`ClientTickHandler`): group `gadgets` (it asks for the sonic glasses).
- Brick key (`KeyInputHandler`, key 48, only when soSerious is false) and `BrickManager`, the `openblocks.oops` achievement: group `gadgets`.
- Variometer keys (`KeyInputHandler`: switch 47, volume up and down): group `glider`.
- Info book on first join (`EntityEventHandler`, persistent tag `OpenBlocks/givenManual`): group `gadgets`.
- GUI ids (`OpenBlocksGuiHandler`): each group opens its own screen (luggage, devNull in `gadgets`). Not a shared dispatch (decision 2).
- Enchanted books in the creative list: group `enchant`.
- Shared block base `openmods.block.OpenBlock`: not ported (decision 2).
- `OpenBlocksApi` and `ApiSetup`: not ported (decision 2).

## Shared registration in `OpenBlocks.preInit`, by group

- Fluid `xpJuice` (line 312): `xp`.
- Network messages (lines 316-323): `MapDataRequestEvent`, `MapDataResponseEvent`, `MapUpdatesEvent` (`maps`); `ElevatorActionEvent` (`transport`); `PlayerActionEvent` (`gadgets`); `EntityMiniMe.OwnerChangeEvent` (`egg`).
- RPC interfaces (lines 324-331): `IRotatable`, `IColorChanger`, `IStencilCrafter` (`paint`); `ILevelChanger` (not checked); `ITriggerable` (`redstone`); `IGuideAnimationTrigger` (`guide`).
- Entities (lines 341-350): the spec's entity table gives their owners.
- Event handlers: `PlayerDeathHandler`, `PlayerInventoryStore` (`death`); `ElevatorBlockRules`, `ElevatorActionHandler` (`transport`); `LuggageDropHandler` (`luggage`); `BucketFillHandler` for `TileEntityTank` (`xp`); `MapDataManager` (`maps`); `TrophyHandler` (`decor`); the three enchant handlers (`enchant`); `DevNull` and the cursor's `GuiOpenHandler` (`gadgets`, cursor disabled); `MagnetWhitelists` (`crane`).
- Integration modules `ModuleAdapters`, `ModuleTurtles`, and the MineFactoryReloaded IMC: left out.
- `donateUrl` IMC (lines 421-431): `decor`.
- Post init flim flam registrations (lines 399-418): `enchant`.
- Commands (lines 440-442): `CommandFlimFlam`, `CommandLuck` (`enchant`), `CommandInventory` (`death`).

## Recipes of other groups (in `Config.register`, not base)

`ladder` (simple), `guide`/`builder_guide` (guide), `elevator`/`elevator_rotating`/`fan` (transport), `target`, `bigbutton`, `village_highlighter`, `bear_trap` (redstone), `flag`, `tank`, `xpdrain`, `xpshower` (decor / xp), `sprinkler`, `vacuumhopper`, `xpbottler`, `autoanvil`, `autoenchantmenttable` (machines), `cannon`, `blockbreaker`, `blockplacer`, `itemdropper` (world), `sponge`, `ropeladder`, `path`, `scaffolding`, `spongeonastick` (simple), `donation_station`, `sky` (decor), `paintmixer`, `canvas`, `drawingtable`, `squeegee`, `paint_brush`, `stencil` (paint), `projector`, `empty_map`, `cartographer`, `height_map` (maps), `goldenegg` (egg), `imaginary`, `pencil_glasses`, `crayon_glasses`, `epic_eraser` (imaginary), `hangglider` (glider), `luggage` (luggage), `sonicglasses`, `slimalyzer`, `tasty_clay`, `cursor`, `info_book`, `devnull`, `pedometer`, `wrench` (gadgets), `sleeping_bag` (sleep), `crane_control`, `crane_backpack` (crane), `golden_eye` (eye), the flim flam books (enchant). `Config.java:698-709` `craneBackpack` uses base's materials `crane_engine`, `crane_magnet`, `beam`, `line`.

## Hazards

- Cursor reach (`cursorDistanceLimit`, default 64): cut at 128 (decision 4). The original's warning "may cause crashes" is answered by the cut.
- Elevator ignore-all (`elevatorIgnoreBlocks`): the elevator looks at most the world's height (decision 4).
- Projector light level: clamp 0..15 (the original says "at maximum 15").
- The two formula strings (`trophyDropChanceFormula`, `lastStandEnchantmentFormula`): the default is written as Rust (decision 3). Reading another formula is a follow-up, not the first version.
- Sponge: the stick's range has its own key `spongeStickRange` (decision 5).
- Pointer: the stored point is never cleared, as in the original (decision 7); the port keeps the chunk-loaded check.

## Uses from rekkit_core

- Item stacks, config reading and tags. The `OnLineModifiable` config reader is not checked in rekkit_core (open question for the config ticket).

## Conductor's additions

- `trophy` (decor) belongs in the registration order after `donation_station`, with display names for the 25 trophies.
- `base-content` takes its names, tab entries, tags and textures from the `## For base` section of EVERY part outline, not only from this file.
- Settings are read through `register_configs`, `config_loading` and `config_reloading`; the keys marked on-line modifiable follow a reload, the others are read once.
- Chest loot is each group's own (`loot_table_load`), under base's settings.
- The `openblocks.api` interfaces are not ported; `IPointable` is a trait inside the mod, implemented by the cannon.
