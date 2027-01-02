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
- needs-split
blocked_by: ['@mystcraft-contracts-potion', '@mystcraft-contracts-b-17', '@mystcraft-contracts-decay-3', '@mystcraft-contracts-b-18']
---

# mystcraft: Block symbols: crumble, erosion, decay basic and black

Port the four block-changing environmental effects with the crumble mapping table and the ore-dictionary registration. Done: each effect's level 3 and 4 scenarios pass.

Size: ~150k tokens.
Covers: effect_crumble, effect_erosion, effect_decay_basic, effect_decay_black
Read first: spec Environmental effects
Java: EffectCrumble#tick, EffectErosion#tick, EffectDecayBasic#genDecay, EffectDecayBlack#genDecay
Files: mods/mystcraft/src/effects/crumble.rs, mods/mystcraft/src/effects/erosion.rs, mods/mystcraft/src/effects/decay.rs

## Comments

### 2026-12-31T22:44:00Z · @domain-builder-pro

[domain-builder-pro] partial: crumble and erosion are implemented and called from the tick hook. decay basic and black are implemented but never called: no chunk-populate call exists in hooks. No files changed. Not seen in game.
effects/crumble.rs, effects/erosion.rs and effects/decay.rs are 1-line blank files, so nothing lives there. crumble: mods/mystcraft/src/instability/hazards_b.rs:65 (crumble), dispatched at src/instability/mod.rs:167, called from mods/mystcraft/hooks/src/instability.rs:144 via instability::tick. Gap: no ore-dictionary registration (L4); the mapping is a hardcoded list (ore suffix + 6 blocks) that maps to stone. erosion: src/instability/hazards_b.rs:6 (erosion), dispatched at src/instability/mod.rs:172, called via the same tick. Chunk-populate veins (1-in-4 and 1-in-8) are not implemented here. decay basic: src/instability/decay.rs populate (Kind::White/Blue/Purple/Red via basic()). decay black: src/instability/decay.rs populate Kind::Black. Both are reached only from src/instability/mod.rs:199 in the populate() function, which has no caller in hooks/ or src/. Gap: black walks down to y<0 instead of stopping at DECAY_MIN (spec L4). Engine gap: no chunk-populate hook found in horizon; needs a horizon follow_up. contract-check passes; cargo check of mods/mystcraft/hooks passes.

### 2026-12-31T22:44:00Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.
