# forestry map_goods: storage, mail, food, pipes, compat

Sources. NEW = forestry_1.7.10-4.2.16.64 (wins where both share a feature). OLD = `assets/decompiled/forestry` (1.4.7 / 2.0.0.11 as given). Numbers are from the Java as read. Vanilla names are resolved from `target/fleet/mcp/fields.csv` and `methods.csv`. "not found" means not in the Java read.

### PluginStorage (NEW)
`forestry/plugins/PluginStorage.java:71-477`, 17 methods. `setupAPI` 85-118 creates `CrateRegistry` and `BackpackInterface`, sets 6 `backpackItems` lists and registers 8 `BackpackDefinition`s (apiarist and lepidopterist only if the module is on). `setDefaultsForConfig` 179-334 fills the accept lists. `registerRecipes` 435-462. `createCrateRecipes` 372-389 makes one crating and one uncrating recipe per registered crate (`addCrating` 391-395, `addUncrating` 397-400).

### ItemRegistryStorage (NEW)
`forestry/storage/items/ItemRegistryStorage.java:14-69`. Registers `crate` (ItemCrated, 15) and 14 backpack items (lines 31-68): apiaristBag and lepidopteristBag (`ItemBackpackNaturalist`), then miner, digger, forester, hunter, adventurer, builder, each T1 and T2 (`ItemBackpack`).

### ItemBackpack, BackpackDefinition, enums (NEW)
`forestry/storage/items/ItemBackpack.java:36-287` (25 methods). `getSlotsForType` 231-241: APIARIST 125, T2 45, T1 15 (default 15). `getBackpackSize` 164-166. Enums: `EnumBackpackType` {APIARIST, T1, T2}; `BackpackMode` {NORMAL 0, LOCKED 1, RECEIVE 2, RESUPPLY 3} (`BackpackMode.java:3-8`). `BackpackDefinition.java:17-218` (20 methods): fields name, primaryColor, secondaryColor, and sets of valid stacks, ore ids, item classes, block classes. Subclasses `BackpackDefinitionApiarist` and `BackpackDefinitionLepidopterist` (197-217) are naturalist definitions. Lepidopterist's backpack uses type APIARIST (paged inventory, `ItemRegistryStorage.java:43`).

### Backpack pickup, modes and resupply (NEW)
The mode is the backpack's meta (damage): `getMode` 243-252: meta 0 NORMAL, 1 LOCKED, 2 RECEIVE, 3 or more RESUPPLY.

- **Pickup** `PickupHandlerStorage.onItemPickup` 14-43. Skipped when the player's open container is `ContainerBackpack` or `ContainerNaturalistBackpack`. Order: (1) `topOffPlayerInventory` 45-63 fills the player's partly filled stacks of the same item first (slot order, first stack that takes all wins); (2) the player's inventory slots are walked in order and every `ItemBackpack` whose definition accepts the item gets `ItemBackpack.tryStowing`, until the stack is empty. Returns true when all of it is taken.
- **Stow** `tryStowing` 85-105: a LOCKED pack returns the stack unchanged. Otherwise `BackpackStowEvent` (cancelable), then `InventoryUtil.moveItemStack` into the pack.
- **Switching modes**: a plain right-click opens the GUI (`onItemRightClick` 61-71). Sneak + right-click in the air: `switchMode` 107-116 cycles NORMAL, LOCKED, RECEIVE, RESUPPLY, NORMAL; RESUPPLY is skipped when `Config.enableBackpackResupply` is off. Sneak + right-click on a block: `evaluateTileHit` 123-142. An inventory with no slots is consumed and does nothing. RECEIVE pulls every item the pack accepts out of the chest (`tryChestReceive` 154-162). Any other mode pushes all pack stacks into the chest (`tryChestTransfer` 144-152). LOCKED does not stop this push; only pickup checks LOCKED.
- **Resupply** `ResupplyHandler.resupply` 31-57, called from `TickHandlerCoreServer.onWorldTick` (phase END, each player, only when `Config.enableBackpackResupply`). It acts only when the player's open container is `ContainerPlayer`. For each backpack in the main inventory in RESUPPLY mode: the meta counts up by 1 per tick from 3 to 40 (37 ticks). At 40 it acts every tick: posts `BackpackResupplyEvent` (cancelable), then each backpack slot that holds a stack gives one item to one partly filled matching stack in the player's inventory (`topOffPlayerInventory` 59-73). The counter is never reset at 40; switching the mode replaces the meta, which restarts the count.
- Slots per tier: APIARIST 125, T2 45, T1 15 (above).

