# Equivalent Rust 2 devices, part 2: port facts

Source: EE 1.4.6.5 decompile (`assets/decompiled/EE2ClientV1.4.6.5`). Shared facts (TileEE facing, default direction, klein levels, WOFT reciprocal, pedestal and watch factors, removal drops, collector tick) are in `devices.md`; not repeated here. Letters: `letters.json`.

## Energy condenser (`ee\TileCondenser.java`, 56 methods)

Fields: `items` = new aan[92] (slots 0..91). `scaledEnergy` (int, stored in 1/80 EMC units), `lidAngle`, `prevLidAngle`, `numUsingPlayers`, `ticksSinceSync`, `eternalDensity` (int, slot index, -1 = none), `condenseOn` (boolean), `attractionOn` (boolean), `initialized`, `displayEnergy`, `currentItemProgress`.

Saved NBT (TileCondenser#b write, #a read): `scaledEnergy` (int), `eternalDensity` (short, written as `(short)`; read as int), `Items` list (each `Slot` byte + item). Not saved: `condenseOn`, `attractionOn`, lid, progress.

### Target and value
- `target()` (TileCondenser#target): returns `items[0]`. Slot 0 is the target.
- `getTargetValue(ist)` (TileCondenser#getTargetValue): null -> 0. If `EEMaps.getEMC(id, damage) == 0` (no exact entry): if the stack is damageable (`ist.e()`), value = `EMC(id) * ((maxDamage - damage) / maxDamage)` (int math, float ratio); else value = `EMC(id)`. Otherwise value = `EMC(id, damage)`.
- `isValidTarget()` (TileCondenser#isValidTarget): true when `EMC(id, damage) != 0`, else true only if `EMC(id) == 0`. (Used by the GUI/tick checks.)
- `getCondenserProgressScaled(i)` (TileCondenser#getCondenserProgressScaled): if target value is 0 -> 0. If `scaledEnergy/80 > targetValue` -> `i`. Else `(scaledEnergy/80) * i / targetValue`. Here `i` = 102 (gauge width).
- `latentEnergy()` (TileCondenser#latentEnergy) = `scaledEnergy / 80`. Also `displayEnergy` each tick.

### canCondense (TileCondenser#canCondense)
- false if `target()` is null.
- false if `getTargetValue(target)` == 0.
- else true if the inventory is not full (`isInventoryFull()`, TileCondenser#isInventoryFull), or `roomFor(target)` is true.
- `roomFor(ist)` (TileCondenser#roomFor): null -> false. For slots 1..91: empty slot -> true. Matching slot (`a(ist)` same item/damage) with `count <= ist.maxStack - ist.count` (i.e. the stack can take one more) -> true. Else false.

### Tick use (TileCondenser#n_, step 5a/5b, see devices.md)
- Output: while `scaledEnergy >= targetValue*80` and `roomFor(target)`: subtract `targetValue*80`, `PushStack(1 x target)`.
- Absorb (5b): first matching slot 1..last with `EMC(stack) != 0`, not the target, not a klein star (isValidMaterial), and `scaledEnergy + EMC*80 <= 800000000`: add it, remove one.

### isValidMaterial(ist) (TileCondenser#isValidMaterial)
false for null; false if `EMC(stack) == 0`; false for `ItemKleinStar`; false if the id is redMatter (`EEItem.redMatter`); false if the block is a `agy` (BlockContainer) with a tile entity for that damage (`pb.m[id].hasTileEntity(damage)`). Else true. Note: `pb.m` array is the block list (`pb.m[]`).

### emc(ist) (TileCondenser#emc)
Only `ItemEternalDensity` and `ItemVoidRing` have a stored EMC: `getInteger(stack, "emc")` of the item. Other items: 0.

### doCondense(goed) (TileCondenser#doCondense), NOT FULLY READ
- Runs only when `eternalDensity != -1` (tick step 6: `condenseOn` and `eternalDensity >= 0`, passes `items[eternalDensity]`).
- Computes `emc` = max EMC over slots 1..last with `isValidMaterial`, then a second loop: the min EMC over the same slots (the second loop sets `emc` to any smaller value, so the result is the min after both loops).
- The condition: `emc < EMC(redMatter)` && `!AnalyzeTier(goed, EMC(redMatter))` && same for darkMatter (`EEItem.darkMatter`), then `yr.n`, `yr.p`, `yr.o` (letters NOT RESOLVED: EMC thresholds of these three items). Then the if body is EMPTY in the decompile: nothing happens. NOT READ: `AnalyzeTier` (TileCondenser#AnalyzeTier, line 161-191) and `ConsumeMaterialBelowTier`, `getProduct`, `takeEMC`, `addEMC` (lines 211-284, 286), which the empty body does not call. Port rule: treat doCondense as a no-op unless a later pass reads the source's intent.

### doAttraction() (TileCondenser#doAttraction), when `attractionOn`
- Box radius 10 around the tile (x-10..x+10, y-10..y+10, z-10..z+10). Entities: `EntityLootBall` then `EntityItem` (`fq`), each calls `PullItems`. The `EntityLootBall` list is looped TWICE (duplicate loop in the decompile): pulls run twice for loot balls.
- Small box (`x-0.5 .. x+1.25`, same for y, z): `EntityLootBall` then `fq`, each calls `GrabItems`.
- `PullItems(nn)` (TileCondenser#PullItems, line 745-784) and `GrabItems` (711-743), `PushDenseStacks` (703): NOT READ.

### Slots (ContainerCondenser, TileCondenser)
- Existing table in `devices.md` is correct: slot 0 at (12,6), inputs 1..91 at `(12+b*18, 26+a*18)`, index `1+b+a*13`, a 0..6, b 0..12. Player main `(48+k*18, 154+i*18)`, hotbar `(48+j*18, 212)`.
- Slot 0 accept rule (addItem, TileCondenser#addItem line 359-403): NOT READ.

### Container and GUI facts
- ContainerCondenser (`dd`): `currentItemProgress` (long), `energy`, `itemValue` (long), `eCon`. Methods a()/a(int,int) = sync (NOT READ).
- Sounds, lid, render: as in `devices.md`.

## Antimatter relays (`ee\TileRelay.java`, `TileRelay2`, `TileRelay3`)
NOT READ yet (in the next pass).

## Dark matter furnace, red matter furnace, alchemical chest, transmutation tablet, interdiction torch, dark matter pedestal, nova catalyst, nova cataclysm, dark matter block, red matter block
NOT READ yet.

## Block drops and redstone (BlockEEStone, BlockEEChest, BlockEEDevice)
NOT READ yet.

## Antimatter relay mk1 (`ee\TileRelay.java`, block/tile of relay 1; mk2 `TileRelay2`, mk3 `TileRelay3`)

Tile fields: `items` = new aan[8] (slots 0..7). `scaledEnergy` (int, 1/80 EMC units), `accumulate` (int), `arrayCounter` (int, starts 0), `woftFactor` (float, starts 1.0), `isSending`, the GUI sync values (`burnTimeRemainingScaled`, `cookProgressScaled`, `kleinDrainingScaled`, `kleinChargingScaled`, `relayEnergyScaled`, `kleinDrainPoints`, `kleinChargePoints`). Constructor sets accumulate=0, woftFactor=1.0, arrayCounter=0, the others 0.
NBT (TileRelay#a/#b): `Items` list; `scaledEnergy` (int) is saved. NOT READ: whether `accumulate` and `arrayCounter` are saved (lines 291-327 not read).

### Rates by tier (TileRelay#getRelayOutput, #relayMaximum, #getRelayProductivity; TileRelay2/3 the same method names)
| Tier | getRelayOutput (float) | relayMaximum (EMC) | scaledMaximum = max*80 | WOFT name |
|---|---|---|---|---|
| mk1 | 64.0 | 100000 | 8000000 | "relay1" |
| mk2 | 192.0 | 1000000 | 80000000 | "relay2" |
| mk3 | 640.0 | 10000000 | 800000000 | "relay3" |
- `getRelayProductivity()` = `(int)(output * getWOFTReciprocal(name, woftFactor))`. This is the energy moved per tick (units of 1/80 EMC; i.e. the amount `sendAllPackets` moves).
- `relayBonus()` = 4 in mk1 (TileRelay#relayBonus). It is defined but NOT used by `sendEnergy`, `sendAllPackets` or `passEnergy` as read.
- mk2 and mk3 `relayBonus()` NOT READ.
- `woftFactor = getPedestalFactor(world) * getPlayerWatchFactor()` each tick.

### Tick (TileRelay#n_), server side only (`!i.F`), after `clientFail()` check
1. Sync values: burn 12, cook 24, klein drain 30, klein charge 30, relay energy 102 (scaled).
2. `accumulate > 0`: add to `scaledEnergy`, set 0.
3. Slot 0 is a klein star: `cycles = productivity * kleinLevel(slot0)`. Each cycle while `latentEnergy() < relayMaximum()` and `takeKleinStarPoints(slot0, 1)` succeeds: `scaledEnergy += 80`. (Drains klein points into energy.)
4. If `arrayCounter <= 0` and `canDestroy()`: `arrayCounter = 20`, `destroyItem()`, and the block is updated (`i.k` = notify) at the end.
5. If `scaledEnergy >= productivity`: `sendAllPackets(productivity)`. Then if slot 7 is a klein star and `scaledEnergy > 80`: `cycles = productivity * kleinLevel(slot7)`; each cycle while `scaledEnergy >= 80` and `addKleinStarPoints(slot7, 1)` succeeds: `scaledEnergy -= 80`.
6. `arrayCounter > 0`: decrement.
- Net: a destroyed fuel item adds its EMC every 20 ticks (1 item per 20 ticks). The klein in slot 0 drains, slot 7 charges.

### Destroying items (TileRelay#canDestroy, #destroyItem, #getCorrectValue)
- canDestroy: if slot 0 empty: scan slots 6 down to 1 (`items.length-2` .. 1) for the first stack with EMC > 0; move one copy (`k()`) into slot 0 and clear that source slot. If slot 0 still empty: false. Klein star in slot 0: true. Else false when EMC(slot0) == 0; true when `scaledEnergy/80 + EMC(slot0) <= relayMaximum()`.
- destroyItem: if canDestroy and slot 0 is not a klein star: `scaledEnergy += EMC(slot0) * 80`, `count--`, slot 0 cleared at 0.
- `getItemBurnTime(stack)` (TileRelay#getItemBurnTime, private, not called from n_): null or klein -> 0; EMC 0 -> spawns the item as an entity with pickup delay 10 and returns 0; damaged item -> EMC * remaining/max durability; else EMC.

### Receive and send (TileRelay#receiveEnergy, #passAllPackets, #passEnergy, #sendEnergy, #sendAllPackets)
- `receiveEnergy(f, side, doSend)`: if `passAllPackets(f, doSend)` true, return true (passed on). Else if `scaledEnergy <= scaledMaximum - f`: if doSend, `accumulate += f`; return true. Else false.
- `passAllPackets(f, b)`: count the sides where `passEnergy(f, side, false)` accepts. 0 -> false. If not b -> true. Else `drain = f / split`; if drain < 1 -> false; else call `passEnergy(drain, side, true)` for each side; true.
- `passEnergy` / `sendEnergy`: neighbour on that side (`side`: 0 = +y, 1 = -y, 2 = +z, 3 = -z, 4 = +x, 5 = -x). It must be an `IEEPowerNet` and must NOT be a relay (TileRelay, TileRelay2, TileRelay3 all excluded). Then `neighbour.receiveEnergy(f, side, b)`.
- `sendAllPackets(f)`: count sides where `sendEnergy(f, side, false)`; if split != 0 and `drain = f/split >= 1`: for each side: if `scaledEnergy - drain <= 0` return; if `sendEnergy(drain, side, true)`: `scaledEnergy -= drain`.
- So a relay sends to non-relay power neighbours only and never to another relay directly.

### Item rules (TileRelay#addItem, pipes/any side)
- Any side (`YPos..ZNeg`, `Unknown`) only. Null stack: false.
- Scan slots 0..7 in order: a slot with the same item and count below max stacks (up to max) takes the items (when doAdd). If `doAdd` is false and a match with room exists: true.
- Empty slot: a non-klein stack -> stop scanning (place there). A klein star: if the from side is not YPos: it is placed in slot 0 only when its points are 0 (`getKleinPoints == 0` at slot 0); from YPos: placed in slot 7 only when its points are NOT full (`getKleinPoints != getMaxPoints`).
- The stack is placed in the found slot as `k()` copy and the source count is zeroed.
- `extractItem` (TileRelay#extractItem line 252-284): NOT READ.

### Slots (ContainerRelay, mk1; `array.png`, GUI size 175 x 176)
| Index | x,y | Role |
|---|---|---|
| 0 | 67,43 | klein star drain slot (or fuel being destroyed) |
| 1..6 | `27 + m*18, 17 + n*18`, index `m*3+n+1`, m 0..1, n 0..2 | input (fuel, 2 columns x 3 rows) |
| 7 | 127,43 | klein star charge slot |
| player main 9..35 | `8 + k*18, 95 + i*18` | |
| hotbar 0..8 | `8 + j*18, 153` | |

### GUI (GuiRelay, mk1)
- Texture `/ee/art/gui/array.png`. Background drawn at (0,0), 175 x 176.
- Gauges (origin `j,k` = gui left/top):
  - Burn bar: `(j+67, k+36-l, 176, 13-l, 14, l+1)`, `l = burnTimeRemainingScaled` (0..12).
  - Cook bar: `(j+91, k+42, 176, 14, i1+1, 16)`, `i1 = cookProgressScaled` (0..24).
  - Klein drain: `(j+64, k+67, 0, 177, w, 10)`, `w = kleinDrainingScaled` (0..30).
  - Klein charge: `(j+116, k+67, 0, 177, w, 10)`, `w = kleinChargingScaled` (0..30).
  - Relay energy: `(j+64, k+6, 30, 177, w, 10)`, `w = relayEnergyScaled` (0..102), formula `latentEnergy * 102 / relayMaximum`.
- Text (colour 4210752): "Relay" at (30,6). `kleinDrainPoints` at (64,80). `kleinChargePoints` at (116,80). `scaledEnergy/80` at (90,19).
- Note: the burn and cook bars are drawn but no fuel burn happens in `n_`; the fuel-destroy path is `destroyItem`.

## Antimatter relay mk2 and mk3 (`TileRelay2`, `TileRelay3`, `ContainerRelay2`, `ContainerRelay3`, `GuiRelay2`, `GuiRelay3`)
- Rates and maximums: see the table above. Code is the same shape as mk1 (48 methods each, same outline).
- Container and GUI layout: NOT READ yet (next pass).

### Antimatter relay mk2 (`ContainerRelay2`, `GuiRelay2`, texture `/ee/art/gui/array2.png`, GUI 193 x 182)
- Same tick and rules as mk1 (above), rates: output 192, relayMaximum 1000000, WOFT "relay2".
- Slots: 0 at (84,44) (drain). Inputs 1..12 at `(26 + m*18, 18 + n*18)`, index `m*4+n+1`, m 0..2, n 0..3. Slot 13 at (144,44) (charge). Player main `(16 + k*18, 101 + i*18)`, hotbar `(16 + j*18, 159)`.
- Gauges (j,k = gui left/top): burn `(j+84, k+36-l, 194, 13-l, 14, l+2)` with `l` = burnTimeRemainingScaled; cook `(j+108, k+43, 194, 14, i1+1, 16)`; klein drain `(j+81, k+68, 0, 183, w, 10)`; klein charge `(j+133, k+68, 0, 183, w, 10)`; relay energy `(j+86, k+6, 30, 183, w, 10)`.
- Text: "Relay MK2" at (28,6); drain points (81,81); charge points (133,81); `scaledEnergy/80` at (107,19).

### Antimatter relay mk3 (`ContainerRelay3`, `GuiRelay3`, texture `/ee/art/gui/array3.png`, GUI 212 x 194)
- Same tick and rules as mk1, rates: output 640, relayMaximum 10000000, WOFT "relay3".
- Slots: 0 at (104,58) (drain). Inputs 1..20 at `(28 + m*18, 18 + n*18)`, index `m*5+n+1`, m 0..3, n 0..4. Slot 21 at (164,58) (charge). Player main `(26 + k*18, 113 + i*18)`, hotbar `(26 + j*18, 171)`.
- Gauges: burn `(j+104, k+51-l, 213, 13-l, 14, l+2)`; cook `(j+128, k+57, 213, 14, i1+1, 16)`; klein drain `(j+101, k+82, 0, 195, w, 10)`; klein charge `(j+153, k+82, 0, 195, w, 10)`; relay energy `(j+105, k+6, 30, 195, w, 10)`.
- Text: "Relay MK3" at (38,6); drain points (101,95); charge points (153,95); `scaledEnergy/80` at (127,19).
- Note: the mk2/mk3 GUIs draw the burn bar with `l+2` height and the mk1 with `l+1`. Copy as written.

## Dark matter furnace (`ee\TileDMFurnace.java`, `ContainerDMFurnace.java`, `GuiDMFurnace.java`)

Tile fields: `items` = new aan[19] (slots 0..18). `furnaceBurnTime` (int), `currentItemBurnTime` (int, GUI sync), `furnaceCookTime` (int), `woftFactor` (float, 1.0). Base TileEE facing and removal rules as in `devices.md`.
Speed and time constants: cook threshold 9 (smelt when `furnaceCookTime >= 9`). Both burn and cook advance by `max(1, getWOFTReciprocal("dmFurnace", woftFactor))` per tick (int cast). The name "dmFurnace" is the WOFT key.
Stack limit `d()` = 64. `a()` = items.length (19).

### Slots (ContainerDMFurnace)
| Index | x,y | Role |
|---|---|---|
| 0 | 49,53 | fuel (klein star or fuel item) |
| 1 | 49,17 | smelt input (the one being smelted) |
| 2..9 | `13 + m*18, 8 + n*18`, index `m*4+n+2`, m 0..1, n 0..3 | feed inputs; `canSmelt` moves the first non-empty one into slot 1 |
| 10 | 109,35 | output (main result) |
| 11..18 | `131 + o*18, 8 + p*18`, index `o*4+p+11`, o 0..1, p 0..3 | overflow outputs (up to 64 each) |
- Player main `(8 + k*18, 84 + i*18)`, hotbar `(8 + j*18, 142)`.

### Tick (TileDMFurnace#n_), server side only (`!i.F`)
1. `woftFactor = getPedestalFactor * getPlayerWatchFactor`.
2. If `furnaceBurnTime > 0`: decrement by `max(1, recip)`. If it reaches <= 0, set 0.
3. If not remote:
   a. If `furnaceBurnTime <= 0` and `canSmelt()`: `furnaceBurnTime = currentItemBurnTime = getItemBurnTime(items[0], false) / 16`. If that is > 0: consume fuel from slot 0 (klein star is NOT consumed; a stack with a container item (`m()`, returns a `l()` item) is replaced by it; otherwise count--, cleared at 0).
   b. If `isBurning()` and `canSmelt()`: `furnaceCookTime += max(1, recip)`; at `>= 9`: `furnaceCookTime = 0`, `smeltItem()`.
   c. Else: for slots 11..18 that are full (`count >= maxStack`) try `tryDropInChest` (moves to a chest). Then `furnaceCookTime = 0`, `furnaceBurnTime = 0`.
   d. Block update when state changed.

### Fuel values (TileDMFurnace#getItemBurnTime(stack, flag), before the `/16`)
- null -> 0.
- Klein star (`isKleinStar`): `takeKleinStarPoints(stack, flag ? 0 : 32)` succeeds -> 1600 (so in tick, 1600/16 = 100 per 32 points).
- Block with material `acn.d` (wood-type) and id < 256: 300.
- `yr.D`: 100. `yr.m`: 6400. `yr.ay`: 3200. `pb.y` (block): 100. `EEItem.alchemicalCoal`: 25600. `EEItem.mobiusFuel`: 102400. `EEItem.aeternalisFuel`: 409600.
- Else `ModLoader.addAllFuel(id, damage)` (vanilla/addon fuels, default NOT READ).
- Note: `yr.D`, `yr.m`, `yr.ay`, `pb.y` are unresolved vanilla letters (see letters.json for their names if present).

### canSmelt (TileDMFurnace#canSmelt)
- If slot 1 empty: take the first non-null from slots 2..9 (copy), clear source. If still empty: false.
- `result = smelting result of slot 1` (`dy.a().getSmeltingResult`). null -> false.
- Output slot 10 empty -> true.
- If slot 10 does not match result: try `tryDropInChest(copy of slot 10)`; if it goes, slot 10 cleared and true. Else move slot 10 into the first empty overflow slot 11..18 (or merge up to 64) and clear; true when it moved. If no room: fall through.
- Slot 10 `count < d()` and `count < result.maxStack` -> true.
- Else drop full overflow stacks into chest; if slot 10 empty -> true; else push into overflow slots; else `slot10.count < result.maxStack`.

### smeltItem (TileDMFurnace#smeltItem)
- Result copy into slot 10 (empty) or added to count if the same item. Ore doubling: when the input (slot 1 id) is an ore block (`EEMaps.isOreBlock`) and `nextInt(2) == 0`: the output gets +1 (merge case: +1 only while count < max; otherwise `bonusApply` = the extra goes after the stack moves out).
- If slot 10 count == max: `tryDropInChest` slot 10; if that fails, move to first empty overflow slot. If `bonusApply`, a fresh result is placed in slot 10 again.
- Input slot 1: container item replacement or count--. Cleared below 1.

### Energy and sides
- `receiveEnergy(f, side, doSend)`: if `canSmelt()`: if doSend, `furnaceBurnTime += f`; true. Else false. So it accepts only when it could smelt.
- `sendEnergy`, `passEnergy`, `sendAllPackets`: all empty/false. `relayBonus()` = 0.
- Sides: `getStartInventorySide(side)`: side 1 (top) -> 0, else -> 1. `getSizeInventorySide(side)`: side 1 -> 1 (fuel slot 0 only, from top), else -> 18 (slots 1..18, inputs and outputs).
- `onBlockActivated`: opens the GUI (`GuiIds`); `getTextureForSide` and `getInventoryTexture`: NOT READ.
- `randomDisplayTick` (flames particles, lines 555-600): NOT READ.

### GUI (GuiDMFurnace)
- Texture `/ee/art/gui/dmfurnace.png`. Size 178 x 165 (`b`, `c`). Background drawn at (0,0).
- Title "DM Furnace" at (57,5). "Inventory" at (57, 165-96+2 = 71), colour 4210752.
- Fuel bar (drawn only while `isBurning()`): `(j+49, k+48-l, 179, 12-l, 14, l+2)`, with `l = getBurnTimeRemainingScaled(12)`. Formula of `getBurnTimeRemainingScaled` (lines 254-260): NOT READ.
- Cook bar: `(j+73, k+34, 179, 14, i1+1, 16)`, with `i1 = getCookProgressScaled(24)`. Formula (lines 250-252): NOT READ.

## Red matter furnace (`ee\TileRMFurnace.java`, `ContainerRMFurnace.java`, `GuiRMFurnace.java`)
Read as a diff against the dark matter furnace above. Everything not listed here is the same as the DM furnace (same method names, same field types).
- `items` = new aan[27] (slots 0..26). Stack limit and facing as DM.
- WOFT key "rmFurnace" (not "dmFurnace"). Burn and cook both advance by `max(1, recip)`.
- Fuel: `currentItemBurnTime = furnaceBurnTime = getItemBurnTime(items[0]) / 48` (DM: `/16`, with a flag argument). The RM `getItemBurnTime(stack)` (one argument) body is NOT READ; it is not the DM table.
- Cook: a loop, not an if: `for (cook += max(1, recip); cook >= 3 && canSmelt(); updateBlock = true) { cook -= 3; smeltItem(); }`. So up to several smelts per tick, threshold 3 (DM: 9, one smelt).
- Cook progress for GUI: `getCookProgressScaled(i)` = `(cook + (isBurning() && canSmelt() ? 1 : 0)) * i / 3` when the world is not remote, else 0. (DM: `cook * i / 10`.)
- Chest check in tick: the `else` branch of the burn test drops full overflow stacks 15..26 (DM: 11..18), then cook and burn reset to 0.
- Input: `canSmelt` scans slots 2..13 (DM: 2..9) into slot 1. Output slot 14 (DM: 10). Overflow slots 15..26 (DM: 11..18). `canSmelt` and `addItem` use these indices.
- `addItem`: fuel scan 0..13 (DM: 0..9); `extractItem` for an empty slot 14..26 (DM: 10..18); the RM `extractItem` has NO klein-star-in-slot-0 early return (DM has it).
- Name string "RM Furnace".
- `smeltItem` (ore doubling, RM): NOT READ (the diff output was cut at 150 lines).
- `getSizeInventorySide`, `receiveEnergy` in RM: NOT READ (DM values above assumed the same; verify).

### Slots (ContainerRMFurnace)
| Index | x,y | Role |
|---|---|---|
| 0 | 65,53 | fuel |
| 1 | 65,17 | smelt input |
| 2..13 | `11 + m*18, 8 + n*18`, index `m*4+n+2`, m 0..2, n 0..3 | feed inputs |
| 14 | 125,35 | output |
| 15..26 | `147 + o*18, 8 + p*18`, index `o*4+p+15`, o 0..2, p 0..3 | overflow outputs |
- Player main `(24 + k*18, 84 + i*18)`. Hotbar `(24 + j*18, 142)` (ContainerRMFurnace.java line 35).

### GUI (GuiRMFurnace)
- Texture `/ee/art/gui/rmfurnace.png`. Size 209 x 165 (`b` = 209; `c` unchanged = 165).
- Title "RM Furnace" at (76,5). "Inventory" at (76, 71). Colour 4210752.
- Fuel bar (only while `isBurning()`): `(j+65, k+48-l, 210, 12-l, 14, l+2)`, `l = getBurnTimeRemainingScaled(12)`.
- Cook bar: `(j+88, k+34, 210, 14, i1, 16)`, `i1 = getCookProgressScaled(24)`. Note: no `+1` here (DM has `i1+1`).
- RM ore doubling (`smeltItem`, read from the diff): the output gets +1 EVERY smelt when the input is an ore block (`EEMaps.isOreBlock`), no 50% roll (DM rolls `nextInt(2) == 0`). Merge case: +1 only while count < max, else `bonusApply`.
- RM sides (`getStartInventorySide` / `getSizeInventorySide`): bottom (side 0) -> start 0, size 1 (fuel slot 0 only). Top (side 1) -> start 1, size 13 (slots 1..13, input). Other sides -> start 14, size 13 (slots 14..26, output).
- RM `getItemBurnTime(stack)` table: same order as DM, values not re-read (lines 467-495 were read: klein 32 points -> 1600; wood-type 300; `yr.D` 100; `yr.m` 6400; `yr.ay` 3200; `pb.y` 100; alchemicalCoal 25600; mobiusFuel 102400; aeternalis 409600; else `ModLoader.addAllFuel`). Identical to DM apart from the flag argument: RM always uses 32 klein points.
- RM textures: `getTextureForSide`: `rmFurnaceFront` on the facing side, `rmBlockSide` elsewhere. GUI opened with `GuiIds.RM_FURNACE`.

## DM and RM blocks (`ee\TileDMBlock.java`, `ee\TileRMBlock.java`)
- Tile entities with no logic: `canUpdate()` = false (never ticks). No slots, no NBT of their own beyond TileEE.
- Texture: all sides and the item icon use `EEBase.dmBlockSide` (DM) or `EEBase.rmBlockSide` (RM).
- Breaking tool and block drops: in BlockEEStone (NOT READ, see below).

## Transmutation tablet tile (`ee\TileTransTablet.java`)
- No slots, no tick. `getTextureForSide(i)`: side 0 -> `EEBase.transTabletBottom`; side 1 -> `EEBase.transTabletTop`; other sides -> `EEBase.transTabletSide`.
- `getInventoryTexture(i)`: side 1 -> top; else side.
- `onBlockActivated(player)`: if the world is not remote, `player.openGui(mod_EE, GuiIds.TRANS_TABLE, world, x, y, z)`. Returns true.
- Its container, GUI and the search/learning logic: `ContainerTransmutation` (547 lines), `TransTabletData` (472 lines), `SlotTransmute`, `SlotTransmuteInput`, `SlotConsume`: NOT READ yet.

## Alchemical chest (`ee\TileAlchChest.java`, `ContainerAlchChest.java`, `GuiAlchChest.java`)

Tile: `items` = new aan[113] (slots 0..112). Fields: `repairTimer` (int 0), `eternalDensity` (int, slot of the void ring or eternal density, -1 = none), `repairOn`, `condenseOn`, `interdictionOn`, `timeWarp`, `lidAngle`, `prevLidAngle`, `numUsingPlayers`, `ticksSinceSync`, `initialized`, `foundAttractionRing`, `attractionOn`. Stack limit `d()` = 64 (per TileDMFurnace-like code; NOT verified here).
Container and GUI use it as a plain chest (`isChest` also counts `hb` chests for `tryDropInChest`).
Saved NBT: the items and the chest's own fields (lines 211-248 NOT READ).

### Flags set each time `j()` runs (TileAlchChest#j, lines 190-268, server side only; also after `super.j()`)
Scan all 113 slots; the flags are the union of what is present:
| Item in any slot | Flag set | Other effect |
|---|---|---|
| `EEItem.repairCharm` | `repairOn` = true | doRepair each tick |
| `EEItem.watchOfTime` | `timeWarp` = true | effect NOT READ (not used in n_) |
| `ItemVoidRing` (any) | `eternalDensity` = its slot; `condenseOn` and `attractionOn` = true (through `foundAttractionRing`) | the ring gets damage+1 and NBT `active` = true when its damage bit 0 is 0 |
| `EEItem.eternalDensity` | `eternalDensity` = its slot; `condenseOn` = true | damage+1 and `active` = true when damage bit 0 is 0 |
| `ItemAttractionRing` | `attractionOn` = true | damage+1 and `active` = true when damage bit 0 is 0 |
| `EEBlock.eeTorch` with damage 0 (interdiction torch in a slot) | `interdictionOn` = true | `isInterdicting()` returns this flag |
- Each flag is written only when it changes. If `condenseOn` changes to false and no eternal density is found, `eternalDensity = -1`.
- Interdiction flag change also sends a block update.

### Per tick (TileAlchChest#n_, lines 475-523)
1. Every 20 ticks (`(++ticksSinceSync % 20) * 4 == 0`, same precedence as the condenser): `world.f(x,y,z, 1, numUsingPlayers)`.
2. Lid: `prevLidAngle = lidAngle`. Opens +0.1 per tick (clamp 1.0) while players > 0, closes -0.1 (clamp 0) otherwise. Sounds "random.chestopen" (when players start, lid 0) and "random.chestclosed" (lid crosses 0.5 going down), volume 0.5, pitch `rand*0.1+0.9`.
3. `repairOn` -> `doRepair()`.
4. `attractionOn` -> `doAttraction()`.
5. `condenseOn` and `eternalDensity >= 0` -> `doCondense(items[eternalDensity])` (same shape as the condenser; body NOT READ in this chest).

### doRepair (TileAlchChest#doRepair, lines 270-296)
- `repairTimer`: when it is >= 20, run the pass and set it to 0; then it is incremented every tick. So one pass every 21 ticks.
- Pass: every slot 0..112 with a stack: skip if the item id is in `EEMaps.chargedItems` (charged items are not repaired). Otherwise, if the stack is damageable (`e()`) and damage >= 1: damage -= 1.
- Effect: 1 durability point per 21 ticks per item in the chest, for every damageable item except charged ones.

### doAttraction (TileAlchChest#doAttraction, lines 525-545)
- Identical in code to the condenser's doAttraction: box radius 10 pulls `EntityLootBall` (twice, duplicated loop) and `EntityItem` with `PullItems`; box 0.5 / +1.25 grabs `EntityLootBall` and `EntityItem` with `GrabItems`. `PullItems` / `GrabItems` bodies NOT READ.

### isInterdicting and PushEntities (TileAlchChest#isInterdicting, #PushEntities, lines 671-710)
- `isInterdicting()` = `interdictionOn`. Who calls it (the torch or the chest) is NOT READ here.
- `PushEntities(entity, i, j, k)` (push from the point (i, j, k), the torch or chest position): skipped for players and item entities. `dx = i - ent.x`, `dy`, `dz` likewise. `d4 = (dx²+dy²+dz²)²`. If `d4 <= 6^4 = 1296`: `vx = -(dx*0.02/d4) * 216`, `vy`, `vz` likewise (216 = 6^3). Clamp: vx and vz: > 0 -> +0.22, < 0 -> -0.22. vy: > 0.2 -> +0.12; < -0.1 -> +0.12 (both branches set +0.12, as written in the source). Then the entity's motion `r += vx`, `s += vy`, `t += vz`.
- So the push radius is 6 blocks (sqrt(1296) on the squared-distance scale: `d4` is distance^4, so `dist^4 <= 1296` means dist <= 6).

### Slots and GUI
- `ContainerAlchChest(iinventory, pinventory, flag)`: `numRows = items.length / 13` = 113 / 13 = **8** (integer). Only slots 0..103 get a slot in the container; slots 104..112 are not shown (no GUI slot). `freeRoaming = !flag`.
- Chest slots: index `i1 + j*13` for `j` 0..7, `i1` 0..12, at `(12 + i1*18, 5 + j*18)`.
- Player main: index `j1 + k*9 + 9` at `(48 + j1*18, 152 + k*18)`, k 0..2. Hotbar: index `l` at `(48 + l*18, 210)`.
- `GuiAlchChest`: texture `/ee/art/gui/alchest.png`. Window 255 wide x 230 tall (`b` = 255, `c` = 230). `inventoryRows = 8`. Draws the top part `(j, k, 0, 0, 255, 8*18+5 = 149)` and the bottom `(j, k+149, 0, 149, 255, 81)`. No text (`d()` empty).

## Nova catalyst and nova cataclysm (`ee\TileNovaCatalyst.java`, `ee\TileNovaCataclysm.java`)
Both are TileEE with `fuseLit` (boolean, false). Shared code (lightFuse, onNeighborBlockChange, onBlockClicked, onBlockDestroyedByPlayer, n_) has the same shape in both; the differences are noted.

### How the fuse is lit
- `n_()` (every tick, catalyst lines 20-34; cataclysm 64-78 identical): for each of the 6 face neighbours (x±1, y±1, z±1): if the block there is `pb.ar` (id `pb.ar.bO`, the block that lights the nova: NOT RESOLVED, see letters.json), call `lightFuse()`.
- `lightFuse()` (lines 137-143, both): if not lit: `fuseLit = true`, the block is removed (`world.g(x,y,z,0)`, set to air), then `onBlockDestroyedByPlayer()` runs (spawns the blast, below).
- `onNeighborBlockChange(l)` (catalyst 197-201): if `l > 0`, `pb.m[l].g()` (the neighbour block is a solid/full-cube type), and `world.x(x,y,z)` (receiving redstone power): `lightFuse()`. So redstone power lights it. Cataclysm: same method (NOT re-read; assumed same, verify).
- `onBlockClicked(player)` (catalyst 204-210): if the player holds an item with id `yr.i.bQ` (the item id `yr.i` is NOT RESOLVED; letters.json may name it), `lightFuse()`. Then the normal click.
- `onBlockActivated` (catalyst 213-215): returns false (no GUI, no action).

### Blast on lit (onBlockDestroyedByPlayer, catalyst 239-255; cataclysm 240-256)
- Server side only.
- Not lit (broken without fuse): drop one `EEBlock.eeStone` with damage 10 (catalyst) or damage 11 (cataclysm), via `dropBlockAsItem_do`.
- Lit: spawn `EntityNovaPrimed` (catalyst) or `EntityCataclysmPrimed` (cataclysm) at the block centre (`x+0.5, y+0.5, z+0.5`). If `player` name is set and that player is online, the entity is created with that player as its owner (`this.i.a(player)`). Then `fuse = nextInt(fuse/2) + fuse/4` (random fuse with the entity's base fuse value; base value NOT READ in the entity class).
- The catalyst's entity is the nova entity (`EntityNovaPrimed` fuse is random; blast size/strength in `ExplosionNova` NOT READ).

### Cataclysm: destroyed by explosion (onBlockDestroyedByExplosion, cataclysm 226-237)
- Always spawns `EntityCataclysmPrimed` at the block centre with `fuse = 0` (instant). Catalyst has the same method (226-236) with the nova entity: body NOT READ in this pass beyond its shape.

### Not read
- `ExplosionNova` (blast size and radius), `EntityNovaPrimed` / `EntityCataclysmPrimed` base fuse and explosion call, `pb.ar` (the lighting block) identity, `yr.i` identity, `dropBlockAsItem_do` details, `putInChest` / `tryDropInChest` (the nova tiles drop into chests), `setDefaultDirection`, `getTextureForSide`, `randomDisplayTick`.
