# Applied Energistics rv9-i (MC 1.4.7): network, power, storage

Source: `assets/decompiled/appeng-rv9-i/appeng/`. Facts are what the listed code does. Names in `Class#method` form. Obfuscated names (`k.i`, `g()`, `d()`) are kept as they appear. `UNSURE` marks anything not proven by the read files.

## 1. Network (grid) discovery

**Which tiles conduct**
- Any tile that implements `IGridTileEntity` is a grid node. Node classes extend `TileME` / `TileCableBase` (`basetiles/TileME`, `basetiles/TileCableBase`). `GridEnumeration#testConnection` only follows neighbours that are `IGridTileEntity`.
- Only the 6 face neighbours count. No diagonals (`GridEnumeration#findConnectedNetwork` tests DOWN, UP, EAST, WEST, NORTH, SOUTH).
- A neighbour is skipped if: it is `IOptionalMETile` and `isEnabled()` is false; both tiles are `IColoredMETile`, both `isColored()`, and colours differ; either tile is `IDirectionalMETile` and its `canConnect(dir)` is false for the side facing the other (`GridEnumeration#testConnection`).
- Cable-side check is the same rule, used for the drawn/collision connection mask: `TileCableBase#calcConnectsTo` also rejects a neighbour where `isValid()` is false. It does not require the neighbour to be on the same grid.
- Non-`IGridTileEntity` neighbours (plain chests, furnaces) never connect through the cable check (`TileCableBase#calcConnectsTo` returns false).
- Facades (`FP.hasFacade`) only change the drawn box and collision box (`TileCableBase#addCollidingBlockToList`), not connection.

**Colours** (`IColoredMETile`)
- `TileCable#getColor` returns `ColorOffset` (default 0, set by constructor `TileCable(int cc)`).
- `TileDarkCable#getColor` returns `color`, copied from the neighbour on placement (`TileDarkCable` line ~49).
- `TileInputCable#getColor` and `TileOutputCable#getColor` return `color`, copied from the neighbour on placement (lines ~65 and ~86).
- `TileColorlessCable#getColor` returns -1.
- Colour test only applies when both sides report `isColored()` (`GridEnumeration#testConnection`, `TileCableBase#calcConnectsTo`). What `isColored()` returns for the colourless cable is UNSURE (not read).

**Building a grid** (`common/MEGridEvents`, `me/GridEnumeration`)
- Triggers: a load event (`AppEngTile#init` posts `GridTileLoadEvent` for `IGridTileEntity` once, from the first `g()` tick) and an unload event (`AppEngTile#breakBlock` only, posts `GridTileUnloadEvent`).
- Unload queues the broken tile's position and its 6 face neighbours (`MEGridEvents#rmvToGrid`).
- `MEGridEvents#tickStart` runs on the WORLD tick, only if the queue is non-empty. For each queued position in that world, it adds the seed to a new `GridEnumeration`, then calls `setupNetworks()`. Requests for other worlds stay queued.
- `GridEnumeration` does a breadth-first walk from the seeds over the 6-face rule above. It builds fresh `Network` objects each time; it does not reuse old networks. So a rebuild covers only the component reachable from the seeds.
- `AppEng#updateGridAt` (server only) queues a rebuild for a position. `TileController#getPatterns`, `getCraftableArray`, `getFullCellArray`, `getCellArray` and `advanceCraftingCursor` call it when a `TileRef` is missing (`AppEngTileMissingException`).
- Rebuild rate: once per world tick at most, and only when something was queued.

**Controllers per network** (`GridEnumeration#setupNetworks`)
- 0 controllers: every node gets `setGrid(null)` and `setPowerStatus(false)`. No grid.
- 1 controller: `TileController#configureController(nodes)` on it. The controller takes the whole node list.
- 2 or more controllers: every controller gets `configureController(null)` (disabled), and every node gets `setGrid(null)` and unpowered. The whole net is offline. The status message reads "Controller Conflict" (`TileController#getMsg`).

