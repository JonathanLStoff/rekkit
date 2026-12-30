---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: ccsensors-2-scaffold
labels:
- key:other-tests-program-a
- mod:ccsensors
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# ccrustsensors: Contract of controller_peripheral, lua_files, packets

lua_files.json, packets.json in planning/mods/ccsensors.contract/ are already written by the spec pass and never played. Check each against the spec, scenario by scenario, and correct what is wrong; add nothing for show. controller_peripheral.json does not exist yet: give the feature two or three attributes the sensor_controller contract does not have, or point its scenarios' covers there. Lua is typed at a computer beside the controller, the answer read from the computer's label (at most 32 characters), as in sensor_controller.json. A program's own screen is proved by photo. Q1, Q3, Q4 and Q7 to Q10 are not decided: test none of them. Read 'What makes a scenario fail by itself' in planning/harness.md first. Done: make contract-check MOD=ccrustsensors OWNER=test-smith has nothing against them and every outlined attribute has a scenario.

Size: ~90k tokens.
Covers: controller_peripheral, lua_files, packets
Read first: spec 2.3 Controller and its computer peripheral, 2.10 Lua programs, APIs and help, 2.13 Block entity messages
Java: TileEntitySensorController#callMethod, TileEntitySensorController#getSensorInfo, TileEntitySensorController#attach, TileEntitySensorController#onDataPacket
Files: planning/mods/ccsensors.contract/controller_peripheral.json, planning/mods/ccsensors.contract/lua_files.json, planning/mods/ccsensors.contract/packets.json

## Comments

### 2026-12-30T00:13:10Z · @test-smith

[test-smith] done: controller_peripheral.json written (3 attributes, 3 scenarios); lua_files.json corrected (10 of 11 scenarios); packets.json corrected (2 scenarios). contract-check passes; no scenario was played.
Files: planning/mods/ccsensors.contract/controller_peripheral.json, planning/mods/ccsensors.contract/lua_files.json, planning/mods/ccsensors.contract/packets.json
Every label carries its check's number, so an earlier label cannot pass a later check. The dashboards' photos alone would pass on an error text, so each program is also run with term.write caught and must return without an error. No controller method takes a table (callMethod: every argument is a String cast or toString()), so no scenario waits on table arguments. Q1, Q3, Q4, Q7 to Q10 are not tested. Spec 2.10.3 does not name the fields of sensorsData; the contract takes `val` and `maxval` from the original's api/sensorsData.lua. The sensor_controller blockstate has attached=true/false, as spec 2.3.1 says, not a count.

## Resolution

### 2026-12-30T00:13:11Z · @conductor

controller_peripheral.json written (3 attributes, 3 scenarios); lua_files.json corrected (10 of 11 scenarios); packets.json corrected (2 scenarios). contract-check passes; no scenario was played.
