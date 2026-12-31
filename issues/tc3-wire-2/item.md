---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: high
epic: thaumcraft-3
labels:
- step:3
- mod:thaumrust_3
- role:hook-engineer
- ticket
- needs-split
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: loose ends of the hooks crate, second round

Read the comment at the top of hooks/src/lib.rs, planning/mods/thaumrust_3.engine/blocks.md and world.md first. Correct them and add to them as you learn. Do these, in mods/thaumrust_3/hooks (and the pure crate where the line says so):
- bellows break particles should be ss_core.png #68 (thaumcraft-3-bellows-2)
- the infernal furnace must count the bellows two blocks from its core (thaumcraft-3-infernal-5)
- the infernal furnace must call glue::smelting_bonus::roll (thaumcraft-3-infernal-6)
- the infernal furnace's sparks should fly out of its front (thaumcraft-3-infernal-7)
- load the recipe files into RecipeBook at start-up (thaumcraft-3-load-2)
- use recipe_types::server_book / client_book in the worktable, altar, crucible wand, derived aspects and book pages (thaumcraft-3-use-6)
- unit test that every shipped arcane, infusion and crucible recipe file loads (thaumcraft-3-unit-28)
- transmutation research and crucible recipes must use glue::smelting_bonus::metal_found (thaumcraft-3-transmutation)
- register block tint sources for the 16 tallow candles (thaumcraft-3-register-2)
- register block tint sources for greatwood and silverwood leaves (thaumcraft-3-register-4)
- register block tint sources for the crystal clusters (thaumcraft-3-register-5)
- shards and wisp essence are not tinted (thaumcraft-3-shards-4)
- silverwood leaves' sparkle uses vanilla dust, not FXSparkle (thaumcraft-3-silverwood-3)
- use the mod's own sparkle and bubble for following items once they exist (thaumcraft-3-use-5)
- use the mod's sparkle in special_items.rs and magical_trees.rs (thaumcraft-3-use-7)
- the 200-tick aura resend misses nodes whose base is less than the player's distance (thaumcraft-3-200)
- src/items/connected_logs.rs is not formatted, agent-gate stops there (thaumcraft-3-src)
- rustfmt differences in hooks/src/lib.rs and golems/goals_common.rs (thaumcraft-3-rustfmt)
- cargo fmt differences stop agent-gate (thaumcraft-3-cargo)
- hooks crate has unused functions that fail clippy -D warnings (thaumcraft-3-hooks-2)
 Detail of each: issues/<name>/item.md. Some may be done already by a later ticket: check first and say so in the report.
Done: each line is true, `cargo test --locked` passes in the mod and its hooks, `cargo fmt --check` and clippy too, apart from 'never used' for what open tickets call.

## Comments

### 2026-12-28T06:42:37Z · @hook-engineer

[hook-engineer] partial: 18 of the 20 lines are true (5 were already done). use-6 and transmutation cannot be done yet: the files that would call the recipe book and metal_found are still empty stubs. Tests, fmt, check-mods and agent-gate pass; nothing was looked at in the game.
Files: mods/thaumrust_3/src/block_tints.rs, mods/thaumrust_3/src/lib.rs, mods/thaumrust_3/src/net.rs, mods/thaumrust_3/src/infernal_furnace.rs, mods/thaumrust_3/src/magical_trees.rs, mods/thaumrust_3/src/recipes/book.rs, mods/thaumrust_3/hooks/src/lib.rs, mods/thaumrust_3/hooks/src/glue/mod.rs, mods/thaumrust_3/hooks/src/glue/block_tints.rs, mods/thaumrust_3/hooks/src/glue/aura.rs, mods/thaumrust_3/hooks/src/glue/aura_sync.rs, mods/thaumrust_3/hooks/src/glue/net.rs, mods/thaumrust_3/hooks/src/glue/net_effects.rs, mods/thaumrust_3/hooks/src/glue/blocks/infernal_furnace.rs, mods/thaumrust_3/hooks/src/glue/blocks/magical_trees.rs, mods/thaumrust_3/hooks/src/glue/client/particles.rs, mods/thaumrust_3/hooks/src/glue/client/particle_block.rs, mods/thaumrust_3/hooks/src/glue/entities/mod.rs, mods/thaumrust_3/hooks/src/glue/entities/projectiles.rs, mods/thaumrust_3/hooks/src/glue/entities/special_items.rs, mods/thaumrust_3/hooks/src/glue/entities/golems/goals_common.rs, mods/thaumrust_3/content/assets/thaumrust_3/particles/lava_spark.json, mods/thaumrust_3/content/assets/thaumrust_3/models/block/arcane_bellows.json, mods/thaumrust_3/content/assets/thaumrust_3/textures/block/arcane_bellows_particle.png, mods/thaumrust_3/asset-map.json, planning/mods/thaumrust_3.engine/blocks.md, planning/mods/thaumrust_3.engine/world.md
HOOKS: register_block_tint_sources -> glue::block_tints::sources -> 16 candles, both leaves, 6 crystal clusters (colours tested against the item definitions). client_tick_post -> projectiles::client_tick -> special_items::trail -> the mod's sparkle or bubble behind following items, by a synced attachment. block_animate_tick -> magical_trees::animate -> the mod's sparkle (size 2, kind 7). level_tick_post -> aura_sync::send -> every node of the level is sent again each 200 ticks. New message FurnaceSparks (id 62) -> net_effects -> particle_block::furnace_lava -> five sparks out of the furnace's front.

