# Applied Energistics rv9-i: screens, slots, packets, block drawing

Facts read from the decompiled Java (`assets/decompiled/appeng-rv9-i/appeng/`). Obfuscated names are kept as the code has them (e.g. `c` = ySize field of `avf`, `b` = xSize, `l` = font renderer). Coordinates are GUI-relative (`x`,`y` = top-left of the GUI) unless marked absolute. Colour `4210752` = `0x404040` dark grey text. Every label is drawn with `this.l.b(text, px, py, 4210752)`.

## Conventions (all screens)

- Constructor `AppEngGui(container)` sets ySize `c = 166` (`gui/AppEngGui.java` ctor). xSize `b` is not set by AppEngGui; screens that do not set it inherit the vanilla GuiContainer default. UNSURE: the default value (not in this code; vanilla 1.4.7 is 176).
- Background: one blit of the whole texture at `(x,y)` from `(0,0)` size `b x c`. Texture is `AppEngConfiguration.GfxPath("gui/<name>.png")` or the vanilla `/gui/container.png` (`me/gui/*`). The texture region used is the full xSize x ySize.
- Player inventory label `container.inventory` at `(8, c-96+3)`. Exceptions: Chest `(8, c-96+5)`, Preformatter `(8, c-96+5)`, Interface also writes "Processing" at `(8, c-126+3)`.
- Player inventory: 3 rows x 9 `SlotPlayerInv` at `(8+j*18, Y+i*18)`, hotbar 9 x `SlotPlayerHotBar` at `(8+i*18, Y2)`. The slot index order is: container slots first, then player inventory row 0..2, then hotbar 0..8 (`AppEngContainer` via each `bindPlayerInventory`).
- Slot class rules (from `AppEngContainer.a(slot,...)`, `ISlotPlayerSide`): slots implementing `ISlotPlayerSide` are "player side" (SlotPlayerInv, SlotPlayerHotBar, SlotCraftingTerminal, SlotCraftingMatrix). Shift-click moves items from player side to every non-player, non-SlotFake slot, and the reverse.
- Hover tooltip for `GuiImgButton` (16x16) drawn at `(btn.x+8, btn.y+4)` as `DisplayName + "\n" + DisplayValue` (`AppEngGui.a(int,int,float)`). Box colours: fill `0xF0100010`; border top/left `0x505000FF`, inner edge a darker half-alpha variant of it (`(c & 0xFEFEFE)>>1 | alpha`); first line prefix `§f`, following lines `§7` (`AppEngGui.drawTooltip`).
- Items: a stack with count above 999 (`terminalUseLargeFont`) or 9999 (otherwise) gets an extra tooltip line `Items Stored: N` (US number format, comma grouped). A negative count gets `Items Requestable: N` (`AppEngGui.a(ItemStack,int,int)`, `handleItemTooltip`).
- Slot overlays: an `AppEngSlot` whose cached validity is Invalid is covered with `0x66FF6666` (translucent red) over 16x16. Validity is `slot.a(stack)` OR SlotCraftingTerminal OR SlotOutput OR SlotDisabled OR SlotInaccessable; for SlotValidEncodedPattern also requires `Util.getAssemblerPattern(stack).isEncoded() && isCraftable(world)` (`AppEngGui.a(Slot)`). ME/HD slots are covered with `0x66111111` when the network container is not valid (`IMENetworkContainer.isValid()` false).
- Button class: `atb` = vanilla GuiButton. All AE buttons created as `new atb(1, 238, 94, 42, 20, label)` are 42x20; the sprite/states come from the vanilla button drawing (UNSURE: not in this code). Button positions are reset every frame in the background draw method.
- Icon button `GuiImgButton(x, y, iconIndex)`: 16x16. Draws `gui/states.png` cell `(240,240)` as backdrop then the icon at `((idx%16)*16, (idx/16)*16)`. Colour is `1.0` when hovered, `0.9` grey otherwise. Icons are sprites in a 16-column sheet.
- Icon `drawIcon(x,y,idx)` draws the same sheet cell 16x16 (no backdrop). `drawItem(x,y,stack)` draws an item icon through AppEngRenderItem (count text drawing there: UNSURE, file not read).
- Paged GUIs (`AppEngPagedGui`, adds `next`/`prev` buttons in `A_()`): Next sends packet 10 with int `+1`; Prev sends packet 10 with int `-1`. The GUI sends packet 11 on open.
- Mouse-wheel: `GuiTerminal.d()` handles it (see Terminal).

## 1. ME Chest (ID 1) `me/gui/GuiChest` + `me/container/ContainerChest`

- ySize 246. Title "ME Chest" at (8,10). Inv label at (8, 246-96+5).
- Texture `gui/me_chest.png`.
- Slot 0: `SlotStorageCells(tile.cellinv)` at (152,8). Accepts `AppEngCellRegistry.isCell`.
- Slots 1..63: `SlotME` 7 rows x 9 cols at (8+j*18, i*18+26) (y = i*18+8+18). Network item list, `typeOffset` = index.
- Player inv at y = 166+i*18; hotbar at y = 224.
- ContainerChest: `isValid()` = `tile.provideCell() != null`.

