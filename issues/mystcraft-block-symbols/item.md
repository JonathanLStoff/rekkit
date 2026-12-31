---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: mystcraft-3-code
labels:
- key:other_a-effects-block
- mod:mystcraft
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@mystcraft-contracts-potion', '@mystcraft-contracts-b-17', '@mystcraft-contracts-decay-3', '@mystcraft-contracts-b-18']
---

# mystcraft: Block symbols: crumble, erosion, decay basic and black

Port the four block-changing environmental effects with the crumble mapping table and the ore-dictionary registration. Done: each effect's level 3 and 4 scenarios pass.

Size: ~150k tokens.
Covers: effect_crumble, effect_erosion, effect_decay_basic, effect_decay_black
Read first: spec Environmental effects
Java: EffectCrumble#tick, EffectErosion#tick, EffectDecayBasic#genDecay, EffectDecayBlack#genDecay
Files: mods/mystcraft/src/effects/crumble.rs, mods/mystcraft/src/effects/erosion.rs, mods/mystcraft/src/effects/decay.rs
