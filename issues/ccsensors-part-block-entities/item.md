---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: acceptably-dirty-gold
related: ['@ccsensors-1-spec']
labels:
- mod:ccsensors
- role:spec-writer
- step:1
- ticket
closed: 2026-12-29
closed_by: conductor
---

# ccrustsensors: Spec part: block entities

## Description

spec-writer, part mode. Part list: target/fleet/parts/ccsensors/block_entities.txt (assets/decompiled/ccSensors-client-MC125-B017pr1, 13 files, 2,227 lines). Writes planning/mods/ccsensors.tickets/block_entities.json and its sections of the spec.

## Comments

### 2026-12-29T22:46:19Z · @spec-writer

[spec-writer] done: Block entity part outlined. Block entities 2 registered / 2 outlined. Live screens 3 / 3 (remote sensor, controller, SensorNet); 3 dead screens (GUISensorController, GUIRemoteSensor, GUIINVSensor) and the empty TileRenderSensor are not ported. 8 spec sections (2.2.1, 2.3.1, 2.3.2, 2.3.3, 2.9.1, 2.9.2, 2.11.1, 2.13.1), 22 attributes each with a scenario (8 sensor, 14 controller), 9 tickets.
Files: planning/mods/ccsensors.md, planning/mods/ccsensors.features.json, planning/mods/ccsensors.contract/remote_sensor.json, planning/mods/ccsensors.contract/sensor_controller.json, planning/mods/ccsensors.tickets/block_entities.json
Tickets, in order: state, calls, sensor-hooks, controller-hooks, screen-art, sensor-screen, controller-screen, sensornet-screen, controller-peripheral (keys block_entities-*). controller-peripheral WAITS on mods/computercraft asking neighbours for rekkit_hooks::peripheral::PERIPHERAL; it needs kind, methods, call, 14 read-only file mounts, attached per tick, all six faces; no events, no writable folder. The scenarios are written from the Java and have not been played: there is no port yet. Saved keys fixed by the contracts: name, probe; block states channel, module, attached. OPEN, for a person: Q3 channels (14 or 1 by accident) and Q4 (range and target live on the module object, so all sensors with one card share them) recorded, not decided. OPEN, for the other part: SensorCardMgr#getCardDataByType(0) (card name on a new sensor); what modules do with the whole argument list; values of targetsByProbe and fieldsByProbe; the network API (free channel, full, members); the Lua files; the remote sensor screen and three controller scenarios need its reading engine. Cross-part: tickets of other parts that edit mods/ccsensors/hooks/src/lib.rs or src/lib.rs need an order against these. Inferred, not tested: Lua numbers reach setSensorRange as 5.0 and fail; saving with no owner name crashes.

## Resolution

### 2026-12-29T22:46:19Z · @conductor

Block entity part outlined. Block entities 2 registered / 2 outlined. Live screens 3 / 3 (remote sensor, controller, SensorNet); 3 dead screens (GUISensorController, GUIRemoteSensor, GUIINVSensor) and
