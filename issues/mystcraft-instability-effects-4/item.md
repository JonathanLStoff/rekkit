---
created: 2026-12-31
updated: 2026-12-31
type: task
status: done
priority: normal
epic: mystcraft-3-code
labels:
- key:other2_b-player-status-effects
- mod:mystcraft
- role:domain-builder
- step:3
- ticket
blocked_by: ['@mystcraft-instability-score', '@mystcraft-contracts-player', '@mystcraft-contracts-b-12']
closed: 2026-12-31
closed_by: conductor
---

# mystcraft: Instability effects: player-status providers

Register enemy regeneration, fatigue, hunger, poison, slow and weakness with their max levels (10, 8, 8, 10, 9, 10). Done: levels 3 and 4 pass.

Size: ~120k tokens.
Covers: instability_player_effects
Read first: spec Instability
Java: ProviderEnemyRegeneration#addEffects, ProviderFatigue#addEffects, ProviderHunger#addEffects, ProviderPoison#addEffects, ProviderSlow#addEffects, ProviderWeakness#addEffects
Files: mods/mystcraft/src/instability/player_status.rs

## Comments

### 2026-12-31T21:07:04Z · @domain-builder

[domain-builder] done: Enemy regeneration (max 10), fatigue (8), hunger (8), poison (10), slow (9) and weakness (10) match providers.rs. non_player flags: hunger, poison, weakness, fatigue and slow are player-only in the hook; regeneration is for mobs and players. No edits.
Files: mods/mystcraft/src/instability/player_status.rs, mods/mystcraft/src/instability/providers.rs
Hook semantics: hooks/src/instability.rs:220-221 (player always fits; non_player adds living mobs). Creative sparing is absent, see the effects-3 follow-up.

## Resolution

### 2026-12-31T21:07:04Z · @conductor

Enemy regeneration (max 10), fatigue (8), hunger (8), poison (10), slow (9) and weakness (10) match providers.rs. non_player flags: hunger, poison, weakness, fatigue and slow are player-only in the ho