**configureController(nodes)** (`TileController#configureController`)
- Resets queues, caches and the lists of cell containers, assemblers, interfaces, wireless nodes, storage monitors and machines.
- Each node gets `setGrid(new GridInterface(controller))`, and `setPowerStatus(controller.hasPower)`.
- Nodes that were on the old list and are no longer here, and still point at this controller, get `setGrid(null)` and unpowered.
- `cables` = count of `TileCable`, `TileDarkCable`, `TileColorlessCable`. Other nodes are put in `currentStatus` by item stack.
- `IGridMachine` nodes go in `AllMachines`. Other lists are by class: `ICellContainer`, `TileWireless`, `TileAssembler`, `TileInterfaceBase`, `TileStorageMonitor`.
- Gridindex: `TileController()` sets `gridIndex = newGridIndex++` (a static counter). It is not saved to NBT (see section 6). Nodes take it via `TileME#setGrid` into `gIdx`. Used only for cable flashes.

**Online / powered** (`TileController#g`, `TileME#setPowerStatus`)
- A controller is "enabled" after `configureController(nodes)` with a non-null node list.
- Each controller tick (when enabled): `pushPowerUsage()`, then every 21st tick (`updatePower`) recompute the drain (section 2). Then `hasPower = useMEEnergy(cachedPowerConsumption, "network drain")`.
- When `hasPower` changes: all `AllMachines` get `setPowerStatus(hasPower)`. If it goes false, `storedPower` is set to 0.
- Other nodes' `hasPower` is just the flag last pushed by the controller (`TileME#setPowerStatus`). It is not computed by them.
- `TileController#provideCell()` and `provideCell(filter)` return null when `hasPower` is false. So no ME access when unpowered.
- Status text: "Offline / Controller Conflict" if not enabled or no parts; "Online / Energy Used" if powered; "Offline / Power is low" otherwise (`getMsg`).

**Break, unload, chunk unload**
- Break (`AppEngTile#breakBlock`): `isLoaded=false`, `terminate()`, `Platform.closeContainers(this)` (closes the GUIs of players using this tile), then the unload event (rebuild, above).
- `TileME#terminate` sets the grid to null (`setGrid(null)`, `gIdx=0`). `AppEngTile#terminate` removes IC2 energy-net membership.
- Chunk unload (`AppEngTile#onChunkUnload`) and `w_()` call `terminate()` but do NOT post the unload event. So no network rebuild is queued from there. Controllers discover the gap later through `TileRef` (`AppEngTileMissingException`), which then queues `updateGridAt` or calls `configureController(null)`. Exact timing: UNSURE (`api/TileRef` not read).
- `AppEngTile#isValid`/`markInvalid` only set a flag; `TileController#isValid()` always returns true.

**Limits found in the code**
- Controller tick work: energy recompute every 21 ticks (`updatePower`, `TicksSincePower > 20`).
- Network update to terminals every 5th tick at most when `sendUpdate` is set (`TileController#g`, `ticksBetweenUpdates > 3`).
- Terminal sync packet is split at 30000 bytes per packet (`NetworkedIMEI#getDataPacket`, `maxPacketSize`).
- Power usage log is 20 ticks (`PowerUsageLog`).
- No explicit cap on the number of nodes in a grid was found in these files.

## 2. Power

**Units**
- Internal unit: "AE units" (the `storedPower` buffer). No separate unit name in these files.
- BuildRust MJ (`TilePoweredBase#init`): if `AppEng.PowerMJProxy` exists and `requirePower`, a provider is created and `configure(0, 1, 320, 8, 640)` is called. Parameter meanings: UNSURE (BuildRust API not read).
  - Charging (`TilePoweredBase#g`): `want = (maxStoredPower - storedPower) / 5`; `used = pp.useEnergy(1.0, min(want, pp.getMaxEnergyStored()), true)`; `storedPower += used * 5`.
  - Conversion: **1 MJ = 5 AE units.**
  - `powerRequest()` (BuildRust receptor) = `(max - stored) / 5`, as an int.
- IC2 EU (`TilePoweredBase`, `IEnergySink`):
  - `acceptsEnergyFrom` always true. `getMaxSafeInput()` = 2048.
  - `demandsEnergy()` = floor((max - stored) / 2).
  - `injectEnergy(amount)` adds `amount * 2` AE units. Returns the overflow divided by 2 (`addMEPower(amount*2)/2`).
  - Conversion: **1 EU = 2 AE units.**