## 2. ME Drive (ID 3, large) `GuiDrive` + `ContainerDrive`

- ySize 222. Title "ME Drive" at (8,6). Texture `/gui/container.png` (vanilla).
- 6 rows x 9 `SlotStorageCells` at (8+j*18, i*18+18), y 18..108. Accept `isCell`.
- Player inv y = 140+i*18; hotbar y = 198.

## 3. ME Drive small (ID 3, `TileDrive.isSmall`) `GuiDriveSmall` + `ContainerDriveSmall`

- ySize 199. Title "ME Drive" at (8,6). Texture `gui/me_drive.png`.
- 5 rows x 2 `SlotStorageCells` at (71+j*18, i*18+14): x 71,89; y 14,32,50,68,86. 10 cells total.
- Player inv y = 117+i*18; hotbar y = 175.

## 4. ME Controller (ID 4) `GuiController` + `ContainerController`

- xSize 222, ySize 196. Texture `gui/me_controller.png`.
- Title: `"ME Controller" + Lines[0]` at (8,6) where Lines = `tile.getMsg().split("\n")`. Lines 1..n drawn at (11, 17+10k), GL scale 0.9.
- Part list (`tile.getParts()`): skip items equal to the controller block. Grid of 30 px sections, 5 per row: item icon at `(col*30+8+30-18, row*18+25)` = `(col*30+20, row*18+25)`. Count text at half scale, right-aligned into the section; count shown as `N`, or `N/1000 + "k"` when N >= 10000 (lowercase k). Icons use `drawItem`.
- Slot W: `SlotWirelessTerminal` (accepts `Items.itemWirelessTerminal`) at (192,10). Slot O: `SlotOutput` (accepts nothing) at (192,68).
- Insert in W with O empty: `tile.encodeWireless(stack)`, item moved W->O (ContainerController.a(IInventory)).
- Close: both slots' items returned to player.
- Player inv y = 115+i*18; hotbar y = 173.

## 5a. Pattern Provider, single (ID 5, not multiblock) `GuiAssembler` + `ContainerAssembler`

- xSize default (UNSURE), ySize 222. Title "ME Pattern Provider" at (8,6). Texture `/gui/container.png`.
- 6 rows x 9 `SlotValidEncodedPattern` (accepts encoded assembler pattern) at (8+j*18, i*18+18).
- Player inv y = 140+i*18; hotbar y = 198.

## 5b. Molecular Assembler Chamber (ID 5 when multiblock complete, ID 17 always) `GuiAssemblerMB` (paged)

- xSize 223, ySize 222. Title "ME Molecular Assembler Chamber" at (8,6). Texture `gui/mcontainer.png`.
- Page label at (178,56): `"<pageNumber+1> / <maxPages>"`, or the cached static string when maxPages is 0.
- Next button (42x20, "Next") at (x+223-48, y+6) = (x+175, y+6). Prev (42x20, "Prev") at (x+175, y+29).
- Next click sends packet 10 int `+1`; Prev sends packet 10 int `-1`. On open sends packet 11.
- Slots: same 6x9 `SlotValidEncodedPattern` grid and player inv as 5a. For the multiblock ID 5 client copy the client builds `GuiAssemblerMB(player, null, new AppEngInternalInventory(null, 54))`; server container uses cluster assembler 0 as the tile.
- Server handling of 10/11: `AppEngServerPacketHandler` types 10, 11 (cluster index math, wraps around; opens GUI 17 for the chosen assembler tile at its coordinates).

## 6. ME Interface (ID 6) `GuiInterface` + `ContainerInterface`

- ySize 196. Texture `gui/me_interface.png`. Title "ME Interface" at (8,6).
- Labels: "Export Config" at (8,23); "Exported Items" at (96,23); "Processing" at (8, 196-126+3 = 73).
- Row y 84: 9 `SlotEncodedPattern` (Crafting inventory) at (8+j*18, 84), j 0..8. Accepts encoded pattern.
- Export config: 2 rows x 4 `SlotFake` (Exports inventory) at (8+j*18, 35) and (8+j*18, 53), x = 8,26,44,62. Ghost slots.
- Exported items: 2 rows x 4 `SlotNormal` at x = 98,116,134,152 (j 5..8), y = 35 and 53.
- Player inv y = 115+i*18; hotbar y = 173.
- On inventory change server calls `myte.d()` (ContainerInterface.a(IInventory)).

## 7. ME Terminal (ID 7 and return ID 15; also controller) `GuiTerminal` + `ContainerTerminal`

