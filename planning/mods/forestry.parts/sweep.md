# Forestry sweep: registrations not written up by any slice

Compared: the registrations in assets/decompiled/forestry_1.7.10-4.2.16.64 (NEW) with the merged outline
planning/mods/forestry.features.json. Counts are registrations; "outlined" means the merged outline holds the family
(checked by family, not id by id, for the four slices core_blocks, core_items, old_farms and mail).

| kind | registered | outlined | missing |
| --- | --- | --- | --- |
| block registry fields (BlockRegistry* x8) | 33 | 33 | 0 |
| fluid blocks (PluginFluids) | 10 | 10 | 0 |
| item registry fields (ItemRegistry* x9, fluid containers generated) | 90 | 90 | 0 |
| tile entities (plugin registrations) | 18 | 18 | 0 (machine tiles via MachineDefinition: families covered, count unread) |
| entities | 1 | 1 | 0 |
| multiblocks | 1 | 1 | 0 |
| recipe handlers (NEI) | 4 classes | 0 | 1 (nei_integration, out of scope) |
| world generators | 1 registration plus tree and village classes | 3 features | 0 |
| villagers (ids 80, 81; trade and creation handlers) | 2 ids | 3 features | 0 |
| dungeon loot | 2 methods, 21 entries | 0 | 1 (dungeon_loot) |
| fuel handlers | 1 burn-time event and handler | 0 | 1 (fuel_burn_time) |
| commands | 13 classes in 12 files, plus RootCommand | 0 | 9 (command_*) |
| packets | 46 classes | 0 | 1 (network_packets) |
| key bindings | 0 | 0 | 0 |
| achievements and statistics | 0 | 0 | 0 |
| config options | Config flags (about 30) and plugin categories | 0 | 2 (config_common, config_plugins) |
| Forge event handlers | 10 EVENT_BUS.register sites | 0 | 1 (forge_event_handlers) |
| IMC message handlers | 2 | 0 | 1 (imc_messages) |
| plugins (ForestryPlugin) | 31 (11 core, 20 compat) | 11 | 0 (20 compat out of scope) |

Not read: the MachineDefinition tile list, the command bodies (their attributes come from class names), the IMC
message keys, the config defaults of the backpacks and treekeeping categories, and FuelManager's engine tables
(covered by the engine and process features already in the outline).

### Sweep: dungeon loot
- PluginApiculture.registerDungeonLoot: dungeonChest gets one steadfast drone, count 1 to 1, weight 5 when
  Config.dungeonLootRare else 10. naturalistChest gets 9 entries: lit white candle (7-12, w12), scoop (1, w8),
  propolis (2-4, w6), honey comb (4-12, w7), frozen comb (2-10, w7), silky comb (1-6, w7), forest princess (1, w5),
  common drone (1-2, w8), meadows princess (1, w5).
- PluginArboriculture.registerDungeonLoot: naturalistChest gets grafter (w8), 5 saplings (Oak, Spruce, Birch 2-3 w6;
  Larch, Lime 1-2 w4) and, when apiculture is enabled, 5 pollen (Oak, Spruce, Birch 2-3 w4; Larch, Lime 1-2 w3).

### Sweep: fuel burn time
- PluginArboriculture.fuelBurnTimeEvent: a fireproof wood block (IWoodTyped.isFireproof) gets burnTime 0 and the result
  DENY; a wood slab (blocks.slabs) gets burnTime 150 and DENY. Other fuels are untouched.

### Sweep: config options
- Config (forestry/core/config): public flags read at start-up, with defaults: dungeonLootRare false, generateApatiteOre
  true, generateCopperOre true, generateTinOre true, generateBeehivesAmount 1.0, enableVillagers true, doRetrogen false,
  forceRetrogen false, enableBackpackResupply true, craftingStampsEnabled true, farmSize 2, squareFarms false,
  mailAlertEnabled true (position LEFT, TOP), guiTabSpeed 8, enableHints true, enableEnergyStat true,
  pollinateVanillaTrees true, researchMutationBoostMultiplier 1.5, maxResearchMutationBoostPercent 5.0,
  clearInvalidChromosomes false, enablePermissions true, enableParticleFX true. Private: craftingBronzeEnabled true,
  enableExUtilEnderLily true, enableMagicalCropsSupport true.
