# forestry part mail: letters, postage, mailbox, trade station

Source: NEW = `assets/decompiled/forestry_1.7.10-4.2.16.64/forestry/mail/` (wins), with `forestry/plugins/PluginMail.java`. Numbers are the Java's line ranges as read. "not read" marks what this pass did not open. Goods numbers (stamp tiers, PostOffice, ids) also in `map_goods.md`.

### Mail: letter item and states
Classes: `items/ItemLetter.java:24-80` (ItemWithGui), `LetterProperties.java:15-136`, `Letter.java:15-279`, `inventory/ItemInventoryLetter.java:23-128`.
- Item meta = `size << 4 | state`. State: FRESH 0, STAMPED 1, OPENED 2, EMPTIED 3. Size: EMPTY 0, SMALL 1, BIG 2 (`LetterProperties.java:124-135`).
- Icons: `mail/letter.<size>.<state>`, 12 textures (`registerIcons` 62-71). Creative list: all 12 metas, state outer, size inner (`getSubItems` 73-81).
- Use (`ItemLetter` 30-40, server): a stack of 1 opens the letter GUI; more than 1 gives chat `for.chat.mail.wrongstacksize`. Tooltip (57-65): no NBT gives `<gui.blank>`, else `letter.addTooltip`.
- Size from attachment count (`getSize(ILetter)` 115-122): 0 or 1 gives EMPTY, 2 to 5 gives SMALL, 6 or more gives BIG.
- `closeLetter` (25-49), run when the GUI closes (`ContainerLetter.func_75134_a` 54-65 first sets the sender to the closing player if the letter is not processed): OPENED with 0 attachments becomes EMPTIED. FRESH or STAMPED becomes STAMPED when `isMailable && isPostPaid`, else FRESH; their size is recomputed. OPENED and EMPTIED keep their size. Then meta and NBT are rewritten.
- `openLetter` (51-59): FRESH or STAMPED becomes OPENED, size kept. Called on the server when a processed letter's screen opens (`ContainerLetter` 41-43).
- `createStampedLetterStack` (19-23): a STAMPED stack of the letter's size; used for every letter the trade station makes.
- Letter NBT (`Letter.java` 38-68): `PRC` processed flag, `SDR` sender (MailAddress NBT), `CRC` recipient count (short), `RC<i>` recipients, `TXT` text, inventory of 22 slots. Slots 0-17 are attachments, 18-21 are postage stamps.
- Rules: `isMailable` (123-125) = not processed and recipients non-empty. `requiredPostage` (141-151) = 1 plus each non-null attachment. `isPostPaid` (128-138) = sum over postage slots of (stamp value x count) >= requiredPostage. `invalidatePostage` (106-110) empties slots 18-21 (done on the stored copy only). `addStamps` (154-156) puts stamps into 18-21.
- Letter slots (`ItemInventoryLetter.canSlotAccept` 99-108): processed letters accept nothing; slots 18-21 accept only `ItemStamps`; slots 0-17 accept anything that is not an ItemWithGui (no letters or catalogues inside a letter).
- Error states (`getErrorStates` 111-122): NO_RECIPIENT if no recipient; NOT_POST_PAID if not processed and not postpaid.

### Mail: letter screen
Classes: `gui/ContainerLetter.java:24-176`, `gui/GuiLetter.java:21-213`, `gui/widgets/AddresseeSlot.java`.
- Container (ctor 28-52): postage slots 18-21 are SlotFiltered, stack limit 1, at (150, 14+19i). Attachment slots 0-17 are SlotFiltered at (17+18j, 98+18i), i < 2, j < 9. Player inventory at (17,145). Carrier type starts as the first recipient's type.
- Fields (`GuiLetter` 40-54): address GuiTextField at (+46,+13), 93 x 13. Text GuiTextBox at (+17,+31), 122 x 57, 128 characters. When the carrier is TRADER, `drawTradePreview(18,32)` replaces the text box.
- Processed letter (`func_146976_a` 114-118): recipient drawn at (+49,+16), text at (+20,+34) wrapped to 119 wide, read only.
- Carrier type: the AddresseeSlot cycles PLAYER and TRADER (`advanceCarrierType` 79-93).
- Recipient (address field changes, `GuiLetter` 99-105): sends PacketLetterInfoRequest(name, type). Server `handleRequestLetterInfo` 95-103 sets recipient from `getRecipient` (105-119): PLAYER looks the name up in the server user cache, an unknown name gets a zero-UUID profile with that name; TRADER gives `MailAddress(name)`. If the recipient is null or a trader, `updateTradeInfo` (139-152) sends the station's TradeStationInfo (or null) back in PacketLetterInfoResponse.
- Text (`setText` 208-212): sent as PacketLetterTextSet on text focus change.
- Session vars: `mail.letter.recipient` and `mail.letter.addressee` restore the recipient on open (`setFromSessionVars` 186-199). The catalogue's Use button sets them.

