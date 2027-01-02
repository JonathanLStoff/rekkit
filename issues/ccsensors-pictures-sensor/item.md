---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: ccsensors-5-extract
labels:
- key:block_entities-screen-art
- mod:ccsensors
- role:asset-smith
- step:5
- ticket
blocked_by: ['@ccsensors-scaffold-mod']
closed: 2026-12-29
closed_by: conductor
---

# ccrustsensors: Pictures of the sensor and controller screens

The two 256 x 256 backgrounds: `ccSensors/gui/gui_term256b2.png` (sensor, two card slots) and `gui_term256b1.png` (controller, one). The archive has no licence (Q1), so our own drawing of the same layout: black screen (5, 5) to (250, 180) in a grey frame, the card slots with their small pictures at (10, 186) and (36, 186), the hotbar tray at y 220. The five other pictures in that folder belong to screens that never open. Done: both pictures in place and in the asset map, slot frames on the contract's slot positions.

Size: ~60k tokens.
Covers: block_screens
Read first: spec 2.9.1 Remote sensor screen, 2.9.2 Controller screen
Files: mods/ccsensors/content/assets/ccsensors/textures/gui/remote_sensor.png, mods/ccsensors/content/assets/ccsensors/textures/gui/sensor_controller.png, mods/ccsensors/asset-map.json

## Comments

### 2026-12-29T23:58:32Z · @asset-smith

[asset-smith] done: Both 256x256 screen backgrounds are drawn by us in art/gui.json (plus art/icons.json) to the original's layout, built with make art and recorded in asset-map.json as generated.
Files: mods/ccsensors/content/assets/ccsensors/textures/gui/remote_sensor.png, mods/ccsensors/content/assets/ccsensors/textures/gui/sensor_controller.png, mods/ccsensors/asset-map.json, mods/ccsensors/art/gui.json, mods/ccsensors/art/icons.json
Launch message asked for the original's pixels; the brief and Q1 say own art because the archive has no licence, so the brief was followed and no original pixels ship. Differences from the original: bevelled panel edge, square corners instead of cut ones, no green line under the card slots, own slot pictures. Card slot frames start at (10,186) and (35,186) as in the original picture; the contract's slots are (10,186) and (36,186), so items sit up to 1 px off the frame's inside, as in the original. contract-check stays at 42, all block/item sprites of ccsensors-block-textures; asset-map.json now names the archive, so those lines now name the missing texture instead of the missing sheet. check-mods passes; COMPLETE=1 still fails on 70 missing assets. Not seen in game. Side effect: scripts/gui_art.py --help ignores --help and rebuilt equivalent_rust_2's 14 GUI PNGs; git hashes show them identical to HEAD.

## Resolution

### 2026-12-29T23:58:32Z · @conductor

Both 256x256 screen backgrounds are drawn by us in art/gui.json (plus art/icons.json) to the original's layout, built with make art and recorded in asset-map.json as generated.