- Generic `addMEPower(int)`: adds the amount, clamps to max, returns the overflow (rounded up).
- If `AppEngConfiguration.requirePower` is false: all of the above accept or pass everything through and no energy is used (`useMEEnergy`, `useLocalMEEnergy`, `usePowerForAddition`, `demandsEnergy` return 0, `powerRequest` 0).
- Config (`common/AppEngConfiguration`): `me.options/requirePower` default true. `me.options/powerUsageMultiplier` default 1.0. If the multiplier is below 0.01, `requirePower` is forced false.

**Buffers**
- Controller `maxStoredPower`: starts at 4000 (constructor). Each controller tick (`pushPowerUsage`) it is set to `getPowerUsageAvg() * 60 + 4000`, where the average is over the last 20 ticks of `powerUsageActiveTick`.
- Machines (`TilePoweredBase`) have `maxStoredPower` and `storedPower`. The machine base class does not set a size; subclasses do. The controller's own buffer is the only one that `useMEEnergyRecursive` looks at.
- Max-safe input etc as above.

**Drain on the network** (`TileController#g`, `configureController`)
- Base: `6 + cables / 16` per tick (`cachedPowerConsumption`, float), where `cables` counts cable tiles.
- Plus, for each node in `AllMachines` (`IGridMachine`), `getPowerDrainPerTick()`.
- Per device (`getPowerDrainPerTick`, units per tick):

| Device | Drain | Where |
|---|---|---|
| Dark cable | 0 | `TileDarkCable` |
| Input cable | 1 | `TileInputCable` |
| Output cable | 1 | `TileOutputCable` |
| P2P tunnel | 1 | `TileP2PTunnel` |
| Crafting monitor | 1 | `TileCraftingMonitor` |
| IO port | 1 | `TileIOPort` |
| Assembler (`TileAssembler`) | 1 if `ac != null`, else 0 | `TileAssembler` |
| Assembler multiblock (`TileAssemblerMB`) | UNSURE (not read) | `TileAssemblerMB` |
| Chest | 3 if a cell is in slot 0, else 1 | `TileChest` |
| Drive | 2 + storage usage of its cells | `TileDrive` |
| Wireless | UNSURE (value not read) | `TileWireless` |
| Plain cable (`TileCable`, `TileColorlessCable`) | not an `IGridMachine` in the read code; only via `cables/16` | UNSURE for `TileColorlessCable` |

**Storage usage** (`TileME#getStoragePowerUsage`, per cell, by `totalBytes()`):
- 1024 bytes: 0.5
- 4096 bytes: 1
- 16384 bytes: 1.5
- 65536 bytes: 2
- Any other size: 0

**Costs of operations** (all via `useMEEnergy`, AE units)
- Network base drain: `6 + cables/16`, per tick, plus machines' drains, using the flag `"network drain"`.
- Crafting: `3 * howManyCpus` per assembler cluster cycle, when the controller is powered (`TileController#advanceCraftingCursor`).
- Interface update: 1 unit per item moved (`TileController#requestUpdate`, every move or extraction, `m.a` or `diff.a`).
- IO port (`TileIOPort`): 5 per extraction round from the network or a cell; 1 per move-to-output attempt.
- Adding items through a controller: `usePowerForAddition(items)` takes `items` units if available; if the buffer is short it takes `floor(storedPower)` and returns that count as what was paid for (`TileController#usePowerForAddition`). Items not paid for are not added.
- Chest: `1 + storage usage` per tick (`TileChest`, `"chestPower"`); adding items to a chest pays per item (`TileChest` around line 520).

**Using the buffer** (`TileController#useMEEnergy`, `useLocalMEEnergy`)
- Always returns true when `requirePower` is false.
- Otherwise: `use *= powerUsageMultiplier`; `powerUsageActiveTick += use` (added even when the call fails).
- If `storedPower >= use`: subtract and return true.
- Else false. (Checked: `useMEEnergyRecursive` refuses first when `storedPower < amount`, so a failed draw takes nothing; the buffer is only emptied when the network drain itself could not be paid.)
- `useMEEnergyRecursive` checks only the controller's own buffer (`storedPower >= amount`). It does not poll other providers in these files.

