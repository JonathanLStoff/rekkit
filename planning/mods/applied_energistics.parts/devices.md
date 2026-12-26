# Applied Energistics rv9-i (MC 1.4.7): devices and buses, factual notes

Source: `assets/decompiled/appeng-rv9-i/appeng/`. Covered: `me/tile/*` except TileController, TileAssembler, TileAssemblerMB, TileCraftingMonitor; `tech1/tile/*`.
Names are the decompiled (obfuscated) ones. Working mapping used below (inferred from use, UNSURE unless noted):
`g()` = per-tick update; `a(bq)` = readFromNBT; `b(bq)` = writeToNBT; `d()` = inventory changed; `k` = world; `l,m,n` = x,y,z;
`k.q(x,y,z)` = tile at pos; `ur` = ItemStack (`.a` = stack size, `.l()` = copy); `bq` = NBTTagCompound; `la` = IInventory;
`k_()` = size; `a(int)` = getStack; `a(int,ur)` = setStack; `c()` = stack limit; `b()` = name; `ke.c(x)` = floor (`&3` = rotation index).
NBT accessors: `c(key)` byte/int read, `e(key)` short/int read, `n(key)` boolean read, `i(key)` string read, `l(key)` compound read.

Common to all cables/buses: `getLightOpacity()`=1; `setOrientationBySide` copies `getColor()` from the tile behind the placed face (`pos.add(orientation,-1)`) if that tile is IColoredMETile. `cycleOrientation()` steps ForgeDirection ordinal +1 mod 6. `canConnect(dir)` = dir != orientation (so the front face is open, all others connect).

---

## TileCable (me/tile) — plain coloured cable
- Inventory: none. Power drain: not overridden here (inherits from TileCableBase, UNSURE).
- Tick: none (no `g()` override).
- State: `ColorOffset` int, default 0. `getColor()`/`setColor()` read/write it. `isColored()` true.
- Render: colour index 20 if offset 0, else `15 + offset*16`; core texture 17 (`renderWorldBlock`). Not a normal cube.
- NBT: `co` (byte) written/read in `b`/`a`.
- Drops: none defined here (UNSURE: inherited).
- Connections: via TileCableBase (not in these files).

## TileColorlessCable (me/tile) — colourless cable
- No inventory, no tick, no power code here. `getColor()` = -1. Not IColoredMETile.
- `connectThough(x,y,z)` = `connections == 2` and connects both ways along the axis (straight-run test).
- Render: straight run segments get a thin 0.18 box with texture 101 (override) when connected straight on X, Y or Z; otherwise 0.14 core (tex 17) plus 0.18 shell (tex 17) with `renderCableAt`. Block texture from side: 85.
- NBT: none of its own (base only).

## TileDarkCable (me/tile) — dark cable (IGridMachine, IOptionalMETile)
- No inventory. Tick: none. `getPowerDrainPerTick()` = 0.0.
- Colour: `color` int (default 0), NBT `co` (byte). `isLit` field is read in render and packet but never assigned in this file (UNSURE who sets it).
- `connectsTo(world,x,y,z)`: neighbour counts only if it is an IDirectionalMETile that accepts the connection from this side, AND then: an IColoredMETile with the same colour, OR a `TileME`. Anything else = no connection.
- Render: core texture from `cableColorTexturesLit[color]` if lit else `cableColorTexturesDark[color]` (tables not in these files, UNSURE contents); shell texture 17.
- Redstone: `canConnectRedstone` true. `onUpdateRedstone` = base, then `Util.updateGridAt` at own position and `markForUpdate()`. `isEnabled()` = `getRedstoneState()`.
- Packet: writes colour byte and redstone state boolean; client reads them.
- Block: not a normal cube; texture 17 all sides.

## TileInputCable (me/tile) — input bus / "input cable" (ITileIOCable, IConfigureableTile)
- Inventory: `item` = 8 slots (`AppEngInternalInventory` used as a filter list; `getConfiguration()` returns it).
- Power: 1.0/tick (`getPowerDrainPerTick`).
- Tick (`g`): every 5 ticks (`delay = 5`), calls `InputItems()` if the redstone condition passes:
  - `RedstoneMode` Ignore: always; WhenOff: only when no redstone; WhenOn: only when redstone; OnPulse: only through `pulseRedStone()` (protected override, fires on pulse; when pulses are sent is UNSURE, in TileCableBase).
