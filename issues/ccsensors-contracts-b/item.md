---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: ccsensors-2-scaffold
labels:
- key:blocks-tests-blocks-b
- mod:ccsensors
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# ccrustsensors: Contracts (B): blocks

Write the 2 files in planning/mods/ccsensors.contract_b/ from the spec and the Java, every outlined attribute with a scenario at its level. Screens are in 2.9.1 and 2.9.2, the program side of the controller in 2.3.2: make spec-show. The furnace recipe of the blocks (Q7) is not decided: test it neither way. Read 'What makes a scenario fail by itself' in planning/harness.md first. Done: the files are valid JSON and every attribute is in a scenario's covers.

Size: ~160k tokens.
Covers: remote_sensor, sensor_controller
Read first: spec 3.1 Block properties and looks, 3.2 Clicks on the blocks, 3.3 Drops, dust and wire, 2.2.1 Sensor state and slots, 2.3.1 Controller state, slot and channel
Java: BlockSensor:112-159, mod_ccSensors#cRenderBlock
Files: planning/mods/ccsensors.contract_b/remote_sensor.json, planning/mods/ccsensors.contract_b/sensor_controller.json

## Comments

### 2026-12-29T23:29:04Z · @test-smith

[test-smith] done: B contracts of the two blocks written: remote_sensor (18 scenarios) and sensor_controller (25 scenarios). The worker hit its budget hook before it could write this report; the lead wrote it from the files on disk.
Files: planning/mods/ccsensors.contract_b/remote_sensor.json, planning/mods/ccsensors.contract_b/sensor_controller.json
Both files parse. contract-compare against A: gui.texture only B says (gui_term256b2.png for the sensor, gui_term256b1.png for the controller); sensor_controller active_faces only A says; id and type only A says (B's format has none). Not played. The worker's own notes and questions were lost with its session.

## Resolution

### 2026-12-29T23:29:04Z · @conductor

B contracts of the two blocks written: remote_sensor (18 scenarios) and sensor_controller (25 scenarios). The worker hit its budget hook before it could write this report; the lead wrote it from the f
