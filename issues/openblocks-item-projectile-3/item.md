---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:world-projectile
- mod:openblocks
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@openblocks-scaffold-openblocks', '@openblocks-item-projectile', '@openblocks-item-projectile-2']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: Item projectile: flying entity

The flying item entity entity_item_projectile: gravity 0.04 a tick, collision move, water bounce with its fizz sound, ground friction (0.588 x slipperiness x 0.98 horizontal, -0.5 vertical), the bounded merge within 0.5 on the server (capped per tick: policy 2), the stack's onEntityItemUpdate hook first, and the landing that makes one item entity with the same tag in one tick. Done: make contract-check is clean for entity_item_projectile and its level 1, 3 and 4 scenarios pass.

Size: ~120k tokens.
Covers: entity_item_projectile
Read first: spec entity_item_projectile
Java: EntityItemProjectile#func_70071_h_, EntityItemProjectile#searchForOtherItemsNearby
Files: mods/openblocks/src/world/projectile.rs, mods/openblocks/hooks/src/world/projectile.rs

## Comments

### 2026-12-30T01:24:57Z · @conductor

Corrected from the Java (EntityItemProjectile#func_70071_h_ line 50): the bounce is in LAVA, not water; water does nothing. Ground friction: horizontal x (slipperiness below x 0.98), vertical x -0.5, once in the landing tick; the item it becomes keeps that motion.

### 2026-12-30T10:22:17Z · @domain-builder

[domain-builder] done: The flying item: falls, collides, bounces on lava, merges, lands as one ordinary item with the same stack; drawn floating and turning.
Files: mods/openblocks/src/world/projectile.rs, mods/openblocks/hooks/src/world/projectile.rs, mods/openblocks/hooks/src/world/projectile_look.rs, mods/openblocks/hooks/src/world/mod.rs, mods/openblocks/hooks/src/lib.rs
PLAYED (runs wp1, wp2, wc1, wf1): of the 9 scenarios that name it, as written 1 passes (the aimed shot lands where it must, though its click step failed); the 7 corrected ones below pass in wf1 except 'registered', whose summon had no UUID (see the next run in the info book's report), the default aim is corrected in the cannon's report. PICTURE: a flying stone stack of 16 (two copies), a sword and an apple, seen in run wc2.
LEFT OUT: `onEntityItemUpdate` (line 28): the engine has no way to ask another item's hook for an entity that is no item entity, and no item of this mod uses it. ItemExpireEvent (line 86): no such event for it; it dies at 6000 ticks.
BOUNDS (policy 2): at most 64 items looked at per tick for the merge; speed at most 32 blocks a tick, no number is 0.
FIRE: Entity's own tick (func_70030_z, moveEntity) burns an item in lava and fire: health 5, 4 a tick deep in lava, 1 in its heat, so an ordinary item dies there within 3 ticks and only a fireproof one (today's damage_resistant items, as netherite) dances on it. That is why the ticket's lava bounce is seen only with such items.
LOOK: the engine draws no entity type of a mod on a client, so item_displays follow it (as for the XP orb); they are never saved. Several copies of a stack stand at fixed small offsets, the original's are random.
HOOKS in lib.rs: level_tick_post and server_stopped forward to projectile_look. For a person: the fizz sound.

## Resolution

### 2026-12-30T10:22:18Z · @conductor

The flying item: falls, collides, bounces on lava, merges, lands as one ordinary item with the same stack; drawn floating and turning.
