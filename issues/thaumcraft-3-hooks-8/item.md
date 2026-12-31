---
created: 2026-12-28
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: hooks crate fails clippy -D warnings on unused functions

Seen in the run for this ticket: glue/aspect_table.rs (set_derive, table, aspects_of), glue/blocks/alembic.rs (add), glue/blocks/crucible.rs (get, set_aspect), glue/blocks/infusion_altar_structure.rs (part), glue/worldgen/queue.rs (NewChunk.flat). Other tickets own them; their callers may still be on the way.

## Resolution

### 2026-12-28T16:02:43Z · @conductor

The same as another issue or ticket still open (tc3-entity-types, tc3-wire-4, tc3-content-loose-4, tc3-art-2, tc3-models-c, tc3-format, thaumcraft-3-hooks-7, contract-check-model, contract-check-reports).
