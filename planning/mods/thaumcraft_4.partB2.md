# Thaumcraft 4.2.3.5 - Part B2: research tree data (ALCHEMY, GOLEMANCY, BASICS, ELDRITCH)

Source: thaumcraft/common/config/ConfigResearch.java (init order: categories, BASIC, THAUMATURGY, ALCHEMY, ARTIFICE, GOLEMANCY, ELDRITCH). Continues planning/mods/thaumcraft_4.partB.md (THAUMATURGY and ARTIFICE). Names from en_US.lang (tc.research_name.*). Column key: `col,row` = grid position; `cplx` = complexity as passed, then clamped to 1..3 by the ResearchItem constructor (0 becomes 1). Page codes: T text, C crafting recipe (IRecipe), A arcane recipe, I infusion recipe, X crucible recipe, Lst list of recipes, Stk item-stack page, S aspect list. Siblings: none. "Unlocks" sentences are written here, not copied.

## Categories (display names, from en_US.lang tc.research_category.*)

| key | shown name |
|---|---|
| BASICS | Basic Information |
| THAUMATURGY | Thaumaturgy |
| ALCHEMY | Alchemy |
| ARTIFICE | Artifice |
| GOLEMANCY | Golemancy |
| ELDRITCH | Eldritch |

## ResearchItem 2-argument constructor (ResearchItem(key, category))

Sets key and category; tags = empty AspectList; icon_item and icon_resource both null; col = 0 and row = 0; complexity field stays at int default 0 (no clamp, since the clamp is only in the 7-argument constructors); calls setVirtual(), so isVirtual is true. All flags (special, stub, lost, concealed, hidden, secondary, round, auto) default false. parents, parentsHidden, siblings, pages, triggers are null. The 2-arg form therefore produces a virtual node at grid 0,0 with no icon, no aspects and complexity 0.

## ALCHEMY

