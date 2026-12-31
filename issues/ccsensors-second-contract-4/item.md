---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: ccsensors-2-scaffold
labels:
- key:other-tests-modules-b
- mod:ccsensors
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# ccrustsensors: Second contract of machine_modules, disabled_modules, magic_module

Write the 3 files in planning/mods/ccsensors.contract_b/ from the spec and the Java without opening .contract/, every outlined attribute with a scenario at its level. One scenario for each other mod, with that mod in `with`. Keys and block ids are in 2.6; a value 9.2 calls `none` is not tested. Whether the Magic card is ported at all is Q8. Q1, Q3, Q4 and Q7 to Q10 are not decided: test none of them. Read 'What makes a scenario fail by itself' in planning/harness.md first. Done: the files are valid JSON and every attribute is in a scenario's covers.

Size: ~140k tokens.
Covers: machine_modules, disabled_modules, magic_module
Read first: spec 2.6 Modules for ported mods, 2.7 Modules for mods the pack lacks, 2.14 Magic module
Files: planning/mods/ccsensors.contract_b/machine_modules.json, planning/mods/ccsensors.contract_b/disabled_modules.json, planning/mods/ccsensors.contract_b/magic_module.json

## Comments

### 2026-12-30T00:30:46Z · @test-smith

[test-smith] done: B contracts written from the Java without opening the A side: machine_modules 14 scenarios, disabled_modules 6, magic_module 2. Every outlined attribute is covered at L4. Not played in game.
Files: planning/mods/ccsensors.contract_b/machine_modules.json, planning/mods/ccsensors.contract_b/disabled_modules.json, planning/mods/ccsensors.contract_b/magic_module.json
Generator: target/fleet/scratch/ccsensors-second-contract-4/gen.py
Spec against Java:
1. 2.6.3 totalMemory says 'each filled backplane'. SensorModule_RP2#getCustomValue counts every non-null entry of TileCPU.backplane, and TileCPU#refreshBackplane keeps every TileBackplane in the unbroken row, so a BARE backplane adds 8192 too. The row is refreshed only while the processor runs (TileCPU#n_), so one never started reads 8192 whatever is behind it. Own scenario, covers nothing: 'a bare backplane counts as memory too'. The halted case with memory behind it is not tested.
2. 2.6.3 'Kept as charge': TileBatteryBox.Charge is volts x 10 (0 to 1000); the port's charge is 4 to a volt. The reading must be charge / 4 x 10 (340 gives 850), not the stored number.
3. 2.6.1 says that with several combustion engines totalBurnTime can be another engine's. By BaseSensor#getValuesEx engine.liquidId is read, and saved, for the same engine just before, so in a normal reading each gets its own. Only a call that names :totalBurnTime alone can get a stale one. The wanted result (each its own) is the same and is tested.
4. 2.6.1 tankcapacity: the module looks for TileTank#getTankCapacity; the BuildCraft 2.2.14 in the archive (server build) has getCapacity (16000) and no getTankCapacity, so with that build the key would be left out. Which client build the pack had was not checked. The outline asks for the capacity, so 16000 is tested.
5. 2.14: a click with the Magic card is stopped only on a block with a block entity (SensorModule_Reflect#onUse returns true); on any other block it returns false and the block gets its click (a crafting table opens). 2.14 does not say so.
Q8 is open: magic_module follows the Java, needs ccrustsensors:magic_sensor_card to be registered, and does not set `reflect` (a settings step fails when the key is not in the file). Drop both scenarios if the card is dropped.
Not tested: maxheat (Q10), the values 9.2 calls none, and engine values 2.6.1 neither keeps nor calls none (maxEnergy, maxEnergyExtracted, energyStage, lastPower, isRedstonePowered).
The machines' starting data (state, stored, charge, fluids, energy) uses the names our four ports save today: a rename there breaks the set-up.

## Resolution

### 2026-12-30T00:30:46Z · @conductor

B contracts written from the Java without opening the A side: machine_modules 14 scenarios, disabled_modules 6, magic_module 2. Every outlined attribute is covered at L4. Not played in game.
