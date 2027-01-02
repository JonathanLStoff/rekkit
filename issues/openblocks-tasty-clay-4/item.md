---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:gadgets-tasty_clay
- mod:openblocks
- role:domain-builder
- step:3
- ticket
blocked_by: ['@openblocks-tasty-clay-3', '@openblocks-scaffold-openblocks', '@openblocks-tasty-clay', '@openblocks-tasty-clay-2', '@openblocks-dropped-brick']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: tasty_clay: code

Always edible, eaten adds one brick to the player's bowel count through the bricks feature. Done: make contract-check clean for tasty_clay; its scenarios at the levels in planning/mods/openblocks.features.json pass.

Size: ~90k tokens.
Covers: tasty_clay
Read first: spec tasty_clay
Java: ItemTastyClay#ItemTastyClay, ItemTastyClay#func_77849_c
Files: mods/openblocks/src/gadgets/tasty_clay.rs, mods/openblocks/hooks/src/gadgets/tasty_clay.rs

## Comments

### 2026-12-30T07:17:23Z · @domain-builder

[domain-builder] partial: Eating counts a brick (passes in survival). The bricks dropped at death are written but have never been seen in the game: both death scenarios failed.
Files: mods/openblocks/src/gadgets/tasty_clay.rs, mods/openblocks/hooks/src/gadgets/tasty_clay.rs, mods/openblocks/src/gadgets/bricks.rs, mods/openblocks/hooks/src/gadgets/bricks.rs, mods/openblocks/hooks/src/lib.rs
The bead gadgets-bricks was marked done but both bricks.rs were stubs: I wrote the count and the death drop. lib.rs, my lines: consume_effect and living_drops. TEST: all three contract scenarios about eating fail as written; my version of the brick count passed. LEFT: (1) prove the death drop. No brick was found within 6 blocks, neither in the contract's scenario nor in mine. My guess, NOT tested: thrown backwards at 0.5 a tick they fly about 7 blocks, off the 6-wide platform. Put a wall behind the player ([0, 0, -2] and [0, 1, -2], player at [0, 0, 0]) and look again; if there is still none, look at living_drops in hooks/src/gadgets/bricks.rs. (2) The BOO key, sound, achievement and statistic (brick_key) are not written; that is the second half.

## Resolution

### 2026-12-30T07:39:20Z · @conductor

Eating uses one up and counts one brick (ge1); after death a brick lies behind the player (ge4, with a wall to stop it).
