# Equivalent Rust 2 devices (block entities): port facts

Source: EE 1.4.6.5 decompile (`assets/decompiled/EE2ClientV1.4.6.5`). Letters: see `letters.md` in this folder. Extra letters used here:
- `yr` = Item, `pb` = Block (`pb.n[]` = per-block-id solid flag), `aan` = ItemStack, `kw` = TileEntity, `xd` = World, `yw` = EntityPlayer, `ady` = NBT.
- World: `this.i` (world), `i.F` = isRemote (?), `i.t.d` = provider has no sky (?), `i.o(x,y,z)` = block light value at x,y,z (?), `i.r` = world random (?), `i.b(x,y,z)` = tile entity at x,y,z (?).
- Vanilla fuel items: `yr.m`, `yr.aC`, `yr.M`, `yr.aT`, `yr.bw`, `pb.bd` are unnamed (?): their vanilla names are NOT resolved. Use the ids of the fuel chain below, not the letters, until resolved.
- `EEItem.*` and `EEBase.*` fields are named (EE's own), so use those names.
- Ports: `equivalent_rust_2:<snake_name>`.

## Shared base: TileEE (`ee\TileEE.java`)

Saved fields in NBT (TileEE#a/#b): `direction` (byte, via setDirection, not saved here), `player` (String). Subclasses add their own.
- `onBlockPlacedBy(acq el)` (TileEE#onBlockPlacedBy): if placer is a player, `player` = its name. Facing = `l = round(yaw*4/360) & 3`: 0 -> side 2, 1 -> side 5, 2 -> side 3, 3 -> side 4.
- `setDefaultDirection()` (TileEE#setDefaultDirection), server only: start at 2. Look at neighbours at z-1 (`l`), z+1 (`i1`), x-1 (`j1`), x+1 (`k1`), with `pb.n` solid flags. If `l` solid and `i1` not: 3. If `i1` solid and `l` not: 2. If `j1` solid and `k1` not: 5. If `k1` solid and `j1` not: 4. (Last match wins.)
- `getKleinLevel(id)`: kleinStar1..6 -> 1..6, else 0.
- `getWOFTReciprocal(f)` = `(1/f) * (getMachineFactor()/16)`. `getMachineFactor()` = config `machineFactor` clamped 1..16 (default NOT READ). The String-name overload ignores the name.
- `onBlockRemoval()` (TileEE#onBlockRemoval, generic): for each slot 0..getSizeInventory-1 with a stack, split the stack into pieces of `nextInt(21)+10` (10..30) items, each spawned as an item entity at tile position + random offset 0.1..0.9 with velocity gaussian*0.05 (x, z) and gaussian*0.05+0.2 (y). Klein stars keep their points.
- Shared EEBase constants: `getPedestalFactor(world)` = 0.9^(count of non-null pedestal coords), min 0.1 (EEBase#getPedestalFactor). `getPlayerWatchFactor()` = 0.9^`playerWoftFactor` (EEBase#getPlayerWatchFactor).
- `getWOFTReciprocal` and both factors give the time multiplier `woftFactor = pedestalFactor * playerWatchFactor` set each tick (see collectors).

## Energy collector mk1 (`ee\TileCollector.java`, block name `collector1`)

Saved (TileCollector#a/#b): `Items` list (slot byte), `sunStatus` (short), `timeFactor` (float woftFactor), `accumulate` (int), `sunTime` (int, `collectorSunTime`). NOT saved: `currentFuelProgress`, `kleinProgressScaled`, `sunTimeScaled`, `kleinPoints`, `isUsingPower`.
Constructor (TileCollector#ctor): currentSunStatus=1, collectorSunTime=0, woftFactor=1.0, accumulate=0, others 0.
Array length: 11 (slots 0..10).

### Per tick (TileCollector#n_), in order, server side only
1. `clientFail()` false and world not remote. If `collectorSunTime < 0`, set 0.
2. If slot 0 holds a klein star: `kleinProgressScaled = kleinProgressScaled(48)`, `kleinPoints = getKleinPoints(slot0)`.
3. `sunTimeScaled = collectorSunTime*48/800000`. `currentFuelProgress = getSunProgressScaled(24)` (NOT READ). `currentSunStatus = getSunStatus(12)` = `getRealSunStatus()*12/16`.
4. `isUsingPower = canUpgrade() && canCollect()` (see below; both can move items).
5. Shift inventory down: for slot s from 8 down to 2, if slot s empty and slot s-1 not empty, move one stack (slot s-1 -> s).
6. `woftFactor = getPedestalFactor(world) * getPlayerWatchFactor()`.
7. If `isUsingPower`:
   a. `collectorSunTime += getFactoredProduction()`.
   b. If `accumulate > 0`: add it to `collectorSunTime`, set `accumulate = 0`.
   c. If slot 0 is a klein star: `n = getFactoredProduction() * kleinLevel`. Loop while `n > 0` and `collectorSunTime >= 80` and `addKleinStarPoints(slot0, 1)` succeeds: `collectorSunTime -= 80`, `n--`. (Each 80 time units = 1 klein point, up to production*level points per tick.)
   d. Else: while `getFuelDifference() > 0` and `collectorSunTime >= diff*80`: `collectorSunTime -= diff*80`, `uptierFuel()`. (`diff` = fuel level of next fuel minus fuel level of slot 0; level is EMC via EEMaps, NOT READ.)
8. Else (not using power): add `accumulate` to time, zero it, then `sendAllPackets(getFactoredProduction())`.

Derived per tick:
- `getRealSunStatus()` = 16 if world has no sky (`i.t.d`), else `light(x, y+1, z) + 1` (range 1..16). Stored in `currentSunStatus`.
- `getProduction()` (mk1) = `getRealSunStatus()` (1x; mk2 3x, mk3 10x: see below).
- `getFactoredProduction()` = `(int)(getProduction() * getWOFTReciprocal("collector1", woftFactor))`.
- So with no pedestals, no watch factor, machineFactor 16: mk1 adds 1..16 time units per tick, i.e. 1 to 16 units/tick at light 0 to 15 (16 in the nether/End).
- `getSunTimeScaled` uses 800000 as full scale (cap for the buffer).
- Fuel uptier cost: 80 time units per level of EMC difference.

### Neighbour power (`sendAllPackets(f)`, `sendEnergy`)
- Sides: side 0 = +y, side 1 = -y, side 2 = +z, side 3 = -z, side 4 = +x, side 5 = -x (as coded in TileCollector#sendEnergy).
- Each side: neighbour tile that is `IEEPowerNet` gets `receiveEnergy(f + relayBonus(), side, doSend)`. `relayBonus()` = 0.
- Probe all six sides with doSend=false. If none accepts (`split == 0`): add `f` to `collectorSunTime` only if `collectorSunTime <= 800000 - f`.
- Else: `drain = f / split`. If `drain >= 1`: call each side with `drain`, doSend=true.
- `receiveEnergy` of collectors (TileCollector#receiveEnergy, line 312) NOT READ.

### Canupgrade and canCollect (item flow)
- `canUpgrade()` (TileCollector#canUpgrade): if slot 0 empty, pull the last fuel found in slots 8..1 (not aeternalis fuel) into slot 0. If still empty, move output slot 9 into slot 0 if it is fuel and not aeternalis. Klein star in slot 0: true when it can take points, else it is pushed back into slot 9 or a free slot 1..8 and returns false. Returns true when slot 0 is fuel (not aeternalis) or dark matter.
- `canCollect()` (TileCollector#canCollect): if slot 0 empty, take the first item from slots 1..8 that matches the lock slot 10 (or any item if slot 10 empty), as its stack copy. Klein star in slot 0: true. `getNextFuel(slot0)` null: false. Then output (slot 9) handling: move matching output into free slots 1..8 (up to 64 each), drop full dark-matter/lock matches into chest via `tryDropInChest`, return true if slot 9 has room (`< d()` and `< maxStack`).
- `uptierFuel()`: consume 1 from slot 0 (slot 0 cleared at 0), put one `getNextFuel` item into slot 9 (merging with same id; aeternalis never merged and goes to chest first via `tryDropInChest`). Lock logic as in `getNextFuel`.
- `getNextFuel(ist)` (TileCollector#getNextFuel). If lock slot 10 empty, and `isFuel(ist)`: chain below. Otherwise null. If lock slot 10 set: if `isFuel(lock)` then target = lock when `EMC(ist) < EMC(lock)`, else null. If lock is not fuel: the lock item is dropped as an item entity with 10 ticks pickup delay and the result is null.
  - Upgrade chain (ids, damage always 0 for the result): yr.m dmg1 -> yr.aC; yr.aC -> yr.m; yr.m -> yr.M; yr.M -> yr.aT; yr.aT -> EEItem.alchemicalCoal; EEItem.alchemicalCoal -> yr.bw; yr.bw -> pb.bd (block); pb.bd -> EEItem.mobiusFuel; EEItem.mobiusFuel -> EEItem.aeternalisFuel; aeternalis is the top (null after). Names of yr.m, yr.aC, yr.M, yr.aT, yr.bw, pb.bd: (?) unresolved.
- `addItem(stack, doAdd, from)` (ISpecialInventory, pipe input, any side): fuel goes into the first slot 0..8 with empty or matching space (up to max); klein star goes into slot 0 only when slot 0 empty. Others rejected.
- `extractItem(doRemove, from)` (pipe output, any side): slot 0 klein star returned whole. Else first slot 1..9 (not 10) that is aeternalis fuel or matches lock slot 10: returns 1 item (decremented when doRemove). Returns null otherwise.

### Slots (ContainerCollector, mk1 GUI)
| Index | GUI x,y | Accepts / role |
|---|---|---|
| 0 | 124,58 | working item: klein star or the fuel being uptiered |
| 1 | 20,8 | input (fuel or lock match) |
| 2 | 38,8 | input |
| 3 | 20,26 | input |
| 4 | 38,26 | input |
| 5 | 20,44 | input |
| 6 | 38,44 | input |
| 7 | 20,62 | input |
| 8 | 38,62 | input |
| 9 | 124,13 | output (uptiered fuel) |
| 10 | 153,36 | lock/template (sets target fuel) |
Index formula in the container: for m in 0..1, n in 0..3: slot `n*2+m+1` at `(20+m*18, 8+n*18)`. Player inventory: main at `(8+k*18, 84+i*18)` (slot k+i*9+9), hotbar at `(8+j*18, 142)`.
Slot class: plain `yu` (no accept filter in the container; the TileEE accept logic is in addItem/canUpgrade). Stack limit per slot: `d()` (NOT READ).

### Sides (ISidedInventory)
- `getStartInventorySide(side)`: side 0 -> 0, else 1. `getSizeInventorySide(side)`: side 0 -> 1 (slot 0 only), else `length-2` = 9 (slots 1..9, inputs and output).
- So bottom (side 0) reaches slot 0; the four side faces and top reach slots 1..9. Slot 10 (lock) is not exposed to any side.
- The GUI is a server-opened container (`GuiIds.COLLECTOR_1`); `onBlockActivated` opens it when the world is not remote, returns true.

### GUI (GuiCollector, mk1)
- Texture: `/ee/art/gui/collector.png`. Container size `this.b x this.c` NOT READ (background drawn at 0,0 full size).
- Gauges (drawTexturedModalRect x,y,u,v,w,h, origin at gui left/top `j,k`):
  - Sun bar: `(j+126, k+49-l, 177, 13-l, 12, l)`, `l = currentSunStatus` (0..12).
  - Fuel progress: `(j+138, k+55-i1, 176, 38-i1, 10, i1+1)`, `i1 = currentFuelProgress` (0..24).
  - Time bar: `(j+64, k+18, 0, 166, sunTimeScaled, 10)` (width 0..48).
  - Klein bar: `(j+64, k+58, 0, 166, kleinProgressScaled, 10)` (width 0..48).
- Text (colour 4210752, dark gray): `collectorSunTime/80` at (60,32). If slot 0 is a klein star and `isUsingPower`: `kleinPoints` at (60,44).

### Facing and textures
- Stored `direction`: default 2; set from player yaw at placement (see TileEE above).
- `getTextureForSide(side)` (block): side 1 -> `EEBase.collectorTop`; side == direction -> `EEBase.collectorFront`; else `EEBase.collectorSide`. Not facing-dependent otherwise. Active/inactive: no change in this texture call (NOT READ if the block picks another texture).
- `getInventoryTexture(side)` (item icon): side 1 -> top, side 3 -> front, else side. `EEBase.collectorTop/Side/Front` numeric indices NOT READ (set in EEBase init).

### Light, drops, misc
- `getLightValue()` = 7.
- `onBlockRemoval()` (TileCollector#onBlockRemoval, all 11 slots, including the lock slot 10): dropped with the generic split rule. `collectorSunTime` and `accumulate` are lost.
- Redstone: `onNeighborBlockChange(int)` body NOT READ.
- Sounds: none in the tick code. Block sounds NOT READ (BlockEEDevice).
- Block itself (what breaking the block drops, its id, its metadata/variants, its block bounds, its opaque flag): BlockEEDevice NOT READ.
- `onBlockClicked`, `randomDisplayTick` (particles) NOT READ.

## Energy collector mk2 (`ee\TileCollector2.java`, block name `collector2`)

Same tick code as mk1 (n_ compared line for line: same steps and numbers). Differences read:
- Production: `getProduction() = getRealSunStatus() * 3`. `getFactoredProduction() = (int)(production * getWOFTReciprocal(woftFactor))` (same reciprocal).
- `relayBonus()` = 0. `getSunStatus(12)` same.
- GUI: `/ee/art/gui/collector2.png`. Text (colour 4210752) at x=75 (not 60): `collectorSunTime/80` at (75,32). Gauges: not read further (same method body as mk1 at the start, the sun/fuel/time/klein offsets were NOT compared to mk1).
- Container (ContainerCollector2): slot 0 at (140,58); inventory `m*4+n+1` at `(18+m*18, 8+n*18)` for m 0..2, n 0..3 (12 slots, indices 1..12); output slot 13 at (140,13); lock slot 14 at (169,36). Player inventory positions NOT READ (assumed as mk1).
- Array length NOT READ (container implies 15 slots: 0..14). Sides and slot rules: `length-2` pattern presumed like mk1, NOT verified against TileCollector2#getSizeInventorySide.

## Energy collector mk3 (`ee\TileCollector3.java`, block name `collector3`)
- Same tick code as mk1 (n_ compared: same).
- Production: `getProduction() = getRealSunStatus() * 10`. Factored uses `getWOFTReciprocal("collector3", woftFactor)` (same formula).
- GUI: `/ee/art/gui/collector3.png`; text at x=91 (not 60). Gauges, container layout, sides NOT READ.

## NOT READ in this pass (for the devices list)
- Energy condenser, alchemical chest, dark matter furnace, red matter furnace, transmutation tablet (item and block), interdiction torch, dark matter pedestal, relays mk1-3, nova catalyst, nova cataclysm, dark/red matter blocks (TileDMBlock/TileRMBlock), aggregator (no class found in the outline; NOT READ).
- Collector: `getSunProgressScaled`, `receiveEnergy`, `addKleinStarPoints` and `getKleinProgressScaled` bodies, `getFuelLevel`, `EEMaps.isFuel`, `EEMaps.getEMC`, `kleinStar` point rules, `getFuelDifference` formula details beyond the one-liner, `d()` (stack limit), block class (`BlockEEDevice`) for the block's id, bounds, drop, sounds, redstone and the texture ids.
- Collector mk3 container/GUI geometry and mk2/mk3 `items.length`.

## Energy condenser (`ee\TileCondenser.java`, GUI `ee\GuiCondenser.java`, container `ee\ContainerCondenser.java`, block name `condenser`)

Scope read: tick (TileCondenser#n_), container layout, GUI. NOT READ: the body of `canCondense`, `target`, `getTargetValue`, `roomFor`, `PushStack`, `doCondense`, `doAttraction`, `latentEnergy`, `getCondenserProgressScaled`, `j()` init, NBT save, `receiveEnergy`/`sendEnergy` (it is IEEPowerNet), `items.length`.

### Per tick (TileCondenser#n_), in order
1. `currentItemProgress = getCondenserProgressScaled(102)` (0..102, NOT READ formula). `displayEnergy = latentEnergy()`.
2. First tick only: `initialized = true`, `j()` (NOT READ).
3. Every 20 ticks (`++ticksSinceSync % 20 * 4 == 0`, i.e. operator precedence as written: `(ticksSinceSync % 20) * 4 == 0`): world `f(x,y,z,1,numUsingPlayers)` (block event sync, NOT READ further).
4. Lid: `prevLidAngle = lidAngle`. Step 0.1 per tick: opens (+0.1, clamp 1.0) while `numUsingPlayers > 0`; closes (-0.1, clamp 0.0) otherwise. Sound "random.chestopen" when a player starts (lidAngle 0 and players > 0). Sound "random.chestclosed" when lid crosses 0.5 going down. Volume 0.5, pitch `rand*0.1 + 0.9`, at block centre.
5. If `canCondense()`:
   a. While `scaledEnergy >= getTargetValue(target()) * 80` and `roomFor(1 x target)`: `scaledEnergy -= getTargetValue(target()) * 80`, `PushStack(1 x target)`. (Energy is stored in units of 1/80 EMC.)
   b. Absorb: for slot s = 1..last, take the first stack with `EMC(stack) != 0`, not the target, not a klein star, and `scaledEnergy + EMC*80 <= 800000000`. Add `EMC*80` to `scaledEnergy`, remove 1 item from that stack, stop (one item per tick).
6. If `condenseOn` and `eternalDensity >= 0`: `doCondense(items[eternalDensity])` (NOT READ).
7. If `attractionOn`: `doAttraction()` (NOT READ).

Storage maximum: `scaledEnergy` capped at 800000000 for absorption (= 10,000,000 EMC at 80 per EMC). Shown in GUI as `scaledEnergy/80`.

### Slots (ContainerCondenser)
| Index | GUI x,y | Role |
|---|---|---|
| 0 | 12,6 | single slot (what it accepts: NOT READ, presumably the target/ lock or EE rule) |
| 1..91 | `12 + b*18, 26 + a*18` where `index = 1 + b + a*13`, a in 0..6, b in 0..12 | input grid, 13 columns x 7 rows, absorbs stacks by EMC |

- Player inventory main: slot `k + i*9 + 9` at `(48 + k*18, 154 + i*18)`, i 0..2. Hotbar: `(48 + j*18, 212)`.
- `items.length` NOT READ (container implies at least 92 slots, 0..91).
- Accept rules and side rules (ISidedInventory): NOT READ.

### GUI (GuiCondenser)
- Texture `/ee/art/gui/condenser.png`. Container size 255 x 233 (`b = 255`, `c = 233`), background drawn at (0,0) full size.
- Gauge: `drawTexturedModalRect(j+33, k+9, 0, 234, currentItemProgress, 10)` (width 0..102, height 10).
- Text (colour 4210752): `scaledEnergy/80` at (140,10).

### Notes
- Sounds: lid open/close only (above). Break drop, redstone, facing, block textures, light: NOT READ (BlockEEDevice / TileCondenser overrides).

## Collector screens mk1-mk3 (`GuiCollector`, `GuiCollector2`, `GuiCollector3`, `ContainerCollector2/3`)

Read for the port's contracts (sizes from the constructors, slots from the containers, gauges from `a(float, int, int)`).
- mk1: `GuiCollector` sets no `b`/`c` (size NOT READ: the base GUI class is not in the decompile folder). Texture `/ee/art/gui/collector.png`. Slots as in the mk1 table above.
- mk2: `GuiCollector2` size 200 x 165 (`b = 200`, `c = 165`). Texture `/ee/art/gui/collector2.png`. Slots: 0 at (140,58); inputs index `m*4+n+1` at `(18+m*18, 8+n*18)`, m 0..2, n 0..3; 13 at (140,13); 14 at (169,36). Player main `(20+k*18, 84+i*18)`, hotbar `(20+j*18, 142)`.
  Gauges: sun `(j+142, k+49-l, 202, 13-l, 12, l)`; fuel `(j+154, k+55-i1, 201, 38-i1, 10, i1+1)`; time `(j+80, k+18, 0, 166, sunTimeScaled, 10)`; klein `(j+80, k+58, 0, 166, kleinProgressScaled, 10)`. Text (colour 4210752): `collectorSunTime/80` at (75,32); klein points at (75,44) when slot 0 is a klein star and `isUsingPower`.
- mk3: `GuiCollector3` size 218 x 165 (`b = 218`, `c = 165`). Texture `/ee/art/gui/collector3.png`. Slots (`ContainerCollector3`): 0 at (158,58); inputs index `m*4+n+1` at `(18+m*18, 8+n*18)`, m 0..3, n 0..3; 17 at (158,13); 18 at (187,36). Player main `(30+k*18, 84+i*18)`, hotbar `(30+j*18, 142)`.
  Gauges: sun `(j+160, k+49-l, 220, 13-l, 12, l)`; fuel `(j+172, k+55-i1, 219, 38-i1, 10, i1+1)`; time `(j+98, k+18, 0, 166, sunTimeScaled, 10)`; klein `(j+98, k+58, 0, 166, kleinProgressScaled, 10)`. Text at (91,32) and klein points at (91,44).
- Shared: `ContainerCollector2`/`3` sync the same ten values (sun time, sun status, fuel progress, using power, klein progress, klein points low and high, sun time low and high) in `a()`.
