---
created: 2026-12-31
updated: 2026-12-31
type: task
status: done
priority: normal
epic: mystcraft-3-code
labels:
- key:other2_b-contracts-instability-score-b
- mod:mystcraft
- role:test-smith
- step:3
- ticket
closed: 2026-12-31
closed_by: conductor
---

# mystcraft: Contracts B: instability-score (instability_score, instability_effect_selection)

Write the second, independent contract for these features from the part spec alone, without copying the other contract ticket: instability_score: L3: score = age instability + base, scaled by difficulty (x0.25, x0.5, x1, x1.75) | L4: missing sun, moon or biome symbols add their penalty when the age is built; instability_effect_selection: L4: adds one effect level at a time while score exceeds the stabilization total | L4: removes the most expensive effect first when score falls below the total | L3: never adds an effect while score is at or below the total. Done: each file exists and make contract-check passes for it.

Size: ~60k tokens.
Covers: instability_score, instability_effect_selection
Read first: spec Instability
Files: planning/mods/mystcraft.contract_b/instability_score.json, planning/mods/mystcraft.contract_b/instability_effect_selection.json

## Resolution

### 2026-12-31T20:44:32Z · @conductor

Every contract file named here exists with scenarios, and make contract-check MOD=mystcraft reports 0 problems. The scenarios are played in the harness step.