**Without power**
- Controller `hasPower` false: no `provideCell` (no ME access), no crafting advance (`advanceCraftingCursor` runs only when powered), no item signal processing, no interface updates.
- Nodes get `setPowerStatus(false)`.
- Controller `storedPower` is set to 0 on the transition to off.
- Power usage log and max power keep updating while enabled.

**UNSURE**
- How a machine's own `storedPower` (the `TilePoweredBase` buffer) reaches the controller's buffer. The read code only charges the buffer that `TilePoweredBase` owns, and `useMEEnergy` only draws from the controller's own buffer. The link is not in the read files.

## 3. Storage

**Cell types** (`me/item/ItemCell1k`, `ItemCell4k`, `ItemCell16k`, `ItemCell64k`)

| Cell | Total bytes | Bytes per type |
|---|---|---|
| 1k | 1024 | 8 |
| 4k | 4096 | 32 |
| 16k | 16384 | 128 |
| 64k | 65536 | 512 |

- Interface: `IStorageCell` (`api/me/items/IStorageCell`): `getBytes()` and `BytePerType()`.
- A stack is a cell if its item is `IStorageCell`, or its sub-item is one (`CellInventory#isCell`).

**Item count and types**
- Types: max 63 (`CellInventory#getTotalItemTypes` returns 63).
- Used bytes (`CellInventory#usedBytes`):
  - `types * BytesPerType + floor((storedCount + unusedCount) / 8)`
  - `unusedCount = (8 - storedCount % 8) % 8` (`CellInventory#unusedItemCount`)
  - So the item count part is `ceil(storedCount / 8)` bytes.
- Free bytes = total bytes - used bytes (`CellInventory#freeBytes`).
- Remaining item slots (`CellInventory#remainingItemCount`) = `freeBytes * 8 + unusedCount`, floor 0.
- Remaining types (`CellInventory#remainingItemTypes`) = min(63 - types, freeBytes / BytesPerType).
- Can hold a new type (`CellInventory#canHoldNewItem`): `(free > BPT or (free == BPT and unusedCount > 0)) and remainingTypes > 0`.
- `getAvailableSpaceByItem(input)` (`CellInventory`): 0 if blacklisted or a non-empty cell; remaining item slots if the type exists; if a new type fits, `remainingItemCount - 8 * BPT`; else 0.

**Item identity**
- Stored as one NBT slot per type (`#i` item NBT, `@i` count). Count is stored separately (`@i`) and written back into the stack on read.
- Matching uses `Platform.isSameItem` for insert, and `isSameItemType` for filter-type checks on extraction. The exact comparison (damage, NBT) lives in `util/Platform` and was not read: UNSURE.
- `Platform.isSameItemForDamageables` is used only by `MEInventoryUtil#extractItemsByRecipe` (recipe templates).

**Insert** (`CellInventory#addItems`, synchronized)
1. Null or zero count: returns null (nothing left).
2. Blacklisted item: returns the input (rejected).
3. A cell item with stored contents: returns a copy (rejected). Empty cells are accepted.
4. Existing type: if remaining item slots < 0, returns input. If the input is larger than the slots, it stores up to the slots and returns the rest. Otherwise stores all and returns null.
5. New type, if `canHoldNewItem`: adds a type slot (types +1), recomputes slots, stores up to the slots, returns the rest.
6. No room for a new type: returns a copy of the input.
- Return value: leftover stack, or null when all was stored.

**Simulation** (`CellInventory#calculateItemAddition`)
- Same rules as insert, but writes nothing. Returns the leftover, or null if all fits.
- Note: a blacklisted or non-empty-cell input returns the input (so "does not fit").

**Extract** (`CellInventory#extractItems`, synchronized)
- Request capped at the item's max stack size (`request.b().k()`, UNSURE name mapping; treated as max stack size).
- Finds the first matching type (`isSameItem`). Takes up to the cap and up to the stored count.
- If the type is emptied, all later slots shift down one, types -1, and the cell is cleaned (`cleanNBT`).
- No simulate mode on cells. Simulated calls exist only on inventory adaptors (below).