- `InputItems()` (needs `isPowered()`): target = tile at `pos + orientation` (`wc.add(orientation,1)`), adaptor = `InventoryAdaptor.getAdaptor(target, orientation.opposite)`.
  - Filter list = `item.getIMEI().getAvailableItems`. If the list is empty, one "any item" pass (null filter).
  - For each filter: `canGet = simulateRemove(Stack ? 64 : 1, filter)`. Grid `mei.calculateItemAddition(canGet)` gives leftover that does not fit. `Amount = canGet - leftover`. If `Amount > 0` and `gi.useMEEnergy(Amount)` succeeds: `signalInput(mei, removeItems(Amount, filter))`, then return. So at most one transfer of one filter per run; energy cost = amount moved (1 unit per item).
  - If no grid or no network array: returns without doing anything.
- `StackMode`: Single (1 item per run) / Stack (up to 64 per run).
- `RedstoneMode`: Ignore, WhenOff, WhenOn, OnPulse. Enum names via `nextConfiguration` (cycles with `Platform.nextEnum`).
- `setConfiguration("StackMode", v)`: sets `sMode` but returns the old `rsMode` string (BUG in code: `old = this.rsMode.toString()` in the StackMode branch of `setConfiguration`; the same pattern is in TileOutputCable).
- Facing: `orientation` (ForgeDirection, default UP). Is the output side (the face that is not connectable); front face is not connected (`canConnect`).
- Redstone input: `canConnectRedstone` true.
- Render: core colour index `cableColorTexturesLit[color]`, shell 17, four tip boxes (tex 14) at offsets 0.076/0.152/0.228/0.304 with thickness 0.3/0.25/0.2/0.15.
- NBT: `co` (byte colour), `ori` (byte facing), `rsMode` (string), `sMode` (string), `it` (compound of the 8-slot filter). Bad enum string resets both modes to Ignore/Single.
- Drops: base only (UNSURE). Packet: super, then orientation byte and colour byte; the client calls `markForUpdate()`.

## TileOutputCable (me/tile) — output bus / "output cable" (IPushable, ITileIOCable, IDirectionalMETile)
- Inventory: `item` = 8 filter slots. Power: 1.0/tick.
- Tick (`g`): every 5 ticks, same redstone gating as the input bus (Ignore / WhenOff / WhenOn / OnPulse via `pulseRedStone()`).
- `OutputItems()` (needs `isPowered()`): for each filter slot `x` in 0..7 with an item `itstck`:
  - target = tile at `pos + orientation`, adaptor = `getAdaptor(target, orientation.opposite)`. If no adaptor, skip this slot.
  - `willAdd.a` = `Stack ? itstck.d() : 1` (`d()` = max stack size, UNSURE which one).
  - `canGet = ia.simulateAdd(willAdd)`; `willAdd.a -= canGet` (what does not fit).
  - Needs `gi` (grid), else returns. `tc = gi.getController()`.
  - If `craftingManager.isCrafting(willAdd)` it skips the slot.
  - `CraftOnly`: `tc.getCraftAmount(willAdd)`; if not null: `tc.pushRequest(willAdd, this, true)` and `requestedPreReqs(tc.craftingRequest(...))`. (Crafting only, nothing extracted.)
  - `Craft`: `requestedPreReqs(tc.pushRequest(willAdd, this, true, true))` (craft if needed).
  - `Single`/`Stack` (the final `else if`): `mei.extractItems(willAdd)`; `allowItems = gi.usePowerForAddition(is.a)` (power limits the amount). Anything over the allowance is put back with `mei.addItems`. Remainder goes to target with `ia.addItems(is)`. Returns after one successful extraction (one slot per run).
- `StackMode`: Single, Stack, Craft, CraftOnly (enum order as code).
- `canPushItem(out)` / `pushItem(out)` (IPushable): target = `pos + orientation`. `pushItem`: `allowItems = gi.usePowerForAddition(out.a)`; pushes the allowed part with `ia.addItems`; returns the unpushed remainder (null if all moved). No grid = returns `out` unchanged. `canPushItem` = `simulateAdd(out) == null`.
- Connections, colour, render: as TileInputCable (core 17/lit colour, four tip boxes tex 14 with thickness 0.1/0.15/0.2/0.25).
- NBT: `co`, `ori`, `rsMode`, `sMode`, `it`. Same StackMode-setConfiguration bug as the input bus.
- Crafting manager: created with `new CraftingManager()` in the constructor and on `setGrid` (not the interface type).