### Mail: postage and stamps
Classes: `items/ItemStamps.java:9-28` (ItemOverlay, IStamps), `items/EnumStampDefinition.java:10-72`, `forestry/api/mail/EnumPostage.java:3-23` (not read beyond map_goods).
- Tiers (EnumPostage ordinal, value): P_0 0, P_1 1, P_2 2, P_5 5, P_10 10, P_20 20, P_50 50, P_100 100, P_200 200. Only 1, 2, 5, 10, 20, 50 and 100 have stamp items.
- Stamp items (EnumStampDefinition, id `stamps_<n>n`): P_1 stamps_1n (primary colour 4885671), P_2 stamps_2n (15255572), P_5 stamps_5n (10225415), P_10 stamps_10n (8114616), P_20 stamps_20n (16748593), P_50 stamps_50n (6566359), P_100 stamps_100n (14102970). Secondary colours 16777215 for P_1 to P_10, 16775133 for P_20 to P_100. `isSecret` (59-61) not read.
- `getFromPostage` (63-65) maps tier to definition. `ItemStamps.getPostage` (15-23) gives the tier of a stack; `get(def, n)` (25-27) makes a stack.
- Stamps are value (count x tier) on a letter or in a station. `getAnyStamp` (see post office) draws from the post office's collected postage.
- Stack limit and overlay defaults: not read.

### Mail: post office, delivery and saved data
Classes: `PostOffice.java:21-158` (world save "ForestryMail"), `PostRegistry.java:25-188` (static caches), `PostalCarrier.java:23-75`, `POBox.java:14-131` (save "POBox_" + address), `MailAddress.java:13-134`, `SaveEventHandlerMail.java:6-21` (load, save, unload hooks).
- `lodgeLetter(world, stack, doLodge)` (114-147), in this order: processed gives ALREADY_MAILED; not postpaid gives NOT_POSTPAID; not mailable gives NOT_MAILABLE. Then each recipient's carrier (by type; a missing carrier skips) runs `deliverLetter`; the first non-OK state returns. On OK, `collectPostage` (150-157) adds each stamp's count to `collectedPostage[tier]`, saves, and returns OK. Nothing is charged on a failure.
- Carriers: PLAYER goes to `storeInPOBox` (58-74): no box gives NO_MAILBOX. Otherwise `POBox.storeLetter` (51-60) stores a copy (processed, postage cleared, letter NBT written to the stack) with `tryAddStack` into 84 slots; a full box gives MAILBOX_FULL; an online recipient gets PacketPOBoxInfoUpdate. TRADER goes to `handleTradeLetter` (53-56): no station gives NO_MAILBOX, else `TradeStation.handleLetter(..., doLodge)`.
- Note: `storeInPOBox` takes no doDeliver flag, so a player letter is stored even when doLodge is false (see bugs).
- Delivery interval: none. Lodging is immediate.
- `getAnyStamp(max)` (90-111): walks tiers in ordinal order, takes min(max, collected[tier]), decrements, returns a stack of that tier.
- `PostRegistry`: `getPOBox` (36-47) reads the cache, then the world save `POBox_` + address. `getOrCreatePOBox` (49-63) creates, saves, caches and sends PacketPOBoxInfoUpdate to an online player. `getTradeStation` (75-90): null name gives null; else cache, else world save `TradePO_` + address; valid only if not invalidated; registers with the post office. `getOrCreateTradeStation` (92-103). `deleteTradeStation` (106-115): invalidate, uncache, deregister, delete the save file. `isValidTradeAddress` (66-68): non-null, TRADER, name matches `^[a-zA-Z0-9]+$`. `isAvailableTradeAddress` (71-73): no station of that name yet.
- `PostOffice` keeps `activeTradeStations` (LinkedHashMap). `refreshActiveTradeStations` (56-75) rebuilds it from the world folder's `TradePO_*.dat` files. `registerTradeStation` (78-82) and `deregisterTradeStation` (85-87).
- PostOffice NBT: `CPS0` to `CPS8` ints, one per EnumPostage ordinal (9 values).
- POBox NBT: `address` (MailAddress NBT) and the 84-slot letters inventory (InventoryAdapter "Letters", automation disabled). `getPOBoxInfo` (62-78): each stored letter counts as a player letter when its sender is a player, else a trade letter.
- MailAddress: constructors: a GameProfile gives PLAYER; a name gives TRADER (profile with null id and the name). NBT (126-133): `TP` type name, `profile` GameProfile NBT. Reading (109-123): unknown or missing type gives PLAYER with the zero-UUID profile.
- Restart: POBox and TradeStation are world-saved (WorldSavedData) and load on demand; the post office reloads its CPS counts and rebuilds its station list from the files. Letters keep their NBT.