- ySize 204. xSize = default + 18 (`this.b += 18`; default UNSURE). Texture `gui/me_term.png`. Title "ME Terminal" at (8,6). Inv label at (8, 204-96+3 = 111).
- Network grid: 5 rows x 9 `SlotME` at x = 9+j*18 (j 0..8: 9..153), y = 18+i*18 (i 0..4: 18..90).
- Player inv: y = 122+i*18 (122, 140, 158); x = 8+j*18. Hotbar y = 180. In a controller-hosted terminal, the hotbar slot equal to the held-item index is `SlotDisabled` (only when the host is a TileController).
- Search field (`GuiTextField`, font, max 15 chars, white text, enable/focus): position (82,6), width 89. Auto-search when `terminalAutoSearch` (config). Each char typed goes to search field first; then `updateSearch()`.
- Scroll bar: track left x = n+175, top y = o+18, height = rows*18, thumb 12x15 from `gui/allitems.png` at u=232 (u=244 when maxScroll is 0) v=0.
- Thumb y = top + (height-17) * currentScroll / maxScroll.
- Scroll drag: pressed inside x in [n+175, n+189), y in [o+18, o+18+rows*18) and maxScroll>0. `currentScroll = round(maxScroll * (mouseY - top - 7.5) / (height - 15))`, clamped 0..maxScroll.
- Mouse wheel: each wheel event moves 1 row (`Mouse.getEventDWheel` clamped to ±1); only when maxScroll > 0.
- `updateSearch()`: `lines = ceil(items/9)`, `maxScroll = max(0, lines - rows)`; `SlotME.setScroll(currentScroll, 9)` sets each slot's typeOffset = realOffset + currentScroll*9 (so slot k shows item index k + 9*scroll).
- Sort buttons, 16x16 `GuiImgButton`, at x = (screenX - 18) (i.e. left of GUI, x-18), y = y+8, y+26, y+44:
  - Button A (`sort`, icon by SortBy): click cycles `AppEngConfiguration.SortBy` via `Platform.nextEnum`. Icon/tooltip: Name -> icon 64 "Item name"; Size -> 65 "Number of items"; Priority -> 66 "Priority / Cell Order"; Cell -> 67 "Cell". DisplayName "Sort By".
  - Button B (`dir`, SortDirection): click cycles `SortDirection`. ASC -> icon 48, DESC -> icon 49, both "Sort Order" / "Toggle sorting direction".
  - Button C (`view`, SortView): click cycles `SortView` and calls `requestUpdate()`. STORED -> icon 16 "View" / "Stored Items"; ALL -> icon 18 "Stored / Craftable"; CRAFTABLE -> icon 19 "Craftable".
  - Every click saves the config (`AppEng.config.save()`), re-sets icons, sets `imeiinv.requestItems = SortView`, calls `resetSearch()`, `setSearch(text)`, `updateSearch()`.
- Title/labels: "ME Terminal" (8,6). Search text is also stored as static `initialSearch`.
- Click path (client): `AppEngGui.a(Slot,int mouseButton,int,int)`:
  - SlotME: `getSlotMEPacket`; type 5 (craft request) if the slot shows count <= 0 and hand is empty; else type 3 (slot click).
  - SlotCraftingTerminal: `getSlotCraftPacket` type 7.
  - Space key held and `enableSpaceClickMoving`: packet 14 with a target byte (see Packets).
  - Else vanilla click.
- Server click (type 3), `AppEngContainer.a(slotNum, mouseClick, holdingShift, player)` for SlotME (mouseClick 0 = left, >0 = right; holdingShift 1 = shift):
  - Shift + right, hand empty: take 1 from network into hand (`mes.a(1)`); if hand has same item and room, add 1 more.
  - Shift + left, or shift with any click on a filled slot: quick-move slot content to player inv (`b(p, slotNum)`), up to 64 per move from SlotME (`SlotME.a(64)`).
  - Hand holds item and network accepts it: left click inserts the whole hand stack (leftover to hand); right click inserts one item.
  - Hand empty and slot has item: left takes up to `maxStack` (`inSlot.d()`); right takes half of min(count, maxStack), at least 1.
  - SlotFake (ghost) click: hand item -> ghost set to hand item (right click sets count 1, left copies full stack); hand empty + right click: `mes.a(1)` decrements; left click: clears.
- Server click (type 3) when the client sent no stack: falls back to normal container click on the slot number when the player holds something.
- Server attunes the typed slot: `SlotME.attuneSlot(item)` finds the index of the same item type in the network list and stores it, then the click runs, then `resetSlot()`.
- Crafting result (type 7): `SlotCraftingTerminal.doClick` (see Crafting terminal).

## 8. ME Crafting Terminal (ID 13 and return ID 16) `GuiCraftingTerminal` + `ContainerCraftingTerminal`

- Subclass of GuiTerminal. ySize 231 (`c = 231`), texture `gui/me_craftingterm.png`. Title "ME C-Terminal" at (8,6).
- Network grid: rows = 3 (from `TileCraftingTerminal`), 9 cols, same x as the terminal, y = 18, 36, 54.
- Player inv y = 149+i*18 (122+27 offset); hotbar y = 207.
- Crafting result: `SlotCraftingTerminal` at (125,99), accepts nothing by insertion (craft-only via doClick). Implements ISlotPlayerSide.
- 3x3 matrix: `SlotCraftingMatrix` (ISlotPlayerSide, extends SlotPlayerInv) at (31+x*18, 81+y*18): x 31,49,67; y 81,99,117. Index = x + y*3.
- Result recalculated on matrix change (`ContainerCraftingTerminal.a(IInventory)`) from the 3x3 recipe via `CraftingManager`.

### Crafting terminal click (`SlotCraftingTerminal.doClick`, server only)

