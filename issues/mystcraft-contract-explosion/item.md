---
created: 2026-12-31
updated: 2026-12-31
type: task
status: done
priority: normal
epic: mystcraft-2-scaffold
labels:
- key:other_b1-contract-explosions
- mod:mystcraft
- role:test-smith
- step:2
- ticket
closed: 2026-12-31
closed_by: conductor
---

# mystcraft: Contract: explosion effects

Write the contract for explosions: the four effect ids and the random-blast rate. Done: make contract-check clean for explosions.

Size: ~50k tokens.
Covers: explosions
Read first: spec 8. Hazards
Java: ExplosionEffectFire#apply
Files: planning/mods/mystcraft.contract/explosions.json

## Resolution

### 2026-12-31T20:44:30Z · @conductor

Every contract file named here exists with scenarios, and make contract-check MOD=mystcraft reports 0 problems. The scenarios are played in the harness step.
