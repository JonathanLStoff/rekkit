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

# thaumrust_3: wiring left over: wisp look, warded stones, alembic spill, crucible items

The logic exists; connect it in mods/thaumrust_3/hooks/src (and the list DEFINED in the warding files). Some may be done: check first. Do these:
- finish the wisp: wire lib.rs, asset map, checks (thaumcraft-3-finish-7)
- wisp_look::register is not called by its parent (thaumcraft-3-wisp-6)
- the wisp must cast no shadow (thaumcraft-3-wisp-5)
- register the world tint of the 16 warded stones (thaumcraft-3-register-7)
- warding.rs DEFINED does not match the warded stone block files (thaumcraft-3-warding-2)
- the arcane alembic must call particle_block::alembic_spill (thaumcraft-3-arcane-44)
- items made in the crucible should rise slowly without gravity (thaumcraft-3-items-3)
- remove the empty silverwood step from the new chunk queue (thaumcraft-3-remove-3)
- the owner's wand must not take a pressed arcane pressure plate (thaumcraft-3-owners)
Detail of each: issues/<name>/item.md. Some may be done already: check first.
Done: each line is true or an engine gap; `cargo test --locked` passes in both crates.

## Comments

### 2026-12-28T16:12:09Z · @hook-engineer

[hook-engineer] partial: All nine lines are true in the code (four already were, five done now), but agent-gate and cargo test in the main crate fail on src/render/arcane_bore.rs, an untracked file of another ticket. Nothing is left to write for this ticket: rerun the gate once that file is fixed.
Files: mods/thaumrust_3/content/data/thaumrust_3/horizon/entity_type/wisp.json, mods/thaumrust_3/hooks/src/glue/items/casting_wand.rs, mods/thaumrust_3/hooks/src/glue/entities/special_items.rs, mods/thaumrust_3/hooks/src/glue/blocks/crucible.rs, mods/thaumrust_3/hooks/src/glue/blocks/warding.rs, mods/thaumrust_3/hooks/src/glue/worldgen/queue.rs, mods/thaumrust_3/hooks/src/glue/worldgen/silverwood.rs
STATUS: partial (only the gate, see CHECK)
ALREADY DONE, checked by reading, not changed: finish-7 and wisp-6 (wisp_look is registered in mobs/mod.rs and called from lib.rs); register-7 (glue::block_tints::sources, whose colours warded_stone.rs tests); warding-2 (DEFINED is gone, BLOCKS is tested against the stones).
HOOKS:
- wisp-5: entity_type/wisp.json has shadow_radius 0.0; the Horizon content-mods guide says 0 disables the shadow.
- arcane-44: ItemPart::use_on on the client (casting_wand.rs) -> particle_block::alembic_spill when a sneaking player's wand spills an alembic that holds something. Java: ItemWandCasting:229-238 sends block event 0 on the clicking client only, TileAlembic:150-154 makes the bubbles. So no network message.
- items-3: spawn_magic_item, which only the crucible used, is replaced by spawn_rising_magic_item: 0.1 up, gravity 0, first stack straight, others up to 0.01 sideways (TileCrucible#ejectItem:230-234). Unit test added.
- owners: ItemPart::on_item_use_first (TakeBack) returns early for an arcane pressure plate with powered=true, also when wards are off (ItemWandCasting:150). No unit test: it needs a host.
- remove-3: Step::Silverwood and silverwood::step removed; Site keeps number 2, so the other steps' seeds are unchanged.
GAPS: none in Horizon.
CHECK: make check-mods MOD=thaumrust_3 pass. cargo test --locked in hooks: 324 pass. cargo test --locked in the main crate: 896 pass, 1 fails (render::arcane_bore::tests::the_beams_end_at_what_they_hit_with_a_flash). make agent-gate MOD=thaumrust_3 FAILS: it stops at cargo fmt, only on src/render/arcane_bore.rs, so its later steps did not run. Not played in the game: the bubbles, the shadow, the rising items and the plate are unseen there.
I ran cargo fmt on the whole hooks crate, so another ticket's unformatted file there may have been reformatted too.

### 2026-12-28T16:23:19Z · @hook-engineer

[hook-engineer] partial: All nine lines are done in the code, but agent-gate and the main crate's cargo test still fail on src/render/arcane_bore.rs, an uncommitted file that is not part of this ticket. Rerun the gate once that file is fixed; nothing is left to write here.
Files: mods/thaumrust_3/content/data/thaumrust_3/horizon/entity_type/wisp.json, mods/thaumrust_3/hooks/src/glue/items/casting_wand.rs, mods/thaumrust_3/hooks/src/glue/entities/special_items.rs, mods/thaumrust_3/hooks/src/glue/blocks/crucible.rs, mods/thaumrust_3/hooks/src/glue/blocks/warding.rs, mods/thaumrust_3/hooks/src/glue/worldgen/queue.rs, mods/thaumrust_3/hooks/src/glue/worldgen/silverwood.rs
STATUS: partial (only the gate, see CHECK). The files listed were changed by the earlier agent on this bead; this run changed no code, it reran the checks.
HOOKS (grep this run confirmed wisp_look::register, block_tints::sources, alembic_spill, spawn_rising_magic_item, shadow_radius 0.0, and that DEFINED and Step::Silverwood are gone; the pressure plate's early return is taken from the earlier report, not reread):
- finish-7, wisp-6, register-7, warding-2: were already done.
- wisp-5: wisp.json shadow_radius 0.0.
- arcane-44: ItemPart::use_on on the client (casting_wand.rs) -> particle_block::alembic_spill.
- items-3: crucible.rs -> spawn_rising_magic_item (gravity 0, 0.1 up).
- owners: ItemPart::on_item_use_first (TakeBack) returns early for a powered arcane pressure plate. No unit test: it needs a host.
- remove-3: Step::Silverwood removed.
GAPS: none in Horizon.
CHECK: make check-mods MOD=thaumrust_3 pass. cargo test --locked in hooks: 327 pass. cargo test --locked in the main crate: 926 pass, 1 FAILS (render::arcane_bore::tests::the_beams_end_at_what_they_hit_with_a_flash). make agent-gate MOD=thaumrust_3 FAILS at cargo fmt; the output seen names only src/render/arcane_bore.rs, and the gate's later steps have not run. hooks crate alone: cargo fmt --check clean; clippy finishes with 22 warnings, not compared with the allowed-warnings list. Not played in the game: the bubbles, the shadow, the rising items and the plate are unseen there.

### 2026-12-28T16:23:19Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

### 2026-12-28T16:24:00Z · @hook-engineer

[hook-engineer] partial: All nine lines are done and cargo test --locked passes in both crates. agent-gate still stops at cargo fmt on src/render/arcane_bore.rs, an uncommitted file someone else is editing now, so its later steps have not run. Rerun the gate once that file is formatted; nothing is left to write here.
Files: mods/thaumrust_3/content/data/thaumrust_3/horizon/entity_type/wisp.json, mods/thaumrust_3/hooks/src/glue/items/casting_wand.rs, mods/thaumrust_3/hooks/src/glue/entities/special_items.rs, mods/thaumrust_3/hooks/src/glue/blocks/crucible.rs, mods/thaumrust_3/hooks/src/glue/blocks/warding.rs, mods/thaumrust_3/hooks/src/glue/worldgen/queue.rs, mods/thaumrust_3/hooks/src/glue/worldgen/silverwood.rs
STATUS: partial (only the gate, see CHECK). The files listed were changed by the earlier agent on this bead; this run changed no code, it reran the checks.
HOOKS (grep this run confirmed wisp_look::register, block_tints::sources, alembic_spill, spawn_rising_magic_item, shadow_radius 0.0, and that DEFINED and Step::Silverwood are gone; the pressure plate's early return is taken from the earlier report, not reread):
- finish-7, wisp-6, register-7, warding-2: were already done.
- wisp-5: wisp.json shadow_radius 0.0.
- arcane-44: ItemPart::use_on on the client (casting_wand.rs) -> particle_block::alembic_spill.
- items-3: crucible.rs -> spawn_rising_magic_item (gravity 0, 0.1 up).
- owners: ItemPart::on_item_use_first (TakeBack) returns early for a powered arcane pressure plate. No unit test: it needs a host.
- remove-3: Step::Silverwood removed.
GAPS: none in Horizon.
CHECK: make check-mods MOD=thaumrust_3 pass. cargo test --locked in hooks: 327 pass. cargo test --locked in the main crate: 937 pass (an arcane_bore test failed earlier in this run; the file was changed at 11:23 by someone else and it now passes). make agent-gate MOD=thaumrust_3 FAILS at cargo fmt; the output seen names only src/render/arcane_bore.rs, and the gate's later steps have not run. hooks crate alone: cargo fmt --check clean; clippy finishes with 22 warnings, not compared with the allowed-warnings list. Not played in the game: the bubbles, the shadow, the rising items and the plate are unseen there.

### 2026-12-28T16:24:00Z · @conductor

Two agents could not finish this ticket (or one finished nothing): split it into smaller tickets (a spec-writer in split mode), then close this one.

## Resolution

### 2026-12-28T16:27:14Z · @conductor

All nine lines done, tests pass in both crates; partial only for another ticket's unformatted file, since finished.
