---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: ccsensors-3-code
labels:
- key:block_entities-sensor-screen
- mod:ccsensors
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@ccsensors-sensor-controller-2', '@ccsensors-pictures-sensor', '@ccsensors-scaffold-mod', '@ccsensors-looking-world', '@ccsensors-contracts-blocks', '@ccsensors-contracts-b', '@ccsensors-contract-block', '@ccsensors-second-contract-2', '@ccsensors-contract-controller', '@ccsensors-second-contract']
closed: 2026-12-29
closed_by: conductor
---

# ccrustsensors: Remote sensor screen: probes, targets, reading, name box

The screen drawn as 2.9.1 says, with its own arrow and page keys, which go to the name box while that has the focus. Every choice is sent to the server, which sets the sensor's probe and target, looks for targets or reads, and sends the result back. Target lists and readings need the reading engine and at least the World and Inventory modules of the `other` part; until they are in, only the help, the name box and the list of probes can be proved. Watch the load guard of section 8: one scan per sensor and probe a tick. Done: the sensor's scenarios for the up and down keys, the reading, the name and the kept probe and name pass.

Size: ~190k tokens.
Covers: block_screens, remote_sensor, packets
Read first: spec 2.9.1 Remote sensor screen, 2.13.1 What the port must send
Java: GuiSensorsBase#d, GuiSensorsBase#a, GuiSensorsBase#e
Files: mods/ccsensors/hooks/src/sensor_screen.rs, mods/ccsensors/hooks/src/sensor.rs, mods/ccsensors/hooks/src/lib.rs

## Comments

### 2026-12-30T02:25:11Z · @hook-engineer

[hook-engineer] done: The remote sensor's screen draws its title, probe list, help, target count, chosen target, reading and name box; arrow and page keys, the name box and scrolling work by the original's rules. Choices go to the server in a typed payload and the answer goes back to that player only. Not played in the game: compiled, clippy and gates only.
Files: mods/ccsensors/hooks/src/sensor_screen.rs, mods/ccsensors/hooks/src/sensor.rs, mods/ccsensors/hooks/src/lib.rs
Reusable for the controller screen: sensor_screen::centred, LINE, TEXT, page. For the peripheral ticket: sensor::aims() is the server's one Aims (cleared in sensor::server_stopped); copy it out before touching the level. Deliberate: a new module card starts at probe 0 with nothing chosen (the original kept the old row and crashed on a shorter list); a reading that is one failure text shows nothing, as in the original; the reading's scroll position is kept for the next reading, as in the original; whole numbers read 20 where Java wrote 20.0 for floats, since the domain keeps one number type. A click on a card slot does not take the focus from the name box (screen_click is not told of slot presses). The main inventory's slots may show for the first frame: they are hidden from the draw hook, and set_screen_slot acts from the next frame.

## Resolution

### 2026-12-30T02:25:11Z · @conductor

The remote sensor's screen draws its title, probe list, help, target count, chosen target, reading and name box; arrow and page keys, the name box and scrolling work by the original's rules. Choices g
