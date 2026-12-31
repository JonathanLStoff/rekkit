---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: ccsensors-2-scaffold
labels:
- key:other-tests-engine-b
- mod:ccsensors
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# ccrustsensors: Second contract of sensor_network, reading_engine, basic_modules, card_registry

Write the 4 files in planning/mods/ccsensors.contract_b/ from the spec and the Java without opening .contract/, every outlined attribute with a scenario at its level. The rig (computer, controller, sensor on one colour) is the one of sensor_controller.json; another colour for each scenario. At a range of 3 and more the controller itself is a container in range. Q1, Q3, Q4 and Q7 to Q10 are not decided: test none of them. Read 'What makes a scenario fail by itself' in planning/harness.md first. Done: the files are valid JSON and every attribute is in a scenario's covers.

Size: ~140k tokens.
Covers: sensor_network, reading_engine, basic_modules, card_registry
Read first: spec 2.1 Sensor network and channels, 2.4 Reading engine, 2.5 World, Inventory and Proximity modules, 2.8 Card registry and the add-on API
Java: TileEntitySensorController#newChannel, BaseSensor#getReading, BaseSensor#getAvailableTargets, BaseSensor#getValuesEx
Files: planning/mods/ccsensors.contract_b/sensor_network.json, planning/mods/ccsensors.contract_b/reading_engine.json, planning/mods/ccsensors.contract_b/basic_modules.json, planning/mods/ccsensors.contract_b/card_registry.json

## Comments

### 2026-12-30T00:10:41Z · @test-smith

[test-smith] done: B side written from the Java for sensor_network (4 scenarios), reading_engine (12), basic_modules (7), card_registry (7); every outlined attribute is covered at its level. blank_transmitter_card.json corrected: BlockSensor's activation and SlotComputerSensor both want a damage above 0, so a sensor refuses a blank card, with no message and no screen. The A side was not opened. Nothing was played in the game.
Files: planning/mods/ccsensors.contract_b/sensor_network.json, planning/mods/ccsensors.contract_b/reading_engine.json, planning/mods/ccsensors.contract_b/basic_modules.json, planning/mods/ccsensors.contract_b/card_registry.json, planning/mods/ccsensors.contract_b/blank_transmitter_card.json
make contract-check MOD=ccrustsensors passes, but it reads only the A side. The B side was checked from a scratch copy (contract_check.py --contract): the only problem is magic_sensor_card without a level-2 scenario (Q8, not this ticket). | That check first crashed on remote_sensor.json and sensor_controller.json of contract_b, which hold 22 nested step lists each; they were flattened only in the scratch copy. | JAVA AGAINST THE OUTLINE 1: an empty search is never null, so 'No Available Targets.' is never said for it. BaseSensor#getReading says 'no results' and SensorModule_INV#getReading gives back nothing at all. Two scenarios expect that; a third expects 'No Available Targets.' for a chosen place with nothing there (spec 2.4.1; the original crashes). | JAVA AGAINST THE OUTLINE 2: SensorModule_INV declares its own sensorRange = 2, which hides BaseSensor's, so setSensorRange answers the new number but an Inventory card always looks 2 blocks far. The range scenarios therefore use the IndustrialCraft2 and Proximity cards. contract_b/sensor_controller.json, 'probe, range and target set, and the chest read (4)', finds a chest 4 blocks away with an Inventory card, which the original does not. | From the spec's port rules and not the Java, which crashes or differs: getSensorReading2 on a block target, targets of the chosen probe in getSensorReading, names as id paths, full ids in items and types, BiomeProbe at the sensor's own column. | Unproved until played: difficulty easy is set and not put back, fillbiome leaves plains, creatures' distance is read as a plain (not squared) distance as the spec says.

## Resolution

### 2026-12-30T00:10:41Z · @conductor

B side written from the Java for sensor_network (4 scenarios), reading_engine (12), basic_modules (7), card_registry (7); every outlined attribute is covered at its level. blank_transmitter_card.json
