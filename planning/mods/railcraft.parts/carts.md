# Railcraft carts: notes for the Rust port

Source: `assets/decompiled/railcraft/railcraft/` (Minecraft 1.4.7). Class names are the decompiled names; Minecraft's obfuscated names are given once as the vanilla thing (`py` = EntityMinecart, `lq` = Entity, `qx` = EntityPlayer, `yc` = World, `ur` = ItemStack, `bq` = NBTTagCompound).

## 1. What the mod changes for all carts

Source: `common/carts/MinecartHooks.java`, `CartUtils.java`, `CartConstants.java`, `common/api/carts/CartBase.java`.

- **Base class.** Every Railcraft cart extends `CartBase` (`api/carts/CartBase.java:6`), which extends vanilla `py`. `CartBase` only adds a per-cart `trainSpeed` (default `1.2F`, `CartBase.java:7`).
- **Speed.** `CartBase#getCartMaxSpeed` returns `1.2F` (`CartBase.java:23-25`). `CartBase#getMaxSpeedRail` returns `min(getCartMaxSpeed(), trainSpeed)` (`CartBase.java:18-20`). The link logic sets `trainSpeed` (see part 2).
- **Rail speed clamp.** `EntityCartBasic#moveMinecartOnRail` (`EntityCartBasic.java:26-51`) reads the rail block's `getRailMaxSpeed`, takes `min(railMaxSpeed, getMaxSpeedRail())`, and clamps the cart's X and Z velocity to that value each tick.
- **Max-speed overrides.** `MaintanceCartBase#getCartMaxSpeed` returns `0.1F` (`MaintanceCartBase.java:120-122`). `EntityCartFurnace#getCartMaxSpeed` returns `0.39F` (`EntityCartFurnace.java:93-95`).
- **Per-tick hook (`MinecartHooks#onMinecartUpdate`, lines 174-224).** Runs on every cart update, on the host:
  1. Reads the block under the cart. If it is a rail (`alr.e(id)`): sets the fall distance `cart.S = 0`; if `Launched > 1` the cart lands.
  2. `Launched == 1` becomes `2` and the cart may use rails again (`setCanUseRail(true)`).
  3. `Launched > 1` and the cart is on ground (or `cart.a(agi.q)`, UNSURE which material test) lands.
  4. Entity-data timers count down by one each tick: `MountPrevention` (min 0), `elevator`.
  5. Flag `explode` set: `CartUtils.explodeCart` runs.
  6. Flag `HighSpeed` set: if speed is below `0.39F` the flag clears; otherwise, if the track under the cart is not high-speed capable (`TrackSpeed.isTrackHighSpeedCapable`), the cart explodes.
  7. Clamps `w`, `x`, `y` (vanilla motion X, Y, Z) to `±9.5`, keeping the sign.
- **Landing (`MinecartHooks#land`, lines 166-171).** Clears `Launched` to `0`, resets the air max speeds to vanilla defaults (`py.defaultMaxSpeedAirLateral`, `py.defaultMaxSpeedAirVertical`), and resets air drag to `py.defaultDragAir`.
- **Explosion (`CartUtils#explodeCart`, lines 7-21).** Clears `HighSpeed` and zeroes `w` and `y`. On the host: ejects the rider (`cart.n`, the riding entity), creates an explosion of power `3.0F` at the cart (`cart.p.a(...)`, flags `true, true`: UNSURE which flags are fire and block damage), then 50% chance drops the inventory (`cart.x()`).
- **Priming.** `MinecartHooks#primeToExplode` sets the entity-data flag `explode = true` (lines 282-284). The next update explodes the cart (a fuse-less explosion).
- **High-speed collision (`MinecartHooks#testHighSpeedCollision`, lines 253-280).** A cart with `HighSpeed` set primes to explode when it hits anything that is not its own link or rider, unless it hits a cart that is also `HighSpeed` moving the same way. Hitting a cart that is not high speed, or moving the opposite way, primes the explosion. Hitting a non-cart always primes it.
- **Crowding.** On a collision, with chance 0.1% (`nextFloat() < 0.001F`), if more than 5 carts are at the same tile (`CartTools.getMinecartsAt`, sensitivity 0), the cart primes to explode (`MinecartHooks.java:244-248`).
- **Collision with mobs and carts (`MinecartHooks#onEntityCollision`, lines 47-134).** Runs on the host only, and skips the cart's own linked carts and its rider.
  - **Mounting.** A living mob that is not a player, is not a boss-class entity (`other instanceof pi`, UNSURE which class), and hits a moving cart (speed² > 0.001) with no rider and no `MountPrevention` mounts the cart. Lines 56-67.
  - **Spring.** Optimal spacing `OPTIMAL_DISTANCE = 1.28`. If the gap is smaller (`depth < 0`), a push force `spring * depth * unit` is applied, `spring = 0.2` (`COEF_SPRING`) or `0.5` for a player.
  - **Restitution.** For non-players, an impulse `-(1 + 0.2) * dot * 0.5` is added (`COEF_RESTITUTION = 0.2`).
  - **Cart against cart.** Both carts get the force, `±`, unless a cart is locked down or is powered and the other is not.
  - **Cart against mob.** A damping term `0.4 * dot` (`COEF_DAMPING`) is applied to both; the mob is pushed only if it is not a player.
  - **Elevator.** A mob in an elevator block (`RailcraftBlocks.getBlockElevator()`) is lifted to the cart's top (`other.d(...)`, `other.E = true`).
- **Collision box.** Constants `CART_LENGTH = 1.22F`, `CART_WIDTH = 0.98F`, `COLLISION_EXPANSION = 0.2F` (`MinecartHooks.java:29-31`). `getMinecartCollisionBox(cart)` (lines 146-148) calls the private `getMinecartCollisionBox(cart, expand)` (150-156): `diff = (1.22 - 0.98) / 2 + expand` (= 0.32 with the default 0.2), and the box is the cart's box grown by `diff * |cos yaw|` on X, `expand` on Y, and `diff * |sin yaw|` on Z (`cart.D.b(x, expand, z)`; the grow-both-sides meaning of `b` is the vanilla AABB expand, assumed). `getCollisionBox(cart, other)` (136-144): an item entity gets its own box when config `doCartsCollideWithItems` is on; a player gets its box when `other.M()` (name UNSURE) is true; anything else gets null. `getBoundingBox(cart)` (158-164): the cart's own box when config `areCartsSolid` is on, else null.
- **Drag.** `MinecartHooks.DRAG_FACTOR_GROUND = 0.5F` and `DRAG_FACTOR_AIR = 0.99999F` (lines 21-22) are never read in `railcraft/`: a search for `DRAG_FACTOR` finds only their declarations, so they are unused. `CartConstants.STANDARD_DRAG = 0.991999979...` (`CartConstants.java:4`) is the value that most carts repeat as a literal in `getDrag`.
  - `EntityCartBasic#getDrag` = `0.991999979` if the config `adjustBasicCartDrag()` is on, else vanilla (`EntityCartBasic.java:22-24`).
  - `MaintanceCartBase#getDrag` = `0.9` (`MaintanceCartBase.java:115-117`).
  - `EntityCartFurnace` uses `DRAG_FACTOR = 0.99` and `PUSH_FACTOR = 0.1` (`EntityCartFurnace.java:12-13`).
  - Chest, Energy, TNT, Anchor, Work, Tank: `getDrag` = `0.991999979` (`EntityCartChest.java:42-44`, `EntityCartEnergy.java:88-90`, `EntityCartTNT.java:131-133`, `EntityCartAnchor.java:246-248`, `EntityCartWork.java:40-42`, `EntityCartTank.java:217-219`). Furnace `getDrag` = `0.99` (`EntityCartFurnace.java:88-90`). Gift and Pumpkin inherit TNT's `0.991999979`.
- **Vanilla carts replaced** (`common/modules/ModuleCore.java:108-128`). The three vanilla minecart items (fields `up.az` minecart, `up.aN` chest minecart, `up.aO` furnace minecart) have their item slots cleared (`up.e[id] = null`). Three `ItemCartVanilla` items replace them (basic, chest, and the furnace cart as `EnumCart.FURNACE`), with item ids = vanilla id minus `itemIdOffset`, registered with `GameRegistry.registerItem` under `EnumCart.*.getItemTag()`. The vanilla entity class `py` is removed from the Forge minecart registry for ids 0, 1 and 2 (`MinecartRegistry.removeMinecart(py.class, n)`), and `EntityCartBasic`, `EntityCartChest` (id 1) and `EntityCartFurnace` (id 2) are registered for the new items. The other Railcraft carts are registered with `MiscTools.registerMinecart(mod, class, tag, id)` (for example `ModuleCore.java:126-128`, `ModuleExtras.java:29`) and their items with `MinecartRegistry.registerMinecart(class, stack)`. `ItemCartVanilla` draws from `/gui/items.png` (`ItemCartVanilla.java:10-12`).
- **Off the rails.** A cart is held to the rail only while `alr.e(id)`: on a rail block the fall distance is reset (above). Anything that happens off the rails (vanilla fall, `Launched` state): see point 3 above. Full off-rail behaviour is UNSURE.
- **Stacking.** Carts collide with each other through the spring above. Stacking one cart on another is not handled in these classes: UNSURE.
- **Interaction (`MinecartHooks#onMinecartInteract`, lines 287-320).** On a right-click:
  - The first player to touch a cart with owner `[Railcraft]` or empty becomes its owner (`CartTools.setCartOwner`).
  - The interaction is cancelled if the player is more than 5 blocks away (`MAX_INTERACT_DIST_SQ = 25`), unless the cart is a tunnel bore.
  - Cancelled if the cart is locked down.
  - For a rideable cart: cancelled if it already has a rider (other than this player), or the player is riding something else, or the player is sneaking (`player.g_()`, UNSURE name).
  - Otherwise the event passes to `player.n(cart)` (UNSURE: probably the vanilla pick-up/use test).
- **Interaction with the crowbar (`LinkageHandler#onMinecartInteract`).** A player holding an `IToolCrowbar` cancels the interaction, so the crowbar does not ride or open the cart (`LinkageHandler.java:261-266`).

## 2. Linking, distance and trains

Source: `common/carts/LinkageManager.java`, `LinkageHandler.java`, `Train.java`, `common/api/carts/ILinkableCart.java`, `ILinkageManager.java`.

### Data stored per cart (entity data)

| Key | Meaning |
|---|---|
| `rcLinkAHigh`, `rcLinkALow` | UUID of link A (two longs) |
| `rcLinkBHigh`, `rcLinkBLow` | UUID of link B (two longs) |
| `rcTrainHigh`, `rcTrainLow` | UUID of the train |
| `linkA_timer`, `linkB_timer` | Counter of ticks in a foreign dimension (short) |

Source: `LinkageManager.java:14-19`, `LinkageHandler.java:14-15`. Each cart has a UUID (`LinkageManager.getLinkageId`). The manager holds carts in a weak map (`LinkageManager.java:12`). Each cart has up to two links: A and B.

### Distances

| Constant | Value | Where |
|---|---|---|
| `LINKAGE_DISTANCE` | 1.25 per end | `ILinkageManager.java:4` |
| `OPTIMAL_DISTANCE` | 0.78 per end | `ILinkageManager.java:5` |
| `MAX_DISTANCE` | 8.0 (break) | `LinkageHandler.java:17` |
| `STIFFNESS` | 0.7 | `LinkageHandler.java:18` |
| `DAMPING` | 0.4 | `LinkageHandler.java:20` |
| `HS_STIFFNESS` | 0.7 (code uses 0.7 for both cases) | `LinkageHandler.java:19`, `:89` |
| `HS_DAMPING` | 0.3 (used when `HighSpeed` is set) | `LinkageHandler.java:21`, `:107` |
| `FORCE_LIMITER` | 6.0 (each component clamped to ±6) | `LinkageHandler.java:22`, `:201-203` |
| `LINK_DRAG` | 0.9 (usage UNSURE) | `LinkageHandler.java:16` |

