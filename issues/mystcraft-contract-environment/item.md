---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: mystcraft-2-scaffold
labels:
- key:other_b1-contract-environment-effects
- mod:mystcraft
- role:test-smith
- step:2
- ticket
---

# mystcraft: Contract: environment effects and weakness

Write the contracts for environment_effects (lightning, meteors, extra ticks, scorched, potions) and effect_weakness, with their chance rates. Done: make contract-check clean for both.

Size: ~60k tokens.
Covers: environment_effects, effect_weakness
Read first: spec 8. Hazards
Java: EffectLightning#tick, EffectMeteor#tick
Files: planning/mods/mystcraft.contract/environment_effects.json, planning/mods/mystcraft.contract/effect_weakness.json
