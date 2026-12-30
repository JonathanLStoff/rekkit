---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: ccsensors-2-scaffold
labels:
- key:items-tests-sensor-cards-2-a
- mod:ccsensors
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# ccrustsensors: Contracts (A): sensor-cards-2

The 6 files in planning/mods/ccsensors.contract/ are already written from the Java by the spec pass. Check each against the spec and the Java named here, scenario by scenario, and correct what is wrong; add nothing for show. A card for another mod's machines works only with that mod loaded: say with. The Magic card has nothing a player sees (Q8). Read 'What makes a scenario fail by itself' in planning/harness.md first. Done: make contract-check MOD=ccrustsensors OWNER=test-smith has nothing against them and every outlined attribute has a scenario.

Size: ~50k tokens.
Covers: redpower_sensor_card, equivalent_exchange_sensor_card, aps_sensor_card, thaumcraft_sensor_card, proximity_sensor_card, magic_sensor_card
Read first: spec 4.3 Sensor cards, 3.2 Clicks on the blocks, 7. Recipes
Java: ItemComputerSensorCard#onItemUseFirst, ItemComputerSensorCard#b
Files: planning/mods/ccsensors.contract/redpower_sensor_card.json, planning/mods/ccsensors.contract/equivalent_exchange_sensor_card.json, planning/mods/ccsensors.contract/aps_sensor_card.json, planning/mods/ccsensors.contract/thaumcraft_sensor_card.json, planning/mods/ccsensors.contract/proximity_sensor_card.json, planning/mods/ccsensors.contract/magic_sensor_card.json

## Comments

### 2026-12-29T23:39:18Z · @test-smith

[test-smith] done: Audited the 6 sensor-cards-2 contracts (9 scenarios) against the spec and the Java: sprite, stack size, durability, recipe grid and counts, click behaviour. All match; no file changed. contract-check OWNER=test-smith: ccrustsensors matches its contract.
Checked, unchanged: redpower, equivalent_exchange, aps, thaumcraft, proximity, magic _sensor_card.json. The RedPower2 and EquivalentExchange tip scenarios run with rustpower_2 / equivalent_rust_2. Nothing has been played: the mod has no content yet. Skipped: cargo test, e2e-gen and e2e-mod DRY_RUN (lead's instruction). Q9 (a person's): module cards other than Proximity and Magic answer the click themselves (BaseSensor#isUsable), so they do not go into a sensor by right-click; the `use` text says so, but no outlined attribute covers it, so no scenario tests it in these files. Q8 (a person's): the Magic card has no attribute and no scenario.

## Resolution

### 2026-12-29T23:39:18Z · @conductor

Audited the 6 sensor-cards-2 contracts (9 scenarios) against the spec and the Java: sprite, stack size, durability, recipe grid and counts, click behaviour. All match; no file changed. contract-check