- **Link reach (`LinkageManager#getLinkageDistanceSq`, lines 46-61).** Sum of each cart's `getLinkageDistance` (default `1.25`, or `ILinkableCart` override) gives the reach, squared. Default reach: `2 * 1.25 = 2.5` blocks.
- **Optimal distance (`LinkageHandler#getOptimalDistance`, lines 36-51).** Sum of each cart's `getOptimalDistance` (default `0.78`). Default: `1.56` blocks.

### Linking (`LinkageManager#createLink`, lines 94-110)

`createLink(cart1, cart2)` runs when `canLinkCarts` is true. It then sets link on both carts and calls `onLinkCreated` on any `ILinkableCart`.

`canLinkCarts` (lines 63-91) returns false if any of the following holds:
1. Either cart is null, or they are the same cart.
2. An `ILinkableCart` says `!isLinkable()` or `!canLinkWithCart(other)`, on either side.
3. The carts are already linked (`areLinked`).
4. Distance squared is greater than the reach squared.
5. Either cart has no free slot. `hasFreeLink` (lines 112-114) is true when link A is empty, or link B exists and is empty.

`areLinked` (lines 198-220) is true only if each cart holds the other's UUID in A or B.

### Crowbar

Item: `common/items/ItemCrowbar.java:7-81` (a tool, icon 8, name `rc.tool.crowbar`, texture `/railcraft/client/textures/railcraft.png`, use duration 72000 ticks at `c_`, lines 20-22). It implements `IToolCrowbar`, `IBoxable`, `IToolWrench`. Its durability and stack size come from the superclass (UNSURE: not read).

The clicks are handled by `CrowbarHandler.onEntityInteract` (`common/items/CrowbarHandler.java:30-99`), on the host only and only if module TRAIN is loaded. Every entity click swings the arm first. The vanilla interaction is cancelled only when a crowbar action was used.

| Click | Test | Effect | Durability | Chat message (plain English, not translated) |
|---|---|---|---|---|
| Sneak, on a cart (link) | `canLink` = `player.ah()` (sneaking), `ItemCrowbar.java:61-63` | Cart not linkable (`ILinkableCart.isLinkable` false) is ignored. First cart goes into `linkMap` for that player. Second cart: if the two are linked, `breakLink`; else `createLink(entity, last)` | 1 (`onLink`, `ItemCrowbar.java:65-69`), only when used | `Link Started`; `Link Broken`; `Link Created`; `Link Failed` |
| Click, not sneaking, on a cart (boost) | `canBoost` = not sneaking, `ItemCrowbar.java:72-74` | `player.j(1.0F)` (method name UNSURE). A tunnel bore is not pushed. An `IDirectionalCart` (locomotive) is reversed (`reverse()`). Other carts get `w` (X speed) `-= 0.07` if the cart is west of the player, else `+= 0.07`, and `y` (Z speed) `-= 0.07` if the cart is north of the player, else `+= 0.07` (`CrowbarHandler.java:71-89`) | 3 (`onBoost`, `ItemCrowbar.java:76-80`) | none |

Other crowbar uses (blocks, not carts): `onWhack` (1 durability), `wrenchUsed` (1 durability).

Linking rules by cart class:
- Locomotive `canLinkWithCart` (`EntityLocomotive.java:371-385`): two locomotives always link. Otherwise a locomotive refuses if its link A holds a non-locomotive, or its link B does, so a locomotive takes non-locomotive carts only where its sides are free or hold locomotives.
- Locomotive overrides (`EntityLocomotive.java:393-405`): `getLinkageDistance` = 1.25, `getOptimalDistance` = 0.9 (not the default 0.78), `canBeAdjusted` = true, `isLinkable` = true.
- Tunnel bore `canLinkWithCart` (`EntityTunnelBore.java:1048-1052`): the other cart must be less than 2.5 blocks from the point 3 blocks behind the bore (`getXAhead` / `getZAhead` with offset -3).
- Two locomotives' optimal spacing is therefore 0.9 + 0.9 = 1.8 blocks; a plain pair (no `ILinkableCart`) is 0.78 + 0.78 = 1.56 blocks.

### Pull (`LinkageHandler#adjustVelocity`, lines 61-123)

Called each tick by `LinkageHandler#onMinecartUpdate` (lines 206-258) for each link of a cart that is not launched and not on an elevator, and whose linked cart is also not launched and not on an elevator. `cart1` is the cart being updated, `cart2` the linked cart.

- **Cross-dimension.** If the two carts are in different worlds (`cart1.p.u.h != cart2.p.u.h`, field `u.h` is the dimension id, UNSURE name): the timer `linkA_timer` or `linkB_timer` counts up; above `200` the link breaks. Nothing else happens.
- **Same dimension.** The timer resets to `0`. Then:
  - `dist = cart1.d(cart2)` (distance between centres). If `dist > 8.0`, the link breaks.
  - Otherwise, with `unit` = normalised vector from cart1 to cart2 (in X and Z):
    - `optDist = getOptimalDistance(cart1, cart2)` (default 1.56).
    - `stretch = dist - optDist`.
    - `spring = 0.7 * stretch * unit`, each component clamped to ±6.
    - `cart1.w += spring.x`, `cart1.y += spring.z`; `cart2` gets the negative. Each side is only changed if `canCartBeAdjustedBy` (not the same cart, not locked down, and the `ILinkableCart.canBeAdjusted` answer).
    - `dot = (vel2 - vel1) · unit`.
    - `damp = (HighSpeed ? 0.3 : 0.4) * dot * unit`, each component clamped to ±6; applied the same way (cart1 `+`, cart2 `-`).

Exact pull per tick, in one line: for each link, `F = clamp(0.7 * (dist - 1.56) * unit, ±6)` plus damping `clamp(c * ((v2 - v1) · unit) * unit, ±6)` with `c = 0.4` (or `0.3` if HighSpeed); cart1 gets `+F`, cart2 gets `-F`.

Extra rule in `onMinecartUpdate`: if a cart has at least one link and the `LOCOMOTIVES` module is loaded, its X and Z velocity are multiplied by `0.9` when linked (`LinkageHandler.java:242-245`).

### Link breaks

A link breaks when any of these happens (each path calls `breakLink`, `breakLinkA` or `breakLinkB`):
- A cart is removed (`cart.L`): `LinkageHandler#onMinecartUpdate` calls `breakLinks(cart)` and `removeLinkageId` (lines 209-211).
- The linked cart is removed (lines 221-240).
- The pair is more than 8 blocks apart (`adjustVelocity`).
- The pair is in different dimensions for more than 200 ticks.
- A cart the other is linked to: `breakLink(cart1, cart2)` clears only the slot that holds the other's UUID (`LinkageManager.java:223-232`).
- `breakLinkA` / `breakLinkB` (`LinkageManager.java:241-270`): reset the train, zero both `rcLinkA*` (or `rcLinkB*`) keys, break the other side's matching link, then call `onLinkBroken(other)` on an `ILinkableCart`.
- A player's crowbar does **not** break links; it cancels the right-click (see above).
- Elevator: while a cart is on an elevator (`elevator` timer > 0), `adjustVelocity` is skipped; links are kept (`LinkageHandler.java:268-271`).
- Explosion: `explodeCart` ejects the rider (`cart.n`), not the Railcraft link; the cart's links are removed when the cart is removed (`LinkageHandler.java:209-211`).

### Train speed

`LinkageHandler#onMinecartUpdate` (lines 247-254) sets `trainSpeed` on each cart:
- No links on either side: `setTrainMaxSpeed(cart, 1.2F)`.
- Exactly one link: `trainSpeed = getTrainMaxSpeed(cart)` (the minimum of the train, computed recursively, lines 125-165) then set on the whole train (`setTrainMaxSpeedRecursive`, lines 167-199).
- Two links: nothing is set here.

`getTrainMaxSpeed(cart)` (`LinkageHandler.java:125-139`): `speed` = the cart's `getCartMaxSpeed()` if it is an `IMinecart` (for `CartBase`, 1.2), else its `getMaxSpeedRail()`. Result = `min(speed, rec(linkA, cart), speed, rec(linkB, cart))`. `getTrainMaxSpeedRecursive(cart, prev)` (`141-165`): a null cart gives `Float.MAX_VALUE`; otherwise its own speed, min'd with the recursion into each link that is not `prev`. So the value is the slowest cart maximum across the whole connected chain. `setTrainMaxSpeedRecursive(cart, prev, v)` (`180-199`) walks the same chain and calls `setTrainSpeed(v)` on each `IMinecart` (and `setMaxSpeedRail(v)` on any other cart).

### Train (`Train.java`)

- A train is the set of carts reachable from one cart through links (`Train#addCartsToTrain`, lines 19-31: adds the cart, then recurses into link A and link B).
- A `Train` has a UUID, a set of carts, and a set of locking tracks (`Train.java:9-12`). `Train.isTrainLockedDown()` is true when any locking track is registered (lines 68-74 and 80-88).
- `LinkageManager.getTrain` (lines 168-182) builds or fetches the train of a cart; `resetTrain` (lines 190-195) drops it.
- `releaseTrain` (lines 33-44) clears `rcTrainHigh` and `rcTrainLow` on every cart in the train and empties the set.
- `countCartsInTrain` (LinkageManager lines 273-281) and `countLinksRecursive` (lines 283-301) count the carts in a chain: used by the locomotive pull (part 3).

### What counts as a train

Carts are in one train when they are linked to each other (directly or by a chain of links). There is no other rule: UNSURE how a cart that is locked down or on an elevator affects the train (the `Train.isTrainLockedDown` helper is the only lock test read).

## 3. The steam locomotive

Source: `common/carts/EntityLocomotive.java` (base), `EntityLocomotiveSteam.java`, `ItemLocomotive.java`, `EnumCart.java`, `common/gui/containers/ContainerLocomotiveSteam.java`, `client/gui/GuiLocomotiveSteam.java`, `client/render/carts/CartModelManager.java`.

### Item and placement
- Item: `ItemLocomotive` extends `ItemCart` (`ItemLocomotive.java:8`), with two icon indexes (`icon1`, `icon2`). Colours and whistle pitch are stored on the item stack (`setItemColorData`, `setItemWhistleData`, lines 55-66). Its tooltip shows the colours and pitch (lines 43-53).
- Enum: `LOCO_STEAM(30, 0, EntityLocomotiveSteam.class, null)` (`EnumCart.java:21`). The cart id is 30; the icon index is 0 and it has no vanilla contents.
- `initEntityFromItem` (`EntityLocomotive.java:62-77`) copies `primaryColor`, `secondaryColor` and `whistlePitch` from the item NBT to the entity.
- Primary and secondary colours are entity data bytes 20 and 21; `LOCOMOTIVE_MODE_DATA_ID = 22`; `LOCOMOTIVE_SPEED_DATA_ID = 23` (`EntityLocomotive.java:20-23`).
- Item colouring: `ItemLocomotive.setItemColorData` and the painting recipe (see "Painting recipe" below).