### Crates (NEW)
`forestry/core/items/ItemCrated.java:15-62`. Constructor `ItemCrated(ItemStack contained, boolean usesOreDict)`. `onItemRightClick` (`onItemRightClick` 32-45) takes 1 crate and drops 9 of the contained stack with a 40-tick pickup delay; with no contained stack it does nothing. Name: "Crate" when empty, else "Crated %s" (`for.item.crated.grammar`). `CrateRegistry.java:13-56` (`registerCrate(stack|item|block, uid[, oreDict])`).

Crate process:
- A crate holds 9 items.
- Packing (carpenter, `addCrating` 391-395): "###" "###" "###" of the uncrated item plus an empty crate (`items.crate`) makes the crate. Water 100 mB, 5 ticks.
- Unpacking (carpenter, `addUncrating` 397-400): 1 crate gives 9 of the item (its meta kept). No fluid, 5 ticks.
- `createCrateRecipes` makes one pair per registered crate.

Crate registrations. Every `registerCrates` in NEW (found with `make java-find`):

| source | crates | content |
|---|---|---|
| ForestryPlugin 48-49 (base) | 0 | empty |
| PluginCore 100-154 | 52 | Forestry's own: peat, apatite, fertilizer compound, mulch, phosphor, ash, tin, copper and bronze ingots (oredict), humus soil and bog earth soil (blocks.soil). Vanilla: wheat minecraft:wheat; cookies minecraft:cookie; redstone minecraft:redstone; lapis minecraft:lapis_lazuli (dye meta 4); reeds minecraft:sugar_cane; clay minecraft:clay_ball; glowstone minecraft:glowstone_dust; apples minecraft:apple; netherwart minecraft:nether_wart; charcoal minecraft:charcoal (coal meta 1); coal minecraft:coal (meta 0); seeds minecraft:wheat_seeds; potatoes minecraft:potato; carrots minecraft:carrot; wood minecraft:oak_log, spruce minecraft:spruce_log, birch minecraft:birch_log, jungle minecraft:jungle_log (log meta 0 to 3); acacia minecraft:acacia_log, dark oak minecraft:dark_oak_log (log2 meta 0 and 1); cobblestone minecraft:cobblestone; dirt minecraft:dirt; podzol minecraft:podzol (dirt meta 2); stone minecraft:stone; brick minecraft:bricks; cacti minecraft:cactus; sand minecraft:sand; red sand minecraft:red_sand (sand meta 1); obsidian minecraft:obsidian; netherrack minecraft:netherrack; soulsand minecraft:soul_sand; sandstone minecraft:sandstone; netherbrick minecraft:nether_bricks; mycelium minecraft:mycelium; gravel minecraft:gravel; saplings minecraft:oak_sapling, spruce_sapling, birch_sapling, jungle_sapling, acacia_sapling, dark_oak_sapling (sapling meta 0 to 5) |
| PluginApiculture 344-366 | 20 | Forestry's own: beeswax, pollen cluster (normal and crystalline), propolis, honeydew, royal jelly, refractory wax, 13 honeycomb types (honey, cocoa, simmering, stringy, frozen, dripping, silky, parched, mysterious, powdery, wheaten, mossy, mellow) |
| PluginArboriculture 160-169 | 7 | Forestry's own fruits: cherry, walnut, chestnut, lemon, plum, papaya, dates |
| PluginIC2 189-214 | 6 | IC2 items (needs IC2): resin, rubber, scrap, matter (UUM), silver ingot and bronze ingot (oredict) |
| PluginNatura 98-196 | 36 | Natura items (needs Natura): 8 berries, barley, 8 natura saplings, 5 rare saplings, potash apple, 3 glowshrooms, 5 logs (4 + willow), bloodwood, 2 darkwood/fusewood, heatsand, tainted soil |

