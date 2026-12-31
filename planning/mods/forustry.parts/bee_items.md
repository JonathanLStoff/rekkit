# Forustry slice: bee_items

Sources: NEW = forestry_1.7.10-4.2.16.64 (wins). Read this pass: ItemBeeGE, ItemRegistryApiculture, ItemHiveFrame, ItemArmorApiarist, ArmorApiaristHelper, ItemScoop, ItemHoneycomb, EnumHoneyComb, EnumHoneyDrop, EnumPollenCluster, EnumPropolis (outline colours), ItemBeealyzer, ItemInventoryAlyzer (analysis), ItemInventoryBeealyzer, GuiBeealyzer (whole), GuiAlyzer (only grep), ItemHabitatLocator, HabitatLocatorLogic, GuiHabitatLocator, ItemImprinter, GuiImprinter (outline + show), BlockBeehives, MaterialBeehive, TileSwarm, HiveDecorator, Hive, HiveDescription, HiveGen, HiveGenGround, HiveGenTree, HiveDescriptionSwarmer (method), ComponentVillageBeeHouse, VillageHandlerApiculture, ItemMinecartBeehouse, EntityMinecartBeehouse, EntityMinecartApiary, EntityBee (outline), ItemForustry (base). Not read: HiveDrop and IHiveDrop (genetics, drop numbers come from the map), ItemImprinter's inventory logic (ItemInventoryImprinter), GuiAlyzer pages 4 and 6 and overview, EntityMinecartBeeHousingBase, ItemBeealyzer's inventory slots beyond ItemInventoryAlyzer, ItemRegistry/ItemGE in core.

## Systems

### bee_items: bee gene items (queen, drone, princess, larvae)
`ItemBeeGE` (27-151), registered in `ItemRegistryApiculture` 12-15 as `beeQueenGE`, `beeDroneGE`, `beePrincessGE`, `beeLarvaeGE`. Ids: bee_queen_ge, bee_drone_ge, bee_princess_ge, bee_larvae_ge. One class, `EnumBeeType` selects the type.
- Stack size: queen, princess and larvae `setMaxStackSize(1)` (ctor 33-35). Drone keeps the default (64).
- Glint: `func_77623_v` returns true, always (115-117).
- Render: 3 render passes (`getRenderPasses` 3, 119-121). Pass colour = `species.getIconColour(pass)` when the stack has NBT (106-113); with no NBT the default primary colour is 16777215 (48-55). Icons per pass come from the species (`getIconFromSpecies`, 144-150); the item icon is the species icon for the type.
- Name (func_77653_i 57-72): no NBT gives the item's vanilla-style name. With NBT: first `bees.custom.<type>.<species>` if the lang has it; else the grammar `bees.grammar.<type>` with `%SPECIES` (species display name) and `%TYPE` (`bees.grammar.<type>.type`). Lang for larvae: `bees.grammar.larvae.type=Larvae`.
- Tooltip (75-88): for everything except drones, with NBT: yellow italic "pristine" when `individual.isNatural()`, else yellow "ignoble". Then the base ItemGE tooltip (not read). Analysed or not is not shown here; the genome's analysed state is in the species/genetics slice.
- Creative (90-103): `addCreativeItems(list, hideSecrets)` adds one stack per `getIndividualTemplates()` bee of this type, skipping secret species unless `Config.isDebug`. The creative tab uses hideSecrets = true. Count = one stack per species template (44 species, minus secret ones).
- `getIndividual` / `getSpecies` read the genome from the stack (BeeManager.beeRoot.getMember).

