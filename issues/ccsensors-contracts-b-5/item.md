---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: ccsensors-2-scaffold
labels:
- key:items-tests-sensor-cards-1-b
- mod:ccsensors
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# ccrustsensors: Contracts (B): sensor-cards-1

Write the 6 files in planning/mods/ccsensors.contract_b/ from the spec and the Java, every outlined attribute with a scenario at its level. A card for another mod's machines works only with that mod loaded: say with. Read 'What makes a scenario fail by itself' in planning/harness.md first. Done: the files are valid JSON and every attribute is in a scenario's covers.

Size: ~100k tokens.
Covers: blank_sensor_card, world_sensor_card, inventory_sensor_card, buildcraft_sensor_card, industrialcraft_sensor_card, forestry_sensor_card
Read first: spec 4.3 Sensor cards, 3.2 Clicks on the blocks, 7. Recipes
Java: ItemComputerSensorCard#onItemUseFirst, ItemComputerSensorCard#b
Files: planning/mods/ccsensors.contract_b/blank_sensor_card.json, planning/mods/ccsensors.contract_b/world_sensor_card.json, planning/mods/ccsensors.contract_b/inventory_sensor_card.json, planning/mods/ccsensors.contract_b/buildcraft_sensor_card.json, planning/mods/ccsensors.contract_b/industrialcraft_sensor_card.json, planning/mods/ccsensors.contract_b/forestry_sensor_card.json

## Comments

### 2026-12-29T23:39:16Z · @test-smith

[test-smith] done: B contracts of 6 sensor cards, 31 scenarios, written from the Java; every outlined attribute is covered at its level.
Files: planning/mods/ccsensors.contract_b/blank_sensor_card.json, planning/mods/ccsensors.contract_b/world_sensor_card.json, planning/mods/ccsensors.contract_b/inventory_sensor_card.json, planning/mods/ccsensors.contract_b/buildcraft_sensor_card.json, planning/mods/ccsensors.contract_b/industrialcraft_sensor_card.json, planning/mods/ccsensors.contract_b/forestry_sensor_card.json
Checked: JSON parses, covers/sprite/max_stack equal the outline. Not run: cargo test, e2e-gen, e2e-mod dry run (told to skip), no scenario was played. Assumed: sensor menu slot 300 is the module slot. Q9: written as the Java does (a right-click with a module card does nothing). Q6: the Forustry card is only tested as refused without forustry; nothing says what it does with Forustry loaded. The Java checks isDisabled only in the screen slot. The blank card right-clicked in the air crashes in the original (null module); a scenario wants nothing to happen.

## Resolution

### 2026-12-29T23:39:16Z · @conductor

B contracts of 6 sensor cards, 31 scenarios, written from the Java; every outlined attribute is covered at its level.
