---
created: 2026-12-29
updated: 2026-12-29
type: bug
status: fixed
priority: high
epic: thaumcraft-3
labels:
- step:4
- mod:thaumrust_3
- role:hook-engineer
- ticket
closed: 2026-12-29
closed_by: conductor
---

# thaumrust_3: a spider tree placed by /place keeps an empty spawner and chest

# thaumrust_3: a spider tree placed by /place keeps an empty spawner and chest

Seen in the game (2026-12-29): `/place feature thaumrust_3:greatwood_tree` makes a spider tree whose spawner and chest have no block entity, ever: `data get block` says `The target block is not a block entity`, and the log `the spider tree's block at [..] was not filled: None` (`glue/worldgen/greatwood.rs`, `fill`). So no cave spiders and no loot. In a chunk that the generator made, the engine makes the block entities when the chunk is loaded.

Wanted: when the block is there but `host.block_entity` finds nothing, put the same block down again through the level (another block first, if setting the same state does nothing), so that the engine makes its block entity, then fill it. No drops, no neighbour updates that break the web or the tree. If it still has none, keep the warning.
Look whether another feature of this mod fills block entities the same way (`waiting::ready` in `glue/worldgen/`): the same there, in one shared helper.

Acceptance: a unit test with a host that has the block without a block entity at first; `make agent-gate MOD=thaumrust_3` passes. The conductor plays "greatwood B: a spider tree has its spawner, chest and cobwebs [b]".

owns: mods/thaumrust_3/hooks/src/glue/worldgen/

## Comments

### 2026-12-29T05:55:19Z · @hook-engineer

[hook-engineer] done: A spider tree's spawner or chest without a block entity is put down again (air, then the same state, quietly) before it is filled. Unit-tested against a small fake; not yet played in the game.
Files: mods/thaumrust_3/hooks/src/glue/worldgen/filling.rs, mods/thaumrust_3/hooks/src/glue/worldgen/greatwood.rs, mods/thaumrust_3/hooks/src/glue/worldgen/mod.rs
STATUS: done
HOOKS: level_tick_post -> greatwood::tick -> filling::fill: if host.block_entity finds nothing, writes air and then the block's own state with CLIENTS | KNOWN_SHAPE | SUPPRESS_DROPS, then merges the data; the warning stays if it is still not filled.
Why air in between: the engine makes a block entity only when a write changes the block's name (block_entity_to_create in horizon-client native_hooks/shared.rs), so the same state again would do nothing.
Other features: tower.rs is the only other user of waiting::ready and fills no block entity. hilltop.rs and mound.rs fill block entities right after placing the block through the level, so they were left alone.
Test: mod_api's FakeHost has no block writes, so the tests drive the put-again step (ensure_entity) through a small trait with a fake that follows the engine's rule. The real host calls and the merge are not covered by a unit test: the conductor's 'greatwood B' play is the proof.
GAPS: none
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass

## Resolution

### 2026-12-29T05:55:19Z · @conductor

A spider tree's spawner or chest without a block entity is put down again (air, then the same state, quietly) before it is filled. Unit-tested against a small fake; not yet played in the game.
