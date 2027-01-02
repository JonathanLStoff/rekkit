---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: soul-shards-3-2
labels:
- key:entities-cage-mobs
- mod:oxidized_shards
- role:hook-engineer
- step:3
- ticket
blocked_by: ['@soul-shards-contracts-7', '@soul-shards-contracts-8', '@soul-shards-spawned', '@soul-shards-scaffold', '@soul-shards-hooks']
closed: 2026-12-28
closed_by: conductor
---

# oxidized_shards: Cage mobs: which type, spawning, the mark, no babies

Write the module of 'Cage mob functions'; its functions are what the cage and the soul collection call, so keep the names. The pure ones (kind_for, counts_as) and the mark's codec get unit tests. finalize_spawn sets the zombie group for the two zombie types and touches nothing else. lib.rs must have 'mod spawned_mobs;' and hand finalize_spawn on: if its ticket did not, say so in your report. Declarations: make hook-show NAME=finalize_spawn, level_spawn_mob, mob_set_persistence_required; attachments: horizon/docs/modding/src/concepts/attachments.md. Done: the unit tests and the adult scenarios of spawned_zombie and spawned_zombie_villager pass. The scenarios of cage_mark pass once the cage's spawning and the soul collection use this module; their tickets come after this one.

Size: ~110k tokens.
Covers: cage_mark, spawned_blaze, spawned_skeleton, spawned_wither_skeleton, spawned_zombie, spawned_zombie_villager
Read first: spec Cage mob functions, Cage mark, Spawned mobs on Horizon
Java: EntitySpawnedZombie#bG, CommonProxy#livingDeath
Files: mods/oxidized_shards/hooks/src/spawned_mobs.rs

## Comments

### 2026-12-28T16:54:30Z · @hook-engineer

[hook-engineer] done: spawned_mobs.rs written: kind_for, counts_as, spawn, is_cage_made, the saved mobcage mark and the no-babies finalize_spawn. Unit tests, check-mods and agent-gate pass; no scenario has been played in the game yet.
Files: mods/oxidized_shards/hooks/src/spawned_mobs.rs
STATUS: done, in-game scenarios still to be played by the conductor.
HOOKS: finalize_spawn -> for oxidized_shards:spawned_zombie and spawned_zombie_villager sets group = Zombie { baby: false, jockey: false, tried_camel: None }; every other kind is untouched. lib.rs already had 'mod spawned_mobs;' and hands finalize_spawn on; not changed.
FOR THE NEXT TICKETS: kind_for(mob: &str, special: bool) -> &str (ids with their namespace); counts_as(kind: &str) -> Vec<&str>; spawn(host: &mut dyn ServerHost, level: LevelRef, kind: &str, pos: [f64; 3], keep: bool) -> Option<EntityRef>; is_cage_made(host: &mut dyn ServerHost, entity: u32) -> bool (takes the entity's id, as in event.entity). If the mark or the persistence cannot be set, spawn logs an error and still returns the mob.
UNTESTED: the adult scenarios of spawned_zombie and spawned_zombie_villager were not run (the game is the conductor's to build). spawn and is_cage_made have no unit test and nothing calls them yet, so the cage_mark scenarios wait for the cage's spawning and the soul collection. Until then the compiler warns that kind_for, counts_as, spawn and is_cage_made are never used; clippy with -D warnings was not run and would fail on that.
GAPS: none.
CHECK: make hooks-cargo MOD=oxidized_shards 12 passed (5 of them new); make check-mods MOD=oxidized_shards pass; make agent-gate MOD=oxidized_shards pass. The first run of both gates failed on vile_dust files that seemed to be mid-write by another agent; a rerun a minute later passed.

## Resolution

### 2026-12-28T16:54:30Z · @conductor

spawned_mobs.rs written: kind_for, counts_as, spawn, is_cage_made, the saved mobcage mark and the no-babies finalize_spawn. Unit tests, check-mods and agent-gate pass; no scenario has been played in t