`PluginManager.java:188` calls every plugin's `registerCrates`. No other plugin registers crates. Crated names are "Crated %s" with the contained name resolved at runtime. The 79 Forestry and vanilla crates are JSON items; the 42 IC2 and Natura crates are the feature `compat_crates`.

OLD: `PluginForestryStorage.registerCrates` 366-367 is empty; crates come from the IC2 plugin (`initCrates` 160-173).

### Storage (OLD)
`PluginForestryStorage.java:34-429` (18 methods). `registerItems` 135-184: apiarist (config 13048), and T1/T2 pairs: miner 13049/13088, digger 13050/13089, forester 13051/13090, hunter 13052/13091, adventurer 13096/13097, builder 13106/13107. No lepidopterist, no naturalist paging. `registerBackpackItems` 187-282: accept lists per backpack (miner 18 stacks, digger 12, forester 17, hunter 30, builder 17; adventurer none). `registerRecipes` 285-345.

### Mail: PluginMail, registry, enums (NEW)
`forestry/plugins/PluginMail.java:31-135` (8 methods). `preInit` 50-63 adds the `/forestry mail` command and the mail alert event handler when enabled, and sets 3 machine definitions on the mail block: MAILBOX faces (0,1,2,2,2,2,0,7), TRADESTATION (0,1,2,3,4,4,0,7), PHILATELIST (0,1,2,3,2,2,0,7). `registerRecipes` 82-129. `ItemRegistryMail.java:5-9`: stamps, letters, catalogue. `BlockRegistryMail.java:6-8`: one block `mail` (`BlockMail`, `ItemBlockForestry`). `BlockMailType.java:11-40`: MAILBOX (TileMailbox), TRADESTATION (TileTrader), PHILATELIST (TileStampCollector), meta = ordinal 0-2.

### Mail: letters, postage, delivery (NEW)
- **Postage owed**: `Letter.requiredPostage` 141-151: 1, plus one for each filled attachment slot. Each attachment adds 1n.
- **Paid**: `Letter.isPostPaid` 128-138: the sum of (stamp value x count) must reach the required postage. Stamp values come from `EnumPostage` (`forestry/api/mail/EnumPostage.java:3-23`: P_0 0, P_1 1, P_2 2, P_5 5, P_10 10, P_20 20, P_50 50, P_100 100, P_200 200). Only P_1 to P_100 have stamps.
- **Lodging** `PostOffice.lodgeLetter` 114-147, in this order: already processed gives ALREADY_MAILED; not postpaid gives NOT_POSTPAID; not mailable gives NOT_MAILABLE. Then each recipient's carrier `deliverLetter`; the first state that is not OK is returned. On OK, `collectPostage` 150-157 adds each stamp's count to `collectedPostage` by postage tier, and the post office saves.
- **Carriers**: `PostalCarrier.deliverLetter` 49-51. A TRADER recipient goes to the trade station's `handleLetter` (NO_MAILBOX if there is none). A player recipient goes to the POBox `storeLetter` 58-74: NO_MAILBOX if there is no box, MAILBOX_FULL if its 84 slots are full, else OK, and the player gets a POBox info packet.
- **Delivery interval**: not found; none in this code. Lodging is immediate, with no timer in `PostOffice` or `PostalCarrier`.
- **Mailbox send**: `TileMailbox.openGui` 36-50 with a letter in hand calls `tryDispatchLetter` 69-79 (lodge with doLodge true). On success one letter is taken from the held stack. On failure the player gets the chat "for.chat.mail.<state>" and keeps the letter. Without a letter in hand, the mailbox GUI opens (84 letter slots, `ContainerMailbox` SLOT_LETTERS_COUNT). `updateServerSide` 53-58 links the owner's POBox once.
- **Unpaid mail**: NOT_POSTPAID. Nothing is lodged and nothing is charged; the letter stays with the sender.