### Mode and speed
- `LocoMode` enum: `RUNNING`, `IDLE`, `SHUTDOWN` (`EntityLocomotive.java:433-439`). Stored in data watcher 22 (`getMode`, line 98-100).
- `LocoSpeed` enum: `MAX`, `SLOW`, `SLOWER`, `SLOWEST` (`EntityLocomotive.java:441-448`).
- Speed cap (`applyDragAndPushForces`, lines 189-217): `SLOWEST` caps the X and Z speed at `0.1`, `SLOWER` at `0.2`, `SLOW` at `0.3`, `MAX` has no cap.
- Drive force while running (`RUNNING`): every tick, the cart gains `cos(yaw) * F` on X and `sin(yaw) * F` on Z, with `F = 0.15` normally, `0.525` if `HighSpeed` is set.
- Drag: `EntityLocomotive#getDrag` = `0.9` (`EntityLocomotive.java:301-303`). The X and Z speed is multiplied by `0.9` each tick; the Y speed (`x`) is set to `0`.
- `IDLE`: no drive force; the fuel is only used once every 8 ticks (see fuel below). `forceIdle(ticks)` sets a temporary idle timer (lines 130-132).
- `SHUTDOWN`: no drive, no fuel use, and the cart turns to face along its own motion: while shut down the yaw is flipped by 180 degrees if its speed points against its facing and is above `0.05` (`EntityLocomotive.java:171-185`).
- Reverse (`reverse`, lines 135-139): adds 180 degrees to the yaw and negates X and Z speed.

### Fuel and heat (steam)
- Fuel counter `e` (the `EntityLocomotive` fuel): each tick while `RUNNING` it goes down by 1. While `IDLE` it goes down only when `update % 8 == 0`. In `SHUTDOWN` it is set to `0`. When it reaches `0` and the loco is not shut down, it is refilled with `getMoreGoJuice()` (`EntityLocomotive.java:219-235`).
- `getMoreGoJuice` for steam (`EntityLocomotiveSteam.java:280-288`): if the steam tank holds at least half its capacity (`8000` mB of `16000`), drains `160` mB of steam and returns `3`. So one refill lasts 3 ticks of running, and each refill costs 160 mB.
- Steam tank: `FilteredTank(16000, STEAM)` (`EntityLocomotiveSteam.java:81`). Water tank: `FilteredTank(4000, WATER)` (line 80).
- Heat (`heat`, float): starts at `20.0`, caps at `500.0`, floor `20.0` (`EntityLocomotiveSteam.java:131-165`).
  - Heating per tick: `+0.05`, plus `+0.05` for each of these that holds: heat level below `0.25`, `0.5`, `0.75` (so up to `+0.2` per tick). The heat level is `heat / 500`.
  - Cooling per tick: `-0.05`, plus `-0.05` for each of the same levels that is above (so up to `-0.2` per tick).
  - Heat indicator: a gauge at container position (40, 25), 6 by 43 pixels, texture offset (176, 61); the tooltip shows `heat` in degrees (`EntityLocomotiveSteam.java:402-420`).
- Burn cycle (`EntityLocomotiveSteam#j_`, lines 168-232), host only:
  1. Each tick: `invStock` moves one item into `invBurn` (slot 2). `invBurn` moves an empty bucket to `invWaterOutput` (slot 1).
  2. If the water tank is empty or null, the mode is forced to `SHUTDOWN`.
  3. Steam flag is set when the steam tank has steam.
  4. When the steam tank has at least `160` mB of room, or the loco is shut down: a burn cycle counter goes up. Every 2 ticks (`TICKS_PER_CONVERSION = 2`):
     - Solid fuel is added while `burnTime < fuelNeeded`. `fuelNeeded = round(6.4 * (1 + 4 - 4 * heatLevel))`: 32 at heat 0, 6 at heat 500.
     - Burn time is reduced by `fuelNeeded`, floor `0`.
     - If heat is at least `100.0`: one mB of water is turned into `160` mB of steam (`LiquidItems.getSteamLiquid(160)`).
  5. Smoke flag is set when `burnTime > 0`. If `burnTime > 0`, heat rises; otherwise heat falls and `ventSteam` drains `4` mB of steam per tick.
- Solid fuel (`addSolidFuel`, `getMoreSoildFuel`, lines 258-277): takes one item from the burn slot (slot 2), its item burn time (`MiscTools.getItemBurnTime`) is added to `burnTime`. Returns false when shut down.
- Water in: a water-filled container (`LiquidManager.isFilledContainer` with water) can be put into slot 0; the container is emptied by `processContainers` every 8 ticks (lines 218-220).
- Steam use summary: while running, one refill costs 160 mB for 3 ticks, so the loco uses about 53 mB of steam per tick while it runs at full steam.

### Pull by number of carts
- The drive force above is applied to the loco itself only. The carts behind are pulled by the link logic in part 2 (`LinkageHandler#adjustVelocity`, the spring and damping). Carts in the train count via `LinkageManager.countCartsInTrain` (part 2), but no code in `EntityLocomotive` reads that count: UNSURE whether the locomotive's pull scales with carts beyond the link spring.

### Idle, whistle
- Whistle (`whistle`, lines 148-153): plays `getWhistle()` (`locomotive.steam.whistle`, `EntityLocomotiveSteam.java:89-91`) at volume `1.0` and the cart's whistle pitch, then sets a delay of `160` ticks. Only when `RailcraftConfig.playSounds()`.
- Random whistle: every `256` ticks while `RUNNING`, with chance 1 in 4 (`EntityLocomotive.java:167`).
- Whistle tuner (`ItemWhistleTuner`): right click with it sets a new random pitch (`getNewWhistlePitch`, lines 79-81) and whistles, then uses 1 durability (`EntityLocomotive.java:306-319`). The GUI or right click (no tuner) opens the steam GUI (below).
- Right click (steam, `EntityLocomotiveSteam#doInteract`, lines 291-305): the tuner check first; then liquid right click (`LiquidManager.handleRightClick`) for water; then opens the GUI `EnumGui.LOCO_STEAM`.

### Damage to creatures
- `EntityLocomotive#f(lq entity)` (lines 259-289) is run when the loco hits an entity (host only):
  - If the entity is not the rider, the loco speed is above `0.2`, and the entity is a living mob with health below `100` (`aT() < 100`) and is not riding a cart: the mob takes `getDamageToRoadKill` damage with `DamageSourceTrain` (`DamageSourceTrain.java`, message via `b(qx)`).
  - `getDamageToRoadKill` (lines 249-257): a player wearing overalls (`ItemOveralls.isPlayerWearing`) takes `5` damage to their trousers and the hit does `4`; anything else takes `50`.
  - Two locomotives both faster than `0.2`, not linked, with speed difference above `0.3` on X or Z: both explode (`explode()`, line 291).

### Painting recipe
- See section 9.

### Screen (`ContainerLocomotiveSteam`, `ContainerLocomotiveSteam.java:22-44`)

| Slot | Index | Position (x, y) | Type |
|---|---|---|---|
| Water input | 0 | (143, 21) | `SlotWaterLimited` (stack limit 4, from `invWaterInput`) |
| Water output (empty bucket) | 1 | (143, 56) | `SlotOutput` |
| Burn slot | 2 | (62, 39) | `SlotFuel` |
| Fuel | 3 | (89, 20) | `SlotFuel` |
| Fuel | 4 | (89, 38) | `SlotFuel` |
| Fuel | 5 | (89, 56) | `SlotFuel` |
| Player inventory | 9-35 | 3 rows of 9 at x = 8 + 18k, y = 123 + 18i | |
| Hotbar | 0-8 of player | 9 at x = 8 + 18k, y = 181 | |

- Gauges: the water tank at (116, 23), 16 by 47 pixels (`getTanks(null)[0]`); the steam tank at (17, 23), 16 by 47 pixels (`getTanks(null)[1]`). Both shown as liquid gauges.
- Heat gauge: (40, 25), 6 by 43 pixels (see above).
- GUI (`GuiLocomotiveSteam`, texture `/railcraft/client/textures/gui/gui_locomotive_steam.png`, width 205): mode buttons `running`, `idle`, `shutdown` in a row at y = h + 76; speed buttons `>` (SLOWEST), `>>` (SLOWER), `>>>` (SLOW), `>>>>` (MAX) at y = h + 93 (`GuiLocomotiveSteam.java:32-63`).
- The container syncs `burnTime` (id 10), `currentItemBurnTime` (11) and `heat` (12) to the client (`ContainerLocomotiveSteam.java:46-101`).
- Inventory: `invAll` covers all slots (`extractItem`, lines 393-400). `addItem` accepts burnable items into fuel slots 2-5 (`invFuel`) and water containers into slot 0 (`invWaterInput`), and nothing else (lines 366-390).

### Model, texture and tank
- Textures: `/railcraft/client/textures/carts/loco_steam_1.png`, `loco_steam_2.png`, `loco_steam_3.png` (`EntityLocomotiveSteam.java:30-34`). `getLocomotiveTextures` returns the whole array (`EntityLocomotiveSteam.java:326-328`). `LocomotiveRenderer.render` (`LocomotiveRenderer.java:9-32`) draws the model three times, one per texture: pass 0 (`loco_steam_1.png`) tinted with the primary colour, pass 1 (`loco_steam_2.png`) tinted with the secondary colour, pass 2 (`loco_steam_3.png`) untinted (white), each multiplied by the light level.
- Model: `ModelLocomotiveSteam` with `LocomotiveRenderer` (`CartModelManager.java:50-51`); box table in section 8.
- Smoke: while smoking, a `largesmoke` particle every 3 ticks, offset `0.4` behind the loco at `y + 1.2` (`EntityLocomotiveSteam.java:221-226`). While steaming, `EffectManager.steamEffect` (`:228-230`).

## 4. The tunnel bore

Source: `common/carts/EntityTunnelBore.java`, `ItemTunnelBore.java`, `ItemBoreHead*.java`, `common/api/carts/bore/IBoreHead.java`, `DamageSourceBore.java`.

### Constants (`EntityTunnelBore.java:27-38`)
- Speed while moving: `0.03` blocks per tick (`SPEED`), in the facing direction (`EntityTunnelBore.java:367-371`). `getCartMaxSpeed` returns `0.03F` (lines 384-386).
- `LENGTH = 6.0F`: usage not searched (UNSURE). Tunnel size: 3 blocks wide and 3 blocks high. `boreLayer` (lines 608-640) digs 3 columns by 3 rows: the centre column on the bore's centre line, plus one column on each side (x-1 and x+1, or z-1 and z+1 for east-west bores). The layer is 3.3 blocks ahead of the bore's centre.
- Layer delay `40` ticks; rail delay `5`; ballast delay `10`; fail delay `200`; standard delay `5`.
- Fuel use: `spendFuel` (lines 971-973) takes `12` off the fuel counter, once per tick while the bore is active (`updateFuel`, lines 388-401).
- `HARDNESS_MULTIPLER = 8.0F`: the layer delay is `ceil(8 * sum(block hardness over the 9 blocks) * (2 - head dig modifier))` (`getLayerHardness`, lines 757-796). One iron-head layer of plain stone (hardness 1.5 each) therefore waits about 108 ticks.

### Inventory (`EntityTunnelBore.java:48-50`)

| Inventory | Mapper | Slots |
|---|---|---|
| Fuel | `InventoryMapper(this, 1, 6)` | 6 slots starting at slot 1 |
| Ballast | `InventoryMapper(this, 7, 9)` | 9 slots, slots 7-15 |
| Rails | `InventoryMapper(this, 16, 9)` | 9 slots, slots 16-24 |

Slot 0 is the bore head (`getBoreHead` / `updateBoreHead`, not read). Total: 25 slots.

### Tick (`EntityTunnelBore#j_`, lines 246-381, host only)
- Every 128 ticks: force a bore-head update, stop the cart's own activity, and set moving to false. Otherwise update the bore head.
- Stock ballast and tracks from the inventories (`stockBallast`, `stockTracks`).
- If there is fuel and the delay is `0`, the bore is active. Facing picks the track: `NORTH_SOUTH` unless facing `WEST` or `EAST`, then `EAST_WEST`.
- Three steps, each only when the delay is `0`, each probing one tile ahead of the bore (`getXAhead`, `getZAhead`):
  1. **Ballast** at 1.5 blocks ahead, one tile below the track height. If the tile below is not a solid top, ballast is placed (`placeBallast`): success sets delay 5, failure sets delay 200 and stops.
  2. **Track** at 0.8 blocks ahead. If a rail is there with the wrong direction, it is turned (delay 5). If a non-rail block that is not replaceable stands there, the bore stops (delay 200). Otherwise a track is placed (`placeTrack`, delay 5).
  3. **Layer** at 3.3 blocks ahead. `checkForLava` stops the bore (delay 200). Otherwise the delay is set to `ceil(getLayerHardness)`, and then `boreLayer` digs the layer (delay 40 when done).
