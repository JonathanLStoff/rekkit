---
created: 2026-12-27
updated: 2026-12-27
type: task
status: done
priority: normal
epic: thaumcraft-3
labels:
- step:3
- mod:thaumrust_3
- role:hook-engineer
- ticket
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: loose ends of the hooks crate: undeclared files, reload listener, clippy

Small ends left by finished tickets of thaumrust_3, all in the hooks crate. Files: `mods/thaumrust_3/hooks/src/glue/mod.rs`, `glue/aspect_table.rs`, `glue/recipe_types.rs`, `glue/entities/projectiles.rs`, `hooks/src/lib.rs` (your lines only).
1. `glue/mod.rs` declares neither `aspect_table` nor `recipe_types`, so they are not compiled: declare them, make them build, and connect what they offer (`aspect_table::add_listener` from the hook for server reload listeners; what recipe_types.rs offers as its comments say).
2. clippy: the error at projectiles.rs:769 (0.7071, approx_constant) and the unused Result at :322; then every other finding for these files except 'never used' for what later tickets call (throw_alumentum, shoot_frost_shard and their helpers).
3. Settled, only correct a comment in projectiles.rs that doubts it: entity_tick_pre reaches thrown types, set_velocity there counts in the same tick's move (gravity 0.03, then drag 0.99 or 0.8 in water, then the move).
Check every other file in glue/ and its folders: each .rs must be declared by its parent; declare the ones that are not.
Read first: the comment at the top of hooks/src/lib.rs, planning/mods/thaumrust_3.engine/world.md. Where the horizon-hooks skill differs, the engine reference is right.
Done: the hooks crate builds, its tests, `make check-mods MOD=thaumrust_3` and clippy (apart from the 'never used' named above) pass. Scenarios are played in step 8.

## Comments

### 2026-12-28T04:58:56Z · @hook-engineer

[hook-engineer] done: aspect_table is declared, compiled and connected to the server reload hook; both projectiles.rs clippy findings are fixed. NOT done, because it cannot be yet: glue/recipe_types.rs does not exist (its ticket thaumcraft-3-recipe is still open), so it is neither declared nor connected.
Files: mods/thaumrust_3/hooks/src/glue/mod.rs, mods/thaumrust_3/hooks/src/lib.rs, mods/thaumrust_3/hooks/src/glue/entities/projectiles.rs
STATUS: done, except recipe_types.rs (see summary).
HOOKS: Hooks::add_server_reload_listeners (lib.rs) -> glue::aspect_table::add_listener -> reads item_aspects/*.json at each data reload. Compiled only; not seen running in a game.
PROJECTILES: the 0.7071 is now FRAC_1_SQRT_2. The Result of set_count in dispense_alumentum is logged on failure, and the stack is then kept at its old count. No comment in the file doubted entity_tick_pre; I added the settled order to the comment on the ENGINE_ constants instead.
DECLARATIONS: compared every .rs under glue/ with its parent's mod lines: aspect_table was the only one missing.
CLIPPY: no errors. The only warnings left are 13 'never used': 5 in projectiles.rs (throw_alumentum, shoot_frost_shard, shard_speed, throw_pitch, HAND_SPEED) and 8 in aspect_table.rs (table, aspects_of, set_derive, Derive, DERIVE, GameFacts, object, value). The ticket's exception names only the projectiles ones; the aspect_table ones are its look-up side, which nothing calls yet. I added no allow attributes.
TESTS: hooks crate 17 passed, 0 failed.
GAPS: none for horizon.
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass.
TRACKER: thaumcraft-3-glue-2 and thaumcraft-3-call-8 look covered by this work; thaumcraft-3-declare is covered for aspect_table only. thaumcraft-3-load (objects_mods::add_to in Loader::prepare) is still open and I did not touch it.

## Resolution

### 2026-12-28T04:58:56Z · @conductor

aspect_table is declared, compiled and connected to the server reload hook; both projectiles.rs clippy findings are fixed. NOT done, because it cannot be yet: glue/recipe_types.rs does not exist (its
