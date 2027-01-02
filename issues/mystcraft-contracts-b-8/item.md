---
created: 2026-12-31
updated: 2026-12-31
type: task
status: done
priority: normal
epic: mystcraft-3-code
labels:
- key:other2_a-contracts-instability-providers-b
- mod:mystcraft
- role:test-smith
- step:3
- ticket
closed: 2026-12-31
closed_by: conductor
---

# mystcraft: Contracts B: instability-providers (instability_providers, instability_tuning)

Write the second, independent contract for these features from the part spec alone, without copying the other contract ticket: instability_providers: L3: each provider registers with its stabilization, minimum and max level | L4: an age above a provider's minimum gains its effect up to max level | L5: an age keeps its instability score when its chunk reloads; L3: the default values are read from the data table | L4: a missing sun, moon, biome or controller adds its extra score. Done: each file exists and make contract-check passes for it.

Size: ~60k tokens.
Covers: instability_providers, instability_tuning
Read first: spec 2. Systems
Files: planning/mods/mystcraft.contract_b/instability_providers.json, planning/mods/mystcraft.contract_b/instability_tuning.json

## Resolution

### 2026-12-31T20:44:32Z · @conductor

Every contract file named here exists with scenarios, and make contract-check MOD=mystcraft reports 0 problems. The scenarios are played in the harness step.