## TileStorageBus (me/tile) — storage bus (IItemCache, ICellContainer, IIMEInventoryWatched, IPushable, ITileIOCable, IPriorityTile)
- Inventory: `storeable` = 56 slots (filter/"preformatted" list; `getConfiguration()` returns it).
- Power: 1.0/tick. Priority: `priority` int, default 1, NBT `priority`; action 1 sets it (`actionHandler`).
- Facing `orientation`, colour `color`, NBT `co`, `ori`, `fMode` (string), `priority`, `it` (56-slot list).
- Fuzzy mode `fMode`: default Strict; one config key "FuzzyMode" (`nextConfiguration` cycles `Platform.nextEnum`). Other enum values are not in these files (UNSURE).
- Target: tile at `pos + orientation` (`getTarget()`). `getInv()`:
  - If the target is a TileInterfaceBase on the same grid: none.
  - External storage handler (`AppEng.ExternalStorageHandlers.getHandler`) first.
  - Else: a chest-type tile (`anm`, probably TileEntityChest, UNSURE) -> chest wrapper; an `ISidedInventory` -> sided wrapper on face `orientation.opposite`; an `la` (IInventory) -> wrapper. Wrappers on the same grid return none.
- Scan tick (`g`): `delay++ > min(42, freq)` gates it. When it passes: if grid exists, `delay = 0`, read `getAvailableItems` of the target and diff against `oldList`:
  - list size changed -> `onInventoryChange()`.
  - item same and count rose: `signalInput(null, delta)`; count fell: no signal (only the change event, reset `freq = 0`).
  - item not in old list: `signalInput(null, whole stack)`.
  - Any change resets `freq = 0` (poll each tick until it ramps back up). `freq` starts at 20 and is incremented each pass (regardless of grid). So the poll interval is `min(42,freq)+1` ticks; max 43 ticks when quiet.
  - Target gone and old list empty: return. Target gone and old list non-empty: `freq=0`, `onInventoryChange`, list cleared.
- `signalInput(ur)` (IItemCache): adds to `oldList` and calls `tc.onInventoryChange()`.
- `getCellArray()`: if a target handler exists, sets its preformatted items to the 56-slot filter list (only if non-empty) and returns the one handler.
- `canPushItem`/`pushItem` (IPushable): target at `pos + orientation` with adaptor; `pushItem` uses `gi.usePowerForAddition` with NO null check on the grid (a bus with no grid throws; UNSURE whether it can be reached). Power limits amount; remainder returned.
- Shared NBT cache `getSharedTagCompound(slot, stack)` per slot (client-side copy avoidance; no game effect).
- Render: core 17/lit colour, four tip boxes tex 14 with thickness 0.5/0.45/0.3/0.15.
- Drops: base (UNSURE).

## TileLevelEmitter (me/tile) — level emitter (ITileIOCable, IDirectionalMETile)
- Inventory: `item` = 1 slot (filter item; `getConfiguration()` returns it).
- Power: 1.0/tick (only ticks when `hasPower`).
- `configuredLimit` int, default 1, clamped to min 1 on load. Set from client by action 2 (`actionHandler`).
- `RedstoneMode`: WhenOff, WhenOn (default WhenOn). NBT `rsMode` string.
- `currentState` boolean (the computed output condition), NBT `currentState`.
- Tick (`g`), server only, with power: every 20 ticks (`delay = 20`) when a grid exists:
  - `currentState = false`; `inv = grid.getCellArray()`. If filter item set: `currentState = countOfItemType(Target) >= configuredLimit`. If no filter: `currentState = storedItemCount() >= configuredLimit`. Note: `delay--` is evaluated every power tick, so the 20-tick period holds only while powered.
  - If `currentState` changed: `markForUpdate()` and `notifyNeightbors()` (neighbour update at 6 faces).
- Redstone output: `isProvidingStrongPower(s)` and `isProvidingWeakPower(s)`:
  - Output value is `currentState ? (rsMode == WhenOn) : (rsMode == WhenOff)`.
  - Weak: given when `s` is the side opposite `orientation` or `s == -1`.
  - Strong: additionally requires the block at `pos + orientation` to pass `k.s(...)` (solid test, UNSURE name), and the same side rule.
- `canConnectRedstone(side)`: false for side == ForgeDirection.UNKNOWN ordinal; otherwise only the side opposite `orientation`.
- Render: torch-style icon, texture index 34 (+16 when the displayed state is inverted by rsMode); extra cable shells.
- Connections: `canConnect` = dir != orientation. Colour as cables.
- NBT: `co`, `ori`, `rsMode`, `configuredLimit` (int), `currentState`, `it`. Packet sends orientation, colour, limit, state, rsMode ordinal.

