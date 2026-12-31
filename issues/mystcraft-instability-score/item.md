---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: mystcraft-3-code
labels:
- key:other2_b-instability-core
- mod:mystcraft
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@mystcraft-contracts-instability-2', '@mystcraft-contracts-b-9']
---

# mystcraft: Instability: score, effect selection and removal

Build the score (penalties, difficulty factor), the provider table (cost, minimum, max level, weight 1) and the add and remove rules with the deficit check and largest-first removal. Done: levels 3 and 4 scenarios pass for both features.

Size: ~160k tokens.
Covers: instability_score, instability_effect_selection
Read first: spec Instability
Java: InstabilityController#addNewEffects, InstabilityController#removeEffects, InstabilityController#validate, InstabilityManager#getProviderSet, InstabilityManager#getRandomEffect, AgeController#getInstabilityScore, AgeController#reconstruct
Files: mods/mystcraft/src/instability/score.rs, mods/mystcraft/src/instability/selection.rs