### Trade station (NEW)
`forestry/mail/TradeStation.java:144-244` (`handleLetter`, the per-trade logic). Virtual stations skip the paper, trade-good, buffer and stamp checks; the offer check always applies.
- Paper: 1 per trade, 2 when the owner gets a notice. Missing gives INSUFFICIENT_PAPER.
- Offer: the letter's attachments must match the offer in station slots 1-4 (`containsSets`). None gives INSUFFICIENT_OFFER.
- Trade goods: slot 0 must fill at least one order, else INSUFFICIENT_TRADE_GOOD. The buffer must have room, else INSUFFICIENT_BUFFER.
- Postage: the reply's required postage (1 plus its attachments, one trade good per order, plus surplus attachments) is paid from the station's stamps, else INSUFFICIENT_STAMPS.
- Per trade: the reply letter (one attachment per order) is lodged through the post office (RESPONSE_NOT_MAILABLE if that fails). Then the offer items go back into the station inventory, and one paper, the stamps and the trade goods are removed.
- Owner notice: a second letter goes to the owner with one P_1 stamp (1n), costing another paper and stamp.

### Stamp collector (NEW)
`forestry/mail/tiles/TileStampCollector.java:15-50`. Every 20 ticks (`updateOnInterval(20)`) it takes one stamp from the post office: any stamp when slot 0 (the filter) is empty, otherwise one of the filter stamp's postage tier. It stows that stamp into the 27 buffer slots (1-27). Its GUI is `GuiStampCollector`.

### Stamps (NEW)
`forestry/mail/items/EnumStampDefinition.java:10-72`: 7 values (table below). `ItemStamps` (ItemOverlay, `getPostage` 15-23) and `ItemLetter` (ItemWithGui; right-click opens the letter GUI only when the stack is 1, `onItemRightClick` 30-40): outlined only. `ItemCatalogue` (ItemWithGui): outlined only.

### Food: PluginFood, ItemRegistryFood, beverages (NEW)
`forestry/plugins/PluginFood.java:18-55`. `preInit` 34-49 registers the Short Mead and Mead liquid containers (1000 mB each, into an empty bottle), adds pollen-cluster ingredients ("Strong Curative" normal, "Weak Curative" crystalline) and infuser mixtures: `addMixture(meta, ingredient, effect)`: normal pollen cluster, meta 1, strongAntidote; crystalline pollen cluster, meta 1, weakAntidote. `registerRecipes` 52-54 (infuser).

Items (`ItemRegistryFood.java:9-20`):

| item | hunger | saturation | use | effects |
|---|---|---|---|---|
| honeyed slice | 8 | 0.6 | food | none |
| honey pot | 2 | 0.2 | drink | none |
| ambrosia (`ItemAmbrosia` 7-17) | 8 | 0.6 | drink, always edible | regeneration for 40 ticks, level 0, chance 1.0 (every eating) |
| mead short (meta 0) | 1 | 0.2 | beverage, 32 ticks, always edible | from the stack's NBT only |
| mead curative (meta 1) | 1 | 0.2 | beverage, 32 ticks, always edible | from the stack's NBT only |
| mead (meta 2) | 10 | 0.1 | beverage, 32 ticks, always edible | from the stack's NBT only |

Beverage detail: `EnumBeverage.java:10-89`, the meta is the ordinal (`ItemBeverage.get` 132-134 uses `beverage.ordinal()`). Liquid colours are in the enum. The beverage's effects are the list in its NBT (`BeverageEffect.loadEffects` 45-69). `ItemBeverage.onFoodEaten` (`onFoodEaten` 34-56) gives the bottle back and then, on the server only, runs each effect's `doEffect`.