| key | name | col,row | cplx | aspects | icon | parents | hidden parents | flags | warp | triggers | pages | unlocks |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| PHIAL | Glass Phial | 0,-2 | 1 (0 clamped) | none | essence item meta 0 | - | - | stub, round, auto | - | - | T C(Phial) | Starts the phial line. |
| CRUCIBLE | Basic Alchemy | 0,0 | 1 (0 clamped) | none | metal device block meta 0 | - | - | stub, auto | - | - | T T T Lst(Crucible recipes) T X(BalancedShard_0..5, six recipes) T Stk(shard meta 6) | Root of the alchemy line: crucible basics and the balanced shard recipes. |
| NITOR | Nitor | 2,-1 | 1 | LIGHT 3, FIRE 1 | resource item meta 1 | CRUCIBLE | - | - | - | - | T X(Nitor) | Light and fire crucible product. |
| ALUMENTUM | Alumentum | 2,1 | 1 | ENERGY 3, FIRE 1 | resource item meta 0 | CRUCIBLE | - | - | - | - | T X(Alumentum) | Energy and fire crucible product. |
| ALCHEMICALDUPLICATION | Alchemical Duplication | -4,0 | 1 | MAGIC 3, GREED 3, CRAFT 3 | texture misc/r_alchmult.png | TALLOW | - | concealed, secondary | - | - | T X(AltGunpowder) X(AltSlime) X(AltClay) X(AltGlowstone) X(AltInk) | Alternate crucible recipes for gunpowder, slime, clay, glowstone and ink. |
| ALCHEMICALMANUFACTURE | Alchemical Manufacture | -5,-2 | 1 | MAGIC 3, EXCHANGE 3, CRAFT 3 | texture misc/r_alchman.png | ALCHEMICALDUPLICATION | - | concealed, secondary | - | - | T X(AltWeb) X(AltMossyCobble) X(AltIce) | Alternate crucible recipes for web, mossy cobble and ice. |
| ENTROPICPROCESSING | Entropic Processing | -6,1 | 1 | MAGIC 1, ENTROPY 3, CRAFT 1 | texture misc/r_alchent.png | ALCHEMICALDUPLICATION | - | concealed, secondary | - | - | T X(AltCrackedBrick) X(AltBonemeal) | Alternate crucible recipes for cracked brick and bone meal. |
| LIQUIDDEATH | Liquid Death | -7,3 | 2 | DEATH 3, POISON 3, ENTROPY 1, WATER 1 | death bucket item | ENTROPICPROCESSING | - | hidden | +3 to research, +1 to the bucket item | aspect DEATH, POISON | T X(LiquidDeath) | Death-bucket fluid from the crucible. |
| BOTTLETAINT | Bottled Taint  | -8,1 | 2 | TAINT 5, MAGIC 3, ENTROPY 1, WATER 1 | bottled taint item | ENTROPICPROCESSING | - | hidden | +2 to research, +1 to the bottle item | aspect TAINT | T X(BottleTaint) | Bottled taint from the crucible. Name has a trailing space in the lang file. |
| THAUMIUM | Magical Metallurgy | -1,3 | 1 | METAL 3, MAGIC 3 | resource item meta 2 | CRUCIBLE | - | hidden | - | aspect METAL | T X(Thaumium) C(ThaumiumAxe) C(ThaumiumSword) C(ThaumiumPick) C(ThaumiumShovel) C(ThaumiumHoe) C(ThaumiumHelm) C(ThaumiumChest) C(ThaumiumLegs) C(ThaumiumBoots) | Thaumium ingot from the crucible, then the thaumium tool and armor recipes. |
| PUREIRON | Metal Purification | -2,5 | 1 | METAL 3, ORDER 3 | nugget item meta 16 | THAUMIUM | - | concealed | - | - | T X(PureIron) | Purified iron. |
| PUREGOLD | Gold Purification | -4,3 | 1 | METAL 3, ORDER 2, GREED 1 | nugget item meta 31 | PUREIRON | - | concealed, secondary | - | - | T X(PureGold) | Purified gold. |
| PURECOPPER | Copper Purification | -4,5 | 1 | METAL 3, ORDER 2, EXCHANGE 1 | nugget item meta 17 | PUREIRON | - | concealed, secondary | - | - | T X(PureCopper) | Purified copper. CONDITIONAL: Config.foundCopperOre and Config.foundCopperIngot. |
| PURETIN | Tin Purification | -4,7 | 1 | METAL 3, ORDER 2, CRYSTAL 1 | nugget item meta 18 | PUREIRON | - | concealed, secondary | - | - | T X(PureTin) | Purified tin. CONDITIONAL: Config.foundTinOre and Config.foundTinIngot. |
| PURESILVER | Silver Purification | -3,8 | 1 | METAL 3, ORDER 2, GREED 1 | nugget item meta 19 | PUREIRON | - | concealed, secondary | - | - | T X(PureSilver) | Purified silver. CONDITIONAL: Config.foundSilverOre and Config.foundSilverIngot. |
| PURELEAD | Lead Purification | -2,9 | 1 | METAL 3, ORDER 3 | nugget item meta 20 | PUREIRON | - | concealed, secondary | - | - | T X(PureLead) | Purified lead. CONDITIONAL: Config.foundLeadOre and Config.foundLeadIngot. |
| TRANSIRON | Metal Transmutation | 0,5 | 1 | METAL 3, EXCHANGE 3 | nugget item meta 0 | THAUMIUM | - | concealed | - | - | T X(TransIron) | Iron transmutation. |
| TRANSGOLD | Gold Transmutation | 2,3 | 1 | METAL 3, EXCHANGE 3 | gold nugget item (vanilla Items field) | TRANSIRON | - | concealed, secondary | - | - | T X(TransGold) | Gold transmutation. |
| TRANSCOPPER | Copper Transmutation | 2,5 | 1 | METAL 3, EXCHANGE 3 | nugget item meta 1 | TRANSIRON | - | concealed, secondary | - | - | T X(TransCopper) | Copper transmutation. CONDITIONAL: Config.foundCopperIngot. |
| TRANSTIN | Tin Transmutation | 2,7 | 1 | METAL 3, EXCHANGE 2, CRYSTAL 1 | nugget item meta 2 | TRANSIRON | - | concealed, secondary | - | - | T X(TransTin) | Tin transmutation. CONDITIONAL: Config.foundTinIngot. |
| TRANSSILVER | Silver Transmutation | 1,8 | 1 | METAL 3, EXCHANGE 2, GREED 1 | nugget item meta 3 | TRANSIRON | - | concealed, secondary | - | - | T X(TransSilver) | Silver transmutation. CONDITIONAL: Config.foundSilverIngot. |
| TRANSLEAD | Lead Transmutation | 0,9 | 1 | METAL 3, EXCHANGE 2, ORDER 1 | nugget item meta 4 | TRANSIRON | - | concealed, secondary | - | - | T X(TransLead) | Lead transmutation. CONDITIONAL: Config.foundLeadIngot. |
| TALLOW | Magic Tallow | -2,0 | 1 | FLESH 3, MAGIC 1 | resource item meta 4 | CRUCIBLE | - | - | - | - | T X(Tallow) C(TallowCandle) | Tallow from the crucible, then the tallow candle recipe. |
| ETHEREALBLOOM | Ethereal Bloom | -2,-3 | 2 | MAGIC 1, PLANT 6, HEAL 3, TAINT 6 | custom plant block meta 4 | CRUCIBLE | - | hidden, concealed | - | aspect TAINT | T X(EtherealBloom) T | Ethereal bloom plant from the crucible. |
| BATHSALTS | Purifying Bath Salts | -4,-4 | 2 | MIND 3, AURA 3, ORDER 3, HEAL 3 | bath salts item | - | - | hidden | - | - | T X(BathSalts) | Bath salts from the crucible. Root of the sanity branch, no parent. |
| SANESOAP | Sanitizing Soap | -3,-6 | 1 | MIND 5, ORDER 5, HEAL 5, ELDRITCH 5 | sanity soap item | BATHSALTS | - | - | - | - | T X(SaneSoap) | Sanity soap from the crucible. |
| ARCANESPA | Arcane Spa | -6,-5 | 1 | WATER 3, MECHANISM 3, ORDER 3 | stone device block meta 12 | BATHSALTS | - | secondary | - | - | T A(ArcaneSpa) | Arcane spa block. |
| DISTILESSENTIA | Essentia Distillation | 5,-1 | 1 | MAGIC 3, WATER 3, SLIME 3 | metal device block meta 1 | NITOR, ALUMENTUM | - | - | - | - | T A(AlchemyFurnace) T A(Filter) A(Alembic) A(AlchemicalConstruct) | Essentia distillation: the alchemy furnace, filter, alembic and construct recipes. Sibling: JARLABEL. |
| JARLABEL | Warded Jars and Labels | 4,-3 | 1 (0 clamped) | none | jar block | DISTILESSENTIA | - | stub, round | - | - | T A(WardedJar) T A(JarLabel) T Lst(JarLabel per aspect, one per aspect) A(JarLabelNull) | Warded jar and the aspect jar labels. |
| JARVOID | Void Jar | 5,-5 | 1 | WATER 3, ENTROPY 3, VOID 6 | jar block meta 3 | JARLABEL | - | secondary, concealed | - | - | T A(JarVoid) | Void jar. |
| TUBES | Essentia Tubes | 7,0 | 1 | WATER 3, MAGIC 3, EXCHANGE 3 | tube block meta 0 | DISTILESSENTIA | - | secondary, concealed | - | - | T A(Tube) T A(TubeValve) A(Resonator) T | Essentia tube, valve and resonator. |
| TUBEFILTER | Advanced Essentia Tubes | 9,1 | 2 | WATER 3, MAGIC 3, EXCHANGE 3, ORDER 3 | tube block meta 3 | TUBES | - | secondary, concealed | - | - | T A(TubeFilter) T A(TubeRestrict) A(TubeOneway) | Filter, restrict and one-way tubes. |
| ESSENTIACRYSTAL | Essentia Crystallization  | 8,-2 | 1 | WATER 5, CRYSTAL 5, EXCHANGE 3, MAGIC 5 | tube block meta 7 | TUBES | - | concealed | - | - | T A(EssentiaCrystalizer) | Essentia crystallizer. Name has a trailing space in the lang file. |
| CENTRIFUGE | Alchemical Centrifuge | 10,0 | 2 | ENTROPY 3, MAGIC 3, EXCHANGE 3, CRAFT 3 | tube block meta 2 | TUBEFILTER | - | concealed | - | - | T A(Centrifuge) T T A(TubeBuffer) | Centrifuge and tube buffer. |
| THAUMATORIUM | Automated Alchemy | 10,-2 | 3 | WATER 3, MAGIC 6, EXCHANGE 3, CRAFT 3 | texture blocks/alchemyblock.png | CENTRIFUGE | - | concealed | - | - | T Lst(Thaumatorium) T T A(MnemonicMatrix) | Thaumatorium and mnemonic matrix. |

