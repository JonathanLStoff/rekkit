---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: ccsensors-3-code
labels:
- key:block_entities-sensornet-screen
- mod:ccsensors
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@ccsensors-sensor-controller-3', '@ccsensors-scaffold-mod', '@ccsensors-contract-block', '@ccsensors-second-contract-2']
closed: 2026-12-29
closed_by: conductor
---

# ccrustsensors: SensorNet screen and its key

Key `;`, 'Open SensorNet' in the controls. The screen has no container: it asks the server for the channel list when it opens and on Refresh, and draws it as 2.11.1 says. Unlike the original, opening it must not change the number of channels (Q3 decides that number). Counts come from the network ticket of the `other` part. Done: the key opens it, it lists a channel with a controller and a sensor as `1 - 1`, and OK, Escape and the inventory key close it.

Size: ~110k tokens.
Covers: sensornet_screen
Read first: spec 2.11 SensorNet screen and key, 2.13.1 What the port must send
Java: GUISensorNet#displayUI, GUISensorNet#a, GUISensorNet#c
Files: mods/ccsensors/hooks/src/sensornet_screen.rs, mods/ccsensors/hooks/src/lib.rs

## Comments

### 2026-12-30T02:35:23Z · @hook-engineer

[hook-engineer] done: The key ; (Open SensorNet, in Controls) opens a mod screen that asks the server for every channel and lists Vacant, Not Used or controllers - sensors, with Refresh and OK. OK, Escape and the inventory key close it. Unplayed: compiled and gated only.
Files: mods/ccsensors/hooks/src/sensornet_screen.rs, mods/ccsensors/hooks/src/lib.rs
Rows run 0.0 to max_channels inclusive (0.0 to 10.0 by default): spec 2.11.1 says up to the limit less one, but the port's limit is itself given out, so channel 10 would be hidden; higher channels still in use after the setting is lowered are listed too. The domain keeps no trace of an emptied channel, so the hooks note the used channels each server tick for Not Used; Refresh forgets the empty ones. Until the server answers, only the title and buttons show. Not like the original: single player does not pause. No content files needed.

## Resolution

### 2026-12-30T02:35:23Z · @conductor

The key ; (Open SensorNet, in Controls) opens a mod screen that asks the server for every channel and lists Vacant, Not Used or controllers - sensors, with Refresh and OK. OK, Escape and the inventory
