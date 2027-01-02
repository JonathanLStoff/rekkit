# Thermal Expansion machines (4.1.5-248, with 1.4.7 fallbacks)

Sources: `assets/decompiled/ThermalExpansion-[1.7.10]4.1.5-248` (newer; wins) and `assets/decompiled/thermalexpansion` (older). Class paths are relative to `cofh\thermalexpansion\` unless shown.

## Shared machine base (block/machine)

- One block, `BlockMachine`, metadata = `BlockMachine.Types` ordinal. Names (`BlockMachine#NAMES`): furnace 0, pulverizer 1, sawmill 2, smelter 3, crucible 4, transposer 5, precipitator 6, extruder 7, accumulator 8, assembler 9, charger 10, insolator 11. Block registration id: not read (UNSURE).
- Tier comes from the item's NBT (`ItemBlockMachine#getLevel`, names basic, hardened, reinforced, resonant). Level 0-3.
- Per-level tables (`TileMachineBase`, index = level 0..3):
  - augment slots `AUGMENT_COUNT`: 3, 4, 5, 6
  - energy capacity factor `ENERGY_CAPACITY`: 2, 3, 4, 5 (applied as maxEnergy * factor / 2, `onLevelChange`)
  - max transfer factor `ENERGY_TRANSFER`: 3, 6, 12, 24 (energy max transfer = maxPower * factor)
  - auto transfer per tick-check `AUTO_TRANSFER`: 8, 16, 32, 64 items
  - fluid capacity `FLUID_CAPACITY`: 1, 2, 4, 8 (buckets-ish, tank machines only)
- `RATE` = 500 (constant, use not read).
- Light (`TileMachineBase.lightValue`, by type): furnace 14, pulverizer 0, sawmill 0, smelter 15, crucible 15, transposer 1, precipitator 0, extruder 14, accumulator 0, assembler 0, charger 7, insolator 15.
- Base power `BasePower` config per machine (clamped 10..500): furnace 20, pulverizer 40, sawmill 20, smelter 40, transposer 40, precipitator 20, insolator 20, assembler 20. Each machine's `initialize` calls `TileMachineBase.defaultEnergyConfig[type].setParamsPower(P)` (`TileFurnace#initialize` line 37, same pattern in the others).
  - `EnergyConfig#setParamsPower(P)` (`TileTEBase.java` 200-202) = `setParams(P/4, P, P*1200)`. `EnergyConfig#setParams(min, max, maxE)` (190-198): maxPowerLevel = maxE*8/10; energyRamp = maxPowerLevel/max (0 if max is 0); minPowerLevel = min*energyRamp.
  - Result for P > 0: minPower = P/4 (integer division), maxPower = P, maxEnergy = 1200P, maxPowerLevel = 960P, energyRamp = 960, minPowerLevel = 960 * (P/4). `setParamsPower(0)` (accumulator, extruder, `TileAccumulator#initialize` 45, `TileExtruder#initialize` 76): everything 0.
  - Tier change: `TileMachineBase#onLevelChange` (190-196) sets maxEnergy = maxEnergy * ENERGY_CAPACITY[level] / 2 and calls `setParams` again, so energyRamp changes with tier: maxEnergy(level) = 600 * P * F, energyRamp = 480 * F, minPowerLevel = (P/4) * 480F, maxPowerLevel = 480F * P (= 0.8 * maxEnergy), F = ENERGY_CAPACITY[level] (2, 3, 4, 5). Max transfer = P * ENERGY_TRANSFER[level] (`onLevelChange` 195).
  - Table (level 0, F = 2; the energy and power numbers at BasePower P):

| Machine (`TileX#initialize`) | P | minPower | maxPower | maxEnergy | maxPowerLevel | minPowerLevel | energyRamp |
|---|---|---|---|---|---|---|---|
| furnace, sawmill | 20 | 5 | 20 | 24000 | 19200 | 4800 | 960 |
| pulverizer, smelter, transposer | 40 | 10 | 40 | 48000 | 38400 | 9600 | 960 |
| precipitator, insolator, assembler | 20 | 5 | 20 | 24000 | 19200 | 4800 | 960 |
| accumulator, extruder | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| charger (`TileCharger#initialize`: `setParams(1, P, max(400000, P*50))`) | 8000 | 1 | 8000 | 400000 | 320000 | 40 | 40 |
| crucible (`TileCrucible#initialize`, per the earlier read: min P/10, maxE max(400000, P*1000)) | 400 | 40 | 400 | 400000 | 320000 | 32000 | 800 |

  - Per tier for the P = 20 machines (maxE, energyRamp, minPowerLevel, maxTransfer = 20 * ENERGY_TRANSFER): level 0 24000, 960, 4800, 60; level 1 36000, 1440, 7200, 120; level 2 48000, 1920, 9600, 240; level 3 60000, 2400, 12000, 480. Use 600*P*F, 480F, (P/4)*480F, P*ENERGY_TRANSFER for other P.
- Config keys: `Security.Machine.<Name>.Securable` (default true), `Machine.<Name>.Sound.Enable` (client, default true).

### Tick and energy (`TileMachineBase#func_145845_h`, `calcEnergy`)
- Idle: every timeCheck runs transferOutput then transferInput; every timeCheckEighth, if `canStart()`, `processStart()`, spends calcEnergy once and sets active.
- Active: each tick, if processRem > 0, spends calcEnergy and reduces processRem by calcEnergy * processMod. When `canFinish()`: `processFinish()`, then `transferOutput()`, `transferInput()`, spends leftover processRem, and restarts if redstone allows and `canStart()`, else goes idle.
- `calcEnergy`: 0 if idle; maxPower if stored > maxPowerLevel; minPower if stored < minPowerLevel; else stored / energyRamp per tick.
- Energy storage capacity = energyConfig.maxEnergy; max receive/extract = maxPower * ENERGY_TRANSFER[level].
- Energy per tick for a process = recipe energy * energyMod / processMod is the check made in `canStart` (furnace).
- `getScaledSpeed` (GUI flame): 0 when idle, else clip(stored/energyRamp, minPower, maxPower) scaled.

