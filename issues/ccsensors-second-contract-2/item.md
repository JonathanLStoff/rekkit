---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: ccsensors-2-scaffold
labels:
- key:other-tests-screens-b
- mod:ccsensors
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# ccrustsensors: Second contract of block_screens, sensornet_screen, settings

Write the 3 files in planning/mods/ccsensors.contract_b/ from the spec and the Java without opening .contract/, every outlined attribute with a scenario at its level. Both block screens are 256 x 256; the SensorNet screen has no container and opens with `;`. Settings are changed with the `settings` step. Q1, Q3, Q4 and Q7 to Q10 are not decided: test none of them. Read 'What makes a scenario fail by itself' in planning/harness.md first. Done: the files are valid JSON and every attribute is in a scenario's covers.

Size: ~140k tokens.
Covers: block_screens, sensornet_screen, settings
Read first: spec 2.9 Block screens, 2.11 SensorNet screen and key, 2.12 Settings file
Java: GuiSensorsBase#d, GUISensorCtrl#d, GUISensorCtrl#updateChannelButton, GUISensorNet#displayUI, GUISensorNet#a
Files: planning/mods/ccsensors.contract_b/block_screens.json, planning/mods/ccsensors.contract_b/sensornet_screen.json, planning/mods/ccsensors.contract_b/settings.json

## Comments

### 2026-12-30T00:18:51Z · @test-smith

[test-smith] done: B side of block_screens (16 scenarios), sensornet_screen (7) and settings (4), read from the Java; every outlined attribute covered. Nested step lists in remote_sensor.json and sensor_controller.json flattened (22 each). contract_check on a scratch copy of the B side runs through; one problem left, outside this ticket: magic_sensor_card has no level-2 scenario (Q8 undecided).
Files: planning/mods/ccsensors.contract_b/block_screens.json, planning/mods/ccsensors.contract_b/sensornet_screen.json, planning/mods/ccsensors.contract_b/settings.json, planning/mods/ccsensors.contract_b/remote_sensor.json, planning/mods/ccsensors.contract_b/sensor_controller.json, tmp/qa/ccsensors_flatten.py
No scenario has been played in the game. Picture checks assume 1280 x 720 at GUI scale 3 (scale measured on another mod's harness photo): the 256-high screens are cut by 8 pixels at top and bottom there. block_screens has no outlined attribute, so its scenarios cover the matching attributes of remote_sensor and sensor_controller. Java against the outline: Page Down stops early (27 rows: the last 7 are never seen; an 11-row reading that fits still moves), not tested; Escape while typing in the name box goes to the box and does not close the screen, tested; SetOwner is live again each time the owner opens the screen, tested; Refresh removes from a map while walking it (possible ConcurrentModificationException), the port must not crash, tested; maxSensorRange is never used and BaseSensor holds only block-entity looks to 1..10, entity looks not at all. Not tested: that the SensorNet screen pauses the game (a paused world could stop the harness's waits), whether max_sensor_range limits entity looks.

## Resolution

### 2026-12-30T00:18:51Z · @conductor

B side of block_screens (16 scenarios), sensornet_screen (7) and settings (4), read from the Java; every outlined attribute covered. Nested step lists in remote_sensor.json and sensor_controller.json
