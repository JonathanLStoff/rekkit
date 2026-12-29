# RustyRails loaders, dispensers, anchors, feed station, sentinel

Source: `assets/decompiled/rustyrails/rustyrails/` (RustyRails for Minecraft 1.4.7). Obfuscated names are given as their vanilla meaning (`py` EntityMinecart, `ur` ItemStack, `la` IInventory, `sr` Slot, `bq` NBTTagCompound, `amq` Block, `up` Item, `qx` EntityPlayer, `aoe` AxisAlignedBB, `ox` EntityAnimal, `any` TileEntity, `uv` vanilla minecart item).

Status: part 1 (gamma machines), part 2 (alpha and beta: feed station, anchors, sentinel) and part 3 (screens of these machines) are written from the Java that was read. Items marked UNSURE were not read or their meaning is not certain. Not read at all: the texture sheet files, `TileGui` (screen size default), `SlotMinecartSingle`, `LiquidGauge`, `CartTools`, `InvTools`, `ChunkManager`, `RustyRailsConfig` defaults, the cart classes (energy, tank, steam), `GuiCartAnchor`, `GuiUnloaderItem` (none exists; the item unloader uses the loader GUI).

## 1. Gamma machines

### Block, texture and tag (`EnumMachineGamma`)

`getTexture(index)` returns `texture[index]`; index is the ForgeDirection ordinal of the side (0 DOWN, 1 UP, 2 NORTH, 3 SOUTH, 4 WEST, 5 EAST). Out-of-range index gives index 0.

| Machine (enum) | Tag (`rc.machine.gamma.<tag>`) | Module | Textures [DOWN, UP, N, S, W, E] |
|---|---|---|---|
| ITEM_LOADER | `loader.item` | TRANSPORT | 12, 10, 11, 11, 11, 11 |
| ITEM_UNLOADER | `unloader.item` | TRANSPORT | 154, 156, 155, 155, 155, 155 |
| ITEM_LOADER_ADVANCED | `loader.item.advanced` | TRANSPORT | 122, 122, 123, 124, 123, 123 |
| ITEM_UNLOADER_ADVANCED | `unloader.item.advanced` | TRANSPORT | 138, 138, 139, 140, 139, 139 |
| LIQUID_LOADER | `loader.liquid` | TRANSPORT | 28, 26, 27, 27, 27, 27 (see liquid: sides use 24) |
| LIQUID_UNLOADER | `unloader.liquid` | TRANSPORT | 26, 28, 27, 27, 27, 27 (see liquid: sides use 24) |
| ENERGY_LOADER | `loader.energy` | IC2 | 202, 202, 203, 204, 203, 203 |
| ENERGY_UNLOADER | `unloader.energy` | IC2 | 218, 218, 219, 220, 219, 219 |
| DISPENSER_CART | `dispenser.cart` | AUTOMATION | 106, 106, 107, 108, 107, 107 |
| DISPENSER_TRAIN | `dispenser.train` | TRAIN | 231, 231, 232, 233, 232, 232 |

- Enabled when the module is loaded, the block exists and the sub-block is enabled in config (`isEnabled`). Module null means deprecated.
- Creative list order: ITEM_LOADER, ITEM_UNLOADER, ITEM_LOADER_ADVANCED, ITEM_UNLOADER_ADVANCED, LIQUID_LOADER, LIQUID_UNLOADER, ENERGY_LOADER, ENERGY_UNLOADER, DISPENSER_CART, DISPENSER_TRAIN.
- Texture sheet file: `client/textures/machines.png` (all machine blocks, see Settled section).

### Shared base classes

- `TileLoaderBase` (extends `TileMachineItem`, implements IHasCart, IWrenchable):
  - `invCarts`: 2 phantom cart filter slots (`PhantomInventory(2)`). Slot 0 and 1.
  - `currentCart`: the cart in front now. `hasMinecart()` = not null.
  - `sendCart`: set by the BuildRust action `SEND_CART`. The next stopping cart is treated as a send cart (the machine releases it). Cleared by `cartSent()`.
  - `canUpdate()` is always true: `g()` runs every tick.
  - Redstone: connects on all sides. `isPoweringTo(side)` is true only while `powered` and the block on the opposite side is accepted by `alr.e(id)` or one of three block ids `amq.ay`, `amq.bl`, `amq.bk` (UNSURE which blocks; probably track types).
  - `setPowered(p)` on change sends a neighbour block update.
  - NBT: `powered`, `invCarts`.
  - Wrench: `wrenchCanSetFacing` false, `wrenchCanRemove` true, drop rate 1.0, drop = the machine item.
- `TileLoaderItemBase` (extends `TileLoaderBase`, GUI return handler):
  - Mode `EnumItemMode`: TRANSFER (0, default), STOCK (1), EXCESS (2).
  - `invFilters`: 9 phantom item filter slots (`PhantomInventory(9)`).
  - `cartShouldWait` (NBT `waitTillComplete`, default false): keep the cart until the mode goal is complete, not just until nothing moves.
  - NBT: `waitTillComplete`, `mode` (byte), `invFilters`. Old saves with a `filters` tag are read from it.
  - Packet and GUI data: boolean `cartShouldWait`, byte `mode`.
  - GUI: `EnumGui.LOADER_ITEM` for both the item loader and the item unloader.
- `TileLoaderLiquidBase` (extends `TileLoaderBase`, implements tank container): 2 inventory slots (container input 0, output 1), one `TankManager`. Host sends a client update every 128 ticks.
- `TileLoaderEnergyBase` (extends `TileLoaderBase`, IC2 energy tile, IC2 sided inventory): 6 inventory slots, see energy section.

### Facing

- Base item loader: fixed, `getOrientation()` = DOWN. Base item unloader: fixed, UP. Wrench cannot turn either.
- Advanced item loader/unloader: `direction` (NBT `direction`, byte), default NORTH. On placement set to the side closest to the player (`MiscTools.getSideClosestToPlayer`).
  - Wrench (IToolWrench, `canWrench`): if the clicked side equals `direction`, it becomes the opposite side; otherwise it becomes the clicked side. Block marked for update.
  - `wrenchCanSetFacing(side)` = `direction != side`. `setFacing` sets it and sends an update.
- Liquid loader: fixed, `getFacing` = DOWN. Liquid unloader: fixed, UP.
- Energy loader/unloader: `direction` (inherited from `TileLoaderEnergyBase`, default NORTH, set by player side on placement). Wrench: same rule as the advanced item loader. Packet: byte facing.
- Dispensers: `direction` (`TileDispenserCart`), default NORTH, set by player side on placement, wrench rule as above.

### Textures per face: two rules

1. Advanced item loader/unloader, energy loader/unloader, dispensers (cart and train): `getBlockTexture(side)`:
   - side == facing ordinal: `getTexture(3)` (the SOUTH entry, the front)
   - side DOWN or UP: `getTexture(1)` (the UP entry)
   - other sides: `getTexture(2)` (the NORTH entry)
   - Results: item loader advanced front 124, top and bottom 122, sides 123. Item unloader advanced front 140, top and bottom 138, sides 139. Energy loader front 204, top and bottom 202, sides 203. Energy unloader front 220, top and bottom 218, sides 219. Dispenser cart front 108, top and bottom 106, sides 107. Dispenser train front 233, top and bottom 231, sides 232.
   - Note: the energy loader/unloader and dispensers use the facing test with `getFacing()`, which for the energy machines equals `direction`.
2. Base item loader and base item unloader: `getTexture(side)` directly: loader bottom 12, top 10, sides 11; unloader bottom 154, top 156, sides 155.
3. Liquid loader and liquid unloader: `side > 1 ? 24 : getTexture(side)`. All four horizontal sides use sheet index 24. Liquid loader bottom 28, top 26. Liquid unloader bottom 26, top 28. (The enum entries 27 on the horizontal sides are never used.)

