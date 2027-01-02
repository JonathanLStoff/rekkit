---
created: 2026-12-31
updated: 2026-12-31
type: task
status: done
priority: normal
epic: mystcraft-2-scaffold
labels:
- key:other_b1-contract-environment-effects
- mod:mystcraft
- role:test-smith
- step:2
- ticket
closed: 2026-12-31
closed_by: conductor
---

# mystcraft: Contract: environment effects and weakness

Write the contracts for environment_effects (lightning, meteors, extra ticks, scorched, potions) and effect_weakness, with their chance rates. Done: make contract-check clean for both.

Size: ~60k tokens.
Covers: environment_effects, effect_weakness
Read first: spec 8. Hazards
Java: EffectLightning#tick, EffectMeteor#tick
Files: planning/mods/mystcraft.contract/environment_effects.json, planning/mods/mystcraft.contract/effect_weakness.json

## Resolution

### 2026-12-31T20:44:30Z · @conductor

Every contract file named here exists with scenarios, and make contract-check MOD=mystcraft reports 0 problems. The scenarios are played in the harness step.
