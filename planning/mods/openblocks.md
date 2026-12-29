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
| squeegee | shaped | sponge block (or slimeball), stick |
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
| wrench | shaped | iron x9 |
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
| `map_memory` | mapMemory | map_memory | `"rg"/"rg"/"rg"`, result 2; g `c:nuggets/gold`, r `c:dusts/redstone` |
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
- Order: declaration order of `OpenBlocks.Blocks` then `OpenBlocks.Items` (`OpenBlocks.java:454-612`); the eleven materials follow the Items block in the order of the table above (the original's `generic` metas follow their ordinal). Whether the original's `ModStartupHelper` keeps declaration order is not checked; the port uses declaration order.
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
| tomfoolery/weAreSeriousPeople | soSerious | true | imaginary (serious glasses), gadgets (brick key) |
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
| graves/minimalPosY | minGraveY | 6 | death |
| graves/maximalPosY | maxGraveY | 249 | death |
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

91 rows in the table; the 4 turtle rows are left out, so the port has 87 keys (the sponge stick range is one of them, its own key). Loot flags insert `WeightedRandomChestContent` entries into `ChestGenHooks` when set; each group does its own insert (`Config.java` lines 563-567 donation station, 665-668 sonic glasses, 683-687 technicolor glasses, 734-752 paint brushes and stencils).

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
- Glasses sound update on client tick (`ClientTickHandler`): group `imaginary`.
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

### decor

# OpenBlocks: group `decor` (part decor)

Four blocks (flag, sky, trophy, donation station), their block entities, renderers, one GUI, one container, the trophy behaviours and the trophy drop rule. No own registered items: each block's item form is its block item (`ItemFlagBlock`, `ItemSkyBlock`, `ItemTrophyBlock`; the donation station uses the default item block). Source: OpenBlocks 1.7.10-1.6. Java paths are under `assets/decompiled/OpenBlocks-1.7.10-1.6/openblocks/`. Registry in `OpenBlocks.java`: donationStation 513-514, sky 527-534, flag 471-472, trophy 475-476. Recipes in `Config.java`: flag 422-426, trophy none (creative only; `Config.java` 434-436 registers the drop handler), sky 602-611, donation station 561-568. Vanilla names: `planning/mods/openblocks.names.md`.

Port ids (base's list, `openblocks.parts/base.md`): `flag`, `sky`, `trophy`, `donation_station`. Original names `donationStation` and the others as in the registry.

Colour and variant items (decision 6): flag keeps its 16 colours as block state, trophy keeps its 25 kinds as a component, sky keeps normal and inverted as state. One id each; the item list shows every variant (see each block).

Not checked in this part: display names (the jar's `en_US.lang`, base copies them), the mob skins and model parts of the 25 trophies, the GUI texture file, the fog colour's value at run time.

### flag
- Class `BlockFlag` (extends `OpenBlock`), tile entity `TileEntityFlag` (extends `SyncedTileEntity`, no tick: `canUpdate` false), item `ItemFlagBlock` (extends `ItemOpenBlock`). Registry `flag`, textureName `[none]`; the block's icon is vanilla `planks_oak` (`func_149651_a`).
- Material circuits (`field_151594_q`). Not opaque (`func_149662_c` false); never a strong power source (`func_149747_d` false). No collision (`func_149668_a` null). Render mode TESR only: no block model, the tile entity draws it.
- Rotation: six directions (`SIX_DIRECTIONS`), placed on a surface (`SURFACE`), not rotatable with the tool. Inventory orientation XN_YN.
- Shape (`func_149719_a`, from the tile entity's orientation, the face it stands on: `down()`): standing (on the floor, `DOWN`): a 1/16 x 1 x 1/16 post in the centre. On a wall facing north/south: 1/16 wide in x, 5/16 deep in z. On a wall facing east/west: 5/16 wide in x, 1/16 deep in z.
- Placement (`canPlaceBlock` / `checkBlock`): orientation XN_YN never. XP_YP needs a fence (`field_150422_aJ`) below, or another flag below that is standing. Every other orientation needs the block on the `down()` face to be solid (`isNeighborBlockSolid`).
- Neighbour update (`func_149695_a`, server): if `checkBlock` fails, the flag breaks and drops (`func_147480_a(..., true)`).
- Tile entity state: `angle` (synced float, the flag's turn in degrees), `colorIndex` (synced byte, `colorIndex & 15` picks the colour).
  - On placement (`onBlockPlacedBy`): colour = the stack's metadata & 15. Angle: the placing player's yaw when standing; otherwise `-rotation(side.opposite)` of the face it was placed on.
  - Right click on a standing flag, not sneaking, server side: angle += 10.0 degrees, sync, and the click returns false (nothing else runs). Sneaking, or any other flag, returns true.
  - Angle has no wrap in the original (a float that grows by 10 each click). Kept.
- Item `ItemFlagBlock`: use on a block while sneaking does not place (returns false). Use in the air cycles the colour: metadata = (metadata + 1) % 16 (returns a copy). Item variants: 16 colours.
- Colours (`BlockFlag.COLORS`, index = colour, RGB as the original gives): 0 (20,198,0), 1 (41,50,156), 2 (221,0,0), 3 (255,174,201), 4 (185,122,87), 5 (181,230,29), 6 (0,162,232), 7 (128,0,64), 8 (255,242,0), 9 (255,127,39), 10 (255,45,45), 11 (255,23,151), 12 (195,195,195), 13 (163,73,164), 14 (0,0,0), 15 (255,255,255). Names: not in the Java; the port's lang keys come from the jar (base).
- Render (`TileEntityFlagRenderer`): translate to the block centre, rotate by -angle around y. If not standing: rotate 45 degrees around x and translate (0, -0.2, -0.7). Pole: `ModelFlag`, one box 1 x 16 x 1 pixels (1/16 block wide, 1 block tall), texture `textures/models/flagpole.png`. Cloth: one quad 1 x 1 block, double sided (the front and the back, the back at z -0.001), texture `textures/models/flag.png`, tinted with the colour (`glColor3ub` r,g,b).
- Recipe (Config.java 422-426): shaped, 3 flags from `scc` / `sc ` / `s  `: `c` = carpet, any colour (shaped: any metadata, `field_150404_cg`), `s` = `c:rods/wooden` (`stickWood`).
- Settings: none.

### sky
- Class `BlockSky` (extends `OpenBlock`), tile entity `TileEntitySky` (extends `OpenTileEntity`, no tick), item `ItemSkyBlock` (extends `ItemBlock`, `setHasSubtypes`; `getMetadata` = damage). Registry `sky`, textureName `sky_inactive`, unlocalized `sky.normal`.
- Material iron (`field_151573_f`). Metadata bit 0 = inverted (`isInverted`), bit 1 = powered (a redstone signal reached it: the scheduled tick writes it). Item metadata 0 = normal, 1 = inverted; the inverted stack's tooltip adds `openblocks.misc.inverted` (`ItemSkyBlock.addInformation`).
- Active = powered XOR inverted (`isActive`). Active sky is see-through: its selection box is empty (`func_149633_g` returns a zero box). Inactive: an ordinary cube (`BlockSkyRenderer`: the standard block draw, only when not active).
- Power (`func_149695_a`, neighbour update, server): if the block's powered state (`hasNeighborSignal`, the powered bit, value 2) differs from the powered bit of the stored state, it schedules a tick 1 tick later. The tick (`func_149674_a`) writes powered | inverted with flags 3 (no other effect). So one redstone signal turns the block active (or inactive when inverted), and the state follows the signal with one tick of delay.
- Map colour (`func_149635_D`): the client's fog colour (`RenderUtils.getFogColor`). Not checked in the engine: see open questions.
- Tile entity: `shouldRenderInPass` for both passes; render distance 65536 (always drawn); no tick.
- Renderer, active (`TileEntitySkyRenderer`): when active, draws a cube the size of the block in the fog colour, and cuts a stencil hole in the world with the stencil bit it allocates from a pool (`StencilSkyRenderer` then draws the sky behind it, once per frame, with the fog set up at -1). The hole lets the sky show through the block. Port: gap, see below.
- Item variants: normal (meta 0) and inverted (meta 1); the creative list shows both (`ItemSkyBlock.getSubItems`).
- Recipes (Config.java 602-611):
  - normal x6: shaped `geg` / `gsg` / `geg`: `g` = `c:glass/colorless` (`blockGlassColorless`), `e` = `minecraft:ender_eye` (`field_151061_bv`), `s` = `minecraft:end_stone` (`field_150377_bs`).
  - flip: shapeless, normal + `minecraft:redstone_torch` gives inverted, and inverted + redstone torch gives normal (two recipes, shapeless on metadata: normal is metadata 0, inverted metadata 1, as in the Java's own use of the stacks).
- Settings: none.

### trophy
- Class `BlockTrophy` (extends `OpenBlock`), tile entity `TileEntityTrophy` (extends `SyncedTileEntity`, ticks on the server), item `ItemTrophyBlock` (extends `ItemOpenBlock`), handler `TrophyHandler` (the drop rule, event bus), behaviours in `openblocks.trophy.*`. Registry `trophy`, no textureName set (the block's icon is not checked).
- Material rock (`field_151576_e`). Not opaque. Collision box 0.2..0.8 x, 0..0.8 y, 0.2..0.8 z. Selection box the same, up to y 1.0. Rotation: four directions. Render mode BOTH (block plus tile entity draw).
- No recipe. Creative only (its item is given by the creative list: `ItemTrophyBlock.getSubItems` gives one stack per trophy, all 25). Drops are the only source: the drop rule below.
- Tile entity state: `trophy` (synced enum, default `PigZombie`), `cooldown` (int, saved in NBT as `cooldown`).
  - Placement (`onBlockPlacedBy`): the trophy is read from the stack's NBT `entity` (name of the enum); cooldown is read from the stack's NBT `cooldown` if present.
  - Tick (server, every tick): run the trophy's tick behaviour (none of the 25 has one), then cooldown -= 1 while > 0.
  - Click (`onBlockActivated`, server): play the mob's living sound at the block (`playSound`, only for living mobs), then if cooldown <= 0: cooldown = the behaviour's return value (0 when it returns nothing). Returns true, so the click is used by the block.
  - Harvest (`suppressNormalHarvestDrops` true): drops the trophy item with the current cooldown written into its NBT. Pick block gives the trophy item. So a trophy keeps its cooldown when it is picked up and placed again (the classic behaviour, not a dupe: the item comes back once).
- Item (`ItemTrophyBlock`): the stack holds NBT `entity` = trophy name. Display name: `entity.<Trophy>.name` inside the item's name key `…entity.name` (base's lang).
- Renderer (`TileEntityTrophyRenderer`): if a trophy is set, draws the mob's own model at the block centre: translate y + vertical offset + 0.2, turn by the facing angle, scale by the trophy's scale, then the mob's renderer is called on a dummy entity of that type (the mob's skin and model come from the mob). Item renderer (`ItemRendererTrophy`): draws the block in the inventory (`getInventoryRenderMetadata(0)`), then the trophy model at (0, -0.5, 0) turned 270 degrees; in hand the item is moved to (0.5, 0.7, 0.5) first.
- Port: the mob models are per-mob content (25 model part sets, not checked here), drawn by `block_entity_submit` with `model_part` (`BlockEntityDrawContext`). Per trophy: the scale and offset of the table below.

Table of the 25 trophies (name, scale, vertical offset, behaviour, cooldown ticks returned on a click):

| Trophy | Scale | Y offset | Click behaviour | Cooldown |
|---|---|---|---|---|
| Wolf | 0.4 | 0 | none | 0 |
| Chicken | 0.4 | 0 | drops one egg (`field_151110_aK`), sound `mob.chicken.plop` | 10000 |
| Cow | 0.4 | 0 | drops one leather (`field_151116_aA`) | 20000 |
| Creeper | 0.4 | 0 | explosion, power 2.0, at the block, the player as source | 0 |
| Skeleton | 0.4 | 0 | an arrow (damage 0.1) from the block's top (y+1) upward at speed 40, sideways random -5..+4 in x and z (`nextInt(10) - 5`), sound `random.bow` | 0 |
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
- Port: the donation station opens no web address (groups decision). The screen keeps its layout: the name, the authors and the button; the button never opens anything. See open questions for the button and for the authors.
- Donation URL table (`DonationUrlManager`, 40 mod ids to addresses, plus the `donateUrl` IMC at Config 421-431): not ported.
- Recipe (Config.java 561-568): shaped, 1 donation station from `ppp` / `pcp` / `ppp`: `p` = `minecraft:porkchop` (`field_151147_al`), `c` = `c:chests/wooden` (`chestWood`).
- Loot: `loot/donationStation` (`donationStationLoot`, default false): when on, a chest entry of one station, weight 2, min 1, max 1 (Config.java 561-567; the insert is base's loot list).
- Settings: `loot/donationStation` (base's Config table).

## Hooks and host calls (`make hook-find`)

| Need | Hook or host call | Blocks |
|---|---|---|
| Draw a tile entity (flag cloth and pole, trophy mob, piggy, sky hole) | `block_entity_submit` (block_entity part, client); `model_part` and `block` (`BlockEntityDrawContext`) | flag, trophy, donation_station, sky (active) |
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

Gaps, filed (follow-ups, not part of the first version):
- `horizon: see-through block that shows the sky (stencil hole in the world, for the sky block)`: no host or hook for a stencil or cut-out of the world was found (`stencil`, `cut a hole`, `hide the world behind`, `see through sky`). The port draws the active sky as its empty box with no hole. Decision needed (open question 1).
- `horizon: spawn an arrow or an ender pearl at a position with a velocity`: `spawn_projectile_from_rotation` spawns thrown items from the owner's eyes; no arrow spawn at a point, and no pearl at the block with a given velocity (Skeleton and Enderman trophies). Two follow-up lines or one: `horizon: spawn a projectile at a point with a velocity`.
- Mob models per trophy: `block_entity_submit` with `model_part` draws parts; 25 part sets are content, not an engine gap.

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
- Creative tab OpenBlocks: `flag` (16 colours; the tab icon is the flag, per base), `sky` (normal and inverted), `trophy` (all 25 trophies), `donation_station`. The trophy has no recipe, so it is in the tab as creative only.
- Trophy is missing from base's registration list (`openblocks.parts/base.md` around line 226 names the flag, sky and donation station of decor but not `trophy`): base must add it to the registration order.
- Tags: the recipes use `c:rods/wooden`, `c:glass/colorless`, `c:chests/wooden` and `minecraft:carpets`, `minecraft:porkchop`, `minecraft:redstone_torch`, `minecraft:ender_eye`, `minecraft:end_stone`. No new tag files.
- `mods/openblocks/asset-map.json`: flag textures `textures/models/flagpole.png`, `textures/models/flag.png`, block icon vanilla `planks_oak`; sky `sky_inactive`; donation station `donationstation` (block side), `textures/models/piggy.png`; trophy: the 25 mob skins (vanilla mob textures; not checked which files), the trophy block's own texture (not set in the Java, not checked); sounds `mob.chicken.plop`, `random.bow`, `random.fizz` (vanilla names) and the vanilla living sound of each mob.
- Event handler: `TrophyHandler` (the `living_drops` handler) is decor's.

## Open questions

1. Sky: the original draws the world through a stencil hole for the active sky. No engine hook for it (gap above). Until it is filed, the active sky draws nothing (empty box, no model). Conductor: accept a follow-up or a simpler sky?
2. Donation station: keep the button drawn and disabled (name and authors still shown), or drop the button? This part keeps it disabled, since it opens nothing.
3. Donation station: authors and the mod name come from the item's namespace and the mod's metadata. The port has no mod metadata, so authors show empty. Accept?
4. Trophy: arrow and ender pearl spawns at a point (gap above). Until it is filed, the skeleton and enderman clicks run their sound and cooldown only.
5. Trophy mob models: 25 model part sets, content for the trophy ticket. Their skins are not checked here.
6. Trophy: the creeper explosion's block damage (its last argument is false) is not checked; the port uses `level_explode` with the flags the contract states.
7. Donation station loot insert lines (Config 563-567) are base's.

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
| wrench | shaped, `iii` / `iii`: `i` ingotIron (6 cells) | 833-835 |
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
- Textures (`asset-map.json`): slimeoff (slimalyzer off; the on icon name not checked), pedometer_still, pedometer_moving, devnull, devfull, devzerooverzero, yum_yum, info_book, glasses.png (`openblocks:textures/models/glasses.png`), glasses_obsidian.png, bookimage.png (`openblocks:textures/gui/bookimage.png`), the wrench uses the default texture.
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
- Screen (`GuiDevNull`, `BaseGuiContainer`): one big slot (`GuiComponentPanel.bigSlot`) for slot 0. Container (`ContainerDevNull`): one slot at (80, 22); the player's inventory from x 55; the protected slot cannot be taken or dropped (`func_75144_a` with modifier 2, and the slot's `func_82869_a`).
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
- `createBrick`: a brick (`field_151118_aC`) from `ItemUtils.createDrop(dropper, brick)`, put 0.75 blocks ahead along the dropper's yaw (`yaw in radians - pi/2`), velocity 0.5 along it and 0.2 up.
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
- Sitting flag set to true in the constructor (`func_70903_f(true)`). If that is the tameable's "sit" setter, the vanilla follow task does not run while sitting. Open question 1.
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
- Port: the invulnerable flag is set (host `entity_set_invulnerable`). The join check has no engine hook (see Hooks). The expiry cannot be cancelled or extended (`item_expire` only listens). Gap: follow-up to horizon.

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
| Item entity expiry | `item_expire` (listen only: cannot cancel or extend). Gap |
| Item joins the world | no hook found: `make hook-find` "item join" gave nothing. Gap |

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
- GUI: a level slider at (44, 39), 45 px wide, values 1 to 30 (the slider sends `changeLevel`), a label "openblocks.gui.max_level" with the max level at (40, 25), a tank bar at (140, 30), 17 x 37, capacity `TANK_CAPACITY`. Tabs: input (blue, diamond pickaxe `field_151046_w`, `openblocks.gui.autoextract`), output (lightblue, the same item with fortune 1, `openblocks.gui.autoeject`), xp (green, bucket `field_151133_ar`, `openblocks.gui.autodrink`). Each tab has a six-face side selector.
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
- GUI backgrounds: the jar's own GUI texture files for the four machine screens (names not checked here); the sprinkler uses the stock container background.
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
- Faces: east right, west left, north back, south front, up top, down bottom (textures `paintcan_right/left/side/front/top/bottom`).
- Block entity `TileEntityPaintCan` (`DroppableTileEntity`): `color` and `amount` are `@StoreOnDrop` (names `color`, `amount`), so the item keeps them; `canUpdate` false.
- Right-click with a paint brush in the hand (server side, amount > 0): the brush takes the colour (`ItemPaintBrush.setColor`), its damage resets to 0, amount -1, sound `game.neutral.swim.splash` (0.1, 1.2). When amount reaches 0 the block drops a bucket (`field_151133_ar`, `bucket`) and is removed; the check runs on every right-click, so an empty can goes at the next click. Returns false (no GUI).
- Item `ItemPaintCan(Block)`: max stack 1, durability 30; damage shown = 30 - amount; tooltip `#RRGGBB`. Creative lists one stack per colour (16), each with amount 30. Its NBT: `color` (int), `amount` (int); `getColorFromStack` and `getAmountFromStack` read 0 if there is no tag.
- No crafting recipe in the Java (`Config.java`): made only by the mixer.

### paintmixer

- Block `BlockPaintMixer` (`OpenBlock`): material rock, FOUR_DIRECTIONS, bounds 0.125, 0.0, 0.125 to 0.875, 1.0, 0.875, not opaque, render mode `TESR_ONLY` (the block itself is drawn by the TE renderer).
- Block entity `TileEntityPaintMixer` (`DroppableTileEntity`, implements `IInventoryProvider`, `IHasGui`, `IInventoryCallback`, `IColorChanger`). Inventory of 6 slots (`TileEntityInventory`, name `paintmixer`, 6):
  - 0 `paint`: accepts a paint can with damage 0 (`PAINT_CAN.func_77969_a`), or a milk bucket (`MILK_BUCKET` = `field_151117_aB`, `milk_bucket`).
  - 1 `reserved`: accepts nothing (no entry in `ALLOWED_COLORS`).
  - 2 `dyeCyan`, 3 `dyeMagenta`, 4 `dyeYellow`, 5 `dyeBlack`: accept an item in the ore dictionary `dyeCyan` / `dyeMagenta` / `dyeYellow` / `dyeBlack` (`c:dyes/cyan` and so on, see Colours).
- Sync fields: `color` (default 0xFF0000, `SyncableInt`), `canColor` (default 0xFFFFFF), `progress` (0 to 300), `flags` (`hasPaint`), `lvlCyan`, `lvlMagenta`, `lvlYellow`, `lvlBlack` (`SyncableFloat`, `@StoreOnDrop` on the four levels and on `color`).
- Ink levels: each dye is 1.0 of its level. `checkAutoConsumption` (every tick, server): a level <= 1.0 takes one dye from its slot and adds 1.0, one dye per tick per colour.
- Mixing (`updateEntity`, server): when `logic` (`WorkerLogic`, progress 300) is working: if the paint slot is not a can or milk bucket, or `hasSufficientInk()` is false, the logic resets (progress lost, nothing consumed). Else `logic.update()` returns true at 300 ticks: `consumeInk()` takes the CYMK of `color` from the four levels, and the paint slot is overwritten with `ItemPaintCan.createStack(color, 30)`; `canColor` = `color`. The overwrite does not check the slot: see Hazards.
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
  - Hex text box (65, 90, 44 x 10), colour picker (10, 20), slider 0 to 255 (10, 75, 100 wide, the picker's tone), colour preview (10, 90, 45 x 10), palette picker (112, 25, 5-pixel cells, tooltips) with the 16 colours. Every control keeps the others in step.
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
- Breaking a block with it does nothing (`onBlockStartBreak` false).
- Creative: 1 plain brush plus one per colour (`createStackWithColor(rgb)`).
- Tooltip `#RRGGBB` when coloured.
- Crafting (`Config.java` 725-732): shaped `w  ` / ` s ` / `  s`, `w` wool (`field_150325_L`, any colour) and `s` `c:rods/wooden`; then 16 shapeless recipes: a brush of any damage (`template`, meta 32767) plus one dye (`dyeX` oredict, `c:dyes/x`) gives a brush of that colour.
- Settings: `paintBrushLoot` (default false, `Config.java` 323-324, 734-742): adds brushes of colour `0xFF0000`, `0x00FF00`, `0x0000FF` (weight 1, 1 to 2) to `dungeonChest`, `villageBlacksmith`, `bonusChest`, `mineshaftCorridor`.

### squeegee

- Item `ItemSqueegee`: default stack size (64), no metadata. `func_77648_a` on a block that is a `TileEntityCanvas`: sneak removes the paint from all six sides, else from the clicked side (`removePaint`), sound `openblocks:squeegee.use` (1.0, 1.0), returns true. Otherwise returns false (default behaviour).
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

- Item `ItemStencil`: `hasSubtypes` (`func_77627_a(true)`), creative tab `tabOpenBlocks`, one entry per pattern (15, damage = ordinal). Icon = the pattern's cover icon (`stencilcover_<name>`), falling back to the default icon when none (`firstNonNull`). The sub-type 0 icon is `stencilcover_full` (the registry texture name).
- Use on a block: if `isAllowedToReplace`, `BlockCanvas.replaceBlock`; then on a canvas: the pattern from damage (`Stencil.VALUES[damage]`, out of range returns false), `useStencil(side, stencil)`; if that returns true, the stack's count -1. Returns true when the block is a canvas (even when nothing changed), false otherwise.
- Crafting: none. The drawing table makes it, the canvas drops it, the loot below gives it.
- Settings: `stencilLoot` (default false, `Config.java` 320-321, 746-752): each of the 15 patterns, weight 1, 1 to 2, into `dungeonChest` and `mineshaftCorridor`.

### drawingtable

- Block `BlockDrawingTable` (`OpenBlock`): material wood (`field_151575_d`), FOUR_DIRECTIONS. Faces: up `drawingtable_top`, south (the front) `drawingtable_front`, the others the block's default icon (`field_149761_L`, not checked which texture).
- Block entity `TileEntityDrawingTable` (`OpenTileEntity`, `IHasGui`, `IInventoryProvider`, `IStencilCrafter`), `canUpdate` false. One slot (`drawingtable`, 1) that accepts an empty slot or an unprepared stencil (`MetasGeneric.unpreparedStencil`, base's material).
- RPC `craft(Stencil)` (from the GUI's Draw button): if slot 0 holds an unprepared stencil, the slot becomes `ItemStack(stencil, count of the unprepared stencil, pattern ordinal)`: the same count, the chosen pattern.
- Container `ContainerDrawingTable`: slot 0 `RestrictedSlot` at (80, 34); player inventory at y offset 90.
- GUI `GuiDrawingTable` (176 x 172, title `openblocks.gui.drawingtable`):
  - Left button (`GuiComponentIconButton`, 47, 32, 16 x 16, sheet icon 0, 82) and right button (108, 32, sheet icon 16, 82, mirrored): step the pattern index through the 15 patterns, wrapping at both ends.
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
| squeegee | `sss` / ` w ` / ` w ` | sponge (`field_150360_v`), `c:rods/wooden`; `c:slime_balls` only when there is no sponge |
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
- **Brush never breaks:** a brush that reaches 24 uses is reset to plain (colour removed, damage 0). Classic behaviour; keep (no crash, no dupe).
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
3. On squeegee, a canvas with several stencils: keep the original (only the top stencil drops) or drop all of them?
4. `PaintUtils.isAllowedToReplace` is used by the brush and the stencil: its Java is not in this part (the other pass or base).
5. The crafting-table tag for the drawing table (`craftingTableWood`) and the default block icon of the drawing table's other faces (`field_149761_L`): not checked.
6. Fill direction of the mixer's level and progress gauges: an OpenModsLib component, not read.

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

`openblocks.client.gui.GuiBigButton` (size 176 by 142, texture `openblocks.gui.bigbutton`) with `openblocks.common.container.ContainerBigButton`: one slot at (80, 23) (`addInventoryGrid(80, 23, 1)`), player inventory at y 60 (`addPlayerInventorySlots(60)`). The slot is the one inventory of `TileEntityInventory(this, "bigbutton", true, 1)`: `true` means the name `bigbutton` is a lang key (`isInvNameLocalized`), and the helper lets a player use it while within 8 blocks (squared distance 64) of the block entity. Breaking the block drops the slot's stack (OpenBlock). Its stack count, not its item, sets the hold time.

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

- Placement: `canPlaceBlockOnSide` = on top of a solid block; surface DOWN; rotation `TWO_DIRECTIONS`; `TESR_ONLY`.
- Shape: outline 0.1 to 0.9 in x and z, 0 to 0.4 high (`func_149719_a`). Collision box (`func_149668_a`): the whole top, 1 by 0.1 by 1 (y 0 to 0.1), so a mob walks onto it.
- Closing: `onEntityCollidedWithBlock` (`func_149670_a`) calls `TileEntityBearTrap.onEntityCollided`: an `EntityCreature` (mobs only; players and other entities pass) closes the trap if it is not locked, not shut already, and `tickSinceOpened > 15` (OPENING_ANIMATION_TIME). Closing records the mob's UUID in `trappedEntity`, sets `isShut`, plays `openblocks:beartrap.close` (volume 0.5, pitch 1.0) and notifies neighbours.
- Holding: every server tick the trapped mob (found by UUID; the cache is kept until the UUID changes) is put at (x + 0.5, y, z + 0.5) with `entity_teleport_to` and its velocity zeroed with `entity_set_velocity` (`immobilizeEntity`; the fall distance is zeroed too). If the mob is gone (dead, or not in the loaded entity list) the trap opens. The loaded-list scan runs only when the cache misses.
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
- Textures (jar, `assets/openblocks/textures/`): `models/bear_trap.png`, `models/target.png`, `models/village.png` (the ResourceLocations in the renderers); the big button's screen texture `openblocks.gui.bigbutton` (its file path is not checked).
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
- Ropeladder placement and break chains are unbounded in the original (only y). The port caps both at the world's bottom and a depth bound (rule 2).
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
- Cone: angle = `radians(angle - 90)`; apex = block centre (x + 0.5, y + 0.5, z + 0.5) minus `cos/sin(angle) * 1.1` horizontally; base centre = (x + 0.5, y + 0.5, z + 0.5) plus `cos/sin(angle) * fanRange`; axis = base minus apex.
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
- `canTeleportPlayer(world, x, y, z)`: the block is air or null: true. Else false unless `irregularBlocksArePassable` (default true), when the block's collision box height is below 0.7 (or null). The player's check covers `ceil(height)` blocks from y+1 upwards (height from the bounding box).
- XP cost (`checkXpCost`): when `elevatorXpDrainRatio` is non-zero and the player is not in creative: needed = `ceil(ratio * distance)` (distance = |feet y - target level|); if the player has less, no teleport; else take it. Default ratio is 0.0 (free).
- Teleport (`activate`): yaw set to the rotation's yaw when not NONE (EAST 90, NORTH 0, SOUTH 180, WEST -90); position: if `elevatorCenter` then (x + 0.5, level + 1.1, z + 0.5), else (current x, level + 1.1, current z).
- Sound: `openblocks:elevator.activate`, volume 1, pitch 1, at the player's position, heard by the players in range: `level_play_sound` (host, `LevelsBackendMut`, range 16 blocks as `ServerLevel.playSound(null, ...)`).
- The search and teleport are one pass: no recursion, no chained teleport, bounded by `elevatorTravelDistance`.

### elevator block rules (ElevatorBlockRules)
- Singleton `ElevatorBlockRules.instance`, registered on the event bus when either elevator is registered. Action enum: IGNORE, ABORT, INCREMENT (the config names are lowercase: `ignore`, `abort`, `increment`).
- Rules come from `dropblock.specialBlockRules` (`Config.elevatorRules`, empty by default): entries `modId:blockName:action`, or `id:<blockId>:action` in the original's older form. A bad entry is logged and skipped; an unknown action is an error for that entry; a missing block is a warning (skipped). Rules rebuild when that config key changes (`onReconfig`).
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
- `irregularBlocksArePassable` true: blocks with a custom box below 0.7 high are passable.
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
- Redstone (`onNeighbourChanged` -> `setRedstoneSignal(level.hasNeighborSignal)`): on a rising edge (`redstoneSignal` true) it sets `activated` (`SyncableBoolean`), `redstoneAnimTimer = 5`, syncs, and calls `triggerBreakBlock`. That sends block event 3 with 0 (`func_145842_c`), which calls `breakBlock`. Each tick (`func_145845_h`, server side only) while activated: the timer counts down, and at 0 it clears `activated` and syncs. The piston sound `tile.piston.in` plays on every trigger (volume 0.5, pitch 0.6 + random * 0.15), even when nothing breaks.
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
- `placeBlock(slotId)` (server only): target = `getOrientation().up()` cell. If the target cell is loaded and holds a block that is not air and not `isReplaceable`, it returns and the item stays. Otherwise a fake player stands 2 cells from the target in the same direction (`target + 2 * dir`) and uses the stack on the target (`UseItemAction` with the hit at the target's centre + 0.5 and the face `direction.getOpposite()`). The returned stack replaces the slot (`inventory.setInventorySlotContents(slotId, result)`), so a bucket empties and a block item shrinks, and it may be null.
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
- `func_70071_h_` (the tick): the stack's `onEntityItemUpdate(this)` runs first; if it returns true the tick stops there (`ItemStack` item hook). Otherwise: the superclass tick; pickup delay counts down (`field_145804_b`); gravity `motionY -= 0.04`; collision move; the block at the feet is checked when its cell changed or every 25 ticks; if it is the water material (`field_151586_h`, water; `field_151587_i` is lava), motionY = 0.2, random sideways motion up to 0.2 each way, a `random.fizz` sound.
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
- Cannon speed cap (computed from `calculateTrajectory`): the velocity is d times (-20 / n) with n = 20 s, so the speed is |d| / s, where d = (origin - target) + (0, -a(s), 0) and a(s) = 0.02 s^2 + 0.002 s (acc at s = 75 is 112.65; at s = 20 it is 8.04). The distance of the target from the cannon is at most 128 (the cursor's cap, decision 4), and the lob scale s is at least 20. Where the target is above, the scale grows with the height (4 per block) and the speed falls (3.21 at most, s = 75). Where it is below, the acceleration opposes the fall and the largest case is the floor s = 20 with the target 128 blocks straight below: (128 - 8.04) / 20 = 5.998, about 6.0. Port cap: speed at most 6.0 blocks a tick. The port's `setTarget` also refuses a target more than 128 blocks from the cannon, so no caller can ask for more. The reach of the player to the cannon: not checked; the 128 is measured from the cannon in the port.
- Machines act only on a rising edge, one item or one block per edge (the placer's bucket gives one fluid per edge).
- Projectile landing: the original creates the item entity, then removes the projectile, then adds the item, all in one tick (lines 103-109). The port keeps that order in one tick, so no tick holds both; a contract scenario checks one item after the landing.
- Merge: `searchForOtherItemsNearby` merges every item within 0.5 horizontally; a dense pile of projectiles is bounded (the merge removes the other entity). Keep it bounded per tick (anti-crash cap, policy 2): not checked how many items the original merges per tick.
- Cannon fire rate is bounded by the 20-tick timer; no loop.
- Block placer returns the use result into the slot; an item that is not consumed by the use is kept. No dupe.
- A whole stack leaves a neighbour per shot (`removeFromFirstNonEmptySlot` takes the whole stack): the projectile carries up to a full stack. Anti-crash: the merge cap above keeps piles bounded.

## Open questions

- Cannon trigger RPC: no RPC hook in the engine; the port uses particles and a block entity sync. Confirm in the contract.
- Cannon reach: the player's reach to the cannon is not checked; the port measures the 128 cap from the cannon.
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

- Display names (en_us): Tank, Tank (filled: "%s filled tank" with the fluid name, from `ItemTankBlock.func_77653_i` key `<unlocalized>.filled.name`), XP Drain, XP Shower, Bucket of Liquid XP (the bucket's display name is not in Java here; `MetaGeneric("xpbucket")`'s name is set by the lang file), XP Juice (fluid name `fluid_type.openblocks.xpjuice`), XP Orb (no fly).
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
- Pick block (middle click) and harvest: a filled tank gives an item whose NBT `tank` holds the fluid (`getItemNBT`); an empty tank gives a plain tank item. `suppressNormalHarvestDrops` true, so the drop is always the one item.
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
- Its tick (`func_70071_h_`) is the vanilla physics without the player search: it runs the base entity update (`super.func_70030_z`, fire and water handling), then `vy -= 0.03`; in lava (Material lava, field_151587_i) it rises at vy 0.2 with random sideways speed and a "random.fizz" sound; it moves and collides; air drag 0.98 per tick, ground drag `blockUnder.slipperiness x 0.98` on the horizontal axes, vy x 0.98; on the ground vy x -0.9 (a bounce). It never sets a follow target, so it does not fly to players.
- Age: the orb's age counter increases each tick; it despawns at 6000 ticks (`func_70106_y`).
- Ported: the no-fly is the port's `xp_orb_targeting` (`following` set to none, so no player is followed). A vanilla orb that is not this type still follows players.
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
