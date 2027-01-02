---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: mystcraft-3-code
labels:
- key:other_b3-terrain-generators
- mod:mystcraft
- role:domain-builder
- step:3
- ticket
blocked_by: ['@mystcraft-age-symbols', '@mystcraft-contracts-terrain', '@mystcraft-contracts-b-26', '@mystcraft-contracts-terrain-2', '@mystcraft-contracts-b-27']
---

# mystcraft: Age symbols: terrain generators (normal, flat, nether, end, void)

Register the five terrain symbols: TERRAIN and SEA block slots with 100 times instability factor per taken block, and the cloud, horizon and sea level values in other_b3.md. Done: make contract-check clean for these ids; their level 3 and 4 scenarios pass.

Size: ~120k tokens.
Covers: terrain_gen_normal, terrain_gen_flat, terrain_gen_nether, terrain_gen_end, terrain_gen_void
Read first: spec Age symbols
Java: symbol_TerrainGenNormal#registerLogic, symbol_TerrainGenFlat#registerLogic, symbol_TerrainGenNether#registerLogic, symbol_TerrainGenEnd#registerLogic, symbol_TerrainGenVoid#registerLogic
Files: mods/mystcraft/src/age_symbols/terrain.rs