## TileInterfaceBase (me/tile) and TileInterface (subclass, `super(8, 9)`) — ME Interface
- Inventory: `Exports` = 8 slots (export/config, `ExportSize`); `Crafting` = 9 slots (`CraftingSize`); the base TileMEWInventory is created with the export size. Relation between the base slots and `Exports` is UNSURE (tick `g()` compares them, see below).
- Power: 1.0/tick. Texture 14 on all sides. Name "ME Interface".
- `getApiArray()`: no grid or no power -> wrapper on this tile only. Else if `Exports` is empty -> grid cell array; else wrapper on this tile.
- Public API (`apiCurrentAvailableSpace`, `apiExtractNetworkItem`, `apiAddNetworkItem`, `apiGetNetworkContents`): all return 0/null/empty when unpowered or no grid. Add path: `usePowerForAddition` then `signalInput`; partial adds allowed.
- Crafting (`requestCrafting(req, calculateOnly)`): grid pattern for request; `UsedMaterials = pattern.condensedRequirements()` each scaled by request amount; if not calculate-only: `gi.craftingRequest(req, true)`. `getCraftingOptions()` = grid's craftable array.
- Crafting manager (`craftingManager`): `jobDone` requests a grid update; `requestCrafting` internal path uses `TileController.craftingRequest` (TileController not in these files).
- Tick (`g`): `loopsSinceUpdate++ > 32` gates it (every 33 ticks). It compares each `Exports` slot with the base slot: different item, count, or one empty = update. If update and grid: `requestUpdate`. Else reset counter. If update but no grid, the counter is NOT reset (keeps counting).
- Push (`pushItem`, IPushable): order: pipes (BuildRust via `AppEng.BCProxy`) on NORTH, SOUTH, EAST, WEST, UP, DOWN; then inventories on NORTH, SOUTH, EAST, WEST, UP, DOWN (`pushToInv`, never into another TileInterfaceBase). `canPushItem` = any of these accepts (simulate). Logistics Pipes request pipes read via `AppEng.LPProxy` (`getLogisticsInv`, `addRequestPipe`).
- `setGrid(gi)`: `requestUpdate`, new `CraftingManager(this)`, re-set the block.
- NBT: `cr` (Crafting), `ex` (Exports), `mr` (empty compound, unused here). No `d()` beyond re-requesting the grid update.
- Drops: `getDrops` adds the 9 Crafting-slot stacks and clears them; returns false. Export slots not dropped here (base behaviour UNSURE).

## TileProgramableInterface (me/tile) — ComputerCraft peripheral
- Inventory: 27 slots (TileMEWInventory). Power: 1.0/tick. Texture 21. Name "ME-Programable-Interface"; type "ME Programable Interface".
- Peripheral methods by index: 0 `pullItem`, 1 `storeItem`, 2 `remoteItems`, 3 `localItems`; other index returns null. `getMethodNames` returns those four names.
- Each method posts a `PIThreadCommand` to the tile queue (`postToTile`) and calls `this.toComputer.wait()`.
- Tile side (`g`): drains the queue. `remoteItems`, `localItems`, `pullItem`, `putItem` all RETURN NULL (empty bodies), and `readItemList` / `readItemCount` also return null. So the peripheral results are null: the functions are stubs in this code.
- `toComputer.wait()` is called without a `synchronized` block around it in these four methods. In Java that throws IllegalMonitorStateException (UNSURE how the caller handles it).
- Attach/detach: no-op. `canAttachToSide` true for all sides.
- NBT: none specific (base only).

