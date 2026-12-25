# IC2 generators and nuclear reactor: rules for the port

Source: IC2 1.4.7 decompile (assets/decompiled/IC2). Every rule names its Class#method (file line range in brackets). Obfuscated names are kept as found and marked UNCLEAR where the meaning was not confirmed. Tick = one game tick (20 per second).

Block metadata (BlockGenerator, createTileEntity): 0 Generator, 1 Geothermal Generator, 2 Water Mill, 3 Solar Panel, 4 Wind Mill, 5 Nuclear Reactor (the reactor class is TileEntityNuclearReactorElectric in the default build). Item stacks for these are block items of meta 0..5 [BlockGenerator#<init> 28-33].

Config defaults (IC2.java, class IC2 fields 282-288, read from config "general" at 416-426):
- explosionPowerReactorMax = 45.0 (float) [IC2.java:282]
- energyGeneratorBase = 10 (Generator EU per tick) [283]
- energyGeneratorGeo = 20 (Geothermal EU per tick) [284]
- energyGeneratorWater = 100 (percent, water mill) [285]
- energyGeneratorSolar = 100 (percent, solar) [286]
- energyGeneratorWind = 100 (percent, wind mill) [287]
- energyGeneratorNuclear = 5 (EU per reactor output unit) [288]
- windStrength: int, set to 10 + nextInt(10) (10 to 19) at IC2.java:896 (in a setup method; the caller is UNCLEAR), then changed by IC2#updateWind [2266-2284].

Shared rules for everything that extends TileEntityBaseGenerator: a generator is a TileEntityMachine with IEnergySource, IHasGui; it is an energy source only (no sink side).

### Shared generator base

Class: TileEntityBaseGenerator [18-217]. Constructor (slots, production, maxStorage) [30-35]: sets the tier to 1 (field `tier = 1`), and the sub-classes pass their own numbers.

Fields saved: NBT only `fuel` (int) and `storage` (short) [38-55]. On load `fuel` is read as int, falling back to the short read `d("fuel")` for old saves [38-48]. Nothing else is saved by this class (sub-classes below add nothing).

Per-tick update, Class#g() [88-135], runs every tick (not every N ticks):
1. If needsFuel(): needsInvUpdate = gainFuel(). Subclass rule.
2. newActive = gainEnergy(). Base gainEnergy [137-145]: if isConverting(): storage += production, fuel -= 1, return true; else false.
3. Clamp: if storage > maxStorage, storage = maxStorage.
4. If storage > 0:
   a. If slot 0 holds an IElectricItem: used = ElectricItem.charge(slot0, storage, tier=1, false, false); storage -= used; if used > 0, the inventory is marked changed.
   b. output = min(production, storage). If output > 0: storage += sendEnergy(output) - output, i.e. storage drops by the amount accepted by the net.
5. If delayActiveUpdate() is false: setActive(newActive) every tick. If true (Solar, Water, Wind): every tick activityMeter += 1 when newActive else -= 1 and ticksSinceLastActiveUpdate += 1; when that counter % 256 == 0, setActive(activityMeter > 0) and activityMeter is reset to 0 [119-134].

Conditions:
- isConverting() = fuel > 0 AND storage + production <= maxStorage [147-149].
- needsFuel() = fuel <= 0 AND storage + production <= maxStorage [151-153]. (Water and Geothermal override needsFuel; Solar and Wind override it to always true.)
- getMaxEnergyOutput() = production [174-176] (the energy-net hint; Wind overrides to 10).
- emitsEnergyTo(...) = true [169-171].
- gaugeStorageScaled(i) = storage * i / maxStorage [57-59].
- sendEnergy(send) posts EnergyTileSourceEvent(this, send) and returns event.amount, i.e. the unaccepted part [157-161].
- Sound: onNetworkUpdate [194-211] creates an audio source on first active change using getOperationSoundFile() (base returns null, so no sound [185-187]); starts it when active, stops when not.
- Wrench drop rate and the GUI close are empty.

Slots and GUI for the base-container family (ContainerBaseGenerator [7-75]; used by Generator and Geothermal Generator):
- 0: charge slot, SlotCharge(tileEntity, tier 1, index 0) at [65, 17]. SlotCharge.a(stack) accepts only stacks whose item is an IElectricItem with getTier() <= the slot's tier [SlotCharge.java 17-19]. Tier 1 items only.
- 1: fuel slot, generic slot at [65, 53]. Accepts any stack; the generator's gainFuel decides what burns.
- Player inventory: 3 rows of 9 at (8 + 18k, 84 + 18i), hotbar at (8 + 18k, 142). Container sync: storage (short) as id 0, fuel int as ids 1 and 2 (low and high 16 bits) [ContainerBaseGenerator#b() 28-45].
- guiInventorySize() = 2; getInput() = 1 (meaning of getInput is UNCLEAR, not read in ContainerIC2).

Sided inventory (ISidedInventory) for Generator, Geothermal, Water Mill and Wind (the Solar Panel too): see each class. Pattern: the DOWN side sees the fuel slot only (index 1) where the class defines it; other sides see the charge slot (index 0). Size per side is 1.

### Generator

Class: TileEntityGenerator [11-107], extends the base. Constructor: super(2 slots, production = energyGeneratorBase = 10 EU/tick, maxStorage = 4000) [14-16].

Fuel: gainFuel() [37-68], when needsFuel():
- If slot 1 is empty: no. If slot 1 is the lava bucket (item up.ay): refused.
- value = TileEntityIronFurnace.getFuelValueFor(stack) / 4 (vanilla furnace burn value divided by 4). Scrap (Ic2Items.scrap) gives 0 unless IC2.enableBurningScrap. value <= 0: refused.
- fuel += value; itemFuelTime = value (gauge reference only).
- The item is consumed: if the item has a container item (e.g. a bucket) the container replaces it; else one is removed. Empty slot becomes null.
- Example: vanilla coal (1600 burn ticks) gives fuel 400, which is 400 ticks at 10 EU = 4000 EU.

gaugeFuelScaled(i) [19-34]: 0 if fuel <= 0; itemFuelTime set to fuel if <= 0; r = fuel * i / itemFuelTime, clamped to i.

Sound: "Generators/GeneratorLoop.ogg" [86-88].
Title: b() = "Generator" [71-73]. GUI class name "block.generator.gui.GuiGenerator" (getGuiClassName [76-78]); the GUI's name key is "blockGenerator.name".
Container: ContainerBaseGenerator (slots above).

Sided inventory [95-106]: getStartInventorySide(DOWN) = 1; other sides = 0; getSizeInventorySide = 1.

Active: base rule (setActive every tick from gainEnergy; true while fuel > 0 and storage has room).

Saved NBT: fuel, storage only (base).

GUI: texture /ic2/sprites/GUIGenerator.png, drawn at panel origin (j, k) with j = (width - sizeX)/2 [GuiGenerator#a 26-40].
- Background: draw whole panel from (0, 0), full size.
- Fuel gauge when fuel > 0: l = gaugeFuelScaled(12); draw at screen (j+66, k+36+12-l), texture u=176, v=12-l, width 14, height l+2.
- Storage gauge: i1 = gaugeStorageScaled(24); draw at (j+94, k+35), texture u=176, v=14, width i1, height 17.
- Title: centred at y=6, key "blockGenerator.name". Inventory label at (8, ySize-96+2), key "container.inventory".
- GUI size: width and height are not set in the class; the height inherits the default (166 by the label position; UNCLEAR: exact default in avf). Width 176 is assumed (UNCLEAR).

### Geothermal Generator

Class: TileEntityGeoGenerator [17-161]. Constructor: super(2 slots, production = energyGeneratorGeo = 20, maxStorage = max(energyGeo, 32) = 32) [20-22]. Here `fuel` is lava in mB-like units.

Fields: maxLava = 24000 [18]. Its needsFuel() = fuel <= maxLava [74-76].

gainFuel() [30-67], only when needsFuel:
- If slot 1 is empty, or maxLava - fuel < 1000: refused.
- Lava bucket (up.ay): fuel += 1000; slot becomes the empty bucket (up.aw).
- Lava cell (Ic2Items.lavaCell): fuel += 1000; one cell removed (null when empty).
- Other liquid container filled with lava (LiquidContainerRegistry, liquid id amq.G): fuel += 1000; the container is replaced by its empty container if it has one, else one item is removed.
- Else refused.
- Each unit of fuel is 1 tick: 1000 fuel = 1000 ticks at 20 EU = 20000 EU per bucket or cell.

distributeLava(amount) [78-87]: need = maxLava - fuel; need = min(need, amount); amount -= need; fuel += need / 2 (integer); returns amount (the leftover). NOTE (surprising): fuel gains only half of the accepted amount while the full accepted amount is subtracted from the leftover. Port as written; UNCLEAR whether intended.
fill(...) and drain(...) (tank API, lines 127-160) were not read in full; UNCLEAR for their exact behaviour beyond distributeLava.

gaugeFuelScaled(i) [25-27]: 0 if fuel <= 0, else fuel * i / maxLava.
onBlockBreak [110-112]: fires a LiquidSpilledEvent of lava with amount = fuel at the block position (the lava spills when broken).
Title b() [90-92]: "Geothermal Generator" when rendering, "Geoth. Generator" otherwise. Lang key GUI "blockGeoGenerator.name".
Sound: "Generators/GeothermalLoop.ogg" [95-97].
Container: ContainerBaseGenerator (slots 0 charge at [65,17], 1 lava input at [65,53]).
Sided inventory [114-125]: DOWN -> 1, others -> 0, size 1.
Saved NBT: fuel (lava), storage (base only).

GUI: texture /ic2/sprites/GUIGeoGenerator.png [GuiGeoGenerator#a 26-42].
- Background full panel at (0, 0).
- Fuel gauge when fuel > 0: i1 = gaugeFuelScaled(14); draw at (j+66, k+36+14-i1), texture u=176, v=14-i1, width 14, height i1.
- Storage gauge when storage > 0: i2 = gaugeStorageScaled(22); draw at (j+89, k+39), texture u=177, v=19, width i2, height 6.
- Title "blockGeoGenerator.name" centred at y=6.

### Water Mill

Class: TileEntityWaterGenerator [13-166]. Constructor: super(2 slots, production 2, maxStorage 2) then production = 2 and ticker = random(128) [20-24]. Note: maxStorage is only 2 EU. Fields: maxWater = 2000 (fuel cap), water (count of water blocks), microStorage (hundredths of EU), ticker. Only the base NBT (fuel, storage) is saved; water, microStorage and ticker are NOT saved.

Two modes.

A. Fuel mode, gainFuel() [38-87], when needsFuel() (fuel <= 2000) and slot 1 can take 500:
- Slot 1 is a water bucket (up.ax): production = 1; fuel += 500; the slot becomes the empty bucket (up.aw).
- Slot 1 is a water cell (Ic2Items.waterCell): production = 2; fuel += 500; one cell removed.
- Slot 1 is another liquid container filled with water (liquid id amq.E): fuel += 500; production = 1 if the container returns an empty container, else 2; the container is replaced or one item is removed.
- Else false.
- Per tick: gainEnergy adds production to storage and fuel -= 1. So a bucket gives 500 ticks at 1 EU (500 EU); a cell gives 500 ticks at 2 EU (1000 EU). Production stays at the last value set.

B. Flow mode, when slot 1 is empty (or cannot take 500) and fuel <= 0 [74-86]:
- flowPower() [98-107]: every tick, if ticker % 128 == 0 the water count is recounted (updateWaterCount [109-123]); water = water * energyGeneratorWater / 100 (identity at 100); if water > 0, microStorage += water.
- updateWaterCount: counts blocks equal to amq.D or amq.E (still and flowing water) in the 3x3x3 cube around the mill (27 cells; the mill itself is not water, so at most 26). Count stored in water.
- production = microStorage / 100 (integer EU this tick); microStorage -= production * 100; if production > 0: fuel += 1 (so gainEnergy runs once) and return true.
- Rate: on average N / 100 EU per tick for N adjacent water blocks, delivered in whole EU as it accumulates (N up to 26, so 0.26 EU/tick at most).

needsFuel() = fuel <= maxWater [94-96]. Solar-like delay: delayActiveUpdate() = true [145-147]. Ticks: tickRate() = 128 [135-137].
onLoaded() recounts water [27-30].
Sound: "Generators/WatermillLoop.ogg" [140-142].
Title: "Water Mill" [126-128]. GUI class "block.generator.gui.GuiWaterGenerator"; key "blockWaterGenerator.name".
Container: ContainerWaterGenerator [7-30 read]: slot 0 charge (SlotCharge tier 1) at [80, 17]; slot 1 at [80, 53] (generic). Remaining container methods (guiInventorySize, getInput) were not read: UNCLEAR, assume 2 and 1 like the base family.
Sided inventory [154-165]: DOWN -> 1, others -> 0, size 1.

GUI: texture /ic2/sprites/GUIWaterGenerator.png [GuiWaterGenerator#a 26-37].
- Background full panel.
- Fuel gauge when fuel > 0: l = gaugeFuelScaled(14) = fuel * 14 / maxWater (0 if fuel <= 0); draw at (j+80, k+36+14-l), texture u=176, v=14-l, width 14, height l.
- No storage gauge.

### Solar Panel

Class: TileEntitySolarGenerator [10-98]. Constructor: super(1 slot, production 1, maxStorage 1); ticker = random(128) [15-18]. Fields: sunIsVisible (boolean, not saved), ticker. Only base NBT saved (fuel, storage). It has no fuel: needsFuel() = true, gainFuel() = false [50-52, 63-65].

gainEnergy() [32-47] every tick:
1. If ticker++ % 128 == 0: updateSunVisibility().
2. If not sunIsVisible: return false (inactive).
3. gen = energyGeneratorSolar / 100.0 (1.0 at default). If gen >= 1, add ceil(gen) each tick. If gen < 1, add ceil(gen) (= 1) only when ticker % (100 - energyGeneratorSolar) == 0.
4. return true.
The base clamp (storage <= maxStorage = 1) and the base send (min(production 1, storage)) then give exactly 1 EU per tick while the sun is visible at default config.

updateSunVisibility() [54-56]: sunIsVisible = isSunVisible(world, x, y + 1, z) (the block above the panel).
isSunVisible(world, x, y, z) [58-60] = world.u() AND NOT world.u.f AND world.k(x, y, z) AND (the biome at (x, z) is instance ze OR (NOT world.N() AND NOT world.M())).
UNCLEAR: world.u() (dimension has sky), world.u.f (provider has no sky), world.k(x,y,z) (probably can see the sky), class ze (biome type), and world.N() / world.M() (rain or thunder). In words: needs a sky dimension, an unobstructed sky above, and either a sky-biome or no rain/thunder. Confirm the names before porting.

onLoaded() [21-24]: updates sun visibility.
tickRate() = 128 [82-84]. delayActiveUpdate() = true [87-89].
Sound: none (the base getOperationSoundFile returns null; Solar does not override it).
Title: b() = "Solar Panel" [68-70]. GUI class "block.generator.gui.GuiSolarGenerator"; key "blockSolarGenerator.name".
Container: ContainerSolarGenerator [7-63]: one slot only: 0 charge (SlotCharge tier 1) at [80, 26]. guiInventorySize = 1; getInput = 0. Container sync: sunIsVisible (id 0, 1 or 0), sent when changed or first time.
Sided inventory [91-97]: getStartInventorySide = 0 on every side; getSizeInventorySide = 1 [95-97].

GUI: texture /ic2/sprites/GUISolarGenerator.png [GuiSolarGenerator#a 26-36]: background full panel; when sunIsVisible draw a 14x14 sun icon at (j+80, k+45) from texture u=176, v=0. No gauges. Title key "blockSolarGenerator.name".

### Wind Mill

Class: TileEntityWindGenerator [12-160]. Constructor: super(1 slot, production 4, maxStorage 4) [19-21]. Fields (none saved): ticker = random(128) (starts at tickRate() offset) [16], obscuratedBlockCount, subproduction (double), substorage (double). Base NBT only.

Each tick gainEnergy() [50-93]:
1. ticker++.
2. Every 128 ticks (ticker % 128 == 0):
   a. Every 8 * 128 ticks (ticker % 1024 == 0): updateObscuratedBlockCount().
   b. subproduction = windStrength * (y - 64 - obscured) / 750.0. (y is the mill's y; obscured as below.)
   c. If subproduction <= 0: return false (no energy this tick; the accumulator still runs on later ticks).
   d. Weather: if world.M() then subproduction *= 1.5; else if world.N() then subproduction *= 1.2. UNCLEAR: which of M and N is thunder and which is rain. Both are checked, M first.
   e. Break check: if subproduction > 5 AND world.random.nextInt(5000) <= subproduction - 5: subproduction = 0; the mill's block is set to the Generator block with metadata 0 (Ic2Items.generator, i.e. the plain Generator) [70]; then nextInt(5) sticks are dropped at the position (0 to 4) [72-74]; return false.
   f. subproduction = subproduction * energyGeneratorWind / 100 (identity at 100).
3. Every tick (after step 2): substorage += subproduction; production = (short) substorage; if storage + production >= maxStorage (4): substorage = 0, return false; else storage += production, substorage -= production, return true [83-92].

Output per tick, through base g(): output = min(production, storage), sent to the net.
Rate: subproduction EU per tick (the accumulator adds it each tick, integer part output). Worked: windStrength 15 and y = 100, obscured 0: 15 * 36 / 750 = 0.72 EU per tick, which the accumulator pays out as whole EU.

Obscured count, updateObscuratedBlockCount() [100-112]: obscured = -1, then for x in -4..4, y in -2..4, z in -4..4 (567 cells, offsets from the mill) increment for each non-air block. The -1 start and the mill itself (which is non-air) cancel, so obscured = non-air blocks in the box except the mill. Called in onLoaded [44-47] and in the 1024-tick cycle.

Weather windStrength: IC2#updateWind(world) [2266-2284], only when world.u.h == 0 (the overworld): upChance = 10, downChance = 10; if windStrength > 20: upChance -= windStrength - 20; if windStrength < 10: downChance -= 10 - windStrength; if nextInt(100) <= upChance: windStrength += 1; else if nextInt(100) <= downChance: windStrength -= 1. Caller frequency UNCLEAR (not traced). Initial 10 + nextInt(10) at IC2.java:896 (caller UNCLEAR).

Gauges [24-41]:
- gaugeFuelScaled(i): prod = subproduction / 3.0; re = (int)(prod * i); 0 if re < 0; i if re > i; else re.
- getOverheatScaled(i): if subproduction <= 5: 0; if subproduction >= 10: i; else (int)((subproduction - 5) / 5 * i).

tickRate() = 128 [134-136]. delayActiveUpdate() = true [144-146]. getMaxEnergyOutput() = 10 [120-122].
Sound: "Generators/WindGenLoop.ogg" [139-141].
Title: "Wind Mill" [125-127]. GUI class "block.generator.gui.GuiWindGenerator"; key "blockWindGenerator.name".
Container: ContainerWindGenerator: one slot, charge (SlotCharge tier 1) at [80, 26]. Only the constructor was read; guiInventorySize and getInput assumed to match Solar (1 and 0) and are UNCLEAR.
Sided inventory [153-159]: getStartInventorySide = 0 on every side; size 1.

GUI: texture /ic2/sprites/GUIWindGenerator.png [GuiWindGenerator#a 26-39].
- Background full panel.
- Power gauge: l = gaugeFuelScaled(14); draw at (j+80, k+45+14-l), texture u=176, v=14-l, width 14, height l.
- Overheat gauge: o = getOverheatScaled(14); when o > 0 draw at (j+80, k+45+14-o), texture u=176, v=28-o, width 14, height o.
- Title "blockWindGenerator.name".

### Nuclear Reactor

Class: TileEntityNuclearReactor [20-497] (base); the built block uses TileEntityNuclearReactorElectric [11-54] (the energy source side). The Steam variant (bcIntegration32x) is out of scope.

Fields and NBT: heat (int) and output (short) are saved [54-71]; heat read with the int read and falls back to the short read. maxHeat (default 10000, reset each cycle), hem (heat-effect modifier, 1.0 reset each cycle), updateTicker, lastOutput, and the grid items are not stored in these tags; the grid is inventory slots handled by the base class (UNCLEAR whether the base writes them; not read).

Grid: 6 rows (y 0..5) and up to 9 columns (x 0..8). Columns in use = size. getReactorSize() [264-279] = 3 + number of the 6 neighbour faces that hold a TileEntityReactorChamber. Range 3..9. Returns 9 when there is no world (no chamber check).
Matrix coordinate (x, y) is inventory index x + 9y [236-251]; out-of-range is null / no-op.

Tick: TileEntityNuclearReactor#g() [74-96] runs every tick:
1. super.g().
2. sendEnergyToChambers(output) [281-292]: sends the current `output` to the reactor's own energy source (sendEnergy), then to each adjacent reactor chamber; the leftover is discarded. This happens every tick, before the cycle check.
3. If updateTicker++ % getTickRate() (20) == 0 (a "cycle", every 20 ticks):
   a. If world.a(x, y, z, 2) is FALSE: output = 0; no cycle work [78-80]. UNCLEAR: the obfuscated 4-argument world check with side 2. It is the redstone gate of the reactor in intent but the name is not confirmed. Port as: idle with output 0 when the gate is false.
   b. Else: dropAllUnfittingStuff(); output = 0; maxHeat = 10000; hem = 1.0; processChambers(); if calculateHeatEffects() returns true (exploded): return; setActive(heat >= 1000 OR output > 0); markDirty(); network update of "output".
   c. Always (inside the cycle branch): network update of field "output".

Note: output is offered every tick (step 2), and replaced at the cycle (3b). So a cycle's pulse count is sent for 20 ticks.

dropAllUnfittingStuff() [98-114]: for every x 0..8 and y 0..5: a stack with count <= 0 is removed; a stack in a column x >= size, or not useful, is ejected (drop, pickup delay 10 ticks, random offset) and removed. isUsefulItem(stack) [116-127]: true if it is an IReactorComponent, or it is Ic2Items.reEnrichedUraniumCell or Ic2Items.nearDepletedUraniumCell.

processChambers() [217-229]: for y 0..5, for x 0..size-1 (row-major): if the stack is an IReactorComponent, call its processChamber(reactor, stack, x, y). Order matters.

produceEnergy() [232-234]: world.B(x, y, z) AND energyGeneratorNuclear != 0. Used by uranium cells (processChamber). UNCLEAR: the obfuscated world method B(x,y,z); the reactor's uranium only processes when it returns true. The gate and the reactor's gate in step 3a both use world redstone-style checks; confirm both names before porting.

Heat effects: calculateHeatEffects() [141-202] (after processChambers, each cycle). Runs only if heat >= 4000, IC2.platform.isSimulating() (server side), and explosionPowerReactorMax > 0. power = heat / maxHeat (float). Steps in order (all random draws use the world random):
1. power >= 1.0: explode() and return true (no active update).
2. power >= 0.85 and random <= 0.2 * hem: pick random coord (getRandCoord(2): a random cube of radius 2 around the reactor, returns null if it is the reactor's own cell). If the cell is air: set it to block amq.au. Else if the block's hardness <= -1 (unbreakable): if its material is NOT one of agi.e, agi.f, agi.i, agi.c, agi.z: set amq.au; else set amq.F with metadata 15. Breakable blocks are left alone.
3. power >= 0.7: every entity of class md in the box (x-3 .. x+4, y-3 .. y+4, z-3 .. z+4) takes IC2DamageSource.radiation of int(nextInt(4) * hem) (0..3 scaled by hem, truncated), per entity.
4. power >= 0.5 and random <= hem: random coord (radius 2); if the block's material is agi.h: set to air.
5. power >= 0.4 and random <= hem: random coord (radius 2); if the material is agi.d, agi.j or agi.n: set to amq.au.
Return false otherwise.
UNCLEAR: the block ids amq.au and amq.F (names not resolved), the material enum constants agi.c/d/e/f/h/i/j/n/z, and the entity class md. Do not guess; resolve in the Block and Material classes before porting.

The explosion threshold, in words: heat must reach maxHeat (default 10000, raised by Plating) to explode, and step 1 is the trigger; the heat band 4000 to maxHeat is the effect zone with the percentages above. (power = heat/maxHeat, so with plating the effect thresholds move too.)

explode() [421-458]:
- boomPower = 10.0; boomMod = 1.0.
- For each grid stack that is an IReactorComponent, f = influenceExplosion(...): if 0 < f < 1: boomMod *= f; else boomPower += f. Then every grid cell is cleared.
- boomPower *= hem * boomMod.
- If boomPower > explosionPowerReactorMax (45): boomPower = 45.
- Reactor chambers adjacent are set to air; the reactor cell is set to air; ExplosionIC2(world, null, x, y, z, boomPower, 0.01F, 1.5F, IC2DamageSource.nuke).doExplosion(). Meaning of 0.01F and 1.5F is UNCLEAR.
- Log line at INFO with the power.
Influence values by component (see the component sections): Plating gives its effectModifier (multiply); Uranium gives 2 * numberOfCells (added); Reflector gives -1 (subtracted); Heatpack gives count / 10 (integer division, so 0 under 10 cells, added); all others give 0.

Output (EU): TileEntityNuclearReactorElectric [44-53]:
- sendEnergy(send): posts EnergyTileSourceEvent with amount send * energyGeneratorNuclear (x5 default); returns event.amount (the leftover, still in EU).
- getMaxEnergyOutput() = 1512 * energyGeneratorNuclear (7560 default), the net's hint.
- So each tick the reactor offers output * 5 EU, where output = the pulse count from the last cycle. Energy is only moved if the net accepts it. Leftover is discarded.
- Reactor chamber: TileEntityReactorChamberElectric [45-54]: getMaxEnergyOutput = 240 * energyGeneratorNuclear (1200 default); sendEnergy(send) posts send unchanged (no multiplier) and returns the leftover.
- emitsEnergyTo for the reactor and chamber: UNCLEAR (not read; the base returns true).

Pulses and output: output counts pulses (addOutput(1) per pulse; uranium, reflector). Each pulse is 5 EU at default.

Heat and the Plating: maxHeat starts at 10000 each cycle; Plating raises maxHeat by its maxHeatAdd during processChambers; hem is multiplied by each Plating's effectModifier.

Redstone: the two world checks above (UNCLEAR names, see step 3a and produceEnergy). The reactor exposes no redstone output.

Active: setActive(heat >= 1000 OR output > 0) at each cycle end.

Sided inventory: TileEntityNuclearReactor does not implement ISidedInventory; the grid is not exposed to pipes or hoppers by sides. The chamber (below) forwards inventory calls to the reactor.

Slots and GUI: ContainerNuclearReactor [7-90].
- size = reactor.getReactorSize() (3..9).
- startX = 89 - 9 * size; startY = 18. For index i from 0 to 53: x = i mod 9, y = i div 9; the slot is created only if x < size. Slot position [startX + 18x, 18 + 18y]. Slot class SlotReactor (UNCLEAR: its accept rules, not read).
- Player inventory: 3 rows at (8 + 18k, 140 + 18i) and hotbar at (8 + 18k, 198).
- guiInventorySize() = 6 * size; getInput() = -1 (meaning UNCLEAR).
- Container sync: output (short, id 0), heat (int, ids 1 and 2).
GUI [GuiNuclearReactor 9-37]: height c = 222 (set as 222 - 108 + 108, so ySize 222); width default (176, UNCLEAR default). Texture "/ic2/sprites/GUI6by" + size + ".png" (sizes 3 to 9; one panel per width). Background drawn full panel at (0, 0). Title "blockNuclearReactor.name" centred at y=6 (English text "Nuclear Reactor" from b() [49-51]); inventory label at (8, 126) "container.inventory". No gauges in the GUI class (heat and output are in the container but not drawn here).
GUI class name "block.generator.gui.GuiNuclearReactor" [305-307].

Sound: none (base null; the reactor has no operation sound).

### Reactor Chamber

Class: TileEntityReactorChamber [9-158] (base), TileEntityReactorChamberElectric [11-55]. Block BlockReactorChamber (not read in full). It is a pass-through: it has no own grid.
- getReactor() [141-155]: the first of the 6 neighbour faces holding a TileEntityNuclearReactor. If none: the chamber's own block gets its neighbour-changed hook (UNCLEAR which hook; it's a block method called with the block id) and returns null.
- Inventory: k_() = reactor.k_() (0 if no reactor); a(i) / a(i, j) / a(i, stack) forward to the reactor (get/set by index), null/no-op without a reactor [85-105]. So the chamber shows the reactor's slots (index mapping as the reactor, index x + 9y, using reactor.a(i) which maps via getMatrixCoord for x >= size).
- b() (title) = reactor's b(), or "Nuclear Reactor" without a reactor [107-110]. c() (stack limit) = reactor's c(), or 64 [112-115] (UNCLEAR meaning of c()).
- Energy: see the reactor's Output section (240 * 5 max; pass-through EU).
- Saved NBT: nothing of its own (UNCLEAR: the base may save facing; not read).
- No GUI of its own (the reactor GUI is used through the reactor; chamber GUI class not read).
- Wrench: facing is saved via setFacing/getFacing [62-68] (short).

### Reactor component variants (constructor numbers)

Registered in IC2.java [694-747]. Format: name (item id key, texture index, numbers) and the constructor. Heat limits are per cell; "stack" means the cell's count. The Java constructor order is shown in the class column.

| name (config key) | class and constructor | numbers | texture index |
|---|---|---|---|
| reactorUraniumSimple | ItemReactorUranium(id, index, cells) | cells 1 | 38 |
| reactorUraniumDual | ItemReactorUranium | cells 2 | 208 |
| reactorUraniumQuad | ItemReactorUranium | cells 4 | 209 |
| reactorCoolantSimple | ItemReactorHeatStorage(id, index, heatStorage) | 10000 | 39 |
| reactorCoolantTriple | ItemReactorHeatStorage | 30000 | 210 |
| reactorCoolantSix | ItemReactorHeatStorage | 60000 | 211 |
| reactorPlating | ItemReactorPlating(id, index, maxHeatAdd, effectModifier) | 1000, 0.95 | 71 |
| reactorPlatingHeat | ItemReactorPlating | 2000, 0.99 | 212 |
| reactorPlatingExplosive | ItemReactorPlating | 500, 0.9 | 213 |
| reactorHeatSwitch | ItemReactorHeatSwitch(id, index, heatStorage, switchSide, switchReactor) | 2500, 12, 4 | 214 |
| reactorHeatSwitchCore | ItemReactorHeatSwitch | 5000, 0, 72 | 215 |
| reactorHeatSwitchSpread | ItemReactorHeatSwitch | 5000, 36, 0 | 216 |
| reactorHeatSwitchDiamond | ItemReactorHeatSwitch | 10000, 24, 8 | 217 |
| reactorVent | ItemReactorVent(id, index, heatStorage, selfVent, reactorVent) | 1000, 6, 0 | 218 |
| reactorVentCore | ItemReactorVent | 1000, 5, 5 | 219 |
| reactorVentGold | ItemReactorVent | 1000, 20, 36 | 220 |
| reactorVentDiamond | ItemReactorVent | 1000, 12, 0 | 72 |
| reactorVentSpread | ItemReactorVentSpread(id, index, sideVent) | 4 | 221 |
| reactorIsotopeCell | ItemReactorDepletedUranium(id, index) | none | 40 |
| reactorHeatpack | ItemReactorHeatpack(id, index, maxPer, heatPer) | 1000, 1 | 222 |
| reactorReflector | ItemReactorReflector(id, index, maxDmg) | 10000 | 223 |
| reactorReflectorThick | ItemReactorReflector | 40000 | 224 |
| reactorCondensator | ItemReactorCondensator(id, index, maxdmg) | 20000 | 225 |
| reactorCondensatorLap | ItemReactorCondensator | 100000 | 227 |

Shared numbers from the base classes: all cells are ItemGradual (stack size 1, max damage 10000, no repair) [ItemGradual 7-12]. ItemGradualInt adds maxDmg and stores advDmg in NBT [ItemGradualInt 5-38].

Common interface (IReactorComponent [3-17]): processChamber(reactor, stack, x, y); acceptUraniumPulse(reactor, stack, pulsingStack, youX, youY, pulseX, pulseY) -> bool; canStoreHeat(reactor, stack, x, y) -> bool; getMaxHeat; getCurrentHeat; alterHeat(reactor, stack, x, y, heat) -> leftover heat; influenceExplosion(reactor, stack) -> float.

The reactor's helpers used below: reactor.getHeat/setHeat/addHeat, getMaxHeat, setMaxHeat, getHeatEffectModifier/setHeatEffectModifier, addOutput(n), getItemAt(x,y), setItemAt(x,y,stack), produceEnergy().

Heat for a cell is an amount in heat units; for storage cells it is the NBT "heat" value.

### ItemReactorUranium (single, dual, quad)

Class: ItemReactorUranium [10-137]. numberOfCells = 1, 2 or 4. Max damage 10000 (ItemGradual).

processChamber(reactor, stack, x, y) [19-69]: only if reactor.produceEnergy():
1. For iteration in 0 .. numberOfCells - 1:
   a. pulses = 1 + numberOfCells / 2 (integer division). Call self.acceptUraniumPulse(self as pulser) `pulses` times: each adds 1 to reactor output (output += pulses in total).
   b. pulses += checkPulseable(neighbour) for the 4 neighbours (x-1, x+1, y-1, y+1). checkPulseable [71-76] returns 1 if the neighbour is an IReactorComponent whose acceptUraniumPulse(...) returns true (the call is made, so neighbours get their side effect), else 0.
   c. heat = sumUp(pulses) * 4, where sumUp(p) = 1 + 2 + ... + p [78-86]. That is 2 * pulses * (pulses + 1).
   d. heatAcceptors = the neighbours (order: x-1, x+1, y-1, y+1) that are IReactorComponents with canStoreHeat(...) true [88-93].
   e. While acceptors exist and heat > 0: dheat = heat / count; heat -= dheat; the first acceptor's alterHeat(dheat) returns its leftover; heat += leftover; remove that acceptor.
   f. If heat > 0 after the loop: reactor.addHeat(heat).
2. After the iterations (once per cycle, not per iteration): if stack damage >= maxDamage - 1 (9999): with chance 1/3 the cell is replaced by Ic2Items.nearDepletedUraniumCell with stack size numberOfCells; else the cell is removed. Otherwise the stack takes 1 damage.

Heat in one cycle for one isolated single cell: pulses = 1; heat = 4; output +1; heat +4 to the reactor.

acceptUraniumPulse(...) [96-99]: reactor.addOutput(1); return true. (A uranium cell accepts pulses from neighbours and gains 1 output each.)
canStoreHeat = false [102-104]; getMaxHeat = 0; getCurrentHeat = 0; alterHeat(heat) = heat (passes it on) [117-119].
influenceExplosion = 2 * numberOfCells [122-124]. Surprising: each uranium cell adds 2 * cells to boom power (capped at 45 total).

Damage and life: one damage per cycle that the cell runs (not per iteration); 10000 cycles at 20 ticks each.

### DepletedUranium (Isotope cell, reactorIsotopeCell)

Class: ItemReactorDepletedUranium [8-53]. Constructor (id, index); no numbers.
- processChamber: empty [14-15].
- acceptUraniumPulse(...) [18-27]: myLevel = stack damage - 1 - reactor.getHeat() / 3000 (integer). If myLevel <= 0: the cell at (youX, youY) is replaced by a fresh Ic2Items.reEnrichedUraniumCell; else the stack damage becomes myLevel. Returns true.
- canStoreHeat = false; getMaxHeat = 0; getCurrentHeat = 0; alterHeat(heat) = heat [30-47]; influenceExplosion = 0 [50-52].
- UNCLEAR: a fresh stack's damage is 0 unless the game sets it; if it is 0, the first pulse converts it to reEnriched (as written). Confirm the damage at creation before porting.

### HeatStorage (coolant cells: reactorCoolantSimple, Triple, Six)

Class: ItemReactorHeatStorage [8-84]. Constructor (heatStorage). Storage stored in stack NBT "heat" (int) [66-83]; the stack damage shown is set from heat: newDmg = max_damage * heat / heatStorage, capped at max_damage - 1 [setHeatForStack 66-78].
- processChamber: empty [17-18].
- acceptUraniumPulse: false [21-23]. canStoreHeat: true [26-28].
- getMaxHeat = heatStorage [31-33]; getCurrentHeat = stored heat [36-38].
- alterHeat(heat) [41-59]: myHeat = stored + heat.
  - If myHeat > heatStorage: the cell is removed from the reactor (melts, no drop), and the return is heatStorage - myHeat + 1 (= 1 - overflow, always <= 0). Surprising: the off-by-one-looking +1 is as written; the reactor receives this value as the leftover.
  - Else if myHeat < 0: return myHeat (the negative remainder) and store 0.
  - Else: store myHeat, return 0.
- influenceExplosion = 0 [62-64].

### HeatSwitch (exchangers: reactorHeatSwitch, Core, Spread, Diamond)

Class: ItemReactorHeatSwitch extends HeatStorage [7-102]. Constructor (heatStorage, switchSide, switchReactor). Heat storage behaviour is inherited (alterHeat, max and current heat, canStoreHeat). Explosion 0 (inherited).

processChamber(reactor, stack, x, y) [18-70]:
1. med = own heat / own max heat (as a fraction); c = 1.
2. If switchReactor > 0: c = 2; med += reactor.heat / reactor.maxHeat.
3. If switchSide > 0: for each of the 4 neighbours, med += checkHeatAcceptor(...) [72-89]: for a neighbour that canStoreHeat, the neighbour is added to the list and contributes cur / max (0 if max <= 0). Neighbours that do not store heat contribute 0 and are not listed.
4. med /= c + (number of listed neighbours).
5. If switchSide > 0: for each listed neighbour: add = int(med * neighbour max) - neighbour current; clamp to [-switchSide, +switchSide]; myHeat -= add; add = neighbour.alterHeat(add); myHeat += add.
6. If switchReactor > 0: add = int(med * reactor max) - reactor heat; clamp to [-switchReactor, +switchReactor]; myHeat -= add; reactor.setHeat(heat + add).
7. this.alterHeat(self, myHeat) (the switch's own storage takes what was moved; its leftover is discarded).
Effect: it levels heat between itself, neighbouring storage cells and the reactor toward the average fill, moving at most switchSide per neighbour and switchReactor into the reactor each cycle.
Numbers: see the variant table (Heat Switch 12/4; Core 0/72 so it only exchanges with the reactor; Spread 36/0 only with neighbours; Diamond 24/8).

### Vent (reactorVent, reactorVentCore, reactorVentGold, reactorVentDiamond)

Class: ItemReactorVent extends HeatStorage [5-34]. Constructor (heatStorage, selfVent, reactorVent).
processChamber [16-33]:
1. If reactorVent > 0: rheat = reactor heat; drain = min(rheat, reactorVent); rheat -= drain. If alterHeat(self, drain) > 0: return (no change to the reactor). Else reactor.setHeat(rheat).
2. alterHeat(self, -selfVent): the vent cools itself by selfVent each cycle.
Surprising: alterHeat (inherited) returns 1 - overflow, which is never > 0, so step 1 always lowers the reactor by drain even when the vent overflows; the vent is removed and the overflow heat is lost. As written.
Numbers: Vent 6 self, 0 reactor (pure self-cooling); Core 5 and 5; Gold 20 and 36; Diamond 12 and 0.

### VentSpread (reactorVentSpread)

Class: ItemReactorVentSpread [7-63]. Constructor (id, index, sideVent = 4).
- processChamber [17-22]: cool(x-1,y), cool(x+1,y), cool(x,y-1), cool(x,y+1).
- cool(neighbour) [24-32]: if the neighbour is an IReactorComponent that canStoreHeat, alterHeat(neighbour, -sideVent).
- Itself: acceptUraniumPulse false [35-37]; canStoreHeat false [40-42]; getMaxHeat 0; getCurrentHeat 0; alterHeat(heat) = heat [45-57]; influenceExplosion 0 [60-62].
So it removes 4 heat per cycle from each storing neighbour (default sideVent 4) and stores nothing itself.

### Plating (reactorPlating, reactorPlatingHeat, reactorPlatingExplosive)

Class: ItemReactorPlating [7-52]. Constructor (id, index, maxHeatAdd, effectModifier).
- processChamber [18-21]: reactor.setMaxHeat(reactor.getMaxHeat() + maxHeatAdd); reactor.setHeatEffectModifier(hem * effectModifier).
- So every Plating in the grid, processed in grid order during the cycle, raises the explosion-heat ceiling by maxHeatAdd and multiplies the heat-effect chance and damage modifier by effectModifier. Both reset at cycle start (10000 and 1.0).
- acceptUraniumPulse false [24-26]; canStoreHeat false [29-31]; getMaxHeat 0; getCurrentHeat 0 [34-41]; alterHeat(heat) = heat [44-46].
- influenceExplosion [49-51] = effectModifier if effectModifier < 1, else 0. Multiplies boomMod.
Numbers: Plating 1000 heat ceiling, 0.95; Heat 2000, 0.99; Explosive 500, 0.9.

### Reflector (reactorReflector, reactorReflectorThick)

Class: ItemReactorReflector extends ItemGradualInt [7-52]. Constructor (id, index, maxDmg): 10000 or 40000. advDmg in NBT via setDamageForStack (ItemGradualInt 13-26).
- processChamber: empty [13-14].
- acceptUraniumPulse(...) [17-26]: reactor.addOutput(1); if advDmg + 1 >= maxDmg: the reflector is removed; else advDmg += 1 (via setDamageForStack). Returns true. So a reflector reflects one pulse (output +1) and wears by one per pulse.
- canStoreHeat false; getMaxHeat 0; getCurrentHeat 0; alterHeat(heat) = heat [29-46].
- influenceExplosion = -1 [49-51]: each reflector subtracts 1 from boomPower (added as -1 since -1 is not in (0,1)). Surprising: a reflector lowers the explosion.

### Condensator (reactorCondensator, reactorCondensatorLap)

Class: ItemReactorCondensator extends ItemGradualInt [7-52]. Constructor (id, index, maxdmg): 20000 or 100000.
- processChamber: empty [13-14].
- acceptUraniumPulse: false [17-19].
- canStoreHeat(...) = advDmg + 1 < maxDmg [22-24].
- getMaxHeat = maxDmg [27-29]; getCurrentHeat = 0 [32-34] (its stored heat is advDmg, but the reported current heat is 0; as written).
- alterHeat(heat) [37-46]: can = maxDmg - (advDmg + 1); if can > heat: can = heat; heat -= can; advDmg += can; return heat (the leftover, so a condensator absorbs up to maxDmg - 1 - advDmg).
- influenceExplosion = 0 [49-51].

### Heatpack (reactorHeatpack)

Class: ItemReactorHeatpack [7-75]. Constructor (id, index, maxPer = 1000, heatPer = 1).
- processChamber(reactor, stack, x, y) [18-23]: heat(reactor, count, x+1, y), (x-1, y), (x, y+1), (x, y-1), with count = the stack size.
- heat(reactor, count, x, y) [25-44]: want = maxPer * count. If reactor heat < want: the neighbour, if it is an IReactorComponent with canStoreHeat: add = heatPer * count; curr = neighbour current heat; if add > want - curr: add = want - curr; if add > 0: neighbour.alterHeat(add). Note the test uses the reactor's heat against want and the neighbour's own current heat. Only a neighbour that stores heat takes heat (the reactor's heat is not drained).
- acceptUraniumPulse false [47-49]; canStoreHeat false [52-54]; getMaxHeat 0; getCurrentHeat 0; alterHeat returns 0 [67-69].
- influenceExplosion = count / 10 (integer, so 0 below 10 cells; added to boomPower) [72-74].
Numbers: 1000 per cell wanted, 1 heat per cell per cycle per count.

## Cycle order and numbers at a glance (for the port's tests)

- Reactor cycle: every 20 ticks [TileEntityNuclearReactor#g 77-95]. Output sent every tick.
- Solar: tick 128 for sun check, 1 EU per tick in sun. Water: tick 128 for water count. Wind: tick 128 for strength and breaking, 1024 for obscured count.
- Heat effect thresholds on power = heat/maxHeat: 0.4 (replace materials d/j/n with amq.au), 0.5 (clear material h to air), 0.7 (radiation to entities), 0.85 (unbreakable-block replace), 1.0 (explode).
- Output per uranium pulse: 5 EU (energyGeneratorNuclear), offered every tick until the next cycle.

## UNCLEAR list

1. World method names used by the reactor: a(x,y,z,2) in step 3a of g(), and B(x,y,z) in produceEnergy. Both are the redstone or world-power gates; confirm.
2. Block ids amq.au and amq.F, the material constants agi.c, d, e, f, h, i, j, n, z, and entity class md (heat effects). Not resolved.
3. ExplosionIC2 arguments 0.01F and 1.5F.
4. World methods in the solar check: u(), u.f, k(x,y,z), biome class ze, N() and M() for rain and thunder. Also which of M/N is thunder in the wind weather factors (both are checked; M first at x1.5, N at x1.2).
5. Caller of IC2.updateWind and of the windStrength initial roll (IC2.java:896); the frequency of the wind random walk.
6. Water: the bucket and container item ids up.ax (water bucket), up.aw (empty bucket) and up.ay (lava bucket) are kept as the Java field names.
7. Geothermal fill(...) and drain(...) (lines 127-150): not read beyond distributeLava.
8. Container getInput() and guiInventorySize() for Water, Wind, Solar meaning; ContainerIC2 semantics not read.
9. SlotReactor accept rules (not read).
10. emitsEnergyTo for the reactor and chamber (not read; base returns true).
11. GUI width default in avf (assumed 176); title English keys are the lang keys, the text comes from b().
12. Whether a fresh isotope cell has damage 0 (see DepletedUranium).
13. Chamber getReactor's fallback hook on the block (which block method is called).
14. Reactor inventory size k_() and the reactor's own NBT for grid items (base class, not read).

## Surprising rules (for the port)

- The reactor offers its output EU every tick, but recomputes output only every 20 ticks; a leftover from the net is discarded.
- The Vent always lowers reactor heat when it has a drain, even when it overflows (its own leftover is never positive); on overflow the vent item is removed and the heat is lost.
- HeatStorage overflow returns 1 - overflow, the off-by-one form written in the Java; port exactly.
- Uranium boom contribution is 2 * numberOfCells per cell; reflectors subtract 1 each; the total is multiplied by hem and boomMod, then capped at 45.
- Reflectors and cells that take a pulse consume their own durability; a reflector breaks when advDmg + 1 >= maxDmg.
- Geothermal distributeLava gives fuel half of the accepted amount.
- Water mill rate is count / 100 EU per tick, not per-block EU.
- The wind mill, when it breaks, becomes the plain Generator block (meta 0) and drops 0 to 4 sticks.
- Condensator getCurrentHeat returns 0 while it stores advDmg.
- Solar and Water do not save their sun or water state; both recompute on load (onLoaded).
