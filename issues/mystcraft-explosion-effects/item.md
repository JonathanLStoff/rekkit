---
created: 2026-12-31
updated: 2026-12-31
type: task
status: open
priority: normal
epic: mystcraft-3-code
labels:
- key:other_b1-explosions
- mod:mystcraft
- role:domain-builder
- step:3
- ticket
blocked_by: ['@mystcraft-contract-explosion', '@mystcraft-contract-b-11']
---

# mystcraft: Explosion effects: basic, break with and without drops, fire, random blast

Build the four explosion effect ids (0 basic client puff, 1 break with drops, 2 break without drops, 3 fire one time in three) and the one-in-a-thousand random blast in loaded chunks. Driver rules are in other_b1.md (ray march, entity blast, effect loop order); the random blast is capped to one per 20 ticks per world (ours). Done: level 4 scenarios pass for each effect id and for the ray march block set.

Size: ~120k tokens.
Covers: explosions
Read first: spec 8. Hazards
Java: ExplosionEffectBasic#apply, EffectExplosions#tick, ExplosionAdvanced#doExplosionB
Files: mods/mystcraft/src/explosions/effects.rs