## TileIOPort (me/tile) — IO Port (IConfigureableTile, ISidedInventory)
- Inventory: 12 slots. Slots 0-5 = input cells (cells to fill or empty). Slots 6-11 = output (finished cells).
- Sides: `getStartInventorySide`/`getSizeInventorySide`: UP and DOWN -> slots 0-5; horizontal sides -> slots 6-11 (size 6 each). (`canInsert`/`canExtract` not in this file; UNSURE if extra checks exist.)
- Power: 1.0/tick (plus per-operation costs below). Texture: side 0 -> 0, side 1 -> 53, other -> 52. Name "IO Port".
- State: `opMode` (Fill / Empty, default Empty), `fullMode` (Empty / Half / Full, default Empty), `rsMode` (Ignore / WhenOff / WhenOn, default Ignore), `delay` int.
- Tick (`g`): `delay++ >= 6` is checked every tick and `delay` is never reset in this file, so after 6 ticks it runs EVERY tick (UNSURE whether something else resets it). Then:
  - Redstone gate: WhenOff needs no redstone; WhenOn needs redstone; Ignore always.
  - Needs grid. Picks the first input slot (0-5) holding a cell (`getNextCell`). If none: stop.
  - `presentState`: cell `freeBytes()==0` -> Full; `usedBytes()==0` -> Empty; else Half.
  - Fill (`opMode` Fill and cell not Full): `whatToTry` = cell's preformatted items if preformatted, else all network items. Loop (repeats while something moved and `remainingPerRound > 0`): for each item the cell has space for (`getAvailableSpaceByItem > 0`): `useMEEnergy(5)`; if ok: set count to `remainingPerRound` (768), extract from network, subtract moved amount, push into cell, put any leftover back into network. If energy fails: `didSomething = true`.
  - Empty (`opMode` Empty and cell not Empty): same loop reversed, moving from cell to network. Leftover from `network.addItems` is put back into the cell (`cell.addItems`) and is NOT used further.
  - `validToContinue` = (`fullMode == presentState`); plus Fill with fullMode Half and present Full; plus Empty with fullMode Half and present Empty.
  - If `!didSomething && validToContinue && useMEEnergy(1)`: `moveToOutput(slot)`: moves the cell to the first empty output slot (6-11). If no output slot is empty, nothing moves.
  - Cost: 5 power per item-move attempt, 1 power for the move-out step.
- Configuration keys: "FullnessMode", "OperationMode", "RedstoneMode" (cycled with `nextConfiguration`; set via `setConfiguration` and calls `notifyNeightbors`).
- NBT: `op`, `full`, `rs` (strings). On bad op/full, both reset to Empty; bad rs resets to Ignore. Inventory via TileMEWInventory base.
- Drops: base (UNSURE).

## TileDrive (me/tile) — ME Drive (ISpecialInventory, ICellFeedBack, ICellContainer, IPriorityTile)
- Inventory: 54 slots (large) or 10 slots (small). `isSmall` set at placement when `!AppEngConfiguration.largeDrives` (`placedBy`); NBT `vx` boolean. Small drives call `setInventorySize(10)`.
- Power: `2.0 + storage power usage` per tick. Priority: int `priority` (default 1), NBT `priority`; action 1 sets it.
- Cells: `getCellArray()` returns the handler for every cell slot (slots 0-53 tracked in `cells`; `x < 56` reset). Cache invalidated by `resetCache()` on slot set/get (`a(int,int)`, `a(int,ur)`).
- Feedback: handler `setCellIndex(2^x)` for interface-type handlers; `updateCellIndex(idx)` sets `blink |= idx` (blink flags shown on client).
- `addItem` (ISpecialInventory, from pipes): accepts only cell items (`Util.isCell`), via `AdaptorIInventory(this)`; simulate vs. do. `extractItem`: removes any item from the drive's own inventory (maxItemCount). Returns empty array if nothing.
- Texture: side 0 -> 0, side 1 -> 6, front panel 7 (66 if small and HD). The "side strip" texture is `24 + xoffset + yoffset*16` on the side-by-rotation face, where `xoffset = floor(5*countSlots/255)` and `yoffset = floor(5*typeSlots/255)` (clamped 0-5); other sides 5. Front face is chosen by `rotation` (0..3).
- Packet (client sync): isSmall, priority, rotation (`| blink<<3` when small), `typeSlots` and `countSlots` shorts (type fraction and byte fraction 0-255 of the cell array), and for small drives `driveConfig` int: per slot bit `1<<i` (low bit) and `1<<(i+10)` (high bit) plus bit 1<<20 = has power. Slot colour from those bits: both set -> sprite 70; high only -> 73; otherwise 67; no cell -> 76/64.
- NBT: `priority`, `vx`. Cells themselves via TileMEWInventory base (UNSURE).
- Render: the HD small-drive render draws 10 cell lights (5 rows x 2).

