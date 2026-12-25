# IC2 processing machines: exact rules

Source: `assets/decompiled/IC2` (IC2 1.4.7, obfuscated). Java names are given as `Class#method`. Where the Java method name is obfuscated, the role is given in brackets: `g` = server tick, `a(bq)` = read NBT, `b(bq)` = write NBT, `d()` = inventory/state changed hook. Recipe tables (Ic2Recipes, food and fuel values, amplifier values, recycler default list) are not listed here.

Units: EU = energy units. "tick" = one server tick.

Gaps: GUI width and height (`b`/`c` fields) come from the vanilla GUI base `avf`, which is not in this folder. Nothing in the GUI classes sets them. UNCLEAR: exact GUI size.

Slot notation below: `index: what it takes, [x, y] in the GUI`. Coordinates are GUI-relative, from the Container constructor. The player's inventory is always: main 3x9 at `[8 + 18*col, 84 + 18*row]` (slots 9..35 of the player), hotbar at `[8 + 18*col, 142]`.

---

### Shared machine base

**Class chain.** `TileEntityBlock` (facing, active flag) -> `TileEntityMachine` (inventory array) -> `TileEntityElecMachine` (EU buffer, one charge slot, tier) -> `TileEntityElectricMachine` (progress, recipe-based, overclock/transformer/storage upgrades) -> concrete machines.

**Server only.** `TileEntityMachine#enableUpdateEntity` returns `IC2.platform.isSimulating()`. Everything in `g` runs on the server. Client-side state comes from network events and fields.

**TileEntityMachine.** Inventory array sized by the constructor's `slotcount`. Stack limit per slot `c()` = 64, but a stack put in a slot is clamped to `c()`. `a_(player)` (valid for use): the tile must still be at its position and the player must be within 64 (squared distance, presumably, so 8 blocks; UNCLEAR whether `f(...)` is squared distance). NBT: `Items` list, each entry `Slot` (byte) + stack, only for non-null slots.

**TileEntityBlock.** `active` (boolean) and `facing` (short). `setActive(v)` stores it and, if it differs from the previous value, sends a network update of field `active` (drives the lit model). `getActive()` returns it. NBT: `facing` only; `active` is not saved (it is recomputed by the tick).

**TileEntityElecMachine (ctor: slots, fuelslot, maxenergy, maxinput[, tier]).**
- Fields: `energy` (int, current EU), `fuelslot` (charge slot index), `maxEnergy` (EU buffer), `maxInput` (max safe input), `tier` (default 0).
- NBT: `energy` added to the base NBT. Saved: Items, energy, facing.
- `onLoaded`: if simulating, posts the energy-net load event and sets `addedToEnergyNet`. `onUnloaded`: if simulating and in the net, posts unload and clears the flag.
- `provideEnergy()` [charge from the charge slot, `fuelslot`]:
  - stack is an IElectricItem that `canProvideEnergy()`: `transfer = ElectricItem.discharge(stack, maxEnergy - energy, tier, false, false)`; `energy += transfer`; returns `transfer > 0`. The item's tier must be at most the machine's `tier` (the discharge call passes `tier`).
  - stack is the single-use battery item `up.aC` (UNCLEAR: obfuscated name; the Java names only its class `up.aC`): `energy += maxEnergy` (not clamped), count -1, cleared at 0, returns true.
  - stack is `Ic2Items.suBattery`: `energy += 1000` (not clamped), count -1, cleared at 0, returns true.
  - otherwise false.
- `injectEnergy(dir, amount)`: if `amount > maxInput`: explodes the machine at its position (`IC2.explodeMachineAt`) and returns 0. Else `energy += amount`; any excess over `maxEnergy` is returned and `energy` is clamped to `maxEnergy`.
- `getMaxSafeInput()` = `maxInput`. `acceptsEnergyFrom` = true for every side and emitter. `demandsEnergy()` = `maxEnergy - energy`. `isRedstonePowered()` = world redstone power at the block (`k.B(x,y,z)`; the method name is obfuscated, UNCLEAR beyond "world power at the block").

**TileEntityElectricMachine (ctor: slots, e, length, maxinput).** Calls `TileEntityElecMachine(slots + 4, fuelslot 1, maxEnergy = e*length + maxinput - 1, maxinput)`.
- The four extra slots are upgrade slots at indexes `slots..slots+3` (`slots = 3` for every machine here, so indexes 3..6). Charge slot is always index 1.
- Defaults saved at construction: `defaultEnergyConsume = energyConsume = e`, `defaultOperationLength = operationLength = length`, `defaultMaxInput = maxInput`, `defaultEnergyStorage = e*length`.
- Fields: `progress` (short, ticks done), `energyConsume` (int, EU per tick), `operationLength` (int, ticks per operation).
- NBT: adds `progress` (short). Saved: Items (all 7 slots), energy, progress, facing. Not saved: energyConsume, operationLength, maxEnergy, maxInput, tier. They are recomputed by `setOverclockRates`.
- `onLoaded`: if simulating, `setOverclockRates()`. `d()`: base `d()`, then if simulating `setOverclockRates()`.

