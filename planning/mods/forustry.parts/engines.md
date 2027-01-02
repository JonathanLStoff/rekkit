# Forustry engines slice (NEW = forestry_1.7.10-4.2.16.64)

Covers: the powered base (TilePowered), the engine base (TileEngine), the shared EnergyManager rules,
the Peat, Biogas, Clockwork and Electric engines, the Bio Generator (TileGenerator), the Electric engine's
circuits (CircuitElectric*), and the fuel tables they read. Registration is BlockEngineType (meta = ordinal).
All energy here is RF (Java numbers are RF unless marked EU). "Per tick" means per updateServerSide tick.
Read not read: the base TileBase/TileForustry tick and redstone helpers, mayBurn in TileEngine (64-66),
EnergyStorage clamping, GuiForustryTitled, TankManager, Circuit base class, ChipsetManager lookup, setSocket.

### Engines: BlockEngineType
- Enum of five, meta = ordinal, tile ident "forustry.<name>":
  - 0 ELECTRIC -> TileEngineElectric, "EngineTin", texture engine_tin_ (the Electrical Engine).
  - 1 PEAT -> TileEnginePeat, "EngineCopper", engine_copper_ (the Peat-fired Engine).
  - 2 BIOGAS -> TileEngineBiogas, "EngineBronze", engine_bronze_ (the Biogas Engine).
  - 3 GENERATOR -> TileGenerator, "Generator", generator_ (the Bio Generator). Its renderer is the default
    machine renderer; the other four use the default engine renderer.
  - 4 CLOCKWORK -> TileEngineClockwork, "EngineClockwork", engine_clock_ (the Clockwork Engine).

### Engines: TilePowered (powered base, shared with other powered machines)
- ctor(hintKey, maxTransfer, capacity): energyManager = EnergyManager(maxTransfer, capacity), then setReceiveOnly()
  (mode RECEIVE: the store takes RF from outside and other machines cannot pull it). ticksPerWorkCycle = 4.
  Hints: "powered.machine".
- Fields: WORK_TICK_INTERVAL = 5, workCounter, ticksPerWorkCycle, energyPerWorkCycle, speedMultiplier = 1.0,
  powerMultiplier = 1.0, noPowerTime.
- updateServerSide (runs on updateOnInterval(5), i.e. every 5 ticks), in order:
  1. disabled = isRedstoneActivated(); DISABLED_BY_REDSTONE error = disabled.
  2. If not disabled and hasWork():
     a. If workCounter < ticksPerWorkCycle: energyPerCycle = ceil(energyPerWorkCycle / ticksPerWorkCycle);
        consumed = store.consume (fails if stored < energyPerCycle). If consumed: NO_POWER cleared, workCounter++,
        noPowerTime = 0. Else noPowerTime++, and when noPowerTime > 4 NO_POWER error is set.
     b. If workCounter >= ticksPerWorkCycle and workCycle() returns true: workCounter = 0.
  Result: one work cycle = ticksPerWorkCycle intervals = 5 * ticksPerWorkCycle ticks (default 20 ticks). Energy per
  cycle is spread over those steps; the final step performs workCycle() in the same interval.
- hasWork() and workCycle() are abstract (the machine supplies them).
- applySpeedUpgrade(speedChange, powerChange): speedMultiplier += speedChange; powerMultiplier += powerChange;
  workCounter = 0.
- receiveEnergy(from, max, sim) -> store.receiveEnergy (RECEIVE mode accepts). canConnectEnergy -> store.canConnectEnergy (true).
- Not read: extractEnergy (delegates to the store, which refuses in RECEIVE mode), save/load NBT of the base.

### Engines: EnergyManager (shared rules for every engine and powered machine)

- Capacity and transfer written in this slice are the base numbers. Both are scaled by the mode's `energy.demand.modifier` (normal 1.5): 300000 / 450000 / 15000 / 150000 RF and 3000 RF a transfer in normal mode.