## 2. Item loader (`TileItemLoader`, advanced: `TileItemLoaderAdvanced`)

- 9 buffer slots (plain slots, `getBufferSlot` gives `sr`). Stack limit UNSURE.
- Runs on the host, every tick (`g()`).
- Cart search: `CartTools.getMinecartOnSide(x, y, z, 0.1F, side)`, side = `getOrientation()` (base: DOWN, advanced: facing). The `0.1F` is `sensitivity` (settled, see Settled section).
- When the cart changes: `setPowered(false)`, `currentCart` set, `transferedItems` cleared, `cartSent()`.
- Per tick with a cart:
  - Cart empty (`k_()` == 0) and slow (speed < 0.02) or a powered cart: power on.
  - Cart has items, and not a send cart: if slot 0 or 1 holds a cart filter that does not match the cart (`doesCartMatchFilter` false for both), power on when slow. Otherwise item logic.
  - Send cart: power on when slow.
  - Item logic (one item per tick at most):
    - Chests = `InvTools.getAdjacentInventories` (other item loaders removed) with the loader itself at index 0.
    - TRANSFER: for each distinct non-null filter, if moved count for it this cart is below its filter count, move one of that item from chests to cart and count it. With no filter set, move any one item.
    - STOCK: for each distinct filter, if the cart count is below the filter count, move one from chests.
    - EXCESS: for each distinct filter, if the chests count is above the filter count, move one to the cart. If nothing moved, move one item that matches no filter.
    - Anything moved: `setPowered(false)`.
  - Power on (only if not powered and cart slow or powered cart):
    - nothing moved and not `cartShouldWait`; or
    - TRANSFER complete: every distinct filter moved at least its filter count (false when no filter);
    - STOCK complete: the cart has at least each filter count;
    - EXCESS complete: no filter type exceeds its count in the chests and the chests total is at most the sum of the filter stack sizes;
    - nothing moved and the cart is full on the side facing the loader.
- Speed: one item per tick (at most 20 per second). Stops at the first failed move.
- Redstone output: `powered` is shown on the side opposite to the one tested in `isPoweringTo`, as in the base class.
- Filters: 9 item filter slots (phantom), 2 cart filter slots (phantom). The cart filter accepts a minecart item (see GUI).

## 3. Item unloader (`TileItemUnloader`, advanced: `TileItemUnloaderAdvanced`)

- 9 buffer slots (`invBuffer`), `SlotOutput` in the GUI: the player cannot put items in.
- Each tick (host): `emptyCart()` then `clearInv()`.
- Cart search: side `getOrientation()` (base UP, advanced facing), distance 0.1F.
- No cart: `setPowered(false)`, `currentCart` null.
- Cart with items, or moving fast: when the cart is new, `setPowered(false)`, store the cart, clear transfer counts, `cartSent()`.
  - Send cart: power on when slow.
  - Cart filter set and not matching: power on when slow.
  - Item logic, chests list = adjacent inventories plus `invBuffer`:
    - TRANSFER: per distinct filter below its count, move one from cart to chests; no filter: any one item.
    - STOCK: per distinct filter, if the chests count is below the filter count, move one from the cart.
    - EXCESS: per distinct filter, if the cart count is above the filter count, move one out. If nothing moved, move one item not matching any filter.
  - Power on (only if not powered and cart slow or powered cart): nothing moved and not `cartShouldWait`; or TRANSFER complete; or STOCK complete (chests count at least each filter count); or EXCESS complete (cart count not above filter counts and cart total at most sum of filter stack sizes); or nothing moved and the cart is empty on the side facing the unloader.
  - Cart empty and slow (or powered cart) and not otherwise handled: power on.
- Buffer flush (`clearInv`, each tick): if the buffer is not empty, move one item into the first adjacent inventory that is not another item unloader; stop after one success.
- `ISpecialInventory` (pipes, other mods): `addItem` returns 0 (accepts nothing). `extractItem` takes up to `maxItemCount` from the buffer (copy when not removing). Pipes can take from the buffer, not from the cart.

## 4. Liquid loader (`TileLiquidLoader`)

- Tank: 8000 mB, pressure -1. Slot 0 input, slot 1 output.
- Transfer rate: 20 mB per tick (`TRANSFER_RATE`).
- Arm (pipe): `pipeLenght` 0.0 to 1.0, moves 0.01 per tick (`PIPE_INCREMENT`), extends when it needs to reach a cart one block lower, retracts otherwise. Length is synced to the client.
- Every tick (host):
  - Input/output slots: a non-container item in slot 0 or 1 is ejected (dropped).
  - Every 8 ticks: `LiquidManager.processContainers(tank, this, 0, 1, fill=true, drain=false)` (settled: see Settled section).
  - Pulls liquid from every adjacent tank container (all 6 sides, if `PipeManager.canExtractLiquids` allows): up to 20 mB per tick, into its own tank.
- Cart search: `getMinecartOnSide(..., 0.2F, DOWN)`. If none, search one block lower (`y-1`) and set `needsPipe`.
- Locomotive steam: if not safe to fill, retract the arm and stop.
- Tank carts (`ITankContainer`): fill when the cart needs the loader's liquid (`cartNeedsFilling`, `canPutLiquid(UP, liquid)`) and (`!needsPipe` or arm fully extended). Flow up to `RustyRailsConfig.getTankCartFillRate()` per tick. `EntityCartTank.setFilling(flow>0)`.
  - Cart full in the loader's liquid: `waitForReset`. Then the arm retracts and the cart is sent.
  - Leave (send): when the arm is retracted, no flow, and `shouldCartLeave`: slow cart and (liquid not accepted by cart, or `!waitTillFull` and cart not empty, or `!waitIfEmpty` and `!waitTillFull` and cart empty, or cart full).
- Non-tank carts and filtered-out carts: `sendCart` (power on when slow).
- Filter on cart slots: 2 cart filter slots (see GUI).
- `setPowered(true)` also releases the ITrackLockdown track two blocks below (`m-2`).
- Modes: `waitIfEmpty` (default true), `waitTillFull` (default false). Setting `waitTillFull` also sets `waitIfEmpty`. NBT `WaitIfEmpty`, `WaitTillFull`, `pipeLenght`. Packet: bits (1 = waitIfEmpty, 2 = waitTillFull), float pipe length.
- Item input (`addItem`): accepts a filled container into slots 0/1 (`isFilledContainer`). `extractItem` takes from slot 1 (output).
- GUI: `EnumGui.LOADER_LIQUID`.

## 5. Liquid unloader (`TileLiquidUnloader`)

- Tank: 8000 mB, pressure 1. Transfer rate 80 mB per tick (`TRANSFER_RATE`) when pushing out.
- Has a liquid filter slot (`PhantomInventory(1)`, NBT `invFilter` or `filter`). `getFilterLiquid` = the liquid of that container.
- Every tick (host): same top/bottom item ejection; every 8 ticks `processContainers(..., fill=false, drain=true)` (settled: see Settled section).
- Pushes its tank into every adjacent face except UP: to an `ITankContainer`, or to a pipe that is an `ITankContainer` (`IPipeTile`). Up to 80 mB per tick per side.
- Cart search: UP side, distance 0.1F.
- Cart not a tank cart, or slow: power on when slow.
- Tank cart: drains `RustyRailsConfig.getTankCartFillRate()` from the cart (DOWN) into its tank if the filter is empty or matches. Flow > 0: `setPowered(false)`. No flow, slow, not powered: power on when `!waitTillEmpty`, or the cart has no filter liquid left, or all cart tanks are empty.
- `fill` from outside always returns 0 (accepts nothing).
- `extractItem` takes from slot 1 (output). `addItem` accepts an empty container into slots 0/1.
- Wait mode: `waitTillEmpty` (default true). NBT `waitTillEmpty`, filter. Packet: boolean.
- GUI: `EnumGui.UNLOADER_LIQUID`.