Counts (ALCHEMY): 35 rows registered in initAlchemyResearch (conditional rows counted as present: PURECOPPER, PURETIN, PURESILVER, PURELEAD, TRANSCOPPER, TRANSTIN, TRANSSILVER, TRANSLEAD; their Config guards decide whether they register at runtime).

## GOLEMANCY

| key | name | col,row | cplx | aspects | icon | parents | hidden parents | flags | warp | triggers | pages | unlocks |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| HUNGRYCHEST | Hungry Chest | -1,0 | 1 | HUNGER 3, VOID 3 | hungry chest block | - | - | secondary | - | - | T A(HungryChest) | Hungry chest block. |
| GOLEMFETTER | Golem Fetter | 4,8 | 1 | TRAP 3, MECHANISM 3 | cosmetic solid block meta 9 | GOLEMSTONE | - | secondary | - | - | T A(GolemFetter) | Golem fetter block. |
| TRAVELTRUNK | Traveling Trunk | 0,4 | 2 | SOUL 3, TRAVEL 3, TREE 3, VOID 3 | trunk spawner item | INFUSION, GOLEMWOOD | - | concealed | - | - | T I(TravelTrunk) T, then six upgrade pages (UPGRADEAIR, UPGRADEEARTH, UPGRADEFIRE, UPGRADEWATER, UPGRADEORDER, UPGRADEENTROPY; each a research-key page with a title key) | Trunk and its six golem-upgrade pages. Page type of the keyed pages unverified. |
| GOLEMSTRAW | Straw Golems | 0,2 | 2 | SOUL 3, MOTION 3, CROP 3, EXCHANGE 3 | golem placer item meta 0 | HUNGRYCHEST | - | - | - | - | T T X(GolemStraw) T | Straw golem from the crucible. Siblings: COREGATHER, GOLEMBELL. |
| GOLEMWOOD | Wooden Golems | 2,4 | 2 | SOUL 4, MOTION 4, TREE 3, EXCHANGE 3 | golem placer item meta 1 | GOLEMSTRAW | - | secondary | - | - | T X(GolemWood) | Wooden golem. |
| GOLEMTALLOW | Tallow Golems | 4,6 | 2 | SOUL 3, MOTION 3, FLESH 3, MAGIC 3, EXCHANGE 3 | golem placer item meta 2 | GOLEMCLAY, TALLOW | - | concealed | - | - | T C(BlockTallow) X(GolemTallow) | Tallow golem and the tallow block. |
| GOLEMCLAY | Clay Golems | 2,6 | 2 | SOUL 6, MOTION 6, EARTH 3, EXCHANGE 3 | golem placer item meta 3 | GOLEMWOOD | - | secondary, concealed | - | - | T X(GolemClay) | Clay golem. |
| GOLEMFLESH | Flesh Golems | 4,4 | 2 | SOUL 7, MOTION 7, FLESH 6, EXCHANGE 3 | golem placer item meta 4 | GOLEMWOOD | - | concealed | +3 to research, +1 to the placer item | - | T C(BlockFlesh) X(GolemFlesh) | Flesh golem and the flesh block. |
| GOLEMSTONE | Stone Golems | 2,8 | 2 | SOUL 6, MOTION 6, EARTH 3, EXCHANGE 3 | golem placer item meta 5 | GOLEMCLAY | - | secondary, concealed | - | - | T X(GolemStone) | Stone golem. |
| GOLEMIRON | Iron Golems | 0,10 | 2 | SOUL 9, MOTION 9, METAL 3, EXCHANGE 3 | golem placer item meta 6 | GOLEMSTONE | - | secondary, concealed | - | - | T X(GolemIron) | Iron golem. |
| GOLEMTHAUMIUM | Thaumium Golems | 2,10 | 2 | SOUL 10, MOTION 10, METAL 3, MAGIC 3, EXCHANGE 3 | golem placer item meta 7 | GOLEMIRON, THAUMIUM | - | concealed | - | - | T C(BlockThaumium) X(GolemThaumium) | Thaumium golem and the thaumium block. |
| GOLEMBELL | Golemancer's Bell | 3,0 | 1 (0 clamped) | none | golem bell item | GOLEMSTRAW | - | stub | - | - | T T A(GolemBell) | Golem bell. |
| COREGATHER | Golem Core: Gather | -3,3 | 1 | none | golem core item meta 2 | GOLEMSTRAW | - | concealed, stub | - | - | T A(CoreBlank) T X(CoreGather) | Gather core. |
| COREFILL | Golem Core: Fill | -5,3 | 2 | HUNGER 3, EXCHANGE 3, VOID 3 | golem core item meta 0 | COREGATHER | - | concealed, secondary | - | - | T X(CoreFill) | Fill core. |
| COREEMPTY | Golem Core: Empty | -5,1 | 2 | VOID 3, EXCHANGE 3, GREED 3 | golem core item meta 1 | COREGATHER | - | concealed, secondary | - | - | T X(CoreEmpty) | Empty core. |
| CORESORTING | Golem Core: Sorting | -7,2 | 2 | VOID 3, EXCHANGE 3, GREED 3, HUNGER 3 | golem core item meta 10 | COREEMPTY, COREFILL, INFUSION | - | concealed, secondary | - | - | T I(CoreSorting) | Sorting core. |
| COREUSE | Golem Core: Use | -7,0 | 3 | TOOL 3, EXCHANGE 3, MECHANISM 3, MAN 3 | golem core item meta 8 | COREEMPTY, INFUSION | - | concealed | - | - | T T I(CoreUse) P(UPGRADEAIR, keyed page, title COREUSE.3) | Use core. |
| COREHARVEST | Golem Core: Harvest | -2,5 | 2 | HARVEST 6, CROP 3, TRAVEL 3 | golem core item meta 3 | COREGATHER | - | concealed | - | - | T X(CoreHarvest) P(UPGRADEORDER, keyed page, title COREHARVEST.2) | Harvest core. |
| COREFISHING | Golem Core: Fishing | -2,7 | 2 | WATER 3, HARVEST 3, BEAST 3, HUNGER 3 | golem core item meta 11 | COREHARVEST, INFUSION | - | concealed, secondary | - | - | T I(CoreFishing) P(UPGRADEAIR), P(UPGRADEFIRE), P(UPGRADEORDER), P(UPGRADEENTROPY) (keyed pages) | Fishing core. |
| CORELUMBER | Golem Core: Chop | -1,7 | 2 | TREE 6, HARVEST 3, TOOL 3, ENERGY 3 | golem core item meta 7 | COREHARVEST, ELEMENTALAXE | - | concealed, secondary | - | - | T I(CoreLumber) | Chopping core. |
| COREGUARD | Golem Core: Guard | -4,5 | 2 | WEAPON 3, TRAP 3, SENSES 3 | golem core item meta 4 | COREGATHER | - | concealed | - | - | T X(CoreGuard) P(UPGRADEORDER, keyed page, title COREGUARD.2) | Guard core. |
| COREBUTCHER | Golem Core: Butcher | -3,7 | 2 | WEAPON 3, BEAST 3, SENSES 3, HARVEST 3 | golem core item meta 9 | COREGUARD, COREHARVEST | - | concealed, secondary | +1 to research | - | T X(CoreButcher) | Butcher core. |
| CORELIQUID | Golem Core: Decanting | -7,4 | 2 | WATER 3, EXCHANGE 3, TRAVEL 3 | golem core item meta 5 | COREFILL | - | concealed | - | - | T X(CoreLiquid) P(UPGRADEENTROPY, keyed page, title CORELIQUID.2) | Decanting core. |
| COREALCHEMY | Golem Core: Alchemy | -9,3 | 2 | WATER 3, TRAVEL 3, MAGIC 3, ENERGY 3 | golem core item meta 6 | CORELIQUID, INFUSION | - | concealed, secondary | - | - | T I(CoreAlchemy) T | Alchemy core. |
| UPGRADEAIR | Golem Upgrade: Air | 7,-3 | 1 | AIR 6, MOTION 3 | golem upgrade item meta 0 | GOLEMBELL | - | concealed, secondary | - | - | T A(UpgradeAir) | Air upgrade. |
| UPGRADEEARTH | Golem Upgrade: Earth | 6,-2 | 1 | EARTH 6, LIFE 3 | golem upgrade item meta 1 | GOLEMBELL | - | concealed, secondary | - | - | T A(UpgradeEarth) | Earth upgrade. |
| UPGRADEFIRE | Golem Upgrade: Fire | 5,-1 | 1 | FIRE 6, ENERGY 3 | golem upgrade item meta 2 | GOLEMBELL | - | concealed, secondary | - | - | T A(UpgradeFire) | Fire upgrade. |
| UPGRADEWATER | Golem Upgrade: Water | 5,1 | 1 | WATER 6, SENSES 3 | golem upgrade item meta 3 | GOLEMBELL | - | concealed, secondary | - | - | T A(UpgradeWater) | Water upgrade. |
| UPGRADEORDER | Golem Upgrade: Order | 6,2 | 1 | ORDER 6, MIND 3 | golem upgrade item meta 4 | GOLEMBELL | - | concealed, secondary | - | - | T A(UpgradeOrder) | Order upgrade. |
| UPGRADEENTROPY | Golem Upgrade: Entropy | 7,3 | 1 | ENTROPY 6, MIND 3 | golem upgrade item meta 5 | GOLEMBELL | - | concealed, secondary | - | - | T A(UpgradeEntropy) | Entropy upgrade. |
| ADVANCEDGOLEM | Advanced Golems | 8,0 | 2 | LIFE 3, ENERGY 3, MIND 6, SENSES 3 | golem placer item meta 32767 with advanced flag | INFUSION, UPGRADEAIR, UPGRADEEARTH, UPGRADEFIRE, UPGRADEWATER, UPGRADEORDER, UPGRADEENTROPY | - | concealed | +5 to research | - | T I(AdvancedGolem) | Advanced golem line. |
| TINYHAT | Tiny Hats | 5,10 | 1 | CLOTH 2, LIFE 1, GREED 1 | golem decoration item meta 0 | - | - | hidden, secondary | - | item trigger wool (any meta); aspect CLOTH | T A(TinyHat) | Golem hat decoration. |
| TINYGLASSES | Tiny Spectacles | 6,10 | 1 | CLOTH 2, SENSES 1, GREED 1 | golem decoration item meta 1 | - | - | hidden, secondary | - | item trigger wool (any meta); aspect CLOTH | T A(TinyGlasses) | Golem spectacles. |
| TINYBOWTIE | Tiny Bowties | 7,10 | 1 | CLOTH 2, TRAVEL 1, GREED 1 | golem decoration item meta 2 | - | - | hidden, secondary | - | item trigger wool (any meta); aspect CLOTH | T A(TinyBowtie) | Golem bowtie. |
| TINYFEZ | Tiny Fezzes | 8,10 | 1 | CLOTH 2, ENERGY 1, GREED 1 | golem decoration item meta 3 | - | - | hidden, secondary | - | item trigger wool (any meta); aspect CLOTH | T A(TinyFez) | Golem fez. |
| TINYDART | Golem Dart Launcher | 5,11 | 1 | FLIGHT 1, WEAPON 2, GREED 1 | golem decoration item meta 4 | - | - | hidden, secondary | - | aspect WEAPON | T A(TinyDart) | Golem dart launcher. |
| TINYVISOR | Golem Visor | 6,11 | 1 | SENSES 1, ARMOR 2, GREED 1 | golem decoration item meta 5 | - | - | hidden, secondary | - | aspect ARMOR | T A(TinyVisor) | Golem visor. |
| TINYARMOR | Golem Iron Plating | 7,11 | 1 | METAL 1, ARMOR 2, GREED 1 | golem decoration item meta 6 | - | - | hidden, secondary | - | aspect ARMOR | T A(TinyArmor) | Golem plating. |
| TINYHAMMER | Golem Mace | 8,11 | 1 | METAL 1, WEAPON 2, GREED 1 | golem decoration item meta 7 | - | - | hidden, secondary | - | aspect WEAPON | T A(TinyHammer) | Golem mace. |