### Mail: mailbox
Classes: `tiles/TileMailbox.java:27-111`, block `BlockMailType.MAILBOX` (meta 0, `BlockMailType.java:11-40`), `gui/ContainerMailbox.java:16-47`, `gui/GuiMailbox.java` (no drawing of its own).
- Link (`updateServerSide` 53-58): once, creates the owner's POBox (`getOrCreateMailInventory`).
- Box (`getOrCreateMailInventory` 60-67; server gets the POBox): the container passes the OPENING player's profile (`ContainerMailbox` 21-35). Each player who opens a mailbox sees their own box, not the owner's.
- Right-click (`openGui` 36-50, server): a letter in hand goes to `tryDispatchLetter` (69-79: `lodgeLetter` with doLodge true; a non-letter gives NOT_MAILABLE). OK removes one from the held stack. Not OK sends chat `for.chat.mail.<identifier>` and keeps the letter. Anything else opens the GUI.
- GUI: 84 SlotOutput at (8+18j, 8+18i), j < 12 (columns), i < 7 (rows). Player inventory at (35,145). Players take letters out; the box has no automation.
- `hasMail` (82-92): any filled slot in the box.
- Hoppers: none (box automation disabled).
- Triggers: `getExternalTriggers` (BuildCraft statements) is outside this slice; named only.

### Mail: mail alert
Classes: `EventHandlerMailAlert.java:13-34`, `gui/GuiMailboxInfo.java:14-88`, `POBoxInfo.java:3-15`, `network/packets/PacketPOBoxInfoUpdate.java`.
- Login (server, `handlePlayerLoggedIn` 24-33): getOrCreatePOBox for the player, then PacketPOBoxInfoUpdate.
- Client render (END phase, 15-21): when a world is loaded and an info is held, `render()`.
- `render` (26-52): only when the info is non-null, `Config.mailAlertEnabled` and `hasMail`. x = 0, or screen width minus 98 when XPosition is RIGHT. y = 0, or screen height minus 17 when YPosition is BOTTOM. Draws `mailalert.png` (textures/gui) 98 x 17 at (x,y), uv (0,0). Player letter count at (x+27 + centred in 22 px, y+5), trade letter count at (x+75 + centred in 22 px, y+5), colour 16777215.
- `setPOBoxInfo` (62-77): plays `random.levelup` when the info has mail and is new or its counts changed.
- Config defaults (mailAlertEnabled, mailAlertXPosition, mailAlertYPosition): not read.

### Mail: catalogue
Classes: `items/ItemCatalogue.java:9-19` (ItemWithGui, GUI `GuiCatalogue`, container `ContainerCatalogue`), `gui/ContainerCatalogue.java:26-187`, `gui/GuiCatalogue.java:20-150`.
- Station list (`rebuildStationsList` 56-70): every active station with a trade good and a state in the current filter. Filters (static 178-186): index 0 all states, 1 online (state OK only, the default), 2 offline (every other state). Names `all`, `online`, `offline`.
- Paging and filter: `nextPage` 72-79, `previousPage` 81-88, `cycleFilter` 90-97. Selection packets from the GUI: 0 next, 1 previous, 2 cycle (`handleSelectionRequest` 163-176).
- `updateTradeInfo` (104-115): shows the selected station's TradeStationInfo, or null.
- Page label `%s / %s` at (width - 72, 12).
- Buttons (`func_146284_a` 124-149): 0 close, 2 next page, 3 previous page, 4 cycle filter (label `gui.mail.filter.<ident>`), 5 Use: sets session vars recipient = station name and addressee = TRADER, then closes. Use is enabled only when the station state is OK.
- No station shown: `drawNoTrade`.

