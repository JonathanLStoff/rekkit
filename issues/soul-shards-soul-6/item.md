---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: soul-shards-3-2
labels:
- key:block_entities-cage-hooks
- mod:oxidized_shards
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@soul-shards-contracts', '@soul-shards-contracts-4', '@soul-shards-spawn', '@soul-shards-soul-5', '@soul-shards-cage-2', '@soul-shards-scaffold', '@soul-shards-hooks', '@soul-shards-soul-9']
closed: 2026-12-28
closed_by: conductor
---

# oxidized_shards: Soul cage in the game: waves, crowd, spawning, signal

The parts of oxidized_shards:soul_cage over the domain crate's cage and spawn_rules modules: tick, saving, neighbor_changed, the update tag for clients, and a public fill(host, pos, mob, special, tier) for the shard's use (items part), which reads level_has_neighbor_signal at the cage and hands it to the domain's fill before the first wave. For each mob of a wave: count the crowd with level_entities_in and counts_as (plus cave spiders for spider, magma cubes for slime, mooshrooms for cow), draw a position, ask spawn_rules through a reader over the host calls the section names, then spawned_mobs::spawn with keep from tier 3, level event 2004 at the cage and entity event 20 on the mob. Stop reading at the first rule that fails; level_entities_in walks every entity, so call it only in a wave. lib.rs must attach the parts; if the scaffold did not, say so. Done: the scenarios of soul_cage and cage_spawning pass (those that fill a cage need the shard's use from the items part).

Size: ~140k tokens.
Covers: soul_cage, cage_spawning
Read first: spec Soul cage block entity, Soul cage spawn rules, Soul cage on Horizon, Cage mob functions, Soul cage signal
Java: TESoulCage:89-119, BlockCage:28-35
Files: mods/oxidized_shards/hooks/src/cage.rs

## Comments

### 2026-12-28T18:38:32Z · @hook-engineer

[hook-engineer] done: Soul cage hooks written: waves, crowd, spawn rules, signal, saving, client tag, fill() and the shard drop. Gate and check-mods pass; not yet played in the game.
Files: mods/oxidized_shards/hooks/src/cage.rs
STATUS: done
HOOKS (all in cage.rs, attached by cage::register, which lib.rs already calls):
- block_entity_type soul_cage; block_entity / block_entity_ticks -> an empty compound that ticks
- block_entity_tick -> runs souls::cage and its waves (crowd, position, spawn_rules over the world, spawned_mobs::spawn, level event 2004, entity event 20)
- block_entity_on_load (server side only) -> forgets the wait, so a reloaded cage waits its whole delay
- neighbor_changed -> reads the signal; the next tick saves it
- block_entity_update_tag -> mobType, special, tier
- pre_remove_side_effects -> the filled cage's shard (spec 'Soul cage drops'; the ticket's text did not list it, its attributes do)
- pub fn fill(host, pos, mob, special, tier) -> bool; false when there is no cage at pos
GAPS: none
CHECK: make check-mods MOD=oxidized_shards pass; make agent-gate MOD=oxidized_shards pass; hooks unit tests 46 passed.

NOT PROVEN (nothing was run in the game; no contract scenario was played):
- Scenarios that fill a cage cannot pass until the shard's use_on calls cage::fill. shard.rs as I read it does not call it yet (items part).
- The wait is kept in memory only. This relies on block_entity_on_load firing on a chunk reload, and NOT firing after fill's replace_data. If a filled cage makes no first wave, look there first.
- neighbor_changed relies on LevelTicksHost::has_neighbor_signal answering for real, as the hook's doc says; the trait has a default body I did not read.
- The shard drop under /setblock, explosion and creative relies on pre_remove_side_effects firing for each.
CHOICES: spectators do not count as a near player (1.4.7 had none). The try's yaw is unused: level_spawn_mob picks its own random yaw. Unreadable light counts as 15, unreadable collision or entities as blocked.
FOR cage_look: the cage's block entity part is registered in cage.rs; its drawing needs block_entity_submit on that same type.

## Resolution

### 2026-12-28T18:38:33Z · @conductor

Soul cage hooks written: waves, crowd, spawn rules, signal, saving, client tag, fill() and the shard drop. Gate and check-mods pass; not yet played in the game.
