---
created: 2026-12-31
updated: 2026-12-31
type: task
status: done
priority: normal
epic: mystcraft-3-code
labels:
- key:other2_b-hazard-effects-b
- mod:mystcraft
- role:domain-builder
- step:3
- ticket
blocked_by: ['@mystcraft-instability-score', '@mystcraft-contracts-hazards', '@mystcraft-contracts-b-11']
closed: 2026-12-31
closed_by: conductor
---

# mystcraft: Instability effects: erosion, explosion, scorched, blindness, confusion

Register the erosion, explosion, scorched, blindness and confusion effects with their table values (erosion max 2, explosion max 20, scorched max 2, blindness and confusion max 1). Done: level 3 and 4 scenarios pass.

Size: ~100k tokens.
Covers: instability_hazard_effects
Read first: spec Instability
Java: ProviderErosion#addEffects, ProviderExplosion#addEffects, ProviderScorched#addEffects, ProviderBlindness#addEffects, ProviderConfusion#addEffects
Files: mods/mystcraft/src/instability/hazards_b.rs

## Comments

### 2026-12-31T21:06:59Z · @domain-builder

[domain-builder] done: Erosion (max 2), explosion (max 20), scorched (max 2), blindness and confusion (max 1) match providers.rs and the excerpts. No edits. Scorched ignites only living entities (hooks/src/instability.rs Ignite branch, fits = living); blocks are not set alight.
Files: mods/mystcraft/src/instability/hazards_b.rs, mods/mystcraft/src/instability/providers.rs, mods/mystcraft/src/instability/mod.rs
Open point answered from code only: the original's EffectScorched body was not read, so block scorching in the original is unverified. Creative players are not spared: hooks/src/instability.rs has no creative check and is_player always fits the Apply branch (lines 220-221).

## Resolution

### 2026-12-31T21:06:59Z · @conductor

Erosion (max 2), explosion (max 20), scorched (max 2), blindness and confusion (max 1) match providers.rs and the excerpts. No edits. Scorched ignites only living entities (hooks/src/instability.rs Ig
