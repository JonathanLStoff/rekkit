---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: soul-shards-3-2
labels:
- key:blocks-cage-drop
- mod:oxidized_shards
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@soul-shards-contracts', '@soul-shards-contracts-4', '@soul-shards-hooks', '@soul-shards-soul-9', '@soul-shards-soul-6', '@soul-shards-soul-15', '@soul-shards-soul-16', '@soul-shards-scaffold']
closed: 2026-12-28
closed_by: conductor
---

# oxidized_shards: Filled soul cage drops its shard

Add pre_remove_side_effects to the soul cage's block entity part: a filled cage pushes one shard::stack_of(its mob, special always false, 2 ^ (tier + 5) souls), an empty one nothing. Never keep the special flag: the original loses it. Declaration: make hook-show NAME=pre_remove_side_effects. Done: the soul_cage scenarios on drops pass.

Size: ~60k tokens.
Covers: soul_cage
Read first: spec Soul cage drops, Shard functions
Java: BlockCage:41-61
Files: mods/oxidized_shards/hooks/src/cage.rs

## Comments

### 2026-12-28T18:45:09Z · @hook-engineer

[hook-engineer] done: The filled cage's shard drop was already in cage.rs, uncommitted, when this ticket started; reviewed against the spec and the Java, no edit needed, checks pass.
STATUS: done
HOOKS: SoulCage::pre_remove_side_effects (mods/oxidized_shards/hooks/src/cage.rs:445) -> reads the cage from the block entity's saved data and pushes shard::stack_of(its mob, special false, 32 << tier = 2^(tier+5) souls) onto drops; an empty cage pushes nothing. The unit test a_cage_gives_the_first_souls_of_its_tier_and_no_special_form covers tiers 1 to 5, the lost special flag and the empty cage.
GAPS: none
CHECK: make check-mods MOD=oxidized_shards pass; make agent-gate MOD=oxidized_shards pass

I changed no source file. The code was in the working tree already, as part of the uncommitted changes to cage.rs (556 lines added against HEAD), presumably from an earlier cage ticket; commit that file with it.
Not proven: the L2 drop scenarios were not played in the game (the conductor does in step 8), so the drop by pickaxe, hand, creative, explosion and setblock is checked only by reading the code and the hook's declaration.

## Resolution

### 2026-12-28T18:45:09Z · @conductor

The filled cage's shard drop was already in cage.rs, uncommitted, when this ticket started; reviewed against the spec and the Java, no edit needed, checks pass.
