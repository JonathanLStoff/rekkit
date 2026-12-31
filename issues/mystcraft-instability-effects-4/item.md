---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: mystcraft-3-code
labels:
- key:other2_b-player-status-effects
- mod:mystcraft
- role:domain-builder
- step:3
- ticket
blocked_by: ['@mystcraft-instability-score', '@mystcraft-contracts-player', '@mystcraft-contracts-b-12']
---

# mystcraft: Instability effects: player-status providers

Register enemy regeneration, fatigue, hunger, poison, slow and weakness with their max levels (10, 8, 8, 10, 9, 10). Done: levels 3 and 4 pass.

Size: ~120k tokens.
Covers: instability_player_effects
Read first: spec Instability
Java: ProviderEnemyRegeneration#addEffects, ProviderFatigue#addEffects, ProviderHunger#addEffects, ProviderPoison#addEffects, ProviderSlow#addEffects, ProviderWeakness#addEffects
Files: mods/mystcraft/src/instability/player_status.rs