- Left click: 1 craft into the hand. Right click: crafts up to `floor(maxStack / perCraft)` into the hand. Shift click: up to `floor(maxStack / perCraft)` into the player inventory via `InventoryAdaptor`.
- Each craft (`craftItem`): recipe found by `Platform.findMatchingRecipe` on the 3x3 matrix. For each filled matrix cell, `gi.usePowerForAddition(1) > 0` gates the pull, then `MEInventoryUtil.extractItemsByRecipe` pulls the ingredient from the network into `set[x]`.
- After the vanilla craft pickup, each matrix cell that became empty is refilled with `set[x]` from the network. A cell that is still non-empty gets `set[x]` returned to the network with `inv.addItems`. Leftovers are dropped to the world (`Platform.spawnDrops`).
- So the grid takes its ingredients from the network and returns them on craft. Clearing the grid on close: UNSURE (TileCraftingTerminal not read).

## 9. Crafting request (ID 12) `GuiCrafting` + `ContainerCrafting`

- ySize 107 (`c=107`). xSize default (UNSURE). Texture `gui/crafting.png`. Title "ME Crafting" at (8,6).
- Item slot: `SlotInaccessable` at (79,53): shows the requested item; accepts nothing.
- Count field: `GuiTextField` at (12,56), width 59, digits only, white.
- Buttons 42x20 at:
  - "+1" (x+19, y+26); "+10" (x+69, y+26); "+64" (x+119, y+26).
  - "-1" (x+19, y+76); "-10" (x+69, y+76); "-64" (x+119, y+76).
  - "Begin" (x+120, y+51).
- Count rules: +1 adds 1; +10 adds 9 if count==1 else 10; +64 adds 63 if count==1 else 64. Minus adds the negative. Clamped to 1..4096.
- Begin sends packet 6: int 6, int 1, int length, NBT {"#0": item, "C0": count}.
- Typed digits: `Integer.valueOf(field)`, clamped to 1..4096 (rewrites field if over).

## 10. Crafting Monitor (ID 21) `GuiCraftingMonitor` + `ContainerCraftingMonitor`

- Paged (Next/Prev as above). ySize 210. xSize default (UNSURE). Texture `gui/me_craftingmon.png`.
- Title "ME Crafting Monitor" (8,6); "Currently Crafting" (8,21); "Missing Materials" (8,89).
- Job item slot: `SlotInaccessableHD` at (152,8).
- Dependencies: 3 rows x 9 `SlotInaccessableHD` at (8+x*18, 32+y*18): y 32, 50, 68.
- Missing: 3 rows x 9 `SlotInaccessableHD` at (8+x*18, 100+y*18): y 100, 118, 136.
- Prev button at (x+9, y+155); Next at (x+127, y+155) (42x20).
- Tooltip "To Cancel a job or sub-job,\nLeft shift+click the item." drawn every frame at (x-12, y+210+30) with forceWidth = xSize (always visible, not hover-based).
- Shift + left click on dep/missing slot: packet 12 with the job item and the sub-job item (`CraftingJobPacket.writeItem`); server calls `tc.cancelJob(job, subjob)`.
- Server container update: job list from `tc.getJobList()`; index chosen by JobItem; dependencies and missing lists filled from `CraftingJobPacket`.

## 11. Pattern Encoder (ID 2) `GuiPatternEncoder` + `ContainerPatternEncoder`

- ySize 166 (default c). xSize default (UNSURE). Texture `gui/me_pattern_encoder.png`. Title "ME Pattern Encoder" (8,6). Inv label (8,73).
- Encode button 42x20 "Encode" at (x+110, y+56). Click sends packet 1 (int 1).
- Slots:
  - Blank pattern input `SlotUnencodedPattern` at (151,35): max 1, accepts blank pattern or assembler pattern.
  - Output `SlotFake` at (124,35) (fed from `InventoryPaternEnc.craftResult`).
  - Ingredient grid: 3x3 `SlotFake` at (30+x*18, 17+y*18): x 30,48,66; y 17,35,53.
- Player inv y = 84+i*18; hotbar y = 142.
- Server encode (type 1): blank pattern replaced by encoded pattern item; `ap.encodePattern(9 grid items, output)`; input re-set; container refresh.
- `InventoryPaternEnc.change()` recomputes output from the 3x3 grid via `CraftingManager`; loading an encoded pattern fills grid and output from `ap.getCraftingMatrix()` / `ap.getOutput()`.
- Close: input pattern returned to player.

## 12. Preformatter (ID 8) `GuiPreformatter` + `ContainerPreformatter`

- ySize 246 (`c=246`). xSize default (UNSURE). Texture `gui/me_preformatter.png`.
- Title "ME Preformatter" at (8,10). Label "Name: " at (48,30). Inv label at (8, 246-96+5 = 155).
- Name field `GuiTextField` at (82,30) width 89, max 15 chars.
- Button "Format" 42x20 at (x+104, y+6). Its label is "Clear" when the cell slot is empty, else "Format".
- Cell slot `SlotStorageCells` at (152,8).
- Type list: 6 rows x 9 `SlotFakeTypeOnly` at (8+j*18, i*18+44): y 44..134.
- Player inv y = 166+i*18; hotbar y = 224.
- Button click sends packet 4: int 4, int length, UTF-8 bytes of name. If the cell slot is empty, name field is cleared after sending.
- Server (type 4): with a basic cell present, `setPreformattedItems(types' items)`, `setName(name)`, cell inventory marked dirty. Else every type-list slot is cleared and `updateClient()`.
- `snagNameFromCell()`: when the cell changes, name field = `AppEngCellRegistry.getCellHandler(cell).getName()`.

