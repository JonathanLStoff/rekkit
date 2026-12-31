---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: ccsensors-3-code
labels:
- key:other-lua-small
- mod:ccsensors
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@ccsensors-lua-apis', '@ccsensors-contract-controller', '@ccsensors-second-contract']
closed: 2026-12-29
closed_by: conductor
---

# ccrustsensors: Small Lua programs and the help text

Our own Lua: the originals have no licence (Q1), so write from the spec and copy no line. Lua 5.1 with only what ComputerCraft 1.3 has. Five programs and one help text that says what is true in the port. block_entities-controller-peripheral compiles these files in, so this ticket comes before it. Done: every file parses as Lua 5.1; the scenarios of lua_files.json pass once the controller mounts them.

Size: ~60k tokens.
Covers: lua_files
Read first: spec 2.10.6 Small programs and help
Files: mods/ccsensors/hooks/lua/getSensors.lua, mods/ccsensors/hooks/lua/getProbes.lua, mods/ccsensors/hooks/lua/getTargets.lua, mods/ccsensors/hooks/lua/getReading.lua, mods/ccsensors/hooks/lua/test4.lua, mods/ccsensors/hooks/lua/ccSensors.txt

## Comments

### 2026-12-30T01:55:39Z · @hook-engineer

[hook-engineer] done: Five small programs and the help text written from the spec in our own words. All five programs run without a Lua error on the port's ComputerCraft VM against a faked controller. Not mounted and not played in the game.
Files: mods/ccsensors/hooks/lua/getSensors.lua, mods/ccsensors/hooks/lua/getProbes.lua, mods/ccsensors/hooks/lua/getTargets.lua, mods/ccsensors/hooks/lua/getReading.lua, mods/ccsensors/hooks/lua/test4.lua, mods/ccsensors/hooks/lua/ccSensors.txt
MOUNT (hooks/src owner): getSensors.lua -> rom/programs/ccSensors/getSensors; getProbes.lua -> rom/programs/ccSensors/getProbes; getTargets.lua -> rom/programs/ccSensors/getTargets; getReading.lua -> rom/programs/ccSensors/getReading; test4.lua -> rom/programs/ccSensors/test4; ccSensors.txt -> rom/help/ccSensors (no extension). Checker: target/fleet/scratch/ccsensors-small-lua (ccs_small_check.exe; the sibling's checker with these six files mounted). make contract-check is 0. NOT RUN: make check-mods and make agent-gate (builds are held by other workers); the lua_files scenarios (small programs, test4, help) need the mount first. NOT EXERCISED: test4's 'Can't read <target>.' branch; the readings of Inventory and Proximity cards, which the fake does not have. BEHAVIOUR: getReading leaves the sensor on the last probe and target it read (the peripheral keeps them). Long lists scroll off the screen, no paging. The help says Forestry, APS and TC2 cards read nothing: change that text if Q6 enables Forestry; the module-card step says to use the screen (Q9).

## Resolution

### 2026-12-30T01:55:39Z · @conductor

Five small programs and the help text written from the spec in our own words. All five programs run without a Lua error on the port's ComputerCraft VM against a faked controller. Not mounted and not p