### Augments (`TileMachineBase#installAugment`, all types)
- Machine secondary (chance): needs level >= augment tier; reduces `secondaryChance` (starts 100) by `TEAugments.MACHINE_SECONDARY_MOD[tier]`. Duplicate tiers and chains are refused (`hasDuplicateAugment`, `hasAugmentChain`).
- Machine speed: processMod = max(processMod, `MACHINE_SPEED_PROCESS_MOD[tier]`) (`TileMachineBase#installAugment` 338); energyMod = max(energyMod, `MACHINE_SPEED_ENERGY_MOD[tier]`). Tables (`TEAugments` 22-26, static fields): MACHINE_SPEED_PROCESS_MOD {1, 2, 4, 8}; MACHINE_SPEED_ENERGY_MOD {1, 3, 8, 20}; MACHINE_SECONDARY_MOD {0, 10, 15, 20} (tooltips {0, 11, 33, 81}); ENERGY_STORAGE_MOD {1, 2, 4, 8}. Tier index = augment tier 0..3.
- Energy storage: capacity = max(current, maxEnergy * `ENERGY_STORAGE_MOD[tier]`) (`TileMachineBase#installAugment` 357).
- Machine null (`MACHINE_NULL`): sets `augmentSecondaryNull`, which skips the secondary output space check (smelter `canStart`).
- General auto output / auto input / reconfig sides / redstone control: each sets a boolean (`augmentAutoOutput`, `augmentAutoInput`, `augmentReconfigSides`, `augmentRedstoneControl`).
- Default augments in a new machine (`BlockMachine#initialize`, when config defaults are true): slot 0 general auto output, slot 1 general redstone control, slot 2 general reconfig sides (the first three; higher levels add more slots).
- Machine recipe shape (`BlockMachine#postInit`, 12 types): rows `" X "`, `"YCY"`, `"IPI"`; C = `thermalexpansion:machineFrame`; I = `machineInvar` for smelter and crucible, `machineCopper` for the others; P = `powerCoilGold` (extruder and accumulator use `pneumaticServo`); X and Y vary per type (in that method).
- Assembled at BlockMachine#postInit; exact X/Y per type is in that method (lines 285-439) and was not copied here.