## TileChest (me/tile) — ME Chest (ICellFeedBack, ICellContainer, IPriorityTile, ICellProvider, ISpecialInventory, IGridMachine), extends TilePoweredBase
- Inventory: `cellinv` = 1 cell slot; `buffer` = 1 slot (one item stack in transit). `k_()` = 1 (size), `c()` = 64 (stack limit). `getDrops` drops the buffer stack and the cell.
- Power: `maxStoredPower` 3000 (`storedPower` float, NBT `storedPower` int). Drain per tick: 3.0 with cell, 1.0 without (`getPowerDrainPerTick`).
- `isPowered()`: true if `!requirePower`; else base powered OR `storedPower > 0`.
- `useMEEnergy(use)`: if `!requirePower` true; else scales use by `powerUsageMultiplier`; spends from `storedPower`; if not enough, calls `d()` and returns false.
- Tick (`g`, server): only when a cell is present:
  - If the cell's provider exists and there is no grid: `useMEEnergy(1 + storage power usage)` each tick (stand-alone chest power).
  - `wasPowered` change -> `markForUpdate`.
  - `ManageInventory()`.
- `ManageInventory()`: if cell present and handler exists (`provideCell` returns null unless powered on server): if buffer has an item: with grid, `signalInput(mei, input)` and keep leftover in buffer (`onInventoryChange` on change); without grid `mei.addItems(input)` leftover kept. If no cell but buffer has an item: spawns the buffer stack as a drop in the world (ejection; runs from `d()` on inventory change).
- `addItem(stack, doAdd, from)` (ISpecialInventory insert): returns 0 with no cell or unpowered. Tries to push the buffer first, then inserts the stack via grid `signalInput` or `mei.addItems`; returns accepted count. Simulate mode uses `calculateItemAddition`. Buffer is not used for overflow of the incoming stack.
- `extractItem`: always empty (chest never gives items back).
- Priority: int `priority` default 1, min 1 on load; action 1 sets it.
- `updateCellIndex(idx)`: sets `blink = 32` (client flash).
- Cell index: `getCellArray()` returns the handler with `setCellIndex(2)` if it is an interface-type handler (`IMEInterfaceHandlerExtended`).
- `nonRecursive` guard on `ManageInventory`.
- Model: side 0 -> 0; side 1 -> 68 (HD) or 4 (cell present) / 3 (no cell); other sides 1 or 2 by `rotation` (front face is 1). `placedBy`: rotation = floor(yaw*4/360+2.5)&3.
- `cheststatus` byte (sent to client): bit 1 cell present; bit 4 cell not preformatted and can hold new item; bit 8 cell has remaining items; bit 16 powered; bit 32 blink.
- NBT: `cell` (compound), `buffer` (compound), `rotation` (byte), `priority` (int), `storedPower` (int), plus MJ proxy save if present.
- Render: HD mode draws a small status light (tex 9 or 15 by blink) on top; otherwise plain block.
- Connections: `isBlockNormalCube` false, `getLightOpacity` 1.

## TileStorageMonitor (me/tile) — ME Storage Monitor (extends TileME)
- Inventory: 3 slots (`inv`); slot 0 = displayed/filter item (`getItem()`, `setItem`).
- Power: 1.0/tick. `hasPower` default false; light 7 when powered, else 0. `isBlockNormalCube` true.
- Lock: `isLocked` (toggle via `toggleLock`). `setItem(p)`:
  - Locked: if grid, upgraded and powered: `ginv.extractItems(req)` with req = slot-0 item, count 64; spawns the result in front (drops). Nothing else.
  - Unlocked: sets slot 0 to `p`, `onInventoryChange` on grid, `markForUpdate`.
- `upgrade()`: sets `upgraded` true once (returns false if already). Upgraded changes the front face texture and drops (see below).
- Quantity: `qty` long shown to client; set only through `updateQty(total)` (callers outside these files, UNSURE).
- Facing: `rotation` 0-3 = horizontal, 4 = ceiling (placed while looking down: pitch > 65), 5 = floor (pitch < -65); `spin` = yaw index for 4/5. `noScreen()`/`screenOnly()` used for multi-block-style render (screen texture index 13 on the screen face).
- Texture: front face `color*16 + (upgraded ? 125 : 126)`; other sides: side 0 -> 0, side 1 -> 6, else 5. Which side is front depends on `rotation` (side 3 for 0, 4 for 1, 2 for 2, 5 for 3, 1 for 4, 0 for 5).
- Drops: upgraded -> one matConversionMatrix (`Materials.matConversionMatrix`); returns false (no default drops). Inventory slot 0 not dropped here.
- NBT: `r`, `s`, `c`, `l` (locked), `u` (upgraded), plus `inv` items.
- Packet: short rotation|spin<<4, colour byte, upgraded bool, hasPower byte, qty long, item flag + item.
- `setPowerStatus`: calls base then sets `hasPower`, marks block update, `markForUpdate`.
- Colour: via adjacent IColoredMETile at placement (`setOrientationBySide`), triggers `Grid.TriggerGridUpdate`.

