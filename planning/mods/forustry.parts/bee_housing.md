# bee_housing: Forustry beekeeping housing, candles, swarm and naturalist chest

Source (NEW = assets/decompiled/forestry_1.7.10-4.2.16.64, 1.7.10 Forustry 4.2.16.64):
apiculture/BeekeepingLogic.java (39-437), apiculture/tiles/{TileBeeHousingBase, TileApiary, TileBeehouse, TileApiaristChest,
TileCandle, TileSwarm}.java, apiculture/inventory/InventoryApiary.java, apiculture/InventoryBeeHousing.java,
apiculture/{BeeHousingModifier, BeehouseBeeModifier, ApiaryBeeModifier, BeeHousingListener, ApiaryBeeListener, HasFlowersCache}.java,
apiculture/gui/{ContainerBeeHousing, ContainerBeeHelper, GuiBeeHousing}.java, apiculture/blocks/{BlockCandle, BlockStump, BlockApicultureType,
BlockRegistryApiculture}.java, apiculture/items/ItemHiveFrame.java (HiveFrameBeeModifier only), apiculture/flowers/FlowerRegistry.java
(getAcceptedFlowerCoordinates, isAcceptedFlower, getArea), core/tiles/TileNaturalistChest.java, core/gui/{ContainerNaturalistInventory,
GuiNaturalistInventory}.java.
Not in this slice: Bee, BeeGenome, BeeHelper and the breeding, produce and effect rules (bee_genetics); BlockBeehives (where the swarm
block is placed and dropped); ItemHiveFrame's frame item registration; EntityMinecartApiary and EntityMinecartBeehouse; BlockAlveary;
EnumTankLevel and its colour thresholds; InventoryUtil.tryAddStack; the access handler (IAccessHandler).

