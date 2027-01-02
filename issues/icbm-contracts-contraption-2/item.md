---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: icbm-2-scaffold
labels:
- key:contracts-contraption-b
- mod:icbm
- role:test-smith
- step:2
- ticket
closed: 2026-12-28
closed_by: conductor
---

# rustbm: Contracts of contraption, writer b

Write planning/mods/icbm.contract_b/<id>.json for each id covered, through the generator planning/mods/icbm.contract_b/gen_contraption.py. Spec: planning/mods/icbm.parts/{registry,contraption,base}.md and .features.json (each attribute there gets a scenario). Brief: target/fleet/prompts/icbm-contracts.md. Ids: multiblock_filler, glass_pressure_plate, glass_button, spikes, poison_spikes, flammable_spikes, signal_disrupter, proximity_detector, camouflage, sulfur, poison_powder, antidote, sulfur_ore.

Size: ~200k tokens.
Covers: multiblock_filler, glass_pressure_plate, glass_button, spikes, poison_spikes, flammable_spikes, signal_disrupter, proximity_detector, camouflage, sulfur, poison_powder, antidote, sulfur_ore
Files: planning/mods/icbm.contract_b/gen_contraption.py

## Comments

### 2026-12-28T08:38:48Z · @test-smith

[test-smith] partial: Writer b: 13 contraption contract files in planning/mods/icbm.contract_b/ from gen_contraption.py; 50 scenarios; json.tool clean; linter shows only expected 'no block'/unknown-item messages for this group.
Files: planning/mods/icbm.contract_b/gen_contraption.py, planning/mods/icbm.contract_b/spikes.json, planning/mods/icbm.contract_b/poison_spikes.json, planning/mods/icbm.contract_b/flammable_spikes.json, planning/mods/icbm.contract_b/glass_pressure_plate.json, planning/mods/icbm.contract_b/glass_button.json, planning/mods/icbm.contract_b/camouflage.json, planning/mods/icbm.contract_b/proximity_detector.json, planning/mods/icbm.contract_b/signal_disrupter.json, planning/mods/icbm.contract_b/sulfur.json, planning/mods/icbm.contract_b/poison_powder.json, planning/mods/icbm.contract_b/antidote.json, planning/mods/icbm.contract_b/sulfur_ore.json, planning/mods/icbm.contract_b/multiblock_filler.json
STATUS: done for the file set. Scenarios: 50. Powered detector and disrupter scenarios use data merge on joules/frequency/inverted and custom_data charge, per the 'Power and contents' section. Writer a's folder and generator were not opened; the lint output lists files with my ids, which I did not open. Missing facts (left out, not guessed): glass_pressure_plate shape (setBlockBounds not in spec); proximity_detector gui xSize/ySize and gauges; sulfur and poison_powder max_stack taken as the default 64 (setMaxStackSize not read). Untested attributes with reason: spikes walk-through by movement and piston-side placement; camouflage grass colour and face look (photo only), wrench L4 (wrench is level 7 only), face flags and collision keys in saved data, EMP L7 (blast group); disrupter tooltip, frequency typing (no typing step), discharge; detector scan box save and mode button; multiblock_filler middle-click pick, onDestroy, L7 radar/launcher (other groups); sulfur_ore hardness, fortune, L7 worldgen (no place step); recipe attributes (antidote, sulfur, poison_powder L4) are checked by contract-check.

### 2026-12-28T09:18:26Z · @test-smith

[test-smith] done: Settled contraption group (13 ids): both generators agree (compare clean), false covers removed, missing facts added; 45 of 58 attributes covered per writer.
Files: planning/mods/icbm.contract/spikes.json, planning/mods/icbm.contract/poison_spikes.json, planning/mods/icbm.contract/flammable_spikes.json, planning/mods/icbm.contract/glass_pressure_plate.json, planning/mods/icbm.contract/glass_button.json, planning/mods/icbm.contract/camouflage.json, planning/mods/icbm.contract/proximity_detector.json, planning/mods/icbm.contract/signal_disrupter.json, planning/mods/icbm.contract/sulfur.json, planning/mods/icbm.contract/poison_powder.json, planning/mods/icbm.contract/antidote.json, planning/mods/icbm.contract/sulfur_ore.json, planning/mods/icbm.contract/multiblock_filler.json, planning/mods/icbm.contract_b/spikes.json, planning/mods/icbm.contract_b/poison_spikes.json, planning/mods/icbm.contract_b/flammable_spikes.json, planning/mods/icbm.contract_b/glass_pressure_plate.json, planning/mods/icbm.contract_b/glass_button.json, planning/mods/icbm.contract_b/camouflage.json, planning/mods/icbm.contract_b/proximity_detector.json, planning/mods/icbm.contract_b/signal_disrupter.json, planning/mods/icbm.contract_b/sulfur.json, planning/mods/icbm.contract_b/poison_powder.json, planning/mods/icbm.contract_b/antidote.json, planning/mods/icbm.contract_b/sulfur_ore.json, planning/mods/icbm.contract_b/multiblock_filler.json, mods/icbm/gen_contracts_contraption.py, planning/mods/icbm.contract_b/gen_contraption.py
Compare clean for these 13 ids (no DIFFERS, no note). Lint: only 'no block'/'give'/'use' informational lines, no errors. Attributes with a scenario in their own file: 45 of 58 per writer (A and B alike); sulfur L4 smelting is proven in sulfur_ore.json, so 46 of 58 overall. Uncovered, with reason: camouflage L3 (render/look not readable from the save; only the copy is checked), camouflage L4 (needs the IC2 wrench, not in this slice's steps), camouflage L7 (EMP not written), proximity_detector L6 (all six sides not checked: the bottom face is the test floor; covers dropped, scenario removed from B, not written in A), signal_disrupter L4 (typing a frequency in the GUI has no step), sulfur L4 inputs and poison_powder L4 and antidote L4 (recipes: contract-check compares them), sulfur_ore L7 (worldgen next to lava, not written), multiblock_filler L2 (middle-click pick has no step), L5 (saved main position needs a multiblock main; the radar and platform contracts test it), L7 (placed by the radar and platforms; tested there). Partial claims kept: proximity_detector L5 (box part not checked), camouflage L1 (placement only, non-opaque not checked), camouflage L6 and multiblock_filler L6 (inventory only, no energy or sides). Removed as false: multiblock L2 cover on the drop check (now L3), multiblock L5 'keeps no state' scenario, camouflage L3 'shown on every face' scenario in both writers, proximity L6 in B, inverted-mode L7 (now include mode). Facts: glass_pressure_plate shape left out (outline says 'plate', not a shape list; the bounds are in the vanilla base class, not in this folder). sulfur and poison_powder max_stack 64 (Java ZhuYao:61-66 never sets a stack size). signal_disrupter energy '25 V, 80000 J max' from the spec's L3. Not run, per instruction: cargo, e2e-gen, e2e-mod, the game. make fleet-inbox not run (the icbm-contracts brief forbids it).

## Resolution

### 2026-12-28T09:18:27Z · @conductor

Settled contraption group (13 ids): both generators agree (compare clean), false covers removed, missing facts added; 45 of 58 attributes covered per writer.