## 6. Energy loader and unloader (`TileLoaderEnergyBase`, `TileEnergyLoader`, `TileEnergyUnloader`)

Shared (`TileLoaderEnergyBase`):
- Inventory: 6 slots. Slot 0 charge (an electric item to charge from the buffer), slot 1 battery (discharged into the buffer), slots 2 to 5 upgrades.
- Charge and discharge (host, each tick): charge item in slot 0 via IC2 `ElectricItem.charge` at the machine's tier; discharge battery in slot 1 while energy < capacity.
- Upgrades counted every 64 ticks and on load: storage (`energyStorageUpgrade`), overclocker, transformer, lapotron (`ModuleIC2.lapotronUpgrade`). Stack counts summed; overclocker capped at 10, lapotron capped at 9.
- Capacity = 100000 + 10000 x storage + 1000000 x lapotron.
- Tier = 2 + transformer count.
- Energy bar: `getEnergyBarScaled(scale)` = energy x scale / capacity.
- Sided inventory: start side 0 for UP, else 1; `getSizeInventorySide` = 1.
- Facing rules: see Facing. The energy machines do not accept or emit on their facing side.
- NBT: `energy`, `direction`. Packet: facing byte, storage and lapotron upgrade counts (short), energy (int).
- Overclock factors: usage = limit x 1.5^overclockers, injection = limit x 1.3^overclockers. The limit is the cart's `getTransferLimit()` (UNSURE value).

Energy loader (`TileEnergyLoader`, IC2 energy sink):
- Max input per packet: 512 EU (`INPUT_LEVELS[0]`); with a transformer, 2048 (`INPUT_LEVELS[1]`). Over 512 without a transformer: explosion, power 2.0, with fire (`k.a(..., 2.0F, true)`), returns 0.
- `demandsEnergy` = capacity - energy. Accepts energy from any side except its facing.
- Each tick: `transferRate` reset to 0, cart at `direction` (distance 0.1F).
  - Not an `IEnergyTransfer` cart, or send cart: power on when slow.
  - Cart `canInjectEnergy()` and cart tier <= loader tier: if energy > 0 and cart not full: inject `injection` (limit above), `usage` taken from the buffer, `transferRate` = injection. Power on when slow and nothing more to do, under the rules: `!waitTillFull and cart energy > 0`; or `!waitIfEmpty and !waitTillFull and cart energy == 0`; or cart energy >= capacity.
  - Tier too high or no inject: power on when slow.
- Modes: `waitIfEmpty` (default true), `waitTillFull` (default false). NBT `WaitIfEmpty`, `WaitTillFull`. Packet bits 1 and 2. GUI booleans in the same order.
- GUI: `EnumGui.LOADER_ENERGY`.

Energy unloader (`TileEnergyUnloader`, IC2 energy source):
- Emits up to 512 EU per tick (`OUTPUT_LEVELS[0]`); 2048 with a transformer (`OUTPUT_LEVELS[1]`). Max output reported: 2048. Emits to all sides except its facing (`emitsEnergyTo`).
- Each tick: cart at `direction`. Cart `canExtractEnergy()` and tier <= loader tier: if the buffer is below capacity and the cart has energy: extract `usage` (limit above) from the cart, add `injection` (clamped to room and to the extract ratio) to the buffer. Power on when slow and extracted nothing or the cart is empty (`waitTillEmpty`: power on only when cart energy == 0).
- Mode: `waitTillEmpty` (default true). NBT `WaitTillEmpty`. Packet: boolean.
- GUI: `EnumGui.UNLOADER_ENERGY`.

## 7. Cart dispenser (`TileDispenserCart`)

- Extends `TileMachineItem` with 3 slots (`super(3)`). Stack limit UNSURE.
- Facing: `direction` (NORTH default; wrench rule). Ejection/placement goes to the front side.
- Each tick: `timeSinceLastSpawn` counts up (capped at Integer.MAX_VALUE).
- Redstone trigger on neighbour change: rising edge only (`powered` false -> true, on host).
  - Front side (distance 0.0F): if no cart there, and `timeSinceLastSpawn > RustyRailsConfig.getCartDispenserMinDelay() * 20` (min delay in seconds, config `tweaks.blocks.cartdispenser` `delay`, default 0):
    - Every slot with a non-cart item (not `uv`, not `IMinecartItem`): spawn it as an item entity in front with random offset (0.1 to 0.9 per axis) and velocity (x +0.2, small gaussian). Removed from the slot on success. Continues to the next slot.
    - The first slot with a minecart item: `CartTools.placeCart` at the front (`IMinecartItem.canBePlacedByNonPlayer` checked). One item removed; `timeSinceLastSpawn = 0`; stop.
  - Cart in front and not dead and has a cart item: try to move that cart item into the dispenser's 3 slots (copy test first). On success: copy the item in, clear `cart.n` (UNSURE what it is), `cart.x()` (kill the cart). This is the pick-up-cart action.
- Redstone output: `powered` only (no `isPoweringTo`).
- NBT: `powered`, `direction`, `time`. Packet: facing byte.
- Slots accept (`SlotDispenserCart`): an `IMinecartItem` that `canBePlacedByNonPlayer`, or a vanilla minecart item (`uv`).
- GUI: `EnumGui.CART_DISPENSER`.

## 8. Train dispenser (`TileDispenserTrain`, extends `TileDispenserCart`)

- Pattern: 9 phantom slots (`PhantomInventory(9)`, NBT `invPattern` or `pattern`), each holds one minecart type for the train order.
- Buffer: 18 slots (`setInventorySize(18)`). Stack limit 64 (`c()` = 64). Sided inventory: start side 0, size 18.
- `addItem` (pipes): refused if the pattern is empty; else placed in the buffer.
- `extractItem` (pipes): takes one buffer item type that is NOT in the pattern (surplus only).
- Trigger (neighbour change, rising edge): if no cart in front (distance 0.0F), not already spawning, the buffer holds every pattern item (`canBuildTrain`, counts), and `timeSinceLastSpawn > min delay * 20`: set `spawningTrain = true`.
- While `spawningTrain`, every 4 ticks (`update % 4 == 0`) `spawnNextCart()`:
  - Pattern item at `patternIndex` (empty pattern or missing count: reset).
  - Needs the buffer to hold that type (`MinecartItemType`: same item, or any `ItemCartAnchor` when the pattern item is an anchor).
  - The item must be `uv` or `IMinecartItem`, and no cart in front. `CartTools.placeCart` at the front; the new cart is linked to the previous train cart (`getLinkageManager.createLink`).
  - `patternIndex++`; at the end of the pattern, reset. Reset sets `patternIndex` 0, `spawningTrain` false, `timeSinceLastSpawn` 0.
  - If placement fails, the item goes back to the buffer.
- Redstone output: `powered` only.
- NBT: `spawningTrain`, `patternIndex`, `invPattern`.
- GUI: `EnumGui.TRAIN_DISPENSER`.

## 9. Feed station (alpha, `TileFeedStation`)

