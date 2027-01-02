---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: icbm-2-scaffold
labels:
- key:contracts-radar-a
- mod:icbm
- role:test-smith
- step:2
- ticket
- needs-split
---

# rustbm: Contracts of radar, writer a

Write planning/mods/icbm.contract/<id>.json for each id covered, through the generator mods/icbm/gen_contracts_radar.py. Spec: planning/mods/icbm.parts/{radar_emp}.md and .features.json (each attribute there gets a scenario). Brief: target/fleet/prompts/icbm-contracts.md. Ids: radar_station, emp_tower, missile_coordinator, radar_gun, laser_designator, remote_detonator, defuser, tracker.

Size: ~200k tokens.
Covers: radar_station, emp_tower, missile_coordinator, radar_gun, laser_designator, remote_detonator, defuser, tracker
Files: mods/icbm/gen_contracts_radar.py

## Comments

### 2026-12-28T08:33:15Z · @test-smith

[test-smith] partial: Writer a wrote 8 contract files (3 blocks, 5 items) through mods/icbm/gen_contracts_radar.py; 9 scenarios, every one passes the JSON check and shows no placeholder; many attributes are uncovered for the named reasons below.
Files: mods/icbm/gen_contracts_radar.py, planning/mods/icbm.contract/radar_station.json, planning/mods/icbm.contract/emp_tower.json, planning/mods/icbm.contract/missile_coordinator.json, planning/mods/icbm.contract/radar_gun.json, planning/mods/icbm.contract/laser_designator.json, planning/mods/icbm.contract/remote_detonator.json, planning/mods/icbm.contract/defuser.json, planning/mods/icbm.contract/tracker.json, mods/icbm/tests/e2e_actions.json (written by make e2e-gen MOD=rustbm, not my lane: the test-smith step of the brief; review or revert)
TESTS: 9 scenarios in 8 files (radar_station 2, emp_tower 2, missile_coordinator 2, radar_gun 1, remote_detonator 1, defuser 1, laser_designator 0, tracker 0). Scenarios all have a level and covers taken from the attribute text without its Lx prefix. E2E: dry-run pass (make e2e-mod MOD=rustbm DRY_RUN=1 built and validated; e2e-gen added 37 trigger_items, 18 stage_3_interactions, 42 stage_5_neighbors, not yet checked for draft marks). cargo test: 0 tests, ok. Lint on my 8 files shows only 'no block rustbm:<id>' and 'give rustbm:<item>' (expected until the port exists). make contract-check MOD=rustbm fails with 857 problems across the whole mod (other groups and roles); none of mine are in the blocking list beyond the expected unbuilt ones. Did not open the other writer's folder (rustbm.contract_b). Did not run make fleet-inbox (the brief says not to).
UNTESTED (reason per group):
- radar_station: L3 scans/spins/lists within 500 and L3 missile alarm, L6 redstone output, L7 alarm circuit: need a power source step (no step fills an IC2 battery or feeds EU) and a missile entity id. L4 right-click opens GUI 3 and L4 screen edits: no step to assert a GUI or type into a field. L4 wrench emitAll: the configurator is IC2's wrench, a level-7 item per the brief. L4 crafted as rcp-radar-station: no recipe step. L3 'radar, not read': not a fact to test. L5 scenario checks defaults only (safety 50, alarm 100, emitAll 0), not changed values (weak; need a GUI or setting step).
- emp_tower: L3 charge and discharge on rising edge, modes, radius 10..150, L6 EU receipt: need power and joules key name (base class key not in the read members). L4 GUI and buttons: no GUI step. L2 no item use: nothing observable (the block opens its GUI for any held item, so 'no item use' is not what the Java does; left out). L4 crafted as rcp-emp-tower: no recipe step. L7 fires blasts: all-mods phase.
- missile_coordinator: L4 no recipe in files read. L3 no tick and no GUI: nothing to observe. L6 rotate through facings: a wrench (level 7). Its on/off texture (missile_coordinator_on.png) is not in faces; only the off texture is named.
- radar_gun: right-click scans and control panel target: need a charged item (no step charges an IC2 item, and joules must exceed 1000 for the scan). L5 saves coordinate: needs a saved coordinate. L7 launcher feed. L4 input of recipes: no recipe step.
- laser_designator: all 5 attributes need a charge or a launcher or a radar (none has a test step). L4 crafted: no recipe step. No scenarios in its file.
- remote_detonator: lock and fire (sneak right-click, air right-click): need charge and an explosive block of the carriers slice. L5 saves locked coordinate: needs a lock. L7 explosive trigger. L4 recipe: none. Scenario covers the give only.
- defuser: 12 of 13 attributes untested: left-click on an explosive entity and on a cart need a charge (2000 J); L1 'icon index 5, 20.0 V, 80000.0 J max' is only partly testable (give proves the item, voltage and capacity need a charged item); missile not defused is untested (a negative: no branch). Covered: refuses under 2000 J (negative, level 4).
- tracker: all 9 untested: left-click tracking needs 0.05 J (charge), holder tracking and drain need a charge, needle needs a target and a rendered icon, the session-id save quirk needs a tracked entity then reload. L4 crafted as rcp-tracker: no recipe step.
FACTS MISSING (left out or assumed; say which):
- Entity texture archive paths: faces use the bare file names Radar.png, EMPTower.png, missile_coordinator_off.png (the user's direction to name the entity texture); no archive path and no '#index' because the model textures are whole files. Confirm the paths.
- Block shape: the outline box [0,0,0,16,16,16] is the BlockMachine default (no setBlockBounds in the members read). The radar's 3x3 fake layer above (BlockMulti bJia) is not in the box, and its block id is not known (not used).
- radar gui: xSize 256 from GLeiDaTai; ySize 166 from the GuiBase default (brief); title is the translation key rustbm.machine.9.name, written as 'Radar Station'.
- EMP gui: xSize and ySize both default to 176x166 (GuiBase default); title 'EMP Tower'.
- energy: radar 'consumer', EMP 'storage' (it holds up to max J and never gives), missile coordinator 'consumer' (role from TIC2Runnable, voltage not in slice); sides all in. Voltage and joule capacity of the blocks are not in the schema.
- facing: radar and EMP 'none' (no rotation in the Java read); missile coordinator 'all' (IRotatable, 6 facings).
- items: max_stack 1 and durability 100 from universalelectricity ItemElectric (setMaxStackSize via d(1), setMaxDamage via e(100)); IC2 electric items inherit it. Sprites: items.png#3 radar gun, #4 remote, #5 defuser, #6 laser, tracker.png#0 tracker (the needle is drawn on tile 0). Item energy (voltage, max joules) is not a contract field; kept in the Java notes only.
- Item names: radarGun, laserDesignator, remoteDetonator, defuser, tracker as in the Java 'b(...)' calls.
- Java members not read: the radar peripheral (IPeripheral, lines 309-341) and packets (181-209, 167-178); the EMP base TIC2Storable; defuser's pz entity class (unresolved).

### 2026-12-28T08:33:16Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.
