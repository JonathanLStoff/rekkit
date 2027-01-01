---
created: 2026-12-31
updated: 2026-12-31
type: task
status: done
priority: normal
epic: mystcraft-2-scaffold
labels:
- key:block_entities-contract-star-fissure-te-b
- mod:mystcraft
- role:test-smith
- step:2
- ticket
closed: 2026-12-31
closed_by: conductor
---

# mystcraft: Contract B: star_fissure_te

Write the contract for the star fissure tile entity: a bounding volume only, no inventory, sides or gauge, from the Java and the spec's Machines section, with scenarios per attribute at their levels. Do not read the other contract. Done: make contract-check is clean for star_fissure_te.

Size: ~60k tokens.
Covers: star_fissure_te
Read first: spec Machines / devices
Files: planning/mods/mystcraft.contract_b/star_fissure_te.json

## Resolution

### 2026-12-31T20:44:30Z · @conductor

Every contract file named here exists with scenarios, and make contract-check MOD=mystcraft reports 0 problems. The scenarios are played in the harness step.