- Texture (alpha `FEED_STATION`): [234 DOWN, 236 UP, 235 N, 235 S, 235 W, 235 E]. `getBlockTexture` returns the side index. Tag `rc.machine.alpha.feed.station`. Module AUTOMATION.
- 1 slot (`super(1)`), feed only (`EnumItemType.FEED`), max 64 (`SlotFeed.a()` = 64). Slot 0.
- Every tick (host):
  - Every 32 ticks, if slot 0 is not full (`count < max`): pull one feed item from each adjacent inventory until one moves (`InvTools.moveOneItem(inv, this, FEED)`).
  - `feedTime` counts down each tick. When `!powered`, slot 0 has feed, and `feedTime <= 0`: `feedTime = 128 + rand(256)` ticks (6.4 to 19.2 s).
  - Search box: x from `l` to `l+1`, y from `m-1` to `m+3`, z from `n` to `n+1`, expanded by 3 in x and z (call is `b(3.0, 0.0, 3.0)`; UNSURE whether it expands or offsets). Animals inside are checked in list order.
  - First animal that accepts the feed (`target.c(feed)`) and `feedAnimal` succeeds: if the feed counter is 0, remove one feed item and set the counter to 2. Counter--. Send a feed packet to all players within 80 blocks. Stop (one animal per cycle).
- `feedAnimal(animal)`: only if the animal is adult (`b() == 0`) and not already in love (`!r()`). Sets breed timer `d = 600` ticks (30 s), clears the target, plays 7 heart particles. On the host it also updates the breeding AI (`EntityAIMateBreeding.modifyAI`). Returns true on success.
- Each feed item feeds 2 animals (`ANIMALS_PER_FOOD` = 2).
- Redstone: `powered` = any redstone signal on the block (no output, input only).
- NBT: `powered`, `feedCounter`. Client side: receives the animal id and plays the heart effect.
- GUI: `EnumGui.FEED_STATION`.

## 10. World anchor (alpha, `TileAnchorWorld`), personal anchor (`TileAnchorPersonal`, extends it)

- Textures world (`WORLD_ANCHOR`): [185 DOWN, 185 UP, 201 N, 201 S, 201 W, 201 E, 169 inactive]. Personal (`PERSONAL_ANCHOR`): [183, 183, 199, 199, 199, 199, 167]. Top and bottom use index 6 (169 or 167) while there is no chunk ticket (`!hasTicket`); the sides always use their own.
- Tags: `rc.machine.alpha.world.anchor` (module CHUNK_LOADING), `rc.machine.alpha.personal.anchor` (CHUNK_LOADING). Hardness 20, resistance 60.
- Inventory: 1 slot (`super(1)`), size reported as 1 while refuel time > 0, else 0. Sided: start side 0, size 1 only if `anchorsCanInteractWithPipes`.
- Fuel item: slot 0 accepts only `RustyRailsConfig.anchorFuelItemID()` (`SlotSimple`, max 64). Default item id 368 = Ender Pearl (config `anchors` `fuel.itemID`).
- Fuel is stored in ticks: `fuel` (long). One item gives `refuelTime x 72000` ticks, where refuel time (hours) is `RustyRailsConfig.anchorRefuel()` (world) or `anchorRefuelPersonal()` (personal); defaults 12 hours (config `refuel`, `personal.refuel`). 72000 ticks = 1 hour.
- Fuel burn (host, every tick, while the anchor is set up with refuel time > 0): `fuelCount` counts 0 to 9 and loops. Fuel decreases by 1 tick only when `fuelCount < chunks.size()` (or the chunk list is null). So the burn rate is `chunks / 10` ticks per tick: 9 chunks burns 9/10 of ticks, 1 chunk burns 1/10.
- Refuel: when fuel reaches 0: if slot 0 holds the fuel item, consume one and set `fuel = refuel x 72000`. If the slot is empty: clear the slot and release the ticket.
- Every 128 ticks: if the paired sentinel tile is gone, clear the pairing.
- Ticket: if no ticket, request one (`requestTicket`) when `meetsTicketRequirements`: not powered and (has fuel or refuel time 0). Released when powered by redstone or when refreshed on world reload (`w_`).
- Chunks (`setupChunks`):
  - With a sentinel: `ChunkManager.getChunksBetween(anchor chunk, sentinel chunk, maxChunks)`.
  - Without a sentinel: `ChunkManager.getChunksAround(anchor chunk, 1)`: the 3 x 3 block of chunks around the anchor (9 chunks).
  - Max chunks: 9 (`MAX_CHUNKS`), or the ticket's max chunk list depth if smaller.
- Pairing: a crowbar (`IToolCrowbar.canWhack`) on a sentinel stores a `WorldCoordinate` in `pairingMap` for the player. Then a crowbar on the anchor pairs it, if the same dimension. Alignment: the anchor and sentinel chunks must share an X chunk or a Z chunk. Distance: each axis chunk difference at most `getMaxSentinelChunks()`. Messages: `gui.anchor.pair.start`, `.success`, `.fail.alignment`, `.fail.distance` (lang keys).
- Breaking: releases the ticket and drops the item. If fuel is set, the item keeps an NBT `fuel` tag (read back in `initFromItem`).
- Blocks clicked with a crowbar fall through to normal activation otherwise.
- `openGui`: opens `EnumGui.WORLD_ANCHOR` only while refuel time > 0; the personal anchor inherits this and opens the same GUI.
- Redstone: `powered` = any redstone signal. Powered stops the chunk loading.
- Personal anchor (`TileAnchorPersonal`): ticket needs the owner online (`MiscTools.isPlayerConnected`). Counts ticks since the owner was last online; after 6000 ticks (5 minutes, `MINUTES_BEFORE_DISABLE`) releases the ticket. Refuel from `anchorRefuelPersonal()`. Ticket type: `ForgeChunkManager.requestPlayerTicket` (player-owned).
- `getAnchorFuel()` = fuel in ticks, used by the GUI and the tooltip.

## 11. Sentinel (beta, `TileSentinel`)

- Texture (beta `SENTINEL`): [200 DOWN, 200 UP, 184 N, 184 S, 184 W, 184 E]. Tag `rc.machine.beta.anchor.sentinel`. Module CHUNK_LOADING. Hardness 20, resistance 60.
- No inventory, no tick work. Only the pairing: a crowbar on it stores its coordinates in `TileAnchorWorld.pairingMap` for the player (dimension, x, y, z), and the player's next crowbar use on an anchor pairs them (see 10).
- Sentinel `getBlockTexture` returns the side index.

## 12. Screens (alpha, beta, gamma)

All screens are 176 wide. `x,y` are GUI-relative (top-left of the screen image), and the slot pixel positions are the same numbers used in the container. Slot size 16 (18 spacing). Title centered at y=6 unless noted.

### Common player inventory

Every container adds a 3 x 9 player inventory at `(8 + col*18, Y + row*18)` and a hotbar at `(8 + col*18, Y2)`. Y and Y2 are per screen (the table gives them). Hotbar is the bottom row.

### Item loader (`GuiLoaderItem` + `ContainerItemLoader`)

- Texture: `/rustyrails/client/textures/gui/gui_item_loader.png`. Size 176 x 166 (default).
- Slots:

| Slot | Position (x,y) | Accepts | Notes |
|---|---|---|---|
| 9 item filters (3 x 3) | x 8, 26, 44; y 26, 44, 62 | any item (phantom, `SlotFilter`) | phantom: not taken from the player |
| 2 cart filters | (71, 26), (89, 26) | minecart items (`SlotMinecartFilter`) | phantom |
| 9 buffer (3 x 3) | x 116, 134, 152; y 26, 44, 62 | any item, from `getBufferSlot` | item loader: plain slot. Item unloader: `SlotOutput` (no insert) |
| Player 3 x 9 | (8 + col*18, 84 + row*18) | | |
| Hotbar | (8 + col*18, 142) | | |

