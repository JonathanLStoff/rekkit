---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: ccsensors-3-code
labels:
- key:other-lua-apis
- mod:ccsensors
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@ccsensors-scaffold-mod', '@ccsensors-contract-controller', '@ccsensors-second-contract']
closed: 2026-12-29
closed_by: conductor
---

# ccrustsensors: Lua APIs: sensors, sensorsUI, sensorsData

Our own Lua: the originals have no licence (Q1), so write from the spec and copy no line. Lua 5.1 with only what ComputerCraft 1.3 has. Every function in the three tables of the spec, with its name, arguments and answer. An API file defines globals and starts nothing by itself. block_entities-controller-peripheral compiles these files in, so this ticket comes before it. Done: every file parses as Lua 5.1; the scenarios of lua_files.json pass once the controller mounts them.

Size: ~130k tokens.
Covers: lua_files
Read first: spec 2.10.1 The sensors API, 2.10.2 The sensorsUI API, 2.10.3 The sensorsData API
Files: mods/ccsensors/hooks/lua/sensors.lua, mods/ccsensors/hooks/lua/sensorsUI.lua, mods/ccsensors/hooks/lua/sensorsData.lua

## Comments

### 2026-12-30T00:29:03Z · @hook-engineer

[hook-engineer] done: Wrote sensors, sensorsUI and sensorsData as our own Lua 5.1. They load through the port's own BIOS and Lua VM; the contract's sensors, sensorsData and sensorsUI expressions gave the expected answers against a faked controller, and menus, paging, bars and dualRun were looked at on the text screen.
Files: mods/ccsensors/hooks/lua/sensors.lua, mods/ccsensors/hooks/lua/sensorsUI.lua, mods/ccsensors/hooks/lua/sensorsData.lua
Not mounted yet, by the ticket's order: block_entities-controller-peripheral must include_str! each file and return it from Peripheral::mounts as rom/apis/sensors, rom/apis/sensorsUI, rom/apis/sensorsData. No Rust changed, so no clippy run; no domain method called; no shared-crate interface or engine hook missing (Peripheral, Mount already cover it). Unplayed in the game: all lua_files scenarios, and anything on a real monitor (printm, getMonitor, dualRun with a side). Choices the spec leaves open: 'Integrated Heat Disperser' stands for inrustrialcraft_2:heat_exchanger and 'Coolant Cell' for 10k_coolant_cell only (guesses, a person or the critic should confirm); coolant's maximum is engine.MAX_LIQUID, not COOLANT_THRESHOLD; the battery box's energy is Storage of a fixed 6000 (`max`, a number, instead of `maxval`), reactor size likewise of 6; hBar's bracket is at x + 16, column 17 for x = 1; vBar's label is on row y + 1; dashboard() applies the saved target and probe every second. An unknown sensor gives a list with the one failure text and an empty map. Spec 2.3.3 says mounts at ccSensors/<program>; the port needs rom/programs/ccSensors/<program>.

## Resolution

### 2026-12-30T00:29:03Z · @conductor

Wrote sensors, sensorsUI and sensorsData as our own Lua 5.1. They load through the port's own BIOS and Lua VM; the contract's sensors, sensorsData and sensorsUI expressions gave the expected answers a
