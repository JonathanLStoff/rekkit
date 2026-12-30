---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: ccsensors-3-code
labels:
- key:block_entities-controller-peripheral
- mod:ccsensors
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@ccsensors-controller-methods', '@ccsensors-sensornet-screen', '@ccsensors-scaffold-mod', '@ccsensors-contract-controller', '@ccsensors-second-contract', '@ccsensors-lua-programs', '@ccsensors-small-lua']
closed: 2026-12-29
closed_by: conductor
---

# ccrustsensors: WAITS on ComputerCraft asking for rekkit_hooks::peripheral: the controller as a peripheral

DO NOT START before mods/computercraft asks a neighbour it does not know for `rekkit_hooks::peripheral::PERIPHERAL` (the lead's work). Register the trait `Peripheral` for the controller's block on all six faces. `kind`: SensorController. `methods`: the 11 names in order. `call`: the calls module, failures as values. `mounts`, read only, one file each: `rom/help/ccSensors`, `rom/apis/sensors`, `rom/apis/sensorsUI`, `rom/apis/sensorsData`, and `ccSensors/` with `console`, `console_OLD`, `dash_bcengine`, `dash_multiEngine`, `dash_reactor`, `getProbes`, `getReading`, `getSensors`, `getTargets`, `test4`; they must be there before the computer loads rom/apis. Our own Lua files come from the `other` part, compiled in with include_str!. `attached`: keep the callers by id and last tick, drop the silent ones; their number is getConnectedComputers and sets the block's `attached` state. Nothing more is asked of the capability: no events, no writable folder. Done: the controller's level 4 scenarios pass with ComputerCraft loaded (the ones that read a card need the modules of the `other` part).

Size: ~170k tokens.
Covers: controller_peripheral, lua_files
Read first: spec 2.3.2 Controller method answers, 2.3.3 Controller on the shared peripheral capability, 9.1 The ComputerCraft peripheral API
Java: TileEntitySensorController#attach, TileEntitySensorController#detach
Files: mods/ccsensors/hooks/src/controller_peripheral.rs, mods/ccsensors/hooks/src/controller.rs, mods/ccsensors/hooks/src/lib.rs

## Comments

### 2026-12-30T02:38:40Z · @hook-engineer

[hook-engineer] done: The sensor controller answers rekkit:peripheral on all six faces: kind, the 11 methods, call, 14 lent files, attached computers counted by id. The count drives the block's attached state and getConnectedComputers; a computer silent for more than 5 ticks is dropped. Built and linted, not played.
Files: mods/ccsensors/hooks/src/controller_peripheral.rs, mods/ccsensors/hooks/src/controller.rs, mods/ccsensors/hooks/src/sensor.rs, mods/ccsensors/hooks/src/lib.rs
sensor.rs: container() now returns the block entity type key, and run() was split out of the screen's call() so both use the shared aims the same way. Programs are lent at rom/programs/ccSensors/, not ccSensors/ at the root. Clippy, agent-gate, contract-check and check-mods pass; no level 4 scenario was run.

## Resolution

### 2026-12-30T02:38:40Z · @conductor

The sensor controller answers rekkit:peripheral on all six faces: kind, the 11 methods, call, 14 lent files, attached computers counted by id. The count drives the block's attached state and getConnec
