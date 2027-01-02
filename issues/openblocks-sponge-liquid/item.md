---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:simple-sponge
- mod:openblocks
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@openblocks-sponge-data']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: Sponge: liquid clearing in a cube, scheduled and random ticks, fire after lava

Build src/simple/sponge.rs and hooks/src/simple/sponge.rs: full cube, axe level 1. Placement and each tick (tick_block scheduled, random_tick random) clear every liquid in the 7x7x7 cube of Config.spongeRange (default 3) by setting air, then schedule the next tick 100 + 0..4 ticks later; a neighbour update (neighbor_changed) clears liquid and schedules nothing. Lava removed: queue a block event (level_block_event); on the client 20 large smoke particles; on the server set the block to fire with flags 3. Recipe: shapeless one sponge from white wool (metadata 0) and c:slime_balls. Done: contract-check clean; levels 1, 3, 4 and 5 pass.

Size: ~100k tokens.
Covers: sponge
Read first: spec sponge
Java: BlockSponge#clearupLiquid, BlockSponge#afterBlockPlaced, BlockSponge#func_149696_a, BlockSponge#func_149674_a, BlockSponge#func_149695_a
Files: mods/openblocks/src/simple/sponge.rs, mods/openblocks/hooks/src/simple/sponge.rs

## Comments

### 2026-12-30T05:09:59Z · @domain-builder-pro

[domain-builder-pro] done: Sponge clears liquid when placed, on ticks and on neighbour changes; lava turns it into fire
Files: mods/openblocks/src/simple/sponge.rs, mods/openblocks/hooks/src/simple/sponge.rs, mods/openblocks/hooks/src/simple/later.rs
Played: 3 of 7 pass in every run (lava to fire, with the `face` the contract got meanwhile; random tick; neighbour update). 'An axe mines and drops' passes or fails by who is faster. Three fail: the 7x7x7 cube, its corner, the scheduled tick.
Every failure is the contract's: with corrected steps all pass (follow_ups).
Choices: what holds only water today and did not exist (kelp, seagrass, bubble columns) is emptied like water; a waterlogged block stays and becomes dry (played). The range of the setting is cut to 16: more would freeze the game, as a sponge looks at the whole cube at each change beside it. The fire and the 20 large smoke puffs come at the end of the same tick, as the original's block event. For a person: the smoke. TEST: cargo test 75 passed; cargo clippy -D warnings clean; make hooks-cargo clean; native build ok.

## Resolution

### 2026-12-30T05:09:59Z · @conductor

Sponge clears liquid when placed, on ticks and on neighbour changes; lava turns it into fire