## TileTerminal (me/tile) — ME Terminal (extends TileME)
- No inventory. Power: 1.0/tick (`getPowerDrainPerTick`); `usePowerForAddition` -> grid. `hasPower` set from `setPowerStatus` (also `markForUpdate`).
- Light 7 when powered, else 0. `isBlockNormalCube` true.
- Provides cells (`provideCell(filter)`): only with grid and powered:
  - filter ALL -> `getFullCellArray()`; CRAFTABLE -> `getCraftableArray()`; STORED -> `getCellArray()`; other -> null.
  - `provideCell()` (no filter) -> full array (or null without grid). `signalInput` -> grid.
- Facing: `rotation` (0-3 horizontal, 4 ceiling, 5 floor) set in `placedBy` (pitch > 65 -> 4; < -65 -> 5). No spin value.
- Colour: `color` (default 0), set from adjacent IColoredMETile at placement (`setOrientationBySide`), triggers grid update.
- Front face texture: `getTerminalFace()` = 15 when colour 0, else `color*16 + 14`. Other sides: side 0 -> 0, side 1 -> 6, else 5. Face selection same as StorageMonitor (side 3 for rot 0, 4 for 1, 2 for 2, 5 for 3, 1 for 4, 0 for 5).
- NBT: `r` (rotation), `c` (colour). `hasPower` not saved (derived from grid).
- Packet: int rotation, byte colour, byte hasPower.
- Render: screen overlay (`noScreen`/`screenOnly`, screen texture 13) when powered.

## TileCraftingTerminal (me/tile) — extends TileTerminal
- Inventory: `craftMatrix` 9 slots, NBT `cm`.
- Front face: `getTerminalFace()` = `color*16 + 23` (no colour-0 fallback, unlike base).
- Drops: all 9 craft-matrix stacks (cleared); returns false.
- Otherwise identical to TileTerminal (no own tick).

