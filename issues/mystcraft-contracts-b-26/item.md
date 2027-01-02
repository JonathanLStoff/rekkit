---
created: 2026-12-31
updated: 2026-12-31
type: task
status: done
priority: normal
epic: mystcraft-3-code
labels:
- key:other_b3-contracts-terrain-generators-1-b
- mod:mystcraft
- role:test-smith
- step:3
- ticket
closed: 2026-12-31
closed_by: conductor
---

# mystcraft: Contracts B: terrain_gen_normal, terrain_gen_flat, terrain_gen_nether

Write the second, independent contract of each pair for these features from the part spec. One level 3 or 4 scenario per attribute. Spec: other_b3.md (Age symbols). Done: each file exists and make contract-check passes for it.

Size: ~60k tokens.
Covers: terrain_gen_normal, terrain_gen_flat, terrain_gen_nether
Read first: spec Age symbols
Files: planning/mods/mystcraft.contract_b/terrain_gen_normal.json, planning/mods/mystcraft.contract_b/terrain_gen_flat.json, planning/mods/mystcraft.contract_b/terrain_gen_nether.json

## Resolution

### 2026-12-31T20:44:31Z · @conductor

Every contract file named here exists with scenarios, and make contract-check MOD=mystcraft reports 0 problems. The scenarios are played in the harness step.