### bee_items: honey combs (17 metas)
`ItemHoneycomb` (13-68), registered as `beeComb` ("beeCombs"), OreDictionary `beeComb` wildcard. Id per meta in `EnumHoneyComb` (6-44). Ids: honey_comb (0), cocoa_comb (1), simmering_comb (2), stringy_comb (3), frozen_comb (4), dripping_comb (5), silky_comb (6), parched_comb (7), mysterious_comb (8), irradiated_comb (9), powdery_comb (10), reddened_comb (11), darkened_comb (12), omega_comb (13), wheaten_comb (14), mossy_comb (15), mellow_comb (16).
- Stack size: 64 (Item default). Max damage 0, not repairable, no durability (`func_77645_m` false, `isRepairable` false), so the meta is the only variant.
- Colours (primary / secondary, decimal, pass 0 / pass 1): honey 15258986 / 16752939; cocoa 6766614 / 16758315 (secret); simmering 9967897 / 16758315; stringy 13155943 / 12429630; frozen 16383999 / 10551295; dripping 14448147 / 16776960; silky 5277959 / 14548736; parched 14466579 / 16776960; mysterious 1447446 / 14719487 (secret); irradiated 15400947 / 15662848 (secret); powdery 15000804 / 16777215 (secret); reddened 4915200 / 6422759 (secret); darkened 3487029 / 3402699 (secret); omega 1644825 / 7196662 (secret); wheaten 16711567 / 16777215 (secret); mossy 2765587 / 8296761; mellow 8937472 / 16775520.
- Two render passes (`func_82790_a`, pass 0 primary, else secondary; `getRenderPasses` 2 from ItemForustryMultiPass).
- Name: unlocalized name + "." + enum name (`func_77667_c` 28-31).
- Creative (38-45): every meta, except secret ones unless `Config.isDebug`.
- Secret combs are not in the creative tab; the random comb picker (`getRandomComb`) skips them unless asked to include secrets (used by the village trade, which passes false).

### bee_items: honey drop, pollen, propolis, honeydew, royal jelly, wax cast
- Honey drop: `ItemOverlay` with `EnumHoneyDrop.VALUES` (`honeyDrop`, OreDictionary `dropHoney`). Metas: honey_drop (0, colours 15512621 / 15255572), charged_drop (1, 8389893 / 10225415, secret), omega_drop (2, 1644825 / 4885671, secret). Stack 64.
- Pollen cluster: `ItemPollenCluster` (`pollenCluster`, OreDictionary `itemPollen`, registered as "pollen"). Metas: pollen_cluster (0, 10652197 both passes), crystalline_pollen_cluster (1, 16777215 / 12975871). No secret. Stack 64.
- Propolis: `ItemPropolis` (`propolis`). Metas: propolis (0, primary 12956238), sticky_propolis (1, 13012567), pulsating_propolis (2, 2936241, secret), silky_propolis (3, 14548736). Stack 64.
- Honeydew (`honeydew`, `ItemForustry`, OreDictionary `dropHoneydew`), royal_jelly (`royalJelly`, `dropRoyalJelly`), wax_cast (`waxCast`, `ItemWaxCast`, an ICraftingPlan). All stack 64 with no variants.

### bee_items: apiarist armour (hat, shirt, pants, shoes)
`ItemArmorApiarist` (20-69) ×4, registered as apiaristHelmet (slot 0), apiaristChest (1), apiaristLegs (2), apiaristBoots (3). Ids: apiarist_hat, apiarist_chest_armour, apiarist_legs, apiarist_boots.
- Material `ArmorMaterial.CLOTH`, render index 0 (ctor 21-25). Max damage (durability) 100 (`func_77656_e(100)`). Armour points: the CLOTH material's reduction per slot (not read; the values are the vanilla material's and not restated here). Stack 1 (ItemArmor default). Not repairable (`func_82816_b_` false). Tab: apiculture.
- Tint: `func_82790_a` returns 16777215 (white), no glint (`func_77623_v` false).
- Texture: legs use `forustry:textures/items/apiarist_armor_2.png`, the other three use `apiarist_armor_1.png` (27-31).
- Protection (what it protects from): `protectEntity` and `protectPlayer` return true for any cause; `ArmorApiaristHelper` (10-54) asks each worn piece in order and counts the ones that answer true. The helper checks armour slots 1-4 (`wearsItems`, 35-40). This is the bee-hazard protection hook: any bee-related hazard the cause string names is blocked by an apiarist piece. The per-cause list is in the bee effects and housing slices.
- Pollination visibility: `canSeePollination` returns true only for the helmet (slot 0, 66-68).

### bee_items: scoop
`ItemScoop` (core/items, 6-14), registered in `ItemRegistryApiculture` 59-60 as `scoop`, `setHarvestLevel("scoop", 3)`.
- Durability 10 (`func_77656_e(10)`), stack 1, efficiency 4.0 on the proper material, tab apiculture, tool class none (ItemForustryTool base).
- Blocks it can harvest: any block whose "scoop" harvest level is at most 3. Beehives are harvestable at level 0 (BlockBeehives 38). The list of other blocks with a "scoop" level is not read.