Registration (BlockRegistryApiculture 10-14): `apiculture` block (BlockApiculture, meta from BlockApicultureType: APIARY 0,
APIARIST_CHEST_LEGACY 1, BEEHOUSE 2), `apicultureChest` (BlockBase(true), the apiarist's chest), `beehives`, `candle`, `stump`.

Machines: TileBeeHousingBase is the shared base of TileApiary and TileBeehouse; its constructor sets
`beeLogic = BeeManager.beeRoot.createBeekeepingLogic(this)`. TileApiaristChest extends TileNaturalistChest.

### bee_housing: beekeeping logic
One BeekeepingLogic per housing. State: beeProgress, beeProgressMax, queenWorkCycleThrottle, effectData[2], spawn (a stack of
pending offspring), hasFlowersCache, queenCanWorkCache, pollenHandler, active, queen (IBee), queenStack. Its beeModifier is the
housing's combined modifier (BeeHousingModifier over getBeeModifiers) and its beeListener is BeeHousingListener; both are set in the
constructor (56-60, not opened: inferred from their use in lines 198, 213, 297).

Tick. TileBeeHousingBase.updateServerSide (100-104): `if canWork() { doWork() }`, every server tick. updateClientSide (76-83): if
`active` and every 4 ticks, doBeeFX (queen.doFX); every 50 ticks inside that, doPollenFX.

canWork() (129-175), in this order:
1. errorLogic.clearErrors().
2. hasSpace = addPendingProducts(inv, spawn) (222-236): pops pending offspring into product slots with all=true, stops at the first
   that does not fit. `!hasSpace` sets NO_SPACE_INVENTORY.
3. queenStack = inventory slot 0; type = beeRoot.getType.
4. PRINCESS (137-142): NO_DRONE unless slot 1 is a drone; setActive(false); return !hasErrors. Returns here: no queen, no flower check,
   beeProgress is NOT reset (breeding progress survives a missing drone).
5. QUEEN (144-150): if !isQueenAlive (NBT "Health" <= 0), killQueen(...) (see below) and queenStack = null.
   Any other type: queenStack = null.
6. If the stack differs from this.queenStack (ItemStack equality): queen = beeRoot.getMember(queenStack) (null when empty); store it.
7. NO_QUEEN if queen == null (160): setActive(false), beeProgress = 0, return false.
8. For each error state from queenCanWorkCache.queenCanWork(queen, housing) set the condition. That cache calls queen.getCanWork(housing)
   once every 10 calls (QueenCanWorkCache 418-436), the rest reuse the last set.
9. hasFlowers = hasFlowersCache.hasFlowers(queen, housing); NO_FLOWER if false (171).
10. canWork = !hasErrors; setActive(canWork); return canWork.
Only pending offspring (the spawn queue) set NO_SPACE_INVENTORY; a full product output sets no error and never stops the queen cycle
(products are dropped, see doProduction). A non-empty spawn queue stops the work: canWork returns false, so no breeding and no cycle.
killQueen still runs in step 5 when the queen is dead, before the error check, so its offspring can join spawn while the hive is blocked.
Error states are only shown through the error logic.

doWork() (178-187): PRINCESS -> tickBreed(); otherwise queenWorkTick(queen).

tickBreed() (252-286), the breeding time is 100 ticks (5 s):
- beeProgressMax = 100. Drone slot must be DRONE and princess slot PRINCESS (true whenever canWork passed).
- While beeProgress < 100: beeProgress++ once per tick.
- At >= 100: princess.mate(drone); queenStack = new beeQueenGE item carrying the princess NBT; setQueen(queenStack); breeding
  tracker registerQueen(princess); drone count -1 (setDrone(null) at 0); queen = princess; beeProgress = princess.getHealth();
  beeProgressMax = princess.getMaxHealth(). The princess becomes the queen at once.
- Else branch (284): beeProgress = 0. Unreachable once canWork passed.

queenWorkTick(queen) (189-208), each tick while canWork passed and a queen is present:
- effectData = queen.doEffect(effectData, housing) (every tick).
- queenWorkCycleThrottle++. When it reaches 550 (the queen cycle):
  1. throttle = 0.
  2. doProduction(queen, housing, listener) (210-220): products = queen.produceStacks(housing); if not null,
     listener.wearOutEquipment(1) and each product goes to addProduct(stack, all=false). The return value is ignored, so what does
     not fit is dropped. Checked: InventoryBeeHousing.addProduct (58-60) = InventoryUtil.tryAddStack(this, product, 2, 7, all, true);
     tryAddStack (376-384) returns added>0 for all=false and places what fits; InventoryUtil.addStack (390-436) never reduces
     stack.field_77994_a, it only fills inventory slots (existing stacks to max, then one empty slot). Nothing returns the remainder.
     So a product with no room is lost, with no queue and no error. Quirk to keep: products are not queued; only offspring are.
  3. queen.plantFlowerRandom(housing).
  4. pollenHandler.doPollination(queen, housing, listener) (400-415), once per cycle.
  5. queen.age(world, beeModifier.getLifespanModifier(genome, mate, 1.0)).
  6. queen NBT written back onto the queen item (func_77982_d).
- Every tick: beeProgress = queen.getHealth(); beeProgressMax = queen.getMaxHealth(). The housing's progress meter therefore shows
  queen health, not work time, while a queen works.
One product cycle = 550 ticks (27.5 s).

killQueen(queen, housing, listener) (288-311), called only when the queen is dead (Health <= 0):
- queen.canSpawn(): spawned = spawnOffspring(queen, housing); listener.onQueenDeath(); the queen stack count is set to 0 and the
  slot is set to null. The offspring are returned to spawn.
- Else (unmated): a beePrincessGE item with the queen NBT is returned to spawn (a devolved princess), slot cleared.

spawnOffspring(queen, housing) (313-349): secondPrincess = rng.nextInt(10000) < PluginApiculture.getSecondPrincessChance() * 100.0
(the chance, a config value not read); count = 2 when true, else 1. Each count calls queen.spawnPrincess(housing) (non-null ones are
registered with the breeding tracker and pushed); then each queen.spawnDrones(housing) entry is registered and pushed. The stack is
popped (last pushed first) into product slots with addProduct(all=true); what does not fit is returned for spawn.

HasFlowersCache.hasFlowers(queen, housing) (HasFlowersCache 24-56, called every tick from canWork):
- flowerType = queen genome's flower provider type.
- If a cached flower coordinate exists: while `worldTime % 128 != flowerCheckTime` it returns true with no check (flowerCheckTime is
  random 0..127, set when the cache is made). On the check tick: area = genome territory * beeModifier.getTerritoryModifier(genome,
  1.0) * 3 per axis; the box is the area centred on the housing (min = housing - 0.5*area, max = housing + 0.5*area). Valid if the
  cached coordinate is in the box and FlowerRegistry.isAcceptedFlower still holds; else the cache is cleared and the cooldown set to 0.
- No cached coordinate: if cooldown <= 0, search FlowerRegistry.getAcceptedFlowerCoordinates(housing, queen, flowerType) now and set
  cooldown = 550; otherwise cooldown-- (so at most one search per 551 ticks while no flower is found).
- Returns cached != null.
Search (FlowerRegistry 123-152): area = getArea (territory * housing modifier * 3, same formula); the box starts at housing minus
area/2 (integer) and is walked in order; at each block the flower rules (acceptable rules of the flower type) are asked first, then
isAcceptedFlower: a flower pot's item and meta, or the block and meta in the type's accepted blocks and flowers; AgriCraft crops
special-cased (wheat, nether). The first hit is returned.

PollenHandler.doPollination (400-415), once per queen cycle: if no pollen is held, attemptedPollinations = 0 and pollen =
queen.retrievePollen(housing); if pollen was got and the listener's onPollenRetrieved returns true (none of the two housings
override it, so false), the pollen is dropped. If pollen is held: attemptedPollinations++, and when queen.pollinateRandom succeeds or
attemptedPollinations >= 20, the pollen is cleared. Pollen therefore carries over across cycles and is tried for at most 20 cycles.

