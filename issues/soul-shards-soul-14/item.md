---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: soul-shards-3-2
labels:
- key:items-shard-logic
- mod:oxidized_shards
- role:domain-builder
- step:3
- ticket
blocked_by: ['@soul-shards-contracts-10', '@soul-shards-contracts-13', '@soul-shards-contracts-11', '@soul-shards-contracts-14', '@soul-shards-scaffold']
closed: 2026-12-28
closed_by: conductor
---

# oxidized_shards: Soul shard rules: souls, tiers, home, slot search

The first list of 'Shard functions'; keep the names, the hooks call them. The caller reads the tags and hands the Home in. Unit tests: each tier's first soul and the one before it, 0 and 1024; add never past 1024; may_fill for every home, dimension and tiers 3 and 4; pick with a blank before a half full shard, a full one, a wrong flag, slot 10; absorbs for the special forms. lib.rs must have 'pub mod shard;': if its ticket did not, say so. Done: the unit tests pass.

Size: ~80k tokens.
Covers: soul_shard, shard_tiers, shard_types, soul_collection, spawner_absorption, cage_filling
Read first: spec Shard functions, Soul shard, Souls by mob, Soul collection in detail
Java: ItemShard#canSpawnhere, CommonProxy#processShard
Files: mods/oxidized_shards/src/shard.rs

## Comments

### 2026-12-28T18:01:09Z · @domain-builder

[domain-builder] done: Soul shard rules written in src/shard.rs with unit tests: souls, tiers, home, slot search, spawner absorption, tooltip.
Files: mods/oxidized_shards/src/shard.rs
STATUS: done. TEST: cargo test pass (27 in the crate), clippy -D warnings pass, fmt pass, contract-check (domain-builder) pass, check-mods pass, agent-gate pass. lib.rs already had 'pub mod shard;'. NOT PROVEN: nothing was run in the game; no contract scenario was played, and the hooks do not call these functions yet. FOR THE HOOKS TICKET: damage is i32, souls and tier are u32. may_fill(tier, home, dimension) takes the dimension id as &str ('minecraft:the_nether', 'minecraft:the_end', anything else is elsewhere) and refuses tier 0 itself; an untyped shard must be refused by the caller, who has no Soul to look a home up for. pick(&[Slot], &Soul) takes Slot::{Other, Blank, Shard(Option<Soul>)}, slots in inventory order from 0; it looks at the first 10 only. absorbs(&Soul, spawner_kind) compares the base mob, as ItemShard.java:86. tooltip(Option<&Soul>, souls) returns plain lines without colour; the mob's name is made in English from the entity id (minecraft:cave_spider -> Cave Spider), so it is not translated. Constants: MAX_SOULS 1024, SPAWNER_SOULS 200, SEARCHED_SLOTS 10, ANYWHERE_TIER 4. DEFERRED: none. CORE-NEEDS: none.

## Resolution

### 2026-12-28T18:01:09Z · @conductor

Soul shard rules written in src/shard.rs with unit tests: souls, tiers, home, slot search, spawner absorption, tooltip.