### bee_items: beealyzer (analyser)
`ItemBeealyzer` (11-27, a ItemWithGui), `ItemInventoryBeealyzer` (11-20, extends ItemInventoryAlyzer with honey hints), `GuiBeealyzer` (23-240, extends GuiAlyzer), `GuiAlyzer` (core, 31-370).
- Slots (ItemInventoryAlyzer 20-27): 0 specimen; 1-4 and 6 analysed-result / analyse slots (SLOT_ANALYZE_1..4, SLOT_ANALYZE_5 = 6); 5 energy (the honey slot).
- Honey cost: analysing one unanalysed bee takes 1 honey drop or 1 honeydew from slot 5 (`isEnergy` 100-110), only while the apiculture module is enabled. With no honey the error NO_HONEY shows and nothing happens (`getErrorStates` 93-95). On success: `individual.analyze()`, the genome is written to the stack's NBT, the breeding tracker registers the primary and secondary species, one honey is removed from slot 5 (`func_70298_a(5,1)`), the specimen moves to slot 1 and slot 0 empties (`onSlotClick` 57-84).
- Pages (GuiBeealyzer.func_146976_a 38-75): the page is the slot index k of the first analysed bee found in slots 0-6 except 5 (k = 1, 2, 3, 4, 6 are page indices; 0 or none falls to the overview). Page 1 = species, life and flower stats; page 2 = climate and humidity; page 3 = produce and specialty; page 4 = mutations (in GuiAlyzer, not read); page 6 = classification (in GuiAlyzer, not read); default = overview (GuiAlyzer, not read).
- Page layout (TextLayout, columns): text starts at x 12; two data columns at x 90 (active / primary) and x 155 (inactive / secondary).
  - Page 1 (drawAnalyticsPage1, 77-114): row "species" (drawSpeciesRow, with custom names from `bees.custom.beealyzer.<type>.<species>`); lifespan; speed; pollination (FLOWERING); flowers (FLOWER_PROVIDER); fertility (both columns, with dominance colour); area (TERRITORY); effect (EFFECT).
  - Page 2 (116-204): climate (temperature row); tolerance (temperature, both columns); humidity row; tolerance (humidity, both columns); diurnal row (yes/no per column); nocturnal row; flyer (TOLERANT_FLYER); cave dwelling (CAVE_DWELLING); for princess and queen, a centred line "pristine" or "ignoble" at y 8 in the 8-208 band; then generation count when >= 0.
  - Page 3 (206-239): "produce" label at x 12, then an item-stack grid from x 12 in steps of 18 (wraps to 12 once x passes 148), then "specialty" label and grid the same way.
- Not found in these files: the exact GuiAlyzer overview and classification layout (base class, not read).

