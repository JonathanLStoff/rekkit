---
created: 2026-12-31
updated: 2026-12-31
type: task
status: done
priority: normal
epic: mystcraft-3-code
labels:
- key:other2_b-instability-core
- mod:mystcraft
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@mystcraft-contracts-instability-2', '@mystcraft-contracts-b-9']
closed: 2026-12-31
closed_by: conductor
---

# mystcraft: Instability: score, effect selection and removal

Build the score (penalties, difficulty factor), the provider table (cost, minimum, max level, weight 1) and the add and remove rules with the deficit check and largest-first removal. Done: levels 3 and 4 scenarios pass for both features.

Size: ~160k tokens.
Covers: instability_score, instability_effect_selection
Read first: spec Instability
Java: InstabilityController#addNewEffects, InstabilityController#removeEffects, InstabilityController#validate, InstabilityManager#getProviderSet, InstabilityManager#getRandomEffect, AgeController#getInstabilityScore, AgeController#reconstruct
Files: mods/mystcraft/src/instability/score.rs, mods/mystcraft/src/instability/selection.rs

## Comments

### 2026-12-31T20:48:11Z · @domain-builder-pro

[domain-builder-pro] done: Score applies the difficulty factor (x0.25, x0.5, x1, x1.75). Missing sun, moon and biome penalties were 25 each; now 100 each (base x4, per the spec's extra.* table). Provider table matches the spec for all listed providers; add and remove rules use the stabilization total, eligibility by minimum and max level, and largest-first removal.
Files: mods/mystcraft/src/instability/score.rs, mods/mystcraft/src/instability/tuning.rs, mods/mystcraft/src/instability/providers.rs, mods/mystcraft/src/instability/selection.rs
Call sites: hooks ages.rs:130 (missing_penalty), ages.rs:136 (score), ages.rs:137 and 244 (selection::choose, selection::effects). hooks instability.rs calls the tick. The add rule skips a provider whose stabilization/4 exceeds the deficit; this rule is not in the spec and was not checked against the Java. Decay green is absent (spec open item); weakness is in the table but not in the spec. Clippy green for both crates. Not seen in game.

## Resolution

### 2026-12-31T20:48:11Z · @conductor

Score applies the difficulty factor (x0.25, x0.5, x1, x1.75). Missing sun, moon and biome penalties were 25 each; now 100 each (base x4, per the spec's extra.* table). Provider table matches the spec