Save (BeekeepingLogic 63-101; TileBeeHousingBase 38-47 calls it): "BreedingTime" = beeProgress, "Throttle", "queen" = queen item NBT
(only when present), "Active", the flower cache (key "hasFlowerCache"), "Offspring" = list of the pending spawn stacks. Read back in
the same order (queen member rebuilt from the item; setActive). beeProgressMax is not saved. The spawn queue is used only at
lines 48 (declared), 74 (read), 90-98 (written), 133 (addPendingProducts in canWork) and 148 (killQueen results added); writeData and
readData (103-119) do not send it, so it is saved to NBT only and not synced. Client: writeGuiData writes
getBeeProgressPercent as a VarInt; readGuiData stores it as breedingProgressPercent (the gauge). setActive syncs to the client on change.

### bee_housing: bee house
TileBeehouse (14-50), block BlockApicultureType.BEEHOUSE, meta 2. Inventory: InventoryBeeHousing(12). Modifiers (TileBeehouse 31-33):
only BeehouseBeeModifier. Listener: DefaultBeeListener (no wear, no frames).
BeehouseBeeModifier (6-36): territory x1.0, production x0.25, mutation x0.0, lifespan x3.0, flowering x3.0, genetic decay x0.0.
Container: ContainerBeeHousing(player, tile, hasFrames=false); GuiBeeHousing with Icon.BEE_HOUSE (TileBeehouse 41-44).
Slots (ContainerBeeHelper.addSlots, hasFrames false): queen slot 0 at (29, 39), drone slot 1 at (29, 65); products slots 2-8 at
(116, 52), (137, 39), (137, 65), (116, 78), (95, 65), (95, 39), (116, 26). Slots 9-11 exist in the inventory but have no slot widget
and no frames. Player inventory at (8, 108) (ContainerBeeHousing 12-15).
Energy: none. Fluids: none.
Work: as the logic above with the bee house's modifier. With no frames there is no wear.

