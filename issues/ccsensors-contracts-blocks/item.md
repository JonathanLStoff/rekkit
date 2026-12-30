---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: ccsensors-2-scaffold
labels:
- key:blocks-tests-blocks-a
- mod:ccsensors
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# ccrustsensors: Contracts (A): blocks

The 2 files in planning/mods/ccsensors.contract/ are already written from the Java by the spec pass. Check each against the spec and the Java named here, scenario by scenario, and correct what is wrong; add nothing for show. Screens are in 2.9.1 and 2.9.2, the program side of the controller in 2.3.2: make spec-show. The furnace recipe of the blocks (Q7) is not decided: test it neither way. Read 'What makes a scenario fail by itself' in planning/harness.md first. Done: make contract-check MOD=ccrustsensors OWNER=test-smith has nothing against them and every outlined attribute has a scenario.

Size: ~80k tokens.
Covers: remote_sensor, sensor_controller
Read first: spec 3.1 Block properties and looks, 3.2 Clicks on the blocks, 3.3 Drops, dust and wire, 2.2.1 Sensor state and slots, 2.3.1 Controller state, slot and channel
Java: BlockSensor:112-159, mod_ccSensors#cRenderBlock
Files: planning/mods/ccsensors.contract/remote_sensor.json, planning/mods/ccsensors.contract/sensor_controller.json

## Comments

### 2026-12-29T23:24:51Z · @test-smith

[test-smith] done: Both existing block contracts checked against the spec and the Java, attribute by attribute; 15 + 22 scenarios, every outlined attribute covered; contract-check OWNER=test-smith has nothing against them. Scenarios are not played (no port yet).
Files: planning/mods/ccsensors.contract/remote_sensor.json, planning/mods/ccsensors.contract/sensor_controller.json
Corrected in sensor_controller: the reload scenario put the card in with a command and expected channel 1, but a card put in the slot never changes the channel (2.3.1), now a right-click; {remove}/{setblock} over a computer runs no removal behaviour, so detach is now tested with {break}; two computers counted and both forgotten (the 2.3.2 detach bug); setTarget itself tested with two chests (8 values, not 16); the sensor's place (loc) tested; the names test no longer leaves a sensor on the black channel the next scenario uses; the method test's label shortened below 32 characters in case labels are cut. In remote_sensor: one card only of a stack of two, shift-click leaves the card in its hotbar slot, a hopper from the side. Shape, faces, slots, probe order and drops agree with the Java. Q7 (furnace recipe) is tested neither way. Not run: cargo test, e2e-gen and the e2e dry run of the brief (e2e-gen would write under mods/, outside this ticket's paths). The scenarios read the block entity's data keys `name` and `probe` and the block states channel, module, attached: the port must save under these names.

## Resolution

### 2026-12-29T23:24:51Z · @conductor

Both existing block contracts checked against the spec and the Java, attribute by attribute; 15 + 22 scenarios, every outlined attribute covered; contract-check OWNER=test-smith has nothing against th
