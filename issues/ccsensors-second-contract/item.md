---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: ccsensors-2-scaffold
labels:
- key:other-tests-program-b
- mod:ccsensors
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# ccrustsensors: Second contract of controller_peripheral, lua_files, packets

Write the 3 files in planning/mods/ccsensors.contract_b/ from the spec and the Java without opening .contract/, every outlined attribute with a scenario at its level. Lua is typed at a computer beside the controller, the answer read from the computer's label (at most 32 characters), as in sensor_controller.json. A program's own screen is proved by photo. Q1, Q3, Q4 and Q7 to Q10 are not decided: test none of them. Read 'What makes a scenario fail by itself' in planning/harness.md first. Done: the files are valid JSON and every attribute is in a scenario's covers.

Size: ~140k tokens.
Covers: controller_peripheral, lua_files, packets
Read first: spec 2.3 Controller and its computer peripheral, 2.10 Lua programs, APIs and help, 2.13 Block entity messages
Java: TileEntitySensorController#callMethod, TileEntitySensorController#getSensorInfo, TileEntitySensorController#attach, TileEntitySensorController#onDataPacket
Files: planning/mods/ccsensors.contract_b/controller_peripheral.json, planning/mods/ccsensors.contract_b/lua_files.json, planning/mods/ccsensors.contract_b/packets.json

## Comments

### 2026-12-30T00:23:50Z · @test-smith

[test-smith] done: B side of controller_peripheral (7 scenarios), packets (3) and lua_files (14), written from the Java and the original's Lua. Every outlined attribute is covered at level 4. The JSON loads, answers are numbered per scenario and no typed line is over 118 characters. Nothing was played in the game and no Lua interpreter was at hand to parse the typed lines.
Files: planning/mods/ccsensors.contract_b/controller_peripheral.json, planning/mods/ccsensors.contract_b/packets.json, planning/mods/ccsensors.contract_b/lua_files.json
controller_peripheral has no attributes in the outline, so the file brings its own seven. Program screens are read back as text: the lua prompt redirects term to a recording copy of the native terminal that keeps each row, so checks see row and column, and K tells whether the program ended without an error; photos are taken in the same run. Programs run by os.run('rom/programs/ccSensors/<name>') because the port's lua prompt has no shell; one console scenario types ccSensors/console at the shell. Java facts: argument types are read with toString except getSensorReading and getSensorReading2, which cast the first argument to String; setReading and getAvailableReadings look up the raw argument; setSensorRange uses Integer.valueOf(text). getSensorReading2 with an unknown probe answers "Probe 'X' not found in Module." (missing from spec 2.3.2). getSensorReading2 hands the probe and target names on as fields, so in the original InventoryInfo through it crashes and InventoryContent through it is empty. The sensor's screen starts its bar at the first probe at every opening, not at the saved one (GuiSensorsBase.sel). console writes 'No Relevant targets found!' and overwrites it in the same key press. getTargets without arguments prints Can't find probes for sensor:Sensor, it does not list the default sensor. Not tested: getReading2 on InventoryContent, the No Relevant targets line, console_OLD's Big Screen, dualRun and dashboard (no outlined attribute), dash_reactor's uranium and heat-disperser counts (which of our items stand for them is not written down; the coolant bar assumes 10k_coolant_cell = Coolant Cell).

## Resolution

### 2026-12-30T00:23:50Z · @conductor

B side of controller_peripheral (7 scenarios), packets (3) and lua_files (14), written from the Java and the original's Lua. Every outlined attribute is covered at level 4. The JSON loads, answers are