**Filters and modes**
- Blacklist: `CellInventory#addBasicBlackList(id, meta)` is a static map (id -> meta set). `isBlackListed` checks id and damage. Blacklisted items are rejected on insert and not listed (`NetworkedIMEI#update` drops them from the view).
- Preformat / partition (`CellInventoryHandler`): a list of allowed items stored under `PF` (count) and `PF#i` (items). `CellInventoryHandler#isPreformatted` is true when `PF > 0`. `MEInventoryHandler#canAccept` rejects an item not in the preformatted list when the handler is preformatted. `CellInventoryHandler#setPreformattedItems` condenses the list (`Platform.CondenseItemList`), stores each at count 1, then calls `cleanNBT`.
- Cell name: `PN` (`CellInventoryHandler#setName`).
- Fuzzy mode: `common/FuzzyMode` exists but was not read. Behaviour: UNSURE.

**What may not be stored**
- Blacklisted items.
- Cells that contain items (nested cells must be empty).
- Items that are not preformat-matched in a preformatted cell.
- Anything beyond the 63-type limit or the byte budget.
- Other cell-like items: none found beyond the rule above.

**Priority and order** (`MEInventoryArray`, `TileController#getCellArray`)
- Each cell container sets its priority on its cells (`inv.setPriority(d.getPriority())`). `MEInventoryArray` sorts cells by priority descending (`COMPARATOR`: `o2 - o1`), so higher priority comes first. Sort is done at construction only.
- Insert (`MEInventoryArray#addItems`), in this order, each step stopping when the input is used up:
  1. Cells that already contain this item type (`containsItemType`), in array order.
  2. Preformatted cells whose preformat list matches the item type (`isPreformatted`, `Platform.isSameItemType`). Note: the inner loop calls `addItems` once per matching preformat entry; a list with duplicate matches calls it more than once (as the code has it).
  3. All cells, in array order.
- Extract (`MEInventoryArray#extractItems`): walks cells in reverse array order (lowest priority first), gathering until the requested count is reached. Request capped at the item's max stack size (`request.d()`). Returns null if nothing was gathered.
- `MEInventoryArray#calculateItemAddition`: passes the leftover through each cell in array order. Does not use the 3-step order above.
- `MEInventoryArray#getAvailableSpaceByItem`: sums cells; stops early when `maxNeeded != -1` and the sum exceeds it.
- `MEInventoryArray` totals: sums of each cell's bytes and counts. Some sums are cast through `int` (`totalBytes`, `freeBytes`, `usedBytes`, `storedItemTypes` returns `(short)` of the sum). Overflow behaviour is not a practical concern at these sizes but is the code as written.

**Handler wrapping** (`MEInventoryHandler`)
- Wraps any `IMEInventory` (not a `MEInventoryArray`). Delegates counts and listing.
- `addItems`: null/zero returns null; if `!canAccept` returns the input; otherwise delegates to the inner inventory and reports the stored count to watchers (`updateSrc`). Returns the leftover.
- `extractItems`: null/zero returns null; delegates; if something came out, calls `d()` on the watchers (`updateTE`).
- `totalBytes`, `freeBytes`, `usedBytes`, `unusedItemCount` return 0 on the base class. `CellInventoryHandler` overrides them with the real cell values.
- `canHoldNewItem` = `remainingItemTypes() > 0`.
- `getAvailableSpaceByItem`: 0 when `canAccept` is false.

**Simulated vs real calls, summary**
- Real: `addItems`, `extractItems`, `setPreformattedItems`, `setName`, `cleanNBT`.
- Simulated: `calculateItemAddition` (cells, handlers, arrays). Returns leftover, writes nothing.
- Inventory adaptors (below) have their own `simulateAdd`, `simulateRemove`.

**Network terminal view** (`me/NetworkedIMEI`)
- A client-side copy of the network's totals and item list. Filled from packets (`checkCompleted`, `addPacket`).
- Methods (`addItems`, `extractItems`, `calculateItemAddition`) pass through to `realInv.provideCell()` when present.
- `addItems` with no real inventory returns **null**, which means "all accepted" (as the code has it). Fix this in our port.
- `extractItems` with no real inventory returns from its cached list (`s.a(i.a)`).
- `getTotalItemTypes` returns `storedItemTypes`. `remainingItemTypes` = `totalItemTypes - storedItemTypes`.
- `NetworkedIMEI#update` reads the real cell's totals and list, drops blacklisted items.

