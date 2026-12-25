# IC2 EU energy network: exact rules

Sources: `assets/decompiled/IC2` (core `ic2\core\EnergyNet.java`, API `ic2\api\energy\*`, `ic2\core\block\wiring\*`, `ic2\core\item\ElectricItem.java`, `ic2\api\ElectricItem.java`, `ic2\core\IC2.java`, `ic2\core\ExplosionIC2.java`). `TileEntityElectricBlock` is a decompile stub; its methods were read as bytecode (`javap -p -c` of the class taken from `assets/direwolf20/mods/IC2.jar`). Units: EU. "Packet" = the amount a source offers in one emit call. Names like `yc`, `any`, `ur` are obfuscated Minecraft types.

### Emitting energy

Entry: `EnergyNet#emitEnergyFrom(source, amount)` (core `EnergyNet.java:114`). Reached from the public API wrapper (`ic2\api\energy\EnergyNet#emitEnergyFrom`) and from `EventHandler#onEnergyTileSource`, which sets `event.amount` to the returned leftover.

1. If `source.isAddedToEnergyNet()` is false: log a warning and return `amount` (nothing sent, all returned).
2. If the source has no cached path list: cache `discover(source, reverse=false, lossLimit = source.getMaxEnergyOutput())`. The cache is kept until invalidated (see Path discovery).
3. Build the active list: for each cached path, keep it if `sink.demandsEnergy() > 0` AND `path.loss < amount`. Add `1/path.loss` to `totalInvLoss` for each kept path.
4. `Collections.shuffle` the active list (random order).
5. Trim: while `size(active) > amount`, drop the last path and subtract its `1/loss` from `totalInvLoss`. So at most `amount` paths are used, chosen at random.
6. Round loop, while active is non-empty and `amount > 0`:
   a. For each active path `p` (in list order):
      - `provided = floor( round(amount / totalInvLoss / p.loss * 1e5) / 1e5 )`. Each path's share is proportional to `1/loss`; the 1e5 round trip only removes float noise.
      - `lossInt = floor(p.loss)` (integer part only).
      - If `provided > lossInt`: `returned = sink.injectEnergy(p.targetDirection, provided - lossInt)`.
        - If `returned == 0` AND `sink.demandsEnergy() > 0`: the path stays in the active list for the next round, with its `1/loss` added to the new total.
        - Else if `returned >= provided - lossInt`: clamp `returned = provided - lossInt` (the sink refused everything). Log "API ERROR" at most once per 100 ticks if the sink is at fault. The path leaves the active list.
        - Else (partial acceptance): the path leaves the active list.
        - `consumed += provided - returned`. `injected = provided - lossInt - returned`. Add `injected` to this path's per-call total.
      - Else (`provided <= lossInt`): the path stays active, with its `1/loss` added to the new total. Nothing consumed.
   b. If `consumed == 0` and the active list is non-empty: drop the last active path and subtract its `1/loss` from the new total (so the loop cannot spin).
   c. `totalInvLoss = newTotal`, `amount -= consumed`.
7. After the loop, for every path that delivered energy this call (`injected` summed over rounds):
   - `path.totalEnergyConducted += injected`.
   - If `injected > path.minInsulationEnergyAbsorption`: shock step, then insulation-breakdown step (see Overload).
   - If `injected >= path.minConductorBreakdownEnergy`: conductor-breakdown step (see Overload).
8. Return `amount`: the energy not consumed. Consumed includes the loss part, so the source pays `provided` for a path and the sink receives `provided - floor(loss)` less refusals.

Key consequences:
- Losses below 1 EU are never deducted. A path of total loss 0.2 (copper) passes the whole packet to the sink. Fractional loss only changes the share split (weight `1/loss`); the deduction is `floor(loss)` per path per round. A path of loss 2.5 deducts 2.
- A source sends zero or more paths per call; a call can run several rounds. An unused share is re-split over the remaining paths in the next round.
- Each sink gets at most one path (see Path discovery), so two routes to one sink do not double the sink's share.