### Mail: stamp collector
Classes: `tiles/TileStampCollector.java:15-50` (block `BlockMailType.PHILATELIST`, meta 2), `inventory/InventoryStampCollector.java:8-21`, `gui/ContainerStampCollector.java:9-20`, `gui/GuiStampCollector.java` (no drawing of its own).
- Tick (`updateServerSide` 22-39), every 20 ticks: if filter slot 0 is empty, `getAnyStamp(1)` (any tier). If it holds a stamp, `getAnyStamp(tier of filter, 1)`. If the stamp is not null, `stowInInventory(stamp, inventory, true, 1, 27)` into buffer slots 1 to 27. The stow's leftover is ignored (see bugs).
- Slots: filter slot 0 SlotFiltered at (80,19). Buffer 1-27 SlotOutput at (8+18j, 46+18i), i < 3, j < 9. Player inventory at (8,111).
- Accepts only stamps in every slot (`canSlotAccept` 18-20).
- Restart: the buffer is in the tile's inventory, saved with the tile (TileForestry NBT, not read).
- No recipe in `PluginMail.registerRecipes`.

### Mail: trade station
Classes: `TradeStation.java:29-504` (WorldSavedData "TradePO_" + address; 40-slot inventory `InventoryTradeStation`), `tiles/TileTrader.java:37-278` (block `BlockMailType.TRADESTATION`, meta 1), `gui/ContainerTrader.java:12-53`, `gui/GuiTrader.java:9-33`, `gui/ContainerTradeName.java`, `gui/GuiTradeName.java:11-73`, `commands/CommandMail.java` (`CommandMailVirtualize` 63-92).
- Slots (station inventory; the tile shows it when linked): 0 trade good; 1-4 offer (the price, a set of stacks); 5-10 paper (6 slots); 11-14 stamps (4); 15-29 receive buffer (15); 30-39 send buffer, the trade good's stock (10). SLOT_SIZE 40.
- Screen (`ContainerTrader` 13-48): trade good at (78,109), SlotForestry, blockShift. Offer 1-4 at (69,55), (87,55), (69,73), (87,73), blockShift. Stamps 11-14 at (15,37), (33,37), (15,55), (33,55), SlotFiltered. Paper 5-10 at (15,73), (33,73), (15,91), (33,91), (15,109), (33,109), SlotFiltered. Receive 15-29 SlotOutput, 5 columns x 3 rows at (123+18c, 19+18r). Send 30-39 SlotFiltered, 5 x 2 at (123+18c, 91+18r). Player inventory at (33,138).
- GUI draw (`GuiTrader` 28-32): the station address text at (+19,+22). No gauges in this slice's GUIs.
- Naming: `openGui` (46-49) sends data 1 when unlinked (name screen GuiTradeName), else 0 (trader screen). GuiTradeName's set (66-72) sends PacketTraderAddressRequest(name). Server `handleSetAddressRequest` (207-218) makes the MailAddress and `setAddress` (225-245) runs. A null address throws. On the server, a different or invalid name is tested: NOT_ALPHANUMERIC if not `isValidTradeAddress`, NOT_UNIQUE if a station of that name exists. If both pass, the address is stored and `getOrCreateTradeStation` makes the station with the access owner. The client only stores the address. A response goes to the client when the name matches.
- `isLinked` (123-130): address valid and no NOT_ALPHANUMERIC or NOT_UNIQUE error. Name case is kept as typed; equality is in MailAddress (not read).
- Internal inventory (248-252): on the server with a valid address, the TradeStation (`getOrCreate`: reading it after deletion re-creates an empty one). Otherwise the tile's own (none).
- Status (`updateServerSide` 101-121, every 10 ticks when linked): NO_STAMPS if stamps 11-14 give less than 3 postage (`hasPostageMin`); NO_PAPER if paper is under 2; NO_TRADE if slot 0 is empty or no offer item is in 1-4; NO_SUPPLIES if stock in 30-39 is under one trade good's count; every 200 ticks NO_SPACE_INVENTORY if the receive buffer has no room. These are error icons only. Trades check for themselves.
- Trade, step by step (`TradeStation.handleLetter` 144-244, `doLodge` = delivery flag):
  1. Notice = doLodge and an owner is set.
  2. Not virtual: paper >= 2 if notice, else >= 1; else INSUFFICIENT_PAPER.
  3. Orders = `containsSets(offer 1-4, letter attachments)`; 0 gives INSUFFICIENT_OFFER (all modes).
  4. Not virtual: fillable = orders the stock in 30-39 covers (`countFillableOrders` 246-263: sum of stock / trade good count, capped at orders); 0 gives INSUFFICIENT_TRADE_GOOD; orders = fillable.
  5. Not virtual: storable = how many times the offer fits the receive buffer (`countStorablePayment` 271-280, works on a copy); 0 gives INSUFFICIENT_BUFFER; orders = storable.
  6. Reply = Letter from the station to the letter's sender, text `gui.mail.order.attached`. Attachments: one copy of slot 0 per order, then the surplus (`getSurplusAttachments` 392-429: incoming attachments minus the offer sets consumed, per order).
  7. requiredPostage = reply.requiredPostage(). Not virtual: `canPayPostage(required + (notice ? 1 : 0))` over stamps 11-14 (325-338), else INSUFFICIENT_STAMPS.
  8. stampCount = `getPostage(required, virtual)` (340-362): greedy from P_100 down to P_1; each tier takes min(available, floor(remaining / value)). Virtual availability is 99.
  9. Reply gets those stamps (`PluginMail.items.stamps.get`), is built as a STAMPED stack with NBT and goes to `lodgeLetter(doLodge)`. Not OK gives RESPONSE_NOT_MAILABLE and nothing is consumed.
  10. For each order, each offer stack in 1-4 is copied into the receive buffer 15-29.
  11. `removePaper` (1), `removeStamps(stampCount)` (376-390), `removeTradegood(orders)` (282-297: takes orders x goods count out of stock 30-39).
  12. If notice: confirm letter from the station to the owner, text `gui.mail.order.filled.one` (1 order) or `.multiple` with %COUNT, %SENDER replaced by the buyer's name, one P_1 stamp. Its `lodgeLetter` result is ignored. Then `removePaper` and `removeStamps({0,1})`.
  13. Save. OK.