## 13. IO Cable: ME Import Bus (`TileInputCable`) / ME Export Bus (`GuiIOCable`) (ID 9)

- ySize 166. Title: "ME Import Bus" if the tile is `TileInputCable`, else "ME Export Bus", at (8,6). Inv label (8,73). Texture `gui/me_bus.png`.
- Buttons: RedstoneMode `rsBtn` at (x+126, y+24); StackMode `sBtn` at (x+126, y+46). 16x16 each. Initial icon 0 and 16; set from config.
  - Click on rsBtn: `ConfigureableTileUtil.nextConfiguration("RedstoneMode")`; sBtn: `nextConfiguration("StackMode")`.
  - Tooltips:
    - RedstoneMode: "Redstone Mode". Ignore -> icon 3, "Always active"; WhenOff -> icon 0, "Active without signal"; WhenOn -> icon 1, "Active with signal"; OnPulse -> icon 2, "Activate once per pulse".
    - StackMode: "Stack Mode". Single -> icon 16, "Move single items"; Stack -> icon 17, "Move stacks of items"; Craft -> icon 18, "Move single items / craft"; CraftOnly -> icon 19, "Always craft items".
- Filter slots: 4 cols x 2 rows `SlotFakeTypeOnly` at (53+x*18, 26+y*18): x 53,71,89,107; y 26,44. Config inventory.
- Player inv y = 84+i*18; hotbar y = 142.

## 14. IO Port (ID 20) `GuiIOPort` + `ContainerIOPort`

- ySize 166. Texture `gui/cellload.png`. Title "ME IO Port" (8,6). Inv label (8,73).
- Cell slots: 3 rows x 2 `SlotStorageCells` at (19+x*18, 17+y*18): x 19,37; y 17,35,53. Plus 3 rows x 2 at (122+x*18, 17+y*18): x 122,140.
- Buttons (16x16):
  - `opBtn` (SortDirection icon) at (x+80, y+17). Icon LEFT (51, "Transfer data to Storage Cell") if opMode == "Fill" else RIGHT (50, "Transfer data to Network"). Click cycles `OperationMode`. Note: `opMode == "Fill"` uses reference equality on String: UNSURE whether it matches.
  - `fmBtn` (FullnessMode icon) at (x+70, y+53). Empty -> icon 80 "Move to output when empty."; Half -> icon 81 "Move to output when work is done."; Full -> icon 82 "Move to output when full.". DisplayName "Operation Mode". Click cycles `FullnessMode`.
  - `rsBtn` (RedstoneMode) at (x+90, y+53). Same tooltips as IO cable. Click cycles `RedstoneMode`.
- Decoration: `drawIcon(x+58, y+17, 67)` (the "Cell" sort icon from states.png) and `drawItem(x+102, y+17, Blocks.blkDrive)`.
- Player inv y = 84+i*18; hotbar y = 142.

Note: the 6 cell slots in ContainerIOPort are `SlotStorageCells`, with the cell filled by the player.

## 15. Level Emitter (ID 14) `GuiLevelEmitter` + `ContainerLevelEmitter`

- ySize 166. Title "ME Level Emitter" (8,6). Inv label (8,73). Texture `gui/me_emitter.png`.
- Count field `GuiTextField` at (12,41), width 59.
- Buttons (42x20): "+1" (x+19, y+14); "+10" (x+69, y+14); "+64" (x+119, y+14). "-1" (x+19, y+56); "-10" (x+69, y+56); "-64" (x+119, y+56).
- Count rules as crafting: clamp 1..1073741824 (2^30). Starts at `tile.configuredLimit`.
- Each change sends tile action 2 with int count (`AppEngTile.sendAction(2, ...)`).
- Typed digits: `Integer.valueOf`, clamped, then sent.
- `rsBtn` (RedstoneModeEmitter) 16x16 at (x+120, y+36). Initial icon 1. Tooltip "Redstone Mode": WhenOff -> icon 0 "Emit when levels are below limit."; WhenOn -> icon 1 "Emit when levels are above limit.". Click cycles RedstoneMode.
- Slot: `SlotFakeTypeOnly` at (80,37) (the watched item type).
- Player inv y = 84+i*18; hotbar y = 142.

## 16. Storage Priority (ID 19) `GuiPriority` + `ContainerPriority`

- ySize 107. Title "ME Storage Priority" at (8,6). Texture `gui/priority.png`. No inventory label, no player inventory, no item slots (ContainerPriority has only the ctor, `isValid`-style `a(...)` returns true; no `addSlot`).
- Count field at (61,56), width 59.
- Buttons 42x20: "+1" (x+19, y+26); "+10" (x+69, y+26); "+64" (x+119, y+26). "-1" (x+19, y+76); "-10" (x+69, y+76); "-64" (x+119, y+76).
- Clamp 1..4096. Each change sends tile action 1 with int count.
- Starts at `tile.getPriority()`.

