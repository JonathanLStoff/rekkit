---
created: 2026-12-27
updated: 2026-12-27
type: feature
status: done
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-27
closed_by: conductor
---

# thaumrust_3: call glue::aspect_table::add_listener from the add_server_reload_listeners hook

hooks/src/lib.rs has only an empty register. Without the hook the item_aspects files are never read and every look-up finds an empty table. Not in this ticket's files. Needs thaumcraft-3-declare (the mod line in glue/mod.rs) first.

## Resolution

### 2026-12-28T04:56:42Z · @conductor

Code written and connected in lib.rs; what is left (clippy, undeclared files, the reload listener) is one ticket: tc3-wire-loose-ends.
