---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: open
priority: normal
epic: thaumcraft-3
---

# horizon: add_hit_effects is skipped when block particles are hidden

crack_particle (horizon-client/src/game/blocks/block_particles.rs:120-123) returns before the hook when the player's hide_block_particles setting is on, so Thaumcraft's jars do not wobble when hit for that player. The hook's own doc states this behaviour; the original's addBlockHitEffects does not depend on such a setting. Low priority.
