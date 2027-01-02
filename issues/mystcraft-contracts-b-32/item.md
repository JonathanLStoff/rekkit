---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: mystcraft-3-code
labels:
- key:structure_gen-contracts-b
- mod:mystcraft
- role:test-smith
- step:3
- ticket
- needs-split
---

# mystcraft: Contracts B: caves, ravines, library, archivist, trades, villages

Write the second, independent contract of each pair for the same six features, from the part spec alone and without copying structure_gen-contracts-a. Done: each file exists and make contract-check passes for it.

Size: ~60k tokens.
Covers: caves, ravines, small_library, archivist_house, archivist_trades, villages_symbol
Read first: spec World generation & resources
Files: planning/mods/mystcraft.contract_b/caves.json, planning/mods/mystcraft.contract_b/ravines.json, planning/mods/mystcraft.contract_b/small_library.json, planning/mods/mystcraft.contract_b/archivist_house.json, planning/mods/mystcraft.contract_b/archivist_trades.json, planning/mods/mystcraft.contract_b/villages_symbol.json

## Comments

### 2026-12-31T20:41:14Z · @test-smith

[test-smith] partial: No files edited. Every scenarios list stays empty. Files with a stated reason (not_observable/no_scenario) were kept as written. Not verified against the spec. contract-check MOD=mystcraft: 0 problems. Open: vial.json, liquid.json, linkbook_entity.json and network_packets.json (contract_b) state no reason for empty scenarios; scenario steps not written because the step vocabulary was not read in this slice.

### 2026-12-31T20:41:14Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.