**Upgrades: `setOverclockRates` [TileEntityElectricMachine#setOverclockRates].**
Counts are the sum of stack sizes in slots `inventory.length - 4 .. inventory.length - 1` (slots 3..6) for each upgrade kind: `overclockerCount`, `transformerCount`, `storageCount`. Any other item in those slots is ignored.
- Clamp: `overclockerCount` to at most 32; `transformerCount` to at most 10.
- `previousProgress = progress / operationLength` (as a fraction, before the change).
- `energyConsume = (int)(defaultEnergyConsume * 1.6^overclockerCount)`
- `operationLength = round(defaultOperationLength * 0.7^overclockerCount)`, then at least 1.
- `maxInput = defaultMaxInput * 4^transformerCount` (integer power)
- `maxEnergy = defaultEnergyStorage + storageCount * 10000 + maxInput - 1` (uses the new maxInput)
- `tier = transformerCount + 1`
- `progress = round(previousProgress * operationLength)` (keeps the fraction done when the length changes).
- Worked example, Macerator (e=2, length 400, maxInput 32), 1 overclocker: EU 3 per tick, 280 ticks. 2 overclockers: EU 5, 196 ticks. 1 transformer: maxInput 128, tier 2, maxEnergy 927. 2 transformers: maxInput 512, tier 3.
- When `setOverclockRates` runs: on load (simulating) and whenever the tick sets `needsInvUpdate` (after an operation or a charge that changed inventory). UNCLEAR: whether a player inserting an upgrade calls `d()` at once. The Container's slot code does not, so the new rate may wait for the next operation or reload.

**Tick [TileEntityElectricMachine#g], in order.** Runs for every ElectricMachine:
1. `canOperate = canOperate()`.
2. If `energy <= energyConsume * operationLength` and `canOperate`: `needsInvUpdate = provideEnergy()` (refill from the charge slot only when the buffer cannot cover one full operation).
3. `newActive = getActive()`.
4. If `progress >= operationLength`: `operate()`, `needsInvUpdate = true`, `progress = 0`, `newActive = false`, send network event 2 (stop loop).
5. `canOperate = canOperate()` again.
6. If `newActive` and `progress != 0`: if `!canOperate` or `energy < energyConsume`: if `!canOperate`, `progress = 0`; `newActive = false`; send event 1 (interrupt). Progress is kept when only the energy is short.
7. Else if `canOperate`: if `energy >= energyConsume`, `newActive = true`; send event 0 (start loop).
8. Else (not `canOperate`): `progress = 0`.
9. If `newActive`: `progress += 1`, `energy -= energyConsume`. This happens in the same tick as step 4's completion when the machine can start again, so the next operation begins on the tick the last one finished.
10. If `needsInvUpdate`: `d()`. If `newActive` differs from `getActive()`: `setActive(newActive)`.

So EU per tick = `energyConsume` while progressing; ticks per operation = `operationLength`; energy per operation = `energyConsume * operationLength` (unupgraded: `e*length`).

**Operation [TileEntityElectricMachine#operate].** Only if `canOperate()`:
- Input = slot 0. If the input's item "has a container item" (the Java calls `b().s()`; the meaning is: the item leaves a container behind, such as a bucket; UNCLEAR beyond that), the result is `getResultFor(input, false)` (input not reduced) and slot 0 becomes `getContainerItemStack(input)`.
- Else the result is `getResultFor(input, true)` (the recipe reduces the input count itself).
- Slot 0 cleared when its count is 0 or less.
- Output slot 2: if empty, set to the result copy; else `count += result.count`.

**canOperate [TileEntityElectricMachine#canOperate].** False if slot 0 is empty or `getResultFor(input, false)` is null. Else true if slot 2 is empty, or slot 2 holds the same item and `count + result.count <= slot 2's max stack size`.

**Event sounds [onNetworkEvent].** Event 0: create the loop source once (from `getStartSoundFile()`, if not null), then play it. Event 1: stop the loop and, if `getInterruptSoundFile()` is not null, play it once. Event 2: stop the loop. Sound file names are per machine below.

**GUI, shared by all ElectricMachines.** `getGuiContainer` returns `ContainerElectricMachine(player, this)`. Container packets: id 0 = charge level, id 1 = progress, each sent as `fraction * 32767` (short).
- Background drawn at GUI origin `(j, k)` (`j = (screenW - guiW)/2`, `k = (screenH - guiH)/2`), full GUI size, from texture `(0, 0)`.
- Title: centred horizontally, `y = 6`, colour 4210752. Text is the `blockX.name` language key (per machine) drawn with the machine's title.
- Label "container.inventory" at `(8, guiH - 94)` (the Java writes `c - 96 + 2`), colour 4210752.
- Energy bar: `h = (int)(14 * energy/maxEnergy)` if `h > 0`. Drawn at screen `(j + 56, k + 36 + 14 - h)`, texture `(176, 14 - h)`, size `14 x h`. Fills from the bottom edge (`y = k + 50`) upward. Max height 14.
- Progress arrow: `p = (int)(24 * progress/operationLength)` if `p > 0`. Drawn at screen `(j + 79, k + 34)`, texture `(176, 14)`, size `(p + 1) x 16`. The `+1` is in the Java: at full progress the arrow is 25 px wide, 1 px more than the 24-px scale.
- Shared texture regions: the energy fill and the arrow both sit in the sprite sheet at `u = 176` (the energy fill's `v` runs 0..14, the arrow's `v` is 14..30).
- Container slots, machine-specific sections below.

**Container (ContainerElectricMachine), shared.** Slots (index: what it takes, [x, y]):
- `0`: any item (plain slot), `[56, 17]`. Input.
- `1`: charge items, `[56, 53]`. `SlotDischarge` with tier = MAX (any tier fits the slot). Accepts: the single-use battery `up.aC` and the battery class (always); an IElectricItem that `canProvideEnergy()` and whose tier is at most the slot's tier (MAX here); nothing else.
- `2`: output, `[116, 35]`. `SlotOutput` (accepts nothing from the player; achievement on take). Electric Furnace uses the other slot class `se` instead (UNCLEAR: obfuscated; presumably the vanilla furnace output slot, which accepts nothing but gives experience on take).
- `3..6`: upgrades, `[152, 8]`, `[152, 26]`, `[152, 44]`, `[152, 62]`. `SlotCustom` accepts only items of class `ItemUpgradeModule` (the Java passes that class; the body of `SlotCustom#a` was not read).
- `guiInventorySize` = 7; `getInput` = 0 (shift-click target).

**Sides [getStartInventorySide, getSizeInventorySide].** Every size is 1. From UP: slot 0 (input). From DOWN: slot 1 (charge). From any horizontal side: slot 2 (output). Upgrade slots 3..6 are not exposed to any side. The classes define no insert/extract filters beyond these slots.

**Redstone.** None: the ElectricMachine tick does not read redstone.

**NBT (ElectricMachine).** Items (slots 0..6), energy, progress, facing. Derived values are not saved (see above).

---

### Iron Furnace

- Class `TileEntityIronFurnace`, extends `TileEntityMachine` (no EU at all). Ctor: `super(3)`: 3 slots.
- Title: "Iron Furnace" (`b()`). GUI class `block.machine.gui.GuiIronFurnace`. Title key `blockIronFurnace.name`. Texture: vanilla `/gui/furnace.png` (not an IC2 sprite; the Java uses the vanilla furnace GUI).
- Ticks: 160 per operation (the literal 160 in `g`; the field `operationLength = 160` exists but `g` does not use it). Fuel: `fuel` (ticks of burn left), `maxFuel` (ticks the last fuel item gave). Progress: `progress` (short).
- EU: none. Fuel comes from the vanilla fuel value of the item (`getFuelValueFor`): a fuel item's burn ticks; a filled liquid fuel container of the fuel liquid gives 2000; a filled fuel can with NBT `value` gives `value * 2`.

**Tick [TileEntityIronFurnace#g].**
1. `wasOperating = isBurning()` (`fuel > 0`).
2. If `fuel <= 0` and `canOperate()`: `fuel = maxFuel = getFuelValueFor(slot 1)`. If that is above 0: consume one fuel item (if it has a container item, replace the stack with the container; else count -1, cleared at 0), `needsInvUpdate = true`. So fuel is only burned when there is smeltable work and output room.
3. If `isBurning()` and `canOperate()`: `progress += 1`; at 160, `progress = 0`, `operate()`, `needsInvUpdate = true`. Else `progress = 0`.
4. If `fuel > 0`: `fuel -= 1` (burns down every tick, even when not working after step 3).
5. If `wasOperating != isBurning()`: `setActive(isBurning())`, `needsInvUpdate = true`.
6. If `needsInvUpdate`: `d()`.

**Operation [operate].** If `canOperate()`: result = `getResultFor(slot 0)` (vanilla smelting result). Slot 2: set to the result copy, or `count += result.count`. Then input: if it has a container item, replace with the container; else count -1, cleared at 0.

**canOperate.** Slot 0 non-empty, result non-null, and slot 2 empty or same item with `count + result.count <= max stack`.

**Gauges (GUI).** `gaugeProgressScaled(24) = progress * 24 / 160`. `gaugeFuelScaled(12)`: if `maxFuel == 0`, set `maxFuel = fuel`, and if still 0, `maxFuel = 160`; returns `fuel * 12 / maxFuel`.

**GUI drawing [GuiIronFurnace#a].** Background full size. If `fuel > 0`: `h = gaugeFuelScaled(12)`, drawn at `(j + 56, k + 36 + 12 - h)`, texture `(176, 12 - h)`, size `14 x (h + 2)`. Note the `+2` in the height. Progress: `i = gaugeProgressScaled(24)`, drawn at `(j + 79, k + 34)`, texture `(176, 14)`, size `(i + 1) x 16`. Title centred `y = 6`; "container.inventory" at `(8, guiH - 94)`.

**Container (ContainerIronFurnace).** Slots:
- `0`: any item, `[56, 17]`. Input (plain slot).
- `1`: any item, `[56, 53]`. Fuel (plain slot; fuel acceptance is by the operation code, not the slot).
- `2`: output `[116, 35]`, class `se` (same UNCLEAR as the electric machines).
- `guiInventorySize` = 3.

**Sides.** From UP: slot 0 (size 1). From DOWN: slot 1 (size 1). Other sides: slot 2 (size 1).

**Redstone.** None.

**Active state.** `active` = `isBurning()`, updated only when it changes (step 5).

**Sounds.** None in these classes.

**NBT.** Items, facing, `fuel` (int; read with a short fallback), `maxFuel`, `progress` (short). `operationLength` is not saved.

---

### Electric Furnace

- Class `TileEntityElecFurnace` extends `TileEntityElectricMachine`. Ctor `super(3, 3, 130, 32)`: 7 slots (3 + 4 upgrades), charge slot 1, EU per tick 3, length 130 ticks, energy per operation 390, buffer `3*130 + 32 - 1` = 421, max safe input 32, tier 0 until `setOverclockRates` (then 1).
- Title "Electric Furnace" (`b()`). GUI `block.machine.gui.GuiElecFurnace`; title key `blockElecFurnace.name`; texture `/ic2/sprites/GUIElecFurnace.png`.
- Operations: `getResultFor(input, adjust)` = vanilla smelting result; if `adjust` and a result exists, the input count is reduced by 1 here (so `operate` does not reduce it again). Vanilla recipes (not listed).
- Sounds: start `Machines/Electro Furnace/ElectroFurnaceLoop.ogg`; interrupt none (null).
- Container: same as the shared ElectricMachine container except slot 2 is class `se`.
- Sides, NBT, redstone, active: as the shared base. The `progress` arrow and energy bar: as shared.

---

### Macerator

- Class `TileEntityMacerator` extends `TileEntityElectricMachine`. Ctor `super(3, 2, 400, 32)`.
- EU per tick: 2 (unupgraded). Ticks per operation: 400. Energy per operation: 800. Buffer `2*400 + 32 - 1` = 831. Max safe input 32 (`injectEnergy` above 32 explodes the machine). Tier 1 (`transformer + 1`).
- Title "Macerator" (`b()`). GUI `GuiMacerator`, texture `/ic2/sprites/GUIMacerator.png`, title key `blockMacerator.name`.
- Operations: recipe-based (`getResultFor` = macerator recipe lookup; recipes not listed). The static `init` registers them (not listed).
- Sounds: start `Machines/MaceratorOp.ogg`; interrupt `Machines/InterruptOne.ogg`.
- Wrench drop rate 0.85 (`getWrenchDropRate`).
- Container, sides, GUI layout, NBT, redstone, active: shared ElectricMachine rules.

---

### Extractor

- Class `TileEntityExtractor` extends `TileEntityElectricMachine`. Ctor `super(3, 2, 400, 32)`.
- EU per tick 2, 400 ticks, energy per operation 800, buffer 831, max safe input 32, tier 1 base.
- Title "Extractor" (`b()`). GUI `GuiExtractor`, texture `/ic2/sprites/GUIExtractor.png`, title key `blockExtractor.name`.
- Operations: recipe-based via `Ic2Recipes.getExtractorOutputFor` (recipes not listed).
- Sounds: start `Machines/ExtractorOp.ogg`; interrupt `Machines/InterruptOne.ogg`.
- Wrench drop rate 0.85.
- Container, sides, GUI, NBT, redstone: shared.

---

### Compressor (with the pump beside it)

- Class `TileEntityCompressor` extends `TileEntityElectricMachine`. Ctor `super(3, 2, 400, 32)`: EU 2 per tick, 400 ticks, energy 800 per operation, buffer 831, max safe input 32, tier 1 base.
- Title "Compressor" (`b()`). GUI `GuiCompressor`, texture `/ic2/sprites/GUICompressor.png`, title key `blockCompressor.name`.
- Sounds: start `Machines/CompressorOp.ogg`; interrupt `Machines/InterruptOne.ogg`. Wrench drop rate 0.85.
- Recipes: `getResultFor` = compressor recipe lookup (not listed).

**Pump check [getValidPump].** Returns a pump that is "ready" and has water below it. Checks the cached pump first. Then it looks at the block directly below the compressor, then the blocks at +x, -x, +z, -z on the same level, in that order. The first `TileEntityPump` with `isPumpReady()` and `isWaterBelow()` is returned and cached.

**canOperate (override).**
- No valid pump: the shared rule (`super.canOperate`).
- Valid pump: true if slot 2 is empty, or slot 2 holds the snow item `up.aD` with count below its max stack (`up.aD` is named only obfuscated in this Java; the brief calls it snow. UNCLEAR whether it is the vanilla snowball). The input item is not checked here.

**operate (override).** If `canOperate()`:
- If slot 0 is non-empty, `processResult = getResultFor(slot 0, false)`. Else null.
- If `processResult` is null: take the pump (must be valid, else return). Set `pump.pumpCharge = 0`. Set the block under the pump to 0 (air), the same world call the pump uses to take water. Slot 2: new snow item, or `count += 1`.
- Else: the shared `super.operate()` (recipe path).

**Pump snow cycle, in order:** A pump with water below it (source water, metadata 0) needs `pumpCharge >= 200` (`isPumpReady`). The compressor runs its normal 400-tick cycle (2 EU per tick, 800 EU) and, with no recipe output, produces one snow item and removes the pump's water. Net: 800 EU and 400 ticks per snow item, plus the pump's 200 charge ticks.

**Pump block [TileEntityPump] (only what the snow cycle needs).** Ctor `super(2, 1, 200, 32)`: 2 slots (0 bucket, 1 charge), buffer 200, max safe input 32. No EU per tick: `g` converts 1 EU into 1 `pumpCharge` per tick while `energy > 0` and not ready. Ready at 200. `isWaterBelow()`: the block directly below is water (still or flowing, either id) with metadata 0. The pump's own `pump()` removes water below and fills slot 0 when it holds a bucket; the bucket path is not part of the snow cycle. The pump's `getStartInventorySide`: DOWN -> slot 1, other sides -> slot 0; size 1. The pump is not a `TileEntityElectricMachine`; it has no progress or GUI in scope here.

**Surprising rule.** With a valid pump, `canOperate` ignores the input item. If the input has a recipe output while slot 2 holds snow, `super.operate` adds the recipe output's count to the snow stack (no type check on the add). UNCLEAR whether intended; reads as a bug.

**Container, GUI, sides, NBT, redstone:** shared ElectricMachine rules. The compressor writes nothing of its own to NBT.

---

### Recycler

- Class `TileEntityRecycler` extends `TileEntityElectricMachine`. Ctor `super(3, 1, 45, 32)`: EU per tick 1, 45 ticks, energy per operation 45, buffer `1*45 + 32 - 1` = 76, max safe input 32, tier 1 base.
- Title "Recycler" (`b()`). GUI `GuiRecycler`, texture `/ic2/sprites/GUIRecycler.png`, title key `blockRecycler.name`.
- Sounds: start `Machines/RecyclerOp.ogg`; interrupt `Machines/InterruptOne.ogg`. Wrench drop rate 0.85.

**canOperate (override).** True if slot 0 is non-empty and (slot 2 is empty or it holds scrap `Ic2Items.scrap` with count below scrap's max stack). The blacklist is not checked here.

**operate (override).** If `canOperate()`:
1. `itemBlacklisted = getIsItemBlacklisted(slot 0)`.
2. Consume one input (count -1, cleared at 0), whatever its blacklist status.
3. If `nextInt(8) == 0` (the random roll is made first, so it runs even when blacklisted) and not `itemBlacklisted`: add one scrap to slot 2 (new, or `count += 1`).
So chance of scrap = 1/8 per input item (`recycleChance()` = 8), 0 for blacklisted items. The input is always consumed.

**getResultFor** returns null (the recycler has no recipe output; the operate override does the work).

**Blacklist.** Static list, filled in `init(config)`:
- Fixed entries: block `amq.bt`, item `up.D`, item `up.aD`, `Ic2Items.scaffold` (added through `addBlacklistItem`, which wraps a plain item or block as a stack with damage -1 for "any"; the wrapper's damage value is taken from the `ur(item)` constructor, which the Java does not show here; UNCLEAR whether damage is 0 or -1 for these).
- Config key `general / recyclerBlacklist` (comma-separated). Its default is built from `Ic2Recipes.getRecyclerBlacklist()` (not listed). Each entry is `id` or `id-meta`; an entry without meta gets meta -1 (any damage), with meta matches that damage only.
- Match `getIsItemBlacklisted(stack)`: true if any entry `e` has `stack.a(e)` (the stack-equality check; UNCLEAR exact rule) or (`e` damage is -1 and `e` id equals the stack's id).

**Container (ContainerElectricMachine) and sides:** shared, with one difference on slot 2: the recycler output accepts nothing from the player (SlotOutput). Sides: shared.

**Redstone, active state, NBT:** shared rules.

---

### Electric Furnace (see above) and the other ElectricMachines: GUI difference

Every ElectricMachine GUI here (Macerator, Extractor, Compressor, Recycler, Electric Furnace) has the same drawing code: the shared energy bar at `(56, 36..50)` and the shared progress arrow at `(79, 34)`. Only texture path and title key differ.

---

### Induction Furnace

- Class `TileEntityInduction` extends `TileEntityElecMachine` (not ElectricMachine: no overclock, no progress NBT from the base, its own tick). Ctor `super(5, 2, 10000, 128, 2)`: 5 slots, charge slot 2, EU buffer 10000 (`maxHeat`), max safe input 128, tier 2 fixed (the tier is not changed by upgrades; there are none).
- Title: "Induction Furnace" (`b()`; returns "InductionFurnace" when not rendering). GUI `block.machine.gui.GuiInduction`, texture `/ic2/sprites/GUIInduction.png`, title key `blockInduction.name`.
- Fields: `heat` (short, 0..10000), `progress` (short, 0..4000), constant `maxHeat` = 10000, `inputSlot = 0`, `fuelSlot = 2`, `outputSlot = 3`.
- Sounds: none in these classes.

**Tick [TileEntityInduction#g], in order:**
1. If `energy <= maxEnergy` (almost always true): `needsInvUpdate = provideEnergy()`. Note: unlike the ElectricMachines, this charges with no `canOperate` gate.
2. `newActive = getActive()`. If `heat == 0`: `newActive = false`.
3. If `progress >= 4000`: `operate()` (both pairs), `needsInvUpdate = true`, `progress = 0`, `newActive = false`.
4. `canOperate = canOperate()` (either pair can run).
5. Heating: if `energy > 0` and (`canOperate` or `isRedstonePowered()`): `energy -= 1`; `heat += 1` up to 10000; `newActive = true`. Else `heat -= min(heat, 4)` (cools by 4 per tick).
6. If `newActive` and `progress != 0`: if `!canOperate` or `energy < 15`: if `!canOperate`, `progress = 0`; `newActive = false`. Else if `canOperate`: if `energy >= 15`, `newActive = true`. Else `progress = 0`.
7. If `newActive` and `canOperate`: `progress += heat / 30` (integer division; progress advances by floor(heat/30) per tick, so under 30 heat it does not advance at all); `energy -= 15`.
8. If `needsInvUpdate`: `d()`. If `newActive` differs from `getActive()`: `setActive(newActive)`.

**EU per tick:** 1 while heating (step 5); plus 15 while progressing (step 7). So 16 per tick while progressing with heat. Ticks per operation: time to add 4000 progress: at full heat (10000), 333 per tick, about 13 ticks; at heat 300, about 400 ticks. Energy per operation depends on heat (1 EU per heating tick plus 15 per progress tick).

**Operation.** `operate()` runs `operate(0, 3)` then `operate(1, 4)`: input 0 to output 3, input 1 to output 4, each pair independent.
- `operate(input, output)` if `canOperate(input, output)`: result = `getResultFor(input)` (induction recipe, not listed). Output: new copy, or `count += result.count`. Input: container item if it has one, else count -1, cleared at 0.
- `canOperate(input, output)`: input non-empty, result non-null, and output empty or same item with `count + result.count <= max stack`.

**injectEnergy.** If `amount > 128`: explode the machine at its position and return 0. Else `energy += amount`; excess over 10000 returned, energy clamped to 10000.

**provideEnergy** and charge slot: inherited from TileEntityElecMachine (single-use battery `up.aC` adds 10000 cap-free; `suBattery` adds 1000; IElectricItem discharges at most `maxEnergy - energy` with tier at most 2).

**Gauges.** `getHeat()` returns `heat * 100 / 10000` as integer percent + "%". `gaugeProgressScaled(24) = progress * 24 / 4000`. `gaugeFuelScaled(14) = energy * 14 / maxEnergy` (the energy gauge uses the energy buffer, not heat).

**GUI drawing [GuiInduction#a, #b].**
- Background full size.
- Energy bar: if `energy > 0`: `h = gaugeFuelScaled(14)`, drawn at `(j + 56, k + 36 + 14 - h)`, texture `(176, 14 - h)`, size `14 x h`.
- Progress arrow: `i = gaugeProgressScaled(24)`, drawn at `(j + 79, k + 34)`, texture `(176, 14)`, size `(i + 1) x 16`.
- Text: label `container.induction.heat` at `(10, 36)`, then `getHeat()` at `(10, 44)`, colour 4210752.
- Title centred `y = 6`; "container.inventory" at `(8, guiH - 94)`.

**Container (ContainerInduction).** Slots:
- `0`: any item, `[47, 17]`. Input A (plain slot).
- `1`: any item, `[63, 17]`. Input B (plain slot).
- `2`: charge items, `[56, 53]`. `SlotDischarge` with tier = `tileEntity.tier` (2): accepts the single-use battery and battery class always; IElectricItem with `canProvideEnergy()` and item tier at most 2.
- `3`: output A, `[113, 35]`, class `se` (UNCLEAR, as the other `se` output slots).
- `4`: output B, `[131, 35]`, class `se`.
- `guiInventorySize` = 5.

**Sides [getStartInventorySide, getSizeInventorySide].** From DOWN: slot 2 (size 1). From UP: slots 0..1 (start 0, size 2). From other sides: slots 3..4 (start 3, size 2).

**Redstone.** Redstone power at the block lets the heater run (step 5) with no work: heat rises and energy drains 1 per tick, but no progress is made without a recipe. Also `demandsEnergy` is not overridden here.

**Active state.** `active` = `newActive` as set in the tick (true while heating or progressing, except after a progress interrupt). Forced false when heat is 0.

**NBT.** Items, facing, energy, `heat` (short), `progress` (short). Not saved: maxEnergy and tier (constant here).

---

### Canning Machine

- Class `TileEntityCanner` extends `TileEntityElecMachine` (not ElectricMachine: no overclocks, no progress NBT). Ctor `super(4, 1, 631, 32)` with `energyconsume = 1` and `operationLength = 600` set in the ctor. Buffer 631 (= 1*600 + 31). Max safe input 32 (base rule). Tier 0 (none set).
- EU per tick 1 while progressing. Base ticks per operation 600; mode changes this (below).
- Title "Canning Machine" (`b()`). GUI `block.machine.gui.GuiCanner`, texture `/ic2/sprites/GUICanner.png`, title key `blockCanner.name`.
- Sounds: none (`getStartSoundFile` and `getInterruptSoundFile` return null).
- Fields: `progress` (short), `energyconsume` (int), `operationLength` (int), `fuelQuality` (int, accumulated fuel value).

**Slots (ContainerCanner).**
- `0`: any item, `[69, 17]`. Input (plain slot; the item type sets the mode).
- `1`: charge items, `[30, 45]`. `SlotDischarge` with the 4-argument constructor: no tier limit (MAX). Same accept rule as the shared charge slot.
- `2`: output, `[119, 35]`, class `se` (UNCLEAR, as above).
- `3`: mode/container item, `[69, 53]`. Plain slot. The item here selects the mode.
- `guiInventorySize` = 4.

**Mode [getMode] from slot 3:**
- 0: empty or other: no operation.
- 1: tin can `Ic2Items.tinCan`: food canning.
- 2: empty fuel can (class `ItemFuelCanEmpty`) or `Ic2Items.jetpack`: fuel.
- 3: CF pack `Ic2Items.cfPack`: pellets.

**Tick [TileEntityCanner#g].**
1. `canOperate = canOperate()`.
2. If `energy <= energyconsume * operationLength` and `canOperate`: `needsInvUpdate = provideEnergy()`.
3. `newActive = getActive()`.
4. If `canOperate` and the mode trigger is met:
   - mode 1: `progress >= food * 50` (food = food value of slot 0);
   - mode 2: `progress > 0` and `progress % 100 == 0`;
   - mode 3: `progress >= 50`.
   Then: if mode is not 1 or 3 and `progress < 600`: `operate(true)` (incremental). Else `operate(false)` (final), `fuelQuality = 0`, `progress = 0`, `newActive = false`. `needsInvUpdate = true`.
5. If `newActive` and `progress != 0`: if `!canOperate` or `energy < energyconsume`: if `!canOperate` and mode is not 2: `fuelQuality = 0`, `progress = 0`; `newActive = false`.
6. Else if `canOperate`: if `energy >= energyconsume`, `newActive = true`.
7. Else if mode is not 2: `fuelQuality = 0`, `progress = 0`.
8. If `newActive`: `progress += 1`, `energy -= energyconsume`.
9. `d()` if needed; `setActive` if changed.

**canOperate [TileEntityCanner#canOperate]** by mode:
- Mode 1: food > 0 and `food <= tin count in slot 3`, and slot 2 is empty, or slot 2 is filled tin cans (`Ic2Items.filledTinCan`) with the same metadata as the food and `count + food <= max stack`.
- Mode 2: fuel value of slot 0 item > 0, and slot 2 empty.
- Mode 3: slot 3 damage above 2, pellet value of slot 0 above 0 (pellet value = count of `constructionFoamPellet` items in slot 0), and slot 2 empty.
- Other modes: false.

**operate(incremental) [TileEntityCanner#operate].**
- Mode 1 (food): one input consumed (count -1; the Java swaps a leftover `up.F` input for `up.E` before clearing); slot 3 loses `food` cans; slot 2 gets `food` filled tin cans with the food's metadata (new, or count added). Ends the operation.
- Mode 2 (fuel), each call: one input consumed; `fuelQuality += fuelValue(item)`. If not incremental (final): if slot 3 is an empty fuel can: slot 3 count -1; slot 2 becomes a filled fuel can with NBT `value = fuelQuality`. Else (jetpack): damage = jetpack damage - `fuelQuality`, minimum 1; slot 3 cleared; slot 2 becomes a new jetpack with that damage.
- Mode 3 (CF pack), each call: one input consumed; slot 3 damage set to `damage - 2`. If slot 0 is empty or slot 3 damage is at most 1: slot 2 gets slot 3's pack and slot 3 is cleared.

**Gauges.** Progress: `l = operationLength` (600); mode 1 with food: `l = 50 * food`; mode 3: `l = 50`. Shown: `progress * i / l`. Energy: 0 if `energy <= 0`; else `min(14, energy * 14 / (operationLength * energyconsume))`.

**GUI drawing [GuiCanner#a].** Background full size. Energy bar if `energy > 0`: `h = gaugeFuelScaled(14)`, drawn at `(j + 31, k + 27 + (14 - h))`, texture `(176, 14 - h)`, size `14 x h`. Progress: `i = gaugeProgressScaled(34)`, drawn at `(j + 74, k + 36)`, texture `(176, 15)`, size `i x 13`. Note: the progress width is `i` (no +1), and the texture starts at `v = 15`.

**Sides [getStartInventorySide].** `leftSide` = the side to the machine's left, from its facing: facing 2 -> WEST, 3 -> EAST, 4 -> SOUTH, otherwise NORTH.
- `leftSide`: slot 1 (charge), size 1.
- DOWN: slot 3 (mode item), size 1.
- UP: slot 0 (input), size 1.
- Other sides: slot 2 (output), size 1.

**Redstone.** None.

**NBT.** Items, facing, energy, and `fuelQuality` (int, read with a short fallback). Not saved: `progress`, `newActive` state, `energyconsume`, `operationLength`; progress resets on reload.

---

### Mass Fabricator

- Class `TileEntityMatter` extends `TileEntityElecMachine`. Ctor `super(2, 0, 1100000, 512)`: 2 slots, charge index 0 (unused: nothing here calls `provideEnergy`), buffer 1,100,000 EU, max safe input 512, tier 0 (never set).
- EU per tick: 0. The fabricator draws nothing per tick. It spends 1,000,000 EU per UU-matter (`Ic2Items.matter`) produced.
- Title "Mass Fabricator" (`b()`). GUI `block.machine.gui.GuiMatter`, texture `/ic2/sprites/GUIMatter.png`, title key `blockMatter.name`.
- Fields: `scrap` (int, 0 .. about 1000 for new amplifiers), `state` (0 idle, 1 running, 2 running with scrap), `amplifiers` (static list of item -> scrap value; the entries are registered elsewhere and not listed here).

**Tick [TileEntityMatter#g].**
1. If not `isRedstonePowered()` and `energy > 0`: `setState(scrap > 0 ? 2 : 1)`, `setActive(true)`.
   - If `scrap < 1000` and slot 0 is non-empty: for the first amplifier entry matching slot 0: consume one (container item if it has one; else count -1, cleared at 0) and `scrap += amplifier value`. Only one amplifier per tick. The check is "scrap below 1000" before taking one, so scrap may go above 1000 by one amplifier's value.
   - If `energy >= 1,000,000`: `needsInvUpdate = attemptGeneration()`.
   - If `needsInvUpdate`: `d()`.
2. Else: `setState(0)`, `setActive(false)`.

**attemptGeneration.** If slot 1 is empty: slot 1 = one `Ic2Items.matter`, `energy -= 1,000,000`, return true. Else if slot 1 is matter with count below its max stack: `energy -= 1,000,000`, `count += 1`, return true. Else false (energy stays, so the buffer fills while the output is full). At most one UU per tick.

**injectEnergy(dir, amount).** If `amount > 512`: remove the block (`world.setBlock(x,y,z,0)`), explosion with power 15.0 at the block, return 0. Else:
- `bonus = min(amount, scrap)`; `scrap -= bonus`;
- `energy += amount + 5 * bonus`;
- excess above 1,100,000 is returned; `energy` clamped.
So each input EU is worth 1 EU, or 6 EU while scrap lasts (scrap is consumed one per input EU, up to the input amount).

**demandsEnergy()** = 0 if `isRedstonePowered()`, else `maxEnergy - energy`.

**getMaxSafeInput** = 512.

**Progress text [getProgressAsString].** `p = energy / 10000`, capped at 100; shown as `p%`. So it reads 100% at 1,000,000 EU.

**amplificationIsAvailable.** True if `scrap > 0`, or slot 0 holds a registered amplifier. Not used by the tick.

**Container (ContainerMatter).**
- `0`: scrap-amplifier items only (`SlotMatterScrap`), `[114, 54]`.
- `1`: output (UU-matter), `[114, 18]`, `SlotOutput` (accepts nothing from the player).
- `guiInventorySize` = 2.

**GUI drawing [GuiMatter].** No bars; background only. Text: label `container.matter.progress` at `(16, 20)`, then `getProgressAsString()` at `(16, 28)`. If `scrap > 0`: label `container.matter.amplifier` at `(16, 44)` and the scrap number at `(16, 56)`, colour 4210752. Title and inventory label as shared.

**Sides [getStartInventorySide].** DOWN: slot 0 (amplifier), size 1. Other sides: slot 1 (output), size 1.

**Sounds [onNetworkUpdate, field "state"].** State 1: loop `Generators/MassFabricator/MassFabLoop.ogg` (play). State 2: same loop plus `Generators/MassFabricator/MassFabScrapSolo.ogg` (play). State 0: stop both. Loops are created with centred positioning.

**Redstone.** Powered: no tick work, state 0, inactive, and `demandsEnergy` returns 0 (no energy is accepted from neighbours).

**NBT.** Items, facing, energy, `scrap` (int, short fallback). Not saved: `state`.

---

### Electrolyzer

- Class `TileEntityElectrolyzer` extends `TileEntityMachine` (no EU buffer of the base kind; its own `energy` field). Ctor (lines 18-20) not read: slot count UNCLEAR, though the container and sides use slots 0 and 1 only.
- EU per tick: none fixed. It works on a neighbouring electric block (`TileEntityElectricBlock`, called the MFE in the Java), not on its own buffer rule.
- Title "Electrolyzer" (`b()`). GUI `block.machine.gui.GuiElectrolyzer`, texture `/ic2/sprites/GUIElectrolyzer.png`, title key `blockElectrolyzer.name`.
- Fields: `energy` (short, its own buffer, EU), `mfe` (neighbour found by `lookForMFE`), `ticker` (random start 0..15).
- Sounds: none. Redstone: none. Tier: none of its own (uses the MFE's tier).

**Neighbour search [lookForMFE].** Every 16 ticks (`ticker % 16 == 0`), in this order: below, above, -x, +x, -z, +z. The first `TileEntityElectricBlock` found is `mfe`; else null.

**Tick [TileEntityElectrolyzer#g].** If `mfe` is null, nothing. Else:
1. If `shouldDrain()` and `canDrain()`: `drain()`; `turnActive = true`.
2. If `shouldPower()` and (`canPower()` or `energy > 0`): `power()`; `turnActive = true`.
3. If `getActive() != turnActive`: `setActive(turnActive)`, `needsInvUpdate = true`.
4. If `needsInvUpdate`: `d()`.

**Thresholds.** `shouldDrain`: `mfe.energy / mfe.maxStorage >= 0.7`. `shouldPower`: `mfe.energy / mfe.maxStorage <= 0.3`.

**Rate [processRate] by MFE tier:** tier 2 -> 8 EU per tick; tier 3 -> 32 EU per tick; any other tier (0, 1, 4 and up) -> 2 EU per tick. Surprising: tier 4 and above run at the lowest rate.

**canDrain:** slot 0 holds a water cell, and slot 1 is empty or holds an electrolyzed water cell below its max stack.

**drain():** `mfe.energy -= rate`; `energy += rate`. If `energy >= 20000`: `energy -= 20000`; consume one water cell (slot 0, cleared at 0); slot 1 gets one electrolyzed water cell (new, or count +1); return true.

**canPower:** slot 0 is empty or a water cell below its max stack, and slot 1 holds an electrolyzed water cell.

**power():** If `energy > 0`: `out = min(rate, energy)`; `energy -= out`; `mfe.energy += out` (no clamp to the MFE's storage; UNCLEAR whether harmless, since `shouldPower` keeps MFE charge at or below 30%); return false. Else (energy 0): `energy += 12000 + 2000 * mfe.tier`; consume one electrolyzed cell (slot 1, cleared at 0); slot 0 gets one water cell (new, or count +1); return true.

**Gauge and GUI [GuiElectrolyzer#a].** Background full size. If `energy > 0`: `i1 = min(24, energy * 24 / 20000)`, drawn at `(j + 79, k + 34)`, texture `(176, 14)`, size `(i1 + 1) x 16`. This is the progress-arrow region, not a vertical bar. Title and inventory label as shared.

**Container (ContainerElectrolyzer).**
- `0`: water cells only (`SlotCustom` with `Ic2Items.waterCell`), `[53, 35]`.
- `1`: electrolyzed water cells only (`SlotCustom` with `Ic2Items.electrolyzedWaterCell`), `[112, 35]`.
- `guiInventorySize` = 2.

**Sides [getStartInventorySide].** DOWN: slot 1 (electrolyzed cells), size 1. Other sides: slot 0 (water cells), size 1.

**NBT.** Items, facing, `energy` (short). `mfe` and `ticker` are not saved.

---

## Summary table (unupgraded)

| Machine | Class ctor (slots, charge slot, buffer/energy, maxInput) | EU/tick | ticks/op | EU/op | buffer | max safe input |
|---|---|---|---|---|---|---|
| Iron Furnace | (3) | none (fuel) | 160 | fuel | none | none |
| Electric Furnace | (3,3,130,32) | 3 | 130 | 390 | 421 | 32 |
| Macerator | (3,2,400,32) | 2 | 400 | 800 | 831 | 32 |
| Extractor | (3,2,400,32) | 2 | 400 | 800 | 831 | 32 |
| Compressor | (3,2,400,32) | 2 | 400 | 800 | 831 | 32 |
| Recycler | (3,1,45,32) | 1 | 45 | 45 | 76 | 32 |
| Induction | (5,2,10000,128) | 1 heat + 15 progress | 4000 progress (heat/30 per tick) | varies | 10000 | 128 |
| Canning | (4,1,631,32), energyconsume 1 | 1 | 600 (mode-dependent) | 600 | 631 | 32 |
| Mass Fabricator | (2,0,1100000,512) | 0 | 1 UU per tick at most | 1,000,000 per UU | 1,100,000 | 512 |
| Electrolyzer | (slot count UNCLEAR) | 2 / 8 / 32 by MFE tier | 20000 per cell | 20000 per water cell; 12000+2000*tier per electrolyzed cell | own short | n/a |
| Pump (for snow) | (2,1,200,32) | 1 per charge tick | 200 charge | 200 | 200 | 32 |

## UNCLEAR list
- GUI width and height (vanilla base `avf`; not set here).
- `up.aC`: obfuscated item class; treated as the single-use battery (charge slot accepts it always; ElectricMachine adds e*length, ElecMachine adds maxEnergy).
- `up.aD`: named only obfuscated; the brief calls it snow; not confirmed as the vanilla snowball.
- `se` output slot class: obfuscated; presumably the vanilla furnace output slot.
- `SlotCustom#a` body (ItemUpgradeModule check) not read.
- `d()` (obfuscated hook name) and the world's indirect-power method (`k.B`) are named only by role.
- Recycler fixed blacklist entries' damage (-1 or 0) and the stack-equality test `stack.a(e)`.
- Recycler default blacklist string (from recipes; not listed).
- Mass Fabricator amplifier table and its values (registered, not read).
- Whether `d()` runs when a player inserts an upgrade (see Shared base).
- Pump's `pumpThis` and bucket path (not read; not needed for the snow cycle).
- Canner food, fuel and pellet value tables (recipe data; not listed).

## Surprising rules
- Overclocks are applied by counting stacks in slots 3..6; the upgrade effects are recomputed only on load or when the tick marks inventory changed.
- ElecMachine's single-use battery adds its full buffer without a cap, so energy can exceed `maxEnergy`.
- The charge slot accepts electric items above the machine's tier, but they never discharge into it (the discharge call uses the machine's tier).
- Electrolyzer: MFE tier 4 and above runs at the lowest rate (2 EU per tick).
- Induction: progress advances by floor(heat/30), so heat below 30 stalls progress while still spending 15 EU per tick.
- Compressor with a valid pump: input is ignored by `canOperate`; a recipe output can be added onto the snow stack.
- Iron Furnace and Canning Machine: fuel and progress state is only partly saved (Iron Furnace saves progress; Canning Machine does not save progress).
- Mass Fabricator draws no EU per tick; scrap multiplies input EU by up to 6 while it lasts.