Counts (GOLEMANCY): 39 rows registered in initGolemancyResearch (no conditional rows; CORE and UPGRADE rows are unconditional). Note: parents are given by key; the GOLEMBELL parent of the upgrades is GOLEMBELL (key).

## BASICS

| key | name | col,row | cplx | aspects | icon | parents | hidden parents | flags | warp | triggers | pages | unlocks |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| ASPECTS | Aspects of Magic | 0,0 | 1 (0 clamped) | none | texture misc/r_aspects.png | - | - | stub, round, auto | - | - | T T T | Aspect list root page. |
| PECH | The Pech | -4,-4 | 1 (0 clamped) | none | texture misc/r_pech.png | - | - | stub, round, auto | - | - | T T | The Pech lore. |
| NODES | Auras and Nodes | -2,0 | 1 (0 clamped) | none | texture misc/r_nodes.png | - | - | stub, round, auto | - | - | T T T | Auras and nodes lore. |
| WARP | Warp, Flux and all things bad | 0,2 | 1 (0 clamped) | none | texture misc/r_warp.png | - | - | stub, round, auto | - | - | T T T | Warp lore. |
| RESEARCH | Research | 2,0 | 1 (0 clamped) | none | inkwell item | - | - | stub, round, auto | - | - | T T C(Thaumometer) T T C(Scribe1) C(Scribe2) C(Scribe3) T T T T T T T T | Research basics, 16 pages. |
| KNOWFRAG | Knowledge Fragments | 3,-2 | 1 (0 clamped) | none | resource item meta 9 | RESEARCH | - | stub, round, auto | - | - | T C(KnowFrag) | Knowledge fragment recipe. |
| THAUMONOMICON | Thaumonomicon | 1,-2 | 1 (0 clamped) | none | thaumonomicon item | RESEARCH | - | stub, round, auto | - | - | T Lst(Thaumonomicon) | Thaumonomicon book recipe. |
| ORE | Ores | -2,-2 | 1 (0 clamped) | none | custom ore block meta 32767 | - | - | stub, round, auto | - | - | T T Lst(Clusters0..6, seven recipes) T T | Ore clusters. |
| PLANTS | Plants & Trees | -2,-4 | 1 (0 clamped) | none | custom plant block meta 0 | - | - | stub, round, auto | - | - | T C(PlankGreatwood) T C(PlankSilverwood) T T T T | Plant and tree lore with two plank recipes. |
| ENCHANT | Enchantments | -4,-2 | 1 (0 clamped) | none | texture misc/r_enchant.png | - | - | stub, round, auto | - | - | T T | Enchantment lore. |
| NODETAPPER1 | Advanced Node Tapping | -4,1 | 2 | AURA 3, MAGIC 3, MOTION 3, EXCHANGE 3 | texture misc/r_nodetap1.png | NODES | - | round | - | - | T | Advanced node tapping lore. |
| NODEPRESERVE | Node Preserver | -6,2 | 2 | AURA 3, GREED 3, SENSES 3 | texture misc/r_nodepreserve.png | NODETAPPER1 | - | round | - | - | T | Node preserver lore. |
| NODEJAR | Node in a Jar | -7,4 | 3 | AURA 6, GREED 3, EXCHANGE 3, MOTION 3 | jar node item (preset: 40 each of AIR, FIRE, WATER, EARTH; NORMAL node) | NODEPRESERVE | - | concealed | - | - | T Lst(NodeJar) T | Node jar. |
| NODETAPPER2 | Master Node Tapping | -3,3 | 2 | AURA 6, MAGIC 3, MOTION 3, EXCHANGE 3 | texture misc/r_nodetap2.png | NODETAPPER1 | - | special, round | - | - | T | Master node tapping lore. |
| RESEARCHER1 | Research Expertise | 4,1 | 1 | MIND 3, SENSES 3, ORDER 3 | texture misc/r_researcher1.png | RESEARCH | - | round | - | - | T | Research expertise lore. |
| DECONSTRUCTOR | Deconstruction table | 6,2 | 1 | MIND 3, CRAFT 3, ENTROPY 3 | table block meta 14 | RESEARCHER1 | - | round | - | - | T A(Deconstructor) T | Deconstruction table. |
| RESEARCHER2 | Research Mastery | 3,3 | 2 | MIND 6, ORDER 3, SENSES 3, MAGIC 3 | texture misc/r_researcher2.png | RESEARCHER1 | - | round, special | +1 to research | - | T | Research mastery lore. |
| RESEARCHDUPE | Research Duplication | 4,5 | 3 | MIND 6, EXCHANGE 3, SENSES 3, GREED 3, CRAFT 3 | texture misc/r_resdupe.png | RESEARCHER2 | - | round | - | - | T | Research duplication lore. |
| CRIMSON | The Crimson Cult | 0,4 | 1 (0 clamped) | none | eldritch object item meta 1 | - | - | stub, hidden, round, special | +3 to research | - | T | Crimson cult lore. Registered in initBasicResearch, so category BASICS, not ELDRITCH. |

