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
- Base power `BasePower` config per machine (clamped 10..500): furnace 20, pulverizer 40, sawmill 20, smelter 40. `setParamsPower` derives minPower, maxPower, maxEnergy, maxPowerLevel, minPowerLevel, energyRamp: formulas NOT read (UNSURE).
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
- Machine speed: processMod = max(processMod, `MACHINE_SPEED_PROCESS_MOD[tier]`); energyMod = max(energyMod, `MACHINE_SPEED_ENERGY_MOD[tier]`). Tables not read (UNSURE values).
- Energy storage: capacity = max(current, maxEnergy * `ENERGY_STORAGE_MOD[tier]`).
- Machine null (`MACHINE_NULL`): sets `augmentSecondaryNull`, which skips the secondary output space check (smelter `canStart`).
- General auto output / auto input / reconfig sides / redstone control: each sets a boolean (`augmentAutoOutput`, `augmentAutoInput`, `augmentReconfigSides`, `augmentRedstoneControl`).
- Default augments in a new machine (`BlockMachine#initialize`, when config defaults are true): slot 0 general auto output, slot 1 general redstone control, slot 2 general reconfig sides (the first three; higher levels add more slots).
- Machine recipe shape (`BlockMachine#postInit`, 12 types): rows `" X "`, `"YCY"`, `"IPI"`; C = `thermalexpansion:machineFrame`; I = `machineInvar` for smelter and crucible, `machineCopper` for the others; P = `powerCoilGold` (extruder and accumulator use `pneumaticServo`); X and Y vary per type (in that method).
- Assembled at BlockMachine#postInit; exact X/Y per type is in that method (lines 285-439) and was not copied here.

### Sides (`TileAugmentable`, `TileMachineBase`; `SideConfig` fields)
- Each machine has `numConfig` side states. `sideCache[side]` is the state for each of the 6 sides (side index order is Forge ForgeDirection: down, up, north, south, west, east; not verified in the code read).
- Each state maps to a `slotGroups[state]` list of inventory slots that the side reaches, plus `allowInsertionSide[state]` and `allowExtractionSide[state]`. `allowInsertionSlot[slot]` and `allowExtractionSlot[slot]` gate each slot. Slots in these arrays are the machine's own indices.
- `sideTex[state]` is the index into `TEProps.textureSelection`; the colours come from that texture set (not read, UNSURE).
- `defaultSides[side]` sets each side's state for a new machine (`TileMachineBase(Types)` calls `setDefaultSides`).
- Cycling: `decrSide`, `incrSide`, `setSide`, `resetSides` (TileAugmentable), used by the reconfig tool and GUI tabs.

### Faces (`TileMachineBase#getTexture`, `BlockMachine` icons)
- Pass 0 (world): side 0 (bottom) `machineBottom`; side 1 (top) `machineTop`; the facing side: `machineFace[type]` when idle, `machineActive[type]` when active; all other sides `machineSide`.
- Pass 1 (GUI or item side config view): side texture from `sideTex[sideCache[side]]`; `machineSide` if side is out of range.
- Facing: `setFacing(0..5)`; sides 0 and 1 are refused unless `allowYAxisFacing()` is true.
- Redstone control and block placement (`BlockMachine#func_149689_a`) and the redstone tab: `redstoneControlOrDisable()` not read (UNSURE).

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

## Not read yet

Crucible, Transposer, Precipitator, Extruder, Accumulator, Assembler, Charger, Insolator (block/machine and gui/container/machine, gui/client/machine); the old-only Auto Crafting, Ice Gen, Rock Gen, Water Gen (factory/tileentity, factory/gui); redstone control modes; the energy formulas in `setParamsPower`; the GUI screen size; the recipe registration methods; TEAugments tables; sides texture colours; block id.

## Crucible (type 4, block/machine/TileCrucible)