### bee_items: habitat locator
`ItemHabitatLocator` (25-74), `HabitatLocatorLogic` (20-156), `GuiHabitatLocator` (95 lines), `ContainerHabitatLocator`, icon "forustry:biomefinder".
- Item (ItemWithGui): stack 64 default, no durability. Right-click opens the GUI. Held in a world (server) it ticks `HabitatLocatorLogic.onUpdate` (39-43).
- Tooltip (55-63): current biome name, temperature and humidity at the player's position (`EnumTemperature.getFromValue`, `EnumHumidity.getFromValue`, `AlleleManager.climateHelper.toDisplay`).
- Search (`HabitatLocatorLogic`): `startBiomeSearch(bee, player)` (42-51) takes the bee's suitable biomes into the target set, resets the radius and angle counters, and drops the biome classes that do not fit the player's current biome (`removeInvalidBiomes`, 134-147): water biomes (beach, ocean, river) are always removed; nether biomes are kept only when the player is in a nether biome; end biomes are kept only when the player is in an end biome.
- `onUpdate` (53-65): on the server, while the target set is not empty, it runs the search when no biome has been found yet or every 20 world ticks; when a hit is found it sends `PacketHabitatBiomePointer(target)` to the player once and sets biomeFound.
- `findNearestBiome` (67-107): first tests the player's own chunk spot (`getChunkCoordinates`); then rings around the search centre: radius = 20 × (radius iteration + 1), angle step = 2·asin(20 / (2·radius)) rounded so the circle divides evenly, up to 100 points per call; the radius iteration runs up to 500, then the search restarts at the player.
- `getChunkCoordinates` (109-132): a point is a hit only if its biome and the biomes 8 blocks away on the four cardinal sides are all in the target set.
- Constants: maxChecksPerTick 100, maxSearchRadiusIterations 500, spacing 20, minBiomeRadius 8.
- Screen (`GuiHabitatLocator`, 176 × 184, texture `textures/gui/biomefinder.png`): title "item.for.habitatLocator.name" upper case, centred in 138 px at startX+8, startY+16. Twelve habitat slots, in the order of the LinkedListMultimap (Ocean, Plains, Desert, Forest, Jungle, Taiga, Hills, Swamp, Snow, Mushroom, Nether, End): slots 0-5 at x = 18 + slot × 20, y 32; slots 6-11 at x = 18 + (slot − 6) × 20, y 50. A slot lights up when any biome type of the locator's search set matches its biome types (`HabitatSlot.setActive`). Ocean covers ocean+beach; Forest covers forest+river.
- The needle: not in GuiHabitatLocator. The pointer is drawn by the client render proxy (`setHabitatLocatorTexture`, not read).

### bee_items: imprinter
`ItemImprinter` (11-25, ItemWithGui), `GuiImprinter` (105 lines), `ContainerImprinter`, `ItemInventoryImprinter` (not read).
- Stack 64 default. Opens a GUI (176 × 185, `textures/gui/imprinter.png`).
- Screen: title "gui.imprinter.name" centred in 138 px at startX+8, startY+16. Two species slots: primary icon at (12, 32) with name at (32, 36); secondary icon at (12, 52) with name at (32, 56). Each 16 px square. A line "gui.imprinter.cheater" centred at y 76.
- Clicks: left click on a species slot advances its selection, right click regresses (`func_73864_a` 73-85, sent to the server by PacketGuiSelectRequest).
- Not read: the imprinter's stored logic (ItemInventoryImprinter) and whether it has any fixed cost.

### bee_items: hive frames (untreated, impregnated, proven)
`ItemHiveFrame` (13-51) ×3 (`ItemRegistryApiculture` 40-42): frame_untreated (durability 80, geneticDecay 0.9), frame_impregnated (240, 0.4), frame_proven (720, 0.3). Stack 1 (ctor `func_77625_d(1)`), tab apiculture. Repairable: no.
- `frameUsed(housing, frame, queen, wear)` (24-27): adds wear to the frame's damage; returns null (frame gone) once damage reaches max, else the frame.
- `HiveFrameBeeModifier` (34-50), the same for all three: production modifier 2.0 while the current production modifier is below 10, else 1.0 (42-44); genetic decay = the frame's geneticDecay value (47-49). No lifespan change in this class (lifespan factor: none).
- Village frames come from `ComponentVillageBeeHouse.getRandomFrame` (see village): untreated 20%, impregnated 20%, proven 20%, none 40% (roll < 0.2, < 0.4, < 0.6, else null).

### bee_items: minecarts (beehouse and apiary)
`ItemMinecartBeehouse` (21-92), one item with two metas: minecart_beehouse (meta 0, lang "item.for.cart.beehouse") and minecart_apiary (meta 1, "item.for.cart.apiary"). Registered as `minecartBeehouse`, "cart.beehouse". Stack 1 (ItemMinecart base), durability 0 (no durability), tab apiculture (creative list both metas, 79-83). Placed only on a rail block (`BlockRailBase.func_150051_a`); placing spawns `EntityMinecartBeehouse` (meta 0) or `EntityMinecartApiary` (meta 1) at the block centre, sets the owner to the player, applies the stack's custom name, and consumes one item.
- Beehouse cart (`EntityMinecartBeehouse`, 22-92): one bee-house inventory of 9 slots (`InventoryBeeHousing(9)`), automation disabled. Bee modifier: BeehouseBeeModifier; listener: DefaultBeeListener. Block id apiculture, meta BEEHOUSE. Gui: `GuiBeeHousing` with the BEE_HOUSE icon through `ContainerMinecartBeehouse(…, false)`.
- Apiary cart (`EntityMinecartApiary`, 27-106): an apiary inventory (InventoryApiary, with frames and queen/drone slots); bee modifiers are ApiaryBeeModifier plus the modifier of each frame in the inventory; listener ApiaryBeeListener(this). Block id apiculture, meta APIARY. Gui: `GuiBeeHousing` with the APIARY icon through `ContainerMinecartBeehouse(…, true)`.
- Both carts extend `EntityMinecartBeeHousingBase` (169 lines, not read).

