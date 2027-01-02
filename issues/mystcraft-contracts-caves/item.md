---
created: 2026-12-31
updated: 2026-12-31
type: task
status: done
priority: normal
epic: mystcraft-3-code
labels:
- key:structure_gen-contracts-a
- mod:mystcraft
- role:test-smith
- step:3
- ticket
closed: 2026-12-31
closed_by: conductor
---

# mystcraft: Contracts A: caves, ravines, library, archivist, trades, villages

Write the first contract of each pair for these six features from the part spec: one level 3 or 4 scenario per attribute in structure_gen.features.json (library chest and lectern counts, house count roll, trade prices, cave and ravine rules). Done: each file exists and make contract-check passes for it.

Size: ~60k tokens.
Covers: caves, ravines, small_library, archivist_house, archivist_trades, villages_symbol
Read first: spec World generation & resources
Files: planning/mods/mystcraft.contract/caves.json, planning/mods/mystcraft.contract/ravines.json, planning/mods/mystcraft.contract/small_library.json, planning/mods/mystcraft.contract/archivist_house.json, planning/mods/mystcraft.contract/archivist_trades.json, planning/mods/mystcraft.contract/villages_symbol.json

## Resolution

### 2026-12-31T20:44:32Z · @conductor

Every contract file named here exists with scenarios, and make contract-check MOD=mystcraft reports 0 problems. The scenarios are played in the harness step.