### bee_housing: apiary
TileApiary (26-82), block BlockApicultureType.APIARY, meta 0. Inventory: InventoryApiary (12 slots, 0 queen, 1 drone, 2-8 products,
9-11 hive frames). Modifiers (TileApiary 46-55): ApiaryBeeModifier (production x0.1) plus, for each frame in slots 9-11, that frame's
bee modifier. ItemHiveFrame's HiveFrameBeeModifier (ItemHiveFrame 34-50): production x2.0 while currentModifier < 10, else x1.0;
genetic decay = the frame's constructor value (its numbers are in the item's registration, not read). Listener: ApiaryBeeListener:
wearOutEquipment(amount) -> apiaryInventory.wearOutFrames(apiary, amount); onQueenDeath and onPollenRetrieved stay default.
wearOutFrames (InventoryApiary 53-70): wear = Math.round(amount * beekeepingMode.getWearModifier()); for each frame slot 9-11 holding
an IHiveFrame, usedFrame = frame.frameUsed(housing, stack, queen, wear) (ItemHiveFrame 24-27: damage += wear; the stack becomes null
when damage >= max damage), written back into the slot. doProduction calls wearOutEquipment(1), so a cycle that yields products
wears each installed frame by round(1 * wearModifier); a wear modifier under 0.5 rounds to 0 (BeekeepingMode not read).
Slots (ContainerBeeHelper with hasFrames=true): same as the bee house plus frames: slot 9 at (66, 23), slot 10 at (66, 52),
slot 11 at (66, 81). Container: ContainerBeeHousing(player, tile, true); GuiBeeHousing with Icon.APIARY (TileApiary 73-81).
Sided access (InventoryApiary and InventoryBeeHousing):
- Insert (canSlotAccept): slot 0 takes QUEEN or PRINCESS items; slot 1 takes DRONE items; slots 2-8 take nothing from a side (only
  addProduct); frame slots 9-11 take an IHiveFrame only when the slot is empty.
- Extract (func_102008_b, canExtractItem): only product slots 2-8 (SlotUtil.isSlotInRange(slot, 2, 7) and the base check).
- InventoryApiary.func_94041_b (isItemValidForSlot): frame slots always false.
Energy: none.

### bee_housing: GUI of the apiary and bee house
GuiBeeHousing (apiculture/gui/GuiBeeHousing.java 14-28): the one gauge is the breeding or queen-health meter.
- Position: x = guiLeft + 20, y = guiTop + 37 (the origin of the 46-px well); width 4.
- Value: height h = inventory.getHealthScaled(46) = breedingProgressPercent * 46 / 100 (integer).
- Colour: rated = EnumTankLevel.rateTankLevel(getHealthScaled(100)) (the percent); the texture column is 176 + rated.getLevelScaled(16).
- Draw: drawTexturedModalRect(x, y + 46 - h, u = 176 + level, v = 46 - h, 4, h). It fills from the bottom of the well upward.
- Meaning: progress (breeding percent while a princess is being bred; queen health percent while a queen works). Not a store.
- The percent arrives through ContainerBeeHousing.func_75142_b (18-26): it sends the logic's getBeeProgressPercent when it changes.
- Icon textures (GuiBeeHousing.Icon APIARY, BEE_HOUSE) and the GUI size are not read (path strings are empty in the outline).
Other drawing: none. Container slots are listed above.