- Block meta 4, light 15. Config `Machine.Crucible.BasePower` 400 (clamped 10..500). Energy: minPower = BasePower / 10, maxPower = BasePower, maxEnergy = max(400000, BasePower * 1000) (`TileCrucible#initialize`, the only machine with explicit formulas).
- Sides: numConfig 4. States: 0 none; 1 input ({0}); 2 nothing (no slots); 3 input ({0}). Insertion and extraction on states 1 and 3 only. Slot 0 insert and extract; slot 1 (charge) neither. `sideTex` {0, 1, 4, 7}; `defaultSides` {1, 1, 2, 2, 2, 2}.
- Slots (`ContainerCrucible`): 0 input (56,26), validated by `CrucibleManager.recipeExists`; 1 charge (8,53), `SlotEnergy` (index 1 inferred from the 2-entry arrays). No item output: output is fluid.
- Fluid output: a tank with an overlay at (152,9) (`ElementFluidTank` gauge 1, always shown). The tank overlay shows when side state 2 exists.
- GUI (`GuiCrucible`, `Crucible.png`): energy bar (8,8); input overlay (56,26) when side state 1 exists; fluid progress at (103,34) 24x16 (`Progress_Fluid_Right`); flame `Scale_Flame` at (56,44) 16x16.
- Process (`canStart`, `processStart`, `processFinish`): needs input in slot 0 with a `CrucibleManager` recipe, energy >= recipe energy * energyMod / processMod, input count >= recipe input, and the tank accepts the whole recipe fluid. The process fills the tank with the recipe fluid and removes ONE item from slot 0 (the code decrements by 1, not by the recipe's input count).
- Auto input (`transferInput`, same as the furnace): round-robin, pulls from state-1 sides into slot 0, AUTO_TRANSFER[level] items. No `transferOutput` override: no item output. Fluid auto-output: not read (UNSURE).
- Recipe: `CrucibleManager.RecipeCrucible`: input item, output fluid, energy. Manager at `util/crafting/CrucibleManager` (11 methods); registration method not read (UNSURE).

## Transposer (type 5, block/machine/TileTransposer)

- Block meta 5, light 1, BasePower 40 (`Machine.Transposer.BasePower`). Sound `blockMachineTransposer`.
- Sides: numConfig 6. States: 0 none; 1 input ({0}); 2 output ({2}); 3 none; 4 output ({2}); 5 input and output ({0,2}).
  - Insertion on states 1 and 5. Extraction on states 1, 2, 4, 5.
  - Slot 0 insert-only; slots 0 and 2 extract; slot 3 (charge) neither. `sideTex` {0, 1, 2, 3, 4, 7}; `defaultSides` {3, 1, 2, 2, 2, 2}.
- Slots (`ContainerTransposer`): 0 input (44,19), validated by `TransposerManager.isItemValid` or fluid container item; 1 (80,19) remove-only, not in any side group (its role is not read, UNSURE); 2 output (80,49) remove-only; 3 charge (8,53) (inferred index).
- Fluid: tank (`getTank`) with overlay (152,9) (gauge 1). Reverse mode: `reverse` flag, toggled by the `Mode` button at (116,49) (`setMode(bool)`). The button shows "toggleEmpty" (fill from items to fluid) or "toggleFill" (reverse), and "toggleWait" while the flag is out of sync (`handleElementButtonClick`).
- GUI (`GuiTransposer`, `Transposer.png`): energy bar (8,8); progress: fluid bar (112,19) 24x16, left or right depending on mode; speed flame `Scale_Bubble` at (44,49) 16x16. Overlays: input (44,19); outputs (76,45) on states 4 and 2; tank overlay (152,9) only when reverse is off (input side) or on for states 3 and 4 (reverse mode).
- Process, auto input/output, recipe format and registration (`TileTransposer`, 43 methods; `TransposerManager`): not read (UNSURE).

## Precipitator (type 6, block/machine/TilePrecipitator)

- Block meta 6, light 0, BasePower 20. Sides numConfig 4. States: 0 none; 1 none (no slot group); 2 output ({0}); 3 output ({0}). Insertion on states 1 and 3 but no slot accepts item insertion (allowInsertionSlot both false), so the input side is for fluid only. Extraction on 2 and 3; slot 0 extract. `sideTex` {0, 1, 4, 7}; `defaultSides` {1, 1, 2, 2, 2, 2}. Sound not set. Energy `Machine.Precipitator.BasePower` 20.
- Slots (`ContainerPrecipitator`): 0 output (80,49) remove-only; 1 charge (8,53) (inferred); custom slots 0..2 at (50,19), (80,19), (110,19) via `SlotCustomInventory` (the tile's `ICustomInventory`; role not read, UNSURE).
- Items the process knows (`initialize`): three fixed `processItems` (one of them a stack of 4 of the same item); exact items not identified by name here (UNSURE).
- Process, GUI, tanks and recipe: not read (`TilePrecipitator`, 36 methods; `PrecipitatorManager`, 8 methods).

## Extruder (type 7, block/machine/TileExtruder)

- Block meta 7, light 14. No energy GUI element and `setParamsPower(0)`: energy use UNSURE (not read). Sides numConfig 4: states 0 none; 1 input (no slots); 2 output ({0}); 3 output ({0}). Insertion on 1 and 3 but no item slot accepts insertion (fluid input only). Extraction on 2 and 3, slot 0. `sideTex` {0, 1, 4, 7}; `defaultSides` {1, 1, 2, 2, 2, 2}.
- Modes: three outputs, Cobblestone, Stone, Obsidian (config keys `RecipeManagers.Extruder.Recipes.<Name>.Lava` and `.Water`, clamped 0..4000 mB, defaults from `processLava`/`processWater`, not read). Water for rows 1 and 2 is the row above halved (`initialize`). The `*.Time` keys are removed (no time config).
- Mode selection (`GuiExtruder#func_73864_a`): click in x 48..128, y 18..36; x 49..67 sets mode 0, x 79..97 mode 1, x 109..127 mode 2. Selection icons drawn at x 42, 72, 102 (y 11, 32x32).
- Slots (`ContainerExtruder`): 0 output (80,49) remove-only; custom slots 0..2 at (50,19), (80,19), (110,19). No charge slot.
- Fluid: lava tank (8,9) and water tank (152,9), both `getTank(0)` and `getTank(1)`, shown always. Lava progress bar (40,49) and water bar (112,49), 24x16, Fluid_Right and Fluid_Left. Output overlay (76,45) on side state 2 (`hasSide(2)`), input overlays (8,9) and (152,9) on state 1.
- Process, recipe format and registration: not read (UNSURE; `ExtruderManager`, 4 methods).

## Accumulator (type 8, block/machine/TileAccumulator)

- Block meta 8, light 0. Sound `blockMachineAccumulator`. Energy `setParamsPower(0)`.
- Sides numConfig 2 (states 0 and 1), no slots, no insertion or extraction. `sideTex` {0, 4}; `defaultSides` all 1. So every side is state 1 by default, which only changes the overlay.
- Container: plain `ContainerTEBase`, no slots. GUI (`GuiAccumulator`, `Accumulator.png`): one fluid tank at (152,9), always shown. Output overlay (152,9) on state 1.
- It is a fluid buffer (`getTank`, `FLUID_CAPACITY` by level). Its process and transfer: not read (UNSURE).

## Charger (type 10, block/machine/TileCharger) (partial)

- Block meta 10, light 7. Sound and BasePower: `TileCharger#initialize` (lines 24-46), not read.
- Slots (`ContainerCharger`): 0 input (44,35), validated by `ChargerManager.recipeExists` or an energy container item; 1 output (80,35) remove-only; 2 output (125,35) remove-only; 3 charge (8,53) (inferred).
- GUI (`GuiCharger`, `Charger.png`): energy bar (8,8); input overlay (44,35) when state 1 exists; output overlay (121,31) when state 2 exists; progress `Scale_Flux` at (80,53) 16x16 (sheet 32x16).
- Process: `TileCharger` has its own tick (`func_145845_h`, lines 54-76), `calcEnergy` (79-94), `canStart` (102-128), `processStart`/`processFinish` (141-170), `transferInput`/`transferOutput` (173-218), and `processContainerItem` (225-255, which charges held energy items). Not read beyond the outline.

## Not read yet

Insolator (block/machine TileInsolator, GuiInsolator, ContainerInsolator slots read: 0 and 1 with fertilizer lock at (32,26)/(56,26), outputs (116,26) and (116,53), charge (8,53)). Assembler (TileAssembler, ContainerAssembler 25-106, GuiAssembler). Process logic for crucible tick, transposer, precipitator, extruder, accumulator, charger, insolator, assembler. Old-only Auto Crafting, Ice Gen, Rock Gen, Water Gen. Redstone control modes. Energy formulas in `setParamsPower`. TEAugments tables. Side colours. Block ids. Recipe registration methods for every manager.