## 17. ME Wireless Access Point (ID 10) `GuiWireless` + `ContainerWireless`

- ySize 166. Title "ME Wireless Access Point" (8,6). Inv label (8,73). Texture `gui/me_upgrade.png`.
- Slot `SlotRangeBooster` at (80,37): accepts `Materials.matWirelessBooster` (same item type).
- Player inv y = 84+i*18; hotbar y = 142. On inventory change server `tile.d()`.

## 18. ME Storage Bus (ID 18) `GuiStorageBus` + `ContainerStorageBus`

- ySize 222. Title "ME Storage Bus" (8,6). Inv label (8,126). Texture `/gui/container.png`. No buttons.
- 6 rows x 9 `SlotFakeTypeOnly` at (8+j*18, i*18+18): y 18..108 (config inventory).
- Player inv y = 140+i*18; hotbar y = 198.

## 19. P2P Tunnel (ID none in handler; `GuiP2PTunnel`) `ContainerP2PTunnel`

- ySize 222. Title "ME P2P Tunnel" (8,6). Texture `/gui/container.png`.
- 6 rows x 9 slots of the plain vanilla `Slot` class (not AE slot classes) at (8+j*18, i*18+18), tile inventory 54. Accepts any item.
- Player inv y = 140+i*18; hotbar 198.
- Not wired in `AppEngGuiHandler` (no ID): UNSURE if reachable.

## 20. Programmable Interface (`GuiProgramableInterface`) `ContainerProgramableInterface`

- ySize 222. Title "ME Programable Interfacce" (sic) at (8,6). Texture `/gui/container.png`.
- 6 rows x 9 plain vanilla `Slot` at (8+j*18, i*18+18), tile inventory.
- Player inv y = 140+i*18. Hotbar uses `SlotPlayerInv` (not the hotbar class), y = 198.
- Not wired in `AppEngGuiHandler`: UNSURE if reachable.

## 21. Grinder (ID 11, `tech1`) `tech1/gui/GuiGrinder` + `tech1/container/ContainerGrinder`

- ySize 166. Title "Quartz Grind Stone" (8,6). Texture `gui/grinder.png`. Inv label (8,73).
- Inputs: 3 plain `Slot` of `te.storage` 0..2 at (12,17), (30,17), (48,17).
- Middle: `SlotInaccessable` (accepts nothing) of storage 6 at (79,35).
- Outputs: 3 `SlotOutput` (accepts nothing) of storage 3,4,5 at (112,53), (130,53), (148,53).
- Player inv y = 84+i*18; hotbar uses `SlotPlayerInv` at y = 142.

## Terminal details (summary)

- Rows: 5 (ME Terminal), 3 (crafting terminal). Columns: 9 always. Items per page = 9*rows.
- Sort modes: SortBy {Name, Size, Priority, Cell}; SortDirection {ASC, DESC} (icons 48/49) and transfer LEFT/RIGHT used by IO port; SortView {STORED, ALL, CRAFTABLE}. Each button click cycles the enum via `Platform.nextEnum` (order of enum constants: UNSURE, enum file not read).
- Search: text field (82,6) w89 in terminal, (82,6) in crafting terminal too (same base). Filters `imeiinv.setSearch`.
- Amount text in a slot: drawn by AppEngRenderItem (not read: UNSURE). Terminal tooltip amounts: `Items Stored:` / `Items Requestable:` as above.
- K/M format in the world-drawn storage monitor only: `RenderStorageMonitor` (see Rendering).

## Packets (channel `AX2AppEng.net`)

Client -> server (`AppEngServerPacketHandler.onPacketData`; first int = type):

| Type | Sent by | Payload after type | Server action |
|---|---|---|---|
| 1 | Pattern encoder Encode | none | If input is blank pattern, swap for encoded pattern item; encode 9 grid items + output; reset input; `p.a(c,0,fish)` sync. |
| 2 | Terminal requestUpdate / view change | int (ignored), UTF `SortView` name | If container is `IMENetworkContainer`: set `requestItems`, `update()`, send all `getDataPacket()` to player. |
| 3 | Terminal ME slot click | int mouseClick, int shift, int slotNumber, int count=1, int len, NBT {"#0": item, "C0": count} | `handleSlotMEPacket`: attune slot if item given, run click, reset; else normal click on slot number when player holds item. Then sync all slots. |
| 4 | Preformatter Format/Clear | int len, UTF-8 name | Apply to basic cell or clear type list; updateClient for clear. |
| 5 | Terminal craft request (ME slot with count <= 0 and empty hand) | same as 3 | `handleCraftPacket`: `gi.craftGui(player, tile, item)` (opens craft GUI). |
| 6 | Crafting GUI Begin | int 1 (items), int len, NBT {"#0", "C0"} | For each: `gi.craftingRequest(item, true)`; open GUI 16 (crafting terminal) or 15 (terminal) at controller location; `gi.addViewingPlayer`. |
| 7 | Crafting result slot click | same as 3 | `handleSlotCraftPacket` -> `SlotCraftingTerminal.doClick`; then sync all slots. |
| 8 | ConfigureableTile config set (UNSURE sender) | int x,y,z, int lenName, int lenValue, UTF8 name, UTF8 value | `IConfigureableTile.setConfiguration(name,value)`; `world.markBlockForUpdate`-style `k.i(x,y,z)`. |
| 9 | Tile action (sendAction) | int x,y,z, int actionId, rest of stream | `AppEngTile.actionHandler(player, id, stream)` (implementations UNSURE). |
| 10 | Paged GUI Next/Prev | int delta (+1/-1) | Assembler: move cluster index with wrap, open GUI 17 for that assembler. Crafting monitor: move JobItem to next/prev job, `updateClient()`. |
| 11 | Paged GUI on open | none | Reply type 11 to player: int offset (index of current), int count. Crafting monitor: also `updateClient()`. |
| 12 | Crafting monitor shift-click on sub-job | CraftingJobPacket.writeItem(job), writeItem(subjob) | `tc.cancelJob(job, subjob)`. |
| 14 | Space-click move (client has space held, config on) | int 14, byte target (0 hotbar, 1 player inv, 2 other non-fake, absent for SlotFake) | For each slot of that kind, `forceUpdate` and shift-move (`b(player, slotIndex)`). A SlotFake click sends no target byte, so the server's `readByte` fails and nothing happens (derived from code). |

