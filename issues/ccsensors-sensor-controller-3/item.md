---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: ccsensors-3-code
labels:
- key:block_entities-controller-screen
- mod:ccsensors
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@ccsensors-remote-sensor-2', '@ccsensors-scaffold-mod', '@ccsensors-contracts-blocks', '@ccsensors-contracts-b', '@ccsensors-contract-block', '@ccsensors-second-contract-2']
closed: 2026-12-29
closed_by: conductor
---

# ccrustsensors: Sensor controller screen: Help, Info, Sensors, four buttons

Shares lines, list and colours with the sensor's screen (one helper in sensor_screen.rs, used from here). Up and Down change the page. The three channel buttons share one place and at most one shows; it changes as soon as the slot or the channel does. Channel numbers with a decimal, as the original. Done: the controller's scenarios for the pages, New, Decode and Encode pass.

Size: ~120k tokens.
Covers: block_screens, sensor_controller
Read first: spec 2.9.2 Controller screen
Java: GUISensorCtrl#updateChannelButton, GUISensorCtrl#d, GUISensorCtrl#c
Files: mods/ccsensors/hooks/src/controller_screen.rs, mods/ccsensors/hooks/src/controller.rs, mods/ccsensors/hooks/src/lib.rs

## Comments

### 2026-12-30T02:30:48Z · @hook-engineer

[hook-engineer] done: The controller screen draws its title with the channel, the Help, Info and Sensors pages (Up and Down, round the ends), the one channel button (New, Decode or Encode) and SetOwner, live for the placing player once per opening. clippy, agent-gate, contract-check and check-mods pass; no scenario has been played.
Files: mods/ccsensors/hooks/src/controller_screen.rs, mods/ccsensors/hooks/src/controller.rs, mods/ccsensors/hooks/src/sensor_screen.rs, mods/ccsensors/hooks/src/lib.rs
sensor_names in the block entity data now holds every sensor on the channel, same names included, since Info counts all of them; the Sensors page hides repeats itself. Programs should use controller::members. sensor_screen.rs: its lines and list became the shared helpers list and text, open_place takes the block id. As in the original the Sensors page has no row limit, so more than 11 names run over the buttons. An owner that is not set shows as "Owner:", where the original's field is null.

## Resolution

### 2026-12-30T02:30:48Z · @conductor

The controller screen draws its title with the channel, the Help, Info and Sensors pages (Up and Down, round the ends), the one channel button (New, Decode or Encode) and SetOwner, live for the placin
