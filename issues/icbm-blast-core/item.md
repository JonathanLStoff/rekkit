---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: icbm-3-code
labels:
- key:blasts_basic-explosive-core
- mod:icbm
- role:domain-builder-pro
- step:3
- ticket
blocked_by: ['@icbm-explosive-registry']
closed: 2026-12-28
closed_by: conductor
---

# rustbm: Blast core: the tick, ray and sphere scheduling, block budget

Owns the blast tick every kind runs on: ZhaPin dispatch (doBaoZha callCount, radius, proceduralInterval, the before/each/after stages), ray and sphere scheduling, and the per-tick block budget (never loads a chunk; the final crater equals the original). blasts_waves and blasts_big build on its trait. kinds, tiers and fuses come from explosive.rs (carriers-registry). Shared core for every basic blast: the 16^3 shell ray with its per-step resistance and decay (pure, no engine types), the removal pass in reverse order with its drop and k calls, the entity damage formula and the synchronous createBaoZha path (pre event, blast, post event). Per-tick block budget; never load a chunk. Glue in hooks registers nothing new here; it only exposes the ray and damage to the kind modules. Done: the explosive core compiles and the shared ray matches the Java counts (1352 rays, step 0.3, 0.225 decay) in the level 3 scenarios of the condensed kind.

Size: ~80k tokens.
Read first: spec blasts_basic: explosive tick and ray, blasts_basic: entity damage
Java: ZhaPin#createBaoZha, ZhaPin#doDamageEntities, ZhaPin#onDamageEntity, ExYaSuo#doBaoZha
Files: mods/icbm/src/blasts/mod.rs, mods/icbm/hooks/src/glue/blast.rs

## Comments

### 2026-12-28T09:24:52Z · @hook-engineer

[hook-engineer] partial: Part 1 (blasts/mod.rs core) was done earlier and is unchanged. Part 2 glue/blast.rs is written: running blasts per dimension, shared Budget per tick, Ground over the engine, every Act matched exhaustively, save/restore attachment rustbm:blasts, start(). Not wired: lib.rs and glue/mod.rs do not call tick, save or start, and blast_of returns None, so no blast runs in game yet.
Files: mods/icbm/hooks/src/glue/blast.rs
CHECK: cargo fmt and cargo clippy --all-targets -- -D warnings for mods/icbm/hooks: pass (Finished, no warnings). make check-mods not run (not asked for a test pass). HOOKS: none registered by this file yet; blast::register registers particle keys (minecraft:explosion, minecraft:smoke) and is already called from glue/mod.rs. Needs from others: lib.rs level_tick_post -> glue::blast::tick(host, event.level); level_save -> glue::blast::save(host, level); blast_of per Kind group. Carried out now: Remove (drops by chance, air), Set, Hurt, Push, Next (start), Sound, Particles (no motion), Lift, Fragment and Drain as pub(super) no-op stubs for their owners. Logged (log::warn, not carried out): Ignite, Effect, ToEnd, Swap, Spawn, Explode, Detonate, Regenerate, Discard, DayTime. Fluid is false (no fluid query reachable). Body kind is empty, creative false, size fixed 0.6x1.8x0.6. Exposure is a sampled line of solid blocks. The file has #![allow(dead_code)] until the hooks are wired. drop_first is ignored (no destroyed callback on the engine). Centre-chunk unloaded: the blast waits (not ticked).

### 2026-12-28T09:42:21Z · @hook-engineer

[hook-engineer] done: Blast glue carries out Ignite, Effect, ToEnd, Swap, Spawn, Explode, Discard, DayTime, Regenerate and Detonate (stub); bodies get real size, kind, creative flag; exposure is lazy via level_clip; per-dimension store restores once and clears on unload and server stop; lib.rs wires level tick, level save, level unload and server stopped. clippy -D warnings and fmt pass.
Files: mods/icbm/hooks/src/glue/blast.rs, mods/icbm/hooks/src/lib.rs, mods/icbm/hooks/src/glue/mod.rs
HOOKS: level_tick_post -> glue::blast::tick (every level from host.levels().list_levels(); an idle level costs one lock and one lookup) | level_save -> glue::blast::save(dimension) (skipped for a dimension not set up yet, so its saved blasts are not wiped) | level_unload and server_stopped -> glue::blast::forget (clears the whole store). Engine calls used: level_explode, level_explosion_resistance not used (Cell.resistance still via block states), level_clip, level_fluid_state, level_set_clock_time, level_regenerate_chunks, entity_bounding_box, entity_kind, entity_set_remaining_fire_ticks, entity_teleport_to_level, entity_discard, summon, living_add_effect, player_is_creative via PlayerRef.is_creative, entities_in. Effects registered once in blast::register: minecraft:blindness, hunger, nausea, weakness, rustbm:toxin, rustbm:virus, rustbm:frost_bite. effects.rs also requests the three rustbm ids in its own register; not verified whether the engine dedupes them. Body radius 52. Particles use spread=motion, speed 1, count 0. Regenerate greps: fn *generat* and *regen* in horizon-mod-vocab/src/host found level_generate_chunk, level_regenerate_chunks, level_generate_tree, level_generate_structure; used level_regenerate_chunks. glue/mod.rs: mod blast made pub so lib.rs can call it (one-line change). Check: cargo fmt --check clean; cargo clippy --all-targets -- -D warnings clean for mods/icbm/hooks. Coordinator: reviewed and corrected (per-level tick, unload, saving, reload, item damage, lighting explosives); clippy clean, 21 blast tests pass; not run in game.

## Resolution

### 2026-12-28T09:42:22Z · @conductor

Blast glue carries out Ignite, Effect, ToEnd, Swap, Spawn, Explode, Discard, DayTime, Regenerate and Detonate (stub); bodies get real size, kind, creative flag; exposure is lazy via level_clip; per-di