- Creatures: while the bore is in its moving state (`h()`), every tick every living entity in a box of 0.8 around a point 3.3 blocks ahead, 2 blocks high, takes `2` damage from `DamageSourceBore` (lines 348-359). `h()` is `super.h()` (lines 874-876), the base entity flag (UNSURE which one).
- Moving flag: set to `hasFuel && delay == 0`. Delay counts down by 1 each tick.
- Motion: when moving, `w = 0.03 * cos(yaw)`, `y = 0.03 * -sin(yaw)`; otherwise both `0` (lines 367-375).
- Bore head rotation: `boreRotationAngle += 5` per tick while the head is active (lines 378-380).

### Fuel (`updateFuel`, lines 388-401)
- On the host: if active, `spendFuel()` each tick; `stockFuel()`; if out of fuel, `addFuel()`; the active flag is `hasFuel && isActive`.
- `stockFuel` (914-936): takes fuel items from the linked cart (link A, if it is an `IItemTransfer`) into the fuel slots, and offers non-fuel items back. `addFuel` (938-960): takes the first burnable item from the fuel slots (`MiscTools.getItemBurnTime`), uses one, and adds its burn time to `burnTime` and to the fuel counter. `hasFuel` is fuel > 0; `outOfFuel` is fuel <= 12 (906-912). The item burn values are the vanilla ones via `getItemBurnTime` (not checked here).

### Bore heads (`ItemBoreHead*`, `IBoreHead`)

| Head | Item | Max uses (stack durability) | Harvest level | Dig modifier | Texture |
|---|---|---|---|---|---|
| Iron | `ItemBoreHeadIron` (`c(152)`, `e(1500)`) | 1500 | 2 | 1.0 | `/railcraft/client/textures/carts/tunnel_bore_iron.png` |
| Steel | `ItemBoreHeadSteel` (`c(184)`, `e(3000)`) | 3000 | 2 | 1.2 | `tunnel_bore_steel.png` |
| Diamond | `ItemBoreHeadDiamond` (`c(168)`, `e(6000)`) | 6000 | 3 | 1.4 | `tunnel_bore_diamond.png` |

- Each head: stack size 1 (`ItemBoreHead` line 9), creative tab `CreativePlugin.TAB`, item texture file `/railcraft/client/textures/railcraft.png` (`ItemBoreHead.java:6-16`). `c(...)` and `e(...)` are the item icon index and max damage (vanilla naming: UNSURE which is which; the value is the durability).
- Harvest levels (`canHeadHarvestBlock`, 713-755): for each of pickaxe, axe and shovel that the block has a harvest level for (Forge `getBlockHarvestLevel`), the head's level must be at least that level. If the block has a mapping for one of these tools and the head is too weak, it cannot be mined. Blocks with no mapping are allowed.
- Dig modifier: `getLayerHardness` multiplies the summed hardness by `2 - modifier`: iron 1.0 gives x1.0, steel 1.2 gives x0.8, diamond 1.4 gives x0.6. `getBlockHardness` (798-831): the bore's own-direction track counts 0, `amq.at` 0, `amq.as` 15, a block that cannot be mined counts 0.1, and any other block counts its hardness with a minimum of 0.1.
- Digging order (`boreLayer`): the centre column first (bottom to top, 3 blocks), then the minus-side column, then the plus-side column. The layer is dug in one step, after the delay (`ceil` of the layer hardness) has run out; the delay is then 40 ticks. Each block (`mineBlock`, lines 642-701): air, the bore's own-direction track, and the block `amq.at` are skipped as already clear. Otherwise it must pass `canMineBlock` (703-711): an `IMineable` block answers for itself; a block with hardness < 0 fails; others must be in the mineable set (`isMinableBlock`, 143-155: every block if config `boreMinesAllBlocks`, else the list at lines 53-108) and pass `canHeadHarvestBlock`. Drops: fuel items go to the fuel slots, block item `amq.I` to the ballast slots, and everything else to the linked cart (`IItemTransfer.offerItem`); leftovers drop as items in front of the bore unless config `boreDestroysBlocks` is on. The block becomes air and the head takes 1 damage. When the head's damage exceeds its max, it is removed from slot 0. If one block fails, the whole layer fails: the bore waits 200 ticks and stops (`setActive(false)`).
- Mineable list: 54 block ids (`EntityTunnelBore.java:53-108`) by obfuscated field names (`amq.aZ` and so on); names not mapped in this pass. Replaceable (for track laying): 8 ids (`EntityTunnelBore.java:110`). A plain stone or dirt layer is therefore covered by the list; a block outside it stops the bore unless `boreMinesAllBlocks` is set.

### Damage and destruction (`EntityTunnelBore#a(lh, int)`, lines 164-187)
- Each hit: shakes the cart (`i(-k())`, `h(10)`), and adds `damage * 10` to the damage counter `g(i() + damage * 10)`. A creative player's hit adds `500`.
- When the counter is above `120`: the rider is ejected, the cart's contents drop (`x()`), and the cart is dropped as an item (`dropCartAsItem`).
- Explosions do not affect the bore: it does not implement `IExplosiveCart`.
- Death damage type: `DamageSourceBore` message via `b(qx)` (`DamageSourceBore.java:13-16`).
- `canBeRidden` / `M()` returns `false` (line 212-214): the bore cannot be ridden. Interaction is passed through (see part 1: the distance check does not apply to the bore).

### Screen and GUI
- Section 7.

### Bore steps and mining (rc-ovens, EntityTunnelBore.java)

- `EntityTunnelBore#j_` (246-381): `update` counts up. Every 128 ticks (host) `forceUpdateBoreHead`, then `e(false)`, `setMoving(false)`; else `updateBoreHead`. Then `stockBallast`, `stockTracks`, `super.j_()`. With fuel and delay 0: `setActive(true)`. Direction is north-south unless the cart faces west or east (east-west). `y` is the floor of the cart's y.
  - Step 1, ballast at offset 1.5: if the `placeBallast` flag is set, `placeBallast(x, y-1, z)`: success delay 5, failure delay 200 and stop; clear the flag. Else if the block below is not solid on top, set the flag, delay 10.
  - Step 2, rail at offset 0.8: if `placeRail` is set, `placeTrack(x, y, z, dir)`: success delay 5, failure delay 200 and stop; clear the flag. Else if there is a rail tile here whose basic rail meta differs from `dir`, set the meta, delay 5. Else if the block is not air and not in `replaceableBlocks`, delay 200 and stop. Else set `placeRail`, delay 5.
  - Step 3, layer at offset 3.3: if `boreLayer` is set, `boreLayer(x, y, z, dir)`: true gives delay 40; false gives delay 200 and stop; clear the flag. Else if `checkForLava`, delay 200 and stop. Else delay = ceil(`getLayerHardness`); if non-zero set `boreLayer`.
  - Creatures (host, while `h()`, the moving flag): the box 0.8 around the point 3.3 ahead, from y to y+2.0. Each living entity takes `DamageSourceBore` for 2.
  - After the steps: `setMoving(hasFuel && delay == 0)`; delay drops by 1 when above 0. Moving velocity: x = 0.03 cos(yaw), z = -0.03 sin(yaw); else 0. `boreRotationAngle += 5` while moving.
- `EntityTunnelBore#boreLayer` (608-640): clear = true. Mines the centre column (x, z) at y..y+2, then the minus-side column, then the plus-side column (`ii--`/`ii++` for north-south, `kk--`/`kk++` for east-west). `clear = clear && mineBlock(...)`: after the first failure no more blocks are mined; the ones before it stay mined.
- `EntityTunnelBore#mineBlock` (642-701): non-air and own-direction track: true, skipped. `amq.at`: true, skipped. No head in slot 0: false. `canMineBlock` false: false. Drops: fuel to the fuel slots, block items that are ballast to the ballast slots, the rest offered to the linked cart (`IItemTransfer`). Leftover with `boreDestroysBlocks` off: dropped in front (x offset -3.2, y +0.3). Block set to air; head damage +1; if damage > the head's max, head removed from slot 0. True.
- `EntityTunnelBore#canMineBlock` (703-711): an `IMineable` block answers with the head; hardness < 0: false; else `isMinableBlock && canHeadHarvestBlock`.
- `EntityTunnelBore#isMinableBlock` (143-155): true if `boreMinesAllBlocks` config; else membership of `mineableBlocks` (id with meta -1 or exact meta). The list (lines 53-108) has 54 obfuscated `amq.*.cm` ids. The repo has no obfuscated-to-name table, so the list cannot be mapped to block names. Rekkit uses a tag proxy (see the port note).
- `EntityTunnelBore#canHeadHarvestBlock` (713-755): read in the earlier pass; the harvest level test is head level against the block's required level.
- `EntityTunnelBore#getBlockHardness` (798-831): own-direction track or `amq.at` 0; `amq.as` (obsidian-class) 15; not `canMineBlock` 0.1; else hardness, at least 0.1.
- `EntityTunnelBore#checkForLava` (581-606): lava ids `amq.G` or `amq.F` (still or flowing) in a column of four (y..y+3), over x�2 for north-south (z�2 for east-west), and �1 across.
- `EntityTunnelBore#placeTrack` (554-579): a `replaceableBlocks` block is cleared (set to air, its drop and neighbour update run). If air and the block below is solid on top: `RailTools.placeRailAt` from the rail slots, meta set to `dir`, one consumed.
- `EntityTunnelBore#placeBallast` (511-530): no-op when the tile is solid on top. Takes the first ballast-type stack (`BallastRegistry.isItemBallast`). Scans y from j down to j-9 for a solid-top block; if found, one consumed and the ballast block placed at (i, j, k); else false.
- `EntityTunnelBore#replaceableBlocks` (line 110): 8 ids `amq.at, aa, ab, bx, ai, aj, ag, ah` (mapping unknown, same as the list above).
- `ItemCrowbar#onWhack` (ItemCrowbar.java 55-58): `crowbar.a(1, player)`, 1 durability, no creative exemption.

### Bore mineable ids (rc-ovens)

Field names from `EntityTunnelBore` lines 53-110 (`amq.<field>.cm`). Ids follow the 1.2.5 block order with no gap: `w`=1, `x`=2, `y`=3, `z`=4, `A`..`Z`=5..30, `aa`..`az`=31..56, `aA`..`aZ`=57..82, `ba`..`bz`=83..108, `bA`..`bZ`=109..134, `ca`..=135... Checked against known ids: F, G lava 10, 11; `as` obsidian 49; `at` torch 50; `ax` chest 54; `bx` vine 106; the replaceable set (`at aa ab bx ai aj ag ah`) is torch, tall grass, dead bush, vine, both mushrooms, dandelion and rose.

Mineable (54 fields, one per line of Java, in list order): aZ 82 clay; aX 80 snow block; aY 81 cactus; cg 141 carrots; z 4 cobblestone; ar 48 mossy cobblestone; bS 127 cocoa; aC 59 wheat; ab 32 dead bush; y 3 dirt; au 51 fire; bg 89 glowstone; x 2 grass; I 13 gravel; aW 79 ice; N 18 leaves; bu 103 melon; bw 105 melon stem; ai 39 brown mushroom; bq 99 brown mushroom block; br 100 red mushroom block; aj 40 red mushroom; bB 110 mycelium; bG 115 nether wart; be 87 netherrack; as 49 obsidian; L 16 coal ore; az 56 diamond ore; bU 129 emerald ore; J 14 gold ore; K 15 iron ore; Q 21 lapis ore; aQ 73 redstone ore; aR 74 lit redstone ore; ah 38 rose; ag 37 dandelion; ch 142 potatoes; bd 86 pumpkin; bv 104 pumpkin stem; ba 83 sugar cane; H 12 sand; T 24 sandstone; B 6 sapling; bf 88 soul sand; aV 78 snow layer; w 1 stone; aa 31 tall grass; aD 60 farmland; at 50 torch; bx 106 vine; bC 111 lily pad; Z 30 cobweb; bM 121 end stone; M 17 log.