Counts (BASICS): 19 rows registered in initBasicResearch (ASPECTS, PECH, NODES, WARP, RESEARCH, KNOWFRAG, THAUMONOMICON, ORE, PLANTS, ENCHANT, NODETAPPER1, NODEPRESERVE, NODEJAR, NODETAPPER2, RESEARCHER1, DECONSTRUCTOR, RESEARCHER2, RESEARCHDUPE, CRIMSON). No conditional rows.

## ELDRITCH

| key | name | col,row | cplx | aspects | icon | parents | hidden parents | flags | warp | triggers | pages | unlocks |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| ELDRITCHMINOR | Eldritch Epiphany | 1,0 | 1 (0 clamped) | none | texture misc/r_eldritchminor.png | - | - | hidden, round, special | - | - | T X(VoidSeed) | Eldritch entry point; the void seed recipe. |
| ELDRITCHMAJOR | Eldritch Revelation | -1,0 | 1 (0 clamped) | none | texture misc/r_eldritchmajor.png | - | - | stub, hidden, round, special | - | - | T T | Major eldritch lore. |
| OCULUS | Opening the Eye | -2,2 | 1 | MIND 3, DARKNESS 3, EXCHANGE 3, TRAVEL 6, ELDRITCH 6 | eldritch object item meta 0 | CRIMSON, ELDRITCHMAJOR | - | round, concealed, special | +6 to research | - | T I(EldritchEye) T | Eye-opening recipe. |
| ENTEROUTER | The Outer Lands | -3,4 | 1 | none | texture misc/r_outer.png | OCULUS | - | stub, hidden, round | - | - | T | Outer lands lore. |
| OUTERREV | Revelations in the Outer Lands | -5,3 | 1 | ELDRITCH 4, MIND 4 | texture misc/r_outerrev.png | ENTEROUTER | - | lost, secondary, special | - | item triggers: eldritch block meta 5 and meta 10 | T | Lost node; unlocked by the two eldritch block variants. |
| PRIMPEARL | Primordial Pearl | 0,4 | 1 | AIR 8, EARTH 8, FIRE 8, WATER 8, ORDER 8, ENTROPY 8 | eldritch object item meta 3 | ELDRITCHMINOR | - | lost, secondary, special | - | item trigger: eldritch object meta 3 | T T | Lost pearl item. |
| PRIMNODE | Primordial Node Manipulation | 0,6 | 1 | AURA 1, MAGIC 1, ORDER 1, ENTROPY 1 | texture misc/r_nodes_2.png | PRIMPEARL | - | secondary | +1 to research | - | T | Primordial node lore. |
| ADVALCHEMYFURNACE | Advanced Alchemical Furnace | -2,6 | 1 | AURA 1, MAGIC 1, ORDER 1, ENTROPY 1 | metal device block meta 3 | PRIMPEARL, DISTILESSENTIA, VISPOWER | - | secondary | - | - | T A(AdvAlchemyConstruct) T Lst(AdvAlchemyFurnace) | Advanced alchemical furnace. |
| PRIMALCRUSHER | Primal Crusher | 2,5 | 2 | MINE 6, TOOL 6, ENTROPY 6, VOID 6, WEAPON 6, ELDRITCH 6, GREED 6 | primal crusher item | PRIMPEARL | VOIDMETAL, ELEMENTALPICK, ELEMENTALSHOVEL | concealed | - | - | T I(PrimalCrusher) T | Primal crusher tool. |
| SANITYCHECK | Sanity Check | 2,2 | 1 | MIND 5, ELDRITCH 3, SENSES 5 | sanity checker item | ELDRITCHMINOR | - | - | - | - | T I(SanityCheck) | Sanity checker. |
| VOIDMETAL | Void metal | 2,-2 | 2 | METAL 3, ELDRITCH 3, DARKNESS 3, VOID 5 | resource item meta 16 | THAUMIUM, ELDRITCHMINOR | - | - | - | - | T X(VoidMetal) T C(VoidAxe) C(VoidSword) C(VoidPick) C(VoidShovel) C(VoidHoe) C(VoidHelm) C(VoidChest) C(VoidLegs) C(VoidBoots) | Void metal ingot and the void tool and armor recipes. |
| ESSENTIARESERVOIR | Advanced Essentia Storage  | 4,-3 | 2 | WATER 5, VOID 3, EXCHANGE 3, MAGIC 5, VOID 5 | essentia reservoir block | VOIDMETAL, CENTRIFUGE, INFUSION | - | - | - | - | T I(EssentiaReservoir) T | Essentia reservoir. VOID is listed twice in the aspect list (3 then 5); the add behavior of AspectList is unverified. Name has a trailing space. |
| CAP_void | Void metal Wand Caps | 5,-1 | 3 | VOID 5, ELDRITCH 5, TOOL 3, MAGIC 3, AURA 3 | wand cap item meta 7 | CAP_thaumium, VOIDMETAL | - | concealed | +1 to research | - | T A(WandCapVoidInert) I(WandCapVoid) | Void wand cap. |
| ARMORVOIDFORTRESS | Void Thaumaturge Robes | 0,-3 | 3 | ARMOR 5, ELDRITCH 3, CLOTH 3, DARKNESS 3, VOID 5 | void robe helmet item | VOIDMETAL, ENCHFABRIC, ELDRITCHMAJOR | - | concealed, secondary | - | - | T I(VoidRobeHelm) I(VoidRobeChest) I(VoidRobeLegs) | Void robe set. |
| FOCUSPRIMAL | Wand Focus: Primal | 4,1 | 2 | AIR 6, WATER 6, FIRE 6, EARTH 6, ORDER 6, ENTROPY 6, MAGIC 6 | primal focus item | ELDRITCHMINOR | - | concealed | +2 to research, +1 to the focus item | - | T A(FocusPrimal) | Primal focus for wands. |
| ROD_primal_staff | Staff Core of the Primal | 6,2 | 3 | AIR 9, EARTH 9, FIRE 9, WATER 9, ORDER 9, ENTROPY 9, TOOL 9, MAGIC 12 | wand rod item meta 100 | FOCUSPRIMAL | ROD_silverwood_staff, ROD_bone_staff, ROD_greatwood_staff, ROD_blaze_staff, ROD_reed_staff, ROD_obsidian_staff, ROD_quartz_staff, ROD_ice_staff | hidden | +3 to research, +1 to the rod item | entity Thaumcraft.PrimalOrb; item primal focus | T I(WandRodPrimalStaff) | Primal staff core. |

