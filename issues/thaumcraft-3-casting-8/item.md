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

# thaumrust_3: casting_wand::spend_quietly has no caller

It was meant for arcane crafting, but glue/blocks/arcane_worktable.rs works out the cost and writes the wand's vis itself (consume, set_vis). Clippy warns that it is never used. Unless an open ticket needs it, remove it with its mentions in the header of casting_wand.rs and in planning/mods/thaumrust_3.engine/items.md.

## Resolution

### 2026-12-28T17:55:34Z · @conductor

Now part of tc3-share-code.
