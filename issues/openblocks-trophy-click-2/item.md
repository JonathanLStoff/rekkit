---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:decor-trophy-behaviours-creeper-skeleton
- mod:openblocks
- role:domain-builder
- step:3
- ticket
blocked_by: ['@openblocks-trophy-block', '@openblocks-trophy-25']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: trophy click behaviours: creeper explosion and skeleton arrow

Write the creeper and the skeleton behaviours in src/decor/trophy_behaviour_creeper_skeleton.rs and hooks/src/decor/trophy_behaviour_creeper_skeleton.rs. Creeper: an explosion at the block with power 2.0, the player as its source, no block damage (level_explode; the answer to open question 6), cooldown 0. Skeleton: an arrow spawned with summon at the block's top (y + 1) with Motion going up at speed 40, a sideways random of -5..+4 in x and z (nextInt(10) - 5) and damage 0.1, the sound random.bow, cooldown 0; the arrow is an ordinary summon, no gap. Done: the two scenarios at L4 pass (the explosion breaks no block, the arrow is spawned upward), and make contract-check is clean for both.

Size: ~90k tokens.
Covers: Creeper, Skeleton, trophy_behaviours
Read first: spec trophy
Java: ITrophyBehavior, TrophyHandler.Trophy
Files: mods/openblocks/src/decor/trophy_behaviour_creeper_skeleton.rs, mods/openblocks/hooks/src/decor/trophy_behaviour_creeper_skeleton.rs

## Comments

### 2026-12-30T10:22:30Z · @domain-builder

[domain-builder] done: The creeper explodes without breaking blocks or hurting the player; the skeleton shoots a weak arrow up.
Files: mods/openblocks/hooks/src/decor/trophy_behaviour_creeper_skeleton.rs, mods/openblocks/src/decor/trophy_behaviour_creeper_skeleton.rs
Both contract scenarios pass (trophy-2, trophy-fix3). No second arrow during the cooldown (trophy-own1). That the player is spared by the explosion and that the arrow cannot be picked up were not measured.

## Resolution

### 2026-12-30T10:22:30Z · @conductor

The creeper explodes without breaking blocks or hurting the player; the skeleton shoots a weak arrow up.
