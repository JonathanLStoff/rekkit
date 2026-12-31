---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: ccsensors-2-scaffold
labels:
- key:items-tests-sensor-cards-1-a
- mod:ccsensors
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# ccrustsensors: Contracts (A): sensor-cards-1

The 6 files in planning/mods/ccsensors.contract/ are already written from the Java by the spec pass. Check each against the spec and the Java named here, scenario by scenario, and correct what is wrong; add nothing for show. A card for another mod's machines works only with that mod loaded: say with. Read 'What makes a scenario fail by itself' in planning/harness.md first. Done: make contract-check MOD=ccrustsensors OWNER=test-smith has nothing against them and every outlined attribute has a scenario.

Size: ~50k tokens.
Covers: blank_sensor_card, world_sensor_card, inventory_sensor_card, buildcraft_sensor_card, industrialcraft_sensor_card, forestry_sensor_card
Read first: spec 4.3 Sensor cards, 3.2 Clicks on the blocks, 7. Recipes
Java: ItemComputerSensorCard#onItemUseFirst, ItemComputerSensorCard#b
Files: planning/mods/ccsensors.contract/blank_sensor_card.json, planning/mods/ccsensors.contract/world_sensor_card.json, planning/mods/ccsensors.contract/inventory_sensor_card.json, planning/mods/ccsensors.contract/buildcraft_sensor_card.json, planning/mods/ccsensors.contract/industrialcraft_sensor_card.json, planning/mods/ccsensors.contract/forestry_sensor_card.json

## Comments

### 2026-12-29T23:36:01Z · @test-smith

[test-smith] done: Audited the 6 sensor-cards-1 contracts (12 scenarios) against the spec and the Java: sprite, stack size, durability, recipe, click and module slot all agree. No file changed. make contract-check MOD=ccrustsensors OWNER=test-smith: matches its contract (files only). The scenarios have not been played: the port has no content yet.
Checked: recipes in mod_ccSensors#load/addSensorCard, stack 32/16 in ItemComputerSensorCard, module slot 0 and BaseSensor#isUsable=false in BlockSensor#b/onItemUseFirst, tip 128+module. 'Tip goes back' to module=0 follows the spec's stated deviation (the original draws the empty sprite 127 after removal). Skipped on the lead's instruction: cargo test, e2e-gen; also not run: e2e-mod DRY_RUN. Question Q9 (a person's): these cards refuse a right-click on a sensor; the scenarios follow the Java. No attribute wording disagrees with the Java.

## Resolution

### 2026-12-29T23:36:01Z · @conductor

Audited the 6 sensor-cards-1 contracts (12 scenarios) against the spec and the Java: sprite, stack size, durability, recipe, click and module slot all agree. No file changed. make contract-check MOD=c