- Answers, all as chat `for.chat.mail.<identifier>` to the sender, the letter staying in the sender's hand. Station: insufficient_offer, insufficient_trade_good, insufficient_buffer, insufficient_paper, insufficient_stamps. Post office: no_mailbox, not_mailable, already_mailed, not_postpaid, mailbox_full, response_not_mailable. Success: a stamped reply letter to the buyer (goods plus surplus), and the optional confirm letter to the owner.
- Running out: paper, stamps or goods (or buffer room) refuse the letter with its state. Nothing changes and the sender keeps the letter. The station's error icons show NO_PAPER, NO_STAMPS, NO_SUPPLIES, NO_TRADE.
- Virtual: flag `VRT`, toggled by `/forestry mail virtualize <name>` (`CommandMailVirtualize` 71-91; green or red chat). Skips steps 2, 4, 5 and the stamp check in 7; stamps are counted at 99 each (free postage). `getTradeInfo` (123-141) reports OK for a virtual station. Steps 10-12 still run on what the station holds (quirk: real paper, stamps and goods are spent when present).
- Hoppers and sides (`InventoryTradeStation`): accessible slots 5-39 (`func_94128_d` 18-44). Insert (`canSlotAccept` 52-71): paper into 5-10 (Items paper only), stamps into 11-14 (IStamps only), goods into 30-39 (identical to slot 0 only). Slots 0 and 1-4 are never reachable from a side. Extract (`func_102008_b` 47-49): receive buffer 15-29 only. So a hopper fills paper, stamps and goods and drains only the received payment.
- Station NBT (`func_76187_b` 83-99): `owner` (GameProfile NBT), `address` (MailAddress NBT), `VRT`, `IVL` (invalid), inventory of 40 slots. Read (69-81) back the same.
- Tile NBT: `address` (MailAddress NBT, `func_145841_b` 59-66).
- Removal: `TileTrader.onRemoval` (52-56), when linked, calls `deleteTradeStation`: invalidate (IVL), uncache, deregister, delete the `TradePO_` file. `TileForestry.onRemoval` is empty (170-171). The block break's drop of contents is not read (`BlockBase.breakBlock` is not in the outline); see the bug.
- Restart: owner, address, virtual flag, invalid flag and the 40 slots survive; the tile re-links to its station.
- `getTradeInfo` (123-141) gives TradeStationInfo (address, owner, trade good, condensed offer, state). State is the first failing of paper (under 2), postage (`canPayPostage(3)`), goods (`countFillableOrders(1)`), unless virtual.

