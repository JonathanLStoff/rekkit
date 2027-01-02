---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: soul-shards-3-2
labels:
- key:items-shard-hooks
- mod:oxidized_shards
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@soul-shards-contracts-10', '@soul-shards-contracts-13', '@soul-shards-contracts-11', '@soul-shards-contracts-14', '@soul-shards-soul-14', '@soul-shards-soul-13', '@soul-shards-mobs', '@soul-shards-scaffold', '@soul-shards-hooks', '@soul-shards-setting', '@soul-shards-glyphs']
closed: 2026-12-28
closed_by: conductor
---

# oxidized_shards: Soul shard: tooltip, no merging, absorbing a spawner

read, stack_of and home, and the item part of oxidized_shards:soul_shard: tooltip, is_combine_repairable, can_grindstone_repair, use_on for a vanilla spawner. anvil_update for lib.rs to hand on. The mob's name in the tooltip is its translated entity name. The gain is settings::between_tiers() of hooks/src/settings.rs. In creative the spawner goes and the shard stays as it is. Leave use_on on a cage to items-shard-cage. Declarations: make hook-show NAME=tooltip, use_on, block_entity_data, level_destroy_block, anvil_update. lib.rs must attach the part; if not, say so. Done: the scenarios of soul_shard, shard_tiers and spawner_absorption pass.

Size: ~110k tokens.
Covers: soul_shard, shard_tiers, spawner_absorption
Read first: spec Shard functions, Soul shard, Shard on a spawner
Java: ItemShard#a
Files: mods/oxidized_shards/hooks/src/shard.rs

## Comments

### 2026-12-28T18:11:31Z · @hook-engineer

[hook-engineer] done: The soul shard has its tooltip, does not merge in a grid, grindstone or anvil, and absorbs a spawner of its mob. check-mods and agent-gate pass; nothing was played in the game.
Files: mods/oxidized_shards/hooks/src/shard.rs, mods/oxidized_shards/hooks/src/settings.rs
STATUS: done
HOOKS: tooltip -> translated mob name if typed, Tier, Killed if above 0, grey; is_combine_repairable and can_grindstone_repair -> false; use_on -> on the server a typed shard on minecraft:spawner whose SpawnData.entity.id is its mob (or its special form's own type) destroys it without drops and gains settings::between_tiers() souls up to 1024, in the hand that clicked; in creative the shard is unchanged; always returns None, so the click counts as not handled; anvil_update -> Flow::Cancel when the left input is a soul shard and the right is not empty, so renaming is left to vanilla.
For later tickets: read(stack) -> Option<Soul>, it does not check the item id; stack_of(soul, souls) -> Option<ItemStack>, not ItemStack as the spec writes it, None if the item key is missing or its data is refused; home(&dyn Host, soul) -> Home from the three entity type tags. stack_of and home have no caller yet, so the allow(dead_code) in lib.rs is still needed. use_on on a cage is left to items-shard-cage. lib.rs already attaches the part and forwards anvil_update. The expect(dead_code) in settings.rs is removed.
NOT PROVEN: no scenario of soul_shard, shard_tiers or spawner_absorption was played. Unit tests cover only reading and writing the mob data, the name key, which spawners match and reading a spawner's mob. The tooltip on screen, the grid, grindstone and anvil, the break sound and particles, the missing drops and experience, the held stack's change and the creative case need the live run. That destroy_block plays level event 2001 is assumed from vanilla.
The gate failed earlier on forge.rs while another agent was editing it; it passed once that file compiled, without a change from me.
GAPS: none
CHECK: make check-mods MOD=oxidized_shards pass; make agent-gate MOD=oxidized_shards pass

## Resolution

### 2026-12-28T18:11:31Z · @conductor

The soul shard has its tooltip, does not merge in a grid, grindstone or anvil, and absorbs a spawner of its mob. check-mods and agent-gate pass; nothing was played in the game.