- Labels: "filters" at (18,16); "carts filter" (`gui.filters.carts`) at (75,16); "buffer" (`gui.item.loader.buffer`) at (126,16).
- Buttons (`GuiToggleButtonSmall`), positions relative to screen:
  - id 0 "wait" (`gui.item.loader.wait`), at (68, 62), width 40, state = `cartShouldWait`.
  - id 1 "transfer" (`gui.item.loader.transfer`), at (66, 45), width 15, active = mode TRANSFER.
  - id 2 "stock" (`gui.item.loader.stock`), at (81, 45), width 15, active = mode STOCK.
  - id 3 "excess" (`gui.item.loader.excess`), at (96, 45), width 15, active = mode EXCESS.
- Mode buttons are exclusive (only one active). Changes are sent to the server on close (`PacketGuiReturn`).
- No gauge or progress bar.

### Liquid loader (`GuiLoaderLiquid` + `ContainerLiquidLoader`)

- Texture: `/rustyrails/client/textures/gui/gui_liquid_loader.png`. Size 176 x 166 (default).
- Gauge: `LiquidGauge` on the loader tank (8000 mB), at (17, 23), size 16 x 47 (constructor args `17, 23, 16, 47`; read as x, y, width, height: UNSURE exact meaning of the last two). Shows the liquid level.
- Slots:

| Slot | Position (x,y) | Accepts |
|---|---|---|
| Cart filter 0 | (45, 21) | minecart items (`SlotMinecartFilter`) |
| Cart filter 1 | (63, 21) | minecart items |
| Input (container slot 0) | (134, 21) | filled liquid containers (`SlotLiquidContainerFilled`) |
| Output (container slot 1) | (134, 56) | nothing from the player (`SlotOutput`) |
| Player 3 x 9 | (8 + col*18, 84 + row*18) | |
| Hotbar | (8 + col*18, 142) | |

- Labels: title centered at y=6 (`tile.b()`); "filters" (`gui.filters`) at (85,25).
- Buttons (`GuiToggleButtonSmall`, width 65):
  - id 0 "empty" (`gui.liquid.loader.empty`), at (40, 45), state = `waitIfEmpty`.
  - id 1 "fill" (`gui.liquid.loader.fill`), at (40, 62), state = `waitTillFull`.
  - Logic: turning `waitIfEmpty` off also turns `waitTillFull` off; turning `waitTillFull` on turns `waitIfEmpty` on.

### Liquid unloader (`GuiUnloaderLiquid` + `ContainerLiquidUnloader`)

- Texture: `/rustyrails/client/textures/gui/gui_liquid_unloader.png`. Size 176 x 166 (default).
- Gauge: `LiquidGauge` on the unloader tank, at (17, 23), size 16 x 47 (same as loader).
- Slots:

| Slot | Position (x,y) | Accepts |
|---|---|---|
| Liquid filter (1) | (53, 39) | liquid container (`SlotLiquidFilter`) |
| Cart filter 0 | (89, 29) | minecart items |
| Cart filter 1 | (89, 47) | minecart items |
| Input (container slot 0) | (134, 21) | empty liquid containers (`SlotLiquidContainerEmpty`) |
| Output (container slot 1) | (134, 56) | nothing from the player (`SlotOutput`) |
| Player | as loader | |

- Labels: title at y=6; "filters" at (50, 25).
- Buttons: id 0 "empty" (`gui.liquid.unloader.empty`), at (40, 60), width 40, state = `waitTillEmpty`.

### Energy loader (`GuiLoaderEnergy` + `ContainerEnergyLoader`)

- Texture: `/rustyrails/client/textures/gui/gui_energy_loader.png`. Size 176 x 166 (default).
- Slots:

| Slot | Position (x,y) | Accepts |
|---|---|---|
| 0 charge | (8, 17) | IC2 electric items (`SlotEnergy`), max 64 |
| 1 battery | (8, 53) | IC2 electric items (`SlotEnergy`), max 64 |
| 2 to 5 upgrades | (152, 8), (152, 26), (152, 44), (152, 62) | storage, overclocker, transformer, lapotron (`SlotUpgrade`), max 64 |
| Player | as loader | |

- Gauge: energy bar, drawn at (31, 34): texture region (176, 14), width = energy scaled to 24 px, height 17 px (drawn only when energy > 0).
- Text: energy value at (30, 55); "/capacity" at (28, 65); "Rate: n" at (90, 67) (`transferRate`).
- Title: the machine name at y=6.
- Buttons (`GuiToggleButton`, width 70, height 20):
  - id 0 "empty" (`gui.energy.loader.empty`), at (75, 18), state = `waitIfEmpty`.
  - id 1 "fill" (`gui.energy.loader.fill`), at (75, 42), state = `waitTillFull`.

### Energy unloader (`GuiUnloaderEnergy` + `ContainerEnergyLoader`)

- Texture: `gui_energy_loader.png` (same as loader). Same slots and bar as the energy loader.
- Title: "Energy Unloader" (English literal, not translated). Text as the loader ("Rate" too).
- One button: id 0 "Wait till Empty" (English literal), at (75, 18), width 70, height 20, state = `waitTillEmpty`.

### Cart dispenser (`GuiDispenserCart` + `ContainerDispenserCart`)

- Texture: `/rustyrails/client/textures/gui/gui_dispenser_cart.png`. Size 176 x 140.
- Slots: 3 cart slots at (62, 24), (80, 24), (98, 24), accept minecart items (`SlotDispenserCart`: `IMinecartItem.canBePlacedByNonPlayer`, or a vanilla minecart).
- Player: 3 x 9 at (8, 58), hotbar at (8, 116).
- Title: "Cart Dispenser" (English literal) at y=6, centered.
- No buttons, no gauges.

### Train dispenser (`GuiDispenserTrain` + `ContainerDispenserTrain`)

- Texture: `/rustyrails/client/textures/gui/gui_dispenser_train.png`. Size 176 x 198.
- Slots:

| Slot | Position (x,y) | Accepts |
|---|---|---|
| Pattern 9 (1 row) | (8 + i*18, 31), i 0 to 8 | minecart items, one per slot (`SlotDispenserTrain`, max 1, phantom: `SlotMinecartFilter` base) |
| Buffer 18 (2 rows of 9) | (8 + col*18, 67 + row*18) | minecart items or vanilla minecarts (`SlotMinecart`) |
| Player 3 x 9 | (8 + col*18, 111 + row*18) | |
| Hotbar | (8 + col*18, 169) | |

- Labels: "Pattern" at (10, 20); "Buffer" at (10, 56); title "Train Dispenser" (English literal) at y=6.
- No buttons, no gauges.

### Feed station (`GuiFeedStation` + `ContainerFeedStation`)

- Texture: `/rustyrails/client/textures/gui/gui_single_slot.png`. Size 176 x 140 (set in constructor).
- Slot: feed at (60, 24), accepts `EnumItemType.FEED`, max 64.
- Player: 3 x 9 at (8, 58), hotbar at (8, 116).
- Title: the machine name (`EnumMachineAlpha.FEED_STATION` tag, translated) at y=6, centered.
- Label "feed" (`gui.feed.station.feed`) at (85, 29). No buttons, no gauges.

### World anchor (`GuiWorldAnchor` + `ContainerAnchor`) (also used by the personal anchor)

- Texture: `/rustyrails/client/textures/gui/gui_single_slot.png`. Size 176 x 140.
- Slot: fuel at (60, 24), accepts only the configured fuel item (`SlotSimple`), max 64.
- Player: 3 x 9 at (8, 58), hotbar at (8, 116).
- Title: the block name at y=6, centered.
- Labels:
  - "fuel" (`gui.anchor.fuel`) at (85, 24).
  - "remaining" (`gui.anchor.fuel.remaining`) at (85, 35), formatted with `minutesRemaining / 60.0` (hours; the format pattern is in the lang file, UNSURE).
  - "Inventory" (`container.inventory`) at (8, 46).
