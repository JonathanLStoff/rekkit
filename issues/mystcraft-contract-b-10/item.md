---
created: 2026-12-31
updated: 2026-12-31
type: task
status: done
priority: normal
epic: mystcraft-2-scaffold
labels:
- key:other_b1-contract_b-age-data
- mod:mystcraft
- role:test-smith
- step:2
- ticket
closed: 2026-12-31
closed_by: conductor
---

# mystcraft: Contract B: age data

Write the second contract for age_saved_data: per-age lookup and the effect and symbol counts. Done: make contract-check clean for age_saved_data.

Size: ~50k tokens.
Covers: age_saved_data
Read first: spec 2. Systems
Java: AgeData#getAge
Files: planning/mods/mystcraft.contract_b/age_saved_data.json

## Resolution

### 2026-12-31T20:44:30Z · @conductor

Every contract file named here exists with scenarios, and make contract-check MOD=mystcraft reports 0 problems. The scenarios are played in the harness step.
