---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: mystcraft-3-code
labels:
- key:other_b1-environment-effects
- mod:mystcraft
- role:domain-builder
- step:3
- ticket
blocked_by: ['@mystcraft-contract-environment', '@mystcraft-contract-b-12', '@mystcraft-age-data']
---

# mystcraft: Environment effects: lightning, meteors, extra ticks, scorched, potions

Build the per-chunk environment effects with their rare-chance rates as other_b1.md states, and the six timed potion effects (weakness, poison, slow, fatigue, hunger, jump) with their amplifiers and durations. Sky-visible target test is the top-sky flag at the entity's feet (other_b1.md). Lightning, meteors capped (ours). Potion numeric ids to check against the game's table. Done: level 4 scenarios pass for lightning, meteors, scorched and the weakness effect.

Size: ~150k tokens.
Covers: environment_effects, effect_weakness
Read first: spec 8. Hazards, 5. World generation & resources
Java: EffectPotion#tick, EffectWeakness#getEffect, EffectSlow#getEffect
Files: mods/mystcraft/src/environment/effects.rs