- setReceiveOnly(): mode = RECEIVE. canReceive() is true for RECEIVE and BOTH; canExtract is false in RECEIVE.
- consumeEnergyToDoWork(ticks, energy): perCycle = ceil(energy / ticks); fails if stored < perCycle; else subtracts it.
- sendEnergy(orientation, tile, amount, simulate): only if BlockUtil.isEnergyReceiverOrEngine(orientation.opposite, tile).
  extractable = store.extract(amount, simulate=true). If > 0: a tile implementing IEnergyReceiver gets
  receiveEnergy(opposite, extractable, simulate); a TileEngine gets its own manager's receiveEnergy(opposite, ...).
  Then store.extract(sent, simulate). Returns sent.
- sendEnergy(orientation, tile) = sendEnergy(orientation, tile, Integer.MAX_VALUE, false).
  canSendEnergy(orientation, tile) = sendEnergy(..., MAX, simulate=true) > 0.
- generateEnergy(n): store += n (clamped by the storage). drainEnergy(n): store -= n.

### Engines: TileEngine (engine base: Peat, Biogas, Clockwork, Electric)
- ctor(hintKey, maxHeat, maxEnergy): maxHeat set; energyManager = EnergyManager(2000, maxEnergy) receive-only, so the
  transfer limit is 2000 RF/t. Hints: "engine".
- Heat stage (TemperatureState.getState(heat, maxHeat)), with s = heat / maxHeat:
  s < 0.20 COOL; < 0.45 WARMED_UP; < 0.65 OPERATING_TEMPERATURE; < 0.85 RUNNING_HOT; < 1.0 OVERHEATING; else MELTING.
- Piston speed per stage (getPistonSpeed): COOL 0.03, WARMED_UP 0.04, OPERATING 0.05, RUNNING_HOT 0.06,
  OVERHEATING 0.07, MELTING 0.08, default 0.
