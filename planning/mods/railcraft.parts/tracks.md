# RustyRails tracks, signals and detectors (1.4.7 Java)

Source: `assets/decompiled/rustyrails/rustyrails/` (Minecraft 1.4.7). Obfuscated names are translated where the role is clear (`ur` ItemStack, `py` EntityMinecart, `qx` EntityPlayer, `yc` World, `any` TileEntity, `alr` BlockRailBase, `amq` Block). Each fact carries `Class#method`. `UNSURE` marks an inference or a value not read.

Not read: `blocks/tracks/old/*` (skipped by brief), `ItemTrack`, `EnumTrackMeta`, `RustyRailsConfig` (config defaults), `CartUtils`, `LinkageManager`, `Train`, `BlockDetector`, `ItemDetector`, `EntityLocomotive` (`LocoMode`, `LocoSpeed` value lists), `IExplosiveCart`, `PhantomInventory`, `TileStructurePost` connection lists beyond the first three blocks, `api/tracks/TrackRegistry`, `RailTools`.

## 1. The base track

### 1.1 Block and tile

- One block class holds every track: `BlockTrack` (`blocks/tracks/BlockTrack.java`). Its tile is `TileTrack`, registered as `RustyRailsTrackTile` (`BlockTrack#<init>`).
- `TileTrack` holds one `ITrackInstance`. The instance's track id is its `TrackSpec` id (`TileTrack#getId`). NBT stores `trackId` (short) then the instance's own NBT (`TileTrack#writeToNBT`). On load the spec is looked up, a new instance is created from its class, and the instance reads its NBT (`TileTrack#readFromNBT`, `TrackSpec#createInstanceFromSpec`).
- Client sync: `TileTrack#writePacketData` / `readPacketData` pass through to the instance.
- Block bounds: 1 x 0.125 x 1 (flat). Metadata 2 to 5 (climbing) gives 1 x 0.625 x 1 (`BlockTrack#setBlockBoundsBasedOnState`).
- `c(1.05F)` and `b(3.5F)` in `BlockTrack#<init>` set hardness and blast resistance (UNSURE which call is which; the values are what counts).
- Explosion resistance: track default `3.5F` (`TrackInstanceBase#getExplosionResistance`), times 3/5 at the block (`BlockTrack#getExplosionResistance`), so 2.1. Reinforced tracks return `80.0F` (`TrackReinforced#getExplosionResistance`), so 48 at the block.
- Not opaque, not a cube, cannot be replaced by leaves, no creature spawn (`BlockTrack#c`, `#canBeReplacedByLeaves`, `#canCreatureSpawn`).
- Redstone wire connects only to an `ITrackEmitter` (`BlockTrack#canConnectRedstone`).

### 1.2 Interface and defaults

`ITrackInstance` (`api/tracks/ITrackInstance.java`) is the contract. `TrackInstanceBase` (`api/tracks/TrackInstanceBase.java`) gives defaults:

| Method | Default | Source |
|---|---|---|
| `getRailMaxSpeed(cart)` | `0.4F` (replaced by the speed controller in `TrackBaseRustyRails`) | `TrackInstanceBase#getRailMaxSpeed`, `TrackBaseRustyRails#getRailMaxSpeed` |
| `canMakeSlopes()` | `true` | `TrackInstanceBase#canMakeSlopes` |
| `isFlexibleRail()` | `false` | `TrackInstanceBase#isFlexibleRail` |
| `canUpdate()` / `updateEntity()` | `false` / no-op | `TrackInstanceBase#canUpdate` |
| `getTextureIndex()` | the spec's texture index | `TrackInstanceBase#getTextureIndex` |
| `onMinecartPass(cart)` | no-op | `TrackInstanceBase#onMinecartPass` |
| `blockActivated(player)` | crowbar on a reversable track flips `reversed` | `TrackInstanceBase#blockActivated` |
| `onBlockPlaced()` | switch reset, test power, redraw | `TrackInstanceBase#onBlockPlaced` |
| `onBlockPlacedBy(entity)` | reversable: `dir = round(yaw*4/360 + 0.5) & 3`, `reversed = dir is 0 or 1` | `TrackInstanceBase#onBlockPlacedBy` |
| `onNeighborBlockChange(id)` | drops the rail if unsupported; test power | `TrackInstanceBase#onNeighborBlockChange` |
| `getBasicRailMetadata(cart)` | the tile's metadata | `TrackInstanceBase#getBasicRailMetadata` |

Optional interfaces (the track implements what it needs):

| Interface | Adds |
|---|---|
| `ITrackPowered` | `isPowered`, `setPowered`, `getPowerPropagation` (1.4) |
| `ITrackReversable` | `isReversed`, `setReversed`; the crowbar toggles it |
| `ITrackEmitter` | `isTrackPowering`; the block then gives redstone out (`BlockTrack#b`, `#c`, 1.7) |
| `ITrackSwitch` | `isSwitched`, `setSwitched`, `isMirrored`, sign arrows (`TrackSwitch#getRedSignDirection`) |
| `ITrackCustomShape` | collision box, selection box, ray trace (`BlockTrack#e`, `#b_`, `#a`) |
| `ITrackCustomPlaced` | `canPlaceRailAt` (`TrackSuspended#canPlaceRailAt`, `TrackDisposal#canPlaceRailAt`) |
| `ITrackBlocksMovement` | `blocksMovement()`; `BlockTrack#c(world,x,y,z)` returns `!blocksMovement()` (`TrackGated#blocksMovement`) |
| `IPostConnection` | `connectsAt(...)` (`TrackGated#connectsAt`) |
| `IGuiReturnHandler` | GUI data for the embarking, launcher, priming, detector-train and locomotive-speed screens |

### 1.3 Placement

1. Placed by a player: `BlockTrack#a(world,x,y,z,entity)` calls `onBlockPlacedBy`, which sets `reversed` for reversable tracks from the player's yaw (`TrackInstanceBase#onBlockPlacedBy`).
2. Then `BlockTrack#g` calls `onBlockPlaced()` (`TrackInstanceBase#onBlockPlaced`: switch-state reset, then `testPower`).
3. Switches: `TrackSwitchBase#onBlockPlaced` runs `determineTrackMeta` (north-south becomes east-west when rails sit on both sides, and the reverse) and `determineMirror` (`TrackSwitchBase#determineTrackMeta`, `#determineMirror`).
4. Support: the block below must be solid on top; a climbing meta needs solid support on its high side (`TrackInstanceBase#isRailValid`). Unsupported rail is removed on neighbour change (`TrackInstanceBase#onNeighborBlockChange`).
5. Suspended and disposal rails are placed only where supported (1.8 and 2.1).

### 1.4 Power (ITrackPowered)

`TrackInstanceBase#testPower` runs on placement and on neighbour change:

- Powered = the block has redstone power (`world.B(x,y,z)`) OR `testPowerPropagation` finds a powered track of the same spec along the rail.
- Propagation walks one tile at a time in both directions (`isConnectedRailPowered`) for up to `getPowerPropagation()` tiles. A walk stops at a tile that is itself redstone-powered (`testPowered`), and a step up or down is followed when the rail climbs (`isConnectedRailPowered`).
- Propagation distance:

| Tiles | Tracks | Source |
|---|---|---|
| 16 | speed boost, speed transition, control | `TrackSpeedBoost#getPowerPropagation`, `TrackSpeedTransition#getPowerPropagation`, `TrackControl#getPowerPropagation` |
| 8 | slow booster, reinforced booster, coupler, decoupler, whistle, locomotive, limiter | `#getPowerPropagation` of each class (`TrackSlowBooster`, `TrackReinforcedBooster`, `TrackCoupler`, `TrackDecoupler`, `TrackWhistle`, `TrackLocomotive`, `TrackLimiter`) |
| 0 | embarking, disembark, oneway, gated, gated oneway, lockdown, boarding, holding, launcher, priming | `TrackBaseRustyRails#getPowerPropagation` returns 0 (no override) |
| n/a | speed, slow, reinforced and their junction/switch/wye (not `ITrackPowered`, so no redstone at all) | class does not implement `ITrackPowered` |

- A power change notifies the track block, the block below, and the block above when the track climbs (`TrackInstanceBase#testPower`).
- Propagation only passes to tracks of the same spec (`TrackInstanceBase#testPowered`).

### 1.5 Crowbar

- Reversable tracks: a held `IToolCrowbar` that `canWhack` flips `reversed`, marks the block for update, and calls `onWhack` (`TrackInstanceBase#blockActivated`). Returns true only then.
- Tracks that are not reversable ignore the crowbar here. Tracks that override `blockActivated` are listed in the table in Part 2 (gated toggles open, the GUI tracks open a screen, locomotive and limiter cycle a mode).

