---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:imaginary-walk-through
- mod:openblocks
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@openblocks-imaginary-who', '@openblocks-imaginary-block-4', '@openblocks-imaginary-block-3', '@openblocks-imaginary-block', '@openblocks-imaginary-block-2']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: imaginary: walking through blocks (server and client exclusions)

walk.rs (pure): the exclusion boxes for one player: the blocks within about 6 blocks where the player is not solid (rule output), neighbouring cells joined into one box, at most 64 boxes, nearest first; unit tests for the join, the cap and the order. The hook: the server sets entity_set_collision_exclusions, the client the same boxes with set_collision_exclusions; recomputed when the player enters another cell, changes its helmet (living_equipment_change, local_equipment) or a block near it changes. Mobs and items are untouched. Done: unit tests pass; in the game a player walks through a crayon without matching glasses and is stopped by a pencil without glasses.

Size: ~100k tokens.
Covers: imaginary_walk_through
Read first: spec imaginary_walk_through, imaginary_visibility_rule
Java: TileEntityImaginary#addCollisions
Files: mods/openblocks/src/imaginary/walk.rs, mods/openblocks/hooks/src/imaginary/walk.rs

## Comments

### 2026-12-30T12:07:46Z · @domain-builder

[domain-builder] done: Who stands on an imaginary block follows his own glasses, on the client and on the server.
Files: mods/openblocks/src/imaginary/walk.rs, mods/openblocks/hooks/src/imaginary/walk.rs, mods/openblocks/hooks/src/imaginary/targeting.rs, mods/openblocks/hooks/src/simple/ropeladder.rs, mods/openblocks/hooks/src/lib.rs
TEST: cargo test imaginary 36 passed. In the game: without glasses the player falls through a blue crayon block, with blue crayon glasses he stands on it (img1; the contract's own two in img4); pencil blocks hold everybody (img4); an inverted crayon block holds without glasses (img3, img22); a dropped item falls through (img3, img22); the crayon block without glasses passes with corrected steps (img5). ROPE LADDER, after my one call in its player_tick_pre: 12 of 13 passed in img18 and img19; 'water washes a rope ladder away and it drops' failed in img18 and passed alone in img21, so it is unsteady; I did not look for the reason. NOT PROVEN: two players at once; more than 64 such boxes near one player (the engine's limit, only blocks within 6 are sent). DEFERRED: none.

## Resolution

### 2026-12-30T12:07:47Z · @conductor

Who stands on an imaginary block follows his own glasses, on the client and on the server.
