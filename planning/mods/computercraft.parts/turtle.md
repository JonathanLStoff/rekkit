# Turtle: command queue, movement, tool use, inventory, fuel, state

Source: `dan200.turtle.shared.TileEntityTurtle` (2260 lines, all read), `dan200.turtle.shared.TurtleAPI` (all read; the `dan200.turtle.api.TurtleAPI` file is only `registerUpgrade`, which looks up `dan200.CCTurtle` by reflection).
Minecraft calls are obfuscated; where the meaning is not proven by the code around them they are marked UNSURE.

## Constants and tables

- Animation length `s_commandTime` = 8 ticks. Every animated command lasts exactly 8 ticks (`TileEntityTurtle#updateAnimation`, progress 0..7, ends at progress >= 8).
- Inventory: 16 slots (`k_()` returns 16). Slot max count `c()` = 64. `TileEntityTurtle#getSlotSpaceRemaining`: empty slot = 64; otherwise min(item max stack size, 64) - count.
- Command queue cap: `issueCommand` returns -1 when the queue size is > 100 (so 101 queued commands are accepted, the 102nd is refused).
- Command ids returned to Lua: `commandsIssued` counter, starting at 1 and increasing for each accepted command (`TileEntityTurtle#issueCommand`).
- Facing values: dir 2,3,4,5 are the horizontal facings; 0 = down, 1 = up (ForgeDirection order, implied by `oppositeSide` = [1,0,3,2,5,4] and `remapSide` = [0,1,2,3,5,4]; the offset tables `r.b/r.c/r.d` are UNSURE in values).
- `oppositeSide` = [1,0,3,2,5,4] (`TileEntityTurtle#getOppositeDir`).
- Initial facing (ClientState ctor): dir 3. Constructor with start dir calls `setDir`.
- `setDir(dir)`: rot = 180 for dir 2, 0 for dir 3, 90 for dir 4, 270 otherwise (`TileEntityTurtle#setDir`).
- Turtle block is `CCTurtle.Blocks.turtle` (`TileEntityTurtle#getBlock`). If RedPower is installed, `getTurtleClass` returns `dan200.turtle.shared.RedPowerTileEntityTurtle` (a subclass); otherwise `TileEntityTurtle`.
- Computer helper: type string "turtle", args 39 and 13 (UNSURE what they are) (`TileEntityTurtle` ctor).
- `getType()` returns "turtle" through the computer helper.
- Peripheral sides: left upgrade's peripheral is on side 4, right upgrade's on side 5 (`TileEntityTurtle#updatePeripheralUpgrades`).

## Lua API: `turtle` (TurtleAPI#getMethodNames, index order)

Methods, in order: forward, back, up, down, turnLeft, turnRight, dig, digUp, digDown, place, placeUp, placeDown, drop, select, getItemCount, getItemSpace, detect, detectUp, detectDown, compare, compareUp, compareDown, attack, attackUp, attackDown, dropUp, dropDown, suck, suckUp, suckDown, getFuelLevel, refuel, compareTo, transferTo.