Server -> client (`AppEngClientPacketHandler.onPacketData`):

| Type | Payload | Client action |
|---|---|---|
| 0 | int x,y,z; then tile data | Tile: `IAppEngNetworkTile.handleTilePacket`; `IConfigureableTile` config read from NBT (`ca.a(stream)`) for each key; `AppEngTile.markForUpdate()` and `networkedUpdate()` on the open AppEng GUI. |
| 2 | NetworkedIMEI data (`readPacket`) | `IMENetworkContainer.GetNetworkIME().readPacket(packet)`; `update()`. |
| 11 | int offset, int count | Paged GUI: `pageNumber = offset`, `maxPages = count`. Label shows `pageNumber+1`. |
| 13 | int gIdx | Only with `gfxCableAnimation`: `TileCableBase.initBlink(gIdx)`, mark matching cable tiles in the world for update. |

Server-side slot sync after 3, 5, 7, 14: `pmp.a(container, list of all slot stacks)` (full resend of every slot stack).

Overall notes:
- All packets are `di` objects on channel `AX2AppEng.net`; the client sets `r = false` on each.
- Items in packets are `NBT`: `"#0"` = item tag, `"C0"` = count (`bq`/`ca` compound class).
- Server checks: container instance type check before each action (`instanceof`), player's open container `bL`, and tile lookups by coordinates; no range or permission checks beyond those (UNSURE: not verified for all paths).

## Rendering (`render/`)

### AppEngBlockRenderer (inventory and world drawing)

- Box helper `renderBox(block, renderer, metadata, offset, T)`: bounds `0.5 ± T` on all three axes (cube side 2T). All six faces use one texture `tex` (= `renderer.d` if >= 0 else `overrideTexture`). So: one sprite on every side.
- `renderTipPart(block, renderer, metadata, offset, T)`: forces texture 14 on all its faces, then clears override. Box: X from `offset-0.076` to `offset+0.076`; Y and Z `0.5 ± T`. A flat stub pointing along the X axis from the left edge.
- Stub sets (offset, T), in order:
  - Input cable: (0.076, 0.30), (0.152, 0.25), (0.228, 0.20), (0.304, 0.15).
  - Output cable: (0.076, 0.10), (0.152, 0.15), (0.228, 0.20), (0.304, 0.25).
  - Storage bus: (0.076, 0.50), (0.152, 0.45), (0.228, 0.30), (0.304, 0.15).
- Final core box (`renderInventoryBlock`), bounds set before six face draws:
  - Input / output / storage bus: X 0.20..1.00, Y and Z 0.32..0.68.
  - Basic cable, dark cable, colourless cable, cable (`BlockCable`, `BlockDarkCable`, `BlockColorlessCable`): X 0.00..1.00, Y and Z 0.32..0.68 (single box, no stubs).
  - Level emitter: `renderTorchAtAngle()` (quads using terrain sprite index 34, torch art, UNSURE which image), then `renderBox(block,...,0, 0.2)` with override texture 17 on every face (cube 0.3..0.7), then core box X 0.32..1.00, Y and Z 0.32..0.68.
  - Other blocks: full cube 0..1.
- Final face draws use the block's own per-side sprite: `block.a(side, metadata)` (side 0 down, 1 up, 2 north, 3 south, 4 west, 5 east), unless `renderer.d >= 0`.
- Stub and core draws happen in the inventory pass. Stubs and the core box both draw with the `tessellator` at GL rotation 180 about Y, translate -0.5.
- World pass: `renderWorldBlock` delegates to `AppEngTile.renderWorldBlock` or `AppEngTile.defaultRenderWorldBlock` (both not read: UNSURE). Cables' world model is not in these files.
- `shouldRender3DInInventory()` = true. Render ID allocated with `RenderingRegistry.getNextAvailableRenderId()`.

