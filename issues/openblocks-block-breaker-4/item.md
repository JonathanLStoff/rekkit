---
created: 2026-12-29
updated: 2026-12-30
type: task
status: done
priority: normal
epic: openblocks-3-code
labels:
- key:world-blockbreaker
- mod:openblocks
- role:domain-builder
- step:3
- ticket
blocked_by: ['@openblocks-block-breaker-3', '@openblocks-block-breaker', '@openblocks-block-breaker-2']
closed: 2026-12-30
closed_by: conductor
---

# openblocks: Block Breaker: redstone edge, break, drops

Block Breaker behaviour: the rising edge from neighbor_changed (server, reads level_has_neighbor_signal and compares it with the stored signal) breaks the target once; the 5-tick active timer in block_entity_tick; the break as a player with a diamond pickaxe (player_destroy_block into the inventory on the opposite side, the rest in the world); the bedrock and hardness -1 refusals reading the target's own x (the original's z-for-x bug is fixed); the 1-slot refusing inventory; the piston sound on each trigger. Done: make contract-check is clean for blockbreaker and its level 1, 3 and 4 scenarios pass.

Size: ~80k tokens.
Covers: blockbreaker, world_fake_player_actions
Read first: spec blockbreaker
Java: BlockBlockBreaker#func_149651_a, TileEntityBlockBreaker#func_145845_h, TileEntityBlockBreaker#canBreakBlock, TileEntityBlockBreaker#breakBlock
Files: mods/openblocks/src/world/blockbreaker.rs, mods/openblocks/hooks/src/world/blockbreaker.rs

## Comments

### 2026-12-30T01:21:27Z · @conductor

No edge check: TileEntityBlockBreaker#onNeighbourChanged triggers on EVERY neighbour update while powered (unlike placer and dropper). Do not compare with a stored signal. The break itself runs as a block event, not inside the neighbour update.

### 2026-12-30T09:27:01Z · @domain-builder

[domain-builder] done: Block Breaker works: breaks at every neighbour change under a signal, as a player with a diamond pickaxe; drops go behind it. tomfoolery.weAreSeriousPeople is Live and the brick key is proven in the game.
Files: mods/openblocks/src/world/mod.rs, mods/openblocks/src/world/six_ways.rs, mods/openblocks/src/world/blockbreaker.rs, mods/openblocks/hooks/src/world/mod.rs, mods/openblocks/hooks/src/world/acts.rs, mods/openblocks/hooks/src/world/blockbreaker.rs, mods/openblocks/hooks/src/lib.rs, mods/openblocks/src/base/config.rs
TEST: cargo test (domain crate) 232 + 1 passed, clippy clean; make hooks-cargo clippy -D warnings clean. Played: of the contract's 16 breaker scenarios 13 pass as written (runs wbb1, wbb2); 3 cannot as written and pass with corrected steps (runs wlast1, wlast2). The wrench's three breaker scenarios pass (east and north faces wbb4, sneaking wbb2). lib.rs: two forwards, world::acts::level_tick and world::acts::stopped. Bugs of the original fixed: hardness read in the wrong cell (z for x). Differences: the one slot that refuses everything is no container at all; the glow's timer is saved; several updates of one breaker within a tick count once (today's redstone sends more of them, each would play the piston sound); the target's chunk is never loaded. As the original: water and lava before a powered breaker are removed (run wbb4), what a broken chest held goes into the inventory behind, a furnace there takes ore (ItemDistribution gets the far side). Placed by a player looking down it faces up (run wfi2). Brick key: setting off, one brick, count one less, statistic 1, achievement; setting on, nothing (runs wky1 and wlast2). Not proven: the break event cancelled by another mod, spawn protection. For a person: the piston sound's volume and pitch, the break particles.

## Resolution

### 2026-12-30T09:27:01Z · @conductor

Block Breaker works: breaks at every neighbour change under a signal, as a player with a diamond pickaxe; drops go behind it. tomfoolery.weAreSeriousPeople is Live and the brick key is proven in the g
