---
created: 2026-12-31
updated: 2026-12-31
type: task
status: done
priority: normal
epic: mystcraft-3-code
labels:
- key:other2_b-hazard-effects-a
- mod:mystcraft
- role:domain-builder
- step:3
- ticket
blocked_by: ['@mystcraft-instability-score']
closed: 2026-12-31
closed_by: conductor
---

# mystcraft: Instability effects: crumble, volcano, lightning, meteors

Register the crumble, volcano, lightning and meteor effects with their table values (volcano max 3, lightning max 20, crumble max 20). Done: level 3 scenarios pass; level 4 for the four effects passes.

Size: ~100k tokens.
Read first: spec Instability
Java: ProviderCrumble#addEffects, ProviderVolcano#addEffects, ProviderLightning#addEffects, ProviderMeteor#addEffects
Files: mods/mystcraft/src/instability/hazards_a.rs

## Comments

### 2026-12-31T21:06:54Z · @domain-builder

[domain-builder] done: Crumble (max 20), volcano (max 3), lightning (max 20), meteor (no max) match providers.rs and the excerpts (one effect per level). No edits.
Files: mods/mystcraft/src/instability/hazards_a.rs, mods/mystcraft/src/instability/providers.rs, mods/mystcraft/src/instability/mod.rs
provider_tick loops per level for lightning and meteor; populate loops per level for volcano. Clippy core clean.

## Resolution

### 2026-12-31T21:06:54Z · @conductor

Crumble (max 20), volcano (max 3), lightning (max 20), meteor (no max) match providers.rs and the excerpts (one effect per level). No edits.
