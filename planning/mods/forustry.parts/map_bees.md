# Forustry map: apiculture and lepidopterology

Sources: NEW = forestry_1.7.10-4.2.16.64 (wins where both versions share a feature). OLD = forustry (Direwolf20 build, version not read from the archive; it has no butterflies). Read-only decompiles; every number below comes from Java read in these passes unless marked "not found".

## Systems

### BlockRegistryApiculture
`forustry\apiculture\blocks\BlockRegistryApiculture.java:9-25`. Registers apiculture (BlockApiculture, metas APIARY 0 and BEEHOUSE 2; APIARIST_CHEST_LEGACY 1 is legacy), apicultureChest (BlockBase), beehives (BlockBeehives, 8 hive metas), candle (BlockCandle), stump (BlockStump), alveary (BlockAlveary, 8 Type values).

### ItemRegistryApiculture
`forustry\apiculture\items\ItemRegistryApiculture.java:11-62`. 23 registrations: beeQueenGE, beeDroneGE, beePrincessGE, beeLarvaeGE (ItemBeeGE), habitatLocator, beealyzer, imprinter, minecartBeehouse, frameUntreated/Impregnated/Proven, honeyDrop, pollenCluster, propolis, honeydew, royalJelly, waxCast, beeComb (17 comb metas), apiaristHat/Chest/Legs/Boots, scoop.

### PluginApiculture
`forustry\plugins\PluginApiculture.java:115-815`. Owns items/blocks/hiveRegistry statics. registerRecipes 369-638; registerBeehiveDrops 640-669; registerDungeonLoot 671-695; createHives 697-705. Module gates: FACTORY (squeezer, carpenter, centrifuge, fermenter, still recipes), FOOD (honeyed slice, honey pot, ambrosia).

### BeeDefinition (species)
`forustry\apiculture\genetics\BeeDefinition.java:29-928`. Enum of 44 species. Each constant sets products, alleles and mutations; initBees() runs init() for all, then registerMutations() for all. Species uid is `forustry.species<Name>`, binomial from the constructor.

