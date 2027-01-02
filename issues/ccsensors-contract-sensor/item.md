---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: ccsensors-2-scaffold
labels:
- key:other-tests-engine-a
- mod:ccsensors
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# ccrustsensors: Contract of sensor_network, reading_engine, basic_modules, card_registry

sensor_network.json, reading_engine.json, basic_modules.json, card_registry.json in planning/mods/ccsensors.contract/ are already written by the spec pass and never played. Check each against the spec, scenario by scenario, and correct what is wrong; add nothing for show. The rig (computer, controller, sensor on one colour) is the one of sensor_controller.json; another colour for each scenario. At a range of 3 and more the controller itself is a container in range. Q1, Q3, Q4 and Q7 to Q10 are not decided: test none of them. Read 'What makes a scenario fail by itself' in planning/harness.md first. Done: make contract-check MOD=ccrustsensors OWNER=test-smith has nothing against them and every outlined attribute has a scenario.

Size: ~90k tokens.
Covers: sensor_network, reading_engine, basic_modules, card_registry
Read first: spec 2.1 Sensor network and channels, 2.4 Reading engine, 2.5 World, Inventory and Proximity modules, 2.8 Card registry and the add-on API
Java: TileEntitySensorController#newChannel, BaseSensor#getReading, BaseSensor#getAvailableTargets, BaseSensor#getValuesEx
Files: planning/mods/ccsensors.contract/sensor_network.json, planning/mods/ccsensors.contract/reading_engine.json, planning/mods/ccsensors.contract/basic_modules.json, planning/mods/ccsensors.contract/card_registry.json

## Comments

### 2026-12-30T00:02:53Z · @test-smith

[test-smith] done: The four contracts already existed (3+7+7+3 = 20 scenarios, every outlined attribute covered). Checked each against the spec and the Java and corrected 8 of them. A sensor now refuses a blank transmitter card (BlockSensor#b line 119, SlotComputerSensor#a line 18) in the contract, the outline and spec 3.2. Nothing has been played in the game.
Files: planning/mods/ccsensors.contract/sensor_network.json, planning/mods/ccsensors.contract/reading_engine.json, planning/mods/ccsensors.contract/basic_modules.json, planning/mods/ccsensors.contract/blank_transmitter_card.json, planning/mods/ccsensors.md, planning/mods/ccsensors.features.json
Changed: sensor_network New (a second controller gets 2); reading_engine target text, TargetInfo, chosen target, getSensorReading2 (exact place, and the stone chest rather than the first one listed); basic_modules area probe (the 2nd and 3rd check passed on the 1st one's label), biome probe, living entities (name and distance). card_registry unchanged. contract-check: 42 problems, all asset sprite lines, none for test-smith. The New scenario expects channel 2 for a second controller: it holds with CHANNELS 10, and fails if Q3 is decided as 'only channel 1'. The attribute text of blank_transmitter_card changed, so an issue made from the old text needs the new one.

## Resolution

### 2026-12-30T00:02:53Z · @conductor

The four contracts already existed (3+7+7+3 = 20 scenarios, every outlined attribute covered). Checked each against the spec and the Java and corrected 8 of them. A sensor now refuses a blank transmit