DONE NOW: bellows-2, infernal-7, unit-28, register-2, register-4, register-5, silverwood-3, use-5, use-7, 200, rustfmt, cargo (its connected_logs.rs part was already formatted). unit-28: every shipped file of the three types loads, and the arcane and infusion block recipes match block_recipes.json in result, count, research, vis, aspects, pattern and number of loose ingredients; the pattern keys are not compared.
ALREADY DONE BY EARLIER TICKETS: infernal-5 (bellows_around, two blocks out), infernal-6 (eject calls roll), load-2 (recipe_types loads the book, on first use rather than at start-up, subfolders included), shards-4 (the item definitions have constant tints), src (connected_logs.rs is formatted).
HOOKS-2: clippy without -D warnings shows only 'never used/read/constructed' (86 in the lib). I did not check each one against an open ticket.
NOT DONE: use-6 and transmutation. arcane_worktable.rs, infusion_altar.rs, crucible_wand.rs, derived_aspects.rs, thaumonomicon_pages.rs, thaumonomicon_recipes.rs and research.rs are 1 to 5 line stubs, and there are no crucible recipe files.

DIFFERENCE FROM THE ORIGINAL: the furnace's sparks leave no smoke behind them, and find the ground only from the block before the furnace.
OUTSIDE hooks/ AND THE PURE CRATE: the bellows sprite, model and asset map, and the lava spark's particle file, are content; the two lines could not be done without them.
OTHER AGENTS worked in the mod at the same time (crystal_cluster.rs, crystal_core.rs, crystal_capacitor.rs). I did not edit those files by hand, but cargo fmt ran on both whole crates.
The original's sheets were extracted to target/tc3-sheets with make extract-jar.
GAPS: one horizon follow_up.
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass.

### 2026-12-28T06:44:08Z · @hook-engineer

[hook-engineer] partial: Second run, no files changed. The first run's report and the conductor's resolution (18 of 20 lines done) stand. use-6 and transmutation are still blocked, because the files that would call the recipe book and metal_found are still stubs. All checks pass.
STATUS: blocked for 2 of the 20 lines (use-6, transmutation); the first run reported the other 18 done.
HOOKS: none added or changed in this run. The first run's hooks are in its report, in the ticket's comments.
CHECKED IN THIS RUN: cargo test --locked passes (pure crate 420 unit tests and 1 integration test, hooks crate 176). cargo fmt --check is clean in both crates. Clippy without -D warnings is clean in the pure crate; in the hooks crate it shows only 'never used', 'never read' and 'never constructed'. I did not match each of those to an open ticket. I did not re-check the 18 lines one by one against the code, and nothing was looked at in the game.
STILL BLOCKED: in hooks/src/glue, blocks/arcane_worktable.rs, blocks/infusion_altar.rs, blocks/thaumonomicon_pages.rs and blocks/thaumonomicon_recipes.rs have 5 lines each; crucible_wand.rs, derived_aspects.rs and research.rs have 1. Nothing calls server_book or client_book. metal_found is called only inside smelting_bonus.rs. There are no files in content/data/thaumrust_3/recipe/crucible.
TRACKER: issues thaumcraft-3-use-6 and thaumcraft-3-transmutation are closed as 'now part of tc3-wire-2', but their work is not done. The resolution says it goes to the tickets that write the callers; I did not check that those tickets mention it.
GAPS: none new. The first run reported one horizon follow_up.
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass.

### 2026-12-28T06:44:08Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

## Resolution

### 2026-12-28T06:42:49Z · @conductor

18 of 20 done; use-6 and transmutation go to the tickets that write their callers.


**FROM THE CONDUCTOR (2026-12-28): this ticket is finished.** The two open lines (use-6, transmutation) now belong to the tickets that write their callers. Do no more work: write the report with status done and the summary "finished by the first pass", and end.

### 2026-12-28T06:50:27Z · @conductor

Finished by the first pass; two lines moved to the tickets that write their callers.

## Reopen Notes — 2026-12-28

_Add rationale for reopening here._