Names used (`MINEABLE` in glue/bore.rs): the id's present-day names. Stone 1: stone, granite, polished granite, diorite, polished diorite, andesite, polished andesite. Dirt 3: dirt, coarse dirt, podzol. Sapling 6, log 17, leaves 18: the four woods of 1.2.5 (oak, spruce, birch, jungle). Sandstone 24: plain, chiseled, smooth. Tall grass 31: short grass, tall grass, fern. Flower 38: poppy and the eight other flower blocks. No chest or bed in the list: the key is consistent.

Harvest: `EntityTunnelBore#canHeadHarvestBlock` (713-755) asks Forge for a per-tool harvest level (pickaxe, axe, shovel) and compares it to the head's level. Rekkit does not query Forge levels; the head counts as the correct tool through `is_correct_tool_for_drops`, so the head's level is not compared.

## 5. The other carts

Common base: `MaintanceCartBase` (`MaintanceCartBase.java:14-141`) is the base of the work-type carts (relayer, undercutter, and the pattern-driven ones). It holds a 6-slot `StandaloneInventory` for a pattern (`patternInv`), speed cap `0.1`, drag `0.9`, and a blink state (data watcher 20, 3 ticks). `CartBase` (above) gives every cart the drop-on-destroy behaviour (`CartBase#x`, lines 58-91: each slot drops in stacks of 10 to 30 with random outward velocity). Cart item: `EnumCart.getCartItem` / `makeCart` (`EnumCart.java:71-129`).

| Cart (`EnumCart`) | Entity class | Item id / icon | Slots | Capacity / data | Behaviour | Screen | Drawn with | Drops on destroy |
|---|---|---|---|---|---|---|---|---|
| Basic (`BASIC`, 1) | `EntityCartBasic` | 135 / icon 1 | 0 | none | Plain cart. Speed clamped to rail max and `getMaxSpeedRail`. Drag `0.991999979` if the config allows, else vanilla. | none | Vanilla-style cart model via `CartModelManager` (not read) | the cart item |
| Chest (`CHEST`, 2) | `EntityCartChest` (extends `TransferCartBase`) | 151 / icon 2, contents: vanilla chest `amq.ax` | 27 (`k_`, line 63-65) | none | Right click opens the player's own inventory view of the cart (`player.a(this)`, lines 47-53). Drag `0.991999979` (`EntityCartChest.java:42-44`). Accepts items from hoppers and transfers via `IItemTransfer`. | the vanilla inventory view | (not read) | 27 items plus the cart |
| Furnace (`FURNACE`, 3) | `EntityCartFurnace` | 167 / icon 3, contents: vanilla furnace `amq.aE` | 0 slots (`k_`, `EntityCartFurnace.java:105-107`); fuel is only the `e` counter | fuel counter `e` gets the burn time of each fuel item added | Powered cart: `isPoweredCart` true. Pushed along its own direction with a force of `0.4` when the push vector is non-zero (`applyDragAndPushForces`, lines 35-47). Constants `DRAG_FACTOR = 0.99` and `PUSH_FACTOR = 0.1` (`getDrag` returns `0.99`, lines 88-90). Max speed `0.39` (`getCartMaxSpeed`, line 93-95). Smoke `largesmoke` at `y + 0.8` with chance 1 in 4 while active. | none (right click feeds fuel, lines 114-127) | (not read) | the cart item |
| TNT (`TNT`, 4) | `EntityCartTNT` | 193 / icon 4, contents: TNT `amq.ap` x1 | 0 | fuse `0..500` ticks (`MAX_FUSE = 500`, `MIN_FUSE = 0`); blast radius `data21 * 0.5`, min 4, max 12 | Explodes when: a sudden stop after speed above `0.4` (X or Z), or it is in the air for more than 5 ticks off rail (`j_`, lines 68-102). Flint and steel (`up.i`) primes it and plays `random.fuse`. A fuse item (`up.K`) opens the fuse GUI; a blast item (`up.M`) opens the blast GUI (`doInteract`, lines 113-129). | `EnumGui.CART_TNT_FUSE`, `CART_TNT_BLAST` | (not read) | explodes; no item drops except the cart on explosion (`explode`, lines 105-110, `x()` drops contents) |
| Tank (`TANK`, 5) | `EntityCartTank` | 192 / icon 5, contents: `amq.P` x8 (glass) | UNSURE | filter item stored in NBT (`filterId`, `filterMeta`, `EntityCartTank.java:58-73`); capacity UNSURE | Carries one liquid filter (`setFilter`, `getFilterFromCartItem`). Liquid transfer via `ILiquidTransfer`. | UNSURE | (not read) | UNSURE |
| Energy: BatBox (`BATBOX`, 6) | `EntityCartEnergy` | 198 / icon 6, tier 1 (`getTier` = `a + 1`, `EntityCartEnergy.java:84-86`) | 2: slot 0 is charged from the cart's energy, slot 1 is drained into the cart (`j_`, lines 70-79) | capacity 40000, transfer 128 per tick (`CAPACITY[0]`, `TRANSFER_RATE[0]`, `EntityCartEnergy.java:26-27`) | Energy stored in the cart; each tick it moves energy between the cart and the electric item in its slots (`j_`, lines 63-81). Uses IC2 `ElectricItem`. | `EnumGui.CART_ENERGY` (`doInteract`, lines 93-99) | (not read) | the cart item; energy saved in NBT (`energy`) |
| Energy: MFE (`MFE`, 6) | `EntityCartEnergy`, `a = 1` | 199 / icon 6, tier 2 | same as BatBox | capacity 600000, transfer 512 | same as BatBox | same | (not read) | same |
| Energy: MFSU (`MFSU`, 6) | `EntityCartEnergy`, `a = 2` | 200 / icon 6, tier 3 | same as BatBox | capacity 10000000, transfer 2048 | same as BatBox | same | (not read) | same |
| Anchor (`ANCHOR`, 7) | `EntityCartAnchor` (extends `TransferCartBase`) | 197 / icon 7 | 1 fuel slot (slot 0, `stockFuel`, `requestFuel`) | fuel stored as `anchorFuel` ticks; one fuel item = `refuelTime * 72000` ticks (`j_`, lines 65-103); `MAX_CHUNKS = 12`, `ANCHOR_RADIUS = 1` (3 by 3 chunks); `TICKET_FLAG = 6` | Chunk loader. Holds a forge chunk ticket while it has fuel; loads up to 12 chunks around it. When fuel runs out it takes the next fuel item from slot 0 (item id `RailcraftConfig.anchorFuelItemID()`). With `deleteAnchors` on, the cart is removed on the host. Drag `0.991999979` (`getDrag`, lines 246-248). | none | (not read) | the cart item |
| Personal anchor (`ANCHOR_PERSONAL`, 13) | `EntityCartAnchorPersonal` (extends `EntityCartAnchor`) | 203 / icon 13 | as Anchor | as Anchor, refuel time from its own override | Like Anchor, with a `MINUTES_BEFORE_DISABLE = 5` constant and a `ticksSincePlayerLogged` counter (lines 26-40). What it does when the counter passes 5 minutes (the ticket is dropped or not) is UNSURE: `j_` read only in outline. | none | (not read) | the cart item |
| Work (`WORK`, 8) | `EntityCartWork` | 196 / icon 8, contents: block `amq.aB` | 0 slots (`k_`, `EntityCartWork.java:61-63`) | none | A storage cart. Right click opens GUI `EnumGui.CART_WORK` (`EntityCartWork.java:45-51`). Drag `0.991999979`. | `EnumGui.CART_WORK` | (not read) | items in the cart (`getItemsDropped`) |
| Track relayer (`TRACK_RELAYER`, 9) | `EntityCartTrackRelayer` (extends `MaintanceCartBase`) | 195 / icon 9 | pattern slot 0 (`patternInv`), stock slot 0 (`SLOT_STOCK = 0`), replace slot 1 (`SLOT_REPLACE = 1`) | none | Each tick (host): `stockItems(1, 0)` pulls the replacement track from a linked cart into stock slot 0, then `replace()`. On a rail tile: if the pattern item is a track item (`ITrackItem`) whose placed block is the rail under the cart and it matches the tile entity, the old track is removed (`removeOldTrack`) and a new track from the stock slot is placed with the same meta (`placeNewTrack`) (`replace`, lines 48-80). The cart is blinking while it works. Texture indexes `224, 224, 225, 225, 226, 226` (`EntityCartTrackRelayer.java:14`). | `doInteract` (lines 109-115) | texture array (above) | items in the cart |
| Undercutter (`UNDERCUTTER`, 10) | `EntityCartUndercutter` (extends `MaintanceCartBase`) | 194 / icon 10 | 2 stock slots (`k_` = 2, `EntityCartUndercutter.java:60-62`): slot 0 under-ballast, slot 1 side-ballast (`SLOT_STOCK_UNDER`, `SLOT_STOCK_SIDE`). Pattern slots (`patternInv`): 0 and 1 = existing block types under, A and B (`SLOT_EXIST_UNDER_A/B`); 2 and 3 = existing block types at the sides (`SLOT_EXIST_SIDE_A/B`); 4 = ballast type stocked into slot 0, 5 = ballast type stocked into slot 1 (`REPLACE_UNDER`, `REPLACE_SIDE`) | none | Each tick (host): stocks slot 4 into 0 and slot 5 into 1. On a rail tile, replaces the blocks under the rail (one tile below the rail, pattern slots 0 and 1) and at the rail's sides (slots 2 and 3, using the rail's meta). `replaceWith` (lines 102-135): the existing block must match the pattern type (and meta), and the stock must be a valid ballast. Then the block is replaced, the old block's drops go to the cart (`CartTools.offerOrDropItem`), one stock item is used, a block sound plays and the cart blinks. The sides are replaced at `x+1` and `x-1` (or `z+1` and `z-1`) for the rail's direction. Ballast validity (`isValidBallast`, lines 29-37): not in the excluded list, and either a block item with an opaque block, or a post item. Texture index `208`. | `doInteract` (lines 138-144) | texture index 208 | items in the cart |
| Pumpkin (`PUMPKIN`, 11) | `EntityCartPumpkin` (extends `EntityCartTNT`) | 201 / icon 11, contents: pumpkin `amq.bd` | 0 | blast radius from the TNT base | Explodes like TNT (`explode`, lines 58-65): explosion, drops contents, spawns one mob then one potion (`spawnPotion`). Mob pick (`getMobToSpawn`, 67-77): a uniform random mob from Skeleton, Bat, Witch, WitherBoss, repeated until its weight (50, 75, 25, 5) is at least a roll 0-99. Count spawned per explosion: Skeleton 1, Bat 3, Witch 1, WitherBoss 1 (`EntityCartPumpkin.java:145-156`). Skeletons: 1 in 4 get melee AI and item `up.v` in hand, the rest get a bow (`up.k`); the head slot gets block `amq.bi` with chance 1 in 4, else a pumpkin `amq.bd` (`spawnMob`, lines 79-118). | none | (not read) | items and the cart |
| Gift (`GIFT`, 12) | `EntityCartGift` (extends `EntityCartTNT`) | 202 / icon 12 | 0 | blast radius from the TNT base | Explodes like TNT (`explode`, lines 61-72). 50% chance (`nextInt(100) >= 50`): two gifts from the weighted gift list (`spawnGift`, lines 86-96); otherwise coal (`spawnCoal`). Potions are spawned from the potion list (`spawnPotion`, lines 105-112). Gift table (static block, `EntityCartGift.java:129-229`): a list of entries, each with an acceptance value `chance`. `getGift` (74-84) picks a random entry and a roll 0-99 and repeats until `chance >= roll`. Entries with no stack (5 entries, chance 100) spawn a potion instead. Others include a crowbar (chance 20), steel tools (10 each), steel armour and helmet (5 each), and 1-chance entries (likely music records, UNSURE). | none | (not read) | items |
| Locomotive, steam (`LOCO_STEAM`, 30) | `EntityLocomotiveSteam` | 0 / see part 3 | 6 (see part 3) | see part 3 | see part 3 | see part 3 | `LocomotiveRenderer` (`CartModelManager.java:51`) | the cart item (`getCartItemBase`) |

