# OpenBlocks (1.7.10, Agrarian Skies 2)

Map mode outline. Parts (`openblocks.parts/`) and tickets (`openblocks.tickets/`) come after; groups and order are in `openblocks.groups.md`. Per-item attributes are not in this file: they come with the part passes. "not checked" marks what the Java outline did not show.

## Overview & Version Target

| Field | Value |
|---|---|
| Mod | OpenBlocks, `modid` "OpenBlocks", version "1.6" |
| Minecraft | 1.7.10 (Forge), pack Agrarian Skies 2 |
| Dependency | OpenMods `[0.10,0.11)` (library not ported: `rekkit_core`, `rekkit_hooks`, `mod_api` replace it) |
| Archive | `assets/agrarian/mods/OpenBlocks-1.7.10-1.6.jar` (client build, 269 art files in the pack) |
| Decompiled | `assets/decompiled/OpenBlocks-1.7.10-1.6` (379 Java files; not committed) |
| Other versions | None in our packs (`make fleet-context MOD=openblocks` lists one archive) |
| Authors | Mikee, NeverCast, boq, Lyqyd (`mcmod.info` in the jar) |
| Licence | not checked: the jar has no licence file and `mcmod.info` has no licence field |
| Home page | http://openmods.info/ (`mcmod.info`) |

Left out (see `openblocks.groups.md`): ComputerCraft turtles and adapters (`ModuleTurtles`, `ModuleAdapters`), the changelog pages (`ChangelogBuilder`), the NEI plug-in. The donation station keeps its screen but opens no address.

## Systems

One line each: what it does, and the class.

- **Registration and startup**: `OpenBlocks` (`preInit` registers fluid, blocks, items, network events, RPC interfaces, entities, mod integrations, handlers); `ModStartupHelper` from OpenMods builds the registry from `OpenBlocks.Blocks` and `OpenBlocks.Items`.
- **Config and recipes**: `Config#register` (config fields and all crafting recipes, loot entries, the enchant-book recipes); `Config` is `base`.
- **API**: `ApiSetup`, `OpenBlocksApi`, `OpenBlocksClassTransformer` (ASM transformer and provider injection).
- **Creative tab and ore dictionary**: `OpenBlocks.tabOpenBlocks`; `OpenBlocks#registerOreDictionary` (`craftingTableWood`, `chestWood`).
- **Achievements and stats**: `OpenBlocks` (`brickAchievement`, `stackAchievement`, `brickStat`).
- **XP juice fluid**: `OpenBlocks.Fluids.xpJuice`, with `LiquidXpUtils` (`xp` group); the tank whitelist is in `BucketFillHandler` (`TileEntityTank`).
- **Elevators**: `ElevatorBlockRules` (what an elevator block allows), `ElevatorActionHandler`, `ElevatorActionEvent` (network event).
- **Map data**: `MapDataManager` (map controller, memory, updates) with `MapDataRequestEvent`, `MapDataResponseEvent`, `MapUpdatesEvent`.
- **Magnets and crane**: `MagnetWhitelists` (which blocks and entities a magnet lifts), `EntityMagnet`, `EntityMagnet.PlayerBound`, `EntityMountedBlock`.
- **Death and inventory**: `PlayerDeathHandler`, `PlayerInventoryStore`, `CommandInventory` (`/ob_inventory`).
- **Luggage**: `LuggageDropHandler` (drop on death or break; not checked).
- **Enchantments**: `OpenBlocks.Enchantments` (`explosive`, `lastStand`, `flimFlam`), `ExplosiveEnchantmentsHandler`, `LastStandEnchantmentsHandler`, `FlimFlamEnchantmentsHandler`, `EnchantmentExplosive`, `EnchantmentLastStand`, `EnchantmentFlimFlam`.
- **Flim Flam pranks**: `FlimFlamRegistry` with 17 pranks registered in `OpenBlocks#postInit` (`openblocks.enchantments.flimflams.*`); `CommandFlimFlam` (`/flimflam`), `CommandLuck` (`/luck`) in `openblocks.rubbish`.
- **Dropped brick prank**: `BrickManager` (`openblocks.rubbish`), enabled unless `Config.soSerious` (not checked what it drops).
- **Radio villager**: `RadioVillagerTradeManager` (villager id from `Config.radioVillagerId`).
- **Donation**: `DonationUrlManager` (IMC `donateUrl`), `BlockDonationStation`, `TileEntityDonationStation`.
- **Game rules**: `GameRuleManager`.
- **Trophies**: `TrophyHandler` (registered in `Config#register` when the trophy block exists).
- **Network and RPC**: `NetworkEventManager` events (`PlayerActionEvent`, `ElevatorActionEvent`, `EntityMiniMe.OwnerChangeEvent`, the map events); `RpcCallDispatcher` interfaces `IRotatable`, `IStencilCrafter`, `IColorChanger`, `ILevelChanger`, `ITriggerable`, `IGuideAnimationTrigger` (`openblocks.rpc`).
- **Glasses and sound**: `SoundEventsManager` (sound events, the glasses overlay), `ItemImaginationGlasses`, `ItemSonicGlasses`.
- **Imaginary and colour**: `BlockImaginary`, `ItemImaginary` (meta 0 pencil, meta 1 crayon per `ColorMeta`), `ColorUtils`, `CrayonMixingRecipe`, `CrayonGlassesRecipe`.
- **Paint**: `BlockCanvas`, `BlockCanvasGlass`, `BlockPaintCan`, `BlockPaintMixer`, `BlockDrawingTable`, `ItemPaintBrush`, `ItemStencil`, `ItemSqueegee`.
- **Generic metas**: `MetasGeneric` (12 metas on `ItemOBGeneric`), `MetasGenericUnstackable` (`pointer`, on `ItemOBGenericUnstackable`), `MetasBucket` (`xpbucket`).
- **Guide**: `BlockGuide`, `BlockBuilderGuide`, `TileEntityGuide`, `TileEntityBuilderGuide`, `ItemGuide`, `MarkerRenderer`.
- **Projector**: `BlockProjector`, `TileEntityProjector`, `ContainerProjector`, `GuiProjector`.
- **Crane and backpack**: `ItemCraneControl`, `ItemCraneBackpack`, `ModelCraneBackpack`.
- **Hang glider**: `ItemHangGlider`, `EntityHangGlider`, `EntityHangGliderRenderer`.
- **Cartographer**: `ItemCartographer`, `EntityCartographer`, `EntityCartographerRenderer`, `ItemEmptyMap`, `ItemHeightMap`, `MapCloneRecipe`, `MapResizeRecipe`.
- **Golden eye**: `ItemGoldenEye`, `EntityGoldenEye`, `GoldenEyeRechargeRecipe`.
- **Mini Me**: `EntityMiniMe`, `BlockGoldenEgg`, `TileEntityGoldenEgg`.
- **Client**: `ClientProxy` (preInit, renderers, particle sprays), `ModGuiFactory`, `ConfigScreen`, `SoundEventsManager`, block and entity renderers under `openblocks.client.renderer`.
- **Integration (left out)**: `openblocks.integration` (ComputerCraft), `miracle_magnet` meta (needs OpenPeripheral and turtles).

## Complete registry

Rekkit id is `openblocks:<id>`; the original is the registered name in `OpenBlocks.java` (`@RegisterBlock`/`@RegisterItem`) and the group is from `openblocks.groups.md`. The id is the original name in lower snake case. All ids are in `openblocks.features.json`.

### Blocks (40)

| Id | Original | Class | Tile entity | Group |
|---|---|---|---|---|
| ladder | ladder | BlockLadder | none | simple |
| guide | guide | BlockGuide | TileEntityGuide | guide |
| builder_guide | builder_guide | BlockBuilderGuide | TileEntityBuilderGuide | guide |
| elevator | elevator | BlockElevator | none | transport |
| elevator_rotating | elevator_rotating | BlockElevatorRotating | TileEntityElevatorRotating | transport |
| heal | heal | BlockHeal | TileEntityHealBlock | simple |
| target | target | BlockTarget | TileEntityTarget | redstone |
| grave | grave | BlockGrave | TileEntityGrave | death |
| flag | flag | BlockFlag | TileEntityFlag | decor |
| tank | tank | BlockTank | TileEntityTank | xp |
| trophy | trophy | BlockTrophy | TileEntityTrophy | decor |
| bear_trap | beartrap | BlockBearTrap | TileEntityBearTrap | redstone |
| sprinkler | sprinkler | BlockSprinkler | TileEntitySprinkler | machines |
| cannon | cannon | BlockCannon | TileEntityCannon | world |
| vacuumhopper | vacuumhopper | BlockVacuumHopper | TileEntityVacuumHopper | machines |
| sponge | sponge | BlockSponge | none | simple |
| bigbutton | bigbutton | BlockBigButton | TileEntityBigButton | redstone |
| imaginary | imaginary | BlockImaginary | TileEntityImaginary | imaginary |
| fan | fan | BlockFan | TileEntityFan | transport |
| xpbottler | xpbottler | BlockXPBottler | TileEntityXPBottler | machines |
| village_highlighter | village_highlighter | BlockVillageHighlighter | TileEntityVillageHighlighter | redstone |
| path | path | BlockPath | none | simple |
| autoanvil | autoanvil | BlockAutoAnvil | TileEntityAutoAnvil | machines |
| autoenchantmenttable | autoenchantmenttable | BlockAutoEnchantmentTable | TileEntityAutoEnchantmentTable | machines |
| xpdrain | xpdrain | BlockXPDrain | TileEntityXPDrain | xp |
| blockbreaker | blockbreaker | BlockBlockBreaker | TileEntityBlockBreaker | world |
| block_placer | blockPlacer | BlockBlockPlacer | TileEntityBlockPlacer | world |
| item_dropper | itemDropper | BlockItemDropper | TileEntityItemDropper | world |
| ropeladder | ropeladder | BlockRopeLadder | none | simple |
| donation_station | donationStation | BlockDonationStation | TileEntityDonationStation | decor |
| paintmixer | paintmixer | BlockPaintMixer | TileEntityPaintMixer | paint |
| canvas | canvas | BlockCanvas | TileEntityCanvas | paint |
| paintcan | paintcan | BlockPaintCan | TileEntityPaintCan | paint |
| canvasglass | canvasglass | BlockCanvasGlass | TileEntityCanvas | paint |
| projector | projector | BlockProjector | TileEntityProjector | maps |
| drawingtable | drawingtable | BlockDrawingTable | TileEntityDrawingTable | paint |
| sky | sky | BlockSky | TileEntitySky | decor |
| xpshower | xpshower | BlockXPShower | TileEntityXPShower | xp |
| goldenegg | goldenegg | BlockGoldenEgg | TileEntityGoldenEgg | egg |
| scaffolding | scaffolding | BlockScaffolding | none | simple |

Notes: `sky` has two metas (inverted 0, normal 1) on one block. `canvas` and `canvasglass` share `TileEntityCanvas`. `elevator_rotating` shares `ItemElevator`; `guide` and `builder_guide` share `ItemGuide`.

Item blocks (`itemBlock`): `ItemGuide`, `ItemElevator`, `ItemFlagBlock`, `ItemTankBlock`, `ItemTrophyBlock`, `ItemImaginary`, `ItemPaintCan`, `ItemSkyBlock`.

### Items (29 registered, 13 meta types)

| Id | Original | Class | Group |
|---|---|---|---|
| hangglider | hangglider | ItemHangGlider | glider |
| generic | generic | ItemOBGeneric (12 metas, below) | base |
| luggage | luggage | ItemLuggage | luggage |
| sonicglasses | sonicglasses | ItemSonicGlasses | gadgets |
| pencil_glasses | pencilGlasses | ItemImaginationGlasses (PENCIL) | imaginary |
| crayon_glasses | crayonGlasses | ItemImaginationGlasses.ItemCrayonGlasses | imaginary |
| technicolor_glasses | technicolorGlasses | ItemImaginationGlasses (TECHNICOLOR) | imaginary |
| serious_glasses | seriousGlasses | ItemImaginationGlasses (BASTARD) | imaginary |
| crane_control | craneControl | ItemCraneControl | crane |
| crane_backpack | craneBackpack | ItemCraneBackpack | crane |
| slimalyzer | slimalyzer | ItemSlimalyzer | gadgets |
| filledbucket | filledbucket | ItemFilledBucket | xp |
| sleeping_bag | sleepingBag | ItemSleepingBag | sleep |
| paint_brush | paintBrush | ItemPaintBrush | paint |
| stencil | stencil | ItemStencil | paint |
| squeegee | squeegee | ItemSqueegee | paint |
| height_map | heightMap | ItemHeightMap | maps |
| empty_map | emptyMap | ItemEmptyMap | maps |
| cartographer | cartographer | ItemCartographer | maps |
| tasty_clay | tastyClay | ItemTastyClay | gadgets |
| golden_eye | goldenEye | ItemGoldenEye | eye |
| generic_unstackable | genericUnstackable | ItemOBGenericUnstackable (pointer) | base |
| cursor | cursor | ItemCursor | gadgets |
| info_book | infoBook | ItemInfoBook | gadgets |
| devnull | devnull | ItemDevNull | gadgets |
| spongeonastick | spongeonastick | ItemSpongeOnAStick | simple |
| pedometer | pedometer | ItemPedometer | gadgets |
| epic_eraser | epicEraser | ItemEpicEraser | imaginary |
| wrench | wrench | ItemWrench | gadgets |

Meta items on `generic` (`MetasGeneric`, each an enum constant with its own recipe): `gliderwing`, `beam`, `crane_engine`, `crane_magnet`, `miracle_magnet` (enabled only with OpenPeripheral and turtles: left out), `line`, `map_controller`, `map_memory`, `cursor` (disabled: `isEnabled` returns false), `assistant_base`, `unprepared_stencil`, `sketching_pencil`. Meta on `generic_unstackable`: `pointer`. Also `MetasBucket.xpbucket` (filled bucket for xp juice). Paint brushes and crayons carry colour in their NBT or meta (per `ColorMeta`; the full colour list is not checked).

### Entities (10, `EntityRegistry.registerModEntity` in `OpenBlocks#preInit`)

| Id | Original name | Class | Numeric id | Group |
|---|---|---|---|---|
| luggage | Luggage | EntityLuggage | 702 | luggage |
| xp_orb_no_fly | XPOrbNoFly | EntityXPOrbNoFly | 709 | xp (by name, not checked) |
| hang_glider | Hang Glider | EntityHangGlider | 701 | glider |
| magnet | Magnet | EntityMagnet | 703 | crane |
| mounted_block | MountedBlock | EntityMountedBlock | 704 | crane (by name, not checked) |
| player_magnet | Player-Magnet | EntityMagnet.PlayerBound | 708 | crane |
| cartographer | Cartographer | EntityCartographer | 705 | maps |
| entity_item_projectile | EntityItemProjectile | EntityItemProjectile | 706 | world |
| golden_eye | GoldenEye | EntityGoldenEye | 707 | eye |
| mini_me | MiniMe | EntityMiniMe | 710 | egg |

All ten use tracking range 64 and update frequency 1, except cartographer and golden eye (8).

### Fluid and enchantments

- `xp_juice` (`Fluid` "xpjuice", `OpenBlocks.Fluids.xpJuice`): luminosity 10, density 800, viscosity 1500.
- Enchantments: `explosive`, `lastStand`, `flimFlam` (ids from config; `flimFlam` also has four enchant-book recipes).

## Recipes

Registered in `Config#register` (`openblocks/Config.java`, lines 376-860) unless noted. "shaped" is `ShapedOreRecipe`, "shapeless" is `ShapelessOreRecipe`.

| Output | Kind | Inputs (summary) |
|---|---|---|
| ladder | shapeless | two vanilla items (field_150468_ap, field_150415_aT) |
| guide | shaped | glass, glowstone block (field_150478_aa), redstone dust |
| builder_guide | shaped | as guide, plus the ender-item (field_151079_bi) |
| elevator | shaped | wool x8 (field_150325_L), ender item |
| elevator_rotating | shaped | wool, ender item, iron |
| elevator_rotating | shapeless | elevator + 2 iron ingots |
| target | shaped | wool, stick |
| flag (x3) | shaped | field_150404_cg (name not checked), stick |
| tank (x2) | shaped | glass panes, obsidian (field_150343_Z) |
| bear_trap | shaped | iron block (field_150411_aY), iron ingot |
| sprinkler | shaped | iron ingot, field_150429_aA (name not checked), iron block |
| cannon | shaped | field_150367_z (name not checked), iron block, iron ingot, redstone block |
| vacuumhopper | shapeless | hopper (field_150438_bZ), obsidian (field_150343_Z), field_151061_bv |
| sponge | shapeless | wool, slimeball |
| bigbutton | shaped | button block (field_150430_aB, name not checked) |
| imaginary (pencil) | shapeless | field_151044_h, stick, field_151061_bv, slimeball |
| imaginary (crayon, per colour) | shapeless | colour oreName, field_151121_aF, field_151061_bv, slimeball |
| crayon mixing | custom `CrayonMixingRecipe` | registered as `openblocks:crayon_mix` |
| fan | shaped | iron block (field_150411_aY), iron ingot, field_150333_U (name not checked) |
| xpbottler | shaped | iron, field_151069_bo |
| village_highlighter | shaped | planks, emerald, cobblestone |
| path (x2) | shapeless | stone, cobblestone |
| autoanvil | shaped | iron, field_150467_bQ, redstone |
| autoenchantmenttable | shaped | iron, field_150381_bn, redstone |
| xpdrain | shaped | iron, field_150411_aY |
| blockbreaker | shaped | iron, cobblestone, redstone, field_151046_w |
| block_placer | shaped | iron, cobblestone, redstone, field_150331_J |
| item_dropper | shaped | iron, cobblestone, redstone, field_150438_bZ |
| ropeladder (x8) | shaped | stick, field_151007_F |
| donation_station | shaped | field_151147_al, chest; also added to dungeon and mineshaft loot when enabled |
| paintmixer | shaped | obsidian (field_150343_Z), iron |
| canvas (x9) | shaped | field_151121_aF, field_150422_aJ |
| projector (x2) | shaped | field_150333_U, redstone, glowstone dust, iron, lapis (two orderings) |
| goldenegg | shaped | gold ingots, field_151110_aK |
| sky (x6 normal, plus two converting shapeless) | shaped and shapeless | glass, field_151061_bv, field_150377_bs; `inverted` <-> `normal` with field_150429_aA |
| drawingtable | shaped | planks, crafting table, `unprepared_stencil`, `sketching_pencil` |
| xpshower | shaped | iron, obsidian (field_150343_Z) |
| scaffolding (x8) | shaped | stick; registers a fuel handler (100 ticks) |
| hangglider | shaped | `gliderwing`, stick |
| luggage | shaped | stick, diamond, chest |
| sonicglasses | shaped | iron, stick, field_151028_Y, field_150343_Z; also dungeon loot when enabled |
| pencil_glasses | shapeless | the pencil, field_151121_aF |
| crayon_glasses | custom `CrayonGlassesRecipe` | registered as `openblocks:crayon_glasses` |
| technicolor_glasses | loot only | dungeon and mineshaft chests |
| crane_control | shaped | iron, gold nugget, glowstone dust, redstone |
| crane_backpack | shapeless | `craneEngine`, `craneMagnet`, beam x2, line x3, field_151116_aA |
| slimalyzer | shaped | iron, glass pane, slimeball, redstone |
| sleeping_bag | shaped | field_150404_cg (name not checked), wool |
| paint_brush | shaped | wool, stick; plus shapeless per colour (template brush + colour oreName); loot when enabled |
| stencil | loot only | every `Stencil` value in dungeon and mineshaft chests |
| squeegee | shaped | OpenBlocks' own sponge (or slimeball), stick |
| empty_map | shaped + custom | map memory x2, map controller; `MapCloneRecipe` and `MapResizeRecipe` (`openblocks:map_clone`, `openblocks:map_resize`) |
| cartographer | shapeless | `assistantBase`, field_151061_bv |
| golden_eye | custom + shaped | `GoldenEyeRechargeRecipe` (`openblocks:golden_eye_recharge`); nugget gold x8 with field_151061_bv |
| tasty_clay | shapeless | field_151119_aD, field_151117_aB, cocoa (brown dye) |
| cursor | shaped | white wool |
| info_book | shapeless | field_151119_aD, field_151122_aG |
| devnull | shapeless | cobblestone, field_151034_e |
| spongeonastick | shaped | sponge block, stick |
| pedometer | shaped | planks, redstone, field_151113_aN |
| epic_eraser | custom + shapeless | `EpicEraserRecipe` (`openblocks:epic_eraser`); lapis, slimeball, wool |
| wrench | shaped | iron x6 in a wrench shape, `i i` / `iii` / ` i ` (changed: vanilla iron bars take the original's two rows of three) |
| flim flam books (x4) | shapeless | enchanted book with 1, 2, 4, 8 emeralds (`flimFlam` levels 1-4) |

Generic metas (`MetasGeneric`, `MetasGenericUnstackable`): recipes in each enum constant's `createMetaItem`, registered by `Config#register` via `initRecipes`. Recipe count: 63 rows above (crayon and paint brush colour loops count as one row each); the meta recipes are 13.

Recipe sorter: `openblocks:crayon_mix`, `openblocks:crayon_glasses`, `openblocks:map_clone`, `openblocks:map_resize`, `openblocks:golden_eye_recharge`, `openblocks:epic_eraser`.

Loot: `ChestGenHooks` entries for donation station, sonic glasses, technicolor glasses, paint brushes, stencils (dungeon, mineshaft, village, bonus chests), each behind a config flag.

## Hazards

- Cannon fires `entity_item_projectile` and entities: damage and block break along the path (not checked).
- Block breaker, block placer and item dropper act on the block in front, every tick while powered: they break and place blocks (not checked whether capped per tick).
- Vacuum hopper takes in items and XP orbs from its area (`TileEntityVacuumHopper`; the range is not checked).
- Magnets and crane lift entities and blocks (`MagnetWhitelists`): carrying a block over a chunk border (not checked).
- Bear trap: what it does to the entity on it is not checked.
- Elevators move the player between floors (`ElevatorBlockRules` decides which blocks count: not checked in detail).
- Flim Flam pranks and `/flimflam`, `/luck` change other players' inventories and mobs (op commands). Some prank effects can recurse (not checked).
- Brick prank (`BrickManager`) drops bricks on the player (not checked the rate).
- Mini Me (`EntityMiniMe`) follows its owner; its spawn and follow caps are not checked.
- Sleeping bag changes how a player sleeps (see Open questions).

Bug policy (`planning/classic-bug-policy.md`): every uncapped mechanic above (cannon, breakers, vacuum hopper, magnets, flim flam recursion) needs an internal tick, entity or recursion cap, and any crash or item duplication in the original is fixed in the port.

## Hooks needed

Not checked: Horizon API levels per feature (`make hook-find` per group, as `openblocks.groups.md` asks). Feature list:

| Feature | Used by |
|---|---|
| Block entities with inventory and tick | machines, world, paint, maps, guide, death, egg |
| Fluid (xp juice) and fluid containers | xp (`filledbucket`, `tank`, `xpbottler`) |
| Entities with mounts and players as owners | glider, luggage, crane, egg, eye |
| Custom GUIs (containers and screens) | projector, guide, paint, machines, crane, luggage |
| Client rendering: block renderers and entity renderers | every block entity with a model; `guide`, `canvas` and `imaginary` draw what no block model can (`BlockEntityDrawContext` to check) |
| Packets and RPC calls | elevator, map data, paint, guide (`openblocks.rpc`) |
| Commands | `/flimflam`, `/luck`, `/ob_inventory` |
| Events: player death, entity death, block break, sound | death, luggage, enchant, sound events |
| Recipes: shaped, shapeless, custom, fuel handler | base, all groups |
| Loot tables and chest additions | donation station, sonic glasses, paint brush, stencil |
| Enchantments (three) | enchant |
| Config fields | base |
| Villager registration and trades | radio villager (config `radioVillagerId`) |
| Achievements and stats | base (`brickAchievement`, `stackAchievement`, `brickStat`) |
| Sleep override | sleep (likely an engine question, see Open questions) |
| Dimension and world-gen | none found in `OpenBlocks#preInit` (not checked in other classes) |

## Uses from rekkit_core

Not checked against the crate yet. Likely used: item stacks, the xp fluid tank (`tank`, `xpdrain`, `xpshower`), side config for the xp bottler and the vacuum hopper. No `rekkit_core` concept is proposed: the queue was not read in map mode.

## Open questions

1. Licence: no licence file in the jar, none in `mcmod.info`. Needed before release.
2. The flim flam count: `openblocks.groups.md` says 18 pranks; `OpenBlocks#postInit` registers 17. The features file uses 17.
3. Group by name only (not checked in the Java): `EntityXPOrbNoFly` (xp), `EntityMountedBlock` (crane), `LuggageDropHandler` (luggage), `BrickManager`, `RadioVillagerTradeManager`, `GameRuleManager`, `ServerTickHandler`, `EntityEventHandler` (unassigned in groups).
4. `miracle_magnet` (on `generic`) is enabled only with OpenPeripheral and turtles: confirm it is left out with `integration`.
5. The cursor item (`ItemCursor`) is registered only when `MetasGeneric.cursor` is on; its config switch is not checked.
6. Sleep override (`sleepingBag`): what engine hook it needs (groups.md already says so).
7. Recipe ids (`field_150468_ap` etc.) are obfuscated vanilla names: the names behind them are not checked; the port uses `minecraft:<id>` or a `c:` tag.
8. Achievement and stat names are in `OpenBlocks` but their language entries were not read.

<!-- parts:begin (make spec-merge writes this; edit the part files) -->
## Part details

### base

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

### crane

# OpenBlocks: group `crane` (part crane)

The crane backpack (worn in the chest slot), the crane control (the hand item that lengthens, shortens, picks up and drops), the magnet entity bound to the player, the block it carries (`EntityMountedBlock`), the whitelists that say what it lifts, the crane's drawing, and what happens to a carried thing when its magnet ends. Source: OpenBlocks 1.7.10-1.6 (Agrarian Skies 2 pack). Java paths are under `assets/decompiled/OpenBlocks-1.7.10-1.6/openblocks/`:

- `common/item/ItemCraneBackpack.java` (22-81), `common/item/ItemCraneControl.java` (25-121), `common/CraneRegistry.java` (9-86), `common/MagnetWhitelists.java` (35-161)
- `common/entity/EntityMagnet.java` (29-338: base 29-245, `EntityPlayerTarget` 247-282, `IEntityBlockFactory` and `IOwner` 284-294, `PlayerBound` 296-337), `common/entity/EntitySmoothMove.java` (9-99), `common/entity/EntityMountedBlock.java` (8-28), `api/IMagnetAware.java` (3-5)
- `client/model/ModelCraneBackpack.java` (22-196), `client/renderer/entity/EntityMagnetRenderer.java` (11-48), `client/ClientProxy.java` (200-204)
- Registry: `OpenBlocks.java` 570-573 (items `craneControl`, `craneBackpack`), 344 and 345 and 346 (entities `Magnet` 703, `MountedBlock` 704, `Player-Magnet` 708), 351 (`MagnetWhitelists.instance.initTesters()`). Recipes: `Config.java` 690-709. Settings: `Config.java` 147-151 (crane), 349-353 (magnet).
- Library (OpenModsLib-1.7.10-0.10.1, under D:/Programming/rekkit): `openmods/entity/EntityBlock.java` (26-275, the carried block's base class), `openmods/entity/renderer/EntityBlockRenderer.java` (12-30), `openmods/utils/BlockManipulator.java` (14-101), `openmods/utils/ObjectTester.java` (8-91).

Not in this part: `common/item/MetaPointer.java` belongs to the `pointer` item (base's `generic_unstackable`, see `openblocks.md`); it is named here and written up with base. `common/item/MetaMiracleMagnet.java` is the `miracle_magnet` meta, left out (needs OpenPeripheral and turtles, decision 1). `EntityMagnet` used by `integration/MagnetControlAdapter.java` (ComputerCraft turtles) is left out: the base class registered as `Magnet` (703) exists only for turtles, so the port registers no entity 703.

Side notation: **owner** = the player wearing the backpack, on that player's own client; **server**; **other** = every other client. Crane code that runs on one side only is marked. The magnet's `func_70071_h_` (tick) branches on `isRemote`: server code sets the target and removes the magnet when it has no owner; both sides run the smoother.

Vanilla names: `planning/mods/openblocks.names.md`. Names not there are written as their code, marked "not in names.md".

## Overview of the crane's numbers (quick reference)

- Length of the line: 0.25 at rest, 10.0 at most; one step 0.1 a server tick while the control is held. (Java overshoots to 10.05, see decisions.)
- Magnet hangs 2.0 blocks in front of the player, at the head top minus the length.
- Carried: one entity or one block at a time (one rider per magnet, the Java's `field_70153_n`).
- Control use duration 72000 ticks (held until released); swing debounce 5 ticks.
- Magnet follow: server damp 0.5, cutoff 5.0, snap distance 128.0, minimal 0.01; client damp 0.25, cutoff 1.0, snap distance 8.0.
- Entity tracking: range 64, update every 1 tick, velocity sent (both magnet entities, numbers from `OpenBlocks.java` 344-346).

## craneBackpack (item)

- Class `ItemCraneBackpack` (extends `ItemArmor`, the vanilla armour base). Registry name `crane_backpack` (`OpenBlocks.java` 572, unlocalized `crane_backpack`, texture sprite `crane_backpack`). Creative tab `tabOpenBlocks`.
- Armour: `super(ArmorMaterial.IRON, 2, 1)`: iron material, armour type 1 = chest slot (only this slot accepts it: `isValidArmor` returns `armorType == 1`). The protection value and durability come from the iron material (vanilla, not in the jar: not checked here). Nothing in the Java slows the player: the item has no speed or jump effect, and the Java does not touch movement except the optional collision check below.
- Stack size: not set in the Java. Vanilla `ItemArmor` is stack 1 (not checked: vanilla class).
- Worn model: `getArmorModel` returns `ModelCraneBackpack.instance` for the chest slot (client only). Texture `openblocks:textures/models/crane.png` for the armour layer (`getArmorTexture`, any slot).
- Each tick it is worn (`onArmorTick`, both sides, the player's armour tick):
  1. `CraneRegistry.getData(player, true)` creates the player's crane data on both sides if missing (length 0.25, previous yaw and position taken from the player).
  2. Server only: `CraneRegistry.ensureMagnetExists(player)` (see the player magnet): the magnet is made when there is none, or replaced when the old one is dead or no longer valid.
  3. Collision check, only when `Config.doCraneCollisionCheck` (default false): see "Collision check".
- Worn test used by everyone: `isWearingCrane(player)` is true when armour slot 2 (vanilla `getCurrentArmor(2)`, the chest, `func_82169_q(2)`) holds an `ItemCraneBackpack`.
- Recipe (`Config.java` 698-709): shapeless, one backpack from `crane_engine` (`MetasGeneric.craneEngine`, base's material), `crane_magnet` (`MetasGeneric.craneMagnet`), `beam`, `beam`, `line`, `line`, `line` (`MetasGeneric.beam` and `MetasGeneric.line`), and `minecraft:leather` (`Items.field_151116_aA`, the vanilla leather, one id). Eight ingredients, no shaped form. The Java's shapeless recipe matches the stack's metadata 0 for each material (the port's materials are one id each).
- Not saved by the item: the backpack is an ordinary armour stack (its stack saves with the player's inventory, vanilla). The crane's runtime state (length, direction, magnet) is not in the item (see sync and save).

## craneControl (item)

- Class `ItemCraneControl` (extends `Item`). Registry name `crane_control` (`OpenBlocks.java` 570, unlocalized `crane_control`, texture sprite `manipulator_idle`). Creative tab `tabOpenBlocks`. Max stack 1 (`setMaxStackSize(1)`, `func_77625_d(1)`).
- Recipe (`Config.java` 690-696): shaped, rows `ili` / `grg` / `iri`: i = `c:ingots/iron`, g = `c:nuggets/gold`, l = `c:dusts/glowstone`, r = `c:dusts/redstone`. Result 1.
- Harvest: `canHarvestBlock` returns false (`func_150897_b`): a block that needs a tool, such as stone, breaks as slowly as by hand and drops nothing.
- Icon sprites (client only, `func_94581_a`): `openblocks:manipulator_down`, `openblocks:manipulator_up` (the extending state while held), `openblocks:manipulator_locked` (carrying), `openblocks:manipulator_detected` (something under the magnet). The base icon is `manipulator_idle`.
- Icon choice (`getIcon`, client, only when the holder wears the backpack and has crane data): while the control is the held item: `manipulator_down` when extending, `manipulator_up` when retracting; otherwise `manipulator_locked` when the magnet carries something, else `manipulator_detected` when the magnet is above a target (see `isAboveTarget`), else the base icon.

### Controls (the click table)

All clicks come from the holder's hand; the magnet is the holder's own (`CraneRegistry.getMagnetForPlayer`, which exists only while the backpack is worn).

| Click | Side | What it does |
|---|---|---|
| Right click, press (`func_77659_a`, `onItemRightClick`) | both (each side has its own crane data) | If crane data exists: `isExtending` = (`Config.craneShiftControl` ? the player is sneaking at this moment : not the previous value). Then the use starts (`setItemInUse`, duration 72000): the click is held. |
| Right click, held (`onUsingTick`) | server, each tick while held, and only for a server player (`EntityPlayerMP`) wearing the backpack | Length step: see "Crane length". |
| Left click, any (`onEntitySwing`, debounced) | both (the server gets the swing packet) | Calls `toggleMagnet()` on the magnet: picks up (nothing carried) or drops (something carried). |
| Left click on an entity (`onLeftClickEntity`) | server | Returns true: the attack does not happen; the control never hits an entity. |

- `onEntitySwing` debounce: `debouncerTime` keeps the tick of the last accepted swing per player (weak map); a swing within 5 ticks of it (`currentTime - lastClick <= 5`) is ignored. Accepted swings are more than 5 ticks apart.
- Control scheme, `Config.craneShiftControl` (key `boringMode`, default true, on-line modifiable): **true**: the direction is taken from the sneak state at the moment of the right click: sneaking extends the line (the magnet goes down), not sneaking retracts it (the magnet comes up); holding the click keeps going in that direction. **false**: every right click flips the direction (`!isExtending`), starting from retracting (`isExtending` false at the start).
- `Config.doCraneCollisionCheck` (key `doCraneCollisionCheck`, default false, not on-line modifiable): see "Collision check".

### Pick up and drop (`EntityMagnet.toggleMagnet`, `func_77659_a` is not used for it)

- If something is carried: `IMagnetAware.canRelease()` is asked of the carried thing when it implements the interface (only `EntityMountedBlock` does); a false answer keeps it. Otherwise the thing is released: it leaves the magnet at its own position (the Y is kept, so it does not move down). Returns true. Runs on both sides: the client releases on its prediction, the server is the authority. A block released this way is put down by its own tick (see the mounted block).
- If nothing is carried, server only: an entity is picked first when `Config.canMagnetPickEntities` (default true) and one is found; if none, a block when `Config.canMagnetPickBlocks` (default true) and one is found. Picked things are mounted on the magnet (`target.func_70078_a(this)`). On the client nothing is picked (the server does the pick and the entity link comes through the engine).
- Entity pick (`findEntityToPick`): the first entity of `detectEntityTargets()` (the list's order, not checked: the Java takes the first one the world returns).
- Detection box (`detectEntityTargets`): the magnet's bounding box grown 0.25 blocks in x and in z, its bottom lowered by 1 block (so it reaches one block below the magnet's feet, 0.25 on each side). The world's entity query excludes the magnet itself.
- Entity filter (`func_82704_a`, the magnet's selector): any `EntityLivingBase` (mobs and players, see lifted entities) or an entity the whitelist accepts. `PlayerBound` also refuses its own owner (`entity != owner`).
- Block pick (`createBlockEntity`, server): cell x = floor(magnet x), y = floor(magnet y - 0.5), z = floor(magnet z). The cell must be loaded and not air; then `MagnetWhitelists.testBlock` must accept the block (see whitelists). Then `EntityBlock.create(player, world, x, y, z, EntityMountedBlock.class)` (the library, see the mounted block) removes the block and makes the carried entity. The entity is put at (magnet x, magnet y + 0, magnet z) and spawned, then mounted. If the player (owner) is gone, `createByPlayer` returns null and nothing is picked.
- The rider's offset: `getMountedYOffset(rider)` is 0.5 for a player and 0.0 for anything else. A carried player sits 0.5 above the magnet's base; a carried block or mob sits at the magnet's base.
- Release is refused for a block when its cell is not air (`EntityMountedBlock.canRelease`: the cell floor(x), floor(y), floor(z) must be air). Players and mobs are always released (`IMagnetAware` is not implemented by them).
- `isLocked()` is true while something is carried (the control shows `manipulator_locked`).
- `isAboveTarget` is recomputed each server tick: true when `detectEntityTargets()` is not empty and `Config.canMagnetPickEntities` is true. Blocks never count as a target. The client computes it too (for the icon).
- Riding rules: `shouldRiderSit` false, `shouldDismountInWater` false, `canRiderInteract` false (the rider cannot use the magnet). The magnet's own `func_70042_X` (its rider offset) is `getMountedYOffset(rider)` (0.5 for a player, 0 otherwise, 0 with no rider).

## player_magnet (entity `EntityMagnet.PlayerBound`, id 708)

- Registry name `Player-Magnet` (`OpenBlocks.java` 346, id 708, tracking range 64, update frequency 1, velocity updates on). Entity class `EntityMagnet.PlayerBound` (extends `EntityMagnet`, implements `IEntityLoadListener`). Its owner is held in a weak reference; the target logic is `EntityMagnet.EntityPlayerTarget`.
- Size: 0.5 x 0.5 (`func_70105_a(0.5, 0.5)` in the constructor). `fixSize` each tick: with a rider, width = max(0.5, rider width) and height = 0.5 + rider height; without, 0.5 x 0.5.
- Created by `CraneRegistry.createMagnetForPlayer(player)`: `new PlayerBound(world, player)` (the owner target and the binding in the player's map), then spawned in the player's world. The magnet's first position is the target (`func_70107_b` at the owner's target).
- Life (`CraneRegistry.ensureMagnetExists`, server, each armour tick while worn): when the player has no magnet or the stored one is dead, a new one is made; when the stored one is alive but `isValid()` is false, it is removed and a new one is made.
- Validity (`EntityPlayerTarget.isValid`): the owner is still there (weak reference not cleared) and not dead, the magnet's world is the owner's world (`magnet.field_70170_p == player.field_70170_p`), and `ItemCraneBackpack.isWearingCrane(owner)` is true.
- Server tick (`func_70071_h_`): if the owner is null or not valid, the magnet removes itself and returns (its carried thing is not released by the Java: see the table of ends). Otherwise `smoother.setTarget(owner target minus (0, magnet height, 0))`.
- Owner target (`EntityPlayerTarget.getTarget`): x = player.x + 2.0 * cos((player yaw + 90) in radians), z = player.z + 2.0 * sin(the same); y = player.y + player height - the crane length (`CraneRegistry.getCraneMagnetDistance`: the length, 0.25 when the player has no data). So the magnet sits 2 blocks ahead of the player, its top `length` below the head top. The player height is the engine's (the Java reads `field_70131_O`; 1.8 vanilla, not checked here).
- Client: no owner, no target; the magnet follows the server's position through the smoother and spawn/position packets.
- Follow (the smoother, `EntitySmoothMove.MoveSmoother.update`, every tick, after `updatePrevPosition`):
  - d = target - position (per axis); lenSq = |d|^2.
  - if lenSq > snap^2 or lenSq < 0.01^2: snap to the target, motion zeroed. Snap distance 128.0 on the server, 8.0 on the client.
  - else: if |d| > cutoff, scale d to length cutoff (cutoff 5.0 server, 1.0 client); then move with collision by (motion + d * damp) (damp 0.5 server, 0.25 client). The motion fields are not updated by this move (only zeroed on a snap).
  - Effect on the server: the magnet closes half the gap each tick, at most 2.5 blocks a tick. Collision is the engine's normal entity move: the magnet stops against a solid block below or beside it.
- Spawn data (`writeSpawnData`): the magnet's `isMagic` (a boolean, false for `PlayerBound`) and the owner's entity id (an int, -1 when there is no owner). On a client, `readSpawnData` registers a load listener (`DelayedEntityLoadManager`) for the owner id; when that player entity loads, `onEntityLoaded` binds this magnet to the player in the client's map (`bindMagnetToPlayer`). Until then the client has no magnet for that player.
- Not saved: `func_70037_a` and `func_70014_b` are empty (`EntityMagnet`). A saved magnet reloads with no owner and removes itself on its first server tick (owner null). The next armour tick makes a new one if the player still wears the backpack.
- Not a mount: the magnet is never ridden (`shouldRiderSit` false); riders attach to it, see the pick and drop.
- Collision with the magnet itself: the Java sets no `canBeCollidedWith` override, so the engine's default applies (not checked); the magnet is not pushable or walkable (no override of `func_70104_M`/`func_70067_L`: default, not checked).
- Fall damage: `func_70081_e` (fall) is empty; the magnet takes none.
- `func_85032_ar` returns true and `func_90999_ad` returns false (both engine overrides; their meaning in the engine is not in names.md: not checked).
- Particles and sound: `isMagic` is false for the player magnet, so no portal particles (those are the turtle's magic magnet). None on the client.

## mounted_block (entity `EntityMountedBlock`, id 704)

- Registry name `MountedBlock` (`OpenBlocks.java` 345, id 704, tracking range 64, update 1, velocity on). Class `EntityMountedBlock` extends the library `openmods.entity.EntityBlock` and implements `IMagnetAware`.
- Base (`EntityBlock`, library): size 0.925 x 0.925 at construction; height is set every tick from the block's own height (`block.func_149669_A()`, name not in names.md: the block's maximum y, not checked here). Gravity is off (`hasGravity` false: the block does not fall), air resistance on (x, y, z motion * 0.98 each tick), no `shouldDrop` change (default true).
- State (answer 6: the whole block state, not a name and a number; see sync): the block state (set by `setBlockNameAndMeta` in the Java, one state id in the port) and the block entity's data (its NBT, server only; none for a plain block).
- `EntityBlock.create` (library, server, called from the pick): reads the block's name and meta; if the block has a tile entity, writes it to NBT (`saveWithoutMetadata`-like `func_145841_b`); then removes the block **silently** (`BlockManipulator.remove` with `setSilentTeRemove(true)`: spawn protection checked for the player, the Forge break event posted with exp 0, the tile entity removed without dropping its contents, then the cell set to air, which drops nothing). A cancelled break event, spawn protection, or a missing block returns null and the pick does nothing. Nothing is dropped and nothing is duplicated: the block exists only as this entity after the pick. Port (answer 7): the pick reads the block state and the block entity's data, removes the block without its side effects (a content drop would duplicate the items), exactly once, then spawns the entity; if the spawn fails, the block goes back exactly as it was. Tests count the items before, during and after.
- Tick (`EntityBlock.func_70071_h_`; `EntityMountedBlock` does not override it): if y < -500 it is removed. Otherwise: gravity (off), air resistance, previous position, `func_70091_d` move by motion (zero while carried, the vehicle moves it), height from the block. Then, server only, `shouldPlaceBlock()`: when true, `tryPlaceBlock`; if that fails `dropBlock`; then the entity is removed.
- `EntityMountedBlock.shouldPlaceBlock` (overrides the base): `ridingEntity == null` and server. So a carried block (riding the magnet) is never placed; a block that is not riding is placed on the server's next tick.
- Put-down (`tryPlaceBlock`, server, through a fake player from the pool): the cell (floor x, y, z) of the block is tried first, then the six neighbours in this order: up (0, +1, 0), north (0, 0, -1), south (0, 0, +1), west (-1, 0, 0), east (+1, 0, 0), down (0, -1, 0) (the offsets of Forge's `ForgeDirection` enum, not in the jar: taken as the standard values). For each cell that is air: `BlockManipulator.place(block, meta)` (spawn protection for the fake player, `setBlock` with flags 3, the place event, which restores the snapshot if cancelled). On success, when the stored tile entity exists: x, y, z are written into it, the placed block's tile entity reads it (`readFromNBT`), and the placement succeeded. The Java does not check whether the placed cell has a tile entity: a null there is a crash (port: guard). Port (answer 6): the placed state is fitted to its new neighbours (`level_update_from_neighbour_shapes`), so a half of a double chest placed alone becomes a single chest, and a waterlogged block placed dry.
- Drop when no cell works (`dropBlock`): the block as an item (`new ItemStack(block, 1, meta)`) at the entity, 0.1 speed; then the stored inventory: the Java checks `this.tileEntity instanceof IInventory`, but `tileEntity` is an NBT compound, never an inventory, so the check is always false and the stored contents are **not dropped** (Java bug, see decisions).
- Damage (`func_70097_a`, any source, server; the Java returns false = no hurt): `dropBlock` (the same drop, same inventory bug), then the entity is removed. So hitting a carried block breaks it into its item.
- Collision: `func_70067_L` true while alive (collidable with entities), `func_70104_M` true while alive (pushable). A carried block therefore bumps into players and mobs; not checked whether the engine then pushes the magnet.
- Release (`canRelease`, `IMagnetAware`): the block's cell must be air (see the pick and drop).
- Save (base `EntityBlock` in the Java: `BlockName`, `BlockMeta`, `TileEntity`; port, answer 8): the block state and the block entity's data, with the chunk. On load the carried block is free (no link) and places itself by its own tick, or drops its item and its contents when no cell is free. The magnet link is not saved (answer 3, see the ends table).
- Sound and particles: none in the crane's classes or the library's `EntityBlock`/`BlockManipulator` (the placement's own sound is the engine's, not checked).
- Drawing: `EntityBlockRenderer` (library, registered in `ClientProxy` 203 for `EntityBlock.class`; a subclass uses the same renderer: the Java's lookup walks the superclasses, not checked for 1.7.10's `RenderManager`): translate (x, y + 0.5, z), rotate by the entity yaw about y, then the block drawn as an item-style cube (`renderBlockAsItem`; its 1.0 is the colour factor: the light is that of the entity's place) with the terrain atlas. The yaw is the one the entity had when it was made (0): the carried block does not turn. Port (answer 6): it draws the carried state, so a half chest is drawn as a single chest.

## Whitelists (`MagnetWhitelists`, `initTesters` at `OpenBlocks.java` 351, in preInit after the entity registrations)

Three lists: `entityWhitelist`, `blockWhitelist`, `tileEntityWhitelist`. An `ObjectTester` runs its testers in order; the first ACCEPT or REJECT wins, CONTINUE goes on, and the default when nothing answers is CONTINUE, which the check reads as not accepted (`check` is true only for ACCEPT). `ClassTester` accepts any object whose class is the given class or a subclass (`isAssignableFrom`).

### Entities (`entityWhitelist`, the magnet's selector also takes every `EntityLivingBase`)

1. `EntityItem` (dropped item entities): accepted.
2. `EntityBoat`: accepted.
3. `EntityMinecart` (and its subclasses, the carts): accepted.
4. Then `EntityRegisterEvent` is posted on the Forge bus: other mods may add classes (`addClass`, `addClassNames`). In this build: nothing else (the port adds only the three and the living rule).
- The magnet's selector: `entity instanceof EntityLivingBase || whitelist.check(entity)`.

### Blocks (`blockWhitelist`, for a non-container block)

Order, as the Java adds them:
1. Hardness below 0 is REJECT (`getBlockHardness < 0`, the unbreakable blocks such as bedrock). Port: `block_state_destroy_speed` below 0 (the engine's `destroyTime` -1 for bedrock).
2. Render type 0 is ACCEPT (`getRenderType() == 0`, the ordinary cube model in 1.7.10; which blocks have it is vanilla, not in the jar). Port mapping (answer 4): the block's collision shape is the full cube, or the block is in `minecraft:leaves`. So glass, ice and leaves are taken too (they change only their opacity). The test reads the state's collision shape (`block_state_solid_render` is not enough: check the hook list with `make hook-find TEXT=collision` before the ticket).
3. `BlockSand` (and subclasses: sand, gravel) ACCEPT.
4. `BlockStairs` ACCEPT.
5. `BlockFence` ACCEPT (fences, the render type 11 blocks the rule 2 misses).
6. `BlockFenceGate` ACCEPT.
7. `Blocks.cactus` (`field_150434_aF`) ACCEPT by identity.
8. `BlockRegisterEvent` posted: other mods may add blocks (none here).
- Anything else: not accepted (iron bars, ladders, doors, torches and so on are not liftable, unless rule 2 takes them).

### Containers (`testBlock`, `BlockContainer` first)

- Air: not liftable.
- A `BlockContainer` (any block with a tile entity class in the vanilla sense): the tile entity must exist and must be an instance of one of: `TileEntityBeacon`, `TileEntityBrewingStand`, `TileEntityChest`, `TileEntityCommandBlock`, `TileEntityDispenser`, `TileEntityEnchantmentTable`, `TileEntityEnderChest`, `TileEntityFurnace`, `TileEntityHopper`, `TileEntityNote`, `TileEntityJukebox`. Any other container is refused, and the block list is not asked for containers (no fall-through).
- The tile entity whitelist has no register event (`TileEntityRegisterEvent` exists but is not posted).

A chest, a furnace, a hopper, a jukebox, a note block, a beacon, a brewing stand, a dispenser, an enchanting table and an ender chest can be lifted, and so can the blocks added since that extend these kinds in the game (trapped chest, dropper, blast furnace, smoker, copper chests) (answer 4). A stone, a plank, a sand, a stair, a fence, a cactus, a glass or a leaf can be lifted. Bedrock cannot, and neither can a command block: its hardness is below 0, so the first rule refuses it (answer 4). An unlisted container (spawner, for instance) cannot.

## Lifted entities

- Any `EntityLivingBase`: mobs and players, except the owner of the magnet. Other players can be lifted, as in the original (answer 1).
- `EntityItem`, `EntityBoat`, `EntityMinecart` (and carts), plus what other mods add through the entity event (none here).
- Not liftable: projectiles, paintings, XP orbs, the magnet itself, the carried block (not living, not whitelisted), the glider and the luggage (not living; the luggage mob is living, so it is liftable as a mob).
- One carried entity or one block at a time (one rider per magnet).

## Crane length (`CraneRegistry.Data`)

- Per player per side: `length` (double), `isExtending` (boolean), `prevYaw`, `prevPosX`, `prevPosY`, `prevPosZ` (the collision check's last good place), `isDetected` (never written by the Java: unused). New data: length 0.25, previous place from the player.
- Constants: `MIN_LENGTH` 0.25, `MAX_LENGTH` 10.0, `LENGTH_DELTA` 0.1, `ARM_RADIUS` 2.0 (declared; the owner target uses the literal 2.0).
- Step (`updateLength`, server, each tick the right click is held and the player wears the backpack): if `isExtending` and length < 10.0: length += 0.1; if not extending and length > 0.25: length -= 0.1. So 0.1 blocks a tick (2 blocks a second), from 0.25 to 10.0 in 98 ticks, back in 98 ticks. Overshoot: the steps are 0.25 + 0.1n, so the last extension lands on 10.05 (the check is `< 10.0` before the step). The port clamps to [0.25, 10.0] (decision 3).
- Length is read by the owner target on the server only (`getCraneMagnetDistance`: the data's length, or 0.25 with no data). The client's length stays 0.25 and is not used for drawing: the client draws the magnet where the server's smoother puts it.
- Not saved: crane data lives in a weak-key map keyed by the player object; a new login makes a new player object, so the length starts again at 0.25 and direction at retracting.

## Collision check (`Config.doCraneCollisionCheck`, default false)

- Run in `onArmorTick` after the magnet step, on both sides, when the setting is on.
- Three probes, each a point at radius 2.0, 1.3333333333333333 and 0.6666666666666666 blocks, in the yaw + 90 direction, at height player y + eye height + 0.2 (eye height `func_70047_e`, engine), each tested as a box of half-width 0.1 for any collision (`world.getCollidingBoundingBoxes`).
- If any probe hits: the player's yaw and position are set back to the stored previous values and the motion is zeroed (the player is pushed back to where the arm was clear). Otherwise the stored previous values are updated to the current ones.
- Off by default: the arm passes through blocks.

## Sounds

- None. The crane's classes play no sound (checked: `EntityMagnet`, `EntityMountedBlock`, `EntityBlock`, `BlockManipulator`, `CraneRegistry`, both items, the model and the renderer). The carried block's placement or drop sound is the engine's.

## Drawing

### Backpack (worn, `ModelCraneBackpack`, client)

- A `ModelBiped` subclass, texture `openblocks:textures/models/crane.png`, texture size 128 x 64. Body (the biped chest, `field_78115_e`): box (-4, 0, -2) size 8 x 12 x 8 at texture offset (0, 0); the tower on the back: box (-1, -16, 6) size 2 x 24 x 2 at texture offset (32, 0).
- The arm: box (-1, 0, 1) size 2 x 2 x 42 at texture offset (0, 0), its pivot (0, -16, 7). Its yaw is the head yaw plus pi (`arm.rotY = pi + head.rotY`), so the arm points forward with the head.
- Crouch (`field_78117_n`, sneaking): arm z -0.15 and y -0.125. Standing: z 7.0, y 0.0.
- The backpack model is drawn as the chest armour of every player wearing it (any client): the body and the arm.

### First-person arm (owner's own view only)

- Event `RenderWorldLastEvent`, only when the game's third-person setting is 0 and the view entity is a player wearing the backpack: the arm model is drawn with the rotation -yaw about y, translate (0, 1.6, -1), its own yaw 0, scale 0.0625, lighting off. Then `drawLineFPP`.

### Line from the arm to the magnet

- Third person (`RenderPlayerEvent.Pre`, for every player wearing the backpack whose magnet this client knows): the arm tip: standing, from the player's position: x -= 0.45 cos(body yaw), z -= 0.45 sin(body yaw), y += 0.65, then the tip 2.4 blocks along the head yaw (x += 2.4 cos, z += 2.4 sin). Sneaking: y += 0.7 and the tip 2.0 blocks along the head yaw, no body offset. The angles are the body and head yaws in degrees plus 90, in radians, interpolated by the partial tick. Other players (`EntityOtherPlayerMP`): y += 1.62.
- The line goes from the arm tip to the magnet's top: (magnet x, magnet y + magnet height - 0.1, magnet z), interpolated by the partial tick. Drawn with lines of width 2.0, first a yellow dashed line (stipple 1365), then the two-pass `drawLine`.
- FPP line (`drawLineFPP`, local owner, first person): from the magnet's top (magnet y + height - 0.05) to a point 1.9 blocks ahead of the player 0.6 above the eyes (1.7.10's `posY` of the own player is the eye height), in the yaw + 90 direction.
- `drawLine` (two passes): black dashed (stipple factor 5, pattern 21845), then yellow dashed (stipple 5, pattern -21846); width 2.0; lighting and textures off during it. The Java draws the third-person line twice (once in the stipple call, once in `drawLine`).

### Magnet (`EntityMagnetRenderer`, client)

- Texture `openblocks:textures/models/magnet.png`, texture size 32 x 32. Three stacked boxes: (-3, 0, -3) size 6 x 1 x 6 at offset (0, 0); (-2, 1, -2) size 4 x 1 x 4 at offset (0, 7); (-1, 2, -1) size 2 x 1 x 2 at offset (0, 12). Scale 0.125 per model unit.
- Drawn at (x, y + height - 0.4, z), rotated by the entity yaw about y, white.

### Carried block

- `EntityBlockRenderer` (see the mounted block).

## Sync and save

- Magnet (player magnet): spawn data as above (owner id, `isMagic`); position and motion by the engine's entity tracking (range 64, update every tick, velocity sent). Its owner's link is re-made on each side from the spawn data.
- Carried block: the spawn data carries `hasGravity` (a boolean, false). In the Java, its block name and meta are in the library's entity data watcher (slots 11 and 12); the server sets them before the spawn, so every client that tracks it draws the right block. The tile entity's NBT is not synced (the client draws only the block). Port (answer 6): the block state id travels in a mod packet declared with `add_payload` (the registrar) on the entity's spawn, until the engine has an entity-data sync for mod entities (see gaps); the block entity's data is not sent (the client draws the state only).
- Carried things are linked through the engine's vehicle sync (the rider attaches on each side when the server says so); the crane adds nothing.
- Control: the click direction `isExtending` is set on both sides by the same click (each side toggles its own copy), so it matches on the server; the length is only on the server. The client draws the magnet from the server's position.
- Save: magnet nothing (empty). Carried block: the block state and the block entity's data (answer 8). Backpack and control: ordinary stacks (the player's inventory, vanilla). Crane length and direction: not saved. Crane data is re-made on login.

## Ends: what happens to a carried thing

Notation: "Java" is what the code does as written; "port" is the decision (decision list). Nothing is duplicated in any case: a carried block exists as one entity only, and the Java removes the entity exactly where it places or drops it.

| Event | Carried block (`mounted_block`) | Carried living thing or item | The magnet |
|---|---|---|---|
| Backpack taken off, or the armour slot is not the backpack | Java: the magnet's validity fails on its next server tick and it removes itself. The block keeps its riding link, its tick does not clear it (`EntityBlock.func_70071_h_` does not call the vanilla vehicle check), so `shouldPlaceBlock` stays false: the block floats where it was, as an entity, with no owner. Port: released at once (placed in the first air cell, else dropped as the item plus its stored contents). | Java: the magnet is gone; the rider is released by the engine's own vehicle rule (vanilla `Entity` code, not in the jar: not checked). Port: released at its position. | Removed on the next server tick. |
| Death (owner dies, the backpack drops as an item unless kept) | Same as taking the backpack off (validity fails: owner dead). Port: released at once, as above. | Same as above. | Removed on the next server tick. |
| Logout | Java: the owner's player object leaves; the magnet's validity fails (dead owner) or, after a reload, the saved magnet has no owner and removes itself. The block is saved with the chunk, riding link not saved (decision 4): on the next load it is not riding, so it is placed by its own tick. Port: released at logout, once. | Port: released at logout at its position. | Removed. |
| Dimension change | Java: the magnet's world no longer matches the owner, so it is invalid: removed, the block floats in the old world. Port: released in the old world, at the magnet's cell. | Port: released in the old world. | Removed in the old world; a new magnet is made in the new one by the armour tick. |
| Chunk unload (or the save of the magnet's chunk) | The magnet saves with no data and reloads with no owner: removed at once on load. The block saves with its block state and block entity data, not its link. Java: on load it is not riding, so it is placed at its cell by its tick (or dropped if no cell is free). Port: the same, with the link never saved; no loss, no copy. | The entity saves with its own data (not checked: the engine's default save). Its link is not kept: it is free on load. | Removed on load (owner null). |
| Magnet removed for any other reason (for example re-made by the armour tick) | Port: released as in the first row. Java: floats. | Port: released at its position. | Removed. |
| Carried block damaged (any source) | Java: dropped as the item (the stored contents are NOT dropped: bug), then removed. Port: the item and the stored contents are dropped, once. | n/a | n/a |
| Block put down with every cell blocked | Java: dropped as the item (the stored contents NOT dropped). Port: the item and contents, once. | n/a | n/a |

Where the Java keeps a carried block floating, the port must release it (fix, policy rule 1: no lost or stuck state). The release runs once: a flag on the block is set before it is placed or dropped, so a second end (for example death, then the magnet's removal) cannot put it down twice.

## Numbers from the code (all)

- Crane items: stack 1 for the control; backpack armour chest; backpack recipe 8 ingredients shapeless; control recipe rows `ili`, `grg`, `iri`.
- Magnet entity: size 0.5 x 0.5, width max(0.5, rider), height 0.5 + rider height; rider offset 0.5 for a player, 0 otherwise.
- Target: 2.0 blocks ahead; top at head top minus length; length 0.25 to 10.0 by 0.1 a tick (server).
- Smoother server: damp 0.5, cutoff 5.0, snap 128.0, minimal 0.01. Client: damp 0.25, cutoff 1.0, snap 8.0, minimal 0.01.
- Pick box: magnet box, 0.25 blocks wider on each side in x and z, 1 block lower.
- Pick cell: floor(x), floor(y - 0.5), floor(z).
- Control: use 72000 ticks; swing debounce 5 ticks (accepted when more than 5 apart).
- Put-down cells: the block's cell, then up, north, south, west, east, down (7 tries).
- Hardness rule: below 0 refused.
- Container list: 11 tile entity classes (listed above).
- Whitelist blocks: 4 classes and 1 identity (cactus).
- Whitelist entities: 3 classes plus living.
- Arm: 2 x 2 x 42 box; body 8 x 12 x 8; tower 2 x 24 x 2 (model units, as in the Java).
- Line: 1.9 blocks ahead, 0.6 above the eyes (FPP); 2.4 (standing) or 2.0 (sneaking) blocks from the shoulder (third person); offsets 0.45 back, 0.65 up, 0.7 up when sneaking; +1.62 for other players.
- Magnet model: 6, 4, 2 wide plates; scale 0.125; drawn at height - 0.4.
- Carried block: size 0.925; gravity off; air factor 0.98 per tick on each motion; drawn at y + 0.5. Void removal at y < -500.
- Entity tracking: range 64, update every 1 tick (both magnet entities and the carried block, per `OpenBlocks.java` 345-346).
- Collision check probes: 2.0, 1.3333333333333333, 0.6666666666666666 blocks; height eye + 0.2; box half-width 0.1.

## Engine features already found (do not report these as gaps)

`make hook-find TEXT="<name>"` prints each one's text.

- Right click with the control (no target): `living_start_using_item` (the use starts with the duration), `living_release_using_item`, `release_using` and `on_stop_using` (item part, both sides) for the release of the held click; `player_stop_using_item` (server).
- Held use each tick: the held-use duration and the server tick: `player_tick_post` (both sides, the armour tick) and the engine's `inventory_tick`, with the server-only test.
- Swing and left click: `on_entity_swing` (item part, both sides, the swing that starts a swing: the toggle), `left_click_block` and `left_click_empty` (server and client), `on_left_click_entity` (server, cancel: returns true, no attack), `attack_entity` (server).
- Chest armour: `local_chest_armor`, `swap_chest_armor`, `player_inventory_slots` (slot 38 is the chest), `living_equipment_change` (server), `render_worn_equipment` (client, the armour's model in the draw).
- Magnet entity: `declare_general_entity`, `level_spawn_entity` (spawn; the server side), `entity_teleport_to` (snap), `entity_set_velocity`, `entity_move_self` and `entity_displace` (collision-resolved move by a delta: the smoother), `entity_bounding_box`, `entity_set_render_bounding_box`.
- Owner and dimension: `entity_leave_level` (server, a removed entity), `player_logged_out`, `player_respawned`, `player_death_message` (not used), `player_tick_post`.
- Riding (the magnet's rider): `entity_start_riding` (board through the shared server mount path), `entity_mount` (server, cancel: refused mounts), `entity_vehicle`, `entity_passengers`, `entity_is_passenger`, `entity_eject_passengers`, `entity_dismount_location` (where the rider stands on release), `entity_is_vehicle`.
- Detection: `level_entities_in` (entities whose boxes intersect a box: the pick and the target).
- Carried block: `level_set_block` (remove to air, no drop; place), `block_entity_data` (the tile entity's data without identity: the stored NBT), `block_entity_merge_data` (restore the tile entity's data on placement), `block_state_destroy_speed` (hardness rule), `block_state_solid_render` (render type 0 mapping, answer 4; the collision shape test is named in the whitelists), `level_update_from_neighbour_shapes` (the placed state, answer 6), `break_block` (not used: the remove is silent), `can_entity_destroy` (not used).
- Block whitelist identity: `level_block_entities` and the block state reads, as needed by the pick.
- Draw: `render_non_living_pre` and `render_non_living_post` (the magnet and the carried block are non-living), `render_player_pre` and `render_player_post` (the line in third person), `render_first_person_body` and `render_hand` (the FPP arm: the owner's own view), `render_level_stage` (`WorldDrawContext`, the FPP line), `set_player_pose` (not needed: the arm is the backpack's model).
- Icons and item: `render_hand` (client, the held control), `item_entity_set_never_pickup` (not used: no item entity is made here).
- Sound: none needed.
- Keys: none (no key in this group).

## Gaps (filed as follow-ups in the report)

- `horizon: a mod entity's own synced value` (already filed by the glider: the server writes a value and every client reads it on that entity). The carried block needs its block id and meta on every client; the port sends them in the spawn payload (`add_payload`) until the engine has an entity-data sync for mod entities. The same gap: no separate follow-up.
- Nothing else is missing: every need above has a hook.

## Numbers not checked (never guessed)

- Iron armour material: protection and durability; the vanilla `ItemArmor` stack size 1.
- Player height (`field_70131_O`, 1.8 in vanilla) and eye height (`func_70047_e`): the engine's.
- Block height `func_149669_A` (the carried block's height).
- Which 1.7.10 blocks have render type 0 (vanilla; not in the jar).
- Whether the engine's default save check keeps the magnet's entity in a chunk (the magnet's own save check is not overridden here).
- The engine's vehicle rules on a dead vehicle (vanilla `Entity.onUpdate`, not in the jar) and whether vanilla saves the rider link.
- The order of `Entity` lists in `level_entities_in` (the first pick).
- The magnet's motion, collision and default entity flags (`canBeCollidedWith`, `canBePushed`): vanilla defaults.
- `func_85032_ar` and `func_90999_ad` (engine overrides; their meaning in the engine).
- `RenderManager` superclass lookup for `EntityBlockRenderer` (the subclass draw).
- The placement's own sound and particles (`setBlock`).
- The control's lang names and the sprite file names (jar assets; base copies them).
- Whether vanilla sends a left click's swing to the server on every click (vanilla `clickMouse`).
- Field codes not in names.md: `field_70131_O`, `field_70130_N`, `field_70121_D`, `field_70153_n` (riding entity), `field_70154_o` (riding link), `field_70170_p` (world), `field_70128_L` (dead), `field_70142_S` / `field_70137_T` / `field_70136_U` (previous position), `field_70760_ar` / `field_70758_at` / `field_70126_B` (previous yaws), `field_78117_n` (sneak flag of the model), `func_70078_a` (mount), `func_70106_y` (setDead), `func_70091_d` (move), `func_72314_b` (expand), `func_94576_a` (entities except one in a box), `func_72899_e` (cell loaded), `func_72962_a` (spawn protection), `func_72945_a` (colliding boxes), `func_147468_f` (set air), `func_147465_d` (set block), `func_147475_p` (remove tile entity), `func_145841_b` / `func_145839_a` (tile entity save and load), `func_149669_A` (block height), `func_149712_f` (hardness), `func_149645_b` (render type), `func_82169_q` (armour slot), `func_70093_af` (sneaking, engine name in names.md as isSneaking: fine), `func_71008_a` (start use), `func_150897_b` (can harvest).

## Decisions and port notes

1. A carried block never stays floating: whichever end comes first (backpack off, death, logout, dimension change, magnet removed by any other path, damage), the block is released once: placed in the first air cell in the Java's order (the block's cell, up, north, south, west, east, down), else dropped as its item with its stored contents. A flag on the block makes a second end a no-op. (Java leaves it floating: a stuck entity.)
2. Stored contents of a carried block (chest, furnace, hopper, dispenser, and so on) are dropped whenever the block is dropped (damage or no free cell). The Java's `instanceof IInventory` check is never true, so the Java loses the contents (policy rule 1: no item lost). The port drops every stack in the stored inventory once.
3. The length is clamped to [0.25, 10.0] exactly (the Java reaches 10.05). The step stays 0.1 a server tick.
4. The magnet's link is never saved and a loaded magnet is always removed (owner null), as the Java does; a carried block saved with the chunk is placed on load by its own tick, not kept riding (as the Java does when the link is absent). The port's save never writes a link.
5. The put-down cell is the block's own floor cell (the Java's rule): a magnet at a fractional height puts the block down one cell higher than it picked it up. Kept as the Java does (authentic, no loss).
6. Pick and release keep the Java's order: entities before blocks; the release of a block is refused when its cell is not air (the control shows `manipulator_locked`).
7. Speed guard: the smoother's own cutoff (5.0 server, 1.0 client) and snap distances (128.0, 8.0) are kept; with them the magnet moves at most 2.5 blocks a tick on the server. The length clamp and the one-rider rule bound the rest. No further guard.
8. Other players can be lifted, as in the Java (open question 1).
9. The control's left click on an entity does nothing (the Java returns true from `onLeftClickEntity`).
10. Port guard: when the placed cell has no tile entity to read the stored NBT into, the block is placed without that restore (the Java would throw a null pointer there).
11. Render type 0 is every full cube, glass, ice and leaves too, plus the Java's listed kinds (answer 4).
12. The carried thing is the whole block state with its block entity data, not an id and a number; a placed state is fitted to its neighbours (answer 6).
13. Taking a block out of the world reads its data, removes it without side effects and spawns it once; a failed spawn puts the block back (answer 7). The contents of a carried chest are never doubled or lost.

## Open questions (all five answered by the conductor, see the last section)

1. Lifting other players: the Java allows it (the magnet takes any `EntityLivingBase` except its owner). Default: keep as the Java does; the lifted player is released on any end like any carried thing. The lead decides whether owners may lift players at all.
2. The magnet's "owner" rule when the owner changes dimension: the default is release in the old world (decision 1). Confirm.
3. Whether the engine keeps a rider's vehicle link across a chunk save (vanilla, not in the jar): default, the port never saves the link (decision 4).
4. Render type 0 in 1.7.10: the list is vanilla and not in the jar. Default: the engine's opaque full cube, with the Java's other rules kept; glass and leaves are then refused. The lead decides whether glass counts as a cube (the Java may take it).
5. The count of `EntityLivingBase` lifts: none in the Java (one rider at a time is the only limit). Default: keep.

## For base

- Items: `crane_control` (craneControl; stack 1; base sprite `manipulator_idle`; icon sprites `manipulator_down`, `manipulator_up`, `manipulator_locked`, `manipulator_detected`; creative tab `tabOpenBlocks`), `crane_backpack` (craneBackpack; armour chest, iron material; item sprite `crane_backpack`; armour texture `openblocks:textures/models/crane.png`; creative tab `tabOpenBlocks`).
- Entities: `player_magnet` (id 708, name `Player-Magnet`, tracking range 64, update 1, velocity on), `mounted_block` (id 704, name `MountedBlock`, same tracking). `magnet` (703) is not registered: turtles only, left out.
- Textures: `openblocks:textures/models/magnet.png` (32 x 32), `openblocks:textures/models/crane.png` (128 x 64; the backpack and its armour layer).
- Settings (`base-config`): `crane/doCraneCollisionCheck` false (not on-line), `crane/boringMode` (`craneShiftControl`) true (on-line), `magnet/pickEntities` (`canMagnetPickEntities`) true (on-line), `magnet/pickBlocks` (`canMagnetPickBlocks`) true (on-line). The turtle settings are left out.
- Materials (base's `generic` metas): `crane_engine`, `crane_magnet`, `beam`, `line`; vanilla `minecraft:leather`; tags `c:ingots/iron`, `c:nuggets/gold`, `c:dusts/glowstone`, `c:dusts/redstone`.
- Recipes: `crane_control` shaped (`Config.java` 690-696), `crane_backpack` shapeless (698-709), both owned by this group.
- Whitelist: built once at preInit after the entity registrations (`OpenBlocks.java` 351); the port builds the lists the same way (a static list; the entity and block event hooks are not needed).
- Renderers: magnet entity renderer for the `player_magnet` class; the library's block entity renderer for `mounted_block` (`ClientProxy` 200-204). The backpack's model and the arm are drawn with the armour and the render hooks above.
- Library code used: `openmods.entity.EntityBlock` (base class of the carried block), `openmods.utils.BlockManipulator` (remove and place), `openmods.utils.ObjectTester` (the whitelists). The port uses the engine's equivalents (`level_set_block`, `block_entity_data`, `block_entity_merge_data`), not the library's classes.
- Names: display names of the control, the backpack, `Player-Magnet` and `MountedBlock` (`en_US.lang` in the jar, not checked here).
- Hooks: `level_update_from_neighbour_shapes` (answer 6, the placed state), `add_payload` (the carried state), `player_tick_post` (the armour tick), `on_entity_swing`, `on_left_click_entity`, `living_start_using_item`, `living_release_using_item`, `entity_start_riding`, `entity_mount`, `entity_passengers`, `entity_dismount_location`, `level_entities_in`, `level_set_block`, `block_entity_data`, `block_entity_merge_data`, `block_state_destroy_speed`, `block_state_solid_render`, `render_non_living_pre`, `render_player_pre`, `render_first_person_body`, `render_level_stage`, `render_worn_equipment`, `local_chest_armor`, `player_logged_out`, `entity_leave_level`.
- Shared code: `crates/rekkit_core` `inventory` (the stored contents drop), `side` (the server-only tick and placement).

## Conductor's answers (they win over the open questions above)

1. and 5. Players and other living beings can be lifted as in the original; one rider at a time.
2. Dimension change: released in the old world, confirmed. 3. The link is never saved.
4. Render type 0 is every ordinary full cube, glass, ice and leaves too (they change only their opacity). Rule: the state's collision shape is the full cube, or the block is in `minecraft:leaves`; plus the Java's listed kinds: sand and gravel, stairs (`minecraft:stairs`), fences (`minecraft:fences`), fence gates (`minecraft:fence_gates`), cactus. A block with a block entity: only the container list of `testBlock` (beacon, brewing stand, chest, command block, dispenser, enchanting table, ender chest, furnace, hopper, note block, jukebox), and of the blocks added since only those that extend these kinds in the game (trapped and copper chest, dropper, blast furnace, smoker). Hardness below 0 is always refused, a command block therefore too.
6. What is carried is the whole block state with the block entity's data, not an id and a number. A half of a double chest becomes a single chest, a waterlogged block goes dry; the state is fitted to its new neighbours when placed (`level_update_from_neighbour_shapes`).
7. The block entity's data is taken out of the world without dropping its contents and exactly once: read the data, remove the block without its side effects (a content drop is a duplicate), then spawn. If the spawn fails, the block goes back. Tests count the items before, during and after, also for a full chest put down where nothing is free.
8. The carried entity saves its state and data with its chunk; after loading it places itself, or drops the item and the contents.
9. `MetaPointer` is base's pointer, already in base's tickets.

### death

# OpenBlocks: group `death` (part death)

The grave (block, tile entity, drawing), the search for its place when a player dies, what stops a grave, the store of dead players' inventories on disk, and `/ob_inventory`. Source: OpenBlocks 1.7.10-1.6 (Agrarian Skies 2 pack). Java paths are under `assets/decompiled/OpenBlocks-1.7.10-1.6/openblocks/`. Library classes: `assets/decompiled/OpenModsLib-1.7.10-0.10.1/openmods/`. Vanilla names: `planning/mods/openblocks.names.md`.

Source map: `common/block/BlockGrave.java` (17-60), `common/tileentity/TileEntityGrave.java` (37-200), `common/PlayerDeathHandler.java` (52-456), `common/PlayerInventoryStore.java` (43-313), `common/CommandInventory.java` (21-221), `client/model/ModelGrave.java` (8-52), `client/renderer/tileentity/TileEntityGraveRenderer.java` (12-49), `common/GameRuleManager.java` (21-22). The two API events (`api/GraveDropsEvent.java`, `api/GraveSpawnEvent.java`) are not ported (decision 2): their defaults are written below.

Settings: the table in `base.md` (rows `debug/gravesDebug` ... `graves/*`, `additional/dumpDeadPlayersInventories`). Defaults used here: debugGraves false, destructiveGraves false, graveSpawnRange 10, backupGraves true, spawnSkeletons true, skeletonSpawnRate 0.002, requiresGraveInInv false, graveSpecialAction 0.03, graveBase true, minGraveY 6, maxGraveY 249 (the original's, for a world from 0 to 255; the port's defaults are -58 and 313, see the last section), dumpStiffsStuff true.

## Overview: a death, start to end

Order of the events on a player's death (the port's order is the same; the hook is named in the last section):

1. **Death dump** (`PlayerInventoryStore.onPlayerDeath`, `LivingDeathEvent`, priority HIGH, line 282-298). If `dumpStiffsStuff` is on and the dead player is a real `EntityPlayerMP` (not a fake player), the 36 main stacks are written to a `death` file before anything drops. Nothing is removed from the player. Its message is logged (`Log.info`); a failure is logged (`Log.severe`) and changes nothing else.
2. **Drops** (`PlayerDeathHandler.onPlayerDrops`, `PlayerDropsEvent`, priority LOW, receiveCanceled true, line 92-165). The grave decision, see "What stops a grave" for each early exit.
3. **Grave placement, next server tick** (`GraveCallable`, line 233-409, scheduled through `DelayedActionTickHandler`; the tick it runs in is not checked). The callback owns its stacks and the death position (no weak references: the port's rule). It finds the place, places the grave, writes the backup file, or, when no place is found or the placing fails, drops every stack where the player died.

## Blocks and items

### grave
- Class `BlockGrave` (extends `OpenBlock`), registry name `grave`, tile entity `TileEntityGrave`, default item block (the grave item: no own class). Registry `OpenBlocks.java` 469-470.
- Material ground (`field_151578_c`). Hardness: not set here, so 1.0 (`OpenBlock` default, names fact). Blast resistance 2000 (`func_149752_b(2000.0F)`). Step sound: stone (OpenBlock default).
- Not opaque (`func_149662_c` false). Render mode TESR_ONLY: no block model; the whole look is the tile entity's drawing (see "Drawing"). The block item is drawn by the same tile entity's model in the port (`block_entity_submit`).
- Rotation: four directions (`BlockRotationMode.FOUR_DIRECTIONS`); not rotatable with the tool (`canRotateWithTool` false). Placement mode: the `OpenBlock` default (`ENTITY_ANGLE`, the placer's look).
- Bounds (`func_149676_a(0, 0, 0, 1, 0.2, 1)`): a full square of 1 x 1 blocks and 0.2 high. The same box is the collision and the selection.
- Quantity dropped (`func_149745_a`): 0. Breaking the block itself drops no grave item (see "Breaking" below for what does drop).
- `canEntityDestroy` false: no entity (a mob, a wither, a dragon) breaks it.
- Logs only: `func_149749_a`, `removedByPlayer` and `func_149723_a` (explosion) write a debug line with the position and dimension (level INFO when debugGraves, else DEBUG). Not ported beyond the port's own log.

### grave: how it is placed (port: `set_placed_by`)
- Placed by a real player (not fake; server side only, line 91): the username is the held stack's custom display name when the stack is renamed, else the placer's name (`PlayerName`). The username is `perishedUsername` (a synced string).
- If the placer is in creative (`player.capabilities.isCreativeMode`): the grave's inventory is set to a **copy** of the placer's 36 main stacks (`setLoot(player.inventory)`); the placer keeps theirs. Kept (conductor's answer O2).
- Then `updateBlockBelow` (`onSoil`, see below) and `sync()` to the client.

### grave: the soil flag
- `onSoil` is true when the block one below is dirt (`Blocks.field_150346_d`) or grass (`field_150349_c`). Only dirt and grass count: mycelium, podzol, sand and the rest are false. Checked on: placement (`onBlockPlacedBy`), `onAdded` (line 135), and every neighbour change (`onNeighbourChanged`, line 139-142, which also syncs). The flag is synced to the client; it changes the drawing only (see "Drawing").

## Tile entity: what it holds

`TileEntityGrave` (extends `SyncedTileEntity`, implements the placer, inventory provider, neighbour, activate and add interfaces).
- **Inventory**: `GenericInventory("grave", false, 1)`, registered as an inventory callback. The slot count is set to the loot's count on placement: `clearAndSetSlotCount(invent.size)` then `copyFrom`. So a grave has exactly as many slots as the loot inventory it was given (one per loot entry, see "Placement at the place"). Empty slots are kept (null).
- **Username** (`perishedUsername`, synced string; default empty). **Death message** (`deathMessage`, an `IChatComponent`, saved as JSON under `Message`; not saved when null). **onSoil** (synced boolean, default true before the first update).
- **Save** (`writeToNBT`, line 108-115): the inventory (`writeToNBT`), then `Message` when set. **Load** (line 117-124): the inventory, then `Message` when the tag is not empty. The username is not written in this class: it is a synced field, saved by `SyncedTileEntity`'s base (not checked).
- **Gauges**: none. No progress bar, no store. The grave has no screen.
- **Ticks** (server only, `func_145845_h`, line 49-67): see "Skeletons and bats".

### grave: what the right click does (`onBlockActivated`, line 151-167; server side only)
- Holding an item whose tool class is `shovel`: `robGrave` (below) and the click is used. Port: test by the item tag `minecraft:shovels` (base's tag file; the engine has no tool-class test, and the conductor's answer is the item tag).
- Otherwise, if the grave has a death message: the message is sent to the player in chat (`player.sendMessage`). The click is always used, so a grave with no message and no shovel does nothing at all.
- Port: `use_without_item` sends the message (`Game::native_chat`); `use_item_on_block` with a shovel robs.

### grave: robbing with a shovel (`robGrave`, line 169-190)
1. Every non-empty slot's stack is dropped at the grave's block position (`BlockUtils.dropItemStackInWorld`: one item entity per stack; spread offset not checked). Every slot is cleared, the inventory is 0 slots afterwards.
2. Only if something was dropped: break event 2001 at the block with the dirt block's id (the dirt break particles and sound); the held shovel takes 2 damage (`held.damageItem(2, player)`); then, with chance `graveSpecialAction` (default 0.03, one roll per robbery that dropped something): `ohNoes`.
3. `ohNoes` (line 192-199): the rob sound `openblocks:grave.rob` at the player (volume 1.0, pitch 1.0). The world goes to rain and thunder for 700 ticks (rain time 700, thunder time 700, raining true, thundering true). Port: `level_set_weather` with 700 ticks of rain and thunder.
- The grave block stays, empty, with its username and death message. An empty grave with a shovel does nothing: no damage, no message, no sound.
- Item count: every stack goes to the world exactly once (the slots are cleared in the same step). Nothing is doubled.

### grave: breaking (`OpenBlock` base; names fact)
- Breaking the block drops the tile entity's inventory into the world: each stack once (`OpenBlock.getTileBreakDrops`, OpenModsLib `openmods/block/OpenBlock.java` 203-211 and 213-230). The grave's block item is not dropped (quantity 0). The username and the death message go with the tile entity: nothing is kept.
- **Who breaks it does not matter**: the original has no owner check. The owner, another player, an explosion or any other removal all drop the same inventory, once each. (The code's `removedByPlayer` only logs.) The port does the same; the scenarios check the owner's break and another player's break.
- Port: `block_drops` (server cancel) builds the drops from the inventory; the grave's own item is not in the list.
- Not checked: whether a creative-mode break also drops the inventory (the `OpenBlock` branch on the player's mode is not read). Until it is read, the port treats both modes alike (the grave's contents drop on any break).

### grave: explosions
- Blast resistance 2000 (above). The vanilla blast rule of the engine decides; the port declares resistance 2000 (`block_state_explosion_resistance`). With that number no ordinary blast removes it. If one does, it breaks as above (inventory dropped, nothing lost).

## Drawing

`ModelGrave` (8-52) and `TileEntityGraveRenderer` (12-49). Model units are 1/16 of a block (the renderer scales by 0.0625).
- Texture: `openblocks:textures/models/grave.png`, model texture size 128 x 32.
- **Stone** (`stone`): a box 12 x 15 x 2 (x, y, z), texture offset (64, 0), mirrored. Origin (0, 15.5, 6) when on soil, (0, 16.5, 6) when not. Rotation: x -0.0743572 rad (about -4.26 degrees), z +0.0371786 rad (about +2.13 degrees), y 0. So it leans and sits a pixel higher when not on soil.
- **Floor** (`floor`): a box 16 x 1 x 16, texture offset (0, 0), origin (0, 15, 0), no rotation. Drawn only when on soil.
- The renderer first translates to (x + 0.5, y + 1.0, z + 0.5), flips about x by 180 degrees, then turns about y by minus the block's orientation angle (`BlockUtils.getRotationFromOrientation`, the four facings: 0, 90, 180, 270 degrees).
- **Name text** (`func_147500_a`): the username. Scale = min(0.5 / text width in font units, 0.02) (so a short name is 0.02 per unit; the 0.5 is the stone's width in blocks). On soil: translated to (-(scale x width)/2, 0.3, 0.36). Not on soil: (-(scale x width)/2, 0.35, 0.34). Then rotated -5 degrees about x and 2 degrees about z. Depth writes off while drawing; no shadow.
- A block's own bounding box for render: 1 x 1 x 1 from its position (`getRenderBoundingBox`).
- Port: `block_entity_submit` with `BlockEntityDrawContext` for the two parts (`model_part`, `kept_model`, `rotate_about`) and the rotation above. The name text is `BlockEntityDrawContext::text` (the conductor's answer): the same scale, offsets and tilt as above.

## Skeletons and bats (`func_145845_h`, line 49-67; server only)
- Every server tick the grave rolls once (`nextDouble() < skeletonSpawnRate`, default 0.002: on average one roll that hits every 500 ticks, about 25 seconds). Only when `spawnSkeletons` is on (default true) and the difficulty is not peaceful.
- Box: the grave's own box grown 7 blocks in every direction (`getBB().expand(7, 7, 7)`), so 15 x 15 x 15 block cells around the grave (the box is 1 wide, grown on both sides). Hostile mobs (`IMob`) in the box are counted. Only when fewer than 5 are there.
- Kind: a random roll below 0.5 gives a skeleton (`EntitySkeleton`), else a bat (`EntityBat`). Position: (x + 0.5, y + 0.5, z + 0.5) of the grave's block, yaw random 0 to 360, pitch 0. Spawned only when the new mob's `getCanSpawnHere` (the vanilla rule) is true.
- **Port cap (policy 2)**: as the code is written, bats are not `IMob`, so they never count against the 5: bats accumulate without a limit. The port counts bats in the same box with the same 5 limit. (Whether `EntityBat` implements `IMob` in 1.7.10 is not checked here; the port counts them either way.)
- Port: `block_entity_tick` (server listen) and `level_spawn_entity`.

## Grave placement: the search for a place

Start, `GraveCallable` constructor (line 243-254): the player's position is floored: X = floor(x), Y = floor(y), Z = floor(z), taken at the moment of death (the drops event), not at the callback.

`findLocation` (line 360-370):
1. **Polite pass**: `findLocation(world, player, POLITE)` (line 342-358) with the search below and the checker `POLITE` (line 67-72). If it finds a cell, use it.
2. **Brutal pass**: only when the polite pass found nothing and `destructiveGraves` is on (default off). The checker `BRUTAL` (line 73-78).
3. Otherwise no location: the grave is not placed (see "No place found").

Search (line 342-358):
- Y is first clamped into the height limits: `limitedPosY = min(max(posY, minGraveY), maxGraveY)`. The original's limits are 6 and 249; the port's are -58 and 313 (the conductor's answer). So a death below the bottom limit (in the void) starts at the bottom limit, and a death above the top limit starts at the top limit.
- The search size is `graveSpawnRange / 2` (integer division; default 10 gives 5). The cells are all (dx, dy, dz) with each of dx, dy, dz from -size to +size: 11 x 11 x 11 = 1331 cells at the default.
- Order (`SearchOrder`, `SEARCH_COMPARATOR`, line 52-65 and 431-455): by the sum |dx| + |dy| + |dz| ascending (nearest first, a diamond); ties by the largest of |dx|, |dy|, |dz| first. The list is sorted once per size and cached (`getSearchOrder`, line 80-86).
- Each cell: y = limitedPosY + dy; the cell is skipped when y is above the top limit or below the bottom limit. Else x = posX + dx, z = posZ + dz, and the checker runs on (x, y, z).
- Cells are never searched above or below the height limits: the search is a cube clipped to the limits, in the player's own dimension. No special case for other dimensions (the nether, the end): the same limits apply there (the port's limits are one set for every dimension).

`POLITE` (line 415-426, the shared checker): the cell must be loaded (`world.blockExists`, a chunk exists), the player must be allowed to mine there (`canMineBlock`, the spawn protection and claim rule), and the block there must be air or replaceable (`isReplaceable`). Port: air or the engine's `canBeReplaced` (air, grass, water, snow layers; `block_state_replaceable`). Water is therefore a place: the grave replaces the water. Lava is a place too: 1.7.10's liquid materials are replaceable, and the engine's `replaceable` says so as well (seen in the game).

`BRUTAL` (line 73-78): the cell must be loaded and mineable, the block's hardness must be 0 or more (`getBlockHardness >= 0`: bedrock, hardness -1, is excluded, air at 0 is in), and there must be no tile entity at the cell (chests, furnaces, other mods' machines are excluded). Then the cell is replaced: what was there is not dropped (liquids and plants are removed as they are). Lava's and water's hardness are not checked here; the port reads them from the engine's block table.

"Void": a death below the bottom limit is searched from the bottom limit upward only (the cube's bottom is clamped to it, see above); cells below it are never chosen.

## Placement at the place (`trySpawnGrave`, `tryPlaceGrave`, `backupGrave`; line 311-379)

1. The `GraveSpawnEvent` (API, not ported) gives the default: the found location (or none). Its default is "no cancel". Port: the same.
2. No location: no grave (see "No place found").
3. Base (`graveBase`, default true): when `canSpawnBase` is true for the cell one below (y - 1: loaded, air, mineable by the player), the cell one below is set to dirt (`Blocks.dirt`, no flags). So the grave stands on dirt, and its `onSoil` is true.
4. The grave: `setBlock(grave, meta 0, flags 3)` at the location. If the tile entity is there: (a) if `backupGraves` (default true): the `grave` backup file is written first (a copy of the loot, see the store section; `Placed` true; `GraveLocation` = the cell); (b) the username is set to the player's name; (c) the loot is set into the grave (`setLoot`, a copy); (d) the death message is set (the cause and the day, below). Returns true.
5. The tile entity missing: a warning and false. The port then removes the bare block it just set (back to air), so no grave without its contents is left; the stacks and the used grave item drop as in "No place found" (path E). The original leaves the bare block (not checked what it does).

The death message (`GraveCallable` constructor, line 250-252): the lang key `openblocks.misc.grave_msg` with the death cause (the player's last damage message component) and the day: the world time in days, `world.getTotalWorldTime / 24000` (`func_82737_E`: it does not jump back with `/time set`) formatted "%.1f", white, bold. The lang text is not checked (base). Port: the same two values; the text comes from the port's lang entry copied by `base-content`.

The username (grave name) is the player's name (`gravestoneText`), or the event's override (API, not ported).

## No place found, or the placing fails

When `trySpawnGrave` returns false (no location, the event cancelled, or the tile entity missing), `run()` (line 382-408) does:
1. If `backupGraves`: a fresh copy of the loot into a `grave` file with `Placed` false (no `GraveLocation`).
2. Every loot stack (the `EntityItem`s of the loot list, not copies) and, when one was consumed (`requiresGraveInInv`), the used grave block item are spawned into the world at the death spot: `world.spawnEntityInWorld`.

So with the backup on, the stacks are in the world and, as copies, in the file. With it off, the world only. The port never loses a stack: nothing here depends on a weak reference (path J).

## What stops a grave (every early exit, in order)

`onPlayerDrops`, line 93-165. Each exit leaves the drops to vanilla unless stated.

| # | Condition | Result |
|---|---|---|
| 1 | Client side | Nothing (the event runs on the server) |
| 2 | Grave block not registered (`OpenBlocks.Blocks.grave == null`) | Nothing; vanilla drops |
| 3 | Fake player (`FakePlayer`) | Nothing; vanilla drops |
| 4 | Drops event cancelled (`event.isCanceled()`) | Nothing; warning; vanilla drops |
| 5 | No drops (`drops` empty) | Nothing |
| 6 | Game rule `keepInventory` on (`gameRules.getGameRuleBooleanValue("keepInventory")`) | Nothing; vanilla keeps the inventory. The death dump still runs (it is not gated by the rule) |
| 7 | Game rule `openblocks:spawn_graves` off | Nothing; vanilla drops. The death dump still runs |
| 8 | `GraveDropsEvent` (API) cancelled | Nothing; warning; vanilla drops |
| 9 | Stacks left in the store list after the event: none | No grave (`graveLoot` empty); the DROP stacks drop as vanilla |
| 10 | `requiresGraveInInv` on, the player not in creative, and no grave block item in the drops | **No grave. The store-list stacks drop as they would without the mod** (the original deleted them; fixed) |
| 11 | `requiresGraveInInv` on and a grave block item found | One grave block item is removed (from the store list first, then the drops); the grave goes ahead |
| 12 | All the checks pass | The grave callback is scheduled for the next tick (line 156) |

`requiresGraveInInv` (default false): the grave item is only "consumed" when the rule is on; in creative mode the rule is skipped (`player.capabilities.isCreativeMode`).

`GraveDropsEvent` default (no listener, the port's rule): every stack is `STORE`. The API's `DELETE` (the stack is gone) and `DROP` (the stack is dropped as vanilla) are other mods' tools and are not ported.

Game rules: `keepInventory` is the vanilla rule (`minecraft:keep_inventory` in the engine; `level_game_rule`). `openblocks:spawn_graves` is the mod's rule: declared and set to true on each world load when it is not set (`GameRuleManager`, base owns the declaration; port: `game_rule_bool` with default true). Read here: `level_game_rule_bool`.

## Every stack: where it ends up (each path)

Notation: "grave" = the grave's inventory; "world" = item entities in the world; "file" = a store file (a copy, see the store section). Each path below gives every stack exactly one live place (grave, world or player). A file is a copy by design and is a record, never a live place.

| Path | Where each stack ends up (once each) | Copies left in files | Port rule |
|---|---|---|---|
| A. Death, grave placed (default settings) | grave: each loot stack once; the store-list stacks are not spawned (the loot copies are the grave's). The grave item is consumed only under `requiresGraveInInv` | `death` file (dump, main 36); `grave` file (Placed true) | records |
| B. Death, grave placed, backup off | grave, as A | `death` file only | records |
| C. No place found, backup on | world: each loot stack once, at the death spot; the consumed grave item too, if one was consumed | `grave` file (Placed false) | records |
| D. No place found, backup off | world: as C | none | as C |
| E. Placing fails after the block is set (tile entity missing) | world: as C; the bare block is removed (air), so nothing stays in it | `grave` file as C | as C |
| F. Early exits 2 to 8, keepInventory, gamerule off, fake player | world once (vanilla drop); with keepInventory the player keeps them, as vanilla | `death` file if dumpStiffsStuff (not for fake players) | vanilla |
| G. requiresGraveInInv, no grave item (exit 10) | world once, at the death spot, as vanilla drops would give them (no grave is made) | `death` file | fixed: no stack lost (the original deleted them) |
| H. requiresGraveInInv, grave item found, placed | grave: as A; one grave block item removed (consumed, not returned) | as A | the grave item is the cost of the rule |
| I. As H, but no place is found or the placing fails | world: the loot and the consumed grave item, at the death spot (path C) | `grave` file as C | fixed: the grave item drops too (the original lost both) |
| J. The placing callback runs later | the callback holds its own stacks and death position (no weak references); it places the grave (A or H) or drops them (C or I). Nothing is discarded | as the path it takes | fixed (the original lost them when the player or world was gone) |
| J2. The server stops between the death and the placing | the queue is emptied before the last save: A or C | as the path it takes | fixed (the original lost them) |
| K. Creative placer puts a grave down (`onBlockPlacedBy`) | grave holds a copy of the placer's 36 main stacks; the placer keeps theirs (a copy by design) | none | kept (O2) |
| L. Break the grave (owner, another player, explosion or any removal) | world: the inventory, each stack once (via `OpenBlock`); the block item: none | none | the same for every breaker |
| M. Shovel rob (`robGrave`) | world: every stack once; the grave is left empty | none | once |
| N. `/ob_inventory restore` into a player | each file stack goes into its slot; the stack that was in that slot moves to the player's first free main slot, or drops at the player's feet when none is free. Nothing is overwritten or lost | the file stays (its stacks are copies) | fixed (the original overwrote the slot); copy by design (O1) |
| O. `/ob_inventory spawn` | world: each spawned stack once, at the sender's block position; the file stays | the file stays (copies) | copy by design (O1) |
| P. `/ob_inventory store` | file: a copy of the player's 36 main stacks; the player keeps them | the file (a snapshot) | a snapshot |

Store files of a player (`death`, `command`) hold the armour too: `storeInventory` copies the whole `InventoryPlayer`, whose size is 40 (36 main slots and 4 of armour; `PlayerInventoryStore.java` 77-88, 121-130), and `restore` puts back every slot (258-). Where this part says "36 main stacks" of such a file, read 40.

## The store on disk (`PlayerInventoryStore`)

**When written**:
- `death`: on the player's death, in the death dump (step 1 above; every death of a real player when `dumpStiffsStuff` is on, default true, even with keepInventory and grave off).
- `grave`: in `tryPlaceGrave` (the grave is placed; `backupGraves` on, default true), or in `run()` when no grave is placed (`backupGraves` on).
- `command`: on `/ob_inventory store`.

**File name**: `inventory-<player>-<yyyy-MM-dd_HH.mm.ss>-<type>-<n>` plus `.dat` (`getNewDumpFile`, line 58-71). `<player>` is the player's name with each character that is not `A-Z a-z 0-9 _ -` replaced by `_` (`SAFE_CHARS`, applied in `storeInventory`). The date is the server's local time (`SimpleDateFormat`, the default zone; not checked whether the server uses UTC). `<type>` is `death`, `grave` or `command`. `<n>` starts at 0 and counts up until the name is free (a second death in the same second gets `-1`). The folder is the save's data folder (the world's map storage; the `.dat` suffix is the vanilla map-file rule, not checked further). Port: `world_data_files` (`horizon-mod-data/openblocks/`, copied and deleted with the save), the same names; the folder is the port's choice.

**Contents** (gzipped NBT, `CompressedStreamTools`):
- `Inventory`: the 36 main stacks, by slot (the grave's loot for `grave` files, a copy of the 36 main slots for the others). Null slots are not written.
- `Created`: a long, milliseconds since the epoch. `Type`: the type string.
- `PlayerName`, `PlayerUUID` (the UUID as text) for every file.
- `Location` (`death` and `command` files): the player's position as three doubles (`TagUtils.store`).
- `SubInventories`: a compound; for other mods' sub-inventories, from the `InventoryEvent.Store` event (API, not ported: the port writes an empty compound). `grave` files have no `SubInventories`.
- `grave` files: `PlayerLocation` (the position as ints, `TagUtils.store` of ints), `Placed` (boolean), and `GraveLocation` (the grave's cell, ints) only when placed.

**Reading** (`loadInventories`, line 234-250; `loadInventoryTag`, line 192-207): the file is `inventory-` + the id with `inventory-` and `.dat` removed (`stripFilename`, case-insensitive). A missing or unreadable file gives a warning and no data. A file with no `Inventory` tag gives no main inventory (the restore then reports success with nothing restored: kept as the original; the port reports it).

**Listing** (`getMatchedDumps`, line 209-227): the names of the files in the folder that start with the typed text (with `inventory-` added when missing; the match is case-sensitive, the `inventory-` check is not). The name shown is the file name without `inventory-` and without the last 4 characters (`.dat`).

## `/ob_inventory` (`CommandInventory`)

- Name `ob_inventory`, no aliases. Usage (the text the command gives): `ob_inventory store <player> OR ob_inventory restore <player> <file without 'inventory-' and '.dat'> OR ob_inventory spawn <file without 'inventory-' and '.dat'> [<sub_inventory OR 'main'>, [<index of item>]]`.
- **Who may use it**: `canCommandSenderUseCommand(4, "ob_inventory")`: permission level 4 (the op level 4, and the console). Port: `register_commands` with the usage and level 4 (`Command::op`), `run_mod_command` to run it.
- Arguments (`args` includes the sub-command word): wrong counts give a syntax error (the usage).

| Sub-command | Args | What it does | Replies (lang keys) |
|---|---|---|---|
| `store <player>` | exactly 2 | The player's 36 main stacks to a `command` file (a copy; the player keeps them) | `openblocks.misc.stored_inventory` with the absolute path; on failure `openblocks.misc.cant_store` with the name |
| `restore <player> <file>` | exactly 3 | The file's 36 main stacks into the player's main slots 0-35 by index. Each restored stack goes into its slot; the stack that was there goes to the player's first free main slot, or drops at the player's feet when none is free (nothing is overwritten). The sub-inventories `Load` event (API, none here). Returns "restored" even when the file has no main inventory (kept from the original) | `openblocks.misc.restored_inventory` with the name; on failure (no player, no file, unreadable, or exception) `openblocks.misc.cant_restore_player` with the name |
| `spawn <file> [target] [index]` | 2 to 4 (the sub-command word included in the count: `spawn` plus 1 to 3) | Loads the file. `target` is `main` (the default) or a sub-inventory key. `index` is a slot number; with it, only that slot's stack is dropped, else every stack of the target. Each stack is dropped in the world at the sender's block position (`BlockUtils.dropItemStackInWorld`). No success message | errors: `openblocks.misc.cant_restore_inventory` (no file, or no main inventory), `openblocks.misc.invalid_sub_inventory` (no such key), `openblocks.misc.invalid_index` (not a number), `openblocks.misc.empty_slot` (the slot is empty) |

- Player argument: `CommandUtils.getPlayer` (the named player must be online; the exact error text is not checked).
- `spawn`'s index: a negative or too-large index is not checked in the original (an uncaught array error on the main inventory: the port returns the empty-slot error instead).
- Tab completion (line 172-216): arg 1 completes the sub-commands (`store`, `restore`, `spawn`); for `store` and `restore`, arg 2 completes player names; `restore` arg 3 completes the store files; `spawn` arg 2 completes the store files, and arg 3 completes `main` plus the file's sub-inventory keys.
- Usernames (`isUsernameIndex`, line 218-220): argument index 1 is a player name for every sub-command except `spawn`.
- Copies (O1, decided): `restore` and `spawn` leave the file as it is, so a second `spawn` gives the same stacks again, as an operator's command does (like `/give`); a second `restore` changes nothing. `store` is a snapshot.

## Port rules (decided; the conductor's answers below)

- **Every stack has one live place (policy 1)**: after a death each stack is in exactly one of the grave, the world or the player (the table above). Paths G, I, J and the displaced stacks of N are fixed: nothing is lost, nothing is doubled.
- **The newest 2048 store files are kept (user's decision, 2026-12-30)**: the original keeps all, but the engine gives a mod 4096 files in a world and the maps need room. Older ones are deleted (`KEPT` in `src/death/store.rs`).
- **Store files are copies (O1, decided)**: `restore` and `spawn` read a file and leave it. A second `spawn` gives the stacks again; a second `restore` changes nothing, because a stack that still lies in its slot as saved stays there (`PlayerInventoryStore` 264-267 sets the same slots). `store` takes a snapshot. A file is never a live place.
- **Creative grave (O2, decided)**: the grave made by a creative placer holds a copy of the placer's main inventory, as in the original.
- **Skeletons**: the 5-mob cap counts hostile mobs and bats (port cap, above).
- **Death dump and grave backup are records** (not spawned, not restorable as live items on their own).
- **Owned data**: the placing callback holds its stacks and the death position itself; it never uses a weak reference.

## Hooks (for the engine)

Feature names from `make hook-find` (the rule: engine features already found are not gaps).

- Death dump: `living_death` (the death before the drops; read the player's main stacks, write `world_data_files`).
- Drops: `living_drops` (server cancel: the whole drop list, nothing spawned until it returns; the grave takes the store list, the rest are the drops).
- Next-tick callback: `server_tick` (listen): a queue of the placements, run at the next tick (the port's delayed action; the engine has no delayed-callback hook: `delayed` finds nothing, so the queue is the port's own).
- Store: `world_data_files`, `world_dir` (the folder), `player_inventory` (read the 36 main stacks).
- Game rules: `level_game_rule` (`keep_inventory`), `game_rule_bool` (declare `openblocks:spawn_graves`, default true), `level_game_rule_bool` (read it).
- Grave placement: `set_placed_by`, `neighbor_changed`, `block_entity`, `block_entity_tick` (skeletons), `block_state_replaceable` (polite test), `chunk_loaded` (blockExists), `player_is_creative`, `player_is_fake`.
- Break and rob: `block_drops` (server cancel), `drop_at` (host: a stack at a block's middle), `use_without_item` (the message), `use_item_on_block` (the shovel rob), `level_set_weather` (the curse), `play_level_sound_at_position` (the rob sound), `block_entity_data` (save).
- Spawns: `level_spawn_entity` (skeleton, bat, item entities), `item_spawn` (listen).
- Explosion: `block_state_explosion_resistance` (2000).
- Drawing: `block_entity_submit` with `BlockEntityDrawContext` (`model_part`, `kept_model`, `rotate_about`, `text`).
- Restore: `player_set_inventory_slot`, `player_inventory_slots`. Chat to one player: `rekkit_hooks::game::Game::native_chat`.
- Command: `register_commands`, `run_mod_command`, `player_command`, `console_command` (the sender).

## Gaps for the engine (follow-ups)

None left for this part. The four gaps the outline first listed are answered by the conductor and by engine features: the grave's name text is `BlockEntityDrawContext::text`; a player's slot is `player_set_inventory_slot` and `player_inventory_slots`; a line to one player is `rekkit_hooks::game::Game::native_chat`; the shovel is the item tag `minecraft:shovels`. A hook that is not in the engine when a ticket is built is a follow-up then, not now.

## Mod-level notes

- The grave has no recipe: `Config.java` has no reference to the grave (`java-find` of `grave` names no Config line). It comes from death, the creative tab and `/give`-style commands only.
- Creative tab: the grave is in `tabOpenBlocks` (base's list).

## For base

What base's shared files must carry (read by `base-content` and `base-textures`):

- Display names (en_us): the block `grave` (the lang key `tile.openblocks:grave` or the block's name in the jar: not checked, copy the original's).
- Lang texts of the messages this group sends (not checked; copy the original's lang file): `openblocks.misc.grave_msg` (the death message, with the cause and the day), `openblocks.misc.stored_inventory`, `openblocks.misc.cant_store`, `openblocks.misc.restored_inventory`, `openblocks.misc.cant_restore_player`, `openblocks.misc.cant_restore_inventory`, `openblocks.misc.invalid_sub_inventory`, `openblocks.misc.invalid_index`, `openblocks.misc.empty_slot`.
- Textures (asset map, jar names not checked): `assets/openblocks/textures/models/grave.png` (texture size 128 x 32, the model's texture).
- Sounds: `openblocks:grave.rob` (the rob sound; the sound file is in the jar, name not checked).
- Tags: the item tag `minecraft:shovels` (base's tag file, for the shovel test). Not in any ticket of this group.
- Game rule: `openblocks:spawn_graves` declared with default true (base owns the declaration; `GameRuleManager`, line 7-23).
- Creative tab: the grave block item, placed in `tabOpenBlocks` in base's order.
- Config table: the death keys are in base's table already (rows `debug/gravesDebug` to `graves/requiresGraveInInv`, `graves/canSpawnBase`, `graves/minimalPosY`, `graves/maximalPosY`, and `additional/dumpDeadPlayersInventories`). Nothing to add.

## Conductor's answers (decided 2026-12-29; the text above applies them)

- O1: the store on disk is a backup for operators. `/ob_inventory restore` and `spawn` make copies and leave the file, as in the original (an operator's command, like /give). `restore` puts what lay in a slot back into the inventory or drops it at the player: nothing is overwritten and lost.
- O2: a grave placed in creative mode holds a copy of the placer's main inventory, as in the original.
- `requiresGraveInInv` on and no grave carried: the items drop as they would without the mod (the original deletes them; policy: fixed).
- The grave is placed in the same server tick or the next with owned data, never by a weak reference; no place found, or the placing fails: every stack drops where the player died, the used grave item too.
- Engine: text on a block entity is `BlockEntityDrawContext::text`; a player's slot is `player_set_inventory_slot`, `player_inventory_slots`; a line to one player is `rekkit_hooks::game::Game::native_chat`, a command answers through its own source; a shovel is the item tag `minecraft:shovels`.
- Heights: `minimalPosY` 6 and `maximalPosY` 249 were chosen for a world from 0 to 255. The port's defaults are the same distances from today's bottom and top: -58 and 313. The limits apply in every dimension.

### decor

# OpenBlocks: group `decor` (part decor)

Four blocks (flag, sky, trophy, donation station), their block entities, renderers, one GUI, one container, the trophy behaviours and the trophy drop rule. No own registered items: each block's item form is its block item (`ItemFlagBlock`, `ItemSkyBlock`, `ItemTrophyBlock`; the donation station uses the default item block). Source: OpenBlocks 1.7.10-1.6. Java paths are under `assets/decompiled/OpenBlocks-1.7.10-1.6/openblocks/`. Registry in `OpenBlocks.java`: donationStation 513-514, sky 527-534, flag 471-472, trophy 475-476. Recipes in `Config.java`: flag 422-426, trophy none (creative only; `Config.java` 434-436 registers the drop handler), sky 602-611, donation station 561-568. Vanilla names: `planning/mods/openblocks.names.md`.

Port ids (base's list, `openblocks.parts/base.md`): `flag`, `sky`, `trophy`, `donation_station`. Original names `donationStation` and the others as in the registry.

Colour and variant items (decision 6): flag keeps its 16 colours as block state, trophy keeps its 25 kinds as a component, sky keeps normal and inverted as state. One id each; the item list shows every trophy and both skies, but one flag (see each block).

Not checked in this part: display names (the jar's `en_US.lang`, base copies them), the mob skins' texture file names of the 25 trophies (vanilla mob textures; the trophy tickets find them), the GUI texture file, the fog colour's value at run time.

### flag
- Class `BlockFlag` (extends `OpenBlock`), tile entity `TileEntityFlag` (extends `SyncedTileEntity`, no tick: `canUpdate` false), item `ItemFlagBlock` (extends `ItemOpenBlock`). Registry `flag`, textureName `[none]`; the block's icon is vanilla `planks_oak` (`func_149651_a`).
- Material circuits (`field_151594_q`). Not opaque (`func_149662_c` false); never a strong power source (`func_149747_d` false). No collision (`func_149668_a` null). Render mode TESR only: no block model, the tile entity draws it.
- Rotation: six directions (`SIX_DIRECTIONS`), placed on a surface (`SURFACE`), not rotatable with the tool. Inventory orientation XN_YN.
- Shape (`func_149719_a`, from the tile entity's orientation, the face it stands on: `down()`): standing (on the floor, `DOWN`): a 2/16 x 1 x 2/16 post in the centre (`setupDimensionsFromCenter` takes half sizes). On a north/south wall: 2/16 wide in x, 10/16 deep in z. On an east/west wall: 10/16 wide in x, 2/16 deep in z.
- Placement (`canPlaceBlock` / `checkBlock`): orientation XN_YN never. XP_YP needs a fence (`field_150422_aJ`) below, or another flag below that is standing. Every other orientation needs the block on the `down()` face to be solid (`isNeighborBlockSolid`).
- Neighbour update (`func_149695_a`, server): if `checkBlock` fails, the flag breaks and drops (`func_147480_a(..., true)`).
- Tile entity state: `angle` (synced float, the flag's turn in degrees), `colorIndex` (synced byte, `colorIndex & 15` picks the colour).
  - On placement (`onBlockPlacedBy`): colour = the stack's metadata & 15. Angle: `-rotation(side.opposite)` of the clicked face, so 90 on a top face (down gives -90). The player's yaw is only for a flag hanging from a ceiling, which `checkBlock` refuses, so it never happens; a player turns a standing flag by clicking it.
  - Right click on a standing flag, not sneaking, server side: angle += 10.0 degrees, sync, and the click returns false (nothing else runs). Sneaking, or any other flag, returns true.
  - Angle has no wrap in the original (a float that grows by 10 each click). Kept.
- Item `ItemFlagBlock`: use on a block while sneaking does not place (returns false). Use in the air cycles the colour: metadata = (metadata + 1) % 16 (returns a copy). 16 colours, one of them in the item list (no list of its own in BlockFlag, ItemFlagBlock or their parents).
- Colours (`BlockFlag.COLORS`, index = colour, RGB as the original gives): 0 (20,198,0), 1 (41,50,156), 2 (221,0,0), 3 (255,174,201), 4 (185,122,87), 5 (181,230,29), 6 (0,162,232), 7 (128,0,64), 8 (255,242,0), 9 (255,127,39), 10 (255,45,45), 11 (255,23,151), 12 (195,195,195), 13 (163,73,164), 14 (0,0,0), 15 (255,255,255). Names: not in the Java; the port's lang keys come from the jar (base).
- Render (`TileEntityFlagRenderer`): translate to the block centre, rotate by -angle around y. If not standing: rotate 45 degrees around x and translate (0, -0.2, -0.7). Pole: `ModelFlag`, one box 1 x 16 x 1 pixels (1/16 block wide, 1 block tall), texture `textures/models/flagpole.png`. Cloth: one quad 1 x 1 block, double sided (the front and the back, the back at z -0.001), texture `textures/models/flag.png`, tinted with the colour (`glColor3ub` r,g,b).
- Recipe (Config.java 422-426): shaped, 3 flags from `scc` / `sc ` / `s  `: `c` = carpet, any colour (shaped: any metadata, `field_150404_cg`), `s` = `c:rods/wooden` (`stickWood`).
- Settings: none.

### sky
- Class `BlockSky` (extends `OpenBlock`), tile entity `TileEntitySky` (extends `OpenTileEntity`, no tick), item `ItemSkyBlock` (extends `ItemBlock`, `setHasSubtypes`; `getMetadata` = damage). Registry `sky`, textureName `sky_inactive`, unlocalized `sky.normal`.
- Material iron (`field_151573_f`). Metadata bit 0 = inverted (`isInverted`), bit 1 = powered (a redstone signal reached it: the scheduled tick writes it). Item metadata 0 = normal, 1 = inverted; the inverted stack's tooltip adds `openblocks.misc.inverted` (`ItemSkyBlock.addInformation`).
- Active = powered XOR inverted (`isActive`). Active sky is see-through: no model, and no selection outline (`func_149633_g`, the client's outline box, is a zero box). It stays solid: the collision box (`func_149668_a`) and the crosshair's ray are not overridden. Inactive: an ordinary cube (`BlockSkyRenderer`: the standard block draw, only when not active).
- Power (`func_149695_a`, neighbour update, server): if the block's powered state (`hasNeighborSignal`, the powered bit, value 2) differs from the powered bit of the stored state, it schedules a tick 1 tick later. The tick (`func_149674_a`) writes powered | inverted with flags 3 (no other effect). So one redstone signal turns the block active (or inactive when inverted), and the state follows the signal with one tick of delay.
- Map colour (`func_149635_D`): the client's fog colour (`RenderUtils.getFogColor`). Not checked in the engine: see open questions.
- Tile entity: `shouldRenderInPass` for both passes; render distance 65536 (always drawn); no tick.
- Renderer, active (`TileEntitySkyRenderer`): when active, draws a cube the size of the block in the fog colour, and cuts a stencil hole in the world with the stencil bit it allocates from a pool (`StencilSkyRenderer` then draws the sky behind it, once per frame, with the fog set up at -1). The hole lets the sky show through the block. Port: no gap. A mod pipeline with `writes_depth()` and nothing visible (alpha 0), its quads drawn at `RenderLevelStage::AfterSky` (names.md facts): the world behind it fails the depth test and the sky shows through. Its drawing is ticket `decor-sky-draw`.
- Item variants: normal (meta 0) and inverted (meta 1); the creative list shows both (`ItemSkyBlock.getSubItems`).
- Recipes (Config.java 602-611):
  - normal x6: shaped `geg` / `gsg` / `geg`: `g` = `c:glass/colorless` (`blockGlassColorless`), `e` = `minecraft:ender_eye` (`field_151061_bv`), `s` = `minecraft:end_stone` (`field_150377_bs`).
  - flip: shapeless, normal + `minecraft:redstone_torch` gives inverted, and inverted + redstone torch gives normal (two recipes, shapeless on metadata: normal is metadata 0, inverted metadata 1, as in the Java's own use of the stacks).
- Settings: none.

### trophy
- Class `BlockTrophy` (extends `OpenBlock`), tile entity `TileEntityTrophy` (extends `SyncedTileEntity`, ticks on the server), item `ItemTrophyBlock` (extends `ItemOpenBlock`), handler `TrophyHandler` (the drop rule, event bus), behaviours in `openblocks.trophy.*`. Registry `trophy`, no textureName set (the block's icon is not checked).
- Material rock (`field_151576_e`). Not opaque. Collision box 0.2..0.8 x, 0..0.8 y, 0.2..0.8 z. Selection box the same, up to y 1.0. Rotation: four directions. Render mode BOTH (block plus tile entity draw).
- No recipe. Creative only (its item is given by the creative list: `ItemTrophyBlock.getSubItems` gives one stack per trophy, all 25). Drops are the only source: the drop rule below.
- Tile entity state: `trophyIndex` (synced enum, saved as an int, its place in the list of kinds from Wolf 0 to Pig 24; default `PigZombie`, 5), `cooldown` (int, saved in NBT as `cooldown`).
  - Placement (`onBlockPlacedBy`): the trophy is read from the stack's NBT `entity` (name of the enum); cooldown is read from the stack's NBT `cooldown` if present.
  - Tick (server, every tick): run the trophy's tick behaviour (none of the 25 has one), then cooldown -= 1 while > 0.
  - Click (`onBlockActivated`, server): play the mob's living sound at the block (`playSound`, only for living mobs), then if cooldown <= 0: cooldown = the behaviour's return value (0 when it returns nothing). Returns true, so the click is used by the block.
  - Harvest (`suppressNormalHarvestDrops` true): drops the trophy item with the current cooldown written into its NBT. Pick block gives the trophy item. So a trophy keeps its cooldown when it is picked up and placed again (the classic behaviour, not a dupe: the item comes back once).
- Item (`ItemTrophyBlock`): the stack holds NBT `entity` = trophy name. Display name: `entity.<Trophy>.name` inside the item's name key `…entity.name` (base's lang).
- Renderer (`TileEntityTrophyRenderer`): if a trophy is set, draws the mob's own model at the block centre: translate y + vertical offset + 0.2, turn by the facing angle, scale by the trophy's scale, then the mob's renderer is called on a dummy entity of that type (the mob's skin and model come from the mob). Item renderer (`ItemRendererTrophy`): draws the block in the inventory (`getInventoryRenderMetadata(0)`), then the trophy model at (0, -0.5, 0) turned 270 degrees; in hand the item is moved to (0.5, 0.7, 0.5) first.
- Port: the engine bakes the vanilla mobs' own model layers (`bake_layer`) and draws them with `model_part`, so no boxes were written. Items show model files, which a test writes from the same drawing (`hooks/src/decor/trophy_item_models.rs`). The rest of this line is the older plan: boxes drawn by `block_entity_submit` with `model` (`BlockEntityDrawContext`, one standalone model per kind; `rekkit_hooks::model_box` turns the boxes into quads). Per trophy: the scale and offset of the table below. Five ticket groups of five mobs write the boxes.

Table of the 25 trophies (name, scale, vertical offset, behaviour, cooldown ticks returned on a click):

| Trophy | Scale | Y offset | Click behaviour | Cooldown |
|---|---|---|---|---|
| Wolf | 0.4 | 0 | none | 0 |
| Chicken | 0.4 | 0 | drops one egg (`field_151110_aK`), sound `mob.chicken.plop` | 10000 |
| Cow | 0.4 | 0 | drops one leather (`field_151116_aA`) | 20000 |
| Creeper | 0.4 | 0 | explosion, power 2.0, at the block, the player as source | 0 |
| Skeleton | 0.4 | 0 | an arrow (damage 0.1) from the block's top (y+1) upward at speed 1.0 (40 is only the upward part of its direction, beside random -5..+4 in x and z, `nextInt(10) - 5`; spread 6), sound `random.bow` | 0 |
| PigZombie | 0.4 | 0 | drops one gold nugget (`field_151074_bl`) | 20000 |
| Bat | 1.0 | -0.3 | none | 0 |
| Zombie | 0.4 | 0 | none | 0 |
| Witch | 0.35 | 0 | the player gets blindness (`field_76440_q`, id 15) for 70 ticks at amplifier 1; chat line `openblocks.misc.get_witched` | 0 |
| Villager | 0.4 | 0 | none | 0 |
| Ozelot | 0.4 | 0 | none (the mob is made tamed when the dummy is created) | 0 |
| Sheep | 0.4 | 0 | none | 0 |
| Blaze | 0.4 | 0 | the player is set on fire for 4 seconds | 0 |
| Silverfish | 0.4 | 0 | none | 0 |
| Spider | 0.4 | 0 | none | 0 |
| CaveSpider | 0.4 | 0 | the player gets poison (`field_76436_u`, id 19) for 200 ticks at amplifier 3 | 0 |
| Slime | 0.6 | 0 | none (the dummy is size 1) | 0 |
| Ghast | 0.1 | 0.3 | none | 0 |
| Enderman | 0.3 | 0 | an ender pearl owned by the player, from the block centre, with random x and z velocity (gaussian), up 1.0 | 10 |
| LavaSlime | 0.6 | 0 | none (the dummy is size 1) | 0 |
| Squid | 0.3 | 0.5 | at the player's head cell (floor of y + 1), water is placed if that cell is air; in the Nether (`field_76575_d`) it plays `random.fizz` instead | 10 |
| MushroomCow | 0.4 | 0 | brown mushroom (`field_150338_P`) placed in each of the 9 cells of the 3 x 3 square at the block's own level, where the cell is air and the mushroom can stay | 100 |
| VillagerGolem | 0.3 | 0 | none | 0 |
| SnowMan | 0.4 | 0 | snow layers (`field_150431_aC`) with a random metadata 0..3 in each of the 9 cells of the 3 x 3 square where the cell is air and the snow can stay | 10 |
| Pig | 0.4 | 0 | drops one porkchop (`field_151147_al`) | 20000 |

- Default scale 0.4 and offset 0 where the table says so. The skeleton, creeper, witch, blaze, cave spider and squid rows are the click effects; nothing else runs on a tick.
- Mushroom cells: 3 x 3 square, height as the block. Snow: 3 x 3 square, height as the block. Both bounded (9 cells).

### trophy drop rule (`TrophyHandler`)
- On a living entity's drops (`LivingDropsEvent`, server): only when the entity was recently hit by a player (`recentlyHit`) and the world's `doMobLoot` game rule is on.
- Chance: the formula `Config.trophyDropChanceFormula` (default below) gives a result; a trophy drops when the result is above 0. Symbols: `looting` (the looting level), `chance` (= `trophyDropChance`, default 0.001), `specialDrop` (not used by the default).
- Default formula as plain arithmetic: with `bias` = rand / 4 (uniform 0..0.25) and `selection` = rand (uniform 0..1), a trophy drops when `(looting + bias) * 0.001 - selection > 0`. Its chance: `(looting + 0.125) * 0.001`, because `bias` averages 0.125 (exact while the value stays under 1; for looting 0 it is 0.000125, for looting 3 it is 0.003125).
- The drop: the mob's trophy stack (its name in the 25 table), an item entity with pickup delay 10, added to the event's drops. Only mobs whose entity name is one of the 25 get a trophy (`TYPES` keyed by enum name, which is the entity name).
- Fallback: the formula evaluator's failure case uses the same arithmetic with Java randoms; the port uses the engine's random.

### donation_station
- Class `BlockDonationStation` (extends `OpenBlock`), tile entity `TileEntityDonationStation` (extends `OpenTileEntity`, `IHasGui`, `IInventoryProvider`), container `ContainerDonationStation`, screen `GuiDonationStation` (176 x 172, title key `openblocks.gui.donationstation`), renderer `TileEntityDonationStationRenderer`. Registry `donationStation` (port id `donation_station`), textureName `donationstation`.
- Material rock (`field_151576_e`). Not opaque. Rotation: four directions. Selection box 0.2..0.8 x, 0.25..0.85 y, 0.2..0.8 z. Render mode TESR only: the block has no model of its own, the piggy is the drawing.
- Tile entity: one input slot (`Slots.input`), inventory name `donationstation`, saved and loaded in NBT. `canOpenGui` always true. No tick.
- Container: one slot at (30, 30) for the input; the player's inventory at y 90.
- Renderer: `ModelPiggy` (64 x 64, texture `textures/models/piggy.png`, the standing piggy of the block). Translate to (x + 0.5, y + 1.0, z + 0.5), turn 180 degrees around x, then turn by minus the facing angle around y. Piggy boxes (1/16 block per pixel, pivots in pixels): body 10 x 10 x 11 at (-5, 2, -5); head 7 x 7 x 3 at (-3.5, -2, -3) pivot (0, 4, -5); snout 4 x 4 x 1 at (-2, 0, -4), same pivot; two ears 3 x 3 x 1 with tilts (0.436, -0.052, ±0.611) at pivot (0, 4, -5); four legs 3 x 5 x 3 with pivots (-3, 11, 3), (-3, 11, -3), (3, 11, -3), (3, 11, 3) and tilts (0, 0, 0.122), (0, 0, 0.122), (0, 0, -0.227), (0, 0, -0.175); tail 1 x 3 x 2 pivot (0, 1, 5), turn (0, 0.262, 0.227).
- GUI (`GuiDonationStation`): label with the mod name at (55, 31), width 100; authors label at (55, 42), width 200, scale 0.5, joined with `,`; a button at (31, 60), 115 x 13, text `Donate to the author`. Each frame: with an item in the slot, the mod name is the item's mod (its id's namespace, `ModIdentifier`), or `Vanilla / Unknown` when there is none; the authors come from the mod's metadata; with no item, all three are empty and the button is off. The button's click opens the mod's donation address (`DonationUrlManager`, through `Desktop.browse` or the confirm screen).
- Port: the donation station opens no web address (groups decision). The screen keeps its layout: the name, the authors and the button. The button stays at (31, 60), 115 x 13, and its text says that no address is opened (decor's own lang key); clicking it does nothing. See open question 3 for the authors.
- Donation URL table (`DonationUrlManager`, 40 mod ids to addresses, plus the `donateUrl` IMC at Config 421-431): not ported.
- Recipe (Config.java 561-568): shaped, 1 donation station from `ppp` / `pcp` / `ppp`: `p` = `minecraft:porkchop` (`field_151147_al`), `c` = `c:chests/wooden` (`chestWood`).
- Loot: `loot/donationStation` (`donationStationLoot`, default false): when on, a chest entry of one station, weight 2, min 1, max 1 (Config.java 561-567; the insert is decor's own: the donation_station ticket adds the chest entry through `loot_table_load` when the setting is on).
- Settings: `loot/donationStation` is decor's own (base's table lists it under decor).

## Hooks and host calls (`make hook-find`)

| Need | Hook or host call | Blocks |
|---|---|---|
| Draw a tile entity (flag cloth and pole, piggy) | `block_entity_submit` (block_entity part, client); `model_part` and `block` (`BlockEntityDrawContext`) | flag, trophy, donation_station |
| Trophy mobs (the vanilla model layers under the block's pose) | `bake_layer`, `model_part` (host `BlockEntityDrawContext`), inside `block_entity_submit` | trophy |
| Active sky: see-through and its cube | mod pipeline with `writes_depth()` at `RenderLevelStage::AfterSky` (names.md facts) | sky |
| Draw distance of a tile entity | `block_entity_view_distance` (block_entity part, client; 64 unless answered) | sky (65536 in the original: always drawn; port answers large) |
| Right click on a block with no tool (trophy click, flag turn) | `default_block_use` (block part, server; host `player_trigger_block_use` fires it) | trophy, flag |
| Placement, the player's facing and the stored data | `set_placed_by` (block part, server); `on_block_placed_by` (item part) | flag (colour, angle), trophy (trophy name and cooldown from the stack) |
| Item-side use, colour cycle in the air, no place while sneaking | `use_item` (item part) for the flag cycle; `use_on` (item part) for sneaking | flag |
| Neighbour update, placement check, breaking when unsupported | `neighbor_changed` (block part, server) | flag, sky |
| Redstone signal reading | `level_has_neighbor_signal` (host) | sky |
| Scheduled tick (sky flip) | `tick_block` (block part, server) | sky |
| Tile entity tick (trophy cooldown and tick behaviour) | `block_entity_tick` (block_entity part, server) | trophy |
| Shape by state (flag by orientation, sky active is empty) | block shape by state (`state_for_placement` and shape of the block) | flag, sky |
| Drop on a living entity's death (trophy drop) | `living_drops` (hook server, cancel) and `entity_roll_death_loot` (host, not needed by the rule) | trophy |
| Explosion at a point (creeper trophy) | `level_explode` (host) | trophy |
| Set on fire for a player (blaze trophy) | `entity_set_remaining_fire_ticks` (host, EntitiesBackendMut) | trophy |
| Poison and blindness on a player (cave spider, witch) | `mob_effect_added` (hook, listen) observes; adding: the living host's add-effect (name not checked; simple's `addEffect` note applies) | trophy |
| Give the player an item (trophy drop from click) | `level_spawn_item` (host) for an item entity; the player pickup path is the player host (name not checked) | trophy |
| Sound at the block | `play_level_sound_at_position` (hook, may cancel) observes; playing: the level sound host (name not checked) | trophy |
| Chat line to a player (witch) | `player_hide_messages` (host, for hiding only); sending a line: not checked | trophy |
| Random ticks of a block | none needed | none |

Gaps: none. The sky's see-through is the mod pipeline at `AfterSky` (names.md facts). The skeleton's arrow and the enderman's ender pearl are `summon` with their compound (`Motion`, `Owner`), as names.md says. The trophy mobs are standalone models (`model`), not an entity draw.

## Recipes (port terms)

| Output | Config.java | Inputs |
|---|---|---|
| flag x3 | 422-426 | shaped: `c:rods/wooden` (stick), carpet any colour (`minecraft:carpets`) |
| sky normal x6 | 602-608 | shaped: `c:glass/colorless`, `minecraft:ender_eye`, `minecraft:end_stone` |
| sky inverted, sky normal (flip) | 609-610 | shapeless: normal or inverted sky (metadata 0 and 1) + `minecraft:redstone_torch` |
| donation_station x1 | 561-568 | shaped: `minecraft:porkchop` (8, edge), `c:chests/wooden` (centre) |
| trophy (25) | none | creative only, drops from mobs |

## Settings (Config.java)

| Key (category, name) | Default | Live | Used by |
|---|---|---|---|
| trophy, trophyDropChance | 0.001 (legacy) | yes | trophy drop rule |
| trophy, trophyDropChanceFormula | `let([bias=rand()/4, selection=rand()], (looting + bias) * chance - selection)` (written as Rust, decision 3) | yes | trophy drop rule |
| loot, donationStation (`donationStationLoot`) | false | no | donation_station loot (base's table) |

## For base

Shared files that base owns (the decor data tickets do not edit them):
- Display names: `flag`, `sky` (normal; inverted has its own name key `sky.normal`, the inverted variant's name not checked), `trophy` (the name of the block; the trophy stack's name is `entity.<Trophy>.name` with the 25 trophy names), `donation_station`: the original's own from the jar's `en_US.lang` (not read by this part).
- Creative tab OpenBlocks: `flag` (once; the tab icon is the flag, per base), `sky` (normal and inverted), `trophy` (all 25 trophies), `donation_station`. The trophy has no recipe, so it is in the tab as creative only.
- Trophy is missing from base's registration list (`openblocks.parts/base.md` around line 226 names the flag, sky and donation station of decor but not `trophy`): base must add it to the registration order.
- Tags: the recipes use `c:rods/wooden`, `c:glass/colorless`, `c:chests/wooden` and `minecraft:carpets`, `minecraft:porkchop`, `minecraft:redstone_torch`, `minecraft:ender_eye`, `minecraft:end_stone`. No new tag files.
- `mods/openblocks/asset-map.json`: flag textures `textures/models/flagpole.png`, `textures/models/flag.png`, block icon vanilla `planks_oak`; sky `sky_inactive`; donation station `donationstation` (block side), `textures/models/piggy.png`; trophy: the 25 mob skins (vanilla mob textures; not checked which files), the trophy block's own texture (not set in the Java, not checked); sounds `mob.chicken.plop`, `random.bow`, `random.fizz` (vanilla names) and the vanilla living sound of each mob.
- Event handler: `TrophyHandler` (the `living_drops` handler) is decor's.

## Open questions (answered by the conductor, 2026-12-29)

1. Sky: answered, no engine gap. The active sky is drawn by a mod pipeline that writes depth at `RenderLevelStage::AfterSky` (alpha 0), so the world behind it fails the depth test and the sky shows through. Ticket `decor-sky-draw`.
2. Donation station: answered. The button stays drawn at its place and size; its text says that no address is opened; clicking it does nothing (no address is ever opened).
3. Donation station authors: still open. The mod name and authors come from the item's namespace and the mod's metadata; the port has no mod metadata, so the authors line shows empty. Conductor to accept or decide.
4. Trophy arrow and ender pearl: answered, no gap. Both are spawned with `summon` (the skeleton's arrow with `Motion`, the enderman's pearl with `Owner` and `Motion`), as names.md says. Tickets `decor-trophy-behaviours-creeper-skeleton` and `decor-trophy-behaviours-enderman`.
5. Trophy mob models: answered. `make hook-find` shows no world draw of a living mob (`entity` is GUI-only). Each mob is boxes with the vanilla texture, five mobs per model ticket (`decor-trophy-models-1` to `-5`); the drawing is `decor-trophy-draw`.
6. Trophy creeper explosion: answered. The explosion breaks no blocks: the last argument of 1.7.10's `createExplosion` (`func_72876_a`) is whether blocks are destroyed, and it is false.
7. Donation station loot: answered. The setting `loot/donationStation` and its chest entry are decor's own (ticket `decor-donation_station`).

### egg

# OpenBlocks: group `egg` (part egg)

Two things: the golden egg (block `goldenegg`, its tile entity `TileEntityGoldenEgg`, drawn only by a tile entity renderer) and the mini me it hatches (entity `mini_me`, `EntityMiniMe`). The egg lifts blocks with the carried-block entity of group `crane` (`EntityBlock`, key `crane-carried-block`). Source: OpenBlocks 1.7.10-1.6 (Agrarian Skies 2 pack). Java paths are under `assets/decompiled/OpenBlocks-1.7.10-1.6/openblocks/`; the library under `assets/decompiled/OpenModsLib-1.7.10-0.10.1/openmods/`.

Registry: `OpenBlocks.java` 537-538 (`goldenegg`, tile entity `TileEntityGoldenEgg`, texture name `egg`); 239 (`ENTITY_MINIME_ID` 710); 350 (`EntityRegistry.registerModEntity(EntityMiniMe.class, "MiniMe", 710, ...)`, tracking range 64, update every 1 tick, velocity sent); 323 (`EntityMiniMe.OwnerChangeEvent` registered as a network event, replaced here by a payload). Client: `ClientProxy.java` 176 (the egg's tile entity renderer), 206-208 (the mini me renderer, bound only when the egg exists), 129 (the owner-change handler). Recipe: `Config.java` 598-599.

Overview: the egg is a block that is not opaque and draws only through its tile entity. Placed by a player, it remembers the player's profile. It then goes through its stages: four random waits (about 15 seconds in all on average), a 400-tick float during which it tries about 67 random cells in its area and lifts those the whitelist accepts, a 10-tick fall that drops the lifted blocks, and an explosion (breaking blocks around, not the lifted ones, which are already falling), and leaves a mini me: a child mob with its owner's skin that rides its owner and breaks flowers and torches.

Java files read: `TileEntityGoldenEgg.java` (32-287: fields, tick, save, the state enum), `BlockGoldenEgg.java`, `TileEntityGoldenEggRenderer.java`, `ModelEgg.java`, `EntityMiniMe.java` (48-266), `EntityMiniMeRenderer.java`, `ModelMiniMe.java`, `EntityAIPickupPlayer.java`, `EntityAIBreakBlock.java`. The library's `SyncedTileEntity.java` (23-109: the save and sync map).

### goldenegg

- Class `BlockGoldenEgg` (extends `OpenBlock`). Registry name `goldenegg`, creative tab OpenBlocks, default item block (its item is the block's item; no item class).
- Material ground (`field_151578_c`). Not opaque (`func_149662_c` false). Render mode `TESR_ONLY`: no block model; the 3-D egg is drawn by the tile entity renderer only. Hardness and step sound: not set here (OpenBlock defaults: hardness 1.0, stone sound).
- Inventory icon: the texture named `egg` (`textureName`). No item renderer is registered for it in `ClientProxy` (the 3-D egg is not drawn in the inventory: the port draws the icon only).
- Click: nothing. Neither the block nor the tile entity has an activation method. Redstone: none. Neighbour changes: none. No inventory, no energy, no fluid, no sides.
- Placed by a player (`onBlockPlacedBy`, server only): the tile entity's owner is the placer's profile. Placed by anything else: no owner (see the fallback in `goldenegg: stages`).
- Break (`onBlockBroken`, `IBreakAwareTile`): the tile entity drops its lifted blocks (`goldenegg: when it breaks, unloads or stops`). The block itself drops one `goldenegg` item (default block drop; not overridden).
- Recipe (Config.java 598-599): shaped, 9 cells `ggg / geg / ggg`, `g` = `ingotGold` (port: `c:ingots/gold`), `e` = `minecraft:egg`. One goldenegg.
- Setting: `egg/pickBlocks` (`Config.eggCanPickBlocks`, default true, group egg). Off: the float picks nothing; the stages, the rise, the fall and the hatching stay as they are. The online flag of the row: not checked.
- Saved (`func_145841_b`): `Owner` (the profile: UUID and name) when there is an owner; the stage, which `SyncedTileEntity` saves through its sync map (the stage is a synced field from `createSyncedFields`). Read (`func_145839_a`): `owner` (a name, resolved through the server's profile cache), `OwnerUUID` (a UUID string, no name), `Owner` (the compound). Not saved: `tickCounter`, the rotation and progress (client), the lifted blocks list.

### goldenegg: stages

Server side unless said. The stage is the synced enum `TileEntityGoldenEgg.State`; each tick the server runs the current stage's `onServerTick`, then `getNextState`, and moves on when it returns a state (then `onEntry` and a sync). `tickCounter` counts server ticks and is set by the stage on entry.

| stage | client spin, deg per tick (smoothed 0.9 old, 0.1 new) | client rise speed (progress per tick) | phantom and star | onEntry / per tick | leaves when |
|---|---|---|---|---|---|
| INERT | 0 | 0 | no | counts up | a try: `tickCounter % 100 == 0` and a roll below 0.8 |
| ROTATING_SLOW | 1 | 0 | no | counts up | the same try, to ROTATING_MEDIUM |
| ROTATING_MEDIUM | 10 | 0 | no | counts up | the same try, to ROTATING_FAST |
| ROTATING_FAST | 50 | 0 | no | counts up | the same try, to FLOATING |
| FLOATING | 100 | +0.0025 (progress 1.0 at 400 ticks, offset 5 blocks) | yes | entry: `tickCounter = 400`; per tick: `tickCounter -= 1`, and the lift (see `goldenegg: lifting`) | `tickCounter <= 0`, i.e. after 400 ticks, to FALLING |
| FALLING | 150 | -0.1 (back to 0 in 10 ticks) | yes | entry: `tickCounter = 10` and drop every lifted block; per tick `tickCounter -= 1` | `tickCounter <= 0`, after 10 ticks, to EXPLODING |
| EXPLODING | 666 | 0 | yes | entry: explode (below) | never (the block is gone) |

- A try is made on each tick where the counter is a multiple of 100 (the counter rises by one each tick in the first four stages and is never reset between them). Each try passes with 80%. The mean wait per stage is about 75 ticks; the four waits together about 300 ticks; the whole egg takes about 710 ticks on average (about 36 seconds).
- Explode (`explode()`, on EXPLODING entry): the egg block becomes air (no drop, no break callback); an explosion of power 2.0 at the centre of the block (`x+0.5, y+0.5, z+0.5`), no source entity, blocks broken (the explosion's "smoking" flag), no fire; then a mini me is made with the owner's profile, or with the fallback profile when there is none: UUID `d4d119aa-d410-488a-8734-0053577d4a1a`, no name. It is placed at the same centre with yaw 0 and spawned after the explosion. The egg item is not dropped.
- Saved counter: `tickCounter` is not saved. A reload in FLOATING starts with the counter at 0, so the float ends at its first tick (FALLING at once, EXPLODING 10 ticks later). Kept as the original (a question for the conductor, see Open questions).

### goldenegg: lifting

- Only in FLOATING, server side, on each tick with the setting on: a roll `nextInt(6) == 0` (about one try in six); the cell is `x + nextInt(20) - 10`, `y + nextInt(2) - 1`, `z + nextInt(20) - 10` (x and z from -10 to 9, y -1 or 0 from the egg). If `MagnetWhitelists` (group crane) accepts the block there, the egg lifts it: a fake player (`FakePlayerPool`) asks `EntityBlock.create(fake player, world, x, y, z)` for the carried-block entity (crane's: it takes the block out of the world; `null` when it cannot). If it is not null: air resistance off, gravity off, motion y +0.1 per tick, added to the egg's list and to the world.
- Expected count: about 400 / 6 = 67 tries per float; how many lift depends on the blocks around (not checked: the whitelist is crane's).
- A lifted block rises 0.1 blocks per tick while it has no gravity: a block lifted on the first tick rises about 40 blocks by the end of the float; a later one rises less.
- Port guard (classic-bug policy, rule 2): a lifted block that reaches the world's top build height is set to fall there; the rise never goes above the build height. (The build height value: not checked; the engine's world height is used.)

### goldenegg: when it breaks, unloads or stops

Every lifted block comes back or drops. Where each one ends up:

- Normal hatch: FALLING entry sets each block's motion to -0.9 and gravity on, then clears the list. Each block falls from where it is (up to about 40 blocks above the egg) and lands; what a landing does (placed back or dropped as an item) is the crane's rule (`crane-carried-block`), not decided here.
- The egg is broken while floating (`onBlockBroken`): the same as the normal hatch, at once. The egg block drops its item; the lifted blocks fall where they are.
- The egg is broken while in another stage: nothing is lifted, nothing to do.
- The chunk of the egg unloads (`on_chunk_unloaded`), or the server stops (`server_stopping`, before the save): the original leaves the lifted blocks in the world with gravity off, so they float forever (they keep no link to the egg after the reload). Port fix (classic-bug policy, rule 1): on either event the tile entity sets every lifted block to fall (as the hatch does) and saves nothing of them; on load (`block_entity_on_load`) it also sets any block whose UUID it saved in a `CarriedBlocks` list to fall, and drops the list.
- The egg is replaced by another block without its break callback (`setblock`, another mod): the original leaves the lifted blocks floating too. The port drops them when the egg's chunk unloads or the server stops (above). A hook for a tile entity removal was not found (`block entity removed` and `unload` tried: see Engine features), so this case is a gap for the follow-ups.
- The explosion: the lifted blocks are already falling at EXPLODING; they are not in the explosion's block list.
- Items: a lifted block dropped as an item is the crane's; the egg never gives an item for a lifted block, so nothing is duplicated.

### goldenegg: drawing

Client only, through the tile entity renderer (`TileEntityGoldenEggRenderer`, `func_147500_a`). Each frame: translate to `(x+0.5, y+1, z+0.5)`, flip 180 degrees about X (the egg hangs from the block top), move down by `offset = progress * 5` (rises by up to 5 blocks in the world), spin by the smoothed rotation about Y.

- The egg model (`ModelEgg`, texture `textures/models/egg.png`, 128 by 64): six stacked boxes, 16 pixels tall (one block), widest 14 pixels (x and z from -7 to 7). It fills its block when flipped.
- Brightness of the egg: `128 + 128 * progress` (the light ramps from half to full brightness as it rises); INERT to ROTATING_FAST show 128 (progress 0 until FLOATING).
- Phantom (FLOATING, FALLING, EXPLODING): a second copy of the model drawn with additive blending (source alpha, one), alpha `0.2 + 0.8 * progress`, scale `1.5 * (0.2 + 0.8 * progress)`, moved down by `0.1 * progress`, full brightness, lighting off.
- Star (the same three stages): up to 60 beams at progress 1 (count `(p + p*p)/2 * 60`), each a fan of triangles from the centre to three points at distance `1 + 2*f2 .. 3 + 2*f2` (random, seeded 432 each frame, so the same beams each time), tip distance `5 + 10*f2 .. 15 + 10*f2`, where `f2 = (p - 0.8) / 0.2` once progress passes 0.8 (beams reach out and fade in FALLING). Colour white at alpha `192 * (1 - f2)` to gold (#FFD700) at alpha 0. Depth writes off; the star turns about the axis (0.5, 1, 0.5) at `rotation * -0.2` degrees.
- The renderer's bounding box covers the whole column (from -1024 to 1024), so the egg is drawn whenever its chunk is in view.
- Client-only state: spin and progress are not saved and not synced; a player who joins during a float sees the rise start again (the original's behaviour, kept).

### mini_me

- Class `EntityMiniMe` (extends `EntityCreature`, implements spawn data). Registry name `mini_me`, network id 710 in the original (tracking range 64, update every tick, velocity sent). Not vanilla: its own entity type.
- Size: hitbox 0.6 wide, 0.95 tall. Rider offset `height + 0.15` (1.1). It is a child (`isChild` true): the renderer draws it small.
- Attributes: max health 10; movement speed 0.3. Never despawns (`canDespawn` false). Its AI is enabled (`isAIEnabled` true).
- Drops: none (no drop method in the class; the mob base gives none). Dies like a mob; a rider is put off by the engine.
- Owner: a profile (UUID and name) from the egg (or the fallback profile, see `goldenegg: stages`). Saved: `Owner` (compound, the profile) and `pickupCooldown` (int). Read: the same three forms as the egg (`owner` name through the server's profile cache, `OwnerUUID`, `Owner`). Spawn data: a flag, then the profile when there is one.
- Click: nothing of its own (no interaction method). Naming it with a name tag changes its owner (`mini_me: skin and owner`).
- Sounds: none of its own in the class (the mob base's sounds apply: not checked). Particles: none of its own.
- The explode spawn (above) is its only way in.

### mini_me: AI

Goals (priority, from `EntityMiniMe` 66-71; the mutex bit 3 is shared by the pick-up and the break):

1. swimming (`EntityAISwimming`).
2. pick up the owner (`EntityAIPickupPlayer`, mutex 3).
3. break a flower or torch (`EntityAIBreakBlock`, mutex 3).
4. wander at speed 1.0 (`EntityAIWander`).
5. watch the closest player within 6 blocks (`EntityAIWatchClosest`).
6. look idle (`EntityAILookIdle`).

Two navigator flags are set in the constructor (what they allow is not checked: their names are not in the names table).

- Pick up (`EntityAIPickupPlayer`): may start only when the pick-up cooldown is 0 and the navigator is idle. Server side: finds players within 10 blocks (the box grown by 10 in each direction) whose UUID is the owner's UUID and who ride nothing. Walks to the player at speed 1.0 and, when less than 1 block away, makes the player ride it (`func_70078_a`). It goes on while the owner is alive, near and not riding; the goal stops when the navigator stops.
- Ridden: the mini me walks as usual, with the rider on top (1.1 blocks up). Its arms go up while ridden (the model sets the two arms to a pitch of -3 and a roll of plus or minus 0.3).
- Dismount: when the rider leaves (`wasRidden` true and no rider), the pick-up cooldown is set to 1200 ticks (60 seconds); it counts down each tick in `onLivingUpdate`. The cooldown is saved.
- Break (`EntityAIBreakBlock`): on server ticks where `(tick + offset) % 4 == 0`, with `offset = random(0..9)` seeded by the entity id, and when the navigator is idle: up to 20 tries of a cell at `x + rand(-8..7)`, `y + rand(-1..1)`, `z + rand(-8..7)`. A cell is a target when it is a vanilla flower (`BlockProperties.isFlower`) or a torch (names table: `field_150478_aa` is torch). The goal walks next to it at speed 1.0; within 1 block, the server posts a break event for a fake player; if no one cancels it and the fake player can harvest the block, the block drops its item (`dropBlockAsItem`, fortune 0) and the cell becomes air. The target is cleared after each try. The dropped item is not picked up by the mini me.
- Stop: the break goal stops when the navigator is idle, the cell is no longer a flower or torch, or the mini me is dead.
- Wander, watch and look: the mob base's versions, unchanged.

### mini_me: skin and owner

- Client: the skin is the owner's (`getLocationSkin`, `getResourceLocation`): the skin texture of the owner's profile from the client's texture cache; when there is no owner or the skin is not loaded, the default Steve skin (`AbstractClientPlayer` default). The renderer is `RenderBiped` with `ModelMiniMe` (a biped model with a 64 by 32 texture, model scale 0.5, shadow 0.5), its texture per entity.
- Server, owner profile filled (`fetchFullProfile`): when a profile has no `textures` property, the original asks the session service on the server tick. Port fix (classic-bug policy, rule 1, no freeze): the profile is resolved off the tick (`resolve_name` or the profile hook) and the skin appears when it arrives; a profile already holding `textures` is used as it is.
- Rename (`setCustomNameTag`, from a name tag): when the new name is not the owner's name, the server looks the name up (profile cache, a network call) and sets the owner to that profile (or none when it is unknown); then it sends the owner change to every client. Port: the lookup is off the tick (as above); the owner change is a payload to the clients (`add_payload`).
- Owner change, client: the new profile replaces the old one and the skin changes at once.
- Fallback owner (no owner): the UUID `d4d119aa-d410-488a-8734-0053577d4a1a` with no name; its skin is that account's (not checked which skin it has). The pick-up never matches it: no player has that UUID unless it is that account.

## For base

- Display names: `goldenegg` and `mini_me` from the jar's `assets/openblocks/lang/en_US.lang` (not read here; base copies them). No name made up.
- Creative tab: `tabOpenBlocks` (the goldenegg block; the mini me has no item, so no tab entry).
- Textures: `egg` (the block's icon, `textures/blocks/egg.png` by the `textureName`: file name not checked), `textures/models/egg.png` (the 3-D egg, 128 by 64), the mini me's biped texture is vanilla (the Steve default) or the owner's skin.
- Sounds: none in this group.
- Tags and vanilla names: the recipe uses `c:ingots/gold` (vanilla `gold_ingot`) and `minecraft:egg`. `Items.field_151110_aK` is `egg` (`planning/mods/openblocks.names.md`). Flowers use the vanilla flower tag; torch is `minecraft:torch`.
- Settings: `egg/pickBlocks` as above (the setting table of `base.md` holds the row).

## Engine features

`make hook-find` names used (each found; the three wordings before a gap were tried where a gap is noted):

- Tile entity ticks on the server: `block_entity_tick`; tile entity loads with its saved data: `block_entity_on_load`; its unload: `on_chunk_unloaded`; the server stops: `server_stopping`, `server_stopped`.
- The egg's placer: `set_placed_by`. The egg's break callback: not searched yet (the code ticket runs `make hook-find` for "block broken" first).
- Fake player for the pick-up and the break: `fake_player`, `player_is_fake`, `player_remove_fake`. The break goal's event (protection may cancel it): `break_block` (cancel; asked for a player's break, the port asks it for the fake player too). Break effects: `level_block_break_effect`.
- Gravity and motion of an entity: `entity_set_no_gravity`, `entity_no_gravity`, `entity_set_velocity`, `entity_teleport_to`.
- Explosion: `level_explosion_destroy_blocks` and the host's `level.explode(...)` (power 2, no fire, blocks broken), `explosion_start` (listen, cancel).
- Spawn: `entity_join_level`, `entity_added_to_level`.
- Mini me's AI: `mob_add_goal` (goals by priority), `mob_move_to`, `mob_move_to_path`, `mob_stop`, `mob_set_navigation_ticks`.
- Mini me: attributes `living_set_attribute_base`, `living_attributes`; child: `mob_set_baby`, `living_baby`. Never despawning: the engine's despawn rule for a mob that cannot despawn (not searched; the code ticket checks it).
- Riding: `entity_mount`, `entity_start_riding`, `entity_dismount_location`.
- Owner and skin: `player_profile` (the UUID, name and `textures` of a profile), `resolve_name` (a name to a profile with its signed textures), `player_set_profile_property` (not needed), `client_player_skins` (skin texture of a player in the Tab list: an offline owner is not covered), `resolve_player_skin` (the local player only).
- Rename: `player_name_entity` (a server player named a mob with a name tag, after its name changed).
- Payload to clients: `add_payload` (an entity of the mod's own sends its owner change when it changes, and once to a player who starts to see it).
- Drawing: `block_entity_submit` with `BlockEntityDrawContext` (`model_part`, `kept_model`, `quad`, `rotate_about`) for the egg; `render_living_tint` (colour only, not the skin).
- Gaps found (follow-ups): a mob drawn with a skin texture chosen per entity (the mini me's skin): `render_living_*` gives a colour and the worn items, not a texture (tried: `player skin`, `skin`, `render player`). A tile entity removed without its break (`block entity removed`, `unload`: none found for the removal).

## Sounds and particles

- The egg: no sound and no particle of its own (the explosion makes the usual sound and smoke). The stars and phantom are drawn, not particles.
- The mini me: none of its own.

## Open questions

1. Save `tickCounter` so a float resumes after a reload? The original does not, and a reload ends a float at once. Kept as the original unless the conductor says otherwise.
2. `MagnetWhitelists` (crane): does it accept the egg's own cell (the cell range includes 0,0)? Not checked.
3. The world's build height the rise stops at: the engine's value, not read here.
4. The fallback UUID's skin (`d4d119aa-d410-488a-8734-0053577d4a1a`): not checked.
5. The key of the `MagnetWhitelists` ticket: expected inside `crane-carried-block`; the egg's lift ticket is ordered after that key. If crane names another key for the whitelist, add it there.
6. Gap for the follow-ups: a tile entity's removal without its break; a mob drawn with a chosen skin texture.
7. Display names: from the lang file, by `base-content`.
8. Names not in the names table (`func_110163_bv`, `func_75491_a`, `func_75495_e`, `func_70650_aV` as "AI enabled", `func_70631_g_` as "child"): read from the Java's structure, not by name; not checked beyond that.
9. The lifted blocks' landing rule: crane's (`crane-carried-block`).

## Conductor's answers (they win over the open questions above)

1. The tick counter is not saved, as in the original: a reload ends a float and the lifted blocks come down.
2. The egg never lifts itself: a block with a block entity passes `testBlock` only when it is in the container whitelist (vanilla containers), and the egg is not.
3. The rise stops at the level's build top (`level_height`).
4. and 6. The mini me has a renderer of its own (`register_entity_renderers`) that draws a player model (wide or slim) with any texture path; `client_player_skins` gives the owner's skin while the owner is listed, kept by the client for the session; without one, the game's default skin for that UUID. No engine gap.
5. The whitelist is `crane-whitelists` if crane has a ticket of that key, else `crane-carried-block`; the lift ticket is after both that exist.
6. The egg taken away without a break (/setblock, a piston, another mod): `pre_remove_side_effects` (hook, block_entity part) lets go of the lifted blocks. No engine gap.
9. Landing: crane's rule.

### enchant

# OpenBlocks part: enchant

Group `enchant` (`planning/mods/openblocks.groups.md`): the enchantments explosive, last stand and flim flam; the player's luck; `/flimflam` and `/luck`; the 17 flim flam pranks and their registry. Java: `target/fleet/parts/openblocks/enchant.txt` (31 files, all read). Original: OpenBlocks 1.6 (1.7.10), `assets/decompiled/OpenBlocks-1.7.10-1.6`.

Not in this part: the lore text generator (`openblocks.rubbish.LoreGenerator`, used by the lore and rename pranks) is the group `gadgets` ticket `gadgets-lore`; the bow torch recipe `common/recipe/TorchBowRecipe.java` is in this part's list but is not an enchantment; it is never registered in the original, so it is not ported (conductor's answer); the `openblocks.api` flim flam interfaces are not ported (decision 2): the registry is internal to this group.

Numbers are from the Java unless marked "not checked". Vanilla 1.7.10 names are looked up in `openblocks.names.md`; codes not there are "not checked".

## Systems

### Explosive enchantment (EnchantmentExplosive, ExplosiveEnchantmentsHandler)
- Class `openblocks.enchantments.EnchantmentExplosive`; id 211 (`explosiveEnchantmentId`, above 0 enables it; the port has no numeric id). Registered in `Config.java:837-840`, its handler on the event bus.
- Type: armour (`EnumEnchantmentType.armor`, armour items only). Max level 3. Table weight 2 (the constructor's second argument, the same for all three enchantments). Minimum enchantability: level 1 15, level 2 25, level 3 100; maximum is the minimum + 10: 25, 35, 110.
- Books: the creative list only (`OpenBlocks.java:255`, `addAllBooks`); no crafting recipe. The enchanting table offers it on armour by weight and level.
- Levels (`ExplosiveEnchantmentsHandler.LEVELS`), columns: jump multiplier base, cap on the height bonus, jump blast power, armour blast power, destructive, gunpowder used:
  - level 1: 0.1, 5.0, 5.0, 1.0, no, 1
  - level 2: 0.75, 7.5, 10.0, 2.0, no, 2
  - level 3: 1.0, 10.0, 5.0, 4.0, yes only if `explosiveEnchantGrief` (default true), 4
- Fall (boots, slot 0 of the armour array; `onFall`): a player (sneaking not) who falls more than 4.0 blocks, with a gunpowder stack of at least the level's amount anywhere in the 36 main slots (the first such slot is used). Then: one durability off the boots (not in creative), gunpowder taken (the stack is removed at 0), a blast at the player's position with the jump blast power (server only, destructive per the table), and the fall is cancelled (no fall damage at any level). The boost is stored on that player for the next jump; no key is pressed or held (conductor's answer).
- Jump (`onJump`): the side that runs the jump applies multiplier m = base + min(sqrt(fall distance), cap) to the velocity: horizontal x 5m, vertical x m (the velocity the player already has: standing still, horizontal is 0). The stored boost is removed on the jump. Each side moves its own player.
- Attack (`onDamage`, server, `LivingAttackEvent`): only an `EntityPlayerMP` victim, and the damage type name is `arrow`, `player` or `mob`. The pieces tried are chestplate (index 2), helmet (3), leggings (1), in random order (shuffled each hit). The first piece with the enchantment and enough gunpowder: one durability off it, gunpowder taken, one blast at the victim with the armour blast power (1.0 / 2.0 / 4.0). At most one blast per hit. Boots are not in this list.
- Recursion guard: the blast's damage type is not in the list (`explosion`, `explosion.player` are not checked, but they are not `arrow`, `player` or `mob`), so a blast cannot trigger another blast.
- The blast does not hurt its wearer: line 49 hands them to the explosion as its source entity, which a vanilla blast leaves out. The port passes the wearer as the source too.

### Last Stand enchantment (EnchantmentLastStand, LastStandEnchantmentsHandler)
- Class `openblocks.enchantments.EnchantmentLastStand`; id 212 (`lastStandEnchantmentId`, above 0 enables it). Config.java:842-845.
- Type: armour. Max level 2. Table weight 2. Minimum enchantability: level 1 15, level 2 25; maximum 25, 35.
- Books: creative list only (`OpenBlocks.java:258`); no recipe.
- `ench` = the sum of its levels over the four armour pieces (0 to 8).
- Trigger (`onHurt`, a `PlayerDamageEvent` whose class is not checked here (the import is not in the read range), with the hit's `amount` as `dmg`): when `ench > 0` and `hp - dmg < 1` (hp = the player's health before the hit):
  - `xp required` = the formula below (evaluated with `ench`, `xp`, `hp`, `dmg`).
  - if the player's XP points (openmods `EnchantmentUtils.getPlayerXP`, points not levels) is at least `xp required` (the comparison uses the exact value): health set to 1.0, `(int) xp required` points taken away (truncated, so one point less than the comparison at 12.5 needs 13 points and takes 12), damage set to 0, the hit cancelled.
  - otherwise the hit goes through as normal (the player dies).
- Formula: fixed Rust in this version (groups file, decision 3; reading another formula text is a follow-up). It is the Java's default, `max(1, 50 * (1 - (hp - dmg)) / ench)`. As arithmetic: xp required = max(1, 50 x (1 - (hp - dmg)) / ench).
  - Examples: hp 5, dmg 6, ench 1: 50 x 2 / 1 = 100 points. Same with ench 2: 50. ench 8: 12.5 (needs 13 points, takes 12). hp 0.5, dmg 0.5 (hp - dmg = 0): 50 / ench, so 50 at ench 1, 25 at ench 2. The minimum is 1 point.
- The fixed formula is compared exactly; only the points taken are truncated (conductor's answer).
- Hazard: none from a formula text: no formula text is read in this version.

### Flim Flam enchantment (EnchantmentFlimFlam, FlimFlamEnchantmentsHandler)
- Class `openblocks.enchantments.EnchantmentFlimFlam`; id 213 (`flimFlamEnchantmentId`). Above 0 it also registers the handler and the prank registry (`Config.java:847-858`, `OpenBlocks.java:399`).
- Type: all items (`EnumEnchantmentType.all`). Max level 4. Table weight 2. Minimum enchantability 31 + 10 x level: 41, 51, 61, 71; maximum +10: 51, 61, 71, 81.
- Books: creative list (`OpenBlocks.java:262`) and four shapeless recipes (Config.java:851-857): one `minecraft:book` plus 1, 2, 4 or 8 emeralds gives an `enchanted_book` with the flim flam level 1, 2, 3 or 4.
- Its level counts on two things: the held item (the attacker's tool) and the four armour pieces (the victim's armour total).

### Player luck (FlimFlamEnchantmentsHandler.Luck)
- Every `EntityPlayer` gets the property at construction (`EntityConstructing`), key `OpenBlocks-Luck`. Fields: `luck` (int, 0), `cooldown` (int, 0), `forceNext` (bool, false).
- Saved: `luck` only, as an int under the key. `cooldown` and `forceNext` are not saved (they start at 0 and false). Death: the Java copies nothing, so luck starts at 0 after a death, as the original (conductor's answer). Copying the player's data is not checked.
- Changes (all on the server):
  - Hit by a player (`onDamage`, `LivingHurtEvent`, attacker is a different player): `diff = (victim's armour total flim flam levels) / 3 (integer) - (attacker's held item's level)`. diff > 0: the attacker gets diff rolls. diff < 0: the victim gets -diff rolls. diff 0: nothing. Each roll is d20 (1 to 20): a 20 sets `forceNext`; the roll is taken off `luck`. Afterwards `luck < -30` sets `forceNext`. Range of diff: armour total up to 16 (5 after /3), held item 0 to 4, so -4 to 5.
  - Prank: a prank that works takes its cost off: `luck -= cost`. All 17 costs are negative, so luck rises by |cost|.
  - `/luck` adds an amount (below).
- Check `canFlimFlam`, run for each `EntityPlayerMP` at the start of every server tick (`ServerTickHandler.onPlayerTick`, so 20 times a second):
  - `forceNext`: cleared, cooldown set to 300, true.
  - else when `luck <= 30` and `cooldown-- <= 0` (the cooldown goes down by 1 each tick while luck is at or below 30, and stays while luck is above 30): cooldown set to 300, then true with probability p = 1.5 x |atan(luck / 250)| / pi.
  - else false.
  - p: 0 at luck 0; 5.7% at -30 and at +30; 18.2% at -100; 37.5% at -250; 52.9% at -500; 63.3% at -1000; it never reaches 75%.
  - So while luck is at or below 30, a check happens about every 301 ticks (15 s), plus one after each forced roll.
- A true check runs `deliverKarma`: the registry's pranks that apply at this luck (luck at or below each prank's threshold, see the table in Pranks) and are not blacklisted are put in random order, weighted by weight (without repeats). The first prank whose action returns true is used: `luck -= cost`, and the player gets the chat line `openblocks.flim_flammed` unless the prank is silent. One prank per check. If none works, nothing happens and the cooldown is still spent.

### /flimflam command (CommandFlimFlam)
- Class `openblocks.rubbish.CommandFlimFlam`, registered always (`OpenBlocks.java:440`).
- Usage `/flimflam <player> [<effect>]`. Permission level 4. One or two arguments; anything else gives `openblocks.misc.command.invalid`.
- No effect: a uniformly random registered prank (the blacklist, `safeOnly` and the luck threshold are not applied; the weight is not used).
- Effect given: the registry key (`inventory-shuffle` etc.); unknown gives `openblocks.misc.command.no_flim_flam`.
- The prank's action runs on the target. True: `openblocks.misc.command.flim_flam_source` (player name and effect) to the sender, and `flim_flam_target` to the target when they are not the sender. False: error `openblocks.misc.command.flim_flam_failed`. No luck change and no cost.
- Tab completion: player names for the first argument, effect keys for the second (prefix match).
- Crash: with the enchantment off (empty registry) and no effect given, the Java takes a random entry from an empty list and dereferences it (`meta.name()`): a null error. The port answers with an error.

### /luck command (CommandLuck)
- Class `openblocks.rubbish.CommandLuck`, registered always (`OpenBlocks.java:441`).
- Usage `/luck <player> [<amount>]`. Permission level 4. Zero arguments or more than two: `openblocks.misc.command.invalid`.
- One argument: `openblocks.misc.command.luck_current` with the player's luck. A player without the property reads 0.
- Two arguments: `amount` parsed as a Java int (not an int: invalid), added to `luck`, then `openblocks.misc.command.luck_added` with the new value. Without the property the result is 0 and nothing changes.
- Overflow: the Java int wraps; the port clamps to the i32 range (conductor's answer).
- Tab completion: player names for the first argument.
- Unknown player: openmods `CommandUtils.getPlayer` error (text not checked).

### Pranks registry (FlimFlamRegistry, blacklist)
- Class `openblocks.enchantments.flimflams.FlimFlamRegistry`, single instance. Registration: `OpenBlocks.postInit` lines 399-416, only when the flim flam enchantment id is above 0 (so with the enchantment off the registry is empty).
- Each prank: name key, `cost`, `weight`, the luck range (`canApply`), safe, silent, and its action (`IFlimFlamAction`).
- Default range for a cost below 0: luck at or below the cost. `setRange` changes it (encase and skyblock).
- Blacklist, checked per prank (`isBlacklisted`):
  - `safeOnly` (`safeFlimFlams`, default false): an unsafe prank is blacklisted.
  - `flimFlamBlacklist` (`flimFlamList`, a string list, default empty, on-line): listed names are blacklisted; with `reverseBlacklist` (`flimFlamWhitelist`, default false) only listed names run. The list is read again when `flimFlamBlacklist` changes. Unknown names are logged and ignored.
  - Blacklisted = (safeOnly and not safe) or (listed XOR whitelist).
- Safe (9): inventory-shuffle, useless-tool, bane, epic-lore, living-rename, squid, sheep-dye, invisible-mobs, sound. Not safe (8): snowballs, teleport, mount, encase, creepers, disarm, effect, skyblock.
- Silent (1): sound.

Prank table (key, class, cost, weight, applies at luck at or below, safe, silent):

| key | class | cost | weight | applies at luck <= | safe | silent |
|---|---|---|---|---|---|---|
| sound | SoundFlimFlam | -5 | 150 | -5 | yes | yes |
| sheep-dye | SheepDyeFlimFlam | -5 | 50 | -5 | yes | no |
| epic-lore | LoreFlimFlam | -10 | 100 | -10 | yes | no |
| living-rename | RenameFlimFlam | -10 | 100 | -10 | yes | no |
| invisible-mobs | InvisibleMobsFlimFlam | -25 | 10 | -25 | yes | no |
| inventory-shuffle | InventoryShuffleFlimFlam | -50 | 100 | -50 | yes | no |
| snowballs | SnowballsFlimFlam | -50 | 50 | -50 | no | no |
| disarm | ItemDropFlimFlam | -50 | 50 | -50 | no | no |
| encase | EncaseFlimFlam | -50 | 50 | -300 | no | no |
| creepers | DummyCreepersFlimFlam | -60 | 50 | -60 | no | no |
| squid | SquidFilmFlam | -75 | 50 | -75 | yes | no |
| effect | EffectFlimFlam | -75 | 75 | -75 | no | no |
| teleport | TeleportFlimFlam | -100 | 30 | -100 | no | no |
| skyblock | SkyblockFlimFlam | -100 | 150 | -400 | no | no |
| useless-tool | UselessToolFlimFlam | -125 | 50 | -125 | yes | no |
| bane | BaneFlimFlam | -125 | 100 | -125 | yes | no |
| mount | MountFlimFlam | -150 | 25 | -150 | no | no |

### Prank: inventory-shuffle (InventoryShuffleFlimFlam)
- Returns false when the target has an open container that is not its own player container (no luck change, the next prank is tried).
- Otherwise shuffles the 36 main slots (hotbar 0 to 8, backpack 9 to 35) at random. Armour and the offhand are not touched. No item is made or lost.
- One shuffle per trigger. The client must get the new slots (inventory hooks).

### Prank: useless-tool (UselessToolFlimFlam)
- One of 36 items, uniformly: 16 tools (diamond, golden, iron, stone, wooden pickaxe, shovel and axe; shears) and 20 armour pieces (leather, chainmail, iron, golden, diamond: helmet, chestplate, leggings, boots). The Java's default (stick) is never reached.
- Enchanted with one enchantment from those possible for it at power 30 (Java `func_77505_b(30, stack)`, name not in names.md: not checked), at a random level from 1 to the enchantment's level (`nextInt(level) + 1`).
- Then its damage is set to its maximum (it is broken), and it is dropped as one item entity at the player's x, y, z.
- Returns false only when no enchantment is possible (not checked whether that can happen).
- One item per trigger.

### Prank: bane (BaneFlimFlam)
- The first main-inventory slot (0 to 35) whose stack has a max stack size of 1, does not wear out (`func_77956_u` false, 'can be enchanted') and is not enchanted (`func_77948_v` false) gets bane of arthropods (`field_77336_l`) level 5: filled buckets, saddles and potions too (BaneFlimFlam.java 12).
- Returns false when no stack qualifies. Armour is not in the main slots, so it is not chosen.

### Prank: epic-lore (LoreFlimFlam)
- Slots shuffled: the four armour pieces (armour array 0 to 3) and the held item (4). The first slot holding a stack gets a `SillyLore` list in its display tag, the text from `LoreGenerator.generateLore(player name, kind)` (group `gadgets`, ticket `gadgets-lore`).
- Kind from the item: armour (helmet, chestplate, leggings, boots), pickaxe, shears, axe, shovel (spade), block (an item block), bucket, else `gizmo`.
- Lines are wrapped at 30 characters (a word is added while the line is at most 30; a word longer than 30 is a line on its own). A rerun replaces the list.
- Returns false only when all five slots are empty. Line count is not bounded in the Java (the generator's length: not checked).
- Tooltip (`LoreFlimFlam.DisplayHandler`): when `sillyLoreDisplay` (`loreDisplay`) is above 0 and the stack has `SillyLore` but no real `Lore`: at 0 nothing is shown; at 1 (default) the hidden-lore line `openblocks.misc.hidden_lore` unless Alt is held (key codes 56 or 184); at 2 the lines always. Lines are green italic.

### Prank: living-rename (RenameFlimFlam)
- Living non-player mobs within 20 blocks on each side, shuffled; the first without a custom name gets `LoreGenerator.generateName()` cut to 64 characters (`StringUtils.abbreviate`).
- Returns true at the first rename; false when every near mob is named or none is near.
- Only the custom name is set (the Java does not set the name's visibility).

### Prank: squid (SquidFilmFlam)
- Returns false when the player is riding a living entity.
- Otherwise a squid is spawned at the player's x, feet y, z, given one name at random from six: "Fancy Hat", "Hello there!", "Look at my hat!", "My hat is amazing!", "Ceci n'est pas une pipe", "???", and it is made to ride the player (`squid.func_70078_a(target)`). Refused while the player has a living rider.
- One squid per trigger. Whether it is removed later is not checked.

### Prank: sheep-dye (SheepDyeFlimFlam)
- Sheep within 20 blocks on each side: one at random gets fleece colour = (its colour + random 0 to 14) mod 16 (conductor's answer; the Java does not wrap, the port does). Set with `entity_merge_nbt` (the sheep's `Color` byte).
- Returns false when no sheep is near.

### Prank: invisible-mobs (InvisibleMobsFlimFlam)
- Every non-player living mob within 20 blocks on each side: with probability 0.3 it gets invisibility for 12000 ticks (10 minutes) at amplifier 1.
- Returns true when any mob is near (even if none rolled the effect); false when none is near.

### Prank: sound (SoundFlimFlam)
- One sound uniformly from 12, sent to the player's connection only, at the player's x, y, z, volume 1.0, pitch 1.0. Always true. Silent: no chat line.
- The 12: `openblocks:annoying.mosquito`, `openblocks:annoying.alarmclock`, `openblocks:annoying.vibrate`, `openblocks:best.feature.ever.fart`, `game.tnt.primed`, `random.explode`, `random.break`, `mob.blaze.breathe`, `mob.endermen.stare`, `mob.ghast.charge`, `mob.zombiepig.zpigangry`, `mob.creeper.say`.
- It sounds only; it does no damage.

### Prank: snowballs (SnowballsFlimFlam)
- 200 snowballs, each at the player's x, feet y + 4, z; velocity x and z Gaussian x 0.05, y 1.0 (up). Always true.
- The cap is the 200 per trigger. Triggers are limited by the luck check (about every 15 s per player while luck is at or below 30). There is no server-wide cap (conductor's answer).

### Prank: teleport (TeleportFlimFlam)
- An ender pearl owned by the player (`EntityEnderPearl(world, target)`) at the player's x, feet y + 1, z; velocity x and z Gaussian (standard deviation 1.0), y 0.5. Always true.
- The player goes where the pearl lands: the landing (and any damage) is vanilla's, not checked here.
- One pearl per trigger.

### Prank: mount (MountFlimFlam)
- Creatures (`EntityCreature`: the mobs and animals, not creepers and not squids) within 40 blocks on each side: one at random; the player rides it. False when none is near.
- A player already riding is not checked by the Java (vanilla's mount rule).

### Prank: encase (EncaseFlimFlam)
- Only at luck at or below -300 (range), cost -50.
- Relative to the player's block x, z and y0 = floor(feet y) - 1 (the block under the feet): on y0, y0+1, y0+2 the 3 x 3 ring around the column (8 cells each), and the 9 cells of the roof at y0+3. The centre column is left open (the player's cells) except a torch at the head cell (x, y0+2, z), placed when it is air and a torch can stand there.
- Only air cells are changed, to dirt (`minecraft:dirt`), up to 33 dirt and 1 torch. Breaks nothing, drops nothing. Always true (even when nothing is placed).

### Prank: creepers (DummyCreepersFlimFlam)
- 15 creepers spawned with `summon` (`minecraft:creeper`, NBT `powered: 1b`, `ExplosionRadius: 0b`; no engine gap, conductor's answer). Each at x +-10, z +-10 from the player and 5 to 10 blocks above the feet. Always true.
- A radius-0 blast does nothing by the Java's numbers; the vanilla effect is not checked.
- 15 entities per trigger.

### Prank: disarm (ItemDropFlimFlam)
- Five rolls per trigger: the four armour slots (inventory 36 to 39) and the held hotbar item. Each non-empty one: 50% (nextFloat not above 0.5) one item leaves the stack and is thrown from the player.
- A single armour piece leaves its slot. Returns true when any item was thrown.
- One item per stack, never a duplicate.

### Prank: effect (EffectFlimFlam)
- Six effects shuffled, the first two used (distinct). Each: duration in ticks = min + random in its range, amplifier = min + random in its range (the Java passes the level as the amplifier). Always true.
- Blindness (id 15): amplifier 1, duration 300 to 1200 (15 to 60 s).
- Nausea (id 9): amplifier 1, duration 300 to 1200.
- Mining fatigue (id 4): amplifier 50 to 100, duration 300 to 1200.
- Jump boost (id 8): amplifier 30 to 50, duration 100 to 300 (5 to 15 s).
- Speed (id 1): amplifier 50 to 100, duration 100 to 300.
- Slowness (id 2): amplifier 4 to 7, duration 100 to 300.
- Effects added on top of what the player has (the vanilla stacking rule is not checked).

### Prank: skyblock (SkyblockFlimFlam)
- Only at luck at or below -400 (range), cost -100.
- Skipped (false) where the dimension has no sky (`field_76576_e`) or is hell-like (`field_76575_d`): the Nether and the End (conductor's answer).
- H = min(feet block y + 150, build top - 6), the build top from `level_height` (lowest y + height; 250 was the same distance from the old top of 256). Five ice blocks (`minecraft:ice`, `field_150432_aD`): (x, H-1, z), (x+1, H, z), (x-1, H, z), (x, H, z+1), (x, H, z-1). All five cells must be air, else false.
- The player is set to (x + 0.5, H + 1, z + 0.5). The centre cell (x, H, z) stays air, so the player falls one block onto the ice. A player above the cap (build top - 6) is moved down to build top - 5 (as 251 was above 250).
- Five blocks per trigger.

## Recipes

- Flim flam books (Config.java:851-857, shapeless): `minecraft:book` + `c:gems/emerald` x1 = enchanted book (flim flam 1); x2 = level 2; x4 = level 3; x8 = level 4. The emerald tag is `c:gems/emerald` (conductor's answer).
- Explosive and last stand: no recipe. Their books come from the creative list and the enchanting table only.
- The gunpowder cost of explosive is the vanilla item `minecraft:gunpowder`.

## Hazards

- Empty registry and `/flimflam` with no effect: null dereference in the Java (crash). Port: error message.
- Snowballs (200) and creepers (15) per trigger: a player's own delay limits them; there is no server-wide cap (conductor's answer). A forced check skips the delay, so at most one prank per player and tick check.
- Luck overflow with `/luck` wraps in the Java; the port clamps.
- Explosive's jump: no key is pressed or held, so none can stick (conductor's answer).
- The armour blast does not hurt the wearer: they are its source entity (line 49).
- Last Stand: an invalid formula text is not checked (the evaluator's behaviour).
- Skyblock: the cap follows the build top (`level_height`); the dimension flags are the Java's own (the Nether and the End).

## Hooks

Engine names found with `make hook-find` (after the list "Engine features already found"; the three wordings before a gap are noted):

- Explosions: `level_explode` (host, the whole blast) and `explosion_start` (hook, cancel) if an explosion is to be stopped.
- Fall: `entity_fall_distance` (read the fall), `entity_set_fall_distance`, `entity_reset_fall_distance`; the fall damage cancel: `living_incoming_damage` (cancel), `living_damage_pre` for the logic.
- Jump: `living_jump` and `living_jump_velocity` (both listen) for the boost; the server's velocity: `entity_set_velocity` (host); the client's own push: `push_player` (client), `move_local_player_by`.
- Armour hit: `living_incoming_damage` (cancel), `living_last_attacker` (the attacker), `living_hurt_and_break` (host) for durability, `armor_hurt` (hook) if the durability needs a cancel.
- Gunpowder and armour in inventory: `player_inventory_slots`, `player_update_inventory_slot`, `player_set_inventory_slot` (host).
- Health and XP (last stand): `living_set_health` (host), `player_experience`, `player_set_experience_points` (host).
- Luck store: `player_persistent_data` and `player_set_persistent_data` (host), saved with the player.
- Per-tick check: `server_tick` (hook, listen) for the player list, or `entity_tick_post` for kind `minecraft:player`.
- Commands: `register_commands`, `registered_player_command` (cancel), `command_info`.
- Prank hosts: `player_play_sound` (the sound), `level_spawn_entity` and `spawn_projectile_from_rotation` (snowballs, pearl), `projectile_set_owner` (the pearl's owner), `ender_pearl_teleport` (hook, the pearl's teleport), `entity_start_riding` and `entity_mount` (mount, squid), `living_add_effect` (effects), `summon` (creepers, with NBT), `entity_spawn_at_location` (the dropped tool, at the feet), `player_drop_stack` (disarm), `level_set_block` (encase, skyblock), `entity_teleport_to` (skyblock), `entity_set_custom_name` (rename), `living_potion_affected` (read).
- Tooltip (lore): `item_tooltip` (listen) or `tooltip` (item part) for the lore lines.
- Enchantments as items: `supports_enchantment` (which armour takes which enchantment), `item_has_enchantment_effect`, `player_enchant_item` and `prepare_item_enchant` (the table).
- No gap: the creeper's charge and the sheep's colour are set through NBT, with `summon` and `entity_merge_nbt` (conductor's answer; no follow-up).

## For base

For base's files (`en_us.json`, the creative tab, `asset-map.json`, the tag files); this part needs:

- Enchantments: display names of `openblocks.explosive`, `openblocks.laststand` and `openblocks.flimflam` (the three unlocalized names in the Java; the texts are in `assets/openblocks/lang/en_US.lang` in the jar, base copies them; not checked here).
- Text keys this part uses: `openblocks.flim_flammed`, `openblocks.misc.hidden_lore`, `openblocks.misc.command.invalid`, `openblocks.misc.command.no_flim_flam`, `openblocks.misc.command.flim_flam_source`, `openblocks.misc.command.flim_flam_target`, `openblocks.misc.command.flim_flam_failed`, `openblocks.misc.command.luck_current`, `openblocks.misc.command.luck_added`.
- Sounds in the jar's `sounds.json`: `openblocks:annoying.mosquito`, `openblocks:annoying.alarmclock`, `openblocks:annoying.vibrate`, `openblocks:best.feature.ever.fart`. The other eight of the sound prank are vanilla ids (`game.tnt.primed`, `random.explode`, `random.break`, `mob.blaze.breathe`, `mob.endermen.stare`, `mob.ghast.charge`, `mob.zombiepig.zpigangry`, `mob.creeper.say`).
- Creative list: the enchanted books of the three enchantments (`OpenBlocks.java:255-263`, `addAllBooks`; which levels: the library's rule, not checked here).
- Items: `minecraft:enchanted_book`, `minecraft:book`, `minecraft:gunpowder`, `minecraft:dirt`, `minecraft:torch`, `minecraft:ice`, `minecraft:snowball`, `minecraft:ender_pearl`, `minecraft:creeper` (entities) and the vanilla item ids the useless-tool prank drops (all vanilla, no mod item).
- Tags: `c:gems/emerald` for the flim flam book recipes.
- Config rows: the table in `openblocks.parts/base.md` (tomfoolery and features rows, enchant column) already lists the eleven keys of this group.
- No textures or models belong to this part.

## Conductor's answers (they win over the open questions above)

- `TorchBowRecipe` is never registered in the original (nothing refers to it): not ported.
- Bane: `func_77956_u` is "can be enchanted", `func_77948_v` "is enchanted". The prank takes the first main-inventory stack of maximum size 1 that can NOT be enchanted; filled buckets, saddles and potions are such.
- Charged creepers and dyed sheep: spawn or change with entity data, `entity_merge_nbt` or `summon` (`powered: 1b`, `ExplosionRadius: 0b`; a sheep's `Color` byte). No engine gap. The dye value is taken modulo 16.
- `func_77505_b` lists the enchantments an item can get at a power. Skyblock is skipped where the dimension has no sky (`field_76576_e`) or is hell-like (`field_76575_d`): the Nether and the End. The height is min(feet + 150, build top - 6); 250 was the same distance from the old top of 256.
- Caps: 200 snowballs and 15 creepers a trigger as in the original, no server-wide cap: a player's own delay (300 ticks between checks) limits them. `forceNext` skips the delay, so at most one prank per player and tick check.
- `/luck` clamps to the i32 range. `/flimflam` with no effects registered answers with an error line.
- The formula of Last Stand is fixed Rust in this version (groups file, decision on formulas); its default as listed, compared exactly and taken truncated.
- Luck is kept on death? The Java copies nothing, so luck starts at 0 after a death. As the original.
- Explosive's jump: the server or client sets the velocity of the jump itself; no key is pressed, so none can stick.
- `minecraft:emerald` is `c:gems/emerald`.

### eye

# OpenBlocks: group `eye` (part eye)

The golden eye: one item (`golden_eye`, `ItemGoldenEye`), one entity that flies from it (`golden_eye`, `EntityGoldenEye`, entity id 707), one recipe that recharges it (`golden_eye_recharge_recipe`, `GoldenEyeRechargeRecipe`, id `openblocks:golden_eye_recharge`). No block, no block entity, no screen. Source: OpenBlocks 1.7.10-1.6 (Agrarian Skies 2 pack). Java paths under `assets/decompiled/OpenBlocks-1.7.10-1.6/openblocks/`:

- `common/item/ItemGoldenEye.java` (27-131)
- `common/entity/EntityGoldenEye.java` (13-107)
- `client/renderer/entity/EntityGoldenEyeRenderer.java` (14-35)
- `common/recipe/GoldenEyeRechargeRecipe.java` (13-67)
- `common/entity/EntitySmoothMove.java` (9-99, the base class; its smoother is crane's code, see Flight)
- The structure lookup is in OpenModsLib: `openmods/world/StructureRegistry.java` (`getNearestStructures` 139-157, `visitStructures` 114-126, `identifyStructure` 128-137), under `assets/decompiled/OpenModsLib-1.7.10-0.10.1`.

The eye part is the only owner of these four classes. Its settings: `eyeDebug` (base's table, `debug/goldenEyeDebug`, default false: a chat line when a structure is learned) and `golden_eye.structures` (new, see Settings).

## Engine features already found

- A right click in the air: `use_item` (both sides, the server decides). Sneaking on the server: `player_is_secondary_use_active`.
- The tooltip lines of the item: `tooltip` (item part, client).
- The stored structure name and the eye's damage on the stack: `rekkit_hooks::bridge::{custom_data, set_custom_data}` (the tag `Structure`), the stack's damage through the item's durability (see Open questions for the setter).
- The nearest structure of a kind: `level_find_nearest_structure` (an id or `#tag`, a radius in chunks, server).
- The flying entity: `declare_general_entity` (registrar), `level_spawn_entity` (server spawn), `general_entity_tick` (server tick of the entity row), `entity_move_self` (collision-resolved move by a delta: the smoother), `entity_teleport_to` (the snap), `entity_set_velocity`, `entity_bounding_box`, `entity_set_render_bounding_box`, `entity_remove` (reason `Discarded`), `entity_nbt` / `entity_merge_nbt` (its saved stack).
- The dropped item at the end: `level_spawn_item` (an item entity at a point, server).
- The sound at the entity: `level_play_sound` and `level_play_seeded_sound` (host, the players in range; the entity's position as the point).
- The drawing: `register_entity_renderers` (client, the renderer of the type) and the item's icon as a flat sprite.
- The recharge: `register_crafting_recipe_serializer` (registrar, a crafting kind), the recipe sorter entry `openblocks:golden_eye_recharge`.
- The creative tab's two stacks: `build_creative_mode_tab_contents` (client collect), through base's tab.
- Unloads and ends: `entity_leave_level` (server listen; the entity leaves for any reason), `server_stopping` / `server_stopped`, `player_changed_dimension`.

## Items

### golden_eye (class `ItemGoldenEye`)

- Registered as `goldenEye` (unlocalized `golden_eye`), texture `golden_eye` (`Items 594` in the registration), creative tab `OpenBlocks` (base's place). Stack size 1. Max damage 100 (its durability; the bar shows the damage).
- Creative tab: two stacks, damage 0 (a full eye) and damage 100 (used up).
- Damage 100 means no more flights. A recharge adds 10 per pearl, up to 0 (the recipe).
- Stored data: the `Structure` tag, the name of the structure the eye learned. Absent until a learn finds one.

#### Right click (`onItemRightClick`, 37-48, server only; the player is an `EntityPlayerMP`)

- Sneaking: `tryLearnStructure` (50-81). One search of the structure list (see Settings) around the player. The nearest by squared distance is stored in `Structure`, replacing any earlier one. Nothing found: nothing happens (no tag, no message; with `eyeDebug` a debug chat line). The item stays in the hand.
- Not sneaking: `trySpawnEntity` (83-116). Needs damage under 100 and a `Structure` tag. Then one search for the stored structure around the player: if it is found (the stored name is still the nearest of its kind, as the Java asks the same map), the damage goes up by 1 (written before the entity copies the stack), an `EntityGoldenEye` is spawned holding a copy of the stack, the sound `random.bow` plays at the player with volume 0.5 and pitch `0.4 / (rand * 0.4 + 0.8)`, and the hand's stack is set to size 0 (the eye leaves the hand, the entity keeps the copy). It returns true (the use is consumed).
- Not found, or no tag, or damage 100: nothing happens; the eye stays in the hand.
- The client returns the stack unchanged (the server decides).

#### Structure list (the port's version of "every structure of the dimension")

The original takes the nearest instance of every structure generator of the dimension (villages, strongholds, mineshafts, temples, and the Nether fortress), by squared distance from the player. The port's list is the setting `golden_eye.structures` (default below). One click asks the engine once for each entry (at most eight searches, each `level_find_nearest_structure` with radius 100 chunks, as `/locate`) and keeps the nearest by squared distance. A click is never a per-tick search. None found: the click does nothing.

The eye stores the entry of the list that won (for example `#minecraft:village`), and the tooltip says only `Locked`, without a name.

#### Tooltip (`addInformation`, 125-130)

- With `Structure` set: one line, the lock text `openblocks.misc.locked` with the stored entry's name (the lang text is copied by base; its wording is not checked here).
- Without `Structure`: no line.

#### Recharge (see Recipes)

The eye's damage is the only thing a recharge changes. The `Structure` tag is kept by the recipe's copy.

### Settings

- `golden_eye.structures`: list of structure ids and `#tags`, default `#minecraft:village`, `minecraft:stronghold`, `#minecraft:mineshaft`, `minecraft:desert_pyramid`, `minecraft:jungle_pyramid`, `minecraft:swamp_hut`, `minecraft:fortress`. Not in the Java (the Java's list is the generators of the dimension); the port's choice, from the conductor.
- `eyeDebug` (base's table): debug chat for every structure found on a learn, and on a throw that found its structure, default false.

## Entities

### golden_eye (class `EntityGoldenEye`, extends `EntitySmoothMove`, entity id 707)

- Declared as a general entity of the mod (`declare_general_entity`, the path `golden_eye`). Size 0.02 (the box).
- Built from the item's stack (its `SpawningItem` compound: the stack with its damage and its `Structure` tag). The stack is the only saved field. Its target is not saved.
- Life: `timeToLive` 60 ticks, not saved; the entity is removed on the 62nd tick. On the server, the end drops one item (`level_spawn_item`) holding the stack (a copy with the damage). The drop is the end of the eye's life: it is never lost.

#### Where it goes (`targetStructure`, 77-101)

- Spawn point: 0.75 blocks in front of the owner (`-sin`, `cos` of the owner's yaw), at the owner's y + 1.62 minus `yOffset`.
- The structure's position comes from the search made by the throw.
- Horizontal distance from the owner to the structure under 16 blocks: the target is the owner's x and z, the start height (owner y + 1.62 - yOffset) minus 4, pitch 90 (the eye goes down).
- Otherwise: the target is the owner's x and z plus 6 blocks toward the structure, yaw toward it; y is the start height in both cases (minus 4 when near). The target's y is not in the notes: the entity ticket reads `EntityGoldenEye#targetStructure` (lines 77-101) once for it.
- The target is set by the server only. After a reload there is no target (not saved).

#### Time and end (the server tick)

- Each tick: the smoother (see Flight) moves the eye toward its target.
- At the 62nd tick, or as soon as the entity has no target after a reload, or when its owner is gone: the eye drops one item at its place (the stack copy) and is removed. The conductor's decision: after a reload the eye drops as its item at once, as the original does.
- Every other end leaves exactly one item too: a player who changes dimension, the chunk unloading, the server stopping (`server_stopping`), the entity leaving the level for any reason (`entity_leave_level`). The ends that remove the entity without the drop (an entity removed by a command or a kill) are the same end: drop, then remove.
- Sound: the `random.bow` sound was played when it was thrown (the item), not at the end.

### Flight

The smoother is the one in crane's `EntitySmoothMove` (`MoveSmoother`). The eye uses it as a small copy in `src/eye/flight.rs` (pure Rust), because the crane part has no ticket for it yet; when crane gets one, the eye uses that and this copy goes. Numbers:

- Server: damp 0.5, cutoff 5.0 blocks, snap (teleport to the target) above 128.0 blocks, minimal 0.01 (snap and zero velocity under it).
- Client (the drawing side only): damp 0.25, cutoff 1.0, snap 8.0, minimal 0.01.
- Each tick: the position moves with collision (`entity_move_self`) by motion + clamped delta * damp; the result is never stored in the motion fields, so no speed builds up: each tick covers half of the way left, at most 2.5 blocks. No drag, no velocity cap: the speed is bounded by the cutoff and snap (the conductor's decision, no extra guard).

## Recipes

### golden_eye_recharge_recipe (class `GoldenEyeRechargeRecipe`, id `openblocks:golden_eye_recharge`)

- Shapeless: one golden eye (any damage) plus one or more ender pearls (`Items.field_151079_bi`, `minecraft:ender_pearl`).
- Valid when the eye's damage minus 10 times the pearls is at least 0.
- Result: a copy of the eye with damage minus 10 for each pearl. The `Structure` tag is kept.
- Registered as a crafting kind (`register_crafting_recipe_serializer`) in the recipe sorter.

### The crafted eye, used up (from the merged outline, `openblocks.md` Recipes)

- Shaped: 8 gold nuggets (`c:nuggets/gold`) around one ender eye (`field_151061_bv`, `minecraft:ender_eye`), one eye with damage 100 out: used up, it has to be charged with ender pearls first (Config.java 782-786).

## Drawing

- `EntityGoldenEyeRenderer` (14-35): the eye's icon 0 (the item's sprite) drawn flat, 13 by 13, scale 1/6. Its yaw and pitch are interpolated between the ticks. The texture is the block atlas. Rendering draws the item's sprite at the entity's position; no model.
- The client's copy moves with the client smoother (the constants above).

## Hooks

| Piece | Java | Hook (kind) | Side |
|---|---|---|---|
| Right click in the air, sneak check | `ItemGoldenEye#onItemRightClick` | `use_item` (item), `player_is_secondary_use_active` | server |
| Learn the nearest structure of the list | `tryLearnStructure` | `level_find_nearest_structure` (once per list entry) | server |
| Throw: the same check, the spawn | `trySpawnEntity` | `level_find_nearest_structure`, `level_spawn_entity` | server |
| Throw sound | `playSoundAtEntity` | `level_play_sound` (or `level_play_seeded_sound`) | server |
| Tooltip | `addInformation` | `tooltip` (item) | client |
| Structure tag, damage | the NBT | `custom_data`, `set_custom_data` | both |
| Max stack 1, max damage 100 | `ItemGoldenEye` constructor | `items` (the item's declaration) | both |
| Creative stacks | the tab | `build_creative_mode_tab_contents` | client |
| The flying entity | `EntityGoldenEye` | `declare_general_entity`, `general_entity_tick`, `entity_move_self`, `entity_teleport_to`, `entity_set_velocity`, `entity_remove` | server |
| Its box (size 0.02) | `setSize` 0.02 | `declare_general_entity` (the size), `entity_set_render_bounding_box` (the draw box) | both |
| The end's drop | `setDead`, `dropItem` | `level_spawn_item` | server |
| Drawing | `EntityGoldenEyeRenderer` | `register_entity_renderers` | client |
| Recharge | `GoldenEyeRechargeRecipe` | `register_crafting_recipe_serializer` | both |

## For base

- Display names, from the jar's lang file (copied by base-content, not checked here): the item `Golden Eye`, the recipe's name as shown in the book (lang not checked).
- Lang key `openblocks.misc.locked` (the tooltip line, text not checked).
- Creative tab: `OpenBlocks` (base's place). Two stacks of the item: damage 0 and damage 100.
- Texture: the item's sprite `golden_eye` (texture name `golden_eye`; the file path in the jar not checked). The flying eye draws the same sprite.
- Sound: `random.bow` (a vanilla sound; the port's sound id not checked).
- Recipe tags: `c:nuggets/gold` (the names file).

## Open questions

- The eye's damage: the port writes it through the item's durability (the damage of the stack). The engine's setter for the damage value is not checked (the hook search found only wear and the default durability). If no setter exists, the damage goes into the tag `Damage` and the item bar is drawn with `item_bar`. Engine gap to check before the code ticket.
- The radius for the structure search: 100 chunks (conductor's decision, as `/locate`).
- One click asks the list's entries one by one (at most eight searches). The conductor said one search per click; the port reads it as one click, eight engine calls, none per tick. Confirm.
- The eye's target y (`targetStructure` 77-101): not in these notes; the entity ticket reads it once.
- The lang texts (the name, the lock text, the recipe name) are not checked: base-content copies them.
- Crane's smoother: the eye keeps its own copy in `src/eye/flight.rs` until a crane ticket for `EntitySmoothMove` exists.
- The sound call: `level_play_sound` takes the players in range (16 blocks); the Java's `playSoundAtEntity` is the entity overload. Whether the port needs the entity overload is not checked.

## Conductor's answers (they win over the open questions above)

- Damage: `ItemStack::set_damage`. No engine gap.
- One click asks the list's entries one by one; then the item rests for 20 ticks (the engine's item cooldown), because each search may take long.
- The target: eye height; under 16 blocks of horizontal distance eye height minus 4 above the owner's own column, pitch 90; else 6 blocks toward the structure, yaw atan2(dx, dz). A distance of 0 counts as near (the Java divides by 0).
- The smoother is crane's (`crate::crane::smooth`, ticket `crane-smooth-move`); no copy.
- The client shows portal particles around the eye each tick.

### gadgets

# OpenBlocks: group `gadgets` (part gadgets)

Eight hand items, the dropped brick (`BrickManager`, with the tasty clay that adds to it and the B key that drops it), the first-join info book grant, the lore generator, and the sound events the sonic glasses draw. No block, no block entity, no entity. Source: OpenBlocks 1.7.10-1.6 (Agrarian Skies 2 pack). Java paths are under `assets/decompiled/OpenBlocks-1.7.10-1.6/openblocks/`; OpenMods helpers under `assets/decompiled/OpenModsLib-1.7.10-0.10.1/openmods/`. Registry: `OpenBlocks.java` lines 560-561 (sonicglasses), 574-575 (slimalyzer), 592-593 (tasty_clay), 598-599 (cursor), 600-601 (info_book), 602-603 (devnull), 606-607 (pedometer), 610-611 (wrench); the brick achievement and stat 269-281.

Vanilla names: a `field_...` code is looked up in `planning/mods/openblocks.names.md` (1.7.10 names). The names used below are those of that table.

Left out: the changelog pages (`ChangelogBuilder`, `ChangelogPage`, `GuiInfoBook.createChangelogPages`, and the `latestChangelog` tag in `EntityEventHandler`). The MetasGeneric `cursor` metadata is left out (decision 1); the `cursor` item here is `ItemCursor`, a separate registered item. The info book's block and item pages come from `PageBuilder` (other groups' content).

## Settings (Config.java)

| Key (category / name) | Field | Default | Note |
|---|---|---|---|
| `features` / `infoBook` | `spamInfoBook` | true | Every player gets the info book on first join (see the info book join feature). On-line modifiable. |
| devnull (comment at 365) | `devNullSneakGui` | true | Right click in air opens the devnull's screen only while sneaking. |
| `cursor` / `cursorMaxDistance` | `cursorDistanceLimit` | 64 | Max distance the cursor reaches. Decision 4: the default stays 64, the port cuts it at 128. |
| `glasses` / `opacity` | `sonicGlassesOpacity` | 0.95 | 0.0 no change to the world, 1.0 fully obscured. On-line modifiable. |
| `glasses` / `useTexture` | `sonicGlassesUseTexture` | true | Obscure with the texture `glasses_obsidian.png` instead of a flat colour. |
| `loot` / `sonicGlasses` | `sonicGlassesLoot` | false | Adds the glasses to the dungeon chest. |
| `tomfoolery` / `sillyLoreDisplay` | `loreDisplay` | 1 | Lore tooltip: 0 hidden, 1 visible with ALT, 2 always (read by the enchant group's LoreFlimFlam). |
| brick key | `soSerious`, `fartTypying` | not checked | Read by the brick key's test; their defaults are not in the read lines. |

Config lines read: 136-141, 177-180, 243-245, 313-315, 324-327, 365-367.

## Recipes (Config.java)

Shaped recipes match a block by any colour, an item stack by its exact metadata (the names file's rule). Shapeless recipes match a block or item by metadata 0 only.

| Item | Recipe | Lines |
|---|---|---|
| slimalyzer | shaped, `igi` / `isi` / `iri`: `i` ingotIron (`c:ingots/iron`, 6 cells), `g` paneGlass (`c:glass_panes`), `s` slimeball (`c:slime_balls`), `r` dustRedstone (`c:dusts/redstone`) | 711-716 |
| pedometer | shaped, `www` / `rcr` / `www`: `w` plankWood (`minecraft:planks`, 8 cells), `r` dustRedstone, `c` clock (`field_151113_aN`) | 814-818 |
| devnull | shapeless, cobblestone (`c:cobblestones`) + apple (`field_151034_e`) -> 1 devnull | 803-806 |
| tasty_clay | shapeless, clay_ball (`field_151119_aD`) + milk_bucket (`field_151117_aB`) + brown dye (`ColorMeta.BROWN` on `field_151100_aR`, meta 3) -> 2 tasty clay | 789-792 |
| wrench | shaped, `i i` / `iii` / ` i `: `i` ingotIron (6 cells); the original's `iii` / `iii` is vanilla's iron bars, changed by the user's decision | 833-835 |
| info_book | shapeless, clay_ball (`field_151119_aD`) + book (`field_151122_aG`) -> 1 info book | 799-801 |
| cursor | shaped, `w  ` / `www` / `www`: `w` a white wool stack (`ColorMeta.WHITE` on `Blocks.field_150325_L`; an item-stack ingredient, so white only), 7 cells -> 1 cursor | 794-797 |
| sonicglasses | shaped, `ihi` / `oso` / `   `: `i` ingotIron, `h` iron_helmet (`field_151028_Y`), `o` obsidian (`field_150343_Z`), `s` stickWood (`c:rods/wooden`) | 657-663 |

Dropped brick: no recipe. The brick is the vanilla brick item (`field_151118_aC`).

## Systems

- `slimalyzer`: `ItemSlimalyzer` (the chunk-based detector; two states).
- `pedometer`: `ItemPedometer` and the tracker `PedometerHandler` (per-player state, data, speeds).
- `devnull`: `ItemDevNull` (one held stack, nesting depth, pickup absorb) and its screen `GuiDevNull`, container `ContainerDevNull`, renderer `ItemRendererDevNull`.
- `tasty_clay`: `ItemTastyClay` (food that adds one brick to the player).
- `wrench`: `ItemWrench` (rotates blocks by the clicked face).
- `info_book`: `ItemInfoBook` and the book screen `GuiInfoBook` with `IntroPage`, `TocPage`; the first-join grant in `EntityEventHandler`.
- `cursor`: `ItemCursor` (remembers a block, activates it from afar) and `GuiOpenHandler` (lets a held cursor open containers).
- `sonicglasses`: `ItemSonicGlasses` (helmet armour) and `ModelSonicGlasses`.
- `brick_manager`: `BrickManager` and `BowelContents` (the brick count per player; drop on death; drop on the BOO action) and the client key `KeyInputHandler` (B).
- `lore_generator`: `LoreGenerator` (names and lore sentences from grammars).
- `sound_events`: `SoundEventsManager` and `SoundIconRegistry` (the sounds the worn glasses show).

## Registry

Items (8): `slimalyzer`, `pedometer`, `devnull`, `tasty_clay`, `wrench`, `info_book`, `cursor`, `sonicglasses`. Each sets the `tabOpenBlocks` tab in its constructor (`ItemCursor` lines 18-21 too).

Screens (2): `GuiDevNull` (devnull, opened by `OpenBlocksGuiHandler` `GuiId.devNull`, `createDevNullContainer` 16-18, 39-44) and `GuiInfoBook` (info_book, client only).

Not registered here: the dropped brick (vanilla item), the lore (text).

## Hooks

Engine hooks found with `make hook-find`. A missing one is a follow_up to `horizon:`.

- `on_item_use_first` (server replace): wrench (`onItemUseFirst`), devnull (`onItemUseFirst`).
- `use_on` (both replace): devnull (`func_77648_a`, onItemUse), cursor (`func_77648_a`, records the block).
- `use_item` (both replace): pedometer, devnull, info_book, cursor (`func_77659_a`, onItemRightClick; the cursor's activation is server only).
- `use_duration` (both listen): the cursor's 50 ticks (`func_77626_a`).
- `can_eat_v2` (both replace): tasty_clay is always edible (`setAlwaysEdible`).
- `consume_effect` (server listen): tasty_clay adds one brick when eaten (`onFoodEaten`).
- `inventory_tick` (server listen): slimalyzer's check each tick (`func_77663_a`, server side).
- `item_model_select_property` (client listen): the slimalyzer's on/off icon by its damage; the pedometer's moving/still icon by the player's velocity (`getIcon`), through `item_model_property`.
- `client_tick_post` (client listen): the pedometer's per-tick update on the client for a hotbar stack (`updatePedometerData`, the Java's client-only path).
- `player_persistent_data` and `player_set_persistent_data` (host) plus `entity_constructing` (both listen): the per-player state (`Pedometer`, `Bowels`) kept with the player. The Java keeps them as extended properties (`registerExtendedProperties`); the engine's persistent player data is the nearest match.
- `living_drops` (server cancel): the brick drops on death (`onEntityDeath`).
- `entity_join_level` (server cancel): the first-join info book grant (`EntityEventHandler.onEntityJoinWorld`). `player_logged_in` (server listen) is the simpler option if the every-join timing is not needed; the flag makes both give once.
- `entity_play_sound` (host): `openblocks:slimalyzer.signal` at the entity, `openblocks:pedometer.use` at the player, `openblocks:best.feature.ever.fart` at the player.
- `chat_line` (host NetworkClientHost): the pedometer's chat lines, shown on this client only.
- `local_equipment` (host PlayersClientHost): the local player's helmet (armour slot) for the glasses' check.
- `play_sound_source` (client listen): the sounds the overlay records (after the engine set pitch, volume and position).
- `render_level_stage` (client listen): the overlay's dimming and sound icons.
- `mod_screen_open` (host ScreensClientHost): opens the book screen.
- `screen_render_foreground` (client listen): the book's foreground, where the book needs it.
- `register_special_model_renderer` (client listen): the devnull's renderer (cube and held stack).
- `menu_screen` (client replace, menu part): lays out the devnull container's screen (one big slot at slot 0).
- `menu_slot_rules` (both listen) and `menu_slot_pickup` (both listen): the devnull's one slot and the protected hotbar slot (`func_82869_a`: the player cannot take it).
- `container_opened` (server cancel): the cursor's `GuiOpenHandler` allows containers to open while the cursor is held (the Java sets `Result.ALLOW`; whether the hook can allow past a reach check is not checked).
- `register_key_mapping` (registrar) and `key_mapping_matches` (host ClientInputClientHost): the brick key.
- `client_tick_post` (client listen): the brick key's press edge, read each tick (the Java reads the key in `KeyInputEvent`; the port reads it per tick).
- `serverbound_packet_body` (server cancel): the BOO action the client sends to the server (`PlayerActionEvent`: a mod packet whose body is one type number).
- `living_swing` (host LivingBackendMut): the wrench's arm swing (`player.swingItem`, `func_71038_i`).
- `entity_is_shift_key_down` (host EntitiesBackend): the sneak check (`func_70093_af`, isSneaking).
- `player_container_open` (server listen): observed; not needed for the Java path.
- `item_container`, `item_container_insert`, `item_container_extract` (devnull): the one held stack (`ItemInventory(stack, 1)`, slot 0) lives in the item.
- `player_open_mod_menu` (devnull, from the right click in air, server) and `player_back_mod_menu_slots` (the devnull's one slot over its own storage, and the protected hotbar slot).
- `item_picked_up` (devnull, listen) with `item_entity_set_never_pickup` or the item entity change there: the absorb zeroes the picked stack when all of it fits.
- `level_use_item_on_block` (cursor, activation from a distance through the block's own use).
- `block_state_rotated` (wrench): the wrench turns a block by writing its state with another facing (the clicked face's rotation; `block_state_rotated` is the vertical-axis form).
- `level_seed` (slimalyzer): the per-chunk value is the seed-based arithmetic of the chunk (decision: the slime chunk rule), so the chunk read is deterministic.
- `head` display (sonicglasses): the glasses are worn in the head slot and drawn with their own model there (the `head` display of the item model).

Gaps (follow_ups for `horizon:`):

- `horizon: a stack's custom tag` - the cursor writes dimension, x, y, z and side into the stack's tag (`getItemTag`); no hook names a stack's tag. Not in the found list; the port needs an item data component for it.

## For base

Shared files this part needs from `base` (never in a ticket's `files`):

- Display names (en_US lang keys, `en_us.json`): slimalyzer, pedometer, devnull, tasty clay, wrench, info book, cursor, sonic glasses; the brick key `openblocks.keybind.drop_brick` and category `openblocks.keybind.category`; the info book pages' keys (`openblocks.gui.credits.*`, `openblocks.gui.bkey.*`, `openblocks.gui.restore_inv.*`, `openblocks.gui.config.*`, `openblocks.gui.blocks`, `openblocks.gui.items`, `openblocks.gui.misc`); the pedometer keys `openblocks.misc.pedometer.*` (spelled as the original: `straght_line_distance` and `straigh_line_speed` keep the typos); `openblocks.misc.hidden_lore` (enchant group).
- Creative tab `tabOpenBlocks`: all eight items.
- Textures (`asset-map.json`): slimeoff (slimalyzer off; the on icon name not checked), pedometer_still, pedometer_moving, devnull, devfull, devzerooverzero, yum_yum, info_book, glasses.png (`openblocks:textures/models/glasses.png`), glasses_obsidian.png, bookimage.png (`openblocks:textures/gui/bookimage.png`), wrench (`textures/items/wrench.png`).
- Sounds (`sounds.json`): `openblocks:slimalyzer.signal`, `openblocks:pedometer.use`, `openblocks:best.feature.ever.fart`.
- Tags: none of the eight items is a tool or a climbable block; `ItemWrench` is held full 3D (`func_77662_d`), a data flag, not a tag.

## Items

Every item below has two contract tickets, a data ticket `gadgets-<name>-content` and a code ticket `gadgets-<name>`.

### slimalyzer
- Class `ItemSlimalyzer` (extends `Item`). Registry `slimalyzer`, texture `slimeoff` (the `on` icon name: the names in `func_94581_a`, not checked). Tab `tabOpenBlocks`. Stack size: none set in the constructor, the item's default.
- Icons: damage 0 gives `off`, any other damage gives `on` (`getIconFromDamage`).
- Behaviour, server side only, each inventory tick (`func_77663_a`): a holder gives the chunk under it; `chunk.getRandomWithSeed(987234911L).nextInt(10) == 0` sets damage 1 (on), else 0 (off). So one chunk in ten is on. When damage goes from 0 to 1, `openblocks:slimalyzer.signal` plays at the holder (volume 1, pitch 1). No holder: damage 0.
- The state is the stack's damage, so every stack in one chunk shows the same state.
- Recipe: see the table. No settings.

### pedometer
- Class `ItemPedometer` (extends `Item`), max stack 1 (`func_77625_d(1)`). Registry `pedometer`, texture `pedometer_still`. Tab `tabOpenBlocks`.
- Icons: `openblocks:pedometer_moving` when the player's velocity squared (x, y, z) is above 0.01, else `openblocks:pedometer_still` (`getIcon`).
- Right click in air (`func_77659_a`): the client acts; the server plays `openblocks:pedometer.use` at the player (volume 1, pitch 1). Sneaking resets the tracking and says `openblocks.misc.pedometer.tracking_reset`. Not sneaking and not running: start (`state.init`), says `tracking_started`. Running: the data, as chat lines (on the client):
  - `start_point`: three numbers `%.1f` (x, y, z of the start);
  - `speed` (current), `avg_speed`, `total_distance`, `straght_line_distance` (typo kept), `straigh_line_speed` (typo kept), `last_check_speed`, `last_check_distance`, `last_check_time`, `total_time`.
  - Units (OpenMods `Units`): distance `DistanceUnit.M` formats `%.0f m`; speed `SpeedUnit.M_PER_TICK` formats `%.2f m/tick`. Both are the unit's factor times the value.
- Per tick update (`func_77663_a`): on the client, for a stack in hotbar slots 0-8, `PedometerHandler.updatePedometerData(player)` runs.
### pedometer_tracker
- Class `PedometerHandler`, in the same ticket as the pedometer item:
  - Player state under the key `Pedometer`; created on demand (`getProperty`).
  - `PedometerState`: `totalDistance`, `startTicks`, `startPos`, `prevTickPos`, `prevTickTime`, `lastCheckPos`, `lastCheckTime`, `lastResult`, `isRunning`. `reset` clears all but the start (stops, last result null, last check null, prev tick null). `init` sets the start point, the start time and the last check to now, and running. `update` (only while running): adds the step to `totalDistance` and makes the new `PedometerData`. `saveNBTData` and `loadNBTData` key names: not checked in the read lines.
  - `PedometerData`: `startingPoint`, `totalTime` (ticks from start), `totalDistance`, `straightLineDistance` (start to now), `lastCheckDistance` (to `lastCheckPos`), `lastCheckTime` (ticks since the last check), `currentSpeed` (step / ticks). `averageSpeed` = totalDistance / totalTime, 0 at 0 ticks; `straightLineSpeed` = straightLineDistance / totalTime; `lastCheckSpeed` = lastCheckDistance / lastCheckTime, 0 at 0.
  - As read: `update` never moves `lastCheckPos` or `lastCheckTime` (set only in `init` and `reset`), so the last-check values measure from the start. The port keeps it and the contract says so.
  - Ticks: the level's tick count (`OpenMods.proxy.getTicks(world)`).
  - The state lives on the client only in the original (started by the client's right click, updated by its inventory tick). That is the design; the port keeps it.
- No settings.

### devnull
- Class `ItemDevNull` (extends `Item`), max stack 1 (`func_77625_d(1)`) in its constructor. Registry `devnull`. Tab `tabOpenBlocks`. Icons `openblocks:devnull` (transparent), `openblocks:devfull` (full), `openblocks:devzerooverzero` (overload).
- Holds one stack in its own tag: `ItemInventory(stack, 1)` reads the stack's tag (`ItemUtils.getItemTag`), slot 0 (the sub-tag key is in OpenMods `ItemInventory`).
- `STACK_LIMIT` 5 is declared; the read code does not use it (not checked elsewhere).
- Match for absorbing: same item, damage and NBT (`StackEqualityTesterBuilder`: useItem, useDamage, useNBT).
- Depth (`calculateDepth`): 1 for an empty or non-devnull stack, plus one per devnull held. The devnull's inventory accepts a stack only when its depth is below 7 (`DevNullInventory.func_94041_b`). Inserting a stack of depth above 5 gives the achievement `stackAchievement` (advancement hook not checked).
- Right click in air (`func_77659_a`, server): opens the screen when `devNullSneakGui` is off or the player sneaks. The container's protected slot is the devnull's own hotbar slot (`player.inventory.currentItem`).
- Right click on a block:
  - `onItemUseFirst` (server): with a block item inside, the target cell is the clicked block, except: a snow layer (`snow_layer`, `field_150431_aC`) makes the side up; a clicked block that is not replaceable moves the cell one step along the clicked face. If the block cannot be placed there (`World.canPlaceEntityOnSide` false), the click stops and returns true. If it can be placed, the click falls through to `func_77648_a`.
  - `func_77648_a` (onItemUse): with a block item inside, its own onItemUse runs on the contained stack through `PlayerItemInventory(player, 1)` (the held slot); a count of 0 clears the slot and marks the inventory changed. With anything else inside, returns true and nothing happens.
- Pickup absorb (`onItemPickUp`, `EntityItemPickupEvent`): for each devnull in the player's inventory that holds a matching stack, `ItemDistribution.tryInsertStack(inventory, 0, picked, canMerge true)`: an empty slot takes up to the inventory's stack limit (the whole stack, then the picked count is 0); a matching slot takes up to its free space. If the picked stack is empty afterwards the search ends; otherwise, when a devnull absorbed something, the pickup is zeroed.
- Screen (`GuiDevNull`, `BaseGuiContainer`): one big slot (`GuiComponentPanel.bigSlot`) for slot 0. Container (`ContainerDevNull`): one slot at (80, 22); the player's inventory from (8, 55); the protected slot cannot be taken or dropped (`func_75144_a` with modifier 2, and the slot's `func_82869_a`).
- Renderer (`ItemRendererDevNull`, client): the cube (display list) in hand and on the ground, with a block item inside drawn small on top (`renderInHandStack`). In the inventory: the transparent icon, the held stack's icon and its count (`renderInventoryStack`). A counter stops recursion at depth 5 (`counter.enter() < 5`): past it, the inventory shows the overload icon (`renderOverload`).
- Settings: `devNullSneakGui`.

### tasty_clay
- Class `ItemTastyClay` (extends `ItemFood`): `super(1, 0.1F, false)`: food 1, saturation 0.1, not wolf food. `setAlwaysEdible` (`func_77848_i`). Registry `tasty_clay`, unlocalized `tasty_clay`, texture `yum_yum`. Tab `tabOpenBlocks`. Stack size: the item's default.
- Eaten (`onFoodEaten`, `func_77849_c`, no side check): `BrickManager.getProperty(player)` (if present) gets `brickCount++`.
- Recipe: see the table.
- Hooks: `can_eat_v2` (always edible), `consume_effect` (the brick), `use_duration` (food time: the item's default).

### wrench
- Class `ItemWrench` (extends `Item`), max stack 1 (`func_77625_d(1)`), held full 3D (`func_77662_d` true). Registry `wrench`. Tab `tabOpenBlocks`. Texture: the registry gives none (default).
- Sneak-only blocks (`sneakOnly`, filled in the constructor): `BlockLever`, `BlockButton`, `BlockChest` (their ids are not in the names table; the port maps them to the lever, button and chest blocks). A non-sneaking click on one of them is left to the block.
- `doesSneakBypassUse` true: a sneaking player's wrench click reaches the wrench first (`right_click_block` is the nearest hook; the exact semantics are not checked).
- Click (`onItemUseFirst`): no block -> nothing. A sneak-only block without sneaking -> nothing. Else the clicked face is the rotation axis (`ForgeDirection.getOrientation(side)`); when the block's `getValidRotations` contain it and `block.rotateBlock` on it succeeds, the player swings (`func_71038_i`) and the click is consumed on the server (returns `!isRemote`, so the client returns false). Otherwise nothing.
- The turn is written as the block's state with another facing (`block_state_rotated`); the block's valid rotations come from its own code.
- Recipe: see the table. No settings.

### info_book
- Class `ItemInfoBook` (extends `Item`), tab `tabOpenBlocks`. Registry `info_book`, unlocalized `info_book`, texture `info_book`.
- Right click in air (`func_77659_a`): on the client only, opens `GuiInfoBook`; returns the same stack.
- Screen `GuiInfoBook` (a `ComponentGui`, root `GuiComponentBook`, `createRoot` 67-114). Pages in order:
  1. a blank page, then `IntroPage` (an image 95 x 70 from `openblocks:textures/gui/bookimage.png`, UV rectangle in `iconImage`);
  2. credits (`TitledPage` `openblocks.gui.credits.title` and `.content`);
  3. contents, `TocPage` (margin 20, line width 140, start height 70, line height 15): one line per section with its page;
  4. section `openblocks.gui.blocks`: the block pages from `PageBuilder` (other groups), then aligned to even;
  5. section `openblocks.gui.items`: the item pages from `PageBuilder`;
  6. section `openblocks.gui.misc`: config page (`openblocks.gui.config`); restore-inventory page with a folder button (`openblocks.gui.restore_inv`, the save folder from `getSavePath`); the B-key page (`openblocks.gui.bkey`); the unstable page (`openblocks.gui.unstable`, only when the explosive enchantment exists), the last-stand page (`openblocks.gui.laststand`) and the flim-flam page (`openblocks.gui.flimflam`), each only when its enchantment exists (enchant group);
  7. section `openblocks.gui.changelogs`: left out.
- The book's size is the built book's width and height.
- Hooks: `use_item`, `mod_screen_open`, `screen_render_foreground`.

### info_book_join
- `EntityEventHandler.onEntityJoinWorld` (`EntityJoinWorldEvent`, lines 65-89): when `spamInfoBook` is on, the world is server side, and the joining entity is a player: the player's persistent tag `OpenBlocks` (`PlayerUtils.getModPlayerPersistTag`) is read; if `givenManual` is not set and the info_book item exists, a new info book goes into the player's inventory (`inventory.addItemStackToInventory`); if the inventory is full it is dropped at the player's feet (`BlockUtils.dropItemStackInWorld`). Then `givenManual` is set true.
- Each player gets it once, whatever the number of joins. The changelog tag `latestChangelog` in the same handler is left out.
- Hook: `entity_join_level` (server cancel); `player_logged_in` is the simpler option (the same result, since the flag guards it).

### cursor
- Class `ItemCursor` (extends `Item`). Registry `cursor`. Tab `tabOpenBlocks`. Max use duration 50 ticks (`func_77626_a`).
- Use on a block (`func_77648_a`, both sides): writes dimension, x, y, z and the clicked side into the stack's tag (`ItemUtils.getItemTag`); returns true.
- Right click in air (`func_77659_a`, server only): when the stack's tag has x, y, z and dimension, the player is in that dimension and the block is loaded (`world.func_72899_e`), `clickBlock`:
  - the block is not air and the player's distance to it is below the cursor distance limit: 64 by default, cut at 128 (decision 4);
  - creative: `block.onBlockActivated(world, x, y, z, player, side, 0, 0, 0)` runs, free;
  - survival: cost = `(int) max(0, distance - 10)` experience points; when `EnchantmentUtils.getPlayerXP` (levels plus progress) is at least the cost, the block is activated and `addPlayerXP(-cost)` takes the cost away. Otherwise nothing.
- Port: the cut at 128 is the bound on the distance setting, so a huge setting cannot stall the game (policy 2).
- `GuiOpenHandler.onGuiOpen`: while the held (main hand) stack is the cursor, the container open is allowed (`Result.ALLOW`).
- Recipe: see the table. Settings: `cursorDistanceLimit`.

### sonicglasses
- Class `ItemSonicGlasses` (extends `ItemArmor`): `super(ArmorMaterial.IRON, 2, 0)`: iron armour material (its durability and defence numbers are the material's, not read here), render index 2, armour type 0 (helmet). `isValidArmor` only for type 0. Registry `sonicglasses`. Tab `tabOpenBlocks`.
- Worn in the helmet slot. The armour model `ModelSonicGlasses` (a `ModelBiped`: an 8 x 8 x 8 head, a 10-wide bar, two lens frames, arms off; the head part is drawn, `DELTA_Y` 0). Armour texture `openblocks:textures/models/glasses.png` (`getArmorTexture`). The model is kept on the item.
- Loot: with `sonicGlassesLoot`, the glasses go into the dungeon chest (min 1, max 1, weight 2).
- Recipe: see the table. Settings: the three glasses keys.
- The worn effect is `sound_events`, a separate ticket.

### brick_manager
- `BrickManager` (`rubbish` package; key `Bowels`). Per-player `BowelContents` with `brickCount`, saved as `Bricks` (`saveNBTData`/`loadNBTData`).
- Created for each player when constructed (`onEntityConstruct`, `EntityConstructing`).
- Death (`onEntityDeath`, `LivingDropsEvent`, server only): `min(brickCount, 16)` bricks (`createBrick` each) join the drops.
- The BOO action (`onPlayerScared`, `PlayerActionEvent` type BOO from the client, server side): `openblocks:best.feature.ever.fart` plays at the player (volume 1, pitch 1). When `canDropBrick` is true (creative, or one brick taken off the count), a brick is dropped with pickup delay 20 (`drop.field_145804_b = 20`), the achievement `brickAchievement` and the stat `brickStat` +1 (`openblocks.dropped`).
- `createBrick`: a brick (`field_151118_aC`) from `ItemUtils.createDrop(dropper, brick)`, put 0.75 blocks behind the dropper (direction `(cos, sin)(yaw in radians - pi/2)`), velocity 0.5 that way and 0.2 up.
- `soSerious`/`fartTypying`: see the settings table.

### brick_key
- Key mapping `openblocks.keybind.drop_brick`, default key code 48 (B), category `openblocks.keybind.category` (`KeyInputHandler` line 25-26).
- Edge: the press counts once; the flag is cleared when the key is up (`brickKeyPressed`). On the press edge, when `isNastyStuffAllowed()` (not `soSerious`, and `fartTypying` or no screen open), it sends `PlayerActionEvent(BOO)` to the server (`sendToServer`).
- The event is one type number (`ByteUtils.writeVLI` of the type's ordinal; BOO is 0).

### lore_generator
- Class `LoreGenerator` (`rubbish` package, static).
- `generateName()`: a hero-style name from the grammar `createHeroGenerator` (lines 31-175), no parameters.
- `generateLore(playerName, itemName)`: a lore sentence from `createLoreGenerator` (lines 177-304), parameters `player` and `item`.
- `generate`: the output is capitalised, and runs of whitespace are cut to one space.
- Users: `LoreFlimFlam` (enchant group: `SillyLore` lines, split into 30-character words) and `RenameFlimFlam` (a name cut to 64 characters).
- Randomness: one shared unseeded `Random`; the port uses the engine's RNG.
- `main(argv)` (306-316) prints the combination count: a dev tool, not ported.
- The grammars are the data. Their library is OpenMods' `IGenerator` (`generate(random, params)`, `count()`), read in OpenModsLib; the port writes its own template generator.
- No engine hook.

### sound_events
- `SoundEventsManager` (client singleton `instance`). Registered on the event bus only when the sonic glasses item exists (`ClientProxy` 196-198). `init()` registers the icons.
- Worn check (`isPlayerWearingGlasses`): the local camera entity's helmet (slot 3) holds an `ItemSonicGlasses`.
- Sound started (`onSoundEvent`, `PlaySoundEvent17`), when worn: the icon is `icons.getIcon(sound's id)`; a `SoundEvent` holds the sound, the icon, size `ln(volume + 1)` and the sound's position.
- Each client tick (`tickUpdate`): each event updates against the sound handler and is removed when no longer alive.
- Render (`renderEvents`, world last): only in first person (third-person option 0) and while worn: the world is dimmed (`dimWorld`, 90-154: opacity, or the texture branch when `sonicGlassesUseTexture`), then each event's icon is drawn as a billboard at the sound's position relative to the camera's interpolated position, with its alpha for the partial tick.
- `SoundIconRegistry` (443 lines, 16 methods): `registerDefaults` maps sound ids to icons by category (`MappedCategory`), mob sounds (`MobSounds`) and paths to skip (`SkipPath`); block icons from `makeBlockIcon`. The table is for the sound-overlay ticket to read in pieces.
- Settings: `sonicGlassesOpacity`, `sonicGlassesUseTexture`.

## Watch for

- `dimWorld` and the icon table are big: the sound-overlay ticket reads them in pieces.
- `cursorMaxDistance` is cut at 128 (decision 4).
- The pedometer's last-check values are as read; do not change them silently.
- The devnull's protected slot, insert depth 7 and achievement depth 5 are exact.
- The brick key is edge-triggered: one BOO per press.

### glider

# OpenBlocks: group `glider` (part glider)

The hang glider item, the entity it opens (ridden by its player, not a mount), the thermal lift and the variometer (client sound and three keys), the body tilt while flying and the glider's draw. Source: OpenBlocks 1.7.10-1.6 (Agrarian Skies 2 pack). Java paths are under `assets/decompiled/OpenBlocks-1.7.10-1.6/openblocks/`:

- `common/item/ItemHangGlider.java` (14-45), `common/entity/EntityHangGlider.java` (25-258), `common/IVarioController.java`, `common/Vario.java` (3-154), `common/BeepGenerator.java` (11-218)
- `client/bindings/KeyInputHandler.java` (13-78), `client/GliderPlayerRenderHandler.java` (9-20), `client/ClientTickHandler.java` (11-37, the per-frame update), `client/renderer/entity/EntityHangGliderRenderer.java` (12-90), `client/renderer/item/ItemRendererHangGlider.java` (15-55)
- Registry: `OpenBlocks.java` 554-555 (item `hangglider`), 343 (entity `Hang Glider`, id 701, tracking range 64, update frequency 1, velocity updates on). Recipe: `Config.java` 650. Setting: `Config.java` 368-374.

Side notation: **owner** = the player who has the glider out, on that player's own client; **server**; **other** = every other client. The entity's tick (`func_70071_h_`) has no side check: it runs on every side and moves that side's copy of the player.

Vanilla names: `planning/mods/openblocks.names.md`. Names not there are written as their code, marked "not in names.md".

### hangglider
- Class `ItemHangGlider` (extends `Item`). Registry name `hangglider`, creative tab `tabOpenBlocks`. No durability, no tool, no max stack size set (the item class default, not checked).
- Right click (`func_77659_a`, `onItemRightClick`, server only; the stack is returned unchanged, never used up):
  - if the server has a glider out for this player (`spawnedGlidersMap`), it is removed;
  - else one is spawned at the player's position with the player's pitch and yaw, and added to the world.
- Recipe (`Config.java` 650): shaped, one hangglider from `openblocks:gliderwing` (the base group's material, one id), `c:rods/wooden`, `openblocks:gliderwing`, as one row `wsw`.
- In the hand: no own draw while a glider of the holder is out (see hang glider render, the hand part).
- Settings: none of its own (the thermal setting is on the entity's feature).
- Not kept on save and reload: the glider is not written (`hang_glider`).

### hang_glider
- Class `EntityHangGlider` (extends `Entity`, implements the spawn-data interface). Registry name `hang_glider`, display name `Hang Glider`, id 701, tracking range 64, update frequency 1, velocity updates on.
- No `setSize` in the Java: the hitbox is the engine's default (not checked). Not pickable and not collidable: the Java does not override either (engine general-entity default off, matches).
- Who owns it: `player` is set by the item's spawn (server) or by the spawn data on other clients (`readSpawnData`, the player's entity id, an int; the id -42 is written when the owner is null and logs a warning). Clients keep a map from player to glider (weak keys and values in the Java; the port uses explicit removal, see Decisions).
- Spawn data: the entity writes the owner's id only. On a client, `readSpawnData` acquires the variometer controller only when the owner is the local player; an unknown id kills the entity at once.
- Attributes that are not saved: `func_70037_a` and `func_70014_b` are empty and the save check (`func_70039_c`, name not in names.md) returns false, so no glider is written to the world.
- Validity (`isGliderValid`, every tick on every side, and every frame on clients): valid while the owner is not dead, the glider is not dead, the owner's held item (`func_70694_bm`, the main hand) is a `hangglider`, and the owner's dimension (`field_73011_w.field_76574_g`) equals the glider's. Otherwise the glider removes itself (`func_70106_y`).
- Removal (`func_70106_y`): removes the player's record, and when the variometer controller is valid, kills its watchdog and releases it, clearing the vario counters.

#### Follow (where the glider sits)
- Server, each tick (`fixPositions(player, false)`): copies the owner's previous and current position, sets its position to the owner's position, then raises it by 1.2 blocks (`field_70163_u` and the previous and last-tick y, plus 1.2). Copies the owner's previous body yaw (`field_70760_ar`) and body yaw (`field_70761_aq`) to its previous and current yaw, and the owner's pitch (`field_70125_A`); none of these codes is in names.md. Sets its velocity to the owner's position change this tick.
- Owner's client, each rendered frame (`updateGliders`, from `ClientTickHandler.onRenderTickStart`, phase START, when a world exists): the same copy, but with no 1.2 offset for the local player (in 1.7.10 the own player's `posY` on the client is 1.62 above the feet, so the owner's glider and its noise are taken there). For other players the 1.2 offset applies, as on the server.
- A glider whose validity fails in the frame is removed on that client too.

#### Deployed (flying)
- Deployed = the owner is not on the ground (`field_70122_E`, not in names.md), not in water (`func_70090_H`) and not sleeping (`func_70608_bn`). Evaluated every tick on the server, written to the synced flag (watcher slot 17, a byte: 1 deployed, 0 not), and read by every client through that flag.
- Default flag value before any tick: 1 (deployed), so a new glider reads as deployed on the clients until the first server tick.
- The flag is server-set and read on each client; the port has no hook for a mod entity's own synced value (see gaps).

#### Flight, per tick while deployed (see `flight` for the numbers)
- Runs on every side (no side check). The numbers move the owner's copy of the player. The owner's client moves the owner (predicted); the server moves its copy with the same numbers (the Java's authority). Other clients run the same tick on a remote player, where the packets overwrite the change.
- The gate: the owner's vertical motion is below the glider's last target (`lastMotionY`, starts at 0). Only then does the flight act. Rising or slower falls are left alone.

### flight
- Vertical target = max(base + noise * coef, -0.32), in blocks a tick:
  - base -0.052 normal, -0.176 sneaking (the owner's sneak state, `func_70093_af`);
  - coef 0.4 when noise >= 0, 0.32 when noise < 0;
  - floor -0.32 in both cases. No ceiling in the Java.
- With thermal off, or noise 0: normal fall -0.052 a tick (-1.04 blocks a second), sneak -0.176 a tick, terminal -0.32.
- The target is written to the owner's vertical motion (`field_70181_x`, not in names.md) and to the glider's vertical motion, and kept as `lastMotionY`.
- Horizontal push added to the owner's horizontal motion (`field_70159_w`, `field_70179_y`, not in names.md), on top of what the game already does (vanilla air drag not checked here):
  - speed 0.03 blocks a tick normal, 0.1 sneaking;
  - x = cos(radians(head yaw + 90)) * speed, z = sin(radians(head yaw + 90)) * speed, where the head yaw is `field_70759_as` (not in names.md). The +90 makes it the facing direction.
- Fall distance (`field_70143_R`, not in names.md) set to 0 on each such tick, so the landing does not hurt after a glide. Not on a tick that does not pass the gate.
- Each such tick counts toward the variometer's five-tick window (`ticksSinceLastVarioUpdate`); the window's sum of the target values is kept (`verticalMotionSinceLastVarioUpdate`).
- Not deployed: the variometer's counters are cleared and its frequencies set to 0 and 0 (silent), when the controller is valid.
- Horizontal motion is not capped in the Java. Policy rule 2 (`planning/classic-bug-policy.md`) asks for a velocity guard: the port adds one (open question for its value).

### thermal lift
- Setting `Config.hanggliderEnableThermal` (category `hangglider`, key `enableThermal`, default `true`, on-line modifiable; `Config.java` 368-374). Off: noise 0 at every tick, so the flight is the no-lift one. It is read live each tick, while the variometer keys are registered only at client start (see variometer keys).
- Noise (`getNoise`, every tick, both sides):
  1. v = 2-octave perlin (`NoiseGeneratorPerlin`, built once per glider from `new Random(world seed element 6)`) at (posX/20, posZ/20) as floats, divided by 4. The perlin algorithm and the seed element (`func_83015_S().get(6)`) are not checked: vanilla 1.7.10 class, not in the decompiled jar, and `func_83015_S` is not in names.md. The port uses its own two-octave perlin on the world seed (`level_seed`) and says so.
  2. strong = v > 0.7 (checked before the envelopes; the perlin range is not checked, so strong may be rare or never).
  3. Height envelope: v *= min(max(y - 70, 0)/40, 1), then v *= min(max(136 + bonus - y, 0)/(26 + bonus/4), 1), bonus 100 when strong else 0. The constants `THERMAL_HEIGTH_MIN` 70, `_OPT` 110, `_MAX` 136, `_STRONG_BONUS_HEIGTH` 100 exist in the Java; the code uses the literals, so the numbers are the same.
  4. Day envelope on t = world time mod 24000 (`func_72820_D`, not in names.md): v *= min(t/1000, 1), then v *= min(max(12000 - t, 0)/1000, 1). Zero at t = 0, full from 1000 to 11000, zero from 12000 to 24000. Engine: `level_day_time` keeps counting past 24000; the port takes the modulus itself.
  5. Dimension: if the owner's dimension is not 0 (`field_71093_bK`), the noise is 0 (not checked beyond the overworld rule).
  6. Else, if it rains (`func_72896_J`, `level_is_raining`) and not strong: v = -0.5 where the biome at the owner's block column rains (`biomeRain > 0`, the biome's int rainfall, `func_76744_g`, not in names.md; snowy biomes have it too, so the port counts rain and snow of `level_precipitation_at`), else 0. This replaces the value, it is not multiplied.
- Clients and server both compute the noise from their own copy of the weather and the time; the Java has no sync for them (a desync risk, kept as the port's default: the port reads the server's weather value via the level hooks).
- Height numbers, worked: noise 0 below y 70; full at y 110; zero at 136 (not strong). Strong: full from 110 to 185, zero from 236.

### variometer
- Class `Vario` (singleton, client only), with `BeepGenerator` (the sound) and `IVarioController` (the glider's handle: setFrequencies, keepAlive, kill, isValid, release; a null controller `NULL` does nothing).
- State: enabled (default false), volume counter `varioVolume` (default 8, range 2 to 20 by 2), one controller per local glider; a new glider releases the old controller.
- Enabling: the switch key toggles it. Enabled and a controller: each flying tick calls `keepAlive` (the watchdog ping, `resetWatchdog` starts a watchdog thread when enabled and not running).
- Watchdog thread: wakes every 50 ms; each wake adds one to the missed count, and after 11 wakes with no ping (about 0.55 s) it stops and silences the beeper. It also ends when the variometer is disabled or the glider is killed.
- Update rule (`func_70071_h_`, flying tick, valid controller): the flying tick counter goes up and the target is summed; when the counter is above 4 (every fifth flying tick), the variometer receives the sum divided by 4.0 (the Java's `/ 4.0`, kept as is), then both counters reset.
- Frequencies (`updateVario`, v = that average):
  - v <= 0: v = max(v, -0.32); tone = (v + 0.32)/0.32 * 300 + 300 Hz (300 at -0.32, 600 at 0); beep rate 0.
  - v > 0: v = min(v, 0.4); tone = v/0.4 * 1400 + 600 Hz (600 at 0, 2000 at 0.4); beep rate = v/0.4 * 20 + 4 (4 at 0, 24 at 0.4).
  - The Java's `FREQ_MAX` 2000 and `BEEP_RATE_MAX` 24 are the upper ends of the same formulas.
- Beeper (`BeepGenerator`, a thread per start, the Java's audio line):
  - format 44100 Hz, 16-bit signed, mono, big-endian; one buffer is 5512 samples (0.12498866 s), written when the line has room (the Java's check compares the byte count `available()` with 5512, then writes 11024 bytes); the writer thread polls every 100 ms;
  - tone glide: the current tone moves toward the target by at most 50 Hz per buffer (`limit`), and within a buffer the frequency is linear from the buffer's start to its end (sweep rate k = (f1 - f0)/0.12498866). Phase is continued from buffer to buffer and kept modulo 2 pi;
  - sample = (short)(amplitude * sin(phase)), amplitude = max(volume * master sound, 2), where volume is the beeper's short (`varioVolume << 8`: 2048 at 8, the start, 512 at 2, 5120 at 20); master sound level 0 gives a zero buffer; both tones 0 give a zero buffer;
  - beep gate: samplesPerBeep N = (int)(44100 / beep rate), 0 when the rate is 0 (no gate, continuous tone). With N > 0: samples are on while the gate counter is below N, off after, and the counter resets after 2N (so the gate is on about N samples and off about N, a rate of about (beep rate)/2 gates a second);
  - start with no audio line available: a warning only; the variometer stays silent.
- Volume (keys): volume up adds 2 to `varioVolume` (max 20), volume down subtracts 2 (min 2); each sets the beeper volume (`varioVolume << 8`) at once. The starting volume is 2048 (8 << 8): the generator's field says 2560, but `Vario`'s constructor sets the volume at once.
- Nothing on the server. Nothing for other players: the controller is acquired only for the owner's own glider.

### variometer keys
- Registered at client setup (`KeyInputHandler.setup`), each only when `Config.hanggliderEnableThermal` is true at that time, in the category `openblocks.keybind.category`:
  - `openblocks.keybind.vario_switch`, code 47 (LWJGL key code; the letter it maps to is not checked against the engine's key names);
  - `openblocks.keybind.vario_vol_up`, code 0 (no key by default);
  - `openblocks.keybind.vario_vol_down`, code 0 (no key by default).
- Handled on `KeyInputEvent` (the Java's event bus) with an edge flag per key: a press (held state changes from up to down) fires once; holding does not repeat.
  - switch: toggles the variometer enabled flag;
  - volume up: `incVolume`; volume down: `decVolume` (the numbers above).
- The keys are not in the brick group: the brick key (`drop_brick`, code 48) is gadgets.
- Re-enabling the setting while running does not register the keys (setup runs once); turning the setting off does not unregister them (the noise is read live). The port matches this: keys at start, noise live.

### glider pose
- `GliderPlayerRenderHandler.onPlayerBodyRender` (`PlayerBodyRenderEvent`, the body draw of each player): if the player's glider is deployed (`EntityHangGlider.isGliderDeployed`, any player in the client's glider map), then:
  - three player fields are zeroed (`field_70754_ba`, `field_70722_aY`, `field_70721_aZ`; names not in names.md: not checked, and the port must find their meaning before it writes them);
  - the body is turned by glRotatef 75 with the axis (-1, 0, 0), that is a 75 degree lean about the x axis, forward for the player.
- Client only. Not drawn in plain first person (the 1.7.10 first-person view has no body model; in 26.x the `render_first_person_body` hook decides, not checked for this case).
- Engine: `set_player_pose` (client, listen: pose a player's body each frame) is the place for the lean; `set_local_body_yaw` and `set_local_body_yaw_previous` exist for the body yaw. Not decided here: see the hooks in the features file.

### hang glider render
- Renderer `EntityHangGliderRenderer` (per entity draw, client). Owner: `glider.getPlayer()`; skipped when the owner is null.
- Owner local flag: owner is the local player. First person: `gameSettings.thirdPersonView == 0`. Deployed: the glider's flag.
- Drawn when `!isLocalPlayer || !isFpp || isDeployed`: so the owner in first person sees it only while deployed.
- Transform: translate (x, y, z) of the entity; rotate 180 - yaw about y, where yaw = prev yaw to yaw interpolated by the partial tick, wrapped to [-180, 180).
- Offsets (after the yaw rotation):
  - owner, not deployed: (0, -0.2, 0.3); owner, first person, deployed: (0, 0.2, 0); owner, third person, deployed: (0, -0.8, -1.0);
  - other player, not deployed: (0, 0.2, 0.3); other player, deployed: (0, -0.5, -1.0).
- Not deployed: rotate 90 about x, scale x and z by 0.4 (y by 1). Deployed: no change.
- Geometry: one quad in the y = 0 plane, vertices (2.4, 0, 2.4), (-2.4, 0, 2.4), (-2.4, 0, -2.4), (2.4, 0, -2.4), UVs (1,1), (0,1), (0,0), (1,0); culling off while it is compiled (`glDisable 2884`, restored after); white colour. Compiled once into a display list (the port draws it as a mesh).
- Texture `openblocks:textures/models/hangglider.png` (path from the Java; the file is in the jar, the asset map is base's).

### hand item (the hang glider in the hand)
- `ItemRendererHangGlider.renderItem` (equipped and equipped first person only; `shouldUseRenderHelper` true): when no glider of the holder is out (`isEntityHoldingGlider` is false), the item's icon is drawn: translate (0, -0.3, 0), scale 1.5, rotate 50 about y, rotate 335 about z, translate (-0.9375, -0.0625, 0), then one 3D icon quad of thickness 0.0625. Terrain sheet when the stack's sprite number is 0, else the item sheet.
- While the glider is out, nothing of the item is drawn in the hand (the arm is not part of this renderer).

## For base
- Display names (`assets/openblocks/lang/en_US.lang` in the jar, not checked here): item `item.openblocks:hangglider` and the entity's name `Hang Glider` (EntityRegistry name, the Java's own). The keys `openblocks.keybind.vario_switch`, `openblocks.keybind.vario_vol_up`, `openblocks.keybind.vario_vol_down`, and the category `openblocks.keybind.category` (names not checked).
- Creative tab: `tabOpenBlocks`, the item's tab place.
- Textures: `openblocks:textures/models/hangglider.png` (the entity quad) and the item icon sprite `hangglider` (name of the jar's item texture not checked: base-textures reads the jar).
- Setting `hanggliderEnableThermal` (category `hangglider`, default true, on-line modifiable): a row of the base settings table (`base-config`).
- Material: `openblocks:gliderwing` (base's `base-materials-content-1`).
- No sounds in the jar for the variometer: it is synthesised (`open_audio_stream`).

## Engine features already found (do not report these as gaps)
`make hook-find TEXT="<name>"` prints each one's text.
- Right click with the item, no target: `use_without_item`. Spawn an entity: `level_spawn_entity` for a declared general entity (`declare_general_entity`, collidable off by default: `set_general_entity_collidable` is opt-in).
- Position each tick and read it: `entity_teleport_to` (the follow), `entity_position`, `entity_eye_position`, `entity_previous_position`; the entity's own tick: `general_entity_tick` (server).
- The owner's motion: on the owner's client `set_local_player_velocity` (predicted, no packet: the flight); on the server `player_set_velocity` (sends the change to the owner) and `entity_set_velocity` (the glider's own velocity).
- Fall distance: `entity_reset_fall_distance` and `entity_set_fall_distance` (server); `reset_local_fall_distance` (client).
- Body lean and body yaw: `set_player_pose` (client, listen), `set_local_body_yaw` and `set_local_body_yaw_previous`, `local_body_yaw`, `entity_set_rotation_for` (one viewer).
- Drawing: `register_entity_renderers`, `render_player_pre` and `render_player_post`, `render_hand` (client cancel, the held item), `render_first_person_body`, `camera_pose`, `render_needs`.
- Flags: `entity_is_shift_key_down` (sneaking, the client's live state), `level_day_time` (time of day past 24000), `level_is_raining`, `level_is_raining_at`, `level_precipitation_at` (the biome's rain, for the thermal's rain rule), `dimension` (for the overworld check).
- Keys: `register_key_mapping` (client, the three mappings), `set_keybind` (rebinding).
- Sound: `open_audio_stream` (continuous PCM, 16-bit, up to 32 streams): the beeper's output; `play_local_pcm` is a short-sample alternative.
- Passengers: `entity_passengers` and `entity_is_passenger` exist; the Java does not ride the glider (no `startRiding`): it copies the position, so the port does the same and does not mount.
- Seed for the perlin: `level_seed` (the world's seed; the Java's element `get(6)` is not checked).

## Gaps (filed as follow-ups in the report)
- `horizon: a mod entity's own synced value` (server writes it; every client reads it on that entity): the glider's deployed flag is one. Three wordings searched: "synced field", "sync", "entity data", "entity_state": only block entities, menus, mobs' flags and `player_send_entity_data` (one viewer) came up. Until the engine has one, the port sends the deployed state in a mod packet or derives it from the owner's ground, water and sleeping state, which every client gets from the engine.

## Numbers not checked (never guessed)
- The 1.7.10 `NoiseGeneratorPerlin` algorithm and its range (vanilla class, not in the jar); the world-seed element `func_83015_S().get(6)`.
- The biome's int rainfall (`func_76744_g`) and its threshold (`> 0`).
- Names not in names.md: `field_70181_x`, `field_70179_y`, `field_70159_w`, `field_70143_R`, `field_70122_E`, `field_70090_H`, `func_70608_bn`, `field_70759_as`, `field_70761_aq`, `field_70125_A`, `field_70163_u`, `field_70167_r`, `field_70137_T`, `field_70126_B`, `field_70177_z`, `field_70754_ba`, `field_70722_aY`, `field_70721_aZ`, `field_71093_bK`, `field_73011_w.field_76574_g`, `func_70039_c`, `func_72820_D`, `func_72896_J`, `field_70180_af` (the synced data).
- The perlin's real output range, so whether `strong` ever happens.
- The entity's default hitbox (no `setSize` in the Java).
- The item's max stack size (class default, not set here).
- The lang names of the item, the entity and the keys (in the jar, not read).
- Key code 47's letter in the engine's key names.

## Decisions and port notes
1. Flight on both sides: the owner's client moves the owner in predicted movement (`set_local_player_velocity`); the server mirrors with `player_set_velocity`. Same numbers.
2. Glider record: an explicit per-player record, removed when the glider is removed (item toggle, invalid, dead, logout). The Java's weak maps (`gliderMap`, `spawnedGlidersMap`) hold the glider until the garbage collector runs, so a right click after a glider ended can do nothing once (the item's stale entry). The port clears the record at once: the toggle then spawns on the next click. This is a fix (classic-bug policy: leaks and stale state are fixed), not a preserved quirk.
3. Velocity guard: the Java has no ceiling on the horizontal push and no ceiling above on the vertical target. The port caps both at a guard value (open question 2).
4. Keep the Java's variometer quirks: the five-tick window divided by 4.0, the watchdog's 11 missed wakes (about 0.55 s) before silence, the buffer check in bytes.
5. Thermal weather: the port takes rain from the engine's level state (`level_is_raining`, `level_precipitation_at`), so both sides agree; the Java lets each side read its own.
6. The lean and the three body fields are in the pose hook, client only.
7. The glider is not saved: nothing is persisted (kept from the Java).
8. The variometer is client only and the keys exist only if the setting is on at start.

## Open questions
1. The perlin: port the vanilla 1.7.10 algorithm (needs its source, not in the jar), or use the port's own two-octave noise on the world seed and report the difference? Default: own noise, reported.
2. The velocity guard value for the horizontal push and the upward target (policy rule 2). Default: none chosen; the ticket must pick one from the base's guard and report it.
3. The deployed flag's sync (see gaps): a mod packet, or the owner's engine state? Default: derive from the owner's ground, water and sleeping state, which every client has.
4. The three body fields (`field_70754_ba`, `field_70722_aY`, `field_70721_aZ`): their meaning must be found before the pose ticket writes them.

## Conductor's answers (they win over "not checked" above)

- `world.func_83015_S()` is `World.getCurrentDate()`, a `Calendar`; `get(6)` is `DAY_OF_YEAR`. The thermals' noise is seeded with the real day of the year (1 to 366), so the lift lies elsewhere every real day, the same in every world. Server and clients each take their own date in the Java; the port's server sends its day with the glider, so both sides agree.
- `NoiseGeneratorPerlin(random, 2)` is two layers of 2D simplex noise (Gustavson's, factor 70, a permutation table shuffled by `java.util.Random`, no offsets in the 2D sum): `noise(x, z) = s0(x, z) + s1(x / 2, z / 2) * 2`. Each layer is within -1..1, so the sum is within -3..3 and after the division by 4 within -0.75..0.75: the strong case (above 0.7) is rare. The generator makes three doubles before each permutation table (the unused offsets): they are drawn from the random too.
- No velocity guard: the push is at most 0.1 a tick against the game's own air drag (0.91), so the speed stays near 1.1 blocks a tick.
- `field_70754_ba` limb swing, `field_70721_aZ` limb swing amount, `field_70722_aY` its previous value: the legs hang still while gliding.
- `field_70122_E` on ground, `func_70090_H` in water, `func_70608_bn` sleeping, `field_70181_x` / `field_70159_w` / `field_70179_y` motion y / x / z, `field_70143_R` fall distance, `field_70759_as` head yaw, `field_70761_aq` body yaw, `field_71093_bK` dimension (0 the Overworld).
- The deployed flag: the server sends it to the trackers when it changes (`add_payload`), with the owner's id at the start.
- Two-layer noise, Java's random and the flight are pure Rust with unit tests.

### guide

# OpenBlocks: group `guide` (part guide)

Two blocks, one block entity each, one item class, one shape system, two renderers. `builder_guide` extends `guide`. Source: OpenBlocks 1.7.10-1.6 (Agrarian Skies 2 pack); OpenModsLib 1.7.10-0.10.1 for `Orientation`, `RotationHelper`, the shape generators (`openmods.shapes`, `openmods.utils.render.GeometryUtils`). Java paths are under `assets/decompiled/OpenBlocks-1.7.10-1.6/openblocks/`. Registry in `OpenBlocks.java` 457-460: `guide` with `TileEntityGuide`, `builder_guide` with `TileEntityBuilderGuide` (texture name `guide`). Vanilla names: none used here.

The features of this group are in `openblocks.parts/guide.features.json`. Items: both blocks use `ItemGuide` as their block item (`ItemOpenBlock`, the tooltip reads the stored values).

Not checked in this part (see Open questions): the item stack size, the creative tab name, the display-name lines of `en_US.lang`, the exact axis mapping of the builder's orbit, the turn direction table of the rotation buttons.

## Shared shape and click rules (both blocks)

### guide
- Class `BlockGuide` (extends `OpenBlock`, implements `ISelectionAware`). Registry name `guide`. Tile entity `TileEntityGuide`. Block item `ItemGuide`.
- Material rock. Not opaque (`func_149662_c` false), renders as a normal cube (`func_149686_d` true), render id 1. Light level 0.6 (`setLightLevel`). Hardness and step sound: `OpenBlock` defaults (hardness 1.0, stone), not overridden here.
- Rotation: `THREE_FOUR_DIRECTIONS`, 12 valid orientations (`BlockRotationMode`). Placement on a surface (`SURFACE`). The orientation is the block's own state (not the vanilla facing).
- Centre icon (`getCenterIconName`): `guide_center_normal`.
- Textures (`func_149651_a` registers them): `openblocks:guide` (the marker texture, drawn by the shape renderer), `guide_top_new` (UP and DOWN faces), `guide_side_new` (north, south, east and west faces), `guide_center_normal` (the centre cube).
- Selection box (`func_149633_g`): the whole block cell, drawn as the selection of a clicked button (`onSelected`, client only). No selection when the buttons are inactive.
- No tick (`func_149734_b` is the display tick only): smoke and flame particles at the block's y + 0.7.
- Recipe: see Recipes.

### builder_guide
- Class `BlockBuilderGuide` (extends `BlockGuide`, 36 lines). Registry name `builder_guide`. Tile entity `TileEntityBuilderGuide`. Block item `ItemGuide`.
- Everything from `guide` above, except: centre icon `guide_center_ender`; texture set keeps `guide` as its texture name (`getCenterIconName`/`textureName guide`).
- Buttons are inactive while the held item is an `ItemBlock` (`areButtonsActive`): a player holding a block can click the guide to place it, not to change the shape.
- Display ticks: smoke at y + 0.8 and a cyan flame (colour 0, 1, 1) at y + 0.7.

### Click areas (both blocks, `BlockGuide#createNSWESide`, `#createTopBottomSide`, `#addButton`)
Texture coordinates in 1/16 units as (left, top, width, height); each side's box is 16 units wide, a button's hit box is inset by 1/16 (the overbox) and is 0.01 deep on each side of the face (`SELECTION_BOX_DEPTH`).
- North, south, east and west faces (their texture is rotated for each face):
  - top strip: (4, 1, 3, 3) decrement the POS_Y half axis; (9, 1, 3, 3) increment POS_Y; (6, 4, 4, 2) copy: NEG_Y takes POS_Y's value.
  - right: (12, 4, 3, 3) decrement the half axis on that side; (12, 9, 3, 3) increment; (10, 6, 2, 4) copy.
  - bottom: (9, 12, 3, 3) decrement NEG_Y; (4, 12, 3, 3) increment NEG_Y; (6, 10, 4, 2) copy: POS_Y takes NEG_Y's value.
  - left: (1, 9, 3, 3) decrement; (1, 4, 3, 3) increment; (4, 6, 2, 4) copy.
  - A copy sets the opposite half axis to this one (`createHalfAxisCopier`, copies the value as it is: every half axis is stored as a size of 0 or more).
- Up and down faces (`createTopBottomSide`):
  - (1, 3, 4, 11): rotate around NEG_Y (`createRotationManipulator`, which calls `RotationHelper.rotateAroundAxis`).
  - (11, 3, 4, 11): rotate around POS_Y.
  - (5, 2, 6, 3): increment the mode (next shape); (5, 8, 6, 3): decrement the mode.
- A rotation whose new orientation is not valid for the mode is refused and logged; nothing changes (`RotationHelper.rotateAroundAxis`). The turn direction (which way the button turns the block) comes from the library's `Orientation.rotateAround` table: not transcribed here (open question 1).
- Hit test (`findClickBox`, the click handler `func_149727_a`): the clicked point is mapped to the block's local space through the block's orientation (`BlockSpaceTransform`). A click on a button runs its manipulator and returns its result (the server decides). Otherwise, when the held stack is not empty, `onItemUse` gives the colour (see the block entity). The click always returns true to the server.
- Dimension change (`incrementHalfAxis`, `decrementHalfAxis`): see the block entity: each change regenerates the shape and sends chat lines.

## Block entity (both blocks)

### TileEntityGuide (460 lines)
- Six sizes, one per side: `negX`, `negY`, `negZ`, `posX`, `posY`, `posZ`. Each a `SyncableVarInt` default 8.
- `mode`: a `SyncableEnum` of the shape (default `Sphere`, see Shapes).
- `colour`: a `SyncableInt`, default 16777215 (white). Stored as `colour & 0xFFFFFF`.
- `active`: a `SyncableBoolean`, default false (the redstone state, see Redstone).
- Saved and dropped (`@StoreOnDrop`): names `PosX`, `PosY`, `PosZ`, `NegX`, `NegY`, `NegZ`, `Mode`, `Color`. Breaking the block puts these into the dropped item's stored values (`ItemGuide` reads them back: the tooltip shows the box and colour). The shape itself is not stored: it is made again from the sizes and mode (see Regenerating the shape).
- Half axes: each value is a half axis. The box runs x from -negX to +posX, y from -negY to +posY, z from -negZ to +posZ, both ends included.
- Limit (new, rule 2): a half axis goes from 0 to `guide.maxHalfAxis` (setting, default 64, allowed 1 to 128). An increment at the cap does nothing and sends no message. A loaded or placed item's value above the cap is cut to it. The original has no upper cap (`incrementHalfAxis` modifies by 1 with no check): a huge box froze the server and the client when the shape was made.
- `decrementHalfAxis` stops at 0 (only when the value is above 0).
- Each size or mode change: recreate the shape, sync to clients, then chat: `openblocks.misc.change_box_size` with the six values (-negX, -negY, -negZ, posX, posY, posZ), then `openblocks.misc.total_blocks` with the shape's cell count. A mode change sends `openblocks.misc.change_mode` (the localised shape name) and then the total.
- `setSize` (scripts): each value must be above 0 in the original (Preconditions). Port: each value is checked against its own axis (0 is allowed, as the click lets it reach 0). Original bug: the PosY and PosZ messages check negY and negZ (a typo). Port: each message names its own axis.
- Colour (`onItemUse` with a held stack): the stack is turned to a colour through the ore names of the dyes (`ColorUtils.stackToColor`: a random one when the stack gives several). The colour is set and synced. A held stack that gives no colour changes nothing. The 16 colours are the table in `openblocks.names.md` (`colour_table`).
- Animation: a sync change of any size or the mode sets `timeSinceChange` to 0 (`onSync`). On each client tick it adds 0.1 until it reaches 1.0 (10 ticks). The renderer draws the new shape at scale t and the previous one at scale 1 - t; the previous shape is deleted after its drawing.
- Render distance (`getMaxRenderDistanceSquared`): `guideRenderRangeSq`, default 65536.0 (256 blocks).
- Client only: the shape draws in the translucent pass, and only when `shouldRender` (see Redstone).

### Regenerating the shape (both blocks; once per change on each side, never per frame)
- `generateShape` calls the mode's generator with (-negX, -negY, -negZ, posX, posY, posZ), collects the unique coordinates (`canAddCoord` filter), sorts them with `COORD_COMPARATOR` (y ascending, then atan2(z, x) ascending, then radius squared descending, then x ascending, then z ascending), and rotates each one by the block's orientation (`transformX`, `transformY`, `transformZ`).
- `recreateShape` runs it on each change and when the block entity loads from its save.
- The shape is a list of cells relative to the block. Its size is the number of cells (used in the chat line).

### Redstone (`TileEntityGuide`, `updateRedstone`)
- Runs on block placement and on each neighbour change, and only when `guideRedstone != 0`. `active` = the block is powered by the world (the exact world read: open question 6).
- `shouldRender` = (guideRedstone == 0) OR ((guideRedstone < 0) XOR active). Default `guideRedstone` 1: the shape shows only while powered. 0: always shows. Below 0: shows only while not powered.
- Port decision (conductor): `guideRedstone` 0 keeps the original: the guide always shows; the builder guide places only while powered, and with 0 the powered flag is never set, so it never places. Below 0 the shape shows without power, and the builder still places with power. The setting's comment says so.

### Colour and drops
- The colour is the only thing a dye changes. Clicking with a dye on any face of the guide (not on a button) sets its colour (see Click areas).
- A dropped guide keeps its sizes, mode and colour in its item's stored values; placing that item restores them (the exact load step on placement is not checked; the ticket reads it).

### TileEntityBuilderGuide (107 lines)
- Its shape is the same generator output, with one change: `canAddCoord` leaves out the 3x3x3 centre (it keeps only cells where max(|x|, |y|, |z|) > 1), so the builder never places on its own block or the cells next to it.
- Placing runs only while `active` (powered). It needs a held `ItemBlock`.
- Creative mode (`player.capabilities.isCreativeMode`) AND an obsidian block directly above the guide (y + 1): every shape cell is set to the held block with its metadata (flag 3, no cost, no item used). Port: unloaded cells are skipped (the loaded-chunk rule); the original's creative path is not checked for that (open question 5). Existing blocks in the shape are replaced (kept as the original does it; open question 8).
- Survival: the shape cells are walked in sorted order. The first cell that is loaded and is air gets the held block through the player's normal click on that cell (`tryUseItemOnBlock`: vanilla placement, costs one item, the vanilla reach applies, no range check beyond the loaded-chunk check). It places one block and returns.
- After the placement the server sends a particle trigger to clients (`trigger(x, y, z, "blockdust_<blockid>_<meta>")`): a line from the guide to the cell, and per cell 5 portal particles and 5 particles of the placed block's dust, each jittered by 0.3 on each axis.
- No item is lost or doubled: survival costs exactly the one item the placement uses; creative costs none.

### Builder renderer (`TileEntityBuilderGuideRenderer`, the one under `client/renderer/tileentity/guide/`)
- Pass 0 (always drawn): three cubes, side 0.06 (half 0.03), orbit radius 0.4, colour RGB (6, 35, 32), no texture, no lighting. Each cube is put at (theta, phi) with theta = 360 * sin(a * time + b) and phi = 360 * sin(c * time + d), time = ticks + partial tick:
  - cube 1: a = 0.0413, b = 0.5423 (theta); c = 0.0765, d = 0.4241 (phi);
  - cube 2: a = 0.0543, b = 0.1295 (theta); c = 0.0914, d = 0.6532 (phi);
  - cube 3: a = 0.0624, b = 0.6243 (theta); c = 0.0351, d = 0.7635 (phi).
- The axis mapping from (theta, phi) to x, y, z and the centre of the orbit: not checked (the renderer's own method, open question 3).
- Pass 1: the shape renderer (below).
- The old `openblocks.client.renderer.tileentity.TileEntityGuideRenderer` and `TileEntityBuilderGuideRenderer` are not registered (leftovers): not ported.

### Shape renderer (both blocks; `GuideRendererSelector`)
- One path only (conductor): the batched/instanced one. `useAdvancedRenderer` is left out (no meaning in the port). The original's legacy path is the same drawing made of one display list per cell.
- Marker: a box 0.05 .. 0.95 on each axis (`renderBlocks.func_147782_a`) drawn with the six faces of the guide block using the marker texture `openblocks:guide`, light value 200 (full bright), at the cell (x + 0.5, y, z + 0.5) block offset -0.5, 0, -0.5 for each cell.
- Colour: the block's colour times the marker texture (`uColor` from the colour bytes / 255).
- Scale: the new shape at t, the previous at 1 - t (see Animation).
- Blend: additive in the original (GL blend 770 / 1, lighting off). The port does the same with a render pipeline of its own (`PipelineBlend::Additive`), so a bright sky behind many markers goes to white, as in the original.
- Drawn in the translucent pass only while `shouldRender` is true (see Redstone).

### BlockGuideRenderer (block model)
- A 3D model of the base cube with a centre cube 0.375 .. 0.625 on each axis carrying the centre icon (`guide_center_normal` for `guide`, `guide_center_ender` for `builder_guide`). In the inventory: the centre cube and the base with no bounds.
- Wrapped in `RotatedBlockRenderer` (the orientation turns the model): how the port turns the model is not checked (open question 11).

### ItemGuide (both blocks' block item)
- Class `ItemGuide` extends `ItemOpenBlock(block)`. Tooltip (`func_77624_a`): if the stored values have all six sizes, the line `openblocks.misc.box` with negX .. negZ and posX .. posZ; else the width and height lines from the stored values. Then the depth line, the colour line and the mode's name.
- Stack size and icon: not checked (open question 2).

## Shapes (`GuideShape`, 11 values; ordinal = the mode value)

Each generator takes the box (-negX, -negY, -negZ) .. (posX, posY, posZ), both ends included.

- `Sphere` (`ShapeSphereGenerator`): the ellipsoid shell over all octants. Centre (min + max) / 2, radii (max - min) / 2, plus 1 and skip-middle on an odd difference (`openmods/utils/render/GeometryUtils` 49-129). Lines 94-96 cut fractions off; the port keeps that, it is no mistake.
- `Cylinder` (`ShapeCylinderGenerator`): the ellipse shell in x and z over all quadrants, from y min to y max.
- `Cuboid` (`ShapeCuboidGenerator`, `Elements.EDGES`): the 8 corners and the 12 edges of the box. No walls.
- `FullCuboid` (`Elements.WALLS`): corners, edges and the 6 walls of the box.
- `Dome` (sphere, `Octant.SOUTH`): the half of the sphere with z >= 0.
- `Triangle`, `Pentagon`, `Hexagon`, `Octagon` (`ShapeEquilateral2dGenerator` with 3, 5, 6 and 8 sides): a regular polygon outline in x and z, extruded over y. Vertices round(mid + r cos, mid + r sin). Symmetry by side count: TwoFold, FourFold or EightFold (sides mod 4, mod 2); angle limit PI, PI / 2 or PI / 4; mirrored last point (`ShapeEquilateral2dGenerator` 9-175).
- `Axes` (`ShapeAxesGenerator`): the three axis lines through (0, 0, 0) across the box (`makeLine`).
- `Planes` (`ShapePlanesGenerator`): the three planes x = 0, y = 0 and z = 0 through the box (`makePlane`).
- Line and ellipse rules (`GeometryUtils` 131-189 and 236-260, `ShapeCuboidGenerator` 25-63): used by the above.

Cell counts and the symmetry (mirror in each axis) are the unit-test checks of the generator tickets; the numbers are not given here.

## Hooks and host calls (`make hook-find`)

| Need | Hook or host call | Blocks |
|---|---|---|
| Click on a button or with a dye | `use_without_item` (empty hand), `use_item_on_block` (held item, server decides) | guide, builder_guide |
| Placement orientation from the surface (12 orientations) | `state_for_placement` (block part); the orientation is the block's own state, written with the game handle | guide, builder_guide |
| Neighbour change (redstone) | `neighbor_changed` (block part, server); power read: `level_direct_signal_to` or `level_has_neighbor_signal` (open question 6) | guide, builder_guide |
| Block entity tick (server) | `block_entity_tick`, `block_entity_ticks` (block_entity part) | builder_guide (placement; trigger not checked, open question 3) |
| Client tick (animation) | `block_entity_client_tick`, `block_entity_client_ticks` (set true) | guide, builder_guide |
| Display particles | `block_animate_tick` (client) | guide, builder_guide |
| Draw the shape and the builder's cubes | `block_entity_submit` (with `BlockEntityDrawContext`) for the cubes; `render_level_stage` with `WorldDrawContext`, a render pipeline of the mod's own (additive) for the shape | guide, builder_guide |
| Render distance 256 blocks | `block_entity_view_distance` (client) | guide, builder_guide |
| Selection of a clicked button | `block_highlight` (client; the box drawn as the selection, the add-only form not checked) | guide, builder_guide |
| Stored values on the dropped item and the tooltip | `custom_data`, `set_custom_data` (bridge); tooltip `tooltip` (item part) | guide, builder_guide |
| Creative placement | `player_is_creative` (host) | builder_guide |
| Survival placement by the player's click | `level_use_item_on_block` (host, the player's normal use on the cell) | builder_guide |
| Placement particles | a particle send from the server to the clients (name not checked) | builder_guide |
| Dye colours | colour table (`colour_table`); item tags `c:dyes/<colour>` | guide, builder_guide |
| Loaded-chunk check of a cell | not checked (the game handle's cell read) | builder_guide |

Nothing else is needed from the engine; the shape and the renderers are the mod's own code.

## Recipes (port terms)

| Output | Config.java | Inputs |
|---|---|---|
| guide x1 | 386-398 | shaped `grg / gtg / grg`: g = `c:glass_blocks` (`blockGlass`), t = `minecraft:torch`, r = `c:dusts/redstone` (`dustRedstone`) |
| builder_guide x1 | 386-398 | shaped `grg / ete / grg`: g, r as above, e = `minecraft:ender_pearl` |

Result count: not checked. Both shaped, so a glass block matches by its tag (any colour of glass if the tag holds more than one).

## Hazards

- Unbounded sizes (rule 2): the original's `incrementHalfAxis` has no cap, and a big box froze the server and the client when the shape was made. Port: `guide.maxHalfAxis` (default 64, allowed 1 to 128); an increment at the cap does nothing; a stored value above the cap is cut to it.
- Typo in `setSize`: the PosY and PosZ checks test negY and negZ. Port: each value is checked against its own axis.
- Builder with `guideRedstone` 0 never places (the original's rule, kept): the setting's comment says so.
- Placement loops over the shape for each placement: the shape is made once per change, and its cell count is bounded by the cap; the placement walks the sorted list and stops after one block (survival) or runs once (creative).
- Creative placement replaces every shape cell, existing blocks included (the original's rule, kept; open question 8).
- The shape is regenerated on each side from the stored values; a sync resets the animation only (no particle or chat storm beyond one line per change).
- No item is duplicated: survival uses one item per block placed; creative costs none and gives none.

## Settings (Config.java)

| Key (category, name) | Default | Live | Used by |
|---|---|---|---|
| guide, guideRedstone (`guide/redstoneSensitivity`) | 1 | yes | guide, builder_guide. Comment: 0 = always shows, builder never places; below 0 = shows while unpowered and builder places while powered; above 0 = shows and places while powered |
| guide, guideRenderRangeSq (`guide/renderDistanceSq`) | 65536.0 | yes | guide, builder_guide (render distance 256 blocks) |
| guide, maxHalfAxis (new; port only) | 64 (allowed 1 to 128) | yes | guide, builder_guide (the cap on each half axis) |
| guide, useAdvancedRenderer (`guide/useAdvancedRenderer`) | true | left out | no meaning in the port (one drawing path) |

## For base

Shared files that base owns (the data tickets do not edit them):
- `en_us.json` display names: `guide` "Guide", `builder_guide` "Builder Guide" (names as the features file has them; the lang value is not checked here; base copies the original's lang line).
- Creative tab: both blocks in the OpenBlocks tab as the other OpenBlocks blocks are (tab placement not checked).
- `mods/openblocks/asset-map.json`: `openblocks:guide` (marker), `guide_top_new` (UP and DOWN faces), `guide_side_new` (north, south, east and west faces), `guide_center_normal` (the centre cube of `guide`), `guide_center_ender` (the centre cube of `builder_guide`). Sounds: not checked.
- Config: the `guide` rows of the settings table above, including the new `guide.maxHalfAxis` row, in base's Config.
- No tag files: the blocks have no harvest tool in the Java (not checked for the default `OpenBlock` tool).

## Open questions

1. Turn direction of the rotation buttons: the library's `Orientation.rotateAround` table (`openmods/geometry/Orientation.java`) decides which way each button turns the block. Not transcribed here; the code ticket for the controls reads it.
2. Item stack size of `ItemGuide` (inherits `ItemOpenBlock`): not checked.
3. When the builder's placement runs (every server tick while powered, or on a rising edge) and the orbit's axis mapping and centre: not checked in `TileEntityBuilderGuide` and `TileEntityBuilderGuideRenderer`; the tickets read them.
4. Settled: additive blending exists (`PipelineBlend::Additive` in a `RenderPipeline`), and the shape uses it.
5. The creative path's loaded-chunk check: not checked in the original; the port skips unloaded cells.
6. The world power read for `active`: which host call (`level_direct_signal_to`, `level_has_neighbor_signal`, or the strongest signal) the original's world check maps to; not checked, the redstone ticket picks one and tests it.
7. The colour pick when a stack gives several colours is random in the original; the port uses the game's random source at the same place.
8. Creative placement replacing existing blocks inside the shape: kept as the original. Confirm: a player could clear a built area by accident.
9. The highlight of a clicked button uses the block's selection (`onSelected`, client); the add-only form of `block_highlight` is not checked.
10. Textures and sounds of `ItemGuide` (its icon): not checked.
11. The block model turns with the orientation (`RotatedBlockRenderer`, 12 orientations): whether the port uses 12 model variants or one rotated model: the block ticket decides; not checked.

### imaginary

# Imaginary (part: imaginary)

Group `imaginary`: one block, its item (pencil and crayon forms), four pairs of glasses, the epic eraser and four custom or shaped recipes. Java root: `assets/decompiled/OpenBlocks-1.7.10-1.6/openblocks/`; library `assets/decompiled/OpenModsLib-1.7.10-0.10.1/openmods/` (ColorUtils, ColorMeta). Overview, versions, authors and licence: `openblocks.md`.

Java classes of this group: `BlockImaginary`, `TileEntityImaginary` (with `CollisionType`, `PanelData`, `StairsData`), `TileEntityImaginaryRenderer`, `ItemImaginary` (with `PlacementMode`), `ItemImaginationGlasses` (and `ItemCrayonGlasses`), `ItemEpicEraser`, `CrayonMixingRecipe`, `CrayonGlassesRecipe`, `EpicEraserRecipe`. Registry lines: OpenBlocks.java 287-300, 489, 562-569, 608.

## Systems

- `BlockImaginary`: the block (no block model, drawn by its block entity; no drops).
- `TileEntityImaginary`: colour, inversion and shape of one block; the visibility rule for a player.
- `TileEntityImaginaryRenderer`: the drawing and the fade.
- `ItemImaginary`: the pencil (no colour) and the crayon (one per colour); modes, uses, placing, mode change, pick.
- `ItemImaginationGlasses` / `ItemCrayonGlasses`: the worn glasses (pencil, crayon, technicolor, serious).
- `ItemEpicEraser`: the 15-use eraser.
- `CrayonMixingRecipe`, `CrayonGlassesRecipe`, `EpicEraserRecipe`: custom recipes (grid rules and what the grid leaves).

## Complete registry (this group)

| id | name (display key) | class | kind |
|---|---|---|---|
| imaginary | Imaginary (block; its item `imaginary`) | BlockImaginary / ItemImaginary | block with item |
| imaginary (item) | pencil and crayon (component) | ItemImaginary | item |
| pencil_glasses | glasses.pencil | ItemImaginationGlasses (PENCIL) | item |
| crayon_glasses | glasses.crayon | ItemImaginationGlasses.ItemCrayonGlasses | item |
| technicolor_glasses | glasses.technicolor | ItemImaginationGlasses (TECHNICOLOR) | item |
| serious_glasses | glasses.admin (texture name `admin`) | ItemImaginationGlasses (BASTARD) | item |
| epic_eraser | epic_eraser | ItemEpicEraser | item |

Recipes: 1 pencil, 16 crayons (one per colour), crayon mixing (custom), pencil glasses, crayon glasses (custom), epic eraser (custom), epic eraser (shapeless). Creative entries: 17 imaginary items, 1 pencil glasses, 16 crayon glasses, technicolor glasses, serious glasses, epic eraser. GUIs: none.

## Facts used by every ticket

Settings (base table): `imaginary/fadingSpeed` = 0.0075 (`imaginaryFadingSpeed`), `imaginary/numberOfUses` = 10.0 (`imaginaryItemUseCount`), `loot/technicolorGlasses` = true (`technicolorGlassesLoot`). `tomfoolery/weAreSeriousPeople` (soSerious) does not gate anything here (see Corrections).

Colours (`ColorUtils.ColorMeta`, rgb decimal, in ordinal order): black 1973019, red 11743532, green 3887386, brown 5320730, blue 2437522, purple 8073150, cyan 2651799, light gray 11250603 (name `lightGray`, texture `silver`), gray 4408131, pink 14188952, lime 4312372, yellow 14602026, light blue 6719955, magenta 12801229, orange 15435844, white 15790320. Ore names `dyeBlack` ... `dyeWhite` (`c:dyes/<name>`). Same list as `colour_table`.

### imaginary

- Hardness 0.3. Material `new Material(MapColor.field_151660_b)` (default flags not checked). Sound: cloth, volume 0.5, pitch 1.0, break and place sound `openblocks:crayon.place` (`func_150495_a`, `func_150496_b`); steps sound like cloth. Placement sound (ItemOpenBlock): volume 0.75, pitch 0.8.
- Render: TESR only (no block model), not opaque, not a normal cube. Block icons (sprites for the drawing): `openblocks:pencilBlock`, `crayonBlock`, `pencilPanel`, `crayonPanel`, `pencilHalfPanel`, `crayonHalfPanel`.
- Breaking gives nothing (getDrops empty). Vanilla pick suppressed (`suppressPickBlock`): the middle click is `clone_item_stack` (below).
- No tick (canUpdate false). Saved state: block entity only.
- Block state (new for the port): `shape` (block, panel, half_panel, stairs), `facing` (stairs only: north, south, east, west), `view` (normal, solid_only, ghost). 21 states: 3 + 3 + 3 + 12. The server's world always holds `view=normal`; solid_only and ghost exist only on a client (see the visibility rule).
- Shapes (block-local, y up; the outline is what a player selects, the collision what a player stands on):
  - block: 0..1 cube, outline and collision.
  - panel (height 1.0): slab y 0.9..1.0, full width. Outline: the same slab (the original's selection box).
  - half_panel (height 0.5): slab y 0.4..0.5, full width. Outline: not checked (the original's selection for height 0.5 was not read).
  - stairs (facing from the player's yaw, below): lower slab y 0.4..0.5 and upper slab y 0.9..1.0, each over one half. Boxes: north lower x 0..1 z 0.5..1, upper z 0..0.5; south lower z 0..0.5, upper z 0.5..1; west lower x 0.5..1, upper x 0..0.5; east lower x 0..0.5, upper x 0.5..1. Outline: y 0.5..1.0 full width.
  - Ordinary shape and collision: empty. Real boxes live in `outline_context_shapes.player` and `collision_context_shapes.player` (view normal); solid_only has the collision and no outline; ghost neither. Mobs, items and every other entity pass through.
- Stairs facing: `BlockUtils.get2dOrientation(player)` = floor(yaw * 4 / 360 + 0.5) & 3: 0 south (yaw -45 up to 45), 1 west (45 to 135), 2 north (135 to 225), 3 east (225 to 315). Yaw is `field_70177_z`.
- Old `func_149633_g` (selection, client only) and `func_149731_a` (ray trace): the client hits only selectable blocks; the server always hits every block (desync in the original, fixed: the server refuses clicks and breaks the player cannot select).

### imaginary_fade

- Shapes drawn: block = 6 quads, each face inset 0.001 (planes 0.001 and 0.999). Panel and half panel = one horizontal quad at y = height (1.0 or 0.5), 1 by 1. Stairs = the half-panel quad rotated by facing (north 0, east -90, south 180, west 90 degrees about y), drawn at lowerPanelHeight and again at upperPanelHeight (translate upper - lower, -0.5 in z).
- Texture: the block atlas. Blend src alpha / one minus src alpha, lighting off, cull off, alpha test 0.1. Pencil colour white (255, 255, 255); crayon colour from its Color (red = colour >> 16, green >> 8, blue >> 0). Alpha = (byte) (255 * visibility).
- Pass: the translucent pass only (shouldRenderInPass pass 1). Display lists per (pencil or crayon) and shape, cleared on texture reload.
- Fade: visibility moves towards 1 (visible) or 0 (hidden) by 0.0075 per drawn frame in the original (134 frames either way), clamped 0 to 1. Port: the same total time at 60 frames a second, i.e. 0.45 a second, independent of the frame rate. Draw skipped at visibility <= 0. Visibility is client only, kept per position on the client, dropped when the block goes or the level unloads, never saved.
- View distance: 64 blocks (vanilla default).

### imaginary_block_entity

- No tick. Saved fields: `Color` (int; only for a crayon), `IsInverted` (bool), `Type` (byte: 0 block, 1 panel, 2 stairs), `PanelHeight` (float, panel), `LowerPanelHeight`, `UpperPanelHeight` (float, stairs), `Orientation` (byte, ForgeDirection ordinal, stairs).
- Pencil = no Color tag. Type to shape: 0 block; 1 with PanelHeight 1.0 panel; 1 with PanelHeight 0.5 half panel; 2 stairs.
- Bad data is clamped or ignored, never a crash: an unknown Type is read as block; a missing Color makes a pencil; a non-numeric or negative Uses is 0; Mode outside 0 to 7 is BLOCK.
- Sending: the state goes to clients with the chunk and on every change (`block_entity_update_tag`, `block_entity_sync`); the client merges it (`block_entity_data_received`). The original's sync method was not checked; the port sends the same data.
- Pick: `clone_item_stack` gives the block's item with its colour and full uses. Creative only, as in vanilla. Survival: nothing is duplicated (the original gave a new item with uses 10 in survival: a dupe, policy 1). The stack's mode: see Open questions.

### imaginary_visibility_rule

One pure function: (helmet, the block: pencil?, inverted?, crayon colour) -> (visible, selectable, solid). The client and the server both call it. Rules in the original (checkBlock):

- Solid and pencil: always solid for a player, whatever the helmet (checked first).
- Non-player entities (mobs, items, other): nothing (every property false). Only players walk into or see these blocks.
- Pencil glasses: visible = selectable = (pencil XOR inverted); solid for a pencil is already true.
- Crayon glasses (colour G): visible = selectable = ((not pencil AND colour == G) XOR inverted).
- Technicolor: visible always; selectable and solid = inverted (solid of a pencil is true).
- Serious (BASTARD): visible, selectable, solid always.
- No glasses or another helmet: visible = selectable = solid = inverted, except a pencil is solid and never visible or selectable unless inverted (the quirk is kept).

Who sees what (V = visible, S = selectable, O = solid; x yes, . no; each cell is `V S O`):

| block \ helmet | none or other | pencil glasses | crayon glasses (its colour G) | technicolor | serious |
|---|---|---|---|---|---|
| pencil, not inverted | . . x | x x x | . . x | x . x | x x x |
| pencil, inverted | x x x | . . x | x x x | x x x | x x x |
| crayon of colour G, not inverted | . . . | . . . | x x x | x . . | x x x |
| crayon of another colour, not inverted | . . . | . . . | . . . | x . . | x x x |
| crayon of colour G, inverted | x x x | x x x | . . . | x x x | x x x |
| crayon of another colour, inverted | x x x | x x x | x x x | x x x | x x x |

The view for a client: normal when S and O (outline and collision), solid_only when O and not S, ghost otherwise. S differs from O only in the solid_only cells (`. . x` and `x . x`: a pencil without matching glasses or under technicolor). Walk-through (O = `.`) is a crayon of a colour the helmet does not show.

Crayon glasses are one per colour; a crayon of the glasses' colour is the matching row.

Glasses colour: `Color` tag of the glasses (0 when absent).

### imaginary_walk_through

- Server: the boxes of the blocks near a player that the player is not solid for (the O = . rows of the table), within about 6 blocks of the player; neighbouring cells joined into one box; at most 64 boxes, nearest first. Set with `entity_set_collision_exclusions`. Recomputed when the player moves into another cell, changes its helmet (`living_equipment_change`), or a block near it changes.
- Client: the same boxes on the local player with `set_collision_exclusions`.
- Mobs and items: never affected (their shapes are empty, they pass through).

### imaginary_targeting

- Client: `client_set_block` puts the solid_only or ghost variant in place for this client when the helmet does not select the block (S = `.`); `client_reset_block` puts the normal block back when it does. Re-evaluated on a glasses change, `client_block_changed` and a chunk load.
- Test early in the game: does `client_set_block` change targeting and collision, or only the drawing? If only the drawing, use `player_show_block` (server, sent again after `chunk_sent`) in the same places.
- Server: a click or a break on a block the player cannot select is refused, with the same rule (the original let the server break what the client could not see: a desync, fixed).

### imaginary_pick

- Middle click on a block: `clone_item_stack` gives the block's item with its colour and full uses; creative only, as in vanilla. Survival: no stack is made (no dupe). The client makes no stack of its own.

### imaginary_item


- Two forms by component: pencil (damage 0, no Color) and crayon (damage 1, Color). Stack size 1, has subtypes, no durability bar (max damage 0). Names: crayon `item.openblocks.crayon` when Color is set, else `item.openblocks.pencil`; base `item.openblocks.imaginary`.
- NBT: `Uses` (float; 0 when absent), `Mode` (byte, 0 to 7), `Color` (int, crayons only). New items: uses 10.0 (`numberOfUses`), mode BLOCK.
- Creative list: 1 pencil (uses 10, mode BLOCK) and 16 crayons (uses 10, one per colour): 17 items.
- Modes (cost in uses, shape, inverted):

| mode (Mode byte) | cost | shape | inverted |
|---|---|---|---|
| BLOCK 0 | 1.0 | block | no |
| PANEL 1 | 0.5 | panel (1.0) | no |
| HALF_PANEL 2 | 0.5 | half panel (0.5) | no |
| STAIRS 3 | 0.75 | stairs | no |
| INV_BLOCK 4 | 1.5 | block | yes |
| INV_PANEL 5 | 1.0 | panel | yes |
| INV_HALF_PANEL 6 | 1.0 | half panel | yes |
| INV_STAIRS 7 | 1.25 | stairs | yes |

- Mode change: sneak right click in the air: Mode = (Mode + 1) mod 8, wraps INV_STAIRS to BLOCK; the player is told `openblocks.misc.mode.<name>` in chat. A plain right click in the air: not checked. An empty item (uses <= 0) is set to stack size 0 on any right click (the item is gone). (The item part's right click in the air: the hook name is not checked.)
- Placing (`use_item_on_block`): uses <= 0 gives no placement. uses < cost: no placement. Otherwise the block goes into the cell beside the clicked face, unless the clicked block is replaceable; refused at build height 255 for a solid material, or when the player may not edit. An entity in the way never refuses it (`func_149668_a` returns null). Block meta = damage (0 pencil, 1 crayon). Block entity: colour (crayon only), inverted (the mode), shape data (the mode's shape; stairs facing from the yaw). Sound: `openblocks:crayon.place` 0.75 volume, 0.8 pitch.
- After placing: not in creative, uses = max(uses - cost, 0); at 0 the stack goes to size 0. Creative: uses unchanged, stack not consumed.
- Uses are floats: 10 uses give 10 BLOCK placements, 20 PANEL or HALF_PANEL, 13 STAIRS (0.25 left), 6 INV_BLOCK (1.0 left, the 7th refused), 10 INV_PANEL or INV_HALF_PANEL, 8 INV_STAIRS (uses reach 0, the item is gone).
- Container (crafting remainder): copy with uses - 1; null when uses - 1 <= 0 (`crafting_remainder`, see the recipes).
- Tooltip: `openblocks.misc.uses` (float), `openblocks.misc.color` (crayons only), `openblocks.misc.mode` (translated mode name).
- Textures: pencil `openblocks:pencil` (pass 0, untinted) and overlay pass 1; crayon `openblocks:crayon_1` (pass 0), `openblocks:crayon_2` (pass 1, tinted by Color; white when no Color), overlay pass 2. In the world the overlay is `openblocks:blank`. GUI overlay per mode: `overlay_block`, `overlay_panel`, `overlay_half`, `overlay_stairs`, `overlay_inverted_block`, `overlay_inverted_panel`, `overlay_inverted_half`, `overlay_inverted_stairs`. Multi-pass (func_77623_v true).
- Bad data: a non-numeric Uses, a Mode out of range or a missing Color: clamped or ignored (no crash). The original crashed on each of these: fixed.

## Recipes

### pencil_recipe
- Shapeless, 4 ingredients: coal (`Items.coal`), stick (`c:rods/wooden`), ender eye (`Items.ender_eye`), slimeball (`c:slime_balls`). Result: pencil, uses 10, count 1.

### crayon_recipes
- One per colour (16): shapeless, 4 ingredients: dye of the colour (`c:dyes/<colour>`), paper (`Items.paper`), ender eye, slimeball. Result: crayon of the colour, uses 10, count 1.

### crayon_mixing_recipe
- 3x3 grid. Every non-empty slot must be an imaginary crayon (a pencil does not match). Slots with uses < 1 are allowed and not counted. At least 2 counted crayons needed.
- Result: crayon with Color = integer average of R, G and B over the counted crayons (sum / count per channel), uses = count * 0.9 (float), mode BLOCK, count 1.
- Remainder: each counted input gives back a copy with uses - 1 (null at 0). Uncounted slots: not checked.
- No gain: counted uses sum >= count; output 0.9 * count.

### pencil_glasses_recipe
- Shapeless: a pencil (damage 0, any uses) and paper. Result: pencil_glasses, count 1. The pencil's remainder: uses - 1 (null at 0).

### crayon_glasses_recipe
- Paper plus one imaginary item with uses >= 1 (the class also takes a pencil, colour 0, but the shapeless pencil glasses are sorted before it, so a pencil gives pencil glasses). Result: crayon_glasses with Color = that item's Color (0 when absent), count 1. The imaginary item's remainder: uses - 1 (null at 0).

### epic_eraser_recipe
- Custom class: CrayonMixingRecipe is registered as `openblocks:crayon_mix`; CrayonGlassesRecipe as `openblocks:crayon_glasses`; EpicEraserRecipe as `openblocks:epic_eraser`.
- Shapeless (ore names): lapis (`c:gems/lapis`), slimeball, white wool (metadata 0 only, shapeless). Counts: not checked (Config.java 822).
- EpicEraserRecipe: one epic eraser and one item with `display.Lore` or `display.SillyLore` (list tags). Result: a copy of that item with Lore and SillyLore removed. Two erasers or two lore items: no match.

### epic_eraser

- Stack 1, max damage 15 (durability bar), glint (hasEffect true), creative tab OpenBlocks. Texture `epic_eraser`. func_77630_h false (as the imaginary item).
- Container: copy with damage + 1, while damage < 14. Fifteen crafts in all: the 15th craft (damage 14) consumes it.

### imaginary_worn_glasses

- Worn in the helmet slot: `local_equipment` shows the glasses to this player; `render_worn_equipment` draws them on every player in view. The worn look is an equipment asset like vanilla armour (texture per kind); the crayon overlay is a dyed layer (its Color).
- Each kind below is one id: the four glasses are armour of the helmet slot.


- ItemImaginationGlasses extends ItemArmor: ArmorMaterial GOLD (durability and enchantability not checked; stack size vanilla armour, not checked), slot helmet, render index 1, creative tab OpenBlocks, no glint.
- Icons `openblocks:glasses_pencil`, `glasses_crayon`, `glasses_technicolor`, `glasses_admin`. Worn look: an equipment asset like vanilla armour, `openblocks:textures/models/glasses_pencil.png` (crayon, technicolor, admin likewise). Crayon glasses: the base layer `glasses_crayon.png` is dyed by its Color, and the overlay layer `openblocks:textures/models/glasses_crayon_overlay.png` is drawn over it undyed (as 1.7.10 draws coloured armour). One render pass for the others.
- Creative: pencil glasses (1), crayon glasses (16, one per colour, Color set), technicolor glasses (1), serious glasses (1).
- Tooltip: crayon glasses: `openblocks.misc.color` with the colour.
### pencil_glasses
- Shows pencils not inverted and inverted crayons (rule: pencil XOR inverted). Recipe: see pencil_glasses_recipe.
### crayon_glasses
- Shows crayons of its colour not inverted, and inverted crayons of other colours. Recipe: see crayon_glasses_recipe.
### technicolor_glasses
- Visible for all; selectable and solid for inverted blocks. Recipe: none. Loot only (see imaginary_loot).
### serious_glasses
- Sees and holds everything. Recipe: NONE. Loot: NONE. No config gate (soSerious does not gate it). Creative tab and /give only.

### imaginary_loot

- technicolor_glasses: a random loot entry in `chests/simple_dungeon` and `chests/abandoned_mineshaft` (vanilla chests), one item, weight 2 (Config.java 684: 1, 1, 2). Gated by `loot/technicolorGlasses` (true). Via `loot_table_load`.

## Hooks (engine features found; do not report these as gaps)

| feature | hook (side, part) | used for |
|---|---|---|
| placing | `use_item_on_block` (both, cancel) | placing the block from the item |
| mode change in air | item part right click (name not checked) | sneak right click: next mode |
| drawing | `block_entity_submit` (client listen, block_entity part) with `BlockEntityDrawContext` `textured_quad` (`native_draw_quad`) | the block's quads and fade |
| draw distance | `block_entity_view_distance` (default 64) | none |
| saving and sending | `block_entity_update_tag` (server replace), `block_entity_sync` (host), `block_entity_data_received` (client listen), `block_entity_on_load` (both listen) | the TE data to clients; clamping on load |
| middle click pick | `clone_item_stack` (server replace, block part); `client_pick` (client cancel) | the pick stack (creative only) |
| walk through (server) | `entity_set_collision_exclusions` (host, server); `living_equipment_change` (server listen) | the exclusion boxes; the helmet change |
| walk through (client) | `set_collision_exclusions` (host, client) | the same boxes on the client |
| targeting (client) | `client_set_block`, `client_reset_block` (host, client); `client_block_changed` (client listen); `chunk_sent` (server listen) | the solid_only and ghost variant for this client |
| targeting fallback | `player_show_block` (host, server), sent again after `chunk_sent` | only if a test shows client_set_block does not change targeting |
| worn glasses (self) | `local_equipment` (host, client) | the helmet on this client |
| worn glasses (others) | `render_worn_equipment` (client listen) | the glasses drawn on other players |
| remainders | `crafting_remainder` (item part, server listen) | pencil, crayon and eraser remainders |
| loot | `loot_table_load` (server collect) | technicolor glasses in the chests |
| block shapes per entity | block JSON `outline_context_shapes.player`, `collision_context_shapes.player` (content, not a hook) | the real boxes for a player |

No engine gap: the entity-dependent shapes are the content JSON (content-mods.md, "Entity-context shape declarations").

## For base

- Display names (lang keys, texts copied by base-content from the original's `en_US.lang`, not checked here): `item.openblocks.pencil`, `item.openblocks.crayon`, `item.openblocks.imaginary`, `glasses.pencil`, `glasses.crayon`, `glasses.technicolor`, `glasses.admin`, `epic_eraser`. Tooltip and chat keys: `openblocks.misc.uses`, `openblocks.misc.color`, `openblocks.misc.mode`, `openblocks.misc.mode.<name>` (eight mode names).
- Textures (the jar's `assets/openblocks/textures/`, the asset map names them): block icons `pencilBlock`, `crayonBlock`, `pencilPanel`, `crayonPanel`, `pencilHalfPanel`, `crayonHalfPanel`; item `pencil`, `crayon_1`, `crayon_2`, `blank`, the eight overlays `overlay_block`, `overlay_panel`, `overlay_half`, `overlay_stairs`, `overlay_inverted_block`, `overlay_inverted_panel`, `overlay_inverted_half`, `overlay_inverted_stairs`; glasses icons `glasses_pencil`, `glasses_crayon`, `glasses_technicolor`, `glasses_admin`; worn `models/glasses_pencil.png`, `models/glasses_crayon.png`, `models/glasses_technicolor.png`, `models/glasses_admin.png`, `models/glasses_crayon_overlay.png`; `epic_eraser`.
- Sound: `openblocks:crayon.place` (place and break).
- Creative tab OpenBlocks: the block's item (pencil), 16 crayons, pencil glasses, 16 crayon glasses, technicolor glasses, serious glasses, epic eraser. The tab of ItemImaginary itself is not checked (its constructor sets none).
- Recipes live in the data files of this group (not in base).
- Settings in the base table: `imaginary/fadingSpeed`, `imaginary/numberOfUses`, `loot/technicolorGlasses`.

## Corrections to base.md (the user's policy and the Java win)

- `soSerious` gates the serious glasses: WRONG. It gates only the brick manager and the fart key. Serious glasses have no config gate.
- "Glasses sound update on client tick: group imaginary": WRONG. `ClientTickHandler` calls `SoundEventsManager.isPlayerWearingGlasses()`, which checks `ItemSonicGlasses`: it belongs to `gadgets` (sonicglasses).

## Not checked

Lang texts; ArmorMaterial GOLD numbers (durability, enchantability); stack size of the glasses; the block material's default flags; the item tab of ItemImaginary; the vanilla break sound; the sync method of the block entity beyond the hooks above; the number of uses of crayon mixing's uncounted slots; the counts of the epic eraser's shapeless recipe; the half panel's outline; the item part's right click in the air name; the glasses' armour texture example (look in `mods/` when the glasses are built).

## Open questions

- Is the half panel's outline the same slab as its collision (the original's 0.5 selection was not read)? The contract ticket reads it.
- Pick stack mode: the original gives BLOCK and loses the inversion. The conductor's answer fixes colour and full uses only: is the stack's mode the block's own (shape and inversion) or BLOCK?
- Does `client_set_block` change targeting and collision on the client, or only drawing? The targeting ticket tests it first; the fallback is `player_show_block`.

## Conductor's answers

- A panel's outline is its collision box: y 0.9 to 1.0 for the panel, 0.4 to 0.5 for the half panel, full width.
- Pick block gives the mode BLOCK with the block's colour and full uses, as the original (creative only).

### luggage

# OpenBlocks: group `luggage` (part luggage)

One item (`ItemLuggage`), one mob (`EntityLuggage`, a tameable with a 27 or 54 slot inventory), its screen (`GuiLuggage`, `ContainerLuggage`), its model and renderers, its two AI tasks, and the drop handler that keeps a luggage item from despawning on the ground. Source: OpenBlocks 1.7.10-1.6 (Agrarian Skies 2 pack). Java under `assets/decompiled/OpenBlocks-1.7.10-1.6/openblocks/`.

Registrations (`OpenBlocks.java`): item `luggage` at 558-559 (default texture, the item's own name); entity `EntityRegistry.registerModEntity(EntityLuggage.class, "Luggage", 702, ...)` at 341 (tracking range 64, update every 1 tick, velocity sent); spawn-egg name read at 368-369 for the MineFactory Reloaded auto-spawner blacklist (another mod's interface: left out); drop handler registered at 370-372 when the item exists. Client (`ClientProxy.java` 181-183): item renderer `ItemRendererLuggage`, entity renderer `EntityLuggageRenderer`. Screen: `OpenBlocksGuiHandler` 20-25 (container) and 56-59 (GUI); the mob opens it with its entity id. Recipe: `Config.java` 653-654, only when the item exists.

Vanilla names: no field or method of this group is in `openblocks.names.md`; the ones the code needs are listed under "Names not checked" below.

## Overview of the parts

- Item `luggage`: a bag you place. Right click spawns the mob.
- Mob `luggage_mob`: owned by the player who placed it. Sneak click puts it back into the item. Plain click opens its screen. Lightning changes it to the special form.
- Screen: 27 slots, or 54 for the special form.
- AI: swims, follows its owner, collects dropped items near it.
- Drop handler: a luggage item with a saved tag on the ground is invulnerable and never expires.

## luggage (item)

### luggage
- Class `ItemLuggage` (extends `Item`). Registry name `luggage`, creative tab OpenBlocks, stack size 1 (`func_77625_d(1)`).
- Recipe (Config.java 653-654, shaped, result 1): `"sds" / "scs" / "sss"`. `s` = `c:rods/wooden` (`stickWood`), `d` = `c:gems/diamond` (`gemDiamond`; the ore-name table in the groups file does not list it: standard common tag, base confirms), `c` = `c:chests/wooden` (`chestWood`).
- Use in the air (`func_77659_a`, onItemRightClick), server side only; the client returns the stack unchanged:
  - Position: the player's feet position plus the look vector times 2; x and z each get +0.5; y is the feet height, not the eye. Yaw 0, pitch 0.
  - A new `EntityLuggage` is made at that spot, its owner is set to the player's UUID (text form), `restoreFromStack(stack)` gives it the contents and name, it is added to the world, and the stack count goes down by one. The stack is returned. No check for a block in the way: classic, kept.
- Durability: none. Max stack 1 means it cannot be stacked.

## luggage_mob (entity)

### luggage_mob: shape, speed, owner
- Class `EntityLuggage` (extends `EntityTameable`, implements the inventory provider and the spawn-data interface).
- Size 0.5 x 0.5 (`func_70105_a(0.5F, 0.5F)`). Height a rider sits at: 0.825 (`func_70042_X`; when a rider is possible is not checked here).
- AI move speed 0.7 (`func_70659_e(0.7F)`). Two navigator flags set to true (`func_70661_as().func_75491_a(true)` and `func_75495_e(true)`: names not checked).
- Owner: set by the item (text UUID of the player). Breeding: none (`func_90011_a` returns null: no child).
- Never despawns: the despawn checks return "no despawn required" and "cannot despawn" (`func_70650_aV` true, the protected `func_70692_ba` false). Port: persistence required on the mob, which cannot be cleared.
- Health: `setHealth` (`func_70606_j`) is empty. Damage does not lower the health; the invulnerable flag (`func_85032_ar`, returns true) is set. Lightning (`func_70077_a`) does not call the base class; it only changes the form.
- Tamed from the constructor on (`func_70903_f(true)` = setTamed), so the follow task runs from the start.
- Steps: plays `openblocks:luggage.walk` at volume 0.3 and pitch 0.7 to 1.2 on each step (`func_145780_a`, playStepSound).
- Ticks (`func_70636_d`, every tick, both sides): on the client, when the synced inventory size (data watcher slot 18) differs from its inventory, the inventory is rebuilt with the new size. On both sides `lastSound` counts up by one each tick (no cap: wraps only after 2^31 ticks, harmless).

### luggage_mob: inventory
- One `GenericInventory` named `luggage`, 27 slots normal (3 rows of 9), 54 slots special (6 rows of 9). Accepts any item. Usable by a player who is alive and within 8 blocks (`player.getDistanceSq < 64`, `func_70300_a`).
- Size goes to the synced data (slot 18) on the server, so the client sees it: `setSpecial()` copies the old contents into the new 54-slot inventory and writes the new size.
- `isSpecial()`: on the client, inventory size above 27; on the server, the flag.
- Spawn data (`writeSpawnData` / `readSpawnData`): one int, the inventory size; the client builds the inventory from it at spawn.

### luggage_mob: special form
- Lightning (`func_70077_a`, `onStruckByLightning`): calls `setSpecial()`, once per strike, and nothing else (no damage, no fire check by this class).
- The special form has: a 54-slot inventory; the special body texture `textures/models/luggage_special.png` instead of `luggage.png`; a blue tint on the body, `(0.6 + 0.4 * a, 0.6 + 0.4 * a, 1.0)` with `a = |sin((age + partial tick) * 0.05)|`; and the creeper armour overlay on render pass 1 (see the renderer).
- Special is kept in the save (`shiny` flag) and comes back on load; the load calls `setSpecial()` before it reads the contents.

### luggage_mob: saving
- Writes (`func_70014_b`, writeEntityToNBT): `shiny` (the special flag), the inventory (`writeToNBT`: its item list and size), and `ItemTag` when the item tag is set (the extra NBT the item carried in; see the item form).
- Reads (`func_70037_a`, readEntityFromNBT): `shiny` first (calls `setSpecial()`), then the inventory, then `ItemTag` (null when the key is absent).
- Port: the save writes the same three things; the inventory size is 54 when `shiny` is set.

### luggage_mob: plain click (screen) and sneak click (pick up)
- `func_70085_c` (`interact`), per click, not dead:
  - Held item is a name tag: returns false at once, so the name tag names the luggage (vanilla naming). Port: the name-tag use passes through.
  - Client, sneak held: 50 `portal` particles at the top of the mob, spread over its width, falling at -1 in y (`spawnPickupParticles`). Client, no sneak: nothing.
  - Server, sneak held: makes the item (below) and adds it to the player's inventory (`addItemStackToInventory`). The mob is removed only when the whole item fits (one stack of one: all or nothing). Plays `random.pop` at volume 0.5 and pitch 0.9 to 1.0 on every sneak click, fit or not.
  - Server, no sneak: plays `random.chestopen` at volume 0.5 and pitch 0.9 to 1.0, then opens the screen (the GUI id `luggage`, with the mob's entity id).
  - Returns true in every case except the name tag, so the click is used up.
- Dupe check: the item is a copy taken from the inventory before removal, the mob is removed only after the copy is in the inventory, and a copy that does not fit is thrown away with the mob kept. No duplicate.
- Creative middle-click (`getPickedResult`, `entity_pick_result`): gives the same item as a sneak pick, without removing the mob. Creative only (vanilla's entity pick is creative only). Kept.

### luggage_mob: item form (both ways)
- Mob to item (`convertToItem`, private): a new `luggage` item; its tag is a copy of `ItemTag` (or empty) with the inventory written in (`writeToNBT`); a custom name on the mob becomes the item's custom name. Always has a tag, even when empty: this matters to the drop handler.
- Item to mob (`restoreFromStack`, public, called by the item's use): reads the inventory from the stack tag; when it holds more than 27 slots the mob becomes special; keeps the rest of the tag (minus `size` and `Items`) as `ItemTag` (null when nothing is left); a custom name on the stack becomes the mob's name.
- Round trip: contents, the extra tag and the name survive a mob-to-item-to-mob cycle. The special form survives too, from the inventory size.

## Screen

### screen (GuiLuggage, ContainerLuggage)
- The screen opens on the server through the GUI handler (case `luggage`): the entity with the id sent is looked up in the world; if it is a luggage the container is made, else no screen.
- Container (`ContainerLuggage`): the mob's inventory as a grid of 9 columns at (8, 18); the player's inventory at y 85 (normal, 27 slots) or y 139 (special, 54 slots). The player's hotbar follows the inventory grid (base's helper).
- Valid for the player while the mob is alive and the player is within 8 blocks (`func_75145_c`).
- Screen size: width 176; height 167 (normal, 3 rows) or 221 (special, 6 rows).
- Title: the mob's custom name if it has one, else the lang key `openblocks.gui.luggage` (the lang text is in the jar's `en_US.lang`, not read here; base copies it).
- Server decides every slot change; the client draws. No extra buttons, no tabs.

## Model and renderers

### model (ModelLuggage)
- Texture size 128 x 64. Coordinates in 1/16 block; the model origin is the mob's feet.
- Body: box 16 x 7 x 8 at (-8, 0, -4) from the point (0, 13, 0), texture offset (0, 0).
- Lid: box 16 x 2 x 8 at (-8, -2, -8) from the point (0, 13, 4), texture offset (0, 23). Its pitch while walking: `min(0, cos(walk * 0.6662) * 1.4 * speed)`, so the lid only lifts, never drops below the body.
- Legs: a 1 x 4 x 1 box, texture offset (0, 41), drawn 21 times: x from -6 to 6 in steps of 2 and z from -2 to 2 in steps of 2 (a 7 x 3 grid) at height 20. Each leg's pitch is `cos(walk + x * z * 0.6662) * 1.4 * speed`.
- Mirror flag set on all three parts (`field_78809_i`: true), no other rotation.

### entity renderer (EntityLuggageRenderer)
- Shadow radius 0.5. Model: the luggage model above.
- Texture: `openblocks:textures/models/luggage.png` normal, `luggage_special.png` special.
- Special form, pass 1 only when special and the mob has an owner name (`func_152113_b`, name not checked): draws the creeper armour texture `textures/entity/creeper/creeper_armor.png` over the body with the model again, scrolled by `age * 0.01` in x and y, grey 0.5 colour, additive blend, lighting off. Pass 2 restores the state. Other passes: none.
- Tint of the body when special: see the special form.
- No extra render passes (`func_77035_b` returns -1).

### item renderer (ItemRendererLuggage)
- Draws every item type (handle and helper both true): the mob model in the item's place, translated by 0.5 in x and z, with a fresh mob whose inventory is cleared to 27 slots and then read from the stack's tag. The lightmap is turned off after the draw.
- So the item never has a flat icon: it is the 3D bag in every place (hand, slot, ground).
- The special look of the item depends on the size its tag gives after the read (not checked here: the inventory's read is not in this dump).

## AI

### follow owner (vanilla task, priority 2)
- `EntityAIFollowOwner(this, moveSpeed, 10.0F, 2.0F)`: the arguments give a start distance of 10 blocks and a stop distance of 2 blocks, at the mob's AI move speed (0.7).
- The task is vanilla 1.7.10 (`EntityAIFollowOwner`, not in this dump): its teleport to the owner when far is not checked here. Open question 2.

### swim (vanilla task, priority 1)
- `EntityAISwimming`: floats in water. Vanilla, nothing to port beyond the task.

### collect items (`EntityAICollectItem`, priority 3, `luggage/collect`)
- Starts only when the navigator is idle (no path).
- Search: the luggage's box grown by 1 and then by 10 on each side, so 11 blocks each way (a 23 x 23 x 23 region, bounded).
- Candidates: an item entity that is alive, on the ground (`onGround`), not in water, and that the inventory takes at least part of (`testInventoryInsertion > 0`). The closest wins; the first found wins a tie.
- Moves to the item's position at path speed 0.4.
- Continues while the luggage is alive, its path is not idle and the target is alive.
- Each tick within 1.0 block of the target (server only): inserts the item's stack into the inventory (`insertItemIntoInventory`, partial inserts allowed; the rest stays on the ground). When anything went in: a sound if more than 15 ticks passed since the last one (`openblocks:luggage.eat.food` for food, `openblocks:luggage.eat.item` otherwise; volume 0.5; pitch 1.0 + random * 0.2), then `lastSound` is reset to 0. When the stack is empty the item entity is removed.
- Stop: the path stops and the target clears.
- Takes any item, including other players' drops and another luggage item (a luggage can hold a luggage). Bounded: one search per tick, 23^3 region.

## Drop handler (`LuggageDropHandler`, only when the item exists)

- A dropped item whose stack is a luggage with a tag (`hasTagCompound`) is made invulnerable on joining the world (`EntityUtils.setEntityInvulnerable(entity, true)`): fire, lava and explosions do not hurt it.
- When it would expire (the default 6000 ticks, `ItemExpireEvent`), the same stacks get 19880127 extra ticks and the expiry is cancelled. Each expiry adds another 19880127 ticks (about 11.5 days at 20 ticks a second): effectively never.
- A new luggage from a recipe has no tag, so it expires like any item. Any luggage made from a mob has a tag (the item form always writes one), so it is kept.
- Port: `entity_join_level` sees the item; `entity_set_invulnerable` and `Age` -32768 (`entity_merge_nbt`) then hold for good.

## Recipes

| Output | Config.java | Inputs |
|---|---|---|
| luggage x1 | 653-654 | shaped `sds / scs / sss`: `c:rods/wooden`, `c:gems/diamond`, `c:chests/wooden` |

The mob has no recipe. Its item is the only way to get it (and the mob's spawn is by the item only).

## Hazards

- Lightning makes the mob special and never reverts. Classic, kept.
- The mob cannot be killed by damage or by lightning's damage; the only exits are the sneak pick (to the item) and whatever removes entities outside damage (void, `/kill`: not checked). Not a dupe: an unpicked mob keeps its contents.
- Creative middle-click gives a copy of the contents while the mob keeps them. Creative only, as vanilla's entity pick. Not a survival dupe; the conductor should know.
- Items are held by any luggage in range: other players' drops end up inside the bag. Classic, kept.
- Luggage placed on a block in the way is not checked: it is spawned in place (classic, kept).
- The collect search, the follow task and the lightning are all bounded; no recursion; nested luggage is data, not a loop.

## Hooks and engine features (`make hook-find`)

| Need | Hook or host call |
|---|---|
| Entity kind with goals (follow, swim, collect) | `entity_part_with_state` (registrar: each mob keeps its own `P::Data`), its `register_goals` |
| Goal add and remove | `mob_add_goal`, `mob_remove_goal` (host) |
| Persistence (never despawn) | `mob_set_persistence_required` (host; cannot clear) |
| Invulnerable, no damage | `living_incoming_damage` (hook server cancel) for the damage; `living_set_health` (host) |
| Invulnerable item (drop protection) | `entity_set_invulnerable` (host, on the item entity) |
| Lightning on the mob | `entity_struck_by_lightning` (hook server cancel; before the bolt hits) |
| Right click on the mob | `entity_interact` (hook both replace), `entity_interact_specific` (hook server cancel, with the point) |
| Name tag passes through | the same hook: returns without handling when the held item is a name tag |
| Open the screen on the mob | `player_open_mod_menu` (host, with the mob's id), `player_back_mod_menu_slots` (for storage that is not a block entity) |
| Entity's inventory slots | `entity_container_size` (host ItemsBackend) |
| Sneak state of the player | `entity_is_shift_key_down` (host), `player_set_sneaking` (host, not needed) |
| Put the item in the player's inventory | the item's own add and the player's inventory host (not checked: name not in this dump) |
| Item right click in the air | `use_item` (item part) |
| Spawn the mob from the item | `level_spawn_entity` (host) |
| Owner of the mob | `living_owner` (host read) only; no set. Gap, see below |
| Tame flag | `living_set_tamed` (host) |
| Sounds on each step | `entity_footstep` (hook client cancel, play a replacement) |
| Pickup particles | `level_send_particles` (host) |
| Item stack from the mob (middle click) | `entity_pick_result` (host) |
| Stack's tag (the item's extra data) | the item's data components (engine) |
| Entity save and load of mod data | `entity_part_with_state` (typed state saved with the entity; the save hook name not checked) |
| Entity renderer and layers (the creeper overlay) | `register_entity_renderers` (client), `register_entity_layers` (client), `living_model_posed` (client) |
| Item model (draw the mob in the item's place) | `register_special_model_renderer` (client) |
| Item entity expiry | not needed: `Age` -32768 when it joins the world |
| Item joins the world | `entity_join_level` |

Gaps (follow-ups to horizon):
1. Item expiry: cancel it or extend the item's lifetime (the `ItemExpireEvent` cancel and extra life). The drop handler needs it.
2. Item join: a hook when a dropped item enters the level, to set its invulnerable flag at once.
3. Owner set: a host call to set a tameable's owner (`living_owner` is read only). The item sets the owner on spawn.

## Names not checked (not in `openblocks.names.md`)

Not read by name here; the port uses the behaviour, and the names are checked before a ticket codes them:
- `func_70657_f(0.0F)`, `func_110163_bv()`, `func_70903_f(true)`, `func_70661_as` flag setters, `func_152115_b` (owner set), `func_152113_b` (owner read), `func_94057_bL` / `func_94058_c` (custom name read and write), `func_82837_s` / `func_82833_r` (item name).
- `func_85032_ar` (returns true: read as invulnerable), `func_70650_aV` and `func_70692_ba` (no-despawn pair).
- `func_70042_X` (mount height 0.825).
- `ItemDistribution.testInventoryInsertion` and `insertItemIntoInventory`, `GenericInventory.readFromNBT` / `writeToNBT` (the `size` and `Items` keys: read from the code that removes them, the library is not in this dump).
- Vanilla sounds `random.pop`, `random.chestopen`, and the particle `portal` (their port ids are not in the table).
- The follow task's teleport (vanilla class).

## For base

Shared files that base owns (the data tickets do not edit them):
- `en_us.json`: `luggage` display name (the lang text of the jar's `en_US.lang`, base copies it); the screen title key `openblocks.gui.luggage`; the mob's name "Luggage" (the registry name; the display text from the lang, not read here).
- Creative tab OpenBlocks: the item `luggage` (one entry, stack size 1).
- `mods/openblocks/asset-map.json`: textures `luggage.png`, `luggage_special.png`, `textures/entity/creeper/creeper_armor.png` (vanilla path, the port's copy), the item's own texture (the default name `luggage`, not checked in the jar), and the sounds `openblocks:luggage.walk`, `openblocks:luggage.eat.food`, `openblocks:luggage.eat.item`.
- Tags: the recipe's inputs use `c:rods/wooden`, `c:gems/diamond`, `c:chests/wooden` (base's tag rules).

## Open questions

1. `func_70903_f(true)` in the constructor: if it is the tameable's sit setter, the vanilla follow task does not run while sitting, which would stop the following the mob is meant to do. Check the vanilla name before the follow task is coded; the port follows its owner by the vanilla rule.
2. The follow task's teleport: vanilla 1.7.10 `EntityAIFollowOwner` is not in this dump. Its distance and teleport rule is "not checked"; the port states it after checking the vanilla class.
3. Sound and particle ids: the port's ids for `random.pop`, `random.chestopen` and `portal` are base's choice.
4. The item's special look (inventory size from the stack tag): depends on `GenericInventory.readFromNBT`, not in this dump.

## Conductor's answers (they win over the open questions above)

- `func_70903_f(true)` is `setTamed(true)`, not sitting: the luggage follows its owner from the start.
- Never despawning, the invulnerable item and the owner: see "Engine features already found" in openblocks.names.md; no engine gap.
- In the game the mob's id is `openblocks:luggage_mob`; the item keeps `openblocks:luggage`.

### machines

# OpenBlocks: group `machines` (part machines)

Five machines with a block entity and a screen each (vacuum hopper, XP bottler, auto anvil, auto enchanting table, sprinkler). Source: OpenBlocks 1.7.10-1.6 (Agrarian Skies 2 pack). Java paths are under `assets/decompiled/OpenBlocks-1.7.10-1.6/openblocks/`. Registry in `OpenBlocks.java`: sprinkler 479, vacuumhopper 483, xpbottler 493, autoanvil 499, autoenchantmenttable 501. Recipes in `Config.java` (vacuum 459-461, xpbottler 492-493, autoanvil 508-511, autoenchant 516-519). Library: OpenModsLib `GenericTank`, `SyncableSides`, `EnchantmentUtils` (not read here; the XP level points are in planning/mods/openblocks.parts/xp.md). The XP fluid and its conversion are in xp.md and are not written again here. Vanilla names: planning/mods/openblocks.names.md.

Common to the five: a block entity that ticks on the server, a sided item and XP side set (the GUI's side selector toggles one face at a time), a tank of xpJuice (the XP fluid of xp.md; the sprinkler also takes water), a screen built on the generic configurable-slots GUI, and a block class with `OpenBlock` defaults. None of the five reads redstone in its Java (no power check in any of the block or entity classes read here: "not checked" is not needed, the classes have no such call).

### vacuumhopper
- Block `BlockVacuumHopper` (extends `OpenBlock`), block entity `TileEntityVacuumHopper` (interfaces: inventory provider, activate, GUI, entity selector, neighbour-aware). Registry name `vacuumhopper`, field `OpenBlocks.Blocks.vacuumHopper`.
- Material rock (`field_151576_e`). Render mode TESR only: the body and valves are drawn by the block entity's model, not by a block model. Not opaque (`func_149662_c` false). No rotation mode; placeable on any side (`canPlaceBlockOnSide` true).
- Shape: selection box from the constructor, a cube from 0.25 to 0.75 on every axis. Collision box (`func_149668_a`): a cube from 0.01 to 0.99 (near full, so entities walk into it and are caught).
- Entity contact (`func_149670_a`, the block's entity-inside): calls the entity's collect (below) for whatever touches the block.
- Inventory: 10 slots (`TileEntityInventory` "vacuumhopper", 10). Container: the 10 slots in a 5-wide grid at (44, 20), the player inventory from y 69; GUI 176 x 151.
- Tank: capacity `TANK_CAPACITY` = `xpToLiquidRatio(getExperienceForLevel(5))`: 20 mB per point of level 5. In the 1.7.10 points of xp.md (level 5 = 85 points) that is 1700 mB. Fluid: xpJuice only (the tank fills from XP orbs; the port's level points follow xp.md, so the value changes with them). GUI tank bar at (140, 18), 17 x 37, capacity `TANK_CAPACITY`.
- Sides: two side sets of six faces, `itemOutputs` and `xpOutputs`, each a `SyncableSides`. Their starting value is not set in the constructor (not checked in the library). The GUI toggles a face per click (`writeableSides.toggle`).
- Each game tick, unless disabled (`vacuumDisabled`, a `SyncableBoolean`):
  - client only: one "portal" particle at the block's centre, with random velocity (x and z in -0.5..0.5, y in -1..0).
  - both sides: the entities in the block's box grown 3 blocks on every side (`getEntitiesWithinAABB`) that pass the selector: an item projectile that is not rising (`motionY < 0.01`), an item the inventory can take (`testInventoryInsertion > 0`), an XP orb while the tank has space (`getSpace() > 0`). For each one, at centre distance `d` from the block centre:
    - `d < 1.1`: collect (below).
    - otherwise, while `1 - d/15 > 0`: the entity's velocity gains (dx/d, dy/d, dz/d) x (1 - d/15)^2 x (0.05 horizontal, 0.2 vertical). The pull is strongest near the block and fades to nothing at 15 blocks, but only entities inside the 3-block box are pulled at all.
  - server only: collect at `d < 1.1`. An item: a copy goes into the inventory (`insertItemIntoInventory`); the entity is removed when the copy is empty, otherwise its stack is set to the rest. An XP orb (only while the tank has space): `xpToLiquidRatio(orb value)` mB is filled into the tank (`fill`, true) and the orb is removed. The fill's return value is read: a partly full tank takes what fits, and the orb stays in the world with the points that did not fit (never lost; decided, see Open questions).
- Output, server only, every 10 game ticks (`ticks % 10 == 0`): if the tank needs a neighbour update, update it; distribute 50 mB of xpJuice to the tank's neighbours on the XP output faces; then move the first non-empty inventory slot (lowest index) into one item-output neighbour: the output faces are shuffled, the first that takes items gets up to 64 of the slot's stack (`moveItemInto` 64). One slot per 10 ticks. The block syncs when this tick ran or when an item or orb was taken.
- Disable: sneak plus right click with an empty held item (`player.isSneaking` and the main hand empty) toggles `vacuumDisabled`. Nothing else happens; the state is not shown to other players except through the synced flag. A disabled hopper does nothing in its tick (no pull, no collect, no output, no particle).
- Sounds: none. Particles: "portal" (client, per tick, above).
- Saved: this class writes and reads the inventory only (`writeToNBT`/`readFromNBT` of the 10 slots). The tank, the two side sets and the disabled flag are synced fields that this class does not write to NBT; whether the base class saves them is not checked. The port must save all of them (a loss of the tank or the sides on reload would be a save bug, see Hazards).
- Screen `GuiVacuumHopper` (`SyncedGuiContainer`, title "openblocks.gui.vacuumhopper"): a tank bar (above) and two tabs. Tab 1: chest icon, lightblue, label `openblocks.gui.item_outputs`, a six-face side selector for `itemOutputs`. Tab 2: xp bottle icon, blue, label `openblocks.gui.xp_outputs`, a six-face side selector for `xpOutputs`. Each side selector is 40 px wide at (15, 15), no default listener beyond the toggle.
- Renderer `TileEntityVacuumHopperRenderer`: texture `openblocks:textures/models/vacuumhopper.png` (the model's texture is 64 x 32). Draws the body at (x + 0.5, y + 1, z + 0.5), rotated 180 degrees about x (so the model is upside down in the world space). Model `ModelVacuumHopper`: the body is an 8 x 8 x 8 cube (`middle`, -4 to 4) at y 8. Six valve stacks, one per face, drawn only where the face is on a side set: a base plate (5 x 1 x 5, `output2`) and a 3 x 3 x 3 valve cap, which is `outputBoth` when the face is both an item and an XP output, `outputItems` for items only, `outputXP` for XP only. Face rotations: UP none, DOWN 180 degrees x, EAST 90 degrees z, WEST -90 z, NORTH -90 x, SOUTH 90 x. So the valves follow the GUI's side settings live.
- Recipe (Config 459-461): shapeless, 1 vacuumhopper from `minecraft:hopper` (field `field_150438_bZ`), `minecraft:obsidian` (`field_150343_Z`), `minecraft:ender_eye` (`field_151061_bv`).
- Settings: none of its own. The pull, the 3-block box, the 1.1 collect distance, the 15 fade, the 10-tick output, the 50 mB, the 64 items and the 5-level tank are constants in the Java (not in `Config`). The XP conversion is `Config.xpToLiquidRatio` (xp.md).
- Hazards: a partly full tank takes only what fits; the orb keeps the points left over (decided: never lost, never made). The entity selector accepts an item projectile that is falling; the rising ones pass (the world group's cannon leaves its flying items alone).

### xpbottler
- Block `BlockXPBottler` (extends `OpenBlock`), block entity `TileEntityXPBottler` (inventory provider, GUI, configurable slots, neighbour-aware). Registry name `xpbottler`, field `OpenBlocks.Blocks.xpBottler`, texture name `xpbottler_front`.
- Material rock. Rotation: four directions (`FOUR_DIRECTIONS`, the block faces the player). Default cube, opaque, normal render. Five face textures from its `Icons`: `openblocks:xpbottler_front`, `_top`, `_sides` (the four sides), `_bottom`, `_back`.
- Inventory: 2 slots. Slot 0 is the input and takes only glass bottles (`Items.glass_bottle`, `field_151069_bo`); slot 1 is the output (XP bottles, the only thing it fills). The container puts slot 0 at (48, 30) and slot 1 at (110, 30), both restricted slots; the player inventory from y 69. GUI 176 x 151 with a tank bar at (140, 18), 17 x 37, capacity `TANK_CAPACITY` = `xpToLiquidRatio(8)` = 160 mB (8 points, a constant here, not the level points of xp.md), a progress bar at (72, 33) for 40 ticks (`PROGRESS_TICKS`).
- Fluid: xpJuice only, one tank of 160 mB.
- Each server tick (not on the client):
  - xp side (auto-drink flag set): if the tank needs a neighbour update, update it; then fill 10 mB per tick from the neighbours on the XP side faces (`fillFromSides` 10).
  - output side (auto-eject flag, and slot 1 non-empty): move one item from slot 1 to one neighbour on the bottle side faces (`moveItemsToOneOfSides` 1, sides shuffled).
  - input side (auto-extract flag, and no glass bottle in slot 0): pull one glass bottle from one neighbour on the glass side faces (`moveItemsFromOneOfSides` 1 into slot 0).
  - the work runs while there is space in the output (empty, or XP bottles below the stack limit), a glass bottle in slot 0 and a full tank (`tank == capacity`). `WorkerLogic.checkWorkCondition` is fed that; the library's counter is not read here, so whether progress resets when the condition drops is not checked.
  - on completion (after 40 ticks, `logic.update()` true): the sound `openblocks:bottler.signal` (volume 0.5, pitch 0.8) at the block; one glass bottle is taken from slot 0; the tank is set empty (`setFluid(null)`, the whole 160 mB goes, not 8 points at a time); one XP bottle is added to slot 1 (a new stack or count + 1).
  - then the block syncs (every tick the entity runs on the server).
- Sides: three `SyncableSides` (glass, bottles, XP) and three auto flags (`automaticSlots`, flag per tab: input, output, xp). The GUI has one tab per flag: input is a glass bottle tab (blue, label `openblocks.gui.autoextract`), output an XP bottle tab (lightblue, `openblocks.gui.autoeject`), xp a bucket tab (green, `openblocks.gui.autodrink`); each tab has a six-face side selector and a toggle. The flags' starting values are not set in the constructor (not checked).
- Saved: this class writes and reads the inventory only (2 slots), as in the vacuum hopper. The progress, the tank, the three side sets and the auto flags are synced fields not written here (base save not checked): the port must save all of them.
- Redstone: none read (no power call). Neighbour change only sets the tank update flag. Particles: none. Sounds: the bottler signal above.
- Recipe (Config 492-493): shaped, 1 xpbottler from `"iii"/"ibi"/"iii"`, `i` = `c:ingots/iron`, `b` = `minecraft:glass_bottle`.
- Settings: none of its own. The 40-tick work, the 10 mB per tick fill, the 8-point tank and the one-bottle output are constants in the Java. The XP per bottle (8 points) is `XP_BOTTLE` in xp.md's conversion (`XP_PER_BOTTLE` = 8).

### autoanvil
- Block `BlockAutoAnvil` (extends `OpenBlock`), block entity `TileEntityAutoAnvil` (inventory provider, GUI, configurable slots, neighbour-aware). Registry name `autoanvil`, field `OpenBlocks.Blocks.autoAnvil`.
- Material anvil (`field_151574_g`). Sound: anvil step (`field_149788_p`). Rotation: two directions (`TWO_DIRECTIONS`). Render mode TESR only: the block is drawn by its entity's model. Not opaque (`func_149662_c` false); not a full-cube light blocker (`func_149747_d` false: no side is solid). Default block bounds (the block class sets none; the port's box is the model's box, not checked).
- Model `ModelAutoAnvil` (texture `openblocks:textures/models/autoanvil.png`, 128 x 32): four stacked parts, always all drawn: base 16 x 6 x 10 at y 0, neck 8 x 5 x 4 at y 6, top 10 x 1 x 8 at y 11, cap 14 x 4 x 12 at y 12. The renderer moves it up 1 block and centres it, turns it 180 degrees about x, then rotates it by minus the block's orientation about y. No state changes the shape.
- Inventory: 3 slots. Slot 0 (tool): accepts a damageable item (the method `func_77616_k`; its name is not in the names table, not checked) or the item `field_151134_bR` (enchanted book per names table). Slot 1 (modifier): any item. Slot 2 (output): not accepted from outside (`func_94041_b` false for slot 2). Container: tool at (14, 40), modifier at (56, 40), output at (110, 40), all restricted slots; the player inventory from y 93; GUI 176 x 175.
- GUI: decorative hammer sprite at (80, 34) and plus sprite at (36, 41); a tank bar at (140, 30), 17 x 37, capacity `TANK_CAPACITY`. Four tabs, one per auto flag: tool (diamond pickaxe item, blue, label `openblocks.gui.autoextract`), modifier (enchanted book, lightblue, `openblocks.gui.autoextract`), output (green, a diamond pickaxe with fortune 1, `openblocks.gui.autoeject`), xp (yellow, bucket item `field_151133_ar`, `openblocks.gui.autodrink`). The Java's comment in that tab names an axe; the item in code is `field_151046_w`, the diamond pickaxe (decided, see Open questions). Each tab has a six-face side selector.
- Fluid: xpJuice only, one tank. Capacity `TANK_CAPACITY` = `xpToLiquidRatio(getExperienceForLevel(45))`: level 45 is 2490 points by the formula of xp.md (3.5 L^2 - 151.5 L + 2220, level above 30), so 49 800 mB. That is computed from xp.md's formula, not read from the library.
- Each server tick (not on the client):
  - xp flag set: if the tank needs a neighbour update, update it; fill 100 mB per tick from the neighbours on the XP side faces (`fillFromSides` 100).
  - output flag set and slot 2 non-empty: move one item from slot 2 to one neighbour on the output faces (`moveItemsToOneOfSides` 1, shuffled).
  - tool flag set and slot 0 empty: pull one item from one neighbour on the tool faces into slot 0.
  - modifier flag set: pull one item from one neighbour on the modifier faces into slot 1 (no empty check in the Java; the library's stacking is not read).
  - repair: a counter starts at 40 (`TOTAL_COOLDOWN`) and goes down by one every tick; when it is below zero (and the counter is decremented whether or not the output is full), if slot 2 is empty: `repairItem`. It resets to 40.
  - `repairItem`: the anvil result is the port's own pure Rust (`anvil_result`, the autoanvil ticket) from vanilla's rules of today: repair by material, two items joined (enchantments merged), enchanted book, prior-work penalty. It takes the tool in slot 0 and the modifier in slot 1 and gives an output, a level cost and a modifier cost. Other mods get the same result through `anvil_update_server`. The XP cost is `getExperienceForLevel(levelCost)` converted to mB (`xpToLiquidRatio`). Only if the tank holds exactly that amount (`drain(amount, false)` equal to the cost) is it drained; then the modifier count drops by the helper's modifier cost (a cost of 0 clears the modifier slot), slot 0 is cleared and the output goes to slot 2, with the sound `random.anvil_use` (volume 0.3, pitch 1.0). A short tank does nothing: the tool stays.
  - the tank is synced when it changed.
- Sides: four `SyncableSides` (tool, modifier, output, xp) and four auto flags (`AutoSlots` tool, modifier, output, xp). Starting values not set in the constructor (not checked).
- Saved: the inventory only (3 slots), as in the other machines here; the tank, the sides, the flags and the repair counter are not written by this class (base save not checked). The port must save all of them.
- Redstone: none read. Neighbour change sets the tank update flag only. Particles: none.
- Recipe (Config 508-511): shaped, 1 autoanvil from `"iii"/"iai"/"rrr"`, `i` = `c:ingots/iron`, `a` = `minecraft:anvil` (`field_150467_bQ`), `r` = `c:dusts/redstone`.
- Settings: none of its own. The 40-tick repair counter, 100 mB per tick fill and the four flags are constants in the Java.


### autoenchantmenttable
- Block `BlockAutoEnchantmentTable` (extends `OpenBlock`), block entity `TileEntityAutoEnchantmentTable` (inventory provider, GUI, configurable slots, neighbour-aware). Registry name `autoenchantmenttable`, field `OpenBlocks.Blocks.autoEnchantmentTable`.
- Material rock. Shape: bounds 0 to 1 on x and z, 0 to 0.75 tall (three quarters of a block). Render mode BOTH: a block model plus the book drawn by the block entity. Not opaque (`func_149662_c` false), no solid side (`func_149747_d` false). Textures: top `openblocks:autoenchantmenttable_top`, bottom `openblocks:autoenchantmenttable_bottom` (the four sides: not checked here).
- Client particles (`randomDisplayTick`, client only): for each bookshelf (`minecraft:bookshelf`, `field_150342_X`) in the 5 x 5 ring around the block, skipping the 3 x 3 centre, with a 1 in 16 roll per cell (per the cell's loop, two cells high from y to y+1): if the cell between it and the table is air, one "enchantmenttable" particle from the table's top (y + 2) with a random spread toward the shelf.
- Inventory: 2 slots. Slot 0 (input) takes only items without an enchantment (`!isEnchanted`); slot 1 (output) takes nothing from outside. Container: input at (18, 40), output at (100, 40), restricted; the player inventory from y 93; GUI 176 x 175.
- GUI: a level slider at (44, 39), 45 px wide, values 1 to 30 (the slider sends `changeLevel`), a label "openblocks.gui.max_level" with the max level at (40, 25), a tank bar at (140, 30), 17 x 37, capacity `TANK_CAPACITY`. Tabs, from the top: input (blue, diamond pickaxe `field_151046_w`, `openblocks.gui.autoextract`), xp (green, bucket `field_151133_ar`, `openblocks.gui.autodrink`), output (lightblue, the pickaxe with fortune 1, `openblocks.gui.autoeject`). Each tab has a six-face side selector.
- Fluid: xpJuice only. `TANK_CAPACITY` = `LiquidXpUtils.getLiquidForLevel(30)` = 20 mB per point of xp.md's points for level 30 (825 points by the formula of xp.md, so 16 500 mB; computed from that formula, not read from the library).
- Target level: a `SyncableInt`, default 1 (`changeLevel` sets it and syncs; the Java does not clamp it on the server, the slider's range is the only limit).
- Max level (`onInventoryChanged`, on each change to the inventory, both sides): the power from the table's surroundings (`EnchantmentUtils.getPower`, the bookshelves; the library not read) and the input's enchantability (its item's `func_77619_b`, or 30 when empty) give `calcEnchantability(…, true)`; shown in the GUI.
- Each server tick (after the book animation):
  - xp flag set: if the tank needs a neighbour update, update it; fill 80 mB per tick from the neighbours on the XP faces (`fillFromSides` 80).
  - output flag set and slot 1 non-empty: move one item to one neighbour on the output faces (shuffled).
  - input flag set and slot 0 empty: pull one item from one neighbour on the input faces into slot 0.
  - enchant, only when slot 0 holds a valid item and slot 1 is empty: `xpRequired` = `getLiquidForLevel(target)`; if it is above 0 and the tank holds at least that: `enchantability` = `calcEnchantability(input, power, true)`; if it is at least the target, a copy of one input item is enchanted to the target (`EnchantmentUtils.enchantItem`, random source the world's). If that succeeds: the tank drains `xpRequired` (exactly the level's mB), one input is removed, the enchanted copy goes to slot 1 and the block syncs. One enchant per attempt, no progress bar.
  - the tank is synced when it changed.
- Book animation (`handleBookRotation`, both sides, every tick): a player within 3 blocks turns the book toward them and the book's spread grows by 0.1 per tick, the book's page flips follow; the rest of the animation (page flip speeds, the rotation when nobody is near) is not read here.
- Renderer `TileEntityAutoEnchantmentTableRenderer`: draws the vanilla enchanting-table book (`textures/entity/enchanting_table_book.png`, `ModelBook`) floating above the table at (x + 0.5, y + 0.75, z + 0.5), bobbing with the tick count, turned to the book rotation, with the page flip and spread from the entity.
- Saved: the inventory only (2 slots), as in the other machines here; the tank, the three sides, the flags, the target level and the max level are not written by this class (base save not checked). The port must save all of them.
- Redstone: none read. Neighbour change sets the tank update flag only.
- Recipe (Config 516-519): shaped, 1 autoenchantmenttable from `"iii"/"iei"/"rrr"`, `i` = `c:ingots/iron`, `e` = `minecraft:enchanting_table` (`field_150381_bn`), `r` = `c:dusts/redstone`.
- Settings: none of its own. The 80 mB per tick fill, the 1-to-30 slider and the 3-block book reach are constants in the Java.
- Hazards: `changeLevel` takes any int (no clamp); a target above 30 needs an XP amount above the tank's size and never enchants (no crash; the port clamps it to 1..30, the slider's range, see Open questions).


### sprinkler
- Block `BlockSprinkler` (extends `OpenBlock`), block entity `TileEntitySprinkler` (inventory provider, GUI, neighbour-aware). Registry name `sprinkler`, field `OpenBlocks.Blocks.sprinkler`.
- Material water (`field_151586_h`). Rotation: two directions (`TWO_DIRECTIONS`). Render mode TESR only (the model is drawn by the entity). Not opaque. Not replaceable (`isReplaceable` false). Placeable only on the top of a solid block (`isOnTopOfSolidBlock` on the side it is placed against).
- Shape: the box is 0.3 to 0.7 across, 0 to 0.3 tall, 0 to 1 long, turned by the block's orientation (collision and selection both).
- Model `ModelSprinkler` (texture `openblocks:textures/models/sprinkler.png`, 64 x 32): two side rails (1 x 1 x 12 at x -2 and x 2, y 14), two end caps (6 x 3 x 1 at y 13, z -7 and z 6) and the spray bar (1 x 1 x 12 at y 15.5, y offset -2.3). The spray bar turns about z by 30 degrees times the spray direction: `sin(ticks x 0.02)` while it is enabled, 0 when not (a swing of about 314 ticks, once per cycle). The renderer turns the model by minus the block's orientation about y.
- Tank: one tank of `Config.sprinklerInternalTank` (50 mB), fluids water and xpJuice (the first one put in sets the fluid). It fills from the block below only (`fillFromSide` DOWN) and only when empty (`fluid <= 0`), with the neighbour update flag handled first. `canDrain` is false (no pipe takes from it). The GUI has no tank bar (see Screen).
- Inventory: 9 slots (`TileEntityInventory` "sprinkler", 9), for bonemeal. Container: a 3 x 3 grid at (62, 18), the player inventory from y 85; GUI 176 x 167, a stock `BaseGuiContainer` with no extra component (`GuiSprinkler` has no customisation).
- No side settings: the sprinkler has no `SyncableSides` (the only inputs are the fill from below and the bonemeal in the inventory).
- Each game tick (both sides, after the tick of the water and bonemeal checks):
  - if the tank is empty: fill it from below (above).
  - every `sprinklerBonemealConsumeRate` (600) ticks: if a bonemeal (dye, metadata 15) is in the inventory, one is taken (`consumeFirstInventoryItem`) and `hasBonemeal` is set; otherwise not.
  - every `sprinklerWaterConsumeRate` (20) ticks: one mB is drained (`drain(1, true)`) and the sprinkler is enabled if that drained something, else disabled; syncs.
  - the counter `ticks` goes up by one every tick (it drives the spray swing).
  - if enabled: the client draws the spray; the server runs `attemptFertilize`.
- Spray (client only, while enabled, the tank holds fluid and the particle setting is 0 to 2): the fill factor `SPRINKER_MOD` = 1, 5 or 20 for particle settings 0, 1, 2 (a spray only on ticks divisible by it), the spacing `SPRINKER_DELTA` = 0.2, 0.25, 0.5 along the nozzle from -0.5 to 0.5 blocks; each jet has velocity 0.35 up, a forward push by `sin(25 x spray direction)` and a side scatter of `sin(25 degrees x (random - 0.5))`; the spawned particle is `FXLiquidSpray` (an `EntityFX`, the tank's fluid as its sprite, scale 0.3, gravity 0.7). Setting 3 draws nothing.
- Fertilise (server only, enabled, each tick): chance 1 in `sprinklerFertilizeChance` (500), or 1 in `sprinklerBonemealFertizizeChance` (200) while bonemeal is set (`hasBonemeal`). When it hits: a random x and z within `sprinklerEffectiveRange` (4: the 9 x 9 square centred on the sprinkler, drawn with `nextInt(2r + 1) - r`), and for y from the sprinkler's y - 1 to y + 1 a bonemeal application (`ItemDye.applyBonemeal` on a copy, by a fake player from the pool); it stops at the first cell that takes it. The bonemeal in the inventory is not used up by a fertilise, only by the 600-tick consume.
- Saved: the inventory only (9 slots, the bonemeal), as in the other machines here. The tank, the flags (`enabled`, the one flag of `Flags`), the tick counter and `hasBonemeal` are synced fields this class does not write (base save not checked). Loss of the enabled flag or the tank on reload would only cost a tick of spray; the port saves them all anyway.
- Redstone: none read. Neighbour change sets the tank update flag only.
- Recipe (Config 442-445): shaped, 1 sprinkler from `"ifi"/"iri"/"ifi"`, `i` = `c:ingots/iron`, `f` = `minecraft:iron_bars` (`field_150411_aY`), `r` = `minecraft:redstone_torch` (`field_150429_aA`).
- Settings (Config, from base's table): `sprinkler/fertilizeChance` (500), `sprinkler/bonemealFertilizeChance` (200), `sprinkler/effectiveRange` (4), `sprinkler/internalTankCapacity` (50 mB, not online-modifiable), `sprinkler/bonemealConsumeRate` (600), `sprinkler/waterConsumeRate` (20).
- Hazards: a rate of 0 means never (the periodic step never runs: no bonemeal taken, no water drained, the enabled flag keeps its last value); a fertilise chance of 0 means never (decided, no division). A negative effective range breaks the random draw, so the port clamps it to at least 0.

## For base
- Display names: the jar's own, from `assets/openblocks/lang/en_US.lang`, for the five blocks (`vacuumhopper`, `xpbottler`, `autoanvil`, `autoenchantmenttable`, `sprinkler`), copied by `base-content`. Screen titles and tab labels are the jar's keys used here: `openblocks.gui.vacuumhopper`, `openblocks.gui.item_outputs`, `openblocks.gui.xp_outputs`, `openblocks.gui.autoextract`, `openblocks.gui.autoeject`, `openblocks.gui.autodrink`, `openblocks.gui.max_level`. No name is made up.
- Creative tab: the five blocks in the OpenBlocks tab; base picks the place.
- Mining (base's tag files): vacuumhopper, xpbottler and autoenchantmenttable (rock) and autoanvil (anvil material) need a pickaxe; sprinkler (water material) needs no tool.
- Textures in `mods/openblocks/asset-map.json`: `openblocks:textures/models/vacuumhopper.png` (64 x 32), `openblocks:textures/models/autoanvil.png` (128 x 32), `openblocks:textures/models/sprinkler.png` (64 x 32); the XP bottler faces `openblocks:xpbottler_front`, `_top`, `_sides`, `_bottom`, `_back`; the table faces `openblocks:autoenchantmenttable_top` and `_bottom` (its four sides: the jar's file name, not checked here). The enchanting book is vanilla's `textures/entity/enchanting_table_book.png`. The sprinkler's spray uses the tank fluid's own sprite (water or xpJuice, from `xp-juice`).
- GUI backgrounds: none of the five screens has a texture of its own; all draw the library's panel (see "Screens" in planning/mods/openblocks.groups.md).
- Sounds in `asset-map.json`: `openblocks:bottler.signal` (xpbottler, volume 0.5, pitch 0.8); vanilla `random.anvil_use` (autoanvil, volume 0.3, pitch 1.0); the anvil step (autoanvil block, vanilla).
- Tab icons are vanilla items (diamond pickaxe, enchanted book, bucket, glass bottle, XP bottle, chest): no texture file.
- Particles: vanilla `portal` (vacuumhopper, client) and `enchantmenttable` (autoenchantmenttable, client); the sprinkler's spray is `FXLiquidSpray`, client only.

## Registry (summary)

5 blocks, 0 items, 5 GUIs (four custom, one stock), 5 recipes (vacuumhopper shapeless; xpbottler, autoanvil, autoenchantmenttable and sprinkler shaped), 5 block entities, 4 renderers (vacuumhopper, autoanvil, autoenchantmenttable, sprinkler), 0 entities.

## Hazards (summary)

- Vacuum hopper: a partly full tank takes what fits; the orb keeps its leftover points.
- Sprinkler: a rate of 0 and a fertilise chance of 0 mean never; the effective range is clamped to 0 or more.
- Auto enchanting table: the target level is clamped to 1 to 30 on the server.
- Auto anvil: a short tank does nothing (the tool stays); the anvil result is the port's own rule, not the library's.
- Saves: each block saves every synced field it has (tank, sides, flags, counters), not only its inventory.
- Freezes: the vacuum pull is bounded (3-block box, collect at 1.1, pull fades to 0 at 15) and its output is one slot per 10 ticks; no loop is unbounded.

## Hooks (summary)

Block entities and blocks: `block_entity_tick`, `block_entity_client_tick`, `block_entity_submit`, `level_entities_in`, `experience_orbs`, `entity_inside` (vacuumhopper), `fluid_tank_insert`, `fluid_tank_extract`, `fluid_tank_capacity`, `declare_fluid`, `block_fluids`, `container_insert`, `container_kind_space`, `item_container_extract`, `can_place_item` (sprinkler), `level_bone_meal` and `fake_player` (sprinkler), `play_sound` and `level_level_event` (xpbottler, autoanvil), `client_particle_added` and `particle_key` (vacuumhopper, autoenchantmenttable), `player_is_secondary_use_active` (vacuumhopper sneak toggle), `anvil_update_server` (autoanvil's result, given to other mods), `item_resource_enchant_randomly` (autoenchantmenttable's roll). The engine's `anvil_update` and `anvil_update_client` exist (`make hook-find`).

## Open questions

Decided here (the conductor's answers, written in the sections above): the tool item `field_151046_w` is the diamond pickaxe; the auto enchanting table's level is clamped to 1..30; vacuumed XP that does not fit stays as an orb with its leftover points; a sprinkler rate of 0 and a chance of 0 mean never; the anvil result and level cost are pure Rust from vanilla's rules of today, given to other mods by `anvil_update_server`; enchanting rolls with `item_resource_enchant_randomly` (the hook-find neighbour `enchant_item` is the event, not the roll).

Still open (checked in the tickets, not here): the starting values of the side sets and auto flags (the content or block entity ticket reads the constructors); the XP points of levels 30 and 45 and the tank sizes come from xp.md's formula and are checked when `xp-juice` lands; the exact vanilla numbers for the anvil's repair share and enchantment merge (the autoanvil pure ticket checks them against vanilla's current rules).

### maps

# OpenBlocks: group `maps` (part maps)

The height map projector (block, screen, light, hologram), the empty map and the height map items, the cartographer (item and flying entity), the map data (how heights and colours are read, stored, sent) and the recipes of all of them. Source: OpenBlocks 1.7.10-1.6 (Agrarian Skies 2). Java paths are under `assets/decompiled/OpenBlocks-1.7.10-1.6/openblocks/`. Vanilla names are in `planning/mods/openblocks.names.md`; `field_151061_bv` is `ender_eye` there.

Registry: `OpenBlocks.java:523` projector (`@RegisterBlock`, tile entity `TileEntityProjector`), `:586` height_map, `:588` empty_map, `:590` cartographer, `:347` the cartographer's entity (id 705). Recipes: `Config.java:583-596` (projector), `:762-773` (empty map, with the two map recipes and their `RecipeSorter` lines `:764-769`), `:775-777` (cartographer). Settings: `Config.java:262-265` (cartographer), `:288-309` (projector); base's table has the defaults. The map update tick is `common/ServerTickHandler.java:12-33` (listed under base's "For the other groups").

Map materials used here (base's, see `## For base`): `map_memory` (empty map recipe, resize recipe), `map_controller` (empty map recipe), `assistant_base` (cartographer recipe).

## Corrections to the map outline

- The outline's "2 map recipes" are `MapCloneRecipe` and `MapResizeRecipe`. The projector recipes, the empty map recipe and the cartographer recipe are in `Config.register`; they belong to this group too and are written below.
- The outline's cartographer tracking "8" is right: `EntityRegistry.registerModEntity(..., 705, ..., 64, 8, true)`: range 64 blocks, update frequency 8, velocity updates on.
- `EntityViewportController` (`client/entity`) is not referenced by any other class in the decompile (`java-find`): it is not ported (no block, item or feature uses it).
- `Config.litWhenDisplayingMap` (`lightUpWhenWorking`, default true) is never read: `BlockProjector.getLightValue` lights the block by its active bit only. See Hazards.
- `ItemHeightMap` sets no creative tab and its creative list is empty: a height map is never in the creative tab. Only the empty map and the cartographer are listed there.
- `AdapterProjector` (`integration`) is a ComputerCraft adapter: left out with the integration group.

## The projector (block, tile entity, screen, hologram)

### projector (block)
- Class `BlockProjector` (extends `OpenBlock`, which is not ported: the port's block is its own). Registry name `projector`, tile entity `TileEntityProjector`.
- Material iron (`field_151573_f`). Hardness not set in the class: the `OpenBlock` default applies (hardness 1.0, stone step sound, `planning/mods/openblocks.names.md` facts). Breaking drops the tile entity's inventory (the one map slot; `OpenBlock` rule).
- Shape: a half-height block: box 0,0,0 to 1,0.5,1 (`setBlockBounds` at `:27`). Not opaque, not a normal cube, not rendered as a normal block (`func_149662_c`, `func_149637_q`, `func_149686_d` all false). Render: custom, `setRenderMode(BOTH)`; render pass 1 (`func_149701_w` returns 1); `canRenderInPass` true for every pass. The vanilla names of `func_149750_m` and `func_149637_q` are not in the names file (not checked; behaviour as written: not a cube, not opaque).
- Textures: north, south, east and west faces `stone_slab_side`; top and bottom `stone_slab_top` (the block's default icon). Today these are `minecraft:block/smooth_stone_slab_side` and `minecraft:block/smooth_stone`. Cone sprite `openblocks:projector_cone`, or `openblocks:projector_cone_grid` when `renderHoloGrid` is on.
- Meta: bit 0 is "active" (the tile entity's map id is 0 or more). No other meta bits. The rotation is not in the meta.
- Light: `getLightValue` = `clamp(projectorLightLevelValue, 0, 15)` when active, 0 when not. Default `projectorLightLevelValue` 10. The light depends on the active state only (see the `litWhenDisplayingMap` correction).
- Redstone: none. Sounds and particles: none in these classes.
- Right click opens the screen (`canOpenGui` true, server and client screens below).

### projector cone (pass 1, the hologram's light beam)
- Drawn by `BlockProjectorRenderer.renderWorldBlock` in render pass 1 only, when `renderHoloCone` is on (default true) and the active bit is set. Pass 0 draws the slab (standard block render).
- Origin: the block's centre x and z, at local height 0.5 (the slab top) rising to 1.5. Four faces (north, west, south, east), each two quads (the `renderXFace` functions). Per face: the bottom edge sits 0.25 in from the block's side (z = 0.25 for north, x = 0.25 for west, z = 0.75 for south, x = 0.75 for east) and spans `CONE_BEGIN` to `CONE_END`; the top edge sits on the block's side (z = 0 for north) and spans 0 to 1 at local height 1.0 (1 block above the slab top).
- `CONE_BEGIN` and `CONE_END`: 0.25 and 0.75 when the grid is off (a 0.5 wide bottom edge); 0.0 and 1.0 when the grid is on (a 1.0 wide bottom edge, the grid texture).
- UV: the cone sprite's minU, minV, maxU, maxV. The top edge (local height 1.0) uses (maxU,minV),(minU,minV); the bottom edge uses (maxU,maxV),(minU,maxV).
- Brightness: when `coneBrightness` is not -1 it is clamped to 0..255 and used for the cone; at -1 the world brightness of the position is used (the Java: light blue in day, dark blue at night). `coneBrightness` default -1.
- Drawn at the block's position (`tex.setTranslation(x, y + 0.5, z)`), then the translation is undone.

### projector (tile entity)
- Class `TileEntityProjector` (`SyncedTileEntity`, `IHasGui`, `IInventoryProvider`, `ISyncListener`, `IRotatable`). `canUpdate` false: no tick.
- Inventory: one slot (`"openblocks.projector"`, size 1, stack limit 1). It accepts only an `ItemHeightMap` or an `ItemEmptyMap` (`isItemValidForSlot`).
- Slot changes (server only, `onInventoryChanged`): a count-1 height map sets the map id to the stack's damage (the map id); a count-1 empty map is replaced in the slot by `ItemEmptyMap.upgradeToMap` (a new map id; see items); anything else sets the id to -1. Then `sync()`, the block's active bit is set to (id >= 0), and if the bit changed the block is re-set and light-updated (`setBlockMetadataWithNotify` and the light refresh call; name not checked).
- Synced fields: `rotation` (a byte, 0 by default; `rotate(delta)` sets `(rotation + delta) & 3`, then `sync()`) and `mapId` (an int, -1 by default). Whether the save keeps the sync fields is not checked: the tile entity's own NBT writes only the inventory (`writeToNBT` calls `inventory.writeToNBT`). See Hazards.
- `onSync`: when the map id changes to 0 or more and the map is empty on this client, `MapDataManager.requestMapData` asks the server for it.
- `getMap()`: the map record for the id, or null with no world or a negative id.
- `markMapDirty()`: `MapDataManager.instance.markDataUpdated(world, id)`, with the guard noted under Hazards.
- Render bounding box: 1 x 5 x 1 blocks above the block (the hologram height).
- Render passes: `shouldRenderInPass` true for passes 0 and 1.

### projector (screen): `GuiProjector` and `ContainerProjector`
- Screen 176 x 234 px, texture `openblocks:textures/gui/projector.png`. Player inventory at (8,152) (`addPlayerInventorySlots`).
- One restricted slot at (79,130): a height map or an empty map, one item. `getMapId` is the height map's damage, or null.
- Two buttons 13 x 13 px: left at (7,130) from sheet (176,0); right at (152,130) from sheet (189,0), drawn with width -13 (mirrored). A click calls `rotate(-1)` and `rotate(+1)` (the `IRotatable` remote call to the server). Each click turns the hologram 90 degrees (`rotation()` times 90 about Y).
- View: a 160 x 138 px rectangle at (left+8, top+8), cleared to black with a depth trick. The map is drawn only when the id is not null and the record is valid (not a stub).
- Map centre on screen: (left+88, top+77). Scale: 90 px per block (`scale` = 90). The view is a trackball (`TrackballWrapper(1, 150)`): it starts from the player's view yaw on the first frame, and again on a middle mouse press; the mouse drag turns it.
- Height marker `mapHeight`: starts at 2.0, changes by mouse wheel / 1000 per wheel unit, clamped to -5.0 .. 10.0. The guide draws five green square outlines at heights 0 to 4 and a red outline at `mapHeight` (a guide, not a clip).

### projector (hologram: `HeightMapRenderer`)
- Client only. One cache entry per map id (`MapRenderData`), created on first draw and never removed. The entry rebuilds when the record object changes (identity hash differs from the last drawn object).
- Build: for layer 0 (terrain) then layer 1 (liquid), each pixel with colour id not 0: its height h (the port: 0 to 319 in 16 bits; the Java: an unsigned byte) selects a plane `levels[h]` (a 64 x 64 int array, allocated on first use); the pixel gets the MapColor's RGB with alpha `layer.alpha << 24`. Terrain alpha -1 is opaque; liquid alpha -128 gives 0x80 alpha. Where terrain and liquid both sit on the same height and pixel, the liquid (layer 1) wins.
- One plane per height that has any pixel: an XZ quad from (0, h/64, 0) to (1, h/64, 1) (`PLANE_HEIGHT` 0.015625 per height unit). A height of 255 is 3.98 blocks up. Texture: one 64 x 64 cell of a `DynamicTextureAtlas` per plane (`atlas` cell size 64); pixel column = map X, pixel row = map Y (the cell's U runs with world x, V with world z). The atlas capacity is not checked (the number of planes can reach 256).
- The display list is compiled once per rebuild (GL list, `GL_COMPILE`, lighting off, culling off, blending on, white vertex colour). Draw: bind the atlas and call the list.
- Placement in the projector: the map is drawn at local y + 1.0 (translate 0,1,0) in pass 1 and later, inside the block's rotation (90 degrees x rotation, about Y) and its 0.5 centring.
- Memory: see Hazards (the cache and its GL objects are never freed).

### projector (model and animation): `ModelProjector` and `TileEntityProjectorRenderer`
- Texture `openblocks:textures/models/projector.png`, texture size 32 x 32. Model units are 1/16 block.
- `base1`: plate 8 x 1 x 8 px at (-4,0,-4), pivot (4,0,4) px. Four arms (`makeOuterArm`): each 1 x 5 x 1 px at (-0.5,-0.5,-0.5), pivot (posX, 1, posZ) with posX and posZ in +-3 px, yaw +-45 degrees (`DEG_45`), texture offsets (4i, 14).
- `base2`: plate 4 x 1 x 4 px at pivot (4,0,4), with four posts 1 x 2 x 1 px at the plate's corners (offsets (0,20), (4,20), (8,20), (12,20)).
- Renderer: translate (x+0.5, y, z+0.5), rotate 90 x rotation about Y, translate (-0.5, 0, -0.5). Then the model at (0.25, 0.5, 0.25).
- Animation, when the map id is 0 or more (active): `base1` yaw = ticks x 0.01 rad, `base2` yaw = ticks x 0.3 rad, arm angle = 0.25 x sin(ticks x 0.005) + 0.25 rad (0 to 0.5). Ticks are the world's tick count (`OpenMods.proxy.getTicks`). Not active: all zero.

## The empty map and the height map (items)

### empty_map (item)
- Class `ItemEmptyMap`. Tab `tabOpenBlocks`. Stack size not set (the vanilla default; not checked). No subtypes; the meta is 0 and the data is the NBT tag `Scale` (a byte, 0 to 4).
- Creative list: four stacks, scales 0, 1, 2, 3 (`MAX_SCALE` 4 is not used by the list).
- Tooltip (client): `Scale: 1:N` with N = 2 to the power of `Scale` (1, 2, 4 or 8 for the creative entries).
- Upgrade (`upgradeToMap(world, stack)`): `MapDataManager.createNewMap(world, scale)` makes a new map id, and the result is a `height_map` stack (count 1) with damage = the new id. Happens in the projector slot and when the cartographer takes the empty map in.
- Recipes: see Recipes.

### height_map (item)
- Class `ItemHeightMap`. No tab (not in the creative tab). Subtypes on; max damage 0 (no durability). The damage is the map id (`map id = stack.damage`). Stack size not set (the vanilla default; not checked).
- Tooltip (client): when the record is valid: `Center X: %d`, `Center Z: %d` (the record's chunk-aligned centre, in blocks) and `Scale: 1:N` with N = 2 to the power of the record's scale. When the record is empty (no record on this client): `MapDataManager.requestMapData` for its id (the request is made only then; the stub that follows stops repeats).
- Recipes: the map clone recipe makes two of them from one (see Recipes).

### The map record (`HeightMapData`, the world's saved data)
- Saved as one world data entry named `height_map_<id>` (`getMapName`). The id comes from the world's unique id counter for `height_map` (`createNewMap`).
- Fields: `layers` (an array; 2 after `resetMap`, 0 right after `createNewMap`), `dimension` (int), `centerX` and `centerZ` (ints, chunk aligned: `x >> 4 << 4`), `scale` (a byte, 0 to 4).
- Layer: `alpha` (a byte: -1 for the terrain, -128 for the liquid), `heightMap` (the Java: byte[4096], 0 to 255 unsigned; the port: 4096 heights of 16 bits, 0 to 319), `colorMap` (byte[4096], a MapColor id 0 to 61; 0 means nothing there).
- Pixel index = 64 x row + column: row = map Y (world z direction), column = map X (world x direction).
- NBT: `Dimension`, `CenterX`, `CenterZ`, `Scale`, `Layers` (a list of compounds: `Alpha`, `Height` and `Color` as byte arrays).
- Stream (network): int dimension, int centerX, int centerZ, byte scale, VLI layer count, then per layer: byte alpha, 4096 heights, 4096 colour bytes. In the Java one layer is 8193 bytes and a map 16,400 raw; in the port, with 16-bit heights, 12,289 and 24,592 (sent compressed; the compressed size is not checked).
- Record states: VALID (a real record, `isValid` true); STUB (the client's placeholder after a request, `isValid` false, `isEmpty` false); EMPTY (no record: the shared `HeightMapData.EMPTY`, `isEmpty` true); INVALID (a negative id: the shared `HeightMapData.INVALID`, `isValid` false, `isEmpty` false).

### Map size and scale (all numbers)
- Scale s, 0 to 4. Blocks per pixel: 2^s (1, 2, 4, 8, 16). Pixels per chunk: 16 / 2^s (16, 8, 4, 2, 1). Chunks per side: 4 x 2^s (4, 8, 16, 32, 64). Chunks in the map (the bits): 16, 64, 256, 1024, 4096. Blocks per side: 64 x 2^s (64, 128, 256, 512, 1024).
- Coverage: the centre is chunk aligned; the map covers from centre - 32 x 2^s to centre + 32 x 2^s - 1 on x and on z. The map is always 64 x 64 pixels, whatever the scale.
- Scale up: only an empty map (the resize recipe, up to 4). A height map keeps its scale; a resized empty map becomes a new height map (a new id) when upgraded.

## Map data: how it is read, stored and sent

### The builder (`MapDataBuilder`)
- Created per map id. `loadMap` reads the record (resume). `resetMap(world, x, z)` (start): the centre is `x >> 4 << 4`, `z >> 4 << 4`; `dimension` = the world's dimension id; `layers` becomes 2 if it is not 2 (new arrays where missing); terrain alpha -1; liquid alpha -128; the record is marked dirty. Old colour and height bytes are kept (they are overwritten chunk by chunk).
- `size()` = 4 x 2^s chunks per side (4, 8, 16, 32, 64). `neededBits()` = size squared. `resizeIfNeeded` resizes the progress bit set when it is too small; `resize` always resizes it to the needed bits.
- `createJobs(bits)`: the chunks of the map in order (chunk x outer, chunk z inner), bit number i = chunk index. Every chunk whose bit is not set becomes a job, with its pixel corner (mapMinX, mapMinY).
- Job choice (`doNextChunk`): all jobs are sorted by squared distance to the cartographer's (x, z); the first job whose chunk exists in the world (`chunk exists`) is mapped (the chunk is then loaded with `provideChunk`). When no chunk exists, nothing happens. The distance is measured in blocks, from the middle of the chunk (`getCenterXPos`, `getCenterZPosition`): the nearest chunk is drawn first.
- Mapping one chunk (`ChunkJob.mapChunk`): for each pixel of the chunk (pixelsPerChunk squared), the `BlockCount.average` of the blocks under the pixel (2^s by 2^s columns, from the chunk's block corner), then `colorMap` and `heightMap` are written for the terrain layer (ground) and the liquid layer, and the record is marked dirty.
- Column scan (`BlockCount.average`), for each column of the pixel, from the world's top (the Java: y 255) down to its bottom (a height below 0 is kept as 0):
  - A block is valid when it is not air, its material's MapColor id is not 0, and it is not in the map blacklist (`Config.mapBlacklist`, default `Natura:Cloud`; entries `mod:block`, read on first use; a bad entry logs a warning, a missing block is a warning, reconfig clears the cache).
  - Ground: the first valid non-liquid block from the top. Its y is the height, its colour is its MapColor (from the block's metadata at that y).
  - Liquid: the first valid liquid block from the top, recorded only when it is above the ground (the scan stops at the ground). With no ground the scan runs to y 0.
  - Ground colour: the most common colour among the pixel's columns (ties go to the lower colour id). Ground height: the sum of the ground heights divided by the column count (2^s squared, integer division); columns with no ground add 0 but count.
  - Liquid colour: only when more than half of the columns (count > 2^s squared / 2) have liquid: the most common liquid colour; liquid height: the sum of the liquid heights over those columns divided by their count. Otherwise the liquid colour and height stay 0.
- Heights: 16 bits in the port, below 0 as 0 (the Java casts to a byte).
- Speed: one chunk per cartographer job (see the cartographer). Cost per chunk is not measured.

### The manager (`MapDataManager`, server and client)
- `getMapData(world, id)`: a negative id gives INVALID; no record gives EMPTY; else the record.
- `createNewMap(world, scale)`: a new id, a new record with that scale, marked dirty and saved.
- `markDataUpdated(world, id)`: marks the record dirty and adds the id to `mapsToUpdate` (a set, server only). Called for every chunk mapped, every reset, and the projector's marker.
- `requestMapData` (client only): sends `MapDataRequestEvent` with the id, then stores a STUB record for the id in the client's world (so the request is not repeated).
- Packets:
  - `MapDataRequestEvent` (client to server): VLI count, then VLI ids.
  - `MapDataResponseEvent` (server to the requester only, compressed): VLI count of VALID maps, then per map VLI id and the map stream. Invalid maps are skipped.
  - `MapUpdatesEvent` (server to all players): VLI count, then VLI ids.
- The send loop (`ServerTickHandler`): on each server tick start, the counter goes up; when it is above 10 (every 11th tick) and the server is running, it resets and calls `sendUpdates`: when `mapsToUpdate` is not empty, one `MapUpdatesEvent` with all its ids goes to every player, and the set is cleared. So at most one update per 11 ticks.
- The client reacts to `MapUpdatesEvent` (`onMapUpdates`): for each id it asks the server for the map (a `MapDataRequestEvent` of all those ids). The check that the map is not null never fails, so every named id is requested.
- The server answers a request (`onMapDataRequest`): every id with a record that is not EMPTY is sent; the rest are missing. Missing ids are logged (`Player %s asked for non-existent maps`) unless `alwaysReportInvalidMapRequests` is off, every missing id is below 16 and NotEnoughItems is loaded.
- The client stores each response record in its world (`onMapDataResponse`); the new object changes the renderer's identity check, so the hologram rebuilds.
- Other requests: the projector's `onSync` (the id is set and the client's record is EMPTY), and the height map tooltip (EMPTY only).
- The response is `compressed` (the compression is the engine's; ratio not checked).

## The cartographer (item and flying entity)

### cartographer (item)
- Class `ItemCartographer`. Max stack 1 (`setMaxStackSize(1)`), no durability (max damage 0), subtypes on, tab `tabOpenBlocks`. The meta is the assistant type's ordinal; the only type is `CARTOGRAPHER` (0). Creative list: one stack.
- Icon: `openblocks:assistant_cartographer` (the type's icon, base's texture).
- Use (`onItemRightClick`): in creative the stack is kept, else one is taken. On the server only, a new `EntityCartographer(world, player, stack)` is spawned in the world. Its NBT is read from the stack's tag.
- Recipe: see Recipes.

### cartographer (entity): `EntityCartographer` (extends `EntityAssistant`, which extends `EntitySmoothMove` extends `Entity`)
- Registered as entity id 705, name `Cartographer`, tracking range 64 blocks, update frequency 8, velocity updates on (`OpenBlocks.java:347`). Renderer: `EntityCartographerRenderer`; selection overlay: `EntityCartographerRenderer.Selection` (the "look at" outline, client only).
- Size: 0.2 x 0.2 blocks (`setSize`). Collidable (`canBeCollidedWith` true). No rendering on fire (client flag, name not checked).
- Spawn position (`setSpawnPosition`): the player's x + 1.0, y + the player's eye height, z.
- Owner: the player's name (`Owner` in NBT, sent in the spawn data). Found each tick by name in the world (`player_by_name`), cached weakly. No owner found: the owner is absent (see Lost).
- Damage (`attacked`, any source, server only, not already dead): drops `toItemStack()` at 0.5 blocks up (the item with the whole state: the map and progress), then dies. A second hit does nothing (dead already). Health: none (any hit kills it).
- Interact (`interact`, server only): the player must be sneaking and within 3.0 blocks. Empty hand and a map in the cartographer: the map is given to the player's hand (slot 0), the map is cleared, mapping stops (`stopMapping`). Held empty map or height map and no map in the cartographer: one is taken from the stack (count 1; the hand is cleared when empty), `mappingDimension` = the entity's dimension, `isMapping` is turned on, an empty map is upgraded to a height map (a new id), and `startMapping` runs at the chunk corner of the cartographer's position (x and z with the low 4 bits cleared). Any other case is not handled (returns false). Map records are never cleared by a pick up.

### Following and flying (`EntityAssistant` and `EntitySmoothMove`)
- Each server tick the target is set when the owner is found: x = owner x + offsetX, y = owner y + owner eye height + offsetY (0), z = owner z + offsetZ. The offsets are `(sin(-yaw), 0, cos(-yaw))` with yaw in radians from the owner's yaw, so it hovers 1 block from the owner at eye height, on the side the owner looks to (in front of them). While mapping, the yaw is a random angle (2 pi x random) that is picked every 36 ticks (`MOVE_DELAY` 35, counted down past 0), so it moves around the owner. With no owner the yaw is 0 (offset x 0, z 1), and the target is not changed.
- Smoothing (`MoveSmoother`), server values: damp 0.5, cutoff 5.0 blocks, panic 128 blocks, minimal 0.01 block. Each tick: when the distance to the target is over 128 blocks or under 0.01 block, the entity is teleported to the target and its velocity is zeroed. Otherwise the step is the target difference, capped to 5 blocks in length, times 0.5, moved with collision (so it stops at walls). Maximum speed 2.5 blocks per tick; it closes half the distance per tick when near.
- Client values (the position the client shows): damp 0.25, cutoff 1.0, panic 8.0, minimal 0.01.
- Lost (no owner in the world: logged out, another dimension, or no name match): the target is not updated, so it keeps hovering where it was last. It keeps mapping in place if it is in the mapping dimension. It is not removed.

### Mapping (`EntityCartographer.MapJobs`, `isMapping`)
- Each server tick: when the entity is in the mapping dimension, mapping is on, and the countdown (starts at 5, `MAP_JOB_DELAY`) reaches 0, `runJob(world, floor x, floor z)` maps one chunk (the job nearest to the entity) and the countdown is set to 5. The countdown only goes down in the mapping dimension.
- Progress: `bits` (one per chunk, set when mapped), `size` (chunks per side, 4 x 2^s). Synced to clients with the entity's sync map (changed fields; the sync rule is not checked).
- Time to map a map (all chunks loaded): one chunk every 6th tick (`countdownToAction-- <= 0`, then 5 again): scale 0 is 16 chunks (96 ticks), scale 1 is 64 (384 ticks), scale 2 is 256 (1,536 ticks), scale 3 is 1,024 (6,144 ticks), scale 4 is 4,096 (24,576 ticks).
- `startMapping`: a new builder reset at the centre, bits resized to the needed count, jobs for every chunk (none set), size set. `resumeMapping` (from NBT or the spawn): loads the record, resizes if needed, jobs for the chunks not set. `stopMapping`: jobs cleared, bits resized to 0, size 0: the progress is lost; the map record stays (a later start maps it again).
- `scale`: a synced int, 2 by default. It is never read or changed in the Java (not used).
- Client render (`EntityCartographerRenderer`): the body is `ModelCartographer` (texture `openblocks:textures/models/cartographer.png`, 32 x 32): the body is a cube 5 x 2 x 5 px at (-2.5,-1.5,-2.5); the base is 3 x 1 x 3 px at (-1.5, 0.5, -1.5) and two arms 1 x 4 x 1 px at (-0.5, 0.5, -2.5) and (-0.5, 0.5, 1.5). The base turns by `eyeYaw`. The eye is the vanilla ender eye (sprite 13 x 13 px, uv from 2 to 15) drawn as a flat quad of 0.1875 x 0.1875 blocks, 0.0625 thick, turned by yaw and pitch.
- Eye motion: client only. Each frame the eye moves 1/50 of the difference (modulo pi) AWAY from a random target (`eyeYaw -= diffYaw / 50`, with the difference target minus eye) (yaw and pitch from a random pick when it arrives, within 1e-4).
- Selection overlay (when the player looks at it): drawn on 9 frames of 10 (one frame in ten is skipped at random: `RANDOM.nextFloat() < 0.1`). Parts: a 0.09 x 0.09 block square at z -0.15635; a translucent cyan cone (alpha 0.125) from (0,0,-0.075) to a 0.25 x 0.25 square at z -0.3. Rotated to the viewer's side.
- Mapping view: a 64 x 64 dynamic texture, one cell per chunk (row x size + column): green (ARGB 0xFF00FF19) when the chunk is mapped, dark green (0xFF00600B) when not, drawn as a 0.16 x 0.16 block quad.
- Not mapping: a 0.25 x 0.25 block quad (texture `cartographer.png`, u 0 to 0.5, v 0.5 to 1) and the centre text `x,z` (the chunk-aligned centre): scaled to fit 12 of 16 units wide, at most 0.5.

### Lost, saved and picked up again
- Save (`writeOwnDataToNBT`): the sync map (isMapping, bits, size, scale), and when there is a map: `MapItem` (the stack's NBT) and `Dimension`. The owner is saved by `EntityAssistant` (`Owner`).
- Load: `readOwnDataFromNBT` reads the sync map first, then when a `MapItem` tag is there it reads the stack and, when mapping, resumes the job set; `mappingDimension` comes from `Dimension`.
- Drop: `toItemStack()` writes the same NBT onto the cartographer item (`writeOwnDataToNBT`). Using the item again (`ItemCartographer.onItemRightClick`) builds a new entity from that tag, so mapping resumes with the same bits. (The original's use item also writes a new stack; the item's NBT carries the map.)

## Recipes

### projector (block, two shaped recipes, `Config.java:583-596`)
- Output 1 projector in both: `grl / iri / srs` and `lrg / iri / srs` (mirror order of g and l). s = stone slab (`Blocks.field_150333_U`, any slab metadata: a shaped block ingredient, any stone slab), r = `c:dusts/redstone`, g = `c:dusts/glowstone`, i = `c:ingots/iron`, l = `c:gems/lapis`.

### empty_map (shaped, `Config.java:772`)
- Pattern ` m ` / `mcm` / ` m `: m = `map_memory` (4 of them), c = `map_controller` (1). Output: `empty_map` with `Scale` 0, count 1.

### map_clone (`MapCloneRecipe`, two slots, shapeless, `Config.java:764-765`)
- Matches when the grid holds exactly two items: one empty map and one height map. The height map's record must be valid (not EMPTY, not a stub). Both scales must be equal (the empty map's `Scale` and the record's scale). Any other item makes it not match.
- Result: a copy of the height map (same id), count 2. The empty map and the height map are used up: one empty map and one height map give two height maps sharing one record. Recipe size 2. No remainder item.
- Registered in `RecipeSorter` as shapeless, after `minecraft:shapeless`. Only when the height map item exists (always, in this group).

### map_resize (`MapResizeRecipe`, shaped 3 x 3, `Config.java:768-769`)
- Shown pattern (the recipe's JSON): ` e ` / `eme` / ` e `, e = `map_memory`, m = an empty map with scale 0; output an empty map at scale 1.
- Matches (the code, `func_77569_a`): the four corners are empty; and the middle row has `map_memory` on the left, an empty map with `Scale` below 4 in the middle, and `map_memory` on the right (the Java's loop over the rows can only succeed in the middle one, since the corners are empty). Other cells are not checked (the original's loose match; see Hazards).
- Result: a copy of the middle empty map, count 1, `Scale` = min(scale + 1, 4). A scale-4 map does not resize.
- Registered in `RecipeSorter` as shaped, after `minecraft:shaped`.

### cartographer (shapeless, `Config.java:775-777`)
- `assistant_base` (meta 0 only: `MetasGeneric.assistantBase`) + `minecraft:ender_eye` (`field_151061_bv`) -> cartographer, count 1.

## Hazards and fixes

The port follows the original except where the policy says otherwise (crashes, corruption, desyncs, leaks and dupes are fixed).

1. Crash (fix): `MapJobs.stopMapping` calls `jobs.clear()`, and `jobs` is null after a load that did not resume (`runJob` logs "STOP ABUSING CARTOGRAPHER RIGHT NOW! YOU BROKE IT!" when it finds null). Fix: `jobs` is never null (empty on load); stop is safe on any state.
2. Crash (fix): a map record that is missing (the id has no saved record) resolves to the shared EMPTY, whose `layers` array is empty. `mapChunk` then reads `layers[0]` and fails with an index error during a resume. Fix: a missing record is recreated with its two layers before mapping, or its job is dropped with a log.
3. Corruption (fix): `resetMap` and `markDataUpdated` write into the shared `HeightMapData.EMPTY` (and INVALID) when the id has no record. Those constants then carry state and the data is lost on save. Fix: never write into the shared constants; create the record.
4. Leak (fix): `HeightMapRenderer` keeps one `MapRenderData` per map id it has ever drawn, and frees its GL display lists only in `finalize` of the singleton (never run). Fix: free the display list and the atlas when the record is replaced or unloaded (chunk or world unload), and bound the cache.
5. Logic slip (no crash): `TileEntityProjector.markMapDirty` tests `world != null || mapId < 0` (the intent is `&&`). With a negative id it marks id -1 for a send. Port: mark only with a world and an id of 0 or more.
6. Mapping order: answered, no hazard. An earlier reading took the chunk's middle in blocks for its index; the nearest chunk is drawn first, as in the Java.
7. Unused setting (open question): `Config.litWhenDisplayingMap` is never read. The original lights the projector by its active bit only. Port: decided below (conductor's answers): on, the default, is the original; off, the projector gives no light.
8. Rotation (open question): the projector's `rotation` is a synced field, and its own NBT writes the inventory only. If the sync fields are not saved, the turn is lost on reload. Check the save of `SyncedTileEntity` before writing the port's save.
9. Atlas capacity (not checked): one map can have up to 256 height planes, each one atlas cell. The atlas capacity is not in the Java; the port must not fail when a map needs many cells.
10. Map resize (original's loose match, not a fix): the resize recipe checks only the corners and one column; other cells are used up by the craft and not compared to the recipe. Not a dupe (no extra output). Port: as the original, unless the reviewer asks for the strict shape.
11. Item dupes: none found. The clone recipe makes two height maps from one empty map and one height map (the design); the cartographer hands back exactly what it took; a second hit on the cartographer drops nothing (already dead).
12. Map updates to all players every 11 ticks are not per dimension or per distance: every dirty map goes to every player (the original's behaviour; bandwidth not checked).
13. Dead overlay code: `EntityViewportController` is unreferenced (not ported).

## Hooks

Each feature checked with `make hook-find` (the first match is the one named):
- Light by block state: `block_state_light_emission` (0 to 15 from the state; the projector's state bit gives 10 or 0).
- Block state at a position (the chunk scan): `level_block_state`; the fluid at a position: `level_fluid_state`; a block's map colour (0 to 61): `map_color` (block part); the air flag: `block_state_is_air`; the chunk's surface heights are not needed (the scan reads every y).
- Map ids and storage: `level_new_map` (a new vanilla map id); the record's bytes as the map's custom data, `level_set_map_custom_data` and `level_map_custom_data` (server: memory or `data/minecraft/maps/<id>.dat`; client: the synced copy). The custom data size (about 16 KB per map) is not checked: if the engine caps it, file a follow-up `horizon: ...`.
- Entity: spawn `level_spawn_entity` (`EntitySpawn`, family); move with collision `entity_move_self` (the smoother's step); teleport `entity_teleport_to` (the panic snap); damage `entity_hurt` (the death); drop the item `entity_spawn_at_location`; discard `entity_discard` (not used: the death uses the drop); player by name `player_by_name`; the sync of changed fields is the engine's (not checked).
- Use the item in the air: `use_item` (the cartographer spawns when used). Use a block with an item: `use_item_on` (the projector's slot is a screen, so `use_without_item` opens the projector's menu; the menu is `player_open_mod_menu` with `player_back_mod_menu_slots`). The projector's one slot: `item_container` is not needed (the slot is a plain slot).
- Drawing: a block entity `block_entity_submit` with `BlockEntityDrawContext` (`block`, `model_part`, `keep`, quads) for the projector's model and the hologram planes; the cone (transparent quads in pass 1): `render_level_stage` (`WorldDrawContext`, `pipeline_quads`) or a block part quad set (choose at writing time; `light` for the cone's light).
- Tooltips: `tooltip` (item part) for the height map and the empty map lines.
- Server tick: `server_tick` (listen) for the 11-tick map update; `player_tick` is not needed here.
- Engine gaps: none found for this group. Three wordings were tried for each feature that the group needs and the first matches are named above.

## For base

What base's shared files must carry (read by `base-content` and `base-textures`):

- Display names (the original's lang file, `assets/openblocks/lang/en_US.lang` in the jar: keys not read here): `projector` "Projector", `empty_map` "Empty Map", `height_map` "Height Map", `cartographer` "Cartographer". The keys are copied by `base-content`; the port's english names are the lang file's.
- Creative tab `tabOpenBlocks`: `projector`, `empty_map` (scales 0 to 3 as four stacks, `Scale` tag), `cartographer` (one stack). `height_map` is not in the tab.
- Textures in `asset-map.json`: `stone_slab_side`, `stone_slab_top` (vanilla, for the projector's faces); `openblocks:projector_cone` and `openblocks:projector_cone_grid` (the cone sprites, from the jar's `textures/blocks/`); `openblocks:textures/models/projector.png` (32 x 32); `openblocks:textures/gui/projector.png` (the 176 x 234 screen); `empty_map` and `height_map` item sprites (the texture names are the registry names: `empty_map`, `height_map`, from `RegisterItem`); `openblocks:assistant_cartographer` (the cartographer item's icon); `openblocks:textures/models/cartographer.png` (32 x 32, the body and base). The ender eye is the vanilla `minecraft:ender_eye` sprite.
- Sounds: none in this group.
- Tags: none in this group.
- The map materials (used by this group's recipes, made by base): `map_memory` (the empty map recipe, the resize recipe), `map_controller` (the empty map recipe), `assistant_base` (the cartographer recipe).
- Config: the settings of this group are in base's table: `cartographer/blockBlacklist` (`mapBlacklist`, default `["Natura:Cloud"]`), `cartographer/reportInvalidRequest` (`alwaysReportInvalidMapRequests`, false), `projector/lightUpWhenWorking` (`litWhenDisplayingMap`, true: unused in the original), `projector/renderHolographicCone` (`renderHoloCone`, true), `projector/brightness` (`coneBrightness`, -1), `projector/lightLevel` (`projectorLightLevelValue`, 10), `projector/renderHolographicGrid` (`renderHoloGrid`, false).
- The map update tick (every 11 server ticks) is this group's; it is not in base.

## Conductor's answers (they win over the open questions above)

- Hoppers and pipes: `TileEntityProjector` show their inventory to other blocks (`@IncludeInterface` on the inventory field): the projector's one slot can be filled and emptied from every side, each slot by its own rule of what it takes.
- The library's `SyncedTileEntity` writes and reads every synced field in the save: the projector's turn, a grave's text and so on are kept.
- Order of the chunks (hazard 6): the original's comparison is kept, it decides the path the cartographer is seen to fly.
- `litWhenDisplayingMap` does nothing in the original; the port gives it the meaning of its comment: off, the projector gives no light.
- Heights: today's world goes from -64 to 319. A height is kept in 16 bits; below 0 counts as 0, above 255 is kept as it is (the hologram is up to 5 blocks high instead of 4).
- Atlas: the port draws a map's height planes as quads coloured by cell or from one texture per map; no fixed number of planes.
- A map's record is the mod's own saved data by map id (not a vanilla map), sent in pieces when it is larger than a payload may be.
- Dirty maps go to every player as in the original, but only the ids; the data goes to who asks.

### paint

# OpenBlocks: group `paint` (part paint)

Paint can, paint mixer, paint brush, squeegee, canvas, canvas glass, stencil and drawing table, with their block entities, screens and models. Source: OpenBlocks 1.7.10-1.6 (Agrarian Skies 2). Java paths are under `assets/decompiled/OpenBlocks-1.7.10-1.6/openblocks/`. The colour table is OpenModsLib's `openmods.utils.ColorUtils` (`assets/decompiled/OpenModsLib-1.7.10-0.10.1`). Vanilla field names are looked up in `planning/mods/openblocks.names.md`.

Registry (`OpenBlocks.java`, annotations, not calls): `paintmixer` 515, `canvas` 517, `paintcan` 519 (itemBlock `ItemPaintCan`, texture `paintcan_side`), `canvasglass` 521, `drawingtable` 525 (blocks); `paintBrush` 580 (texture `paintbrush`), `stencil` 582 (texture `stencilcover_full`), `squeegee` 584 (items). Client renderers are in `ClientProxy` 143 and 186-187.

No entities, no multiblocks in this group. Kinds of thing: 5 blocks, 3 items and 1 item-block (the paint can's item), 2 block entities that hold a canvas or a mixer (`TileEntityCanvas` for both canvases, `TileEntityPaintCan`, `TileEntityPaintMixer`, `TileEntityDrawingTable`: 4 block entities), 2 containers and 1 GUI each for the mixer and the table, and the `Stencil` enum with 15 patterns.

## Overview of what each part does

- **Paint can** holds up to 30 units of one colour. A paint brush dipped in it takes its colour; empty, it turns into a bucket.
- **Paint mixer** takes a paint can (or a milk bucket) and four dyes (cyan, magenta, yellow, black), and after 300 ticks makes a full can of the chosen colour.
- **Paint brush** paints the side of a block it is used on (all six sides when sneaking); a canvas takes the paint on its sides.
- **Squeegee** removes the paint from one side of a canvas (all sides when sneaking).
- **Canvas** is a block that imitates the block it was made from (`paintedBlock`) and stores paint and stencils per side. **Canvas glass** is the same over glass and is hidden from creative and NEI.
- **Stencil** is an item, one of 15 patterns, laid on a canvas side as a cover; a stencil on a side is removed with sneak-use, its rotation cycled with use.
- **Drawing table** turns an unprepared stencil (base's material, `openblocks:unprepared_stencil`) into a stencil of the pattern the player picks.

### paintcan

- Block `BlockPaintCan` (`OpenBlock`): material rock (`field_151576_e`), hardness 0.0 (`func_149711_c(0.0F)`), rotation FOUR_DIRECTIONS, placement ENTITY_ANGLE, bounds 0.25, 0.0, 0.25 to 0.7, 0.6875, 0.75. Not opaque (`func_149662_c` false), pick-block suppressed. Two render passes: pass 0 is the can body (white), pass 1 is the lid colour on the UP side only (`renderPass`, `func_149720_d`).
- Faces for a player looking north: east right, west left, north back, south front, up top, down bottom; they turn with the facing, the box does not (textures `paintcan_right/left/side/front/top/bottom`).
- Block entity `TileEntityPaintCan` (`DroppableTileEntity`): `color` and `amount` are `@StoreOnDrop` (names `color`, `amount`), so the item keeps them; `canUpdate` false.
- Right-click with a paint brush in the hand (server side, amount > 0): the brush takes the colour (`ItemPaintBrush.setColor`), its damage resets to 0, amount -1, sound `game.neutral.swim.splash` (0.1, 1.2). When amount reaches 0 the block drops a bucket (`field_151133_ar`, `bucket`) and is removed; the check runs on every right-click, so an empty can goes at the next click. Returns false (no GUI).
- Item `ItemPaintCan(Block)`: max stack 1, durability 30; damage shown = 30 - amount; tooltip `#RRGGBB`. Creative lists one stack per colour (16), each with amount 30. Its NBT: `color` (int), `amount` (int); `getColorFromStack` and `getAmountFromStack` read 0 if there is no tag.
- No crafting recipe in the Java (`Config.java`): made only by the mixer.

### paintmixer

- Block `BlockPaintMixer` (`OpenBlock`): material rock, FOUR_DIRECTIONS, bounds 0.125, 0.0, 0.125 to 0.875, 1.0, 0.875, not opaque, render mode `TESR_ONLY` (the block itself is drawn by the TE renderer).
- Block entity `TileEntityPaintMixer` (`DroppableTileEntity`, implements `IInventoryProvider`, `IHasGui`, `IInventoryCallback`, `IColorChanger`). Inventory of 6 slots (`TileEntityInventory`, name `paintmixer`, 6):
  - 0 `paint`: accepts any paint can, also a used one (`PAINT_CAN.func_77969_a` compares the raw damage, which is always 0: `ItemPaintCan` only overrides `getDamage`), or a milk bucket (`MILK_BUCKET` = `field_151117_aB`, `milk_bucket`).
  - 1 `reserved`: accepts nothing (no entry in `ALLOWED_COLORS`).
  - 2 `dyeCyan`, 3 `dyeMagenta`, 4 `dyeYellow`, 5 `dyeBlack`: accept an item in the ore dictionary `dyeCyan` / `dyeMagenta` / `dyeYellow` / `dyeBlack` (`c:dyes/cyan` and so on, see Colours).
- Sync fields: `color` (default 0xFF0000, `SyncableInt`), `canColor` (default 0xFFFFFF), `progress` (0 to 300), `flags` (`hasPaint`), `lvlCyan`, `lvlMagenta`, `lvlYellow`, `lvlBlack` (`SyncableFloat`, `@StoreOnDrop` on the four levels and on `color`).
- Ink levels: each dye is 1.0 of its level. `checkAutoConsumption` (every tick, server): a level <= 1.0 takes one dye from its slot and adds 1.0, one dye per tick per colour.
- Mixing (`updateEntity`, server): when `logic` (`WorkerLogic`, progress 300) is working: if the paint slot is not a can or milk bucket, or `hasSufficientInk()` is false, the logic resets (progress lost; `hasSufficientInk` has by then turned the dyes before the missing one into ink, which stays in the levels). Else `logic.update()` returns true at 300 ticks: `consumeInk()` takes the CYMK of `color` from the four levels, and the paint slot is overwritten with `ItemPaintCan.createStack(color, 30)`; `canColor` = `color`. The overwrite does not check the slot: see Hazards.
- `hasSufficientInk()`: for each of the four CYMK parts greater than its level, takes one dye (`tryUseInk`) and adds 1.0; false if any dye is missing (the dyes already taken stay in the levels).
- `changeColor(int)` (RPC `IColorChanger`, from the GUI's Mix button): if working and the colour is the same, nothing; if working and different, reset; set `color`, start the logic. Start does not check the input: the next tick's check does.
- `onInventoryChanged`: the colour picker follows the paint slot's can colour when the logic is idle (`getColor(can, false)`), `canColor` is the can's colour or white for milk, `hasPaint` flag set when a can or milk is present.
- Item of the mixer's inventory is saved with `writeToNBT` / `readFromNBT`.
- Pick block = its raw drop (`getRawDrop`).
- No crafting recipe besides the shaped one below.
- GUI `GuiPaintMixer` (176 x 200, title `openblocks.gui.paintmixer`), container `ContainerPaintMixer`:
  - Slots: paint (133, 22), cyan (123, 76), magenta (143, 76), yellow (123, 96), black (143, 96); player inventory at y offset 120 (the helper's argument; its meaning is not checked).
  - Four colour swatches (rects 20 x 20): (121, 74) cyan `-11821119`, (141, 74) magenta `-2393387`, (121, 94) yellow `-1579222`, (141, 94) black `-16777216`.
  - Four level gauges (`GuiComponentLevel`, 2 x 14, range 0.0 to 2.0, empty colour grey `-7829368`): cyan (118, 80), magenta (162, 80), yellow (118, 100), black (162, 100). Each shows its ink level (`getDyeSlot`); fill direction: not checked (OpenModsLib component).
  - Progress gauge `GuiComponentProgress` (125, 43), max 300, shows `progress`; direction: not checked (OpenModsLib component).
  - Mix button (`GuiComponentTextButton`, 125, 57, 30 x 13, text "Mix") calls `changeColor(selectedColor)`.
  - Hex text box (65, 90, 44 x 10), colour picker (10, 20), slider 0 to 255 (10, 75, 100 wide, the picker's tone), colour preview (10, 90, 45 x 10), palette picker (112, 25, 5-pixel cells, tooltips) with the 16 colours. Every control keeps the others in step. In the original the slider changes the shown colour but not the one Mix sends; the port mixes the shown colour (decided by the user, 2026-12-30).
  - The background texture is drawn by the base GUI class (`SyncedGuiContainer`): not checked.
- Model `ModelPaintMixer` (texture `textures/models/paintmixer.png`, 64 x 64): seven boxes (controls 10 x 4 x 1 tilted, right and left 1 x 16 x 12, back 10 x 16 x 1, top 10 x 1 x 10 tilted, bottom 10 x 1 x 12, bottom2 10 x 4 x 1).
- Renderer `TileEntityPaintMixerRenderer`: draws the model, then, when `hasPaint`, a paint can (sides in white, top in the colour): while mixing (`isEnabled`), the can jitters (`Math.random() * 0.2`) and its top colour fades from `canColor` to `color` by progress / 300 (`RGB.interpolate`).
- Crafting (`Config.java` 571-573, `ShapedOreRecipe`): `ooo` / `i i` / `iii`, `o` obsidian (`field_150343_Z`), `i` `c:ingots/iron` (`ingotIron`).

### paintbrush

- Item `ItemPaintBrush`: max stack 1, max damage 24 (`MAX_USES`), `setNoRepair`, creative tab `tabOpenBlocks`; has a second render pass: the item is drawn with its colour in pass 1 (`paintbrush_paint`).
- NBT: `color` (int). No tag = no colour (plain brush, uses do nothing but consume the click).
- Use on a block (server and client, stack damage <= 24, colour set):
  - If `PaintUtils.instance.isAllowedToReplace` (not checked: class outside this part), `BlockCanvas.replaceBlock` first (the block becomes a canvas over itself; glass becomes canvas glass).
  - Sneak: all six sides (`ForgeDirection.VALID_DIRECTIONS`), else the clicked side.
  - `tryRecolorBlock`: a block implementing `IPaintableBlock` (a canvas) is recoloured through `recolourBlockRGB` on each side; any other block gets the nearest of the 16 colours (`findNearestColor` with tolerance 16: squared distance under 3 * 16 * 16 = 768; none, nothing) and its vanilla colour id, through `Block.recolourBlock` (the vanilla colour id: `vanillaBlockId`).
  - On change: sound `mob.slime.small` (0.1, 0.8); damage +1 (Unbreaking respected, `func_96631_a`); when the stack breaks (returns true), the colour tag is removed and damage set to 0: the brush goes back to plain, it never disappears. Creative players are not charged.
  - Returns true in every case (the click is taken).
- Breaking a block with it is as bare-handed (`onBlockStartBreak` false lets the break go on).
- Creative: 1 plain brush plus one per colour (`createStackWithColor(rgb)`).
- Tooltip `#RRGGBB` when coloured.
- Crafting (`Config.java` 725-732): shaped `w  ` / ` s ` / `  s`, `w` wool (`field_150325_L`, any colour) and `s` `c:rods/wooden`; then 16 shapeless recipes: a brush of any damage (`template`, meta 32767) plus one dye (`dyeX` oredict, `c:dyes/x`) gives a brush of that colour.
- Settings: `paintBrushLoot` (default false, `Config.java` 323-324, 734-742): adds brushes of colour `0xFF0000`, `0x00FF00`, `0x0000FF` (weight 2, one) to `dungeonChest`, `villageBlacksmith`, `bonusChest`, `mineshaftCorridor`.

### squeegee

- Item `ItemSqueegee`: stack size 1 (`func_77625_d(1)`), no kinds. `func_77648_a` on a block that is a `TileEntityCanvas`: sneak removes the paint from all six sides, else from the clicked side (`removePaint`), sound `openblocks:squeegee.use` (1.0, 1.0), returns true. Otherwise returns false (default behaviour).
- Crafting (`Config.java` 754-760): shaped `sss` / ` w ` / ` w `, `s` sponge (`field_150360_v`), `w` `c:rods/wooden`; when the sponge is not registered, `slimeball` (`c:slime_balls`) instead.

### canvas

- Block `BlockCanvas` (`IPaintableBlock`): material sponge (`field_151583_m`), block entity `TileEntityCanvas` (the same for `canvasglass`). Hardness: not set in the constructor, so `OpenBlock`'s default 1.0 (names file, Facts).
- Render: `BlockCanvasRenderer` draws the canvas as a cube with each side as its own face. Per side `i` (ForgeDirection ordinals: 0 down, 1 up, 2 north, 3 south, 4 west, 5 east): the base face in the side's `baseColors[i]` multiplier and the painted block's texture on that side (`getBaseTexture`: `paintedBlock.func_149691_a(side, meta)`, or `baseIcon` `openblocks:canvas` when there is no painted block); then each layer on that side is drawn as the face again with its colour (`getColorForRender`: white for a cover layer, else its colour), its stencil texture (`stencil_<name>` for colour-less cover, `stencilcover_<name>`) and its rotation (0..3, with 2 and 3 swapped in the renderer). `layerId` -1 is the base, -2 draws nothing extra. Faces are drawn one side at a time through `setSideForRender` (only the face of that side is shown).
- Block entity `TileEntityCanvas` (`SyncedTileEntity`, `IActivateAwareTile`, `ICustomBreakDrops`, `ICustomHarvestDrops`, `canUpdate` false):
  - `paintedBlock` (`SyncableBlock`, the block copied at placement: `setPaintedBlockBlock`), `paintedBlockMeta` (`SyncableInt`, 0), `baseColors` (`SyncableIntArray` of 6, each 0xFFFFFF), and six `SyncableBlockLayers` (`stencilsDown`, `stencilsUp`, `stencilsNorth`, `stencilsSouth`, `stencilsWest`, `stencilsEast`, in that order as `allSides`).
  - Per side: an ordered list of layers (see paint layers). `getLayersForSide(side)`, `getLayerForSide(renderSide, layerId)`, `getColorForRender`, `getTextureForRender`, `getBaseTexture` are the render queries.
  - `applyPaint(color, sides...)`: a side whose top layer carries a stencil: that layer takes the colour and a new layer on top takes the stencil (`moveStencilToNextLayer`); otherwise the side's layers are cleared and its base colour set to `color`. Sends a sync on the server; returns whether anything changed.
  - `removePaint(sides...)`: for each side: if the top layer has a stencil, drops that stencil (`stencil` item with the pattern's ordinal as damage) on the side; clears the layers; base colour back to 0xFFFFFF. When every side is clean and `paintedBlock` is valid, the block is set back to the painted block with its meta. Sends a sync.
  - `useStencil(side, stencil)`: if the top layer has a stencil: the same stencil returns false; else the old stencil drops and the top layer takes the new one (`setLastLayerStencil`). Otherwise a new cover layer is pushed (`pushNewStencil`). Sync on the server; returns true.
  - `onBlockActivated` (the canvas's own click, not a tool): if the held item is a squeegee, brush or stencil, returns false (the item handles it). Else, if the side's top layer is a cover: sneak drops the stencil and removes the cover (`removeCover`), a plain click rotates the cover (`rotateCover`, 0 to 3 in steps). Returns true for a cover, false otherwise.
  - `addDrops` (used when the block breaks with a non-painted state): for each side whose top is a cover, one stencil item with the pattern as damage.
  - `suppressNormalHarvestDrops` true when `paintedBlock` is valid; `addHarvestDrops` then drops the painted block's items (`quantityDropped` with fortune, `func_149650_a`, meta damage `func_149692_a`).
- Block `BlockCanvas.replaceBlock(world, x, y, z)` (used by the brush and the stencil): sets the canvas (glass if the block's material is glass, else canvas), then `setPaintedBlockBlock(block, meta)`.
- `recolourBlockRGB` (`IPaintableBlock`): if the block entity is a canvas, `applyPaint(color, side)`; `recolourBlock` (vanilla colour id) converts the id to the 16-colour table first.
- Canvas item: a block item. The breaking drop of an unpainted canvas: the default block drop (not checked).

### canvasglass

- Block `BlockCanvasGlass extends BlockCanvas`: material glass (`field_151592_s`), sound glass (`field_149778_k`), not opaque (`func_149662_c` and `func_149686_d` false), its sides are not drawn against the same block or against vanilla glass (`func_149646_a`).
- Hidden from creative (`func_149666_a` adds nothing) and from NEI (`NEIOpenBlocksConfig` 15-16). It is only made by `replaceBlock` over a glass block, by the stencil or the brush.
- Same block entity as the canvas (`TileEntityCanvas`) and same rules; no crafting recipe.

### stencil

- Item `ItemStencil`: `hasSubtypes` (`func_77627_a(true)`), creative tab `tabOpenBlocks`, one entry per pattern (15, damage = ordinal). Icon = the pattern's cover icon (`stencilcover_<name>`), falling back to the default icon when none (`firstNonNull`). Sub-type 0 is `creeperface` like any other; `stencilcover_full` (the registry texture name) is only the default for a damage outside the 15.
- Use on a block: if `isAllowedToReplace`, `BlockCanvas.replaceBlock`; then on a canvas: the pattern from damage (`Stencil.VALUES[damage]`, out of range returns false), `useStencil(side, stencil)`; if that returns true, the stack's count -1. Returns true when the block is a canvas (even when nothing changed), false otherwise.
- Crafting: none. The drawing table makes it, the canvas drops it, the loot below gives it.
- Settings: `stencilLoot` (default false, `Config.java` 320-321, 746-752): each of the 15 patterns, weight 2, one, into `dungeonChest` and `mineshaftCorridor`.

### drawingtable

- Block `BlockDrawingTable` (`OpenBlock`): material wood (`field_151575_d`), FOUR_DIRECTIONS. Faces: up `drawingtable_top`, south (the front) `drawingtable_front`, the others the block's default icon (`field_149761_L`, not checked which texture).
- Block entity `TileEntityDrawingTable` (`OpenTileEntity`, `IHasGui`, `IInventoryProvider`, `IStencilCrafter`), `canUpdate` false. One slot (`drawingtable`, 1) that accepts an empty slot or an unprepared stencil (`MetasGeneric.unpreparedStencil`, base's material).
- RPC `craft(Stencil)` (from the GUI's Draw button): if slot 0 holds an unprepared stencil, the slot becomes `ItemStack(stencil, count of the unprepared stencil, pattern ordinal)`: the same count, the chosen pattern.
- Container `ContainerDrawingTable`: slot 0 `RestrictedSlot` at (80, 34); player inventory at y offset 90.
- GUI `GuiDrawingTable` (176 x 172, title `openblocks.gui.drawingtable`):
  - Left button (`GuiComponentIconButton`, 47, 32, 20 x 20 around a 16 x 16 icon, sheet icon 0, 82) and right button (108, 32, sheet icon 16, 82, mirrored): step the pattern index through the 15 patterns, wrapping at both ends.
  - Pattern preview `GuiComponentSprite` (80, 34), shows the chosen pattern's block icon, black overlay (`setColor` 0, 0, 0, overlay mode); enabled only while slot 0 holds an item the slot accepts (checked each tick).
  - Draw button (`GuiComponentTextButton`, 68, 57, 40 x 13, text "Draw") calls `craft(Stencil.VALUES[index])`.
- Crafting (`Config.java` 613-630, `ShapedOreRecipe`): `sks` / `pcp` / `ppp`, `p` `minecraft:planks` (`plankWood`), `c` `craftingTableWood` (the crafting table, tag not checked), `s` unprepared stencil (base), `k` sketching pencil (base, `MetasGeneric.sketchingPencil`).

## Colours (OpenModsLib `ColorUtils.ColorMeta`)

Sixteen colours in ordinal order, each with its `rgb`, `vanillaDyeId` (= ordinal), `vanillaBlockId` (= ~ordinal & 15), ore name `dye<Name>` (`dyeBlack` ... `dyeWhite`, `c:dyes/<name>`):

| ordinal | colour | rgb | vanilla block id |
|---|---|---|---|
| 0 | black | 1973019 | 15 |
| 1 | red | 11743532 | 14 |
| 2 | green | 3887386 | 13 |
| 3 | brown | 5320730 | 12 |
| 4 | blue | 2437522 | 11 |
| 5 | purple | 8073150 | 10 |
| 6 | cyan | 2651799 | 9 |
| 7 | light gray | 11250603 | 8 |
| 8 | gray | 4408131 | 7 |
| 9 | pink | 14188952 | 6 |
| 10 | lime | 4312372 | 5 |
| 11 | yellow | 14602026 | 4 |
| 12 | light blue | 6719955 | 3 |
| 13 | magenta | 12801229 | 2 |
| 14 | orange | 15435844 | 1 |
| 15 | white | 15790320 | 0 |

`findNearestColor` (tolerance 16) and `vanillaBlockToColor` use this table. The `rgb` column is the decimal `rgb` of each `ColorMeta` in OpenModsLib's `ColorUtils.java` (checked against the Java: all 16 match).

## Stencil patterns (`Stencil`, 15, ordinal = item damage)

creeperface, border, stripes, corner, corner2, corner3, hole, spiral, thickstripes, splat, storage, heart, heart2, music, balloon. Each has a block icon `openblocks:stencil_<name>` and a cover icon `openblocks:stencilcover_<name>` (the cover is what the player sees on the canvas; the block icon is the pattern itself, shown in the drawing table). `Stencil.VALUES` is `values()`.

## Paint layers (`SyncableBlockLayers`)

What one side of a canvas stores: an ordered list (bottom first) of `Layer`s, each with `color` (int), `rotation` (byte, 0 to 3, `rotate()` wraps at 4), `stencil` (`Stencil` or null) and `hasStencilCover` (bool). Only the top layer can carry a cover in normal play: a cover is a stencil on top of the colour below it.

- Writes: `writeToStream` (count byte, then per layer: colour int, rotation byte, stencil ordinal byte or -1, cover bool); `writeToNBT` (`size` and `layer_<i>` compounds with `rotation`, `stencil` name, `hasStencilCover`, `color`); reads: `readFromStream` (`Layer.createFromStream`, a bad stencil byte is caught and the layer kept without it), `readFromNBT` (`Layer.createFromNBT`, `Stencil.valueOf(name)`).
- Operations: `setLastLayerColor`, `setLastLayerStencil`, `moveStencilToNextLayer` (the cover moves to a new top layer, the old top keeps the colour, the new top keeps the rotation), `pushNewStencil`, `removeCover` (removes the top layer if it is a cover), `rotateCover`, `getTopStencil`, `clear`, `isEmpty`, `isLastLayerStencil`.
- Layer count: uncapped in the Java. Every paint onto a side that has a cover adds a layer (`moveStencilToNextLayer`), and the renderer loops over every layer of every side on each redraw. Decided: a side holds at most 127 layers (the original writes the count as a signed byte). A paint, stencil or brush use that would add a 128th layer changes nothing: the use returns false, takes no stencil and costs no brush damage.

## Settings (`Config.java`)

- `stencilLoot` (category `loot`, name `stencil`, default false): stencil loot, see stencil.
- `paintBrushLoot` (category `loot`, name `paintBrush`, default false): coloured brush loot, see paintbrush.
- No other setting for this group in `Config.java` (the recipes are not switched off per block, only by `!= null` registration guards).

## Recipes (all from `Config.java`, unless noted)

| Output | Shape | Ingredients |
|---|---|---|
| paintmixer | `ooo` / `i i` / `iii` | obsidian (`field_150343_Z`), `c:ingots/iron` |
| canvas (x9) | `ppp` / `pfp` / `ppp` | paper (`field_151121_aF`), oak fence (`field_150422_aJ`) |
| drawingtable | `sks` / `pcp` / `ppp` | `minecraft:planks`, crafting table (wood tag not checked), unprepared stencil (base), sketching pencil (base) |
| paintbrush | `w  ` / ` s ` / `  s` | wool (any colour, `minecraft:wool`), `c:rods/wooden` |
| paintbrush (16) | shapeless | any paintbrush (damage 32767), one `c:dyes/<colour>` |
| squeegee | `sss` / ` w ` / ` w ` | `openblocks:sponge` (the mod's own, Config.java 755), `c:rods/wooden`; `c:slime_balls` only when there is no sponge |
| paintcan | none | the mixer makes it |
| stencil | none | the drawing table makes it |
| canvasglass | none | made by replacing a glass block |

## Hazards (what the port must not keep, or must cap)

- **Layers uncapped (anti-freeze):** each paint on a covered side adds a layer and the renderer loops over them all. Cap: 127 layers per side (decided, see Paint layers).
- **Layer NBT load fails on a bad or missing name:** `Layer.createFromNBT` calls `Stencil.valueOf(name)`, which throws for an unknown or missing `stencil` tag, so a canvas with one bad layer does not load. Fix: on load, skip a layer whose stencil name is unknown or missing and keep the rest of the canvas (a crash fix; decided).
- **Layer NBT save fails on a null stencil:** `Layer.getNBT` calls `stencil.name()`; a layer read from a stream with stencil byte -1 has no stencil and would throw on the next save. Fix: write an empty name or skip the stencil.
- **Mixer overwrites its paint slot:** on finish, the output replaces the slot with a fresh can (`inventory.func_70299_a`) without looking at what is there. A partly used can (it matches `PAINT_CAN` by item and damage) is overwritten and its paint lost. Not a dupe, but an item wipe. Decided: the port keeps the original overwrite; the mixer refilling a used can in its slot is the original's behaviour and stays.
- **Stencil item icon out of range:** `ItemStencil.func_77617_a(damage)` indexes `Stencil.values()[dmg]` with no check; a bad damage value throws in the renderer. Fix: bounds check.
- **Stencil use index:** `ItemStencil.func_77648_a` already catches the out-of-range index (returns false). Keep that behaviour.
- **Layers lost silently:** `removePaint` and `addDrops` keep only the top stencil of a side; lower stencils and colour-only layers vanish. Not a dupe, but the stencils under the top one are lost on squeegee use. Spec decision.
- **Mixer slot check off by one:** `slotId <= values.length` (`TileEntityPaintMixer` inventory) should be `<`; unreachable with 6 slots but wrong.
- **Static item stack at class load:** `PAINT_CAN = new ItemStack(OpenBlocks.Blocks.paintCan)` and `MILK_BUCKET` are built when the class loads; a null block gives a null-item crash if the class loads before registration. Port: build them lazily.
- **Brush never breaks:** the 25th change resets a brush to plain (vanilla's damage must exceed the maximum of 24) (colour removed, damage 0). Classic behaviour; keep (no crash, no dupe).
- **Mixer progress resets on a missing input:** progress is lost (not an item loss); keep.
- **Random jitter in the mixer render:** `Math.random()` each frame; visual, keep.
- **Shared block state:** `BlockCanvas.layer` and `renderSide` are set on the shared block object while rendering (client). Port per call, not on the block.
- **Dupe check:** `useStencil` drops the old stencil and replaces it in the same tick (no dupe); the brush takes one dye per dip (no dupe); the mixer takes dyes from the slot before it adds the level (no dupe). No dupe found.

## Hooks

- Canvas: a block's face takes the painted block's texture, per side. The engine's `register_face_sprite_pickers` (hook, client, listen: a mod picks a sprite per position) gives the base texture per face; the layer overlays are drawn with `BlockEntityDrawContext::quad` (host: draws a quad textured with a sprite in a model face's order), one quad per layer per side with the layer's rotation. Found by `make hook-find` ("block face texture").
- Mixer and table screens: a TE with an inventory and a GUI (`IHasGui`, `OpenMods`-style containers) are the base's screen pattern; each GUI is the group's own (decision 2).
- Mixer render: `BlockEntityDrawContext::model_part` (host) draws the mixer's seven boxes and the can. Found by `make hook-find` ("model part").
- Mixer tick: a block entity that ticks on the server (`updateEntity`); the `WorkerLogic` progress counter is a plain counter in the port.
- Brush and squeegee: right-click handlers on the item (`func_77648_a`), item damage with Unbreaking (`func_96631_a`), `recolourBlock` on other blocks (vanilla colour id).
- Canvas glass: not opaque, side culling against same block and glass (`func_149646_a`).
- No API level beyond the block entity, item use, GUI container and sync that base and the other groups use. No engine feature missing for this group: none filed.

## For base

- **Crafting materials used:** `openblocks:unprepared_stencil` (drawing table, decision 1), `openblocks:sketching_pencil` (drawing table). Vanilla: wool (`field_150325_L`), sponge (`field_150360_v`), paper (`field_151121_aF`), oak fence (`field_150422_aJ`), obsidian (`field_150343_Z`), iron ingot (`c:ingots/iron`), planks (`minecraft:planks`), milk bucket (`field_151117_aB`), bucket (`field_151133_ar`), slimeball (`c:slime_balls`), wood rods (`c:rods/wooden`), dyes (`c:dyes/<colour>`).
- **Creative tab `tabOpenBlocks`:** paintcan (16 colour stacks, amount 30), paintmixer, paintbrush (plain + 16 colours), squeegee, canvas, stencil (15 stacks). Not canvasglass (hidden).
- **Textures (jar paths `assets/openblocks/textures/...`):** `blocks/canvas`, `blocks/wallpaper` (registered, no paint code draws it), `blocks/stencil_<name>` and `blocks/stencilcover_<name>` for the 15 names above, `blocks/paintcan_side`, `paintcan_front`, `paintcan_left`, `paintcan_right`, `paintcan_top`, `paintcan_bottom`, `blocks/drawingtable_top`, `drawingtable_front`, `items/paintbrush`, `items/paintbrush_paint`, `items/stencilcover_full`, `models/paintmixer.png`. The squeegee's item texture: not checked (its class sets none).
- **Sounds (jar):** `openblocks:squeegee.use` (`sounds` entry, not checked whether the jar has the file). Vanilla: `mob.slime.small`, `game.neutral.swim.splash`.
- **Lang keys (`en_us.json`, base's file):** `openblocks.gui.paintmixer`, `openblocks.gui.drawingtable`, the 16 `openmodslib.color.<name>` names (`ColorMeta.unlocalizedName`), the item and block names (not checked: no lang file read in this part).
- **Tags:** `c:ingots/iron`, `c:rods/wooden`, `c:dyes/<colour>` (16), `c:slime_balls`, `minecraft:planks`, `minecraft:wool`. The crafting table's wood tag (`craftingTableWood`): not checked.
- **Settings:** `stencilLoot`, `paintBrushLoot` (both `loot`, default false) belong to the loot table of base's `Config` table: base owns the keys, this group reads them.

## Open questions

1. Decided: 127 layers per side (see Paint layers).
2. Decided: keep the original overwrite of a used can in the mixer's slot (see Hazards).
3. Settled: as in the original, only the top stencil drops.
4. Settled: `openmods.utils.render.PaintUtils` lists the 16 blocks (stone, cobblestones, sandstone, iron, gold, emerald, lapis and quartz blocks, stone bricks, glass, planks, dirt, logs, end stone); the lists for other mods are left out.
5. Settled: the recipe takes the crafting table; the faces were looked at in the game.
6. Settled: levels fill upward, progress to the right.

## Conductor's answers

- Hoppers and pipes: `TileEntityPaintMixer` and `TileEntityDrawingTable` show their inventory to other blocks (`@IncludeInterface` on the inventory field): the paint mixer's six slots and the drawing table's one can be filled and emptied from every side, each slot by its own rule of what it takes.

### redstone

# OpenBlocks, part redstone (group `redstone`)

Four blocks, each with one block entity (`TileEntity*`), no items and no entities. The big button has the only screen. Java read from OpenBlocks 1.7.10-1.6 (`assets/decompiled/OpenBlocks-1.7.10-1.6`). Vanilla fields (`Blocks.field_...`, `Material.field_...`) are the obfuscated ids as written in the Java; their 1.7.10 names come from `planning/mods/openblocks.names.md`.

Shared by the four: no block has an item of its own (the default block item), each is `TESR_ONLY` in the original (drawn by its block entity, the block model is empty), the block entity syncs to clients, and each sends neighbour updates when its redstone state changes. Sounds are `openblocks:*` names (`target.open`, `target.close`, `beartrap.open`, `beartrap.close`) or the vanilla `random.click`.

## Blocks

### bigbutton

Class `openblocks.common.block.BlockBigButton` (registered `bigbutton`, tile entity `TileEntityBigButton`). Material `circuits` (`Material.field_151594_q`).

- Placement: `SURFACE`, rotation `FOUR_DIRECTIONS`. It can go on a wall only where the neighbour on `blockDirection.north()` is solid (`isNeighborBlockSolid`). Not opaque, not a normal cube (`func_149662_c`, `func_149686_d` false).
- Shape: outline 1/16 in from each side in x and y (0.0625 to 0.9375). Depth from the wall: 0.125 when raised, 0.0625 when pressed. Item-render box 0.4 to 0.525 deep (`func_149683_g`). Rotated by the block's orientation.
- Sides: no energy, items or fluids in or out. Its one inventory slot holds the hold time: `getTickTime()` = the slot's stack count, or 1 when the slot is empty.
- Redstone out: weak power 15 on every side while pressed (`func_149709_b`); strong power 15 only on the side the button is attached to (`func_149748_c`, the side equal to `getOrientation().north()`). 0 when raised.
- Press: right-click (not sneaking) on the server sets `active`, sets `tickCounter = getTickTime()`, plays `random.click` at volume 0.3, pitch 0.6, syncs. Sneak + right-click opens the screen (`openGui`).
- Tick: while `tickCounter > 0` it counts down; at 0 it turns `active` off, plays `random.click` at 0.3 and pitch 0.5, and syncs. `canOpenGui` returns false, so the screen only opens through sneak.
- Input runs out: the slot empties, the hold falls back to 1 tick. Output full and store full: none (no store).
- Recipe (`Config.java` 469): `bb / bb`, b = `stone_button` (`Blocks.field_150430_aB`, shaped, so any variant of it). 4 of them, output 1 (the Java gives no count).
- Bug to fix (policy: never preserve): a slot whose count is 0 (non-null empty stack) gives a hold of 0 ticks, so the button stays pressed until the next press. The port holds at least 1 tick.

### bigbutton screen

`openblocks.client.gui.GuiBigButton` (size 176 by 142, title key `openblocks.gui.bigbutton`, the library's panel as background: see "Screens" in planning/mods/openblocks.groups.md) with `openblocks.common.container.ContainerBigButton`: one slot at (80, 23) (`addInventoryGrid(80, 23, 1)`), player inventory at y 60 (`addPlayerInventorySlots(60)`). The slot is the one inventory of `TileEntityInventory(this, "bigbutton", true, 1)`: `true` means the name `bigbutton` is a lang key (`isInvNameLocalized`), and the helper lets a player use it while within 8 blocks (squared distance 64) of the block entity. Breaking the block drops the slot's stack (OpenBlock). Its stack count, not its item, sets the hold time.

### target

Class `openblocks.common.block.BlockTarget` (registered `target`, tile entity `TileEntityTarget`). Material `rock` (`Material.field_151576_e`). Light 0.3 (`func_149715_a`).

- Placement: `canPlaceBlockOnSide` = on top of a solid block. Surface direction DOWN. Rotation `FOUR_DIRECTIONS`. Renders by its block entity (`TESR_ONLY`).
- Shape: enabled (powered): the board, a 1 by 1 by 0.1 plate on the `south()` side of its orientation, flush to the face (`func_149719_a`). Disabled (unpowered): a flat 1 by 0.1 by 1 plate on the floor (`func_149676_a(0,0,0, 1,0.1,1)`). The collision check (`func_149633_g`, `func_149668_a`) uses the same shape.
- Enable: follows redstone. `updateRedstone` on neighbour change and on add: when the block is powered (`isBlockIndirectlyGettingPowered`) and not enabled, enable and `dropArrowsAsItems`; the reverse when unpowered. Enabled = powered. Sound `openblocks:target.open` / `openblocks:target.close` at volume 0.5, pitch 1.0. The board's model rotates: upright (0 degrees) when enabled, -90 degrees when disabled (`getTargetRotation`).
- Arrow hit: an `EntityArrow` in the board's box (`func_149670_a`, server only) counts only on its second collision in a row (the first records the arrow's id in `lastEntityHit` and returns). Then `onTargetHit`: when enabled, the bullseye is the centre of the board (x + 0.5 + 0.5 times the south offset; y + 0.55 + 0.45 times the south offset in y; z likewise); strength = 15 - min(15, max(0, (int)(distance * 32))). Distance 0 gives 15; 0.47 blocks or more gives 0.
- Strength out: `func_149709_b` and `func_149748_c` both return the strength (weak and strong). The strength stays 10 ticks after a hit (`tickCounter = 10`, neighbours updated), then goes back to 0.
- Prediction: each server tick, for each target, all projectiles in a 20 by 20 by 20 box around it (`EXTRA_PROJECTILE_CLASSES`, filtered by `PROJECTILE_SELECTOR`) that the ray from their position hits the board are sent to `onTargetHit`. The Flans Mod bullet class is loaded with `SafeClassLoad` (`com.flansmod.common.guns.EntityBullet`); Flans is not ported, so the set stays empty.
- Arrows on a close (power drops or rises): `dropArrowsAsItems` runs a fake player over the arrows in a 1.1 box around the block: each arrow collides with it (so the player collects it), and all of the fake player's stacks drop at the block. An arrow whose collision throws drops as an arrow item (`Items.field_151032_g`, count = the failures). The collision is the fake player's pickup; the port uses the fake-player hook (`fake_player`).
- Input runs out (power drops): enabled goes false at once; strength is kept until its 10 ticks run out. Output full and store full: none.
- Recipe (`Config.java` 418): `www / www / s s`, w = wool of any colour (`Blocks.field_150325_L`, shaped: tag `minecraft:wool`), s = `c:rods/wooden`. 6 wool, 2 sticks.
- Bug to fix (policy: desync): `lastEntityHit` is one field of the one `BlockTarget` shared by every target in the world, so an arrow counted on one target counts on the next. The port keeps its last hit per block position, and keeps the two-collision rule.

### bear_trap

Class `openblocks.common.block.BlockBearTrap` (registered `bear_trap`, tile entity `TileEntityBearTrap`). Material `rock` (`Material.field_151576_e`). Not opaque, not a normal cube.

- Placement: `canPlaceBlockOnSide` = on top of a solid block; surface DOWN; rotation `TWO_DIRECTIONS`; `TESR_ONLY`. The block breaks and drops when the block under it is no longer solid (`OpenBlock.func_149695_a`, `breakBlockIfSideNotSolid`), as every `ISurfaceAttachment` does: bear trap, target, big button, cannon, sprinkler.
- Shape: outline 0.1 to 0.9 in x and z, 0 to 0.4 high (`func_149719_a`). Collision box (`func_149668_a`): the whole top, 1 by 0.1 by 1 (y 0 to 0.1), so a mob walks onto it.
- Closing: `onEntityCollidedWithBlock` (`func_149670_a`) calls `TileEntityBearTrap.onEntityCollided`: an `EntityCreature` (mobs only; players and other entities pass) closes the trap if it is not locked, not shut already, and `tickSinceOpened > 15` (OPENING_ANIMATION_TIME). Closing records the mob's UUID in `trappedEntity`, sets `isShut`, plays `openblocks:beartrap.close` (volume 0.5, pitch 1.0) and notifies neighbours.
- Holding: every server tick the trapped mob (found by UUID; the cache is kept until the UUID changes) is put at (x + 0.5, y, z + 0.5) with `entity_teleport_to` and its velocity zeroed with `entity_set_velocity` (`immobilizeEntity`; the walked distance, `field_82151_R` and `field_70140_Q`, is zeroed too, not the fall distance). If the mob is gone (dead, or not in the loaded entity list) the trap opens. The loaded-list scan runs only when the cache misses.
- Opening: right-click on the trap opens it (`open`: clears `trappedEntity`, sets not shut, plays `openblocks:beartrap.open` at 0.5, 1.0, notifies). Redstone power locks it open: `updateRedstone` on neighbour change and on add sets `isLocked` to the power state and opens the trap when powered. A locked trap does not close.
- Comparator out: `hasComparatorInputOverride` true; level = 1 + the trapped mob's `field_70168_am` ordinal (its creature attribute; the field's name is not checked), or 0 when empty. No redstone power out.
- Jaw animation (`ModelBearTrap.renderAll(shut, ticksSinceOpened)`): the jaws sit at 1.4 radians when shut; while open they go to `max(0, 1.4 - ticks / 15)`, so they open over 15 ticks. In the inventory they draw open (`renderAll(false, 15)`). `ticksSinceOpened` counts up every tick and resets when the flags change to open on the client (sync listener).
- Sync: the server syncs the block entity every tick (`sync()` in `func_145845_h`; whether it sends only changes is not checked).
- Input runs out: none (the trap is an event, not a store). Output full and store full: none.
- Recipe (`Config.java` 438): `fif / fif / fif`, f = `iron_bars` (`Blocks.field_150411_aY`), i = `c:ingots/iron`. 6 f, 3 iron ingots.

### village_highlighter

Class `openblocks.common.block.BlockVillageHighlighter` (registered `village_highlighter`, tile entity `TileEntityVillageHighlighter`, which extends `SyncedTileEntity` only and has no redstone input). Material `rock` (`Material.field_151576_e`).

- Placement: rotation `FOUR_DIRECTIONS`; default placement (not overridden); `TESR_ONLY`. Not opaque.
- Redstone out: 15 (weak and strong, `func_149709_b`, `func_149748_c`) while the block stands in a village (`level_is_village` at its own position), else 0. No input from redstone: the block only reads the world. When the in-village state changes, the block's neighbours update (`func_147459_d`), so comparators and wires next to it follow.
- Village marking (the port's one difference): the game no longer keeps a village's centre, radius, doors or villagers, so the port reads no village records. Every 10 server ticks (`getTicks % 10 == 0`) the block checks the chunk sections around it, at most 9 by 5 by 9 sections (4 sections each way in x and z, 2 each way in y, centred on the block's own section). A section is marked when `level_is_village` says it is in a village. The marked section positions sync to clients with each scan (`SyncableIntArray`, `sync()`).
- Render (client, `TileEntityVillageHighlighterRenderer`): only while the block is powered (`isPowered`). For each marked section, the outer edges of its box are drawn as thin boxes (the original's sphere and centre box are gone with the village records). One colour for every section: there is no village to colour by. The block itself draws `ModelVillage`: main 16 by 14 by 14 at y 2, step 4 by 1 by 2 at (0, 15, -8), roof 12 by 2 by 10 at y 0; texture `openblocks:textures/models/village.png`, 128 by 64.
- View distance 65536 (squared, so 256 blocks); the render box grows 200 blocks each way (`getRenderBoundingBox`).
- Input runs out and output full: none. Store full: none; the marked list holds at most 405 sections (9 x 5 x 9).
- Recipe (`Config.java` 496): `www / wew / ccc`, w = `minecraft:planks` (any planks), e = `minecraft:emerald` (`gemEmerald`, the emerald item `field_151166_bC`), c = `c:cobblestones`. 5 planks, 1 emerald, 3 cobblestone.
- Not ported: `AdapterVillageHighlighter` (ComputerCraft peripheral; left out with `integration`).
- The port's one difference: the highlighter marks chunk sections that `level_is_village` calls villages, and draws their outer edges, instead of one sphere and box per village; redstone 15 is still for standing in a village.

## Hooks needed (checked with `make hook-find`)

- Redstone out, strong and weak: `block_signal` (block part, server listen), `analog_output` and `has_analog_output` (comparators, block part, server collect). Redstone in: `level_direct_signal_to`, `level_signal` (host), `is_signal_source`.
- Neighbour update: `level_update_neighbors` (host). Tick for block entities: `block_entity_tick` (server listen), `block_entity_ticks`.
- Arrow and mob collision with a block: `entity_inside` (block part, both collect). Projectile positions: `level_entities_in`, `level_ray_trace_entities` (host).
- Pin a mob: `entity_teleport_to` (the block centre), `entity_set_velocity` (zero), `entity_position` (read).
- Fake player for arrow pickup: `fake_player` (host). Drop items: `level_item_entities` (read); spawn is the host's item drop.
- Use: `use_without_item` (block part, server replace); `use_item_on_block` (cancel). Sneak check: `Player` state is read by the host (not searched).
- Sounds: `level_play_sound` (host). Block-entity draw: `block_entity_submit` (client listen), `block_entity_render_bounding_box`, `block_entity_view_distance` (answers 256 blocks), `model_part` and `kept_model` (`BlockEntityDrawContext`) for the bear trap jaws and the target board.
- Screen: `menu_slot_changed` (menu part), `screen_slot`, `open_menu`, `player_open_mod_menu`, `block_entity_set_changed`, `contents_changed`.
- Village: `level_is_village` (host, boolean only).
- Sync to clients: `block_entity_sync` (host).

## Open questions

1. The comparator's `field_70168_am` (the mob's creature attribute, an entity field not in `openblocks.names.md`) is not checked; the port reads the mob's attribute by its ordinal.
2. The bear trap's block entity: whether `SyncedTileEntity` saves its synced fields (`trappedEntity`, `isShut`, `isLocked`) in the save. Not checked; the port saves them.
3. Test levels in `features.json` follow the scenario levels: L1 shape and placement, L3 behaviour, L4 redstone reaches a neighbour, L5 saves and syncs.

## For base

- Display names: "Big Button", "Target", "Bear Trap", "Village Highlighter". Their block ids are `bigbutton`, `target`, `bear_trap`, `village_highlighter`.
- Textures (jar, `assets/openblocks/textures/`): `models/bear_trap.png`, `models/target.png`, `models/village.png` (the ResourceLocations in the renderers); the big button's screen has no texture of its own (the library's panel).
- Sounds the blocks play: `openblocks:target.open`, `openblocks:target.close`, `openblocks:beartrap.open`, `openblocks:beartrap.close`; vanilla `random.click`. The sound files and their names in `sounds.json` are not checked.
- Creative tab place: base decides; the four blocks are OpenBlocks blocks (no tab placement is in the Java read here).
- Tool and level: none (no block here needs a harvest tool).
- Block defaults (OpenBlock): hardness 1.0, stone step sound, breaking drops the block entity's inventory (the big button's slot).

### simple

# OpenBlocks: group `simple` (part simple)

Six blocks and one item, no screen. Heal has a tile entity that ticks, nothing else. Source: OpenBlocks 1.7.10-1.6 (Agrarian Skies 2 pack). Java paths are under `assets/decompiled/OpenBlocks-1.7.10-1.6/openblocks/`. Registry in `OpenBlocks.java`: ladder 455-456, heal 465-466, sponge 485-486, path 497-498, ropeladder 511-512, scaffolding 539-540, spongeonastick 604-605. Vanilla names: `planning/mods/openblocks.names.md` (the table is the rule; `field_150480_ab` is fire).

### ladder
- Class `BlockLadder` (extends the vanilla trapdoor base `BlockTrapDoor`, field `field_150415_aT`). Registry name `ladder`, creative tab OpenBlocks.
- Material wood (`field_151575_d`). Hardness 3.0. Step sound wood (`field_149766_f`). Not opaque. Normal render (render id 0).
- Shape by metadata (`func_150117_b`, setBlockBoundsBasedOnState): bits 0-1 facing (0 = +z side, 1 = -z, 2 = +x, 3 = -x), bit 4 open, bit 8 on top. Open: a panel 1/8 thick on the facing side. Closed: a plate 1/8 thick at the top (bit 8) or at the bottom. Collision (`func_149668_a`) and selection (`func_149633_g`) both come from that state shape.
- Climbable only while open: `isLadder` is metadata bit 4.
- Right click toggles open and closed as a trapdoor (inherited from `BlockTrapDoor`; vanilla code).
- Static `disableValidation = false` is declared here and not read in this class.
- Recipe (Config.java 382-383): shapeless 1 ladder from `minecraft:ladder` and `minecraft:oak_trapdoor` (shapeless: metadata 0 only).
- Settings: none of its own.

### ropeladder
- Class `BlockRopeLadder` (extends `OpenBlock`). Registry name `ropeladder`, default item block.
- Material circuits (`field_151594_q`). Hardness 0.4. Step sound ladder (`field_149774_o`). Not opaque. Render id `OpenBlocks.renderIdFlat`, drawn by `BlockRopeLadderRenderer`: one double-sided flat quad on the facing side, thickness 1/64 (`RENDER_THICKNESS` 0.015625), texture = the block's side-0 icon. Not a cube.
- Rotation: four directions (`FOUR_DIRECTIONS`); placement on a surface (`SURFACE`); not rotatable with the tool.
- Collision (`func_149668_a`, `func_149743_a`): a slab 1/16 thick (`COLLISION_THICKNESS` 0.0625) on the facing plane. A living entity collides with it only when its horizontal facing (`BlockUtils.get2dOrientation`) equals the rope's facing north; otherwise it passes through. A non-living entity always collides.
- Selection box (`func_149633_g`): 1/64 thick.
- Climbable from every side: `isLadder` is always true.
- Drop (`func_149745_a`): 1 item, or 0 when `Config.infiniteLadder` is on.
- Placement (`afterBlockPlaced`): after the placed block, it places more ropeladders downward (y-1, y-2 ...) while the cell is air and the manipulator places it. Each one takes one item from the stack unless infinite mode is on. The loop ends at y <= 0 (world bottom 0 in the original), at a non-air cell, or when the stack would drop to 1 (non-infinite).
- Neighbour update (`func_149695_a`, `onNeighborBlockChange`): breaks itself when the cell in front (facing direction) is air and the block above is not this block.
- Break (`func_149749_a`, `breakBlock`): breaks the rope below (y-1) when it is also this block, dropping its item, then removes it: a chain break down the rope. Depth = rope length.
- Recipe (Config.java 555-559): shaped, 8 ropeladders from `sts / sts / sts`, `t` = `c:rods/wooden`, `s` = `minecraft:string`.
- Settings: `Config.infiniteLadder` (category `ladder`, key `infiniteMode`, default false, on-line modifiable). Off: a placed item is used per rope block. On: the placement chain costs nothing and breaking drops nothing.

### path
- Class `BlockPath` (extends `OpenBlock`). Registry name `path`, default item block.
- Material ground (`field_151578_c`). Hardness and sound: not set here (`OpenBlock` default: hardness 1.0, step sound stone). Not opaque.
- Collision (`func_149668_a`) returns null: no collision, entities walk through. Selection box: 0..0.1 tall (constructor `func_149676_a`).
- Placement (`func_149742_c` with `isValidLocation`): only where the block below is side-solid on the UP face.
- Neighbour update (`func_149695_a`): on the server, if the block below is no longer valid, drop the block as an item (`func_149697_b`) and remove it (`func_147468_f`).
- Drawing (`BlockPathRenderer`): for each block position it seeds a random generator from x, y, z (`(x ^ 31) * (y ^ 11) * z ^ i * 113`, i = 0..9) and draws up to 10 non-overlapping sub-boxes: width and length 0.1-0.4, a top at 0.02-0.07 above the floor, each with the block's texture; the inventory item is the same drawing, moved to the centre. The engine gives no per-position procedural model, so the port bakes it: see the plan below.
  - Plan: bake a small set of model variants (for example 16), each the 10-box pattern of one seed; a block's variant is picked by a hash of its x, y, z. Each variant is a model with its boxes as elements, and the inventory item uses variant 0. The contract checks that the variant is chosen from the position and that a variant with a plain cube or a single box fails.
- Recipe (Config.java 504-506): shapeless 2 paths from `c:stones` and `c:cobblestones` (ore keys `stone`, `cobblestone`).
- Settings: none.

### scaffolding
- Class `BlockScaffolding` (extends `OpenBlock`). Registry name `scaffolding`.
- Material cloth (`field_151580_n`). Hardness 0.1. Step sound: not set here (stone default). Not opaque. Random tick enabled (`func_149675_a(true)`).
- Tick (`func_149674_a`, updateTick: runs for random ticks and for scheduled ticks): if `Config.scaffoldingDespawnRate <= 0` or `random.nextInt(rate) == 0`, the block drops one item (`func_149697_b`, meta 0, fortune 0) and is removed (`func_147468_f`). Default rate 4: one random tick in four removes it. Rate 0: it breaks on the first tick.
- Sides: a face is not drawn against another scaffolding (`func_149646_a`, client only).
- Not climbable (no `isLadder`). The vanilla scaffolding climbs; this one does not.
- Fuel (Config.java 638-646): `GameRegistry.registerFuelHandler` gives the scaffolding item a burn time of 100 ticks. Port: the item's cooking-fuel burn time (engine `item_burn_time` host read).
- Recipe (Config.java 638-640): shaped, 8 scaffolding from `sss / s s / sss`, `s` = `c:rods/wooden`.
- Settings: `Config.scaffoldingDespawnRate` (category `scaffolding`, key `despawnRate`, default 4, on-line modifiable).

### sponge
- Class `BlockSponge` (extends `OpenBlock`). Registry name `sponge`.
- Material sponge (`field_151583_m`). Step sound cloth (`field_149775_l`). Full cube. Harvest: axe, level 1 (`setHarvestLevel`).
- Clearing (`clearupLiquid`, server only): every liquid block (material liquid, `func_76224_d`) in the cube of `Config.spongeRange` around the sponge (default 3: 7 x 7 x 7) is set to air. If lava was among them, it queues a block event (`func_147452_c`, id 0, param 0).
- Scheduling: placement (`afterBlockPlaced`) clears and schedules the next tick 100 + random(0..4) ticks later (`func_147464_a`). The scheduled tick (`func_149674_a`) clears and reschedules the same way. The block also ticks at random (`func_149675_a(true)`), and the random tick runs the same `func_149674_a`, so it clears and reschedules too.
- Neighbour update (`func_149695_a`): clears the liquid only. It schedules nothing.
- Block event (`func_149696_a`): client spawns 20 `largesmoke` particles at the sponge (`func_72869_a`); server sets the block to fire (`field_150480_ab`, `fire`) with flags 3 (`func_147465_d`). The sponge is replaced by fire, it does not dry.
- Recipe (Config.java 465-467): shapeless 1 sponge from `minecraft:white_wool` (shapeless: metadata 0 only, white) and `c:slime_balls`.
- Settings: `Config.spongeRange` (category `sponge`, key `spongeRange`, default 3, on-line modifiable).
- Anti-crash (classic-bug policy rule 2): the clearing is capped at the 7^3 cube per run; a neighbour update schedules nothing, so no chain of sponges can keep one another going. The port keeps that.

### spongeonastick
- Class `ItemSpongeOnAStick` (extends `Item`). Registry name `spongeonastick`, creative tab OpenBlocks, stack size 1 (`func_77625_d(1)`).
- Durability (constructor, `func_77656_e`): `Config.spongeMaxDamage` (default 256, key `spongeStickUseCount`).
- Use on a block (`func_77648_a`, onItemUse): soaks up the cube of radius `Config.spongeStickRange` (default 3) around the clicked block. Use in the air (`func_77659_a`, onItemRightClick): soaks up the same cube around the player's block position. Both return true and do nothing on the client.
- Soak (`soakUp`, server only): each liquid block in the cube is set to air (`func_147468_f`) and counts as one damage. When damage reaches the maximum (`func_77612_l`), the stack count is set to 0 (destroyed). Lava among the removed blocks destroys the stack and sets the player on fire for 6 seconds (`func_70015_d(6)`; that name is not in the names table, its meaning is "set on fire").
- Quirk kept (classic): the cap check `break` leaves only the innermost loop, so the scan goes on in the next cells and can take more than the maximum before the stack is destroyed. The scan is bounded (7^3 cells per use), so it cannot freeze the game.
- Recipe (Config.java 808-812): shaped, 1 spongeonastick from ` s / w / w`: `s` = `openblocks:sponge` (the block above, any metadata), `w` = `c:rods/wooden`.
- Settings: `Config.spongeMaxDamage` (key `spongeStickUseCount`), `Config.spongeStickRange` (own key `spongeStickRange`, decision 5 of the groups file; the original shares `spongeRange`).

### heal
- Class `BlockHeal` (extends `OpenBlock`), tile entity `TileEntityHealBlock` (extends `OpenTileEntity`). Registry name `heal`, default item block, creative only.
- Material rock (`field_151576_e`). Hardness and sound: not set (`OpenBlock` default). `canBeReplacedByLeaves` false, `isFlammable` false.
- No recipe in Config.java.
- Tile entity tick (`func_145845_h`, updateEntity, every tick, server only): the box is the block's own cell extended up one block: x to x+1, y to y+2, z to z+1 (a 1 x 2 x 1 column that starts at the block). Every player whose box overlaps it is checked. Every 20 world ticks (`getTicks % 20 == 0`), each such player who is not in creative (`field_71075_bZ.field_75098_d` false) gets potion `field_76428_l` (regeneration, id 10) for 1 tick at amplifier 10, and potion id 23 (saturation) for 1 tick at amplifier 0.
- Settings: none.

## Hooks and host calls (`make hook-find`)

| Need | Hook or host call | Blocks |
|---|---|---|
| Climbable | `is_ladder` (block part) | ladder (while open), ropeladder (always) |
| Neighbour update | `neighbor_changed` (block part, server) | path, ropeladder, sponge |
| Placement | `set_placed_by` (block part); `on_place` (block part, server) | ropeladder chain, sponge |
| Scheduled tick | `tick_block` (block part, server) | sponge, scaffolding |
| Random tick | `random_tick` (block part, server) | scaffolding, sponge |
| Block shape | `state_for_placement` (block part); shapes by state through the block | ladder, ropeladder, path |
| Collision for a living entity | `level_collision_boxes` (host, empty context) | ropeladder |
| Block event | `level_block_event` (host) | sponge |
| Block entity tick | `block_entity_tick` and `block_entity_ticks` (block_entity part, server) | heal |
| Use on a block | `use_on` (item part) | spongeonastick |
| Use in the air | `use_item` (item part) | spongeonastick |
| Fuel burn time | `item_burn_time` (host read) | scaffolding |
| Potion on a player | `living_potion_affected` (host read); adding it: the living host's `addEffect` (name not checked) | heal |

Path's drawing: no engine hook; the port bakes variants (see path).

## Recipes (port terms)

| Output | Config.java | Inputs |
|---|---|---|
| ladder x1 | 382-383 | shapeless: `minecraft:ladder`, `minecraft:oak_trapdoor` (metadata 0) |
| ropeladder x8 | 555-559 | shaped: `c:rods/wooden`, `minecraft:string` |
| path x2 | 504-506 | shapeless: `c:stones`, `c:cobblestones` |
| scaffolding x8 | 638-640 | shaped: `c:rods/wooden` |
| sponge x1 | 465-467 | shapeless: `minecraft:white_wool` (white only), `c:slime_balls` |
| spongeonastick x1 | 808-812 | shaped: `openblocks:sponge` (any metadata), `c:rods/wooden` |
| heal | none | creative only |

## Hazards

- Vanilla names: `ladder`, `scaffolding`, `sponge` are vanilla 26.4.1 ids for different blocks (`not_vanilla` in the features file).
- Ropeladder placement and break chains are unbounded in the original (only y). The port keeps that: both stop one cell above the world's lowest cell, with no other bound (decision 9).
- Sponge: clearing is capped at 7^3 per run; no neighbour-triggered chain (see sponge).
- The spongeonastick innermost-loop cap is a quirk kept.
- Infinite ladder mode: no item use; a classic feature, not a dupe.
- Scaffolding decay drops one item for one block: not a dupe.

## Settings (Config.java)

| Key (category, name) | Default | Live | Used by |
|---|---|---|---|
| sponge, spongeRange | 3 | yes | sponge |
| sponge, spongeStickRange (own key; the original shares `spongeRange`) | 3 | no | spongeonastick |
| sponge, spongeStickUseCount (`spongeMaxDamage`) | 256 | no | spongeonastick |
| scaffolding, despawnRate | 4 | yes | scaffolding |
| ladder, infiniteMode (`infiniteLadder`) | false | yes | ropeladder |

## For base

Shared files that base owns (the data tickets do not edit them):
- `en_us.json` display names: ladder "Jaded Ladder", ropeladder, path, scaffolding, sponge, heal, spongeonastick (display names of ropeladder and heal are not in the Java; base chooses them and records the choice).
- Creative tab OpenBlocks: all seven entries, except that heal is creative-only (it has no recipe).
- Tool tags under `data/minecraft/tags`: sponge breaks with an axe (harvest level 1); the other blocks have no harvest tool in the Java. Climbable: the port's climb is the `is_ladder` hook, so no climbable tag is needed for these.
- `mods/openblocks/asset-map.json`: the textures of the jar for each block (ladder, ropeladder, path, scaffolding, sponge, heal, spongeonastick item texture), the step sounds (wood, ladder, cloth; stone is the default), and the textures the path variants use.

## Open questions

1. Path variant count: 16 is a guess to be checked by the contract's look; the original has no fixed count.
2. Display names of ropeladder and heal: base chooses.

### sleep

# OpenBlocks: group `sleep` (part sleep)

One item, the sleeping bag (`sleepingBag`), and the asm patch that lets a player sleep in it. No block, no tile entity, no screen, no entity. Source: OpenBlocks 1.7.10-1.6 (Agrarian Skies 2 pack). Java paths under `assets/decompiled/OpenBlocks-1.7.10-1.6/openblocks/`. Registry: `OpenBlocks.java` 578-579 (`@RegisterItem(name = "sleepingBag", unlocalizedName = "sleepingbag", textureName = "sleepingbag")`). Id in the port: `sleeping_bag` (the merged outline's id; the registry name lowercased, with the underscore the outline uses). Display name: from the jar's lang file, copied by `base-content` (not checked here).

## Engine features already found

- Sleep in a bed: `living_start_sleeping`, `living_set_sleeping_pos`, `living_clear_sleeping_pos`, `living_stop_sleeping`, `living_is_sleeping`, `living_sleeping_pos`. Their docs take a bed (the bed whose head `pos` names; a bed without a sleep shape is refused). None sleeps a player at a bare position.
- Bed checks and events: `can_player_sleep` (problems `too_far_away`, `obstructed`, `not_possible_now`, `not_safe`, or none; a mod may set none or refuse), `player_bed_enter` (cancel), `player_bed_leave` (heard first, still asleep there).
- Night: `sleepers_needed`, `player_deep_sleep` (100 ticks), `player_counts_for_sleep`, `sleep_status_announce`, `sleep_finished_time`.
- Continue and wake: `can_continue_sleeping` (replaces the check that a sleeper may go on, run each tick).
- Pose: `entity_pose` (`sleeping`), `living_dimensions_for_pose` (the sleeping box 0.2).
- The worn bag's "in bed" answer: `can_continue_sleeping` (each tick, the sleeper may go on), set by the bag while it is worn. No class patch and no "is in bed" hook are needed (conductor's answers at the end).
- The sleep at a bare position: `living_set_sleeping_pos` (the feet cell, no bed, no move). The waking: `living_stop_sleeping`, `living_clear_sleeping_pos`.

## Items

### sleeping_bag (class `ItemSleepingBag`, extends `ItemArmor`)

- Constructor (51-54): `ArmorMaterial.IRON`, render index 2, armour type 1 (chest). Creative tab `OpenBlocks.tabOpenBlocks` (base's). Stack size 1 (an armour item). Durability: the iron chest value of the material, not checked here. Whether the bag takes damage while worn (vanilla armour damage): not checked.
- Only the chest slot: `isValidArmor` (86-88) is true for armour type 1 only.
- Constants: tags `Spawn`, `Position`, `Sleeping`, `Slot`. Texture `openblocks:textures/models/sleepingbag.png` (56-58, the same for every slot).
- Model (61-63): `ModelSleepingBag.instance` for the chest slot, null otherwise.

### Right click (`func_77659_a`, 65-84), server only

- Copies the bag and writes its `Slot` tag: the hotbar index the player holds (`inventory.currentItem`, 0-8).
- Puts the copy in the chest slot (`field_71071_by` armour slot 2, the chest).
- If the chest held a piece, the old piece comes back as the used stack, so it takes the bag's place in the hand.
- If the chest was empty, the hand's bag stack is set to size 0: one bag is used up.
- The client returns the stack unchanged (no change on the client side).
- Nothing is checked yet about whether the player may sleep: that happens on the next tick (below). So a bag right-clicked where sleep is refused is worn for one tick and then comes off.

### The tick after (`onArmorTick`, 90-117), server player only, every tick while worn

Branches, in order, only when the player is not asleep (`!isPlayerSleeping`):

1. `IsInBedHookSuccess` false (the asm patch did not apply): message `openblocks.misc.sleeping_bag_broken`, the bag comes off. The player never sleeps.
2. Tag `Sleeping` set (the player woke from the bag): restore spawn, restore position, remove the `Sleeping` tag, the bag comes off.
3. Otherwise try to sleep at the player's block (`floor` of x, y, z): if `canPlayerSleep` says yes, store the spawn, store the exact position, set `Sleeping` true, `sleepSafe`. If no, the bag comes off.

### Can the player sleep here (`canPlayerSleep`, 153-184)

- Refuses silently (false, no message) when the player is asleep or not alive.
- Ground: the block at the feet cell must have no collision box or be air (`isNotSuffocating`, 197-199), and the block under must have a box of at least 0.5 in x, y and z (`isSolidEnough`, 201-212). Failing either: message `openblocks.misc.oh_no_ground`, refused.
- `vanillaCanSleep` (134-151), in this order, first hit wins: Forge's `PlayerSleepInBedEvent` (a result set there is used); the dimension has no sky (`NOT_POSSIBLE_HERE`, no message); daytime (`NOT_POSSIBLE_NOW`); any `EntityMob` in the box x±8, y±5, z±8 (`NOT_SAFE`); else `OK`.
- The status goes to `SleepingBagUseEvent` (the API event, `openblocks.api`; not ported, see decision 2 in the groups file) with the chat from `findDefaultChatComponent` (186-195): `NOT_POSSIBLE_NOW` gives vanilla's `tile.bed.noSleep`, `NOT_SAFE` gives `tile.bed.notSafe`, every other status gives no message.
- The event result: ALLOW, sleep. DEFAULT: show the chat if any, sleep only if the status is `OK`. DENY, or anything else: show the chat if any, refuse.
- Port: the refusal reasons map to the engine's `can_player_sleep` problems: `not_possible_now` (daytime, the chat `tile.bed.noSleep`), `not_safe` (mobs, `tile.bed.notSafe`), `obstructed` and `too_far_away` have no Java counterpart here (the bag's own ground check is the `oh_no_ground` message). `NOT_POSSIBLE_HERE` (no sky) has no message in the Java and keeps none in the port.

### How the player sleeps (`sleepSafe`, 119-132)

- Dismounts if riding (`func_70115_ae`, then mount null).
- Sets the vanilla `sleeping` flag true and `sleepTimer` 0 (via `FieldAccess`, names in the code: `sleeping`, `sleepTimer`; not in `names.md`, not checked there).
- Sets `playerLocation` to the floor block x, y, z (the bed-like spot), zeroes the velocity.
- Updates the world's sleeping flags (`world.func_72854_c`), so the sleepers count for the night (the vanilla count runs off that flag).
- Sends `S0APacketUseBed` to the player and to the players tracking it.
- The player stays where they stand: there is no bed block and no move. The bag does not place a block.

### Waking, spawn and position

- The bag does not wake the player. The game wakes them (morning, or any vanilla rule, not checked here). The bag reacts on the next tick (branch 2 above).
- Spawn: `storeOriginalSpawn` (271-276) keeps the player's bed location (`getBedLocation` of the dimension) in the tag `Spawn` if there is one. `restoreOriginalSpawn` (278-284) sets it back (`setSpawnChunk`, not forced) and removes the tag. If there was no bed location, nothing is stored or restored. The bag never sets a spawn point of its own.
- Position: `storeOriginalPosition` (286-288) keeps the exact x, y, z in tag `Position`. `restoreOriginalPosition` (290-296) moves the player back there and removes the tag.
- The `Sleeping` tag is removed when the bag comes off.

### Getting out (`getOutOfSleepingBag`, 264-269, and `tryReturnToSlot`, 241-262)

- If the chest holds a bag: try to return it to the hotbar slot in its `Slot` tag (0-8). The tag is removed first.
  - No `Slot` tag: the chest is cleared and the bag goes to the inventory (`addItemStackToInventory`).
  - The hotbar slot holds a chestplate: the chestplate goes back to the chest, the bag takes the slot. Done.
  - The hotbar slot holds another item: the chest is cleared, the bag goes to the inventory. No swap.
  - The hotbar slot is empty: the bag goes there.
- If the inventory has no room, the bag is dropped at the player's feet (`dropItemStackInWorld`).
- The chestplate in the chest (`isChestplate`, 214-228): an `ItemArmor` of type 1 that is not a bag.

### The asm patch (`openblocks.asm`, `OpenBlocksCorePlugin`)

- `OpenBlocksCorePlugin` (10-16) returns `OpenBlocksClassTransformer` as the transformer. It throws if OpenModsLib is not loaded (needs at least 0.7.1).
- `OpenBlocksClassTransformer.transform` (10-21): for class `net.minecraft.entity.player.EntityPlayer` only, applies `EntityPlayerVisitor` through `VisitorHelper`.
- `EntityPlayerVisitor` (9-41): finds `isInBed` (`()Z`, names `isInBed` / `func_71065_l`) and puts at its start: if `openblocks/Hooks.isInBed(this)` return true. Sets `IsInBedHookSuccess` true when it applies.
- `Hooks.isInBed` (6-10): `ItemSleepingBag.isWearingSleepingBag(player)`, that is the chest slot holds a bag.
- Game effect: while the bag is worn, the vanilla `EntityPlayer.isInBed` answers true. What the vanilla game does with it is not checked in this Java. The bag needs the flag to sleep at all; if the patch did not apply, the bag says `sleeping_bag_broken` and comes off.
- Port: there are no class patches. Branch 1 (the flag check) has no port: the worn bag keeps the sleeper asleep through `can_continue_sleeping`, so the `sleeping_bag_broken` message is never shown. The port does not reproduce the vanilla `isInBed` read.

### Drawn on the sleeper

- `ModelSleepingBag` (12-38, a `ModelBiped`, texture 128x64): `main` a panel 18x26x7 at the origin (`func_78789_a`), `pillow` 8x18x1 at z 3, turned 90 degrees on z. Drawn with `func_78088_a` (the two boxes at the scale).
- It is the chest armour model: drawn on the player as worn armour, with the same texture for every colour.
- `SleepingBagRenderHandler` (client, 11-16): for other players (`EntityOtherPlayerMP`) that are asleep and wear a bag, the render sets the player's `yOffset` to 1.7. The local player is not changed.
- Registered on the client only (`ClientProxy` 214-216) when the item exists.

### Recipe (`Config.java` 719-723)

- Shaped, 1 sleeping bag. Rows `cc ` / `www` / `ccw`: `c` = carpet (every colour: a shaped recipe matches every metadata, `names.md` line 37), `w` = wool (every colour, tag `minecraft:wool`).
- Port: wool by its tag, carpet by the carpet tag (not checked in `names.md`). Added only when the item exists.

### Settings

- None of its own. The item's `isConfigurable` is the default of `@RegisterItem` (not checked).

## Gap

None. There is no engine gap and no block is placed (see Conductor's answers). The sleep at a bare position is `living_set_sleeping_pos`; the worn bag's "in bed" answer is `can_continue_sleeping`.

## Sleep hooks the port uses

- `can_player_sleep` (the checks, problems as above), `living_set_sleeping_pos` (the sleep at the feet cell, no bed block), `can_continue_sleeping` (while worn: `Some(true)`; `Some(false)` at day, when the bag is gone or the ground under the player is gone), `living_stop_sleeping` / `living_clear_sleeping_pos` (waking: the player goes back to the stored position, not to a bed), `player_bed_enter` (none needed by the Java; the port may leave it unused), `player_bed_leave` (the bag's `Sleeping` tag is removed on the next tick, so no hook is needed), `player_counts_for_sleep` and `sleepers_needed` (the bag's sleepers count for the night, as the Java's flag does), `player_deep_sleep` (vanilla).
- `extend_poi_types`: not used. The bag is not a bed block and the Java gives it no POI.

## Conductor's answers (they win over the gaps above; there is NO engine gap)

- Sleeping at a bare position: `living_set_sleeping_pos(player, feet cell)` needs no bed and does not move the player. Each tick the engine asks `can_continue_sleeping`; its `problem` is then `NotPossibleHere` (no bed at the place). While the bag is worn, the mod sets `may_continue = Some(true)`, and `Some(false)` once it is day (`level_is_dark_outside` or its like), the bag is gone or the ground under the player is gone. No block is ever placed.
- The worn bag as an "in bed" answer: the same hook. No vanilla `isInBed` is needed.
- The sleeper counts for the night: `player_counts_for_sleep`, `sleepers_needed`; waking: `living_stop_sleeping` or `living_clear_sleeping_pos` where standing up beside a bed would move the player; the bag puts them back at the stored position as in the original.
- No spawn point is ever set. The stored one is only a safeguard and stays as it was.
- The rules ticket tests first, in the game, that a player sleeps through the night this way alone and with a second player.

### transport

# OpenBlocks: group `transport` (part transport)

Three blocks (elevator, elevator_rotating, fan), their item (ItemElevator, shared by both elevators), the elevator's teleport and block rules, and the fan's push. No screen, no GUI. Source: OpenBlocks 1.7.10-1.6 (Agrarian Skies 2 pack). Java paths are under `assets/decompiled/OpenBlocks-1.7.10-1.6/openblocks/`; library classes under `assets/decompiled/OpenModsLib-1.7.10-0.10.1/openmods/`.

Registry (`OpenBlocks.java`): `elevator` 461 (item ItemElevator, no tile entity), `elevator_rotating` 463 (tile entity TileEntityElevatorRotating, item ItemElevator, texture name `elevator`), `fan` 491 (tile entity TileEntityFan, default item).

Vanilla names come from `planning/mods/openblocks.names.md` (`field_150325_L` wool, `field_151576_e` rock, `field_151594_q` circuits, `field_151079_bi` ender pearl, `field_150411_aY` iron bars, `field_150333_U` stone slab).

Test levels used below: L1 registered and placed as the original, L3 its own behaviour, L4 works with other blocks or the player, L5 survives save, reload and the network.

### elevator
- Class `BlockElevator` (extends `OpenBlock`, implements `IElevatorBlock`). Registry `elevator`, item `ItemElevator`. No tile entity. One id; the colour is the block state (decision 6), 16 values.
- Material `field_151576_e` = rock. Hardness, sound and opacity are not set in the constructor: `OpenBlock` defaults (hardness 1.0, step sound stone, per the names file's facts).
- Colour: metadata 0-15 = `ColorMeta.vanillaBlockId`; the colour of metadata m is `ColorUtils.vanillaBlockToColor(m)` = `COLORS[~m & 15]`. So metadata 0 is WHITE and metadata 15 is BLACK. Tint: `ColorUtils.vanillaBlockToColor(m).rgb`, both for the block (`func_149720_d`) and the item (`func_149741_i`).
- The 16 colours (`ColorUtils.ColorMeta`, OpenModsLib, in ordinal order; the ore names are `dye` + the capitalised name): BLACK 1973019, RED 11743532, GREEN 3887386, BROWN 5320730, BLUE 2437522, PURPLE 8073150, CYAN 2651799, LIGHT_GRAY 11250603 (texture name `silver`), GRAY 4408131, PINK 14188952, LIME 4312372, YELLOW 14602026, LIGHT_BLUE 6719955 (texture `light_blue`), MAGENTA 12801229, ORANGE 15435844, WHITE 15790320 (all RGB values as decimal ints, the `rgb` field).
- Right click (`func_149727_a`): the held stack goes through `ColorUtils.stackToColor` (every ore id of the stack that is a `dyeX` name); one colour is picked at random when several match; the metadata becomes that colour's `vanillaBlockId`; returns true. Else false.
- `recolourBlock(world, x, y, z, side, colour)`: sets the metadata to `colour` when it differs (returns true only then). Callers are outside this part (the paint and recolour tools of other groups).
- `getColor` returns the metadata (the colour the teleport matches on). `getRotation` is always `PlayerRotation.NONE`: a teleport never turns the player.
- `func_149692_a(meta)` returns the meta unchanged: the dropped item keeps its colour.
- Item `ItemElevator` (extends `ItemOpenBlock`): `func_77627_a(true)` (has subtypes), damage = colour metadata, `func_77647_b` returns damage. Creative list is 16 stacks (metadata 0-15). Tint pass 0 is `vanillaBlockToColor(damage).rgb`. Both elevators use this item.
- Recipe: see recipes.

### elevator_rotating
- Class `BlockElevatorRotating` (extends `OpenBlock`, implements `IElevatorBlock`). Registry `elevator_rotating`, item `ItemElevator`, tile entity `TileEntityElevatorRotating`. Texture: the top face is `openblocks:elevator_rot` (registered in `func_149651_a`), the other faces use the `elevator` texture.
- Rotation mode `FOUR_DIRECTIONS` (the block turns in 4 directions; metadata = orientation). `getRotation` is the direction of the block's north face (`getOrientation(meta).north()`), mapped to NORTH, SOUTH, EAST or WEST; anything else is NONE. A teleport turns the player to that direction.
- Colour lives in the tile entity, not the metadata: `TileEntityElevatorRotating.color` is a `SyncableEnum<ColorMeta>`, default BLACK (`createSyncedFields`). `getColor` and the tint read `getColorMeta` (WHITE when the tile entity is missing). The teleport matches on `ColorMeta.vanillaBlockId`.
- Placed (`onBlockPlacedBy`): the colour is `ColorUtils.vanillaBlockToColor(stack.metadata)`.
- Right click (tile entity `onBlockActivated`, the client does nothing): if the held stack gives colours (as the elevator), one is picked at random and set; sync; returns true. Else false.
- `recolourBlock`: on the server only, sets the colour from `vanillaBlockToColor(colour)` when it differs (returns true only then, and syncs).
- Harvest: suppresses normal drops and drops `createStack()`: the item with the tile entity's `vanillaBlockId` as damage. Pick block gives the same stack.
- The tile entity has `canUpdate()` false: it never ticks. It is only a colour holder and syncs on change.
- Recipes: see recipes.

### fan
- Class `BlockFan` (extends `OpenBlock`), tile entity `TileEntityFan` (extends `SyncedTileEntity`, implements `IPlacerAwareTile`, `INeighbourAwareTile`, `IAddAwareTile`). Registry `fan`, default item (no `itemBlock`).
- Material `field_151594_q` = circuits. Not opaque (`func_149662_c` false). Collision and selection box: x and z 0.2 to 0.8, y 0 to 1. Render mode `TESR_ONLY`: no block model; the block entity renderer draws it.
- Placement: only on top of a solid block (`canPlaceBlockOnSide` = `isOnTopOfSolidBlock` on the side).
- Angle: a float stored in `angle`, set on placement from the placer's head yaw (`placer.field_70759_as`; the head-yaw read is not checked by name) and synced. The renderer turns the whole model by `angle` (around y after a 180 degree turn about x).
- Power: `power` is a synced byte 0-15. `updateRedstone` (on add and on neighbour change, server only, then `sync()`): when `redstoneActivatedFan` is true, it is the power input at the block (`World.getBlockPowerInput`, `func_94572_D`; port: `level_best_neighbor_signal`); when false, 15.
- Each tick (`func_145845_h`, runs on both sides in the original): `redstonePower = power/15`; `bladeSpeed = redstonePower`; `bladeRotation += redstonePower`. `maxForce = fanForce * redstonePower`. When `maxForce > 0`, it looks for every `Entity` in the search box (`getEntitySearchBoundingBox`: the block column from y-2 to y+3 over the block's 1 x 1 footprint, grown by `fanRange` on every side).
- Cone: angle = `radians(angle - 90)`; apex = block centre (x + 0.5, y + 0.5, z + 0.5) minus `cos/sin(angle) * 1.1` horizontally; base centre = (x, y + 0.5, z), without the half block in x and z, plus `cos/sin(angle) * fanRange` (`getConeBaseCenter`); axis = base minus apex.
- For each entity that is not a creative-mode player: direction = entity position minus apex. If it lies in the cone (`isLyingInSphericalCone`: the cosine of the angle between direction and axis is above `cos(0.6)`, `CONE_HALF_APERTURE` = 0.6 radians), force = `(1 - dist/fanRange) * maxForce`; when force > 0 it adds force times the unit direction to the entity's x and z velocity (no y change).
- Who moves whom (port decision, the original moves each player on the side that runs the block entity): the server pushes every non-player entity in the cone (items, mobs, boats, minecarts) with `entity_push`, and skips players. The client copy of the fan pushes only its own local player, with the same cone and force, through `push_player` (a push added to the local velocity, as an explosion's knockback; the client's own movement is what the player feels, and other players see it through their own clients' movement). So a player feels exactly one push per tick and nothing is pushed twice. The client reads the synced angle and power.
- Creative-mode players are skipped on both sides (`player_game_mode`).
- Blade: `ModelFan` draws 8 `outline` parts, `stand`, `base` and `fan` (the blade). The blade rolls about z by `bladeRotation + bladeSpeed * partialTick`. Texture `openblocks:textures/models/fan.png`. Renderer `TileEntityFanRenderer` (bound in `ClientProxy` line 167). `render` (`ModelFan`) turns `fan` by `bladeRotation`.
- Settings: `fanForce` 0.05 (maximum push per tick, linear decay with distance; no further velocity cap: the push is at most 0.05 a tick, as in the original), `fanRange` 10.0 blocks, `isRedstoneActivated` true (category `fan`). Both are online-modifiable in the original (`@OnLineModifiable`).
- Recipe: see recipes.

### elevator teleport (ElevatorActionHandler)
- Key press (the client): `PlayerMovementManager.updateMovementState` (OpenModsLib, `openmods.movement`) runs once per client tick on the local player's movement input. A JUMP event fires when the jump flag is set and was not set the tick before; a SNEAK event the same for sneak. So the event is on the key-down edge, not while the key is held. The event is posted on the client's event bus; a cancelled event clears the key (the elevator does not cancel it: the jump or sneak still happens).
- Port: the client's edge is read from `movement_input` (hook client listen, the local player's input before it is applied). On a rising edge of jump or sneak, the client sends one payload with `send_payload_to_server` (host, `PayloadsClientHost`) declared with `add_payload` (registrar) with a server receiver: the payload carries only the type (JUMP goes UP, SNEAK goes DOWN). The server does not trust a position from the client: it takes the block under the player's feet (y = floor(feet y) - 1, the same cell the original sends) and handles the payload only when that block is an `IElevatorBlock` and the player is not riding (`entity_is_passenger`, host `EntitiesBackend`, `Entity.isPassenger`).
- Search (`findLevel`, from the elevator's y, one step per block, up to `elevatorTravelDistance` steps): step to y+delta (UP +1, DOWN -1). If the chunk is not loaded (`chunk_loaded` false), fail. Air: continue. Otherwise, if it is an `IElevatorBlock` with the same colour (`getColor`) and the player fits above it (`canTeleportPlayer` at y+1 upwards), return that level and its rotation.
- The search also stops at the world's height (decision 4: the elevator looks at most the world's height); the original's bound is `elevatorTravelDistance`.
- Non-elevator, non-air blocks: unless `elevatorIgnoreBlocks`, look up the block's action (`ElevatorBlockRules.getActionForBlock`): ABORT fails the search (null); IGNORE passes it without counting; INCREMENT (the default) counts it, and fails once the count exceeds `elevatorMaxBlockPassCount`.
- `canTeleportPlayer(world, x, y, z)`: the block is air or null: true. Else false unless `irregularBlocksArePassable` (default true), when the mean of the three edge lengths of the block's collision box is below 0.7 (`func_72320_b`: a carpet passes, a slab does not) or the box is null. The player's check covers `ceil(height)` blocks from y+1 upwards (height from the bounding box).
- XP cost (`checkXpCost`): when `elevatorXpDrainRatio` is non-zero and the player is not in creative: needed = `ceil(ratio * distance)` (distance = |feet y - target level|); if the player has less, no teleport; else take it. Default ratio is 0.0 (free).
- Teleport (`activate`): yaw set to the rotation's yaw when not NONE (EAST 90, NORTH 0, SOUTH 180, WEST -90); position: if `elevatorCenter` then (x + 0.5, level + 1.1, z + 0.5), else (current x, level + 1.1, current z).
- Sound: `openblocks:elevator.activate`, volume 1, pitch 1, at the player's position, heard by the players in range: `level_play_sound` (host, `LevelsBackendMut`, range 16 blocks as `ServerLevel.playSound(null, ...)`).
- The search and teleport are one pass: no recursion, no chained teleport, bounded by `elevatorTravelDistance`.

### elevator block rules (ElevatorBlockRules)
- Singleton `ElevatorBlockRules.instance`, registered on the event bus when either elevator is registered. Action enum: IGNORE, ABORT, INCREMENT (the config names are lowercase: `ignore`, `abort`, `increment`).
- Rules come from `dropblock.specialBlockRules` (`Config.elevatorRules`, empty by default): entries `modId:blockName:action`, while `id:<blockId>:action` has no handling in the Java and counts as an unknown block. A bad entry is logged and skipped; an unknown action is an error for that entry; a missing block is a warning (skipped). Rules rebuild when that config key changes (`onReconfig`).
- Default for a block with no rule: IGNORE when `elevatorIgnoreHalfBlocks` (default false) and the block is not a full cube; else INCREMENT.
- Port: the rules are read from the config at load; the lookup is cached per session. The `id:` form is a spec decision (the port's ids are namespaced).

### settings (Config, categories `dropblock` and `fan`)
- `searchDistance` (`elevatorTravelDistance`) 20: how far the elevator searches, in blocks.
- `ignoreAllBlocks` (`elevatorIgnoreBlocks`) false: no block limit between elevators.
- `ignoreHalfBlocks` (`elevatorIgnoreHalfBlocks`) false: half blocks do not count.
- `maxPassThrough` (`elevatorMaxBlockPassCount`) 4: solid blocks allowed in the way.
- `centerOnBlock` (`elevatorCenter`) false: move the player to the centre of the block.
- `specialBlockRules` (`elevatorRules`) empty: see the block rules.
- `elevatorXpDrainRatio` 0.0: XP per block of distance.
- `irregularBlocksArePassable` true: blocks whose box has a mean edge length below 0.7 are passable.
- Fan: `fanForce` 0.05, `fanRange` 10.0, `isRedstoneActivated` true (`redstoneActivatedFan`).

### recipes
Names: `field_150325_L` is wool, a block in a shaped recipe matches every colour (tag `minecraft:wool`); in a shapeless recipe only metadata 0 (white). `ingotIron` is `c:ingots/iron`. `field_151079_bi` is `minecraft:ender_pearl`. `field_150411_aY` is `minecraft:iron_bars`.
- `elevator`: shaped `www` / `wew` / `www`, w = wool (`minecraft:wool`, any colour), e = ender pearl (`minecraft:ender_pearl`). Output 1 elevator (metadata 0, WHITE).
- `elevator_rotating`: shaped `wiw` / `wew` / `wiw`, w = wool (any colour), i = iron ingot (`c:ingots/iron`), e = ender pearl. Output 1 (default colour: the tile entity's BLACK, but the output stack's metadata 0 gives WHITE when it is placed).
- `elevator_rotating`: shapeless `elevator` + `ingotIron` + `ingotIron`. The elevator matches metadata 0 only (WHITE). Output 1 with metadata 0 (WHITE): a white elevator in, a white rotating elevator out.
- `fan`: shaped `f` / `i` / `s` (one column, top to bottom), f = iron bars (`minecraft:iron_bars`, any metadata), i = iron ingot (`c:ingots/iron`), s = stone slab (`field_150333_U`, any stone slab: `minecraft:smooth_stone_slab` plus the other stone slabs the spec names). Output 1. (`Config.java` line 488.)
- Recipes are added only when the block exists (`!= null`). The port always has the blocks, so the recipes are added.

### hooks
- Key press (client): `movement_input` (hook client listen). The payload: `send_payload_to_server` (host) with a payload declared by `add_payload` (registrar, server receiver). The server side reads the payload in its receiver.
- Feet block (server): `entity_on_block` (host, `Entity.getOnPos`, the solid block under the entity).
- Teleport: `entity_teleport_to` (host, `Entity.teleportTo`, places the player and tells them) for the same level; `entity_set_rotation` (host) for the yaw.
- Sound: `level_play_sound` (host, `LevelsBackendMut`) at the player's position.
- Chunk-loaded check before the search reads a block: `chunk_loaded` (host, `LevelsBackend`).
- Elevator block rules: no hook; a plain config read.
- Fan push (server): `level_entities_in` (host, entities whose boxes meet the search box) for the search; `entity_push` (host, `Entity.push`, delta = (fx, 0, fz)) for every non-player entity.
- Fan push (client): `block_entity_client_tick` (hook client listen, the client's copy of the fan at `pos`); `push_player` (host, `PlayersClientHost`) for the local player.
- Creative-mode test on a player: `player_game_mode` (host, `PlayersBackend`).
- Fan redstone power input (0-15 from the neighbours): `level_best_neighbor_signal` (host, the strongest power reaching the block from its six neighbours). Whether it equals 1.7.10's `getBlockPowerInput` is not checked.
- Fan placement yaw: `set_placed_by` (hook server listen, block part) and `on_block_placed_by` (item part) carry the placer; the placer's yaw read is `entity_rotation` (host, `getYRot`).
- Fan server tick: `block_entity_tick` (hook server listen, block_entity part).
- Fan renderer: `block_entity_submit` (hook client listen), `block_entity_view_distance` (hook client collect, default 64), `block_entity_render_bounding_box` (hook client collect) for culling.
- Fan redstone update on a neighbour change: `neighbor_changed` (hook server listen, block part).
- Rotating elevator colour: `set_placed_by` (block part) for the placement colour; `canUpdate` is false, so no `block_entity_tick` is needed.

### gaps to file
- None found for this part: chunk-loaded, power input, game mode, the key press (`movement_input`), the payload path and the sound all have hooks.

## For base
What the base part supplies (none of these is in this part's `files`):
- Display names of `elevator`, `elevator_rotating` and `fan`: the original's lang keys are not in the decompile (not checked); base reads them from the jar's `en_US` lang.
- Creative tab OpenBlocks: the elevator's 16-colour item (`ItemElevator`), the rotating elevator (its item is the same 16 colours) and the fan's default item.
- Textures in `mods/openblocks/asset-map.json`: `openblocks:elevator` (the `elevator` texture), `openblocks:elevator_rot` (the rotating top face), `openblocks:textures/models/fan.png`.
- Sound event `openblocks:elevator.activate` in the sounds file.
- Harvest tool and level: none is set in the Java; base's rules for rock and circuits materials decide (not checked).
- Tag files: none new from this group's Java (the elevator and fan carry no harvest tool call in the constructors).

### world

# OpenBlocks: group `world` (part world)

Three machines that act on the block or item in front of them (block breaker, block placer, item dropper), the cannon that fires items, and the flying item it fires (`EntityItemProjectile`, the entity `entity_item_projectile`). Source: OpenBlocks 1.7.10-1.6 (Agrarian Skies 2 pack). Java paths below are under `assets/decompiled/OpenBlocks-1.7.10-1.6/openblocks/`. Registry: `OpenBlocks.java` lines 481-482 (cannon), 505-510 (blockbreaker, blockPlacer, itemDropper); entity 706 (`EntityRegistry.registerModEntity`, spec table). Recipes: `Config.java` lines 450-553 (`Config#register`). Settings: none in `Config.java` for these four beyond the `!= null` registration guard (`cannon`, `blockBreaker`, `blockPlacer`, `itemDropper` each have one; grep of `Config.java` found no other setting).

Vanilla names: `field_...` codes are looked up in `planning/mods/openblocks.names.md`. Names used here: iron_bars (`field_150411_aY`), diamond_pickaxe (`field_151046_w`), dispenser (`field_150367_z`), piston (`field_150331_J`), hopper (`field_150438_bZ`), bedrock (`field_150357_h`), rock material (`field_151576_e`).

Read from OpenModsLib (`assets/decompiled/OpenModsLib-1.7.10-0.10.1/`): `openmods.container.ContainerInventoryProvider` (constructor only), `openmods.container.ContainerBase` (the slot helpers), `openmods.fakeplayer.OpenModsFakePlayer` (`dropItemAt`, `tryPlaceItem`), `openmods.fakeplayer.BreakBlockAction` (`usePlayer`), `openmods.inventory.legacy.ItemDistribution` (`removeFromFirstNonEmptySlot`, `insertItemInto`), `openmods.utils.InventoryUtils#inventoryIsEmpty`. Still not in this decompile: `TileEntityInventory`, `GenericInventory`, `BaseGuiContainer`, `FakePlayerPool` beyond `executeOnPlayer`, `SyncedTileEntity` and its `Syncable*` fields, the `OpenBlock` class (its break drops: not found under OpenModsLib, not checked). Where a behaviour depends on them it is written as "not checked".

### blockbreaker
- Class `BlockBlockBreaker` (extends `OpenBlock`), tile entity `TileEntityBlockBreaker`. Registry `blockbreaker`, texture key `blockBreaker_side`.
- Textures (`BlockBlockBreaker#func_149651_a`): UP `openblocks:blockBreaker`; UP while activated `openblocks:blockBreaker_active` (`getUnrotatedTexture`, from `tile.isActivated()`); DOWN `blockBreaker_bottom`; EAST, WEST, NORTH, SOUTH `blockBreaker_side`. The faces are unrotated first, then turned by the block's facing (OpenBlock's rotation, not checked here).
- Target: the cell `getOrientation().up()` points to (`triggerBreakBlock`, `breakBlock`). Drops go to the inventory on the opposite side, `getTileInDirection(direction.getOpposite())`, by `ItemDistribution.insertItemInto(stack, target, dir, true)`; a drop whose stack is emptied is removed; the rest stays in the world.
- Redstone (`onNeighbourChanged` -> `setRedstoneSignal(level.hasNeighborSignal)`): on every neighbour update while there is a signal (no comparison with the last one, unlike the placer) it sets `activated` (`SyncableBoolean`), `redstoneAnimTimer = 5`, syncs, and calls `triggerBreakBlock`. That sends block event 3 with 0 (`func_145842_c`), which calls `breakBlock`. Each tick (`func_145845_h`, server side only) while activated: the timer counts down, and at 0 it clears `activated` and syncs. The piston sound `tile.piston.in` plays on every trigger (volume 0.5, pitch 0.6 + random * 0.15), even when nothing breaks.
- `breakBlock` (server only, `WorldServer`): when the target is loaded and `canBreakBlock`, `FakePlayerPool` runs `BreakBlockAction` as a player. `BreakBlockAction#usePlayer` (read): the fake player's slot 0 holds a `diamond_pickaxe` (`field_151046_w`), so the break is made with a diamond pickaxe; the `BreakEvent` is posted first (a cancelled event: nothing breaks, no drops); `canHarvest` comes from that pickaxe; the block's removal runs whether or not it can be harvested, and the block's drops are made only when it can (captured by `DropCapture`); the break sends the world event 2001 (particles, sound). The returned drops go to `tryInjectItems`. The decompile of `usePlayer` loses its return statement (the value comes out of a `finally`); the port takes the captured drops.
- `canBreakBlock(block, x, y, z)`: not air, not bedrock (`Blocks.field_150357_h`, bedrock), and hardness `> -1.0`. BUG in the original: the hardness call is `block.func_149712_f(world, z, y, z)`, passing `z` where `x` belongs. The port uses the target's x (the check must read the target cell). Policy: fix, the check reads the real cell.
- Inventory: 1 slot (`GenericInventory("blockbreaker", true, 1)`) that refuses every stack (`func_94041_b` returns false). Nothing can be put in. No stacks are stored.
- Input runs out: nothing to run out. Output full: drops that do not fit stay in the world as item entities (vanilla drop). Store: none; energy and fluids: none.
- Recipe (Config 528-535): shaped `"icc", "src", "icc"`, `i` ingot iron, `c` cobblestone, `r` dust redstone, `s` diamond pickaxe (`field_151046_w`).

### block_placer
- Class `BlockBlockPlacer` (extends `OpenBlock`), tile entity `TileEntityBlockPlacer` (`OpenTileEntity`, `INeighbourAwareTile`, `IHasGui`, `IInventoryProvider`). Registry `blockPlacer` (spec id `block_placer`).
- Textures (`func_149651_a`): UP `blockPlacer`; EAST, WEST, NORTH, SOUTH `blockPlacer_side`; DOWN `blockPlacer_bottom`.
- Inventory: 9 slots (`TileEntityInventory(this, "blockPlacer", false, 9)`); the `false` flag: not checked. GUI: `GuiBlockPlacer` 176 x 167, title `openblocks.gui.blockplacer`, container `ContainerBlockPlacer` (read: `addInventoryGrid(62, 18, 3)` then `addPlayerInventorySlots(85)`: the same slot layout as the dropper, see below).
- Redstone: `setRedstoneSignal` acts only when the level changes (`signal != _redstoneSignal`), and only on a rising edge with a non-empty inventory (`InventoryUtils.inventoryIsEmpty`, read: false as soon as one slot holds a stack). The edge calls `placeBlock()`, which finds the first slot whose stack is non-empty and sends block event 2 with that slot index (`func_145842_c` -> `placeBlock(slotId)`).
- `placeBlock(slotId)` (server only): target = `getOrientation().up()` cell. If the target cell is loaded and holds a block that is not air and not `isReplaceable`, it returns and the item stays. Otherwise a fake player stands 2 cells from the target in the same direction (`target + 2 * dir`) and uses the stack on the target (`UseItemAction` with the hit at the target's centre + 0.5 and the face `direction.getOpposite()`, which `OpenModsFakePlayer.tryPlaceItem` turns round once more: the item sees the direction the placer looks to). The returned stack replaces the slot (`inventory.setInventorySlotContents(slotId, result)`), so a block item shrinks, and it may be null. Only the item's use on a block is called (`OpenModsFakePlayer.java:61, 70`), never its use in the air, so a filled bucket stays full.
- `TileEntityBlockPlacer$1#usePlayer`: `fakePlayer.equipWithAndRightClick(stack, playerPos, hit, face, blockExists)` (Forge's `FakePlayer` method, inherited, not in OpenModsLib: its body is not checked) then stores the result in the slot. The OpenModsLib equivalent, `OpenModsFakePlayer#tryPlaceItem` (read), gives the order the port's use follows: the `PlayerInteractEvent` cancelled -> false; the item's `onItemUseFirst` true -> true; the event's `useItem` DENY -> false; otherwise the item's own use; an exception is logged and gives false. A refused use leaves the stack in its slot.
- Input runs out: no non-empty slot, so the edge does nothing. Output full: not a thing here (the placed item becomes a block, or the stack stays). Store: none; energy and fluids: none. No tick of its own (`OpenTileEntity`, no `canUpdate` override: not checked).
- Recipe (Config 537-544): shaped `"icc", "src", "icc"`, `i` ingot iron, `c` cobblestone, `r` dust redstone, `s` piston (`field_150331_J`).

### item_dropper
- Class `BlockItemDropper` (extends `OpenBlock`), tile entity `TileEntityItemDropper`. Registry `itemDropper` (spec id `item_dropper`).
- Textures: DOWN `openblocks:itemDropper_down`; the other faces: not checked (`OpenBlock` default).
- Inventory: 9 slots (`TileEntityInventory(this, "itemDropper", false, 9)`). GUI: `GuiItemDropper` 176 x 167, title `openblocks.gui.itemdropper`, container `ContainerItemDropper` (read: the same layout as the placer: 3 x 3 slots at (62, 18) with an 18-pixel step, the player's 3 rows at (8, 85) and the hotbar at (8, 143)).
- Redstone: as the placer, only on a rising edge with a non-empty inventory: `dropItem()`.
- `dropItem()` (server only): the first non-empty slot gives one item (`stack.splitStack(1)`; an emptied slot is set to null); `FakePlayerPool` runs `fakePlayer.dropItemAt(dropped, x, y, z, DOWN)`. `OpenModsFakePlayer#dropItemAt` (read): the fake player is moved to (x + 0.5, y - 1.5, z + 0.5) and turned to look down (pitch 90); `DOWN` is the only direction allowed (anything else is an error); the engine's player drop makes the item entity (the eye offset of that drop: not checked), and its motion is set to zero. A drop cancelled by an event is logged ("aborted by event") and nothing is dropped; the port has no such event, so the item is never lost to a cancel. Then it stops (one item per edge).
- `canUpdate()` returns false: the block entity never ticks. Edge detection comes from the block's `neighbor_changed` hook (see Hooks).
- Input runs out: no non-empty slot, nothing. Output full: drops are always placed in the world, so output never fills. Store: none; energy and fluids: none.
- Recipe (Config 546-553): shaped `"icc", "src", "icc"`, `i` ingot iron, `c` cobblestone, `r` dust redstone, `s` hopper (`field_150438_bZ`), as the spec's vacuum hopper row.

### cannon
- Class `BlockCannon` (extends `OpenBlock`, material `rock` = `field_151576_e`), tile entity `TileEntityCannon` (`SyncedTileEntity`, `IPointable`, `ISurfaceAttachment`, `ITriggerable`). Registry `cannon`.
- Block: `setBlockBounds(0.3, 0.0, 0.3, 0.6, 0.7, 0.7)`; `getCollisionBoundingBoxFromPool` returns null (no collision); `isOpaqueCube` false; `canPlaceBlockOnSide` = `isOnTopOfSolidBlock`; render mode TESR only (the block has no model, the renderer draws it). Surface direction DOWN (`getSurfaceDirection`).
- State (`TileEntityCannon`): `currentPitch` 45.0, `currentYaw` 0.0, `currentSpeed` 1.4; synced `targetPitch`, `targetYaw`, `targetSpeed` (`SyncableDouble`). Each server tick (`func_145845_h`): NaN pitch resets to 45 (with a warning), NaN yaw to 0; pitch eases `current -= (current - target) / 20`; yaw turns by 3 degrees a tick towards the target (snaps when within 3); speed eases `/ 20`; the motion is invalidated.
- Every 20 game ticks (`getGameTime % 20 == 0`) while the block has a redstone signal (`func_72864_z`): `findStack()` takes the first neighbour inventory of the six sides that has a stack, and fires that stack. `ItemDistribution.removeFromFirstNonEmptySlot` (read) takes the WHOLE stack of the first non-empty slot (a copy, and the slot is emptied), so one shot is one whole stack up to its stack size. The order of the six sides: not checked.
- `fireStack(stack)`: sends the `ITriggerable.trigger` RPC (server to clients, see Hooks), then creates `EntityItemProjectile` at (x + 0.5, y + 0.5, z + 0.5) with the stack, `pickupDelay = 20`, motion `getMotion()` (blocks a tick), spawns it, and plays `openblocks:cannon.activate` (volume 0.2, pitch 1.0) at the centre.
- `trigger()` (client and server): `ticksSinceLastFire = 0` (the recoil), and 20 `smoke` particles (the first 4 `largesmoke`) at the front of the cannon (`x = -0.5 cos(yaw - 90 deg)`, `z = -0.5 sin(...)`, plus random 0.3..0.7 in x and z, y + 0.7), no motion.
- `getMotion()` caches `calcMotionFromAngles()`: pitch p and y = 180 - yaw in radians; motion = (-cos p sin y, sin p, -cos p cos y) x speed.
- Pointing (`IPointable`): the pointer item is base's (`MetasGenericUnstackable.pointer`, its use is base's); the cannon answers `onPointingStart` (tells the player `openblocks.misc.selected_cannon`) and `onPointingEnd(x, y, z)` (tells `openblocks.misc.pointed_cannon` and calls `setTarget(x, y, z)`).
- `setTarget(x, y, z)`: origin = (block x + 0.5, block y, block z + 0.5) (`checkOrigin`, set once); target = (x + 0.5, y + 1, z + 0.5). `distHorizontal` = horizontal distance from origin; `distVertical = max((target.y - origin.y) * 4, 0)`; `lobScale = clamp(5 + distH + distV, 20, 75)` as a float. The velocity comes from `TileEntityCannonLogic.calculateTrajectory(origin, target, lobScale)`: `n = scale * 20`, `acc = (0.5 n^2 + n)` times the gravity vector (0, -1.0000000000000005E-4, 0), `velocity = (origin + acc - target) * (-20 / n)`. Then speed = |velocity|, targetYaw = degrees(atan2(vz, vx)) - 90, targetPitch = degrees(asin(vy / |v|)); `currentYaw`/`currentPitch` jump to the targets at once; sync.
- Speed cap (computed from this code, see Hazards): the speed is |d| / s, with s = lobScale and d = (origin - target) + (0, -a(s), 0), a(s) = 0.02 s^2 + 0.002 s (the acceleration length at scale s). The largest speed the aim can ask for is 6.0 blocks a tick: at s = 20 (the floor) with the target straight below the cannon at the 128-block reach of the cursor.
- `setSpeed`, `setPitch`, `setYaw` (used by the ComputerCraft adapter, which is left out): no clamp in the original. Anti-crash policy: the port clamps speed to [0, 6.0], pitch to [-90, 90], yaw to [-360, 360]; a NaN resets as the tick does.
- Input runs out: no stack in any neighbour: no shot (the timer keeps going). Output full: not applicable (no store). Energy and fluids: none.
- Recipe (Config 450-457): shaped `" d ", " f ", "iri"`, `d` dispenser (`field_150367_z`), `f` iron bars (`field_150411_aY` = iron_bars), `i` ingot iron, `r` block of redstone (`blockRedstone`).
- Settings: none (see the intro).

### cannon model and aim line (part of `cannon`)
- `TileEntityCannonRenderer` (TESR, `ClientProxy` binds it to `TileEntityCannon`), texture `openblocks:textures/models/cannon.png`. `ModelCannon`: four parts, body, shooter, base, wheel.
- Render: translate to the block centre (+0.5, +1, +0.5); rotate by `180 - currentYaw` about Y, then 180 about X; draw the model. The aim line (200 points, `GL_LINE_STRIP`, black) draws only when `renderLine` and the player holds the pointer (`playerHasCursor()`, the held item is `MetasGenericUnstackable.pointer`, base's item): from the motion, with gravity 0.04 a tick.
- Model recoil (`ModelCannon#render`): `elapsed = min(12, ticksSinceLastFire)`; `ease = keyframes[elapsed]` with keyframes 0.0, 0.5, 1.0, 0.9, 0.8, 0.7, 0.6, 0.5, 0.4, 0.3, 0.2, 0.1, 0.0; `shooterAnim = -3 * ease`; the shooter's pitch is `currentPitch` radians, offset `z = 3 + shooterAnim cos(pitch)`, `y = 11 - shooterAnim sin(pitch)`; the body and shooter move back by `ease * 4` in z; the shooter's pitch adds `ease / 2`; the wheel turns by `ease` and six times 30 degrees with the 180 degree flip.
- Render box: the block's box inflated by 32 in each direction (`getRenderBoundingBox`).

### entity_item_projectile
- Class `EntityItemProjectile` (extends `EntityItem`), three constructors (world, world and position, world and position and stack). Registry id 706, tracking range 64, update frequency 1 (spec table). Spawned by `TileEntityCannon#fireStack`.
- `func_70071_h_` (the tick): the stack's `onEntityItemUpdate(this)` runs first; if it returns true the tick stops there (`ItemStack` item hook). Otherwise: the superclass tick; pickup delay counts down (`field_145804_b`); gravity `motionY -= 0.04`; collision move; the block at the feet is checked when its cell changed or every 25 ticks; if it is LAVA (`field_151587_i`; water, `field_151586_h`, does nothing, as for a vanilla item), motionY = 0.2, random sideways motion up to 0.2 each way, a `random.fizz` sound.
- On ground: horizontal motion times 0.588 times `block.slipperiness` times 0.98 (the block below, `field_149765_K`); vertical motion times -0.5.
- On the server, when the position changed block cell (or every 25 ticks), `searchForOtherItemsNearby()` merges every other item entity within the box grown by 0.5 horizontally (`func_70289_a`, the vanilla merge).
- Lifespan: `this.lifespan` (declared in the superclass, not checked) and `ItemExpireEvent` may add time; the expire removes the entity; a stack of size 0 or less removes it.
- On the server, on the ground and still alive: it creates a normal `EntityItem` at its place, copies its tag into it (`writeToNBT`, `readFromNBT`), removes itself, and adds the new item. One item, one entity: no duplicate.
- Rendered as an item (its renderer: not checked in this group's Java).

### Fake-player actions (shared by block breaker, block placer, item dropper)
- Breaking as a player: `FakePlayerPool.executeOnPlayer` with `BreakBlockAction` (breaker; read, see above): a diamond pickaxe in the fake player's hand, the break event, the drops captured. Port: `player_destroy_block` with `into_inventory` (the engine's own break as a connectionless player, the drops go to the back inventory and the rest stays in the world).
- Placing: `UseItemAction` (placer), with the player 2 cells back and the face `direction.getOpposite()`; the use order as `tryPlaceItem` (read). Port: `level_use_item_on_block` (the engine's own item use as a survival player beside the face).
- Dropping: `dropItemAt(stack, x, y, z, DOWN)` (dropper, read): the player below the dropper's cell, looking down, the item with zero motion. Port: `level_spawn_item_with_motion` at the cell below the dropper, zero motion (the eye offset of the original is not checked, so the port's y is its own choice).
- Connectionless player for the level: `fake_player` (host). Only on the server; the original does nothing on a client.

## For base

Everything here is base's to write (the shared files); this group lists what it needs.

- **Display names** (working names; the original's lang file is not read, so base confirms them): Block Breaker (`blockbreaker`), Block Placer (`block_placer`), Item Dropper (`item_dropper`), Cannon (`cannon`). The projectile is an entity: no item and no display name in the port (its name: not checked).
- **Lang keys** (`en_us.json`, base's): `openblocks.gui.blockplacer` (the placer's screen title), `openblocks.gui.itemdropper` (the dropper's), `openblocks.misc.selected_cannon` and `openblocks.misc.pointed_cannon` (the messages of the pointing). The texts of these keys: not checked (the lang file is not read).
- **Creative tab**: the mod's one tab (base's). Each block's place in it: not checked.
- **Material and tools**: the cannon's material is rock (`field_151576_e`), so it is mined with a pickaxe (its harvest level: not checked). The three machines' material: not checked (the `OpenBlock` default). Tag files: none needed beyond the cannon's pickaxe tag.
- **Textures** (`mods/openblocks/asset-map.json`): `openblocks:blockBreaker`, `openblocks:blockBreaker_active`, `openblocks:blockBreaker_bottom`, `openblocks:blockBreaker_side`, `openblocks:blockPlacer`, `openblocks:blockPlacer_side`, `openblocks:blockPlacer_bottom`, `openblocks:itemDropper_down`, `openblocks:textures/models/cannon.png`. The other faces of the item dropper: not checked.
- **Sounds** (`asset-map.json`): `openblocks:cannon.activate` (volume 0.2, pitch 1.0); the placer and breaker piston sound is the vanilla `tile.piston.in` (volume 0.5, pitch 0.6 to 0.75 random); the projectile's water sound is the vanilla `random.fizz`. The 26.4.1 event ids of the vanilla sounds: not checked.
- **Pointer**: the pointer item is base's (`MetasGenericUnstackable.pointer`). Base's pointer use calls the cannon's `onPointingStart` and `onPointingEnd`; the cannon's aim line shows while the player holds the pointer.
- **Recipe materials**: the four recipes use ingot iron, cobblestone (`c:cobblestone`), dust redstone (`c:dusts/redstone`), block of redstone (`c:storage_blocks/redstone`), and the vanilla items dispenser, piston, hopper, iron bars, diamond pickaxe. No crafting material of this group is base's.

## Hooks and host calls per block

- **blockbreaker**: block entity with a 1-slot refusing inventory and synced `activated`: block entity init (`block_entity`), data (`block_entity_data`, `block_entity_sync`). The edge: the block's `neighbor_changed` (block part, server) reads `level_has_neighbor_signal` and compares it with the stored signal of its block entity; a rising edge sets `activated` and triggers the break. The 5-tick active timer and the reset: `block_entity_tick` (server). Target break: `player_destroy_block` (into inventory), `block_drops` or `loot_drops` as the drops source; back inventory: not a hook (the port inserts into the neighbour). Active texture: block state from the block entity (`block_entity_data_received`, client). Sound: `level_play_sound` (piston in). Hook-find for "break block": `break_block` is cancel only (not needed).
- **block_placer**: the same edge pattern (`neighbor_changed`); the 9-slot inventory and GUI: `menu_extra_data` (block opens its mod menu), `player_open_menu`, `menu_slot_rules` (9 slots, stack limits), `menu_screen` (client layout). Placement: `level_use_item_on_block`. The block event that delays the placement to the server tick: `level_block_event` (host) as vanilla's `sendBlockEvent`, or a direct call in `neighbor_changed` (port's choice).
- **item_dropper**: as the placer for the edge and GUI; the drop: `level_spawn_item_with_motion`. The block never ticks (`canUpdate` false): the port's block entity has no tick; the edge comes from the block's `neighbor_changed` (server, reads `level_has_neighbor_signal`, compares it with the stored signal).
- **cannon**: block entity (targets, synced `SyncableDouble`s): `block_entity`, `block_entity_sync`, `block_entity_data_received` (client). Server tick every game tick (`block_entity_tick`). Fire: `level_spawn_entity` of kind `<id>:entity_item_projectile` (general entity, see the projectile), `entity_set_velocity`. Trigger RPC: no RPC hook found (`hook-find rpc` nothing); port: `level_send_particles` (smoke, around the front) and a block entity sync for the recoil timer (`block_entity_sync`). Sound: `level_play_sound` (`openblocks:cannon.activate`, 0.2, 1.0). Pointing: the pointer item is base's (`use_on` there), which calls the cannon's `onPointingStart` and `onPointingEnd` (`setTarget`). Renderer: `block_entity_submit` (client) with `BlockEntityDrawContext` (the block draws nothing of its own, TESR only).
- **entity_item_projectile**: general entity: `general_entity_tick` (server, the row's tick; `entity_tick_pre` may cancel), `entity_set_velocity`, `entity_move` (cancel: one physical move, if collision needs to be tuned), `item_entity` narrowing is not needed; the landing: `level_spawn_item` (plain item) and removal. Merge: `item_entity` host calls (`ItemEntitiesBackendMut`), not checked in depth. Lifespan: `item_expire` (listen). Pickup delay: `item_entity_set_pickup_delay` (20 on fire, set by the cannon).

## Recipes and items for the port

| Output | Kind | Inputs |
|---|---|---|
| blockbreaker | shaped `icc`, `src`, `icc` | iron ingot, cobblestone, dust redstone, diamond_pickaxe (`field_151046_w`) |
| block_placer | shaped `icc`, `src`, `icc` | iron ingot, cobblestone, dust redstone, piston (`field_150331_J`) |
| item_dropper | shaped `icc`, `src`, `icc` | iron ingot, cobblestone, dust redstone, hopper (`field_150438_bZ`) |
| cannon | shaped ` d `, ` f `, `iri` | dispenser (`field_150367_z`), iron bars (`field_150411_aY`), iron ingot, block of redstone |

The port's recipes use `minecraft:<id>` or a `c:` tag: `c:ingots/iron`, `c:cobblestone`, `c:dusts/redstone`, `c:storage_blocks/redstone` (the names of the tags are not checked against the 26.4.1 registry).

Items: none in this group. The projectile is an entity, not an item.

## Hazards

- Breaker hardness check reads the wrong cell (`func_149712_f(world, z, y, z)`: z passed as x). Fix: read the target cell (policy: a bug, fixed).
- Cannon speed with no clamp: `setSpeed`, `setPitch`, `setYaw` take any double. The ComputerCraft adapter is left out, but the setters exist: the port clamps them (see the cap below).
- Cannon speed cap (computed from `calculateTrajectory`): the velocity is d times (-20 / n) with n = 20 s, so the speed is |d| / s, where d = (origin - target) + (0, -a(s), 0) and a(s) = 0.02 s^2 + 0.002 s (acc at s = 75 is 112.65; at s = 20 it is 8.04). The distance of the target from the cannon is at most 128 (the cursor's cap, decision 4), and the lob scale s is at least 20. Where the target is above, the scale grows with the height (4 per block) and the speed falls (3.21 at most, s = 75). Where it is below, the acceleration opposes the fall and the largest case is the floor s = 20 with the target 128 blocks straight below: (128 - 8.04) / 20 = 5.998, about 6.0. Port cap: speed at most 6.0 blocks a tick. The port's `setTarget` takes any distance, as the Java does; a shot that would need more than the cap falls short. The reach of the player to the cannon: not checked; the 128 is measured from the cannon in the port.
- The placer and the dropper act only on a rising edge, one item or one block per edge. The breaker acts on every neighbour update while powered: a block that falls or flows before it is broken at once, one per update; it never calls itself in the same update (the break is a block event).
- Projectile landing: the original creates the item entity, then removes the projectile, then adds the item, all in one tick (lines 103-109). The port keeps that order in one tick, so no tick holds both; a contract scenario checks one item after the landing.
- Merge: `searchForOtherItemsNearby` merges every item within 0.5 horizontally; a dense pile of projectiles is bounded (the merge removes the other entity). Keep it bounded per tick (anti-crash cap, policy 2): not checked how many items the original merges per tick.
- Cannon fire rate is bounded by the 20-tick timer; no loop.
- Block placer returns the use result into the slot; an item that is not consumed by the use is kept. No dupe.
- A whole stack leaves a neighbour per shot (`removeFromFirstNonEmptySlot` takes the whole stack): the projectile carries up to a full stack. Anti-crash: the merge cap above keeps piles bounded.

## Open questions

- Cannon trigger RPC: no RPC hook in the engine; the port uses particles and a block entity sync. Confirm in the contract.
- Cannon reach: neither the player's reach to the cannon nor the distance of the target is checked, as in the Java.
- Item dropper drop offset: the player is at (x + 0.5, y - 1.5, z + 0.5) (read), the eye offset that the engine adds to the drop is not checked; the port's y is its own choice.
- Breaker `usePlayer` return: the decompile loses the `return` (the value comes out of a `finally` and `var12` is never assigned); the port takes the captured drops (the `DropCapture` list). Confirm in the contract.
- `OpenBlock` break drops (`openmods.block.OpenBlock#func_149749_a`): not found under OpenModsLib; not checked.
- Projectile lifespan constant (the superclass `EntityItem`) and the tracking settings beyond the spec table: not checked.
- Order of the six sides in the cannon's `findStack`: not checked.
- Sound asset files for `openblocks:cannon.activate` and the vanilla piston and fizz sounds: not checked (which sound files the port ships).
- Block-breaker particles and the breaking animation: not checked (the break itself is the engine's).

### xp

# OpenBlocks part xp: the fluid, its bucket, the tank, the XP drain, the XP shower and the orb that does not fly

Group `xp` of planning/mods/openblocks.groups.md. Java read: `openblocks/common/LiquidXpUtils.java`, `common/block/BlockTank.java`, `common/block/BlockXPDrain.java`, `common/block/BlockXPShower.java`, `common/tileentity/TileEntityTank.java`, `common/tileentity/TileEntityXPDrain.java`, `common/tileentity/TileEntityXPShower.java`, `common/item/ItemTankBlock.java`, `common/item/ItemFilledBucket.java`, `common/item/MetasBucket.java`, `common/entity/EntityXPOrbNoFly.java`, the tank renderers (`BlockTankRenderer`, `TileEntityTankRenderer`, `TankRenderLogic` inner `TankRenderFluidData`, `TileEntityXPShowerRenderer`, `ModelXPShower`), `OpenBlocks.java` (registrations) and `Config.java` (recipes, settings). Library: OpenModsLib `GenericTank`, `EnchantmentUtils`, `ItemUtils`, `BucketFillHandler`. Vanilla names from planning/mods/openblocks.names.md.

Experience note: the original counts a level with its own 1.7.10 formula (`EnchantmentUtils.getExperienceForLevel`: level x 17 up to 15, then 1.5L^2 - 29.5L + 360 up to 30, then 3.5L^2 - 151.5L + 2220). The port uses today's points per level (the same points the game's own level bar uses). So the XP a tank gives per level differs from the original; the mB-per-point rate (20) does not change.

## Overview of the fluid

### xpJuice (fluid, feature `xpjuice`)
- Java: `OpenBlocks.Fluids.xpJuice` = `new Fluid("xpjuice")`, luminosity 10, density 800, viscosity 1500, unlocalized `OpenBlocks.xpjuice`; registered in preInit (`FluidRegistry.registerFluid`). No world block is declared: a tank-only fluid (`declare_fluid`), never flows in the world.
- Textures: `openblocks:xpjuicestill` and `openblocks:xpjuiceflowing` (ClientProxy sets them on the fluid). Fluid colour: not set in Java, so the fluid is drawn uncoloured (Forge default white).
- Holders: tanks, the XP drain, the XP shower buffer, the vacuum hopper, the XP bottler, the auto anvil and auto enchanting table (machines group), the sprinkler (second fluid).

### LiquidXpUtils (feature `liquid_xp_conversion`)
- `Config.xpToLiquidRatio` = 20: 20 mB per experience point ("features" category, key `xpToLiquidRatio`).
- `liquidToXpRatio(mB)` = mB / 20 (integer division, rounds down).
- `xpToLiquidRatio(xp)` = xp x 20.
- `getLiquidForLevel(level)` = xpToLiquidRatio(getExperienceForLevel(level)) (used by the machines for their tank sizes).
- `XP_PER_BOTTLE` = 8 (a constant; used by the XP bottler, machines group).
- Every conversion rounds down: XP is never created by a round trip (fluid to XP to fluid returns at most what went in).

## Systems

- **xpJuice** — the fluid: properties above, textures, tank-only fluid. Class `common/OpenBlocks.java` `Fluids`.
- **LiquidXpUtils** — the 20 mB per point conversion and the level sizes. Class `common/LiquidXpUtils`.
- **filledbucket (XP bucket)** — item, class `common/item/ItemFilledBucket` with meta `MetasBucket.xpbucket`.
- **tank** — block, class `common/block/BlockTank`, block entity `common/tileentity/TileEntityTank`, renderer `client/renderer/block/BlockTankRenderer` and `client/renderer/tileentity/TileEntityTankRenderer` (with `tileentity/tank/TankRenderLogic`).
- **tank_item** — the tank's block item, class `common/item/ItemTankBlock` (keeps its fluid).
- **xpdrain** — block, class `common/block/BlockXPDrain`, block entity `common/tileentity/TileEntityXPDrain`.
- **xpshower** — block, class `common/block/BlockXPShower`, block entity `common/tileentity/TileEntityXPShower`, model `client/model/ModelXPShower`, renderer `client/renderer/tileentity/TileEntityXPShowerRenderer`.
- **xp_orb_no_fly** — entity, class `common/entity/EntityXPOrbNoFly` (extends the vanilla XP orb), registered as `XPOrbNoFly` id 709.

## Complete registry (this part)

| Kind | Id | Registration (OpenBlocks.java) |
|---|---|---|
| block | `tank` | `@RegisterBlock(name="tank", tileEntity=TileEntityTank, itemBlock=ItemTankBlock)` line 473 |
| block | `xpdrain` | `@RegisterBlock(name="xpdrain", tileEntity=TileEntityXPDrain)` line 503 (field `xpDrain`) |
| block | `xpshower` | `@RegisterBlock(name="xpshower", tileEntity=TileEntityXPShower)` line 535 (field `xpShower`) |
| item | `filledbucket` | `@RegisterItem(name="filledbucket", textureName="[none]")` line 576; meta 0 = `xpbucket` |
| fluid | `xpjuice` | `OpenBlocks.Fluids.xpJuice`, line 550 |
| entity | `xp_orb_no_fly` | `EntityRegistry.registerModEntity(EntityXPOrbNoFly, "XPOrbNoFly", 709, ..., 64, 1, true)` line 342 (tracking range 64 blocks, update every tick, velocity sent) |

Config options read by this part (category, key, default):
- `tanks` `bucketsPerTank` = 16 (tank capacity = 1000 x 16 = 16000 mB).
- `tanks` `tanksEmitLight` = true (a tank holding fluid emits its fluid's luminosity).
- `tanks` `displayAllFilledTanks` = true (creative tab lists a filled tank per registered fluid).
- `tanks` `shouldTanksUpdate` = true (master switch for tank balancing and draining down).
- `tanks` `tankFluidUpdateThreshold` = 0 (balance only when the suggested level differs by at least this many mB).
- `features` `xpToLiquidRatio` = 20 (mB per XP point).

## Recipes (Config.java)

- tank: shaped, output 2: `"ogo"`, `"ggg"`, `"ogo"`; `g` = `c:glass_panes` (`paneGlass`), `o` = `minecraft:obsidian` (`field_150343_Z`). Config line 428-432.
- xpshower: shaped, output 1: `"iii"`, `"  o"`; `i` = `c:ingots/iron` (`ingotIron`), `o` = `minecraft:obsidian`. Config line 634-636.
- xpdrain: shaped, output 1: `"iii"`, `"iii"`, `"iii"`; `i` = `minecraft:iron_bars` (`field_150411_aY`, the 1.7.10 name in planning/mods/openblocks.names.md). Config line 524-526. Nine iron bars for one drain, as written in the Java.
- filledbucket (xpbucket): no crafting recipe. Config line 828-831 registers it with the container registry: an empty `minecraft:bucket` (`field_151133_ar`) plus 1000 mB xpJuice is the filled bucket. Its only source is a tank (see below).
- xpjuice: no recipe; no other source.

## For base

- Display names (en_us): Tank, Tank (filled: "%s Tank" with the fluid name, from `ItemTankBlock.func_77653_i` key `<unlocalized>.filled.name`), XP Drain, XP Shower, Bucket of Liquid XP (the bucket's display name is not in Java here; `MetaGeneric("xpbucket")`'s name is set by the lang file), XP Juice (fluid name `fluid_type.openblocks.xpjuice`), XP Orb (no fly).
- Creative tab: tank, xpdrain, xpshower in the block list; filledbucket and the tank's filled variants (one per registered tank fluid, `displayAllFilledTanks`).
- Textures and sounds (`asset-map.json`): `openblocks:xpjuicestill`, `openblocks:xpjuiceflowing`, `openblocks:tank` (the frame sprite, the tank block's icon; the registry name is the default texture name), `openblocks:xpshower` model texture `textures/models/xpshower.png` (32x32), the xpdrain block texture (default, the registry name), the bucket sprite (`MetaGeneric("xpbucket")`, the texture name is set by the meta item, not in these files; the sprite is for base to map), sounds `random.orb` (XP drain, vanilla), `random.fizz` (orb in lava, vanilla).
- Tags: `c:glass_panes`, `c:ingots/iron`, `minecraft:obsidian`, `minecraft:iron_bars` (recipe matches only). `minecraft:bucket` is vanilla.

## Tank (block `tank`)

Shape and rendering:
- `BlockTank`: material rock (field_151576_e), not opaque (`func_149662_c` false), `isSideSolid` true on all sides, not flammable, not replaceable by leaves, `RenderMode.BOTH` (block model plus TESR). Bounds: the default full cube.
- Frame: `BlockTankRenderer.render` draws a thin frame (0.01 overhang) along each of the 12 cube edges with the block's icon (one sprite for every edge). An edge is drawn only when the neighbours on both sides agree: `shouldRenderEdgeT`/`B` compare the direct neighbours and the diagonal one. So joined tanks show no frame between them.
- Fluid: `TileEntityTankRenderer.renderFluid` draws a still fluid cube whose top is four corner heights plus a centre height. Walls on a side are drawn only where that side has no connected tank. Centre height = fill ratio (amount / capacity) plus a wave (`TankRenderUtils.calculateWaveAmplitude` per tank phase), clamped to 0..1. Corner heights come from the diagonal connection (`DiagonalConnection.getRenderHeight`) when one exists, else the centre height. The fluid sprite is the fluid's still icon, tinted by the fluid colour.
- Light: `getLightValue` = the fluid's luminosity (xpJuice 10) when `tanksEmitLight`, else 0; empty tank 0.
- Comparator: `func_149740_M` (has comparator input) true; `func_149736_g` returns 0 when empty, else max(1, trunc(15 x fill ratio)). Java has no null check on the tile here (a tank without its block entity would throw): the port guards it.
- Pick block (middle click) and harvest: a filled tank gives an item whose NBT `tank` holds the fluid (`getItemNBT`); an empty tank gives a plain tank item. `suppressNormalHarvestDrops` true, so the drop is always the one item. The middle-click item of a tank that holds anything is a FULL one (`Amount` = the capacity, `BlockTank.getPickBlock`); only creative players can pick, so the port keeps it.
- Placement: `onBlockPlacedBy` reads the item's NBT `tank` back into the block entity (a placed filled tank keeps its fluid).
- Creative subtypes: `getSubBlocks` lists the plain tank, and when `displayAllFilledTanks` one filled tank per registered fluid (`createFilledTank` makes a full 16000 mB tank of it).

Block entity (`TileEntityTank`, a `SyncedTileEntity`):
- Capacity: `getTankCapacity()` = 1000 x `bucketsPerTank` = 16000 mB. Holds one fluid (`accepts`: empty, or the same fluid).
- Sides: `fill(from, ...)` and `drain(from, ...)` ignore the side. Every face takes and gives fluid.
- Fill (`fill` -> `fillColumn`): fills this tank with what it accepts, then passes the rest to the tank directly above (`y+1`), recursively up to the top of the world (height 255 in the Java). Refuses other fluids.
- Drain (`drain` -> `drainFromColumn`): takes from the tank above first (recursively), then from this tank. So the top of a column empties first.
- Balance (`tryBalanceNeighbors`, server tick): looks at the four horizontal neighbours (N, S, E, W) that accept the fluid. The suggested level is the total of this tank and those neighbours divided by (count + 1). When this tank's amount differs from it by at least `tankFluidUpdateThreshold` (0 by default), each neighbour is set to the suggested amount, and this tank keeps the rest. A neighbour is skipped when it differs by at most 1 mB.
- Fall (`tryFillBottomTank`, server tick): pushes fluid into the tank directly below (`y-1`) when that is a tank: `internalFill` then `internalDrain`. Fluid sinks first, then balances sideways.
- Tick rhythm: a tank marked `forceUpdate` (a neighbour changed, contents changed) runs the fall and balance on the next tick, but only if `shouldTanksUpdate`. It syncs to the client at most every 8 ticks (the sync counter starts at `hashCode % 8`), and sends a block update to neighbours at most every 20 ticks (the update counter starts at `hashCode % 20`). This staggers the load across tanks.
- Hand, empty: right-click drains XP. `tryDrainXp` (only when the tank holds xpJuice): the player's XP to the next level is `getExperienceForLevel(level+1) - current XP` (in points of today's formula for the port). The tank drains up to that many points x 20 mB, gives the player `liquidToXpRatio(drained)` points (rounded down), then drains exactly those points x 20. A player gets at most the points up to their next level in one click, and nothing below 20 mB. Server only (the client returns false).
- Hand, held item: `tryEmptyItem`: if the held item is a fluid container (`FluidContainerRegistry.getFluidForFilledItem`, the xp bucket for xpJuice), the tank is filled with its fluid (`fill(direction, ...)`). The item is used up unless the player is in creative (`ItemUtils.consumeItem` returns the container item when the stack held one only, so the empty bucket comes back). The click counts as handled even when the tank is full. A held item that is not a container does nothing (no XP drain).
- Bucket from the tank: an empty bucket used on the tank fills it with xpJuice (OpenModsLib `BucketFillHandler`, the class `TileEntityTank` is whitelisted by `addToWhitelist`). It takes exactly 1000 mB, only when the tank holds at least 1000 mB of the fluid. This is the only way to get a filled xp bucket.
- Persistence: the fluid (amount and fluid) is in the block entity's NBT (`writeToNBT`/`readFromNBT`, through the tank).

Items (`ItemTankBlock`, item of the tank):
- Stored fluid: NBT key `tank` (a `FluidTank` NBT, capacity 16000). A plain tank has no `tank` tag. `saveTank` removes the tag when empty.
- Name: when it holds fluid, `<unlocalized>.filled.name` with the fluid's name (the rarity colour prefix of the fluid name; an unnamed fluid shows an obfuscated placeholder, a Java quirk: the port shows the fluid name only).
- Tooltip: "`<amount> mB (<percent>%)`", percent = max(100 / capacity x amount, 1), shown only when the tank holds fluid.
- Fill and drain as an item (`IFluidContainerItem`): with a stack of n tanks each tank holds 1/n of the amount; `fill` gives each tank `amount / n` (rounded down) and returns the amount x n actually stored; `drain` takes `maxDrain / n` from each and reports the amount x n. So a stack of n tanks loses at most n-1 mB per call to rounding and never creates fluid.
- Creative: the filled variants come from `displayAllFilledTanks` (the port lists the registered tank fluids, xpJuice among them).
- Stack size: not set in Java; `ItemOpenBlock` does not change it, so the Item default of 64 applies. Tanks with different fluids do not stack.

Scenario material (for the contract, not a spec): tank placed by `/setblock` gives a full cube, not opaque; a tank filled from a bucket reads back 16000 mB total; a tank above a tank drains first; the comparator reads 1 for a near-empty tank and 15 for a full one.

## XP drain (block `xpdrain`)

Shape and facing:
- `BlockXPDrain`: material glass (field_151592_s), not opaque, bounds `(0,0,0)-(1,0.0625,1)`: a plate one sixteenth tall at the bottom of its cell, `FOUR_DIRECTIONS` rotation (the facing is a horizontal direction; the plate is the same in every direction). No custom renderer in the Java; the block uses the default block rendering (model and texture are the registry name's, not checked further).

Block entity (`TileEntityXPDrain`, `OpenTileEntity`, no GUI, no energy):
- Target search (`searchForTank`): every 100 ticks (ticks % 100 == 0, both sides), scans down from `y-1` to `y=1`. The first non-air block that is a fluid handler (a tank or any `IFluidHandler`) becomes the target. The scan stops at the first opaque block (`isOpaqueCube` true) without a handler. A non-air block with no tile entity also counts as a target and then fails the handler check on the next tick (no effect). The target is held as a weak reference; a removed or non-handler target is dropped on the next tick.
- Orbs (server only, each tick, target present): every XP orb whose box lies in the drain's bottom 0.3 block of its cell (x..x+1, y..y+0.3, z..z+1) is offered to the target: `tryConsumeOrb` fills `liquid(orb value)` (20 x value) only when the whole amount is accepted (a partial fill is refused, the orb stays); then the orb is removed.
- Players (server only, each tick): every player whose box lies in the drain's cell (x..x+1, y..y+1, z..z+1) gives up to 4 points per tick: `min(4, player XP)`. The fluid accepted decides how many points leave the player (`liquidToXpRatio` of what the target accepted, then the points are taken from the player). A "random.orb" sound plays every 4 ticks (client-side pitch random).
- Nothing is stored in the drain. Its own NBT is empty.
- Dupe check: points taken from a player equal what the tank accepted, rounded down; the orb is removed only after the fill succeeds. No XP or fluid is created.

## XP shower (block `xpshower`)

Shape and facing:
- `BlockXPShower`: material rock (field_151576_e), not opaque, `FOUR_DIRECTIONS` rotation, `SURFACE` placement mode (OpenModsLib), `TESR_ONLY` render mode (no block model: the shower is drawn by its TESR only).
- Collision and selection box: `(0.4375, 0.4375, 0.0)-(0.5625, 0.5625, 0.5625)` in the block's own frame, rotated by its orientation (`BlockSpaceTransform`): a 2x2 pixel pipe (pixels 7 to 9 on the two axes) reaching 9 pixels out from the wall at its back (the rest of the cell is empty). In pixels for the default orientation: `[7, 7, 0, 9, 9, 9]`, rotated for the placed facing.
- TESR: `ModelXPShower` draws two boxes, `main` (2 x 1 x 9 pixels at y 7, the pipe) and `end` (2 x 1 x 2 at y 7, the nozzle), on a 32x32 texture `textures/models/xpshower.png`. Both boxes are drawn with the orientation rotation.

Block entity (`TileEntityXPShower`, `SyncedTileEntity`, no GUI, no energy):
- Buffer: `GenericTank(1000, xpJuice)` (1000 mB, accepts only xpJuice).
- Power: `isOn` = not powered by redstone (`isBlockIndirectlyGettingPowered`). Recomputed on placement (`onAdded`) and on every neighbour change. Any redstone signal turns it off.
- Each server tick, when on and `ticks % 3 == 0`: `fillFromSide` on the buffer from the block behind it (its `north()` side in its own frame, the wall). OpenModsLib `fillFromSide(50, ...)` drains from that side's fluid handler and fills the buffer; `Math.max(50, space)` makes the 50 a floor, so the shower pulls up to the buffer's whole free space (up to 1000 mB) each cycle. The port keeps the Java's behaviour (see Open questions).
- Then: `xp = floor(buffer / 20)`, `drainable = xp x 20`, buffer drains `drainable`. Orbs are spawned in a loop: each step takes `EntityXPOrb.func_70527_a(xp)` (vanilla's orb split, the orb sizes of the vanilla award; the step is always at least 1) off `xp` and spawns an `EntityXPOrbNoFly` of that value at (x + 0.5, y, z + 0.5), the shower block's own cell at its bottom. Every orb of a cycle appears at once. Up to 50 XP can leave in one 3-tick cycle when the buffer is full (1000 mB / 20).
- `particleSpawnerActive` is set when any orb spawned this tick; the server syncs the shower to clients every tick (`sync()`, not throttled).
- Client: while `particleSpawnerActive` the client spawns a liquid spray (`spawnLiquidSpray` with xpJuice, 0.4 and 0.7 spread) every tick for 10 ticks after the last spawn (timer 10 down to 0), at the level set by the particle option (0 = all, 1 = one in three). The particle count drops with the particle setting.
- Persistence: the buffer is in the block entity's NBT (`readFromNBT`/`writeToNBT` through the buffer tank).

## XP orb that does not fly (entity `xp_orb_no_fly`)

- Class `EntityXPOrbNoFly extends EntityXPOrb`: the same orb value, bounds and pickup as the vanilla orb (a player touching it takes its value, the orb's pickup delay counts down first). Constructors: `(world)` and `(world, x, y, z, xp)`.
- Its tick (`func_70071_h_`) is the vanilla physics without the player search: it runs the base entity update (`super.func_70030_z`, fire and water handling), then `vy -= 0.03`; in lava (Material lava, field_151587_i) it rises at vy 0.2 with random sideways speed and a "random.fizz" sound; it moves and collides; air drag 0.98 per tick, ground drag `blockUnder.slipperiness x 0.98` on the horizontal axes, vy x 0.98; on the ground vy x -0.9, which does nothing, as the collision has just set vy to 0: it does not bounce. It never sets a follow target, so it does not fly to players.
- Age: the orb's age counter increases each tick; it despawns at 6000 ticks (`func_70106_y`).
- Ported: its own declared entity type with its own tick (`hooks/src/xp/xp_orb_no_fly.rs`, spawned by `spawn(host, level, at, value)`), so nothing of the vanilla orb is changed.
- Tracking: 64 blocks, updates every tick, velocity sent (registration line 342).

## Hazards

- `TileEntityXPShower.trySpawnXpOrbs`: the `while (xp > 0)` loop subtracts the split value each step; a split of 0 would spin forever. The port guards it: every step takes at least 1 point and the loop is bounded by the xp in the cycle.
- `BlockTank.func_149736_g` (comparator) dereferences the tile with no null check: a tank without its block entity throws. The port returns 0.
- `TileEntityTank.drainFromColumn` and `fillColumn` recurse up the column (up to 255 frames); the port walks the column iteratively with the world height as the bound.
- `XPShower` syncs every tick. Not a crash; a traffic cost the port keeps per the original unless the sync counter is needed.
- Tank balancing is per tick for every tank with `forceUpdate`; the port keeps the stagger counters (`hashCode % 8`, `% 20`) so tanks do not all sync on the same tick.
- Duplicates: none found. Every conversion rounds down; fluid and XP are removed only after the other side accepted them.

## Hooks (API levels)

- Fluid: `declare_fluid` (registrar, tank-only fluid, for xpjuice), `fluid_key` (host, resolve the id), `fluid_bucket` (host, the declared bucket for a tank-only fluid), `bucket_fluid` (host), `register_fluid_models` (client collect, the still and flowing looks), `fluid_name` (host, the lang name), `fluid_tooltip` (client listen, recipe-viewer wells).
- Tank: `block_entity_submit` and `fluid_box` (`BlockEntityDrawContext`, the fluid cube with its walls and corner heights), `terrain_model` (the frame sprite), `block_entity_tick` (server tick), `block_entity_on_load`, `fluid_tank_insert` and `fluid_tank_extract` (host, neighbour fills and drains by side), `fluid_tank_count` and `fluid_tank_capacity` (host), `light_emission` (`dynamic_light: true`, the fluid's luminosity), `analog_output` and `has_analog_output` (comparator), `right_click_block` (cancel, the held container and the XP drain), `on_block_placed_by` (item part, the stored fluid), `block_drops` (cancel, the one tank item), `level_block_drops` (host), `fill_bucket` and `bucket_empty` (server cancel, the bucket from the tank and the bucket into the tank), `contained_fluid` (client listen, the bucket and tank item's fluid), `empty_contents` (replace, a filled bucket emptied into a tank), `item_tooltip` and `tooltip` (client, the tank's fill line), `item_to_snbt` and `item_from_snbt` (host, the NBT for the tank item).
- XP drain: `block_entity_tick`, `experience_orbs` (host, the orbs in the cell), `pickup_xp` (server cancel), `player_give_experience_points` and `player_set_experience_points` (host, the player's XP points), `player_experience` (host), `player_xp_change` (cancel, the XP taken from a player), `entity_tick_pre` (cancel, not used), `fluid_tank_insert` (host, into the target).
- XP shower: `block_entity_tick` (server tick, the pump), `block_entity_submit` (client, the pipe model), `block_entity_view_distance` (client collect), `fluid_tank_extract` (host, from the block behind), `update_shape` (server replace, neighbour change, the redstone check: the port recomputes power on neighbour change), `block_entity_on_load` (the first power read), `summon` (host, the no-fly orbs), `set_experience_orb` (host, the orb's value, count and age), `particle_key` and `add_particle` (host, the liquid spray), `client_particle_added` (client cancel, the particle setting).
- Orb: `declare_general_entity` (registrar, the id `openblocks:xp_orb_no_fly`), `xp_orb_targeting` (server listen: set following to none), `experience_orb_can_merge` (listen, vanilla merge rules), `experience_orb_merge` (cancel), `player_touch_orb` (host, the pickup), `entity_tick_pre` (cancel, if the port needs to stop the vanilla follow for this type). The fall, the lava rise and the bounce are the entity's own tick.

## Gaps

None for the fluid, tank, drain, shower or orb.

## Open questions

- The shower's `fillFromSide(50, ...)` pulls the whole free space (the Java's `Math.max`). Keep it as the original (pull the free space each cycle) or cap it at 50 mB as the name says? Default in this outline: keep the original.
- The fluid has no block and no item of its own: it has no contract ticket (contracts are per block, item, entity and multiblock). Its behaviour is tested through the tank, drain and shower scenarios.
<!-- parts:end -->