### bee_housing: apiarist's chest
TileApiaristChest (12-51) extends TileNaturalistChest (the same screen; see naturalist chest). Block: BlockBase(true) registered as
`apicultureChest` (BlockRegistryApiculture 11). Legacy: BlockApicultureType.APIARIST_CHEST_LEGACY (meta 1, tile TileApiaristChest).
updateServerSide (20-31): on the first server tick with a world, if the block at its position is the old apiculture block
(PluginApiculture.blocks.apiculture), migrateFromLegacyBlock() (33-50, not read); checkedForLegacyBlock is then set. It then runs the
naturalist chest tick.
The chest's speciesRoot is the bee root (its constructor is not opened: the chest is the bee-root instance of TileNaturalistChest).

### bee_housing: candle
TileCandle (8-67): fields colour (int, RGB packed) and lit (boolean). NBT: "colour" (int), "lit" (boolean) (26-36). Client packet
onPacketUpdate(colour, isLit) (21-24) sets both. setLit, getColour, setColour, isLit are plain accessors.
addColour(c2) (54-58): mixes two colours: red = (c2.r + my.r) / 2, green = (c2.r + my.r) / 2 (the Java averages red into green: a
quirk to keep), blue = (c2.b + my.b) / 2. fromIntColour (60-62) splits (value >> 16, >> 8, value) ; toIntColour (64-66, not read)
packs.
BlockCandle (38-291), a BlockTorch: hasTileEntity true, createTileEntity -> TileCandle. Light value 14 when lit, 0 when unlit
(99-102). Random tick (251-256): the torch particle tick only when lit.
Right click (126-175), in order:
1. No TileCandle at the position: return false.
2. toggleLitState = true. If unlit and the held item is not in lightingItems (flint_and_steel, flint, torch, 151033_d, 151145_ak,
   150478_aa) or nothing is held, toggleLitState = false.
