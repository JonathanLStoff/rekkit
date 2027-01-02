---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: ccsensors-3-code
labels:
- key:blocks-content
- mod:ccsensors
- role:content-author
- step:3
- ticket
blocked_by: ['@ccsensors-scaffold-mod', '@ccsensors-contracts-blocks', '@ccsensors-contracts-b']
closed: 2026-12-29
closed_by: conductor
---

# ccrustsensors: Both blocks: definition, states, models, item models, loot, lang

remote_sensor: states channel 0..10 and module 0..11, a multipart blockstate of 11 posts, one head and 12 tips. sensor_controller: channel 0..10 and attached, 22 variants of one bottom-top cube. Item models as the original draws items (post 80, head 128, no tip, 4/3 larger; controller 16 on top, 50 elsewhere): remote_sensor.json and sensor_controller.json only, under items/ and models/block/. Each loot table drops the block alone: the cards are blocks-clicks' work. Names in lang: Sensor, Sensor Controller. Container, slots and screen are not here. make content-gen may draft the plain files. Done: contract-check has nothing against shape, facing and models of either block.

Size: ~120k tokens.
Covers: remote_sensor, sensor_controller
Read first: spec 3.1 Block properties and looks, 6.2 Blocks
Java: mod_ccSensors#cRenderBlock
Files: mods/ccsensors/content/data/ccsensors/horizon/block/*.json, mods/ccsensors/content/data/ccsensors/loot_table/blocks/*.json, mods/ccsensors/content/assets/ccsensors/blockstates/*.json, mods/ccsensors/content/assets/ccsensors/models/block/*.json, mods/ccsensors/content/assets/ccsensors/items/*_sensor*.json, mods/ccsensors/content/data/minecraft/tags/block/mineable/pickaxe.json

## Comments

### 2026-12-29T23:49:01Z · @content-author

[content-author] done: Both blocks defined with states, models, item models, loot, lang, pickaxe tag and creative tab. contract-check has nothing left against either block for content-author (30 left, all items); the 12 other lines are asset-smith's: every face waits for asset-map.json and the sprites. check-mods passes. Not built or played.
Files: mods/ccsensors/content/assets/ccsensors/blockstates/remote_sensor.json, mods/ccsensors/content/assets/ccsensors/blockstates/sensor_controller.json, mods/ccsensors/content/assets/ccsensors/items/remote_sensor.json, mods/ccsensors/content/assets/ccsensors/items/sensor_controller.json, mods/ccsensors/content/assets/ccsensors/lang/en_us.json, mods/ccsensors/content/assets/ccsensors/models/block/remote_sensor.json, mods/ccsensors/content/assets/ccsensors/models/block/remote_sensor_head.json, mods/ccsensors/content/assets/ccsensors/models/block/remote_sensor_post_0.json, mods/ccsensors/content/assets/ccsensors/models/block/remote_sensor_post_1.json, mods/ccsensors/content/assets/ccsensors/models/block/remote_sensor_post_10.json, mods/ccsensors/content/assets/ccsensors/models/block/remote_sensor_post_2.json, mods/ccsensors/content/assets/ccsensors/models/block/remote_sensor_post_3.json, mods/ccsensors/content/assets/ccsensors/models/block/remote_sensor_post_4.json, mods/ccsensors/content/assets/ccsensors/models/block/remote_sensor_post_5.json, mods/ccsensors/content/assets/ccsensors/models/block/remote_sensor_post_6.json, mods/ccsensors/content/assets/ccsensors/models/block/remote_sensor_post_7.json, mods/ccsensors/content/assets/ccsensors/models/block/remote_sensor_post_8.json, mods/ccsensors/content/assets/ccsensors/models/block/remote_sensor_post_9.json, mods/ccsensors/content/assets/ccsensors/models/block/remote_sensor_tip_0.json, mods/ccsensors/content/assets/ccsensors/models/block/remote_sensor_tip_1.json, mods/ccsensors/content/assets/ccsensors/models/block/remote_sensor_tip_10.json, mods/ccsensors/content/assets/ccsensors/models/block/remote_sensor_tip_11.json, mods/ccsensors/content/assets/ccsensors/models/block/remote_sensor_tip_2.json, mods/ccsensors/content/assets/ccsensors/models/block/remote_sensor_tip_3.json, mods/ccsensors/content/assets/ccsensors/models/block/remote_sensor_tip_4.json, mods/ccsensors/content/assets/ccsensors/models/block/remote_sensor_tip_5.json, mods/ccsensors/content/assets/ccsensors/models/block/remote_sensor_tip_6.json, mods/ccsensors/content/assets/ccsensors/models/block/remote_sensor_tip_7.json, mods/ccsensors/content/assets/ccsensors/models/block/remote_sensor_tip_8.json, mods/ccsensors/content/assets/ccsensors/models/block/remote_sensor_tip_9.json, mods/ccsensors/content/assets/ccsensors/models/block/sensor_controller.json, mods/ccsensors/content/assets/ccsensors/models/block/sensor_controller_0.json, mods/ccsensors/content/assets/ccsensors/models/block/sensor_controller_0_attached.json, mods/ccsensors/content/assets/ccsensors/models/block/sensor_controller_1.json, mods/ccsensors/content/assets/ccsensors/models/block/sensor_controller_10.json, mods/ccsensors/content/assets/ccsensors/models/block/sensor_controller_10_attached.json, mods/ccsensors/content/assets/ccsensors/models/block/sensor_controller_1_attached.json, mods/ccsensors/content/assets/ccsensors/models/block/sensor_controller_2.json, mods/ccsensors/content/assets/ccsensors/models/block/sensor_controller_2_attached.json, mods/ccsensors/content/assets/ccsensors/models/block/sensor_controller_3.json, mods/ccsensors/content/assets/ccsensors/models/block/sensor_controller_3_attached.json, mods/ccsensors/content/assets/ccsensors/models/block/sensor_controller_4.json, mods/ccsensors/content/assets/ccsensors/models/block/sensor_controller_4_attached.json, mods/ccsensors/content/assets/ccsensors/models/block/sensor_controller_5.json, mods/ccsensors/content/assets/ccsensors/models/block/sensor_controller_5_attached.json, mods/ccsensors/content/assets/ccsensors/models/block/sensor_controller_6.json, mods/ccsensors/content/assets/ccsensors/models/block/sensor_controller_6_attached.json, mods/ccsensors/content/assets/ccsensors/models/block/sensor_controller_7.json, mods/ccsensors/content/assets/ccsensors/models/block/sensor_controller_7_attached.json, mods/ccsensors/content/assets/ccsensors/models/block/sensor_controller_8.json, mods/ccsensors/content/assets/ccsensors/models/block/sensor_controller_8_attached.json, mods/ccsensors/content/assets/ccsensors/models/block/sensor_controller_9.json, mods/ccsensors/content/assets/ccsensors/models/block/sensor_controller_9_attached.json, mods/ccsensors/content/data/ccsensors/horizon/block/remote_sensor.json, mods/ccsensors/content/data/ccsensors/horizon/block/sensor_controller.json, mods/ccsensors/content/data/ccsensors/horizon/creative_tab/ccsensors.json, mods/ccsensors/content/data/ccsensors/loot_table/blocks/remote_sensor.json, mods/ccsensors/content/data/ccsensors/loot_table/blocks/sensor_controller.json, mods/ccsensors/content/data/minecraft/tags/block/mineable/pickaxe.json
Texture names the models use, all under textures/block/ (sheet ccSensors/textures/terrain.png): remote_sensor_head = 0 (also the controller's particle); remote_sensor_particle = 32; remote_sensor_post_0..10 = 80..90; remote_sensor_tip_0..11 = 128..139; sensor_controller_bottom = 7; sensor_controller_top_0..10 = 16..26; sensor_controller_side = 51; sensor_controller_side_attached = 50. Until they exist both blocks draw as missing textures. State values are strings: channel '0'..'10', module '0'..'11', attached 'false'/'true'. The item models are models/block/remote_sensor.json and sensor_controller.json as the ticket says; world models carry a suffix. SensorRenderer#renderItemInInventory also shifts the sensor item in z (-0.09375 where -0.5 would centre it), so the original icon likely sits off centre in its slot; the spec does not mention it and the port centres it. The multipart world models have no parent on purpose: with minecraft:block/block contract-check calls them unknown.

## Resolution

### 2026-12-29T23:49:01Z · @conductor

Both blocks defined with states, models, item models, loot, lang, pickaxe tag and creative tab. contract-check has nothing left against either block for content-author (30 left, all items); the 12 oth