Beverage effects (`BeverageEffect.java:13-89`, `BeverageEffectDrunk` 8-25, `BeverageEffectAntidote` 7-31):
- weakAlcoholic (id 10, chance 0.2): confusion (`confusion`) for 500 ticks, level 0, per chance roll on each drink.
- weakAntidote (id 20, chance 0.5): removes poison (`poison`) when a roll is below 0.5. Level "II".
- strongAntidote (id 21, chance 1.0): removes poison every time. Level "III".

The base stack in `ItemRegistryFood` 16-19 is given weakAlcoholic, but only on a template stack that is discarded. `get()` and the creative list (`getSubItems` 89-95) add no NBT. So a beverage has effects only when something writes them, which is the infuser.

Infuser (reachable): recipe "X","#","X" ('#' iron ingot, 'X' bronze ingot, NEW), as in the goods recipes. `ItemInfuser` (ItemWithGui 10-20) opens `GuiInfuser` and `ContainerInfuser` over `ItemInventoryInfuser`. Process: `InfuserMixtureManager.getSeasoned` 64-82 takes the base beverage's effects, appends the effect of every matching mixture (`getMatchingMixtures` 34-44), and sets the output meta to the heaviest matching mixture's meta (meta 1 = mead curative). Pollen is accepted when `isIngredient` 24-32 is true. Result: a curative mead carrying strongAntidote (normal pollen) or weakAntidote (crystalline pollen). The GUI slot layout and tick time are not read.

### Pipes: PluginPropolisPipe (OLD only)
`PluginPropolisPipe.java:27-109` (OLD). Config category "pipes", id `propolisPipe` default 14000. `postInit` 52-64 loads the BuildCraft Transport proxy and calls `initPropolisPipe` and `registerCraftingPropolis`. `forestry/pipes/proxy/ProxyPipes.java:14-26`: creates pipe item `PipeItemsPropolis` named "Apiarist's Pipe" (14-16); recipe "#X#" with '#' propolis (meta 0) and 'X' BuildCraft `pipeItemsDiamond` (24-26). NEW has no propolis pipe. The pipe body (PipeItemsPropolis) is not read.

### Backpacks
| id | name (lang) | primary colour (decimal) | accepts | slots |
|---|---|---|---|---|
| apiarist_bag | Apiarist's Backpack | 12882493 | apiary items (naturalist definition, `BackpackDefinitionApiarist`) | 125 (APIARIST) |
| lepidopterist_bag | Lepidopterist's Backpack | 10050353 | butterfly items (naturalist) | 125 (APIARIST) |
| miner_bag / miner_bag_t2 | Miner's Backpack / Miner's Woven Backpack | 3545213 | 6 stacks + ore dict patterns `(ore\|dust\|gem\|ingot\|nugget\|crushed\|cluster\|denseore)[A-Z].*` + runtime list | 15 / 45 |
| digger_bag / digger_bag_t2 | Digger's Backpack / Digger's Woven Backpack | 3554501 | 10 stacks + dict cobblestone, stone, sand, `(stone)[A-Z].*` except stoneRod | 15 / 45 |
| forester_bag / forester_bag_t2 | Forester's Backpack / Forester's Woven Backpack | 3437607 | 13 stacks + dict logWood, stickWood, woodStick, saplingTree, `(crop\|seed\|tree)[A-Z].*` | 15 / 45 |
| hunter_bag / hunter_bag_t2 | Hunter's Backpack / Hunter's Woven Backpack | 4268565 | 37 stacks | 15 / 45 |
| adventurer_bag / adventurer_bag_t2 | Adventurer's Backpack / Adventurer's Woven Backpack | 8370370 | runtime list only (not read) | 15 / 45 |
| builder_bag / builder_bag_t2 | Builder's Backpack / Builder's WovenBackpack | 14498362 | 22 stacks + 2 apiary blocks (candle, stump) + dict stone, plankWood, stairWood, slabWood, fenceWood, glass, blockGlass, paneGlass + `(block\|paneGlass\|slabWood\|stainedClay\|stainedGlass)[A-Z].*` | 15 / 45 |

