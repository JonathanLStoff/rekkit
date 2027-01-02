---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: high
epic: thaumcraft-3
labels:
- step:3
- mod:thaumrust_3
- role:hook-engineer
- ticket
closed: 2026-12-28
closed_by: conductor
---

# Parts attached twice: the game refuses the mod's code

The game refuses our code at start ("Mod parts refused: ...::marker::MarkerBlock is attached to thaumrust_3:pink_marker twice, by
thaumrust_3 and thaumrust_3"). One type must not be given for the same block to both `r.block_part(block, X)` and
`r.block_entity_part(&entity, X)`: the engine counts it as attached twice.

Where: `mods/thaumrust_3/hooks/src/glue/blocks/` in marker.rs (MarkerBlock), magic_mirror.rs (MirrorBlock),
arcane_worktable.rs (Worktable), hungry_chest.rs (ChestBlock), bellows.rs (BellowsBlock), and any other module that does the same
(search `block_entity_part(` once). Modules the game did not refuse, such as arcane_ear.rs, show the right form.

1. Give the block entity its own unit struct (`MarkerEntity` ...) and move the `BlockEntityPart` impl to it.
2. The game also warns: "part render_devices::TableLook implements block_entity_tick for block thaumrust_3:arcane_worktable, but no part
   provides block_entity_ticks for it, so its block entity will never tick". Put that right.
3. Add a test in the hooks crate that registers everything the mod registers (as the game does through `register`) and fails when the
   engine's registry refuses anything. The engine's own test shows how the refusals are read:
   `horizon/crates/horizon-mod-api/src/parts/blocks_fixtures/the_same_part_twice_on_one_block_is_refused.rs`. If nothing public gives the
   refusals to a mod, make the test read our sources instead: no module names one type in both calls.
4. In your report, name any other refusal the new test finds.

## Comments

### 2026-12-28T14:50:38Z · @hook-engineer

[hook-engineer] done: No part is attached twice any more (15 modules fixed) and a new test runs the engine's own registry over the whole mod. make agent-gate still FAILS, on formatting in main-crate files this ticket did not touch.
Files: mods/thaumrust_3/hooks/Cargo.toml, mods/thaumrust_3/hooks/src/lib.rs, mods/thaumrust_3/hooks/src/glue/blocks/alembic.rs, mods/thaumrust_3/hooks/src/glue/blocks/arcane_ear.rs, mods/thaumrust_3/hooks/src/glue/blocks/arcane_levitator.rs, mods/thaumrust_3/hooks/src/glue/blocks/arcane_worktable.rs, mods/thaumrust_3/hooks/src/glue/blocks/bellows.rs, mods/thaumrust_3/hooks/src/glue/blocks/brain_jar.rs, mods/thaumrust_3/hooks/src/glue/blocks/crucible.rs, mods/thaumrust_3/hooks/src/glue/blocks/crystal_capacitor.rs, mods/thaumrust_3/hooks/src/glue/blocks/crystal_cluster.rs, mods/thaumrust_3/hooks/src/glue/blocks/crystal_core.rs, mods/thaumrust_3/hooks/src/glue/blocks/hungry_chest.rs, mods/thaumrust_3/hooks/src/glue/blocks/magic_mirror.rs, mods/thaumrust_3/hooks/src/glue/blocks/marker.rs, mods/thaumrust_3/hooks/src/glue/blocks/warded_jar.rs, mods/thaumrust_3/hooks/src/glue/blocks/warding.rs
STATUS: done; not started in the game.
CAUSE: the engine attaches each block_entity_part to the type's blocks as a block part too (expand_block_entity_parts), so one type in both calls is always refused. The ticket's example of the right form, arcane_ear.rs, had the same fault, as had every module that used both calls with one type: 15, not 5.
HOOKS: 13 modules: a <Name>Entity unit struct now has the BlockEntityPart impl (and the empty BlockPart impl the trait needs). warded_jar: the click moved to JarBlock, and WardedJar, which holds the item keys, stays the entity's part. crystal_core: its BlockPart was empty, so the block_part call is gone.
TABLELOOK WARNING: no change in render_devices.rs. The engine drops the block entity half of a refused part, so Worktable's block_entity_ticks was lost and only TableLook's tick was left. WorktableEntity now provides it. This is from reading the engine; the test does not assert on warnings, which are only logged. Replies are kept per listener, so TableLook's Unchanged does not undo the worktable's changes.
TEST: tests::the_engine_refuses_no_part in hooks/src/lib.rs registers the mod through mod_api::__private::part_tests::install_parts_fixture and expects Ok. It needs the engine's `testing` feature, added as a dev-dependency in hooks/Cargo.toml (outside my usual paths). Checked that it fails: with WorktableEntity in both calls it reported 'attached to thaumrust_3:arcane_worktable twice'.
OTHER REFUSALS FOUND: none; the registry returns Ok for the whole mod. It was only run after the fix, so there is no list of refusals from before. It does not check that the keys exist in the game (that is resolved later, with the game's registries).
GAPS: none.
CHECK: make check-mods MOD=thaumrust_3 pass; hooks tests 256 pass; main crate tests 703 + 1 pass; make agent-gate MOD=thaumrust_3 FAIL at its cargo fmt --check of the main crate (see follow_up), so its later steps were not reached.
Another session or tool was changing files of this mod meanwhile: the format differences went down between two runs, and hooks/src/lib.rs was touched on disk (my test is intact).

## Resolution

### 2026-12-28T14:50:38Z · @conductor

No part is attached twice any more (15 modules fixed) and a new test runs the engine's own registry over the whole mod. make agent-gate still FAILS, on formatting in main-crate files this ticket did n
