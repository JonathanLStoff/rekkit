---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: ccsensors-3-code
labels:
- key:other-lua-programs
- mod:ccsensors
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@ccsensors-lua-apis', '@ccsensors-contract-controller', '@ccsensors-second-contract']
closed: 2026-12-29
closed_by: conductor
---

# ccrustsensors: Lua programs: console, console_OLD and the three dashboards

Our own Lua: the originals have no licence (Q1), so write from the spec and copy no line. Lua 5.1 with only what ComputerCraft 1.3 has. Screens of 51 x 19 at the rows and columns the spec gives. Without a controller, sensor or target a program says so in one line and ends. block_entities-controller-peripheral compiles these files in, so this ticket comes before it. Done: every file parses as Lua 5.1; the scenarios of lua_files.json pass once the controller mounts them.

Size: ~150k tokens.
Covers: lua_files
Read first: spec 2.10.4 console, 2.10.5 Dashboards
Files: mods/ccsensors/hooks/lua/console.lua, mods/ccsensors/hooks/lua/console_OLD.lua, mods/ccsensors/hooks/lua/dash_bcengine.lua, mods/ccsensors/hooks/lua/dash_multiEngine.lua, mods/ccsensors/hooks/lua/dash_reactor.lua

## Comments

### 2026-12-30T01:54:20Z · @hook-engineer

[hook-engineer] done: console, console_OLD, dash_bcengine, dash_multiEngine and dash_reactor are written and run clean on the port's Lua VM against a faked controller. This session fixed console_OLD: Select Sensor Target never named the probe, so the controller would have answered nothing; it now names it, and asks for a probe first.
Files: mods/ccsensors/hooks/lua/console.lua, mods/ccsensors/hooks/lua/console_OLD.lua, mods/ccsensors/hooks/lua/dash_bcengine.lua, mods/ccsensors/hooks/lua/dash_multiEngine.lua, mods/ccsensors/hooks/lua/dash_reactor.lua
Checked with target/fleet/scratch/ccsensors-lua-programs (faked controller and readings): normal runs, no controller (all five), no sensor (both consoles), no target (console and the dashboards), a 20-line list, timer refreshes, exit by Enter or Space. Big Screen ran on a fake monitor patched into peripheral from the Lua prompt, not a real one. NOT played: the lua_files.json scenarios in the game (they need the controller to mount the files), real sensor readings, a controller broken mid-run. make check-mods and make agent-gate were not run (orchestrator: no builds). hBar cuts labels at column 16 as the spec's column 17 bar requires, so 'Hull Temperature' shows as 'Hull Temperatur'.

## Resolution

### 2026-12-30T01:54:20Z · @conductor

console, console_OLD, dash_bcengine, dash_multiEngine and dash_reactor are written and run clean on the port's Lua VM against a faked controller. This session fixed console_OLD: Select Sensor Target n