Notes:
- `EntityCartTNT` and the pumpkin and gift carts share `explode`: each explodes with `p.a(this, x, y, z, radius, true)`, which is an explosion with block damage (flag `true`: UNSURE which field).
- Drawing: `CartModelManager` registers only the steam locomotive (lines 49-52). Every other cart uses the default minecart model and the texture from section 8.
- Texture of the TNT cart: `/railcraft/client/textures/carts/cart_wood.png` (`EntityCartTNT.java:19`). Other cart textures: section 8.
- Cart items: `ItemCart.getTextureFile` (`ItemCart.java:34-36`) names their sheet (file not read); `ItemCartVanilla` uses `/gui/items.png`.

## 6. Sounds and particles

| Name | Where | When |
|---|---|---|
| `locomotive.steam.whistle` | `EntityLocomotiveSteam#getWhistle` (lines 89-91), played by `EntityLocomotive#whistle` (lines 148-153) | Whistle tuner, or random while running (every 256 ticks, 1 in 4); pitch from the cart, volume `1.0`, cooldown 160 ticks |
| `random.fuse` | `EntityCartTNT#doInteract` (line 118) | Flint and steel primes the TNT cart |
| `largesmoke` (particle) | `EntityLocomotiveSteam#j_` (line 225), `EntityCartFurnace#j_` (line 66) | Steam loco smoking: every 3 ticks at `y + 1.2`; furnace cart active: 1 in 4 ticks at `y + 0.8` |
| `smoke` (particle) | `EntityCartTNT#j_` (line 99) | Primed TNT cart: each tick at `y + 0.8`, while the fuse counts down |
| steam effect | `EffectManager.instance.steamEffect` (`EntityLocomotiveSteam.java:229`) | Steam loco steaming (client) |
| chunk loader effect | `EffectManager.instance.chunkLoaderEffect` (`EntityCartAnchor.java:70`) | Anchor on the client, when it has chunks |
| damage messages | `DamageSourceTrain` `damage.train.1..5`, `DamageSourceBore` `damage.bore.1..5` (random of five) | Death messages for creatures killed by the loco or the bore |

Not read: the rest of the sound and particle calls in `client/render/carts`, and the `EffectManager` implementation.

## 7. Screens (bore, tank, energy, work, anchor)

Steam locomotive: see part 3 (screen table). Factory: `common/gui/containers/FactoryContainer.java:100-112` (containers) and `client/gui/FactoryGui.java` (GUIs), by `EnumGui` value.

### Tunnel bore (`ContainerBore.java:11-81`, `GuiCartBore.java:7-40`, `EnumGui.CART_BORE`)
- Slots: 0 = bore head, `SlotBore` at (17, 36). 1-6 = fuel, `SlotFuel` at (62 + 18i, 36). 7-15 = ballast, `SlotBallast` at (8 + 18i, 72). 16-24 = rails, `SlotTrack` at (8 + 18i, 108). Player inventory 9-35 at (8 + 18k, 140 + 18i); hotbar at (8 + 18k, 198).
- Synced values: burn time (id 0) and fuel counter (id 1).
- Window 176 x 222, texture `/railcraft/client/textures/gui/gui_bore.png`. Title `cart.bore` centred at y 6. Labels: `gui.bore.head` (13, 26), `gui.bore.fuel` (64, 26), `gui.bore.ballast` (10, 62), `gui.bore.track` (10, 98).
- Fuel gauge: drawn when fuel > 0, at (w + 44, h + 48 - p), texture u 176, v 12 - p, 14 wide and p + 2 high, where p = `getBurnProgressScaled(12)`.
- No buttons.

### Tank cart (`ContainerTankCart.java:9-31`, `GuiCartTank.java:7-24`, `EnumGui.CART_TANK`)
- Liquid gauge for tank 0 at (35, 23), 16 x 47.
- Slot 0 = filter, `SlotLiquidFilter` (phantom) at (71, 39).
- Slot 0 of the bucket inventory = `SlotLiquidContainer` at (116, 21). Slot 1 = `SlotOutput` at (116, 56).
- Player inventory at (8 + 18k, 84 + 18i); hotbar at (8 + 18k, 142).
- Window: texture `/railcraft/client/textures/gui/gui_cart_tank.png`. Title = cart name, centred at y 6. Label `gui.filter` at (67, 27). `container.inventory` at (8, bottom - 94).
- No buttons.

### Energy cart (`ContainerCartEnergy.java:6-25`, `GuiCartEnergy.java:6-34`, `EnumGui.CART_ENERGY`)
- Slot 0 = `SlotEnergy` at (56, 17). Slot 1 = `SlotEnergy` at (56, 53).
- Player inventory at (8 + 18k, 84 + 18i); hotbar at (8 + 18k, 142).
- Texture `/railcraft/client/textures/gui/gui_energy.png`. Energy bar at (79, 34), width `getEnergyBarScaled(24)` (24 max) and 17 high, from texture (176, 14).
- Text: `Power Level:` at (80, 25); the energy value at (115, 35); `/` + capacity at (115, 45). Title = cart name, centred at y 6.
- No buttons.

### Work cart (`ContainerWorkCart.java:6-50`, `GuiCartWork.java:6-18`, `EnumGui.CART_WORK`)
- Result slot (`sq`) at (124, 35). 3 x 3 crafting grid at (30 + 18c, 17 + 18r), `SlotUnshiftable`.
- Player inventory at (8 + 18k, 84 + 18i); hotbar at (8 + 18k, 142).
- Texture `/gui/crafting.png` (vanilla crafting GUI). Labels `container.crafting` at (28, 6) and `container.inventory`.
- Recipes are vanilla crafting recipes (`wn.a().a(craftMatrix, world)`). When the GUI closes, the grid items go back to the player.
- No buttons.

### Anchor cart (`ContainerAnchor.java:9-60`, `GuiCartAnchor.java:7-30`, `EnumGui.CART_ANCHOR`)
- Slot 0 = `SlotSimple` accepting only the anchor fuel item (`RailcraftConfig.anchorFuelItemID()`, count 1) at (60, 24).
- Player inventory at (8 + 18k, 58 + 18i); hotbar at (8 + 18k, 116).
- Window 176 x 140, texture `/railcraft/client/textures/gui/gui_single_slot.png`. Title = cart name, centred at y 6.
- Text: `gui.anchor.fuel` at (85, 24); `gui.anchor.fuel.remaining` at (85, 35), showing the hours (minutes / 60, from the synced minutes).
- Synced: minutes remaining = `ceil(fuel / 1200)` (id 0), so one minute is 1200 ticks and one fuel item (`refuelTime * 72000` ticks) is `refuelTime * 60` minutes.
- No buttons.

## 8. Models and textures

### Tunnel bore (`client/render/models/bore/ModelTunnelBore.java:15-109`, `client/render/RenderTunnelBore.java:16-74`)
- Texture: `/railcraft/client/textures/carts/tunnel_bore.png` when no head is fitted, else the head's `getBoreTexture()` (iron, steel or diamond, part 4). Texture size 256 x 256.
- Yaw by facing: NORTH 90, EAST 0, SOUTH 270, WEST 180 (`RenderTunnelBore.java:25-37`). The bore is drawn with GL scale (-1, -1, 1), offset (0, 0, -0.1), model scale 0.0625 (1 unit = 1/16 block). The furnace is active when `h()` is true (`setBoreActive(bore.h())`).
- Box table. Coordinates are model units (min corner x, y, z; size w x h x d). Texture offset (u, v) is the offset of the `ayf` constructor.

| Part | Texture (u, v) | Min corner (x, y, z) | Size (w, h, d) | Notes |
|---|---|---|---|---|
| base | 0, 0 | -40, 3, -8 | 80, 2, 16 | always |
| rear | 0, 18 | 6, -21, -12 | 42, 24, 24 | always |
| boreFrame | 96, 18 | -50, -40, -24 | 32, 43, 48 | always |
| furnaceBox | 99, 112 | -18, -29, -16 | 24, 32, 32 | always |
| furnaceIdle (2 boxes) | 0, 66 | -14, -19, 16 and -14, -19, -18 | 16, 16, 2 each | when the furnace is not active |
| furnaceActive (2 boxes) | 37, 66 | -14, -19, 16 and -14, -19, -18 | 16, 16, 2 each | when active |
| stack (2 boxes) | 74, 66 | -8, -35, 13 and -8, -35, -17 | 4, 16, 4 each | always |
| boreHead | 59, 78 | -52, -16, -16 | 2, 32, 32 | only with a head; pivot (0, -18, 0); X rotation = `getBoreRotationAngle()` (+5 per tick while active) |

### Steam locomotive (`client/render/models/locomotives/ModelLocomotiveSteam.java:5-28`, `LocomotiveRenderer.java:7-33`)
- Texture size 128 x 64. Three passes: `loco_steam_1.png` (primary colour), `loco_steam_2.png` (secondary colour), `loco_steam_3.png` (white). Part 3 has the details.
- Pivot (8, 8, 8) for all parts. Translation (0, 0, -0.1), scale 0.0625.

| Part | Texture (u, v) | Min corner (x, y, z) | Size (w, h, d) |
|---|---|---|---|
| wheels | 1, 23 | -20, -5, -16 | 23, 2, 16 |
| frame | 1, 1 | -21, -7, -17 | 25, 2, 18 |
| boiler | 67, 38 | -20, -18, -15 | 16, 11, 14 |
| cab | 81, 8 | -4, -19, -16 | 7, 12, 16 |
| cowcatcher | 1, 43 | -22, -8, -14 | 3, 5, 12 |
| stack | 49, 43 | -17, -24, -10 | 4, 6, 4 |
| dome | 23, 43 | -11, -20, -11 | 6, 2, 6 |

- The texture offsets come from `this.a(name, u, v)` in the constructor. That helper is the `ModelBase` one (not read), so its exact meaning is UNSURE; the table gives the values as passed.

### Other carts (`client/render/RenderCart.java:110-127`, `client/render/carts/*`)
- Dispatch in `renderCart`, first match wins: `EntityCartChest` (vanilla chest), `EntityCartGift` (`SubRenderCartGift`), `IExplosiveCart` + `ICartRenderInterface` (TNT, Pumpkin, Gift: `SubRenderCartTNT`), `ICartTextureInterface` (Anchor: block with per-side textures), `ICartRenderInterface` (Furnace, Energy, Work: a block inside the cart), `MaintanceCartBase` (Relayer, Undercutter: `SubRenderCartMaintance`), `EntityCartTank` (`SubRenderCartTank`).
- No model entry is registered for them, so they use `CartModelManager.modelMinecart`, the vanilla minecart model (`CartModelManager.java:19-47`). The texture is `IMinecartTextureProvider.getTextureFile()`, or `/item/cart.png` when the cart does not provide one.

