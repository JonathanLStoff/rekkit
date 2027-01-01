---
created: 2026-12-31
updated: 2026-12-31
type: task
status: done
priority: normal
epic: mystcraft-3-code
labels:
- key:other2_b-contracts-hazards-b
- mod:mystcraft
- role:test-smith
- step:3
- ticket
closed: 2026-12-31
closed_by: conductor
---

# mystcraft: Contracts B: hazards (instability_hazard_effects)

Write the second, independent contract for these features from the part spec alone, without copying the other contract ticket: instability_hazard_effects: L3: each hazard keeps its trigger, cost and max level from the effect table | L4: each hazard's trigger, cost and weight come from the effect table, and rates from its effect part. Done: each file exists and make contract-check passes for it.

Size: ~60k tokens.
Covers: instability_hazard_effects
Read first: spec Instability
Files: planning/mods/mystcraft.contract_b/instability_hazard_effects.json

## Resolution

### 2026-12-31T20:44:31Z · @conductor

Every contract file named here exists with scenarios, and make contract-check MOD=mystcraft reports 0 problems. The scenarios are played in the harness step.
