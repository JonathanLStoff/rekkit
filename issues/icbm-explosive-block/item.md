---
created: 2026-12-28
updated: 2026-12-28
type: task
status: open
priority: normal
epic: icbm-3-code
labels:
- key:carriers-explosive-block
- mod:icbm
- role:domain-builder
- step:3
- ticket
blocked_by: ['@icbm-explosive-registry', '@icbm-blast-core', '@icbm-contracts-carriers', '@icbm-contracts-carriers-2']
---

# rustbm: Explosive block and S-mine: placement, priming, texture, facing

Build the 22 <kind>_explosives blocks and the s_mine block: the tile entity holding the explosive id, the 6-way facing with the wrench, the sprite index formula, the priming causes (redstone, fire or lava neighbours, flint and steel, remote, neighbour blast), the banned-placement drop, the S-mine's 0.2 m plate. Hooks side in mods/icbm/hooks/src/glue/explosive.rs. Done: make contract-check clean for the blocks; their L1, L3 and L4 scenarios pass.

Size: ~150k tokens.
Covers: s_mine, condensed_explosives, shrapnel_explosives, incendiary_explosives, chemical_explosives, anvil_explosives, repulsive_explosives, attractive_explosives, fragmentation_explosives, contagious_explosives, sonic_explosives, breaching_explosives, rejuvenation_explosives, thermobaric_explosives, nuclear_explosives, emp_explosives, exothermic_explosives, endothermic_explosives, anti_gravitational_explosives, ender_explosives, hypersonic_explosives, antimatter_explosives, red_matter_explosives
Read first: spec Carriers: explosive block, Carriers: S-mine
Java: BZhaDan#onBlockPlacedBy, BZhaDan#yinZha, BZhaDan#onNeighborBlockChange, BZhaDan#onBlockActivated, BZhaDan#determineOrientation, BZhaDan#a
Files: mods/icbm/src/explosive.rs, mods/icbm/hooks/src/glue/explosive.rs

## Comments

### 2026-12-28T09:46:45Z · @hook-engineer

[hook-engineer] partial: Explosive blocks and S-mine hooks written (placement facing, wrench, flint, redstone, fire, blast, S-mine step, prime); one clippy error left in the hooks crate.
Files: mods/icbm/src/explosive.rs, mods/icbm/hooks/src/glue/explosive.rs, mods/icbm/hooks/src/glue/mod.rs, mods/icbm/hooks/src/glue/blast.rs, mods/icbm/hooks/src/lib.rs
HOOKS: Block part on the 23 rustbm:<name>_explosives and rustbm:s_mine (block_key/block_part) -> neighbor_changed, on_place (queue a check), can_survive (true), set_placed_by (facing from the placer's yaw and eye height, Java determineOrientation), use_item_on (wrench turns facing via rekkit_core::materials::is_wrench; flint and steel primes), on_block_exploded (prime short). Level hooks: block_step_on (queues the block; tick primes S-mines), entity_tick_pre fly (lit TNT with our tags: fuse <= 1 -> blast::start with What::Kind and Source dig = facing step, cancels the game's explosion), level_tick_post tick (primes queued explosives with redstone or fire/lava beside them, and stepped S-mines). prime(host, level, pos, short) is pub(super); blast.rs light body calls it with short=true. CONTRACT NEEDS (block JSON, other ticket): block state property `facing` with values down, up, north, south, west, east (default used when missing: south); no block entity (the kind is the block id, so explosiveID is not saved; contract L5 says tile entity explosiveID: deviation). Lit explosive: vanilla minecraft:tnt entity with block_state Name rustbm:<name>, tags icbm_kind:<kind id> and icbm_facing:<index 0-5>, nbt fuse Short, Motion. CHECK: cargo fmt done; cargo clippy --all-targets -D warnings for mods/icbm passed; mods/icbm/hooks clippy FAILS with one error: struct Explosive(Kind) field 0 is never read (fix: make it a unit struct `struct Explosive;` and register with `r.block_part(block, Explosive)`). Not run after that fix.