| Cart | Texture | Source |
|---|---|---|
| Basic | `/item/cart.png` | default (Basic does not implement `IMinecartTextureProvider`) |
| Chest | vanilla chest renderer | `renderChestCart` |
| Furnace | block from `getBlock()` drawn in the cart | terrain sheet (UNSURE: which block sides) |
| TNT | `/railcraft/client/textures/carts/cart_wood.png` | `EntityCartTNT.java:19`, `236-238` |
| Tank | terrain indexes 230 (top and bottom) and 229 (sides), `TANK_TEXTURE` | `SubRenderCartTank.java:13`; filter drawn with scale 1.38 x 0.5 x 0.5 |
| Energy | block from `getBlock()` drawn in the cart | UNSURE (block not checked) |
| Anchor | per-side block textures (`getBlockTextureOnSide`) | UNSURE (texture indexes not read) |
| Work | block `amq.aB` drawn in the cart | `EntityCartWork.java:70-72` |
| Relayer | terrain indexes `224, 224, 225, 225, 226, 226` | `EntityCartTrackRelayer.java:14` |
| Undercutter | terrain index 208 | `EntityCartUndercutter.java:19` |
| Maintenance light (relayer, undercutter) | light on 209, off 210, base 211 | `SubRenderCartMaintance.java:9-11` |
| Pumpkin | TNT renderer with the pumpkin block | `SubRenderCartTNT` |
| Gift | gift block through `FakeBlockRenderInfo` | `SubRenderCartGift.java:9`; the block is UNSURE |
| Steam locomotive | `loco_steam_1..3.png` | section 3 |
| Tunnel bore | `tunnel_bore.png` or head texture | section 4 |

- Terrain indexes refer to the vanilla terrain sheet (`/terrain.png`, assumed; not checked here). Corrected: the relayer and undercutter bind `/railcraft/client/textures/railcraft.png` (`SubRenderCartMaintance#render`, line 29), so their indexes are on that sheet, not terrain.

### Shown blocks: texture sheet, block, size and offset (round 3)

Every cart draws in the default minecart model's frame: `renderBlockInCart` and the fake-block renderers first translate `(0, 0.3125, 0)`, then turn the block as noted, and undo it after (`RenderCart#renderBlockInCart` 152-159, `#renderFakeBlockInCart` 161-174). A "full cube" is a `FakeBlockRenderInfo` with its default box (`FakeBlockRenderInfo.java:21-22`, all faces full).

| Cart | Sheet the renderer binds | Textures per face (DOWN, UP, N, S, W, E) | Shape and offset | Source |
|---|---|---|---|---|
| Tank (body) | `railcraft.png` | 230, 230, 229, 229, 229, 229 (`TANK_TEXTURE`) | full cube; translate `(0, 0.3125, 0)` then rotate 90 about Y | `SubRenderCartTank#render` 30-101, `TANK_TEXTURE` line 13 |
| Tank (liquid) | the liquid's own block texture file | the liquid's still/flow icon, level as display list `level * 99` | box x 0.4 to 0.6, y 0 to 0.999, z 0.4 to 0.6 (`fillBlock`, line 15), drawn only while filling | `SubRenderCartTank#render` 42-65 |
| Tank (filter bucket) | the filter item's own sheet | the item's icon per render pass | item scaled `1.38 x 0.5 x 0.5`, translated `-0.4` in Y first | `SubRenderCartTank#render` 74-97, `FILTER_SCALE_*` lines 17-19 |
| BatBox, MFE, MFSU (energy) | the block's own texture file (an IC2 block, not a Railcraft sheet) | the IC2 block's model with the cart's metadata | block model (`renderBlockInCart`), translate `(0, 0.3125, 0)`, rotate `-90` about Y | `EntityCartEnergy#getIC2Item` 220-229 (`batBox`, `mfeUnit`, `mfsUnit` by `a` 0/1/2), `#getBlock` 232-235, `RenderCart#renderBlockInCart` 152-159 |
| Gift | `railcraft.png` | 186 (`giftBlock.texture = {186}`, line 14; one entry given, so the other faces are UNSURE) | full cube; while primed it grows up to 1.3x and flashes at alpha `(1 - (fuse - time + 1)/100) * 0.8` | `SubRenderCartGift#render` 18-60; `EntityCartGift#getBlock` 120-122 is `amq.bY`, not used for the texture |
| Anchor (cart) | the machine block's file, `machines.png` (`RailcraftBlocks.getBlockMachineAlpha`) | DOWN and UP: 185 with a chunk ticket (`e(6)`), else 169; N, S, W, E: 201 | full cube drawn with lighting off, translate `(0, 0.3125, 0)` | `EntityCartAnchor#getBlockTextureOnSide` 273-275, `#getBlock` 263-265, `RenderCart#renderFakeBlockInCart` 161-174 |
| Track relayer | `railcraft.png` | 224, 224, 225, 225, 226, 226 | full cube; translate `(0, 0.3125, 0)`, rotate 90 about Y | `SubRenderCartMaintance#render` 23-49; array from `EntityCartTrackRelayer` line 14 |
| Undercutter | `railcraft.png` | 208 (`EntityCartUndercutter` line 19; the array form was not read) | full cube; same frame as the relayer | `SubRenderCartMaintance#render` 23-49 |
| Maintenance light (both) | `railcraft.png` | light face 209 when blinking, 210 when not | light box 0.375 to 0.625 on each axis, drawn at offset `(-0.5, 0.125, -0.5)` from the cart | `SubRenderCartMaintance` 9-14, 37-46 |
| Maintenance base (both) | `railcraft.png` | 211 | box x and z 0.3125 to 0.6875, y 0 to 0.0625, drawn at offset `(-0.5, 0.5, -0.5)` | `SubRenderCartMaintance` 14, 35 |

Notes for the content author: the BatBox, MFE and MFSU carts need an IC2 block to draw, which this port does not have; they must draw a block the port has (UNSURE which). The tank's fill and bucket are dynamic (liquid and item), not a fixed sprite.

## 9. LocomotivePaintingRecipe (`common/carts/LocomotivePaintingRecipe.java:8-74`)
- Created in `ModuleLocomotives.paintLocomotive(base)` (`ModuleLocomotives.java:76-79`) with the locomotive base item, and added with `CraftingPlugin.addRecipe`. It implements `IRecipe` (`wp`).
- Grid: needs at least 9 slots (`a()` returns 9). Only three cells are tested, and the other six are not checked:
  - column 1, row 0: a dye (primary).
  - column 1, row 1: the locomotive, matched with `isItemEqualIgnoreNBT`, so a painted locomotive also matches.
  - column 1, row 2: a dye (secondary).
- Dyes: 16 dye ids from `OreDictionary.getOres(EnumColor.DYES[id])` (static block, lines 69-73). A dye matches by `InvTools.isItemEqual` (metadata rule not checked).
- Result: a copy of the base locomotive (`b().l()`) with `ItemLocomotive.setItemColorData(result, primaryId, secondaryId)` (`ItemLocomotive.java:55-61`). Primary = the top dye's id; secondary = the bottom dye's id. Ids are `EnumColor` ids 0-15, the same ids the renderer tints with (`LocomotiveRenderer.java:19-22`).
- Output count: 1.

## Not read yet
- `MinecartHooks` `Launched` ground test (`agi.q`, UNSURE); off-rail behaviour; the bore's base `h()` flag (UNSURE which Entity flag).
- `RailcraftConfig.getTankCartCapacity()` value (tank capacity), `ItemCart.getTextureFile` sheet file, `ItemTunnelBore` recipe.
- Mineable and replaceable block names (obfuscated field names only).
- Gift `Gift.stack` item names; pumpkin potion meta set (both are the static-block tables).
- Furnace cart fuel burn: `EntityCartFurnace` has no burn code of its own, so it relies on the vanilla minecart furnace logic (UNSURE).

## The crowbar on a cart (rc-ovens)