### Sides (`TileAugmentable`, `TileMachineBase`; `SideConfig` fields)
- Each machine has `numConfig` side states. `sideCache[side]` is the state for each of the 6 sides (side index order is Forge ForgeDirection: down, up, north, south, west, east; not verified in the code read).
- Each state maps to a `slotGroups[state]` list of inventory slots that the side reaches, plus `allowInsertionSide[state]` and `allowExtractionSide[state]`. `allowInsertionSlot[slot]` and `allowExtractionSlot[slot]` gate each slot. Slots in these arrays are the machine's own indices.
- `sideTex[state]` is the index into the icon set `TEProps.textureSelection` (`TEProps` 30: "Config_"; `ThermalExpansion` 303 switches it to "Config_CB_" for colourblind play). The face sprite is `IconRegistry.getIcon(textureSelection, sideTex[state])`, the same call as `TileDeviceBase` 96. The colours are in the PNG, not the Java: UNSURE what each sprite looks like. Example: furnace `sideTex` {0, 1, 4, 7} means state 0 none uses index 0, state 1 input index 1, state 2 output index 4, state 3 both index 7 (from the earlier read of `TileFurnace#initialize`; the same `sideTex` line in each machine's `initialize`).
- `defaultSides[side]` sets each side's state for a new machine (`TileMachineBase(Types)` calls `setDefaultSides`).
- Cycling: `decrSide`, `incrSide`, `setSide`, `resetSides` (TileAugmentable), used by the reconfig tool and GUI tabs.

### Faces (`TileMachineBase#getTexture`, `BlockMachine` icons)
- Pass 0 (world): side 0 (bottom) `machineBottom`; side 1 (top) `machineTop`; the facing side: `machineFace[type]` when idle, `machineActive[type]` when active; all other sides `machineSide`.
- Pass 1 (GUI or item side config view): side texture from `sideTex[sideCache[side]]`; `machineSide` if side is out of range.
- Facing: `setFacing(0..5)`; sides 0 and 1 are refused unless `allowYAxisFacing()` is true.
- Redstone control (`TileRSControl` 40-42, 27-34 for the signal): `redstoneControlOrDisable()` = `rsMode.isDisabled() || isPowered == rsMode.getState()`. Modes (`IRedstoneControl.ControlMode`, CoFHLib `IRedstoneControl.java` 8-41): DISABLED (ignores redstone, machine always runs), HIGH (runs while powered), LOW (runs while unpowered). The GUI steps `stepForward` (35-37): DISABLED → LOW → HIGH → DISABLED. Block placement (`BlockMachine#func_149689_a`) not read (UNSURE).

## Furnace (type 0, block/machine/TileFurnace)

- Block meta 0, light 14, BasePower 20. Sound `blockMachineFurnace`.
- Sides (`TileFurnace#initialize`): numConfig 4. States: 0 none; 1 input (slot group {0}); 2 output (slot group {1}); 3 both ({0,1}).
  - Insertion allowed on states 1 and 3, extraction on 1, 2, 3.
  - Slot 0 insert-only; slots 0 and 1 extract; slot 2 (charge) neither.
  - `sideTex` {0, 1, 4, 7}. `defaultSides` {1, 1, 2, 2, 2, 2}: bottom and top input, four sides output.
- Slots (`ContainerFurnace`): 0 input (56,26), validated by `FurnaceManager.recipeExists` (food only when foodBoost); 1 output (116,35), furnace-style output slot; 2 charge (8,53), `SlotEnergy`. Charge slot index taken as 2 from the insertion-slot array length (UNSURE, not read: `getChargeSlot`).
- GUI (`GuiFurnace`, texture `thermalexpansion:textures/gui/machine/Furnace.png`): energy bar at (8,8); progress arrow `Progress_Arrow_Right` at (79,34) 24x16; heat flame `Scale_Flame` at (56,44) 16x16. Input slot overlay (56,26), output overlay (112,31), shown only when side state 1 / 2 exists on any side. Screen size not read (UNSURE).
- Process (`TileFurnace`): `canStart` needs an input, a recipe with energy stored >= energy * energyMod / processMod, and an output that is empty or the same item with room. `processStart`: processMax = recipe energy (halved with foodBoost). `processFinish`: adds the output, with foodBoost and food output adding a second copy if room; consumes the recipe input count.
- Auto input (`transferInput`, if augmentAutoInput): every timeCheck, round-robins the six sides, and pulls up to AUTO_TRANSFER[level] items from a side in state 1 into slot 0.
- Auto output (`transferOutput`, if augmentAutoOutput): pushes up to AUTO_TRANSFER[level] items from slot 1 to a side in state 2 (round-robin).
- Hopper and pipe: inserting from a hopper on an input side (state 1, or 3) goes to slot 0 only; a hopper on an output side (state 2, or 3) pulls from slot 1 (and from slot 0 on state 3, via slot groups). Pipe behaviour follows the same ISidedInventory slot groups (not read: exact pipe API, UNSURE).
- Augment MACHINE_FURNACE_FOOD (`installAugment`): sets foodBoost. Food-only input, half energy per process, double output for food. Other augments fall through to the base.
- Recipe: `FurnaceManager.RecipeFurnace`: input stack, output stack, energy (process energy), isOutputFood. Lookup by `FurnaceManager.getRecipe` (ComparableItemStackFurnace key). Registration method: not read (UNSURE; `FurnaceManager` members).
- The furnace has no secondary output.

## Pulverizer (type 1, block/machine/TilePulverizer; older 1.4.7 factory/tileentity/TilePulverizer exists, not compared)

- Block meta 1, light 0, BasePower 40. Sound `blockMachinePulverizer`. Machine recipe X and Y: see `BlockMachine#postInit`; Y is the flint item, or diamond when `Machine.Pulverizer.RequireDiamonds` is true.
- Sides: numConfig 6. States: 0 none; 1 input ({0}); 2 primary output ({1,2}); 3 secondary output ({3}); 4 primary and secondary-2 mix ({1,2,3}); 5 all ({0,1,2,3}).
  - Insertion on states 1 and 5; extraction on 1 to 5.
  - Slot 0 insert-only; slots 0 to 3 extract; slot 4 (charge) none.
  - `sideTex` {0, 1, 2, 3, 4, 7}. `defaultSides` {3, 1, 2, 2, 2, 2}: bottom state 3 (secondary output), top state 1 (input), four sides output.
- Slots (`ContainerPulverizer`): 0 input (56,26), validated by `PulverizerManager.recipeExists`; 1 primary output (116,26), remove only; 2 overflow primary (134,26), remove only; 3 secondary output (116,53), remove only; 4 charge (8,53), `SlotEnergy` (index 4 inferred from the 5-entry slot arrays, UNSURE).
- GUI (`GuiPulverizer`, `Pulverizer.png`): energy bar (8,8); progress arrow (79,34) 24x16; crush gauge `Scale_Crush` at (56,44) 16x16. Overlays: input (56,26), primary (112,22) (two overlays, one for slot 3 and one for slot 1 depending on the side state), secondary (116,53). Overlay `slotRender` switches when any side has state 4 (`updateElementInformation`); output overlays are shown by `hasSide` for states 1 to 4.
- Process (`TilePulverizer`): `processFinish` takes the recipe's primary output into slot 1; when slot 1 is full or holds a different item, the rest goes to slot 2; secondary output goes to slot 3 (capped at max stack) only when `nextInt(secondaryChance) < secondaryOutputChance` (or chance >= 100). Input consumed by the recipe's input count.
- Chance over 100 (step 5, `TilePulverizer#processFinish` 130-142): a secondary chance >= 100 adds exactly one copy of the secondary output (count not doubled); no second roll. The stack is stored by reference (line 134, `inventory[3] = var3`), so later count changes can alter the recipe's own ItemStack: copy it in the port.
- Augments: base set only (no type-specific augment read).
- Recipe: `PulverizerManager.RecipePulverizer` with input, primary output, secondary output, secondary chance, energy (`getEnergy`). Registration method: not read (UNSURE; `PulverizerManager`, 21 methods).

## Sawmill (type 2, block/machine/TileSawmill)

- Block meta 2, light 0, BasePower 20. Sound `blockMachineSawmill`.
- Sides: identical arrays to the pulverizer (numConfig 6, same slotGroups, same allow arrays, same sideTex {0,1,2,3,4,7}, defaultSides {3,1,2,2,2,2}). Confirmed by `TileSawmill#initialize`.
- Slots (`ContainerSawmill`): same layout as the pulverizer: 0 input (56,26) (`SawmillManager.recipeExists`), 1 primary output (116,26), 2 overflow (134,26), 3 secondary (116,53), 4 charge (8,53) (inferred).
- Process (`TileSawmill#processFinish`, lines 100-158): same pattern as the pulverizer, not read line by line (UNSURE for exact overflow rules).
- Recipe: `SawmillManager` (17 methods; `RecipeSawmill` shape not read, UNSURE).

## Smelter (type 3, block/machine/TileSmelter)

- Block meta 3, light 15, BasePower 40. Sound `blockMachineSmelter`.
- Sides: numConfig 8. States: 0 none; 1 input ({0,1}); 2 output ({2,3}); 3 output ({4}); 4 output ({2,3,4}); 5 input ({0}); 6 input ({1}); 7 all ({0..4}).
  - Insertion on states 1, 5, 6, 7 (and 7 extracts too); extraction on states 1 to 4 and 7.
  - Slots 0 and 1 insert; slots 0 to 4 extract; slot 5 (charge) neither.
  - `sideTex` {0..7}. `defaultSides` {3, 1, 2, 2, 2, 2}.
- Slots (`ContainerSmelter`): 0 flux or primary input (32,26), `SmelterManager.isItemFlux` when `lockPrimary` is set, otherwise `isItemValid`; 1 secondary input (56,26) (the other of the pair); 2 primary output (116,26), remove only; 3 overflow (134,26), remove only; 4 secondary output (116,53), remove only; 5 charge (8,53), `SlotEnergy` (inferred).
- Process (`TileSmelter#canStart`): recipe from `SmelterManager.getRecipe(in0, in1)`; reversed input order is detected by `isRecipeReversed`; both inputs must cover the recipe amounts. The secondary output is checked against slot 4 unless `augmentSecondaryNull`. Output slots 2 and 3 must have room for the primary output (combined cap of two stacks). `processFinish`, `transferInput`, `transferOutput`: not read (UNSURE).
- Recipe: `SmelterManager.RecipeSmelter`: primary and secondary input, primary and secondary output, energy. Registration: not read (UNSURE).
- Chance over 100 (step 5, `TileSmelter#processFinish` 158-176): chance >= 100 adds one copy of the secondary (first branch always runs). A second copy comes from a second roll only when `secondaryChance < chance` (the augment has lowered `secondaryChance` from 100 by `MACHINE_SECONDARY_MOD`, so 100, 90, 85 or 80): `nextInt(secondaryChance) < chance - secondaryChance` (line 163). With chance 100 and the tier-1 augment that is a 10/90 chance of a second copy. The count is capped at the max stack (173-175). Same by-reference storage as the pulverizer (line 162).

## Crucible (type 4, block/machine/TileCrucible)

- Block meta 4, light 15. Config `Machine.Crucible.BasePower` 400 (clamped 10..500). Energy: minPower = BasePower / 10, maxPower = BasePower, maxEnergy = max(400000, BasePower * 1000) (`TileCrucible#initialize`, the only machine with explicit formulas).
- Sides: numConfig 4. States: 0 none; 1 input ({0}); 2 nothing (no slots); 3 input ({0}). Insertion and extraction on states 1 and 3 only. Slot 0 insert and extract; slot 1 (charge) neither. `sideTex` {0, 1, 4, 7}; `defaultSides` {1, 1, 2, 2, 2, 2}.
- Slots (`ContainerCrucible`): 0 input (56,26), validated by `CrucibleManager.recipeExists`; 1 charge (8,53), `SlotEnergy` (index 1 inferred from the 2-entry arrays). No item output: output is fluid.
- Fluid output: a tank with an overlay at (152,9) (`ElementFluidTank` gauge 1, always shown). The tank overlay shows when side state 2 exists.
- GUI (`GuiCrucible`, `Crucible.png`): energy bar (8,8); input overlay (56,26) when side state 1 exists; fluid progress at (103,34) 24x16 (`Progress_Fluid_Right`); flame `Scale_Flame` at (56,44) 16x16.
- Process (`canStart`, `processStart`, `processFinish`): needs input in slot 0 with a `CrucibleManager` recipe, energy >= recipe energy * energyMod / processMod, input count >= recipe input, and the tank accepts the whole recipe fluid. The process fills the tank with the recipe fluid and removes ONE item from slot 0 (the code decrements by 1, not by the recipe's input count).
- Auto input (`transferInput`, same as the furnace): round-robin, pulls from state-1 sides into slot 0, AUTO_TRANSFER[level] items. No `transferOutput` override: no item output.
- Fluid auto-output (`transferOutputFluid`, 128-146): if `augmentAutoOutput` and the tank has fluid: buffer = min(amount, 500); round-robin sides in state 2, `insertFluidIntoAdjacentFluidHandler`, drains what was accepted. Runs each server tick before the base tick (`func_145845_h`, 148-154).
- Tank: `FluidTankAdv(10000)`; `onLevelChange` (157-160) sets capacity = 10000 * FLUID_CAPACITY[level].
- Recipe: `CrucibleManager.RecipeCrucible`: input item, output fluid, energy. Manager at `util/crafting/CrucibleManager` (11 methods); registration method not read (UNSURE).

## Transposer (type 5, block/machine/TileTransposer)

- Block meta 5, light 1, BasePower 40 (`Machine.Transposer.BasePower`). Sound `blockMachineTransposer`.
- Sides: numConfig 6. States: 0 none; 1 input ({0}); 2 output ({2}); 3 none; 4 output ({2}); 5 input and output ({0,2}).
  - Insertion on states 1 and 5. Extraction on states 1, 2, 4, 5.
  - Slot 0 insert-only; slots 0 and 2 extract; slot 3 (charge) neither. `sideTex` {0, 1, 2, 3, 4, 7}; `defaultSides` {3, 1, 2, 2, 2, 2}.
- Slots (`ContainerTransposer`): 0 input (44,19), validated by `TransposerManager.isItemValid` or fluid container item; 1 (80,19) remove-only, not in any side group (role: the working slot, see below); 2 output (80,49) remove-only; 3 charge (8,53) (inferred index).
- Fluid: tank (`getTank`) with overlay (152,9) (gauge 1). Reverse mode: `reverse` flag, toggled by the `Mode` button at (116,49) (`setMode(bool)`). The button shows "toggleEmpty" (fill from items to fluid) or "toggleFill" (reverse), and "toggleWait" while the flag is out of sync (`handleElementButtonClick`).
- GUI (`GuiTransposer`, `Transposer.png`): energy bar (8,8); progress: fluid bar (112,19) 24x16, left or right depending on mode; speed flame `Scale_Bubble` at (44,49) 16x16. Overlays: input (44,19); outputs (76,45) on states 4 and 2; tank overlay (152,9) only when reverse is off (input side) or on for states 3 and 4 (reverse mode).
- Slot 1 is the working slot: `processStart` moves the recipe input (count = recipe input) from slot 0 into slot 1, and `processFinish` clears it (`TileTransposer#processStart`, `#processFinish`). Slot 1 is not in any side group, so sides never reach it.
- Energy: `initialize` (42-60) clamps `Machine.Transposer.BasePower` 40 (10..500) and calls `setParamsPower(BasePower)`. Formulas UNSURE (`setParamsPower` not read).
- Tick (`TileTransposer#func_145845_h`, 68-94): server side only. If slot 1 holds a fluid container item, it uses `processContainerItem` (charges or drains the item, then `chargeEnergy`) instead of the base tick. If `reverse`, `transferOutputFluid` runs first. Otherwise the base tick applies.
- Fill mode (`reverse` false), `canStart` (107-164): an item in slot 0 that is a fluid container is moved one at a time into slot 1 and the process does not start. Otherwise: tank has fluid; `TransposerManager.getFillRecipe(slot0, tankFluid)` exists; tank holds at least the recipe fluid; energy >= recipe energy; slot 0 count >= recipe input; slot 2 empty, or the same item with room for the recipe output.
- Extract mode (`reverse` true), `canStart`: `getExtractionRecipe(slot0)` exists; energy >= recipe energy; slot 0 count >= input; tank accepts the whole recipe fluid; slot 2 empty, or same item with room (a null output passes).
- `processStart` (183-207): recipe picked by mode; `processMax` = recipe energy; `renderFluid` set; slot 1 gets the input count.
- `processFinish` (210-255): fill mode: recipe output added to slot 2, slot 1 cleared, tank drained by the recipe fluid. Extract mode: output added to slot 2 when chance >= 100 or `nextInt(secondaryChance) < chance`; tank filled with the recipe fluid; slot 1 cleared. Ends with `reverse = reverseFlag` (mode switch is applied here).
- Auto input (`transferInput`, 258-268): if `augmentAutoInput`, round-robin sides in state 1, `extractItem(slot 0, AUTO_TRANSFER[level])`. Same as the furnace.
- Auto output (`transferOutput`, 271-303): if `augmentAutoOutput`: a processed fluid container in slot 1 moves to slot 2 (new stack, or +1 onto an identical stack with room). If slot 1 is empty and slot 0 holds a fluid container, one is moved into slot 1. Then round-robin sides in state 2 or 4: `transferItem(slot 2, AUTO_TRANSFER[level], side)`.
- Auto fluid output (`transferOutputFluid`, 305-323): only when `augmentAutoOutput` and the tank has fluid; buffer = min(amount, 500); round-robin sides in state 3 or 4, `insertFluidIntoAdjacentFluidHandler`, drains what was accepted. Called from the tick only in reverse mode.
- Recipe: `TransposerManager.RecipeTransposer` with `getInput`, `getOutput`, `getFluid`, `getEnergy`, `getChance`; `getFillRecipe(item, fluid)` and `getExtractionRecipe(item)`. Registration methods: not read (UNSURE).

## Precipitator (type 6, block/machine/TilePrecipitator)

- Block meta 6, light 0, BasePower 20. Sides numConfig 4. States: 0 none; 1 none (no slot group); 2 output ({0}); 3 output ({0}). Insertion on states 1 and 3 but no slot accepts item insertion (allowInsertionSlot both false), so the input side is for fluid only. Extraction on 2 and 3; slot 0 extract. `sideTex` {0, 1, 4, 7}; `defaultSides` {1, 1, 2, 2, 2, 2}. Sound not set. Energy `Machine.Precipitator.BasePower` 20.
- Slots (`ContainerPrecipitator`): 0 output (80,49) remove-only; 1 charge (8,53) (inferred); custom slots 0..2 at (50,19), (80,19), (110,19) via `SlotCustomInventory` (the tile's `ICustomInventory`; role not read, UNSURE).
- Energy: `initialize` (35-55) clamps `Machine.Precipitator.BasePower` 20 (10..500) and calls `setParamsPower`. Formulas UNSURE.
- Three selectable modes (`curSelection` 0..2). `TilePrecipitator#setMode` (252-257) sets curSelection, sends the mode packet, then restores the old value: the server applies it when it handles the packet (handler not read, UNSURE). Click (`GuiPrecipitator#func_73864_a` 69-79): the mode area is x 48..127, y 18..35; x 49..66 sets mode 0, x 79..96 mode 1, x 109..126 mode 2. Per mode (static arrays on `TilePrecipitator`):

| Mode | processEnergy (`#canStart`, `#processStart`) | processWater (mB, `#canStart`, `#processFinish`) | output stack (`processItems`, `#processFinish`) |
|---|---|---|---|
| 0 | 800 | 500 | 4 of `Items.field_151126_ay` (`TilePrecipitator#initialize` 37; snowball per the brief, the name is not in the code) |
| 1 | 800 | 500 | `Blocks.field_150433_aE` (line 38; snow block per the brief, name not in the code) |
| 2 | 1600 | 1000 | `Blocks.field_150432_aD` (line 39; ice per the brief, name not in the code) |

- Tank: `FluidTankAdv(4000)`, fluid input only (side states 1 and 3 accept fluid through `fill`; `canFill`, `canDrain`, `getTankInfo` delegate to the tank). Level scaling in `onLevelChange` (115-118): not read (UNSURE).
- Process (`canStart` 63-73): energy >= processEnergy[cur] and tank >= processWater[cur]; slot 0 empty, or the same item as processItems[cur] with count + its count <= the max stack of processItems[prev] (the code uses prev there, not cur: a quirk kept as written).
- `canFinish` (76-78): processRem <= 0. `processStart` (81-85): processMax = processEnergy[cur]; processRem = processMax; prevSelection = cur.
- `processFinish` (88-97): adds processItems[prev] to slot 0 (copy, or +count); drains processWater[prev] from the tank; prevSelection = cur. No transferInput override.
- Tick: no `func_145845_h` override; the base tick and `canFinish` run it.
- Auto output (`transferOutput`, 100-112): if `augmentAutoOutput`, round-robin sides in state 2, `transferItem(slot 0, AUTO_TRANSFER[level], side)`.
- Recipe: none. Precipitator has no recipe manager call in this tile (`PrecipitatorManager` not read, UNSURE for role).
- Sound: not set in `initialize`.

## Extruder (type 7, block/machine/TileExtruder)

- Block meta 7, light 14. No energy GUI element and `setParamsPower(0)`: energy use UNSURE (not read). Sides numConfig 4: states 0 none; 1 input (no slots); 2 output ({0}); 3 output ({0}). Insertion on 1 and 3 but no item slot accepts insertion (fluid input only). Extraction on 2 and 3, slot 0. `sideTex` {0, 1, 4, 7}; `defaultSides` {1, 1, 2, 2, 2, 2}.
- Modes: three outputs, Cobblestone, Stone, Obsidian (config keys `RecipeManagers.Extruder.Recipes.<Name>.Lava` and `.Water`, clamped 0..4000 mB, defaults from `processLava`/`processWater`, not read). Water for rows 1 and 2 is the row above halved (`initialize`). The `*.Time` keys are removed (no time config).
- Mode selection (`GuiExtruder#func_73864_a`): the area is x 48..127, y 18..35 (outside it passes to the base); x 49..66 sets mode 0, x 79..96 mode 1, x 109..126 mode 2 (`<` upper bounds). Selection icons drawn at x 42, 72, 102 (y 11, 32x32).
- `setMode(int)` (`TileExtruder#setMode` 338-343) sets curSelection, sends the mode packet, then restores the old value: the server applies the change when it handles the packet (handler not read, UNSURE). Same as the precipitator.
- Slots (`ContainerExtruder`): 0 output (80,49) remove-only; custom slots 0..2 at (50,19), (80,19), (110,19). No charge slot.
- Fluid: lava tank (8,9) and water tank (152,9), both `getTank(0)` and `getTank(1)`, shown always. Lava progress bar (40,49) and water bar (112,49), 24x16, Fluid_Right and Fluid_Left. Output overlay (76,45) on side state 2 (`hasSide(2)`), input overlays (8,9) and (152,9) on state 1.
- Energy: `setParamsPower(0)` (`initialize` 75-76). The extruder uses no energy: `canStart` and the tick never check it.
- Fixed defaults (`initialize`, static arrays on `TileExtruder`): output item per mode = `processItems[cur]` (`TileExtruder#initialize` 45-48: mode 0 Blocks field_150347_e, mode 1 field_150348_b, mode 2 field_150343_Z; names confirmed by the config keys at 50-55 `Cobblestone`, `Stone`, `Obsidian`; the copy into `outputItems` is not read, UNSURE). Lava per output (mB, config `RecipeManagers.Extruder.Recipes.<Name>.Lava`, clamp 0..4000): 0, 0, 1000. Water (mB, `.Water`) rows by `processLevel`: row 0 = 0, 1000, 1000; rows 1 and 2 = the row above halved; row 3 = 0, 125, 125 (the static default; the loop writes only rows 1 and 2).
- Time (ticks, `processTime[processLevel][cur]`): level 0 = 40, 80, 120; level 1 = 40, 80, 60; level 2 = 40, 80, 30; level 3 = 40, 80, 15. `processLevel` is set only by the extruder boost augment (`TileExtruder#installAugment` 346-377, `TEAugments.MACHINE_EXTRUDER_BOOST`): level L (must be <= machine level, no duplicate, chain check) sets processLevel = max(L, processLevel) and, for each mode i, `outputItems[i].stackSize` = `MACHINE_EXTRUDER_PROCESS_MOD[i][processLevel]` (`TEAugments` 28: {{1,16,32,64}, {1,8,16,32}, {1,4,8,16}}). So items per cycle: cobblestone 1/16/32/64, stone 1/8/16/32, obsidian 1/4/8/16 at processLevel 0..3 (the level 0 value is the default; its init is not read, UNSURE). Other augments fall through to the base. `MACHINE_EXTRUDER_WATER_MOD` {1000, 500, 250, 125} (`TEAugments` 29) is not used by the methods read (UNSURE).
- Tanks: `hotTank` (lava) and `coldTank` (water), each `FluidTankAdv(4000)`. `getTank(0)` = hotTank (lava), `getTank(1)` = coldTank (water) (`TileExtruder#getTank` 241-243).
- Tick (`TileExtruder#func_145845_h`, 90-124, server only): when active, `processRem` -= processMod (while > 0); when `canFinish()` (`processRem <= 0`): `processFinish`, `transferOutput`, `processRem = processMax`, then restart if redstone allows and `canStart()`, else go idle. When idle and redstone allows: `timeCheck` runs `transferOutput`; `timeCheckEighth` with `canStart` starts a process (`processRem` -= processMod, active).
- Process `canStart` (127-138): hot tank >= max(125, lava[cur]); cold tank >= max(125, water[processLevel][cur]); slot 0 empty, or the same item as `outputItems[cur]` with count != its max stack. `outputItems` is set in code not read (ctor or `onInstalled`, UNSURE).
- `processStart` (146-150): processMax = processTime[processLevel][cur]; processRem = processMax; prevSelection = cur. No item cost.
- `processFinish` (153-175): amount = min(outputItems[prev] count, hot / max(1, lava[prev]), cold / max(1, water[processLevel][prev])). Slot 0 gets the amount (clone, or +amount capped at max stack, excess dropped from the amount). Drains lava[prev] * amount from hot and water[processLevel][prev] * amount from cold. prevSelection = cur.
- Auto output (`transferOutput`, 178-190): same as the precipitator: if `augmentAutoOutput`, round-robin sides in state 2, `transferItem(slot 0, AUTO_TRANSFER[level], side)`. No input transfer override, no fluid auto-output override (UNSURE if the base class does fluid output).
- Mode `setMode(int)` (338-343): body not read (UNSURE; presumably sets `curSelection`). `processStart`/`processFinish` use `prevSelection` for the running item, so a mode change takes effect at the next start.
- Recipe: none in this tile; `ExtruderManager` (4 methods) not read (UNSURE for its role).

## Accumulator (type 8, block/machine/TileAccumulator)

- Block meta 8, light 0. Sound `blockMachineAccumulator`. Energy `setParamsPower(0)`.
- Sides numConfig 2 (states 0 and 1), no slots, no insertion or extraction. `sideTex` {0, 4}; `defaultSides` all 1. So every side is state 1 by default, which only changes the overlay.
- Container: plain `ContainerTEBase`, no slots. GUI (`GuiAccumulator`, `Accumulator.png`): one fluid tank at (152,9), always shown. Output overlay (152,9) on state 1.
- It is a fluid generator into a tank, not a buffer only. The fill calls pass only an amount (`TileAccumulator#func_145845_h` 69-74): `FluidTankAdv.fillLocked(amount, true)` is in CoFHLib and not in the decompile, so the fluid type is UNSURE (the water-source counting suggests water, not confirmed).
- Tank: `FluidTankAdv(4000)` (`TileAccumulator` fields); `onLevelChange` (161-164) sets capacity = 4000 * FLUID_CAPACITY[level]. `fill`/`drain`/`canFill`/`canDrain`/`getTankInfo` delegate to the tank.
- Tick (`TileAccumulator#func_145845_h`, 62-93, server only): always runs `transferOutputFluid` first. When active, each `timeCheck` fills the tank with `fillLocked`: 800 * processMod (`genRate`) when `adjacentSources` >= 2 (water blocks on 6 neighbours, counted by `updateAdjacentSources`), or when it is raining and the block is open to sky; else 32 * processMod (`genRatePassive`) only if `passiveGen` (static false: off). `redstoneControlOrDisable` false stops it. Starts when `canStart()` and redstone allow.
- `canStart` (96-98): `!inHell`. `inHell` is set in `updateAdjacentSources` (100-138) from the biome (Nether biome): the accumulator does not run in the Nether biome.
- `updateAdjacentSources` (100-138): counts the six neighbours that are water blocks with metadata 0 (the two water block fields; names UNSURE). `adjacentSources` starts at -1; `func_145845_h` recalls this when it is < 0. Who resets it to -1 (`onNeighborBlockChange`, 56-59, not read): UNSURE.
- Rate by adjacent sources: each `timeCheck` (interval not in the decompile, UNSURE) adds `genRate` 800 (`TileAccumulator` 26, static) * processMod mB when `adjacentSources` >= 2 or when it rains with open sky (`func_145845_h` 68-72); otherwise 0, since passive 32 (`genRatePassive`, 27) needs `passiveGen` (notes: off). So per tick the figure is UNSURE, per timeCheck it is 800 * processMod or 0.
- Auto fluid output (`transferOutputFluid`, 140-158): if `augmentAutoOutput`, round-robin sides with `sideCache == 1`, `insertFluidIntoAdjacentFluidHandler`, buffer min(amount, 500). Every side defaults to state 1, so with the augment all six sides are outputs.
- No items, no energy (`setParamsPower(0)`, `initialize` 44-45).

## Charger (type 10, block/machine/TileCharger)

- Block meta 10, light 7. No sound set in `TileCharger#initialize` (24-46).
- Energy (`initialize`): `Machine.Charger.BasePower` default 8000, clamped 100..20000. `setParams(1, BasePower, max(400000, BasePower * 50))`: minPower 1, maxPower = BasePower, maxEnergy = max(400000, BasePower * 50). `RATE[level]` = BasePower * (level + 1) (4 entries; where `RATE` is read: not in the charger's methods read, UNSURE).
- Sides: numConfig 4. States: 0 none; 1 input ({0}); 2 output ({2}); 3 input and output ({0,2}). Insertion on 1 and 3, extraction on 1, 2, 3. Slot 0 insert and extract; slot 2 extract only; slot 1 (working slot) neither. `sideTex` {0, 1, 4, 7}; `defaultSides` {1, 1, 2, 2, 2, 2}.
- Slots (`ContainerCharger`): 0 input (44,35), validated by `ChargerManager.recipeExists` or an energy container item; 1 output (80,35) remove-only; 2 output (125,35) remove-only; 3 charge (8,53) (inferred).
- GUI (`GuiCharger`, `Charger.png`): energy bar (8,8); input overlay (44,35) when state 1 exists; output overlay (121,31) when state 2 exists; progress `Scale_Flux` at (80,53) 16x16 (sheet 32x16).
- Slot roles: slot 0 input (energy item or recipe item); slot 1 holds the item in process (a recipe input, or an energy item being charged); slot 2 output.
- Tick (`TileCharger#func_145845_h`, 54-76, server): if slot 1 holds an energy container item, `processContainerItem` and `chargeEnergy` run instead of the base tick; otherwise the base tick.
- `calcEnergy` (79-94): 0 when idle; maxPower when stored > maxPowerLevel; minPower when stored < energyRamp; else stored / energyRamp. With an energy item in slot 1, capped by its `receiveEnergy`.
- `canStart` (102-128): slot 0 non-empty. An energy item in slot 0 is first moved one at a time into slot 1 (slot 0 decremented), then the recipe is looked up (`ChargerManager.getRecipe(slot 0)`): needs a recipe, stored >= recipe energy, slot 0 count >= recipe input, and slot 2 empty or the same item with room for the recipe output.
- `processStart` (141-150): processMax = processRem = recipe energy; slot 1 gets the recipe input count from slot 0.
- `processFinish` (153-170): recipe from slot 1; output added to slot 2 (new stack or +count); slot 1 cleared. No recipe: idle.
- `processContainerItem` (225-255): when active, `updateContainerCharge` charges the held item; redstone off stops it; when the held item is gone, an energy item in slot 1 is re-registered and it stays active. When idle with redstone on: `timeCheck` runs `transferOutput`, and a held energy item restarts it.
- Auto input (`transferInput`, 173-183): same round-robin as the furnace, sides in state 1 only, `extractItem(slot 0, AUTO_TRANSFER[level])`.
- Auto output (`transferOutput`, 186-218): if `augmentAutoOutput`: a finished energy item in slot 1 moves to slot 2 (as the transposer); else if slot 0 holds an energy item, one moves into slot 1. Then round-robin sides in state 2 (or 3): `transferItem(slot 2, AUTO_TRANSFER[level], side)`.
- `getInfoEnergyPerTick` / `getInfoMaxEnergyPerTick` (349-355): used by the GUI readout (not read in detail).
- Recipe: `ChargerManager.RecipeCharger` with `getInput`, `getOutput`, `getEnergy`; `getRecipe(item)`. Registration methods: not read (UNSURE).

## Insolator (type 11, block/machine/TileInsolator)

- Block meta 11, light 15 (notes above). `initialize` (35-53): `Machine.Insolator.BasePower` default 20, clamped 10..500, `setParamsPower(BasePower)` (formulas UNSURE). Sound `blockMachineInsolator`.
- Tank: `FluidTankAdv(10000)` (field). `onLevelChange` (283-286) not read (UNSURE). The process draws fluid: each tick it drains `calcEnergy * processMod / 10`; a start needs the tank >= recipe energy / 10. Fluid type the tank accepts: `fill`/`canFill` (410-412, 422-424) not read (UNSURE).
- Sides: numConfig 8. Slot groups: state 0 none; 1 {0,1} (in and out); 2 {2}; 3 {3}; 4 {2,3}; 5 {0} input; 6 {1} input; 7 {0,1,2,3}.
  - Insertion on states 1, 5, 6, 7. Extraction on states 1, 2, 3, 4, 7.
  - Slot 0 and slot 1 insert; slots 0 to 3 extract; slot 4 (charge) neither.
  - `sideTex` {0..7}; `defaultSides` {3, 1, 2, 2, 2, 2} (bottom state 3, top state 1).
- Slots (`ContainerInsolator#<ctor>`, 29-37): 0 at (32,26), `SlotValidated(lockSlot)`: when `lockPrimary` is set it takes fertilizer only (`isItemFertilizer`), else any insolator input; 1 at (56,26), `otherSlot`: the opposite rule (not fertilizer when locked); 2 primary output (116,26) remove-only; 3 secondary output (116,53) remove-only; 4 charge (8,53), `SlotEnergy` (`getChargeSlot`, index 4 from the array size).
- Lock mode: `setMode(boolean)` (388-393) sets `lockPrimary`; the GUI mode button (80,53) toggles it (`handleElementButtonClick`, 104-114 in GuiInsolator, not read in full). Locked = slot 0 is the fertilizer slot; unlocked = slot 0 takes any input.
- GUI (`GuiInsolator`, `Insolator.png`, `func_73866_w_` 36-60): input overlays: (32,26) for slot 0 (side state 1 or 5) and (56,26) for slot 1 (state 1 or 6); output overlays (112,22) for state 4 and state 2 (primary) and (116,53) for state 4 and 3 (secondary). Energy bar (8,8); fluid tank gauge (152,9) always shown; progress `Progress_Arrow_Right` (79,34) 24x16; speed `Scale_Sun` (44,44) 16x16 (sheet 32x16); mode button (80,53) 16x16 with sheet X 176 (locked) or 192 (unlocked); the mode overlay (32,26) 16x16 at sheet (176,48) shows when locked (`updateElementInformation` 63-102). The input slot 1 overlay uses `slotRender` 2 when state 1 is missing. Screen size: not read (UNSURE).
- Tick (`func_145845_h`, 62-105, server only):
  - Active: while `processRem > 0`: `var = calcEnergy()`, energy -= var * energyMod, processRem -= var * processMod, tank drains var * processMod / 10. When `canFinish()`: `processFinish`, `transferOutput`, `transferInput`, energy -= leftover processRem * energyMod / processMod; restart if redstone allows and `canStart()`, else go idle.
  - Idle and redstone on: `timeCheck` runs `transferOutput` then `transferInput`; `timeCheckEighth` with `canStart`: `processStart`, the first energy/fluid slice is spent, active.
  - `chargeEnergy()` runs each server tick.
  - `canFinish` is the base class check (not read; the precipitator overrides it as processRem <= 0).
- `canStart` (113-152): not both slots 0 and 1 empty; recipe `InsolatorManager.getRecipe(slot 0, slot 1)` exists; energy >= recipe energy * energyMod / processMod; tank >= recipe energy / 10. Inputs: normally the primary input count is in slot 0 and the secondary in slot 1; `isRecipeReversed(slot 0, slot 1)` swaps them. Primary output must fit slot 2 (empty, or identical with room). The secondary output is checked against slot 3 only when `augmentSecondaryNull` is false, the recipe has one, and slot 3 is non-empty (identical with room).
- `hasValidInput` (155-172): recipe exists and both input counts are covered (same input order rule). Called by the base class (not read).
- `processStart` (175-178): processMax = processRem = recipe energy. Inputs are not taken here.
- `processFinish` (181-234): no recipe: idle. Else: primary output added to slot 2. Secondary output (if the recipe has one): when `chance >= 100` or `nextInt(secondaryChance) < chance`, it goes to slot 3 (new stack, or +count when identical); an extra copy is added when `secondaryChance < chance` and a second roll `nextInt(secondaryChance) < chance - secondaryChance` passes; slot 3 capped at max stack. Then consumes the recipe inputs from slots 0 and 1 (swapped when reversed); empty slots become null.
- `transferInput` (237-255): if `augmentAutoInput`: round-robin for slot 0 from sides in state 1 or 5, then for slot 1 from sides in state 1 or 6. Each takes `AUTO_TRANSFER[level]`.
- `transferOutput` (258-280): if `augmentAutoOutput`: slot 2 to sides in state 2 or 4; slot 3 to sides in state 3 or 4, each round-robin with `transferItem` and `AUTO_TRANSFER[level]`.
- Recipe: `InsolatorManager.RecipeInsolator` with `getPrimaryInput`, `getSecondaryInput`, `getPrimaryOutput`, `getSecondaryOutput`, `getSecondaryOutputChance`, `getEnergy`; `getRecipe(a, b)`, `isRecipeReversed(a, b)`. Registration: not read (UNSURE).
- Hopper and pipe: follow the same slot groups (see the furnace note; not read further).

## Assembler (type 9, block/machine/TileAssembler, ContainerAssembler, GuiAssembler)

- Block meta 9, light 0. `initialize` (39-67): `Machine.Assembler.BasePower` default 20, clamped 10..500, `setParamsPower(BasePower)` (formulas UNSURE). No sound set. Each craft costs a flat 20 energy (`createItem` 132-201: needs stored >= 20, subtracts 20); `PROCESS_ENERGY` = 20 (constant, `TileAssembler` 28).
- Tank: `FluidTankAdv(10000)`; `onLevelChange` (115-118) not read (UNSURE). Fluid is used by the 3x3 grid cells that need a filled container (`filledContainer[i]`).
- Slots (`ContainerAssembler#<ctor>`, 32-51):
  - 0 schematic at (56,34), `SlotSpecificItem` for `TEItems.diagramSchematic`, stack limit 1.
  - 1 output at (116,35), remove-only.
  - 2 charge at (8,53), `SlotEnergy` (`getChargeSlot` returns 2, Java 121-123).
  - 3 to 20: the buffer, 18 slots in two rows of 9: slots 3-11 at y 74, slots 12-20 at y 92, x = 8 + 18 * column.
  - Crafting: `craftMatrix` 3x3 (9 `SlotFalseCopy`, `ContainerAssembler#<ctor>` 46-48) and `craftResult` (`SlotCraftingLocked`, 50), all at screen (0,0) in the container: the container does not place them. Their on-screen place is the schematic tab's drawing (below).
- Sides: numConfig 6. Slot groups: state 0 none; 1 {3..20} (all buffer); 2 {1} (output); 3 {3..11} (buffer row 1); 4 {12..20} (buffer row 2); 5 {0, 1, 3..20} (everything).
  - Insertion on states 1, 3, 4, 5. Extraction on states 2 and 5.
  - Slots 0, 1 and 3 to 20 accept insertion and extraction; slot 2 (charge) neither.
  - `sideTex` {0, 1, 4, 5, 6, 7}; `defaultSides` {1, 1, 2, 2, 2, 2}: bottom and top state 1 (buffer input), four sides state 2 (output).
- Tick (`func_145845_h`, 75-97, server only): if redstone allows: when `needsCraft`, `updateOutput`; when `timeCheck`, `transferOutput`. With redstone off: stop (`isActive` false). Then `updateIfChanged` and `chargeEnergy`. The assembler does not use the base process path (no `processStart`/`processFinish` overrides; the base class is not checked for that).
- `updateOutput` (203-252): needs a schematic in slot 0. `needsCache` true: recipe output = `SchematicHelper.getOutput(schematic)`, and for each of the 9 cells `recipeSlot`, `filledContainer` (fluid of a filled item, `FluidContainerRegistry`), `recipeOre` (ore dictionary name). No output: idle. If `canCreate(recipeOutput)`: `createItem` (fails: if energy >= 20, `needsCraft` = false; wasActive, idle). On success: `recipeOutput = ItemHelper.findMatchingRecipe(crafting)`; if that is non-null: add to slot 1 (new or +count), `transferOutput`, active. If `canCreate` is false: idle.
- `canCreate` (125-130): recipe output non-null and slot 1 empty, or the same item with count + output <= max stack.
- `createItem` (132-201): needs energy >= 20. Works on a copy of the inventory and the tank. For each of the 9 cells: a fluid cell matching the tank's fluid (`isFluidEqual` and enough) takes that fluid; an empty cell stays empty; otherwise it searches slots 2 to the end (so the charge slot 2 is included, a quirk as written) for an item where `ItemHelper.craftingEquivalent` holds, takes one, and returns a container item (e.g. an empty bucket) into the buffer through `addItemStackToInventory(3)` when it fits; if it does not fit and the source count stays above 0, the craft fails. Any cell with no match fails the craft. On success: commits the copy, sets the tank, subtracts 20 energy.
- `transferOutput` (100-112): if `augmentAutoOutput` and slot 1 holds an item: round-robin sides in state 2, `transferItem(slot 1, AUTO_TRANSFER[level], side)`.
- `needsCraft` is set by code not read (`func_70296_d`, 302-305, and `func_70299_a`, 315-322, may set it: UNSURE). `needsCache` is set true there too (UNSURE).
- Schematic (`ContainerAssembler#writeSchematic` 75-90): if slot 0 holds a schematic and `resultSlot` can be taken, it writes the 3x3 grid and the result (`SchematicHelper.getNBTForSchematic(craftMatrix, world, craftResult[0])`) into the schematic (`writeNBTToSchematic`), keeps the stack size, puts it back in slot 0, and clears the 9 grid cells and the result. `canWriteSchematic` (93-95): slot 0 is a schematic and `craftResult[0]` is not empty. The Accept button is drawn by `TabSchematic#drawForeground` (91-95) at tab-relative (77,60): `IconAccept` when writable, else `IconAcceptInactive`. The click action is not read (UNSURE).
- Assembler GUI (`GuiAssembler`, `GuiAssembler.java` 22-56): screen ySize 205 (`GuiAssembler` ctor, line 25); xSize is not set here (base `GuiAugmentableBase` not read, UNSURE). Texture `Assembler.png`. Side tab `TabSchematic` (`func_73866_w_` line 31): its panel texture at tab-relative (8,20), size 94x64; the 3x3 grid texture (54x54) at tab-relative (13,25); the result texture (26x26) at tab-relative (72,25) (`TabSchematic#drawBackground` 69-84). The tab's own position on screen (`TabBase`) is not read (UNSURE).
- Assembler overlays (`GuiAssembler#func_73866_w_` 29-39, `updateElementInformation` 42-56): buffer input overlays `ElementSlotOverlayAssembler` at (8,74), shown per side: slotInput[0] on side state 1 (all buffer), [1] on state 3 (buffer row 1), [2] on state 4 (buffer row 2); fluid input overlay (152,9) when side 1, 3 or 4; output overlay (112,31) when side state 2; energy bar (8,8); fluid tank (152,9) always shown.
- Recipe: vanilla crafting through the 3x3 grid (`ItemHelper.findMatchingRecipe`), with the schematic as the source. No manager.
- GUI (`GuiAssembler`): not read (UNSURE for every element, slot overlay and screen size). `getPlayerInventoryVerticalOffset` (54-56) not read.

## Not read yet

Assembler: the Accept button's click action (`TabSchematic`); `GuiAugmentableBase` xSize (screen width); `getPlayerInventoryVerticalOffset`. Insolator: `onLevelChange` and fluid `fill`/`canFill` bodies. Charger: `getInfoEnergyPerTick`. Transposer, Charger, Insolator, Crucible: manager registration methods. Library, not in the decompile: `TileTEBase`'s `timeCheck` interval, `FluidTankAdv.fillLocked` and the accumulator's fluid type. Precipitator and extruder: the server handler that applies a mode packet, and the static defaults of `processLava`/`processWater` row 3. Old-only Auto Crafting, Ice Gen, Rock Gen, Water Gen (another worker).