### BeeBranchDefinition, Bee, BeeGenome, BeeHelper, BeeFactory, BeeMutation, Mutation, BeeVariation / RainResist, BreedingManager
`forustry\apiculture\genetics\`. Genetics core. RainResist (BeeVariation) gives a rain-resistant copy used by the forest hive drops and the dungeon-free naturalist chest. Mutation classes: Mutation, MutationReqRes, MutationTimeLimited (date range), MutationEMC.

### HiveDescription, HiveDrop, HiveRegistry (hive generation)
`forustry\apiculture\worldgen\HiveDescription.java:21-98`, `genetics\HiveDrop.java:13-59`. Seven hive kinds (FOREST meta 1, MEADOWS 2, DESERT 3, JUNGLE 4, END 5, SNOW 6, SWAMP 7) with genChance FOREST 3.0, MEADOWS 1.0, DESERT 1.0, JUNGLE 4.0, END 4.0, SNOW 2.0, SWAMP 2.0. Bees: FOREST, MEADOWS, MODEST (DESERT), TROPICAL (JUNGLE), ENDED, WINTRY, MARSHY. Ground blocks: FOREST and JUNGLE tree (HiveGenHelper.tree()); MEADOWS dirt, grass; DESERT dirt, grass, sand, sandstone; END end_stone (END-type biomes only); SNOW dirt, grass, snow (postGen places snow_layer above); SWAMP dirt, grass. Non-hellish biomes for all. HiveGen (base, canReplace 10-14), HiveGenGround (isValidLocation 19-22, getYForHive 25-33) and HiveGenHelper implement placement; IHiveGen and IHiveGenHelper are the API. HiveDescriptionSwarmer (16-65) is the swarm hive (bees list; its meta not read). Drops (PluginApiculture.registerBeehiveDrops 640-669): see Bee recipes. NEW village: ComponentVillageBeeHouse (extends House1, 44-328); its internals not read. OLD has WorldGenHive and ComponentVillageBeeHut (OLD only, not read).

### Alveary (multiblock)
`forustry\apiculture\multiblock\`: AlvearyController (38 methods), AlvearyMultiblockSizeLimits, MultiblockLogicAlveary, TileAlveary base. Parts: TileAlvearyPlain, TileAlvearySwarmer, TileAlvearyFan and TileAlvearyHeater (both extend TileAlvearyClimatiser), TileAlvearyHygroregulator, TileAlvearyStabiliser (BeeModifier), TileAlvearySieve (BeeListener, AlvearySieveBeeListener). Inventories InventoryAlvearySieve, InventorySwarmer, InventoryHygroregulator. Gui: GuiAlveary, GuiAlvearySwarmer, GuiAlvearySieve, GuiAlvearyHygroregulator.

### TileApiary and TileBeehouse (apiary, bee house)
`forustry\apiculture\tiles\TileApiary.java:26-82`, `TileBeehouse.java:14-50`, base `TileBeeHousingBase.java:23-150`. Logic in BeekeepingLogic.java:39-437 (tick cycle PluginApiculture.ticksPerBeeWorkCycle = 550, PollenHandler, QueenCanWorkCache).

### BeekeepingLogic, BeekeepingMode, HasFlowersCache, FlowerRegistry
`forustry\apiculture\BeekeepingLogic.java:39-437`, `genetics\BeekeepingMode.java:15-131` (modes EASY 2.0 and NORMAL 1.0 speed in OLD; NEW mode list read from PluginApiculture config, beekeepingMode default NORMAL), `flowers\FlowerRegistry.java:42-291`.

### Bee effects
`forustry\apiculture\genetics\alleles\`: AlleleEffect base (IAlleleBeeEffect), AlleleEffectThrottled base, and 14 throttled effects: Aggressive, Creeper, Exploration, Fertile, Fungification, Glacial, Heroic, Ignition, Misanthrope, Potion, Radioactive, Repulsion, Resurrection, Snowing. OLD also has AlleleEffectMiasmic (not in NEW) and AlleleEffectNone.

### Beealyzer (analyzer)
`forustry\apiculture\items\ItemBeealyzer.java:11-27`, `inventory\ItemInventoryBeealyzer.java:11-20`, `gui\GuiBeealyzer.java:23-240`, OLD has ContainerBeealyzer and GuiBeealyzer (32-498). Recipe in the apiculture registry.

### Imprinter, HabitatLocatorLogic, ItemHiveFrame, ItemHoneycomb, EnumHoneyComb, EnumPropolis, EnumPollenCluster
`forustry\apiculture\items\`. ItemImprinter 31-192 (ItemInventoryImprinter), HabitatLocatorLogic 20-156, ItemHiveFrame 13-51 (HiveFrameBeeModifier), ItemHoneycomb 13-68, EnumHoneyComb 6-44 (17 values with colours and secret flag), EnumPropolis 7-46 (4 values, PULSATING secret), EnumPollenCluster 7-40 (2 values).

### ItemBeeGE, ItemMinecartBeehouse, ItemScoop
`forustry\apiculture\items\`. Gene-embedded bee items (queen, drone, princess, larvae), beehouse and apiary minecarts (EntityMinecartBeehouse, EntityMinecartApiary).

### Bee entity
`forustry\apiculture\entities\EntityBee.java:15-73`, RenderBeeEntity, ModelBee, EntityFXBee, RenderBeeItem.

### Apiarist armour
ItemArmorApiarist (registered in ItemRegistryApiculture). Set and recipes in PluginApiculture.registerRecipes.

### Commands and triggers
CommandBee, CommandBeeGive, BeeModeHelper, BeeStatsSaveHelper; ApicultureTriggers, TriggerNoFrames.

### Packets
PacketRegistryApiculture 14-22 (registerPackets); PacketBeeLogicActive, PacketBeeLogicActiveEntity, PacketBeeLogicEntityRequest, PacketCandleUpdate.

### Lepidopterology plugin
`forustry\plugins\PluginLepidopterology.java:42-142`. Config: spawnConstraint 100, entityConstraint 1000, allowPollination true. registerRecipes 105-137.

### BlockRegistryLepidopterology, BlockLepidopterology
`forustry\lepidopterology\blocks\`. One block (lepidopterology, LEPICHEST meta 0 "Lepidopterist's Chest", TileLepidopteristChest).

### ItemRegistryLepidopterology
`forustry\lepidopterology\items\ItemRegistryLepidopterology.java:6-11`. Four registrations: flutterlyzer (ItemFlutterlyzer), butterflyGE, serumGE, caterpillarGE (ItemButterflyGE for EnumFlutterType BUTTERFLY, SERUM, CATERPILLAR).

### ButterflyDefinition, MothDefinition, ButterflyBranchDefinition (species)
`forustry\lepidopterology\genetics\ButterflyDefinition.java:20-344` (31 butterflies, uid `lepi<Name>`), `MothDefinition.java:18-97` (3 moths, uid `moth<Name>`). Both build species with ButterflyManager.butterflyFactory and register templates with butterflyRoot.

### Butterfly genetics
Butterfly.java:37-279, ButterflyGenome.java:22-116, ButterflyHelper.java:31-218, AlleleButterflySpecies.java:23-169, AlleleButterflyEffect.java:10-36 (None subclass), EnumButterflyChromosome.java:14-50, LepidopteristTracker.java:11-35. Butterfly mutations: none registered in NEW (see Butterfly species).

### Butterfly entity and AI
`forustry\lepidopterology\entities\`: EntityButterfly.java:44-441 (44 methods), EnumButterflyState, AIButterflyBase, AIButterflyFlee, AIButterflyInteract, AIButterflyMate, AIButterflyMovement, AIButterflyPollinate, AIButterflyRest, AIButterflyRise, AIButterflyWander. Render: ModelButterfly, RenderButterflyEntity, RenderButterflyItem.

### Butterfly spawning, nursery, recipes, gui
ButterflySpawner.java:12-52 (ILeafTickHandler), TileLeaves (arboriculture, implements IButterflyNursery), MatingRecipe.java:11-62 (IRecipe, crafting), GuiFlutterlyzer.java:23-261, CommandButterfly, CommandButterflyKill.

### Proxies
ProxyApiculture (ClientProxyApiculture, ProxyApicultureClient), ProxyLepidopterology (client subclass). Gate: SidedProxy.

## Complete registry (apiculture and lepidopterology)

Blocks registered: 7 (6 in BlockRegistryApiculture + 1 in BlockRegistryLepidopterology). Block entries outlined: 22 (apiary, bee house, apiarist chest, 8 beehives, candle as one block with 4 states unlit/lit x plain/dyed, candle stump, lepidopterist chest, 8 alveary parts as blocks with BlockAlveary meta 0-7).

Items registered: 27 (23 apiculture + 4 lepidopterology). Item variants outlined: 50 (in items), counting 17 comb metas, 3 honey drop overlays, 4 propolis overlays, 2 pollen overlays, 2 minecarts, 3 frames, 4 bee GE types, 4 armour pieces.

Not in the NEW registry but in OLD: biomeFinder (renamed to habitatLocator), apiaristBag and lepidopteristBag are in lang only.

## Bee species

Source: BeeDefinition.java constants (NEW). Dominant and products from setSpeciesProperties; alleles from setAlleles.

| id | dominant | branch | binomial | products (chance) | key alleles |
|---|---|---|---|---|---|
| forest | yes | HONEY | nigrocincta | honey comb 0.3 | flowering slower, fertility high |
| meadows | yes | HONEY | florea | honey comb 0.3 | flowering slower |
| common | yes | HONEY | cerana | honey comb 0.35 | speed slower |
| cultivated | yes | HONEY | mellifera | honey comb 0.4 | speed fast, lifespan shortest |
| noble | no | NOBLE | nobilis | dripping comb 0.2 | speed slower, lifespan short, flowering slow |
| majestic | yes | NOBLE | regalis | dripping comb 0.3 | speed normal, lifespan shortened, fertility max |
| imperial | no | NOBLE | imperatorius | dripping comb 0.2, royal jelly 0.15, glint | speed slower, lifespan normal, effect beatific |
| diligent | no | INDUSTRIOUS | sedulus | stringy comb 0.2 | speed slower, lifespan short, flowering slow |
| unweary | yes | INDUSTRIOUS | assiduus | stringy comb 0.3 | speed normal, lifespan shortened |
| industrious | no | INDUSTRIOUS | industria | stringy comb 0.2, pollen normal 0.15, glint | speed slower, lifespan normal, flowering fast |
| steadfast | no | HEROIC | legio | cocoa comb 0.2, glint | speed slower, lifespan normal, nocturnal, cave dwelling |
| valiant | yes | HEROIC | centurio | cocoa comb 0.3, specialty minecraft:sugar 0.15 | speed slow, lifespan long, nocturnal, cave |
| heroic | no | HEROIC | kraphti | cocoa comb 0.4, glint | speed slow, lifespan long, nocturnal, cave, effect heroic |
| sinister | no | INFERNAL | caecus | simmering comb 0.45; hellish temp, arid | speed slower, lifespan normal, effect aggressive |
| fiendish | yes | INFERNAL | diabolus | simmering comb 0.55, ash 0.15; hellish, arid | speed normal, lifespan long, effect aggressive |
| demonic | no | INFERNAL | draco | simmering comb 0.45, minecraft:glowstone_dust 0.15, glint; hellish, arid | speed slower, lifespan longer, effect ignition |
| modest | no | AUSTERE | modicus | parched comb 0.2; hot, arid | speed slower, lifespan short |
| frugal | yes | AUSTERE | permodestus | parched comb 0.3; hot, arid | speed normal, lifespan long |
| austere | no | AUSTERE | correpere | parched comb 0.2, specialty powdery comb 0.5, glint; hot, arid | speed slowest, lifespan longer, tolerance down 2, effect creeper |
| tropical | no | TROPICAL | mendelia | silky comb 0.2; warm, damp | speed slower, lifespan short |
| exotic | yes | TROPICAL | darwini | silky comb 0.3; warm, damp | speed normal, lifespan long |
| edenic | no | TROPICAL | humboldti | silky comb 0.2, glint; warm, damp | speed slowest, lifespan longer, tolerance both 2, effect exploration |
| ended | no | END | notchi | mysterious comb 0.3; cold | none |
| spectral | yes | END | idolum | mysterious comb 0.5; cold | effect reanimation |
| phantasmal | no | END | lemur | mysterious comb 0.4, glint; cold | speed slowest, lifespan longest, effect resurrection |
| wintry | no | FROZEN | brumalis | frozen comb 0.3; icy | speed slower, lifespan short, fertility max |
| icy | yes | FROZEN | coagulis | frozen comb 0.2, ice shard 0.2; icy | speed slow, lifespan short |
| glacial | no | FROZEN | glacialis | frozen comb 0.2, ice shard 0.4, glint; icy | speed slower, lifespan short |
| vindictive | no | VENGEFUL | ultio | irradiated comb 0.25, not counted | speed slower, lifespan normal |
| vengeful | no | VENGEFUL | punire | irradiated comb 0.4, not counted | speed normal, lifespan longer |
| avenging | no | VENGEFUL | hostimentum | irradiated comb 0.4, glint, not counted | speed slowest, lifespan longest |
| leporine | no | FESTIVE | lepus | silky comb 0.3, minecraft:egg 0.1, glint, not counted | effect festive easter |
| merry | no | FESTIVE | feliciter | frozen comb 0.3, ice shard 0.2, glint, not counted; icy | nocturnal, effect snowing |
| tipsy | no | FESTIVE | ebrius | frozen comb 0.3, ice shard 0.2, glint, not counted; icy | nocturnal, effect drunkard |
| tricky | no | FESTIVE | libita | honey comb 0.4, minecraft:cookie 0.15, specialties minecraft:skeleton_skull (meta 0), minecraft:zombie_head (meta 2), minecraft:player_head (meta 3), minecraft:creeper_head (meta 4), 0.02 each, glint, not counted | nocturnal, tolerant flyer, flower gourd |
| rural | no | AGRARIAN | rustico | wheaten comb 0.2 | none |
| farmerly | yes | AGRARIAN | arator | wheaten comb 0.27 | speed slow, territory large |
| agrarian | yes | AGRARIAN | arator | wheaten comb 0.35, glint | speed slow, humidity tolerance both 2, effect fertile, territory large |
| marshy | yes | BOGGY | adorasti | mossy comb 0.3; damp | none |
| miry | yes | BOGGY | humidium | mossy comb 0.36; damp | fertility max, tolerant flyer, nocturnal |
| boggy | yes | BOGGY | paluster | mossy comb 0.39, peat 0.08; damp | tolerant flyer, nocturnal, effect mycophilic, territory larger |
| monastic | no | MONASTIC | monachus | wheaten comb 0.3, specialty mellow comb 0.1; jubilance hermit | none |
| secluded | yes | MONASTIC | contractus | specialty mellow comb 0.2; jubilance hermit | flowering fastest |
| hermitic | no | MONASTIC | anachoreta | specialty mellow comb 0.2, glint; jubilance hermit | flowering fastest, effect repulsion |

Notes: 44 species in NEW. Farmerly and agrarian share the binomial "arator" in the Java (duplicate, flagged). Products are from addProduct / addSpecialty; "glint" is setHasEffect; "not counted" is setIsNotCounted; secret species are those not in overworldHiveBees (set in init()).

OLD-only species (old BeeTemplates): reddened, darkened, omega (templates only; their species constants were not read). Ender is "ended" in NEW (same species, lang "Ender").

## Bee mutations

Source: BeeDefinition.registerMutations (NEW). Result is the enclosing species; parents are listed in the order the Java passes them. Chance is the last argument.

| result | parents | chance | condition |
|---|---|---|---|
| common | each pair of forest, meadows, modest, tropical, wintry, marshy (15 pairs) | 15 | none |
| cultivated | common + forest / meadows / modest / tropical / wintry / marshy (6) | 12 | none |
| noble | common + cultivated | 10 | none |
| majestic | noble + cultivated | 8 | none |
| imperial | noble + majestic | 8 | none |
| diligent | common + cultivated | 10 | none |
| unweary | diligent + cultivated | 8 | none |
| industrious | diligent + unweary | 8 | none |
| heroic | steadfast + valiant | 6 | biome type FOREST |
| sinister | cultivated + modest | 60 | biome NETHER |
| sinister | cultivated + tropical | 60 | biome NETHER |
| fiendish | sinister + cultivated | 40 | biome NETHER |
| fiendish | sinister + modest | 40 | biome NETHER |
| fiendish | sinister + tropical | 40 | biome NETHER |
| demonic | sinister + fiendish | 25 | biome NETHER |
| frugal | modest + sinister | 16 | temperature HOT to HELLISH, humidity ARID |
| frugal | modest + fiendish | 10 | temperature HOT to HELLISH, humidity ARID |
| austere | modest + frugal | 8 | temperature HOT to HELLISH, humidity ARID |
| exotic | austere + tropical | 12 | none |
| edenic | exotic + tropical | 8 | none |
| spectral | hermitic + ended | 4 | none |
| phantasmal | spectral + ended | 2 | none |
| icy | industrious + wintry | 12 | temperature ICY to COLD |
| glacial | icy + wintry | 8 | temperature ICY to COLD |
| vindictive | monastic + demonic | 4 | secret |
| vengeful | demonic + vindictive | 8 | secret |
| vengeful | monastic + vindictive | 8 | secret |
| avenging | vengeful + vindictive | 4 | none |
| leporine | meadows + forest | 10 | date 29 Mar to 15 Apr, secret |
| merry | wintry + forest | 10 | date 21 Dec to 27 Dec, secret |
| tipsy | wintry + meadows | 10 | date 27 Dec to 2 Jan, secret |
| tricky | sinister + common | 10 | date 15 Oct to 3 Nov, secret |
| rural | meadows + diligent | 12 | biome type PLAINS |
| farmerly | rural + unweary | 10 | biome type PLAINS |
| agrarian | farmerly + industrious | 6 | biome type PLAINS |
| miry | marshy + noble | 15 | temperature WARM, humidity DAMP |
| boggy | marshy + miry | 9 | temperature WARM, humidity DAMP |
| secluded | monastic + austere | 12 | none |
| hermitic | monastic + secluded | 8 | none |

Total: 58 mutations in NEW. Date ranges are the restrictDateRange arguments as written.

OLD-only mutation facts (createMutations, OLD): OLD has vindictive at chance 99 (five parent pairs, all secret) where NEW has chance 4; OLD's frugal, austere and sinister use other parent pairs (sinister also from tropical + cultivated 60). OLD createMutations has none; the Equivalent Exchange plugin (PluginEE 66-88) adds three EMC-priced mutations for them (see OLD-only bee species). OLD uses 1.9-2.0 temperature and 0-0.1 rainfall windows where NEW uses enum temperature/humidity.

## Butterfly species

Source: ButterflyDefinition.java (31 constants, uid `lepi<Name>`) and MothDefinition.java (3 constants, uid `moth<Name>`), both NEW. Dominant and rarity from the constructor, the branch in the first argument.

| id | kind | branch | binomial | dominant | rarity | key alleles |
|---|---|---|---|---|---|---|
| cabbage_white | butterfly | Pieris | rapae | yes | 1.0 | size average |
| brimstone | butterfly | Gonepteryx | rhamni | yes | 1.0 | none |
| aurora | butterfly | Anthocharis | cardamines | yes | 0.5 | size smaller |
| postillion | butterfly | Colias | croceus | yes | 0.5 | speed slow |
| palaeno_sulphur | butterfly | Colias | palaeno | yes | 0.4 | speed slower |
| reseda | butterfly | Pontia | edusa | yes | 0.3 | speed slower |
| spring_azure | butterfly | Celastrina | argiolus | yes | 0.3 | size smaller, lifespan short |
| gozora_azure | butterfly | Celastrina | gozora | yes | 0.2 | size smaller, lifespan short |
| citrus_swallow | butterfly | Papilio | demodocus | no | 1.0 | speed slower, size large, fertility 10, metabolism 8, lifespan shorter, tolerance down 1 (both) |
| emerald_peacock | butterfly | Papilio | palinurus | yes | 0.1 | size large, lifespan normal, fertility 5, tolerance down 1 (both) |
| thoas_swallow | butterfly | Papilio | thoas | no | 0.2 | speed slower, size large, lifespan shortest |
| spicebush | butterfly | Papilio | troilus | yes | 0.5 | size average |
| black_swallow | butterfly | Papilio | polyxenes | yes | 1.0 | speed slow, size large, lifespan shorter, tolerance down 1 (both) |
| zebra_swallow | butterfly | Protographium | marcellus | yes | 0.5 | speed slower, size average |
| glasswing | butterfly | Greta | oto | yes | 0.1 | size smaller, lifespan short, fertility 5, temperature tolerance down 1 |
| speckled_wood | butterfly | Pararge | aegeria | yes | 1.0 | fertility 2 |
| m_speckled_wood | butterfly | Pararge | xiphia | yes | 0.5 | fertility 2 |
| c_speckled_wood | butterfly | Pararge | xiphioides | yes | 0.5 | fertility 2 |
| m_blue_morpho | butterfly | Morpho | menelaus | yes | 0.5 | size larger, lifespan shortest, fertility 2 |
| p_blue_morpho | butterfly | Morpho | peleides | yes | 0.25 | size larger, lifespan shortest, fertility 2 |
| r_blue_morpho | butterfly | Morpho | rhetenor | yes | 0.1 | size larger, lifespan shortest, fertility 2 |
| comma | butterfly | Polygonia | c-album | yes | 0.3 | speed slower |
| batesia | butterfly | Batesia | hypochlora | yes | 0.3 | size large |
| blue_wing | butterfly | Myscelia | ethusa | yes | 0.3 | size average, metabolism 5 |
| monarch | butterfly | Danaus | plexippus | yes | 0.2 | size average |
| blue_duke | butterfly | Bassarona | durga | yes | 0.5 | tolerance both 1 (temperature) |
| glassy_tiger | butterfly | Parantica | aglea | yes | 0.3 | size average |
| postman | butterfly | Heliconius | melpomene | yes | 0.3 | none |
| malachite | butterfly | Siproeta | stelenes | yes | 0.5 | size average, tolerance down 1 (both) |
| leopard_lacewing | butterfly | Cethosia | cyane | yes | 0.7 | tolerance up 1 (both) |
| diana_fritillary | butterfly | Speyeria | diana | yes | 0.6 | speed slower, size smaller |
| brimstone_moth | moth | Opisthograptis | luteolata | yes | 1.0 | none (nocturnal) |
| latticed_heath | moth | Chiasmia | clathrata | yes | 0.5 | size smallest (nocturnal) |
| atlas | moth | Attacus | atlas | no | 0.1 | size largest (nocturnal) |

Species environment setters (temperature/humidity) are in setSpeciesProperties: CitrusSwallow WARM+DAMP, EmeraldPeacock WARM+DAMP, ThoasSwallow WARM+DAMP, Glasswing WARM, MBlueMorpho / PBlueMorpho / RBlueMorpho WARM+DAMP, BlueDuke COLD, Batesia WARM+DAMP, Malachite WARM+DAMP. Serum colours and branch names are in the constructor arguments.

Butterfly mutations: none in NEW. No class implements IButterflyMutation; ButterflyHelper.registerMutation (176-184) is the only sink and no caller in the lepidopterology tree was found. OLD has no butterflies, so no OLD butterfly mutations.

## Bee recipes

Source: PluginApiculture.registerRecipes 369-638 (NEW), registerBeehiveDrops and createHives; PluginLepidopterology.registerRecipes 105-137. Items marked (vanilla) are vanilla items, mapped from their 1.7.10 field names to modern minecraft:<id>. "time" is the first argument of the carpenter, centrifuge, fermenter and still calls. "mode output" means the output comes from the active beekeeping mode setting, not a literal.

Shaped crafting (RecipeUtil.addRecipe), output count 1 unless stated:

| output | shape | ingredients |
|---|---|---|
| apiarist hat | "###", "# #" | wovenSilk |
| apiarist shirt | "# #", "###", "###" | wovenSilk |
| apiarist pants | "###", "# #", "# #" | wovenSilk |
| apiarist shoes | "# #", "# #" | wovenSilk |
| habitat locator | " X ", "X#X", " X " | dustRedstone, ingotBronze |
| scoop | "#X#", "###", " # " | stickWood, wool (any colour) |
| minecraft:slime_ball | "#X#" x3 | propolis, pollen cluster NORMAL |
| minecraft:glistering_melon_slice | "#X#", "#Y#", "#X#" | honeyDrop, honeydew, minecraft:melon_slice |
| untreated frame | "###", "#S#", "###" | stickWood, minecraft:string |
| impregnated frame | "###", "#S#", "###" | stickImpregnated, minecraft:string |
| minecart with bee house | "B", "C" | apiculture BEEHOUSE, minecraft:minecart |
| minecart with apiary | "B", "C" | apiculture APIARY, minecraft:minecart |
| honeyed slice x4 (FOOD) | "###", "#X#", "###" | honeyDrop, minecraft:bread |
| honey pot (FOOD) | "# #", " X ", "# #" | honeyDrop, waxCapsuleEmpty |
| ambrosia (FOOD) | "#Y#", "XXX", "###" | honeydew, royalJelly, waxCapsuleEmpty |
| capsule x3 (normal mode) | "###" | beeswax |
| empty refractory capsule x3 (normal mode) | "###" | refractoryWax |
| bituminous peat | " # ", "XYX", " # " | dustAsh, peat, propolis |
| minecraft:torch x3 | " # ", " # ", " Y " | beeswax, stickWood |
| pulsating mesh | "# #", " # ", "# #" | propolis PULSATING |
| wax cast | "###", "# #", "###" | beeswax |
| alveary PLAIN | "###", "#X#", "###" | impregnatedCasing, scentedPaneling; X is the casing |
| alveary SWARMER | "#G#", " X ", "#G#" | electron tube DIAMOND, alveary, ingotGold |
| alveary FAN | "I I", " X ", "I#I" | electron tube GOLD, alveary, ingotIron |
| alveary HEATER | "#I#", " X ", "YYY" | electron tube GOLD, alveary, ingotIron, stone |
| alveary HYGROREGULATOR | "GIG", "GXG", "GIG" | alveary, ingotIron, blockGlass |
| alveary STABILIZER | "G G", "GXG", "G G" | alveary, gemQuartz |
| alveary SIEVE | "III", " X ", "WWW" | alveary, ingotIron, wovenSilk |
| beealyzer analyzer (core block, uses apiculture item) | "XTX", " Y ", "X X" | sturdyCasing, beealyzer, ingotBronze |
| apiary | "XXX", "#C#", "###" | slabWood, plankWood, impregnatedCasing |
| apiarist chest | " # ", "XYX", "XXX" | blockGlass, beeComb (any), chestWood |
| bee house | "XXX", "#C#", "###" | slabWood, plankWood, beeComb (any) |

Shapeless (RecipeUtil.addShapelessRecipe): unlit candle (1) from unlit candle (1); lit candle (1) from lit candle (1). Both are registered with equal input and output, as written.

Carpenter (RecipeManagers.carpenterManager):

| time | fluid in (mB) | output | pattern / ingredients |
|---|---|---|---|
| 100 | water 2000 | beealyzer | "X#X", "X#X", "RDR"; #=paneGlass, X=ingotTin, R=dustRedstone, D=gemDiamond |
| 50 | honey 500 | scented paneling | " J ", "###", "WPW"; #=plankWood, J=royalJelly, W=beeswax, P=pollen cluster NORMAL |
| 30 | water 600 | unlit candle x24 | " X ", "###", "###"; #=beeswax, X=minecraft:string |
| 10 | water 200 | unlit candle x6 | "#X#"; #=beeswax, X=silkWisp |

Centrifuge (RecipeManagers.centrifugeManager), time 20 unless stated, output comb then chance per product:

| comb | products (chance) |
|---|---|
| honey | beeswax 1.0, honeyDrop 0.9 |
| cocoa | beeswax 1.0, vanilla cocoa beans meta 3 0.5 |
| simmering | refractory wax 1.0, phosphor x2 0.7 |
| stringy | propolis 1.0, honeyDrop 0.4 |
| frozen | beeswax 0.8, honeyDrop 0.7, minecraft:snowball 0.4, pollen CRYSTALLINE 0.2 |
| dripping | honeydew 1.0, honeyDrop 0.4 |
| silky | honeyDrop 1.0, propolis SILKY 0.8 |
| parched | beeswax 1.0, honeyDrop 0.9 |
| mysterious | propolis PULSATING 1.0, honeyDrop 0.4 |
| irradiated | none (empty map) |
| powdery | honeyDrop 0.2, beeswax 0.2, minecraft:gunpowder 0.9 |
| wheaten | honeyDrop 0.2, beeswax 0.2, minecraft:wheat 0.8 |
| mossy | beeswax 1.0, honeyDrop 0.9 |
| mellow | honeydew 0.6, beeswax 0.2, minecraft:quartz 0.3 |
| propolis SILKY (time 5) | silkWisp 0.6, propolis 0.1 |

Fermenter (time 500, modifier 1.0): honeydew input, output 1 mB short mead, 1 mB honey.
Still (time 100): 10 mB short mead to 5 mB mead.
Squeezer (time 10): honeyDrop + 1 propolis (arg 5, unclear whether chance or count) gives 100 mB honey; honeydew gives 100 mB honey; phosphor x2 with minecraft:sand gives 2000 mB lava; phosphor x2 with minecraft:red_sand (sand meta 1) gives 2000 mB lava; phosphor x2 with minecraft:dirt gives 1600 mB lava.

Hive drops (registerBeehiveDrops, weight, ignoble share, product): forest 80 (share 0.7, honey comb), forest rain-resist 8 (honey comb), valiant 3 (honey comb); meadows 80 (0.7, honey comb), valiant 3; desert 80 (MODEST, parched comb, 0.7), valiant 3; jungle 80 (TROPICAL, silky comb, 0.7), valiant 3; end 90 (ENDED, mysterious comb); snow 80 (WINTRY, frozen comb, 0.5), valiant 3; swamp 80 (MARSHY, mossy comb, 0.4), valiant 3.

Dungeon loot: STEADFAST drone in dungeonChest (weight rarity 5 or 10); naturalistChest entries include candle, scoop, propolis, honey, frozen, silky combs, forest rain-resist princess, common drone, meadows princess.

Lepidopterology recipes (PluginLepidopterology.registerRecipes 105-137):
- MatingRecipe (IRecipe, crafting; mating two butterflies in a crafting grid; 4 methods, not a shape).
- Flutterlyzer (carpenter, time 100, water 2000 mB): "X#X", "X#X", "RDR"; #=paneGlass, X=ingotBronze, R=dustRedstone, D=gemDiamond.
- Lepidopterist's chest (shaped): " # ", "XYX", "XXX"; #=blockGlass, X=butterfly GE meta 32767 (any), Y=chestWood.

## Bee hazards and hooks

Needs an engine hook or a Horizon API check (none confirmed in the Java read; list for the planner):
- Multiblock alveary: AlvearyController (rectangular multiblock, size limits, IClimateControlled, energy), TileAlvearyClimatiser uses power (IEnergyHandler / IPowerReceptor), TileAlvearyHygroregulator holds fluid tanks (ILiquidTankTile); alveary parts need multiblock component registration.
- Bee entity: EntityBee (EntityCreature), flight AI, EntityFXBee particles, render classes; butterfly entity: EntityButterfly with 9 AI tasks (flee, interact, mate, movement, pollinate, rest, rise, wander) and ButterflySpawner (leaf tick).
- World generation: WorldGenHive subclasses (per-biome), ComponentVillageBeeHouse/Hut (village pieces), dungeon loot hooks (ChestGenHooks).
- Date-gated mutations (restrictDateRange): leporine, merry, tipsy, tricky need a calendar date check.
- Biome, temperature and humidity restrictions on mutations and species (restrictBiome, restrictTemperature, restrictHumidity) need the biome/climate API.
- Nether restriction (restrictBiomeType NETHER) and FOREST/PLAINS biome types.
- Flower registry: plants that bees and butterflies accept or plant on (FlowerRegistry, IFlowerRegistry).
- Leaf pollination: TileLeaves implements IPollinatable and IButterflyNursery (arboriculture owner); pollination config allowPollination.
- Packets: PacketBeeLogicActive, PacketBeeLogicActiveEntity, PacketBeeLogicEntityRequest, PacketCandleUpdate (client and server).
- Chat commands: /bee give (CommandBeeGive), /bee mode (CommandBeekeepingMode in OLD), /butterfly kill (CommandButterflyKill).
- Furnace-like machines: squeezer, carpenter, centrifuge, fermenter and still recipe managers (FACTORY module) and FOOD module gates for honeyed slice, honey pot, ambrosia. Fluids: honey, short mead, mead, lava, water.
- Shared core: PluginCore items (beeswax, refractoryWax, peat, phosphor, impregnatedCasing, sturdyCasing, craftingMaterial woven silk, silkWisp, scented paneling, pulsating mesh, ice shard, stickImpregnated, ash, bituminousPeat, tubes) and core blocks (analyzer ANALYZER).
- Apiarist armour: ItemArmorApiarist needs armour hooks (Horizon armour API level); effects triggered by ItemArmor with bee effects.
- Hive gen registry and hive drops: HiveRegistry (addDrops, registerHive) keyed by "Forustry:<biome>".
- Config values read: dungeonLootRare, beekeepingMode, secondPrincessChance, ticksPerBeeWorkCycle 550, fancyRenderedBees, apiarySideSensitive (OLD), butterfly spawn limit, butterfly maximum, butterfly pollination.

## Open questions

- Butterfly mutations: settled, none registered in NEW (see Butterfly species). ButterflyBranchDefinition not read.
- DESERT hive genChance: settled, 1.0 (HiveDescription line 24-26, meta 3).
- Beealyzer ContainerBeealyzer and GuiBeealyzer (NEW) not read; OLD GuiBeealyzer not read.
- Serum and caterpillar names: settled. The item name is the butterfly species display name (ItemButterflyGE getItemStackDisplayName, 64-71), with no type word; lang has no serum or caterpillar item key. Bee larvae: lang 'for.bees.grammar.larvae.type=Larvae'.
- OLD version (1.4.7 or 2.0.0.11): not read from the archive; OLD-only features are tagged with "version": "old forustry archive (version not read)".
- OLD species constants for reddened, darkened and omega: settled (PluginForustryApiculture 813-833; see OLD-only bee species). OLD minecart meta, OLD apiary and bee house recipes and OLD registerRecipes not read.
- Apiarist bag and lepidopterist bag: lang keys exist but the registration is outside these two registries (core or backpack), not read.
- Vanilla items: settled. Field names mapped with target/fleet/mcp/fields.csv (sugar, glowstone_dust, egg, cookie, skulls by meta 0/2/3/4, wool, slime_ball, glistering melon, melon slice, string, minecart, bread, torch, snowball, gunpowder, wheat, quartz, sand, red sand, dirt).
- Hive gen chances: FOREST 3.0, MEADOWS 1.0, DESERT 1.0, JUNGLE 4.0, END 4.0, SNOW 2.0, SWAMP 2.0 (all settled).

## OLD-only bee species (settled)

Source: PluginForustryApiculture.java 813-833 (OLD species), BeeTemplates.java 414-430 (templates: getDefaultTemplate with only the SPECIES allele changed), PluginForustryApiculture 1005-1007 (breedingManager.registerBeeTemplate, so they are in the breeding template list), PluginEE.java 61-88 (Equivalent Exchange plugin: EMC-priced mutations).
- darkened (speciesDarkened, binomial pahimas, colour 14139109, branch reddened, not dominant): product honey comb (beeComb meta 0) 100%; specialty darkened comb (meta 12) 100%; secret, not counted, jubilance none. Obtained: MutationEMC modest + wintry, chance 100, EMC 139264 (PluginEE 66-68).
- reddened (speciesReddened, xenophos, colour 16302529, not dominant): product honey comb 100%; specialty reddened comb (meta 11) 100%; secret, not counted, jubilance none. Obtained: MutationEMC darkened + tropical, chance 100, EMC 466944 (PluginEE 69-78).
- omega (speciesOmega, slopokis, colour 16711567, not dominant): product honey comb 100%; specialty omega comb (meta 13) 100%; jubilance none; secret and not-counted flags not read (lines 831-832 not shown). Obtained: MutationEMC darkened + reddened, chance 100, EMC 933888 (PluginEE 79-88).
- Alleles: default template with only the species allele set; the other alleles are the default template's (BeeTemplates.getDefaultTemplate, not read).
- Old-only effect Miasmic is listed under Bee effects.

## Butterfly mutations (settled)

NEW registers none. IButterflyMutation has no implementing class in the lepidopterology tree; ButterflyHelper.registerMutation (176-184) stores into butterflyMutations and getMutations (187-193) feeds Butterfly.java:225. No registration call was found. ButterflyDefinition and MothDefinition register templates only (ButterflyDefinition 314-315). OLD has no butterflies.
