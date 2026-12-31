---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: mystcraft-3-code
labels:
- key:other2_b-hazard-effects-a
- mod:mystcraft
- role:domain-builder
- step:3
- ticket
blocked_by: ['@mystcraft-instability-score']
---

# mystcraft: Instability effects: crumble, volcano, lightning, meteors

Register the crumble, volcano, lightning and meteor effects with their table values (volcano max 3, lightning max 20, crumble max 20). Done: level 3 scenarios pass; level 4 for the four effects passes.

Size: ~100k tokens.
Read first: spec Instability
Java: ProviderCrumble#addEffects, ProviderVolcano#addEffects, ProviderLightning#addEffects, ProviderMeteor#addEffects
Files: mods/mystcraft/src/instability/hazards_a.rs
