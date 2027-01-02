---
created: 2026-12-28
updated: 2026-12-28
type: task
status: done
priority: normal
epic: thaumcraft-3
labels:
- step:3
- mod:thaumrust_3
- role:hook-engineer
- ticket
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: small fixes in the hooks: marker colours, furnace collapse, research message

Files under mods/thaumrust_3/hooks/src/ and, for the formatting, mods/thaumrust_3/src/. Write early; read planning/mods/thaumrust_3.engine/blocks.md. Do these:
- give the 16 placed markers their colours in block_tints.rs (thaumcraft-3-give)
- the infernal furnace must collapse when a part goes (thaumcraft-3-infernal-8)
- send Message::ResearchFinished when a player finishes a research (thaumcraft-3-send-4)
- the client must also learn the research on Message::ResearchFinished (thaumcraft-3-client-2)
- src/render/crystals.rs is not formatted (thaumcraft-3-src-4)
- hooks crate fails clippy -D warnings on unused glue functions (thaumcraft-3-hooks-3)
Detail of each: issues/<name>/item.md. Some may be done already: check first.
Done: each line is true; `cargo test --locked`, `cargo fmt --check` and `make check-mods MOD=thaumrust_3` pass.

## Comments

### 2026-12-28T17:45:52Z · @hook-engineer

[hook-engineer] done: Placed markers have their 16 colours, the infernal furnace collapses with a blaze when a part goes, and the hooks crate passes clippy -D warnings. The two research message items and the crystals.rs formatting were already done. Compiled and unit tested; nothing was played in the game.
Files: mods/thaumrust_3/src/block_tints.rs, mods/thaumrust_3/src/infernal_furnace.rs, mods/thaumrust_3/hooks/src/lib.rs, mods/thaumrust_3/hooks/src/glue/blocks/infernal_furnace.rs, mods/thaumrust_3/hooks/src/glue/blocks/alembic.rs, mods/thaumrust_3/hooks/src/glue/blocks/crucible.rs, mods/thaumrust_3/hooks/src/glue/items/casting_wand.rs, mods/thaumrust_3/hooks/src/glue/items/tools.rs, mods/thaumrust_3/hooks/src/glue/entities/special_items.rs, mods/thaumrust_3/hooks/src/glue/research.rs, mods/thaumrust_3/hooks/src/glue/worldgen/tower.rs
STATUS: done
HOOKS:
- register_block_tint_sources -> glue::block_tints::sources -> unchanged code; tc::block_tints::FIXED now has the 16 markers. The existing test checks them against the tints of the item definitions.
- affect_neighbors_after_removal (BlockPart Built, infernal furnace only) -> queues a lost part or a lost heart.
- neighbor_changed_v2 (same part, heart only) -> queues a check of the heart.
- level_tick_post -> infernal_furnace::tick -> a heart that misses a part turns to air; a heart that went, however it went, raises one blaze and turns the parts around it back into nether brick, obsidian and iron bars. server_stopped clears the queue.
The check skips the cell south of the heart and the one above it, as BlockArcaneFurnace:121 does; thaumcraft-3-decide-8 is still open on that. An unloaded place does not count as a lost part.
ALREADY DONE, not changed: thaumcraft-3-send-4 (glue/research.rs try_complete sends ResearchFinished, also for the give command) and thaumcraft-3-client-2 (the research is an attachment synced to its owner, which the issue says makes the client step unnecessary); src/render/crystals.rs was already formatted. worldgen/tower.rs was not, and cargo fmt fixed it.
CLIPPY: 7 errors were left. Two lints fixed; five things without a caller removed: alembic::add, casting_wand::spend_quietly, research::has_requirements, research::client_has_requirements, special_items::Target (spawn_following_item now takes the EntityRef). The rules behind them in the pure crate remain.
NOT TESTED: no harness scenario was run, so the infernal furnace's 'broken' multiblock check, the broken corner scenario and the marker colours in the world are unproven in the game.
During the work glue/entities/golems/water.rs once failed to compile (E0502); I did not touch it, and it compiled on the next run, so another agent was probably editing it.
GAPS: none
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass; cargo test --locked: main crate 1006 unit tests, hooks crate 444, all pass; clippy -D warnings on the hooks crate passes.

## Resolution

### 2026-12-28T17:45:52Z · @conductor

Placed markers have their 16 colours, the infernal furnace collapses with a blaze when a part goes, and the hooks crate passes clippy -D warnings. The two research message items and the crystals.rs fo