Secondary colours: the 2-argument constructor is used for all six tiers; the secondary value is not read (not found). T1 and T2 of one backpack share a definition, so accepts are identical. OLD: same primary colours and T1/T2 pairs; OLD accept lists are the runtime lists in `registerBackpackItems` (counts above); OLD adventurer has none.

### Crate and backpack recipes (NEW)
Crate recipes are dynamic (above). Stamps, letters and the rest are in the goods recipes.

### Compat plugins
NEW: `forestry/plugins/compat/*`. OLD: `forestry/plugins/Plugin*.java`. "Adds" lists the Java's effect. Partially read methods are marked.

| plugin (NEW) | registration read | adds | needs |
|---|---|---|---|
| PluginAgriCraft | registerRecipes 39-90 | seed oil from 31 "seed*" items (squeezer, seed amount from setting); farm orchard crop (7) | AgriCraft |
| PluginBiomesOPlenty | doInit 55-71, registerRecipes 74-81, registerBackpackItems 193-212 | saplings, persimmon, flowers (apiary), farm crops and fermenter/squeezer (helpers 83-146 not read); backpack: miner 4 blocks, digger 8, forester petals | BiomesOPlenty |
| PluginBuildCraftFuels | doInit 34-45 | ethanol fuel (40 power, 15000 x combustion setting), ice coolant (6 x water cooling) | BuildCraft |
| PluginBuildCraftRecipes | registerRecipes 30-32 | refinery: biomass 4 mB to ethanol 1 mB, 100 ticks, energy 1 | BuildCraft |
| PluginBuildCraftStatements | doInit 38-40 | registers trigger provider (statements not read) | BuildCraft |
| PluginBuildCraftTransport | registerRecipes 34-42 | shapeless pipeWaterproof from beeswax | BuildCraft Transport |
| PluginChisel | registerRecipes 25-33 | digger backpack accepts granite, limestone, marble, andesite, diorite (IMC) | Chisel |
| PluginEnderIO | doInit 34-45 | ethanol fuel (40, same setting), ice coolant 6.0 (IMC fluidFuel:add, fluidCoolant:add) | EnderIO |
| PluginErebus | registerRecipes 31-44 | squeezer: erebus honey drip (meta 21) to 100 mB honey, 10 ticks, remnant propolis | Erebus |
| PluginExtraUtilities | doInit 43-51, registerRecipes 54-60 | farm ender lily (meta 0, growth 7), solder managed-farm circuit with ender tube | ExtraUtilities |
| PluginGrowthCraft | registerRecipes 43-142 | seed oil from apple, grape, hop, rice seeds; juice from grapes; fermenter hops, bamboo; centrifuge comb to beeswax, honey drop, honeydew; backpack forester entries | GrowthCraft (Apples, Grapes, Hops, Rice, Bamboo, Bees) |
| PluginHarvestCraft | registerRecipes 46-344 (read 46-100 only) | berries, fruits, tree fruits, trees, herbs, spices, vegetables: farm and squeezer entries | HarvestCraft |
| PluginIC2 | preInit 111-142, doInit 146-162, registerBackpackItems 166-185, registerCrates 189-214, registerRecipes 218-313 | BLOCKS: engine ELECTRIC and GENERATOR (EngineDefinition, `BlockRegistryEnergy.engine`); ITEM-LEVEL: circuit layout engine.tin, circuits choke 1, efficiency 1, boost 1 and 2; crates (above); rubber chain (fabricator, centrifuge propolis to resin, fuel can bottling, bronze biogas fuel); forester backpack resin, rubber, sapling, leaves; solder recipes | IC2 (IndustrialCraft2) |
| PluginImmersiveEngineering | postInit 36-45 | hemp seed to seed oil; farm wheat hemp crop | ImmersiveEngineering |
| PluginMagicalCrops | postInit 41-237 (read 41-100) | seed lists (magic, elements, mod metals, souls, potions, beta seeds) feeding farms and squeezer (helper 239-257 not read) | MagicalCrops |
| PluginMineFactoryReloaded | registerRecipes 43-59 | propolis from rubber raw (only when IC2 is off), rubber sapling fermenter, farmArboreal IMC | MineFactoryReloaded |
| PluginNatura | preInit 62-95, registerCrates 98-196, registerRecipes 199-276 | saplings (fermenter, farmArboreal IMC); berries, barley, netherfood, logs crates (36); moistener barley to mouldy wheat; seed oil; juice; compost | Natura |
| PluginPlantMegaPack | registerRecipes 45-432 (read 45-100 only) | bamboo, land crops, desert cacti and flowers, flower lists | PlantMegaPack |
| PluginRotaryCraft | registerRecipes 38-53 | canola seed to seed oil (amount / 16); farm wheat and orchard | RotaryCraft |
| PluginWitchery | registerRecipes 46-100 | witch sapling fermenter, acceptable flowers, garlic farm, seed oil from 6 seeds | Witchery |
| OLD PluginBuildCraft | doInit 65-85, initStoneGear 125-131, initWaterproof 133-142 (initLiquids 91-115 not read) | iron engine ice coolant, biofuel fuel (5 power, 40000 burn), biomass refinery, stone gear, pipeWaterproof recipe | BuildCraft |
| OLD PluginIC2 | doInit 72-99, initRubberChain 127-158, initCrates 160-173, registerBackpackItems 175-185 | crates, rubber chain, forester backpack entries; initFermentation 101-110 and initLiquidContainers 112-125 not read | IC2 |
| OLD PluginEE | postInit 48-91 | 3 bee mutations (darkened, reddened, omega) from EE blocks (eeStone meta 8, 9), jubilance providers; registers no item | EE (Equivalent Exchange) |
| OLD PluginFarmCraftory | doInit 74-129 | farm items for wheat and vegetable farms from FarmCraftory seeds and crops | FarmCraftory |

