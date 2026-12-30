---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: achingly-humdrum-wall
labels:
- mod:icbm
- step:1
closed: 2026-12-28
closed_by: conductor
---

# rustbm spec slice: radar_emp

Part mode on the slice radar_emp: files in target/fleet/parts/icbm_slices/radar_emp.txt, brief in target/fleet/prompts/icbm-slice.md

## Comments

### 2026-12-28T08:14:10Z · @spec-writer

[spec-writer] done: radar_emp slice spec, features and 15 tickets written for rustbm; fleet-tickets CHECK shows no problems in its own lines.
Files: planning/mods/icbm.parts/radar_emp.md, planning/mods/icbm.parts/radar_emp.features.json, planning/mods/icbm.tickets/radar_emp.json
Counts: 3 blocks (radar_station, emp_tower, missile_coordinator), 5 items (radar_gun, laser_designator, remote_detonator, defuser, tracker), 2 features (radar_missile_alarm, air_strike_call), 0 entities, 0 multiblocks; 15 tickets (6 contract tickets step 2, 9 build tickets step 3), about 1,870k aimed tokens. Other slices' keys depended on: launchers-registry, launchers-control-panel, launchers-cruise, launchers-screens, contraption-disrupter-logic, carriers-registry, carriers-minecarts, blasts_basic-explosive-core, blasts_waves-glue-b, missiles-contract-a-11, missiles-contract-b-11 (defuser.json is also written by missiles-contract-*-11; mine are ordered after them). Unread or unresolved: TLeiDaTai callMethod/getMethodNames/attach/detach (ComputerCraft peripheral API), TLeiDaTai handlePacketData and l (sync packets), TDianCiQi and TIC2Storable sides and store base, TileEntityElectricityRunnable getVoltage for the radar, GUI ySize for both screens, the needle world flag mc.e.u.d() (not in names.tsv), ZhaPin dianCiSignal/dianCiWave bodies (blasts slice), the registration ids and names in ZhuYaoZhaPin.load (registry), the server packet costs for the radar gun scan and the detonation, the pz entity class and the vanilla block amq.ap. CHECK still reports 3 coverage gaps that are not mine: block machine, item machine_item, entity turret_seat.

## Resolution

### 2026-12-28T08:14:10Z · @conductor

radar_emp slice spec, features and 15 tickets written for rustbm; fleet-tickets CHECK shows no problems in its own lines.