### 1.6 Drawing

- Sheet: `/rustyrails/client/textures/tracks.png` (`BlockTrack#getTextureFile`, `EnumTrack#<init>`). Block sprite index = `track.getTextureIndex()` (`BlockTrack#d(world,i,j,k,side)`).
- Each `EnumTrack` has a base index (Part 2). Variants add to it. Examples: `TrackOneWay#getTextureIndex` uses base (powered, forward), +1 (unpowered, forward), +2 (powered, reversed), +3 (unpowered, reversed). `TrackSpeedTransition#getTextureIndex` uses the same four states.
- Curved metas (6 and up) on speed, slow and reinforced tracks subtract 16 from the base (`TrackSpeed#getTextureIndex`, `TrackSlow#getTextureIndex`, `TrackReinforced#getTextureIndex`).
- Item icon: `ItemTrack` (not read, UNSURE).

### 1.7 Redstone out

- `BlockTrack#b(world,x,y,z,side)` and `#c(...)` give power only when the track is `ITrackEmitter` and `isTrackPowering()` (UNSURE: which of the two methods is weak versus strong).
- `BlockTrack#canConnectRedstone` is true only for emitters.

### 1.8 Drops, harvesting, placement rules

- Breaking the block drops one item of the same track id (`BlockTrack#getBlockDropped`, `#removeBlockByPlayer`). Quantity 1 (`#quantityDropped`).
- Item meta = track id, item id = track block (`TrackSpec#getItem`, `EnumTrack#getItem`).
- Creative mode does not drop (`removeBlockByPlayer` checks `player.capabilities.isCreativeMode` UNSURE field name).
- Tile missing: log warning and drop a fallback block (`BlockTrack#getBlockDropped`, UNSURE which).
- Creative tab: `EnumTrack.getCreativeList()` (enabled ones only), then any extra registered spec (`BlockTrack#a(id, tab, list)`).
- Speed: `TrackBaseRustyRails#getRailMaxSpeed` calls `speedController.getMaxSpeed(track, cart)` (Part 3).

