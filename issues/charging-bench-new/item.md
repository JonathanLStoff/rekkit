---
created: 2026-12-30
updated: 2026-12-30
type: task
status: done
priority: normal
epic: charging-bench-5
labels:
- key:bench-assets
- mod:charging_rustbench
- role:asset-smith
- step:5
- ticket
blocked_by: ['@charging-bench-skeleton']
closed: 2026-12-30
closed_by: conductor
---

# charging_rustbench: New art for the benches and their screen

Six faces for each of the three benches and the screen with its bolt, drawn from scratch at the sizes and places the outline gives. No active faces. Done: contract-check has no face or screen problem.

Size: ~80k tokens.
Read first: spec 2.5 Screen, 3. Machines / devices
Files: mods/charging_rustbench/asset-map.json

## Comments

### 2026-12-30T08:27:29Z · @asset-smith

[asset-smith] done: 18 block faces (16x16) and the shared screen (256x256 sheet, 176x166 panel, bolt gauge) drawn from scratch and mapped; 0 original assets.
Files: mods/charging_rustbench/asset-map.json, mods/charging_rustbench/art/gui.json, mods/charging_rustbench/art/icons.json, mods/charging_rustbench/art/paint/faces.py, mods/charging_rustbench/art/textures/block/*.pixels (18), mods/charging_rustbench/content/assets/charging_rustbench/textures/block/charging_bench_mk{1,2,3}_{top,bottom,front,back,left,right}.png, mods/charging_rustbench/content/assets/charging_rustbench/textures/gui/charging_bench.png
TEXTURES: 18 block, 0 item, 1 gui. SOUNDS: 0. UNMAPPED: none. GENERATED: all 19. Decisions: tier accents mk1 amber #e0a526, mk2 teal #2fb3b8, mk3 red #d8433a, plus 1/2/3 pips on the four sides; steel #3a424c/#5b6672/#8794a1, copper #c97a3a, wood trim #7a5230. Content ticket: block/charging_bench_mk<N>_<face>, face names as in the contract; one screen gui/charging_rustbench.png for all three; lit bolt at (176,0) 14x14 drawn bottom-up at (24,23), where the unlit bolt is already in the background; title and Inventory text are not in the picture. Regenerate: python mods/charging_rustbench/art/paint/faces.py, then make art MOD=charging_rustbench. Checks: contract-check OWNER=asset-smith clean; check-mods OK; original-assets none; check-mods COMPLETE=1 fails only on the three blocks missing from the port (content ticket). release_plan holds the mod because it is not renamed/brand-approved. Art was viewed on a contact sheet, not in game. asset-map's screen entry names only mk1 in 'for'.

## Resolution

### 2026-12-30T08:27:29Z · @conductor

18 block faces (16x16) and the shared screen (256x256 sheet, 176x166 panel, bolt gauge) drawn from scratch and mapped; 0 original assets.