### BlockRenderer (generic oriented boxes, used by tiles)

- `renderBlockAt(originX..Z, x,y,z, sx,sy,sz, Quaternion rot, AppEngTile te)`: draws a box centred at (x,y,z) with half-sizes `sx/2, sy/2, sz/2` (the given sizes are halved first). Six faces, each with its own sprite from `te.getBlockTextureFromSide(ForgeDirection.ordinal())`: UP, DOWN, EAST, WEST, SOUTH, NORTH.
- Face shading factors: UP 1.0, DOWN 0.5, EAST 0.8, NORTH 0.8, WEST 0.6, SOUTH 0.6, multiplied by `brightness` = average of the six neighbour light values `AppEng.blockWorld.e(world, x, y±1, ...)` divided by 6 (the meaning of `e(...)` UNSURE; it is a light query in this code base).
- Sprite index -> UV: `row = idx/16`, `col = idx%16`, UV cell 1/16 of the atlas.
- `renderSide(centre, left, up, brightness, rot)`: 4 corners `centre ± left ± up`, rotated by quaternion `rot`, offset by the origin, drawn with colour `brightness` (`tess.c`).
- Bug in plain code: `FromAxis(x,y,z,angle)` never assigns `out.x`, so the quaternion's X component is always 0. Observed; not reproduced in our port.
- `begin`/`end` throw `AppEngException` on double begin / end without begin (misspelled text "RENEDER ...").

### RenderCableBase (cable flashes only)

- Draws only when `tile.k != null && tile.isFlashing()`: binds `tile.q().getTextureFile()`, translates by `(-l+x, -m+y, -n+z)`, sets override brightness 15, calls `tile.drawFlashes(blockRenderer)`, resets brightness to -1. Cable body/stub boxes are not in this class.

### RenderStorageMonitor (item and number on a monitor face)

- Only when `item != null && tsm.hasPower`.
- Face from `tsm.rotation` via this table to ForgeDirection index: 0->3 (SOUTH), 1->4 (WEST), 2->2 (NORTH), 3->5 (EAST), 4->1 (UP), 5->0 (DOWN).
  - The mapped values are ForgeDirection ordinals (0 DOWN, 1 UP, 2 NORTH, 3 SOUTH, 4 WEST, 5 EAST).
- Position: centre `(x+0.5, y+0.5, z+0.5)` offset by `0.76 * direction`.
- Per-direction GL transforms:
  - UP: scale(1,-1,1), rotate +90 about X, spin*90 about Z.
  - DOWN: scale(1,-1,1), rotate -90 about X, spin*-90 about Z.
  - EAST: scale(-1,-1,-1), rotate -90 about Y.
  - WEST: scale(-1,-1,-1), rotate +90 about Y.
  - NORTH: scale(-1,-1,-1).
  - SOUTH: scale(-1,-1,-1), rotate 180 about Y.
- Item icon: scale 0.023809524 (1/42), translate (-8, -12.2, -10.4), z scale 0.005, light `16777472` (0x01000100 packed), item drawn at (0,0) via the item renderer.
- Number text: `qty` as string; if `qty > 1000000` -> `qty/1000000 + "M"`; else if `qty > 9999` -> `qty/1000 + "K"` (uppercase). Otherwise raw. Font scale 0.016129032 (1/62), translated (0, 0.14, -0.24), centred by `-0.5*width`, z -1.0, colour 0 (black).
- Note the K format here is uppercase `K` and threshold 9999 (`>`), while the controller GUI uses lowercase `k` at 10000+. Keep both as observed.

### MERenderEvents

- Constructor: registers `RenderCableBase` for `TileCableBase` only when `gfxCableAnimation`; always registers `RenderStorageMonitor` for `TileStorageMonitor`.
- Tick (RENDER type): `TicksBetweenFlashes` counts down; at 0, `TileCableBase.Blinks` is cleared. Label "ME Render Event".

## UNSURE list (not proven by the code read)

- xSize default for every screen that does not set `b` (vanilla value assumed 176). Terminal xSize = that default + 18.
- Button sprite and hover/disabled states (vanilla GuiButton; not in these files).
- Item amount text drawn in slots (AppEngRenderItem not read).
- K/M rules in terminal lists (no code read beyond the storage monitor).
- Enum constant order for SortBy, SortDirection, SortView, ViewItems and `nextEnum` cycling.
- `ConfigureableTileUtil`, `AppEngTile.sendAction` / `actionHandler` / `renderWorldBlock`, `TileCraftingTerminal` (clearing the grid on close), `NetworkedIMEI` (packet 2 body), `CraftingJobPacket` body, `Util`, `IPriorityTile`.
- Whether `opMode == "Fill"` (IO port) matches at runtime (reference comparison).
- P2P tunnel and programmable interface: no GUI ID in `AppEngGuiHandler`, so reachability UNSURE.
- SlotNormal accept rule (class has no override in this file; behaviour is vanilla Slot).
- Cable world model, flashes and stub sprites in the world pass (TileCableBase not read).
- Level emitter torch sprite identity (index 34 in the terrain sheet).
- Packet 14 target-byte behaviour for SlotFake: derived from code (readByte EOF), not run.
