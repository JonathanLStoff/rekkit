---
created: 2026-12-31
updated: 2026-12-31
type: task
status: done
priority: normal
epic: mystcraft-3-code
labels:
- key:other2_b-contracts-age-spawn-a
- mod:mystcraft
- role:test-smith
- step:3
- ticket
closed: 2026-12-31
closed_by: conductor
---

# mystcraft: Contracts A: age-spawn (age_spawn_point)

Write one scenario per attribute for these features from the part spec: age_spawn_point: L4: first spawn is found in a biome near the origin, then a valid random point | L4: spawn platform block is placed under the spawn point. Done: each file exists and make contract-check passes for it.

Size: ~60k tokens.
Covers: age_spawn_point
Read first: spec Ages
Files: planning/mods/mystcraft.contract/age_spawn_point.json

## Resolution

### 2026-12-31T20:44:31Z · @conductor

Every contract file named here exists with scenarios, and make contract-check MOD=mystcraft reports 0 problems. The scenarios are played in the harness step.