## 4. Neighbour inventories

**Adaptors** (`util/inv/`)
- `AdaptorIInventory` (plain inventory `la`):
  - `removeItems(count, filter)`: first non-empty slot matching `isSameItemType` (or any if filter null), takes up to its size. Clears the slot if emptied, calls `d()` on the inventory.
  - `simulateRemove`: same slot choice, returns a copy of the count but changes nothing.
  - `addItems(A)`: fills empty slots first with up to `min(stack limit, inventory max)`, then top-up matching slots (`isSameItem`) up to the stack limit. Returns leftover (or null if all placed). Calls `d()` only if something changed.
  - `simulateAdd(A)`: same, without writes.
- `AdaptorISpecialInventory` (BuildRust `ISpecialInventory`, direction `d`):
  - `removeItems`: `extractItem(true, dir, count)`; returns the single stack or null.
  - `simulateRemove`: same with `doRemove=false`; checks the filter.
  - `addItems`: `addItem(A, true, dir)` returns the number used; leftover = count - used, or null.
  - `simulateAdd`: same with `false`.
- `SidedInventoryWrapper` (Forge `ISidedInventory`, one face `dir`): exposes only that face's slot range (`getStartInventorySide(dir)`, `getSizeInventorySide(dir)`), all other calls delegate with the offset.

**Which adaptor is used** for a neighbour: decided in the tile and `util/Platform` / `common/AppEngExternalStorageRegistry`. Not in the read files: UNSURE.

## 5. Change notifications

- `TileME#d()` (obfuscated, the tile update hook): calls `grid.onInventoryChange()`. This sets the controller's `sendUpdate`.
- `TileController#onInventoryChange()`: sets `sendUpdate`. On the next controller tick (every 5th tick at most), it rebuilds the available list, pushes totals to `TileStorageMonitor#updateQty`, and refreshes open terminals.
- Terminal viewers: `addViewingPlayer` / `rmvViewingPlayer` (contents) and `addCraftingPlayer` / `rmvCraftingPlayer` (crafting). A viewer is dropped when its open container is no longer `ContainerTerminal` (or `ContainerCraftingMonitor`).
- Terminal sync: `ContainerTerminal.GetNetworkIME().update()` then `getDataPacket()` sent to the player via `PacketDispatcher.sendPacketToPlayer`, channel `AX2AppEng.net`, opcode 2 (`NetworkedIMEI#getDataPacket`).
- Crafting monitor: `sendCraftingUpdate` triggers `ContainerCraftingMonitor#updateClient`.
- Cable flash: `PacketDispatcher.sendPacketToAllInDimension` with opcode 13 and the grid index, when `sendUpdate` is set and `gfxCableAnimation` is on (`TicksBetweenFlashes` is reset to 22 and counted down each tick, so at most about one packet per 23 ticks).
- Open containers: `Platform.updateContainers(this)` each controller tick calls `updateClient()` on the matching `AppEngContainer`.
- Watchers registered with `setUpdateTarget(tile)` (`MEInventoryArray`, `MEInventoryHandler`):
  - After insert: `updateSrc(delta, input)` on each watcher. A watcher that implements `IIMEInventoryWatched` gets `signalInput(stack with count = delta)`. A watcher that is a `TileME` gets `d()`. For a `MEInventoryHandler` the cell index is reported first to `ICellFeedBack#updateCellIndex`.
  - After extract: `MEInventoryHandler#updateTE` calls `d()` on each watcher.
- `TileController#signalInput(ItemStack)` (the watcher form): queues the item in `NewItemQueue`. On a powered tick it completes waiting external craft requests for that item.
- `TileMEWInventory#d()`: calls `updateViewingParty()` (server: any container within 5 blocks whose tile is this one gets `updateClient()`), then a world block update (`k.i(x,y,z)`).
- `TileMEWInventory` `a(slot, ...)` setters: world block update (`k.i`) after each change.
- `AppEngTile#markForUpdate()`: on the client, a world block update now; on the server, sets `sendUpdate` and sends in the next `g()` (with a 12-tick cool-down counter).
- `AppEngTile#InvChanged`: empty (no-op in these files).
- `AppEngTile#notifyNeightbors()`: world neighbour notify (`k.h`).

