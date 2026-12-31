---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: ccsensors-2-scaffold
labels:
- key:items-tests-sensor-cards-2-b
- mod:ccsensors
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# ccrustsensors: Contracts (B): sensor-cards-2

Write the 6 files in planning/mods/ccsensors.contract_b/ from the spec and the Java, every outlined attribute with a scenario at its level. A card for another mod's machines works only with that mod loaded: say with. The Magic card has nothing a player sees (Q8). Read 'What makes a scenario fail by itself' in planning/harness.md first. Done: the files are valid JSON and every attribute is in a scenario's covers.

Size: ~100k tokens.
Covers: redpower_sensor_card, equivalent_exchange_sensor_card, aps_sensor_card, thaumcraft_sensor_card, proximity_sensor_card, magic_sensor_card
Read first: spec 4.3 Sensor cards, 3.2 Clicks on the blocks, 7. Recipes
Java: ItemComputerSensorCard#onItemUseFirst, ItemComputerSensorCard#b
Files: planning/mods/ccsensors.contract_b/redpower_sensor_card.json, planning/mods/ccsensors.contract_b/equivalent_exchange_sensor_card.json, planning/mods/ccsensors.contract_b/aps_sensor_card.json, planning/mods/ccsensors.contract_b/thaumcraft_sensor_card.json, planning/mods/ccsensors.contract_b/proximity_sensor_card.json, planning/mods/ccsensors.contract_b/magic_sensor_card.json

## Comments

### 2026-12-29T23:45:08Z · @test-smith

[test-smith] done: Six B contract files written from the spec and the Java, 13 scenarios. They parse, and each file's covers equal its outlined attributes; sprite, stack size and durability match the outline. None was played in the game.
Files: planning/mods/ccsensors.contract_b/redpower_sensor_card.json, planning/mods/ccsensors.contract_b/equivalent_exchange_sensor_card.json, planning/mods/ccsensors.contract_b/aps_sensor_card.json, planning/mods/ccsensors.contract_b/thaumcraft_sensor_card.json, planning/mods/ccsensors.contract_b/proximity_sensor_card.json, planning/mods/ccsensors.contract_b/magic_sensor_card.json
Skipped as told: cargo test, e2e-gen; the e2e-mod dry run was not run either. Module slot taken as menu slot 300, as in the other B files. RedPower2 and EquivalentExchange: tip scenario with rustpower_2 / equivalent_rust_2, refusal scenario without it. APS and Thaumcraft 2: refusal scenario has no 'without', since no port of those mods exists to name; the slot always refuses them. Q8 (person): the Magic card has no outlined attribute, so its scenarios list is empty; the original registers it only with reflect=true. Q9 (person): RedPower2, EquivalentExchange, APS and TC2 cards stop a right-click before the block sees it; recorded in 'use' only, no scenario, as it is not an outlined attribute. Writer A was not read.

## Resolution

### 2026-12-29T23:45:08Z · @conductor

Six B contract files written from the spec and the Java, 13 scenarios. They parse, and each file's covers equal its outlined attributes; sprite, stack size and durability match the outline. None was p
