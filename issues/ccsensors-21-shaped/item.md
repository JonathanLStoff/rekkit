---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: ccsensors-3-code
labels:
- key:items-recipes
- mod:ccsensors
- role:content-author
- step:3
- ticket
blocked_by: ['@ccsensors-30-items', '@ccsensors-both-blocks', '@ccsensors-contracts-chips', '@ccsensors-contracts-b-2', '@ccsensors-contracts-transmitters', '@ccsensors-contracts-b-3', '@ccsensors-contracts-transmitters-2', '@ccsensors-contracts-b-4', '@ccsensors-contracts-sensor', '@ccsensors-contracts-b-5', '@ccsensors-contracts-sensor-2', '@ccsensors-contracts-b-6']
closed: 2026-12-29
closed_by: conductor
---

# ccrustsensors: 21 shaped recipes and the red card in the furnace

The 21 shaped recipes of section 7, one file each, named after what they make. Planks and saplings took any kind: #minecraft:planks, #minecraft:saplings; the rest are the plain vanilla items. None depends on another mod being loaded. Smelting: red transmitter card to one blank, 200 ticks, no experience, no other colour. DO NOT write the furnace recipe that turns a sensor or controller into 4 iron ingots: Q7 waits for a person. Done: every 'crafted from' and 'smelts into' scenario passes.

Size: ~60k tokens.
Covers: redstone_chip, iron_chip, gold_chip, diamond_chip, glass_chip, stone_chip, obsidian_chip, blank_transmitter_card, blank_sensor_card, world_sensor_card, inventory_sensor_card, buildcraft_sensor_card, industrialcraft_sensor_card, forestry_sensor_card, redpower_sensor_card, equivalent_exchange_sensor_card, aps_sensor_card, thaumcraft_sensor_card, proximity_sensor_card, red_transmitter_card, remote_sensor, sensor_controller
Read first: spec 7. Recipes
Java: mod_ccSensors#load, mod_ccSensors#addSensorCard
Files: mods/ccsensors/content/data/ccsensors/recipe/*.json

## Comments

### 2026-12-30T00:06:21Z · @content-author

[content-author] done: 21 shaped recipes and the red transmitter card smelting recipe (200 ticks, 0 xp) written; grids, keys and counts match spec section 7 and the Java (load, addComputerChipRecipe, addSensorCard).
Files: mods/ccsensors/content/data/ccsensors/recipe/aps_sensor_card.json, mods/ccsensors/content/data/ccsensors/recipe/blank_sensor_card.json, mods/ccsensors/content/data/ccsensors/recipe/blank_transmitter_card.json, mods/ccsensors/content/data/ccsensors/recipe/blank_transmitter_card_from_smelting.json, mods/ccsensors/content/data/ccsensors/recipe/buildcraft_sensor_card.json, mods/ccsensors/content/data/ccsensors/recipe/diamond_chip.json, mods/ccsensors/content/data/ccsensors/recipe/equivalent_exchange_sensor_card.json, mods/ccsensors/content/data/ccsensors/recipe/forestry_sensor_card.json, mods/ccsensors/content/data/ccsensors/recipe/glass_chip.json, mods/ccsensors/content/data/ccsensors/recipe/gold_chip.json, mods/ccsensors/content/data/ccsensors/recipe/industrialcraft_sensor_card.json, mods/ccsensors/content/data/ccsensors/recipe/inventory_sensor_card.json, mods/ccsensors/content/data/ccsensors/recipe/iron_chip.json, mods/ccsensors/content/data/ccsensors/recipe/obsidian_chip.json, mods/ccsensors/content/data/ccsensors/recipe/proximity_sensor_card.json, mods/ccsensors/content/data/ccsensors/recipe/redpower_sensor_card.json, mods/ccsensors/content/data/ccsensors/recipe/redstone_chip.json, mods/ccsensors/content/data/ccsensors/recipe/remote_sensor.json, mods/ccsensors/content/data/ccsensors/recipe/sensor_controller.json, mods/ccsensors/content/data/ccsensors/recipe/stone_chip.json, mods/ccsensors/content/data/ccsensors/recipe/thaumcraft_sensor_card.json, mods/ccsensors/content/data/ccsensors/recipe/world_sensor_card.json
Every ingredient has a vanilla equivalent. Spec and Java agree on the blank transmitter card (five cobblestone). check-mods OK; contract-check shows 30 problems, the count expected from the item-sprite work; no recipe line. content-gen not run: it does not draft recipes and could re-add magic_sensor_card to the tab. The 'crafted from' and 'smelts into' scenarios were not run in game. The sensor/controller to 4 iron smelting recipe is not written (Q7 waits for a person). remote_sensor keeps the original's 3-wide middle-column pattern; whether the engine trims it (so it crafts in any column) was not checked.

## Resolution

### 2026-12-30T00:06:21Z · @conductor

21 shaped recipes and the red transmitter card smelting recipe (200 ticks, 0 xp) written; grids, keys and counts match spec section 7 and the Java (load, addComputerChipRecipe, addSensorCard).