- addHeat(i): heat += i, clamped to maxHeat. getHeatLevel = heat / maxHeat (double).
- updateServerSide, in this order:
  1. state = getTemperatureState(). If MELTING and heat > 0: forceCooldown = true. Else if forceCooldown and heat <= 0:
     forceCooldown = false. FORCED_COOLDOWN error = forceCooldown.
  2. enabledRedstone = isRedstoneActivated(); NO_REDSTONE error = not enabled.
  3. tile = neighbour at the facing offset (the engine's output face).
  4. newPiston = getPistonSpeed(); if changed, stored and a network update is sent.
  5. If stagePiston != 0 (a stroke is running): progress += pistonSpeedServer; sendEnergy(facing, tile) (RF pushed
     every stroke tick); if progress > 0.25 and stagePiston == 1: stagePiston = 2; else if progress >= 0.5:
     progress = 0, stagePiston = 0.
  6. Else if enabledRedstone and the facing tile is an energy receiver or engine: if canSendEnergy(facing, tile):
     stagePiston = 1, setActive(true), cantSendEnergyCountdown = 20. Else if active: countdown--; at <= 0 setActive(false).
  7. Else setActive(false).
  8. dissipateHeat(); generateHeat(); then burn() if mayBurn(), else store.drainEnergy(20).
- Abstract per subclass: dissipateHeat, generateHeat, mayBurn (base default not read; the Clockwork override is true),
  burn, isBurning, getGUINetworkData, sendGUINetworkData.
- Facing (rotation): rotateAfterPlacement(player, side): orientation = opposite of the side placed against. If the tile
  on that face is an energy receiver or engine, it becomes the facing; else the base rotation runs and rotate() picks
  the first of the next six directions (cyclic from the current facing) that holds a receiver or engine (facing kept
  if none). Right-click rotate(axis) calls rotate() and returns true. RF is pushed only out of the facing side.
- Sides that take: receiveEnergy from any side (canConnectEnergy true); the store is in RECEIVE mode, so no side can
  pull RF out. Sides that give: only the facing side, and only into an energy receiver or another engine.
- Fluids and items: none on the base; subclasses add them.
- Save (func_145841_b): energy store, "EngineHeat" (int heat), "EngineProgress" (float progress), "ForceCooldown" (bool).
- setActive(a) changes active and sends PacketActiveUpdate on the server only when it changes.

### Engines: Peat-fired Engine (TileEnginePeat, engine.copper)
- ctor: TileEngine("engine.copper", maxHeat 10000, maxEnergy 200000). ashForItem = 7500. Inventory 5 slots (InventoryEnginePeat).
- Slots (ContainerEnginePeat): 0 fuel input (SlotFiltered) at (44,46); 1 waste output (SlotOutput) at (98,35);
  2 at (98,53); 3 at (116,35); 4 at (116,53). Player inventory at (8,84).
- Fuel table (FuelManager.copperEngineFuel, PluginFactory 143-145):
  - peat: powerPerCycle 10 RF/t, burnDuration 5000 ticks.
  - bituminous peat: powerPerCycle 20 RF/t, burnDuration 6000 ticks.
  - Anything else: value 0 and duration 0 (not fuel).
- burn() each tick: currentOutput = 0.
  - If burnTime > 0: burnTime--; addAsh(1) (regardless of redstone). If redstone: currentOutput = fuel value of fuelItem
    (10 or 20), store += currentOutput. So RF/t is the table value, only while burning and redstone-on.
  - Else if redstone: fuelSlot = slot 0 if it holds a fuel, wasteSlot = first of slots 1..4 that is empty or holds ash
    under 64. If both exist: burnTime = totalBurnTime = burnDuration; if > 0: fuelItem = that item, one taken from slot 0.
    No free waste slot or no fuel: no burn starts.
- isBurning = mayBurn() and burnTime > 0.
- dissipateHeat: if heat <= 0 return 0. loss = 0; +1 if not burning; +1 if state is OVERHEATING or OPERATING_TEMPERATURE.
  heat -= loss.
- generateHeat: if burning: +1, and +1 more if store / maxStore > 0.5 (so 1 or 2 per tick). addHeat(that).
- addAsh(1): ashProduction += 1. When ashProduction >= 7500: put one ash (PluginCore ash) into the first free waste slot
  (empty: set; else count++) if one exists, then ashProduction = 0 and dumpStash(). If no free waste slot exists the
  ash is discarded but ashProduction still resets.
- dumpStash: moves one item into an adjacent pipe if one accepts it, else moves the stack into adjacent inventories.
- updateServerSide: super, then every 40 ticks dumpStash() and NO_FUEL = slot 0 has no fuel value.
- Gauge (GuiEnginePeat, drawn while isBurning): progress = burnTime * 12 / totalBurnTime (0 if total is 0). Draws
  drawTexturedModalRect(left + 45, top + 27 + 12 - progress, u 176, v 12 - progress, w 14, h progress + 2). This is a
  remaining-burn gauge: it shrinks from the top as the fuel burns out (a progress), not a store.
- Empty input: no burn, no RF, NO_FUEL error. Output full (all waste slots full with stacks): the next burn does not
  start; an ash that cannot be placed is lost. Store full: generateEnergy clamps (storage not read), burning continues and
  the RF is lost; heat still rises with the >50% rule.
- Save: "EngineFuelItem" (item registry name), "EngineFuelMeta", "EngineBurnTime", "EngineTotalTime", "AshProduction", plus the
  engine base save.

### Engines: Biogas Engine (TileEngineBiogas, engine.bronze)
- ctor: TileEngine("engine.bronze", maxHeat 10000, maxEnergy 300000). Inventory 1 slot (InventoryEngineBiogas), slot 0 at (143,40).
- Tanks (TankManager): fuelTank FilteredTank 10000 mB, accepts only bronzeEngineFuel fluids, mode DEFAULT (input and
  output); heatingTank FilteredTank 10000 mB, lava only, mode INPUT (accepts only from outside); burnTank StandardTank
  1000 mB, mode INTERNAL (no outside side). fill/canFill/drain/canDrain go through the TankManager by side.
- Fuel table (FuelManager.bronzeEngineFuel, PluginFactory 146-155): powerPerCycle RF/t, burnDuration ticks, dissipationMultiplier:
  - biomass: 50 RF/t, 2500 * setting("fuel.biomass.biogas") ticks (normal mode 0.75: 1875), 1.
  - water: 10 RF/t, 1000 ticks, 3.
  - milk: 10 RF/t, 10000 ticks, 3.
  - seed oil: 30 RF/t, 2500 ticks, 1.
  - honey: 20 RF/t, 2500 ticks, 1.
  - juice: 10 RF/t, 2500 ticks, 1.
- updateServerSide: super, then every 20 ticks: FluidHelper.drainContainers(tankManager). NO_HEAT = heat level <= 0.2 and
  heating tank empty. NO_FUEL = burnTank and fuelTank both empty.
- burn() each tick: currentOutput = 0. Runs only if redstone and (fuelTank >= 1000 mB or burnTank > 0). heatStage = heat / maxHeat.
  1. If heatStage > 0.25 and shutdown: shutdown(false). Else if shutdown and heatingTank has lava: addHeat(20) and drain 1 mB lava.
  2. If heatStage > 0.2: if burnTank has fluid: drained = burnTank.drain(1 mB); currentOutput = that fluid's powerPerCycle;
     store += currentOutput. Else: fuel = fuelTank.drain(1000 mB); burnTime = burnDuration of the fluid; fuel.amount = burnTime;
     burnTank.setCapacity(burnTime); burnTank.setFluid(fuel). So 1000 mB of fuel becomes burnDuration units of burn fluid.
  3. Else (heatStage <= 0.2): shutdown(true).
- isBurning = mayBurn() and burnTank has fluid.
- generateHeat (only if redstone and burnTank has fluid): heatStage >= 0.75: +3; > 0.24: +2; > 0.2: +1; else 0.
  heat += generate, NOT clamped to maxHeat (unlike addHeat; note the base addHeat clamp does not apply here).
- dissipateHeat: if heat <= 0 return 0. loss = 1; +1 if not burning; +1 if heatStage > 0.55. If fuelTank has fluid and it is in
  bronzeEngineFuel: loss *= dissipationMultiplier (water and milk 3, the rest 1). heat -= loss.
- Gauge (GuiEngineBiogas): temperature = getOperatingTemperatureScaled(16) = round(heat * 16 / (maxHeat * 0.2)), clamped to 16.
  If > 0: drawTexturedModalRect(left + 53, top + 47 + 16 - temperature, u 176, v 76 - temperature, w 4, h temperature).
  Grows up from the bottom; it is a heat gauge (a state, not a store). The fluid tanks are drawn by the base GUI (not read).
- Empty input: no fuel: NO_FUEL and no RF; heat dissipates with no generation. Output: none (no item output). Store full:
  generateEnergy clamps, burning continues.
- Save: "shutdown" (bool), tankManager (the three tanks), plus the engine base save.

### Engines: Clockwork Engine (TileEngineClockwork, no inventory, no GUI)
- ctor: TileEngine(null, maxHeat 300000, maxEnergy 10000). hintKey null. Store 10000 RF. getGui and getContainer return null.
- Constants: WIND_EXHAUSTION 0.05 (hunger), WIND_TENSION_BASE 0.5, WIND_DELAY 10 ticks, ENGINE_CLOCKWORK_HEAT_MAX 300000,
  ENGINE_CLOCKWORK_ENERGY_PER_CYCLE 2 (unused in code), ENGINE_CLOCKWORK_WIND_MAX 8.0 (declared; the code uses 8.5 for the cap
  and 8.05 for the hurt check).
- Winding: a right-click by a real player who is not sneaking, with an empty hand or with any item that does not fill or drain a tank.
  - If tension <= 0: tension = 0.5. Else if tension >= 8.5: no-op (return). Else tension += (8.5 - tension) / 8.5 * 0.5.
  - player hunger exhaustion += 0.05.
  - If tension > 8.05 (after the increase): player takes 6.0 damage (3 hearts) from damageSourceEngineClockwork "engine.clockwork".
  - tension = min(tension, 8.5). delay = 10 ticks. Network update.
- burn() each tick: heat = (int)(tension * 10000). If delay > 0: delay--. Else if isBurning (tension > 0): if tension > 0.01:
  tension *= 0.9995; else tension = 0. store += 2 * (int)tension. So RF/t = 2 * floor(tension): 16 RF/t at full wind (8.0 to 8.5),
  0 below 0.5. Full wind (8.5) runs down to 0.01 in about 13,500 ticks (~11 min); half-life about 1,390 ticks.
- isBurning = tension > 0. mayBurn = true. isRedstoneActivated = true (no redstone control).
- dissipateHeat = 0; generateHeat = 0 (heat is set from tension, not generated).
- getTemperatureState: state = getState((int)heat / 10000, 8.0); MELTING is reported as OVERHEATING, so forceCooldown never sets.
  Stage thresholds therefore run on tension / 8.
- getPistonSpeed: 0 while delay > 0; else round(tension / 8 * 0.08, 2 decimals). Max 0.08 at tension 8.
- Empty input: none; an unwound engine (tension 0) makes no RF and has no fuel error (no NO_FUEL code).
- Save: "Wound" (float tension) plus the engine base save. delay is not saved.

### Engines: Electrical Engine (TileEngineElectric, engine.tin)
- ctor: TileEngine("engine.tin", maxHeat 3000, maxEnergy 100000). Inventory 1 slot (InventoryEngineElectric, battery, slot 0 at (84,53)).
  Sockets: InventoryAdapter(1, "sockets") holds one electric circuit chip. If IC2 is present: ic2EnergySink = BasicSink(this,
  euStorage = 10 EU, tier 3). Without IC2 the sink is null and the engine does nothing (NO_ENERGY_NET).
- EuConfig defaults: euForCycle = 5 (EU drawn per burning tick), rfPerCycle = 20 (RF produced per burning tick), euStorage = 10 (EU sink capacity).
- Conversion: EU -> RF only. burn() each tick: currentOutput = 0. If redstone and sink.useEnergy(5 EU): currentOutput = 20 RF;
  store += 20. So 20 RF per 5 EU, 4 RF per EU. If the sink has less than 5 EU, nothing. No RF -> EU path exists in the Java.
- isBurning = mayBurn() and sink != null and sink.canUseEnergy(euForCycle).
- updateServerSide: if the sink is null: NO_ENERGY_NET and stop. Else: sink tick, then super (heat, piston, burn). If not
  forceCooldown: if slot 0 has an item, replenishFromBattery(0): if redstone, sink.discharge(slot 0, euForCycle * 3 = 15 EU).
  Every 80 ticks: NO_FUEL = not sink.canUseEnergy(euForCycle).
- dissipateHeat: if heat <= 0 return 0. loss = 0; +1 if not burning or redstone off; +1 if state is OVERHEATING or
  OPERATING_TEMPERATURE. heat -= loss.
- generateHeat: if redstone and burning: gain 1, and +1 more if store / maxStore > 0.5. addHeat(gain) (clamped to 3000).
- Circuits (changeEnergyConfig(eu, rf, storage)): euForCycle += eu; rfPerCycle += rf; euStorage += storage; sink.setCapacity(euStorage).
- Gauge (GuiEngineElectric): storageHeight = getStorageScaled(46) = min(46, (int)(sinkStored * 46) / sinkCapacity). Storage
  max = getStorageScaled(100). rated = EnumTankLevel.rateTankLevel(storageMax). drawHealthMeter(left + 74, top + 25, storageHeight, rated):
  u = 176 + rated.getLevelScaled(16), v = 46 - height, w 4, h = height, drawn from the bottom of a 46 px column. It is an EU
  store gauge (a store). The rating and getLevelScaled are not read.
- Empty input: no EU -> no burn, no RF, NO_FUEL (checked every 80 ticks). Output: none. Store full: generateEnergy clamps
  and the EU is still used, so the RF is lost; burning continues.
- Sides: EU in from any side via the sink (IC2 sink, side rules not read); RF out only from the facing side (base rule).
- Save: the sink's NBT (if IC2), the socket inventory, plus the engine base save. EuConfig is not saved: on load the socket
  circuit's onLoad re-applies its change.

### Engines: Bio Generator (TileGenerator, generator, BlockEngineType GENERATOR)
- ctor: resourceTank FilteredTank 10000 mB accepting only generatorFuel fluids (ethanol, biomass). Inventory 1 slot (slot 0 at (22,38), the
  container). If IC2 is present: ic2EnergySource = BasicSource(this, 30000 EU, tier 1). No RF at all.
- Fuel table (FuelManager.generatorFuel, PluginFluids 117-122): GeneratorFuel(fuelConsumed, eu per tick, rate ticks per mB):
  - ethanol: fuelConsumed 1 mB, eu = (int)(32 * setting("fuel.ethanol.generator")) EU/t (normal mode 0.75: 24), rate 4 (1 mB per 4 ticks).
  - biomass: fuelConsumed 1 mB, eu = (int)(8 * setting("fuel.biomass.generator")) EU/t (normal mode 0.75: 6), rate 1 (1 mB per tick).
  - The settings multipliers are not read.
- updateServerSide: every 20 ticks drainContainers. If the source is null: NO_ENERGY_NET and stop. Else: source tick; if the tank has
  fluid: fuel = generatorFuel[fluid]; if tank.canDrain(fuelConsumed) and source.freeCapacity >= fuel.eu: source.addEnergy(fuel.eu);
  tickCount++; if tickCount >= rate: tickCount = 0 and drain fuelConsumed.amount (1 mB). NO_FUEL = tank empty (checked every tick).
- isWorking = tank has fluid.
- Gauge (GuiGenerator): progress = getStoredScaled(49) = (int)(sourceStored * 49) / 30000. If > 0: drawTexturedModalRect(left + 108,
  top + 38, u 176, v 91, w progress, h 18). Grows left to right; it is an EU store gauge. The fluid bar is drawn by the base GUI (not read).
- Sides: EU out through the BasicSource (side rules not read); fluid in from outside through the tank (input only).
- Empty input: no fluid: no EU, NO_FUEL. Store full (free capacity below eu per tick): output stops, nothing is drained.
- Save: the source NBT (if IC2) and tankManager.

### Engines: Engine circuits (energy/circuits)
- CircuitElectricChange (base): fields euChange = 7, rfChange = 20. configureChange(eu, rf) sets them. isCircuitable(tile) is
  true only for TileEngineElectric. onInsertion(slot, tile): engine.changeEnergyConfig(euChange, rfChange, 2 * euChange).
  onLoad -> onInsertion. onRemoval: the negated change. onTick: nothing.
- Four Electric circuits, registered in PluginIC2 (158-161), all with circuit uid and limit set by setLimit (Circuit base not read):
  - electric.choke.1 = CircuitElectricChoke: eu -2, rf -10, limit 1.
  - electric.efficiency.1 = CircuitElectricEfficiency: eu -1, rf 0, limit 1.
  - electric.boost.1 = CircuitElectricBoost(limit 2, eu +7, rf +20).
  - electric.boost.2 = CircuitElectricBoost(limit 2, eu +15, rf +40).
- Effect on the Electrical Engine (base 5 EU, 20 RF, storage 10): boost.1 -> 12 EU, 40 RF/t, storage 24;
  boost.2 -> 20 EU, 60 RF/t, storage 40; choke -> 3 EU, 10 RF/t, storage 6; efficiency -> 4 EU, 20 RF/t, storage 8.
- Only the Electrical Engine accepts them. Which item carries each circuit in the socket (ChipsetManager) is not read.

### Engines: Fuel items (peat, bituminous peat)
- peat: fuel for the Peat-fired Engine (10 RF/t for 5000 ticks). bituminous_peat: 20 RF/t for 6000 ticks.
  Registered in PluginCore/coreItems (the Peat block and Bog are the trees slice).

### Engines: Open reads (not read by this slice)
- TileBase tick and redstone helper, mayBurn in TileEngine (64-66), EnergyStorage clamp, BasicSink/BasicSource
  IC2 side rules, TankManager/FluidHelper, GuiForustryTitled size and base fluid bars, EnumTankLevel,
  the Circuit base class and setLimit, ChipsetManager lookup, the settings in ForustryAPI.activeMode, save/load of TilePowered.