- `minutesRemaining` = ceil(fuel / 1200) (minutes), sent from server to client (`ContainerAnchor`).
- No buttons, no gauges.

### Screens of the alpha and beta machines (round 2)

Common to every screen below: `TileGui` extends `GuiContainerRustyRails` (extends the vanilla `GuiContainer`). Size is 176 x 166 unless the constructor sets `b` (xSize) and `c` (ySize). All screen textures are 256 x 256 PNG sheets in `client/textures/gui/`. The GUI is drawn at its top-left corner, and every gauge and progress bar is drawn at a position relative to that corner. "Inventory" means the lang key `container.inventory`, drawn at (8, 72) (c - 96 + 2 = 72 for ySize 166). Player inventory is 3 x 9 at (8 + col*18, 84 + row*18), hotbar at (8 + col*18, 142), unless a screen says otherwise.

Gauge rule (`GuiContainerRustyRails.drawLiquidGauge`): the liquid is drawn bottom-up inside the gauge rectangle (x, y, w, h), then the frame is drawn from the GUI texture at u = xSize (176), v = 0, size w x h. Fill height = min(amount, capacity) / capacity x h, rounded up.

Indicator rule (`drawIndicator`): drawn bottom-up. Source rectangle at (u, v + h - scale), size w x scale, where scale = `controller.getScaledLevel(h)`.

Progress rule: a progress bar draws a rectangle of the texture at (u, v) with the width or height given per screen. Arrows fill left to right, flames and vertical bars fill bottom-up.

Liquid gauges and indicators on these screens are listed by tank index in the tile's tank manager (order from `addTank` calls).

#### Coke oven (`GuiCokeOven` + `ContainerCokeOven`, `EnumGui.COKE_OVEN`)

- Texture: `client/textures/gui/gui_coke_oven.png`. Size 176 x 166.
- Slots:

| Slot | Position | Accepts | Direction |
|---|---|---|---|
| 0 | (16, 43) | any item with a coke-oven recipe, not synthetic (`SlotCokeOven`, max 64) | input |
| 1 | (62, 43) | nothing from the player (`SlotOutput`) | output |
| 2 | (149, 57) | nothing from the player (`SlotOutput`) | output |
| 3 | (149, 22) | empty liquid containers (`SlotLiquidContainerEmpty`) | input (fills from the tank) |
| player | 3 x 9, hotbar | | |

- Gauge: tank 0 (`StandardTank` 64000 mB) at (90, 24), w 48, h 47.
- Progress:
  - Flame: at (16, 38 - burn), texture (176, 59 - burn), size 14 x (burn + 2), shown when cook time > 0. burn = `getBurnProgressScaled(12)`.
  - Arrow: at (34, 43), texture (176, 61), size (cook + 1) x 16, cook = `getCookProgressScaled(20)`. Left to right.
- Text: title `gui.coke.oven` centered at y 6; "Inventory" at (8, 72).
- Buttons: none.

#### Blast furnace (`GuiBlastFurnace` + `ContainerBlastFurnace`, `EnumGui.BLAST_FURNACE`)

- Texture: `/gui/furnace.png` (the vanilla furnace sheet, not a RustyRails file). Size 176 x 166.
- Slots:

| Slot | Position | Accepts | Direction |
|---|---|---|---|
| 0 | (56, 17) | any item with a blast-furnace recipe (`SlotBlastFurnaceInput`, max 64) | input |
| 1 | (56, 53) | coal (`up.m`) with damage 1 (charcoal), or coal coke (`RustyRailsToolItems.getCoalCoke`) (`SlotBlastFurnaceFuel`, max 64) | input (fuel) |
| 2 | (116, 35) | nothing from the player; the class is `se`, constructed as `(player, tile, 2, 116, 35)`, taken to be the vanilla `SlotFurnace` (UNSURE that `se` is that class) | output |
| player | 3 x 9, hotbar | | |

- Progress:
  - Flame: at (56, 48 - burn) i.e. `y + 36 + 12 - scale`, texture (176, 12 - scale), size 14 x (scale + 2). Shown while `isBurning()`. scale = `getBurnProgressScaled(12)`.
  - Arrow: at (79, 34), texture (176, 14), size (cook + 1) x 16, cook = `getCookProgressScaled(24)`. Left to right.
- Text: title `gui.blast.furnace` centered at y 6; "Inventory" at (8, 72).
- Note: `GuiBlastFurnace.a(...)` passes the mouse Y as the partial-tick argument (a harmless copy error in the Java).
- Buttons: none.

#### Rolling machine (`GuiRollingMachine` + `ContainerRollingMachine`, `EnumGui.ROLLING_MACHINE`)

- Texture: `client/textures/gui/gui_rolling.png`. Size 176 x 166.
- Slots:

| Slot | Position | Accepts | Direction |
|---|---|---|---|
| 0 | (93, 27) | nothing from the player (`SlotRollingMachine`, result of the matching recipe, `canAdjust` false); taking it sets `tile.useLast` | output (recipe result) |
| 1 | (124, 35) | nothing from the player (`SlotOutput`), tile slot 0 | output |
| 2 to 10 | 3 x 3 grid at (30 + col*18, 17 + row*18): x 30, 48, 66; y 17, 35, 53 | any item (`SlotUnshiftable`, craft matrix, not shift-clickable) | input |
| player | 3 x 9, hotbar | | |

- Indicator: energy, at (157, 19), w 6, h 48, texture (176, 12). Scale = min(guiEnergy, 500) x 48 / 500 (`getScaledLevel`).
- Progress: at (89, 45), texture (176, 0), size (progress + 1) x 12, progress = `getProgressScaled(23)`, shown when progress > 0. Left to right.
- Text: title = the block name (`tile.b()`) centered at y 6; "Inventory" at (8, 72).
- Buttons: none.

#### Steam oven (`GuiSteamOven` + `ContainerSteamOven`, `EnumGui.STEAN_OVEN` (sic))

- Texture: `client/textures/gui/gui_steam_oven.png`. Size 176 x 166.
- Slots:

| Slot | Position | Accepts | Direction |
|---|---|---|---|
| 0 to 8 | 3 x 3 grid at (8 + col*18, 17 + row*18): x 8, 26, 44; y 17, 35, 53 | any item with a furnace smelting result (`SlotSmelting`) | input |
| 9 to 17 | 3 x 3 grid at (116 + col*18, 17 + row*18): x 116, 134, 152; y 17, 35, 53 | nothing from the player (`se`, a furnace output slot; same UNSURE as the blast furnace) | output |
| player | 3 x 9, hotbar | | |