### bee_items: wild hives (the eight beehive blocks)
`BlockBeehives` (29-177), one class, metas 0 to 8 (see the table). Blocks: beehive_forest (1), beehive_meadows (2), beehive_desert (3, "Modest Hive"), beehive_jungle (4, "Tropical Hive"), beehive_end (5, "Ender Hive", debug-only in creative), beehive_snow (6, "Wintry Hive"), beehive_swamp (7, "Marshy Hive"), beehive_swarm (8, "Swarm Hive", holds bees) is owned by bee_housing (its own swarm file and contract); this slice writes the shared class only for metas 1-7.
- Material `MaterialBeehive(true)` (noHarvest: the flag sets `func_76221_f`, setRequiresTool in 1.7.10 mapping; `func_76225_o` sets no push mobility). Hardness 1.0 (`func_149711_c`), light level 0.8 (`func_149715_a`, 0-1 scale). Harvest level "scoop" 0. Tab apiculture. Creative list (138-149): metas 1-4, 6, 7 always, 5 in debug only; meta 8 is not in the creative list.
- Textures: top and bottom faces use `beehives/beehive.<n>.top`, the four sides use `beehives/beehive.<n>.side` (148-170). Shape: cube (block default; no custom shape in this class). Facing: none (no rotation in this class). Gui: none (no GUI).
- Attack on whoever breaks one: not found in BlockBeehives or TileSwarm. The closest code: `canEntityDestroy` returns false (mobs cannot destroy a hive, 45-47) and the noHarvest material (above). Breaking a hive without a scoop removes the block and drops nothing (`removedByPlayer` 49-65 only drops bees when `canHarvestBlock` is true). The swarm hive (meta 8) releases its contained bees as item stacks (`TileSwarm.contained`, 2 slots) only when harvested with the scoop.
- Drops (`getDrops` 67-106): metadata 0 drops the block itself (legacy). Otherwise: up to 10 rolls for a princess over the hive's drop list (shuffled), each drop with its chance (percent of nextInt(100)), stopping at the first hit; then one drone roll, then one additional roll; each roll adds the drop's stacks (`getPrincess`, `getDrones`, `getAdditional`, with fortune). Hive drop weights and products: see the table below.
- TileSwarm (10-52): 2 inventory slots (`contained`), `setContained(bees)` adds the bees, saved to NBT. `containsBees()` decides whether a harvest drops anything.
- Hive drop table (from registerBeehiveDrops, see map_bees): forest 80 (ignoble share 0.7, honey comb), forest rain-resist 8 (honey comb), valiant 3 (honey comb); meadows 80 (0.7, honey comb), valiant 3; desert 80 (MODEST, parched comb, 0.7), valiant 3; jungle 80 (TROPICAL, silky comb, 0.7), valiant 3; end 90 (ENDED, mysterious comb); snow 80 (WINTRY, frozen comb, 0.5), valiant 3; swamp 80 (MARSHY, mossy comb, 0.4), valiant 3.

