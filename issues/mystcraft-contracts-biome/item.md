---
created: 2026-12-31
updated: 2026-12-31
type: task
status: done
priority: normal
epic: mystcraft-3-code
labels:
- key:biome_gen-contracts-a
- mod:mystcraft
- role:test-smith
- step:3
- ticket
closed: 2026-12-31
---

# mystcraft: Contracts A: biome symbol and biome controllers

Write the first contract of each pair for these five features from the part spec: one level 3 or 4 scenario per attribute in biome_gen.features.json (symbol names, ground level from height and depth, single and tiled layouts, native layout, the five sized controllers with 3 to 1000 biome bounds). Done: each file exists and make contract-check passes for it.

Size: ~60k tokens.
Covers: biome_symbol, biome_controller_single, biome_controller_tiled, biome_controller_native, biome_controller_sized
Read first: spec World generation & resources
Files: planning/mods/mystcraft.contract/biome_symbol.json, planning/mods/mystcraft.contract/biome_controller_single.json, planning/mods/mystcraft.contract/biome_controller_tiled.json, planning/mods/mystcraft.contract/biome_controller_native.json, planning/mods/mystcraft.contract/biome_controller_sized.json

## Resolution

### 2026-12-31T22:32:08Z · @issuectl

Every file the ticket names exists and make contract-check MOD=mystcraft reports none missing. Scenario results in the running game are tracked in tmp/qa/swarm-journal.md, not by this ticket.