- `CrowbarHandler#onEntityInteract` (common/items/CrowbarHandler.java 30-99): server only; does nothing unless the TRAIN module is loaded. Acts only on a minecart with an `IToolCrowbar` in the hand. The click always cancels the event when it links (`event.setCanceled(used)`).
- Sneaking (`canLink` = `player.ah()`, `ItemCrowbar#canLink` 61-63): link. Not sneaking (`canBoost` = `!player.ah()`, `ItemCrowbar#canBoost` 72-74): boost.
- First click (`linkMap`, a weak map of player to cart; no timer): remembers the cart, "Link Started". Second click: if the two are linked, `breakLink` and "Link Broken"; else `createLink` and "Link Created", or "Link Failed". Every second click clears the remembered cart, whatever the result. The map is weak, so it lasts while the player and the cart exist.
- `LinkageManager#canLinkCarts` (63-91): not the same cart; each cart linkable (`isLinkable`) and `canLinkWithCart`; not already linked; distance squared at most (reach1 + reach2)^2; both have a free end. Plain carts reach 1.25 each (`getLinkageDistanceSq` 46-61). Locomotive reach 1.25 and `hasTwoLinks` true (`EntityLocomotive#getLinkageDistance` 393-395, `#hasTwoLinks` 388-390); tunnel bore 4.0 and one link (`EntityTunnelBore#getLinkageDistance` 1060-1062, `#hasTwoLinks` 1055-1057). Locomotive `canLinkWithCart` (371-385): a locomotive takes any locomotive, else only one non-locomotive end.
- `LinkageManager#createLink` (94-110), `#setLink` (120-126): first free end, else second. `#hasFreeLink` (112-114), `#hasLinkB` (116-118): plain carts have two ends.
- `LinkageManager#breakLink` (223-232): removes only that pair.
- Stored in the cart's entity data: `rcLinkAHigh`/`rcLinkALow` (end A) and `rcLinkBHigh`/`rcLinkBLow` (end B), the UUID's two halves (`LinkageManager#setLinkA` 134-140).
- `ItemCrowbar#onLink` (66-69): 1 durability, swing. `#onBoost` (77-80): 3 durability (`BOOST_DAMAGE` 3), swing. `#wrenchUsed` (44-47): 1 durability for a block.
- Boost (`CrowbarHandler#onEntityInteract` 71-92): `player.j(1.0F)`; a non-tunnel-bore cart that is `IDirectionalCart` reverses (only the locomotive); any other cart gets motionX -/+ 0.07 away from the player on x (`cart.w`), and motionZ -/+ 0.07 away on z (`cart.y`). The boost is not cancelled (the event stays open).
- Messages are literal strings (no lang keys): "Link Started", "Link Created", "Link Broken", "Link Failed", sent with `thePlayer.b(String)` (CrowbarHandler 51-64).
- Creative mode: the Java does not check it; our port keeps durability in creative (lead's rule).

## Cart breaking, contents and the drop (rc-carts)

- `CartBase#x` (`common/api/carts/CartBase.java:58-91`): on destroy each inventory slot drops in stacks of 10 to 30 with random outward velocity, then `super.x()`. Items only.
- `EntityCartTank#x`: drops the bucket inventory `invBucket` only. The liquid is not dropped: it is lost with the cart.
- `EntityCartEnergy#getItemsDropped` (`EntityCartEnergy.java:50-61`): the cart item; with `RailcraftConfig.doCartsBreakOnDrop()` (default `false`, `RailcraftConfig.java:212`) also the IC2 battery item. The EU is lost in both cases.
- `EntityCartGift#getItemsDropped` (`EntityCartGift.java:36-45`): the cart item, or with `doCartsBreakOnDrop` the TNT item and a pumpkin block.
- `EntityCartAnchor#getItemsDropped` (`EntityCartAnchor.java:224-228`): the cart item. Its `getCartItemForDrop`-style method (`:230-236`) puts `fuel` ticks in the item's NBT when it has fuel. Port: the fuel is lost and the pearls drop as items, as the lead asked (the fuel tag is a gap).
- Port (rc-carts round 3): a broken cart drops its own item without contents (`cart_kinds::joined`); the liquid and EU are lost as in the original; pearls drop as ender pearls.
- Destroy order (`horizon-client/.../minecarts/save_lending.rs:212-240`): `game.carts.remove(i)` runs before `spawn_item_own(game.cart_drop(...))`. So the cart is gone when its drop joins the level. Matching on a gone cart is correct.
- Damage: the engine counts hits (`hit.rs` `hurt_cart`, over 40 breaks; creative breaks at once and drops nothing).
- Drop replacement: `entity_join_level` (cancel contract). A `minecraft:item`, not loaded from disk, stack `minecraft:minecart`, within 2.5 blocks of one of our carts of last tick that is now gone, is cancelled; our item pops at that place, and pearls too.
- Anchor fuel: `EntityCartAnchor#j_` (`EntityCartAnchor.java:65-103`): with a ticket, `anchorFuel--`; at zero the fuel item in slot 0 (`anchors.fuel.itemID` default 368, ender pearl, `RailcraftConfig.java:159`) gives `refuelTime * 72000` ticks; refuel `anchors.refuel` default 12 (`:138`), personal `anchors.personal.refuel` default 12 (`:146`). `deleteAnchors` default false (`:131`).
- Anchor chunks: `setupChunks` (`:117-124`): `getChunksAround(x, z, 1)`, the 3 by 3 chunks. Ticket controller `railcraft:anchor`, owner the cart's UUID, forced each game tick while fuel lasts, released when the cart is gone. The controller is registered at startup, so its saved tickets are kept on load (`parts/tickets.rs` doc: tickets of a controller no loaded mod registers are dropped). Tickets are forced again each tick, so they come back with or without the save.
- Personal anchor (`EntityCartAnchorPersonal.java:24-40`): a ticket only while the owner is connected (`meetsTicketRequirements`, `MiscTools.isPlayerConnected`, `:50-53`); `ticksSincePlayerLogged` counts up while offline and the ticket is released past 6000 ticks (5 minutes). Port: owner = the placer's UUID; offline counter in the cart's data; released past 6000.
- Anchor right-click (`EntityCartAnchor#doInteract`, `:216-222`): with refuel above 0 and in any hand it opens the cart's GUI `CART_ANCHOR`: one slot (slot 0) for the fuel item. Port: a pearl in hand adds one (max 64); the screen is not ported (rc-screens).
- Gift cart (`EntityCartGift#explode`, `:61-72`): `p.a(this, x, y, z, 1.5, true)`, the flag is UNSURE (fire or not); port passes fire false. Then 50%: two gifts, else one coal (`spawnCoal`). Gift: `getGift` picks random entries until `chance >= roll`, the table at `EntityCartGift.java:129-229`, letters from `letters.md`. Entries with no stack spawn a potion (`spawnPotion`); the potion list (static loop over meta, `:~225`) is not ported: a plain `minecraft:potion` spawns instead.
- Gift items that do not exist now: the steel hoe (`getSteelHoe`, no item in our names, omitted); the records are music discs, the 1.4.7 names map to `minecraft:music_disc_*`.
- Pumpkin cart (`EntityCartPumpkin#explode`, `:58-65`): the blast with `getBlastRadius()` (TNT base; port uses 4, UNSURE), then the cart, one mob (`getMobToSpawn`, weights 50/75/25/5 for Skeleton, Bat, Witch, WitherBoss, `:67-77`; counts 1/3/1/1, `:145-156`), then one potion. Skeleton equipment (`spawnMob`, `:79-118`) is not ported.
- Trigger (`EntityCartTNT#j_`, `:68-102`): sudden stop after X or Z speed above 0.4, or landing after more than 5 ticks in the air off a rail. Port: `cart_kinds::tick` on gift and pumpkin carts. Not ported: the primed or ignited trigger (fire, explosion damage), which needs a damage hook.
- Work cart (`EntityCartWork#doInteract`, `:45-51`): GUI `CART_WORK`. Port: a vanilla crafting station via `player.open_station`. Its keep list names only items the player holds, so it cannot name the cart or a distance; the station closes at the next tick (not working yet).

## Round 4 corrections (rc-carts)

- Blast radius (`EntityCartTNT.java:173-190`, `EntityCartGift` min 1 max 2, `EntityCartPumpkin` inherits min 4 max 12): `setBlastRadius(1.5)` stores `1.5 / 0.5 = 3` clamped to the range, and `getBlastRadius` is stored x 0.5. Gift: 3 clamps to 2, radius 1.0. Pumpkin: 3 clamps up to 4, radius 2.0. Both were UNSURE; now read.
- Blast flag (`p.a(this, x, y, z, radius, true)`, `EntityCartGift.java:64`, `EntityCartPumpkin#explode`): the boolean is the flaming flag of the 1.2.5 `World` explosion (read from the signature, not from the decompiled body): port passes fire true.
- Skeleton (`EntityCartPumpkin#spawnMob`, `:79-118`): 1 in 4 a stone sword (`up.v`) and melee AI, else a bow (`up.k`); head 1 in 4 jack-o'-lantern (`amq.bi`) else pumpkin (`amq.bd`). Port: items and head in the summon's NBT; the melee AI is not set.
- Gift table: `railcraft:steel_hoe` (`getSteelHoe`, `addGift`, toolChance 10) is in the table.
- Triggers: sudden stop and landing (`EntityCartTNT#j_`) in `before_tick`. Fire and explosion damage: not wired. `vehicle_damage` answers player attacks only; the engine's `hurt_cart` (`hit.rs`) primes TNT carts on fire and explosions but no hook reaches a minecart's fire or explosion damage.
- Potion list (`EntityCartGift`/`EntityCartPumpkin` static loop over meta `vx.b(meta, false)`): not ported; a plain `minecraft:potion` spawns.
- Anchor fuel: the drop keeps `fuel` ticks as a custom-data entry (`EntityCartAnchor.java:230-236`), read back on placement.
- Anchor by hand: `EntityCartAnchor#doInteract` (`:216-222`) only opens `CART_ANCHOR`; the Java takes no pearl from the hand. Port removed the hand-pearl route. Anchors cannot be fuelled until their fuel screen exists.
- Work cart and anchor screens: not ported (menus, see the report).

## 9. Track relayer and undercutter (round 4)

Facts read from the Java for `mods/railcraft/src/work_carts.rs` and `hooks/src/glue/work_carts.rs`.

- `EntityCartTrackRelayer#j_` (line 40): ticks `stockItems(1, 0)` then `replace()` on the host only.
- `EntityCartTrackRelayer#replace` (48-80): cell = floor of the cart; if the block one below is a rail (`alr.e_`) use it. If the block is a rail (`alr.e`): pattern slot 0 is the track to find. An `ITrackItem` matches when `getPlacedBlockId() == id` and `isPlacedTileEntity(stack, tile)`; any other item matches when its block id equals the track's id. Needs stock slot 0 non-null.
- `#removeOldTrack` (82-94): drops `getBlockDropped` to the cart (`CartTools.offerOrDropItem`), keeps the meta (`& 7` when the powered bit is set), sets the cell to air. Runs before placing: if placing fails the old track is already gone (Java quirk, not reproduced yet).
- `#placeNewTrack` (96-106): `RailTools.placeRailAt(stock, ...)`, sets meta, `amq.p[id].a(...)` (onBlockAdded), neighbour update, takes one from stock, blinks.
- `ItemTrack#getPlacedBlockId` (41-43): the railcraft track block. `ItemTrack#isPlacedTileEntity` (46-53): true when the tile is a `TileTrack` whose track id equals the stack damage.
- `EntityCartTrackRelayer#addItem` (122-148): slot 1 (pattern) decides what stock accepts; stock slot 0 caps at the item's max stack.
- `EntityCartUndercutter#j_` (65-86): `stockItems(4,0)` and `(5,1)` (the pattern slots 4 and 5 decide what stock accepts), then the cell below the track (`--y`) gets `replaceUnder` with pattern 0 and 1 and stock 0; the two blocks beside it on the axis of the track (`replaceSide`, east-west: z +/- 1, north-south: x +/- 1) get pattern 2 and 3 and stock 1. A curve or slope cuts no sides.
- `#replaceWith` (102-135): needs pattern block item and `isValidBallast(stock)`. Match: same block and same meta, or pattern grass over dirt (any meta). A ballast stock also needs the block below the target not solid and not `akx`. Then drops of the old block go to the cart, `d(x,y,z, id, meta)` places the stock block, one stock item is taken, sound and blink.
- `EntityCartUndercutter#isValidBallast` (29-37): not in `EXCLUDED_BLOCKS`, and an `ItemBlock` whose block is opaque (`amq.p[id].c()`), or an `ItemPost`.
- `EntityCartUndercutter#k_` (60-62): 2 stock slots. Pattern: 6 slots (`MaintanceCartBase`).
- `BallastRegistry` (constructor, line 22): `registerBallast(amq.I.cm, 0)` only: gravel, meta 0. `isItemBallast` compares block id and item damage. Here: `is_ballast` = `minecraft:gravel`.
- `amq.I` is gravel and `amq.H` sand (`letters.md`). `akx` is not named in the decompile (obfuscated); read here as the falling block class, which covers sand and gravel. UNVERIFIED.
- Meta: Java compares block id and meta. Here each meta is its own block name, so the name compare is the same check; the Java pattern "any meta" exists only for grass over dirt (see above). No pattern matches several names.
- Item to track (`track_block`): vanilla rail items are their own block; `railcraft:<track>_track` is its own block; `railcraft:<track>_rail` places `railcraft:<track>_track` when that track exists. `standard_rail`, `wooden_rail`, `advanced_rail` have no track in `track.rs` and place nothing yet (see report).

Differences from the Java (deliberate or still open):
- Relayer: the new track replaces the old in one `set_block_with`; a failed placement keeps the old track and its items. Java removes first and can lose the track.
- Relayer keeps the `shape` property only; the powered bit is redstone-driven here.
- Bedrock, barriers and blocks holding items are never cut (Java cuts them). Deliberate: items are never lost.
- Undercutter stock is treated as a valid block item (no item-type query yet). shortcut: item type read, when the stock slot shows a non-block.
- Ballast "open below" uses a list of open blocks (air, water, lava), not the engine's solidity query. shortcut: solidity query, when wired.
- Drag 0.9 is not applied: the engine has no minecart drag or max-speed setter (`MinecartsBackendMut` has `minecart_max_speed` read-only in `horizon-mod-vocab/src/host/minecarts.rs:34`). Missing hook: a `minecart_set_drag`/`minecart_set_max_speed` setter.
- Light: `lit` block state (`cart_undercutter`, `cart_track_relayer`), boxes above the cube (base 16-17, light 17-18), not Java's offsets. shortcut: check the offsets in game.

## Cart menus (rc-carts, cart_menus.rs)

- Anchor GUI `CART_ANCHOR`: `GuiCartAnchor` uses `gui_single_slot.png`; `ContainerAnchor` has one `SlotSimple` of ender pearls at (60, 24), player inventory at y 58, hotbar at y 116. Source: `common/gui/containers/ContainerAnchor.java` lines 18-27, `client/gui/GuiCartAnchor.java` line 14.
- Work cart GUI `CART_WORK`: `GuiCartWork` uses `/gui/crafting.png` (vanilla crafting texture). `ContainerWorkCart`: result slot at (124, 35), grid cells at (30 + 18c, 17 + 18r), player inventory at y 84, hotbar at y 142. Source: `common/gui/containers/ContainerWorkCart.java` lines 7-36.
- Energy cart GUI: `ContainerCartEnergy` has two `SlotEnergy` charge slots at (56, 17) and (56, 53). Not ported yet.
- The port: both menus back their slots through `ENTITY_ITEMS` (`Contents.pearls` and `Contents.grid`). Menu validity: the cart lives and the eye is under 8 blocks from it.
- Gaps: the work cart draws the stock panel, not the crafting texture; the grid returns to the feet, not the inventory; the steam locomotive menu is not ported (its state keeps one fuel stack, not six slots).