Packets per tick per source (the source's own tick decides how often it calls emit): an electric block calls once per tick (packet = its output); a transformer calls once per tick when powered (packet = high output), or up to 4 times per tick when unpowered (packet = low output). See Storage and Transformers.

### Path discovery

`EnergyNet#discover(emitter, reverse, lossLimit)` (core `EnergyNet.java:333`) builds the list of `EnergyPath` objects. `discoverTargets(emitter, reverse, lossLimit)` (line 511) returns just the targets.

Neighbour test, `getValidReceivers(tile, reverse)` (line 522): for each of the six directions, the neighbour `t` qualifies when `t` is an `IEnergyTile` that `isAddedToEnergyNet()`, and:
- forward: `tile.emitsEnergyTo(t, dir)` AND `t.acceptsEnergyFrom(tile, dir.inverse)`;
- reverse: `tile.acceptsEnergyFrom(t, dir)` AND `t.emitsEnergyTo(tile, dir.inverse)`.

Search (lines 333-371):
- Queue starts with the emitter (FIFO). Each node is expanded only if `!tile.r()` (not invalid; `r()` is presumably `isInvalid`, not confirmed).
- For each valid neighbour `v` other than the emitter: `add = 0` for non-conductors (sinks, sources, anything not `IEnergyConductor`); for conductors `add = max(v.getConductionLoss(), 1e-4)`.
- Skip `v` if it is a conductor and `currentLoss + add >= lossLimit`. Sinks are not gated by `lossLimit` here.
- Accept (record) `v` if it has no record yet, or if its recorded loss is strictly greater than `currentLoss + add`. The record is `(face by which v was entered, loss)`. The face is `inverse(dir)`, i.e. the face of `v` that points back to the node it came from.
- If `v` is a conductor, move it to the back of the queue (remove, then add), so improved conductors are re-expanded. Sinks and sources are recorded but never expanded (unless a tile is both a conductor and a sink, e.g. the old luminator).
- Loss is therefore the sum of conductor losses along the cheapest route (the route's own conductor included). A sink adjacent to the emitter has loss 0.

Paths (lines 373-508): for each recorded tile of the wanted kind (forward: `IEnergySink`; reverse: `IEnergySource`):
- `path.loss = recorded loss` if `> 0.1`, else `0.1`.
- Walk back from the target: step to the previous tile by the recorded face, until the emitter. Each step must land on an `IEnergyConductor`; otherwise the path is discarded (a message is printed when the tile is non-null). Each conductor is added to `path.conductors` (a set) and widens the bounding box `min/max X,Y,Z` to include the conductor cell.
- Path minimums over its conductors: `minInsulationEnergyAbsorption`, `minInsulationBreakdownEnergy`, `minConductorBreakdownEnergy`, each initialized to `Integer.MAX_VALUE`.
- One path per sink: the sink's record is the cheapest route only.

Cache rules:
- The forward path list for a source is built lazily on its first emit with `lossLimit = source.getMaxEnergyOutput()` at that moment. It is stored in a weak map keyed by the source.
- `EventHandler` (line 582) calls `addTileEntity` on `EnergyTileLoadEvent` and `removeTileEntity` on `EnergyTileUnloadEvent`.
- `addTileEntity(t)` (line 67): only if `t` is an `IEnergyAcceptor` (sinks and conductors) and not already added. Reverse-discover from `t` with no loss limit. For each reached source that is cached and where `!(source.getMaxEnergyOutput() <= reverseLoss)`, remove that source's whole cache. A newly added source does nothing.
- `removeTileEntity(t)` (line 83): only if `t` was added. If `t` is an acceptor: reverse-discover from `t`. For each reached cached source with `maxOutput > reverseLoss`: if `t` is a conductor, remove the source's whole cache; otherwise remove only the first path whose target is `t`. If `t` is a source, remove its cache.
- Caches are never cleared by time, by energy changes or by a source's max output changing by itself. Only load/unload events invalidate them. UNCLEAR: whether any source changes its max output without an unload/load (the transformer does, see Transformers, by re-adding itself).

Totals (`getTotalEnergyConducted/Emitted/Sunken`, lines 265-331): sums of `path.totalEnergyConducted` over the cached paths that contain the tile (conductor) or target the tile (sink), found by reverse discovery. The cable detector uses `getTotalEnergyEmitted`.

### Overload

Overload happens in two places: the net (cables and the shock step) and the receiving block's `injectEnergy` (machines). The net never explodes a machine itself. Thresholds below are compared to `injected` (energy one path delivered in this call, summed over rounds).

Shocking entities (`EnergyNet#emitEnergyFrom` lines 209-238; `EnergyNet#onTick` lines 44-62):
- Condition: `injected > path.minInsulationEnergyAbsorption`.
- Box: living entities intersecting the path's bounding box grown by 1 block on the low side and 2 on the high side (`[min-1, max+2)` on each axis).
- For each such entity: `maxShock = max over conductors c of the path, where the entity intersects c's cell box [x-1, x+2) x [y-1, y+2) x [z-1, z+2), of (injected - c.getInsulationEnergyAbsorption())`, starting at 0. A conductor whose absorption equals the path minimum ends the scan early; this does not change the result, since that conductor gives the largest shock.
- The entity's entry in a per-net map (keyed weakly by entity) gains `maxShock` (0 is still added).
- `onTick(world)` runs once per world tick: for each entity in the map, `damage = (total + 63) / 64` (integer division, so 1 damage per started 64 EU, rounded up; 0 for total 0), applied as `IC2DamageSource.electricity` when `target.S()` is true (presumably "is alive", not confirmed). The map is then cleared.
- Damage unit: Minecraft hit points (half hearts).

Insulation breakdown (lines 240-249): inside the same `injected > minAbsorption` branch. If `injected >= path.minInsulationBreakdownEnergy`, each conductor with `injected >= c.getInsulationBreakdownEnergy()` gets `removeInsulation()`. For every cable this is 9001 (see Cables) and `TileEntityCable#removeInsulation` is empty, so nothing happens. The insulation never burns in this build.

Conductor breakdown (lines 252-258): not gated by absorption. If `injected >= path.minConductorBreakdownEnergy`, each conductor with `injected >= c.getConductorBreakdownEnergy()` gets `removeConductor()`. For a cable, `removeConductor` (`TileEntityCable#removeConductor`, line 420) sets its block to air (`k.e(x,y,z,0)`) and sends network event 0 (effect). The cable is then unloaded, which invalidates caches. Melting is the only real cable damage.

Machine overload (`injectEnergy` of the receiving block; no tier scaling):
- Electric block (`TileEntityElectricBlock#injectEnergy`, bytecode, method at javap line ~516): if `amount > output`, call `IC2.explodeMachineAt(world, x, y, z)` and return 0. Otherwise accept.
- Transformer (`TileEntityTransformer#injectEnergy`, lines 126-139): if `amount > getMaxSafeInput()`, explode and return 0.
- Explosion (`IC2#explodeMachineAt`, `IC2.java:2432`): the block at (x,y,z) is set to air, then `ExplosionIC2(world, null, x+0.5, y+0.5, z+0.5, power=2.5, drop=0.75, entityDamage=0.75)` runs `doExplosion()`. Power is 2.5 for every machine; there is no per-tier power. `doExplosion` ray count derives from `power / 0.4` (ceil 7 for 2.5). Entity damage and drop details were not read.
- UNCLEAR: an exploded machine returns 0 accepted; the net then sees `returned == 0` and may keep the path active if `demandsEnergy() > 0` (a destroyed tile may still report demand). A second explosion in the same call may be possible with several paths. Not verified.

### Cables

Source: `TileEntityCable` (`ic2\core\block\wiring\TileEntityCable.java`). Fields: `cableType` (0-13), `color` (dye 0 = none), `foamed` (0 none, 1 fresh foam, 2 hardened), `foamColor`.

Type id to item (`ItemCable#d`, lines 34-66; block meta = type id, `BlockCable#createTileEntity` line 292: 11 is the detector, 12 the splitter):

| id | item name | loss/block (getConductionLoss) | thickness px (getCableThickness) | insulation absorption (getInsulationEnergyAbsorption) | insulation breakdown | conductor breakdown (max packet before melting) |
|---|---|---|---|---|---|---|
| 0 | itemCable | 0.2 | 6 | 32 | 9001 | 33 |
| 1 | itemCableO | 0.3 | 4 | 8 | 9001 | 33 |
| 2 | itemGoldCable | 0.5 | 3 | 8 | 9001 | 129 |
| 3 | itemGoldCableI | 0.45 | 5 | 32 | 9001 | 129 |
| 4 | itemGoldCableII | 0.4 | 6 | 128 | 9001 | 129 |
| 5 | itemIronCable | 1.0 | 6 | 0 | 9001 | 2049 |
| 6 | itemIronCableI | 0.95 | 8 | 128 | 9001 | 2049 |
| 7 | itemIronCableII | 0.9 | 10 | 512 | 9001 | 2049 |
| 8 | itemIronCableIIII (sic) | 0.8 | 12 | 9001 | 9001 | 2049 |
| 9 | itemGlassCable | 0.025 | 4 | 9001 | 9001 | 513 |
| 10 | itemTinCable | 0.025 | 5 | 3 | 9001 | 6 |
| 11 | itemDetectorCable | 0.5 | 8 | 9001 | 9001 | 2049 |
| 12 | itemSplitterCable | 0.5 | 8 | 9001 | 9001 | 2049 |
| 13 | (no item) | 0.025 (default) | 16 | 0 (default) | 9001 | 0 (default) |

Thickness is `p/16` of a block (`getCableThickness`), so the column is in 1/16 block units. Loss used in discovery is `max(loss, 1e-4)`. The "max packet" the task asks for is the conductor breakdown column; no other max-packet field exists. Id 13 has no item and no reachable path in practice.

Insulation ladder (`tryAddInsulation` line 123, `tryRemoveInsulation` line 160): add: 1 to 0, 2 to 3, 3 to 4, 5 to 6, 6 to 7, 7 to 8 (absorption goes up). Remove is the reverse: 0 to 1, 3 to 2, 4 to 3, 6 to 5, 7 to 6, 8 to 7. Each change calls `changeType`, which unloads and reloads the tile (cache invalidation). These only run when the server is simulating.

Painting (`changeColor(newColor)`, lines 84-117). Allowed when:
- `(foamed != 0 OR (color != newColor AND type NOT IN {1,2,5,10,11,12}))`, AND
- `(foamed <= 0 OR foamColor != newColor)`.
So bare cables of types 1, 2, 5, 10, 11, 12 cannot be painted; the others can. A foamed cable repaints only its foam colour. Painting an unfoamed cable unloads and reloads it, then sets `color`.

Connection (`acceptsEnergyFrom` line 228, `emitsEnergyTo` line 233, `canInteractWithCable` line 251):
- Cable to cable: they connect when `this.color == 0 OR other.color == 0 OR this.color == other.color`. Colour 0 (none) connects to everything.
- Cable accepts from any non-cable emitter (direction ignored).
- Cable emits to any non-cable receiver, except a luminator which must accept (`canCableConnectFrom`).
- `canInteractWith(te)` (line 241): cable rule for cables, luminator rule for luminators, else true for any sink, source or conductor.

Foam (`changeFoam(byte, duringLoad)`, line 488): state 1 (fresh foam) sets foamColor 7 and a per-tick callback: each tick with a 1/500 chance, when `light * 6 >= random(1000)`, the state becomes 2 (hardened). Setting 2 or removing foam re-places the block's metadata (an internal refresh). Foam does not change energy rules; it only sets appearance and the paint rule above.

Detector cable (`TileEntityCableDetector`, type 11, lines 6-54): every 20 ticks (`tickRate`), reads `getTotalEnergyEmitted(this)` (the cumulative energy that passed through it). On the first sample only the value is stored. Later: if the new total is larger than the last, it becomes active; otherwise inactive. A change of activity updates the block (the texture uses the active bit). Only runs on the simulating side.

Splitter cable (`TileEntityCableSplitter`, type 12, lines 8-42): every 20 ticks it compares the world's redstone-powered test at its position (`yc.A`) with whether it is currently in the net. If powered equals "in net", it toggles: posts an unload and clears the flag when it was in the net, or posts a load and sets the flag when it was not. Net effect: the splitter is in the energy net exactly when it is NOT redstone-powered, checked every 20 ticks (first check on the first tick).

### Storage

BatBox, MFE and MFSU are `TileEntityElectricBlock` subclasses with `super(tier, output, maxStorage)` (`TileEntityElectricBatBox` line 5, `TileEntityElectricMFE` line 5, `TileEntityElectricMFSU` line 5):

| block | tier | output (packet, EU/tick) | capacity (maxStorage) | name |
|---|---|---|---|---|
| BatBox | 1 | 32 | 40000 | "BatBox" |
| MFE | 2 | 128 | 600000 | "MFE" |
| MFSU | 3 | 512 | 10000000 | "MFSU" |

Constructor (bytecode): `tier`, `output`, `maxStorage` fields; `energy = 0`; redstone mode 0; `isEmittingRedstone = false`; `redstoneUpdateInhibit = 5`.

Sides (`acceptsEnergyFrom` = not facing; `emitsEnergyTo` = facing, both via `facingMatchesDirection`): the facing side (set by the wrench) is the only output. The other five faces accept.

Acceptance (`injectEnergy(dir, amount)`):
- If `amount > output`: explode (see Overload) and return 0.
- Else: `need = amount`; if `energy + amount >= maxStorage + output`, `need = maxStorage + output - energy - 1`. So the buffer can overfill to `maxStorage + output - 1`. `energy += need`. Return `amount - need`.
- `demandsEnergy() = maxStorage - energy` (may be negative once overfilled; the net then ignores the sink).
- `getMaxSafeInput() = output`.

Tick (`TileEntityElectricBlock#g`, bytecode lines 209-484), in this order:
1. Charge slot 0 (item out of the buffer): if `energy > 0` and slot 0 holds an electric item, `charged = ElectricItem.charge(stack0, energy, tier, false, false)`; `energy -= charged`.
2. Discharge slot 1 (item into the buffer), only if `demandsEnergy() > 0` and slot 1 is non-empty:
   - Electric item that `canProvideEnergy()`: `discharged = ElectricItem.discharge(stack1, maxStorage - energy, tier, false, false)`; `energy += discharged`.
   - Electric item that cannot provide: nothing.
   - Non-electric item: single-use items. If the item id equals the vanilla item `up.aC` (value 500 EU; identity UNCLEAR) or `Ic2Items.suBattery` (value 1000 EU), the value is `v`. If `v <= maxStorage - energy`, remove one from the stack (clear the slot at zero) and `energy += v`. Otherwise nothing: a single-use cell only goes in whole.
3. Emit (only if `energy >= output`), gated by redstone mode (see below). Post `EnergyTileSourceEvent(this, output)`; `energy -= output - event.amount`. The net sets `event.amount` to the leftover from `emitEnergyFrom`.
4. Redstone output: compute `shouldEmitRedstone()` (below). If it differs from `isEmittingRedstone`, set it, call `setActive`, and notify neighbours.

Redstone mode (byte `redstoneMode`, cycled by a network event: `mode = (mode + 1) mod 6`; `redstoneModes = 6`). Its English message (`Redstone Behavior: ...`):

| mode | English text | Output redstone (shouldEmitRedstone) | Input effect on emitting (step 3) |
|---|---|---|---|
| 0 | Nothing | off | none (always emits when energy >= output) |
| 1 | Emit if full | on when `energy >= maxStorage` | none |
| 2 | Emit if partially filled | on when `energy > output` AND `energy < maxStorage` | none |
| 3 | Emit if empty | on when `energy < output` | none |
| 4 | Do not output energy | off | when the world's redstone-powered test at the block is true, do not emit; otherwise emit |
| 5 | Do not output energy unless full | off | when powered, emit only if `energy >= maxStorage`; when not powered, emit |

The redstone output is debounced: a changed value takes effect only after 6 consecutive ticks of the new value (`redstoneUpdateInhibit` counts down from 5; when it reaches 0 the change is accepted and it resets to 5; a matching value resets it to 5 at once).

Charge and discharge slot rules (summary): slot 0 only takes energy out (to items), slot 1 only puts energy in (from items). Each electric-item move is capped by the item's transfer limit (default 100 EU per tick per item, `ElectricItem.transferLimit`) and by its tier (the item's tier must be <= the block's tier: a BatBox only moves items of tier 1 or lower).

Wrench (`wrenchCanSetFacing`, line 591): allowed when the side differs from the current facing; `setFacing` unloads and reloads the tile (cache invalidation). Wrench removal: `TileEntityBlock#wrenchCanRemove` returns true and `getWrenchDropRate` returns 1.0 (`TileEntityBlock.java:161-168`). UNCLEAR: whether the stored EU travels with the dropped item. The energy is in the tile's NBT (`a`/`b` read/write), but the drop path was not traced.

### Transformers

`TileEntityTransformer` (abstract, `TileEntityTransformer.java:13-166`). Subclasses `super(low, high, maxStorage)`:

| block | lowOutput | highOutput | maxStorage |
|---|---|---|---|
| LV (`TileEntityTransformerLV` line 5) | 32 | 128 | 256 |
| MV (`TileEntityTransformerMV` line 5) | 128 | 512 | 1024 |
| HV (`TileEntityTransformerHV` line 5) | 512 | 2048 | 4096 |

Redstone state `redstone` is updated each tick from the world's redstone test at the block (`updateRedstone`, line 81). A change posts an unload and a load, so the net drops and rebuilds the caches for the affected sources.

Sides and direction (`facing` set by the wrench, `facingMatchesDirection` = direction equals facing):

| state | accepts from | emits to | max safe input (injectEnergy explodes above it) | getMaxEnergyOutput (used as discovery loss limit) |
|---|---|---|---|---|
| unpowered (`redstone == false`) | facing side only | the five non-facing sides | `highOutput`, except HV's 2048 is unlimited (Integer.MAX_VALUE) | `lowOutput` |
| powered (`redstone == true`) | the five non-facing sides | facing side only | `lowOutput` | `highOutput` |

So an unpowered transformer steps down: it takes packets on its facing side and sends low packets out of its other sides. A powered one steps up: it takes low packets from its other sides and sends high packets out of its facing side.

Buffer: `energy` (int, saved to NBT). `demandsEnergy = maxStorage - energy`. Injection:
- if `amount > getMaxSafeInput()`: explode and return 0;
- else `need = amount`; if `energy + amount >= maxStorage + highOutput`, `need = maxStorage + highOutput - energy - 1`; `energy += need`; return `amount - need`.

Tick (`g`, lines 63-79):
- Powered: if `energy >= highOutput`, post one source event with `highOutput`; `energy -= highOutput - event.amount`. At most one packet per tick.
- Unpowered: repeat up to 4 times per tick, while `energy >= lowOutput`: post a source event with `lowOutput`; `energy -= lowOutput - event.amount`.

Packets per tick per source: powered 1 high packet; unpowered up to 4 low packets. The energy is consumed in full (including cable losses, via the leftover returned).

No redstone output and no mode: the transformer only reads redstone, it never emits any.

### Electric items

Interface and default fields (`ic2\core\item\ElectricItem.java`, class `ElectricItem extends ItemIC2`): `maxCharge` (per item), `transferLimit = 100`, `tier = 1`, stored charge in NBT key `"charge"`. The API wrappers (`ic2\api\ElectricItem.java`) forward to these by reflection; their behaviour is the same.

`ElectricItem#charge(stack, amount, tier, ignoreTransferLimit, simulate)` (core line 16):
1. Not an electric item: return 0. Custom electric items (`ICustomElectricItem`) delegate (not analysed).
2. Accept only if `amount >= 0`, stack size `<= 1`, and `item.tier <= tier`. Else return 0.
3. If `amount > transferLimit` and not `ignoreTransferLimit`: `amount = transferLimit`.
4. If `amount > maxCharge - charge`: `amount = maxCharge - charge`.
5. `charge += amount`. If not simulating: store `charge` in NBT; set the damage to the charged or empty item id (charged when `charge > 0`); set the durability bar to `1 + (maxCharge - charge) * (maxDamage - 2) / maxCharge` when `maxDamage > 2`, else 0.
6. Return `amount` (the accepted energy).

`ElectricItem#discharge(stack, amount, tier, ignoreTransferLimit, simulate)` (core line 59): the same checks (`item.tier <= tier`, stack size 1, transfer limit unless ignored), then `amount = min(amount, charge)`, `charge -= amount` when not simulating, with the same NBT and durability updates. Return `amount` (the delivered energy).

`ElectricItem#canUse(stack, amount)` (core line 102): electric and `charge >= amount`. No tier, no transfer limit, no simulate.

`ElectricItem#use(stack, amount, player)` (core line 116): only on the simulating side and for electric items. First `chargeFromArmor(stack, player)`. Then a simulated discharge with `tier = Integer.MAX_VALUE`, ignoring the transfer limit. If it would give the whole `amount`, do the real discharge, run `chargeFromArmor` again, return true. Otherwise return false. All or nothing: no partial use.

`ElectricItem#chargeFromArmor(stack, player)` (core line 130): only on the simulating side, player non-null, `stack` electric. For armour slots 0-3 of the player: for each slot holding an electric item that `canProvideEnergy()` and whose `tier >= stack.tier`:
- `transfer = charge(stack, MAX, MAX, ignoreLimit=true, simulate=true)` (what the tool can accept now, bounded by its free capacity);
- `transfer = discharge(armor, transfer, MAX, ignoreLimit=true, simulate=false)` (what the armour gives);
- if `transfer > 0`: `charge(stack, transfer, MAX, ignoreLimit=true, simulate=false)`; mark the inventory changed (refresh).
So armour packs in slots fill the tool in hand. This runs from `use()` (twice) and from `ItemArmorNightvisionGoggles` line 48 (not read in detail). The per-tick cap for armour charging is not limited by the transfer limit (ignored in both calls).

Machine-side use of the same functions: the electric block (above) charges and discharges with its own tier and the default transfer limit (not ignored).

Constants recap: default `transferLimit` 100 EU per call (per tick for machines), default `tier` 1, `use()` checks the whole amount at once.

---
UNCLEAR list:
- UNCLEAR: vanilla item id `up.aC` (500 EU single-use value); identity not checked.
- UNCLEAR: exact redstone test used at the block (`yc.A` for the electric block and splitter, `yc.B` for the transformer); direct or indirect power not confirmed.
- UNCLEAR: whether `Tile.r()` is `isInvalid` (discovery skips invalid tiles) and whether `d.S()` is `isEntityAlive` (shock target check).
- UNCLEAR: `world.u.h == 0` in `onTick` (apiErrorCooldown decay only in one dimension); presumably dimension id 0.
- UNCLEAR: whether a destroyed electric block or transformer can get a second explosion in one emit call (its `demandsEnergy` may stay positive).
- UNCLEAR: whether a source's max output change without a load/unload is ever picked up (no invalidation).
- UNCLEAR: what the dropped item keeps on wrench removal (drop path not traced).
- UNCLEAR: which callers use `TileEntityCable#tryAddInsulation/tryRemoveInsulation` and `changeColor` (item-use and block-colour paths not traced); cable `onLoaded/onUnloaded` (lines 54-78) not read.
- UNCLEAR: `ExplosionIC2` damage and drop effects (only the constructor and `doExplosion` start were read).
- Not read: `ICustomElectricItem` path, `ItemArmorElectric`, `ItemArmorNightvisionGoggles` caller detail.

Three most surprising rules:
1. A cable's fractional loss is never taken from the packet. Only `floor(loss)` per path per round is deducted; the fraction only sets the share split. Copper (0.2) and tin (0.025) move the whole packet.
2. Insulation never burns. Every cable's insulation breakdown is 9001 and `removeInsulation` is empty, so the only cable damage is melting (`removeConductor`, a block to air). Shocks are the only other overload effect, and they are 1 hit point per 64 EU, rounded up.
3. Overloading a receiver is a flat rule with no tier scaling: an electric block explodes at any single injection above its output (BatBox 32), every explosion has power 2.5, and an unpowered HV transformer accepts any amount (no safe limit) while a powered one explodes above 512.
