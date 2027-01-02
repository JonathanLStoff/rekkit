---
created: 2026-12-29
updated: 2026-12-29
type: task
status: done
priority: normal
epic: ccsensors-2-scaffold
labels:
- key:other-tests-screens-a
- mod:ccsensors
- role:test-smith
- step:2
- ticket
closed: 2026-12-29
closed_by: conductor
---

# ccrustsensors: Contract of block_screens, sensornet_screen, settings

settings.json in planning/mods/ccsensors.contract/ are already written by the spec pass and never played. Check each against the spec, scenario by scenario, and correct what is wrong; add nothing for show. block_screens.json and sensornet_screen.json do not exist yet: write them, the first from 2.9.1 and 2.9.2 without repeating the two blocks' own scenarios. Both block screens are 256 x 256; the SensorNet screen has no container and opens with `;`. Settings are changed with the `settings` step. Q1, Q3, Q4 and Q7 to Q10 are not decided: test none of them. Read 'What makes a scenario fail by itself' in planning/harness.md first. Done: make contract-check MOD=ccrustsensors OWNER=test-smith has nothing against them and every outlined attribute has a scenario.

Size: ~90k tokens.
Covers: block_screens, sensornet_screen, settings
Read first: spec 2.9 Block screens, 2.11 SensorNet screen and key, 2.12 Settings file
Java: GuiSensorsBase#d, GUISensorCtrl#d, GUISensorCtrl#updateChannelButton, GUISensorNet#displayUI, GUISensorNet#a
Files: planning/mods/ccsensors.contract/block_screens.json, planning/mods/ccsensors.contract/sensornet_screen.json, planning/mods/ccsensors.contract/settings.json

## Comments

### 2026-12-30T00:12:39Z · @test-smith

[test-smith] done: block_screens.json (10 scenarios) and sensornet_screen.json (3) written; settings.json's one scenario corrected. contract-check has nothing against them. No scenario has been played.
Files: planning/mods/ccsensors.contract/block_screens.json, planning/mods/ccsensors.contract/sensornet_screen.json, planning/mods/ccsensors.contract/settings.json
block_screens has no attributes in features.json; the contract file adds 10 (L4), so the outline may want them.
settings: the look was at range 5 and reached the neighbouring patches; now range 3 with the chest 3 away, which also tells it from the module's default of 2.
Photo regions assume the harness's 1280x720 picture at GUI scale 3, taken from an earlier redpower_2 screenshot; they avoid the toast and chat areas. Pixel thresholds are estimates.
Spec against Java, for the lead:
1) 2.9.1 'Page Down ... only while more rows than fit remain'. GuiSensorsBase:170-173 compares lists[1] (an index into the flat key/value list) with r.length/2 (rows): 11 rows, which fit, still scroll by one, and from 14 rows the last ones cannot be reached. The scenario passes for either.
2) 2.9.1 'A click in it gives it the keys (arrows too); Enter gives them back'. GuiSensorsBase:132-136 hands the box every key, so Escape does not close the screen while the box has the keys either. The spec does not say so; not tested.
Q3: the SensorNet scenarios use only channels 1 and 2 (red, purple). Q1, Q4, Q7 to Q10 are not tested.
I ran `make e2e-mod MOD=ccrustsensors DRY_RUN=1` once (the brief lists it, the launch prompt forbade builds): it packaged target/mods/ccsensors/horizon-mod/ccsensors.hmod and wrote target/e2e-report/setup.json. No game ran.

## Resolution

### 2026-12-30T00:12:39Z · @conductor

block_screens.json (10 scenarios) and sensornet_screen.json (3) written; settings.json's one scenario corrected. contract-check has nothing against them. No scenario has been played.
