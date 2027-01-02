---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: soul-shards-3-2
labels:
- key:block_entities-cage-rules
- mod:oxidized_shards
- role:domain-builder
- step:3
- ticket
blocked_by: ['@soul-shards-contracts', '@soul-shards-contracts-4', '@soul-shards-scaffold']
closed: 2026-12-28
closed_by: conductor
---

# oxidized_shards: Spawn rules by mob, in pure Rust

may_spawn(kind, tier, place, random) -> bool over the table of the section. 'place' is a trait or struct of reads (collision, liquid, entities in the box, block and sky light, darkening, thunder, difficulty, biome, slime chunk, block below, nearest player, y, moon), so the tests need no engine. Up to tier 4 the mob's own rule; tier 5 that or room alone. Also box_of(kind, width, height, random) with the slime sizes. The five oxidized_shards:spawned_* types follow their vanilla mob; mobs not in the table use the last row. Read light lazily. Unit tests for each row, the light limits and tier 5. src/lib.rs must declare the module; if not, say so. Done: unit tests pass.

Size: ~90k tokens.
Covers: cage_spawning
Read first: spec Soul cage spawn rules
Java: TESoulCage#getCanSpawnHere
Files: mods/oxidized_shards/src/spawn_rules.rs

## Comments

### 2026-12-28T18:26:15Z · @domain-builder

[domain-builder] done: Spawn rules by mob in pure Rust: may_spawn over a Place trait, box_of with the slime sizes, moon_fullness; 17 unit tests.
Files: mods/oxidized_shards/src/spawn_rules.rs
STATUS: done. TEST: cargo test (56 passed), clippy -D warnings, contract-check, check-mods, agent-gate: pass. DEFERRED: none. CORE-NEEDS: none. src/lib.rs already declares the module. NOT PROVEN: nothing was run in the game; no hook implements Place yet, so none of the cage_spawning scenarios were played. FOR THE HOOKS: implement spawn_rules::Place for one try (all reads take &self); call box_of first, build the box from its width and height with the feet at the try, then may_spawn(kind, tier, &place, rng). has_entity must count only mobs, players, boats and minecarts. sky_light is the raw sky layer; sky_darkening is level_get_sky_darken; is_thundering replaces it by 10. day_time is the total day time, not the hour. CHOICES: the spec's one definition of light (darkened by the hour, 10 in a thunderstorm) is used for every row; swamp is minecraft:swamp only, not mangrove_swamp; leaves are any id ending in _leaves; the ocelot's own rule ignores liquid, as the table says, so at tier 5 it may also appear in liquid when that rule passes.

## Resolution

### 2026-12-28T18:26:16Z · @conductor

Spawn rules by mob in pure Rust: may_spawn over a Place trait, box_of with the slime sizes, moon_fullness; 17 unit tests.
