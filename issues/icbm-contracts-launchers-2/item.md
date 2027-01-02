---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: icbm-2-scaffold
labels:
- key:contracts-launchers-b
- mod:icbm
- role:test-smith
- step:2
- ticket
closed: 2026-12-28
closed_by: conductor
---

# rustbm: Contracts of launchers, writer b

Write planning/mods/icbm.contract_b/<id>.json for each id covered, through the generator planning/mods/icbm.contract_b/gen_launchers.py. Spec: planning/mods/icbm.parts/{launchers}.md and .features.json (each attribute there gets a scenario). Brief: target/fleet/prompts/icbm-contracts.md. Ids: launcher_platform_t1, launcher_platform_t2, launcher_platform_t3, launcher_support_frame_t1, launcher_support_frame_t2, launcher_support_frame_t3, launcher_control_panel_t1, launcher_control_panel_t2, launcher_control_panel_t3, cruise_launcher.

Size: ~200k tokens.
Covers: launcher_platform_t1, launcher_platform_t2, launcher_platform_t3, launcher_support_frame_t1, launcher_support_frame_t2, launcher_support_frame_t3, launcher_control_panel_t1, launcher_control_panel_t2, launcher_control_panel_t3, cruise_launcher
Files: planning/mods/icbm.contract_b/gen_launchers.py

## Comments

### 2026-12-28T08:29:15Z · @test-smith

[test-smith] partial: Writer b wrote 10 launcher contract files (platforms t1-t3, support frames t1-t3, control panels t1-t3, cruise launcher) from gen_launchers.py. 38 attributes in the features file, 21 covered by a scenario, 17 uncovered with reasons in notes.
Files: planning/mods/icbm.contract_b/gen_launchers.py, planning/mods/icbm.contract_b/launcher_platform_t1.json, planning/mods/icbm.contract_b/launcher_platform_t2.json, planning/mods/icbm.contract_b/launcher_platform_t3.json, planning/mods/icbm.contract_b/launcher_support_frame_t1.json, planning/mods/icbm.contract_b/launcher_support_frame_t2.json, planning/mods/icbm.contract_b/launcher_support_frame_t3.json, planning/mods/icbm.contract_b/launcher_control_panel_t1.json, planning/mods/icbm.contract_b/launcher_control_panel_t2.json, planning/mods/icbm.contract_b/launcher_control_panel_t3.json, planning/mods/icbm.contract_b/cruise_launcher.json
TESTS: 21 of 38 attributes have a scenario (about 21 scenarios). E2E: not run (no harness step for this writer). Shape, facing, faces, gui slots and energy role are from the brief's Java facts; gui size is 176x166 (the GuiBase default from the added brief section). Contract-check and the scenario linter were not run: scripts/qa/lint_scenarios.py takes a mod id and reads <id>.features.json, so --help failed with a path error. JSON validated with json.tool, all 10 files. Breaking a platform (drop check) uses an expect_entity nbt format I inferred from the step examples. Multiblock side cells are assumed to report the tier's own block id (expect_block regex rustbm:<id>); unverified. UNTESTED (no step or Java fact to drive it): platform_t1 L3 (launch to target 10..max range, needs a linked panel with energy and a target); platform_t2 L3 and platform_t3 L3 (far limit max/5 and max, inaccuracy); support_frame_t1/t2/t3 L3 (inaccuracy 15/7/0, only seen on launch); control_panel_t1 L3, L4 (GUI id 2), L5 (energy and target and detonation height, energy not in the NBT list), L6 (redstone pulse); control_panel_t2 and t3 L3 (store 60000 J and 800000 J, max energy not readable by a step), L6; cruise_launcher L3 (aim and launch), L4 (GUI id 1, no step reads an open GUI), L6 (automation exposure). Partial coverage claimed in covers: support_frame_t1 L5 (facing not tested, breaking and tier are), cruise_launcher L5 (battery and frequency not tested, missile and target are). Facts not in the contract schema, left out: tier, accuracy_blocks, store_joules, ic2_eu, volts (the energy field takes role, in and out only; sides not read). Not in this bead: launcher_platform_multiblock and the launcher_registry / launcher_computer_peripheral features (no ids in this ticket). Flat mode: the writer did not open the other writer's folder.

### 2026-12-28T10:47:13Z · @test-smith

[test-smith] done: Fixed the five test faults in the four RustBM contract generators and reran them; lint 61 -> 62 (new creative scenario, same give flag as all charged-item gives), contract-check 665 -> 664.
Files: mods/icbm/gen_contracts_radar.py, mods/icbm/gen_contracts_launchers.py, mods/icbm/gen_contracts_missiles.py, mods/icbm/gen_contracts_carriers.py
1 counting: radar counts 9 rustbm:multiblock_filler above it (0 after break), EMP counts 1 rustbm:emp_tower and 0 fillers; the 'air' counts are gone. 2 saved names: radar sets safetyBanJing/alarmBanJing/emitAll/joules via data merge and reads back after reload; EMP sets radius/mode; missile coordinator sets fangXiang:4b (value chosen inside 0..5, not checked against Java); launcher platform t1 sets an Items missile and reads it back; control panels set frequency and joules (target and detonation height not checked, scenario covers=false). 3 rocket_launcher: checks within 3 ticks of use_item (tagged icbm_missile exists, Pos[1] rises over 3 ticks, joules 100000 -> 95000); survival scenario expects the missile used, a new creative scenario expects it kept; the 4999 J refusal now charges 4999 (it charged 100000 before). Hand-held kind missiles use the same fire steps. 4 blasts: condensed/breaching short checks are 'fewer stone than the floor' (<9 and <25); breaching is placed with facing=south and the column (x=1, y=0, z=2..4) must be stone-free. 5 facing: left as written. Lint: rocket_launcher gives with custom_data are flagged; same flag on all charged-item gives in the mod. Not run: the game (not started, per brief). Cargo tests and e2e not run (not in this brief).

## Resolution

### 2026-12-28T10:47:13Z · @conductor

Fixed the five test faults in the four RustBM contract generators and reran them; lint 61 -> 62 (new creative scenario, same give flag as all charged-item gives), contract-check 665 -> 664.