- Disabled sets: structures, fluids (by tag), blocks (by tag). isStructureEnabled, isFluidEnabled, isBlockEnabled
  return false for a listed id.
- Plugin categories: apiculture (beekeepingMode NORMAL, secondPrincessChance 0.0, ticksPerBeeWorkCycle 550,
  fancyRenderedBees false), backpacks (PluginStorage.CONFIG_CATEGORY), arboriculture treekeepingMode NORMAL.

### Sweep: commands
- RootCommand "forestry", alias "for", children in a sorted set (addChildCommand), help via printHelp.
- Children: CommandPlugins (+ CommandPluginsInfo), CommandMode (+ CommandModeInfo, CommandModeSet),
  CommandSaveStats, CommandVersion, CommandBee (+ CommandBeeGive), CommandTree (+ CommandTreeSpawn),
  CommandButterfly, CommandMail. CommandHelpers is a helper, not a command.

### Sweep: network packets and events
- 46 packet classes in six registries: core 29 (3 dummies), apiculture 7, arboriculture 1, factory 3, mail 6. The
  engine syncs GUIs and tiles; no packet ids are ported.
- Forge events: PluginApiculture.textureHook; PluginFluids.getTextureHook and getFillBucketHook; PluginArboriculture.
  fuelBurnTimeEvent (ticket sweep-dungeon-fuel); ProxyCommon tick handler; Forestry's MultiblockEventHandler; the
  world-gen, particle and tool handlers.
- IMC: PluginApiculture.processIMCMessage and PluginArboriculture.processIMCMessage (species and trees from other mods).

### Sweep: NEI integration
- forestry/core/recipes/nei: NEIIntegrationConfig, RecipeHandlerBase, SetRecipeCommandHandler, IRecipeHandlerBase. A
  client-only recipe viewer, out of scope. The factory recipe managers are covered by their own features.

### Sweep: art woods
- Source: blocks/wood/bark.<w>.png, heart.<w>.png, planks.<w>.png. Covers each wood's log, planks, slab, stairs, fence
  and their fireproof variants. Zebrawood has a heart and planks picture but no bark: flagged. No layers, tint or animation.

### Sweep: art leaves and saplings
- Source: blocks/leaves (plain, fancy, changed per family; fruits.*), blocks/germlings (sapling.tree<X>, pollen.0/1),
  blocks/pods (dates, papaya), items/fruits. Germling names differ from the wood ids (treeGigant, treeSequioa,
  treeMahogony, treeSipiri, treeRubber): map by the Java name.

### Sweep: art hives and bee items
- Source: blocks/beehives (beehive.1..8 side and top), items/bees (gene items; folder listing needed), items/beealyzer,
  imprinter, scoop, frame* (untreated, impregnated, proven), cart.apiary, cart.beehouse, apiarist armour (items/apiarist_armor
  1 and 2, apiaristBoots, apiaristChest, apiaristHelmet, apiaristLegs), entity/bees for the models.

### Sweep: art combs and other bee products
- Source: items/beeCombs.0 and .1 (sheets, one cell per comb), propolis.0 (sticky, pulsating, silky by cell),
  pollen.0/1, honeyDrop.0/1 (two frames, no .mcmeta), honeydew, royalJelly, waxCast, beeswax, refractoryWax, honeyPot,
  honeyedSlice, ambrosia.

