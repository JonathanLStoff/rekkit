---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: soul-shards-3-2
labels:
- key:items-shard-cage
- mod:oxidized_shards
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@soul-shards-soul-15', '@soul-shards-soul-6', '@soul-shards-contracts-11', '@soul-shards-contracts-14', '@soul-shards-scaffold', '@soul-shards-hooks']
closed: 2026-12-28
closed_by: conductor
---

# oxidized_shards: Soul shard fills a soul cage

Add the cage to the shard's use_on: test with may_fill, then cage::fill(host, pos, mob, special, tier) of hooks/src/cage.rs, then take the shard from the hand (kept in creative). fill reads the redstone signal by itself. Client: Consume when the test passes, else Pass. Done: the scenarios of cage_filling pass.

Size: ~70k tokens.
Covers: cage_filling
Read first: spec Shard on a cage, Shard functions, 2.5 Filling a soul cage
Java: ItemShard#a
Files: mods/oxidized_shards/hooks/src/shard.rs

## Comments

### 2026-12-28T18:42:37Z · @hook-engineer

[hook-engineer] done: A typed soul shard of tier 1 or more fills a soul cage from use_on and is used up (kept in creative); refused shards stay in hand.
Files: mods/oxidized_shards/hooks/src/shard.rs
STATUS: done
HOOKS: Shard::use_on (item part, both sides) -> on oxidized_shards:soul_cage tests rules::may_fill(tier, home, dimension). Server: cage::fill, then empties the clicking hand unless the player is creative, answers Consume. Client: Consume when the same test passes, otherwise None (falls through like Pass). The spawner branch is unchanged in behaviour; its hand write moved to the shared set_hand.
GAPS: none
CHECK: make check-mods MOD=oxidized_shards pass; make agent-gate MOD=oxidized_shards pass; make hooks-cargo clippy --all-targets -D warnings pass; make hooks-cargo test pass (46).
NOT PROVEN: the 13 cage_filling scenarios were not played in the game, and no new unit test covers the use_on glue (it needs a host). The client's answer and the kept creative shard were not seen in game either.

## Resolution

### 2026-12-28T18:42:38Z · @conductor

A typed soul shard of tier 1 or more fills a soul cage from use_on and is used up (kept in creative); refused shards stay in hand.
