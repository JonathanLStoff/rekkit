---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: soul-shards-3-2
labels:
- key:block_entities-cage-logic
- mod:oxidized_shards
- role:domain-builder
- step:3
- ticket
blocked_by: ['@soul-shards-contracts', '@soul-shards-contracts-4', '@soul-shards-scaffold']
closed: 2026-12-28
closed_by: conductor
---

# oxidized_shards: Soul cage: tiers, timer and waves in pure Rust

The cage's state (mob, special flag, tier, counter, signal), fill(mob, special, tier, signal), which stores the redstone signal at that moment, replaces an earlier filling and makes the next tick a wave, and tick(player_near) -> wave or nothing. For a wave: the count, the crowd limit and box, and the position of each try from a random source (rekkit_core::util::XorShift64). A period is exactly the delay in ticks. The save form leaves the counter out: a reload starts the full delay, as in the original. Unit tests: each tier's count and period, the lost wave without a player, the crowd limit inside a wave, the signal at tiers 4 and 5, a tier 5 cage filled under a signal (no first wave). src/lib.rs must declare the module; if not, say so. Done: unit tests pass.

Size: ~80k tokens.
Covers: soul_cage, cage_spawning
Read first: spec Soul cage block entity, 2.6 Soul cage spawning, Soul cage signal
Java: TESoulCage:20-50, TESoulCage:65-124
Files: mods/oxidized_shards/src/cage.rs

## Comments

### 2026-12-28T18:21:33Z · @domain-builder

[domain-builder] done: Soul cage state, timer, waves, crowd limit, positions and save form in pure Rust, with 12 unit tests.
Files: mods/oxidized_shards/src/cage.rs
STATUS: done. TEST: cargo test pass (39 in the crate, 12 of them for the cage); clippy -D warnings pass; contract-check OWNER=domain-builder pass; check-mods pass; agent-gate pass. The gate failed once in between on hooks/src/collection.rs:52 (ItemStack::with_count does not exist), a file I do not own and did not touch; it passed on a retry about 100 s later. src/lib.rs already declares the module.

FOR THE HOOKS: Cage::fill(mob, special, tier, signal); on a neighbour's change set cage.signal; Cage::tick(player_near) gives Option<Wave>; then `while let Some(t) = wave.next_try(pos, crowd, &mut rng)`, counting the crowd in crowd_box(pos) anew before each call. Wave::persistent() (tier 3 up) and Wave::ignores_rules() (tier 5) say how to spawn. Keep one XorShift64 across waves rather than reseeding it with small numbers. The class rules of the crowd (cave spiders count for spider, only cage-made zombies for zombie) are the caller's.

TIMING: (1) The period is exactly the delay in every case, as the ticket asks. The Java returns before count++ on a wave without a player or with a full crowd, so there the next wave came delay + 1 ticks later; a comment in tick says so. (2) After a reload the counter starts at 0 as in the Java: `delay` idle ticks, the wave on tick delay + 1.

SAVE: the original's names (mobType, special, mobCount, delay, tier, signal), without count. On load mobCount and delay are derived from the tier, not read.

NOT PROVEN: nothing was played in the game; the contract scenarios need the hooks and are the conductor's step 8.

DEFERRED: none. CORE-NEEDS: XorShift64 has no fraction in 0..1, so cage.rs has a private helper (see follow_up).

## Resolution

### 2026-12-28T18:21:43Z · @conductor

Soul cage state, timer, waves, crowd limit, positions and save form in pure Rust, with 12 unit tests.
