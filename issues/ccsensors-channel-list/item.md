---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: ccsensors-3-code
labels:
- key:other-network-hooks
- mod:ccsensors
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@ccsensors-scaffold-mod', '@ccsensors-channels-targets', '@ccsensors-contract-sensor', '@ccsensors-second-contract-3', '@ccsensors-contract-block', '@ccsensors-second-contract-2']
closed: 2026-12-29
closed_by: conductor
---

# ccrustsensors: Channel list on the server and the settings

One server-wide list: joined when a block entity loads or its channel changes, left when it unloads or goes, emptied when the world closes. The settings `max_channels` (Q3), `max_sensor_range` and `reflect` (Q8) under `[general]`, changed values counting from the next call. The sensor and controller block entities come after this ticket and call join and leave. Also declare `mod reading;` in lib.rs with an empty reading.rs, so that the reading tickets need not touch lib.rs. Done: the crate builds, clippy is clean; the scenarios of the network's contract pass once the block entities are in.

Size: ~130k tokens.
Covers: sensor_network, settings
Read first: spec 2.1 Sensor network and channels, 2.12 Settings file, 8. Hazards
Java: TileEntitySensorController#newChannel
Files: mods/ccsensors/hooks/src/network.rs, mods/ccsensors/hooks/src/settings.rs, mods/ccsensors/hooks/src/reading.rs, mods/ccsensors/hooks/src/lib.rs

## Comments

### 2026-12-30T01:52:46Z · @hook-engineer

[hook-engineer] done: One server-wide channel list and the settings file config/ccsensors-common.toml ([general] max_channels 10, max_sensor_range 10, reflect false). The list is cleared in server_stopped; settings are read at start and on save.
Files: mods/ccsensors/hooks/src/network.rs, mods/ccsensors/hooks/src/settings.rs, mods/ccsensors/hooks/src/reading.rs, mods/ccsensors/hooks/src/lib.rs
For the block entity tickets: on the server side only, call network::network().join(kind, &spot, channel) in block_entity_on_load and on every channel change, and leave(kind, &spot) in on_chunk_unloaded and on removal; do not hold the lock while touching the level. New button: network::new_channel(). Reader.max_range = settings::max_sensor_range(). settings::reflect() has no caller until Q8 is decided. network and settings are pub mod so unused functions raise no dead-code warning yet. The network and settings scenarios were not played: they need the block entities, the peripheral and the reading module. No unit tests written, as told. make agent-gate was not run; clippy, contract-check and check-mods are clean.

## Resolution

### 2026-12-30T01:52:46Z · @conductor

One server-wide channel list and the settings file config/ccsensors-common.toml ([general] max_channels 10, max_sensor_range 10, reflect false). The list is cleared in server_stopped; settings are rea