### Mail: recipes
`PluginMail.registerRecipes` (82-129):
- Letter: shapeless paper + glue gives letters. Glue is the propolis wildcard when apiculture is on, else vanilla `field_151123_aH` (not resolved).
- Paper: one row of three letters (wildcard) gives paper.
- Letters, carpenter: "###" over "###" of `woodPulp` (core), water 250 mB, 10 ticks.
- Stamps (only when `Config.craftingStampsEnabled`; each tier not in `Config.collectorStamps`): "XXX" "###" "ZZZ" with X the tier's crafting ingredient, # paper, Z the stamp glue (honeyDrop when apiculture is on, else `field_151123_aH`) gives 9 stamps. Carpenter alternative: 10 ticks, seed oil 300 mB, "XXX" "###" gives stamps.
- Catalogue: shapeless stamps wildcard + vanilla `field_151122_aG`.
- Mailbox: " # " "#Y#" "XXX", # ingotTin, X chestWood, Y sturdy casing (core).
- Trade station: "Z#Z" "#Y#" "XWX", # bronze tube, X chestWood, Y sturdy casing (core), Z iron tube, W refined circuit board (core).
- Commands: `/forestry mail` (CommandMail, added in preInit 50-63), with `trades` (`CommandMailTrades`, not read) and `virtualize`.

### Mail: bugs and quirks
Fixed in the tickets (duplicates or losses):
- F1 (duplicate): the owner notice's 1n stamp is minted when the station holds no 1n stamp. `removeStamps({0,1})` silently skips, but the confirm letter still gets a new P_1 stamp. Fix: take the notice's 1n inside the same stamp payment as the reply, or refuse with INSUFFICIENT_STAMPS.
- F2 (loss): the owner notice's `lodgeLetter` result is ignored, and paper and the 1n are spent even when the owner has no box (NO_MAILBOX) or it is full (MAILBOX_FULL). Fix: spend the notice's paper and stamp only when the notice is delivered; otherwise the trade completes without a notice or refuses.
- F3 (loss and duplicate): with doLodge false, `handleLetter` still spends paper, stamps and goods (217-219 are not gated) and `lodgeLetter` still collects postage; `storeInPOBox` ignores the flag and stores player letters. Fix: gate spending and postage collection on doLodge, and make `storeInPOBox` honour it. The caller that passes false was not found in the Java read; verify before the ticket is closed.
- F4 (loss): the stamp collector takes a stamp from the post office before knowing it fits; the stow's leftover is ignored. Fix: take the stamp only when buffer slots 1-27 can take it, or return the leftover to `collectedPostage`.
- F5 (loss): `TileTrader.onRemoval` deletes the station file, which holds the stock. Its contents are only kept if the block break drops them before the file goes; a read after deletion re-creates an empty station. Fix: drop the 40 slots first, then delete, and never re-create a deleted station on break.

Quirks left as they are (follow-ups):
- Q1: a virtual station with an empty slot 0 throws a null pointer (steps 6 and 11 read slot 0 without a check). Should be INSUFFICIENT_TRADE_GOOD.
- Q2: a virtual station still spends its real paper, stamps and goods when present (step 11).
- Q3: `getPostage` is greedy and can under-pay when the stamps total enough but the tiers do not fit (e.g. two 2n for 3 postage). The reply is then refused as RESPONSE_NOT_MAILABLE; nothing is lost.
- Q4: a letter with more than one recipient (not reachable from the letter screen) keeps the copies already delivered if a later one fails; the sender keeps the letter, so resending duplicates.
- Q5: an unknown player name gets a zero-UUID profile, so no box is found (NO_MAILBOX).