### Goods recipes
NEW (registered in this scope):
| recipe | shape / ingredients | output | fluid | time |
|---|---|---|---|---|
| apiarist_bag | "X#X","VYV","X#X": '#' minecraft:wool (block, no meta given), 'X' minecraft:string, 'V' stickWood, 'Y' apicultureChest | 1 | none | none |
| lepidopterist_bag (if module on) | as above, V stickWood, Y LEPICHEST | 1 | none | none |
| miner_bag T1 | as above, '#' wool, 'X' string, 'V' ingotIron, 'Y' chestWood | 1 | none | none |
| digger_bag T1 | as above, V stone | 1 | none | none |
| forester_bag T1 | as above, V logWood | 1 | none | none |
| hunter_bag T1 | as above, V minecraft:feather | 1 | none | none |
| adventurer_bag T1 | V minecraft:bone | 1 | none | none |
| builder_bag T1 | V minecraft:clay_ball | 1 | none | none |
| 6 T2 backpacks (if FACTORY on) | "WXW","WTW","WWW": 'X' gemDiamond, 'W' woven silk, 'T' the T1 backpack | 1 each | water 1000 | 200 |
| crate from wood (if FACTORY on) | " # ","# #"," # ": '#' logWood | 24 crates | water 1000 | 20 |
| crate packing, per registered crate | "###" x3 of the uncrated item, box = empty crate | 1 crate | water 100 | 5 |
| crate unpacking, per registered crate | 1 crate | 9 of the item | none | 5 |
| letters (shapeless) | paper + propolis wildcard (or honeyDrop fallback) | 1 | none | none |
| stamps (x7, if crafting stamps on, not in collector list) | "XXX","###","ZZZ": X ingredient, # paper, Z honey drop (fallback glue) | 9 | none | none |
| stamps carpenter (x7) | "XXX","###": X ingredient, # paper | 9 | seed oil 300 | 10 |
| paper from letters | "###", '#' letters wildcard | 1 paper | none | none |
| letters carpenter | "###","###": '#' woodPulp | 1 | water 250 | 10 |
| catalogue (shapeless) | stamps wildcard + minecraft:book | 1 | none | none |
| mailbox | " # ","#Y#","XXX": '#' ingotTin, 'X' chestWood, 'Y' sturdyCasing | 1 | none | none |
| trade station | "Z#Z","#Y#","XWX": '#' tube bronze, 'X' chestWood, 'Y' sturdyCasing, 'Z' tube iron, 'W' refined circuit board | 1 | none | none |
| infuser | "X","#","X": '#' ingotIron, 'X' ingotBronze | 1 | none | none |
| infuser mixtures (preInit) | normal pollen cluster to strongAntidote (meta 1); crystalline pollen cluster to weakAntidote (meta 1) | n/a | n/a | n/a |

