---
created: 2026-12-31
updated: 2026-12-31
type: task
status: done
priority: normal
epic: mystcraft-3-code
labels:
- key:other2_b-contracts-linking-b
- mod:mystcraft
- role:test-smith
- step:3
- ticket
closed: 2026-12-31
closed_by: conductor
---

# mystcraft: Contracts B: linking (link_permissions, link_options_flags, link_teleport)

Write the second, independent contract for these features from the part spec alone, without copying the other contract ticket: link_permissions: L4: a restricted player cannot enter the restricted dimension | L5: permission lists survive a server restart; link_options_flags: L4: Intra Linking allows a link to the same dimension | L4: Disarm keeps mobs and link books behind | L4: Maintain Momentum keeps horizontal velocity rotated by spawn yaw; link_teleport: L4: players get a dimension change and age data; other entities are recreated in the target | L4: the arrival point is lifted until it is clear of blocks | L5: a rider arrives mounted again. Done: each file exists and make contract-check passes for it.

Size: ~60k tokens.
Covers: link_permissions, link_options_flags, link_teleport
Read first: spec Linking
Files: planning/mods/mystcraft.contract_b/link_permissions.json, planning/mods/mystcraft.contract_b/link_options_flags.json, planning/mods/mystcraft.contract_b/link_teleport.json

## Resolution

### 2026-12-31T20:44:31Z · @conductor

Every contract file named here exists with scenarios, and make contract-check MOD=mystcraft reports 0 problems. The scenarios are played in the harness step.
