# InrustrialCraft 2: machines (part 2)

Source: `assets/decompiled/IC2` (paths are under `ic2\`). Coordinates are GUI pixels, `[x, y]` = slot top-left. Unread or unclear parts say UNCLEAR.

### Electric storage blocks (section 1)

**ContainerElectricBlock** (`core/block/wiring/ContainerElectricBlock.java:11-66`).
- Slot 0 `SlotCharge` (tier) at [56, 17]. Slot 1 `SlotDischarge` (tier) at [56, 53].
- Player inventory 3x9 at x = 8 + k*18, y = 84 + i*18; hotbar at y 142.
- `guiInventorySize()` = 2. `getInput()` = 0.
- Sync: `energy` is sent as two halves (id 0 = low 16 bits, id 1 = high 16 bits), only when it changed.

**GuiElectricBlock** (`core/block/wiring/GuiElectricBlock.java:21-60`), sprite `/ic2/sprites/GUIElectricBlock.png`.
- Redstone mode button: `GuiIconButton` id 0 at (guiLeft + 152, guiTop + 4), 20 x 20, icon item `up.aC` (redstone). Click sends client tile event 0 to the tile. Effect of event 0: UNCLEAR (the tile's handler is not in the decompile).
- Title: `getNameByTier()` centred at y 6, colour 4210752.
- Label "inventory" at [8, ySize - 94].
- Label `container.electricBlock.level` at (79, 25).
- Energy: `" " + min(energy, maxStorage)` at (110, 35); `"/" + maxStorage` at (110, 45).
- Output: `container.electricBlock.output` with the tile's output, at (85, 60).
- Gauge: when energy > 0, draw texture (176, 14) at (79, 34), size `int(24 * getChargeLevel()) + 1` x 16.

**TileEntityElectricBlock** (`core/block/wiring/TileEntityElectricBlock.java:22`). The decompile holds only the class line. Its methods (`getNameByTier` line 49, `wrenchCanSetFacing` line 240) have no body. Charge, tick, energy and redstone logic: UNCLEAR.
- Concrete blocks `TileEntityElectricBatBox`, `TileEntityElectricMFE`, `TileEntityElectricMFSU` (`core/block/wiring/*.java:3-12`) only set the ctor and `b()`. Their tier and buffer numbers: UNCLEAR (in the ctor, not read).
- Wrench drop rate: not overridden in the stub, so it inherits `TileEntityBlock` 1.0. Charge kept when mined: UNCLEAR (`getWrenchDrop` is not in the decompile).

**TileEntityTransformer** (`core/block/wiring/TileEntityTransformer.java`): wrench sets facing only when `getFacing() != side` (151-153). `setFacing` (156-165) and tick (63-79) not read. Drop rate: inherits 1.0. Subclasses HV, MV, LV (`TileEntityTransformerHV/MV/LV.java:3-7`) only set the ctor.

### Generators: containers and GUIs (section 2)

**ContainerBaseGenerator** (`core/block/generator/container/ContainerBaseGenerator.java:12-75`).
- Slot 0 `SlotCharge` (tier) at [65, 17]. Slot 1 (fuel, the tile's own slot 1) at [65, 53].
- `guiInventorySize()` = 2. `getInput()` = 1.
- Sync: `storage` (short, id 0); `fuel` as two halves (id 1 low, id 2 high).

**ContainerWaterGenerator** (`...container/ContainerWaterGenerator.java:12-26`) and **ContainerWindGenerator** (`...ContainerWindGenerator.java:12-25`): same field set as the base. Slot positions: UNCLEAR (ctor not read).

**ContainerSolarGenerator** (`...ContainerSolarGenerator.java:12-25`).
- One `SlotCharge` (tier) at [80, 26]. No fuel slot. `guiInventorySize()` = 1. `getInput()` = 0.
- Sync: `sunIsVisible` (id 0).

**ContainerNuclearReactor** (`...ContainerNuclearReactor.java:13-41`).
- `size = tile.getReactorSize()`. Reactor slots start at x = 89 - 9*size, y = 18, in a 9-wide grid: only the first `size` columns of each row of 9 get a slot, for 54 indices.
- Player inventory at y 140 + i*18; hotbar at y 198.
- Sync: `output` (short), `heat` (int). The output and heat text: UNCLEAR (`b()` not read).
- GUI: background `/ic2/sprites/GUI6by{size}.png`, full size, no gauges (`GuiNuclearReactor.java:29-36`).

**GuiGenerator** (`...gui/GuiGenerator.java:26-40`), `GUIGenerator.png`.
- Fuel gauge if fuel > 0: h = `gaugeFuelScaled(12)`; texture (176, 12 - h), size 14 x (h + 2), at (66, 36 + 12 - h).
- Storage bar: texture (176, 14), size `gaugeStorageScaled(24)` x 17, at (94, 35).

**GuiGeoGenerator** (`...gui/GuiGeoGenerator.java:26-42`), `GUIGeoGenerator.png`.
- Fuel gauge if fuel > 0: h = `gaugeFuelScaled(14)`; texture (176, 14 - h), size 14 x h, at (66, 36 + 14 - h).
- Storage bar if storage > 0: texture (177, 19), size `gaugeStorageScaled(22)` x 6, at (89, 39).

**GuiWaterGenerator** (`...gui/GuiWaterGenerator.java:26-37`), `GUIWaterGenerator.png`.
- Fuel gauge if fuel > 0: h = `gaugeFuelScaled(14)`; texture (176, 14 - h), size 14 x h, at (80, 36 + 14 - h). No storage bar drawn.

**GuiWindGenerator** (`...gui/GuiWindGenerator.java:26-39`), `GUIWindGenerator.png`.
- Fuel gauge, always drawn: h = `gaugeFuelScaled(14)`; texture (176, 14 - h), size 14 x h, at (80, 45 + 14 - h).
- Overheat, if > 0: o = `getOverheatScaled(14)`; texture (176, 28 - o), size 14 x o, at (80, 45 + 14 - o).

**GuiSolarGenerator** (`...gui/GuiSolarGenerator.java:26-36`), `GUISolarGenerator.png`: when `sunIsVisible`, draw texture (176, 0) 14 x 14 at (80, 45).

**TileEntityBaseGenerator tick** (`...tileentity/TileEntityBaseGenerator.java:88-135`), in order:
1. If `needsFuel()`, `gainFuel()`.
2. `newActive = gainEnergy()`: if `isConverting()`, storage += production, fuel--. Returns true.
3. Clamp storage to maxStorage.
4. If storage > 0: if slot 0 is an IElectricItem, `ElectricItem.charge(stack, storage, tier 1)` and subtract what it used.
5. `output = min(production, storage)`; send with `sendEnergy` (an energy-source event); storage += sent - output.
6. Inventory update if needed. Active flag: direct, or with `delayActiveUpdate()` a 256-tick activity meter.
- `getMaxEnergyOutput()` = production (174-176). Wrench drop rate 0.9 (see the wrench table).

**Subclass numbers (not in the rule list):** Solar `gainEnergy` (`TileEntitySolarGenerator.java:32-47`), Water `gainFuel` (`TileEntityWaterGenerator.java:38-87`, the water and micro-storage counts), Wind `gainEnergy` (`TileEntityWindGenerator.java:50-93`), Geo `gainFuel` (`TileEntityGeoGenerator.java:30-67`, lava 24000 max at line 18): all UNCLEAR in this part, not read.

### Wrench table (section 3)

Source: `ic2/api/IWrenchable.java`, `ic2/core/item/tool/ItemToolWrench.java`. "inherits" means the value comes from the parent class.

| Class (file under `core/block/`) | wrenchCanSetFacing | wrenchCanRemove | getWrenchDropRate |
|---|---|---|---|
| `TileEntityBlock` (`TileEntityBlock.java`) | false (146-148) | true (161-163) | 1.0 (166-168) |
| `TileEntityBaseGenerator` and all generator subclasses (solar, water, wind, geo) | inherits false | inherits true | 0.9 (214-216) |
| `TileEntityNuclearReactor` (`generator/tileentity`) | inherits | inherits | 0.8 (380-382) |
| `TileEntityReactorChamber` (`generator/tileentity`) | false (57-59) | true (71-73) | 0.8 (76-78) |
| `TileEntityInduction` (`machine/tileentity`) | inherits | inherits | 0.8 (215-217) |
| `TileEntityCanner` | inherits | inherits | 0.85 (361-363) |
| `TileEntityCompressor` | inherits | inherits | 0.85 (134-136) |
| `TileEntityExtractor` | inherits | inherits | 0.85 (53-55) |
| `TileEntityMacerator` | inherits | inherits | 0.85 (63-65) |
| `TileEntityRecycler` | inherits | inherits | 0.85 (81-83) |
| `TileEntityMatter` | inherits | inherits | 0.7 (262-264) |
| `TileEntityCable` (`wiring/`) | false (213-215) | false (218-220) | 0.0 (484-486) |
| `TileEntityTransformer` (`wiring/`) | `getFacing() != side` (151-153) | inherits true | inherits 1.0 |
| `TileEntityElectricBlock` (`wiring/`) | declared line 240, body UNCLEAR | UNCLEAR | inherits 1.0 |
| `TileEntityPersonalChest` (`personal/`) | inherits false | canAccess AND empty chest (116-129; message "Can't wrench non-empty safe") | inherits |
| `TileEntityTradeOMat` (`personal/`) | inherits | canAccess (155-157) | inherits |
| `TileEntityEnergyOMat` (`personal/`) | UNCLEAR (javap: not read) | canAccess (javap) | inherits |

**Wrench mechanics** (`ItemToolWrench.java:59, 72, 99-125`).
- Facing: `wrenchCanSetFacing(player, side)` must be true.
- Remove: `canTakeDamage(stack, 10)` and `wrenchCanRemove(player)`.
- If drop rate < 1.0 and `overrideWrenchSuccessRate(stack)` (body UNCLEAR): costs 200 damage points, or stops with "Not enough energy for lossless wrench operation". The block always drops its item.
- Otherwise: the block drops its item if `world.nextFloat() <= dropRate`, and the wrench takes 10 damage.
- When the block item drops, `getWrenchDrop(player)` replaces the first natural drop. The block is then set to air.

### Machines (section 4)

**ContainerMiner** (`machine/ContainerMiner.java:16-32`) and the miner's slots.
- Slot 0 `SlotDischarge` (tier) at [81, 59].
- Slot 1 `SlotCustom` accepts `ItemScanner` at [117, 22].
- Slot 2 `SlotCustom` accepts block items (`amq.class`) at [81, 22]. Pipe check: `canOperate` (below).
- Slot 3 `SlotCustom` accepts `ItemElectricToolDrill` and `ItemElectricToolDDrill` at [45, 22].

**TileEntityMiner tick** (`machine/tileentity/TileEntityMiner.java:36-80`), in order:
1. `wasOperating = isOperating()`.
2. If operating: energy--. If slot 1 is a scanner, `ElectricItem.charge(slot1, energy, tier 2)` from the energy. If slot 3 is an electric drill or DDrill, `ElectricItem.charge(slot3, energy, tier 1)`.
3. If energy <= maxEnergy: `provideEnergy()` from slot 0.
4. If wasOperating: `mine()`. Else if slot 3 is empty and energy >= 2 and `canWithdraw()`: target y = -1, miningTicker++, energy -= 2; every 20 ticks `withdrawPipe()`. Else if `isStuck()`: miningTicker = 0.
5. `setActive(isOperating())`. A changed state or `needsInvUpdate` calls `d()`.

**canOperate** (`TileEntityMiner.java:339-347`): needs slot 2 = `Ic2Items.miningPipe` and slot 3 = `miningDrill` or `diamondDrill`, and not stuck. Electric drills are not accepted here (see surprising rules).

**mine()** (`TileEntityMiner.java:110-158`): no target, then `aquireTarget()`. If the target is not reachable, move it one block toward the column (x first if |dx| > |dz|). If `canMine`: miningTicker++, energy--. With a diamond drill: miningTicker += 3 and energy -= 14 more per tick. At miningTicker >= 200, `mineBlock()`. If not minable: stuckOn = block name, miningTicker = -1.

**mineBlock()** (`TileEntityMiner.java:160-206`): electric drill charge use 50 EU, DDrill 80 EU (`ElectricItem.use`). Drops are distributed with the drill's fortune level. Liquids (ids D/E/F/G) are handled by `usePump`. The block becomes air. energy -= 2 * (miner y - target y). At the column head: place a pipe (energy -10) and remove one pipe from slot 2. Then `updateMineTip` and target y = -1.

**canMine** (357-409) and `aquireTarget` (284-306): UNCLEAR (not read).

**ContainerPump** (`machine/ContainerPump.java:14-28`): slot 0 `SlotCustom` accepts `Ic2Items.cell` at [62, 17]. Slot 1 `SlotDischarge` (tier) at [62, 53].

**TileEntityPump tick** (`machine/tileentity/TileEntityPump.java:35-58`): if energy > 0 and not ready: energy--, pumpCharge++ (charge up). If energy <= maxEnergy: `provideEnergy()`. If ready: `pump()`. Active flag toggles when ready and energy > 0.

**pump()** (`TileEntityPump.java:70-108`): needs `canHarvest()`. If there is no water or lava below (y - 1): if slot 0 is `up.aw.cj` (empty-bucket check), fill a bucket through `FillBucketEvent`; on success the bucket goes out with `distributeDrop`, slot 0 count-- and pumpCharge = 0. Otherwise the liquid below is removed (`D` -> `E`, `F` -> `G`, the flowing-to-still map) and `pumpThis(id)` (120-165, not read).

**TileEntityMagnetizer** (`machine/tileentity/TileEntityMagnetizer.java`): fields `energy` 0, `maxEnergy` 100, `maxInput` 32 (13-16).
- `injectEnergy` (113-126): amount > 32 explodes the machine (`IC2.explodeMachineAt`) and returns 0. The buffer tops out at maxEnergy + maxInput - 1 and returns the excess.
- Tick (55-95): `ticker` counts down. Every tick, iron fences (`Ic2Items.ironFence`) in the column up to 20 blocks above and below the machine get their meta raised to 15, each step costing `need` EU. If nothing changed, `ticker = 10`.

**TileEntityTeleporter** (`machine/tileentity/TileEntityTeleporter.java`).
- Tick (49-92): needs redstone power at the block (`k.B`) and `targetSet`. The target chunk is force-loaded (`world.z = true`) and must hold `Ic2Items.teleporter` with the same meta at the target. Otherwise `targetSet = false` and the block goes inactive. Teleports the closest entity without a rider in the box (x-1..x+2, y..y+3, z-1..z+2). Blue particles while active.
- `getWeightOf(entity)` (187-230): player 1000, plus 100 * stack ratio for each inventory and armour stack when `IC2.enableTeleporterInventory`. Entity class `qg` 2500, `pp` 10000, `mi` 500; the three animal-type classes `ox`, `py`, `pv` 100; other living entities 100 each via the inventory loop; item entities 100 * amount / max.
- `consumeEnergy(energy)` (136-169): spreads the cost over adjacent `IEnergyStorage` blocks that accept `isTeleporterCompatible` and hold stored energy, draining evenly.
- Cost formula and `teleport(user)` (104-127), `getAvailableEnergy` (171-185): UNCLEAR (not read).

**TileEntityTesla** (`machine/tileentity/TileEntityTesla.java`): maxEnergy 10000, maxInput 128 (17-18). `getCost()` = 400 (93-95). Tick (57-68): when `redstoned()`, and energy >= 400: damage = energy / 400, energy-- each tick, and every 32 ticks `shock(damage)` (70-87, not read); if it hits, energy = 0.

**TileEntityTerra** (`machine/tileentity/TileEntityTerra.java:28-72`) and the blueprint item (`core/item/tfbp/ItemTFBP.java:13-21`).
- Right-clicking a blueprint onto a Terra inserts it into slot 0 (`insertBlueprint`, 112-115).
- Tick, when slot 0 is an `ITerraformingBP` and energy >= `getConsume()`:
  - Previous success (`lastY > -1`): range = `getRange()/10`, centred on the last x/z.
  - Else: `failedAttempts` capped at 4; range = `getRange() * (failedAttempts + 1) / 5`, centred on the Terra.
  - `terraform(world, x, z, y)`. Success: energy -= consume; failedAttempts = 0; last = that position. Failure: energy -= consume/10; failedAttempts++; lastY = -1.
- Active while working; goes inactive after 30 idle ticks.

| Blueprint class (`core/item/tfbp/`) | getConsume (EU) | getRange | Effect (`terraform`) |
|---|---|---|---|
| `ItemTFBPChilling` | 2000 | 50 | Turns ground to snow where surrounded by snow (21-51, 53-77) |
| `ItemTFBPCultivation` | 4000 | 40 | Grows plants from the `plantIDs` list (54-69, 71-89); its `a(...)` right-click override (31-41): UNCLEAR |
| `ItemTFBPDesertification` | 2500 | 40 | Removes plants, makes desert (22-52, 54-62) |
| `ItemTFBPFlatification` | 4000 | 40 | Removes blocks listed in `removeIDs` (56-77, 79-87) |
| `ItemTFBPIrrigation` | 3000 | 60 | Spreads grass and creates leaves (23-71, 73-95) |
| `ItemTFBPMushroom` | 8000 | 25 | Grows mushrooms with a dependency block (21-24, 26-120) |
