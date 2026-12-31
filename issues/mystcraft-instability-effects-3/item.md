---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: mystcraft-3-code
labels:
- key:other2_b-hazard-effects-b
- mod:mystcraft
- role:domain-builder
- step:3
- ticket
blocked_by: ['@mystcraft-instability-score', '@mystcraft-contracts-hazards', '@mystcraft-contracts-b-11']
---

# mystcraft: Instability effects: erosion, explosion, scorched, blindness, confusion

Register the erosion, explosion, scorched, blindness and confusion effects with their table values (erosion max 2, explosion max 20, scorched max 2, blindness and confusion max 1). Done: level 3 and 4 scenarios pass.

Size: ~100k tokens.
Covers: instability_hazard_effects
Read first: spec Instability
Java: ProviderErosion#addEffects, ProviderExplosion#addEffects, ProviderScorched#addEffects, ProviderBlindness#addEffects, ProviderConfusion#addEffects
Files: mods/mystcraft/src/instability/hazards_b.rs
