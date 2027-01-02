---
created: 2026-12-31
updated: 2026-12-31
type: task
status: done
priority: normal
epic: mystcraft-2-scaffold
labels:
- key:other_b1-contract_b-environment-effects
- mod:mystcraft
- role:test-smith
- step:2
- ticket
closed: 2026-12-31
closed_by: conductor
---

# mystcraft: Contract B: environment effects and weakness

Write the second contracts for environment_effects and effect_weakness: the potion amplifiers and durations. Done: make contract-check clean for both.

Size: ~60k tokens.
Covers: environment_effects, effect_weakness
Read first: spec 8. Hazards
Java: EffectPotion#tick, EffectWeakness#getEffect
Files: planning/mods/mystcraft.contract_b/environment_effects.json, planning/mods/mystcraft.contract_b/effect_weakness.json

## Resolution

### 2026-12-31T20:44:30Z · @conductor

Every contract file named here exists with scenarios, and make contract-check MOD=mystcraft reports 0 problems. The scenarios are played in the harness step.
