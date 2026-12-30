---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: icbm-3-code
labels:
- key:carriers-lit-explosive
- mod:icbm
- role:domain-builder
- step:3
- ticket
blocked_by: ['@icbm-explosive-block', '@icbm-contracts-carriers', '@icbm-contracts-carriers-2']
---

# rustbm: Lit explosive entity: fuse, gravity, explode

Build the lit explosive entity (id 50): the fuse from the kind, the drift and gravity per tick, the explode path into createBaoZha, the NBT fuse byte. Done: make contract-check clean for explosive; its L1, L3 and L5 scenarios pass.

Size: ~100k tokens.
Covers: explosive
Read first: spec Carriers: lit explosive entity
Java: EZhaDan#j_, EZhaDan#explode, EZhaDan#destroyedByExplosion
Files: mods/icbm/src/explosive.rs, mods/icbm/hooks/src/glue/explosive.rs

## Comments

### 2026-12-28T09:46:46Z · @hook-engineer

[hook-engineer] partial: Lit explosive (vanilla TNT showing our block, tags for kind and facing, fuse end runs blast::start) written in glue/explosive.rs; same clippy error as icbm-explosive-block; drift, gravity and blast destruction not ported.
Files: mods/icbm/src/explosive.rs, mods/icbm/hooks/src/glue/explosive.rs, mods/icbm/hooks/src/glue/mod.rs, mods/icbm/hooks/src/glue/blast.rs, mods/icbm/hooks/src/lib.rs
HOOKS: Block part on the 23 rustbm:<name>_explosives and rustbm:s_mine (block_key/block_part) -> neighbor_changed, on_place (queue a check), can_survive (true), set_placed_by (facing from the placer's yaw and eye height, Java determineOrientation), use_item_on (wrench turns facing via rekkit_core::materials::is_wrench; flint and steel primes), on_block_exploded (prime short). Level hooks: block_step_on (queues the block; tick primes S-mines), entity_tick_pre fly (lit TNT with our tags: fuse <= 1 -> blast::start with What::Kind and Source dig = facing step, cancels the game's explosion), level_tick_post tick (primes queued explosives with redstone or fire/lava beside them, and stepped S-mines). prime(host, level, pos, short) is pub(super); blast.rs light body calls it with short=true. CONTRACT NEEDS (block JSON, other ticket): block state property `facing` with values down, up, north, south, west, east (default used when missing: south); no block entity (the kind is the block id, so explosiveID is not saved; contract L5 says tile entity explosiveID: deviation). Lit explosive: vanilla minecraft:tnt entity with block_state Name rustbm:<name>, tags icbm_kind:<kind id> and icbm_facing:<index 0-5>, nbt fuse Short, Motion. CHECK: cargo fmt done; cargo clippy --all-targets -D warnings for mods/icbm passed; mods/icbm/hooks clippy FAILS with one error: struct Explosive(Kind) field 0 is never read (fix: make it a unit struct `struct Explosive;` and register with `r.block_part(block, Explosive)`). Not run after that fix.
