---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: high
epic: thaumcraft-3
labels:
- step:4
- mod:thaumrust_3
- role:hook-engineer
- ticket
blocked_by: ['@tc3-mob-harm', '@tc3-golem-looks']
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: an infusion craft charges each linked source by itself

# thaumrust_3: an infusion craft charges each linked source by itself

1. `take()` in the altar's sources glue (`infusion_altar_sources.rs`) takes nothing from any source when one of them is gone or too low, and after a second failed search still hands out the result: a craft for free. `SlotCraftingInfusionWorkbench:34-39` charges each linked source separately. Do that.
2. Then compare `crucible::take`, `alembic::take` and `warded_jar::take`, and the aspects each one reports to the altar, with the Java's `takeFromSource` and `sourceContains` of the three tile classes; make them the same.

Acceptance: unit tests for a source that vanished and one that ran low between the search and the craft; `cargo test --locked` and `make agent-gate MOD=thaumrust_3` pass.

owns: mods/thaumrust_3/hooks/src/glue/blocks, mods/thaumrust_3/src/infusion_altar, mods/thaumrust_3/src/crucible.rs, mods/thaumrust_3/src/alembic.rs, mods/thaumrust_3/src/warded_jar.rs

## Comments

### 2026-12-28T21:45:03Z · @hook-engineer

[hook-engineer] done: An infusion craft now charges each linked source by itself, as SlotCraftingInfusionWorkbench#a:34-39: a source that vanished or ran low gives nothing, the others still pay. The three sources' take and reported aspects already match the Java; no change there.
Files: mods/thaumrust_3/src/infusion_altar/sources.rs, mods/thaumrust_3/hooks/src/glue/blocks/infusion_altar_sources.rs, mods/thaumrust_3/hooks/src/glue/blocks/infusion_altar.rs
STATUS: done
HOOKS: menu_slot_take and the altar's block_entity_tick (shift-click) -> infusion_altar::pay_aspects -> infusion_altar_sources::take -> Sources::charge (new, replaces Sources::payment). It asks the linked source of each aspect for its price whatever amount the search saw; the second search and second attempt before handing out the result are gone; the search after paying stays.
ITEM 2, compared by reading, no code changed: takeFromSource(tag, amount) of TileCrucible:307, TileAlembic:48 and TileJarFillable:53 is all or nothing, and the crucible then spills at its next tick; ours do the same (ours also refuse a negative amount, which no recipe asks for). sourceContains/getSourceTags: the altar only links amounts above 0 (TileInfusionWorkbench:99), so an empty alembic or jar reporting nothing instead of 0 makes no difference.
TESTS: 3 new unit tests in sources.rs (a source that vanished, one that ran low, the link counts and not the amount seen), on the real Crucible and Jar types. They cover the rule, not the glue in a running game: no in-game run was done.
KNOWN DIFFERENCE, not changed: the original links the tile object, ours the position, so a source broken and replaced by another between search and craft is charged here and would not be in the original.
GAPS: no horizon gaps.
CHECK: make check-mods MOD=thaumrust_3 pass; make agent-gate MOD=thaumrust_3 pass; cargo test --locked pass (mod 1023 + 5 + 1, hooks 538); cargo fmt --check clean for both.

## Resolution

### 2026-12-28T21:45:03Z · @conductor

An infusion craft now charges each linked source by itself, as SlotCraftingInfusionWorkbench#a:34-39: a source that vanished or ran low gives nothing, the others still pay. The three sources' take and
