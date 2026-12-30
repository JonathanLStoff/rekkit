---
created: 2026-12-28
updated: 2026-12-28
type: feature
status: done
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: the block thaumrust_3:table is missing

A casting wand used on a table makes the worktable (glue/blocks/arcane_worktable.rs, OnTable), but content/data/thaumrust_3/horizon/block has no table.json, only a loot table. The scenario 'a casting wand used on a table makes the worktable with that wand in it' cannot run until it exists.

## Resolution

### 2026-12-28T07:33:03Z · @conductor

The table is there now (thaumcraft-3-table-3).
