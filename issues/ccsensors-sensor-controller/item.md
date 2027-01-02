---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: ccsensors-3-code
labels:
- key:block_entities-state
- mod:ccsensors
- role:domain-builder
- step:3
- ticket
blocked_by: ['@ccsensors-scaffold-mod', '@ccsensors-card-table', '@ccsensors-contracts-blocks', '@ccsensors-contracts-b']
closed: 2026-12-29
closed_by: conductor
---

# ccrustsensors: Sensor and controller state: cards, channel, name, probe, saving

Pure Rust, no mod_api. The two states as plain structs: what each slot accepts (one rule for the screen and for every side), what putting a card in and taking it out changes, choosing a probe by number or name, renaming (trimmed, 1 to 16 characters), New, Encode, Decode, SetOwner, and which button shows. Saved under the keys `name`, `probe`, `channel`, `owner` (the contracts read `name` and `probe`), plus the slots. The channel lists belong to the sensor network of the `other` part: take what is needed as arguments (is it full, the free channel), so this builds before that part. Channel limit (Q3) one constant or setting; range and target (Q4) behind one accessor, so a person's answer changes one place. Done: the crate builds and clippy is clean.

Size: ~120k tokens.
Covers: remote_sensor, sensor_controller
Read first: spec 2.2.1 Sensor state and slots, 2.3.1 Controller state, slot and channel
Java: TileEntityComputerSensor#updateActiveSensor, TileEntityComputerSensor#updateChannelFreq, TileEntitySensorController#registerFreq, TileEntitySensorController#decodeTransmitter
Files: mods/ccsensors/src/sensor.rs, mods/ccsensors/src/controller.rs, mods/ccsensors/src/lib.rs

## Comments

### 2026-12-29T23:59:23Z · @domain-builder

[domain-builder] done: Sensor and controller state as pure Rust: slot rules, sync from the slots, probe by index or name, rename, New/Encode/Decode/SetOwner, which button shows, load and save as ints and texts. Clippy -D warnings and cargo fmt --check are clean; no tests written or run (owner's rule).
Files: mods/ccsensors/src/sensor.rs, mods/ccsensors/src/controller.rs, mods/ccsensors/src/lib.rs
The engine owns and saves the item stacks; the state holds card numbers only. Call sync() whenever a slot changes, and Controller::sync() after a load too. After any change of channel(), join that channel in the network (it leaves the old one first). Extra saved key on the sensor: `module` (-1 taken out, 0 new, 1-11). No owner is saved as an empty text. Q3 is CHANNELS in lib.rs (10, the spec's proposal, not decided); Q4 is Sensor::aim(), per module and unsaved as in the original. SetOwner is dead after a reload, as in the original (spec 2.9.2). Not here: the attached computers (`attached` state), wrapping the selection with up/down, and closing a screen 8 blocks away; they belong to the hooks, peripheral and screens tickets.

## Resolution

### 2026-12-29T23:59:23Z · @conductor

Sensor and controller state as pure Rust: slot rules, sync from the slots, probe by index or name, rename, New/Encode/Decode/SetOwner, which button shows, load and save as ints and texts. Clippy -D wa