Stamps (`EnumStampDefinition`, NEW):
| stamp | postage | crafting ingredient | primary | secondary | OLD |
|---|---|---|---|---|---|
| 1n | P_1 | gemApatite | 4885671 | 16777215 | 1p |
| 2n | P_2 | ingotCopper | 15255572 | 16777215 | 2p |
| 5n | P_5 | ingotTin | 10225415 | 16777215 | 5p |
| 10n | P_10 | ingotGold | 8114616 | 16777215 | 10p |
| 20n | P_20 | gemDiamond | 16748593 | 16775133 | not in OLD |
| 50n | P_50 | gemEmerald | 6566359 | 16775133 | not in OLD |
| 100n | P_100 | minecraft:nether_star | 14102970 | 16775133 | not in OLD |

OLD recipes (differences only): backpack T1 shape same pattern with '#' amq.ae, 'X' up.K (string), 'Y' amq.ax (chest), apiarist adds `ForestryBlock.mill` meta 3; T2 carpenter 200 ticks, 1000 mB water, 'W' craftingMaterial meta 3. Stamps: 4 crafting and 4 carpenter recipes (10 ticks, seed oil 300 mB). Letters carpenter matches NEW. Paper from letters: 3 recipes (letter meta 3, 19, 35) where NEW has 1. Infuser matches NEW. Old total: 27 static recipes (NEW in scope: 36 static plus the crate pairs).

### Goods hazards and hooks
- Backpack pickup (`IPickupHandler.onItemPickup`) and resupply (`IResupplyHandler.resupply`, once per world tick per player): the engine must call them for auto-stow and auto-refill; modes NORMAL, LOCKED, RECEIVE, RESUPPLY; config `enableBackpackResupply` gates resupply and the RESUPPLY mode.
- Backpack right-click GUI and the paged naturalist inventory (ContainerNaturalistBackpack, IGuiSelectable): needs a paged item GUI.
- Crate use (right-click drops 9 items) and oredict-based crates (tin, copper, bronze, silver, brass).
- Mail: world-saved post state (PostRegistry, PostOffice, POBox), a save hook (SaveEventHandlerMail), a periodic mail alert handler, the `/forestry mail` command tree (trades, virtualize), packets (letter info request and response, letter text set, trader address request and response, POBox info), and triggers (stamps, paper, postage, buffer).
- Trade station: named stations (must be unique, alphanumeric), virtual mode.
- Food: liquid containers (registerLiquidContainer), always-edible beverages with heal and saturation, beverage effects, the infuser GUI.
- Propolis pipe (OLD only): BuildCraft Transport pipe item created via the proxy; needs BuildCraft at runtime.
- Compat: IMC messages ("add-farmable-sapling", "add-backpack-items", "fluidFuel:add", "fluidCoolant:add") and runtime reflection on other mods' classes (OLD PluginBuildCraft, PluginEE, PluginFarmCraftory, PluginIC2): every such path needs its mod present and skips otherwise.
- API levels: not assessed (outside this read).

### Not read
PostalCarrier's trader path beyond handleTradeLetter, ItemStamps and ItemCatalogue bodies, Letter's other methods, the TradeStation helpers (containsSets use, countFillableOrders, countStorablePayment, getPostage, canPayPostage), ContainerInfuser and GuiInfuser slot layouts, InfuserMixture.matches, ItemForestryFood and ItemAmbrosia base classes beyond the constructors, PipeItemsPropolis, the OLD IC2 fermentation and container helpers, and the compat bodies noted above.
