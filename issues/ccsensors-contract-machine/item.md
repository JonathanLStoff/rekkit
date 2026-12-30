---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: ccsensors-2-scaffold
labels:
- key:other-tests-modules-a
- mod:ccsensors
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# ccrustsensors: Contract of machine_modules, disabled_modules, magic_module

machine_modules.json, disabled_modules.json, magic_module.json in planning/mods/ccsensors.contract/ are already written by the spec pass and never played. Check each against the spec, scenario by scenario, and correct what is wrong; add nothing for show. One scenario for each other mod, with that mod in `with`. Keys and block ids are in 2.6; a value 9.2 calls `none` is not tested. Whether the Magic card is ported at all is Q8. Q1, Q3, Q4 and Q7 to Q10 are not decided: test none of them. Read 'What makes a scenario fail by itself' in planning/harness.md first. Done: make contract-check MOD=ccrustsensors OWNER=test-smith has nothing against them and every outlined attribute has a scenario.

Size: ~90k tokens.
Covers: machine_modules, disabled_modules, magic_module
Read first: spec 2.6 Modules for ported mods, 2.7 Modules for mods the pack lacks, 2.14 Magic module
Files: planning/mods/ccsensors.contract/machine_modules.json, planning/mods/ccsensors.contract/disabled_modules.json, planning/mods/ccsensors.contract/magic_module.json

## Comments

### 2026-12-30T00:16:31Z · @test-smith

[test-smith] done: machine_modules 7 scenarios corrected, disabled_modules 1 corrected, magic_module 1 corrected, magic_sensor_card 1 level-2 written. make contract-check MOD=ccrustsensors: 0 problems. No scenario was played in a game.
Files: planning/mods/ccsensors.contract/machine_modules.json, planning/mods/ccsensors.contract/disabled_modules.json, planning/mods/ccsensors.contract/magic_module.json, planning/mods/ccsensors.contract/magic_sensor_card.json
Fixed: (1) engines and condenser checked label =true several times in a row, so a later check could pass on the earlier label; each check now has its own word. (2) Checks a constant would pass now read values the scenario sets: tank 5000 mB, batbox 20000 EU next to an mfe (tiers 1 and 2), reactor heat 3000 with 2 chambers, battery box stored 3000, cpu stopped/8192 then running/16384 with one ram_module, condenser scaled_energy 12345. (3) disabled_modules used /item replace, which bypasses the slot; the Java refuses only in SlotComputerSensor#a, so it now clicks the cards into the screen slot, with the World card as the control.
Other mods' ids, all confirmed present as blockstates or block files and listed in each scenario's needs: buildrust:engine_wood/engine_stone/engine_iron/tank; inrustrialcraft_2:batbox/mfe/nuclear_reactor/reactor_chamber; rustpower_2:cpu/ram_module/battery_box; equivalent_rust_2:energy_condenser. None missing.
Spec vs Java 1, Charge: spec 2.6.3 keeps Charge as the port's `charge`. Java TileBatteryBox#g: 'this.Charge = (int)(this.cond.getVoltage() * 10.0)' (0 to 1000). The port's `charge` is the conductor's charge (capacitance 4, so 320 is Charge 800). The scenario wants 700 to 900; a port that gives the raw `charge` fails it, rightly.
Spec vs Java 2, memory: spec says '8192 more for each filled backplane'. Java SensorModule_RP2#getCustomValue counts every non-null TileCPU.backplane entry, which TileCPU#refreshBackplane fills with any TileBackplane, a bare one included, and only while the processor runs. The scenario uses one ram_module on a running cpu, where both readings agree.
Spec vs Java 3, tank: SensorModule_BC asks TileTank for getTankCapacity; the decompiled BuildCraft 2.2.14 has getCapacity() and no hit for getTankCapacity, so the original may have left tankcapacity out in this pack. The outline attribute wants it, so the scenario keeps 16000.
Spec vs Java 4, maxheat (Q10): the listed field maxheat is read as a plain field and java-find of 'maxheat' in the IC2 sources (a later IC2 version) shows no such reactor field. Not tested.
The RedPower and IC2 decompiles read here are newer than the 1.2.5 ones, so those field facts are inferred for 1.2.5.
Magic card (Q8): magic_sensor_card's level-2 scenario follows SensorModule_Reflect#onUse, which answers false where there is no block entity, so a crafting table opens. The port stops the click on every block (mods/ccsensors/src/cards.rs, click), so this scenario is EXPECTED TO FAIL until Q8 is decided. The brief said to test no Q8 matter; the lead's order to write it was followed. With reflect off the Java never registers the card. Its covers is empty: features.json has no attribute for it.
The brief's cargo test and e2e commands were not run, as ordered.

## Resolution

### 2026-12-30T00:16:31Z · @conductor

machine_modules 7 scenarios corrected, disabled_modules 1 corrected, magic_module 1 corrected, magic_sensor_card 1 level-2 written. make contract-check MOD=ccrustsensors: 0 problems. No scenario was playe
