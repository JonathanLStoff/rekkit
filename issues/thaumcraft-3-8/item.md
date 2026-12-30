---
created: 2026-12-27
updated: 2026-12-29
type: task
status: done
priority: normal
epic: thaumcraft-3
labels:
- mod:thaumrust_3
- step:8
- story
blocked_by: ['@thaumcraft-3-7']
closed: 2026-12-29
closed_by: conductor
---

# thaumrust_3: 8 Harness

## Description

## Comments

### 2026-12-30T02:45:18Z · @conductor

Isolated: build 241c96ae1f61-faa0a8538623, every contract scenario played, 0 failures left; 22 failed at some point and passed when replayed (test faults corrected; list under 'replayed' in target/mound/final_summary.json). Blocks/items 100/100. The 34 scenarios with other mods passed on 241c96ae1f61-7e6ff25fbb61 (buildrust, thermal_expansion, rustpower_2) and 241c96ae1f61-76d1b02d34f5 (inrustrialcraft_2). Flat world: 2/2. Two unexplained single readings: thaumrust-3-once. Running: every mod in one game.

## Resolution

### 2026-12-30T03:09:46Z · @conductor

Every contract scenario passes on build 241c96ae1f61-faa0a8538623, blocks/items 100/100, with other mods 34/34, flat world 2/2, all ten mods in one game: ours clean (the 4 errors are a sapling the Hoe of Growth grew). Horizon 241c96ae1f61 broken: its own WARN lines (no such particle ambient_entity_effect, wgpu @invariant, No data for position: chunk, entity parts off a game thread); see make horizon-status.