### Sweep: art machines
- Source: blocks/<machine>.0, <machine>_base, <machine>_tank_product_empty and _resource_empty, machine_tank_low/medium/high/
  maximum (tank fill on top), analyzer_*, rainmaker_* (columns 0-7, blades 1/2), apiary.N, beehouse.N, alveary.* (per part and
  on/off pairs), apiaristchest, arbchest, lepichest, escritoire, worktable.0-4. Layered: base under the face, tank over it.

### Sweep: art engines
- Source: blocks/engine_bronze, engine_copper, engine_tin (base, extension, piston), engine_clock (clockwork), engine_trunk
  low/medium/high/higher/highest, enginebronze.0, enginecopper.0, enginetin.0, engineclockwork.0, generator.0, generator_base,
  generator tank overlays. Layered: base + piston + extension.

### Sweep: art farm blocks and brick textures
- Source: blocks/farm/{band,control,gears,hatch,plain,reverse,top,valve}.png (8) and blocks/block_0_14, block_12_13, block_12_14,
  block_12_15, block_13_14, block_13_15 (6). The brief said 11 brick textures; NEW has 14 files. Band is layered over plain.

### Sweep: art soils
- Source: blocks/soil/humus.png, bog.png, peat.png. One file per soil.

### Sweep: art ores
- Source: blocks/ores/{apatite,tin,copper}.png and blocks/storage/{apatite,bronze,copper,tin}.png. Copper is vanilla in 26.4.1: not mapped.

### Sweep: art fluids and containers
- Source: blocks/liquid/*_still.png (bioethanol, biomass, for.honey, glass, ice, juice, mead, seedoil, short.mead have .mcmeta:
  animated; milk does not), items/liquids/{bucket,can,capsule,glass,jar,refractory}.{bottle,contents}.png (contents tinted
  over the bottle), items/bucketBiofuel.png, bucketBiomass.png, vialCatalyst.png.

### Sweep: art core items and tubes
- Source: items/ (see the id list: casings, gears, ingots, tools, dusts, wood pulp, sheets). thermionicTubes.0/1 and
  chipsets.0/1 are sheets. research_note has no picture: flagged. ingot_copper is vanilla: not mapped.

### Sweep: art crates
- Source: items/crate.png and crate-filled.png only. Each crated_<x> id has no picture of its own: flagged. The 1.4.7 sheet
  is direwolf20/gfx/forestry/items/crated.png.

### Sweep: art backpacks
- Source: items/backpacks/{t1,t2}.{cloth,outline}.png (cloth tinted, outline over it), locked, neutral, receive, resupply
  status icons; gui/backpack.png, backpackT2.png.

### Sweep: art mail
- Source: items/mail/carrier.player, carrier.trader, letter.0/1/2 x {fresh, opened, stamped, emptied}; items/stamps.0/1
  (one cell per stamp), catalogue.png; blocks/mailbox, philatelist, tradestation (meta sides 0-4, 7).

### Sweep: art butterflies and entities
- Source: entity/butterflies (lep* 31 species, moth* 3), entity/bees (5 models), entity/beekeeper.png, lumberjack.png;
  items/caterpillar.body.png and body2 (both with .mcmeta: animated), items/flutterlyzer.png.

### Sweep: art GUI pictures
- Source: gui/*.png (41 files). Map each texture to the GUI class that draws it. No NEW picture for the rainmaker, clockwork
  engine, lepidopterist chest or arboriculture chest GUI: the 1.4.7 gfx set is the fallback. atlas.png and buttons.png are sheets.

### Sweep: art 1.4.7 planters and harvesters
- Source: direwolf20/gfx/forestry/blocks (arboretum, plantation, farm, mushroomfarm, netherfarm, peatbog, pumpkinfarm,
  forester sheets; pipes.png for the propolis pipe), items/germlings.png, gui (farm, arboretum, forester, mushroomfarm,
  netherfarm, peatbog, plantation, pumpkinfarm). 1.4.7-only: NEW has no planter or harvester pictures.