## 6. NBT keys per tile

| Tile | Key | Type | Meaning |
|---|---|---|---|
| `AppEngTile` (all) | `owner` | string | Placer name, set in `setOrientationBySide` |
| `TileME`, `TilePoweredBase` | none | | `hasPower`, `gIdx`, `storedPower`, `maxStoredPower` are not saved by these classes |
| `TileCableBase` | facade keys | | `FP.writeToNBT` / `readFromNBT` (facade proxy). `connections`/`connectionMask` are not saved; recomputed on `init` |
| `TileCable` | `co` | int | Colour offset (read in `TileCable` line ~55; write not read: UNSURE) |
| `TileMEWInventory` | `r` | int | Rotation |
| `TileMEWInventory` | `#0`..`#n-1` | compound | Slot item (empty compound if empty) |
| `TileController` | `storedPower` | int | Controller buffer (saved as int, read as int) |
| `TileController` | `rot` | int | Facing rotation 0..3 |
| `TileController` | `encKey` | string | Wireless encryption key. Set in the constructor to the current ms time; on load, replaced by a new ms time if missing or empty |
| `TileController` | (MJ provider) | | `AppEng.PowerMJProxy.savePowerProvider` / `loadPowerProvider` when the proxy exists |
| Cell item (`CellInventory`) | `it` | short | Number of stored types |
| Cell item | `ic` | int | Total stored item count |
| Cell item | `#i` | compound | Item NBT for slot `i` |
| Cell item | `@i` | int | Count for slot `i` |
| Cell item | `PF` | int | Preformat list length (0 = none) |
| Cell item | `PF#i` | compound | Preformat item `i` (count 1) |
| Cell item | `PN` | string | Cell name (removed when empty) |

- `TileController` `gridIndex` is not saved. `TileController()` assigns a new value from `newGridIndex++` (static, starts at 1).
- `CellInventory#cleanCell` on load: drops empty slots, rebuilds indices, and recomputes `it` and `ic`. `cleanNBT` clears the whole NBT if there are no types, no name and no preformat list.

## Not covered or UNSURE

Not read in this pass: `common/Platform` (partial), `tile/TileCable`, `TileDarkCable`, `TileInputCable`, `TileOutputCable` beyond colour/drain lines, `TileWireless` drain value, `TileAssemblerMB` drain, `common/FuzzyMode`, `common/AppEngExternalStorageRegistry`, `api/TileRef`, `api/me/*` interfaces, `Platform.isSameItem` / `isSameItemType`, `me/AssemblerPatternInventory`, `me/LocationPatternInventory`, `me/ItemList`, `me/MEInventoryUtil` beyond recipe use, `me/MEICachedInventoryWrapper`, `me/MEIInventoryWrapper`, `me/GridInterface` past line 250.

UNSURE:
- Plain cable and `TileColorlessCable` drain, and `isColored()` for the colourless cable.
- `TileWireless` and `TileAssemblerMB` drain values.
- Link between a machine's own `storedPower` and the controller buffer (section 2).
- BuildRust `configure(0,1,320,8,640)` parameter meanings.
- Exact `Platform.isSameItem` / `isSameItemType` rules (damage, NBT).
- Fuzzy mode behaviour.
- Which neighbour adaptor is chosen and when.
- `TileRef` behaviour on a missing tile (chunk unload timing).
- `ItemStack.b().k()` is treated as the max stack size; the name mapping is obfuscated.
- `TileCable` `co` write side.

## Answers to the gaps (checked in the Java)
- Only the controller and the ME chest are `TilePoweredBase`: the buffer that is charged from outside IS the controller's own.
- `isSameItem`: same id, same damage, same tag. `isSameItemType` (filters, preformatting): the same ore dictionary id if the first has one; else for a damageable item without subtypes the same id at any damage; else the same id and damage (tags do not matter).
- `FuzzyMode` is only the pair Strict / Fuzzy.
- `TileAssemblerMB` drains 1 while its chamber is complete, except walls and vents (0).
