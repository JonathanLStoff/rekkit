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
blocked_by: ['@mystcraft-contracts-potion', '@mystcraft-contracts-b-17']
---

# mystcraft: Potion symbols: blindness, confusion, enemy regeneration

Port the three potion environmental effects on the shared chunk-tick helper. Done: level 3 and 4 scenarios pass; players are never healed by enemy regeneration.

Size: ~90k tokens.
Covers: effect_blindness, effect_confusion, effect_enemy_regeneration
Read first: spec Environmental effects
Java: EffectBlindness#isTargetValid, EffectEnemyRegeneration#isTargetValid, EffectPotion#tick
Files: mods/mystcraft/src/effects/potion.rs
