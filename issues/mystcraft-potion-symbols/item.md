---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: mystcraft-3-code
labels:
- key:other_a-effects-potion
- mod:mystcraft
- role:domain-builder-pro
- step:3
- ticket
- needs-split
blocked_by: ['@mystcraft-contracts-potion', '@mystcraft-contracts-b-17']
---

# mystcraft: Potion symbols: blindness, confusion, enemy regeneration

Port the three potion environmental effects on the shared chunk-tick helper. Done: level 3 and 4 scenarios pass; players are never healed by enemy regeneration.

Size: ~90k tokens.
Covers: effect_blindness, effect_confusion, effect_enemy_regeneration
Read first: spec Environmental effects
Java: EffectBlindness#isTargetValid, EffectEnemyRegeneration#isTargetValid, EffectPotion#tick
Files: mods/mystcraft/src/effects/potion.rs

## Comments

### 2026-12-31T22:44:04Z · @domain-builder-pro

[domain-builder-pro] partial: Blindness and confusion are implemented and called from the chunk tick. Enemy regeneration is implemented and called, but the candidate filter in hooks/src/instability.rs lets players be picked, so players can be healed (L4 violation). potion.rs left unchanged: it is empty and the behaviour lives in the instability module. Not seen in game.
Files: mods/mystcraft/src/effects/potion.rs (no change)
Implemented: instability/player_status.rs for_provider blindness (200, 0, non_player true), confusion (200, 0, non_player true), enemy_regeneration (50+25*amp, require_sky true, non_player true). Called: instability/mod.rs provider_tick default arm -> player_status::tick -> Action::OnRandomEntity; hooks/src/instability.rs apply() OnRandomEntity arm. Bug: fits = is_player || (non_player && living) includes players for regeneration. Fix in hooks/src/instability.rs: for Apply, exclude players when status is Regeneration (e.g. fits = if matches!(status, Status::Regeneration) { !is_player && living } else { is_player || living }), or add a players flag to the spec. Minor divergences: hook picks from all entities in the player's 16x16 chunk, not one random section list; it only ticks chunks around online players, not every loaded chunk. Checks: cargo check mods/mystcraft OK; make contract-check MOD=mystcraft OK (files only). Tests not run.

### 2026-12-31T22:44:04Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.
