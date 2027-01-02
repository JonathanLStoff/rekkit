---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: icbm-2-scaffold
labels:
- key:contracts-launchers-a
- mod:icbm
- role:test-smith
- step:2
- ticket
- needs-split
---

# rustbm: Contracts of launchers, writer a

Write planning/mods/icbm.contract/<id>.json for each id covered, through the generator mods/icbm/gen_contracts_launchers.py. Spec: planning/mods/icbm.parts/{launchers}.md and .features.json (each attribute there gets a scenario). Brief: target/fleet/prompts/icbm-contracts.md. Ids: launcher_platform_t1, launcher_platform_t2, launcher_platform_t3, launcher_support_frame_t1, launcher_support_frame_t2, launcher_support_frame_t3, launcher_control_panel_t1, launcher_control_panel_t2, launcher_control_panel_t3, cruise_launcher.

Size: ~200k tokens.
Covers: launcher_platform_t1, launcher_platform_t2, launcher_platform_t3, launcher_support_frame_t1, launcher_support_frame_t2, launcher_support_frame_t3, launcher_control_panel_t1, launcher_control_panel_t2, launcher_control_panel_t3, cruise_launcher
Files: mods/icbm/gen_contracts_launchers.py

## Comments

### 2026-12-28T08:25:54Z · @test-smith

[test-smith] partial: Writer a wrote 10 launcher contract files (platform t1-t3, support frame t1-t3, control panel t1-t3, cruise) from the Java: 38 attributes, 16 covered by 24 scenarios, 22 left open for missing facts.
Files: mods/icbm/gen_contracts_launchers.py, planning/mods/icbm.contract/launcher_platform_t1.json, planning/mods/icbm.contract/launcher_platform_t2.json, planning/mods/icbm.contract/launcher_platform_t3.json, planning/mods/icbm.contract/launcher_support_frame_t1.json, planning/mods/icbm.contract/launcher_support_frame_t2.json, planning/mods/icbm.contract/launcher_support_frame_t3.json, planning/mods/icbm.contract/launcher_control_panel_t1.json, planning/mods/icbm.contract/launcher_control_panel_t2.json, planning/mods/icbm.contract/launcher_control_panel_t3.json, planning/mods/icbm.contract/cruise_launcher.json
Counts: 10 files, 38 attributes, 24 scenarios, 16 attributes covered. Looks: faces are the entity texture file per tier (rustbm/textures/Launcher<tier>.png; frames always Launcher0.png; cruise CruiseLauncher.png), from RFaSheDi, RFaSheJia, RFaSheShiMuo, RXiaoFaSheQi. Shapes are the outline of the model boxes inside the cell (MFaSheDi0/1/2, MFaSheJia, MFaSheShiMuo0, MXiaoFaSheQi), at default facing SOUTH: platform t1/t2 [0,0,0,16,13,16], platform t3 [2,0,2,13,6,15], frame [0,0,4,16,16,12], panel [3,0,6,13,8,11], cruise [5,0,5,11,6,11]. Facts left out: GUI size for platform, control panel and cruise (GFaSheDi, GFaSheShiMuo, GXiaoFaSheQi do not set xSize/ySize; the spec says not found); panel energy in/out sides (acceptsEnergyFrom not read); cruise voltage (not found). Gauges are [] (the GUIs draw text only). Scenario steps use only the SCHEMA examples (setblock, wait, reload_chunk, expect_block with a regex); GUI and missile steps are not written because their format is not in the SCHEMA and the missile item id is not read. The linter reports 'no block rustbm:<id>' for these ids, because no product code exists yet. The linter output also named files I did not write in planning/mods/icbm.contract (spikes, sulfur, proximity_detector, poison_spikes, signal_disrupter); I did not open them. I did not open or list rustbm.contract_b.

### 2026-12-28T08:25:54Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.