3. If holding a candle item: if the held candle is unplaced-unlit (isLit(held) false), setColour(held's NBT colour or white 16777215);
   if the held candle is lit, toggleLitState = true instead; flag = true either way.
4. Else (any other item): tryDye(held, isLit, tile) (177-198): the ore-dictionary dye names dyeWhite..dyeBlack (colours map 39-56,
   RGB values as in the Java) are matched; when lit, setColour(rgb), when unlit addColour(rgb). A dye hit sets toggleLitState = false.
5. If toggleLitState: setLit(!isLit). Any change marks the block for update.
Break (getCandleDrop 223-240): ItemStack(candle, 1, meta = lit ? 1 : 0); NBT "colour" only when colour != 16777215. Stored in a
thread-local for the drop (func_149681_a 200-205).
Place (func_149689_a 242-248): colour from the item NBT (default 16777215), lit from the item meta (isLit 270-272, not read).
Persistence: TileCandle NBT as above; placed candles and dropped candles keep colour and light.
Dyed unlit candle: addColour averages (see quirk above).
### bee_housing: candle stump
Candle stump (BlockStump 23-60): a BlockTorch. Right click (39-51): with flint_and_steel, flint or torch in hand, replace the block
with the candle (meta | 8) and set a TileCandle of colour 0 (black, not white). Otherwise false. Random tick empty (58-59). Map colour
returned by func_149741_i is 15597568 (0xEE0000) (54-56). Icons register (31-33, textures not read).

### bee_housing: swarm
TileSwarm (10-52): InventoryAdapter(2, "Contained") holds up to two bee items. setContained(ItemStack[]) (25-31) adds each bee with
InventoryUtil.addStack(..., true). containsBees() (33-41): any slot non-null. NBT: the contained inventory (writeToNBT / readFromNBT
on the adapter, 43-51). No server logic. Client tick (18-23): every 20 world ticks until updatedLight, the block light is refreshed
(checkLight for EnumSkyBlock.Block). The swarm block itself (BlockBeehives meta 8) is outside this slice: where a swarm is placed,
and how its bees are dropped, is not read.

### bee_housing: naturalist chest
TileNaturalistChest (core/tiles 14-111), the paged screen shared with the apiarist's chest and the tree and butterfly chests. Fields:
speciesRoot (ISpeciesRoot), lidAngle, prevLidAngle, numPlayersUsing. Players counted by the container (increase when a player
starts it, decrease when it closes; 27-39).
Lid (update(), 51-70; called every tick on both sides): prevLidAngle = lidAngle; when players > 0 and lid == 0 play "random.chestopen";
the lid moves by 0.1 per tick up while players > 0 (to 1.0), down otherwise (to 0.0), clamped to [0, 1]; when it falls below 0.5 from
>= 0.5, play "random.chestclosed". No gauges.
Pages: flipPage(player, page) (85-87) opens the GUI with GuiHandler.openGui(player, this, page). getGui(player, page) (102-105):
ContainerNaturalistInventory(player inventory, this, page) and GuiNaturalistInventory(speciesRoot, player, container, this, page,
pageMax = 5). getContainer (108-110) gives the container alone.
Container (ContainerNaturalistInventory 13-48): player inventory at (18, 120). addInventory: 5 pages x 25 slots. Slot index for page
p, outer x (0..4), inner y (0..4) is y + p*25 + x*5. Only the selected page's slots are placed: at pixel (100 + y*18, 21 + x*18); other
pages are placed at (-10000, -10000) (hidden). Selection requests call tile.flipPage with the packet index.
Screen (GuiNaturalistInventory 24-214): texture "textures/gui/apiaristinventory.png", size 196 x 202.
- Header text: "gui.page" + " " + (pageCurrent + 1) + "/" + pageMax at (guiLeft + 95 + centred offset in 98, guiTop + 10), in the
  "gui.title" colour (47-71).
- Hover: the individual under the mouse (getIndividualAtPosition 93-104: a slot with an item that is a member of speciesRoot) shows
  its primary species at x = 10 and, when not pure-bred in SPECIES, its secondary species below it (displaySpeciesInformation with the
  icon from iconStacks, built in the constructor 39-41 from speciesRoot.getIndividualTemplates()). With nothing hovered:
  displayBreedingStatistics(10) (106-123, not read in full).
- Buttons (func_73866_w_ 74-78): id 1 "LEFT_BUTTON_SMALL" at (guiLeft + 99, guiTop + 7); id 2 "RIGHT_BUTTON_SMALL" at
  (guiLeft + 180, guiTop + 7). Clicks (84-91): 1 flips to page - 1 when page > 0; 2 flips to page + 1 when page < pageMax - 1.
- The breeding tracker used by the screen: speciesRoot.getBreedingTracker(world, owner) (constructor 43).
No gauges. No energy, fluids or sides (the chest is a plain inventory with a lid).

## Hazards and open questions
- Products that do not fit are lost (doProduction 210-220 ignores addProduct's return; tryAddStack 376-384, addStack 390-436). Confirmed
  from the lines; keep it, the port is the original.
- TileCandle.addColour averages red into green (TileCandle 57). Keep it (the port is the original).
- The bee house's progress meter and queen health share one gauge; the apiary and bee house GUIs are the same screen with two icons.
- The Apiary and bee house GUI icon textures are not read; the GUI size is not read.
- BeekeepingLogic ctor (56-60) and writeData/readData (104-119), TileBeeHousingBase.doPollenFX (85-97), BlockCandle getTextureFromPassAndLit
  (105-120), getDrops (207-217), getPickBlock, TileCandle.toIntColour, EnumTankLevel thresholds, the migrateFromLegacyBlock body,
  naturalist breedingStatistics body: not opened.
- The naturalist chest tile's slot inventory: TileNaturalistChest shows no inventory field; its IInventory comes from IPagedInventory
  or its TileBase (not opened). The 125 slots (5 x 25) are from addInventory.
- Frame items (ItemHiveFrame registrations, frame maxDamage, geneticDecay values) are not in this slice's Java list: the apiary depends on
  them (owner to be named, see the report).
- Other mods' compat: none in these classes.