### bee_items: hive placement (worldgen)
Classes: `HiveDecorator` (18-122), `Hive` (13-72), `HiveDescription` (21-98), `HiveGen`, `HiveGenGround`, `HiveGenTree`, `HiveGenHelper`, `HiveRegistry` (12-52), `HiveDescriptionSwarmer` (16-65).
- Each chunk (`decorateHives`, 27-40): the registry's hives are shuffled; for each hive `genHive` is tried in turn and the first success ends the chunk.
- Chance per chunk (`genHive` 42-64): the hive is skipped unless `genChance × Config.getBeehivesAmount() ≥ rand × 100`. (Config.getBeehivesAmount default not read.) Then, at the chunk's corner block, the biome must fit (`isGoodBiome`: not hellish, except END which needs an end biome) and the humidity must fit the bee's humidity with its tolerance (`isGoodHumidity`, `climateHelper.isWithinLimits`). Then four random positions inside the chunk are tried.
- Per position (`tryGenHive` 85-100): `getYForHive` (must be >= 0), `canReplace` at that spot, then the biome temperature at the spot must fit the bee's temperature and tolerance (`isGoodTemperature`), then `isValidLocation` on the ground, then `setHive` (sets the block with the hive's meta, flag 2, calls `onBlockAdded`, then `postGen`).
- Generation chance (genChance, `HiveDescription` ctor): FOREST 3.0, MEADOWS 1.0, DESERT 1.0, JUNGLE 4.0, END 4.0, SNOW 2.0, SWAMP 2.0. Swarm hive: genChance 0 in the registry? Not read (HiveDescriptionSwarmer.getGenChance returns a constant, not checked here).
- Bee template per hive (`HiveDescription` ctor, the bee's genome decides temperature and humidity): FOREST → BeeDefinition.FOREST; MEADOWS → MEADOWS; DESERT → MODEST; JUNGLE → TROPICAL; END → ENDED; SNOW → WINTRY; SWAMP → MARSHY.
- Ground (`HiveGenGround`, 9-34): valid when the block below has a material in the set. Y = the first air-like column top from the surface, going down through leaves and replaceable blocks. Ground sets: FOREST and JUNGLE use the tree generator; MEADOWS dirt and grass; DESERT dirt, grass, sand, sandstone; END end_stone (and only END biomes); SNOW dirt, grass, snow (postGen places snow_layer at y+1 when air); SWAMP dirt and grass.
- Tree (`HiveGenTree`, 6-26): Y is the surface minus one; the block there must be leaves; then down through leaves to the first non-leaf. Valid when the block above is leaves and the block below is replaceable.
- `canReplace` (`HiveGen`, 10-14): the spot is replaceable if the material is replaceable and not solid, or is air, or is the material of plants (`func_76224_d` and friends not read by name).
- Swarm hive (`HiveDescriptionSwarmer`): its `postGen` puts its bee stacks into the placed TileSwarm (59-64). Its biome, humidity and temperature rules are the defaults above (not read).
- Flower search: none. Hive placement does not search for flowers. The bee's flower search is in the apiary logic (bee_housing slice).

### bee_items: village bee house
`ComponentVillageBeeHouse` (44-328, extends House1), registered by `VillageHandlerApiculture.registerVillageComponents` as "Forustry:BeeHouse". Piece weight 15, size from `MathHelper` in [size, 1+size] (`getVillagePieceWeight`).
- Blocks: floor of planks (the house's plank type; desert house uses sand under the garden), logs at the four corners (wood logs), cobblestone walls and steps (`Blocks.cobblestone`), wooden door (`wooden_door`) on the front at (2,1,0), stone stairs (`stone_stairs`) below the door when air is in front, glass panes (`glass_pane`) in the wall at (0,2,2), (0,2,3), (8,2,2), (8,2,3), torches (`torch`) at (2,3,4), (6,3,4), (2,3,1), (6,3,1), fences at the front and garden edges, a roof (`buildRoof`), cobblestone base, dirt garden 8 × 5 blocks (`buildGarden` 179-190; sand in the desert variant).
- Flower garden (`plantFlowerGarden` 192-212): in a normal biome, each block in the garden gets a random plantable flower from the "flowersVanilla" flower set with 50% chance (if the flower can be planted on grass). In the desert variant, a single cactus at (4,1,7).
- Escritoire (core block BlockCoreType.ESCRITOIRE, owned by core): placed at (1,1,3) with 50% chance, facing east (rotated).
- Apiaries (`buildApiaries` 214-217; `populateApiary` 219-242): two apiary blocks (TileApiary, meta APIARY) at (3,1,8) and (6,1,8) when the block below is solid. Each gets a princess (`getRandomVillageBeeStack`, PRINCESS) and a drone (DRONE) set as queen and drone, and three frames at inventory slots 9, 10, 11 from `getRandomFrame` (untreated 20%, impregnated 20%, proven 20%, none 40%).
- Village bee choice (`getRandomVillageBee` 260-282): from `BeeManager.villageBees` list 0; with 20% chance list 1 when it has entries. Only bees whose climate tolerance fits the biome (`checkBiomeHazard` 284-290) are kept; if none fit, a random bee from list 0 is used.
- Chest: the naturalist chest loot table (`ChestGenHooks` "naturalistChest") at (7,1,4), with count = nextInt(4) + nextInt(4) + 5 (5 to 11 rolls).
- A villager is placed at (7,1,1) with a call to `func_74893_a` (the 1.7.10 name is not identified in this pass; it places 2 villagers, per the call arguments; see open questions).

### bee_items: village trades
`manipulateTradesForVillager` (33-60). Trades are added to the villager's recipe list. The villager is the Forustry bee-house villager (the trade handler is registered with the village creation handler; the profession name is not read).
- Princess (any species, wildcard) → 1 emerald.
- 2 wheat → 1 random non-secret honey comb type (`getRandomComb(1, random, false)`).
- 24 logs (any meta) → 1 apiary.
- 1 emerald → 6 proven frames.
- 12 emerald + 1 princess (wildcard) → 1 monastic drone.
- 16 ender eye + 1 princess (wildcard) → 1 ended drone.
- 1 propolis + 4 wildcard drones → 1 drone of each of forest, meadows, modest, tropical, wintry, marshy (six trades).

## Complete registry (this slice)
Blocks: 7 in this slice (beehive_forest, beehive_meadows, beehive_desert, beehive_jungle, beehive_end, beehive_snow, beehive_swamp), one BlockBeehives class, metas 1-7. beehive_swarm (meta 8) is bee_housing's.
Items: 46 in this slice, as ids:
- bee gene items: bee_queen_ge, bee_drone_ge, bee_princess_ge, bee_larvae_ge (4)
- tools and machines: scoop, beealyzer, habitat_locator, imprinter (4)
- frames: frame_untreated, frame_impregnated, frame_proven (3)
- minecarts: minecart_beehouse, minecart_apiary (2)
- honey drops: honey_drop, charged_drop, omega_drop (3)
- pollen: pollen_cluster, crystalline_pollen_cluster (2)
- propolis: propolis, sticky_propolis, pulsating_propolis, silky_propolis (4)
- honeydew, royal_jelly, wax_cast (3)
- combs: honey_comb, cocoa_comb, simmering_comb, stringy_comb, frozen_comb, dripping_comb, silky_comb, parched_comb, mysterious_comb, irradiated_comb, powdery_comb, reddened_comb, darkened_comb, omega_comb, wheaten_comb, mossy_comb, mellow_comb (17)
- apiarist armour: apiarist_hat, apiarist_chest_armour, apiarist_legs, apiarist_boots (4)
GUIs in this slice: beealyzer, habitat_locator, imprinter (3), plus the minecart beehouse and apiary GUIs (through GuiBeeHousing, owned by bee_housing).

## Recipes, hazards and hooks
Recipes: in the map (map_bees.md, "Bee recipes" section). Not repeated here.
Hooks needed: item use (right click for the locator, beealyzer, imprinter, minecarts); server tick for the locator search; armour protection (an apiarist armour hook, used by the bee hazard checks); worldgen chunk hook for the hives (after the village and before features, FORESTRY_HIVES event); village creation and trade handlers; packets PacketHabitatBiomePointer and PacketGuiSelectRequest.

## Open questions
- The attack on whoever breaks a hive: not found in BlockBeehives, TileSwarm or MaterialBeehive. Settled as "no attack in this slice's code"; the bee AI or the hive's other class may hold it (not read).
- Villager call `func_74893_a(...,7,1,1,2)`: the 1.7.10 name and what its last argument means are not identified; read it before the village ticket.
- Profession of the trade villager: not read.
- Beealyzer GuiAlyzer overview and classification pages (base class): not read.
- Imprinter stored logic (ItemInventoryImprinter): not read.
- Armour points of ArmorMaterial.CLOTH per slot: not read.
- Config.getBeehivesAmount default and Config.isDebug behaviour: not read.
- Swarm hive genChance and biome rules: not read.
- Stack size of the beealyzer, habitat locator and ItemWithGui items: default (64); base class not read.
- The scoop's list of harvestable non-hive blocks: not read.
