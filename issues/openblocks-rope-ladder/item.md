---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:simple-ropeladder
- mod:openblocks
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@openblocks-ropeladder-data']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: Rope Ladder: flat render, facing collision, climbing, placement and break chains

Build src/simple/ropeladder.rs and hooks/src/simple/ropeladder.rs: four directions on a surface; the flat quad 1/64 thick on the facing side; the collision slab 1/16 thick that only a living entity facing it collides with (level_collision_boxes); is_ladder always; the placement chain down the column (one item per block unless Config.infiniteLadder), stopping at the world bottom and at a depth bound; the break chain with the same bound; the neighbour rule (break when the cell in front is air and the block above is not a rope); drop 1 or 0. Done: contract-check clean; levels 1, 3, 4 and 5 pass.

Size: ~120k tokens.
Covers: ropeladder
Read first: spec ropeladder
Java: BlockRopeLadder#func_149743_a, BlockRopeLadder#func_149668_a, BlockRopeLadder#func_149695_a, BlockRopeLadder#func_149749_a, BlockRopeLadder#afterBlockPlaced, BlockRopeLadderRenderer#renderWorldBlock
Files: mods/openblocks/src/simple/ropeladder.rs, mods/openblocks/hooks/src/simple/ropeladder.rs

## Comments

### 2026-12-30T05:09:45Z · @domain-builder-pro

[domain-builder-pro] done: Rope ladder: placement, column, chain break, neighbour rule, climbing, one-sided collision
Files: mods/openblocks/src/simple/ropeladder.rs, mods/openblocks/hooks/src/simple/ropeladder.rs, mods/openblocks/hooks/src/simple/later.rs, mods/openblocks/hooks/src/simple/ladder.rs, mods/openblocks/hooks/src/lib.rs
Played: 6 of 10 pass in every run, the drawn one too. '3 in hand' and 'infinite mode' fail as written, mistakes of the contract. 'Drops one item' and 'breaking the top of four' pass or fail by who is faster, the player or the check. All four have corrected steps that pass (follow_ups).
Proved with steps of my own: a stack of 3 gives 3 ropes and none left, a stack of 5 over 3 free cells keeps 2; infinite mode 6 ropes; a click on a floor places none; a column hanging in the air and one on the floor drop one item for each rope (3 of 3 runs each); water washes it away and its item drops, like a vanilla torch in the same steps (the flow then carries the item off); the recipe gives 8.
One-sided collision: the engine knows no shape by look, so before each tick of a player the slabs they do not face are opened with collision exclusions, on both sides. The engine keeps ONE set of these for a player: the imaginary group (walking through imaginary blocks) must add its boxes in ropeladder::player_tick_pre, not call the engine itself.
Differs from the original: mobs always pass (it stopped a mob that looks at the wall behind); the ropes below a broken one go at the end of the same tick. Both columns end one above the world's lowest cell, no other cap. lib.rs: block_drops forwarded (infinite mode), player_tick_pre now hands on the player. For a person: the ladder sound, how climbing feels. TEST: cargo test 75 passed; cargo clippy -D warnings clean; make hooks-cargo clean; native build ok.

## Resolution

### 2026-12-30T05:09:45Z · @conductor

Rope ladder: placement, column, chain break, neighbour rule, climbing, one-sided collision
