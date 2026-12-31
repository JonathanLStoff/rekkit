---
created: 2026-12-27
updated: 2026-12-28
type: bug
status: fixed
priority: normal
epic: thaumcraft-3-3-2
closed: 2026-12-28
closed_by: conductor
---

# thaumrust_3: load the other mods' object aspects in the hooks

hooks/src/glue/aspect_table.rs Loader::prepare builds the table from data files only. Call tc::aspects::objects_mods::add_to(&mut table) right after AspectTable::new(), before the files so data packs can replace entries, and log an error. Until then no ore dictionary or other-mod item has these aspects in the game.

## Resolution

### 2026-12-28T05:25:37Z · @conductor

Now part of the ticket o3-derive-glue (its text names this issue).