- Suspended and disposal support (`TrackSuspended`, `TrackDisposal`, verified). "A track" is any `BlockRailBase`: the test `alr.e_` (the base class's static rail test, inherited by `BlockTrack extends alr`) accepts vanilla rails as well as RustyRails's own (UNSURE: the vanilla source is not decompiled, so this is from the obfuscated name). A track at P is supported when it is a track and either the block under P is a solid top, or the block under a track beside P (along its axis) is one; an unloaded tile below counts as supported. A track beside P also supports P, along the same axis. Place (`#canPlaceRailAt`): if neither axis has a supported track beside P, the block under P must have a solid top; otherwise any. Disposal (`TrackDisposal#canPlaceRailAt`): the block under P must be air, then the suspended rule. A suspended or disposal track breaks when it is not supported, on placement (`#onBlockPlaced`) and on a neighbour change (`#onNeighborBlockChange`); the break drops the rail.

### 1.9 Track `-1`

`TrackDefault` is registered as spec `-1` with texture `/terrain.png` index 128 (`EnumTrack` static block). It is the fallback; not in the creative list (`BlockTrack#a`).

## 2. EnumTrack: every track

Columns: entry; tag (`rc.track.<tag>`); module; base sprite index; items per craft (`recipeOutput * 2`); class; shape; what a cart feels; redstone in; crowbar; redstone out. Recipes are in `EnumTrack#registerRecipe` and are not written here.

Module: `TRACKS`, `TRACKS_WOOD`, `TRACKS_HIGHSPEED`, `TRACKS_REINFORCED`, `EXTRAS`, `SIGNALS`, `TRAIN`, `LOCOMOTIVES` (`EnumTrack#<init>`). `isEnabled` needs the module and config flag (`EnumTrack#isEnabled`).

Shape values come from the class: "no slope" = `canMakeSlopes` false (`TrackSwitchBase`, `TrackJunction`, `TrackBufferStop`, `TrackGated`, `TrackSuspended`, `TrackDisposal`). "flexible" = `isFlexibleRail` true (`TrackSpeed`, `TrackSlow`, `TrackReinforced` only). What flexible does to geometry is in `als` (not read, UNSURE).

| EnumTrack | Tag | Module | Sprite | Yields | Class | Shape | Cart effect | Redstone in | Crowbar | Redstone out |
|---|---|---|---|---|---|---|---|---|---|---|
| BOARDING | boarding | TRACKS | 0 | 16 | TrackBoarding | straight, slopes allowed | holds, then launches (2.2) | powered = release | reverses | none |
| HOLDING | holding | TRACKS | 4 | 16 | TrackHolding | straight, slopes allowed | holds, then launches forward (2.3) | powered = release | none | none |
| ONEWAY | oneway | TRACKS | 16 | 16 | TrackOneWay | straight | blocks one direction when powered (2.1) | powered | reverses | none |
| CONTROL | control | TRACKS | 100 | 32 | TrackControl | straight | constant push ±0.02 (2.4) | powered | reverses | none |
| LAUNCHER | launcher | EXTRAS | 36 | 2 | TrackLauncher | reinforced, not flexible | launches to 0.6 (2.5) | powered | opens GUI | none |
| PRIMING | priming | EXTRAS | 68 | 16 | TrackPriming | reinforced, not flexible | primes explosive carts (2.6) | powered | opens GUI | none |
| JUNCTION | junction | TRACKS | 39 | 16 | TrackJunction | straight, no slope | route from yaw (Part 4) | none | none | none |
| SWITCH | switch | SIGNALS | 48 | 16 | TrackSwitch | straight, no slope | switch (Part 4) | lever or motor | reverses | none |
| DISEMBARK | disembarking | TRACKS | 116 | 16 | TrackDisembark | straight | kicks riders off (2.1) | powered | none | none |
| SUSPENDED | suspended | EXTRAS | 253 | 16 | TrackSuspended | no slope, needs support (1.3) | none | none | none | none |
| GATED_ONEWAY | gated.oneway | TRACKS | 132 | 8 | TrackGatedOneWay | straight, gate | forced speed when open (2.1) | powered opens | toggles or reverses | none |
| GATED | gated | TRACKS | 254 | 8 | TrackGated | straight, gate | blocks movement when closed (2.1) | powered opens | toggles or reverses | none |
| SLOW | slow | TRACKS_WOOD | 22 | 32 | TrackSlow | flexible | max 0.12 | none | none | none |
| SLOW_BOOSTER | slow.boost | TRACKS_WOOD | 52 | 16 | TrackSlowBooster | straight, not flexible | boost or stop (2.7) | powered, 8 tiles | none | none |
| SLOW_JUNCTION | slow.junction | TRACKS_WOOD | 38 | 16 | TrackSlowJunction | no slope | max 0.12 | none | none | none |
| SLOW_SWITCH | slow.switch | SIGNALS | 64 | 16 | TrackSlowSwitch | no slope | max 0.12, switch | lever or motor | reverses | none |
| SPEED | speed | TRACKS_HIGHSPEED | 23 | 32 | TrackSpeed | flexible | 0.39 cap or high speed (Part 3) | none | none | none |
| SPEED_BOOST | speed.boost | TRACKS_HIGHSPEED | 20 | 16 | TrackSpeedBoost | straight, not flexible | boost 0.06 (2.8) | powered, 16 tiles | none | none |
| SPEED_TRANSITION | speed.transition | TRACKS_HIGHSPEED | 32 | 16 | TrackSpeedTransition | straight, not flexible | boost 0.04 or cap 0.3 (2.9) | powered, 16 tiles | reverses | none |
| SPEED_SWITCH | speed.switch | SIGNALS | 80 | 16 | TrackSpeedSwitch | no slope | high-speed rules, switch | lever or motor | reverses | none |
| BOARDING_TRAIN | boarding.train | TRAIN | 96 | 16 | TrackBoardingTrain | straight, slopes allowed | as BOARDING, 10-tick delay (2.2) | powered = release | reverses | none |
| HOLDING_TRAIN | holding.train | TRAIN | 148 | 16 | TrackHoldingTrain | as HOLDING | as HOLDING, 10-tick delay (2.3) | powered = release | none | none |
| COUPLER | coupler | TRACKS | 112 | 16 | TrackCoupler | straight | links carts (2.10) | powered, 8 tiles | none | none |
| DECOUPLER | decoupler | TRACKS | 114 | 16 | TrackDecoupler | straight | breaks links (2.10) | powered, 8 tiles | none | none |
| REINFORCED | reinforced | TRACKS_REINFORCED | 24 | 32 | TrackReinforced | flexible, explosion 80 | max 0.499, corners 0.4 | none | none | none |
| REINFORCED_BOOSTER | reinforced.boost | TRACKS_REINFORCED | 164 | 16 | TrackReinforcedBooster | straight, not flexible | boost 0.065 (2.7) | powered, 8 tiles | none | none |
| REINFORCED_JUNCTION | reinforced.junction | TRACKS_REINFORCED | 40 | 16 | TrackReinforcedJunction | no slope | max 0.499 | none | none | none |
| REINFORCED_SWITCH | reinforced.switch | TRACKS_REINFORCED | 128 | 16 | TrackReinforcedSwitch | no slope | max 0.499, switch | lever or motor | reverses | none |
| BUFFER_STOP | buffer.stop | TRACKS | 180 | 16 | TrackBufferStop | no slope, custom box | none (2.11) | none | reverses | none |
| DISPOSAL | disposal | TRACKS | 252 | 16 | TrackDisposal | no slope | dismounts, 40-tick mount block (2.1) | none | none | none |
| DETECTOR_DIRECTION | detector.direction | TRACKS | 144 | 16 | TrackDetectorDirection | straight | redstone while a cart passes (Part 6) | none | reverses | 3 ticks per pass |
| EMBARKING | embarking | TRACKS | 196 | 16 | TrackEmbarking | straight | pulls entities onto the cart (2.1) | powered | opens GUI | none |
| WYE | wye | TRACKS | 160 | 16 | TrackWye | no slope | route (Part 4) | lever or motor | none | none |
| SLOW_WYE | slow.wye | TRACKS | 162 | 16 | TrackSlowWye | no slope | max 0.12 | lever or motor | none | none |
| REINFORCED_WYE | reinforced.wye | TRACKS | 176 | 16 | TrackReinforcedWye | no slope | max 0.499 | lever or motor | none | none |
| SPEED_WYE | speed.wye | TRACKS | 178 | 16 | TrackSpeedWye | no slope | high-speed rules | lever or motor | none | none |
| LOCKDOWN | lockdown | TRACKS | 228 | 16 | TrackLockdown | straight | holds one cart (2.9) | unpowered holds, powered releases | none | none |
| LOCKDOWN_TRAIN | lockdown.train | TRAIN | 244 | 16 | TrackLockdownTrain | straight | holds a train (2.9) | as LOCKDOWN | none | none |
| WHISTLE | whistle | LOCOMOTIVES | 54 | 16 | TrackWhistle | straight | locomotive whistles (2.12) | powered, 8 tiles | none | none |
| LOCOMOTIVE | locomotive | LOCOMOTIVES | 192 | 16 | TrackLocomotive | straight | sets locomotive mode (2.12) | powered, 8 tiles | cycles mode | none |
| LIMITER | limiter | LOCOMOTIVES | 224 | 16 | TrackLimiter | straight | sets locomotive speed (2.12) | powered, 8 tiles | cycles mode | none |

Shape and sprites are from the classes. Sprite indices are the base of the variant set. Redstone "lever or motor" means `TileSwitchLever` / `TileSwitchMotor` drive `setSwitched` (Part 5).

Legacy tiles (`EnumTrack` constructor `tile` argument, e.g. `TileRailBoarding`) exist only for the old format; the modern block uses `TileTrack` (UNSURE whether the legacy classes are still reached).

### 2.1 Oneway, gate, disembark, disposal, embarking

- **Oneway** (`TrackOneWay#onMinecartPass`): only when powered. A cart moving toward the blocked side is centred on the rail axis and its speed is reflected at 0.49 times. Meta 0, 4, 5 use `cart.y`; meta 1, 2, 3 use `cart.w`. Reversed flips the blocked side.
- **Gated** (`TrackGated`): open = powered OR player-opened (`TrackGated#isGateOpen`). A closed gate blocks movement (`blocksMovement`). Its collision box is a 0.25-thick wall 1.5 tall in meta 0 (east-west wall) or meta 1 (`TrackGated#getCollisionBoundingBoxFromPool`), and no box when open. Opening or closing plays sound 1003 (`TrackGated#playSound`). `blockActivated`: a crowbar reverses (inherited); anything else toggles open and returns true (`TrackGated#blockActivated`).
- **Gated oneway** (`TrackGatedOneWay#onMinecartPass`): while open, a cart is forced to at least 0.2 speed. Meta 0 uses `cart.y`, meta 1 uses `cart.w`. Reversed flips the sign.
- **Disembark** (`TrackDisembark#onMinecartPass`): powered and a rider present: the rider is dismounted, and the cart's `MountPrevention` tag is set to 40 ticks.
- **Disposal** (`TrackDisposal#onMinecartPass`): no redstone. Any rider is dismounted and placed 2 blocks below, and `MountPrevention` is set to 40. Extends `TrackSuspended`. Placed only where the block below is air (`#canPlaceRailAt`).
- **Embarking** (`TrackEmbarking#onMinecartPass`): powered, cart empty, and mount prevention 0. Picks one random entity in a box of radius `area` (default 2, clamped to 1 to 5 by `#setArea`). Skips when the entity is a player holding a crowbar or sneaking (`player.ah()`, UNSURE), or the entity class is in the excluded set (7 classes, UNSURE which). The entity is teleported to the cart and mounted. Crowbar opens the `TRACK_EMBARKING` GUI and whacks it (`#blockActivated`). The GUI sends the radius back (`#readGuiData`).

### 2.2 Boarding and boarding train

`TrackBoarding extends TrackLockingBase` (Part 2.9 explains the lock).
- Hold: unpowered with delay 0 locks the first cart (`onMinecartPass`). Its velocity is zeroed and it is centred on the rail.
- Release: powered (or delay above 0): the locked cart gets a boost along the axis: `START_BOOST` 0.04 if the cart is still, otherwise `BOOST_FACTOR` 0.06 scaled by the cart's share of its speed on that axis. East-west (meta 1 to 3) adds to `cart.w` (subtracts when reversed). North-south (0, 4, 5) subtracts from `cart.y` (adds when reversed).
- Texture: unpowered with delay 0 = base+1 (reversed +3); otherwise base (reversed +2).
- Boarding train: delay 10, and `checkCart` resets the delay to 10 each pass (`TrackBoardingTrain#getDelayTime`, `#checkCart`).

### 2.3 Holding and holding train

`TrackHolding extends TrackLockingBase`.
- Same hold as boarding (Part 2.2). Release pushes forward in `launchForward` (boolean, default true) instead of the sign of the rail. `launchForward` is set from the cart's current velocity sign when the cart's speed is above `DIR_THRESHOLD` 0.01 (`#setLaunchDirection`). `checkCart` resets the delay to 0 for a new cart and sets `reset = 10` each pass; `reset` counts down in `updateEntity`.
- Holding train: delay 10, and `checkCart` sets `reset = 20` and re-takes the lock when the cart changes (`TrackHoldingTrain#checkCart`).

### 2.4 Control

`TrackControl` (propagation 16). Each pass a cart on an east-west (meta 1 to 3) or north-south (meta 0, 4, 5) track gets a ±0.02 push. The push sign is `powered XOR reversed` and flips with the cart's direction, so the rail speeds the cart up or slows it down depending on direction. Texture: `powered XOR reversed` gives base+1. The exact sign rule per direction was read but not traced for every case (UNSURE).

### 2.5 Launcher

`TrackLauncher extends TrackReinforced` (controller Reinforced). `launchForce` (byte) default 5, minimum 5, maximum `RustyRailsConfig.getLaunchRailMaxForce()` (UNSURE value) (`#setLaunchForce`).
- Powered: speed along motion is set to 0.6 (`Math.copySign` on each axis above 0.01). Air speed limits: lateral 0.6, vertical 0.5. Air drag 0.99999. Vertical velocity `cart.x = launchForce * 0.1`. Tag `Launched` = 1. `setCanUseRail(false)` (the cart leaves the rail). Impulse upward 1.5 (`cart.d(...)`, UNSURE name).
- Crowbar opens `TRACK_LAUNCHER` and whacks (`#blockActivated`). GUI carries `launchForce`.
- Texture: unpowered base+1.

### 2.6 Priming

`TrackPriming extends TrackReinforced`. Fuse (short) default 80, range 0 to 500 (`#setFuse`).
- Powered: any `IExplosiveCart` passing gets `setFuse(fuse)` and `setPrimed(true)` (`#onMinecartPass`).
- Crowbar opens `TRACK_PRIMING`. GUI carries the fuse.
- Texture: unpowered base+1.

### 2.7 Boosters

Slow booster (`TrackSlowBooster`, propagation 8) and reinforced booster (`TrackReinforcedBooster`, propagation 8) share one algorithm:

| Constant | Slow booster | Reinforced booster |
|---|---|---|
| Boost per tick along motion | 0.04 | 0.065 |
| Start kick at a wall | 0.02 | 0.02 |
| Stall threshold (unpowered) | 0.03 | 0.03 |
| Unpowered decay | speed x0.5, vertical 0 | speed x0.5, vertical 0 |

- Powered and moving (speed > 0.01): boost along motion.
- Powered and stopped: a solid block on the low side pushes the cart away from it (0.02). East-west looks at x-1 / x+1, north-south at z-1 / z+1 (`#onMinecartPass`).
- Unpowered: speed below 0.03 stops the cart; faster carts lose half their speed.
- Texture: unpowered base+1.
- Flexible: no.

### 2.8 Speed boost

`TrackSpeedBoost extends TrackSpeed`. First `testCartSpeedForBooster` (Part 3), then:
- Powered and speed > 0.01: velocity += 0.06 along motion on each axis.
- Unpowered and cart flagged `HighSpeed`: locomotives forced idle 20 ticks, velocity x0.65 on each axis, vertical 0.
- Unpowered otherwise: each axis clamped to 0.38 keeping its sign.
- Not flexible. Propagation 16.

### 2.9 Speed transition, lockdown

Speed transition (`TrackSpeedTransition extends TrackSpeed`, propagation 16):
- Reversed flag and the rail axis decide the direction. A powered cart moving in the boost direction gets +0.04 along motion (`boostCartSpeed`). Otherwise `slowOrNormalCartSpeed`.
- Slow: `slowCartSpeed` is x0.65 on each axis and locomotives idle 20 ticks. Normal: each axis clamped to 0.3.
- Unpowered and flagged `HighSpeed`: slow on the wrong-way case, vertical 0.
- Unpowered otherwise: normal (clamp 0.3).
- Texture: 4 variants (base is powered and forward; +1 unpowered forward; +2 powered reversed; +3 unpowered reversed).

Lockdown (`TrackLockdown`, `TrackLockdownTrain`; base `TrackLockingBase`):
- Unpowered with delay 0: the first cart over the track is locked. Velocity zeroed, centred on the rail (`TrackLockdown#onMinecartPass`). It stays locked.
- Powered: delay is set to `getDelayTime()` each tick. Lockdown: 3 ticks. Lockdown train: 10 ticks (`TrackLockdownTrain#getDelayTime`). When delay reaches 0 the cart is released (`#updateEntity`).
- `releaseCart()` (no argument): delay = 10.
- `checkCart`: a different cart while delay > 0 replaces the lock. Lockdown train resets delay to 10 each pass (`TrackLockdownTrain#checkCart`).
- Lockdown train locks a whole train through `Train.addLockingTrack` (`TrackLockingBase#lockCart`); lockdown locks one cart.
- Texture: unpowered and delay 0 = base+1.
- Crowbar: not handled (not reversable).

### 2.10 Coupler and decoupler

- Coupler (`TrackCoupler#onMinecartPass`): powered, links the cart to the previously tagged cart (`LinkageManager.createLink`), then tags this cart.
- Decoupler (`TrackDecoupler#onMinecartPass`): powered, breaks the cart's links (`breakLinks`).
- Texture: powered base, unpowered base+1.

### 2.11 Buffer stop

`TrackBufferStop`: reversable (crowbar flips). Texture +1 when reversed. Collision box inset 1/16 on the sides, full height from the block base. Selection box inset 3/16, top at 11/16 (`TrackBufferStop#getCollisionBoundingBoxFromPool`, `#getSelectedBoundingBoxFromPool`). No slope. It does not override `onMinecartPass`; any stopping comes from the collision box and the block (UNSURE).

### 2.12 Whistle, locomotive, limiter

- Whistle (`TrackWhistle`): powered and the cart is an `EntityLocomotive` -> `whistle()`. Texture: powered base, unpowered base+1. Propagation 8.
- Locomotive (`TrackLocomotive`): crowbar increments `mode` (a byte, no cap; the index is `mode % LocoMode count`) and syncs (`#blockActivated`). Powered and a locomotive: `setMode(LocoMode.VALUES[mode % count])`. Texture: powered base + mode index; unpowered base + 16 + mode index. Propagation 8.
- Limiter (`TrackLimiter`): crowbar increments `mode`. Powered and a locomotive: `setSpeed(LocoSpeed.VALUES[mode % count])`. Texture: powered base + mode index; unpowered base - 16 + 3. Propagation 8.
- `LocoMode` and `LocoSpeed` value lists: not read (UNSURE).

## 3. Speed controllers

Package `blocks/tracks/speedcontroller/`. Set in each track's constructor.

| Controller | Used by | Top speed (cart units per tick) | Notes |
|---|---|---|---|
| `SpeedController` (default) | any track without its own | 0.4 | `SpeedController#getMaxSpeed` |
| `SpeedControllerSlow` | slow, slow booster, slow junction, slow switch, slow wye | 0.12 | `SpeedControllerSlow#getMaxSpeed` |
| `SpeedControllerReinforced` | reinforced, reinforced booster, junction, switch, wye, launcher, priming | 0.499 straight; 0.4 on the four corner metas | sets `cart.setMaxSpeedRail(0.499)` on every call (`SpeedControllerReinforced#getMaxSpeed`) |
| `SpeedControllerHighSpeed` | speed, speed boost, speed transition, speed switch, speed wye | `RustyRailsConfig.getMaxHighSpeed()` (UNSURE value); 0.45 on a slope or within 2 tiles of one | `SpeedControllerHighSpeed#speedForCurrentTrack`, `#speedForNextTrack` |

Speed and safety rules (`TrackSpeed`):
- Plain speed track: a cart without the `HighSpeed` NBT flag is clamped to 0.39 on each axis (`TrackSpeed#testCartSpeedForBasic`). With the flag, `testSafety` runs.
- Booster rule (`TrackSpeed#testCartSpeedForBooster`): cart without the flag, track safe, and cart faster than 0.39 on an axis -> that axis set to 0.4, flag `HighSpeed` set, and `cart.setMaxSpeedRail(RustyRailsConfig.getMaxHighSpeed())`. Unsafe track: nothing happens.
- Flagged cart on an unsafe track is exploded (`TrackSpeed#testSafety`, `CartUtils.explodeCart`).
- Safe (`TrackSpeed#isTrackSafeForHighSpeed`): the track must be straight (not a corner or slope). Along its axis, one side and the other side must each have a high-speed track or air at the same height, one tile up, or one tile down (`#isTrackHighSpeedCapable`, air counts as capable). `TrackTools#isHighSpeedTrackAt` checks the controller type.

Unknown: `RustyRailsConfig.getMaxHighSpeed()` and `CartUtils.explodeCart` power and effect (UNSURE).

## 4. Switch, wye, junction and their levers

### 4.1 Switch base (`TrackSwitchBase`)

- `locked` and `sprung` are byte countdowns of 20 ticks (`SPRING_DURATION` = 20) updated each tick (`TrackSwitchBase#updateEntity`).
- `shouldLockSwitch` (subclass) is true when a cart is within 0.3 of the lock point: `locked = 20`. For `TrackSwitch`, the lock point is one tile past the switch on the route side (`TrackSwitch#shouldLockSwitch`). `TrackWye` uses the opposite side (`TrackWye#shouldLockSwitch`).
- `shouldSpringSwitch` (subclass): a cart within 0.3 of the spring point throws the switch back to its default route for 20 ticks (`sprung = 20`) when not locked.
- `isSwitched() = !isLocked() && (switched || isSprung())` (`TrackSwitchBase#isSwitched`).
- `setSwitched` and each state change call `sendUpdateToClient`.
- `canUpdate()` is true.

### 4.2 Switch (`TrackSwitch`)

- Route: when switched, `getBasicRailMetadata` gives a corner meta chosen from `mirrored` and `reversed` (`TrackSwitch#getBasicRailMetadata`). Not switched: the straight meta.
- Texture: base; +2 if reversed; +1 if switched.
- Crowbar flips `reversed` (ITrackReversable).
- Sign arrows: `getRedSignDirection` and `getWhiteSignDirection` return NORTH, SOUTH, EAST, WEST, NORTH_SOUTH or EAST_WEST from meta, switched and reversed (`TrackSwitch#getRedSignDirection`, `#getWhiteSignDirection`).

### 4.3 Wye (`TrackWye`)

- Two routes from one input, no reverse. `getBasicRailMetadata` gives a corner from `mirrored` and `switched` (`TrackWye#getBasicRailMetadata`).
- Texture: base, +1 when switched.
- Sign arrows from meta and mirrored (`TrackWye#getRedSignDirection`, `#getWhiteSignDirection`).
- No crowbar action (not reversable).

### 4.4 Junction (`TrackJunction`)

- No cart: north-south. With a cart: yaw (mod 180, made positive) between 45 and 135 gives north-south, otherwise east-west (`TrackJunction#getBasicRailMetadata`).
- No switch state. Texture fixed. No slope.

### 4.5 Levers and motors

`TileSwitchBase` (`blocks/signals/`) is the common base: it finds the adjacent switch track on sides 2 to 5 (`#findTrack`) and calls `setSwitched` on it (`#switchTrack`). It plays piston sounds when the track's state changes (`tile.piston.in` / `tile.piston.out`, `#g`). Its collision box is x 0.2 to 0.8, y 0 to 0.4, z 0.2 to 0.8 (`#getCollisionBoundingBoxFromPool`); its selection box goes to 0.8 in height. It needs support (`EnumSignal`).

- **Switch lever** (`TileSwitchLever`, `SWITCH_LEVER`): right click toggles `powered` and sets the switch to `powered` (`#blockActivated`).
- **Switch motor** (`TileSwitchMotor`, `SWITCH_MOTOR`): a receiver (Part 5). It keeps a bool for each `SignalAspect` (default: RED true, `TileSwitchMotor#<init>`). The switch state is `switchAspect || powered`, where `switchAspect` is true when the receiver's aspect is one of the chosen aspects and `powered` is redstone (`#isBeingPowered`: strong, weak, or a redstone neighbour). Crowbar opens the `SWITCH_MOTOR` GUI (`#blockActivated`). Redstone input connects (`#canConnectRedstone`).

### 4.6 Elevator track (`BlockTrackElevator`)

A separate ladder-style block, not a `TrackSpec`.
- Facing = metadata 2 to 5 (`getLadderFacingMetadata` = meta & 7). Bounds: a 0.125 slab on the wall side (`#a(world,i,j,k)`).
- Placement needs a solid wall on the facing side (`#b`, `#a(world,...,side,...)` returns the facing).
- Powered bit = meta & 8 (`#getPoweredBit`). Texture `cl + 1` unpowered, `cl` powered (`#a(side, meta)`).
- Climbing: a cart in the column is moved up with `CLIMB_UP_VELOCITY` 0.2 or down with `CLIMB_DOWN_VELOCITY` -0.3 (`#minecartInteraction`). Riding velocity: `RIDE_UP_VELOCITY` 0.4 and `RIDE_DOWN_VELOCITY` -0.4. A cart on an empty landing falls with `FALL_DOWN_CORRECTION` 0.04. Each interaction sets cart tag `elevator` = 20 ticks.
- Rail under the elevator: a rail whose `canMakeSlopes` is true gets a slope meta on the matching side (`#g`).
- The `pushMinecartOntoRail` and `isOffloadRail` helpers were not fully read (UNSURE for edge cases).

## 5. Signals

### 5.1 Blocks, items, and the EnumSignal table

`EnumSignal` (`blocks/signals/EnumSignal.java`): one block `RustyRailsBlocks.getBlockSignal()`, meta = ordinal (`EnumSignal#getItem`). Texture indices are in `tracks`/`signals` sheets (primary index is the sprite; secondary is the second sheet index; UNSURE which sheet each uses).

| EnumSignal | Tag | Module | Primary tex | Secondary tex | Hardness | Needs support | Tile | Notes |
|---|---|---|---|---|---|---|---|---|
| BLOCK_SIGNAL | block.signal | SIGNALS | 55 | 55 | 8 | no | TileSignalBlockSignal | lamp head, pairs with its paired block signal |
| DUAL_HEAD_BLOCK_SIGNAL | block.signal.dual | SIGNALS | 56 | 56 | 8 | no | TileSignalDualHeadBlockSignal | top = own aspect, bottom = receiver aspect |
| DISTANT_SIGNAL | distant | SIGNALS | 55 | 55 | 8 | no | TileSignalDistantSignal | receiver only |
| DUAL_HEAD_DISTANT_SIGNAL | distant.dual | SIGNALS | 56 | 56 | 8 | no | TileSignalDualHeadDistantSignal | two-aspect receiver |
| SWITCH_LEVER | switch.lever | SIGNALS | 42 | 42 | 8 | yes | TileSwitchLever | redstone-free switch control |
| SWITCH_MOTOR | switch.motor | SIGNALS | 42 | 42 | 8 | yes | TileSwitchMotor | switch from aspect or redstone |
| BOX_CONTROLLER | box.controller | SIGNALS | 88 | 119 | 3 | yes | TileBoxController | 1 receiver |
| BOX_RECEIVER | box.receiver | SIGNALS | 88 | 120 | 3 | yes | TileBoxReceiver | 1 controller, redstone out |
| BOX_CAPACITOR | box.capacitor | SIGNALS | 88 | 101 | 3 | yes | TileBoxCapacitor | holds a pulse |
| BOX_BLOCK_RELAY | box.block.relay | SIGNALS | 88 | 117 | 3 | yes | TileBoxBlockRelay | relay for block signal pairs |
| METAL_POST / WOOD_POST / STONE_POST | post.* | none (deprecated) | 240 / 87 / 103 | | 3 | no | TileStructure*Post | deprecated; convert to the post block |

Creative list (`EnumSignal` static): SWITCH_LEVER, SWITCH_MOTOR, BLOCK_SIGNAL, DISTANT_SIGNAL, DUAL_HEAD_BLOCK_SIGNAL, DUAL_HEAD_DISTANT_SIGNAL, BOX_BLOCK_RELAY, BOX_CONTROLLER, BOX_RECEIVER, BOX_CAPACITOR.

Enabled only with the module loaded and the config flag (`EnumSignal#isEnabled`).

### 5.2 Pairing: tuner and surveyor

Tuner (`ItemSignalTuner`, `rc.tool.signal.tuner`; `ItemSignalTuner#a(...)`):
- First use on a controller (`IControllerTile`: block signal, controller box, block relay) starts pairing and stores its dim/x/y/z in the item's `tag`. Message `gui.tuner.start`. Controller gets `startPairing`.
- Second use on a receiver (`IReceiverTile`: distant, dual distant, dual head block signal, switch motor, receiver box) registers the receiver with the stored controller (`controller.registerReceiver`), calls `endPairing`, message `gui.tuner.success`. The item is cleared.
- Use on the same controller again: stop (`gui.tuner.stop`). Stored controller gone: `gui.tuner.abandon.gone`. Chunk not loaded: `gui.tuner.abandon.chunk`.
- Pairing happens only on the host (`Game.isHost`).
- No distance limit appears in the pairing code. The stored controller must be in a loaded chunk (`world.f(...)`), and the pair must not be the same tile.
- Verified tuner (`ItemSignalTuner#a`): a controller tapped with another stored overwrites the stored one and calls `startPairing` (the old one is not stopped). The same controller again stops and clears the item. A receiver tapped with nothing stored does nothing and keeps the item. A receiver tapped with a stored controller: if that tile is a controller it registers the receiver and clears the item; otherwise it clears the item with `gui.tuner.abandon.gone` when the chunk is loaded, or `.chunk` when not.

Surveyor (`ItemSignalBlockSurveyor`, `rc.tool.surveyor`; `ItemSignalBlockSurveyor#a(...)`):
- Works on an `ISignalBlockTile` (block signal, block relay). First use requires a track found near it (`SignalBlock#getTrackLocation`), else "No rail found near ...". Stores `signalDim/x/y/z` and starts the block survey.
- Second use on another signal block: `SignalBlock#createSignalBlock` pairs them both ways if both have a track and `TrackTools.areTracksConnectedAlongAxis` is true between their track positions. Message "Successfully defined Signal Block"; otherwise "Signal Block is not valid".
- Same tile again: "Signal Block Survey abandoned". First tile gone: "First Signal no longer exists, abandoning Survey". Not loaded: "First Signal is not in a loaded Chunk".
- Track search (`SignalBlock#locateTrack`): tests the signal's own column and the tiles at offsets 1 and 2 in x and z, each for a track from `y+2` down to `y-3` (`#testForTrack`, `jj` from -2 to 3). The first one found is used.
- Verified order (`SignalBlock#locateTrack`): offsets (0,0), (-1,0), (+1,0), (0,-1), (0,+1), (-2,0), (+2,0), (0,-2), (0,+2). An unloaded tile in a column ends the search as UNKNOWN (`testForTrack` checks `world.f` first).
- Verified surveyor (`ItemSignalBlockSurveyor#a`, `SignalBlock#createSignalBlock`): no track near the tapped signal gives "No rail found", nothing else. A pair needs both tracks and `TrackTools#areTracksConnectedAlongAxis`: the tracks share an x or z line, and walking from one to the other, each loaded tile with no track is stepped over one block down onto track, or one block up onto track; otherwise not connected. There is no other walk. A failed pair ("Signal Block is not valid") keeps the item. A first tile that is gone and in a loaded chunk clears it; one in an unloaded chunk keeps it. The same tile again abandons and clears.

Pair limits (`AbstractPair` maxPairings):
- Simple controller: 1 receiver (`SimpleSignalController` 1). Simple receiver: 1 controller (`SimpleSignalReceiver` 1). Dual receiver: 2 (`DualSignalReceiver` 2).
- Block signal: 1 paired block (`SignalBlockSimple` 1). Block relay: 2 (`SignalBlockRelay` 2).
- Pairings are validated every 128 ticks (`AbstractPair#tickServer`, `PAIR_CHECK_INTERVAL` 128). A block signal's track check runs every 2048 ticks (`SignalBlock#tickServer`).
- Signal update interval: `RustyRailsConfig.getSignalUpdateInterval()` (UNSURE value).
- Verified: `AbstractPair#addPairing` never refuses; past the max it drops the oldest pairing. `SignalController#registerReceiver` and the tuner do no count check.

### 5.3 How a block of track is watched

`SignalBlock` (`blocks/signals/SignalBlock.java`) is the logic used by block signals and relays:
- `determineAspect(otherCoord)`: if waiting for retest or being paired -> BLINK_YELLOW. If not paired -> BLINK_RED. Else `mostRestrictive(myAspect, otherAspect)`, where `otherAspect` is the other signal's `getSignalAspectForPair(me)`, default GREEN.
- `determineMyAspect(otherCoord)`: the track box is the bounding box of the two track locations (`x1..x2+1`, `y1..y2+1`, `z1..z2+1`). `zAxis` is true when the tracks are more apart in z than x. Carts inside the box:
  - a cart with `|w| < 0.08` and `|y| < 0.08` (stopped) -> RED.
  - a cart moving toward this signal past the midpoint (`cart.y` or `cart.w` sign) -> RED.
  - any other cart -> YELLOW.
  - no carts -> GREEN.
  - no track location for either side -> RED.
- Verified box (`SignalBlock#determineMyAspect`): the carts are `CartTools#getMinecartsIn` over the box `[min, max+1)` of the two track positions (entities whose box overlaps it). A cart whose motion x and motion z are both under 0.08 gives RED first. With `zAxis` (|dx| < |dz|), a cart whose z is past the line at 3 blocks from this track toward the other track, moving back toward this signal (z motion sign wrong), gives RED; the x axis is the same with x and x-motion. Any other cart gives YELLOW. No carts gives GREEN. The Java has no walk: the box is the only occupancy test.
- Validity: a track between two signals must still be connected (`isSignalBlockValid`). Invalid pairs wait for one retest, then are dropped (`#tickServer`).
- The track is found by `testForTrack` (5.2), then rechecked: if the track is gone, `INVALID`.

Aspect combination:
- `SignalAspect` order (`api/signals/SignalAspect.java`): GREEN (0), YELLOW and BLINK_YELLOW (1), RED and BLINK_RED (2), OFF (3).
- `mostRestrictive(a, b)`: null rules; OFF with anything not OFF returns RED. Otherwise the higher ordinal wins, so RED beats YELLOW beats GREEN. Blink variants rank with their steady ones.
- `isLit`: OFF is unlit; blinks are lit only when `isBlinkOn()` (a global flag toggled by `invertBlinkState`) (`SignalAspect#isLit`). Light value 5 when lit (`TileSignalBase#getLightValue`, `Signals#isAspectLit`), otherwise 0.
- Texture offset per aspect: `getTextureOffset` (GREEN 0, YELLOW 1, RED 2, OFF 3).
- Verified order (`SignalAspect` declaration): GREEN, BLINK_YELLOW, YELLOW, BLINK_RED, RED, OFF. `mostRestrictive` (`SignalAspect#mostRestrictive`): both null gives RED, one null gives the other, OFF with anything (OFF too) gives RED, otherwise the higher declaration ordinal wins. So YELLOW beats BLINK_YELLOW and RED beats BLINK_RED. Blinks share their steady aspect's texture offset.
- Verified block aspect (`SignalBlock#determineAspect`): waiting or being paired gives BLINK_YELLOW; unpaired gives BLINK_RED; otherwise `mostRestrictive(myAspect, otherAspect)`, where otherAspect is GREEN when there is no other signal.

### 5.4 Each signal tile

Common (`TileSignalBase`): facing set by a wrench on a horizontal side (`#blockActivated`, toggles to opposite when the same side is used again), or the side nearest the player when placed (`#onBlockPlacedBy`). Full-cube selection, head collision box x and z 0.15 to 0.85 (`BOUNDS` 0.15).

- **Block signal** (`TileSignalBlockSignal`): a `SimpleSignalController` drives its paired receivers, and a `SignalBlockSimple` supplies the aspect. Aspect = the controller aspect, set each tick to `signalBlock.getSignalAspect()`, or BLINK_YELLOW while being paired. Sends update on change. Shape: head with bounds y 0.35 to 1 (`TileSignalBase#setBlockBoundsBasedOnState`, 0.15 wide).
- **Distant signal** (`TileSignalDistantSignal`): a `SimpleSignalReceiver`. Aspect is the paired controller's aspect. Unpaired: BLINK_RED. Being paired: BLINK_YELLOW. Shape: head as above.
- **Dual head block signal** (`TileSignalDualHeadBlockSignal`, extends block signal): top aspect = the block signal's own aspect; bottom aspect = its receiver's aspect (`#getBottomAspect`). Full-height collision y 0 to 1. Light 5 if either is lit.
- **Dual head distant signal** (`TileSignalDualHeadDistantSignal`): a `DualSignalReceiver`. Top = aspect from the first paired controller, bottom = from the second (`DualSignalReceiver#onControllerAspectChange` compares the first pair coordinate). Pairs with 0 or 1 controllers are forced to BLINK_RED on the missing side. Full-height collision y 0 to 1, selection box to 0.85 wide. Light 5 if either is lit.
- **Controller box** (`TileBoxController`, `BOX_CONTROLLER`): a `SimpleSignalController` with one receiver. Aspect = `powered ? poweredAspect : defaultAspect` (defaults GREEN and RED; GUI sets them), then `mostRestrictive` with the aspects of adjacent box tiles that `canTransferAspect()` (sides 2 to 5, `#determineAspect`). Powered = strong or weak redstone at its block or at the block below, or redstone wire on a neighbour (`#onNeighborBlockChange`, UNSURE which block id `amq.ay` is). Right click: sneaking gives nothing; holding a tuner pairs (`super.blockActivated`); otherwise opens `BOX_CONTROLLER` GUI. Box shape: bounds x and z 0.1 to 0.9, y 0 to 0.95 (`TileBoxBase#setBlockBoundsBasedOnState`).
- **Receiver box** (`TileBoxReceiver`, `BOX_RECEIVER`): a `SimpleSignalReceiver` with one controller. `powerOnAspects` is a bool per aspect, default GREEN only; the GUI sets it (`#readGuiData`). Gives redstone out on sides where the neighbour is not a box (`#isPoweringTo`) when the current aspect is on. `canTransferAspect` true. Right click: opens `BOX_RECEIVER` GUI, sneaking gives nothing, tuner pairs.
- **Capacitor box** (`TileBoxCapacitor`, `BOX_CAPACITOR`): when a neighbouring box `isEmitingRedstone`, `ticksPowered = ticksToPower` (default 200 ticks, 10 seconds; GUI sets it). It counts down; while > 0 it gives redstone out and aspect RED, otherwise OFF. At 0 it notifies neighbours (`#onNeighborStateChange`, `#g`).
- **Block relay box** (`TileBoxBlockRelay`, `BOX_BLOCK_RELAY`): a `SignalBlockRelay` (2 pairs) for block-signal logic plus a `SimpleSignalController`. Aspect = the controller aspect. Redstone out when the aspect is in `powerOnAspects` (default GREEN). Right click: holding tuner or surveyor -> pair (`super.blockActivated`); otherwise opens `BOX_RELAY` GUI.
- **Structure posts** (`TileStructurePost`, deprecated): connect to neighbours by `canConnect` / `noConnect` sets. Collision box 0.15 to 0.85, up to 1.5 tall when no post or solid block above or below. They turn into the post block (`EnumPost.WOOD`, `STONE`, `METAL`) on tick.

- Verified capacitor (`TileBoxCapacitor#onNeighborStateChange`, `#g`, `#getBoxSignalAspect`): a neighbour with `isEmitingRedstone` sets `ticksPowered` to `ticksToPower` and notifies. The count falls by one a tick on the host, and at 0 the neighbours are told. Aspect RED while above 0, else OFF. Base boxes emit false, so a capacitor is only charged by a receiver or relay whose aspect is in its `powerOnAspects`.
- Verified switch motor (`TileSwitchMotor#g`, `#isSwitchAspect`): `switchAspect` is `switchOnAspects[current aspect]`. When it changes, the track is set to `switchAspect || powered`. Nothing else sets it. `switchOnAspects` is one bit per aspect, set on its screen (`readGuiData`), which a crowbar whack opens (`#blockActivated`, `EnumGui.SWITCH_MOTOR`).
- Verified redstone (`TileBoxReceiver#isPoweringTo`, `TileBoxBlockRelay#isPoweringTo`, `TileBoxCapacitor#isPoweringTo`): each returns a boolean per side. The side is off when the neighbour on it is a box (`TileBoxBase`). The receiver and relay are on when their aspect is in `powerOnAspects`, the capacitor while `ticksPowered > 0`. No strength is in the Java; the level is the engine's.

### 5.5 Redstone summary

| Tile | Redstone in | Redstone out |
|---|---|---|
| Block signal, distant, dual heads | none (`TileSignalFoundation#canConnectRedstone` false) | none |
| Switch lever | sets state from its own toggle (not redstone) | none |
| Switch motor | redstone at its block (`#isBeingPowered`) and redstone neighbours | none |
| Controller box | strong or weak at block, below, or a redstone-wire neighbour | none, controls aspect |
| Receiver box | none (aspect comes from controller) | per aspect (`powerOnAspects`), on non-box sides |
| Capacitor box | neighbouring receiver emitting | while counting down, on non-box sides |
| Block relay box | none | per aspect (`powerOnAspects`), on non-box sides |

## 6. Cart detectors

### 6.1 Base (`TileDetector`, `blocks/detector/`)

- Detectors read carts within 0.2 of the block on all sides (`TileDetector#getCarts`, `CartTools#getMinecartsOnAllSides`).
- `testForCarts` by detector kind (`BlockDetector.Detector` metadata, values from `TileDetector#testForCarts`):

| Kind | True when |
|---|---|
| ANY | any cart |
| EMPTY | a cart that can be ridden with no rider |
| MOB | a rider of a hostile-mob class (`qe`, UNSURE which) |
| POWERED | `cart.isPoweredCart()` |
| PLAYER | a player rides the cart |
| EXPLOSIVE | an `IExplosiveCart` |
| ENERGY | an `EntityCartEnergy` |
| AGE | a rider that is ageable (`ln`) and not a baby, or any other rider |

- Output: each update (`updateInterval()`; base 0 = every tick), if the state changed, sets `powered`, sends update, marks the detector block for update, and notifies neighbours on the detector's `direction` side (`TileDetector#g`, `MiscTools.notifyBlocksOfNeighborChangeOnSide`). Default direction is UP; a wrench sets it (`#wrenchCanSetFacing`, `#setFacing`).
- Right click on the base detector: no GUI (`#blockActivated` returns false).
- `SENSITIVITY` 0.2 is the reach.

### 6.2 Subtypes

| Tile | Update interval | Screen | Filter | Test |
|---|---|---|---|---|
| `TileDetectorAdvanced` (9 filter slots, `TileDetectorFilter(9)`) | 0 | `DETECTOR_ADVANCED` | 9 phantom slots | any cart matching any filter (`CartTools#doesCartMatchFilter`) |
| `TileDetectorTrain` | 4 | `DETECTOR_TRAIN` | `trainSize` (short, default 5) | a cart in a train of at least `trainSize` carts (`LinkageManager#countCartsInTrain`) |
| `TileDetectorLocomotive` (2 slots) | 0 | `DETECTOR_LOCOMOTIVE` | 2 colours | a locomotive whose primary and secondary colours match the slots (null slot = any) |
| `TileDetectorTank` (1 slot) | 0 | `DETECTOR_TANK` | liquid in slot, 11 states | a tank cart whose liquid matches and whose level meets the chosen state |
| `TileDetectorItem` (9 slots) | 0 | `DETECTOR_ITEM` | 9 slots | primary mode (see below) |
| `TileDetectorAnimal` | 0 | `DETECTOR_ANIMAL` | 7 toggles | a rider of the chosen animal type (chicken, cow, pig, sheep, mooshroom, wolf, other) |
| `TileDetectorSheep` (1 slot) | 0 | `DETECTOR_SHEEP` | wool colour | a sheep rider that is not a baby and not sheared, with matching wool (null = any) |
| `TileDetectorVillager` | 0 | `DETECTOR_VILLAGER` | mode + profession | a villager rider in mode ANY, NONE, NOT or EQUALS (profession) |

Verified advanced (`TileDetectorAdvanced#testForCarts`, `CartTools#doesCartMatchFilter`): a non-null filter stack matches a cart whose own cart item (`getCartItem`) is item-equal to it. A cart class that overrides `doesCartMatchFilter` (`IMinecart`) uses its own rule instead. Null filters match nothing.

`TileDetectorItem` details:
- Primary mode (`TileDetectorItem.PrimaryMode`): EMPTY, FULL, ANYTHING, FILTERED, NOT_EMPTY. The cart must have items (`cart.k_() > 0`) before a mode applies.
- Filter mode (`FilterMode`): AT_LEAST, AT_MOST, EXACTLY, one for the whole detector (`#matchesFilter`). Only the FILTERED primary mode uses slots.
- Verified item modes (`#testForCarts`, `#matchesFilter`): only carts whose inventory size is above 0 are tested. EMPTY is `isInventoryEmpty`; FULL is `isInventoryFull`, which is true when every slot holds something (not full stacks; a 0-slot inventory is not full); ANYTHING is true; NOT_EMPTY is not empty. FILTERED, for each non-null filter slot, compares the cart's count of that item with the filter's total of that item across all its slots, by the filter mode. With an empty filter (no non-null slots) FILTERED is true for any cart with an inventory.

`TileDetectorTank` states (`ButtonState`): VOID (any level), EMPTY, NOT_EMPTY, FULL, QUARTER (>= 25%), HALF (>= 50%), MOST (>= 75%), LESS_THAN_QUARTER, LESS_THAN_HALF, LESS_THAN_MOST, LESS_THAN_FULL.

### 6.3 Direction track

`TrackDetectorDirection` (`blocks/tracks/`) is a rail detector, not a `TileDetector`. See Part 2 and 1.7: it gives redstone for 3 ticks per cart pass in the direction it is set to (`reversed`), via `notifyNeighbors` on its own block and the block below.

### 6.4 Not read

`BlockDetector` (block class, texture and redstone flags, `getBlockNameFromMetadata`), `ItemDetector`, `PhantomInventory`, the mob class `qe` and animal classes, `EntityCartEnergy`, `CartTools` helpers.

## Not read yet

- `blocks/tracks/`: `TrackBoarding`, `TrackHolding` and their train variants were read; `TrackDefault`, `ItemTrack`, `TrackTools` (beyond `isHighSpeedTrackAt`, `getTrackInstanceAt`, `areTracksConnectedAlongAxis`), `EnumTrackMeta`, `als` (flexible geometry).
- `blocks/signals/`: `ISignalTile`, `ISignalBlockTile`, `IDualHeadSignal`, `IAspectActionManager` read only as interfaces; `Signals#getSignalUpdateInterval` value; `ItemSignalTuner` recipe and `ItemSignalBlockSurveyor` recipe (not needed).
- `api/signals/SignalController`, `SignalReceiver`, `SimpleSignal*`, `DualSignalReceiver`, `AbstractPair`, `SignalTools`, `IPairEffectRenderer`, `ISignalPacketBuilder` were read.
- `blocks/detector/`: all read except `BlockDetector` and `ItemDetector`.
- `RustyRailsConfig`, `CartUtils`, `LinkageManager`, `Train`, `EntityLocomotive`, `IExplosiveCart`, `PhantomInventory`, `RustyRailsBlocks`.

## Switch and wye routes, locks and placement (rc-ovens)

Sides: N = -z, S = +z, E = +x, W = -x. Pure rules in `mods/rustyrails/src/switch.rs`.
- `TrackSwitch#getBasicRailMetadata`: thrown NS not mirrored: reversed ? E-N : E-S; mirrored: reversed ? W-S : W-N. Thrown EW not mirrored: reversed ? E-S : W-S; mirrored: reversed ? W-N : E-N. Unthrown: straight on its axis.
- `TrackWye#getBasicRailMetadata` (no reverse; always a corner): NS not mirrored: thrown E-S, else E-N; mirrored: thrown W-N, else W-S. EW not mirrored: thrown W-S, else E-S; mirrored: thrown E-N, else W-N.
- `TrackSwitch#shouldLockSwitch` (lock point, 0.3 radius): NS: reversed != mirrored ? S : N; EW: reversed == mirrored ? E : W.
- `TrackSwitch#shouldSpringSwitch`: NS: mirrored ? W : E; EW: mirrored ? N : S.
- `TrackWye#shouldLockSwitch`: EW: mirrored ? W : E; NS: mirrored ? S : N. `TrackWye#shouldSpringSwitch`: EW: mirrored ? E : W; NS: mirrored ? N : S.
- `TrackSwitchBase#updateEntity` (156-180): lock 20 ticks when a cart is at the lock point; spring 20 ticks when unlocked and a cart is at the spring point. `TrackSwitchBase#isLocked` (41-43), `#isSprung` (151-153), `#isSwitched` (37-39) = !locked && (switched || sprung).
- `TrackSwitchBase#onBlockPlaced` (46-49), `#determineTrackMeta` (51-63): NS with rails on both E and W becomes EW; EW with rails on both N and S becomes NS. `#determineMirror` (65-98): NS mirrored when a rail is at W; EW mirrored when a rail is at N. (Not done: the flip of the neighbouring rail, `determineMirror` lines 81-86.)
- Levers and motors (`TileSwitchBase#findTrack` 59-81, `#switchTrack` 83-88): a lever or motor on a horizontal side of the switch sets it. `TileSwitchLever#blockActivated` (10-14) toggles and sets `switched` to its power.
- Sign arrows `TrackSwitch#getRedSignDirection` (147-159): display only.
- Crowbar: `TrackSwitch` flips `reversed` (ITrackReversable).

### Pair answers: `getSignalAspectForPair` (rc-ovens)

- `SignalBlock#determineAspect(otherCoord)` (common/blocks/signals/SignalBlock.java 89-106): waiting or being paired -> BLINK_YELLOW; not paired -> BLINK_RED; else `otherAspect = other.getSignalAspectForPair(this.getCoords())` (GREEN if no signal there), then `mostRestrictive(determineMyAspect(other), otherAspect)`.
- `SignalBlockSimple#getSignalAspectForPair` (common/blocks/signals/SignalBlockSimple.java 25-27): returns GREEN, always. `TileSignalBlockSignal` uses SignalBlockSimple (line 14).
- `SignalBlockRelay#getSignalAspectForPair` (SignalBlockRelay.java 46-56): GREEN, then `mostRestrictive` over `aspects` for every pairing except the asker. `aspects` is a map partner -> that partner's `determineAspect`, refreshed each tick by `SignalBlockRelay#updateSignalAspect` (18-24), so a chain of relays reads cached values and never recurses. `TileBoxBlockRelay` uses SignalBlockRelay (line 20).
- `SignalBlockRelay#getSignalAspect` (27-43): waiting or being paired -> BLINK_YELLOW; not paired -> BLINK_RED; else `mostRestrictive` over all pairings' cached aspects.
- Our port (signals.rs `pair_answer`, `pair_aspects`, `shown`): a plain block signal's partner answers GREEN; a relay answers the most restrictive of its cached per-partner aspects, excluding the asker (`Kept.aspects`, stored by name, refreshed in the block-signal tick).

### Detector screens and defaults (rc-ovens)

Item detector (common/blocks/detector/TileDetectorItem.java; GUI client/gui/GuiDetectorItem.java; container common/gui/containers/ContainerDetectorItem.java):
- Defaults: `primaryMode = ANYTHING`, `filterMode = AT_LEAST` (TileDetectorItem.java 15-16). Confirmed: a fresh item detector signals for every cart whose inventory size is above 0 (`testForCarts` 23-53: ANYTHING returns true on `cart.k_() > 0`; `k_()` is the inventory size, not the item count).
- Primary modes, in order (enum PrimaryMode 171-): EMPTY "Empty", FULL "Full", ANYTHING "Anything", FILTERED "Filtered", NOT_EMPTY "Not Empty". EMPTY: `InvTools.isInventoryEmpty`; FULL: `isInventoryFull`; FILTERED: `matchesFilter` (55-81); NOT_EMPTY: not `isInventoryEmpty`.
- Filter modes, in order (enum FilterMode 154-): AT_LEAST "At Least", AT_MOST "At Most", EXACTLY "Exactly". For each set filter slot, the cart's count of that item is compared with the filter's count (`matchesFilter`).
- Screen buttons (GuiDetectorItem.A_ 27-36, a(GuiButton) 40-80): id 0 "<" and id 1 ">" at (10, 20) and (146, 20) cycle the primary mode (wrapping); id 2 "<" and id 3 ">" at (10, 40) and (146, 40) cycle the filter mode (wrapping). The filter buttons are shown only while the primary mode is FILTERED (`a(float,int,int)` 60-64).
- Filter slots: nine `SlotFilter` at x = 8 + 18 i, y = 61 (ContainerDetectorItem); enabled only in FILTERED (`getSlotController` 145-152). Phantom: a click copies the held item into the slot and takes nothing.
- The label is the mode's name, drawn at y = 25 (GuiDetectorItem.b 90-).
- Saved: `primaryMode` and `filterMode` as bytes (`b(bq)` 84-88, `a(bq)` 91-95). Opening: `blockActivated` opens `EnumGui.DETECTOR_ITEM` (124-127).

Advanced detector (TileDetectorAdvanced.java): nine filter slots (`super(9)`). `testForCarts` 13-23: a cart matches when any filter slot is set and `CartTools.doesCartMatchFilter(filter, cart)` (CartTools 33-44: a null filter matches nothing; otherwise the cart's own item must equal the filter). So a fresh advanced detector signals for nothing. Matches the port's default (`Filter::Advanced(vec![None; 9])`).

Tank detector (TileDetectorTank.java): one filter slot (`super(1)`, a liquid). Button state from `MultiButtonController.getController(0, values)`: state 0 is VOID, so a fresh tank detector matches any level of any liquid (`testForCarts` 35-108). Button order (enum ButtonState 150-): VOID "L = ?", EMPTY "L = 0%", NOT_EMPTY "L > 0%", FULL "L = 100%", QUARTER "L >= 25%", and then the HALF, MOST, LESS_THAN_* levels. Opens `EnumGui.DETECTOR_TANK` (111-114). Saved: `state` (125, 119).

### Animal, sheep and villager detector screens (rc-ovens)

Animal (client/gui/GuiDetectorAnimal.java; GuiBasic 256x88, gui_long.png, title "Detector - Animal"): seven toggles, each its own boolean on the tile: 0 "Chicken" (chicken), 1 "Cow" (cow), 2 "Pig" (pig), 3 "Sheep" (sheep), 4 "Wolf" (wolf), 5 "Mooshroom" (mooshroom, 70 wide), 6 "Other" (other). Row 1 (ids 0-3) at y h+25 and row 2 (ids 4-6) at y h+55, both laid out by GuiTools.newButtonRowAuto. Each click flips its flag. Port note: `Filter::Animal` holds one animal, so the screen needs seven flags in the domain (src/detector.rs), not glue alone.

Sheep (client/gui/GuiDetectorSheep.java; 176x140, gui_single_slot.png, title "Detector - Sheep", "Filter" label at (85, 29)): one filter slot (ContainerDetectorSheep), the wool colour.

Villager (client/gui/GuiDetectorVillager.java; GuiBasic 176x105, gui_detector_villager.png): "<" at (10, 25) and ">" at (135, 25), each 30x20, cycle the profession (a list of the five built-in professions, then every registered villager profession, `RevolvingList`). Mode toggles (GuiToggleButtonSmall, 45 wide): "any" at (10, 55), "none" at (10, 75), "equals" at (122, 55), "not" at (122, 75) (ids 2-5, mode ANY, NONE, EQUALS, NOT). A villager entity is drawn as the preview.