- Gauge: tank 0 at (94, 20), w 16, h 47. Which fluid it holds is UNSURE (the oven's single tank; the tank field is not read).
- Progress: at (65, 67 - scale) i.e. `h + 18 + 49 - scale`, texture (176, 96 - scale), size 23 x (scale + 1), shown when cook time > 0. scale = `getCookProgressScaled(49)`. Fills bottom-up.
- Text: title = the block name centered at y 6; "Inventory" at (8, 72).
- Buttons: none.

#### Rock crusher (`GuiRockCrusher` + `ContainerRockCrusher`, `EnumGui.ROCK_CRUSHER`)

- Texture: `client/textures/gui/gui_crusher.png`. Size 176 x 166.
- Slots:

| Slot | Position | Accepts | Direction |
|---|---|---|---|
| 0 to 8 | 3 x 3 grid at (8 + col*18, 21 + row*18): x 8, 26, 44; y 21, 39, 57 | items with a rock-crusher recipe (`SlotRockCrusher`, max 64) | input |
| 9 to 17 | 3 x 3 grid at (98 + col*18, 21 + row*18): x 98, 116, 134; y 21, 39, 57 | nothing from the player (`SlotOutput`) | output |
| player | 3 x 9, hotbar | | |

- Indicator: energy, at (157, 23), w 6, h 48, texture (176, 53). Scale = min(guiEnergy, 1600) x 48 / 1600.
- Progress: at (64, 20), texture (176, 0), size (progress + 1) x 53, progress = `getProgressScaled(29)`, shown when process time > 0. Left to right (width grows; height is fixed at 53).
- Text: title = the lang tag `rc.machine.alpha.rock.crusher` translated, centered at y 6. No "Inventory" label is drawn on this screen.
- Buttons: none.

#### Turbine (`GuiTurbine` + `ContainerTurbine`, `EnumGui.TURBINE`)

- Texture: `client/textures/gui/gui_single_slot.png`. Size 176 x 140 (set in the constructor).
- Slots:

| Slot | Position | Accepts | Direction |
|---|---|---|---|
| 0 | (60, 24) | the turbine rotor (`RustyRailsPartItems.getTurbineRotor`), max 1 (`SlotTurbine`) | input |
| player | 3 x 9 at (8 + col*18, 58 + row*18); hotbar at (8, 116) | | |

- Gauge: none. Indicator: none. The output (`tile.output`, a float) is sent to the screen as a rounded int.
- Text: title `gui.turbine` centered at y 6; `gui.turbine.rotor` at (20, 29); `gui.turbine.output` formatted with the rounded output at (95, 29) (the format pattern is in the lang file, UNSURE).
- Buttons: none.

#### Water tank and iron tank (`GuiTank` + `ContainerTank`, `EnumGui.TANK`, shared)

- Both use texture `client/textures/gui/gui_tank_water.png`. Size 176 x 166 (not set). Water tank: `TileTankWater`; iron tank: `TileTankIron` (multiblock; the GUI opens on the master).
- Gauge: tank 0 (the tile's `getTank()`), at (35, 23), w 48, h 47. Iron tank capacity 64000 mB per tank (`StandardTank(64000)`), water tank capacity UNSURE (not read).
- Slots:

| Slot | Position | Accepts | Direction |
|---|---|---|---|
| 0 | (116, 21) | water tank: `SlotWaterOrEmpty` (empty containers, or containers of water `amq.E`). Iron tank: `SlotLiquidContainer` (any liquid container). | input (fills the tank) |
| 1 | (116, 56) | nothing from the player (`SlotOutput`) | output |
| player | 3 x 9 at (8, 84); hotbar at (8, 142) | | |

- Text: title = the inventory name centered at y 6; "Inventory" at (8, 72).
- Buttons: none.

#### Solid boiler (`GuiBoilerSolid` + `ContainerBoilerSolid`, `EnumGui.BOILER_SOLID`)

- Texture: `client/textures/gui/gui_boiler_solid.png`. Size 176 x 166.
- Gauges (tank index from `TileBoiler`: water added first = 0, steam second = 1):
  - tank 0 water at (116, 23), w 16, h 47.
  - tank 1 steam at (17, 23), w 16, h 47.
- Indicator: heat, at (40, 25), w 6, h 43, texture (176, 61). Level formula: the heat controller (not read; UNSURE).
- Slots:

| Slot | Position | Accepts | Direction |
|---|---|---|---|
| 0 | (143, 21) | containers of water `amq.E` (`SlotWater`) | input (water) |
| 1 | (143, 56) | nothing from the player (`SlotOutput`) | output |
| 2 | (62, 39) | fuel (`SlotFuel`, `EnumItemType.FUEL`, max 64) | input (fuel) |
| 3 | (89, 20) | fuel | input |
| 4 | (89, 38) | fuel | input |
| 5 | (89, 56) | fuel | input |
| player | 3 x 9 at (8, 84); hotbar at (8, 142) | | |

- Flame: at (62, 34 - burn), texture (176, 59 - burn), size 14 x (burn + 2), shown while `isBurning()`. burn = `getBurnProgressScaled(12)`.
- Text: title `gui.steam.boiler` centered at y 6; "Inventory" at (8, 72).
- Buttons: none.

#### Liquid boiler (`GuiBoilerLiquid` + `ContainerBoilerLiquid`, `EnumGui.BOILER_LIQUID`)

- Texture: `client/textures/gui/gui_boiler_liquid.png`. Size 176 x 166.
- Gauges (tank index: 0 water, 1 steam, 2 fuel):
  - tank 0 water at (116, 23), w 16, h 47.
  - tank 1 steam at (17, 23), w 16, h 47.
  - tank 2 fuel (`BoilerFuelTank`, 16000 mB) at (89, 23), w 16, h 47.
- Indicator: heat, at (40, 25), w 6, h 43, texture (176, 61). Formula UNSURE.
- Slots:

| Slot | Position | Accepts | Direction |
|---|---|---|---|
| 0 | (143, 21) | filled liquid containers (`SlotLiquidContainerFilled`) | input (fills the fuel tank, UNSURE which tank) |
| 1 | (143, 56) | nothing from the player (`SlotOutput`) | output |
| player | 3 x 9 at (8, 84); hotbar at (8, 142) | | |

- Flame: at (62, 50 - burn), texture (176, 59 - burn), size 14 x (burn + 2), shown while `isBurning()`.
- Text: title `gui.steam.boiler` centered at y 6; "Inventory" at (8, 72).
- Buttons: none.

#### Steam engine, low and high (`GuiEngineSteam` + `ContainerEngineSteam`, `EnumGui.ENGINE_STEAM`)

- `TileEngineSteamLow` and `TileEngineSteamHigh` do not override `openGui`, so they open this screen.
- Texture: `client/textures/gui/gui_engine_steam.png`. Size 176 x 166.
- Gauge: tank 0 steam at (71, 23), w 16, h 47.
- Indicator: energy, at (94, 25), w 6, h 43, texture (176, 47).
- Slots: none except the player inventory at (8, 84) and hotbar at (8, 142). The container has no callback inventory.
- Text: title = the block name centered at y 6; `%3.1f MJ` of the current output at (120, 40) (`"%3.1f MJ"` is a literal in the Java); "Inventory" at (8, 72).
- Buttons: none.

#### Steam engine, hobby (`GuiEngineSteamHobby` + `ContainerEngineSteamHobby`, `EnumGui.ENGINE_HOBBY`)

- Texture: `client/textures/gui/gui_engine_hobby.png`. Size 176 x 166.
- Gauges:
  - tank 0 steam at (17, 23), w 16, h 47.
  - tank 1 water (`FilteredTank` 4000 mB, water filter) at (107, 23), w 16, h 47.
- Indicators:
  - heat at (40, 25), w 6, h 43, texture (176, 61). Scale = (heat - 20) x 43 / 480.
  - energy at (94, 25), w 6, h 43, texture (182, 61).
- Slots:

| Slot | Position | Accepts | Direction |
|---|---|---|---|
| 0 | (62, 39) | fuel (`SlotFuel`, max 64) | input (fuel) |
| 1 | (143, 21) | containers of water (`SlotWater`) | input (water) |
| 2 | (143, 56) | nothing from the player (`SlotOutput`) | output |
| player | 3 x 9 at (8, 84); hotbar at (8, 142) | | |

- Flame: at (62, 34 - burn), texture (176, 59 - burn), size 14 x (burn + 2), shown while `isBurning()`.
- Text: title = the block name centered at y 6; `%3.1f MJ` of the current output at (55, 60); "Inventory" at (8, 72).
- Buttons: none.

#### Personal anchor and sentinel (no screen of their own)

- Personal anchor: `TileAnchorPersonal` does not override `openGui`, so it opens `EnumGui.WORLD_ANCHOR` (`GuiWorldAnchor`, section 12 above).
- Sentinel: `TileSentinel` has no `openGui`. It uses the base-class default (UNSURE: not read), and its only interaction is the crowbar pairing (section 11).

## Settled (round 2)

- Cart search, `CartTools.getMinecartOnSide(world, x, y, z, sensitivity, side)`: the target is the block next to (x, y, z) on `side`. `getMinecartsAt` takes the cube of that block shrunk by `sensitivity` on every face (sensitivity is clamped to 0.49) and returns every `EntityMinecart` whose box intersects it. First one wins. So 0.0F = the whole adjacent block, 0.1F = inner 0.8 cube (the loaders and dispensers), 0.2F = inner 0.6 cube (the liquid loader), and the dispensers' 0.0F test matches a cart standing on that block.
- `LiquidManager.processContainers(tank, index, inv, inputSlot, outputSlot, processFilled, processEmpty)`:
  - `processFilled`: a full container in the input slot is emptied into the tank (fills the tank). Used by the liquid loader as `(true, false)`.
  - `processEmpty`: an empty container in the input slot is filled from the tank, and the filled item goes to the output slot. Used by the liquid unloader as `(false, true)`.
  - The item moves one at a time, and the output slot must accept it (same item, room left).
  - Called every 8 ticks by both liquid machines.
- Anchor settings (`RustyRailsConfig.loadAnchorSettings`, `anchors` category):
  - `delete.anchors` default false. Deletes every world anchor and anchor cart on the next world tick (`deleteAnchors`).
  - `refuel` (world): default 12 hours per fuel item, range -1 to 480. -1 disables the fuel requirement (`anchorRefuel`).
  - `personal.refuel`: default 12 hours, same range (`anchorRefuelPersonal`).
  - `fuel.itemID`: default 368 = Ender Pearl (`anchorFuelItemID`). The check is on the item id only; no meta.
  - `interact.with.pipes`: default true (`anchorsCanInteractWithPipes`).
  - `craftable`, `personal.craftable`: default true. `print.locations`: default true.
  - Hours to ticks: 1 hour = 72000 ticks.
- Anchor chunk area (`ChunkManager`):
  - No sentinel paired: `getChunksAround(anchor chunk, 1)`: the 3 x 3 block of chunks centred on the anchor's chunk, 9 chunks.
  - Sentinel paired: `getChunksBetween(anchor chunk, sentinel chunk, max)`: the rectangle of chunks between the two (inclusive). Empty unless the two chunks share an X or a Z coordinate. The result is capped at `max` = `getMaxSentinelChunks()` = min(ticket depth, 9).
- Anchor fuel (`TileAnchorWorld.g`): each tick, `fuelCount` cycles 0 to 9. Fuel drops by 1 tick only when `fuelCount < chunks.size()` (or the list is null). So burn is `chunks / 10` ticks per tick: 9 chunks burns 90% of ticks, 1 chunk burns 10%. A fuel item adds `refuel x 72000` ticks. With refuel -1 the anchor never needs fuel and always holds its ticket (unless powered).
- Cart dispenser delay: `tweaks.blocks.cartdispenser` `delay`, default 0 seconds (`cartDispenserDelay`).
- Tank cart fill rate: `getTankCartFillRate()` returns `minecartTankFillRate`, default 25 per tick. Tank cart capacity: `getTankCartCapacity()` = `minecartTankCapacity`, default 16 (declared default in `RustyRailsConfig`).
- Texture sheet: every gamma, alpha and beta machine block (`BlockMachine`) uses `client/textures/machines.png` (256 x 256; `RustyRailsConstants.MACHINE_TEXTURE_FILE`). The texture indexes in the tables above index this one sheet.
- Redstone list in `isPoweringTo`: `amq.ay` = redstone wire, `amq.bl` = powered repeater, `amq.bk` = unpowered repeater (letters.md). `alr.e(id)` is still UNSURE.
- Letter codes used in this file (letters.md): `up.m` = coal, `amq.E` = water (still), `amq.ay` = redstone wire, `amq.bl` = repeater (on), `amq.bk` = repeater (off).

## Not read yet

- `TileGui` size defaults beyond `GuiContainer` (176 x 166 assumed from the lead's rule; not confirmed in `avf`).
- `se` class identity (taken as the vanilla furnace output slot), `wj` (furnace recipes), `alr.e` (redstone-accept check), `SlotMinecartSingle`.
- Indicator controllers' formulas for the boiler heat indicators and the steam turbine (only the rolling machine, rock crusher and hobby heat formulas are known).
- Steam oven tank fluid and capacity; water tank capacity; turbine output format string (lang file).
- `TileMachineBase` default `openGui` (what the sentinel does on right-click).
- Gamma texture indexes beyond the table values (no per-face overrides outside the classes read).
- `ChunkManager`: the anchor ticket's max chunk list depth semantics (`getMaxChunkListDepth`).
- `EffectManager.chunkLoaderEffect` (client effect only).

## 12. Round 3: facts read for `loader.rs`

Read in the Java this round (source in brackets):
- Tank cart capacity: `RustyRailsConfig.minecartTankCapacity` = 16 (`RustyRailsConfig` line 67), and `getTankCartCapacity` returns it times 1000 = 16000 mB (line 701). Replaces the "16" in the settled section.
- Tank cart fill rate, and the liquid loader's and unloader's pull and push rates: unchanged (settled section).
- Energy cart block: `EntityCartEnergy#getIC2Item` (220-229) picks `batBox`, `mfeUnit` or `mfsUnit` by tier `a`. `#getTransferLimit` (249-251) = `TRANSFER_RATE[a]`.
- Gift cart block: `EntityCartGift#getBlock` (120-122) = `amq.bY`. Its texture is index 186 on `rustyrails.png` (`SubRenderCartGift` line 14).
- Anchor cart block: `EntityCartAnchor#getBlock` (263-265) = the machine alpha block; `#getBlockTextureOnSide` (273-275) gives 169 for top and bottom while no ticket, else 185; sides 201.
- Renderers: `RenderCart#renderBlockInCart` (152-159) and `#renderFakeBlockInCart` (161-174). Maintenance carts bind `rustyrails.png` (`SubRenderCartMaintance#render`, 29), not the terrain sheet.
- The loaders' "cart empty (`k_()` == 0)" is read as a cart with no inventory slots, the same as the carts table (`k_` 0 = no slots). Settled as the reading for `loader.rs`.

Choices `loader.rs` makes where the notes are thin:
1. Filters match by item id only (`extra` ignored). A filter's count is its phantom count; its `most` is the item's stack size, used by Excess.
2. Transfer, Stock and Excess try the filters in order and take the first that is due and can move; a failed move goes on to the next filter. Excess then moves one item no filter names.
3. The loader takes from its own buffer before the adjacent chests. The unloader gives to the adjacent chests before its buffer, and then flushes the buffer.
4. A cart leaving the side sets the redstone out to off.
5. The energy loader and unloader move `draw = min(usage, buffer or cart)` and give `draw / usage * injection`, clamped to room.
6. The liquid loader's `waitForReset` (cart full) retracts the arm even when the cart needs it extended.
7. The cart dispenser picks up the cart in front at any time; spawning waits for `time > delay`, and only a placement resets `time`.
8. The train dispenser moves its pattern step on only when the engine reports `placed(true)`. A failed placement puts the item back.
9. No sound is in the notes for any of these machines, so `Out` has none.

Not done: charging and discharging the item slots of the energy machines (slots 0 and 1). The stored EU of an electric item is item NBT, not a `Pile`, so the engine must do it. The `lit` state: none of these machines has one in the notes.