Every queued method returns `{commandId}` immediately. The result arrives later as event `turtle_response` with (commandId, success) (TurtleAPI#commandProcessed; only while the API is running).

Immediate (not queued): getItemCount, getItemSpace, getFuelLevel.

Method -> command number (TurtleAPI#callMethod):
- forward 1, back 2, up 3, down 4, turnLeft 5, turnRight 6.
- dig 7, digUp 8, digDown 9.
- place 10, placeUp 11, placeDown 12.
- drop: with count N (0..64) -> 29+N (drops from the facing side); no count -> 13 (drop all, 64).
- select(slot): slot 1..9 -> 14+(slot-1); slot 10..16 -> 94+(slot-10).
- detect 23 (forward), 24 (up), 25 (down).
- compare 26 (forward), 27 (up), 28 (down).
- attack 150 (forward), 151 (up), 152 (down).
- dropUp: with count N -> 155+N; no count -> 153. dropDown: with count N -> 250+N; no count -> 154.
- suck 147 (forward), 148 (up), 149 (down).
- refuel: with count N -> 320+N; no count -> 384 (= 64).
- compareTo(slot) -> 120+(slot-1).
- transferTo(slot[, count]) -> 385+(slot-1), with the arguments passed on.

Argument errors (TurtleAPI, thrown as Lua errors):
- Missing or non-number slot: "Expected number".
- Slot outside 1..16: "Slot number N out of range" (N = the given number).
- Count outside 0..64: "Item count N out of range". Count missing = no count (see above).
- Note: `parseCount` checks `arguments[0]` for the number type but reads `arguments[index]`; for transferTo the count is checked only when arguments.length >= 2. Behaviour as written.
- `getItemCount(slot)` -> `{count of slot}`; `getItemSpace(slot)` -> `{space remaining}` (TileEntityTurtle#getSlotItemCount / getSlotSpaceRemaining).
- `getFuelLevel()` -> `{fuelLevel}` when turtles need fuel (config), otherwise `{"unlimited"}`.

## Queue processing

- `TileEntityTurtle#g` (tick) runs when not moved and not destroyed: updates peripherals and computer, then `updateCommands` (server only), then `updateAnimation`.
- `TileEntityTurtle#updateCommands`: runs only when animation == -1. Takes one command per tick from the queue head.
- A command that starts no animation finishes in its own tick; the next command starts on the next tick.
- Each command's callback id (commandsIssued at issue time) gives a `turtle_response`; restored commands (after load) have id -1 and send no event.

Tick cost per command (animation started only on success unless stated):
- forward/back/up/down: 8 ticks on success; on failure 0 (a move that fails is instant).
- turnLeft/turnRight: 8 ticks, always (no success check).
- dig/digUp/digDown: 8 ticks on success (animation 3 = dig).
- attack/attackUp/attackDown: 8 ticks on success (animation 3).
- place/placeUp/placeDown: 8 ticks on success (animation 4 = wait).
- drop/dropUp/dropDown/drop(N): 8 ticks on success (wait).
- suck/suckUp/suckDown: 8 ticks on success (wait).
- refuel: 8 ticks on success (wait).
- transferTo: 8 ticks on success (wait).
- detect*, compare*, compareTo, select: 0 extra ticks (no animation), success is the boolean result.
- Animation 666 (custom command handler, `issueCommand(ITurtleCommandHandler)`): 8 ticks on success (wait); the handler's `handleCommand(turtle)` return value is success.
- Unknown command number: no action, success false.

Animation types (TileEntityTurtle#updateAnimation, `TurtleAnimation`): 0 Move, 1 TurnLeft, 2 TurnRight, 3 Dig, 4 Wait.
- Move: offset goes up 1/8 per tick; the turtle's own block-box entities are pushed each tick by (1/8 + 0.1) in `offsetDir`.
- TurnLeft: rot -= 90/8 per tick. TurnRight: rot += 90/8 per tick. rot wraps at 360.
- Dig: toolRot = 45 * sin(((progress+1)/8) * pi) per tick.
- Wait: nothing (progress only).

Turn (command 5 and 6, `TileEntityTurtle#updateCommands`):
- Left: facing 2->4, 3->5, 4->3, 5->2. Right: 2->5, 3->4, 4->2, 5->3.
- Block update of the turtle (`world.f`) and `refreshInput` (redstone) run on each turn. Turn always succeeds.

## Moving (TileEntityTurtle#move)

Target = position + offset of the direction (forward uses facing; back uses opposite facing; up/down use 1/0).
1. Height: target y must satisfy y > 0 and y < worldHeight - 1 (`canPlaceInBlock`). World height from `k.O()` (UNSURE, probably 256). Else fail.
2. Target block id: if not 0 and not in the excluded set {E, D, G, F, au, aV} (Block fields; UNSURE what they are; E/D/G/F likely the four water/lava blocks), it must be replaceable (`isBlockReplaceable`), else fail. Excluded ids always pass.
3. Turtle block bounding box at the target (`m_block.e`, UNSURE name) must have no entity collision (`k.b(aabb)` UNSURE: checkNoEntityCollision). Else fail (entities in the target cell block the move; they are not pushed out).
4. `consumeFuel(1)`: fail if no fuel. Fuel is spent BEFORE the placement check; if the placement fails later, the fuel stays spent.
5. Place a turtle block at target with metadata = ((facing - 2) & 3) << 2 (the facing, not the move direction).
6. If the new tile is a turtle: old block removed, state transferred (inventory, computer, client state, upgrades, peripherals, command queue), new turtle starts animation 0 (move), old turtle's `m_moved` = true. Success.
7. If not a turtle (placement failed): new block removed; fail.
- Moving entities: pushing happens only in the move animation, to entities inside the turtle's box.
- No explicit unloaded-chunk check in this class; world calls only (UNSURE whether unloaded chunks load).

## Digging and attacking (TileEntityTurtle#useTool)

- dig(dir)/attack(dir) call useTool(verb, dir): left upgrade first if its type is Tool and `useTool(turtle, Left, verb, dir)` returns true; if not, the right upgrade under the same rule.
- No upgrade or no success -> command fails. Non-tool upgrades (crafting, modem, peripheral) never act here.
- Allowed blocks and damage are in the tool upgrade (see turtle_items.md).

## Placing (TileEntityTurtle#place, useStack, tryPlaceOnEntity, tryPlaceOnBlock)

- place(dir, args): item = selected slot. Empty slot -> fail. `useStack(item, dir, place=true, args)`.
- On success: if the stack count is 0 afterwards, the slot is cleared (`d()` = mark dirty).
- useStack(place=true) order:
  1. Entity in reach: `tryPlaceOnEntity` with ray from turtle along dir, length 1.0 (`rayTraceEntities`, box grows by 0.5). Hit: item's entity interaction (`hitEntity.a(turtPlayer)`); if the entity is type `md` (UNSURE what), `oldStackItem.a(stack, md)`. Success if the stack changed.
  2. Block in front (position = turtle + dir), side = opposite of dir.
  3. For dir 0 or 1 (down/up): the cell beyond front (faceY +/- dirY) with the side, then the opposite side.
  4. For horizontal dirs: (1) cell two ahead (faceX + dirX) with the side; (2) cell below front (faceY - 1) with side 1; (3) the turtle's own cell (faceX - dirX) with the opposite side.
- tryPlaceOnBlock: the clicked cell must be inside y range (canPlaceInBlock) and be a non-air, non-replaceable block not in {aV, bx, aa, ab, E, D, G, F} (UNSURE names). So placing requires a SOLID block next to the target spot; the new block goes beside it.
- The fake player stands at clicked cell minus dir; hit vector (0.5 - dir*0.5 per axis); facing from `createTurtlePlayer` (yaw 90/-90/0/180/270 per dir, UNSURE exact yaw mapping beyond the table in the code).
- Item use: `onItemUseFirst`, then `onItemUse`. For items of types td, sy, vt, ta (UNSURE names: probably bucket, seeds-like, etc.), `onItemRightClick` result is loaded back.
- Sign text (only if item is type `vk` (sign) and placeArgs[0] is a String and the stack changed): split on "\n". If split length <= 2 the text starts at line 1, else at line 0. Each line cut to 15 characters. Max 4 lines. Written to the sign tile at (clicked - dir). Sign updates sent (`d()`, `o()`).
- Stack change after placing (count, item, damage) counts as success.
- Leftover from the fake player's inventory (`unloadInventory`) goes back to the turtle's stack.

## Attacking an entity (tryPlaceOnEntity with place=false)

- Not reached through Lua attack (Lua attack uses tool upgrades). Only through `attackWithItemStack` (API).
- Damage = item's damage vs entity (UNSURE name `stack.a(entity)`). If damage > 0: with multiplier > 0, damage = max((int)(damage*mult), 1), else 0.
- Hit with player damage source (`lh.a(turtPlayer)`, UNSURE = DamageSource.causePlayerDamage).
- Drops from entities go into the turtle (`setEntityDropConsumer`): stored, else dropped behind the turtle (opposite of facing).

## Drops and item entities

- dropStackAsEntity(stack, dir): item spawned at centre + dir*0.45 (no offset when dir < 0, used on destroy). Velocity: x = xOff*0.35 + rand*0.2 - 0.1; y = yOff*0.55 + ...; z = zOff*0.35 + ...; pickup delay 30 ticks (`entityitem.b = 30`). Plays "random.pop" 0.2 volume, pitch ((rand - rand)*0.7 + 1) * 2 when dir >= 0.
- drop(dir, count): takes up to `count` from the SELECTED slot only (`takePartialItemStack(count)`). Then `dropItemStack(stack, dir)`.
- dropItemStack(stack, dir): if there is an adjacent inventory on that side (`getAdjacentInventory`), store into it:
  - sided inventory (ISidedInventory): range from the side's start and size (side = opposite of dir); if the inventory is a furnace (`anr`) and start == 2, start becomes 0 (UNSURE meaning).
  - other inventory: slots 0..size-1.
  - not stored -> false (stack not dropped).
  - no inventory -> dropped as entity, returns true.
- dropQuantity: if dropItemStack fails, the stack goes back into the turtle; returns true only if the amount changed.
- dropAll(dir) = drop(dir, 64). Count 0 -> success immediately.
- getAdjacentInventory(dir): tile entity at the cell that is an inventory. A chest block with a neighbour chest of the same block id gives a combined inventory named "Large chest" (checked in -x, +x, -z, +z order). Otherwise an inventory entity (minecart chest etc.) found by ray (start 0.48 out, length 1.02).

## Suck (TileEntityTurtle#suck)

- If an inventory is adjacent: sided -> takePartialItemStack(64, inv, start, range, any slot); unsided -> slots 0..size-1, up to 64 items from the first non-empty slot.
- Stack stored in the turtle; if not stored, dropped on the facing side (dir) back out. Success if any item moved.
- Else, item entities in the target cell (bounding box of block y at the target, UNSURE name) that are alive and not in the air check: take the first item entity with count != 0:
  - copy the whole stack; store it (else drop it behind the turtle, opposite of facing).
  - kill the item entity (`x()`).
  - play "random.pop" (0.2, same pitch formula) and `CCTurtle.playItemSuckEffect`.
  - success. Whole stack taken (no partial).
- Empty item entity (count 0): killed, search continues.
- Else fail.

## Detect and compare

- detect(dir): false if out of y range; target block id 0 or in {E, D, G, F, au, aV} -> false; replaceable -> false; else true.
- compare(dir): if the selected slot is empty or count 0 -> returns `!detect(dir)`.
  - Else the selected item must be an ItemBlock (type `vq`); its block id = item id; if the item has subtypes (`l()`), its metadata = `item.a(damage)`; otherwise compare-metadata = -1 (any).
  - Returns true when the target block id equals the item's block id and (metadata = -1 or metadata = target metadata).
  - Selected item not an ItemBlock -> false.
- compareToSlot(slot): selected empty -> true if target empty. Else target same item id and (selected not damageable (`g()` UNSURE) or same damage).

## Select

- select sets selectedSlot = slot-1 for lua slots 1..16. No animation.

## Fuel

- Config: `CCTurtle.turtlesNeedFuel`. If false, consumeFuel always succeeds (any fuel >= 0). Fuel check runs only when fuel >= 0.
- consumeFuel(n): if fuelLevel - n >= 0, subtract and succeed; else fail.
- Each successful move spends 1 (move, step 2 above). Turns, digs, places, etc. spend nothing.
- refuelWithItemStack(stack):
  - fuelPerItem = furnace burn time of the item (`anr.a(stack)`, UNSURE name, ticks) * 5 / 100 (integer).
  - gives fuelPerItem * count; no cap on fuelLevel.
  - container item (`getContainerItemStack`, e.g. bucket): the container returned with the same count is stored (else dropped behind the turtle).
  - returns fuelPerItem > 0.
- refuel(limit): takes up to `limit` (0..64) from the SELECTED slot; if refuelWithItemStack fails, the stack goes back and the command fails. Success starts the wait animation.
- Legacy NBT: `subType` present -> left upgrade id 5 if bit 1, right upgrade id 1 if bit 2; fuel set to 80 (server only).
- fuelLevel starts at 0 for a new turtle (State).

## Inventory

- Lua `select`: any slot. `getItemCount` / `getItemSpace` read any slot.
- `storeItemStack(stack)`: `InventoryUtils.storeItemStack(stack, turtle, 0, 16, selectedSlot)` (starts search at selected slot). Empty stack = true.
- transferToSlot(slot, count): if slot != selected and count != 0: take up to count from the selected slot and store into `slot` only (range 1). Not stored -> the rest goes back to the turtle (success only if some moved). Slot == selected or count 0 -> success immediately (no move).
- takePartialItemStack(count): up to count from the selected slot.

## Breaking, saved data

- destroy(): if not moved and not already destroyed: computer destroyed, and (server) all 16 inventory stacks dropped as entities at the block centre (dir -1: no offset, no sound). Label/fuel/upgrades are NOT dropped here (see turtle_items.md for the item NBT).
- Grave logic (client only): a turtle placed or moved in the same place within 1 second of a broken one reuses its client state (`TurtleGrave`, 1000 ms).

NBT written (`TileEntityTurtle#b`):
- "Items": list of entries {Slot (byte), item}, for non-empty slots only.
- Server only: "command{n}" (type, int) and "commandArgs{n}" (args tag, via toNBT); "commandsIssued", "selectedSlot", "fuelLevel".
- "leftUpgrade" / "rightUpgrade" = upgrade id, when present; "leftPeripheralTag" / "rightPeripheralTag" = peripheral data when present.
- Client state: "dir", "offsetDir", "animation", "animationProgress", "rot", "lastRot", "offset", "lastOffset", "toolRot", "lastToolRot".
- Computer helper data via `writeToNBT`.

NBT read (`TileEntityTurtle#a`): same keys; slots read as `Slot & 255`; command queue rebuilt with id -1.

Args tag (toNBT / toObject): keys "arg0".. ; types: null -> string "null"; boolean; string; int; double; float. Read back: byte 1 = boolean, 8 = string ("null" becomes null), 3 = int, 6 = double, 5 = float.

## Redstone

- Output (`getPowerOutput`, `getBundledPowerOutput`): side is remapped by `remapSide` (sides 4 and 5 swap). If a peripheral upgrade is on that side (4 = left, 5 = right), output is off (0/false). Else computer's output.
- Input (`setPowerInput`, `setBundledPowerInput`): same remap; a peripheral side gets false / 0; otherwise computer's input.
- `setPeripheral(side, p)`: ignored on a peripheral-upgrade side.

## Network / client

- Animation packet type 50: sent by the server for each animation except Wait (animation 4). Ints: x, y, z, animation, dir, offsetDir. The client starts that animation and sets ready = true.
- Upgrade packet type 52: sent on any upgrade change. Ints: x, y, z, leftUpgradeId, rightUpgradeId. Client sets upgrades and ready = true.
- Packet 5 from a client: server sends current animation and upgrades to that player.
- Holiday effect: when `ComputerCraftProxyCommon.getHoliday() == 1` and animation 0 at progress 4 on the client, hearts ("heart") spawn at the turtle's visual position.

## Upgrade side helpers

- `getUpgrade(Left/Right)`, `setLeftUpgrade`, `setRightUpgrade`, `setUpgrades(left, right)`: each updates peripherals and sends the upgrade packet.
- `updatePeripheralUpgrades`: when the upgrade type is Peripheral, creates `createPeripheral(turtle, side)` once; clears when the upgrade is removed. (Note: the right side clear checks `leftPeripheral` in the else branch; behaviour as written.)

## Not read

- `TurtleAPI` error messages for upgrades beyond those above: none exist.
- `TurtleAPI.registerUpgrade`: reflection on `dan200.CCTurtle.registerTurtleUpgrade`; message "ComputerCraftAPI: CCTurtle not found." / "... method NAME not found." (printed only).

## UNSURE

- Obfuscated Minecraft calls: block fields E, D, G, F, au, aV, bx, aa, ab; methods `k.O()`, `k.b(aabb)`, `m_block.e(...)`, `anr.a(stack)`, `getContainerItemStack`, `stack.a(entity)`, `isItemStackDamageable (g())`, `stack.d()`, and the `r.b/c/d` offset tables (values).
- Meaning of the names `s_commandTime` 8 and the NetworkedComputerHelper args 39, 13.
- Exact yaw values for `createTurtlePlayer` beyond the code table (code table is given above).
- Class names td, sy, vt, ta, vk, md, vq, anr, la, px, lh (UNSURE which Minecraft class each is).