## TilePreformatter (me/tile) — Preformatter (extends AppEngTile, no power/tick)
- Inventory: `cellinv` 1 slot (cell); `types` 64 internal slots (list of the cell's preformatted items).
- On `cellinv` change (`TileAlertingInventory.d()`): if the cell is preformatted (`isPreformatted()`), copies its `getPreformattedItems()` into `types` slots 0..63 (extra slots set to null). If no cell or not preformatted: `types` not changed.
- Drops: the cell (slot 0).
- Texture: side 0 -> 0, side 1 -> 22, else 5.
- NBT: `cell` (compound with the cell stack). `types` not saved.

## TilePatternEncoder (me/tile) — Pattern encoder (extends AppEngTile)
- Only code here: texture side 0 -> 0, side 1 -> 16, else 5. No inventory, no tick, no NBT, no drops in these files. Behaviour is elsewhere (UNSURE, probably GUI-based).

## TileP2PTunnel (me/tile) — P2P tunnel (IGridMachine, extends TileMEWInventory(9))
- Inventory: 9 slots (base class). Power: 1.0/tick. Texture 21 all sides. Name "ME P2P Tunnel".
- No other logic in this file (tunnel behaviour is elsewhere; UNSURE).

## TileWireless (me/tile) — wireless booster (IGridMachine, extends TileME)
- Inventory: 1 slot `item` (range booster); max stack size = `AppEngConfiguration.WirelessRangeExtenders` (config value not in these files, UNSURE).
- Power: `(int)(1.0 + Math.ceil(boosted / 2))` where `boosted` = booster stack size (`ur.a`). Note: `boosted / 2` is integer division before `ceil`, so the result is `1 + floor(boosted/2)` (as coded).
- Texture 21. No tick, no link logic in this file (range behaviour is elsewhere, UNSURE).
- Drops: the booster stack. NBT: `inv` (compound).

## TileGrinder (tech1/tile) — grinder (ISidedInventory, IAppEngNetworkTile, extends AppEngTile)
- Inventory: 7 slots. Slot 6 = processing slot (the item being ground; not exposed by `getSizeInventory`, which is 6 for slots 0-5). Slots 0-5 are the normal inventory.
- Sides (`getStartInventorySide` / `getSizeInventorySide`): UP -> none (size 0); DOWN -> slots 0-2 (start 0, size 3); horizontal -> slots 3-5 (start 3, size 3).
- Own tick: none (`g()` not overridden). Work happens through force from the phantom crank above.
- `beginForceApplication()` (called from the crank when activated): if slot 6 is empty: `Times = 0`; scans the DOWN-side sided wrapper for an item with a grinder recipe (`AppEng.GrinderRecipes.getRecipeForInput`) whose stack is at least the recipe input; extracts `r.getInput()` amount into slot 6; marks update; first match only.
- `applyForce(f)` (server): `Times += f`. If slot 6 has a recipe and `Times >= r.getEnergyCost()`: `Times = 0`; output `r.getOutput()` goes to the EAST-side adaptor of this tile (slots 3-5). Leftover is dropped in world in front (`getDirectionFromAERotation(rotation)` offset 1). Slot 6 cleared; marks update. Note: if slot 6 holds no recipe, `Times` keeps growing (no reset).
- Drops: slot 6 only; returns false.
- Texture: side 0 -> 65; side 1 -> 49; front (rotation face) 64, other 48.
- NBT: `rotation` (int), `it` (compound of the 7 slots).
- Packet: rotation int only. `placedBy`: rotation = floor(yaw*4/360+2.5)&3.

## TilePhantom (tech1/tile) — phantom crank (IAppEngNetworkTile, ICustomCollision, extends AppEngTile)
- Holds one item `item` (crank = `Materials.matCrank` is the only item that makes it act). `checkValid()`: if no TileGrinder is directly below (`y-1`), the block is set to air and the crank is dropped.
- Tick (`g`), only when the item is a crank:
  - If `Active > 0` and `playerCount > 0`: `cycle += playerCount`; `Active -= playerCount`. Client: `markForUpdate`; if `Active <= 0` and `extraActive > 0`: `Active += 20`, `extraActive -= 20`. When `cycle >= 20`: `cycle -= 20`; if TileGrinder below: `applyForce(1)`.
  - Else (not active): if `extraActive > 0`: `Active += 20`, `extraActive -= 20`; clamp `extraActive` and `Active` to >= 0; `playerCount = 0`; `Players` cleared.
  - Net effect: one grinder force per 20 cycles, cycles advance by the number of players turning it.
- `activateEntity(player)` (server, right click): if crank and `Active <= 0`: `Active = 20`, `Players = [player]`, `playerCount = 1`, `extraActive = 20`; if grinder below: `beginForceApplication()`; `markForUpdate`.
- `getDrops`: the crank (item) and clears it. Returns true.
- Collision/selection box: crank -> 0.18-0.82 in X/Z, 0-0.6 in Y; no item -> full block. Texture 80 on all sides. Light 0, opacity 1.
- Render: crank drawn with `BlockRenderer` rotating about Y by `Active/20 * 2pi`; two boxes (shaft and handle).
- NBT: `item` (compound).
- Packet: int count (1), then a compound with `#0` (item), `C0` (item count), `a` (extraActive, zeroed after sending), `p` (playerCount). Client: `Active += 20` when `Active <= 0`.

---

## Missing (not read or not in these files)
- Base classes not read: TileCableBase, TileME, TileMEWInventory, TilePoweredBase, AppEngTile (power drain defaults, inventory `getDrops` defaults, `g()` base, `isPowered`, `hasPower` setter, `pulseRedStone` callers, `getRedstoneState`, `markForUpdate`, `setPowerStatus` base).
- Excluded per instructions: TileController, TileAssembler, TileAssemblerMB, TileCraftingMonitor.
- Not in the files: CellInventoryHandler / MEInventoryHandler behaviour, IGridInterface, the item/cell registries, colour texture tables (`cableColorTexturesLit/Dark`), the `Materials` item list, AppEngConfiguration defaults (`largeDrives`, `requirePower`, `powerUsageMultiplier`, `WirelessRangeExtenders`, `gfxDrivesHighDef`).

## UNSURE list (summary)
- Obfuscated-name mapping for `d()`, `k.s()`, `anm`, `la`, `ur.d()` (max stack vs count).
- What clears `TileIOPort.delay` (none in file, so it runs every tick after 6).
- `TileDarkCable.isLit` source; `cableColorTexturesLit/Dark` contents.
- `TileLevelEmitter` `s == -1` side meaning; whether strong power needs the solid test.
- `TileProgramableInterface` callers of `wait()`: IllegalMonitorStateException handling.
- `TileStorageMonitor.qty` setter callers.
- `TileInterfaceBase` relation between base slots and `Exports`; `getDrops` return value meaning.
- `TileOutputCable` / `TileInputCable` pulse source (`pulseRedStone` callers in TileCableBase).