Counts (ELDRITCH): 16 rows registered in initEldritchResearch (no conditional rows). ENCHFABRIC (ARMORVOIDFORTRESS parent) is registered outside this range (unverified).

## Counts for this part (rows written vs registered entries)

| category | rows written | registered in init | conditional rows |
|---|---|---|---|
| ALCHEMY | 35 | 35 | 8 (PURECOPPER, PURETIN, PURESILVER, PURELEAD, TRANSCOPPER, TRANSTIN, TRANSSILVER, TRANSLEAD) |
| GOLEMANCY | 39 | 39 | 0 |
| BASICS | 19 | 19 | 0 |
| ELDRITCH | 16 | 16 | 0 |

Total: 109 rows across the four categories.

## Ranges finished

- ConfigResearch 1537-3112 (ALCHEMY 1537-2053, GOLEMANCY 2055-2609, BASICS 2611-2833, ELDRITCH 2835-3112). All read in full.

## Unclear

- ResearchPage(String key, String title) two-argument form (golem upgrade pages on TRAVELTRUNK, COREUSE, COREHARVEST, COREGUARD, COREFISHING, CORELIQUID) is not decoded here; the page type is unverified.
- Recipe-map casts (CrucibleRecipe, IArcaneRecipe, InfusionRecipe, IRecipe, List) are copied as written; the recipe names are map keys, not confirmed recipes.
- AspectList.add called twice for VOID in ESSENTIARESERVOIR; the combination rule is unverified.
- Parents referenced by key but registered outside this range (ENCHFABRIC, VISPOWER, ELEMENTALAXE, ELEMENTALPICK, ELEMENTALSHOVEL, VOIDMETAL, TALLOW) were not checked here.
- CRIMSON is registered in initBasicResearch, so it is listed under BASICS, not ELDRITCH.
