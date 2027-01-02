---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: soul-shards-3-2
labels:
- key:items-collection
- mod:oxidized_shards
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@soul-shards-soul-15', '@soul-shards-mobs', '@soul-shards-cage-2', '@soul-shards-contracts-11', '@soul-shards-contracts-14', '@soul-shards-contracts-10', '@soul-shards-contracts-13', '@soul-shards-scaffold', '@soul-shards-hooks', '@soul-shards-soul-17', '@soul-shards-contracts-15', '@soul-shards-contracts-16']
closed: 2026-12-28
closed_by: conductor
---

# oxidized_shards: Kills fill soul shards

living_death(event): the causing entity is a player, the kind is in #oxidized_shards:gives_souls, spawned_mobs::is_cage_made says no; then pick over slots 0 to 9 and write that slot in place, or take one blank and drop stack_of(...) at the player with no pickup delay. Never cancels the death. Souls: 1 + living_enchantment_level of oxidized_shards:soul_stealer in the main hand. No log line per kill. lib.rs must hand living_death on; if not, say so. Declarations: make hook-show NAME=living_death, player_inventory_slots, player_update_inventory_slot, level_spawn_item, entity_type_in_tag. Done: the scenarios of soul_collection, shard_types, blank_soul_shard and cage_mark, and the kills of soul_stealer, pass.

Size: ~90k tokens.
Covers: soul_collection, shard_types, blank_soul_shard, soul_stealer
Read first: spec Soul collection in detail, 2.1 Soul collection, Cage mark, Shard functions
Java: CommonProxy#livingDeath, CommonProxy#processShard
Files: mods/oxidized_shards/hooks/src/collection.rs

## Comments

### 2026-12-28T18:20:14Z · @hook-engineer

[hook-engineer] done: A player's kill of a mob in #oxidized_shards:gives_souls now fills the first fitting shard in slots 0 to 9, or turns one blank shard into a new soul shard dropped at the player's feet. Not yet played in the game.
Files: mods/oxidized_shards/hooks/src/collection.rs, mods/oxidized_shards/hooks/src/shard.rs
STATUS: done
HOOKS: living_death -> tag check on the kind, killer from source.causing (must be an online player), not cage-made, 1 + Soul Stealer of the main hand, then the pick over slots 0 to 9; always Flow::Continue. lib.rs already handed living_death on; not changed.
shard.rs (not in the ticket's file list, but in the role's hooks/): added is_shard and set_soul (split out of stack_of, so typing an untyped shard keeps its name and other components); GIVES_SOULS and damage are now pub.
GAPS: none
CHECK: make check-mods MOD=oxidized_shards pass; make agent-gate MOD=oxidized_shards pass.
NOT PROVEN: no contract scenario was played and the game was not built or started. The two new unit tests cover only the slot search (empty slots keep their place, slots past 9 are ignored). The host calls (killer lookup, enchantment level, inventory writes, item drop, cage mark) are only compiled.
DIFFERENCE: if the player is already dead when the mob dies (both killed at once), Horizon refuses the inventory write (PlayerDataRefusal::Dead): no soul is given and one error is logged. The original had no such check.
SEEN: check-mods printed v0.1.6 on its first run and v0.1.7 on its last. I did not edit a version and do not know what changed it.

## Resolution

### 2026-12-28T18:20:14Z · @conductor

A player's kill of a mob in #oxidized_shards:gives_souls now fills the first fitting shard in slots 0 to 9, or turns one blank shard into a new soul shard dropped at the player's feet. Not yet played in t
