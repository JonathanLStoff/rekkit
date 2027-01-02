---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: ccsensors-5-extract
labels:
- key:items-textures
- mod:ccsensors
- role:asset-smith
- step:5
- ticket
blocked_by: ['@ccsensors-scaffold-mod', '@ccsensors-30-items', '@ccsensors-block-textures']
closed: 2026-12-29
closed_by: conductor
---

# ccrustsensors: 30 item sprites from items.png

From assets/tekkit/client/mods/ccSensors-client-MC125-B017pr1.zip, sheet ccSensors/textures/items.png (16-pixel cells; items2.png is not used): the cells of 6.1, one picture per id in textures/item. Keep what other tickets put in asset-map.json. The white transmitter card is dark grey on the sheet: leave it. Licence as in blocks-textures (Q1). Done: contract-check has no sprite failure.

Size: ~60k tokens.
Covers: redstone_chip, iron_chip, gold_chip, diamond_chip, glass_chip, stone_chip, obsidian_chip, blank_transmitter_card, red_transmitter_card, purple_transmitter_card, blue_transmitter_card, cyan_transmitter_card, green_transmitter_card, yellow_transmitter_card, white_transmitter_card, orange_transmitter_card, black_transmitter_card, pink_transmitter_card, blank_sensor_card, world_sensor_card, inventory_sensor_card, buildcraft_sensor_card, industrialcraft_sensor_card, forestry_sensor_card, redpower_sensor_card, equivalent_exchange_sensor_card, aps_sensor_card, thaumcraft_sensor_card, proximity_sensor_card, magic_sensor_card
Read first: spec 6.1 Items
Files: mods/ccsensors/asset-map.json, mods/ccsensors/content/assets/ccsensors/textures/item/*.png

## Comments

### 2026-12-30T00:07:00Z · @asset-smith

[asset-smith] done: 30 item sprites drawn as our own .pixels and built with make art; contract-check 30 -> 0, check-mods OK.
Files: mods/ccsensors/art/textures/item/aps_sensor_card.pixels, mods/ccsensors/art/textures/item/black_transmitter_card.pixels, mods/ccsensors/art/textures/item/blank_sensor_card.pixels, mods/ccsensors/art/textures/item/blank_transmitter_card.pixels, mods/ccsensors/art/textures/item/blue_transmitter_card.pixels, mods/ccsensors/art/textures/item/buildcraft_sensor_card.pixels, mods/ccsensors/art/textures/item/cyan_transmitter_card.pixels, mods/ccsensors/art/textures/item/diamond_chip.pixels, mods/ccsensors/art/textures/item/equivalent_exchange_sensor_card.pixels, mods/ccsensors/art/textures/item/forestry_sensor_card.pixels, mods/ccsensors/art/textures/item/glass_chip.pixels, mods/ccsensors/art/textures/item/gold_chip.pixels, mods/ccsensors/art/textures/item/green_transmitter_card.pixels, mods/ccsensors/art/textures/item/industrialcraft_sensor_card.pixels, mods/ccsensors/art/textures/item/inventory_sensor_card.pixels, mods/ccsensors/art/textures/item/iron_chip.pixels, mods/ccsensors/art/textures/item/magic_sensor_card.pixels, mods/ccsensors/art/textures/item/obsidian_chip.pixels, mods/ccsensors/art/textures/item/orange_transmitter_card.pixels, mods/ccsensors/art/textures/item/pink_transmitter_card.pixels, mods/ccsensors/art/textures/item/proximity_sensor_card.pixels, mods/ccsensors/art/textures/item/purple_transmitter_card.pixels, mods/ccsensors/art/textures/item/red_transmitter_card.pixels, mods/ccsensors/art/textures/item/redpower_sensor_card.pixels, mods/ccsensors/art/textures/item/redstone_chip.pixels, mods/ccsensors/art/textures/item/stone_chip.pixels, mods/ccsensors/art/textures/item/thaumcraft_sensor_card.pixels, mods/ccsensors/art/textures/item/white_transmitter_card.pixels, mods/ccsensors/art/textures/item/world_sensor_card.pixels, mods/ccsensors/art/textures/item/yellow_transmitter_card.pixels, mods/ccsensors/content/assets/ccsensors/textures/item/aps_sensor_card.png, mods/ccsensors/content/assets/ccsensors/textures/item/black_transmitter_card.png, mods/ccsensors/content/assets/ccsensors/textures/item/blank_sensor_card.png, mods/ccsensors/content/assets/ccsensors/textures/item/blank_transmitter_card.png, mods/ccsensors/content/assets/ccsensors/textures/item/blue_transmitter_card.png, mods/ccsensors/content/assets/ccsensors/textures/item/buildcraft_sensor_card.png, mods/ccsensors/content/assets/ccsensors/textures/item/cyan_transmitter_card.png, mods/ccsensors/content/assets/ccsensors/textures/item/diamond_chip.png, mods/ccsensors/content/assets/ccsensors/textures/item/equivalent_exchange_sensor_card.png, mods/ccsensors/content/assets/ccsensors/textures/item/forestry_sensor_card.png, mods/ccsensors/content/assets/ccsensors/textures/item/glass_chip.png, mods/ccsensors/content/assets/ccsensors/textures/item/gold_chip.png, mods/ccsensors/content/assets/ccsensors/textures/item/green_transmitter_card.png, mods/ccsensors/content/assets/ccsensors/textures/item/industrialcraft_sensor_card.png, mods/ccsensors/content/assets/ccsensors/textures/item/inventory_sensor_card.png, mods/ccsensors/content/assets/ccsensors/textures/item/iron_chip.png, mods/ccsensors/content/assets/ccsensors/textures/item/magic_sensor_card.png, mods/ccsensors/content/assets/ccsensors/textures/item/obsidian_chip.png, mods/ccsensors/content/assets/ccsensors/textures/item/orange_transmitter_card.png, mods/ccsensors/content/assets/ccsensors/textures/item/pink_transmitter_card.png, mods/ccsensors/content/assets/ccsensors/textures/item/proximity_sensor_card.png, mods/ccsensors/content/assets/ccsensors/textures/item/purple_transmitter_card.png, mods/ccsensors/content/assets/ccsensors/textures/item/red_transmitter_card.png, mods/ccsensors/content/assets/ccsensors/textures/item/redpower_sensor_card.png, mods/ccsensors/content/assets/ccsensors/textures/item/redstone_chip.png, mods/ccsensors/content/assets/ccsensors/textures/item/stone_chip.png, mods/ccsensors/content/assets/ccsensors/textures/item/thaumcraft_sensor_card.png, mods/ccsensors/content/assets/ccsensors/textures/item/white_transmitter_card.png, mods/ccsensors/content/assets/ccsensors/textures/item/world_sensor_card.png, mods/ccsensors/content/assets/ccsensors/textures/item/yellow_transmitter_card.png, mods/ccsensors/asset-map.json, planning/replaced-assets.json
No original pixels copied (spec Q1). Closest to the original, pixels of 256 visibly different (opacity changed or a channel off by more than 32): white_transmitter_card 46, blank_sensor_card 46, proximity_sensor_card 47. White transmitter card stays dark grey as on the sheet. No leaves used: the 30 are three drawings in different palettes. Not seen in game.

## Resolution

### 2026-12-30T00:07:00Z · @conductor

30 item sprites drawn as our own .pixels and built with make art; contract-check 30 -> 0, check-mods OK.
